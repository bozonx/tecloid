//! What an input node reports and the roles the mapper accepts it for.
//!
//! The same checks decide which devices the pickers offer and which ones the
//! mapper refuses, so a listed device is never rejected for its kind.
//! Discovery reads the bitmaps from sysfs: no device is opened, so no driver
//! wakes up and nothing can block.

use super::{KEYBOARD_KEY_CODES, NON_KEYBOARD_BUTTON_CODES};
use crate::mapper::devices::RoleIssue;
use std::path::{Path, PathBuf};

/// Highest evdev key code (`KEY_MAX`).
const KEY_MAX: u16 = 0x2ff;

const EV_KEY: u16 = 0x01;
const EV_REL: u16 = 0x02;
const EV_ABS: u16 = 0x03;
const REL_X: u16 = 0x00;
const REL_Y: u16 = 0x01;
const ABS_X: u16 = 0x00;
const ABS_Y: u16 = 0x01;
const REL_HWHEEL: u16 = 0x06;
const REL_WHEEL: u16 = 0x08;
const REL_WHEEL_HI_RES: u16 = 0x0b;
const REL_HWHEEL_HI_RES: u16 = 0x0c;
const ABS_VOLUME: u16 = 0x20;
const INPUT_PROP_DIRECT: u16 = 0x01;
const BTN_LEFT: u16 = 0x110;
const BTN_RIGHT: u16 = 0x111;
const BTN_TOOL_PEN: u16 = 0x140;
const BTN_TOOL_FINGER: u16 = 0x145;
const BTN_STYLUS: u16 = 0x14b;
const KEY_ENTER: u16 = 28;
const KEY_A: u16 = 30;
const KEY_S: u16 = 31;
const KEY_D: u16 = 32;
const KEY_F: u16 = 33;
const KEY_SPACE: u16 = 57;

/// A capability bitmap in kernel order: bit `n` of word `n / usize::BITS`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Bits(Vec<usize>);

impl Bits {
    /// Parse a sysfs bitmap: hexadecimal words, most significant first.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        text.split_whitespace()
            .rev()
            .map(|word| usize::from_str_radix(word, 16).ok())
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    pub(crate) fn from_codes(codes: impl IntoIterator<Item = u16>) -> Self {
        let mut bits = Self::default();
        for code in codes {
            bits.insert(code);
        }
        bits
    }

    fn insert(&mut self, code: u16) {
        let (word, bit) = Self::index(code);
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        self.0[word] |= 1 << bit;
    }

    fn index(code: u16) -> (usize, u32) {
        let code = usize::from(code);
        (
            code / usize::BITS as usize,
            (code % usize::BITS as usize) as u32,
        )
    }

    pub(crate) fn has(&self, code: u16) -> bool {
        let (word, bit) = Self::index(code);
        self.0.get(word).is_some_and(|word| word & (1 << bit) != 0)
    }

    fn any_in(&self, codes: std::ops::RangeInclusive<u16>) -> bool {
        codes.into_iter().any(|code| self.has(code))
    }
}

/// The capability bitmaps of one event node.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Capabilities {
    pub(crate) events: Bits,
    pub(crate) keys: Bits,
    pub(crate) relative: Bits,
    pub(crate) absolute: Bits,
    pub(crate) properties: Bits,
}

impl Capabilities {
    /// Read from the sysfs input device of an event node, e.g.
    /// `/sys/class/input/event3/device`.
    pub(crate) fn from_sysfs(device: &Path) -> std::io::Result<Self> {
        let read = |name: &str| -> std::io::Result<Bits> {
            let text = std::fs::read_to_string(device.join(name))?;
            Bits::parse(&text).ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("unreadable bitmap {}", device.join(name).display()),
                )
            })
        };
        Ok(Self {
            events: read("capabilities/ev")?,
            keys: read("capabilities/key")?,
            relative: read("capabilities/rel")?,
            absolute: read("capabilities/abs")?,
            properties: read("properties")?,
        })
    }

    /// What an opened device reports.
    pub(crate) fn of(device: &evdev::Device) -> Self {
        Self {
            events: Bits::from_codes(device.supported_events().iter().map(|event| event.0)),
            keys: Bits::from_codes(
                device
                    .supported_keys()
                    .into_iter()
                    .flat_map(|keys| keys.iter())
                    .map(|key| key.code()),
            ),
            relative: Bits::from_codes(
                device
                    .supported_relative_axes()
                    .into_iter()
                    .flat_map(|axes| axes.iter())
                    .map(|axis| axis.0),
            ),
            absolute: Bits::from_codes(
                device
                    .supported_absolute_axes()
                    .into_iter()
                    .flat_map(|axes| axes.iter())
                    .map(|axis| axis.0),
            ),
            properties: Bits::from_codes(device.properties().iter().map(|prop| prop.0)),
        }
    }

    /// Auxiliary keyboard axes that can be replayed without a pointer.
    fn auxiliary_axes(&self) -> bool {
        (self.events.has(EV_REL) || self.events.has(EV_ABS))
            && !(0..=0x0f).any(|code| {
                self.relative.has(code)
                    && !matches!(
                        code,
                        REL_HWHEEL | REL_WHEEL | REL_WHEEL_HI_RES | REL_HWHEEL_HI_RES
                    )
            })
            && !(0..=0x3f).any(|code| self.absolute.has(code) && code != ABS_VOLUME)
    }

    /// Whether the mapper can run this node as the keyboard. A pointer or
    /// controller must keep its axes and buttons together.
    pub(crate) fn keyboard(&self) -> Result<(), RoleIssue> {
        let auxiliary_axes = self.auxiliary_axes();
        let non_keyboard = NON_KEYBOARD_BUTTON_CODES;
        if self.properties.has(INPUT_PROP_DIRECT)
            || (!auxiliary_axes && (self.events.has(EV_REL) || self.events.has(EV_ABS)))
            || non_keyboard
                .filter(|code| !auxiliary_axes || !(0x100..=0x109).contains(code))
                .any(|code| self.keys.has(code))
        {
            return Err(RoleIssue::PointerInput);
        }
        // Lid switches, speakers and jack sensors have no key to remap.
        if !self.events.has(EV_KEY)
            || !(self.keys.any_in(KEYBOARD_KEY_CODES)
                || self
                    .keys
                    .any_in(*NON_KEYBOARD_BUTTON_CODES.end() + 1..=KEY_MAX))
        {
            return Err(RoleIssue::NoKeys);
        }
        Ok(())
    }

    /// Whether the mapper can run this node as the mouse: a relative pointer
    /// or a touchpad. Touchscreens, tablets and joysticks report absolute
    /// positions or tools that a grab-and-replay pointer cannot forward
    /// faithfully, so they stay with the desktop.
    pub(crate) fn mouse(&self) -> Result<(), RoleIssue> {
        let relative_pointer =
            self.events.has(EV_REL) && self.relative.has(REL_X) && self.relative.has(REL_Y);
        let touchpad = self.is_touchpad();
        if self.properties.has(INPUT_PROP_DIRECT)
            || self.keys.has(BTN_TOOL_PEN)
            || self.keys.has(BTN_STYLUS)
            || !self.keys.has(BTN_LEFT)
            || !(relative_pointer || touchpad)
        {
            return Err(RoleIssue::NotPointer);
        }
        Ok(())
    }

    pub(super) fn is_touchpad(&self) -> bool {
        self.keys.has(BTN_TOOL_FINGER)
            && self.events.has(EV_ABS)
            && self.absolute.has(ABS_X)
            && self.absolute.has(ABS_Y)
    }

    pub(super) fn has_typing_keys(&self) -> bool {
        [KEY_A, KEY_S, KEY_D, KEY_F, KEY_SPACE, KEY_ENTER]
            .into_iter()
            .all(|key| self.keys.has(key))
    }

    /// Heuristic for the suggested keyboards: letter keys, space and enter.
    /// Excludes power buttons, media key nodes and the like.
    pub(crate) fn looks_like_keyboard(&self) -> bool {
        self.keyboard().is_ok() && self.has_typing_keys()
    }

    /// Heuristic for the suggested mice: a pointer with left and right
    /// buttons. A node that also has letter keys (a gaming mouse's macro
    /// keys) is a mouse too: its keys are remapped as a mouse.
    pub(crate) fn looks_like_mouse(&self) -> bool {
        self.mouse().is_ok() && self.keys.has(BTN_RIGHT)
    }

    /// Whether denied access to this node is worth reporting: the
    /// keyboards, mice and touchpads the udev rule opens to the session.
    /// Power buttons, hotkey and media nodes stay closed under that rule,
    /// so their denial must not look like a setup problem.
    pub(crate) fn wants_access(&self) -> bool {
        self.looks_like_keyboard() || self.mouse().is_ok()
    }
}

/// The sysfs input device of an event node: `/dev/input/eventN` (or a link
/// to it) becomes `/sys/class/input/eventN/device`.
pub(crate) fn sysfs_device(event: &Path) -> Option<PathBuf> {
    let event = std::fs::canonicalize(event).ok()?;
    let name = event.file_name()?;
    Some(Path::new("/sys/class/input").join(name).join("device"))
}

/// Capabilities of the node at `path`, from sysfs.
pub(crate) fn of_path(path: &Path) -> std::io::Result<Capabilities> {
    let device = sysfs_device(path).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{}: no such device", path.display()),
        )
    })?;
    Capabilities::from_sysfs(&device)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bitmap(codes: &[u16]) -> String {
        let bits = Bits::from_codes(codes.iter().copied());
        let mut words = bits.0.clone();
        if words.is_empty() {
            words.push(0);
        }
        words
            .iter()
            .rev()
            .map(|word| format!("{word:x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    struct Node<'a> {
        events: &'a [u16],
        keys: &'a [u16],
        relative: &'a [u16],
        absolute: &'a [u16],
        properties: &'a [u16],
    }

    const EMPTY: Node<'static> = Node {
        events: &[],
        keys: &[],
        relative: &[],
        absolute: &[],
        properties: &[],
    };

    /// Write `node` as sysfs would and read it back.
    fn read(node: Node) -> Capabilities {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("capabilities")).unwrap();
        for (name, codes) in [
            ("capabilities/ev", node.events),
            ("capabilities/key", node.keys),
            ("capabilities/rel", node.relative),
            ("capabilities/abs", node.absolute),
            ("properties", node.properties),
        ] {
            std::fs::write(dir.path().join(name), format!("{}\n", bitmap(codes))).unwrap();
        }
        Capabilities::from_sysfs(dir.path()).unwrap()
    }

    const KEYBOARD_KEYS: &[u16] = &[1, KEY_ENTER, KEY_A, KEY_S, KEY_D, KEY_F, KEY_SPACE];
    const MOUSE_BUTTONS: &[u16] = &[BTN_LEFT, BTN_RIGHT, 0x112];

    #[test]
    fn sysfs_bitmaps_are_read_in_kernel_word_order() {
        // `KEY_MAX` spans several words; the first word is the highest.
        let keys = Bits::parse(&bitmap(&[KEY_A, BTN_LEFT, 0x2b8])).unwrap();
        assert!(keys.has(KEY_A) && keys.has(BTN_LEFT) && keys.has(0x2b8));
        assert!(!keys.has(KEY_S) && !keys.has(0x2ff));
        assert_eq!(Bits::parse("0\n"), Some(Bits(vec![0])));
        assert_eq!(Bits::parse("zz"), None);
        let missing = tempfile::tempdir().unwrap();
        assert!(Capabilities::from_sysfs(missing.path()).is_err());
    }

    #[test]
    fn roles_follow_what_the_mapper_can_run() {
        let keyboard = read(Node {
            events: &[0, EV_KEY, 0x04, 0x11, 0x14],
            keys: KEYBOARD_KEYS,
            ..EMPTY
        });
        assert_eq!(keyboard.keyboard(), Ok(()));
        assert!(keyboard.looks_like_keyboard());
        assert_eq!(keyboard.mouse(), Err(RoleIssue::NotPointer));

        let mouse = read(Node {
            events: &[0, EV_KEY, EV_REL, 0x04],
            keys: MOUSE_BUTTONS,
            relative: &[REL_X, REL_Y, 0x08],
            ..EMPTY
        });
        assert_eq!(mouse.mouse(), Ok(()));
        assert!(mouse.looks_like_mouse());
        assert_eq!(mouse.keyboard(), Err(RoleIssue::PointerInput));

        // A mini keyboard with a touchpad on one node: only the mouse role
        // grabs both, and its keys are remapped there.
        let combo = read(Node {
            events: &[0, EV_KEY, EV_REL],
            keys: &[KEYBOARD_KEYS, MOUSE_BUTTONS].concat(),
            relative: &[REL_X, REL_Y],
            ..EMPTY
        });
        assert_eq!(combo.keyboard(), Err(RoleIssue::PointerInput));
        assert!(combo.looks_like_mouse() && !combo.looks_like_keyboard());

        let touchpad = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: &[BTN_LEFT, BTN_TOOL_FINGER],
            absolute: &[ABS_X, ABS_Y],
            properties: &[0x00, 0x02],
            ..EMPTY
        });
        assert_eq!(touchpad.mouse(), Ok(()));
        // No right button: offered, but not suggested.
        assert!(!touchpad.looks_like_mouse());
    }

    #[test]
    fn devices_no_role_can_use_are_rejected() {
        let lid = read(Node {
            events: &[0, 0x05],
            ..EMPTY
        });
        let speaker = read(Node {
            events: &[0, 0x12],
            ..EMPTY
        });
        for node in [&lid, &speaker] {
            assert_eq!(node.keyboard(), Err(RoleIssue::NoKeys));
            assert_eq!(node.mouse(), Err(RoleIssue::NotPointer));
        }
        let touchscreen = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: &[BTN_LEFT, BTN_TOOL_FINGER],
            absolute: &[ABS_X, ABS_Y],
            properties: &[INPUT_PROP_DIRECT],
            ..EMPTY
        });
        let tablet = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: &[BTN_LEFT, BTN_TOOL_PEN, BTN_STYLUS],
            absolute: &[ABS_X, ABS_Y],
            ..EMPTY
        });
        // A virtual machine's absolute "USB tablet".
        let absolute_pointer = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: MOUSE_BUTTONS,
            absolute: &[ABS_X, ABS_Y],
            ..EMPTY
        });
        let gamepad = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: &[0x130, 0x131],
            absolute: &[ABS_X, ABS_Y],
            ..EMPTY
        });
        for node in [&touchscreen, &tablet, &absolute_pointer, &gamepad] {
            assert_eq!(node.keyboard(), Err(RoleIssue::PointerInput));
            assert_eq!(node.mouse(), Err(RoleIssue::NotPointer));
        }
    }

    #[test]
    fn keyboard_accepts_consumer_control_axes() {
        let consumer = read(Node {
            events: &[0, EV_KEY, EV_REL, EV_ABS],
            keys: &[0x100, 0x73],
            relative: &[REL_HWHEEL, REL_HWHEEL_HI_RES],
            absolute: &[ABS_VOLUME],
            ..EMPTY
        });
        assert_eq!(consumer.keyboard(), Ok(()));
        assert_eq!(consumer.mouse(), Err(RoleIssue::NotPointer));
        assert!(!consumer.looks_like_keyboard());
    }

    #[test]
    fn no_node_fits_both_roles() {
        // The keyboard role refuses pointer axes and the mouse role needs
        // them, so one node can never be selected as both.
        let combinations = [
            (&[0, EV_KEY][..], &[][..], &[][..]),
            (&[0, EV_KEY, EV_REL], &[REL_X, REL_Y], &[]),
            (&[0, EV_KEY, EV_ABS], &[], &[ABS_X, ABS_Y]),
            (
                &[0, EV_KEY, EV_REL, EV_ABS],
                &[REL_X, REL_Y],
                &[ABS_X, ABS_Y],
            ),
        ];
        for (events, relative, absolute) in combinations {
            for keys in [
                KEYBOARD_KEYS,
                MOUSE_BUTTONS,
                &[KEYBOARD_KEYS, MOUSE_BUTTONS].concat(),
                &[BTN_LEFT, BTN_TOOL_FINGER],
            ] {
                let node = read(Node {
                    events,
                    keys,
                    relative,
                    absolute,
                    ..EMPTY
                });
                assert!(
                    node.keyboard().is_err() || node.mouse().is_err(),
                    "{node:?}"
                );
            }
        }
    }

    #[test]
    fn access_matters_for_the_nodes_the_udev_rule_opens() {
        let keyboard = read(Node {
            events: &[0, EV_KEY],
            keys: KEYBOARD_KEYS,
            ..EMPTY
        });
        let touchpad = read(Node {
            events: &[0, EV_KEY, EV_ABS],
            keys: &[BTN_LEFT, BTN_TOOL_FINGER],
            absolute: &[ABS_X, ABS_Y],
            ..EMPTY
        });
        let power_button = read(Node {
            events: &[0, EV_KEY],
            keys: &[116],
            ..EMPTY
        });
        assert!(keyboard.wants_access() && touchpad.wants_access());
        // It fits the keyboard role, but the rule leaves it closed.
        assert!(power_button.keyboard().is_ok() && !power_button.wants_access());
    }

    #[test]
    fn keyboards_without_letters_are_offered_but_not_suggested() {
        // Macro pads and number pads; media keys above the `BTN_*` block.
        for keys in [&[71u16, 72, 73, 96][..], &[0x290, 0x291]] {
            let pad = read(Node {
                events: &[0, EV_KEY],
                keys,
                ..EMPTY
            });
            assert_eq!(pad.keyboard(), Ok(()));
            assert!(!pad.looks_like_keyboard());
        }
    }
}
