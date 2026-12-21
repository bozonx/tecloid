//! Return popup text to the captured native window.

#[cfg(target_os = "macos")]
use enigo::{Enigo, Keyboard, Settings};

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use tecloid_core::text_input::TextTiming;

/// Pause that lets the closing popup give up the focus.
const POPUP_CLOSE_DELAY: std::time::Duration = std::time::Duration::from_millis(300);
/// How long text input waits for held modifiers to be released.
const MODIFIER_RELEASE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);
/// How long the target window may take to come to the foreground.
#[cfg(target_os = "windows")]
const FOREGROUND_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(500);
const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(10);

static GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
pub struct ReturnInput {
    target: Option<Target>,
}

impl ReturnInput {
    pub fn capture(&mut self, settings_window: Option<isize>) {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        let target = capture_target();
        if target
            .as_ref()
            .is_some_and(|target| is_own_non_destination(target, settings_window))
        {
            return;
        }
        self.target = target;
    }

    pub fn discard(&mut self) {
        GENERATION.fetch_add(1, Ordering::SeqCst);
        self.target = None;
    }

    #[cfg(target_os = "windows")]
    pub fn check_target_privileges(&self) -> Result<(), String> {
        if let Some(target) = &self.target
            && target.process_id != std::process::id()
        {
            tecloid_core::platform::check_text_input_access(target.process_id)?;
        }
        Ok(())
    }

    pub fn selected(&mut self, text: String) {
        let Some(target) = self.target.take() else {
            report(
                tecloid_core::events::TextInputFailure::DestinationChanged,
                "no native target was captured",
            );
            return;
        };
        let timing = match TextTiming::new(&text) {
            Ok(timing) => RefCell::new(timing),
            Err(error) => {
                report(
                    tecloid_core::events::TextInputFailure::NativeInput(error.clone()),
                    &error,
                );
                return;
            }
        };
        let selection_context = capture_selection_context();
        let generation = GENERATION.load(Ordering::SeqCst);
        let result = std::thread::Builder::new()
            .name("tecloid-native-text".into())
            .spawn(move || {
                if let Err(error) = timing.borrow_mut().prepare() {
                    report(
                        tecloid_core::events::TextInputFailure::NativeInput(error.clone()),
                        &error,
                    );
                    return;
                }
                let valid = || {
                    GENERATION.load(Ordering::SeqCst) == generation
                        && timing.borrow().check().is_ok()
                };
                std::thread::sleep(POPUP_CLOSE_DELAY);
                if !valid() {
                    return;
                }
                if let Err(error) = restore_target(&target, selection_context) {
                    report(
                        tecloid_core::events::TextInputFailure::DestinationChanged,
                        &error.to_string(),
                    );
                    return;
                }
                let deadline = std::time::Instant::now() + MODIFIER_RELEASE_TIMEOUT;
                while valid() && target_is_foreground(&target) && !modifiers_released() {
                    if std::time::Instant::now() >= deadline {
                        report(
                            tecloid_core::events::TextInputFailure::NativeInput(
                                "keyboard modifiers remain held".into(),
                            ),
                            "keyboard modifiers remain held",
                        );
                        return;
                    }
                    std::thread::sleep(POLL_INTERVAL);
                }
                let check = || valid() && target_is_foreground(&target) && modifiers_released();
                if !valid() {
                    return;
                }
                if !check() {
                    report(
                        tecloid_core::events::TextInputFailure::DestinationChanged,
                        "native destination changed before input",
                    );
                    return;
                }
                if let Err(error) = timing.borrow_mut().start_typing() {
                    report(
                        tecloid_core::events::TextInputFailure::NativeInput(error.clone()),
                        &error,
                    );
                    return;
                }
                if let Err(error) = type_text(&target, &text, check, || {
                    timing.borrow_mut().mark_progress()
                }) {
                    report(
                        tecloid_core::events::TextInputFailure::NativeInput(error.to_string()),
                        &error.to_string(),
                    );
                }
            });
        if let Err(error) = result {
            report(
                tecloid_core::events::TextInputFailure::NativeInput(error.to_string()),
                &error.to_string(),
            );
        }
    }
}

fn report(failure: tecloid_core::events::TextInputFailure, detail: &str) {
    log::warn!("[native text] {detail}");
    tecloid_core::events::emit(tecloid_core::events::CoreEvent::TextInputFailed(failure));
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
struct Target {
    window: isize,
    process_id: u32,
}

#[cfg(target_os = "windows")]
type SelectionContext = Option<isize>;

#[cfg(target_os = "windows")]
fn capture_target() -> Option<Target> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    let window = unsafe { GetForegroundWindow() };
    if window.0.is_null() {
        return None;
    }
    let mut process_id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process_id)) };
    (process_id != 0).then_some(Target {
        window: window.0 as isize,
        process_id,
    })
}

#[cfg(target_os = "windows")]
fn capture_selection_context() -> SelectionContext {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    let window = unsafe { GetForegroundWindow() };
    if window.0.is_null() {
        return None;
    }
    let mut process_id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process_id)) };
    (process_id == std::process::id()).then_some(window.0 as isize)
}

#[cfg(target_os = "windows")]
fn restore_target(
    target: &Target,
    selection_context: SelectionContext,
) -> Result<(), Box<dyn std::error::Error>> {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    if !target_is_valid(target) {
        return Err("target window is no longer valid".into());
    }
    let foreground = unsafe { GetForegroundWindow() }.0 as isize;
    if foreground != 0 && foreground != target.window && Some(foreground) != selection_context {
        return Err("foreground changed after selection".into());
    }
    if foreground != target.window {
        tecloid_core::platform::activate_window(target.window)?;
    }
    let deadline = std::time::Instant::now() + FOREGROUND_TIMEOUT;
    while std::time::Instant::now() < deadline {
        if target_is_foreground(target) {
            return Ok(());
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    Err("target did not become foreground".into())
}

#[cfg(target_os = "windows")]
fn target_is_valid(target: &Target) -> bool {
    use windows::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindow},
    };

    let window = HWND(target.window as *mut _);
    if !unsafe { IsWindow(Some(window)) }.as_bool() {
        return false;
    }
    let mut process_id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process_id)) };
    process_id == target.process_id
}

#[cfg(target_os = "windows")]
fn target_is_foreground(target: &Target) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    target_is_valid(target) && unsafe { GetForegroundWindow() }.0 as isize == target.window
}

#[cfg(target_os = "windows")]
fn modifiers_released() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    [0x10, 0x11, 0x12, 0x5b, 0x5c]
        .iter()
        .all(|key| unsafe { GetAsyncKeyState(*key) } >= 0)
}

#[cfg(target_os = "windows")]
fn is_own_non_destination(target: &Target, settings_window: Option<isize>) -> bool {
    target.process_id == std::process::id() && Some(target.window) != settings_window
}

#[cfg(target_os = "windows")]
fn type_text(
    target: &Target,
    text: &str,
    valid: impl Fn() -> bool,
    mut progress: impl FnMut(),
) -> Result<(), Box<dyn std::error::Error>> {
    if target.process_id == std::process::id() {
        if text.contains('\0') {
            return Err("NUL cannot be typed into native text fields".into());
        }
        tecloid_core::events::emit(tecloid_core::events::CoreEvent::LocalTextInput {
            window: target.window,
            text: text.to_owned(),
        });
        progress();
        return Ok(());
    }
    tecloid_core::text_input::paste(text, valid)?;
    progress();
    Ok(())
}

#[cfg(target_os = "macos")]
type Target = tecloid_core::platform::NativeTextTarget;

#[cfg(target_os = "macos")]
type SelectionContext = u32;

#[cfg(target_os = "macos")]
fn capture_target() -> Option<Target> {
    tecloid_core::platform::capture_text_target()
}

#[cfg(target_os = "macos")]
fn capture_selection_context() -> SelectionContext {
    std::process::id()
}

#[cfg(target_os = "macos")]
fn restore_target(
    target: &Target,
    selection_context: SelectionContext,
) -> Result<(), Box<dyn std::error::Error>> {
    tecloid_core::platform::restore_text_target(*target, selection_context).map_err(Into::into)
}

#[cfg(target_os = "macos")]
fn target_is_foreground(target: &Target) -> bool {
    capture_target() == Some(*target)
}

#[cfg(target_os = "macos")]
fn modifiers_released() -> bool {
    tecloid_core::platform::text_modifiers_released()
}

#[cfg(target_os = "macos")]
fn is_own_non_destination(target: &Target, _settings_window: Option<isize>) -> bool {
    i64::from(target.process_id) == i64::from(std::process::id())
}

#[cfg(target_os = "macos")]
fn type_text(
    _target: &Target,
    text: &str,
    valid: impl Fn() -> bool,
    mut progress: impl FnMut(),
) -> Result<(), Box<dyn std::error::Error>> {
    if text.contains('\0') {
        return Err("NUL cannot be typed into native text fields".into());
    }
    let mut enigo = Enigo::new(&Settings::default())?;
    for ch in text.replace("\r\n", "\n").chars() {
        if !valid() {
            return Err("native text input cancelled: focus or modifiers changed".into());
        }
        enigo.text(&ch.to_string())?;
        progress();
    }
    Ok(())
}
