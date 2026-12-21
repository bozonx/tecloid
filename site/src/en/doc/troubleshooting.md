---
title: Troubleshooting
description: How to diagnose and fix issues with starting the mapper, keymaps, layers, timing, and text input in Tecloid.
---

# Troubleshooting

## Mapper and devices

### The Tecloid tray icon isn't visible (GNOME) {#tray-icon}

On GNOME, system tray icons are displayed by the **AppIndicator and KStatusNotifierItem Support** extension. Without it, the Tecloid icon and menu won't appear in the top bar. See [Tecloid icon in the GNOME top bar](./installation#gnome-tray-icon) for how to install and enable it.

To open the app window even without a tray icon, launch Tecloid again from your application menu or run `tecloid` [from a terminal](./advanced#cli).

### Remappings don't work after logging in or launching the app {#autostart}

1. Open the Tecloid window and check the button in the top-right corner: if it says **Start**, the mapper is stopped — start it
2. To avoid enabling everything manually each time, check two separate settings:
   - **Settings → Main → Launch at login** — starts the app itself in the background
   - **Settings → Mapper → Start the mapper when the application launches** — turns on key interception as soon as Tecloid starts
3. Check the top bar of the window to make sure the right keymap is currently active

### A keyboard or mouse is missing from the device list, or says “No access” {#device-list}

On Windows, individual devices aren't selected — instead, use the **Intercept all keyboards** and **Intercept buttons of all mice** checkboxes in **Settings → Mapper → Devices**.

On Linux, open **Settings → Mapper → Devices → Select devices…**:

- If the device isn't listed on the **Keyboards** or **Mice** tab, switch to **All devices** and expand **Other devices** at the bottom. Touchscreens, drawing tablets, and gamepads aren't intercepted by the mapper
- If the device row says **No access · Install rules**, udev permissions aren't set up. If you installed from the archive, run `./install-linux.sh permissions`; if you installed from `.deb`, `.rpm`, or `.pkg.tar.zst`, reinstall the package
- If it says **No access · Check session**, the udev rule is installed, but access is only granted to an active local graphical session (via `uaccess`), not a remote connection or another user's session
- If it says **No access · Outside Tecloid rules**, udev hasn't tagged the device as a keyboard, mouse, touchpad, or HID keyboard — you'll need a custom udev rule for it

### A device is selected, but the mapper won't start or keeps stopping {#mapper-start}

Open **Settings → Mapper** and check the status card at the top of the page:

- **No input device selected** (the [Start] button is disabled, or settings were migrated from another OS) — choose a keyboard or mouse under **Devices**. Linux device paths don't apply to Windows and vice versa
- **`/dev/uinput` is missing** (Linux) — the kernel module for creating a virtual keyboard isn't loaded. Run `sudo modprobe uinput`, or configure permissions with `./install-linux.sh permissions`, which also enables loading the module at boot
- **No access to `/dev/uinput` or the keyboard** (Linux) — run `./install-linux.sh permissions` (for the archive install) or reinstall the `.deb` / `.rpm` / `.pkg.tar.zst` package, and make sure you're in a local session
- **Waiting for input device** — the selected keyboard is currently disconnected (for example, a Bluetooth keyboard is off or a cable is unplugged). You don't need to stop the mapper: it will resume automatically once the device reconnects
- **Mapper is already running in another process** — only one Tecloid instance per user account can intercept input (for example, if another copy of the app is still running). Quit the second instance before starting
- **Error in the active keymap** — if the active keymap's rules, layers, or actions have a blocking error (such as a rule pointing to a deleted layer or an invalid key code), the mapper won't start until the error is fixed

### Media keys, scroll wheel, or modifier + wheel don't work {#media-and-mouse}

- **Media keys and extra keyboard buttons (Linux).** A single physical device often exposes multiple interfaces (`Consumer Control`, `System Control`, `Mouse`, etc.). Open **Settings → Mapper → Devices → Select devices…** and check the entire group for your device — extra interfaces don't hurt
- **Hold modifier + mouse click or wheel.** If a key has both a short press and a hold (for example, it acts as `Ctrl` or opens a layer when held), the mapper only detects a click or scroll before the hold threshold expires if that mouse or touchpad is also selected under **Devices** (on Windows, with **Intercept buttons of all mice** enabled)
- **Capturing a non-standard button in the editor (Linux).** If key capture doesn't respond to an extra mouse or macropad button, first select the device in mapper settings, **start the mapper**, and try capturing again. If a warning appears about an unknown key code (`KEY_UNKNOWN`), that scan code needs to be mapped at the system level with `udev hwdb` first. DPI or profile-switch buttons that the device handles internally without reporting them to the OS can't be intercepted

---

## Keymaps and rules

### All keymaps disappeared or the wrong list opened {#missing-keymaps}

Check the path in **Settings → Main → Paths → Keymaps folder**:

- If you changed the keymaps folder, remember that Tecloid doesn't move existing files there automatically — it immediately reads keymaps from the newly chosen folder. Switch back to the previous folder (see [Where keymaps are stored](./keymaps#folder) for the default paths) or copy your `.json` files into the new folder manually
- If you added keymap files manually, check their names and extension: Tecloid only loads `.json` files with valid names (no control characters and not starting with a dot). A corrupted JSON file won't be overwritten, but it can't be loaded — check its syntax

### Changes to a keymap aren't taking effect {#keymap-assignment}

Check the most common causes:

1. **You're editing one keymap while another is active.** Opening a keymap in the editor doesn't activate it. If a banner under the tab bar says *“You are editing ‘…’, but ‘…’ is active.”*, click [Make active] on it (or pick the right keymap in the top bar). See [How to activate and test a keymap](./keymaps#activate)
2. **The mapper is stopped or waiting for a device.** Check the button in the top-right corner of the window: when the mapper is running, it says [Stop]. Also make sure you're pressing the key on the physical device selected in **Settings → Mapper → Devices**
3. **You didn't save before closing or exiting.** While the active keymap is open in the editor, edits apply to the running mapper immediately, even without saving. But if you discard unsaved changes or restart the app without them, the keymap reverts to the saved version — press **Save** (`Ctrl+S`) whenever a dot `•` appears on the editor tabs
4. **The rule is disabled, incomplete, or shadowed by another rule.** Open the **Rules** tab:
   - make sure the rule card isn't dimmed (disabled via the context menu) and has a trigger set
   - if multiple rules share the same trigger, Tecloid checks them **top to bottom** and picks the first match — a conditional rule (such as one for a keyboard layout) must be **above** a rule with the condition set to **Always**
   - check the card for error or shadowing warnings
5. **Wrong action selected.** The action picker saves whatever is in the **Action** field, not the search box below it. When typing letter and digit codes manually, write `KeyA` and `Digit1` rather than `A` and `1`, and include the side for modifiers (`ControlLeft`, not `Control`)
6. **The keymap file was changed outside Tecloid.** If a file was updated through a file manager or sync tool (like Syncthing), click [Refresh] on the **Keymaps** page — Tecloid will reload the list, the active keymap, and the keymap open in the editor. See [External changes to keymap files](./keymaps#external-keymap-changes)

### Reordering keymaps or menu pages opens the wrong item {#reordered-slots}

The actions **Activate keymap N**, **Show Emoji & Symbols menu page N**, and **Show Quick Action Menu page N** reference the item's **position** in the list, not its name:

- if you reorder cards on the **Keymaps** page or delete one of them, update the `N` numbers in your switching actions
- the same applies to dragging or deleting page tabs in **Emoji** and **Quick actions**
- if a keymap or page with that number no longer exists, Tecloid shows a notification and doesn't switch

### The quick actions menu opens, but actions from it don't run {#quick-menu-stopped}

Quick actions are available from the tray menu even while the mapper is stopped. However, the actions themselves execute through the mapper — click [Start] in Tecloid's top bar.

### A binding works in one window, but not in another {#per-window}

- **Layout condition on the rule.** If different windows use different keyboard layouts, a rule with a layout condition will only fire where the matching layout is active
- **Administrator apps on Windows.** If the active window is running as administrator (or a UAC prompt / lock screen is open) while Tecloid runs with normal privileges, Windows blocks remapped keys and text from reaching it (UIPI protection)
- **Missing desktop extension on Linux:**
  - on **GNOME**, the `tecloid@bozonx.dev` extension must be installed and enabled to detect the active window, current layout, and some system actions (after installing from the archive, log out and back in and enable the extension — see [Installing on GNOME](./installation#install-from-archive))
- **App or desktop shortcuts.** System editing actions (`sys:copy`, `sys:paste`, etc.) adapt to the active window (for example, sending `Ctrl+Shift+C` / `Ctrl+Shift+V` to terminals), whereas an explicit combo like `ControlLeft+KeyV` is always sent the same way. Window-tiling and clipboard-history actions (`sys:showClipboardHistory`) on GNOME and Cinnamon rely on the desktop's built-in shortcuts — see [Known Linux limitations](./linux-support#known-limitations)

---

## Layers, timing, and macros

### A layer doesn't activate at all {#layer-not-activating}

A layer created on the **Layers** tab does nothing on its own until at least one rule activates it. Open the **Rules** tab, create a rule with the desired trigger key, and pick your layer under **When held** (and make sure the rule is enabled). If the layer used to work, then you deleted and recreated it, select the new layer in the rule again.

### A layer activates instead of typing a letter during fast typing {#accidental-layer}

Tap and release the trigger key on its own:

- If the layer activates even on a single tap, raise the **Hold threshold** (in **Settings → Timing** or in that rule's advanced options). If you only occasionally overhold the layer trigger without pressing other keys, enable **Late tap** in the rule's advanced options
- If the layer only activates when two keys overlap during fast typing (the second key goes down before the first is released), check **Hold detection**. In **As soon as another key is pressed** mode, any overlap activates the layer immediately — switch the global setting or the rule option to **After another key is released**. See [Hold threshold and detection modes](./advanced#hold-threshold)

### A layer doesn't activate right after typing letters {#typing-streak}

If the layer trigger is a key you also type with (such as `Space`) and it's in **After another key is released** mode, pressing it within 135 ms of an ordinary letter `A–Z` is treated as continued typing, so Tecloid fires the short press immediately. To open the layer right after a word, pause briefly after the last letter before holding the trigger. See [Layer trigger right after typing letters](./advanced#layer-trigger-after-typing).

### A key on a layer does something unexpected {#unexpected-layer-key}

Check the key's setting on the **Layers** tab (and under **Extra keys** below the visual keyboard):

- If the key is set to **Not set** (transparent key), the layer doesn't intercept it: its rule from the **Rules** tab runs, or the physical key passes through if there's no rule. To make a key do nothing on a layer, select **Swallow**
- The **QWERTY / Tecloid codes** toggle above the visual keyboard only changes the labels on screen and doesn't tie the layer to a keyboard layout: keys always correspond to their physical position
- Modifiers combine with layer actions: physically held `Shift` (as well as the key set in the rule's **Also hold key with layer** option, or a modifier from a previous key with **Hold modifiers** checked) is added to the keypress
- Layers **don't stack or merge**: if you hold triggers for two different layers at the same time, only the most recently activated layer applies, and its transparent keys (**Not set**) fall back to the base layer, not the previous held layer. See [How layers work](./advanced#how-layers-work)

### A single press fires with a noticeable delay {#tap-delay}

Two rule options can delay a short press:

1. **Double-tap action.** If the rule has a **Double-tap action** filled in, a single press has to wait for the **Double-tap window** (200 ms by default) to confirm no second press is coming. If you don't need a double press, set it to **Not set**; if you do, shorten the interval in the rule's advanced options. See [Double press](./advanced#double-tap)
2. **Hold on the same key.** When a key has both a short press and a hold action or layer, the short action fires **on release**, not on press

### A built-in macro skips steps or fires without its modifier {#macro-timing}

Some applications can't keep up with a rapid sequence of keystrokes. Open **Settings → Timing** and slightly increase **Pause between steps** (if individual steps are dropped) or **Modifier delay** (if the app receives a key without its modifier instead of `Ctrl+C` or `Shift+Home`).

---

## Text input and emoji

### Text or emoji don't get typed at all {#text-and-emoji-input}

If a text action (`text:`) or choosing a cell in the emoji menu doesn't insert anything, check the cause for your system:

- **Desktop portal permission denied (Linux, Wayland).** On first use of portal-based methods (**EIS**, **libei + clipboard**, **Paste from clipboard**), your desktop prompts for access to the keyboard and/or clipboard. If you closed or denied it, open **Settings → Mapper → Text input**, click [Reset saved permissions], trigger text input again, and approve the prompt
- **The input method doesn't support characters outside your layout (Linux).**
  - On **KDE Plasma 6 (Wayland)** with KWin 6.8+, the direct **EIS (ei_text.utf8)** method is recommended (it sends text directly, including long strings up to 64 KiB). On earlier KWin versions or for apps without a standard Wayland text field, choose **libei + clipboard** or **Paste from clipboard**: in **libei + clipboard** mode, strings with characters outside the current layout (including emoji), text of 32+ characters, and multiline snippets are pasted via the clipboard
  - On **GNOME (Wayland)**, **GNOME CommitText** requires the Tecloid extension to be enabled and works only in native Wayland apps where focus is in a text field. For XWayland windows or fields without an input context, switch to **libei + clipboard** or **Paste from clipboard**
  - On **X11** (such as Cinnamon), **XTest (xdotool)** is used — make sure `xdotool` is installed (or set its path in settings). Keep in mind that for strings with non-ASCII characters, `xdotool` pauses 100 ms between characters, so long phrases type slowly
- **Target window lost focus with the emoji popup.** When the emoji menu opens, Tecloid remembers the active window, and after you pick a character it waits for focus to return to that window (up to 0.5 s on Linux). First place the text cursor in the desired field, open the popup, and pick a character without clicking into another window
- **Clipboard holds a password or oversized data (Linux and Windows for clipboard-based paste).** Before pasting via the clipboard (in Linux clipboard modes, and on Windows for popups, 32+ character text, and multiline text), Tecloid saves the current clipboard contents so it can restore them afterward. If the clipboard holds a secret from KDE's password manager, an unsupported format, or a very large object (over 64 MiB, more than 128 formats, or a Linux source taking longer than 2 seconds to respond), Tecloid cancels the paste to protect your data. Copy some short plain text to the clipboard and try again
- **Window running as administrator (Windows).** Just like with keys, Windows blocks a non-elevated process from typing text into programs running as administrator

### Paste works in my editor, but not in my terminal {#terminal-paste}

This happens with the **Paste** action (`sys:paste`), with clipboard-based text input methods on Linux (**libei + clipboard**, **Paste from clipboard**), and on Windows when pasting from popups, multiline text, or `text:` strings of 32+ characters (which use the clipboard and `Ctrl+V`). Direct methods — **EIS (ei_text.utf8)**, **GNOME CommitText**, **XTest (xdotool)**, and short single-line Unicode input on Windows — don't use the clipboard or the paste shortcut.

In **Paste shortcut → Automatic** mode (**Settings → Mapper → Text input**), Tecloid detects terminals (Konsole, GNOME Terminal, kitty, Alacritty, etc.) by window class and sends `Ctrl+Shift+V` to them, and `Ctrl+V` to everything else. Paste fails in two cases:

1. **An embedded terminal in an IDE or editor** (for example, VS Code or JetBrains IDEs). Its window belongs to the editor, so Tecloid sees the editor's window class and sends `Ctrl+V`. Adjust the `Ctrl+V` / `Ctrl+Shift+V` binding in the editor itself or pick a suitable paste shortcut
2. **A non-standard shortcut in your terminal.** Check manually which shortcut pastes text in your terminal, and if needed, turn on **Use a separate paste shortcut in terminals** in **Settings → Mapper → Text input** and choose the right one (`Ctrl+Shift+V`, `Shift+Insert`, etc.)

---

## Viewing error details (logs) {#logs}

If a notification or status card says *“Details are in the application log”*, run Tecloid from a terminal to see the exact diagnostic messages:

1. Quit Tecloid completely from the tray icon menu
2. Run `tecloid` in a terminal and reproduce the issue. For verbose logs, set the `RUST_LOG=debug` environment variable before starting
3. If you can't resolve the issue, attach the terminal output along with your OS and desktop environment details to a [GitHub issue](https://github.com/bozonx/tecloid/issues)
