---
title: Actions
description: What actions are in Tecloid, where to assign them, and how to use the action picker.
---
# Actions

An action can be a simulated key press or shortcut, a built-in macro, a system action, text insertion, or a Tecloid command.

You assign actions in the action picker — almost the same dialog used for choosing trigger keys or combinations, just extended with action categories.

## Where Actions Are Assigned

You can assign actions to:

- [**Rules**](./rules) — for the short press (**Tap action**) and **Double-tap action**
- [**Layers**](./layers) — for a key on the visual keyboard or an extra key
- [**Quick actions**](./quick-actions) — for a cell in the quick actions popup

## The Action Picker

Let's walk through the controls in the action picker:

### “Behavior” Section {#behavior-block}

Depending on where you are assigning the action, the **Behavior** section shows up to three options:

- **Not set** — no specific action is assigned. No extra processing happens and the event passes through
- **Swallow** — the key press is swallowed: neither the system nor the active application receives it. Handy when you want to keep a layer key from accidentally typing a base-layer character
- **Perform action** — runs the assigned action

### “Action” Field {#action-field}

The **Action** field holds the final value saved to the rule, layer, or cell. You can pick it from the categories below or type it manually — for example, `ControlLeft+KeyC` or `sys:copy`.

Different action types use prefixes: `builtin:`, `app:`, `sys:`, `kde:`, `xdg:`, `text:`. Simulated key presses have no prefix — you just enter the key code or combination, such as `KeyA` or `ControlLeft+ShiftLeft+KeyT`. See [Key codes, modifiers, and combinations](./key-codes) for details.

### Capturing a Key Combination

The [Capture] button to the right of the action field records key presses from your keyboard or other devices, saving you from typing codes by hand. To capture:

1. Click [Capture]
2. Press the key or combination on your keyboard, mouse, or other device
3. Release all keys — capture stops and the combination is written into the field

You can cancel capture early by clicking [Stop] or holding `Escape` for 2 seconds.

### “Hold modifiers” Checkbox {#hold-modifiers}

When assigning an action to a layer key, a **Hold modifiers** checkbox appears to the right of the **Action** field. It is enabled for combinations with modifiers (such as `AltLeft+Tab` or the **Switch window** system action `sys:switchWindow`) and keeps the shortcut's modifiers held from the first press of that key until the layer trigger is released — just like real `Alt+Tab` window switching. See [Layers](./layers#hold-modifiers) for details.

### Categories and Search

Below the action field are two columns: on the left, the list of categories and the search box; on the right, the items in the selected category or your search results.

Categories are split into two groups:

- **Keys** — keys that Tecloid can simulate: **Modifiers**, **Letters, digits and symbols**, **Control keys**, **Navigation and numpad**, **Media and launch**, **System**, **Mouse**, **Other keys**
- **Actions** — **Built-in macros**, **Tecloid**, **System actions**, **KDE**, **XDG**, **Text**. **KDE** appears only in KDE Plasma, and **XDG** only on Linux

Search runs across all categories in both groups at once, matching both display names and action values. Click [Clear search] to return to the normal view.

## Keys and Combinations

The most common action is simulating another key or key combination. When it runs, Tecloid tells the system that those keys were pressed, so the OS and every app receive them just as if you had pressed them yourself.

To simulate a key press, pick a code from one of the categories under **Keys**, or capture a combination. Key codes and combinations follow the same rules as rule triggers (see [Key codes, modifiers, and combinations](./key-codes)), with two differences for actions:

- Modifiers must specify the exact side of the keyboard, e.g. `ControlLeft`, `ShiftRight`. Generic `Ctrl` or `Shift` are not allowed here, unlike in triggers
- Only keys from the category lists can be assigned. Custom or non-standard key codes cannot be used as actions, unlike triggers, which can capture any key

## Action Categories

### Built-in Macros

Prefix: `builtin:`

Ready-made text-editing macros: copy or cut a line, paste on a new line above, select a word, replace part of a line with the clipboard contents, and so on. They rely on standard editor shortcuts, so they work in any OS, editor, and browser without plugins.

All of them are used in the [Left Hand Control](./lhc) keymap, and you can assign them in your own keymaps too. See the full list in the [Action reference](./action-reference#builtin-macros).

### Tecloid

Prefix: `app:`

Actions that control Tecloid itself:

- open the [emoji and symbols menu](./emoji) on page 1…N or on the last opened page
- open the [quick actions menu](./quick-actions) on page 1…N or on the last opened page
- [activate keymap](./keymaps#switch-by-key) 1…N by its position in the list
- open the Settings window

### System Actions

Prefix: `sys:`

Cross-platform wrappers for OS and desktop actions: copy, paste, undo, close or minimize a window, snap a window to an edge, switch workspaces, switch keyboard layout, and more. See the full list in the [Action reference](./action-reference#system-actions).

Some wrappers include extra smarts: for example, `sys:copy` and `sys:paste` adapt the shortcut to your keyboard layout and active window (sending safe terminal shortcuts instead of `Ctrl+C`/`Ctrl+V` in Linux terminals), and after copying, Tecloid waits for the clipboard to update before switching windows or pasting. For text editing, it's better to assign `sys:copy`, `sys:cut`, and `sys:paste` instead of raw key combinations (see [How system wrappers work](./action-reference#system-wrappers) and [Copy, Cut, and Paste](./action-reference#clipboard-actions)).

::: info ℹ️ Is it really cross-platform?
Operating systems and Linux desktop environments vary quite a bit, so not every `sys:` action works everywhere, but most of them are available on all or nearly all supported platforms.
:::

### KDE

Prefix: `kde:`

Available only in KDE Plasma. These are global actions registered by KWin, Plasma, and installed apps with KDE's global shortcuts service. The chosen action is invoked directly as if its shortcut had been pressed — even if no key is currently bound to it.

The list is read from the active KDE session, so available actions and their behavior depend on your Plasma version and installed apps.

::: info ℹ️
These actions are not cross-platform, so when possible prefer **System actions** or standard media/system keys instead.
:::

### XDG

Prefix: `xdg:`

Available only on Linux. These are secondary actions declared by installed apps in their freedesktop `.desktop` files — for example, a browser's “New Private Window”. They launch the same way they do from the application menu. The available list depends on what you have installed.

### Text {#text}

Prefix: `text:`

There is no list here — just a text box. Type any text, and when the action fires Tecloid inserts it into the active application. Text can be multi-line and contain any characters, including Unicode symbols and emoji.

::: info ℹ️ Text size
You can insert fairly long snippets — up to **64 KiB UTF-8**. Depending on the OS, long text may be inserted via the clipboard, which can add a slight delay, though Tecloid uses direct insertion with minimal delay whenever possible.
:::

## Good to Know About Actions

- Don't confuse the **Action** field with the search box — they are separate fields. Only what's in the **Action** field gets saved
- A common mistake when trying to type a letter key is entering `A` instead of `KeyA`
- Modifiers you are physically holding are added to the action: if you hold a layer key that sends the left arrow while holding `Shift`, the result is `Shift+ArrowLeft`. See [How actions run](./advanced#how-actions-run) for details
- After changing actions, remember to save the keymap (`Ctrl+S`), as edits are not saved automatically
- If an action you want appears in more than one category, see our recommendation on [action priority](./custom-keymap#action-priority)
