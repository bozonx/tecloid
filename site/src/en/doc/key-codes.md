---
title: Key codes, modifiers, and shortcuts
description: How key codes, modifiers, keyboard shortcuts, and capturing non-standard keys work in Tecloid.
---
# Key codes, modifiers, and shortcuts

Key codes are used to specify keys and shortcuts in triggers and in actions that simulate key combinations.

## How key codes work in Tecloid

- Most codes in Tecloid follow the [W3C UI Events KeyboardEvent code Values](https://www.w3.org/TR/uievents-code/) standard
- Triggers can also use [non-standard codes](#custom-keys) reported by connected devices
- A code in Tecloid is a readable name replacing a numeric code for a physical key position. Tecloid's text codes are universal and cross-platform
- Letter keys use the `Key` prefix: write `KeyA`, not `A`. This identifies the key sitting in the `A` position on an English QWERTY layout, regardless of which keyboard layout is currently active
- Top-row number keys use the `Digit` prefix: `Digit0`…`Digit9`

To specify a key that types a symbol on a QWERTY keyboard, enter its code rather than the symbol itself:


| Symbol | Code           |
| ------ | -------------- |
| \`     | `Backquote`    |
| -      | `Minus`        |
| =      | `Equal`        |
| \[     | `BracketLeft`  |
| \]     | `BracketRight` |
| \\     | `Backslash`    |
| ;      | `Semicolon`    |
| '      | `Quote`        |
| ,      | `Comma`        |
| .      | `Period`       |
| /      | `Slash`        |


Extra keys have their own codes too. `IntlBackslash` is the key between left `Shift` and `Z` on ISO keyboards. On Japanese keyboards, `IntlYen` sits next to `Backspace`, and `IntlRo` sits next to right `Shift`. `IntlRo` also appears on Brazilian keyboards.

## How to find a key code

- **By capturing it.** Click the [Capture] button in the trigger or action picker and press the key or hold the combination on your keyboard or other device — the key code is filled in once you release all keys
- **By picking from the list.** Select the key from the relevant category in the key or action picker, and its name is inserted into the field

::: tip 💡 Entering a shortcut manually when you don't know the codes
In the key or action picker, choose the first key of your shortcut from a category and copy its code. Then choose the next key, paste the copied code before it, and join them with `+`.
:::

## Keyboard shortcuts

A few things to keep in mind:

- A trigger can be either a single key or a key combination. The same goes for actions that simulate key presses. Separate keys in a combination with `+`, for example `Ctrl+Shift+KeyA`
- When pressing a shortcut on the keyboard, hold the modifiers before pressing the main key
- Modifier order doesn't matter: `Ctrl+Shift+KeyA` and `Shift+Ctrl+KeyA` work the same way. The main key always comes last

::: info ℹ️ Chords
In the current version, chords such as `KeyJ+KeyK` are not yet fully supported.
:::

## Modifiers

Key points about modifiers:

- In triggers, you can use generic modifier names — `Ctrl`, `Shift`, `Alt`, `Meta` — when it doesn't matter which side of the keyboard is held. You can also type `Control` instead of `Ctrl` — Tecloid automatically normalizes it to `Ctrl`
- If you want to match a specific side, use the exact key name: `ControlLeft`, `ControlRight`, `ShiftLeft`, `ShiftRight`, `AltLeft`, `AltRight`, `MetaLeft`, `MetaRight`
- In actions, always use the exact key name, since Tecloid simulates pressing a specific physical key
- A [layer trigger](./layers) doesn't have to be Ctrl, Alt, Shift, or Meta — it can be any key, including a mouse button, a macropad key, or a key on another device

### Modifiers across operating systems {#modifiers-across-os}

Because a code describes where a key is located physically rather than what's printed on it, the same key goes by different names across operating systems:


| Tecloid code                              | Linux                               | Windows | macOS          |
| ----------------------------------------- | ----------------------------------- | ------- | -------------- |
| `Ctrl` (`ControlLeft`, `ControlRight`)    | Ctrl                                | Ctrl    | ⌃ Control      |
| `Shift` (`ShiftLeft`, `ShiftRight`)       | Shift                               | Shift   | ⇧ Shift        |
| `Alt` (`AltLeft`, `AltRight`)             | Alt                                 | Alt     | ⌥ Option       |
| `AltRight`                                | AltGr                               | AltGr   | ⌥ right Option |
| `Meta` (`MetaLeft`, `MetaRight`)          | Meta (KDE), Super (GNOME, Cinnamon) | ⊞ Win   | ⌘ Command      |
| `ContextMenu`                             | Menu                                | ≣ Menu  | —              |


- `Meta` is the key with the Windows logo on most keyboards. On Linux it's called Meta or Super; on Mac it corresponds to ⌘ Command
- On Mac, system shortcuts like copy (⌘C) use `Meta` instead of `Ctrl`
- On many European layouts, right `Alt` acts as `AltGr` to type extra characters. Keep this in mind if you bind a custom action to `AltRight`

## Non-standard keys and other devices {#custom-keys}

Triggers aren't limited to keyboards — they can be buttons on a mouse, macropad, or any other input device.

If a device (such as a gaming mouse) sends non-standard key codes, you won't find them listed in the trigger picker.

On **Linux**, you can capture such a key directly: when creating a trigger, click [Capture] and press the button on the device — a code like `Evdev0x290` will be written into the input field, and you can use that button as a trigger.

On **Windows**, capturing arbitrary non-standard codes (`Evdev0x…`) is not supported.
