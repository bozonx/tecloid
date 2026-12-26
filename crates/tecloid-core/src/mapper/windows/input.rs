//! `SendInput` helpers: key transitions, system shortcuts and Unicode text.
//! Every event carries [`INJECTED_MARK`]; the hook ignores injected input,
//! so the mapper never processes its own output.

use super::super::key_code::KeyCode;
use super::super::scancode::{NativeKey, to_native};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, KEYEVENTF_UNICODE,
    MOUSE_EVENT_FLAGS, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
    VK_RETURN, VK_TAB,
};

/// Pause after each `VK_PACKET` unit; see `type_unicode`.
const VK_PACKET_DELAY: std::time::Duration = std::time::Duration::from_millis(30);

/// `dwExtraInfo` of events the mapper injects ("Tecloid!").
pub(super) const INJECTED_MARK: usize = 0x4c48_4321;

/// Unassigned virtual key sent before releasing Win or Alt on their own, so
/// the release does not open the Start menu or a menu bar.
const MASK_KEY: u16 = 0xe8;

/// Modifiers with their virtual keys, as `GetAsyncKeyState` reports them.
const MODIFIERS: [(KeyCode, i32); 8] = [
    (KeyCode::KEY_LEFTSHIFT, 0xa0),
    (KeyCode::KEY_RIGHTSHIFT, 0xa1),
    (KeyCode::KEY_LEFTCTRL, 0xa2),
    (KeyCode::KEY_RIGHTCTRL, 0xa3),
    (KeyCode::KEY_LEFTALT, 0xa4),
    (KeyCode::KEY_RIGHTALT, 0xa5),
    (KeyCode::KEY_LEFTMETA, 0x5b),
    (KeyCode::KEY_RIGHTMETA, 0x5c),
];

pub(super) fn keyboard(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: INJECTED_MARK,
            },
        },
    }
}

pub(super) fn mouse(flags: MOUSE_EVENT_FLAGS, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                mouseData: data,
                dwExtraInfo: INJECTED_MARK,
                ..Default::default()
            },
        },
    }
}

pub(super) fn scroll(delta: i16, horizontal: bool) -> INPUT {
    let flags = if horizontal {
        MOUSEEVENTF_HWHEEL
    } else {
        MOUSEEVENTF_WHEEL
    };
    mouse(flags, i32::from(delta) as u32)
}

fn button(key: KeyCode, down: bool) -> Option<INPUT> {
    let (press, release, data) = match key {
        KeyCode::BTN_LEFT => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
        KeyCode::BTN_RIGHT => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
        KeyCode::BTN_MIDDLE => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
        KeyCode::BTN_SIDE => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 1),
        KeyCode::BTN_EXTRA => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 2),
        _ => return None,
    };
    Some(mouse(if down { press } else { release }, data))
}

/// One key or button transition, or `None` without a Windows equivalent.
pub(super) fn key(key: KeyCode, down: bool) -> Option<INPUT> {
    if let Some(button) = button(key, down) {
        return Some(button);
    }
    let up = if down {
        KEYBD_EVENT_FLAGS(0)
    } else {
        KEYEVENTF_KEYUP
    };
    let extended = |extended: bool| {
        if extended {
            KEYEVENTF_EXTENDEDKEY
        } else {
            KEYBD_EVENT_FLAGS(0)
        }
    };
    Some(match to_native(key)? {
        NativeKey::Scan { code, extended: e } => {
            keyboard(0, code, KEYEVENTF_SCANCODE | extended(e) | up)
        }
        NativeKey::Virtual {
            vk,
            scan,
            extended: e,
        } => keyboard(vk, scan, extended(e) | up),
    })
}

/// Serializes `SendInput` batches and multi-step synthetic shortcuts across
/// `tecloid-mapper`, `tecloid-win-sys` and `tecloid-text` so a background
/// system shortcut cannot interleave its temporary modifier releases with
/// foreground keystrokes.
static SEND_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn send_locked(inputs: &[INPUT]) -> Result<(), String> {
    if inputs.is_empty() {
        return Ok(());
    }
    super::guard::send(inputs, || {
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err(format!(
                "SendInput accepted {sent} of {} events: {}",
                inputs.len(),
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    })
}

/// Emit a tap of the unassigned mask key so releasing a held `Win` or `Alt`
/// does not open the Start menu or activate a window's menu bar.
pub(super) fn mask_modifier_release() -> Result<(), String> {
    send(&[
        keyboard(MASK_KEY, 0, KEYBD_EVENT_FLAGS(0)),
        keyboard(MASK_KEY, 0, KEYEVENTF_KEYUP),
    ])
}

/// Inject `inputs`; partial injection is an error (UIPI or a secure
/// desktop can block input).
pub(super) fn send(inputs: &[INPUT]) -> Result<(), String> {
    if inputs.is_empty() {
        return Ok(());
    }
    let _guard = SEND_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    send_locked(inputs)
}

fn is_down(vk: i32) -> bool {
    // The high bit is the current state; physical keys are swallowed by
    // the hook, so this is the state the mapper injected.
    (unsafe { GetAsyncKeyState(vk) }) < 0
}

pub(crate) fn paste_shortcut() -> Result<(), String> {
    use crate::mapper::shortcuts::{EditCommand, edit_keystroke};
    let keys = edit_keystroke(EditCommand::Paste).ok_or("no paste shortcut for this window")?;
    shortcut(&keys.mods, keys.key)
}

/// Press `mods` + `key` as a system shortcut. Modifiers held at that moment
/// are released first and pressed again afterwards, so a held Ctrl does not
/// turn Win+D into another shortcut.
pub(super) fn shortcut(mods: &[KeyCode], main: KeyCode) -> Result<(), String> {
    let _guard = SEND_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let held: Vec<KeyCode> = MODIFIERS
        .iter()
        .filter(|(_, vk)| is_down(*vk))
        .map(|(key, _)| *key)
        .collect();
    let mut down = Vec::new();
    if held.iter().any(|key| {
        matches!(
            *key,
            KeyCode::KEY_LEFTMETA
                | KeyCode::KEY_RIGHTMETA
                | KeyCode::KEY_LEFTALT
                | KeyCode::KEY_RIGHTALT
        )
    }) {
        down.push(keyboard(MASK_KEY, 0, KEYBD_EVENT_FLAGS(0)));
        down.push(keyboard(MASK_KEY, 0, KEYEVENTF_KEYUP));
    }
    down.extend(held.iter().filter_map(|k| key(*k, false)));
    down.extend(mods.iter().filter_map(|k| key(*k, true)));
    down.extend(key(main, true));
    send_locked(&down)?;
    // Non-zero hold duration so shell shortcuts do not coalesce down+up.
    std::thread::sleep(std::time::Duration::from_millis(1));
    let mut up = Vec::new();
    up.extend(key(main, false));
    // Mask a synthetic Win release in case the shell did not consume the chord
    // (e.g. Win+Shift+Right on a single monitor), preventing the Start menu.
    if mods
        .iter()
        .any(|k| matches!(*k, KeyCode::KEY_LEFTMETA | KeyCode::KEY_RIGHTMETA))
    {
        up.push(keyboard(MASK_KEY, 0, KEYBD_EVENT_FLAGS(0)));
        up.push(keyboard(MASK_KEY, 0, KEYEVENTF_KEYUP));
    }
    up.extend(mods.iter().rev().filter_map(|k| key(*k, false)));
    up.extend(held.iter().filter_map(|k| key(*k, true)));
    send_locked(&up)
}

/// Type `text` as Unicode characters, independent of the keyboard layout.
/// `valid` is checked before each Unicode scalar so a focus change stops input.
pub fn type_unicode(text: &str, valid: impl FnMut() -> bool) -> Result<(), String> {
    type_unicode_with_progress(text, valid, || {})
}

/// Native Unicode input with progress reported after each successfully sent unit.
pub fn type_unicode_with_progress(
    text: &str,
    mut valid: impl FnMut() -> bool,
    mut progress: impl FnMut(),
) -> Result<(), String> {
    if text.contains('\0') {
        return Err("NUL cannot be typed into native text fields".into());
    }
    let text = text.replace("\r\n", "\n");
    for ch in text.chars() {
        let mut units = [0; 2];
        let inputs: Vec<INPUT> = match ch {
            '\n' | '\r' | '\t' => {
                let vk = if ch == '\t' { VK_TAB } else { VK_RETURN };
                vec![
                    keyboard(vk.0, 0, KEYBD_EVENT_FLAGS(0)),
                    keyboard(vk.0, 0, KEYEVENTF_KEYUP),
                ]
            }
            _ => ch
                .encode_utf16(&mut units)
                .iter()
                .flat_map(|unit| {
                    [
                        keyboard(0, *unit, KEYEVENTF_UNICODE),
                        keyboard(0, *unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
                    ]
                })
                .collect(),
        };
        if !valid() {
            return Err("text input cancelled: the focused window changed".into());
        }
        // Keep a surrogate pair together when cancellation arrives mid-character.
        for pair in inputs.as_chunks::<2>().0 {
            if let Err(error) = send(pair) {
                // Release any accepted key-down before reporting partial injection.
                let _ = send(&pair[1..]);
                return Err(error);
            }
            progress();
            // WinUI translates VK_PACKET asynchronously from keyboard state.
            // Each UTF-16 unit must be consumed before the next replaces it.
            std::thread::sleep(VK_PACKET_DELAY);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_injection_keeps_keypad_and_extended_flags_distinct() {
        for (code, scan, extended) in [
            (KeyCode::KEY_KP7, 0x47, false),
            (KeyCode::KEY_HOME, 0x47, true),
            (KeyCode::KEY_RIGHTCTRL, 0x1d, true),
        ] {
            for down in [true, false] {
                let event = key(code, down).unwrap();
                assert!(event.r#type == INPUT_KEYBOARD);
                // The type tag establishes which union field is present.
                let keyboard = unsafe { event.Anonymous.ki };
                assert_eq!(keyboard.wVk.0, 0);
                assert_eq!(keyboard.wScan, scan);
                assert_eq!(keyboard.dwExtraInfo, INJECTED_MARK);
                assert!(keyboard.dwFlags.contains(KEYEVENTF_SCANCODE));
                assert_eq!(keyboard.dwFlags.contains(KEYEVENTF_EXTENDEDKEY), extended);
                assert_eq!(keyboard.dwFlags.contains(KEYEVENTF_KEYUP), !down);
            }
        }
    }
}
