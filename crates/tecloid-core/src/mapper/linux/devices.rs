//! Enumeration of Linux input devices (keyboards, mice) with stable
//! `/dev/input/by-id` paths.

use super::capabilities::Capabilities;
use super::{VIRTUAL_DEVICE_NAME, VIRTUAL_POINTER_NAME};
use crate::mapper::InputDevice;
use crate::mapper::devices::{
    AccessHint, DeviceDiscovery, EvdevId, PhysicalGroup, UnavailableDevice,
};
use crate::platform::INPUT_DIR;
use evdev::Device;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// udev symlinks to event devices, preferred in this order. Their names
/// survive reboots and replugging, unlike `eventN`.
const STABLE_DIRS: [&str; 2] = [BY_ID_DIR, "/dev/input/by-path"];
/// Links named after the device itself, so they follow it to another port.
pub(super) const BY_ID_DIR: &str = "/dev/input/by-id";

/// Stable symlink for each `/dev/input/eventN` that has one.
fn stable_paths() -> HashMap<PathBuf, PathBuf> {
    stable_paths_in(STABLE_DIRS.map(Path::new))
}

/// Stable symlinks found in `dirs`; an earlier directory wins, and within
/// one directory the first name in sort order.
fn stable_paths_in<'a>(dirs: impl IntoIterator<Item = &'a Path>) -> HashMap<PathBuf, PathBuf> {
    let mut out = HashMap::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut links: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        links.sort();
        for link in links {
            if let Ok(target) = std::fs::canonicalize(&link) {
                out.entry(target).or_insert(link);
            }
        }
    }
    out
}

/// Stable udev symlink for `event` when one exists.
fn stable_symlink(event: &Path, stable: &HashMap<PathBuf, PathBuf>) -> Option<String> {
    std::fs::canonicalize(event)
        .ok()
        .and_then(|target| stable.get(&target))
        .map(|link| link.to_string_lossy().into_owned())
}

/// Path to store for `event`: its stable symlink when udev provides one.
fn stable_path(event: &Path, stable: &HashMap<PathBuf, PathBuf>) -> String {
    stable_symlink(event, stable).unwrap_or_else(|| event.to_string_lossy().into_owned())
}

fn evdev_id_from_sysfs(device: &Path) -> Option<EvdevId> {
    let text = |name: &str| {
        std::fs::read_to_string(device.join(name))
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    };
    let bustype = u16::from_str_radix(&text("id/bustype"), 16).ok()?;
    if bustype == evdev::BusType::BUS_VIRTUAL.0 {
        return None;
    }
    let vendor = u16::from_str_radix(&text("id/vendor"), 16).ok()?;
    let product = u16::from_str_radix(&text("id/product"), 16).ok()?;
    let uniq = text("uniq");
    let name = text("name");
    if uniq.is_empty() && name.is_empty() {
        return None;
    }
    Some(EvdevId {
        bustype,
        vendor,
        product,
        uniq,
        name,
    })
}

/// Whether `path` (an `/dev/input/eventN` node or symlink to one) currently
/// exposes sysfs hardware attributes matching `id`.
pub(crate) fn path_matches_evdev_id(path: &Path, id: &EvdevId) -> bool {
    super::capabilities::sysfs_device(path)
        .and_then(|device| evdev_id_from_sysfs(&device))
        .is_some_and(|found| found == *id)
}

/// Resolve a stored Linux device id to an openable filesystem path.
/// Absolute paths are returned as-is; `evdev:` ids are matched against
/// `/dev/input/event*` via sysfs without opening any device node.
pub(crate) fn resolve_device_path(id: &str) -> Option<PathBuf> {
    let Some(evdev_id) = EvdevId::parse(id) else {
        return Some(PathBuf::from(id));
    };
    event_paths(Path::new(INPUT_DIR))
        .ok()?
        .into_iter()
        .find(|path| path_matches_evdev_id(path, &evdev_id))
}

/// Group direct USB devices by their nearest USB device ancestor, retaining
/// a nonempty HID identity when a transport exposes one. Receivers without
/// per-device identity are expandable but cannot be selected in bulk.
fn physical_group(path: &Path, name: &str) -> Option<PhysicalGroup> {
    let input = std::fs::canonicalize(super::capabilities::sysfs_device(path)?).ok()?;
    physical_group_at(&input, name)
}

fn physical_group_at(input: &Path, name: &str) -> Option<PhysicalGroup> {
    let uniq = std::fs::read_to_string(input.join("uniq")).unwrap_or_default();
    let uniq = uniq.trim();
    if let Some(usb) = input
        .ancestors()
        .find(|parent| parent.join("idVendor").is_file() && parent.join("idProduct").is_file())
    {
        let label = std::fs::read_to_string(usb.join("product")).unwrap_or_default();
        let label = label.trim();
        return Some(PhysicalGroup {
            id: format!("{}/{uniq}", usb.display()),
            label: if label.is_empty() { name } else { label }.into(),
            select_together: !uniq.is_empty(),
        });
    }
    if !uniq.is_empty() {
        // Include the HID bus and product to scope hardware serials that may
        // be reused across different protocols or models.
        let ids = ["bustype", "vendor", "product"].map(|field| {
            std::fs::read_to_string(input.join("id").join(field))
                .unwrap_or_default()
                .trim()
                .to_owned()
        });
        return Some(PhysicalGroup {
            id: format!("{}/{}/{}/{uniq}", ids[0], ids[1], ids[2]),
            label: name.into(),
            select_together: true,
        });
    }
    None
}

/// What discovery needs from an event device.
struct ProbedDevice {
    name: String,
    capabilities: Capabilities,
    bus_virtual: bool,
    has_physical_path: bool,
    /// One of the mapper's own output devices.
    mapper_output: bool,
    /// This user may not open it.
    access_denied: bool,
    access_hint: Option<AccessHint>,
    hid_keyboard: bool,
    hardware_id: Option<EvdevId>,
}

/// Describe the node at `path` from sysfs, without opening it: opening runs
/// the driver's open hook, which can wake a suspended device or, with a
/// broken driver, block. The node is opened only where sysfs is missing.
fn probe(path: &Path) -> std::io::Result<ProbedDevice> {
    match probe_sysfs(path) {
        Ok(device) => Ok(device),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && !path.exists() => Err(error),
        Err(error) => {
            log::debug!("[mapper]   {}: sysfs: {error}; opening", path.display());
            probe_open(path)
        }
    }
}

fn probe_sysfs(path: &Path) -> std::io::Result<ProbedDevice> {
    let device = super::capabilities::sysfs_device(path)
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    let capabilities = Capabilities::from_sysfs(&device)?;
    let text = |name: &str| {
        std::fs::read_to_string(device.join(name))
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    };
    let name = Some(text("name"))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "(unknown)".into());
    let bus = u16::from_str_radix(&text("id/bustype"), 16).ok();
    let access_denied = match readable(path) {
        Ok(()) => false,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => true,
        Err(error) => return Err(error),
    };
    let hid = has_hid_parent(&device);
    let hid_keyboard = hid && capabilities.keyboard().is_ok();
    let access_hint = access_denied.then(|| access_hint(path, hid)).flatten();
    Ok(ProbedDevice {
        mapper_output: is_mapper_output(path, &name),
        name,
        capabilities,
        bus_virtual: bus == Some(evdev::BusType::BUS_VIRTUAL.0),
        has_physical_path: !text("phys").is_empty(),
        access_denied,
        access_hint,
        hid_keyboard,
        hardware_id: evdev_id_from_sysfs(&device),
    })
}

fn probe_open(path: &Path) -> std::io::Result<ProbedDevice> {
    let dev = Device::open(path)?;
    let raw_name = dev.name().unwrap_or("").trim().to_owned();
    let name = if raw_name.is_empty() {
        "(unknown)".to_string()
    } else {
        raw_name.clone()
    };
    let id = dev.input_id();
    let bus_virtual = id.bus_type() == evdev::BusType::BUS_VIRTUAL;
    let uniq = dev.unique_name().unwrap_or("").trim().to_owned();
    let hardware_id =
        (!bus_virtual && (!uniq.is_empty() || !raw_name.is_empty())).then_some(EvdevId {
            bustype: id.bus_type().0,
            vendor: id.vendor(),
            product: id.product(),
            uniq,
            name: raw_name,
        });
    Ok(ProbedDevice {
        mapper_output: is_mapper_output(path, &name),
        name,
        capabilities: Capabilities::of(&dev),
        bus_virtual,
        has_physical_path: dev.physical_path().is_some_and(|path| !path.is_empty()),
        access_denied: false,
        access_hint: None,
        hid_keyboard: false,
        hardware_id,
    })
}

fn has_hid_parent(device: &Path) -> bool {
    let Ok(device) = std::fs::canonicalize(device) else {
        return false;
    };
    device.ancestors().any(|parent| {
        std::fs::read_link(parent.join("subsystem"))
            .is_ok_and(|link| link.file_name().is_some_and(|name| name == "hid"))
    })
}

fn access_hint(path: &Path, hid: bool) -> Option<AccessHint> {
    // Query the udev database without opening the input node.
    let output = std::process::Command::new("udevadm")
        .args(["info", "--query=property", "--name"])
        .arg(path)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(classify_access(
        &String::from_utf8_lossy(&output.stdout),
        hid,
    ))
}

pub(crate) fn expects_access(path: &Path) -> bool {
    let Some(device) = super::capabilities::sysfs_device(path) else {
        return true;
    };
    let Ok(capabilities) = Capabilities::from_sysfs(&device) else {
        return true;
    };
    if capabilities.keyboard().is_err() && capabilities.mouse().is_err() {
        return false;
    }
    match access_hint(path, has_hid_parent(&device)) {
        Some(hint) => hint != AccessHint::OutsideRules,
        None => capabilities.wants_access(),
    }
}

fn classify_access(properties: &str, hid: bool) -> AccessHint {
    let has = |property| properties.lines().any(|line| line == property);
    if properties.lines().any(|line| {
        line.strip_prefix("CURRENT_TAGS=")
            .is_some_and(|tags| tags.split(':').any(|tag| tag == "uaccess"))
    }) {
        return AccessHint::CheckSession;
    }
    if [
        "ID_INPUT_KEYBOARD=1",
        "ID_INPUT_MOUSE=1",
        "ID_INPUT_TOUCHPAD=1",
    ]
    .into_iter()
    .any(has)
        || (hid
            && has("ID_INPUT_KEY=1")
            && ![
                "ID_INPUT_JOYSTICK=1",
                "ID_INPUT_TABLET=1",
                "ID_INPUT_TABLET_PAD=1",
                "ID_INPUT_TOUCHSCREEN=1",
            ]
            .into_iter()
            .any(has))
    {
        AccessHint::InstallRules
    } else {
        AccessHint::OutsideRules
    }
}

/// Whether this user may open `path` for reading, checked without opening
/// it (the permission bits and ACLs `open` would apply).
pub(crate) fn readable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    // SAFETY: `path` is a valid NUL-terminated string for the call's duration.
    let rc =
        unsafe { libc::faccessat(libc::AT_FDCWD, path.as_ptr(), libc::R_OK, libc::AT_EACCESS) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// `event*` nodes of `dir`, sorted.
fn event_paths(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("event"))
        })
        .collect();
    paths.sort();
    Ok(paths)
}

/// Every input device with the ones that could not be described. Fails only
/// when the directory is unreadable or no device at all could be described.
pub fn discover_input_devices() -> Result<DeviceDiscovery, String> {
    discover_in(event_paths(Path::new(INPUT_DIR))?, &stable_paths(), probe)
}

pub fn input_node_at(path: &Path) -> Option<InputDevice> {
    let event = std::fs::canonicalize(path).ok()?;
    if event.parent() != Some(Path::new(INPUT_DIR)) {
        return None;
    }
    let stable = stable_paths();
    discover_in(vec![event], &stable, probe_sysfs)
        .ok()?
        .devices
        .into_iter()
        .next()
}

fn discover_in(
    paths: Vec<PathBuf>,
    stable: &HashMap<PathBuf, PathBuf>,
    mut open: impl FnMut(&Path) -> std::io::Result<ProbedDevice>,
) -> Result<DeviceDiscovery, String> {
    log::debug!(
        "[mapper] discover_input_devices: found {} event* paths",
        paths.len()
    );
    let mut out = DeviceDiscovery::default();
    let mut probed = Vec::new();
    for path in paths {
        let dev = match open(&path) {
            Ok(dev) => dev,
            Err(error) => {
                log::debug!("[mapper]   {}: open failed: {error}", path.display());
                if error.kind() == std::io::ErrorKind::PermissionDenied
                    && !crate::platform::remappable_input(&path)
                {
                    continue;
                }
                out.unavailable.push(UnavailableDevice {
                    path: stable_path(&path, stable),
                    error: format!("open {}: {error}", path.display()),
                    denied: error.kind() == std::io::ErrorKind::PermissionDenied,
                });
                continue;
            }
        };
        let keyboard_issue = dev.capabilities.keyboard().err();
        let mouse_issue = dev.capabilities.mouse().err();
        log::debug!(
            "[mapper]   {}: name='{}' keyboard={:?} mouse={:?} denied={}",
            path.display(),
            dev.name,
            keyboard_issue,
            mouse_issue,
            dev.access_denied
        );
        if dev.mapper_output {
            continue;
        }
        let usable = keyboard_issue.is_none() || mouse_issue.is_none();
        let show_denied = usable
            && (dev.hid_keyboard
                || dev.capabilities.wants_access()
                || matches!(
                    dev.access_hint,
                    Some(AccessHint::InstallRules | AccessHint::CheckSession)
                ));
        if dev.access_denied && !show_denied {
            continue;
        }
        let symlink = stable_symlink(&path, stable);
        probed.push((path, dev, symlink, keyboard_issue, mouse_issue));
    }
    // Count hardware ids among nodes without udev symlinks so colliding
    // identical devices stay distinct via their eventN fallback.
    let mut id_counts: HashMap<EvdevId, usize> = HashMap::new();
    for (_, dev, symlink, _, _) in &probed {
        if symlink.is_none()
            && let Some(id) = dev.hardware_id.as_ref()
        {
            *id_counts.entry(id.clone()).or_default() += 1;
        }
    }
    for (path, dev, symlink, keyboard_issue, mouse_issue) in probed {
        let path_to_store = if let Some(link) = symlink {
            link
        } else if let Some(id) = dev
            .hardware_id
            .as_ref()
            .filter(|id| id_counts.get(id) == Some(&1))
        {
            id.to_string()
        } else {
            path.to_string_lossy().into_owned()
        };
        // uinput devices get no udev links and usually no physical location.
        let is_virtual =
            dev.bus_virtual || (path_to_store == path.to_string_lossy() && !dev.has_physical_path);
        out.devices.push(InputDevice {
            physical_group: physical_group(&path, &dev.name),
            is_touchpad: dev.capabilities.is_touchpad(),
            has_typing_keys: dev.capabilities.has_typing_keys(),
            path: path_to_store,
            name: dev.name,
            is_keyboard: dev.capabilities.looks_like_keyboard(),
            is_mouse: dev.capabilities.looks_like_mouse(),
            is_virtual,
            keyboard_issue,
            mouse_issue,
            access_denied: dev.access_denied,
            access_hint: dev.access_hint,
            hid_keyboard: dev.hid_keyboard,
        });
    }
    if out.devices.is_empty()
        && let Some(first) = out.unavailable.first()
    {
        return Err(first.error.clone());
    }
    for device in &out.unavailable {
        log::warn!("[mapper] input device unavailable: {}", device.error);
    }
    for device in out.devices.iter().filter(|device| device.access_denied) {
        log::warn!("[mapper] input device access denied: {}", device.path);
    }
    log::debug!(
        "[mapper] discover_input_devices -> {} devices, {} unavailable",
        out.devices.len(),
        out.unavailable.len()
    );
    Ok(out)
}

/// Devices this user can open.
pub fn list_input_devices() -> Result<Vec<InputDevice>, String> {
    discover_input_devices().map(|discovery| {
        discovery
            .devices
            .into_iter()
            .filter(|device| !device.access_denied)
            .collect()
    })
}

/// Whether the node at `path` named `name` is one of the mapper's output
/// devices. A pointer cloned from the selected mouse has that mouse's name;
/// it is known by its device.
fn is_mapper_output(path: &Path, name: &str) -> bool {
    name == VIRTUAL_DEVICE_NAME || name == VIRTUAL_POINTER_NAME || super::is_own_pointer(path)
}

#[cfg(test)]
mod tests {
    use super::{ProbedDevice, discover_in, stable_path, stable_paths_in};
    use std::collections::HashMap;
    use std::io::{Error, ErrorKind};
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    fn device(name: &str, is_keyboard: bool) -> ProbedDevice {
        use super::super::capabilities::Bits;
        // EV_KEY with letters, space and enter, or EV_KEY + EV_REL with
        // BTN_LEFT, BTN_RIGHT and REL_X/Y.
        let capabilities = if is_keyboard {
            super::Capabilities {
                events: Bits::from_codes([1]),
                keys: Bits::from_codes([28, 30, 31, 32, 33, 57]),
                ..Default::default()
            }
        } else {
            super::Capabilities {
                events: Bits::from_codes([1, 2]),
                keys: Bits::from_codes([0x110, 0x111]),
                relative: Bits::from_codes([0, 1]),
                ..Default::default()
            }
        };
        ProbedDevice {
            name: name.into(),
            capabilities,
            bus_virtual: false,
            has_physical_path: true,
            mapper_output: false,
            access_denied: false,
            access_hint: None,
            hid_keyboard: false,
            hardware_id: None,
        }
    }

    #[test]
    fn usb_group_uses_hardware_identity_and_keeps_ambiguous_children_manual() {
        let tmp = tempfile::tempdir().unwrap();
        let usb = tmp.path().join("usb");
        std::fs::create_dir(&usb).unwrap();
        for (file, value) in [
            ("idVendor", "1234"),
            ("idProduct", "5678"),
            ("product", "Composite HID"),
        ] {
            std::fs::write(usb.join(file), value).unwrap();
        }
        let input = |interface: &str, uniq: &str| {
            let path = usb.join(interface).join("input").join("input0");
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("uniq"), uniq).unwrap();
            super::physical_group_at(&path, "Generic input").unwrap()
        };
        let first = input("0", "serial-a");
        let sibling = input("1", "serial-a");
        let other = input("2", "serial-b");
        assert_eq!(first, sibling);
        assert_ne!(first.id, other.id);
        assert!(first.select_together);
        let receiver_a = input("3", "");
        let receiver_b = input("4", "");
        assert_eq!(receiver_a, receiver_b);
        assert!(!receiver_a.select_together);
    }

    #[test]
    fn mapper_outputs_cannot_be_selected_as_physical_inputs() {
        // The pointer clone carries the selected mouse's name; it is
        // recognized by its location instead.
        let discovery = discover_in(vec![PathBuf::from("/x/event0")], &HashMap::new(), |_| {
            Ok(ProbedDevice {
                mapper_output: true,
                ..device("Logitech USB Optical Mouse", false)
            })
        })
        .unwrap();
        assert!(discovery.devices.is_empty());
        let discovery = discover_in(vec![PathBuf::from("/x/event0")], &HashMap::new(), |_| {
            Ok(device("Logitech USB Optical Mouse", false))
        })
        .unwrap();
        assert_eq!(discovery.devices.len(), 1);
    }

    #[test]
    fn every_role_issue_and_denied_device_is_reported() {
        let paths = ["event0", "event1", "event2", "event3", "event4"]
            .map(|name| PathBuf::from("/x").join(name))
            .to_vec();
        let discovery = discover_in(paths, &HashMap::new(), |path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            Ok(match name {
                // Accessible, but no role fits: still listed, for its reason.
                "event0" => ProbedDevice {
                    capabilities: Default::default(),
                    ..device("Lid Switch", true)
                },
                "event1" => ProbedDevice {
                    access_denied: true,
                    ..device("Keyboard", true)
                },
                // Denied and of no use: not worth asking for access.
                "event2" => ProbedDevice {
                    capabilities: Default::default(),
                    access_denied: true,
                    ..device("PC Speaker", true)
                },
                // Fits the keyboard role, but the udev rule keeps it closed.
                "event4" => ProbedDevice {
                    capabilities: super::Capabilities {
                        events: super::super::capabilities::Bits::from_codes([1]),
                        keys: super::super::capabilities::Bits::from_codes([116]),
                        ..Default::default()
                    },
                    access_denied: true,
                    ..device("Power Button", true)
                },
                _ => device("Mouse", false),
            })
        })
        .unwrap();
        let names: Vec<_> = discovery.devices.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Lid Switch", "Keyboard", "Mouse"]);
        let [lid, keyboard, mouse] = &discovery.devices[..] else {
            unreachable!()
        };
        use crate::mapper::devices::RoleIssue;
        assert_eq!(lid.keyboard_issue, Some(RoleIssue::NoKeys));
        assert_eq!(lid.mouse_issue, Some(RoleIssue::NotPointer));
        assert!(keyboard.access_denied && keyboard.keyboard_issue.is_none());
        assert_eq!(mouse.keyboard_issue, Some(RoleIssue::PointerInput));
        assert!(mouse.mouse_issue.is_none() && mouse.is_mouse && !mouse.is_keyboard);
        assert!(discovery.access_denied());
    }

    #[test]
    fn denied_hid_macro_key_is_visible_with_or_without_udev_classification() {
        use super::{AccessHint, classify_access};
        use crate::mapper::linux::capabilities::Bits;
        assert_eq!(
            classify_access("ID_INPUT_KEY=1", true),
            AccessHint::InstallRules
        );
        assert_eq!(
            classify_access("ID_INPUT_KEY=1", false),
            AccessHint::OutsideRules
        );
        assert_eq!(
            classify_access("ID_INPUT_KEY=1\nID_INPUT_JOYSTICK=1", true),
            AccessHint::OutsideRules
        );
        assert_eq!(
            classify_access("ID_INPUT_KEY=1\nCURRENT_TAGS=:uaccess:", true),
            AccessHint::CheckSession
        );
        for hint in [AccessHint::InstallRules, AccessHint::OutsideRules] {
            let discovery = discover_in(vec![PathBuf::from("/x/event0")], &HashMap::new(), |_| {
                Ok(ProbedDevice {
                    capabilities: super::Capabilities {
                        events: Bits::from_codes([1]),
                        keys: Bits::from_codes([0x290]),
                        ..Default::default()
                    },
                    access_denied: true,
                    hid_keyboard: true,
                    access_hint: Some(hint),
                    ..device("Macro pad", true)
                })
            })
            .unwrap();
            assert_eq!(discovery.devices.len(), 1);
            let device = &discovery.devices[0];
            assert!(device.keyboard_issue.is_none() && device.access_denied);
            assert_eq!(device.access_hint, Some(hint));
        }
    }

    #[test]
    fn denied_keyboard_is_reported_next_to_the_accessible_mouse() {
        let paths = vec![PathBuf::from("/x/event0"), PathBuf::from("/x/event1")];
        let discovery = discover_in(paths.clone(), &HashMap::new(), |path| {
            if path.ends_with("event0") {
                Ok(device("Mouse", false))
            } else {
                Err(Error::from(ErrorKind::PermissionDenied))
            }
        })
        .unwrap();
        assert_eq!(discovery.devices.len(), 1);
        assert_eq!(discovery.devices[0].name, "Mouse");
        assert_eq!(discovery.unavailable.len(), 1);
        assert_eq!(discovery.unavailable[0].path, "/x/event1");
        assert!(discovery.access_denied());

        // Nothing accessible keeps failing as a whole.
        let error = discover_in(paths, &HashMap::new(), |_| {
            Err(Error::from(ErrorKind::PermissionDenied))
        })
        .unwrap_err();
        assert!(error.contains("event0"), "{error}");

        // A vanished node is no access problem.
        let discovery = discover_in(
            vec![PathBuf::from("/x/event0"), PathBuf::from("/x/event1")],
            &HashMap::new(),
            |path| {
                if path.ends_with("event0") {
                    Ok(device("Keyboard", true))
                } else {
                    Err(Error::from(ErrorKind::NotFound))
                }
            },
        )
        .unwrap();
        assert!(!discovery.access_denied());
    }

    #[test]
    fn devices_are_stored_by_their_most_stable_name() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (by_id, by_path) = (root.join("by-id"), root.join("by-path"));
        std::fs::create_dir(&by_id).unwrap();
        std::fs::create_dir(&by_path).unwrap();
        for event in ["event3", "event4", "event5"] {
            std::fs::write(root.join(event), "").unwrap();
        }
        symlink("../event3", by_id.join("usb-Kbd-if01-event-kbd")).unwrap();
        symlink("../event3", by_id.join("usb-Kbd-event-kbd")).unwrap();
        symlink(
            "../event3",
            by_path.join("pci-0000:00:14.0-usb-0:3:1.0-event-kbd"),
        )
        .unwrap();
        symlink(
            "../event4",
            by_path.join("platform-i8042-serio-0-event-kbd"),
        )
        .unwrap();
        let stable = stable_paths_in([by_id.as_path(), by_path.as_path()]);

        // by-id survives moving the keyboard to another port; ties go to
        // the first name, so the choice is the same on every listing.
        assert_eq!(
            stable_path(&root.join("event3"), &stable),
            by_id.join("usb-Kbd-event-kbd").to_string_lossy()
        );
        assert_eq!(
            stable_path(&root.join("event4"), &stable),
            by_path
                .join("platform-i8042-serio-0-event-kbd")
                .to_string_lossy()
        );
        // Without a udev link the event node itself is stored.
        assert_eq!(
            stable_path(&root.join("event5"), &stable),
            root.join("event5").to_string_lossy()
        );
        // Missing directories are skipped.
        assert!(stable_paths_in([root.join("absent").as_path()]).is_empty());
    }

    #[test]
    fn devices_without_udev_links_use_evdev_id_unless_ambiguous_or_virtual() {
        use crate::mapper::devices::EvdevId;

        let bt_kbd = EvdevId {
            bustype: 0x0005,
            vendor: 0x05ac,
            product: 0x022c,
            uniq: "aa:bb:cc:dd:ee:ff".into(),
            name: "Bluetooth 3.0 Keyboard".into(),
        };
        let bt_media = EvdevId {
            name: "Bluetooth 3.0 Keyboard Consumer Control".into(),
            ..bt_kbd.clone()
        };
        let dup_id = EvdevId {
            bustype: 0x0005,
            vendor: 0x1234,
            product: 0x5678,
            uniq: String::new(),
            name: "Generic BT".into(),
        };
        let paths = ["event10", "event11", "event12", "event13", "event14"]
            .map(|name| PathBuf::from("/x").join(name))
            .to_vec();
        let discovery = discover_in(paths, &HashMap::new(), |path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            Ok(match name {
                "event10" => ProbedDevice {
                    hardware_id: Some(bt_kbd.clone()),
                    ..device("Bluetooth 3.0 Keyboard", true)
                },
                "event11" => ProbedDevice {
                    hardware_id: Some(bt_media.clone()),
                    ..device("Bluetooth 3.0 Keyboard Consumer Control", true)
                },
                // Two nodes with identical hardware_id fall back to eventN.
                "event12" | "event13" => ProbedDevice {
                    hardware_id: Some(dup_id.clone()),
                    ..device("Generic BT", true)
                },
                // Virtual devices never get an evdev: id.
                _ => ProbedDevice {
                    bus_virtual: true,
                    has_physical_path: false,
                    hardware_id: None,
                    ..device("Virtual Kbd", true)
                },
            })
        })
        .unwrap();

        let stored: Vec<&str> = discovery.devices.iter().map(|d| d.path.as_str()).collect();
        assert_eq!(
            stored,
            [
                bt_kbd.to_string().as_str(),
                bt_media.to_string().as_str(),
                "/x/event12",
                "/x/event13",
                "/x/event14",
            ]
        );
        assert!(!discovery.devices[0].is_virtual);
        assert!(discovery.devices[4].is_virtual);
    }

    #[test]
    fn evdev_id_from_sysfs_reads_hardware_and_skips_virtual() {
        let tmp = tempfile::tempdir().unwrap();
        let write_dev = |dir: &std::path::Path,
                         bus: &str,
                         vendor: &str,
                         product: &str,
                         uniq: &str,
                         name: &str| {
            std::fs::create_dir_all(dir.join("id")).unwrap();
            std::fs::write(dir.join("id/bustype"), format!("{bus}\n")).unwrap();
            std::fs::write(dir.join("id/vendor"), format!("{vendor}\n")).unwrap();
            std::fs::write(dir.join("id/product"), format!("{product}\n")).unwrap();
            std::fs::write(dir.join("uniq"), format!("{uniq}\n")).unwrap();
            std::fs::write(dir.join("name"), format!("{name}\n")).unwrap();
        };

        let bt = tmp.path().join("bt");
        write_dev(
            &bt,
            "0005",
            "05ac",
            "022c",
            "aa:bb:cc:dd:ee:ff",
            "Bluetooth 3.0 Keyboard",
        );
        let id = super::evdev_id_from_sysfs(&bt).unwrap();
        assert_eq!(
            id.to_string(),
            "evdev:0005:05ac:022c/aa:bb:cc:dd:ee:ff/Bluetooth 3.0 Keyboard"
        );

        let virt = tmp.path().join("virt");
        write_dev(&virt, "0006", "0000", "0000", "", "Virtual Keyboard");
        assert_eq!(super::evdev_id_from_sysfs(&virt), None);
    }
}
