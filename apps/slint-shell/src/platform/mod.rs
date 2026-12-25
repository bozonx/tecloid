//! Native adapters behind one interface per concern: popup backend,
//! window activation, tray and returning input to the previously focused
//! application.
//!
//! Linux keeps the ksni/Wayland implementations; Windows and macOS use the
//! portable `tray-icon` / native input adapters.

mod file_dialog;
mod icon;
pub use file_dialog::{pick_export_keymap, pick_import_keymap};
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(not(target_os = "linux"))]
mod portable;
#[cfg(not(target_os = "linux"))]
pub use portable::*;

/// Popup backend requested with `TECLOID_POPUPS`; unset means winit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupMode {
    Winit,
    /// Spell when the compositor supports layer-shell, winit otherwise.
    Auto,
    Spell,
}

impl PopupMode {
    pub fn from_env() -> Result<Self, String> {
        match std::env::var(crate::env::POPUPS).as_deref() {
            Err(_) | Ok("winit") => Ok(Self::Winit),
            Ok("auto") => Ok(Self::Auto),
            Ok("spell") => Ok(Self::Spell),
            Ok(_) => Err(format!(
                "{} must be winit, auto or spell",
                crate::env::POPUPS
            )),
        }
    }
}
