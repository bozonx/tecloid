//! `sys:` actions on Windows. Window actions post documented window
//! messages to the foreground window, layouts use `WM_INPUTLANGCHANGEREQUEST`,
//! show desktop uses the Shell's `ToggleDesktop`, lock uses
//! `LockWorkStation`, and the remaining shell and window actions press their
//! fixed system shortcuts (Win+Tab, Ctrl+Esc, Ctrl+Win+Arrow, Win+Arrow
//! tiling, Win+N taskbar buttons, Win+V clipboard history, …). Windows
//! has no public API to switch to virtual desktop N or to move a window to
//! another desktop, so those ids do not resolve. Windows of elevated
//! applications ignore all of this (UIPI) unless this app runs elevated
//! too. Every call returns without waiting for the target.

use super::super::key_code::KeyCode;
use super::super::system::SystemAction;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetForegroundWindow, GetShellWindow, GetWindowLongW, GetWindowRect,
    HWND_TOPMOST, IsIconic, IsZoomed, PostMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE,
    SC_MONITORPOWER, SC_RESTORE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetWindowPos, WM_SYSCOMMAND, WS_EX_TOPMOST, WS_THICKFRAME,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsAction {
    /// One-based position in the user's input language list.
    SwitchLayout(u32),
    WindowClose,
    WindowMinimize,
    WindowMaximize,
    WindowMaximizeVertical,
    WindowMaximizeHorizontal,
    WindowKeepAbove,
    WindowToNextScreen,
    WindowToPreviousScreen,
    NextDesktop,
    PreviousDesktop,
    ShowDesktop,
    Overview,
    AppLauncher,
    ClipboardHistory,
    ScreenOff,
    Lock,
}

pub fn resolve(name: &str) -> Option<SystemAction> {
    let slot = |prefix: &str| {
        name.strip_prefix(prefix)
            .and_then(crate::config::actions::slot_number)
    };
    if let Some(n) = slot("switchToKeyboardLayout") {
        return Some(SystemAction::Windows(WindowsAction::SwitchLayout(n)));
    }
    // Fixed Windows shortcuts: Win+N opens the Nth taskbar button.
    // Windows has no native shortcut for top/bottom half tiling (Win+Up/Down
    // maximize and minimize instead), so those ids do not resolve here.
    let keys = match name {
        "tileWindowLeft" => Some("Meta+ArrowLeft".to_owned()),
        "tileWindowRight" => Some("Meta+ArrowRight".to_owned()),
        _ => slot("activateTaskManagerEntry")
            .filter(|n| *n <= 10)
            .map(|n| format!("Meta+Digit{}", n % 10)),
    };
    if let Some(keys) = keys {
        return crate::mapper::action::parse_action(&keys).map(SystemAction::Keys);
    }
    Some(SystemAction::Windows(match name {
        "closeWindow" => WindowsAction::WindowClose,
        "minimizeWindow" => WindowsAction::WindowMinimize,
        "maximizeWindow" => WindowsAction::WindowMaximize,
        "maximizeWindowVertically" => WindowsAction::WindowMaximizeVertical,
        "maximizeWindowHorizontally" => WindowsAction::WindowMaximizeHorizontal,
        "keepWindowAbove" => WindowsAction::WindowKeepAbove,
        "moveWindowToNextScreen" => WindowsAction::WindowToNextScreen,
        "moveWindowToPreviousScreen" => WindowsAction::WindowToPreviousScreen,
        "switchToNextDesktop" => WindowsAction::NextDesktop,
        "switchToPreviousDesktop" => WindowsAction::PreviousDesktop,
        "showDesktop" => WindowsAction::ShowDesktop,
        "showOverview" => WindowsAction::Overview,
        "showAppLauncher" => WindowsAction::AppLauncher,
        "showClipboardHistory" => WindowsAction::ClipboardHistory,
        "turnOffScreen" => WindowsAction::ScreenOff,
        "lockSession" => WindowsAction::Lock,
        _ => return None,
    }))
}

/// The foreground window when it belongs to an application, not to the
/// desktop or taskbar: closing the desktop would open the shutdown dialog.
fn app_window() -> Result<HWND, String> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() || crate::platform::windows::is_shell_window(window) {
        return Err("No application window is focused".into());
    }
    Ok(window)
}

fn post_system_command(window: HWND, command: u32) -> Result<(), String> {
    unsafe {
        PostMessageW(
            Some(window),
            WM_SYSCOMMAND,
            WPARAM(command as usize),
            LPARAM(0),
        )
    }
    .map_err(|error| format!("Window command failed: {error}"))
}

fn system_command(command: u32) -> Result<(), String> {
    post_system_command(app_window()?, command)
}

fn toggle_keep_above() -> Result<(), String> {
    let window = app_window()?;
    let topmost = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
    // HWND_NOTOPMOST is (HWND)-2.
    let after = if topmost {
        HWND(-2isize as _)
    } else {
        HWND_TOPMOST
    };
    unsafe {
        SetWindowPos(
            window,
            Some(after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        )
    }
    .map_err(|error| format!("Keep above failed: {error}"))
}

/// Tolerance for rounding when comparing visible DWM frame bounds to the
/// monitor's work area.
const EDGE_SLACK: i32 = 8;

/// Visible frame bounds without DWM's invisible resize borders, falling back
/// to `GetWindowRect` if DWM is unavailable.
fn visible_window_rect(window: HWND, raw: RECT) -> RECT {
    const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: HWND,
            dwattribute: u32,
            pvattribute: *mut std::ffi::c_void,
            cbattribute: u32,
        ) -> i32;
    }
    let mut visible = RECT::default();
    let hr = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut visible as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
    };
    if hr == 0 && visible.right > visible.left && visible.bottom > visible.top {
        visible
    } else {
        raw
    }
}

/// The window's raw rectangle, visible DWM rectangle, monitor work area, and
/// monitor handle.
fn window_and_work_area(window: HWND) -> Result<(RECT, RECT, RECT, isize), String> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window, &mut rect) }
        .map_err(|error| format!("Window geometry failed: {error}"))?;
    let visible = visible_window_rect(window, rect);
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return Err("Monitor geometry failed".into());
    }
    Ok((rect, visible, info.rcWork, monitor.0 as isize))
}

#[derive(Clone, Copy)]
struct AxisRestore {
    hwnd: isize,
    monitor: isize,
    start: i32,
    end: i32,
}

/// Edges of windows stretched by [`toggle_maximize_axis`], keyed by window and
/// monitor handle so moving a window to another monitor never restores old
/// coordinates from the previous monitor.
static HORIZONTAL_RESTORE: std::sync::Mutex<Vec<AxisRestore>> = std::sync::Mutex::new(Vec::new());
static VERTICAL_RESTORE: std::sync::Mutex<Vec<AxisRestore>> = std::sync::Mutex::new(Vec::new());

/// Stretch the foreground window to the work area along one axis and remember
/// its previous edges on that monitor; a second run restores them, like the
/// KDE toggle. A maximized window (or one already spanning that axis without a
/// saved size on this monitor) is left alone instead of minimizing it.
fn toggle_maximize_axis(
    vertical: bool,
    store: &std::sync::Mutex<Vec<AxisRestore>>,
    label: &str,
) -> Result<(), String> {
    let window = app_window()?;
    let style = unsafe { GetWindowLongW(window, GWL_STYLE) } as u32;
    if unsafe { IsZoomed(window) }.as_bool()
        || unsafe { IsIconic(window) }.as_bool()
        || style & WS_THICKFRAME.0 == 0
    {
        return Ok(());
    }
    let (rect, visible, work, monitor) = window_and_work_area(window)?;
    let (raw_start, raw_end, vis_start, vis_end, work_start, work_end) = if vertical {
        (
            rect.top,
            rect.bottom,
            visible.top,
            visible.bottom,
            work.top,
            work.bottom,
        )
    } else {
        (
            rect.left,
            rect.right,
            visible.left,
            visible.right,
            work.left,
            work.right,
        )
    };
    let spans =
        (vis_start - work_start).abs() <= EDGE_SLACK && (vis_end - work_end).abs() <= EDGE_SLACK;
    let id = window.0 as isize;
    let previous = store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|entry| entry.hwnd == id && entry.monitor == monitor)
        .copied();
    let (start, end, restoring) = match previous {
        Some(entry) if spans => (entry.start, entry.end, true),
        _ if spans => return Ok(()),
        _ => {
            // Compensate by the window's actual DWM invisible frame borders
            // (0 for borderless windows, DPI-scaled for standard frames).
            let start_border = (vis_start - raw_start).max(0);
            let end_border = (raw_end - vis_end).max(0);
            (work_start - start_border, work_end + end_border, false)
        }
    };
    let (x, y, width, height) = if vertical {
        (rect.left, start, rect.right - rect.left, end - start)
    } else {
        (start, rect.top, end - start, rect.bottom - rect.top)
    };
    unsafe {
        SetWindowPos(
            window,
            None,
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
        )
    }
    .map_err(|error| format!("{label} failed: {error}"))?;
    let mut saved = store.lock().unwrap_or_else(|e| e.into_inner());
    saved.retain(|entry| entry.hwnd != id);
    if !restoring {
        // Keep the list small: handles of closed windows are reused.
        if saved.len() >= 32 {
            saved.remove(0);
        }
        saved.push(AxisRestore {
            hwnd: id,
            monitor,
            start: raw_start,
            end: raw_end,
        });
    }
    Ok(())
}

fn toggle_maximize_horizontal() -> Result<(), String> {
    toggle_maximize_axis(false, &HORIZONTAL_RESTORE, "Maximize horizontally")
}

fn toggle_maximize_vertical() -> Result<(), String> {
    toggle_maximize_axis(true, &VERTICAL_RESTORE, "Maximize vertically")
}

/// Minimize or restore every window through the Shell, the documented
/// counterpart of Win+D.
fn toggle_desktop() -> Result<(), String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows::Win32::UI::Shell::{IShellDispatch4, Shell};
    let error = |error: windows::core::Error| format!("Show desktop failed: {}", error.message());
    // An apartment this thread already has is fine too.
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let result =
        unsafe { CoCreateInstance::<_, IShellDispatch4>(&Shell, None, CLSCTX_INPROC_SERVER) }
            .and_then(|shell| unsafe { shell.ToggleDesktop() })
            .map_err(error);
    if initialized {
        unsafe { CoUninitialize() };
    }
    result
}

/// Delay before the display goes off, so releasing the bound key does not
/// wake it again at once.
const SCREEN_OFF_DELAY: std::time::Duration = std::time::Duration::from_millis(500);

fn turn_off_screen(generation: u64) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    // Stores `generation + 1` while a timer for that mapper generation is
    // pending, or `0` when idle. A mapper restart bumps `generation` so a
    // stale timer never blocks a new `turnOffScreen` press.
    static PENDING_GEN: AtomicU64 = AtomicU64::new(0);
    let token = generation.wrapping_add(1).max(1);
    if PENDING_GEN.swap(token, Ordering::AcqRel) == token {
        return Ok(());
    }
    let spawned = std::thread::Builder::new()
        .name("tecloid-screen-off".into())
        .spawn(move || {
            std::thread::sleep(SCREEN_OFF_DELAY);
            let _ = PENDING_GEN.compare_exchange(token, 0, Ordering::AcqRel, Ordering::Relaxed);
            if generation != super::system_generation() {
                return;
            }
            // Send to a single top-level window rather than HWND_BROADCAST so
            // every application does not process SC_MONITORPOWER independently.
            let target = {
                let shell = unsafe { GetShellWindow() };
                if !shell.is_invalid() {
                    shell
                } else {
                    unsafe { GetForegroundWindow() }
                }
            };
            if target.is_invalid() {
                report_failure("Screen off failed: no target window".into());
                return;
            }
            // 2 = the display is being shut off.
            let posted = unsafe {
                PostMessageW(
                    Some(target),
                    WM_SYSCOMMAND,
                    WPARAM(SC_MONITORPOWER as usize),
                    LPARAM(2),
                )
            };
            if let Err(error) = posted {
                report_failure(format!("Screen off failed: {error}"));
            }
        });
    if let Err(error) = spawned {
        let _ = PENDING_GEN.compare_exchange(token, 0, Ordering::AcqRel, Ordering::Relaxed);
        return Err(format!("Screen off failed: {error}"));
    }
    Ok(())
}

fn report_failure(error: String) {
    crate::events::emit(crate::events::CoreEvent::MapperActionFailed(error));
}

pub(super) fn run(action: WindowsAction, generation: u64) -> Result<(), String> {
    match action {
        WindowsAction::SwitchLayout(n) => crate::keyboard_layout::set(n - 1),
        WindowsAction::WindowClose => system_command(SC_CLOSE),
        WindowsAction::WindowMinimize => system_command(SC_MINIMIZE),
        WindowsAction::WindowMaximize => {
            let window = app_window()?;
            if unsafe { IsZoomed(window) }.as_bool() {
                post_system_command(window, SC_RESTORE)
            } else {
                post_system_command(window, SC_MAXIMIZE)
            }
        }
        WindowsAction::WindowMaximizeVertical => toggle_maximize_vertical(),
        WindowsAction::WindowMaximizeHorizontal => toggle_maximize_horizontal(),
        WindowsAction::WindowKeepAbove => toggle_keep_above(),
        WindowsAction::WindowToNextScreen => {
            app_window()?;
            super::input::shortcut(
                &[KeyCode::KEY_LEFTMETA, KeyCode::KEY_LEFTSHIFT],
                KeyCode::KEY_RIGHT,
            )
        }
        WindowsAction::WindowToPreviousScreen => {
            app_window()?;
            super::input::shortcut(
                &[KeyCode::KEY_LEFTMETA, KeyCode::KEY_LEFTSHIFT],
                KeyCode::KEY_LEFT,
            )
        }
        WindowsAction::NextDesktop => super::input::shortcut(
            &[KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTMETA],
            KeyCode::KEY_RIGHT,
        ),
        WindowsAction::PreviousDesktop => super::input::shortcut(
            &[KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTMETA],
            KeyCode::KEY_LEFT,
        ),
        WindowsAction::ShowDesktop => toggle_desktop(),
        WindowsAction::Lock => unsafe { windows::Win32::System::Shutdown::LockWorkStation() }
            .map_err(|error| format!("Lock failed: {error}")),
        WindowsAction::Overview => {
            super::input::shortcut(&[KeyCode::KEY_LEFTMETA], KeyCode::KEY_TAB)
        }
        WindowsAction::AppLauncher => {
            super::input::shortcut(&[KeyCode::KEY_LEFTCTRL], KeyCode::KEY_ESC)
        }
        WindowsAction::ClipboardHistory => {
            super::input::shortcut(&[KeyCode::KEY_LEFTMETA], KeyCode::KEY_V)
        }
        WindowsAction::ScreenOff => turn_off_screen(generation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_every_plain_action_except_virtual_desktop_moves_and_vertical_tiling() {
        for id in crate::config::actions::PLAIN_SYSTEM_ACTIONS {
            assert_eq!(
                resolve(id).is_some(),
                !matches!(
                    id,
                    "moveWindowToNextDesktop"
                        | "moveWindowToPreviousDesktop"
                        | "tileWindowTop"
                        | "tileWindowBottom"
                ),
                "{id}"
            );
        }
        assert!(matches!(
            resolve("switchToKeyboardLayout999"),
            Some(SystemAction::Windows(WindowsAction::SwitchLayout(999)))
        ));
        assert!(matches!(
            resolve("activateTaskManagerEntry10"),
            Some(SystemAction::Keys(_))
        ));
        assert!(resolve("activateTaskManagerEntry11").is_none());
        for id in [
            "switchToKeyboardLayout0",
            "switchToKeyboardLayout1000",
            "switchToDesktop1",
            "moveWindowToDesktop2",
        ] {
            assert!(resolve(id).is_none(), "{id}");
        }
    }
}
