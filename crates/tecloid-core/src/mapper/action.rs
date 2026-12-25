//! Parse user-facing action strings (from config.json) into a concrete
//! sequence of key events the mapper should emit.

use super::keys::code_to_key;
use super::system::{ProcessInvocation, SystemAction};
use crate::mapper::key_code::KeyCode;
use crate::config::actions::Action;
use std::time::Duration;

/// A keystroke = optional modifiers + one main key.
#[derive(Clone, Debug)]
pub struct Keystroke {
    pub mods: Vec<KeyCode>,
    pub key: KeyCode,
}

/// A single step of a macro. Macros may mix raw keystrokes with
/// system/app invocations (e.g. `sys:switchToDesktop1`, `app:showQuickMenu1`) and explicit
/// text literals (`text:TODO: `).
#[derive(Clone, Debug)]
pub enum MacroStepItem {
    Stroke(Keystroke),
    System(SystemAction),
    Command(ProcessInvocation),
    Literal(String),
    Pause(Duration),
    /// A step this OS or desktop cannot run; the macro is skipped as a whole.
    Unavailable(String),
}

pub fn explicit_text(action: &str) -> Option<String> {
    match Action::parse(Some(action)) {
        Action::Text(text) => Some(text),
        _ => None,
    }
}

pub fn explicit_pause(action: &str) -> Option<Duration> {
    match Action::parse(Some(action)) {
        Action::Pause(ms) => pause_duration(&ms),
        _ => None,
    }
}

/// Duration of a `pause:` payload: plain digits within
/// [`crate::config::timing::PAUSE`], the same rule the macro editor applies.
pub fn pause_duration(ms: &str) -> Option<Duration> {
    crate::config::timing::PAUSE
        .parse(ms)
        .map(Duration::from_millis)
}

/// Parse an action like:
///   "Escape", "ArrowLeft", "Ctrl+KeyC", "Shift+Tab", "Digit1"
///
/// Returns None if the action is unknown / not supported yet.
pub fn parse_action(action: &str) -> Option<Keystroke> {
    let normalized = crate::config::key_catalog::normalize_chord(action);
    let trimmed = normalized.as_deref().unwrap_or(action).trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle "Mod+Mod+Key" combos.
    if trimmed.contains('+') && trimmed.len() > 1 {
        let parts: Vec<&str> = trimmed.split('+').map(|p| p.trim()).collect();
        if let Some((key_part, mod_parts)) = parts.split_last()
            && !mod_parts.is_empty()
        {
            let mut mods = Vec::with_capacity(mod_parts.len());
            for m in mod_parts {
                let k = parse_modifier(m)?;
                mods.push(k);
            }
            let key = parse_single(key_part)?;
            return Some(Keystroke { mods, key });
        }
    }

    let key = parse_single(trimmed)?;
    Some(Keystroke { mods: vec![], key })
}

fn parse_modifier(token: &str) -> Option<KeyCode> {
    crate::config::key_catalog::modifier_key(token).and_then(code_to_key)
}

fn parse_single(token: &str) -> Option<KeyCode> {
    code_to_key(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercase_chord_matches_canonical_stroke() {
        let lower = parse_action("shiftright+slash").unwrap();
        let canonical = parse_action("ShiftRight+Slash").unwrap();
        assert_eq!(lower.mods, canonical.mods);
        assert_eq!(lower.key, canonical.key);
    }

    #[test]
    fn explicit_text_extracts_after_prefix() {
        assert_eq!(explicit_text("text:hello"), Some("hello".into()));
    }

    #[test]
    fn explicit_text_returns_none_without_prefix() {
        assert_eq!(explicit_text("hello"), None);
    }

    #[test]
    fn explicit_text_preserves_payload_whitespace() {
        assert_eq!(explicit_text("text:hello  "), Some("hello  ".into()));
        assert_eq!(explicit_text("  text:hello"), None);
        for text in [" ", "   ", "  a  b  ", "a\nb\n", "\t\n", "Привет 👋"] {
            assert_eq!(explicit_text(&format!("text:{text}")), Some(text.into()));
        }
    }

    #[test]
    fn pause_follows_the_macro_editor_range() {
        assert_eq!(explicit_pause("pause:1"), Some(Duration::from_millis(1)));
        assert_eq!(
            explicit_pause("pause:10000"),
            Some(Duration::from_millis(10_000))
        );
        for raw in [" pause:5", "pause:5 ", "pause:0", "pause:10001", "pause:+5", "pause:", "pause:-1"] {
            assert_eq!(explicit_pause(raw), None, "{raw}");
        }
    }

    #[test]
    fn parse_single_key() {
        let k = parse_action("Escape").unwrap();
        assert_eq!(k.key, KeyCode::KEY_ESC);
        assert!(k.mods.is_empty());
    }

    #[test]
    fn parse_modifier_plus_key() {
        let k = parse_action("Ctrl+KeyC").unwrap();
        assert_eq!(k.key, KeyCode::KEY_C);
        assert_eq!(k.mods, vec![KeyCode::KEY_LEFTCTRL]);
    }

    #[test]
    fn parse_multiple_modifiers() {
        let k = parse_action("Ctrl+Shift+Tab").unwrap();
        assert_eq!(k.key, KeyCode::KEY_TAB);
        assert_eq!(k.mods, vec![KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTSHIFT]);
    }

    #[test]
    fn parse_unknown_key_returns_none() {
        assert!(parse_action("UnknownKey").is_none());
    }

    #[test]
    fn parse_empty_returns_none() {
        assert!(parse_action("").is_none());
    }

    #[test]
    fn parse_modifier_aliases() {
        assert_eq!(parse_modifier("Ctrl"), Some(KeyCode::KEY_LEFTCTRL));
        assert_eq!(parse_modifier("ControlLeft"), Some(KeyCode::KEY_LEFTCTRL));
        assert_eq!(parse_modifier("Control"), Some(KeyCode::KEY_LEFTCTRL));
        assert_eq!(parse_modifier("ControlRight"), Some(KeyCode::KEY_RIGHTCTRL));
        assert_eq!(parse_modifier("Shift"), Some(KeyCode::KEY_LEFTSHIFT));
        assert_eq!(parse_modifier("ShiftLeft"), Some(KeyCode::KEY_LEFTSHIFT));
        assert_eq!(parse_modifier("ShiftRight"), Some(KeyCode::KEY_RIGHTSHIFT));
        assert_eq!(parse_modifier("Alt"), Some(KeyCode::KEY_LEFTALT));
        assert_eq!(parse_modifier("AltLeft"), Some(KeyCode::KEY_LEFTALT));
        assert_eq!(parse_modifier("AltRight"), Some(KeyCode::KEY_RIGHTALT));
        assert_eq!(parse_modifier("Meta"), Some(KeyCode::KEY_LEFTMETA));
        assert_eq!(parse_modifier("MetaLeft"), Some(KeyCode::KEY_LEFTMETA));
        assert_eq!(parse_modifier("MetaRight"), Some(KeyCode::KEY_RIGHTMETA));
    }

    #[test]
    fn parse_unknown_modifier_returns_none() {
        for token in ["Cmd", "AltGr", "Super", "Win"] {
            assert!(parse_modifier(token).is_none());
        }
    }
}

/// Whether a synthetic stroke requests copying (including terminal Ctrl+Shift+C).
pub(super) fn is_copy_stroke(stroke: &Keystroke) -> bool {
    is_copy_stroke_with_held(stroke, &[])
}

/// Whether `stroke` (plus any modifiers already held virtually) requests copying.
pub(super) fn is_copy_stroke_with_held(stroke: &Keystroke, held: &[KeyCode]) -> bool {
    use super::key_code::KeyCode;
    let control = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL);
    let shift = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT);
    let mut mods = stroke.mods.iter().chain(held.iter());
    if stroke.key == KeyCode::KEY_COPY {
        return mods.next().is_none();
    }
    let has_ctrl = stroke.mods.iter().chain(held.iter()).any(control);
    has_ctrl
        && match stroke.key {
            KeyCode::KEY_INSERT => stroke.mods.iter().chain(held.iter()).all(control),
            KeyCode::KEY_C => stroke
                .mods
                .iter()
                .chain(held.iter())
                .all(|key| control(key) || shift(key)),
            _ => false,
        }
}

pub(super) fn is_cut_stroke(stroke: &Keystroke) -> bool {
    is_cut_stroke_with_held(stroke, &[])
}

/// Whether `stroke` (plus any modifiers already held virtually) requests cutting.
pub(super) fn is_cut_stroke_with_held(stroke: &Keystroke, held: &[KeyCode]) -> bool {
    use super::key_code::KeyCode;
    let control = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL);
    let shift = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT);
    if stroke.key == KeyCode::KEY_CUT {
        return stroke.mods.is_empty() && held.is_empty();
    }
    match stroke.key {
        KeyCode::KEY_X => {
            stroke.mods.iter().chain(held.iter()).any(control)
                && stroke
                    .mods
                    .iter()
                    .chain(held.iter())
                    .all(|key| control(key) || shift(key))
        }
        KeyCode::KEY_DELETE => {
            stroke.mods.iter().chain(held.iter()).any(shift)
                && stroke.mods.iter().chain(held.iter()).all(shift)
        }
        _ => false,
    }
}

/// Whether `stroke` (plus any modifiers already held virtually) requests pasting.
pub(super) fn is_paste_stroke_with_held(stroke: &Keystroke, held: &[KeyCode]) -> bool {
    use super::key_code::KeyCode;
    let control = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL);
    let shift = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT);
    if stroke.key == KeyCode::KEY_PASTE {
        return stroke.mods.is_empty() && held.is_empty();
    }
    match stroke.key {
        KeyCode::KEY_V => {
            stroke.mods.iter().chain(held.iter()).any(control)
                && stroke
                    .mods
                    .iter()
                    .chain(held.iter())
                    .all(|key| control(key) || shift(key))
        }
        KeyCode::KEY_INSERT => {
            stroke.mods.iter().chain(held.iter()).any(shift)
                && stroke.mods.iter().chain(held.iter()).all(shift)
        }
        _ => false,
    }
}

/// Keystroke that commonly moves keyboard focus away from the current window
/// or tab (window/tab switchers, tab/window close, taskbar shortcuts, app
/// launchers, desktop switches, lock/launch keys).
pub(super) fn is_focus_switch_stroke(stroke: &Keystroke) -> bool {
    is_focus_switch_stroke_with_held(stroke, &[])
}

pub(super) fn is_focus_switch_stroke_with_held(stroke: &Keystroke, held: &[KeyCode]) -> bool {
    use super::key_code::KeyCode;
    let alt = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTALT | KeyCode::KEY_RIGHTALT);
    let ctrl = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL);
    let meta = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTMETA | KeyCode::KEY_RIGHTMETA);
    let shift = |key: &KeyCode| matches!(*key, KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT);
    let any_mod = |pred: &dyn Fn(&KeyCode) -> bool| stroke.mods.iter().chain(held.iter()).any(pred);
    let all_mods = |pred: &dyn Fn(&KeyCode) -> bool| stroke.mods.iter().chain(held.iter()).all(pred);
    let no_mods = stroke.mods.is_empty() && held.is_empty();
    match stroke.key {
        KeyCode::KEY_TAB => {
            (any_mod(&alt) && all_mods(&|k| alt(k) || shift(k)))
                || (any_mod(&meta) && all_mods(&|k| meta(k) || shift(k)))
                || (any_mod(&ctrl) && all_mods(&|k| ctrl(k) || shift(k)))
        }
        KeyCode::KEY_GRAVE => any_mod(&alt) && all_mods(&|k| alt(k) || shift(k)),
        KeyCode::KEY_F2 => any_mod(&alt) && all_mods(&alt),
        KeyCode::KEY_F4 => {
            (any_mod(&alt) && all_mods(&alt)) || (any_mod(&ctrl) && all_mods(&ctrl))
        }
        KeyCode::KEY_ESC => {
            (any_mod(&ctrl) && all_mods(&ctrl))
                || (any_mod(&alt) && all_mods(&|k| alt(k) || shift(k)))
        }
        KeyCode::KEY_SPACE => {
            (any_mod(&alt) && all_mods(&alt)) || (any_mod(&meta) && all_mods(&meta))
        }
        KeyCode::KEY_W => any_mod(&ctrl) && all_mods(&|k| ctrl(k) || shift(k)),
        KeyCode::KEY_T => any_mod(&ctrl) && all_mods(&ctrl),
        KeyCode::KEY_PAGEUP | KeyCode::KEY_PAGEDOWN => {
            (any_mod(&ctrl) && all_mods(&ctrl)) || (any_mod(&meta) && all_mods(&meta))
        }
        KeyCode::KEY_LEFT | KeyCode::KEY_RIGHT | KeyCode::KEY_UP | KeyCode::KEY_DOWN => {
            any_mod(&ctrl)
                && ((any_mod(&alt) && all_mods(&|k| ctrl(k) || alt(k)))
                    || (any_mod(&meta) && all_mods(&|k| ctrl(k) || meta(k))))
        }
        KeyCode::KEY_0
        | KeyCode::KEY_1
        | KeyCode::KEY_2
        | KeyCode::KEY_3
        | KeyCode::KEY_4
        | KeyCode::KEY_5
        | KeyCode::KEY_6
        | KeyCode::KEY_7
        | KeyCode::KEY_8
        | KeyCode::KEY_9
        | KeyCode::KEY_D
        | KeyCode::KEY_E
        | KeyCode::KEY_L
        | KeyCode::KEY_R
        | KeyCode::KEY_V => any_mod(&meta) && all_mods(&meta),
        KeyCode::KEY_LEFTMETA
        | KeyCode::KEY_RIGHTMETA
        | KeyCode::KEY_SCALE
        | KeyCode::KEY_APPSELECT
        | KeyCode::KEY_CYCLEWINDOWS
        | KeyCode::KEY_CLOSE
        | KeyCode::KEY_COFFEE
        | KeyCode::KEY_SLEEP
        | KeyCode::KEY_SUSPEND
        | KeyCode::KEY_HOMEPAGE
        | KeyCode::KEY_CALC
        | KeyCode::KEY_MAIL
        | KeyCode::KEY_WWW
        | KeyCode::KEY_FILE
        | KeyCode::KEY_ASSISTANT
        | KeyCode::KEY_CONTROLPANEL => no_mods,
        key if key == KeyCode::new(0x0cc) => no_mods, // KEY_ALL_APPLICATIONS
        _ => false,
    }
}

#[cfg(test)]
mod copy_tests {
    use super::*;
    #[test]
    fn copy_shortcuts_exclude_paste_and_extra_modifiers() {
        for action in ["Ctrl+KeyC", "Ctrl+Shift+KeyC", "Ctrl+Insert", "Copy"] {
            assert!(is_copy_stroke(&parse_action(action).unwrap()));
        }
        for action in ["Ctrl+KeyV", "Alt+Ctrl+KeyC", "KeyC", "Meta+KeyC", "Ctrl+Shift+Insert"] {
            assert!(!is_copy_stroke(&parse_action(action).unwrap()));
        }
    }

    #[test]
    fn paste_and_held_modifier_strokes_are_detected() {
        let bare_c = parse_action("KeyC").unwrap();
        let bare_v = parse_action("KeyV").unwrap();
        let bare_ins = parse_action("Insert").unwrap();
        assert!(is_copy_stroke_with_held(&bare_c, &[KeyCode::KEY_LEFTCTRL]));
        assert!(is_paste_stroke_with_held(&bare_v, &[KeyCode::KEY_LEFTCTRL]));
        assert!(is_paste_stroke_with_held(&bare_v, &[KeyCode::KEY_LEFTCTRL, KeyCode::KEY_LEFTSHIFT]));
        assert!(is_paste_stroke_with_held(&bare_ins, &[KeyCode::KEY_LEFTSHIFT]));
        assert!(!is_paste_stroke_with_held(&bare_v, &[]));
        for action in ["Ctrl+KeyV", "Ctrl+Shift+KeyV", "Shift+Insert", "Paste"] {
            assert!(is_paste_stroke_with_held(&parse_action(action).unwrap(), &[]));
        }
        for action in ["Ctrl+Alt+ArrowRight", "Ctrl+Meta+ArrowLeft", "Ctrl+Escape"] {
            assert!(is_focus_switch_stroke(&parse_action(action).unwrap()));
        }
    }

    #[test]
    fn focus_switch_and_tab_shortcuts_are_detected() {
        for action in [
            "Alt+Tab",
            "Alt+Shift+Tab",
            "Alt+F4",
            "Alt+Escape",
            "Alt+Shift+Escape",
            "Alt+Backquote",
            "Alt+Shift+Backquote",
            "Alt+F2",
            "Alt+Space",
            "Meta+Tab",
            "Meta+Space",
            "Meta+KeyD",
            "Meta+KeyE",
            "Meta+KeyL",
            "Meta+KeyR",
            "Meta+PageUp",
            "Meta+PageDown",
            "Ctrl+KeyW",
            "Ctrl+Shift+KeyW",
            "Ctrl+F4",
            "Ctrl+Tab",
            "Ctrl+Shift+Tab",
            "Ctrl+PageUp",
            "Ctrl+PageDown",
            "Ctrl+KeyT",
            "Close",
            "Sleep",
            "LaunchApp2",
        ] {
            let ks = parse_action(action).unwrap_or_else(|| panic!("parse {action}"));
            assert!(is_focus_switch_stroke(&ks), "{action} should be detected");
        }

        // Held modifier form catches raw key presses under a held Ctrl/Alt/Meta.
        assert!(is_focus_switch_stroke_with_held(
            &parse_action("KeyW").unwrap(),
            &[KeyCode::KEY_LEFTCTRL]
        ));
        assert!(is_focus_switch_stroke_with_held(
            &parse_action("Tab").unwrap(),
            &[KeyCode::KEY_LEFTCTRL]
        ));

        for ordinary in ["KeyW", "Tab", "Ctrl+KeyS", "Ctrl+KeyA", "Alt+KeyF", "Shift+Tab"] {
            let ks = parse_action(ordinary).unwrap();
            assert!(!is_focus_switch_stroke(&ks), "{ordinary} should not trigger copy wait");
        }
    }
}
