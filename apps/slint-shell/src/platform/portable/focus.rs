//! Window activation and popup positioning on Windows and macOS.

use slint::winit_030::winit;

#[cfg(target_os = "windows")]
fn pointer_position() -> Option<(i32, i32)> {
    use windows::Win32::{Foundation::POINT, UI::WindowsAndMessaging::GetCursorPos};

    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }
        .ok()
        .map(|()| (point.x, point.y))
}

#[cfg(not(target_os = "windows"))]
fn pointer_position() -> Option<(i32, i32)> {
    None
}

pub fn center_popup(window: &winit::window::Window) -> Result<(), String> {
    let monitor = pointer_position()
        .and_then(|(x, y)| {
            window.available_monitors().find(|monitor| {
                let origin = monitor.position();
                let size = monitor.size();
                (0..i64::from(size.width)).contains(&(i64::from(x) - i64::from(origin.x)))
                    && (0..i64::from(size.height)).contains(&(i64::from(y) - i64::from(origin.y)))
            })
        })
        .or_else(|| window.primary_monitor())
        .or_else(|| window.current_monitor())
        .ok_or("no monitor for the popup")?;
    let origin = monitor.position();
    let screen = monitor.size();
    let popup = window.outer_size();
    window.set_outer_position(winit::dpi::PhysicalPosition::new(
        origin.x + (screen.width.saturating_sub(popup.width) / 2) as i32,
        origin.y + (screen.height.saturating_sub(popup.height) / 2) as i32,
    ));
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn reveal_tray_settings(window: &winit::window::Window) -> Result<bool, String> {
    use windows::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{IsIconic, SW_RESTORE, ShowWindow},
    };

    let handle = crate::text_editing::native_window_handle(window)
        .ok_or("window does not have a Win32 handle")?;
    let hwnd = HWND(handle as _);
    if unsafe { IsIconic(hwnd) }.as_bool() {
        let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    } else if tecloid_core::platform::tray_window_was_active(handle) {
        return Ok(false);
    }
    tecloid_core::platform::activate_window(handle)?;
    Ok(true)
}

#[derive(Default)]
pub struct Activation;

impl Activation {
    pub fn activate(
        &mut self,
        window: &winit::window::Window,
        _: Option<&str>,
        _: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(target_os = "windows")]
        {
            let hwnd = crate::text_editing::native_window_handle(window)
                .ok_or("window does not have a Win32 handle")?;
            tecloid_core::platform::activate_window(hwnd)?;
        }
        #[cfg(target_os = "macos")]
        window.focus_window();
        Ok(())
    }
}
