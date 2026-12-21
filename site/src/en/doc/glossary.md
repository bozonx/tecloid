---
title: Glossary
description: Core concepts and terminology in Tecloid.
---
# Glossary

## Keymap and rules {#keymap-and-rules}

- **Keymap** — a collection of rules, layers, emoji pages, and quick actions saved in a keymap file. See [What is a keymap?](./keymaps#overview)
- **Active keymap** — the keymap currently used by the mapper. Only one keymap can be active at a time
- **Rule** — defines what happens when you press a key or shortcut. Every rule has a trigger, a condition, and actions. See [Rules and triggers](./rules)
- **Trigger** — the key or key combination that fires a rule
- **Condition** — a check performed after a rule's trigger fires to decide whether its actions should run (for example, whether a specific keyboard layout is active)
- **Action** — what runs when a trigger fires, a layer key is pressed, or an item is chosen from the quick actions menu. An action can press a key or shortcut, type text, run a built-in macro, trigger a system action, and more. See [Actions](./actions)
- **Short press, hold, double press** — the actions you can assign to a single trigger in a rule. On hold, you can hold down another key/shortcut or activate a layer. See [Actions in a rule card](./rules#actions)
- **Swallow** — an option in the **Behavior** section of the action picker. When selected, the key does nothing: neither the OS nor the app receives the press. See [The Behavior section](./actions#behavior-block)

## Layers {#layers}

- **Layer** — a set of key assignments that activates while its layer trigger is held down, temporarily overriding the keys defined on that layer. It works much like the layers opened by holding modifiers such as `Ctrl` or `Meta (Win)`. See [Layers](./layers)
- **Base layer** — the default (zero) layer that applies when no other layer is open
- **Layer trigger** — the key or key combination you hold to open a layer in Tecloid. It doesn't have to be `Ctrl` or `Alt` — it can be any key, mouse button, or macropad button. While it's held, other keys run the layer's actions; when you release it, everything returns to normal
- **Opening a layer** — what happens as soon as you hold down a layer trigger. For as long as the layer stays open, every key on your keyboard and other devices (except the layer trigger itself) follows the assignments in that layer. Releasing the layer trigger closes the layer
- **Transparent key** (the **Not set** behavior in the action picker) — a key with no assignment on the current layer. The layer ignores it: if a rule exists for that key in the keymap, the rule runs as usual; otherwise, the key behaves as it does on the base layer. See [How layers work](./advanced#how-layers-work)

## Keys

- **Modifier** — a system key that alters the meaning of other keys while held: `Ctrl`, `Shift`, `Alt`, `Meta`. Don't confuse this with a layer trigger, which can be any key at all (not even necessarily on a keyboard). Modifier names differ across operating systems — see [Modifiers across operating systems](./key-codes#modifiers-across-os)
- **Key code** — the name of a physical key, such as `KeyA` or `ShiftLeft`. Most key names follow the W3C standard. To find a key code or write a shortcut, see [Key codes, modifiers, and shortcuts](./key-codes)
