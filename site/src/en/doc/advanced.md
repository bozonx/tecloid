---
title: How Tecloid works
description: How Tecloid processes work, how the mapper intercepts physical keys, selects a rule, distinguishes tap from hold, handles layers, and runs actions.
---

# How Tecloid works

This page is for anyone who wants a deeper understanding of how Tecloid works under the hood: how the app and mapper run, why a key fires immediately or after a short pause, how rules, layers, and modifiers interact, and how text reaches different applications. You don't need these details just to get started — the basics are covered on [Keymaps](./keymaps), [Rules and triggers](./rules), [Layers](./layers), and [Actions](./actions).

## The app, background mode, and the mapper

A single Tecloid instance runs per user session, while the settings window and key interception are kept separate:

- **Settings window and background mode.** Closing the settings window doesn't quit Tecloid or disable your remappings — the app keeps running in the [system tray](./interface#tray). Launching the app again simply opens the window of the existing instance. To quit completely, use the tray icon menu.
- **Starting and stopping the mapper.** Tecloid doesn't touch your keyboard until the **mapper** is running (via the [Start] button in the top bar, from the tray menu, or automatically when the app launches). While the mapper is stopped, all devices work directly as usual. You can still open [Quick actions](./quick-actions) from the tray menu, though running actions from it (and inserting text on Linux) requires the mapper to be running.
- **Live changes.** You can switch the active keymap, edit its rules and layers, or tune timings while the mapper is running. Changes take effect immediately — without restarting the mapper and even before you press [Save] (`Ctrl+S`), so you can test an adjustment right away and roll it back if needed. The mapper only restarts automatically when you change intercepted device settings.
- **Disconnecting and reconnecting devices.** If a selected keyboard or mouse temporarily disconnects (for example, a Bluetooth keyboard goes to sleep or a cable is unplugged), the mapper doesn't error out. Your other selected devices keep working, and the mapper picks the disconnected device back up automatically as soon as it reappears.

### Command line {#cli}

Running `tecloid` with no arguments opens the settings window of a running or new instance. The following flags are also available:

- `tecloid --minimized` — starts the app in the system tray (used for autostart). The settings window still opens if initial setup is needed or no system tray is available.
- `tecloid --version` — prints the application version.
- `tecloid --help` — prints a short usage summary.

## From keypress to action

The mapper intercepts key presses and releases at the level of **physical key codes** — before the operating system applies your keyboard layout (QWERTY, Dvorak, Colemak, etc.) — and emits the resulting events through virtual input devices. On Linux, only the devices you select are intercepted. On Windows, keyboards (and mouse buttons, if enabled) are intercepted within the user session, while synthetic input from other automation tools passes through without being intercepted again.

Keys that have no matching binding in the active keymap pass straight through to the system unchanged. When a binding does exist, the outcome of each keypress is decided in four steps:

1. If a [layer](#layers) is currently held, Tecloid checks the key's binding on that layer first.
2. If no layer is active (or the key is set to **Not set** on the layer), Tecloid looks for a matching [rule](#rule-selection) and checks its conditions.
3. Based on how the key is pressed, Tecloid determines whether it was a [short press, hold, or double press](#tap-hold).
4. The selected [action runs](#actions): simulating keystrokes, running a built-in macro, a system action, a Tecloid command, or typing text.

Because of this, the same physical key can type a character, move the cursor, or trigger a system command regardless of your active keyboard layout — depending on when and how you press it. For example, in the [Left Hand Control](./lhc) keymap, a short press on `CapsLock` pastes from the clipboard, while holding `CapsLock` activates the `edit` layer where physical `KeyH` sends Left Arrow. Release `CapsLock`, and `KeyH` types the letter from your current layout again.

### Why the mapper wants your mouse and touchpad {#mouse-and-touchpad}

Selecting your mouse and touchpad in [device settings](./settings#linux-devices) (or enabling mouse button interception on Windows) is useful even if you don't remap their buttons:

- **Instant pointer combos.** A click or wheel scroll immediately confirms a pending hold. Combos like `Ctrl`+wheel, `Shift`+wheel, or `Alt`+click react without delay on dual-role keys.
- **No accidental late taps.** A click, scroll, or touchpad tap marks a held layer as used, preventing a [late tap](#late-tap) when you release the trigger.
- **Safe remapping on layers.** The three main mouse buttons (left, right, and middle) can't be used as a rule trigger on the base layer, so you can't accidentally lock yourself out of the system, but you can assign actions to them on [layers](./layers#extra-keys).

## How a rule is selected {#rule-selection}

When you press a key (or key combination), the mapper matches it against the enabled rules of the active keymap. Rule order, conditions, and trigger specificity decide which rule runs.

### Rule priority {#rule-priority}

If a keymap contains multiple enabled rules with the same trigger, Tecloid checks them **top to bottom** in the order they appear on the [Rules](./rules) tab and applies the **first** one whose conditions match. If a rule is completely shadowed by another and can never trigger, the editor flags it on the rule card.

There are two exceptions to strict top-to-bottom order:

- **Specific modifier side beats generic.** A rule using `ControlLeft` always takes priority over a rule using generic `Ctrl`, regardless of where they sit in the list.
- **Longer combinations beat shorter ones.** If you have rules for both `A+S` and `A+S+D`, pressing all three keys together fires `A+S+D` regardless of their order in the list.

Top-to-bottom evaluation gives you two useful patterns:

- **Specific above general.** Place a conditional rule (for example, one restricted to a specific layout) **above** a general rule with the condition set to **Always** for the same trigger — otherwise the general rule matches first.
- **Exception (passthrough) rules.** To *disable* a general rule for one specific layout, place a rule for the same trigger with that layout condition above it and leave its actions set to **Not set**. In that layout, the key passes through to the system unchanged without reaching the rule below.

### Conditions

A rule's condition checks the system's current keyboard layout at the moment the trigger is pressed. If the layout doesn't match, the rule is skipped and Tecloid checks the next matching rule (or passes the physical key through if no other rule matches). See [Rules → Condition](./rules#condition) for how to configure this.

### Multi-key triggers {#trigger-chords}

A rule trigger can be a combination of several keys, not just a single key:

- **Modifier shortcuts** (for example, `Ctrl+KeyC`). Match only when **exactly** the specified modifiers are held. A rule on `Ctrl+KeyC` therefore doesn't interfere with `Ctrl+Shift+C` reaching the application.
- **Simultaneous ordinary keys (chords).** The keys must be pressed almost together, within a brief combo window. If the chord doesn't complete, the pressed keys are sent as ordinary input.
- **Limitations.** [Double press](#double-tap) and [late tap](#late-tap) aren't available for multi-key triggers.

## Short press, hold, and double press {#tap-hold}

When a rule only defines a **short press** (holding doesn't activate a layer or hold a key, and no double press is assigned), the mapper has nothing to wait for — the action fires **immediately on key down**. A delay or wait only happens when a single key serves more than one role.

### Hold threshold and detection modes {#hold-threshold}

When a key has both a short press and a hold action or layer, Tecloid can't tell at the instant you press it which one you intend:

- release the key before the **hold threshold** (200 ms by default) without pressing other keys — the short press fires on release;
- keep holding until the threshold expires — the hold activates.

During fast typing, fingers often overlap: the next key is pressed a fraction of a second before the previous one is released. What the mapper does when **another key** is pressed before the threshold expires depends on the hold detection mode (set globally in [Settings → Timing](./settings#timing) or per rule in [advanced rule options](./rules#hold-timing)).

Imagine holding `Space` opens a navigation layer where `KeyH` is Left Arrow:

| Scenario before the threshold expires | After release (default) | Immediately on press |
| --- | --- | --- |
| **Typing roll:** hold `Space` → press `KeyH` → release `Space` → release `KeyH` | Short `Space`, then `KeyH` (the mapper briefly buffers input to preserve character order) | Layer activates, sends Left Arrow |
| **Nested press:** hold `Space` → press and release `KeyH` → release `Space` | Layer activates, sends Left Arrow | Layer activates, sends Left Arrow |
| **Modifier only:** hold `Space` → press `Shift` | Waits for the next ordinary key | Waits for the next ordinary key |

**After release** protects typing keys (`Space`, letters, punctuation) from accidental holds. **Immediately on press** gives the fastest response for dedicated layer or modifier keys, but any overlapping keystroke during fast typing triggers the hold too.

Clicking a mouse button or scrolling the wheel on a selected pointing device while a decision is pending immediately confirms the hold in either mode. For practical tips on tuning the threshold, see [Troubleshooting](./troubleshooting#accidental-layer).

::: info ℹ️ Built-in recognition refinements
To make layers and modifiers feel natural without manual per-rule tuning, Tecloid applies three built-in heuristics:

- **Transparent key while typing.** In **After release** mode, if a layer trigger types a character on short press and the first ordinary key pressed after it is transparent (**Not set**) on that layer, Tecloid recognizes ordinary typing and resolves it as text input even if the hold threshold has already passed.
- **Quick release of a non-typing trigger.** If a layer trigger's short press doesn't type a character (for example, `CapsLock` sends `Escape` or Paste), briefly overlapping it with a mapped layer key still counts as using the layer — even if you release the trigger slightly before the layer key.
- **Single modifier key.** When a rule's detection mode is left at **Default**, Tecloid automatically uses **Immediately on press** for a single modifier key that holds as the same or another single modifier (for example, `ShiftLeft` with a short-press action). This lets you release `Shift` slightly before the letter and still get a capital letter. An explicit mode chosen in the rule's options always takes precedence.
:::

### Double press {#double-tap}

When a single-key trigger has a **Double-tap action** assigned, after the first short release Tecloid waits for the **double-tap window** (200 ms by default) to see whether a second press follows. Because of that, a single press on such a key fires after a short pause following release; if you don't need a double press, leave the field set to **Not set**.

Even so, the mapper doesn't hold up neighboring keys: if you press *another* key while waiting for the second press, the pending single press fires immediately before it so character order stays intact. If you press the trigger a second time within the window and *hold* it (when the rule also has a layer or key on hold), the hold activates instead of the double press. Double press isn't available for multi-key triggers.

### Late tap {#late-tap}

The [Late tap](./rules#hold-timing) checkbox acts as a safety net for typing keys (like Space or punctuation) that open a layer on hold. If you slightly overhold the trigger and the layer has already activated, but you release the key **within twice the hold threshold** (for example, under 400 ms with a 200 ms threshold) without having [used the layer](#layer-used), Tecloid still runs the short press.

This option is only available for a single-key layer trigger when no extra key is held alongside the layer and the short press isn't swallowed. If the rule also has a double press configured and the hold started on the second press within the double-tap window, late tap won't fire again on release (the first press was already sent before entering the layer).

### Layer trigger right after typing letters {#after-typing}

When a layer trigger is a key you also type with (such as `Space`), pressing it immediately after a letter almost always means you're continuing to type, not trying to open a layer.

So in **After release** mode (for a plain layer trigger with no extra key held alongside it, no double press, and no modifiers held), pressing the trigger right after an ordinary letter `A–Z` (within about 135 ms) fires it immediately as a short press without interrupting your typing flow. To open that layer right after typing a word, pause briefly before holding the trigger.

## How layers work {#layers}

For how to create a layer, bind it to a rule, and assign keys, see [Layers](./layers). Here's how the mapper resolves keypresses while a layer is held.

### Lookup order

A layer activates when the mapper recognizes a hold on its trigger and stays active until the trigger is released. While it's active, every keypress is checked in this order:

1. **Active layer.** If the key has an action or **Swallow** assigned on the layer, the layer fully determines the result.
2. **Keymap rules (base layer).** If the key is set to **Not set** on the layer (a transparent key), its normal rules from the **Rules** tab apply with all their conditions, priorities, and press types.
3. **The physical key itself.** If no rule matches either, the key passes through to the system as-is.

An important consequence: any explicit binding (or **Swallow**) on the active layer overrides that key's rules on the **Rules** tab — including a rule that would have opened another layer.

### Multiple layers at once

Layers in Tecloid **don't stack or merge**: only one top layer is active at any moment. If you're holding one layer and press a key left transparent on it whose rule opens a second layer, the second layer becomes active. Keys left **Not set** on the second layer fall through to the base layer (rules or physical key), not to the first layer.

Example: holding `Space` opens layer `nav` (`KeyJ` → Left Arrow, `KeyK` → Down Arrow), and holding `Tab` opens layer `sym` (`KeyJ` → `X`, `KeyK` → **Not set**).

| Held triggers | `KeyJ` | `KeyK` |
| --- | --- | --- |
| `Space` | Left Arrow (`nav`) | Down Arrow (`nav`) |
| `Space`, then `Tab` | `X` (`sym`) | ordinary `K` (from the base layer, since it's unset in `sym`) |
| `Space` (`Tab` released) | Left Arrow (`nav`) | Down Arrow (`nav`) |

- The active layer is always the one whose trigger was pressed last.
- Releasing a trigger turns off only its own layer: if the previous layer's trigger is still held, control immediately returns to it.
- If the same layer is opened by two different triggers simultaneously, it stays active until the last of them is released.

### When a layer counts as used {#layer-used}

A layer is marked as used if, while its trigger is held, you press any other key or (when a pointing device is selected in mapper settings) click a mouse button, scroll the wheel, or touch the touchpad. Once a layer has been used, [late tap](#late-tap) won't fire when you release its trigger.

## How actions run {#actions}

For an overview of action types and the picker dialog, see [Actions](./actions). Here's how the mapper executes them in practice.

### Key simulation: modifiers and release {#key-simulation}

- **Combining modifiers.** Modifiers you physically hold (as well as modifiers from the rule's [Also hold key with layer](./rules#hold-key-on-layer) option) combine with the assigned action. If `KeyH` on a layer sends `ArrowLeft`, holding `Shift` at the same time sends `Shift+ArrowLeft` to the application.
- **Clean key release.** The mapper tracks which virtual key it pressed for each physical key and releases that exact key when you let go. If you press `KeyH` (`ArrowLeft`) on a layer, release the layer trigger first, and then release `KeyH`, Left Arrow is still released cleanly with no stuck keys.
- **Extending modifiers on a layer.** The [Hold modifiers](./layers#hold-modifiers) checkbox on a layer key presses that key's modifiers on first press and keeps them held until the layer trigger is released. Unlike the rule option [Also hold key with layer](./rules#hold-key-on-layer), no modifier is held in advance when the layer opens. While the layer trigger stays held:
  - pressing the same key again sends only the main key without re-pressing the modifier or adding extra delay;
  - pressing another key on the same layer **with the same checkbox enabled** updates the set of held modifiers without dropping shared ones — for example, moving from `AltLeft+ShiftLeft+Tab` to `AltLeft+Tab` releases `ShiftLeft` while keeping `AltLeft` held continuously so the window switcher stays open;
  - modifiers held this way remain active in the system until the layer closes (so regular arrow keys work in an open `Alt+Tab` switcher too), and modifiers you hold physically aren't reset.

### Built-in macros {#builtin-macros}

A built-in macro (`builtin:`) runs a sequence of text editing and navigation steps. Tecloid waits for the **pause between steps** (20 ms by default) between consecutive steps, and for the **modifier delay** (5 ms by default) before pressing the main key in a chord with modifiers. If a heavy application drops individual steps or occasionally receives a chord without its modifier, try raising these values slightly in [Settings → Timing](./settings#timing).

A macro that runs longer than the **macro time limit** (10 s by default) is stopped forcibly and any modifiers it held are released. If you trigger a macro while the previous one is still running, the new run is queued (up to three waiting runs; extra calls beyond that are dropped) so two sequences of edits don't get interleaved.

### System actions, KDE, and XDG

Unlike a raw shortcut simulation like `ControlLeft+KeyC`, a system action (`sys:`) describes an *intent*, and Tecloid picks the right way to carry it out for the current OS and desktop environment at the moment it fires:

- **Editing and text navigation** (`sys:copy`, `sys:paste`, `sys:undo`, moving by word, etc.). Translated into the right keystrokes on the fly — accounting for OS conventions, your current keyboard layout (so the right letter fires even on non-QWERTY layouts like Dvorak or QWERTZ), and the active window class (Linux terminals automatically get terminal shortcuts). Right after Copy or Cut, Tecloid also briefly holds focus switches, Paste, and clipboard-based text insertion until the clipboard updates (see [How system wrappers work](./action-reference#system-wrappers) and [Copy, Cut, and Paste](./action-reference#clipboard-actions)).
- **Windows, workspaces, and session.** Called through native OS and desktop environment mechanisms (or standard desktop shortcuts where no direct API exists). Actions that aren't supported in the current environment are marked in the picker; see [OS Support and Limitations](./os-support#known-limitations) for the summary of limitations.

**KDE** actions (`kde:`, available on KDE Plasma) invoke global actions registered in the session by Plasma, KWin, and apps directly — even if they don't have a shortcut assigned in KDE settings. **XDG** actions (`xdg:`, available on Linux) launch extra actions defined in installed applications' `.desktop` files (for example, a browser's "New Private Window").

### Text input {#text-input}

The **Paste** action (`sys:paste`) simply tells the active window to paste whatever is already on your clipboard. A [text action](./actions#text) (`text:`) and cells in the [emoji menu](./emoji) have a different job — inserting a specific string (up to 64 KiB) or character regardless of your current keyboard layout.

When you pick a character or snippet from a popup (emoji menu or quick actions), Tecloid remembers which window you were working in before opening the menu and waits a fraction of a second for focus to return to that exact window after closing the popup. If focus doesn't return or switches to another window, typing is canceled so text doesn't land in the wrong field.

On **Windows**, there is no text input method to configure:

- Short single-line `text:` actions from rules and layers send characters directly via Unicode system input, without touching the keyboard layout or clipboard.
- Strings of 32+ characters, multiline text, and emoji or quick actions popups paste the full text in one shot through the clipboard, saving and restoring its previous contents.
- Due to Windows security protections, a standard (non-elevated) Tecloid process can't send keys or text into windows running as administrator, or to the lock screen and UAC prompts.

#### Text input methods (Linux) {#text-input-methods}

On **Linux**, choose how text is delivered in [Settings → Mapper → Text input](./settings#text-input). The list shows only methods supported by your current graphical session, and the best fit is marked as the default:

| Method | Default on | Clipboard | Notes and limitations |
| --- | --- | --- | --- |
| **EIS (ei_text.utf8)** | KDE Plasma 6 on Wayland (KWin 6.8+) | Not used | Sends UTF-8 text and emoji directly into the active text field. For apps without a standard Wayland text field, use a clipboard-based method |
| **GNOME CommitText** | GNOME on Wayland (with the Tecloid extension) | Not used | Immediately commits the whole string into native Wayland apps. For XWayland windows, use a clipboard-based method |
| **XTest (xdotool)** | X11 sessions (such as Cinnamon) | Not used | Types via `xdotool` with no permission prompts. Pauses between non-ASCII characters, so long phrases type noticeably slower |
| **libei + clipboard** | Wayland without direct text input | When needed | Types short single-line phrases via key simulation when all characters exist in the active layout; if any character (such as an emoji) is missing, or the text is 32+ characters or multiline, pastes **the entire text** through the clipboard |
| **Paste from clipboard** | — | Always | Always pastes the entire text through the clipboard on Wayland. Best for long snippets and apps that don't handle rapid character-by-character typing well |

Tecloid strictly follows the method you choose: automatic fallback to the clipboard only happens inside **libei + clipboard** mode. If the selected method fails, Tecloid shows a notification.

**Clipboard safety.** Whenever pasting through the clipboard, Tecloid first saves the current clipboard contents, places your text there, sends the paste shortcut, and then restores the previous data (if you copy something new during that moment, your new copy stays). If the clipboard holds a password marked as secret by a password manager, or data too large to save safely, Tecloid cancels the paste rather than risking your clipboard contents.

**Wayland portal permissions.** Methods that go through a Wayland desktop portal ask for permission to access the keyboard and (for clipboard modes) the clipboard on first use. Tecloid remembers the granted token. If you accidentally denied the prompt or input stops working, click [Reset saved permissions] in mapper settings — the system will ask again on the next input.

#### Paste shortcut {#paste-shortcut}

The **Paste shortcut** setting ([Settings → Mapper → Text input](./settings#text-input)) controls which shortcut Tecloid sends for clipboard-based text insertion on Linux and for the **Paste** system action (`sys:paste`).

In **Automatic** mode, Tecloid detects terminals (Konsole, GNOME Terminal, kitty, Alacritty, etc.) by active window class and sends them `Ctrl+Shift+V`, while regular windows receive `Ctrl+V`. A built-in terminal inside an IDE or code editor belongs to the editor's window, so its window class matches the editor — see [Troubleshooting](./troubleshooting#terminal-paste) for how to handle those cases.
