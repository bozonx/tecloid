//! Availability of the optional mouse, independent of keyboard interception.

#[cfg(any(target_os = "linux", test))]
use std::io::ErrorKind;
#[cfg(target_os = "linux")]
use std::sync::{Arc, Mutex};

/// State of the selected mouse. A failed mouse never stops keyboard mapping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouseStatus {
    #[default]
    NotSelected,
    Ready,
    Connected,
    Missing,
    AccessDenied,
    DeviceChanged,
    /// Not a mouse or touchpad (a keyboard, touchscreen, pen tablet or
    /// controller). A node the keyboard role accepts never fits here, so
    /// the keyboard's own node is reported this way too.
    Unsupported,
    Unavailable,
}

impl MouseStatus {
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn from_error(error: &std::io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::Missing,
            ErrorKind::PermissionDenied => Self::AccessDenied,
            _ => Self::Unavailable,
        }
    }
}

/// Check the selected mouse without grabbing it. On Linux it is described
/// from sysfs and not opened, so the check never wakes or blocks on the
/// device; it may run on the UI thread. An id of another system names no
/// mouse here.
pub fn probe(path: Option<&str>) -> MouseStatus {
    use crate::config::model::{DeviceRole, local_device_id};
    let Some(path) = path.filter(|path| local_device_id(path, DeviceRole::Mouse)) else {
        return MouseStatus::NotSelected;
    };
    #[cfg(target_os = "linux")]
    {
        let Some(resolved) = super::linux::devices::resolve_device_path(path) else {
            return MouseStatus::Missing;
        };
        let node = resolved.as_path();
        if !node.exists() {
            return MouseStatus::Missing;
        }
        let fits = match super::linux::capabilities::of_path(node) {
            Ok(capabilities) => capabilities.mouse().is_ok(),
            // No sysfs entry (a sandbox, or not an input node): ask the device.
            Err(_) => match evdev::Device::open(node) {
                Ok(device) => super::linux::validate_mouse_capabilities(&device).is_ok(),
                Err(error) => return MouseStatus::from_error(&error),
            },
        };
        if !fits {
            return MouseStatus::Unsupported;
        }
        match super::linux::readable(node) {
            Ok(()) => MouseStatus::Ready,
            Err(error) => MouseStatus::from_error(&error),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        // The Windows hooks take every mouse of the session; nothing to check.
        let _ = path;
        if super::runtime::SUPPORTED {
            MouseStatus::Ready
        } else {
            MouseStatus::NotSelected
        }
    }
}

#[cfg(target_os = "linux")]
#[derive(Clone, Default)]
pub(crate) struct Monitor(Arc<Mutex<MouseStatus>>);

#[cfg(target_os = "linux")]
impl Monitor {
    pub fn get(&self) -> MouseStatus {
        *self.0.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn set(&self, status: MouseStatus) {
        self.set_with(status, || {
            crate::events::bus().emit(crate::CoreEvent::MapperDeviceChanged)
        });
    }

    fn set_with(&self, status: MouseStatus, changed: impl FnOnce()) {
        let mut current = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if *current == status {
            return;
        }
        *current = status;
        drop(current);
        changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_errors_are_typed_and_missing_paths_are_reported() {
        assert_eq!(
            MouseStatus::from_error(&ErrorKind::PermissionDenied.into()),
            MouseStatus::AccessDenied
        );
        assert_eq!(
            MouseStatus::from_error(&ErrorKind::Other.into()),
            MouseStatus::Unavailable
        );
        assert_eq!(probe(None), MouseStatus::NotSelected);
        assert_eq!(probe(Some("")), MouseStatus::NotSelected);
        #[cfg(target_os = "linux")]
        {
            // Another system's id is no mouse here, not a missing one.
            assert_eq!(probe(Some("windows:mouse")), MouseStatus::NotSelected);
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("mouse");
            assert_eq!(probe(path.to_str()), MouseStatus::Missing);
            // A readable file that is no input device cannot be the mouse.
            std::fs::write(&path, "").unwrap();
            assert_eq!(probe(path.to_str()), MouseStatus::Unavailable);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn repeated_failures_do_not_flood_events_and_recovery_is_announced() {
        let monitor = Monitor::default();
        let shared = monitor.clone();
        let count = std::cell::Cell::new(0);
        for status in [
            MouseStatus::Missing,
            MouseStatus::Missing,
            MouseStatus::AccessDenied,
            MouseStatus::Connected,
            MouseStatus::Connected,
            MouseStatus::Missing,
        ] {
            monitor.set_with(status, || {
                assert_eq!(shared.get(), status);
                count.set(count.get() + 1);
            });
        }
        assert_eq!(count.get(), 4);
        assert_eq!(monitor.get(), MouseStatus::Missing);
    }
}
