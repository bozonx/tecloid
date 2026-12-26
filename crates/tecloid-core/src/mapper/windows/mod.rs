//! Windows mapper backend: session-wide low-level hooks feed the shared
//! engine, and its output is injected with `SendInput`.
//!
//! Windows has no per-device interception without a driver, so the mapper
//! handles every physical keyboard of the session; it is offered as the
//! single device [`KEYBOARD_PATH`]. Input to elevated windows and the
//! secure desktop (UAC, Ctrl+Alt+Del, lock screen) bypasses the hooks, and
//! injection into elevated windows is blocked by UIPI.
//! Executables call [`dispatch_input_guard`] at entry to enable a separate
//! process that releases journaled native keys if their mapper owner dies.

mod guard;
mod hook;
mod input;
pub mod system;

pub use guard::{dispatch as dispatch_input_guard, pid as input_guard_pid};
pub(crate) use input::paste_shortcut;
pub use input::{type_unicode, type_unicode_with_progress};

use super::InputDevice;
use super::config::MapperConfig;
use super::devices::RoleIssue;
use super::engine::{Engine, EngineOutput};
use super::key_code::KeyCode;
use super::output::{
    DriverInput, EventSink, LoopDriver, OutputHold, SideEffects, flush_out_tracked, flush_out_with,
    process_iteration_with,
};
use super::system::{ProcessInvocation, SystemAction};
use crate::events::{CoreEvent, TextInputFailure};
use crate::text_input::job::TextRequest;
use hook::{HookEvent, Hooks};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

/// Device path of "every keyboard of this session".
pub const KEYBOARD_PATH: &str = crate::config::model::WINDOWS_KEYBOARD_DEVICE;
/// Device path of "every mouse of this session" (buttons and wheel).
pub const MOUSE_PATH: &str = crate::config::model::WINDOWS_MOUSE_DEVICE;

pub fn list_input_devices() -> Result<Vec<InputDevice>, String> {
    Ok(vec![
        InputDevice {
            path: KEYBOARD_PATH.into(),
            name: KEYBOARD_PATH.into(),
            is_keyboard: true,
            is_mouse: false,
            is_virtual: false,
            keyboard_issue: None,
            mouse_issue: Some(RoleIssue::NotPointer),
            access_denied: false,
            ..Default::default()
        },
        InputDevice {
            path: MOUSE_PATH.into(),
            name: MOUSE_PATH.into(),
            is_keyboard: false,
            is_mouse: true,
            is_virtual: false,
            keyboard_issue: Some(RoleIssue::PointerInput),
            mouse_issue: None,
            access_denied: false,
            ..Default::default()
        },
    ])
}

enum MapperControl {
    Config(Box<MapperConfig>),
    Execute(String),
    /// A popup took the keyboard focus; emit the output held for it.
    PopupFocused,
}

/// Handle to a running mapper thread.
pub struct Handle {
    stop: Arc<AtomicBool>,
    control_tx: mpsc::Sender<MapperControl>,
    wake_tx: mpsc::Sender<HookEvent>,
    join: Option<thread::JoinHandle<()>>,
    error: Arc<Mutex<Option<String>>>,
    /// The mouse hook is installed.
    mouse: bool,
}

impl Handle {
    pub fn mouse_status(&self) -> super::mouse::MouseStatus {
        if self.mouse {
            super::mouse::MouseStatus::Connected
        } else {
            super::mouse::MouseStatus::NotSelected
        }
    }

    fn send(&self, control: MapperControl) -> Result<(), String> {
        self.control_tx
            .send(control)
            .map_err(|e| format!("mapper update channel closed: {e}"))?;
        hook::wake(&self.wake_tx);
        Ok(())
    }

    pub fn stop(mut self) {
        crate::text_input::job::cancel();
        invalidate_pending_system_actions();
        self.stop.store(true, Ordering::SeqCst);
        hook::wake(&self.wake_tx);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|g| g.clone())
    }

    pub fn update_config(&self, cfg: MapperConfig) -> Result<(), String> {
        self.send(MapperControl::Config(Box::new(cfg)))
    }

    pub fn execute_action(&self, action: String) -> Result<(), String> {
        self.send(MapperControl::Execute(action))
    }

    pub fn popup_focused(&self) -> Result<(), String> {
        self.send(MapperControl::PopupFocused)
    }

    pub fn reap_if_finished(&mut self) -> bool {
        if self.join.as_ref().is_some_and(|join| !join.is_finished()) {
            return false;
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
        true
    }
}

const START_TIMEOUT: Duration = Duration::from_secs(5);

pub fn spawn(
    device_path: String,
    mouse_path: Option<String>,
    cfg: MapperConfig,
    stop: Arc<AtomicBool>,
) -> Result<Handle, String> {
    if device_path != KEYBOARD_PATH {
        return Err(format!("Unknown keyboard {device_path}"));
    }
    // A mouse that cannot be used never stops keyboard mapping.
    let mouse = match mouse_path.as_deref() {
        None => false,
        Some(MOUSE_PATH) => true,
        Some(other) => {
            log::warn!("[mapper] unknown mouse {other}; not used");
            false
        }
    };
    let error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let (control_tx, control_rx) = mpsc::channel::<MapperControl>();
    let (events_tx, events_rx) = mpsc::channel::<HookEvent>();
    let wake_tx = events_tx.clone();
    let (stop_thread, err_thread) = (stop.clone(), error.clone());
    // Set once the hooks report readiness: an earlier failure is returned by
    // `spawn`, so it must not also be announced as a stopped mapper.
    let ready = Arc::new(AtomicBool::new(false));
    let ready_thread = ready.clone();
    let join = thread::Builder::new()
        .name("tecloid-mapper".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run(
                    mouse,
                    cfg,
                    stop_thread.clone(),
                    ready_tx,
                    control_rx,
                    events_tx,
                    events_rx,
                    &ready_thread,
                )
            }));
            if stop_thread.load(Ordering::SeqCst) {
                return;
            }
            let message = match result {
                Ok(Ok(())) => return,
                Ok(Err(error)) => error,
                Err(panic) => panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_else(|| "mapper thread panicked".into()),
            };
            log::debug!("[mapper] {message}");
            if let Ok(mut slot) = err_thread.lock() {
                *slot = Some(message.clone());
            }
            if ready_thread.load(Ordering::SeqCst) {
                super::notify_mapper_stopped(&message);
            }
        })
        .map_err(|e| format!("spawn thread: {e}"))?;

    match ready_rx.recv_timeout(START_TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            let _ = join.join();
            return Err(error);
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            stop.store(true, Ordering::SeqCst);
            hook::wake(&wake_tx);
            drop(join);
            return Err("mapper start timed out".into());
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let _ = join.join();
            return Err(error
                .lock()
                .ok()
                .and_then(|slot| slot.clone())
                .unwrap_or_else(|| "mapper worker exited before reporting readiness".into()));
        }
    }
    Ok(Handle {
        stop,
        control_tx,
        wake_tx,
        join: Some(join),
        error,
        mouse,
    })
}

/// Named mutex held while the mapper runs, so only one process of the
/// session installs hooks.
struct MapperLock(HANDLE);

/// Session-local name of the mapper lock mutex.
const MAPPER_LOCK_NAME: windows::core::PCWSTR = w!("Local\\TecloidMapper");

impl MapperLock {
    fn join_existing() -> Result<Self, String> {
        let handle = unsafe { CreateMutexW(None, false, MAPPER_LOCK_NAME) }
            .map_err(|error| format!("open mapper lock for input guard: {error}"))?;
        if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            let _ = unsafe { CloseHandle(handle) };
            return Err("input guard owner has no mapper lock".into());
        }
        Ok(Self(handle))
    }

    fn acquire() -> Result<Self, String> {
        let handle = unsafe { CreateMutexW(None, false, MAPPER_LOCK_NAME) }
            .map_err(|error| format!("create mapper lock: {error}"))?;
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let _ = unsafe { CloseHandle(handle) };
            return Err("mapper is already active in another process".into());
        }
        Ok(Self(handle))
    }
}

impl Drop for MapperLock {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    mouse: bool,
    cfg: MapperConfig,
    stop: Arc<AtomicBool>,
    ready_tx: mpsc::Sender<Result<(), String>>,
    control_rx: mpsc::Receiver<MapperControl>,
    events_tx: mpsc::Sender<HookEvent>,
    events_rx: mpsc::Receiver<HookEvent>,
    ready: &AtomicBool,
) -> Result<(), String> {
    if stop.load(Ordering::SeqCst) {
        return Err("mapper start cancelled".into());
    }
    let _lock = MapperLock::acquire()?;
    let _system_actions = SystemActionsOwner;
    let hooks = Hooks::install(mouse)?;
    // The guard installs its pass-through hook after ours. Input keeps
    // passing through until both processes are ready.
    let _guard = guard::Session::start()?;
    hooks.capture(events_tx);
    let mut text_session = crate::text_input::job::Session::start();
    ready.store(true, Ordering::SeqCst);
    let _ = ready_tx.send(Ok(()));
    let result = run_loop(
        HookDriver::new(events_rx),
        cfg,
        &stop,
        control_rx,
        &mut text_session,
    );
    drop(hooks);
    result
}

fn run_loop(
    mut driver: HookDriver,
    cfg: MapperConfig,
    stop: &AtomicBool,
    control_rx: mpsc::Receiver<MapperControl>,
    text_session: &mut crate::text_input::job::Session,
) -> Result<(), String> {
    let mut cfg = cfg;
    let mut engine = Engine::new(&cfg);
    let mut out_buf: Vec<EngineOutput> = Vec::with_capacity(16);
    let mut hold = OutputHold::default();
    let clipboard = super::clipboard_watch::ClipboardWatcher::start();
    let mut sink = InjectSink::default();
    let mut effects = RuntimeSideEffects {
        clipboard: &clipboard,
    };
    let result = (|| {
        while !stop.load(Ordering::SeqCst) {
            if guard::failed() {
                return Err("input guard is unavailable; mapper stopped".into());
            }
            while let Ok(control) = control_rx.try_recv() {
                match control {
                    MapperControl::Config(next) => {
                        let next = *next;
                        if next == cfg {
                            continue;
                        }
                        hold.cancel_actions(&mut out_buf);
                        crate::text_input::job::cancel();
                        engine.reconfigure(&next, &mut out_buf);
                        super::layer_state::publish(engine.held_layer_state());
                        text_session.restart();
                        cfg = next;
                    }
                    MapperControl::Execute(action) => engine.execute_remote(&action, &mut out_buf),
                    MapperControl::PopupFocused => hold.release(),
                }
            }
            hold.gate_with_mods(
                &mut out_buf,
                Instant::now(),
                crate::text_input::job::pending(),
                clipboard.generation(),
                &engine.held_modifiers(),
            );
            let ok = flush_out_tracked(&mut sink, &mut effects, &mut out_buf)?;
            hold.finish_copy_emit(Instant::now(), ok);
            process_iteration_with(
                &mut driver,
                &mut engine,
                &mut hold,
                &mut sink,
                &mut effects,
                &mut out_buf,
            )?;
        }
        Ok(())
    })();
    crate::text_input::job::cancel();
    super::layer_state::publish(super::layer_state::HeldLayerState::default());
    hold.discard();
    engine.shutdown(&mut out_buf);
    let _ = flush_out_with(&mut sink, &mut effects, &mut out_buf);
    result
}

/// How often the loop checks whether the secure desktop took the input.
const DESKTOP_CHECK: Duration = Duration::from_millis(100);

/// Hook events as a [`LoopDriver`].
struct HookDriver {
    rx: mpsc::Receiver<HookEvent>,
    inputs: VecDeque<DriverInput>,
    debouncer: Option<super::debounce::KeyDebouncer>,
    /// The secure desktop (Ctrl+Alt+Del, lock screen, UAC) had the input at
    /// the last check.
    away: bool,
    next_desktop_check: Instant,
    /// Whether the user's own desktop has the input.
    desktop_is_default: fn() -> bool,
}

impl HookDriver {
    fn new(rx: mpsc::Receiver<HookEvent>) -> Self {
        let mut driver = Self::with_desktop(rx, input_desktop_is_default);
        driver.debouncer = Some(super::debounce::KeyDebouncer::default());
        driver
    }

    fn with_desktop(rx: mpsc::Receiver<HookEvent>, desktop_is_default: fn() -> bool) -> Self {
        Self {
            rx,
            inputs: VecDeque::new(),
            debouncer: None,
            away: false,
            next_desktop_check: Instant::now(),
            desktop_is_default,
        }
    }

    fn accept(&mut self, event: HookEvent) {
        match event {
            HookEvent::Key { key, down, at } => {
                self.inputs.push_back(DriverInput::Key { key, down, at })
            }
            HookEvent::Repeat(key) => self.inputs.push_back(DriverInput::Repeat(key)),
            HookEvent::Scroll {
                delta,
                horizontal,
                at,
            } => {
                self.inputs.push_back(DriverInput::Scroll {
                    delta,
                    horizontal,
                    at,
                });
            }
            HookEvent::Wake => {}
        }
    }

    /// The hooks see no input of the secure desktop, so keys released there
    /// would stay held: an active layer, virtual modifiers, and the next
    /// press of such a key taken for a repeat. Release them on return.
    fn check_desktop(&mut self) {
        let now = Instant::now();
        if now < self.next_desktop_check {
            return;
        }
        self.next_desktop_check = now + DESKTOP_CHECK;
        let away = !(self.desktop_is_default)();
        if self.away && !away {
            if let Some(debouncer) = &mut self.debouncer {
                debouncer.clear();
            }
            let held = hook::forget_down();
            if !held.is_empty() {
                log::debug!("[mapper] input returned from the secure desktop; releasing {held:?}");
            }
            self.inputs
                .extend(held.into_iter().map(|key| DriverInput::Key {
                    key,
                    down: false,
                    at: now,
                }));
        }
        self.away = away;
    }
}

/// Whether the user's default desktop has the input. The secure desktop
/// cannot be opened by the user's process.
fn input_desktop_is_default() -> bool {
    use windows::Win32::System::StationsAndDesktops::{
        CloseDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS, GetUserObjectInformationW,
        OpenInputDesktop, UOI_NAME,
    };
    // SAFETY: plain calls with owned buffers; the handle is closed below.
    let Ok(desktop) =
        (unsafe { OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) })
    else {
        return false;
    };
    let mut name = [0u16; 32];
    let read = unsafe {
        GetUserObjectInformationW(
            HANDLE(desktop.0),
            UOI_NAME,
            Some(name.as_mut_ptr().cast()),
            std::mem::size_of_val(&name) as u32,
            None,
        )
    };
    let _ = unsafe { CloseDesktop(desktop) };
    let len = name.iter().position(|c| *c == 0).unwrap_or(name.len());
    read.is_ok() && String::from_utf16_lossy(&name[..len]).eq_ignore_ascii_case("Default")
}

impl LoopDriver for HookDriver {
    fn now(&mut self) -> Instant {
        Instant::now()
    }

    fn after_flush_now(&mut self, _before: Instant) -> Instant {
        Instant::now()
    }

    fn debounce_deadline(&self) -> Option<Instant> {
        self.debouncer
            .as_ref()
            .and_then(super::debounce::KeyDebouncer::next_deadline)
    }

    fn settling_since(&self) -> Option<Instant> {
        self.debouncer
            .as_ref()
            .and_then(super::debounce::KeyDebouncer::settling_since)
    }

    fn wait(&mut self, timeout: Duration) -> Result<bool, String> {
        self.check_desktop();
        if self.inputs.is_empty() {
            match self.rx.recv_timeout(timeout.min(DESKTOP_CHECK)) {
                Ok(event) => self.accept(event),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("keyboard hook stopped".into());
                }
            }
        }
        while let Ok(event) = self.rx.try_recv() {
            self.accept(event);
        }
        self.check_desktop();
        Ok(!self.inputs.is_empty())
    }

    fn fetch_key_events(&mut self) -> Result<Vec<(KeyCode, bool)>, String> {
        Ok(self
            .fetch_timed_key_events()?
            .into_iter()
            .map(|(key, down, _)| (key, down))
            .collect())
    }

    fn fetch_timed_key_events(&mut self) -> Result<Vec<(KeyCode, bool, Instant)>, String> {
        Ok(self
            .inputs
            .drain(..)
            .filter_map(|input| match input {
                DriverInput::Key { key, down, at } => Some((key, down, at)),
                DriverInput::Repeat(_) | DriverInput::Scroll { .. } => None,
            })
            .collect())
    }

    fn fetch_inputs(&mut self) -> Result<Vec<DriverInput>, String> {
        let drained = self.inputs.drain(..);
        if let Some(debouncer) = &mut self.debouncer {
            Ok(debouncer.process(drained, Instant::now()))
        } else {
            Ok(drained.collect())
        }
    }
}

/// Injects key transitions with `SendInput`.
struct InjectSink {
    last_ok: bool,
}

impl Default for InjectSink {
    fn default() -> Self {
        Self { last_ok: true }
    }
}

impl EventSink for InjectSink {
    fn take_injection_ok(&mut self) -> bool {
        std::mem::replace(&mut self.last_ok, true)
    }

    fn mask_modifier_release(&mut self) -> Result<(), String> {
        if let Err(error) = input::mask_modifier_release() {
            self.last_ok = false;
            report_action_failure(error);
        }
        Ok(())
    }

    fn scroll(&mut self, delta: i16, horizontal: bool) -> Result<(), String> {
        if let Err(error) = input::send(&[input::scroll(delta, horizontal)]) {
            report_action_failure(error);
        }
        Ok(())
    }

    fn emit(&mut self, events: &[(KeyCode, bool)]) -> Result<(), String> {
        let inputs: Vec<_> = events
            .iter()
            .filter_map(|&(key, down)| {
                let event = input::key(key, down);
                if event.is_none() {
                    log::debug!("[mapper] {key:?} has no Windows key; dropped");
                }
                event
            })
            .collect();
        // A blocked injection (elevated foreground window, secure desktop)
        // is not fatal: report it and keep the mapper running.
        if let Err(error) = input::send(&inputs) {
            self.last_ok = false;
            report_action_failure(error);
        }
        Ok(())
    }
}

struct RuntimeSideEffects<'a> {
    clipboard: &'a super::clipboard_watch::ClipboardWatcher,
}

impl SideEffects for RuntimeSideEffects<'_> {
    fn held_layer_changed(&mut self, state: super::layer_state::HeldLayerState) {
        super::layer_state::publish(state);
    }

    fn sleep(&mut self, duration: Duration) {
        if !duration.is_zero() {
            thread::sleep(duration);
        }
    }

    fn type_text(&mut self, text: &str) {
        submit_text(text, TextRequest::enqueue(text));
    }

    fn type_macro_text(&mut self, text: &str, job: &crate::text_input::MacroText) {
        submit_text(text, TextRequest::enqueue_macro(text, job.clone()));
    }

    fn text_pending(&self) -> bool {
        crate::text_input::job::pending()
    }

    fn clipboard_generation(&self) -> Option<u64> {
        self.clipboard.generation()
    }

    fn run_system(&mut self, action: &SystemAction) {
        match action {
            SystemAction::Windows(action) => {
                if let system::WindowsAction::SwitchLayout(slot) = *action {
                    crate::keyboard_layout::anticipate_layout_index(slot.saturating_sub(1));
                }
                enqueue_system_action(*action);
            }
            SystemAction::AppEvent(event) => super::emit_app_event(event),
            // Emitted through the output sink.
            SystemAction::Edit(_) | SystemAction::Keys(_) => {}
        }
    }

    fn run_command(&mut self, command: &ProcessInvocation) {
        super::commands::spawn(command.clone());
    }
}

/// Mapper generation of queued Windows system actions. Stopping the mapper
/// bumps it so queued actions and pending screen-off timers never run after
/// remapping stops.
static SYSTEM_GENERATION: AtomicU64 = AtomicU64::new(0);
const SYSTEM_JOB_MAX_AGE: Duration = Duration::from_secs(2);
const SYSTEM_QUEUE: usize = 32;

pub(super) fn system_generation() -> u64 {
    SYSTEM_GENERATION.load(Ordering::SeqCst)
}

fn invalidate_pending_system_actions() {
    SYSTEM_GENERATION.fetch_add(1, Ordering::SeqCst);
}

struct SystemActionsOwner;

impl Drop for SystemActionsOwner {
    fn drop(&mut self) {
        invalidate_pending_system_actions();
    }
}

struct SystemJob {
    action: system::WindowsAction,
    generation: u64,
    queued: Instant,
}

fn spawn_system_worker() -> Option<mpsc::SyncSender<SystemJob>> {
    let (tx, rx) = mpsc::sync_channel::<SystemJob>(SYSTEM_QUEUE);
    if let Err(error) = thread::Builder::new()
        .name("tecloid-win-sys".into())
        .spawn(move || {
            for job in rx {
                if job.generation != system_generation() {
                    continue;
                }
                if job.queued.elapsed() > SYSTEM_JOB_MAX_AGE {
                    report_action_failure(format!(
                        "{:?} skipped: queued too long behind a slow system action",
                        job.action
                    ));
                    continue;
                }
                match system::run(job.action, job.generation) {
                    Ok(()) => {
                        if matches!(job.action, system::WindowsAction::SwitchLayout(_)) {
                            // `WM_INPUTLANGCHANGEREQUEST` is processed asynchronously
                            // by the target thread (or ignored by some windows);
                            // reconcile the optimistic layout cache shortly after.
                            thread::sleep(Duration::from_millis(50));
                            if job.generation == system_generation() {
                                super::refresh_layout();
                            }
                        }
                    }
                    Err(error) => {
                        if matches!(job.action, system::WindowsAction::SwitchLayout(_)) {
                            super::refresh_layout();
                        }
                        report_action_failure(error);
                    }
                }
            }
        })
    {
        log::debug!("[mapper] could not spawn windows system worker: {error}");
        return None;
    }
    Some(tx)
}

fn enqueue_system_action(action: system::WindowsAction) {
    static TX: Mutex<Option<mpsc::SyncSender<SystemJob>>> = Mutex::new(None);
    let mut job = SystemJob {
        action,
        generation: system_generation(),
        queued: Instant::now(),
    };
    let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
    for _ in 0..2 {
        if slot.is_none() {
            *slot = spawn_system_worker();
        }
        let Some(tx) = slot.as_ref() else {
            break;
        };
        match tx.try_send(job) {
            Ok(()) => return,
            Err(mpsc::TrySendError::Disconnected(returned)) => {
                *slot = None;
                job = returned;
            }
            Err(mpsc::TrySendError::Full(_)) => break,
        }
    }
    report_action_failure(format!(
        "System action queue unavailable or full: {action:?}"
    ));
}

fn report_action_failure(error: String) {
    crate::events::emit(CoreEvent::MapperActionFailed(error));
}

// Submission stays on the mapper thread; injection runs on the text worker.
fn submit_text(text: &str, request: Result<TextRequest, TextInputFailure>) {
    match request {
        Ok(request) => {
            if text_tx()
                .try_send((text.to_owned(), request.clone()))
                .is_err()
            {
                request.complete(true);
                report_text(TextInputFailure::BackendUnavailable(
                    "text input queue is unavailable or full".into(),
                ));
            }
        }
        Err(error) => report_text(error),
    }
}

fn report_text(failure: TextInputFailure) {
    crate::events::emit(CoreEvent::TextInputFailed(failure));
}

/// Text is typed on its own thread: the mapper thread keeps reading the
/// hooks while a long text is injected.
/// Texts queued for typing before senders drop new ones.
const TEXT_QUEUE: usize = 32;

fn text_tx() -> &'static mpsc::SyncSender<(String, TextRequest)> {
    static TX: OnceLock<mpsc::SyncSender<(String, TextRequest)>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<(String, TextRequest)>(TEXT_QUEUE);
        if let Err(error) = thread::Builder::new()
            .name("tecloid-text".into())
            .spawn(move || {
                for (text, request) in rx {
                    let result = request
                        .prepare()
                        .and_then(|()| request.wait_for_target())
                        .and_then(|()| {
                            request.start_typing()?;
                            if let Some(window) = request.local_window() {
                                if text.contains('\0') {
                                    return Err(TextInputFailure::BackendUnavailable(
                                        "NUL cannot be typed into native text fields".into(),
                                    ));
                                }
                                crate::events::emit(CoreEvent::LocalTextInput { window, text });
                                request.mark_progress();
                                return Ok(());
                            }
                            if crate::text_input::prefer_clipboard_paste(&text) {
                                crate::text_input::paste(&text, || request.check().is_ok())
                                    .map_err(TextInputFailure::Clipboard)?;
                                request.mark_progress();
                                return Ok(());
                            }
                            input::type_unicode_with_progress(
                                &text,
                                || request.check().is_ok(),
                                || request.mark_progress(),
                            )
                            .map_err(TextInputFailure::BackendUnavailable)
                        });
                    request.complete(result.is_err());
                    if let Err(failure) = result {
                        report_text(failure);
                    }
                }
            })
        {
            log::debug!("[mapper] could not spawn text worker: {error}");
        }
        tx
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(inputs: Vec<DriverInput>) -> Vec<(KeyCode, Option<bool>)> {
        inputs
            .into_iter()
            .map(|input| match input {
                DriverInput::Key { key, down, .. } => (key, Some(down)),
                DriverInput::Repeat(key) => (key, None),
                DriverInput::Scroll { .. } => unreachable!("no scroll in these tests"),
            })
            .collect()
    }

    #[test]
    fn hook_driver_keeps_repeats_in_order_and_ignores_wakes() {
        let (tx, rx) = mpsc::channel();
        let mut driver = HookDriver::with_desktop(rx, || true);
        let at = Instant::now();
        tx.send(HookEvent::Wake).unwrap();
        assert!(!driver.wait(Duration::ZERO).unwrap());
        for event in [
            HookEvent::Key {
                key: KeyCode::KEY_A,
                down: true,
                at,
            },
            HookEvent::Repeat(KeyCode::KEY_A),
            HookEvent::Key {
                key: KeyCode::KEY_A,
                down: false,
                at,
            },
        ] {
            tx.send(event).unwrap();
        }
        assert!(driver.wait(Duration::from_millis(10)).unwrap());
        assert_eq!(
            keys(driver.fetch_inputs().unwrap()),
            vec![
                (KeyCode::KEY_A, Some(true)),
                (KeyCode::KEY_A, None),
                (KeyCode::KEY_A, Some(false))
            ]
        );
        drop(tx);
        assert!(driver.wait(Duration::ZERO).is_err());
    }

    #[test]
    fn keys_and_buttons_held_before_the_secure_desktop_are_released_on_return() {
        static DEFAULT: AtomicBool = AtomicBool::new(true);
        let (_tx, rx) = mpsc::channel();
        let mut driver = HookDriver::with_desktop(rx, || DEFAULT.load(Ordering::SeqCst));
        hook::forget_down();
        hook::mark_down(KeyCode::KEY_F);
        hook::mark_down(KeyCode::BTN_SIDE);
        assert!(!driver.wait(Duration::ZERO).unwrap());
        DEFAULT.store(false, Ordering::SeqCst);
        driver.next_desktop_check = Instant::now();
        assert!(
            !driver.wait(Duration::ZERO).unwrap(),
            "nothing is released while away"
        );
        DEFAULT.store(true, Ordering::SeqCst);
        driver.next_desktop_check = Instant::now();
        assert!(driver.wait(Duration::ZERO).unwrap());
        assert_eq!(
            keys(driver.fetch_inputs().unwrap()),
            vec![
                (KeyCode::KEY_F, Some(false)),
                (KeyCode::BTN_SIDE, Some(false))
            ]
        );
        assert!(hook::forget_down().is_empty());
    }

    #[test]
    fn devices_are_the_whole_session() {
        let devices = list_input_devices().unwrap();
        assert_eq!(devices[0].path, KEYBOARD_PATH);
        assert_eq!(devices[1].path, MOUSE_PATH);
        assert!(spawn("x".into(), None, empty(), Arc::default()).is_err());
    }

    fn empty() -> MapperConfig {
        serde_json::from_value(serde_json::json!({})).unwrap()
    }
}
