---
title: Rules and Triggers
description: How to configure triggers, conditions, actions, and advanced options in Tecloid keymap rules.
---
# Rules and Triggers

Rules are how you program the mapper's behavior. A rule fires when its trigger (a pressed key or key combination) is activated, then checks its conditions and runs its actions. Rules are configured on the **Rules** tab of the keymap currently open for editing.

Each rule appears as its own card in the rules list:

- **In the card header**, the left side has the drag handle (to reorder rules) and the [condition](#condition) button; the right side shows a brief summary of non-default options and the button to open [advanced rule options](#advanced-settings)
- **In the main area of the card**, you choose the [trigger](#trigger) and the behavior for short press, hold, and double press

::: info ℹ️
For definitions of key terms like trigger, condition, and action, see the [Glossary](./glossary#keymap-and-rules).
:::

## How to Create a Rule

As an example, let's make a short press of `Caps Lock` act as `Escape`:

1. Open your keymap for editing and, on the **Rules** tab, click [Add rule] in the top-right corner of the page
2. In the **Trigger** field, select `CapsLock` in the “Choose a key or key combination” dialog under **Modifiers**
3. In the **Tap action** field, select `Escape` (Esc) in the action picker under **Control keys**
4. Click [Save] (`Ctrl+S`) to write the change to the keymap file
5. Make sure your keymap is active and the mapper is running. Open any context menu and tap `Caps Lock` — the menu closes, just as if you pressed `Escape`

## Trigger {#trigger}

A trigger is a key or key combination pressed on a keyboard or another selected input device with buttons, such as a mouse or macropad.

The trigger value is a key code or a combination of key codes joined by `+`. See [Key codes, modifiers, and combinations](./key-codes) for details on key codes and combination syntax.

## Condition {#condition}

In the rule card header is the condition button, which opens the condition picker. By default it reads **Always**, meaning no checks are run before the rule fires. Once you add conditions, the header displays **If:** followed by the active condition list.

A rule condition checks the current system keyboard layout. For example, you can have certain characters typed or actions triggered only when the English layout is active.

::: tip 💡
If two rules share the same trigger, place the layout-specific rule above the **Always** rule. See [Rule priority](./advanced#rule-priority) for details.
:::

## Actions {#actions}

To the right of the trigger on the rule card are three action fields:

- **Tap action** — runs when you press and release the trigger briefly without holding it. This is classic mapper behavior: press one key, get another key, shortcut, or action. In the action picker's **Behavior** section you can also choose **Swallow**, which makes the press do nothing at all. By default this field is **Not set**, meaning no action runs and the trigger key events pass through to the system unchanged
- **When held** — defines what happens while you hold the trigger down. The dropdown offers:
  - **Trigger itself** — holding sends the trigger key itself to the system. When available, this is the default. For example, a short press of `ShiftLeft` can send `Enter` while holding it still works as a normal `ShiftLeft`
  - **Swallow** — nothing is sent to the system while held
  - **Other key or combination…** — holds any key or combination down until you release the trigger. Useful for remapping a modifier on hold
  - **Layers** — activates the chosen [layer](./layers) until the trigger is released; you can also create a new layer right here with [Create new layer]
- **Double-tap action** — runs when you quickly press a single trigger twice within the double-tap interval (configurable in the rule's advanced options or globally under Settings → Timing). Double-tap is not available for multi-key combinations

See [Actions](./actions) for what you can assign and how to use the action picker.

::: tip 💡 Examples of Remapping Modifiers on Hold
You can make a short press of `CapsLock` send `Escape` while holding it acts as `ControlLeft`. Other keys will behave as if the real `ControlLeft` modifier were held — so holding `CapsLock + ShiftLeft` and pressing `V` pastes plain text from the clipboard, just like a regular `ControlLeft + ShiftLeft + V`.

You aren't limited to a single modifier either. You can hold two modifiers at once from a single key — for example, holding `CapsLock` can hold `ShiftLeft+ControlLeft` to make it easier to press combinations on a layer opened by those modifiers together.
:::

## Advanced Rule Options {#advanced-settings}

The button in the top-right corner of the rule card opens the **Advanced rule options** dialog. If any option differs from the default, a short summary appears next to the button. Everything in this dialog applies only to that specific rule.

### Also Hold Key with Layer {#hold-key-on-layer}

This option appears **only for rules that select a layer under “When held”**. It lets you hold down a key or key combination (usually a modifier) along with the layer for as long as the layer stays open — even before you press any key on the layer. That way, things like `Alt+click`, `Ctrl+mouse wheel`, or transparent keys with a modifier work right away. The options are:

- **Nothing** (default) — when a hold is detected, Tecloid only activates the layer without holding a modifier in the system. For example, if the trigger is `AltLeft`, `Alt` itself is not held down
- **Other key or combination…** — Tecloid activates the layer and holds the chosen keys down until the trigger is released. The held modifier applies to both layer assignments and transparent keys. **Late tap** is unavailable with this option

::: tip 💡 How this differs from “Hold modifiers” on a layer
The rule option **Also hold key with layer** keeps a modifier held from the moment the layer opens and applies to the entire layer. If you only need a modifier held for specific combinations inside a mixed layer (for example, `Alt` in `Alt+Tab` for switching windows, without adding `Alt` to the other keys on the layer), leave this set to **Nothing** and enable **Hold modifiers** on that layer key instead — see [Layers](./layers#hold-modifiers).
:::

### Hold Detection and Timing {#hold-detection-and-timing}

Here you can override the global hold detection mode and timing values from [Settings → Timing](./settings#timing) for this rule alone. An empty timing field inherits the global setting, and the reset button clears any overridden value.

- **Hold detection when another key is pressed** — for a dual-role single trigger, determines when a hold is recognized (activating the layer or holding a key) if another key is pressed before the **hold threshold** expires:
  - **Default** — uses the global mode from Timing settings
  - **After release** — the hold triggers only if the other key is pressed **and released** while the trigger is still held. Accidental finger overlap during fast typing remains ordinary taps — choose this mode for typing keys (`Space`, letters, punctuation) that activate a layer on hold
  - **Immediately on press** — the hold activates the instant the next key is pressed, without waiting for its release or the threshold. It feels snappier and works well for dedicated layer keys or modifiers (like `CapsLock`), though on typing keys it can misfire during fast rolls

  For a detailed breakdown with examples and automatic exceptions, see [Hold threshold and detection modes](./advanced#hold-threshold).
- **Hold threshold, ms** — how many milliseconds after pressing the trigger it counts as held on its own, if no other keys are pressed
- **Late tap** — if a layer trigger is held past the threshold but released within **twice the hold threshold** without [any other input](./advanced#layer-used), the tap action still runs (useful for Space and punctuation with a layer). Off by default; available for a single layer trigger when no key is held alongside the layer and the tap action is not swallowed
- **Double-tap interval, ms** — maximum pause between the first release and the second press of a single trigger to count as a double press

## Enabling, Disabling, and Deleting a Rule

Right-click a rule card to open its context menu:

- **Disable** / **Enable** — temporarily turn a rule off or back on. A disabled rule is visually dimmed, stops firing, and has no effect on Tecloid, while remaining in the keymap so you can edit or re-enable it later
- **Delete rule** — permanently removes the rule from the current keymap after confirmation

The **Enabled** checkbox and [Delete rule] button are also available at the bottom of the **Advanced rule options** dialog.
