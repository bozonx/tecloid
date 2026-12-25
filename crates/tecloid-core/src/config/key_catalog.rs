//! Key codes the configuration accepts, grouped as the action picker
//! shows them. Names follow the W3C `KeyboardEvent.code` spec; keys it
//! does not cover use Chromium's code name or `DomCode` identifier
//! (`dom_code_data.inc`) and, failing that, a name derived from the Linux
//! `KEY_*` code.

/// Key groups in picker order; the shell maps each index to a
/// `PickerCategory`.
pub const CATEGORIES: &[&[&str]] = &[
    // Letters, digits and symbols of the main block.
    &[
        "KeyA",
        "KeyB",
        "KeyC",
        "KeyD",
        "KeyE",
        "KeyF",
        "KeyG",
        "KeyH",
        "KeyI",
        "KeyJ",
        "KeyK",
        "KeyL",
        "KeyM",
        "KeyN",
        "KeyO",
        "KeyP",
        "KeyQ",
        "KeyR",
        "KeyS",
        "KeyT",
        "KeyU",
        "KeyV",
        "KeyW",
        "KeyX",
        "KeyY",
        "KeyZ",
        "Digit0",
        "Digit1",
        "Digit2",
        "Digit3",
        "Digit4",
        "Digit5",
        "Digit6",
        "Digit7",
        "Digit8",
        "Digit9",
        "Backquote",
        "Minus",
        "Equal",
        "BracketLeft",
        "BracketRight",
        "Backslash",
        "Semicolon",
        "Quote",
        "Comma",
        "Period",
        "Slash",
        "IntlBackslash",
    ],
    // Modifiers.
    &[
        "ShiftLeft",
        "ShiftRight",
        "ControlLeft",
        "ControlRight",
        "AltLeft",
        "AltRight",
        "MetaLeft",
        "MetaRight",
        "CapsLock",
    ],
    // Control keys.
    &[
        "Escape",
        "Tab",
        "Enter",
        "Backspace",
        "Space",
        "Insert",
        "Delete",
        "ContextMenu",
        "PrintScreen",
        "ScrollLock",
        "Pause",
        "F1",
        "F2",
        "F3",
        "F4",
        "F5",
        "F6",
        "F7",
        "F8",
        "F9",
        "F10",
        "F11",
        "F12",
        "F13",
        "F14",
        "F15",
        "F16",
        "F17",
        "F18",
        "F19",
        "F20",
        "F21",
        "F22",
        "F23",
        "F24",
    ],
    // Navigation and numpad.
    &[
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "NumLock",
        "Numpad0",
        "Numpad1",
        "Numpad2",
        "Numpad3",
        "Numpad4",
        "Numpad5",
        "Numpad6",
        "Numpad7",
        "Numpad8",
        "Numpad9",
        "NumpadAdd",
        "NumpadSubtract",
        "NumpadMultiply",
        "NumpadDivide",
        "NumpadDecimal",
        "NumpadComma",
        "NumpadEqual",
        "NumpadParenLeft",
        "NumpadParenRight",
        "NumpadEnter",
    ],
    // Media, browser and launch keys.
    &[
        "AudioVolumeUp",
        "AudioVolumeDown",
        "AudioVolumeMute",
        "MicrophoneMuteToggle",
        "MediaPlayPause",
        "MediaPlay",
        "MediaPause",
        "MediaStop",
        "MediaTrackNext",
        "MediaTrackPrevious",
        "MediaRewind",
        "MediaFastForward",
        "MediaRecord",
        "MediaSelect",
        "LaunchMediaPlayer",
        "Eject",
        "BrowserBack",
        "BrowserForward",
        "BrowserRefresh",
        "BrowserStop",
        "BrowserHome",
        "BrowserSearch",
        "BrowserFavorites",
        "LaunchApp1",
        "LaunchApp2",
        "LaunchMail",
        "LaunchInternetBrowser",
        "LaunchControlPanel",
        "LaunchScreenSaver",
        "LaunchAssistant",
        "LaunchCamera",
        "LaunchDocuments",
        "LaunchCalendar",
        "ZoomIn",
        "ZoomOut",
        "ZoomToggle",
    ],
    // System and laptop keys.
    &[
        "Power",
        "Sleep",
        "WakeUp",
        "Suspend",
        "LockScreen",
        "LogOff",
        "BrightnessUp",
        "BrightnessDown",
        "BrightnessToggle",
        "BrightnessCycle",
        "BrightnessAuto",
        "BrightnessMinimum",
        "BrightnessMaximum",
        "DisplayOff",
        "DisplayToggleIntExt",
        "RotateDisplay",
        "KeyboardBacklightUp",
        "KeyboardBacklightDown",
        "KeyboardBacklightToggle",
        "TouchpadToggle",
        "TouchpadOn",
        "TouchpadOff",
        "CameraAccessToggle",
        "PrivacyScreenToggle",
        "Wlan",
        "Bluetooth",
        "AirplaneMode",
        "Wwan",
        "Uwb",
        "Battery",
        "Fn",
        "FnLock",
        "KeyboardLayoutSelect",
        "EmojiPicker",
        "Dictate",
        "SpeechInputToggle",
        "Accessibility",
        "DoNotDisturb",
        "NotificationCenter",
        "SelectiveScreenshot",
        "SelectTask",
        "ShowAllWindows",
        "AllApplications",
        "CycleWindows",
    ],
    // Mouse buttons.
    &[
        "MouseLeft",
        "MouseRight",
        "MouseMiddle",
        "MouseBack",
        "MouseForward",
        "Mouse6",
        "Mouse7",
        "Mouse8",
        "Mouse9",
        "Mouse10",
        "Mouse11",
        "Mouse12",
        "Mouse13",
        "Mouse14",
        "Mouse15",
        "Mouse16",
    ],
    // Legacy editing, office, programmable, international and CD keys.
    &[
        "Help",
        "Undo",
        "Redo",
        "Again",
        "Find",
        "Open",
        "Props",
        "Select",
        "Copy",
        "Cut",
        "Paste",
        "Menu",
        "Prog1",
        "Prog2",
        "Prog3",
        "Prog4",
        "IntlYen",
        "IntlRo",
        "KanaMode",
        "Convert",
        "NonConvert",
        "Lang1",
        "Lang2",
        "Lang3",
        "Lang4",
        "Lang5",
        "New",
        "Close",
        "Save",
        "Print",
        "Cancel",
        "Exit",
        "Edit",
        "Move",
        "MailSend",
        "MailReply",
        "MailForward",
        "SendFile",
        "DeleteFile",
        "Transfer",
        "Macro",
        // Keyboard keys `KEY_SCROLLUP` / `KEY_SCROLLDOWN`, not the mouse
        // wheel; `Wheel*` names are reserved for the wheel.
        "ScrollUp",
        "ScrollDown",
        "LaunchComputer",
        "LaunchWordProcessor",
        "LaunchSpreadsheet",
        "LaunchContacts",
        "LaunchAudioBrowser",
        "LaunchChat",
        "LaunchPlayer",
        "LaunchPhone",
        "LaunchFinance",
        "LaunchSports",
        "LaunchShop",
        "LaunchKeyboardLayout",
        "SpellCheck",
        "PlayCd",
        "CloseCd",
        "EjectCloseCd",
        "BassBoost",
        "VideoNext",
        "VideoPrevious",
        "CameraFocus",
        "CameraZoomIn",
        "CameraZoomOut",
        "CameraUp",
        "CameraDown",
        "CameraLeft",
        "CameraRight",
    ],
];

/// Canonical spelling of a physical key or side-neutral modifier.
pub fn canonical_key(value: &str) -> Option<&'static str> {
    if value.eq_ignore_ascii_case("Control") {
        return Some("Ctrl");
    }
    CATEGORIES
        .iter()
        .flat_map(|keys| keys.iter())
        .copied()
        .chain(TRIGGER_MODIFIERS.iter().copied())
        .find(|key| key.eq_ignore_ascii_case(value))
        .or_else(|| {
            use crate::mapper::keys::{evdev_to_code, unnamed_evdev_key};
            evdev_to_code(unnamed_evdev_key(value)?.code())
        })
}

/// Canonical spelling of a complete key chord: canonical key names,
/// modifiers before the key in the order `Ctrl`, `Alt`, `Shift`, `Meta`,
/// left modifiers by their generic name (`ControlLeft+KeyC` → `Ctrl+KeyC`).
/// `None` when `value` is not a chord; callers retain other payloads.
pub fn normalize_chord(value: &str) -> Option<String> {
    let mut keys = value
        .split('+')
        .map(|part| canonical_key(part.trim()))
        .collect::<Option<Vec<_>>>()?;
    let rank = |modifier: &str| {
        MODIFIER_ORDER
            .iter()
            .position(|name| modifier_name(modifier).unwrap_or(modifier) == *name)
            .unwrap_or(MODIFIER_ORDER.len())
    };
    // Only modifiers (`Ctrl`, `Shift+ControlLeft`): the same keys in any
    // order, so the last one in modifier order is the key, spelled as a
    // physical code (`Ctrl` → `ControlLeft`, `Shift+ControlLeft` →
    // `Ctrl+ShiftLeft`).
    if keys.iter().all(|key| modifier_key(key).is_some()) {
        keys.sort_by_key(|modifier| rank(modifier));
    }
    let key = keys.pop()?;
    let key = modifier_key(key).unwrap_or(key);
    for modifier in &mut keys {
        *modifier = match *modifier {
            "ControlLeft" => "Ctrl",
            "AltLeft" => "Alt",
            "ShiftLeft" => "Shift",
            "MetaLeft" => "Meta",
            other => other,
        };
    }
    keys.sort_by_key(|modifier| rank(modifier));
    keys.push(key);
    Some(keys.join("+"))
}

/// Canonical spelling of a rule trigger: each key in its catalog spelling,
/// in the given order, sided and side-neutral names kept as written
/// (`shiftleft+ctrl` → `ShiftLeft+Ctrl`). Unlike [`normalize_chord`] it never
/// turns `ShiftLeft` into `Shift`, which in a trigger means either side.
/// `None` when a part is not a key name.
pub fn normalize_trigger(value: &str) -> Option<String> {
    value
        .split('+')
        .map(|part| canonical_key(part.trim()))
        .collect::<Option<Vec<_>>>()
        .map(|keys| keys.join("+"))
}

pub fn valid_key(value: &str) -> bool {
    CATEGORIES.iter().any(|keys| keys.contains(&value))
        || crate::mapper::keys::unnamed_evdev_key(value).is_some()
}

/// Key code a chord modifier stands for: a side-neutral `Ctrl`, `Shift`,
/// `Alt` or `Meta` means the left key, a sided code means itself.
pub fn modifier_key(token: &str) -> Option<&'static str> {
    Some(match canonical_key(token)? {
        "Ctrl" | "ControlLeft" => "ControlLeft",
        "ControlRight" => "ControlRight",
        "Shift" | "ShiftLeft" => "ShiftLeft",
        "ShiftRight" => "ShiftRight",
        "Alt" | "AltLeft" => "AltLeft",
        "AltRight" => "AltRight",
        "Meta" | "MetaLeft" => "MetaLeft",
        "MetaRight" => "MetaRight",
        _ => return None,
    })
}

/// Canonical chord order of the generic modifier names.
pub const MODIFIER_ORDER: [&str; 4] = ["Ctrl", "Alt", "Shift", "Meta"];

/// Generic chord name (`Ctrl`, `Alt`, `Shift`, `Meta`) of a physical
/// modifier key code; `None` for other keys.
pub fn modifier_name(key: &str) -> Option<&'static str> {
    Some(match key {
        "ControlLeft" | "ControlRight" => "Ctrl",
        "AltLeft" | "AltRight" => "Alt",
        "ShiftLeft" | "ShiftRight" => "Shift",
        "MetaLeft" | "MetaRight" => "Meta",
        _ => return None,
    })
}

/// Whether `value` is a rule trigger: exact key codes joined by `+`.
pub fn valid_trigger(value: &str) -> bool {
    trigger_keys(value).is_some()
}

/// Side-neutral modifier names accepted in rule triggers.
pub const TRIGGER_MODIFIERS: &[&str] = &["Shift", "Ctrl", "Alt", "Meta"];

/// Number of side-neutral modifiers (`Shift`, `Ctrl`, `Alt`, `Meta`) in a trigger.
/// Rules with fewer side-neutral modifiers take priority over more generic ones.
pub fn trigger_generic_modifier_count(value: &str) -> usize {
    value
        .split('+')
        .map(str::trim)
        .filter(|key| TRIGGER_MODIFIERS.contains(key))
        .count()
}

/// Physical alternatives for a side-neutral trigger modifier.
pub fn trigger_alternatives(key: &str) -> Vec<&str> {
    match key {
        "Shift" => vec!["ShiftLeft", "ShiftRight"],
        "Ctrl" => vec!["ControlLeft", "ControlRight"],
        "Alt" => vec!["AltLeft", "AltRight"],
        "Meta" => vec!["MetaLeft", "MetaRight"],
        _ => vec![key],
    }
}

/// Expand a trigger into all concrete physical key combinations by replacing
/// side-neutral modifiers with their left/right alternatives.
pub fn expand_trigger(value: &str) -> Option<Vec<Vec<&str>>> {
    let parts = trigger_keys(value)?;
    let mut variants = vec![Vec::new()];
    for part in parts {
        variants = variants
            .into_iter()
            .flat_map(|prefix| {
                trigger_alternatives(part).into_iter().map(move |key| {
                    let mut keys = prefix.clone();
                    keys.push(key);
                    keys
                })
            })
            .collect();
    }
    Some(variants)
}

/// Trigger components, preserving side-neutral modifier names.
pub fn trigger_keys(value: &str) -> Option<Vec<&str>> {
    let mut keys = Vec::new();
    for key in value.split('+').map(str::trim) {
        let key = canonical_key(key)?;
        if (!valid_key(key) && !TRIGGER_MODIFIERS.contains(&key))
            || matches!(key, "MouseLeft" | "MouseRight" | "MouseMiddle")
            || keys.iter().any(|previous: &&str| {
                trigger_alternatives(previous)
                    .iter()
                    .any(|physical| trigger_alternatives(key).contains(physical))
            })
        {
            return None;
        }
        keys.push(key);
    }
    Some(keys)
}

/// Whether `value` is a trigger that is wrong only because it spells a
/// modifier with a generic name (`Ctrl`, `Shift`, `Alt`, `Meta`), as action
/// chords do. Editors hint to use a key code such as `ControlLeft` instead.
pub fn uses_modifier_name(value: &str) -> bool {
    trigger_keys(value).is_none() && chord_keys(value).is_some()
}

/// Key codes of an action chord (`Ctrl+Shift+KeyV`): unlike a rule trigger it
/// also accepts the side-neutral modifier names, which mean the left key.
pub fn chord_keys(value: &str) -> Option<Vec<&str>> {
    let mut keys = Vec::new();
    for part in value.split('+').map(str::trim) {
        let part = canonical_key(part)?;
        let key = modifier_key(part).unwrap_or(part);
        if !valid_key(key)
            || matches!(key, "MouseLeft" | "MouseRight" | "MouseMiddle")
            || keys.contains(&key)
        {
            return None;
        }
        keys.push(key);
    }
    Some(keys)
}

#[cfg(test)]
mod tests {

    /// `Wheel*` names are kept free for mouse wheel triggers.
    #[test]
    fn wheel_names_are_reserved() {
        for name in ["WheelUp", "WheelDown", "WheelLeft", "WheelRight"] {
            assert_eq!(canonical_key(name), None, "{name}");
        }
    }
    use super::*;
    #[test]
    fn lowercase_chords_preserve_key_identity() {
        assert_eq!(
            normalize_chord(" shift + slash ").as_deref(),
            Some("Shift+Slash")
        );
        assert_eq!(trigger_keys("shift+slash"), Some(vec!["Shift", "Slash"]));
        assert_eq!(
            chord_keys("shiftright+keya"),
            Some(vec!["ShiftRight", "KeyA"])
        );
        assert!(!valid_trigger("ctrl+controlleft"));
        assert!(normalize_chord("text:Hello").is_none());
        assert_eq!(
            normalize_chord("shiftleft+ControlRight+keyv").as_deref(),
            Some("ControlRight+Shift+KeyV")
        );
        assert_eq!(
            normalize_chord("ControlLeft").as_deref(),
            Some("ControlLeft")
        );
    }

    #[test]
    fn triggers_keep_their_sides_and_order() {
        assert_eq!(
            normalize_trigger("shiftleft + controlright").as_deref(),
            Some("ShiftLeft+ControlRight")
        );
        assert_eq!(normalize_trigger("ctrl+keya").as_deref(), Some("Ctrl+KeyA"));
        assert_eq!(normalize_trigger("Nope"), None);
    }

    #[test]
    fn modifier_only_chords_have_one_spelling() {
        for (value, canonical) in [
            ("Ctrl", "ControlLeft"),
            ("controlleft", "ControlLeft"),
            ("ShiftRight", "ShiftRight"),
            ("Shift+ControlLeft", "Ctrl+ShiftLeft"),
            ("Ctrl+ShiftLeft", "Ctrl+ShiftLeft"),
            ("ShiftLeft+Ctrl", "Ctrl+ShiftLeft"),
            ("Meta+AltRight", "AltRight+MetaLeft"),
        ] {
            assert_eq!(
                normalize_chord(value).as_deref(),
                Some(canonical),
                "{value}"
            );
        }
    }

    #[test]
    fn required_keys_and_rule_triggers() {
        assert!(valid_key("MouseLeft"));
        assert!(valid_trigger("F13"));
        assert!(valid_trigger("ControlLeft+KeyA"));
        assert!(valid_trigger("ShiftLeft+ControlRight"));
        assert!(valid_trigger("Ctrl+KeyA"));
        assert!(valid_trigger("Control+KeyA"));
        assert!(!valid_trigger("Ctrl+ControlLeft"));
        assert!(valid_trigger("ControlLeft + KeyA"));
        assert!(!valid_trigger("KeyA+"));
        for value in [
            "",
            "NotAKey",
            "MouseLeft",
            "MouseRight",
            "MouseMiddle",
            "Super+KeyA",
            "Win+KeyA",
            "AltGr+KeyA",
        ] {
            assert!(!valid_trigger(value));
        }
    }

    #[test]
    fn modifier_names_are_preserved_in_triggers() {
        for value in ["Ctrl+KeyA", "Shift", "Alt+Meta", "ControlLeft+Alt"] {
            assert!(valid_trigger(value), "{value}");
            assert!(!uses_modifier_name(value), "{value}");
        }
        for value in [
            "ControlLeft+KeyA",
            "",
            "NotAKey",
            "Ctrl+NotAKey",
            "Control+KeyA",
        ] {
            assert!(!uses_modifier_name(value), "{value}");
        }
        assert_eq!(chord_keys("Ctrl + KeyA"), Some(vec!["ControlLeft", "KeyA"]));
    }

    #[test]
    fn modifier_names() {
        assert_eq!(modifier_key("Ctrl"), Some("ControlLeft"));
        assert_eq!(modifier_key("Control"), Some("ControlLeft"));
        assert_eq!(modifier_key("MetaRight"), Some("MetaRight"));
        assert_eq!(
            normalize_trigger("Control+KeyQ").as_deref(),
            Some("Ctrl+KeyQ")
        );
        assert_eq!(
            normalize_chord("Control+KeyC").as_deref(),
            Some("Ctrl+KeyC")
        );
        assert!(!valid_trigger("Control+ControlLeft"));
        assert!(!valid_trigger("Control+Ctrl"));
        for token in ["Super", "Win", "Cmd", "AltGr", "CapsLock", "KeyA"] {
            assert_eq!(modifier_key(token), None);
        }
    }

    #[test]
    fn complete_catalog_has_unique_key_codes() {
        assert_eq!(
            CATEGORIES.iter().map(|c| c.len()).collect::<Vec<_>>(),
            [48, 9, 35, 29, 36, 44, 16, 69]
        );
        let keys: Vec<_> = CATEGORIES
            .iter()
            .flat_map(|keys| keys.iter())
            .copied()
            .collect();
        let unique: std::collections::HashSet<_> = keys.iter().copied().collect();
        assert_eq!(keys.len(), unique.len());
    }
}
