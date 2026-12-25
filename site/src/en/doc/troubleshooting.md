---
title: Troubleshooting
description: How to diagnose and fix issues with starting the mapper, keymaps, layers, timing, and text input in Tecloid.
---

# Troubleshooting

## Mapper and devices

### The tray icon isn't visible (GNOME) or keys stay remapped after closing the window {#tray-icon}

- **Closing the main window doesn't quit Tecloid.** Clicking the window's close button (`×`) only hides it to the [system tray](./interface#tray), while Tecloid and the running mapper keep working in the background. To temporarily restore normal keyboard behavior, click [Stop] in the top bar (or **Mapper on / off** in the tray menu). To exit completely, choose **Quit** from the tray icon menu
- **No tray icon in the GNOME top bar.** On GNOME, system tray icons are displayed by a separate **AppIndicator and KStatusNotifierItem Support** extension — see [Tecloid icon in the GNOME top bar](./installation#gnome-tray-icon) for how to install and enable it. Without a tray icon, launch Tecloid again from your application menu or run `tecloid` [from a terminal](./advanced#cli) to open the running instance's window

::: info ℹ️ If the app itself won't start on Windows
If you see a missing `VCRUNTIME140.dll` error or a **SmartScreen** warning on first launch, see [Installing on Windows](./installation#windows).
:::

### The mapper doesn't start automatically at login or app launch {#autostart}

To have Tecloid and key interception start on their own, check two separate settings (see [Configuring autostart](./interface#autostart)):

- **Settings → Main → Launch at login** — starts the app itself in the background in the system tray
- **Settings → Mapper → Start the mapper when the application launches** — turns on key interception as soon as Tecloid starts

To start the mapper manually, click [Start] in the top-right corner of the window (or **Mapper on / off** in the tray menu).

### A keyboard or mouse is missing from the device list, or says “No access” {#device-list}

On Windows, individual devices aren't selected — use the **Intercept all keyboards** and **Intercept buttons of all mice** checkboxes in **Settings → Mapper → Devices**.

On Linux, open **Settings → Mapper → Devices → Select devices…**:

- If the device isn't in the main list, expand **Other devices** at the bottom of the **All devices** tab (opened by default — if you're on **Keyboards** or **Mice**, switch to **All devices** first). Touchscreens, drawing tablets, and gamepads aren't intercepted by the mapper
- **No access · Install rules** — udev permissions aren't configured. If you installed from the archive, run `./install-linux.sh permissions`; if you installed from `.deb`, `.rpm`, or `.pkg.tar.zst`, reinstall the package
- **No access · Check session** — the udev rule is installed, but access is only granted to an active local graphical session (via `uaccess`), not a remote connection or another user's session
- **No access · Outside Tecloid rules** — udev hasn't tagged the device as a keyboard, mouse, touchpad, or HID keyboard, so it needs a custom udev rule

### A device is selected, but the mapper won't start or keeps stopping {#mapper-start}

Open **Settings → Mapper** and check the status card at the top of the page as well as any warning banner above the page:

- **The [Start] button is disabled** (“Select a keyboard below to start the mapper”) — choose a device under **Devices**. If you migrated your settings file from another OS, reselect your devices: Linux device paths don't apply on Windows and vice versa
- **`/dev/uinput` is missing** (Linux) — the kernel module for creating a virtual keyboard isn't loaded. Run `sudo modprobe uinput` or `./install-linux.sh permissions` (which also enables loading the module at boot)
- **No access to `/dev/uinput` or the keyboard** (Linux) — run `./install-linux.sh permissions` (for the archive install) or reinstall the `.deb` / `.rpm` / `.pkg.tar.zst` package, and make sure you're in an active local session
- **The selected keyboard is not connected** — the device is currently disconnected (for example, a Bluetooth keyboard is asleep or unplugged). If the mapper was already started, you don't need to stop it: it stays in the **Running** state and picks the device up automatically once it reconnects
- **Error in the active keymap** — if a keymap file was edited by hand and contains an invalid key code, action, or reference to a missing layer, an error banner appears at the top of the window and the mapper won't start until it's fixed
- **Cannot start the mapper. See the application log** — check the [application log](#logs) (for example, if the device or interception lock is held by another mapper process)

### Media keys, scroll wheel, or modifier + wheel don't work {#media-and-mouse}

- **Media keys and extra keyboard buttons (Linux).** A single physical device often exposes multiple interfaces (`Consumer Control`, `System Control`, `Mouse`, etc.). In **Settings → Mapper → Devices → Select devices…**, check the entire group for your device — extra interfaces don't hurt
- **Hold modifier + mouse click or wheel.** If a key combines a short press and a hold (for example, `Ctrl` or a layer when held), the mapper only detects a click or wheel scroll before the hold threshold expires when that mouse or touchpad is also selected under **Devices** (on Windows, with **Intercept buttons of all mice** enabled; see [Why the mapper uses a mouse and touchpad](./advanced#why-the-mapper-uses-a-mouse-and-touchpad))
- **Capturing a non-standard button in the editor (Linux).** If key capture doesn't respond to an extra mouse or macropad button, first select the device in mapper settings, **start the mapper**, and try capturing again. If a warning appears about an unknown system code (`KEY_UNKNOWN`), map that scan code to a key via `udev hwdb` first. DPI or profile-switch buttons handled internally by the device without reporting to the OS can't be intercepted

---

## Keymaps and rules

### All keymaps disappeared or the wrong list opened {#missing-keymaps}

Check the path in **Settings → Main → Paths → Keymaps folder**:

- Changing the keymaps folder doesn't move existing files automatically — Tecloid immediately reads keymaps from the newly chosen folder. Switch back to the previous folder (see [Where keymaps are stored](./keymaps#folder) for default paths) or copy your `.json` files into the new folder manually
- If you added keymap files manually, check their names and extension: Tecloid only loads `.json` files with valid names (no control characters and not starting with a dot). Tecloid never overwrites a corrupted JSON file, so fix its syntax before loading it

### Changes to a keymap aren't taking effect {#keymap-assignment}

Check the most common causes:

1. **You're editing one keymap while another is active (or none is active).** Opening a keymap in the editor doesn't activate it. If a banner under the tab bar says *“You are editing “…” , but “…” is active.”* (or *“…no keymap is active.”*), click [Make active] on it or pick the keymap in the top bar ([details](./keymaps#activate))
2. **The mapper is stopped or you're pressing a key on another device.** When the mapper is running, the top-right button says [Stop]. On Linux, make sure you're pressing the key on the physical device selected in **Settings → Mapper → Devices**
3. **Unsaved edits were discarded.** While the active keymap is open in the editor, edits apply live even before saving. When closing the editor or quitting Tecloid, you're prompted to save unsaved changes, but if you choose **Discard** (or if the process terminates abnormally), the keymap reverts to the version on disk — press **Save** (`Ctrl+S`) whenever a dot `•` appears on an editor tab
4. **The rule is disabled, incomplete, or shadowed by another rule.** On the **Rules** tab, check that the rule card isn't dimmed (disabled), has an action or layer assigned, and shows no warnings. Rules sharing the same trigger are checked **top to bottom** until the first match: place a layout-conditional rule **above** a rule with the **Always** condition ([rule priority](./advanced#rule-priority))
5. **Wrong key order for a combo trigger (or a chord of two regular keys).** When pressing a modifier combo trigger, hold the modifiers **before** pressing the main key. Chords of two regular keys (such as `KeyJ+KeyK`) aren't supported (see [Key codes and combinations](./key-codes))
6. **The action was entered in the wrong field or with the wrong code.** The action picker saves the **Action** field, not the search box below it. When typing codes manually, write `KeyA` and `Digit1` (not `A` and `1`), and specify the modifier side in actions (`ControlLeft`, not `Ctrl`)
7. **The keymap file was changed outside Tecloid.** After updating a file via a file manager or sync tool (such as Syncthing), click [Refresh] on the **Keymaps** page — see [External changes to keymap files](./keymaps#external-keymap-changes)

### `F-keys` or `Edit+D` doesn't work in Left Hand Control {#lhc-issues}

- **The bottom-row layer (`F-keys`) doesn't activate.** Many laptops and compact keyboards have `Ctrl` or `Fn` instead of `ContextMenu` to the right of the spacebar — update that rule's trigger to match your keyboard
- **Line deletion (`Edit+D`) doesn't work.** Make sure `Ctrl+Shift+K` is bound to delete line in your code editor

See [LHC recommendations](./lhc-recommendations#getting-started) for details.

### Reordering keymaps or menu pages opens the wrong item {#reordered-slots}

The actions **Activate keymap N**, **Show Emoji & Symbols menu page N**, and **Show Quick Action Menu page N** reference the item's **position** in the list, not its name:

- after reordering or deleting cards on the **Keymaps** page (or page tabs in **Emoji** and **Quick actions**), update the `N` numbers in those switching actions
- if there is no item at position `N`, Tecloid shows a notification and doesn't switch

### A popup menu opens, but actions or insertions from it don't run {#quick-menu-stopped}

You can open the quick actions popup from the tray menu (and either popup from the command line) even while the mapper is stopped. However, running the chosen action or inserting a character goes through the mapper — click [Start] in Tecloid's top bar.

### A binding works in one window, but not in another {#per-window}

- **Layout condition on the rule.** If different windows use different keyboard layouts, a rule with a layout condition only fires where the matching layout is active
- **Administrator apps on Windows.** When the active window is running as administrator (or a UAC prompt / lock screen is open) while Tecloid runs with normal privileges, Windows blocks remapped keys and text from reaching it (UIPI protection — see [Windows limitations](./os-support#windows-limitations))
- **Tecloid extension not enabled on GNOME.** Without the `tecloid@bozonx.dev` extension, GNOME doesn't report the active window or layout and some system actions are unavailable. After installation, log out and back in and enable the extension — see [Extra step for GNOME](./installation#gnome)
- **`sys:copy` in Linux terminals and desktop-level shortcuts:**
  - the **Copy** action (`sys:copy`, including a single press of `Desktop` in LHC) sends the copy shortcut (`Ctrl+Shift+C`) in Linux terminals, so it **does not interrupt** a running terminal command (`SIGINT`). To interrupt a command, send an explicit `Ctrl+C` (in LHC, press `App+C` — see [LHC recommendations](./lhc-recommendations#unused-ctrl-keys))
  - window-tiling and clipboard-history actions (`sys:showClipboardHistory`) on GNOME and Cinnamon send the desktop's standard shortcuts and depend on its keybindings — see [Known limitations](./os-support#known-limitations)

---

## Layers, timing, and macros

### A layer doesn't activate at all {#layer-not-activating}

A layer on the **Layers** tab does nothing on its own until at least one rule activates it. On the **Rules** tab, create an enabled rule with your trigger key and choose the layer under **When held** ([details](./layers#how-to-activate-a-layer)). If you deleted and recreated the layer, select it in the rule again.

### A layer activates instead of typing a letter during fast typing {#accidental-layer}

Tap and release the trigger key on its own:

- If the layer activates even on a standalone tap, raise the **Hold threshold** (in **Settings → Timing** or in that rule's advanced options). If you only occasionally overhold the trigger without pressing other keys, enable **Late tap** in the rule's advanced options
- If the layer only activates when two keys overlap during fast typing (the next key is pressed before the trigger is released), switch **Hold detection** from **Immediately on press** to **After release**. See [Hold threshold and detection modes](./advanced#hold-threshold) for a full breakdown

### A layer doesn't activate right after typing letters {#typing-streak}

When a typing key (such as `Space`) triggers a layer in **After release** mode, pressing it within 135 ms of a letter `A–Z` is treated as continued typing and fires the short press immediately. Pause briefly after the last letter before holding the trigger — see [Layer trigger right after typing letters](./advanced#layer-trigger-after-typing).

### A key on a layer does something unexpected {#unexpected-layer-key}

Check the key on the **Layers** tab (and under **Extra keys** below the visual keyboard):

- **Set to “Not set” instead of “Swallow”.** A transparent key (**Not set**) falls through to the base layer (its rule or physical key). To make a key do nothing on a layer, select **Swallow** ([details](./layers#assigning-actions-and-managing-layer-keys))
- **The “QWERTY / Tecloid codes” toggle** only changes on-screen labels: layer keys always match physical key positions, regardless of the active keyboard layout
- **Modifiers are combining.** Any physically held modifier, the rule's [Also hold key with layer](./rules#hold-key-on-layer) option, and a previously pressed key on the same layer with [Hold modifiers](./layers#hold-modifiers) enabled all combine with the key's action
- **Two layer triggers are held at once.** Layers don't merge: only the most recently activated layer is active, and its **Not set** keys fall back to the base layer rather than the earlier held layer — see [How layers work](./advanced#how-layers-work)

### A single press fires with a noticeable delay {#tap-delay}

Two rule options can delay a short press:

1. **A “Double-tap action” is set.** A single press waits for the **Double-tap window** (200 ms by default) unless another key is pressed first. Set it to **Not set** if you don't need a double tap, or shorten the interval in the rule's advanced options ([details](./advanced#double-tap))
2. **Tap and hold share the same key.** When a key has both a short press and a hold action or layer, the mapper cannot tell at key-down whether you will release it right away or keep holding it. The short press therefore fires **when you release the key** rather than on key-down — the delay is only how long you physically hold the key, not the hold threshold (this applies in every hold-recognition mode; [details](./advanced#hold-threshold))

### A built-in macro skips steps or fires without its modifier {#macro-timing}

Some applications can't keep up with a rapid burst of keystrokes. In **Settings → Timing**, slightly increase **Pause between steps** (if individual steps are dropped) or **Modifier delay** (if a combo like `Shift+Home` arrives without its modifier).

---

## Text input and emoji

### Text or emoji don't get typed at all {#text-and-emoji-input}

For how each text delivery mechanism works, see [Text input](./advanced#text-input). If a `text:` action or an emoji menu cell doesn't insert characters, check the most common causes:

- **Desktop portal permission denied (Linux, Wayland).** On first use of portal-based methods, your desktop prompts for keyboard and/or clipboard access (`xdg-desktop-portal` and your desktop's portal backend must be installed — see [Installing on Linux](./installation#install-from-archive)). If you closed or denied the dialog, open **Settings → Mapper → Text input**, click [Reset saved permissions], trigger text input again, and approve the prompt
- **Limitation of the selected Linux input method** (**Settings → Mapper → Text input**):
  - **EIS (ei_text.utf8)** (KDE Wayland) and **GNOME CommitText** (GNOME Wayland with the Tecloid extension enabled) don't work in windows without a standard Wayland text-input context (including XWayland apps on GNOME) — switch to **libei + clipboard** or **Paste from clipboard**
  - **XTest (xdotool)** (X11 sessions such as Cinnamon) requires `xdotool` to be installed (see [Extra step for X11](./installation#x11)). For strings with non-ASCII characters, `xdotool` pauses 100 ms between characters, so long text types slowly; keys pressed on the keyboard during a slow insertion are discarded with a notification
- **The active window changed when picking from a popup.** A popup records the window focused before it opened and waits for focus to return there (up to 0.5 s on Linux). Place the text cursor in the target field beforehand and don't click into another window
- **Clipboard holds a password or oversized data (for clipboard paste on Linux and Windows).** To protect your clipboard, Tecloid snapshots and restores its previous contents. If it holds a password-manager secret (marked sensitive), oversized data (such as a large image), or the source app doesn't respond in time, Tecloid cancels the paste with a notification — copy some short plain text and try again
- **Window running as administrator (Windows).** A non-elevated Tecloid process cannot send text to elevated programs

### Paste works in my editor, but not in my terminal {#terminal-paste}

This applies to the **Paste** action (`sys:paste`) and whenever text is pasted via the clipboard (**libei + clipboard** and **Paste from clipboard** on Linux, as well as popups, multiline text, and `text:` strings of 32+ characters on Windows — see [Text input](./advanced#text-input)). Direct methods (**EIS**, **GNOME CommitText**, **XTest (xdotool)**, and short single-line `text:` on Windows) don't use the paste shortcut.

In **Paste shortcut → Automatic** mode (**Settings → Mapper → Text input**), Tecloid detects terminals (Konsole, GNOME Terminal, kitty, Alacritty, etc.) by window class and sends `Ctrl+Shift+V` to them and `Ctrl+V` elsewhere (if the target app doesn't read the clipboard, a notification reports that no clipboard transfer was observed):

1. **An embedded terminal in an IDE or editor** (VS Code, JetBrains IDEs, etc.) belongs to the editor's window, so it receives `Ctrl+V`. Configure `Ctrl+V` / `Ctrl+Shift+V` paste in the editor itself or pick a suitable paste shortcut
2. **A non-standard shortcut in your terminal.** Enable **Use a separate paste shortcut in terminals** in **Settings → Mapper → Text input** and choose the needed combo under **Terminal paste shortcut** (`Ctrl+Shift+V`, `Shift+Insert`, etc.)

---

## Viewing error details (logs) {#logs}

If a notification or status card says *“See the application log”* / *“Details are in the application log”*, run Tecloid from a terminal:

1. Quit the running Tecloid instance completely via **Quit** in the tray icon menu
2. Start Tecloid from a terminal with debug logging enabled and reproduce the issue:
   - **Linux:**
     ```sh
     RUST_LOG=debug tecloid
     ```
   - **Windows (PowerShell, from the folder containing `tecloid.exe`):**
     ```powershell
     $env:RUST_LOG = "debug"; .\tecloid.exe
     ```
3. If you can't resolve the issue, attach the terminal output along with your OS version and desktop environment to a [GitHub issue](https://github.com/bozonx/tecloid/issues)
