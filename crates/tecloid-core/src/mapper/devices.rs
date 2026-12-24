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

/// Stable identity of a Linux input node when udev provides neither `by-id`
/// nor `by-path` (notably Bluetooth HID devices).
///
/// Format: `evdev:<bustype>:<vendor>:<product>/<uniq>/<name>`, where the
/// three 16-bit ids are 4-digit lowercase hex and `<uniq>` / `<name>`
/// percent-encode `%`, `/` and control characters so every field round-trips
/// losslessly while staying readable in config files and the UI.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EvdevId {
    pub bustype: u16,
    pub vendor: u16,
    pub product: u16,
    pub uniq: String,
    pub name: String,
}

impl EvdevId {
    const PREFIX: &'static str = "evdev:";

    pub fn parse(id: &str) -> Option<Self> {
        let rest = id.strip_prefix(Self::PREFIX)?;
        let (ids, rest) = rest.split_once('/')?;
        let (uniq, name) = rest.split_once('/')?;
        if name.contains('/') {
            return None;
        }
        let mut parts = ids.split(':');
        let bustype = parse_hex_u16(parts.next()?)?;
        let vendor = parse_hex_u16(parts.next()?)?;
        let product = parse_hex_u16(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        let uniq = decode_component(uniq)?;
        let name = decode_component(name)?;
        if uniq.is_empty() && name.is_empty() {
            return None;
        }
        Some(Self {
            bustype,
            vendor,
            product,
            uniq,
            name,
        })
    }

    pub fn bus_label(&self) -> Option<&'static str> {
        match self.bustype {
            0x0003 => Some("usb"),
            0x0005 => Some("bluetooth"),
            0x0011 => Some("i8042"),
            0x0018 => Some("i2c"),
            0x0019 => Some("host"),
            0x001c => Some("spi"),
            _ => None,
        }
    }
}

impl std::fmt::Display for EvdevId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{:04x}:{:04x}:{:04x}/{}/{}",
            Self::PREFIX,
            self.bustype,
            self.vendor,
            self.product,
            encode_component(&self.uniq),
            encode_component(&self.name),
        )
    }
}

/// Whether `id` is a well-formed `evdev:` hardware device identifier.
pub fn is_evdev_id(id: &str) -> bool {
    EvdevId::parse(id).is_some()
}

fn parse_hex_u16(s: &str) -> Option<u16> {
    (s.len() == 4 && s.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| u16::from_str_radix(s, 16).ok())
        .flatten()
}

fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch == '%' || ch == '/' || ch.is_control() {
            use std::fmt::Write;
            let mut buf = [0u8; 4];
            for byte in ch.encode_utf8(&mut buf).bytes() {
                let _ = write!(out, "%{byte:02X}");
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn decode_component(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            out.push(((hi << 4) | lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Whether two device ids open the same device: equal, symlinks such as
/// `/dev/input/by-id/…` resolving to the same `/dev/input/eventN`, or a
/// stable `evdev:` id matching that event node.
pub fn same_device(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    match (EvdevId::parse(a), EvdevId::parse(b)) {
        (Some(_), Some(_)) => false,
        #[cfg(target_os = "linux")]
        (Some(id), None) => {
            super::linux::devices::path_matches_evdev_id(std::path::Path::new(b), &id)
        }
        #[cfg(target_os = "linux")]
        (None, Some(id)) => {
            super::linux::devices::path_matches_evdev_id(std::path::Path::new(a), &id)
        }
        #[cfg(not(target_os = "linux"))]
        (Some(_), None) | (None, Some(_)) => false,
        (None, None) => matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        ),
    }
}

const INPUT_PREFIX: &str = "/dev/input/";
/// Longest path [`short_path`] returns in a row; longer ones keep their distinctive end.
pub const MAX_DETAIL_CHARS: usize = 60;

/// Device name, or one read from its `evdev:` id or `by-id` link when the kernel gives none.
pub fn label(name: &str, path: &str) -> String {
    let name = name.trim();
    if !name.is_empty() && name != "(unknown)" {
        return name.to_owned();
    }
    if let Some(evdev) = EvdevId::parse(path)
        && !evdev.name.is_empty()
    {
        return evdev.name;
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
    if let Some(evdev) = EvdevId::parse(path) {
        let bus = evdev
            .bus_label()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{:04x}", evdev.bustype));
        let rest = if !evdev.uniq.is_empty() {
            format!("evdev · {bus} · {}", evdev.uniq)
        } else {
            format!("evdev · {bus} · {:04x}:{:04x}", evdev.vendor, evdev.product)
        };
        return truncate_left(rest);
    }
    let Some(rest) = path.strip_prefix(INPUT_PREFIX) else {
        return path.to_owned();
    };
    let rest = strip_event_suffix(rest);
    let rest = match rest.split_once('/') {
        Some((dir, link)) => format!("{dir} · {link}"),
        None => rest.to_owned(),
    };
    truncate_left(rest)
}

fn truncate_left(rest: String) -> String {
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

        let bt = "evdev:0005:05ac:022c/aa:bb:cc:dd:ee:ff/Bluetooth 3.0 Keyboard";
        assert_eq!(label("", bt), "Bluetooth 3.0 Keyboard");
        assert_eq!(short_path(bt), "evdev · bluetooth · aa:bb:cc:dd:ee:ff");

        let bt_no_uniq = "evdev:0005:05ac:022c//Bluetooth 3.0 Keyboard";
        assert_eq!(label("", bt_no_uniq), "Bluetooth 3.0 Keyboard");
        assert_eq!(short_path(bt_no_uniq), "evdev · bluetooth · 05ac:022c");
    }

    #[test]
    fn evdev_ids_round_trip_and_validate() {
        let id = EvdevId {
            bustype: 0x0005,
            vendor: 0x05ac,
            product: 0x022c,
            uniq: "aa:bb:cc:dd:ee:ff".into(),
            name: "BT / 100% Клава".into(),
        };
        let encoded = id.to_string();
        assert_eq!(
            encoded,
            "evdev:0005:05ac:022c/aa:bb:cc:dd:ee:ff/BT %2F 100%25 Клава"
        );
        assert!(crate::config::model::valid_device_id(&encoded));
        assert_eq!(EvdevId::parse(&encoded), Some(id));
        assert!(is_evdev_id(&encoded));

        // Malformed or empty ids are rejected.
        for bad in [
            "evdev:",
            "evdev:0005:05ac:022c//",
            "evdev:005:05ac:022c/aa/Name",
            "evdev:0005:05ac:022c/aa/a/b",
            "evdev:0005:05ac:022c/aa/%ZZ",
            "evdev:0005:05ac/aa/Name",
            "/dev/input/event25",
        ] {
            assert_eq!(EvdevId::parse(bad), None, "{bad}");
        }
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
