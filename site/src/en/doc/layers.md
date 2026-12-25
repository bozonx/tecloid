---
title: Layers
description: How to create a keymap layer, assign a key to activate it, and configure keys on the layer.
---
# Layers

Layers in Tecloid work the same way they do in any other keyboard mapper.

You might not have thought of them that way before, but you already use layers on a standard keyboard layout: the layer opened by holding `Shift` gives you uppercase letters, and the layers opened by `Ctrl` or `Meta` trigger shortcuts in apps and the OS.

A layer stays active while you hold its trigger key or combination. During that time, every other key uses the assignment defined on that layer. Release the trigger and the layer turns off, returning keys to normal (the base layer).

Basic terms — modifier, layer, layer trigger, and base layer — are explained in the [Glossary](./glossary#layers).

## Layers Page Interface

At the top are the layer tabs and the [+] button to create a new layer. Creating a layer opens a dialog for its name and an optional description.

Below that is the layer toolbar, where you can edit the layer name and description or open its menu to:

- **Duplicate** — create a copy of the layer with all its assignments (a dialog prompts you for the new name)
- **Delete layer** — delete the layer along with all its key assignments, including extra keys. Any rule that activated this layer will have its **When held** field cleared

Below the toolbar is the visual keyboard with the main keys. It doesn't show every key on a full board — only the ones typically used in layers, i.e. keys within easy reach of both hands without shifting your wrists.

::: info ℹ️ Keyboard shape doesn't matter
The visual keyboard on the **Layers** page looks like a split keyboard, but that doesn't mean you have to use one. It's laid out that way purely for clarity. Tecloid works with any keyboard.
:::

Below the visual keyboard is the [Extra keys](#extra-keys) section, where you can assign any other key not shown on the visual layout.

## How to Activate a Layer

A layer does nothing on its own until it's assigned to a [rule](./rules). To assign a key that opens a layer:

1. Open the **Rules** tab and create a rule whose trigger is the key you want, for example `CapsLock`
2. In the **When held** field, select the layer. You can also create a new layer right from that dropdown
3. Optionally, set a **Tap action** for a short press of the trigger — for instance, tapping `CapsLock` can send `Escape` while holding it opens your layer

### Good to Know About Triggers and Layers

- A trigger can be any key, key combination, macropad button, or extra mouse button (aside from the primary left, right, and middle buttons). See [Key codes, modifiers, and combinations](./key-codes). That means you can open a layer from any device, not just a keyboard — for example, a side mouse button can trigger a layer containing keyboard keys
- Multiple rules can open the same layer (the rule higher up in the list takes precedence)
- Layers themselves don't have conditions. If you want different keyboard layouts to activate different layers, set [conditions](./rules#condition) on the rules that open them

## Assigning Actions and Managing Layer Keys

Click a key on the visual keyboard to choose what it does while the layer is open:

- **Not set** (transparent key) — the key has no assignment on this layer. Any other matching rules in your keymap still run for it, and if none match, it falls back to the [base layer](./glossary#layers)
- **Swallow** — the key does nothing. Useful to prevent accidental typing from the base layer or to block other rules that handle that key
- **Action** — any [action](./actions) from the action picker: simulate a key or shortcut, insert text, run a built-in macro, trigger a system action, and so on. Each layer key holds one action

### Moving, Copying, and Clearing Keys

- Drag one key onto another with the mouse to swap their assignments
- Right-click a layer key to open its context menu:
  - **Copy** — remember the key's assignment (including the **Hold modifiers** checkbox)
  - **Cut** — mark the key to be moved; pasting it onto another key moves the assignment there (replacing what was there) and clears the original key
  - **Paste** — paste the copied or cut key. Works both within the same layer and across different layers
  - **Clear** — reset the key back to **Not set**
- The same operations work from the keyboard on the selected layer key: `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, and `Delete` / `Backspace` (`Esc` cancels an active copy or cut) — see also [keyboard navigation](./interface#keyboard-navigation)

### “Hold modifiers” Checkbox {#hold-modifiers}

Normally, the modifiers in a shortcut assigned to a layer key (like `ControlLeft+KeyC`) are pressed and immediately released with that key. But for a window switcher like `Alt+Tab`, that won't work — the switcher stays open only while `Alt` is held, and releasing `Alt` confirms your selection.

In cases like that, enable the **Hold modifiers** checkbox to the right of the **Action** field in the action picker. It is available whenever **Action** is a shortcut with modifiers (such as `AltLeft+Tab`, `Ctrl+Tab`, or `Ctrl+Shift+ArrowLeft`) or a system action that uses modifiers (such as `sys:switchWindow`). Keys with this option enabled are marked with a dot on the visual keyboard.

The first time you press that key while the layer is open, Tecloid holds the shortcut's modifiers down until the layer closes, while the main key presses normally each time you tap it.

::: tip 💡 How this differs from the hold options on a rule
- **Hold modifiers** (on a layer key) holds the shortcut's modifier **only after you press that key on the layer** and keeps it held until the layer is released — until you press it, the other keys on the layer work without that modifier
- **[Also hold key with layer](./rules#hold-key-on-layer)** (in a rule's advanced options) holds the chosen modifier **from the moment the layer opens** for the entire layer — useful when you want `Alt+click`, `Ctrl+mouse wheel`, or transparent keys with a modifier to work immediately
- **[Hold detection when another key is pressed](./rules#hold-detection-and-timing)** (in a rule's advanced options) doesn't hold any modifiers; instead, it controls when the trigger itself counts as held (opening the layer) if you press another key right after it
:::

For details on using several such shortcuts on the same layer (for example, `Alt+Tab` and `Alt+Shift+Tab`), see [Keeping modifiers held on a layer](./advanced#key-simulation).

## “QWERTY” and “Tecloid codes” Toggle

With **QWERTY** selected, the keyboard labels match a standard US QWERTY layout, making it easy to see where each key physically sits on your keyboard.

With **Tecloid codes** selected, the keyboard shows the internal key codes Tecloid uses for triggers and actions (see [Key codes, modifiers, and combinations](./key-codes)).

::: warning ⚠️
Selecting **QWERTY** does **not** mean the layer only works when the English QWERTY layout is active. It is purely a display mode for the visual keyboard on the **Layers** page.

Because most keyboards around the world have QWERTY legends printed on the caps, it's a convenient way to tell which physical key is which.
:::

## Extra Keys {#extra-keys}

Beyond the keys shown on the visual keyboard, you can assign actions to any other key. Click [+ Add] in the **Extra keys** panel at the bottom of the page and choose an action.

If you want an extra layer key to do nothing, choose **Swallow** — pressing it while the layer is open will have no effect.

To remove an extra key, click [Delete] — that key will return to its default behavior.

::: info ℹ️ Extra keys aren't a special category
Extra keys are listed separately for one reason only: they don't appear on the visual keyboard diagram. In every other respect, all keys on a layer are equal and behave the same way.
:::

::: tip 💡
Extra layer keys can be keyboard keys as well as mouse buttons (including left, right, and middle click), macropad buttons, or buttons on any other connected input device.
:::

## Good to Know About Layers

- Modifiers still apply: holding `Shift`, `Ctrl`, or `Alt` along with a layer key adds that modifier to its action. For example, if `H` sends the left arrow on your layer, `Shift` + `H` selects the character to the left of the cursor
- Layers do not stack/blend. If you hold another layer's trigger while one layer is already active, only the second layer is active until its trigger is released. See [How layers work](./advanced#how-layers-work)
