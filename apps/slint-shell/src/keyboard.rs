//! Physical keyboard grids shown by the editor and their key labels.
//!
//! Key codes follow `KeyboardEvent.code`; every grid lists
//! codes only, labels come from [`label`].

mod evdev_names;

/// Base keyboard page: 5 rows × 16 caps.
pub const BASE_COLUMNS: usize = 16;
pub const BASE: [&str; 80] = [
    "Escape",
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
    "PrintScreen",
    "ScrollLock",
    "Pause", //
    "Backquote",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Digit5",
    "Digit6",
    "Digit7",
    "Digit8",
    "Digit9",
    "Digit0",
    "Minus",
    "Equal",
    "Backspace",
    "Insert",
    "Home", //
    "Tab",
    "KeyQ",
    "KeyW",
    "KeyE",
    "KeyR",
    "KeyT",
    "KeyY",
    "KeyU",
    "KeyI",
    "KeyO",
    "KeyP",
    "BracketLeft",
    "BracketRight",
    "Backslash",
    "Delete",
    "End", //
    "CapsLock",
    "KeyA",
    "KeyS",
    "KeyD",
    "KeyF",
    "KeyG",
    "KeyH",
    "KeyJ",
    "KeyK",
    "KeyL",
    "Semicolon",
    "Quote",
    "Enter",
    "PageUp",
    "PageDown",
    "ArrowUp", //
    "ShiftLeft",
    "KeyZ",
    "KeyX",
    "KeyC",
    "KeyV",
    "KeyB",
    "KeyN",
    "KeyM",
    "Comma",
    "Period",
    "Slash",
    "AltLeft",
    "Space",
    "ArrowLeft",
    "ArrowDown",
    "ArrowRight",
];

/// Layer grids, split by hand; the last row of each hand is the thumb row.
pub use tecloid_core::config::layer_grid::{LEFT_COLUMNS, LEFT_HAND, RIGHT_COLUMNS, RIGHT_HAND};

/// Every layer key in index order: left hand rows, then right hand rows.
pub use tecloid_core::config::layer_grid::keys as layer_keys;

pub fn layer_key(index: i32) -> Option<&'static str> {
    usize::try_from(index)
        .ok()
        .and_then(|index| layer_keys().nth(index))
}

pub fn base_key(index: i32) -> Option<&'static str> {
    usize::try_from(index)
        .ok()
        .and_then(|index| BASE.get(index).copied())
}

/// Display a key or chord containing an uncatalogued evdev code.
pub fn evdev_label(value: &str) -> Option<String> {
    if !value.contains("Evdev0x") {
        return None;
    }
    use tecloid_core::{config::key_catalog::canonical_key, mapper::keys::code_to_key};
    let mut has_evdev = false;
    let mut labels = Vec::new();
    for part in value.split('+') {
        let key = canonical_key(part.trim())?;
        if key.starts_with("Evdev0x") {
            let code = code_to_key(key)?.code();
            let label = evdev_names::name(code).unwrap_or("evdev");
            labels.push(format!("{label} (0x{code:03x})"));
            has_evdev = true;
        } else {
            labels.push(key.to_owned());
        }
    }
    has_evdev.then(|| labels.join("+"))
}

/// Short US-layout label of a key code.
pub fn label(code: &str) -> &str {
    if let Some(letter) = code.strip_prefix("Key") {
        return letter;
    }
    if let Some(digit) = code.strip_prefix("Digit") {
        return digit;
    }
    match code {
        "Escape" => "Esc",
        "PrintScreen" => "PrtSc",
        "ScrollLock" => "ScrL",
        "Backquote" => "`",
        "Minus" => "-",
        "Equal" => "=",
        "Backspace" => "Bksp",
        "Insert" => "Ins",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backslash" => "\\",
        "Delete" => "Del",
        "CapsLock" => "Caps",
        "Semicolon" => ";",
        "Quote" => "'",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "ArrowUp" => "↑",
        "ArrowDown" => "↓",
        "ArrowLeft" => "←",
        "ArrowRight" => "→",
        "ShiftLeft" | "ShiftRight" => "Shift",
        "ControlLeft" | "ControlRight" => "Ctrl",
        "AltLeft" | "AltRight" => "Alt",
        "MetaLeft" | "MetaRight" => "Meta",
        "ContextMenu" => "☰",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tecloid_core::config::key_catalog::CATEGORIES;

    #[test]
    fn uncatalogued_keys_show_the_kernel_name_and_code() {
        assert_eq!(
            evdev_label("Ctrl+Evdev0x290").as_deref(),
            Some("Ctrl+KEY_MACRO1 (0x290)")
        );
        assert_eq!(evdev_label("Evdev0x2bf").as_deref(), Some("evdev (0x2bf)"));
        assert_eq!(evdev_label("Evdev0x01e"), None);
        assert_eq!(evdev_label("text: example+Evdev0x290"), None);
    }

    #[test]
    fn grids_use_catalog_keys_once() {
        let known = |code: &str| CATEGORIES.iter().any(|keys| keys.contains(&code));
        for code in BASE.iter().copied().chain(layer_keys()) {
            assert!(known(code), "{code} is not in the key catalog");
        }
        let mut layer: Vec<_> = layer_keys().collect();
        let count = layer.len();
        layer.sort_unstable();
        layer.dedup();
        assert_eq!(layer.len(), count);
        assert_eq!(BASE.len() % BASE_COLUMNS, 0);
    }

    #[test]
    fn labels_and_lookups() {
        assert_eq!(label("KeyQ"), "Q");
        assert_eq!(label("Digit7"), "7");
        assert_eq!(label("ControlRight"), "Ctrl");
        assert_eq!(layer_key(0), Some("Backquote"));
        assert_eq!(layer_key(-1), None);
        assert_eq!(base_key(33), Some("KeyQ"));
        assert_eq!(base_key(80), None);
    }
}
