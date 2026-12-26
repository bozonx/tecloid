---
title: How Tecloid works
description: How Tecloid processes work, how the mapper intercepts physical keys, selects a rule, distinguishes tap from hold, handles layers, and runs actions.
---

# How Tecloid works

This page is for anyone who wants a deeper understanding of how Tecloid works under the hood: how the app and mapper run, why a key fires immediately or after a short pause, how rules, layers, and modifiers interact, and how text reaches different applications. You don't need these details just to get started — the basics are covered on [Keymaps](./keymaps), [Rules and triggers](./rules), [Layers](./layers), and [Actions](./actions).

## The app, background mode, and the mapper

A single Tecloid instance runs per user session, but the settings window and key interception are kept separate:

- **Settings window and background mode.** Closing the settings window doesn't quit Tecloid or disable your remappings — the app keeps running in the [system tray](./interface#tray). Launching the app again simply opens the window of the existing instance. To quit completely, use the tray icon menu
- **Starting and stopping the mapper.** Tecloid doesn't touch your keyboard until the **mapper** is running (via the [Start] button in the top bar, from the tray menu, or automatically when the app launches). While the mapper is stopped, all devices work directly as usual; the [emoji menu](./emoji) and [quick actions](./quick-actions) popups can still be opened via the CLI (and quick actions from the tray menu too), though running actions from the quick actions menu requires the mapper to be running
- **Live changes.** You can switch the active keymap, edit its rules and layers, or tune timings while the mapper is running — changes take effect immediately, without restarting the mapper and even before you press **Save** (`Ctrl+S`), so you can test an adjustment right away and roll it back if needed. The mapper only restarts automatically when you change the list of intercepted devices
- **Disconnecting and reconnecting devices.** If a selected keyboard or mouse temporarily disconnects (for example, a Bluetooth keyboard goes to sleep or a cable is unplugged), the mapper doesn't error out: your other selected devices keep working, and the mapper picks the disconnected device back up automatically as soon as it reappears

## From keypress to action

The mapper intercepts key presses and releases at the level of **physical key codes** — before the operating system applies your keyboard layout (QWERTY, Dvorak, Colemak, etc.) — and emits the resulting events through virtual input devices. On Linux, only the devices you select are intercepted. On Windows, keyboards (and mouse buttons, if enabled) are intercepted within the user session, while synthetic input from other automation tools is passed through without being intercepted again.

Keys that have no matching binding in the active keymap pass straight through to the system unchanged. When a binding does exist, the outcome of each keypress is decided in four steps:

1. If a [layer](#how-layers-work) is currently held, Tecloid checks the key's binding on that layer first
2. If no layer is active (or the key is set to **Not set** on the layer), Tecloid looks for a matching [rule](#rule-selection) for the key and checks its conditions
3. Based on how the key is pressed, Tecloid determines whether it was a [short press, hold, or double press](#tap-hold-double-tap)
4. The selected [action runs](#how-actions-run): simulating keystrokes, running a built-in macro, a system action, a Tecloid command, or typing text

Because of this, the same physical key can type a character, move the cursor, or trigger a system command regardless of your active keyboard layout — depending on when and how you press it. For example, in the [Left Hand Control](./lhc) keymap, a short press on `CapsLock` pastes from the clipboard, while holding `CapsLock` activates the `edit` layer where physical `KeyH` sends Left Arrow; release `CapsLock`, and `KeyH` types the letter from your current layout again.

### Why the mapper wants your mouse and touchpad {#why-mouse-and-touchpad}

Selecting your mouse and touchpad in [device settings](./settings#linux-devices) (or enabling mouse button interception on Windows) is useful even if you don't remap their buttons:

- a click or wheel scroll immediately confirms a pending hold — so combos like `Ctrl`+wheel, `Shift`+wheel, or `Alt`+click react without delay on dual-role keys
- a click, scroll, or touchpad tap marks a held layer as used, preventing an accidental [late tap](#late-tap) when you release the trigger
- the three main mouse buttons (left, right, and middle) can't be used as a rule trigger on the base layer, so you can't accidentally lock yourself out of the system, but you can assign actions to them on [layers](./layers#extra-keys)

## How a rule is selected {#rule-selection}

### Rule priority {#rule-priority}

If a keymap contains multiple enabled rules with the same trigger, Tecloid checks them **top to bottom** in the order they appear on the [Rules](./rules) tab and applies the **first** one whose conditions match.

That's why a specific conditional rule (for example, one restricted to the English layout) must be placed **above** a general rule with the condition set to **Always** for the same trigger — otherwise the general rule matches first and the next one is never reached.

There is one exception to list order: rules that specify a particular modifier side (such as `ControlLeft`) always take priority over rules with a generic modifier (`Ctrl`), regardless of where they sit in the list.

### Conditions

A rule's condition checks the system's current keyboard layout at the moment the trigger is pressed. If the layout doesn't match, the rule is skipped and Tecloid checks the next matching rule (or passes the physical key through if no other rule matches). See [Rules → Condition](./rules#condition) for how to configure this.

## Short press, hold, and double press {#tap-hold-double-tap}

When a rule only defines a **short press** (holding doesn't activate a layer or hold a key, and no double press is assigned), the mapper has nothing to wait for — the action fires **immediately on key down**. A delay or wait only happens when a single key serves more than one role.

### Hold threshold and detection modes {#hold-threshold}

When a key has both a short press and a hold action or layer, Tecloid can't tell at the instant you press it which one you intend:

- if you press only that key and release it before the **hold threshold** (200 ms by default), the short press fires on release
- if you keep holding it until the threshold expires, the hold activates

During fast typing, fingers often overlap: the next key is pressed a fraction of a second before the previous one is released. What the mapper does when **another key** is pressed before the threshold expires depends on the hold detection mode (set globally in [Settings → Timing](./settings#timing) or per rule in [advanced rule options](./rules#hold-detection-and-timing)):

- **After another key is released** (default). While the first key is still undecided, Tecloid briefly **buffers** subsequent keypresses to preserve character order and watches which key is released first. Imagine holding Space opens a navigation layer where `KeyH` is Left Arrow:
  - hold Space → press `KeyH` → release Space → release `KeyH` (a normal typing roll): Tecloid recognizes a short Space press and immediately replays `KeyH` after it
  - hold Space → press and release `KeyH` → release Space (a nested press): Tecloid activates the navigation layer and sends Left Arrow
  - if a layer trigger types a character on short press and the first ordinary key pressed after it is transparent (**Not set**) on that layer, Tecloid recognizes ordinary typing and resolves it as text input even if the hold threshold has already passed
  - if a layer trigger's short press doesn't type a character (for example, `CapsLock` sends `Escape` or Paste), overlapping it with a mapped layer key for at least 50 ms still counts as using the layer, even if you release the trigger slightly before the layer key
- **As soon as another key is pressed**. Simply pressing the next ordinary key immediately activates the hold on the first key without waiting for the threshold or release (pressing only a modifier still waits for the next ordinary key). This gives the fastest response for a layer or modifier, but any overlapping keystroke during fast typing will trigger the hold too. When a rule's detection mode is left at **Default**, Tecloid automatically uses **As soon as another key is pressed** for a single modifier key that holds as the same or another single modifier (for example, `ShiftLeft` with a short-press action) — this lets you release `Shift` slightly before the letter and still get a capital letter. An explicit mode chosen in the rule's options always takes precedence

Clicking a mouse button or scrolling the wheel on a selected pointing device while a decision is pending also confirms the hold immediately. For practical tips on tuning the threshold, see [Troubleshooting](./troubleshooting#accidental-layer).

### Double press {#double-tap}

When a single-key trigger has a **Double-tap action** assigned, after the first short release Tecloid waits for the **double-tap window** (200 ms by default) to see whether a second press follows. Because of that, a single press on such a key fires after a short pause following release; if you don't need a double press, leave the field set to **Not set**.

Even so, the mapper doesn't hold up neighboring keys: if you press *another* key while waiting for the second press, the pending single press fires immediately before it so character order stays intact. If you press the trigger a second time within the window and *hold* it (when the rule also has a layer or key on hold), the hold activates instead of the double press. Double press isn't available for multi-key triggers.

### Late tap {#late-tap}

The [Late tap](./rules#hold-detection-and-timing) checkbox acts as a safety net for typing keys (like Space or punctuation) that open a layer on hold. If you slightly overhold the trigger and the layer has already activated, but you release the key **within twice the hold threshold** (for example, under 400 ms with a 200 ms threshold) without having [used the layer](#layer-used), Tecloid still runs the short press.

This option is only available for a single-key layer trigger when no extra key is held alongside the layer and the short press isn't swallowed. If the rule also has a double press configured and the hold started on the second press within the double-tap window, late tap won't fire again on release (the first press was already sent before entering the layer).

### Layer trigger right after typing letters {#layer-trigger-after-typing}

When a layer trigger is a key you also type with (such as `Space`), pressing it immediately after a letter almost always means you're continuing to type, not trying to open a layer.

So in **After another key is released** mode (for a plain layer trigger with no extra key held alongside it, no double press, and no modifiers held), if you press the trigger within **135 ms** of an ordinary letter `A–Z`, Tecloid fires it immediately as a short press without interrupting your typing flow. To open that layer right after typing a word, pause briefly before holding the trigger.

## How layers work {#how-layers-work}

For how to create a layer, bind it to a rule, and assign keys, see [Layers](./layers). Here's how the mapper resolves keypresses while a layer is held.

### Lookup order

A layer activates when the mapper recognizes a hold on its trigger and stays active until the trigger is released. While it's active, every keypress is checked in this order:

1. **Active layer.** If the key has an action or **Swallow** assigned on the layer, the layer fully determines the result
2. **Keymap rules (base layer).** If the key is set to **Not set** on the layer (a transparent key), its normal rules from the **Rules** tab apply with all their conditions, priorities, and press types
3. **The physical key itself.** If no rule matches either, the key passes through to the system as-is

An important consequence: any explicit binding (or **Swallow**) on the active layer overrides that key's rules on the **Rules** tab — including a rule that would have opened another layer.

### Multiple layers at once

Layers in Tecloid **don't stack or merge**: only one top layer is active at any moment. If you're holding one layer and press a key left transparent on it whose rule opens a second layer, the second layer becomes active. Keys left **Not set** on the second layer fall through to the base layer (rules or physical key), not to the first layer.

Example: holding `Space` opens layer `nav` (`KeyJ` → Left Arrow, `KeyK` → Down Arrow), and holding `Tab` opens layer `sym` (`KeyJ` → `X`, `KeyK` → **Not set**).

| Held triggers | `KeyJ` | `KeyK` |
| --- | --- | --- |
| `Space` | Left Arrow (`nav`) | Down Arrow (`nav`) |
| `Space`, then `Tab` | `X` (`sym`) | ordinary `K` (from the base layer, since it's unset in `sym`) |
| `Space` (`Tab` released) | Left Arrow (`nav`) | Down Arrow (`nav`) |

- The active layer is always the one whose trigger was pressed last
- Releasing a trigger turns off only its own layer: if the previous layer's trigger is still held, control immediately returns to it
- If the same layer is opened by two different triggers simultaneously, it stays active until the last of them is released

### When a layer counts as used {#layer-used}

A layer is marked as used if, while its trigger is held, you press any other key or (when a pointing device is selected in mapper settings) click a mouse button, scroll the wheel, or touch the touchpad. Once a layer has been used, [late tap](#late-tap) won't fire when you release its trigger.

## How actions run {#how-actions-run}

For an overview of action types and the picker dialog, see [Actions](./actions). Here's how the mapper executes them in practice.

### Key simulation: modifiers and release {#key-simulation}

- **Combining modifiers.** Modifiers you physically hold (as well as a modifier held by the rule's [Also hold key with layer](./rules#hold-key-on-layer) option) combine with the assigned action: if `KeyH` on a layer sends `ArrowLeft`, holding `Shift` at the same time sends `Shift+ArrowLeft` to the application
- **Clean key release.** The mapper tracks which virtual key it pressed for each physical key and releases exactly that key when you let go. If you press `KeyH` (`ArrowLeft`) on a layer, release the layer trigger first, and then release `KeyH`, Left Arrow is still released cleanly with no stuck keys
- **Extending modifiers on a layer.** The [Hold modifiers](./layers#hold-modifiers) checkbox on a layer key presses the modifiers from that key's shortcut on first press and keeps them held until the layer trigger is released (unlike the rule option [Also hold key with layer](./rules#hold-key-on-layer), which holds a modifier as soon as the layer opens). While the layer trigger stays held:
  - pressing the same key again sends only the main key without re-pressing the modifier or adding extra delay
  - pressing another key on the same layer **with the same checkbox enabled** updates the set of held modifiers without dropping shared ones — for example, moving from `AltLeft+ShiftLeft+Tab` to `AltLeft+Tab` releases `ShiftLeft` while keeping `AltLeft` held continuously so the window switcher stays open
  - modifiers held this way remain active in the system until the layer closes (so regular arrow keys work in an open `Alt+Tab` switcher too), and modifiers you hold physically aren't reset

### Built-in macros {#builtin-macros}

A built-in macro (`builtin:`) runs a sequence of text editing and navigation steps. Tecloid waits for the **pause between steps** (20 ms by default) between consecutive steps, and for the **modifier delay** (5 ms by default) before pressing the main key in a chord with modifiers. If a heavy application drops individual steps or occasionally receives a chord without its modifier, try raising these values slightly in [Settings → Timing](./settings#timing).

A macro that runs longer than the **macro time limit** (10 s by default) is stopped forcibly and any modifiers it held are released. If you trigger a macro while the previous one is still running, the new run is queued (up to three waiting runs; extra calls beyond that are dropped) so two sequences of edits don't get interleaved.

### System actions, KDE, and XDG

Unlike a raw shortcut simulation like `ControlLeft+KeyC`, a system action (`sys:`) describes an *intent*, and Tecloid picks the right way to carry it out for the current OS and desktop environment at the moment it fires:

- **Editing and text navigation actions** (`sys:copy`, `sys:paste`, `sys:undo`, moving by word, etc.) are translated into the right keystrokes on the fly — accounting for OS conventions, your current keyboard layout (so the right letter fires even on non-QWERTY layouts like Dvorak or QWERTZ), and the active window class (Linux terminals automatically get terminal shortcuts). In addition, right after Copy or Cut, Tecloid briefly holds focus switches, Paste, and clipboard-based text insertion until the clipboard updates (see [How system wrappers work](./action-reference#system-wrappers) and [Copy, Cut, and Paste](./action-reference#clipboard-actions))
- **Window, workspace, and session actions** are called through native OS and desktop environment mechanisms (or standard desktop shortcuts where no direct API exists). Actions that aren't supported in the current environment are marked in the picker; see [OS Support and Limitations](./os-support#known-limitations) for the summary of limitations

**KDE** actions (`kde:`, available on KDE Plasma) invoke global actions registered in the session by Plasma, KWin, and apps directly — even if they don't have a shortcut assigned in KDE settings. **XDG** actions (`xdg:`, available on Linux) launch extra actions defined in installed applications' `.desktop` files (for example, a browser's “New Private Window”).

### Text input {#text-input}

The **Paste** action (`sys:paste`) simply tells the active window to paste whatever is already on your clipboard. A [text action](./actions#text) (`text:`) and cells in the [emoji menu](./emoji) have a different job — inserting a specific string or character regardless of your current keyboard layout.

When you pick a character or snippet from a popup (emoji menu or quick actions), Tecloid remembers which window you were working in before opening the menu and waits for focus to return to that exact window after closing the popup (up to 0.5 s on Linux). If focus doesn't return or switches to another window, typing is canceled so text doesn't land in the wrong field.

On **Windows**, there's no text input method to configure: `text:` actions from rules and layers send short single-line text directly via Unicode system input without touching the keyboard layout or clipboard, while strings of 32+ characters and multiline text (as well as emoji and quick actions popups) paste the full text in one shot through the clipboard, saving and restoring its previous contents. Due to Windows security protections, a non-elevated Tecloid process can't send keys or text into windows running as administrator (or to the lock screen and UAC prompts).

#### Text input methods {#text-input-methods}

On **Linux**, choose how text is delivered in [Settings → Mapper → Text input](./settings#text-input). The list shows only methods supported by your current graphical session, and the best fit is marked as the default:

- **EIS (ei_text.utf8)** — the default on KDE Plasma 6 under Wayland (starting with KWin 6.8). Sends UTF-8 text (including long strings up to 64 KiB, split into chunks) and emoji directly into the active text field without touching the layout or clipboard. For apps without a standard Wayland text field, choose a clipboard-based method
- **GNOME CommitText** — the default on GNOME under Wayland (with the Tecloid extension installed). Immediately commits the whole string into the active text field of native Wayland apps without touching the layout or clipboard (for XWayland windows, use a clipboard-based method)
- **XTest (xdotool)** — the default for X11 sessions (such as Cinnamon). Types text through `xdotool` without using the clipboard or permission prompts. For strings containing non-ASCII characters, `xdotool` pauses between characters, so long phrases type noticeably slower
- **libei + clipboard** — the universal method for Wayland sessions where direct text input isn't available. Short single-line phrases whose characters all exist in the current layout are typed via key simulation; if even one character (such as an emoji) is missing from the layout, or the text is 32+ characters or multiline, Tecloid pastes **the entire text** through the clipboard
- **Paste from clipboard** — always pastes the entire text through the clipboard on Wayland. Best for long snippets and apps that don't handle rapid character-by-character typing well

Tecloid strictly follows the method you choose: automatic fallback to the clipboard only happens inside **libei + clipboard** mode (when a character isn't in the layout, or the text is 32+ characters or multiline); if the selected method fails, Tecloid shows a notification.

Whenever pasting through the clipboard, Tecloid first saves the current clipboard contents, places your text there, sends the paste shortcut, and then restores the previous data (if you copy something new during that moment, your new copy stays). If the clipboard holds a password marked as secret by a password manager, or data too large to save safely, Tecloid cancels the paste rather than risking your clipboard contents.

Methods that go through a Wayland desktop portal ask for permission to access the keyboard and (for clipboard modes) the clipboard on first use. Tecloid remembers the granted token; if you accidentally denied the prompt or input stops working, click [Reset saved permissions] in mapper settings — the system will ask again on the next input.

#### Paste shortcut {#paste-shortcut}

The **Paste shortcut** setting (**Settings → Mapper → Text input**) controls which shortcut Tecloid sends to the app when pasting text through the clipboard on Linux, and when running the **Paste** system action (`sys:paste`).

In **Automatic** mode, regular windows receive `Ctrl+V`, while terminals recognized by window class (Konsole, GNOME Terminal, kitty, Alacritty, etc.) receive `Ctrl+Shift+V`. A built-in terminal inside an IDE or code editor belongs to the editor's window, so its window class matches the editor — see [Troubleshooting](./troubleshooting#terminal-paste) for how to handle those cases.

## Command line {#cli}

Running `tecloid` with no arguments opens the settings window.

- `tecloid --minimized` starts the app in the system tray. The settings window still opens if initial setup is needed or no system tray is available. This flag is used for autostart
- `tecloid --version` prints the version
- `tecloid --help` prints help
