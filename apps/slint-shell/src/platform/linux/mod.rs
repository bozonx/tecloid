//! Linux platform adapters: ksni tray, Wayland activation and input return.

pub mod backend;
pub mod focus;
#[cfg(feature = "probes")]
pub mod return_input;
pub mod tray;
