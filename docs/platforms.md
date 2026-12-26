# Platforms

**Supported Linux environments: KDE Plasma 6 on Wayland (primary), GNOME on
Wayland, and Cinnamon on X11 (Linux Mint).** X11 is a supported display server:
Cinnamon is its acceptance target; other X11 desktops (Xfce, MATE, …) use the
same generic X11 backends and are best effort without a VM stand. Other
environments compile and partly work; implemented code is not acceptance.

| Concern | KDE | GNOME | Cinnamon (X11, Linux Mint) | Other X11 (Xfce, MATE, …) | Sway / Hyprland | Windows |
| --- | --- | --- | --- | --- | --- | --- |
| Key interception | ✅ evdev + uinput | ✅ | ✅ | ✅ | ✅ | ✅ session-wide `WH_KEYBOARD_LL` + `SendInput` |
| Literal text (`text:`) | ✅ Direct EIS text on compatible KWin, portal libei, data-control clipboard | ⚠ GNOME CommitText, portal keyboard and Clipboard portal | ✅ `xdotool` (XTEST) or `ydotool`, without portal consent | ⚠ same as Cinnamon | ⚠ backend dependent | ✅ Unicode `SendInput` |
| Keyboard layout | ✅ D-Bus `org.kde.keyboard` | ⚠ extension | ✅ XKB group + `_XKB_RULES_NAMES` (≤ 4 layouts) | ✅ same | 🚧 | ✅ foreground window input language |
| Standard shortcuts (`sys:copy`, `sys:undo`, `sys:moveWordLeft`, …) | ✅ layout via XKB, terminals by window class | ✅ | ✅ | ✅ | ✅ | ✅ layout via `VkKeyScanEx` |
| System actions (`sys:`) | ✅ kglobalaccel, `org.kde.keyboard` (layouts 1–4, desktops 1–20), ScreenSaver | ⚠ extension; Super+Arrow / Super+N for side tiling and task entries 1–9; Meta+V for clipboard history; no `showDesktop`, top/bottom tiling | ✅ EWMH (desktops, window state, show desktop), XKB layouts, DPMS screen-off, Muffin keys for tiling, Expo over `org.Cinnamon`, menu via Super, Meta+V for clipboard history, `cinnamon-screensaver-command`; no next/previous screen, task entries | ⚠ EWMH, XKB, DPMS screen-off, Meta+V for clipboard history, `loginctl lock-session`; no tiling, overview, launcher | 🚧 | ⚠ no desktop switching by number, moving windows between desktops, or top/bottom tiling; taskbar entries 1–10 |
| `kde:` shortcuts | ✅ | — | — | — | — | — |
| `xdg:` app actions | ✅ | ✅ | ✅ | ✅ | ✅ | — |
| Held-layer hint and keymap/copy OSD | ✅ | ⚠ extension | ✅ | ⚠ same as Cinnamon | ⚠ backend dependent | ✅ Slint overlays without focus |
| Layer-shell popups (Spell) | ✅ | ❌ winit | ❌ winit | ❌ winit | ✅ not accepted | — |
| Active window / fullscreen | ✅ KWin script → D-Bus | ⚠ extension | ✅ EWMH + RandR (`x11rb`) | ✅ same | ✅ IPC; other wlroots via `wlr-foreign-toplevel` | ✅ Win32, `SetWinEventHook` |
| Game mode: GameMode daemon | ✅ D-Bus | ✅ | ✅ | ✅ | ✅ | — |
| Game mode: known games | ✅ Steam, Lutris, Heroic, umu, gamescope, `.desktop` `Game` | ✅ | ✅ | ✅ | ✅ | ✅ Steam `RunningAppID`, Game Bar list |

🚧 = skeleton returning `Ok(None)`/`None`; ❌ = explicit "not implemented"
error. Both compile and are safe to ship.

Dispatch on `platform::linux::detect()`, never on raw `XDG_CURRENT_DESKTOP`.
Platform code stays behind `#[cfg]` and target-specific dependencies.

## Linux

Runtime requirements: keyboard/mouse/touchpad event-node read and `/dev/uinput` write (tag
`uaccess` in an active local session; `input` is a fallback, see [development.md](development.md#device-access-linux));
`xdg-desktop-portal` with the DE backend for `text:` on Wayland; `hyprctl` /
`swaymsg` on Hyprland / Sway; on X11 `xdotool` (for `text:` input only, which
the deb/rpm recommend). Window conditions, titles, fullscreen detection and
`sys:turnOffScreen` use X11 directly (`x11rb`: EWMH, RandR, DPMS). KDE Wayland
needs nothing extra (a persistent KWin script reports focus over D-Bus; calls not
from KWin are ignored).

Separate HID key interfaces such as macro pads, keypads and media controls use
the same session permissions when udev marks them as key devices. Tecloid maps
events exported through evdev. Controls exposed exclusively through hidraw,
including vendor-specific macro keys, are outside this backend's scope.

Select a mouse or touchpad to remap its buttons or to let its clicks and wheel
steps activate a pending hold for a dual-role or layer key. For example, a wheel
step can activate Ctrl on a tap/hold key before the scroll reaches the app.
Once Ctrl, Shift or Alt is active, it also works with an unselected pointer.

The selected mouse or touchpad is grabbed and replayed through a virtual
pointer with the physical name and bus/vendor/product id (udev hwdb, libinput
quirks and per-device desktop settings still match); discovery skips it by the
sysfs device the mapper registered when creating it (evdev 0.13 cannot set a
`phys` marker: its `UI_SET_PHYS` ioctl has the wrong size and fails with EINVAL).
Mouse shortcuts and held mouse assignments use the separate "Tecloid Pointer",
which works with or without a selected mouse. The virtual keyboard reports the PS/2 bus
when the grabbed keyboard is PS/2, so libinput still pairs it with the
touchpad for disable-while-typing. Its buttons go through the engine; axes, touch and
tool codes (`BTN_TOUCH`, `BTN_TOOL_*`) and misc data stay in their `SYN_REPORT`
frame. Touchscreens, pen tablets and game controllers are rejected as mice.
Clicks are never held behind macros, text or popups, since pointer motion is not.

Devices: the Linux device dialog selects multiple input nodes. It labels and
filters them using capability bitmaps. A keyboard node has keys, and an
auxiliary node can also expose wheel or volume axes. A pointer node has
`REL_X` and `REL_Y` or touchpad axes. On a combined keyboard and touchpad
node, keys go to the engine and touch frames go to the virtual clone.

Discovery groups USB nodes using their nearest USB device ancestor and any
HID identity (`uniq`). A shared nonempty identity allows a group to be
selected together. A receiver without distinct identities has expandable
rows for individual nodes. USB ports help form the display groups. Saving
keeps the selected nodes, using stable by-id or by-path links when available.
A new node in the same group requires an explicit selection. The manual path
option accepts a connected Linux input node and checks the same capabilities.

Discovery reads sysfs and checks access with `faccessat`. Consumer Control
nodes with wheel or volume axes can be selected when the session can read
them. The dialog marks denied and disconnected nodes and keeps saved entries
visible. Unsupported pointer devices such as touchscreens, tablets and game
controllers remain available to the desktop.

Each selected node is grabbed once and retried independently. A removed
keyboard releases its own keys while other selected inputs keep working.
Linux can also start with a mouse or touchpad alone. If every selected node
is absent, the mapper reports that it is waiting for input. Once a node has
connected, replacement at the same path requires the same device identity.
Ids from another platform are retained in the config and ignored on Linux.

Distribution: tar.gz into `~/.local`, deb and rpm (nfpm), built on Ubuntu 22.04
(glibc 2.35). Flathub/Snap are not possible: a sandbox cannot install the udev
rule or open `/dev/uinput`.

### X11 and Cinnamon

**Supported**, with Cinnamon on Linux Mint as the acceptance target (VM stand
`run-cinnamon.py`, see [testing.md](testing.md#cinnamon-x11)). Dispatch is by
`SessionType::X11` from `platform::linux::detect()`; under Wayland `DISPLAY` is
XWayland and the X11 backends stay off. KDE on X11 keeps its KDE backends;
GNOME no longer ships an X11 session.

- **Interception** is evdev/uinput as everywhere on Linux.
- **Keyboard layout** (`keyboard_layout/linux_x11.rs`): the effective XKB group
  of the core keyboard, layout codes and variants from the `_XKB_RULES_NAMES`
  root property, long names from `evdev.lst`. A watcher polls one X connection
  every 150 ms. `switchToKeyboardLayoutN` locks the XKB group (on Cinnamon 6.6+,
  via `org.Cinnamon.ActivateInputSourceIndex` with XKB fallback); desktop
  indicators follow. XKB has at most four groups, so N ≤ 4. GNOME on X11 /
  GNOME Flashback uses the same X11/EWMH/XKB backends instead of the
  Wayland-only GNOME Shell extension.
- **System actions** (`platform/x11.rs`, `SystemAction::X11`): EWMH client
  messages to the root window on a `tecloid-x11` worker with one connection —
  `_NET_CURRENT_DESKTOP` (numbered, next/previous, clamped), `_NET_WM_DESKTOP`,
  `_NET_CLOSE_WINDOW`, `WM_CHANGE_STATE` (minimize), `_NET_WM_STATE` toggles
  (maximize, vertical/horizontal, keep above), `_NET_SHOWING_DESKTOP`. Cinnamon
  adds Muffin's default Super+Arrow tiling, Super for the menu, `ShowExpo` on
  `org.Cinnamon` for `showOverview` and `cinnamon-screensaver-command --lock`.
  Other X11 desktops lock through `loginctl lock-session`. `turnOffScreen` uses
  X11 DPMS directly (`dpms::force_level`). Tiling and the application menu depend on the default
  Cinnamon bindings. Moving windows between monitors and activating numbered
  task-manager entries are unavailable. Clipboard history sends Super+V and
  requires a clipboard manager bound to it.
- **Text**: New X11 configurations prefer `xdotool` when XTEST is available
  and the executable is found. Missing layout characters use a temporary
  keycode. For text containing any non-ASCII character, Tecloid passes a
  100 ms interval between characters to xdotool. Other available methods can
  be selected in Settings.
- **Popups** are winit windows; Muffin may refuse focus stealing, the popup
  model then behaves as on GNOME. Focus return relies on the window manager.
  Popup text checks the original window against the current EWMH window ID.
- **Tray**: Cinnamon's `xapp-sn-watcher` provides `org.kde.StatusNotifierWatcher`.
- **Active window / fullscreen**: EWMH properties and `PropertyNotify` on the
  root window via `x11rb`, titles from `_NET_WM_NAME`/`WM_NAME`, fullscreen by
  `_NET_WM_STATE_FULLSCREEN`, `_NET_WM_BYPASS_COMPOSITOR`, or RandR monitor geometry.

### GNOME

Requires the bundled Shell extension `tecloid@bozonx.dev`
(`crates/tecloid-core/assets/gnome-extension/`, targets GNOME Shell 46–51),
installed system-wide to `/usr/share/gnome-shell/extensions/tecloid@bozonx.dev/`
by `.deb`/`.rpm`/`.pkg.tar.zst` packages or with `install-gnome-extension.sh`
(bundle, `~/.local/lib/dev.bozonx.tecloid/`), enabled after a new login. The tray needs an
AppIndicator host; the app keeps its tray service alive across host restarts and
opens settings while no host exists. Popups use winit. Extension version 3
renders the held-layer grid in GNOME Shell and uses the native OSD for keymap
changes and copy commands. Version 4 uses the app’s resolved theme for the grid.
Version 5 centers Emoji and Quick actions popups on the active monitor when
activating them. Version 6 emits a `ClipboardChanged` signal (via
`Meta.Selection::owner-changed`, without reading clipboard contents) so Tecloid
releases focus-switching and paste actions held behind Copy/Cut as soon as the
focused app updates the clipboard. Update the extension and log in again to
enable these features.

Bridge: object `/dev/bozonx/Tecloid/Gnome`, interface `dev.bozonx.Tecloid.Gnome`
on the `org.gnome.Shell` bus name. Every method verifies the caller's uid; no
eval, shell commands or arbitrary dispatch.

- `Snapshot(b titles) -> s` (JSON v1: focused and previous window, workspace,
  input sources), `Windows() -> s`, `Activate(s)` (only windows of the caller
  PID), `Action(s)` (fixed allowlist), signals `Changed` and `ClipboardChanged`.
- Window ids combine a random extension-instance UUID and Mutter's window
  sequence; text delivery rechecks the live identity.
- Actions: `switchToDesktop1..20`, `moveWindowToDesktop1..20`,
  `switchToKeyboardLayout1..10`, window and shell actions, `lockSession`,
  `turnOffScreen`. Show desktop, top/bottom tiling and task entry 10 are
  unavailable. Left/right tiling and task entries 1–9 send Super+Left/Right
  and Super+1–9, so they depend on the desktop bindings. Clipboard history
  sends Super+V, which opens the notification list with the default GNOME
  bindings. A clipboard manager needs that binding to open its history.
  [GNOME keyboard shortcuts](https://help.gnome.org/gnome-help/shell-keyboard-shortcuts.html)

The extension exposes `CommitText(s text, s windowId)`. It checks the caller,
session state, Wayland window identity and input method focus before committing
the complete string. XWayland windows cannot use this method.

Clipboard: the extension does not own the clipboard (GJS cannot implement a
multi-MIME selection source, and binary shims are disallowed by extension review
rules). Text uses RemoteDesktop/libei plus the Clipboard portal requested before
`Start`. Keyboard-only and clipboard sessions keep separate restore tokens; a
denied clipboard grant is respected and libei typing stays available. Restored
clipboard data keeps the RemoteDesktop session (and GNOME's indicator) alive
until another owner replaces it.

## Text input

On Linux, popup text captures the focused window when the popup opens and
allows up to 500 ms from the choice for focus to return. KDE Wayland checks
KWin window IDs, GNOME Wayland uses IDs from the Shell extension, and X11
checks the active EWMH window ID when it can open the X11 display. The fallback
compares app and process. With a supported detector but no target, input is
rejected.

`linux.textMode`: `libeiWithClipboardFallback` types via libei and pastes the
whole text through the clipboard if the layout lacks a character, the text has
32 or more characters, or it spans multiple lines; `libeiOnly`
rejects text with characters outside the layout; `portalKeycode`, `clipboardPaste`, `ydotool`, `xdotool` and
`gnomeCommitText` each use their named mechanism. Failures are reported without
trying another method. This applies to single-character actions too.

`libeiText` sends direct UTF-8 text on KDE Plasma Wayland with EIS text support
(KWin 6.8 or later built with libeis 1.6 support). It sends up to 254 UTF-8
bytes per action directly through the RemoteDesktop portal. The portal must
grant keyboard access and advertise an EIS text device. Applications without
an active Wayland text-input context may fail to receive Unicode text.
Select a clipboard mode for those applications.

New configurations on KDE Wayland prefer direct EIS text if the keyboard
portal supports EIS and the running KWin is at least 6.8 with its EIS plugin
loaded. Otherwise they prefer libei with clipboard fallback when available.
New GNOME Wayland configurations prefer CommitText when the extension exposes
it. If no ready method is found, discovery recommends xdotool on X11 with
XTEST and libei with clipboard fallback elsewhere.
Discovery does not request consent. The EIS text device itself, permission
and target-field support are checked when typing. Saved choices are used verbatim.

The settings list is filtered by the running session and its capabilities.
Plain libei, NotifyKeyboardKeycode and ydotool require In development to appear
as alternatives. A supported method that is already selected remains visible.

| Method | Shown when |
| --- | --- |
| Direct UTF-8 text (EIS) | KDE Wayland, KWin 6.8 or newer with EIS loaded, and a keyboard portal with EIS |
| GNOME CommitText | GNOME Wayland with a Shell extension that exposes CommitText |
| libei + clipboard | A keyboard portal with EIS and a Wayland clipboard transport |
| libei | A keyboard portal with EIS |
| NotifyKeyboardKeycode | A keyboard portal |
| Paste from clipboard | A keyboard portal and a Wayland clipboard transport |
| XTest (xdotool) | An X11 session with XTEST |
| ydotool | An X11 or Wayland session |

The list can offer xdotool and ydotool before they are installed. Selecting
one shows its requirements and executable path. The permissions reset appears
with portal methods. Paste shortcut controls accompany the clipboard methods,
and the shortcuts also apply to the Paste action.

Clipboard paste uses Wayland data-control (`ext_data_control_manager_v1` or
`zwlr_data_control_manager_v1`) or, on GNOME, the Clipboard portal:

- the previous selection is snapshotted (all MIME formats, ≤ 64 MiB, ≤ 128
  formats, 2 s) or the paste is refused; selections marked
  `x-kde-passwordManagerHint` are left alone;
- temporary text is marked sensitive and restored ≥ 200 ms after the shortcut;
  a newer copy wins; Tecloid then owns the restored data;
- the paste shortcut must match the destination (`pasteShortcut`,
  `terminalPasteShortcut` by window class; embedded terminals cannot be
  detected). `auto` sends Ctrl+V, and Ctrl+Shift+V to terminals.

Editing `sys:` shortcuts (`copy`, `paste`, `undo`, `find`, …) pick their keys
when they run: the letter from the active XKB layout (the layout must be
known, which KDE reports; otherwise the QWERTY key), the terminal variant by
window class, and for paste the paste settings (copy and cut do not depend
on them). The Paste key
(`pasteShortcut: Paste`) is not handled by every application. On Windows the
letter comes from the foreground window's layout (resolving UWP
`ApplicationFrameHost.exe` child windows) and the shortcuts are the
Windows ones (redo `Ctrl+Y`). User `Ctrl+KeyC` chords stay physical. Settings
→ reset text input permissions clears portal tokens.

## Windows

- `mapper::windows` installs `WH_KEYBOARD_LL` (and `WH_MOUSE_LL` when a mouse is
  selected) on its own message-loop thread; the callback only translates and
  queues. Output is `SendInput` with scan codes, so the target's layout applies.
  Injected input is never processed (own output and other tools). Windows does
  not auto-repeat injected keys, so the engine re-presses held keys on repeats.
- When the mouse is selected, its three primary buttons and two X buttons
  go through the mapper, and horizontal and vertical wheel steps are replayed
  after pending modifiers. Pointer movement stays native. Windows exposes
  additional physical buttons only if their driver maps them to supported inputs.
- Device selection applies to all keyboards or all mice in the current
  session. On Windows, select the devices again after importing a Linux
  configuration: Linux device paths do not identify a Windows device. An
  unknown mouse id never stops keyboard mapping.
- Remapping is unavailable on the sign-in and lock screens, the Ctrl+Alt+Del
  screen, and UAC prompts shown on the secure desktop. On return, the mapper
  clears held keys whose releases it may have missed. When Tecloid runs
  without elevation, Windows blocks synthetic input to elevated apps via
  UIPI. Tecloid reports failed injection as an action failure. A named mutex
  keeps one mapper per session.
- An input guard process (same binary, private role started before config/UI)
  releases journaled keys if the owner is killed.
- Text actions in Tecloid settings commit Unicode directly to the focused
  field. Mapped text actions in external apps use paced Unicode `SendInput` for
  short single-line text, and paste plain Unicode text through the clipboard
  (restoring the previous clipboard contents if the temporary offer still owns
  it) for texts of 32 or more characters or multi-line text.
  Emoji and Quick actions paste plain Unicode text in one operation and
  restore the previous clipboard contents if their temporary offer still owns
  the clipboard.
- Switching to the next or previous virtual desktop is supported. Switching
  by number, moving windows between desktops, and top/bottom half tiling
  (`tileWindowTop` / `tileWindowBottom`) are unavailable and skipped with a
  notice. Activating a taskbar entry supports positions 1–10.
- KDE shortcuts (`kde:`) and actions based on Linux desktop entries (`xdg:`)
  are unavailable. User commands need a Windows script, run in PowerShell
  (`-NoProfile -NonInteractive -ExecutionPolicy Bypass`, no console).
  Layout conditions use language codes such as `en` and cannot distinguish
  layouts with the same language code. File dialogs use the common item dialog.
- IPC: per-user named pipe with a user-only DACL ([architecture.md](architecture.md#ipc)).
- Distribution: portable ZIP, not Authenticode-signed; needs the MSVC v14
  redistributable.

See [Windows testing](testing.md#windows) for automated coverage and the
[manual acceptance procedure](testing.md#manual-windows-acceptance).
Check the CI job and VM report for the candidate build. Physical hardware,
multiple keyboards, real sleep/wake and multi-monitor DPI need operator results.

## macOS

macOS is outside the supported platforms for this release. The repository
contains an experimental shell and popup insertion implementation for future work.

## Adding a backend

- **Linux desktop:** add a variant to `platform::linux::Desktop` and
  `classify_desktop()`; create `keyboard_layout/linux_<de>.rs` with `current()`
  and `start_watcher()` reporting through `super::publish(&info)`; wire it in
  `keyboard_layout/mod.rs`; add `mod <de>` with
  `resolve(name) -> Option<SystemAction>` in `mapper/system.rs`.
- **System action:** a `sys:` id needs a documented API (or fixed system
  shortcut) on at least two platforms. Add it to `PLAIN_SYSTEM_ACTIONS` (or
  `SHORTCUT_SYSTEM_ACTIONS` with `mapper/shortcuts.rs` for an application
  shortcut) in
  `config/actions.rs`, to `MACOS_UNSUPPORTED_SYSTEM_ACTIONS` if macOS lacks it,
  implement it in every capable backend of `mapper/system.rs`, add its picker
  label to `ui/i18n.slint` and every PO catalog. Desktop-specific actions belong
  in `kde:` and similar categories. Never remove or rename an existing id.
- **macOS interception:** replace the stub in `mapper/runtime.rs` with
  `mapper/macos.rs` mirroring `mapper::windows` (`list_keyboards()`, `spawn()`,
  `Handle`, an `EventSink` and a `LoopDriver` for `mapper::output`) using
  `CGEventTapCreate` + `CGEventPost`.

### Extra keyboard and mouse buttons

On Linux, select the device in the mapper and start it before capturing an
unusual button. If `evtest` reports a `KEY_*` code in `1..=248` or
`0x160..=0x2bf`, or a mouse button in the `BTN_LEFT`–`0x11f` range, Tecloid
can handle it. The three primary mouse buttons remain available for operating
the editor. `KEY_UNKNOWN` needs a system key assignment through `udev hwdb`.
Uncatalogued keyboard codes are stored as `Evdev0xNNN` with three lowercase
hex digits and shown with their kernel names when available.

Vendor-specific HID reports exposed only through `hidraw` require a tool such
as Solaar, OpenRazer or libratbag, or an onboard profile that emits standard
events. DPI and profile buttons handled entirely by the device, joystick and
gamepad buttons (including `BTN_0` and `BTN_TRIGGER_HAPPY*` on pedals and
remotes), and Bluetooth headset call controls (HFP) are outside this support.
Windows exposes mouse buttons through XBUTTON1 and XBUTTON2.
