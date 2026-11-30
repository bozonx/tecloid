//! Input device descriptions shared by the backends and the device pickers.

use serde::Serialize;

/// Why the mapper cannot use an input device in a role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RoleIssue {
    /// No key to remap: a lid switch, a speaker, a jack sensor.
    NoKeys,
    /// Reports pointer movement or mouse or controller buttons, which the
    /// keyboard grab would block.
    PointerInput,
    /// Not a relative pointer or touchpad: a keyboard interface, a
    /// touchscreen, a pen tablet or a game controller.
    NotPointer,
}

/// Sysfs topology and HID identity used to display related input nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalGroup {
    pub id: String,
    pub label: String,
    /// A nonempty hardware identity allows selecting sibling nodes together.
    pub select_together: bool,
}

/// What to check when a Linux event node denies access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessHint {
    InstallRules,
    CheckSession,
    OutsideRules,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct InputDevice {
    pub path: String,
    pub name: String,
    /// Suggested as a keyboard: it can be one and has letter keys.
    pub is_keyboard: bool,
    /// Suggested as a mouse: it can be one and has left and right buttons.
    pub is_mouse: bool,
    /// Created by software (uinput) rather than attached hardware.
    pub is_virtual: bool,
    /// Why the mapper cannot run it as the keyboard; `None` when it can.
    pub keyboard_issue: Option<RoleIssue>,
    /// Why the mapper cannot run it as the mouse; `None` when it can.
    pub mouse_issue: Option<RoleIssue>,
    /// Exists, but this user may not open it.
    pub access_denied: bool,
    #[serde(skip)]
    pub access_hint: Option<AccessHint>,
    #[serde(skip)]
    pub hid_keyboard: bool,
    #[serde(skip)]
    pub physical_group: Option<PhysicalGroup>,
    #[serde(skip)]
    pub is_touchpad: bool,
    #[serde(skip)]
    pub has_typing_keys: bool,
}

/// An input device that exists but could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableDevice {
    pub path: String,
    /// Technical reason, for logs.
    pub error: String,
    /// Opening was refused for lack of permissions.
    pub denied: bool,
}

/// Result of device discovery: the devices that could be described, denied
/// ones included, together with those that could not, so a partial failure
/// is not mistaken for an absent device.
#[derive(Debug, Clone, Default)]
pub struct DeviceDiscovery {
    pub devices: Vec<InputDevice>,
    pub unavailable: Vec<UnavailableDevice>,
}

impl DeviceDiscovery {
    /// Whether some device cannot be opened because access to it was denied.
    pub fn access_denied(&self) -> bool {
        self.devices.iter().any(|device| device.access_denied)
            || self.unavailable.iter().any(|device| device.denied)
    }
}

/// Whether two device paths open the same device: equal, or symlinks such
/// as `/dev/input/by-id/…` resolving to the same `/dev/input/eventN`.
pub fn same_device(a: &str, b: &str) -> bool {
    a == b
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        )
}

const INPUT_PREFIX: &str = "/dev/input/";
/// Longest path [`short_path`] returns in a row; longer ones keep their distinctive end.
pub const MAX_DETAIL_CHARS: usize = 60;

/// Device name, or one read from its `by-id` link when the kernel gives none.
pub fn label(name: &str, path: &str) -> String {
    let name = name.trim();
    if !name.is_empty() && name != "(unknown)" {
        return name.to_owned();
    }
    path.strip_prefix("/dev/input/by-id/")
        .map(|link| {
            let link = strip_event_suffix(link);
            let link = ["usb-", "bluetooth-", "i2c-", "serio-", "platform-"]
                .iter()
                .find_map(|bus| link.strip_prefix(bus))
                .unwrap_or(link);
            let link = link.split(':').next().unwrap_or(link);
            let link = match link.rsplit_once("-if") {
                Some((head, tail))
                    if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) =>
                {
                    head
                }
                _ => link,
            };
            link.replace('_', " ").trim().to_owned()
        })
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| short_path(path))
}

/// Path without the shared `/dev/input/` prefix and udev's `-event-*`
/// suffix, cut from the left when still too long.
pub fn short_path(path: &str) -> String {
    let Some(rest) = path.strip_prefix(INPUT_PREFIX) else {
        return path.to_owned();
    };
    let rest = strip_event_suffix(rest);
    let rest = match rest.split_once('/') {
        Some((dir, link)) => format!("{dir} · {link}"),
        None => rest.to_owned(),
    };
    let count = rest.chars().count();
    if count <= MAX_DETAIL_CHARS {
        return rest;
    }
    let tail: String = rest.chars().skip(count - (MAX_DETAIL_CHARS - 1)).collect();
    format!("…{tail}")
}

fn strip_event_suffix(link: &str) -> &str {
    match link.rfind("-event") {
        Some(at) if !link[at + 6..].contains(['/', '.']) && at > 0 => &link[..at],
        _ => link,
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn device_rows_show_readable_names_and_short_paths() {
        let sofle = "/dev/input/by-id/usb-MTKB_W-SOFLE_vial:f64c2b3c-event-kbd";
        assert_eq!(label("", sofle), "MTKB W-SOFLE vial");
        assert_eq!(label("(unknown)", sofle), "MTKB W-SOFLE vial");
        assert_eq!(label("Logitech", sofle), "Logitech");
        assert_eq!(
            label(
                "",
                "/dev/input/by-id/usb-Logitech_USB_Receiver-if02-event-mouse"
            ),
            "Logitech USB Receiver"
        );
        assert_eq!(short_path(sofle), "by-id · usb-MTKB_W-SOFLE_vial:f64c2b3c");
        assert_eq!(short_path("/dev/input/event18"), "event18");
        assert_eq!(label("", "/dev/input/event18"), "event18");
        assert_eq!(short_path("windows:keyboard"), "windows:keyboard");
        let long = short_path(
            "/dev/input/by-path/pci-0000:00:14.3-platform-PNP0C0D:00-very-long-name-for-a-device-event",
        );
        assert!(long.starts_with('…') && long.ends_with("long-name-for-a-device"));
        assert_eq!(long.chars().count(), MAX_DETAIL_CHARS);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::same_device;
    use std::os::unix::fs::symlink;

    #[test]
    fn symlinks_to_one_event_device_are_the_same_device() {
        let temp = tempfile::tempdir().unwrap();
        let path = |name: &str| temp.path().join(name).to_string_lossy().into_owned();
        std::fs::write(temp.path().join("event3"), "").unwrap();
        std::fs::write(temp.path().join("event4"), "").unwrap();
        symlink("event3", temp.path().join("usb-Kbd-event-kbd")).unwrap();

        assert!(same_device(&path("event3"), &path("usb-Kbd-event-kbd")));
        assert!(!same_device(&path("event4"), &path("usb-Kbd-event-kbd")));
        // Missing paths match only themselves.
        assert!(same_device(&path("gone"), &path("gone")));
        assert!(!same_device(&path("gone"), &path("event3")));
    }
}
