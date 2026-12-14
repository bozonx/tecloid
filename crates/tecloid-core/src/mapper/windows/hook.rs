//! Low-level keyboard (and optional mouse) hooks on a dedicated thread.
//!
//! The keyboard callback only translates the event, queues it for the
//! mapper thread and swallows it: Windows silently removes a hook whose
//! callback exceeds `LowLevelHooksTimeout`, so nothing slow runs here.
//! Injected input passes through untouched, which covers the mapper's own
//! output and other tools. Selected mouse buttons and wheel steps also go
//! through the mapper loop so modifiers can be injected first.

use super::super::key_code::KeyCode;
use super::super::scancode::from_native;
use std::sync::Mutex;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, HHOOK, HOOKPROC, KBDLLHOOKSTRUCT,
    LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_UP, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE,
    PeekMessageW, PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_XBUTTONDOWN,
    WM_XBUTTONUP, XBUTTON1, XBUTTON2,
};

/// Input for the mapper loop.
pub(super) enum HookEvent {
    Key {
        key: KeyCode,
        down: bool,
        at: Instant,
    },
    /// Auto-repeat of a key that is already down.
    Repeat(KeyCode),
    /// A wheel step: it uses undecided modifier holds (Ctrl+wheel).
    Scroll {
        delta: i16,
        horizontal: bool,
        at: Instant,
    },
    /// Return to the loop so control messages are handled.
    Wake,
}

/// Scan codes Windows marks with this bit are the Left Ctrl it synthesizes
/// for AltGr layouts; injecting AltGr makes Windows synthesize it again.
const FAKE_ALTGR_CTRL: u32 = 0x200;

static SINK: Mutex<Option<mpsc::Sender<HookEvent>>> = Mutex::new(None);

/// Keys and mouse buttons down as the hooks saw them; a second key press is
/// a repeat.
static DOWN: Mutex<Vec<KeyCode>> = Mutex::new(Vec::new());

/// Forget every key the hook saw pressed and return them. Used when their
/// releases were lost on the secure desktop, so the next press of such a
/// key is a press again and not a repeat.
pub(super) fn forget_down() -> Vec<KeyCode> {
    std::mem::take(&mut *DOWN.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
pub(super) fn mark_down(key: KeyCode) {
    DOWN.lock().unwrap_or_else(|e| e.into_inner()).push(key);
}

fn deliver(event: HookEvent) -> bool {
    SINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|sink| sink.send(event).is_ok())
}

unsafe extern "system" fn forward_keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, lparam points to a KBDLLHOOKSTRUCT.
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if !info.flags.contains(LLKHF_INJECTED) {
            if info.scanCode & FAKE_ALTGR_CTRL != 0 {
                // Native AltGr keeps its Ctrl once the mapper loop is gone.
                if SINK.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
                    return LRESULT(1);
                }
                return unsafe { CallNextHookEx(None, code, wparam, lparam) };
            }
            let down = !info.flags.contains(LLKHF_UP);
            if let Some(key) = from_native(
                info.vkCode,
                info.scanCode,
                info.flags.contains(LLKHF_EXTENDED),
            ) {
                let repeat = {
                    let mut keys = DOWN.lock().unwrap_or_else(|e| e.into_inner());
                    let held = keys.contains(&key);
                    if !down {
                        keys.retain(|k| *k != key);
                    } else if !held {
                        keys.push(key);
                    }
                    down && held
                };
                let event = if repeat {
                    HookEvent::Repeat(key)
                } else {
                    HookEvent::Key {
                        key,
                        down,
                        at: Instant::now(),
                    }
                };
                // Without a live mapper loop the key goes to the OS.
                if deliver(event) {
                    return LRESULT(1);
                }
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn mouse_event(message: u32, info: &MSLLHOOKSTRUCT, at: Instant) -> Option<HookEvent> {
    if info.flags & LLMHF_INJECTED != 0 {
        return None;
    }
    let data = (info.mouseData >> 16) as u16;
    if matches!(message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
        return Some(HookEvent::Scroll {
            delta: data as i16,
            horizontal: message == WM_MOUSEHWHEEL,
            at,
        });
    }
    let (key, down) = match message {
        WM_LBUTTONDOWN => (KeyCode::BTN_LEFT, true),
        WM_LBUTTONUP => (KeyCode::BTN_LEFT, false),
        WM_RBUTTONDOWN => (KeyCode::BTN_RIGHT, true),
        WM_RBUTTONUP => (KeyCode::BTN_RIGHT, false),
        WM_MBUTTONDOWN => (KeyCode::BTN_MIDDLE, true),
        WM_MBUTTONUP => (KeyCode::BTN_MIDDLE, false),
        WM_XBUTTONDOWN | WM_XBUTTONUP => {
            let key = match data {
                XBUTTON1 => KeyCode::BTN_SIDE,
                XBUTTON2 => KeyCode::BTN_EXTRA,
                _ => return None,
            };
            (key, message == WM_XBUTTONDOWN)
        }
        _ => return None,
    };
    Some(HookEvent::Key { key, down, at })
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, lparam points to an MSLLHOOKSTRUCT.
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if let Some(event) = mouse_event(wparam.0 as u32, info, Instant::now()) {
            if let HookEvent::Key { key, down, .. } = event {
                // A button released on the secure desktop is released on return.
                let mut keys = DOWN.lock().unwrap_or_else(|e| e.into_inner());
                keys.retain(|k| *k != key);
                if down {
                    keys.push(key);
                }
            }
            if deliver(event) {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Installed hooks; dropping it removes them and stops the hook thread.
pub(super) struct Hooks {
    thread_id: u32,
    join: Option<thread::JoinHandle<()>>,
}

impl Hooks {
    pub(super) fn install(mouse: bool) -> Result<Self, String> {
        Self::start(mouse, Some(keyboard_proc))
    }

    /// A separate process at the head of the hook chain keeps key-down
    /// events flowing when the mapper's own windows have the focus.
    pub(super) fn forwarder() -> Result<Self, String> {
        Self::start(false, Some(forward_keyboard))
    }

    pub(super) fn capture(&self, sink: mpsc::Sender<HookEvent>) {
        forget_down();
        *SINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(sink);
    }

    fn start(mouse: bool, keyboard_callback: HOOKPROC) -> Result<Self, String> {
        let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, String>>();
        let join = thread::Builder::new()
            .name("tecloid-hook".into())
            .spawn(move || run(ready_tx, mouse, keyboard_callback))
            .map_err(|error| format!("spawn hook thread: {error}"))?;
        let mut hooks = Self {
            thread_id: 0,
            join: Some(join),
        };
        match ready_rx.recv() {
            Ok(Ok(thread_id)) => {
                hooks.thread_id = thread_id;
                Ok(hooks)
            }
            Ok(Err(error)) => Err(error),
            Err(_) => Err("keyboard hook thread exited before installing hooks".into()),
        }
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        *SINK.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if self.thread_id != 0 {
            let _ = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn run(ready: mpsc::Sender<Result<u32, String>>, mouse: bool, keyboard_callback: HOOKPROC) {
    let mut msg = MSG::default();
    // Create this thread's message queue before anyone posts WM_QUIT to it.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE) };
    forget_down();
    let module = unsafe { GetModuleHandleW(None) }
        .ok()
        .map(|module| module.into());
    let keyboard = match unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, keyboard_callback, module, 0) }
    {
        Ok(hook) => hook,
        Err(error) => {
            let _ = ready.send(Err(format!("install keyboard hook: {error}")));
            return;
        }
    };
    let mouse_hook: Option<HHOOK> = if mouse {
        match unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0) } {
            Ok(hook) => Some(hook),
            Err(error) => {
                let _ = unsafe { UnhookWindowsHookEx(keyboard) };
                let _ = ready.send(Err(format!("install mouse hook: {error}")));
                return;
            }
        }
    } else {
        None
    };
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    // GetMessage returns 0 for WM_QUIT and -1 on error.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if let Some(hook) = mouse_hook {
        let _ = unsafe { UnhookWindowsHookEx(hook) };
    }
    let _ = unsafe { UnhookWindowsHookEx(keyboard) };
}

/// Wake the mapper loop without input.
pub(super) fn wake(sink: &mpsc::Sender<HookEvent>) {
    let _ = sink.send(HookEvent::Wake);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_hook_decodes_buttons_including_x_buttons() {
        let at = Instant::now();
        for (press, release, data, expected) in [
            (WM_LBUTTONDOWN, WM_LBUTTONUP, 0, KeyCode::BTN_LEFT),
            (WM_RBUTTONDOWN, WM_RBUTTONUP, 0, KeyCode::BTN_RIGHT),
            (WM_MBUTTONDOWN, WM_MBUTTONUP, 0, KeyCode::BTN_MIDDLE),
            (WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, KeyCode::BTN_SIDE),
            (WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON2, KeyCode::BTN_EXTRA),
        ] {
            let info = MSLLHOOKSTRUCT {
                mouseData: u32::from(data) << 16,
                ..Default::default()
            };
            for (message, pressed) in [(press, true), (release, false)] {
                assert!(matches!(mouse_event(message, &info, at),
                    Some(HookEvent::Key { key, down, at: captured })
                    if key == expected && down == pressed && captured == at));
            }
        }
        assert!(mouse_event(WM_XBUTTONDOWN, &MSLLHOOKSTRUCT::default(), at).is_none());
    }

    #[test]
    fn mouse_hook_preserves_wheel_axis_and_signed_delta_and_ignores_injection() {
        let at = Instant::now();
        for (message, axis) in [(WM_MOUSEWHEEL, false), (WM_MOUSEHWHEEL, true)] {
            for step in [-120_i16, 120] {
                let mut info = MSLLHOOKSTRUCT {
                    mouseData: u32::from(step as u16) << 16,
                    ..Default::default()
                };
                assert!(matches!(mouse_event(message, &info, at),
                    Some(HookEvent::Scroll { delta, horizontal, at: captured })
                    if delta == step && horizontal == axis && captured == at));
                info.flags = LLMHF_INJECTED;
                assert!(mouse_event(message, &info, at).is_none());
                assert!(mouse_event(WM_LBUTTONDOWN, &info, at).is_none());
            }
        }
        assert!(
            mouse_event(
                windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE,
                &MSLLHOOKSTRUCT::default(),
                at
            )
            .is_none()
        );
    }
}
