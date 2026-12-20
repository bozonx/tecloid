//! Passive Slint overlays on the monitor of the foreground application.

use crate::{
    layer_hint_model::LayerHint,
    ui::{LayerHintPopup, Message, OsdPopup, Theme},
};
use slint::{
    ComponentHandle, PhysicalPosition, PhysicalSize, Timer, TimerMode, Window,
    winit_030::{
        WinitWindowAccessor,
        winit::{
            dpi::LogicalSize,
            platform::windows::MonitorHandleExtWindows,
            raw_window_handle::{HasWindowHandle, RawWindowHandle},
        },
    },
};
use std::time::Duration;
use windows::Win32::{
    Foundation::{COLORREF, HWND, POINT},
    Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, MonitorFromWindow,
    },
    UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, LWA_ALPHA,
        SetLayeredWindowAttributes, SetWindowLongPtrW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    },
};

pub(super) struct Osd {
    popup: OsdPopup,
    expiry: Timer,
}

impl Osd {
    pub(super) fn new() -> Result<Self, slint::PlatformError> {
        let popup = OsdPopup::new()?;
        popup.window();
        Ok(Self {
            popup,
            expiry: Timer::default(),
        })
    }

    pub(super) fn theme(&self) -> Theme<'_> {
        self.popup.global()
    }

    pub(super) fn show(&self, message: Message) -> Result<(), String> {
        self.popup.set_message(message);
        show_at_bottom(self.popup.window(), LogicalSize::new(600., 80.))?;

        let popup = self.popup.as_weak();
        self.expiry
            .start(TimerMode::SingleShot, Duration::from_secs(2), move || {
                if let Some(popup) = popup.upgrade()
                    && let Err(error) = popup.hide()
                {
                    log::warn!("[osd] {error}");
                }
            });
        Ok(())
    }
}

pub(super) fn show_layer_hint(
    popup: &LayerHintPopup,
    hint: Option<&LayerHint>,
) -> Result<(), String> {
    let Some(hint) = hint else {
        return popup.hide().map_err(|error| error.to_string());
    };
    popup.set_name(hint.name.as_str().into());
    popup.set_left_cells(hint.left_cells());
    popup.set_right_cells(hint.right_cells());
    if !popup.window().is_visible() {
        show_at_bottom(popup.window(), LogicalSize::new(1290., 480.))?;
    }
    Ok(())
}

fn show_at_bottom(window: &Window, size: LogicalSize<f64>) -> Result<(), String> {
    let foreground = unsafe { GetForegroundWindow() };
    let monitor = if foreground.is_invalid() {
        let mut cursor = POINT::default();
        let _ = unsafe { GetCursorPos(&mut cursor) };
        unsafe { MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST) }
    } else {
        unsafe { MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST) }
    };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return Err("could not read the overlay monitor's work area".into());
    }

    let scale = window
        .with_winit_window(|native| {
            native
                .set_cursor_hittest(false)
                .map_err(|error| error.to_string())?;
            // Winit enables WS_EX_LAYERED for click-through. Windows requires
            // an alpha value before it will draw that layered window.
            let handle = native.window_handle().map_err(|error| error.to_string())?;
            let RawWindowHandle::Win32(handle) = handle.as_raw() else {
                return Err("overlay does not have a Win32 window handle".to_owned());
            };
            let hwnd = HWND(handle.hwnd.get() as _);
            // Keep passive overlays from stealing foreground focus or appearing
            // in the taskbar/Alt+Tab when shown.
            let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
            let desired = ex_style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize;
            if desired != ex_style {
                unsafe { SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired) };
            }
            unsafe { SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA) }
                .map_err(|error| error.to_string())?;
            Ok(native
                .available_monitors()
                .find(|candidate| candidate.hmonitor() == monitor.0 as isize)
                .map_or_else(|| native.scale_factor(), |monitor| monitor.scale_factor()))
        })
        .ok_or_else(|| "overlay window is not ready".to_owned())??;
    let work = info.rcWork;
    let work_width = (work.right - work.left).max(1);
    let work_height = (work.bottom - work.top).max(1);
    let margin = (24. * scale).round() as i32;
    let size = size.to_physical::<i32>(scale);
    let width = size.width.clamp(1, work_width);
    let height = size.height.clamp(1, (work_height - margin).max(1));
    let x = work.left + (work_width - width) / 2;
    let y = (work.bottom - height - margin).max(work.top);

    window.set_position(PhysicalPosition::new(x, y));
    window.set_size(PhysicalSize::new(width as u32, height as u32));
    window.show().map_err(|error| error.to_string())
}
