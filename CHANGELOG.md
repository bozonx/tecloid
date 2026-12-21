# Changelog

All notable changes to tecloid are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
New entries go under `[Unreleased]`; `cargo release` turns it into a dated version section.

## [Unreleased]
- Added a native Arch Linux `.pkg.tar.zst` release package (`sudo pacman -U ./tecloid-*.pkg.tar.zst`) with automatic udev and `uinput` setup alongside `.deb`, `.rpm`, and `.tar.gz`.
- Added an **About** tab in Settings showing the Tecloid version (with a copy button), license, localized documentation links, an `F1` help hint, and GitHub project links.
- Added a short description and documentation link to the bundled Left Hand Control (`lhc1`) keymap metadata, and updated `F1` in the settings window to open the matching documentation page in the browser in the active UI language.
- GNOME Shell extension (`tecloid@bozonx.dev`, version 5) now centers Emoji and Quick actions popups on the active monitor when activating them.
- Renamed the system tray menu entry from “Settings” to “Open Tecloid” to better reflect that it opens the main application window.
- Updated the Text action tooltip in the action picker to reflect configurable Linux text input methods and the 64 KiB UTF-8 limit, localized the keymap OSD label across all 20 UI languages, and aligned keyboard press/tap and swallow terminology across translations.
- Chord rules combining a modifier, a held layer trigger, and a key (such as `Shift+Tab+Q` for `sys:redo`) now keep the layer held across repeated presses and no longer expire after the simultaneous-press window, fixing `Shift+Tab+Q` triggering Undo instead of Redo on Windows.
- Removed extra variation selectors from the `❓` emoji cell in the bundled Left Hand Control keymap so it inserts without a trailing blank space on Windows.
- On Windows, passive OSD and layer-hint overlays now use `WS_EX_NOACTIVATE` so they do not steal foreground focus from the target window, and popup text return tolerates a transient null foreground window while closing and also inserts into Tecloid's own settings fields.
- On Windows, single-instance IPC now uses a per-user Named Pipe (`\\.\pipe\tecloid-slint-shell-<sid>`, overridable via `TECLOID_PIPE`) with a user-only DACL and `PIPE_REJECT_REMOTE_CLIENTS` instead of a loopback TCP port and token file.
- `libeiWithClipboardFallback` (Linux Wayland) and Windows mapped `text:` actions now paste via the clipboard (preserving the previous clipboard contents) for texts of 32 or more characters or multi-line text. Emoji/snippet menu cells and the text input pipeline now share the 64 KiB UTF-8 text limit (`MAX_TEXT_BYTES`).
- On X11, active-window detection (including window titles and fullscreen checks) and `sys:turnOffScreen` now talk to X11 directly (`x11rb` EWMH, RandR, and DPMS) without requiring `xprop`, `xrandr`, `xset`, or `xdotool` for window queries. Linux `.deb` and `.rpm` packages no longer recommend `wl-clipboard`, `x11-utils`/`xprop`, or `x11-xserver-utils`/`xset` (only `xdg-desktop-portal` and `xdotool` for X11 `text:` input remain).
- Dispatch keyboard layout switches before evaluating subsequent keys in the same input batch. In permissive mode, Ctrl+Left/Right word jumps now need only 25 ms of overlap when the layer trigger is released first.
- Backspace re-presses within 50 ms of release now settle for 20 ms if a modifier was pressed in between. This filters accidental shortcuts but can suppress very short intentional repeats.
- The keymap library now hides automatic switching controls immediately when In development is turned off.
- Fixed a debounce boundary where another key in the same input frame could split a Caps Lock hold, repeat a paste or trigger Desktop+Backspace after Backspace was released.
- In permissive hold mode, releasing a non-typing layer trigger first now keeps the mapped key in its layer after 40 ms of overlap (previously 50 ms). The shorter threshold for near-simultaneous presses is unchanged.
- Caps Lock now bridges contact gaps up to 25 ms. Caps Lock and Backspace re-presses starting within 50 ms of release now get a full 12 ms to settle, reducing duplicate pastes and accidental layer actions. Very short intentional repeats in this window may be filtered. Buffered presses and releases keep their original order and stop hold timers from overtaking them.
- Custom simultaneous-press timing is available under In development. In standard mode, chord triggers use the default 50 ms window.
- Left Hand Control adds Redo on Select+Z and types a hyphen from Symbols+BracketLeft.
- The command line accepts `--minimized`, `--version` and `--help`. Autostart uses `--minimized` to launch in the tray. Open popups from the tray or keymap actions.
- Filtered mechanical switch chatter on grabbed keyboards (mid-hold micro-breaks and post-release bounce pulses), preventing spurious single, double, or triple tap actions on held or tapped layer keys such as Caps Lock.
- Improved layer and chord timing: cross-hand keys pressed slightly before releasing an already-used layer trigger land on the base layer instead of misfiring in the exiting layer; non-typing layer triggers (`Tab`, `ContextMenu`) are no longer forced to tap immediately after typing a letter; fast simultaneous two-hand layer chords released slightly out of order still execute the layer action; and rolling a layer tap key into a held modifier rule no longer misfires layer shortcuts or stale base chords.
- `sys:switchToKeyboardLayoutN` now updates the mapper's cached keyboard layout immediately on dispatch, so layout-conditioned rules match the very next key press without waiting for asynchronous desktop notifications.
- Linux text input: `libeiText` now splits strings longer than 254 UTF-8 bytes across multiple valid UTF-8 EIS text frames, `libei` keycode typing waits briefly for pending modifier releases to settle, and EIS text commits wait briefly after `/dev/uinput` key transitions so preceding keys such as `Space` and modifier releases stay in order.
- Text input failures now also appear as an on-screen message when the settings window is hidden, and Windows no longer shows the Copy on-screen message when `SendInput` is blocked by an elevated window.
- Clarified system action display names across all UI languages (including replacing “task manager” with “taskbar” for `sys:activateTaskManagerEntryN` and ensuring consistent verb phrasing) and updated the Russian action reference.
- Refined and logically grouped built-in macro display names across all UI languages and the Russian action reference.
- On Windows, clicking the tray icon brings Settings to the foreground, hides focused Settings, or reopens them from the tray.
- On Windows, repeating the Left Hand Control Emoji shortcut advances the page in the open popup.
- Left Hand Control recognizes Redo when Shift is already held before pressing Tab+Q.
- On Windows, Emoji and Quick actions open without activating the previous app's Alt menu and paste Unicode text in one operation while preserving the clipboard.
- Fixed missing Unicode symbols and kaomoji in the Emoji library on Windows by bundling glyphs for the built-in examples.
- The Windows manual acceptance launcher records build output as it arrives and proceeds when the guest reports that the portable ZIP is ready.
- Consolidated action selection and cross-platform keymap transfer guidance in the Russian documentation.
- Left Hand Control Desktop now minimizes on U, maximizes on I, opens clipboard history on B, and selects keyboard layouts 1–4 on V, C, X and Z. The System Actions picker and bundled keymap offer taskbar and keyboard layout positions 1–9. Existing assignments remain compatible.
- The rule context menu now offers only Enable/Disable and Delete. Advanced options remain available from the rule card button.
- The Action Picker requires full key codes and sided modifiers for key actions. Capture preserves which modifier key was pressed.
- Clicking the tray icon restores minimized settings and focuses background settings windows on Linux and Windows.

- Clarified the Russian label for the key held when a rule activates a layer.

- Clarified the Russian documentation for late taps, layer modifiers, popup commands and action timing, and consolidated Linux device selection guidance.

- On Windows 11 24H2 and later, launching Tecloid from Explorer opens settings without creating a console window. CLI commands still work in an existing terminal.

- The bundled Left Hand Control keymap sends `Ctrl+Shift+K` from `Edit+D` to invoke the editor's Delete Line command where that shortcut is configured.

- The bundled Left Hand Control keymap uses `Shift+Tab+Q` for the platform-specific Redo action, replacing `Tab+Z`.

- Windows: copy and keymap change notifications appear near the bottom center of the active monitor.

- Corrected the Russian word order in action labels and documentation for opening the Quick Action Menu.

- Windows: the experimental interface settings now offer the held-layer key grid and on-screen messages for keymap changes and copy commands sent by Tecloid.

- Rules editor: the “When held” menu consistently labels the option that sends no key events as “Swallow”.

- Replaced the per-rule "Late tap, ms" numeric field (`hold.retroTapMs`) with a simple "Late tap" checkbox (`hold.retroTap`, off by default; when enabled, allows a slow unused layer hold within twice the hold threshold to still run its tap). Late tap is now restricted consistently across UI, serialization, and the mapper to single-key layer rules without a held key or swallowed tap, is cleared when switching off layer hold, and is also cancelled by touchpad touches and overlapping mouse button presses on Linux.
- Rules editor: moved choosing a held key or combination, swallowing hold, or keeping the trigger itself directly into the "When held" dropdown (and displaying held keys or "Swallow" right in the rule card instead of leaving the field looking unassigned); narrowed the "Advanced rule options" held-key setting to layer rules ("Also hold key with layer"); and enabled the layer key "Hold modifiers" checkbox in the Action Picker only for shortcuts that actually have modifiers.
- In the bundled Left Hand Control keymap, Desktop + O/P zoom out/in using standard application shortcuts. Tapping Desktop + Caps Lock switches to the previous window on Linux and Windows while Desktop remains held. Desktop + Tab keeps the window switcher open while the layer is held.

- Emoji and Quick actions popups now match cell hotkeys strictly by physical left-hand key codes without falling back to typed letters, preventing right-hand keys in non-QWERTY layouts (such as Dvorak or Colemak) from triggering cells.
- Cut + Paste (`Ctrl+X` → `Ctrl+V` or context menu) in Layers, Emoji, and Quick actions now moves the assignment (clears the source and replaces the target), while drag-and-drop continues to swap. Added right-click context menus to Emoji and Quick actions cells (Copy, Cut, Paste, Clear) and to Rule cards (Disable/Enable, Advanced rule options, Delete rule).
- Launching Tecloid manually now opens the settings window, while system autostart (Linux and Windows) launches with `--background` so it starts hidden in the tray.
- Layers editor: added a right-click context menu on keyboard keys with Copy, Cut, Paste (including across layers), and Clear; added `Ctrl+C` and `Delete`/`Backspace` keyboard shortcuts on layer keys and updated the key tooltip to describe dragging and right-clicking.
- Settings sidebar: renamed the "Key behavior" tab to "Timing" (Russian: "Тайминги"), removed the extra gap before the vertical divider, widened the tab list slightly, and allowed tab labels to wrap onto two lines instead of eliding.
- Dropdown menus (`ComboBox`) can now expand wider than the closed selector to fit longer option labels without clipping; shortened hold-detection option labels in Settings and Rule advanced options and sized both selectors to a compact width instead of full width.
- Removed the built-in global popup hotkeys (`Ctrl+Alt+F11` and `Ctrl+Alt+F12`) along with `TECLOID_HOTKEYS` and `TECLOID_INPUT`; open Emoji and Quick actions popups via keymap `app:` actions, the tray menu, or `tecloid show emoji|quick`.
- Opening a non-existent numbered Emoji or Quick actions page (`app:showEmojiMenuN` / `app:showQuickMenuN` or `tecloid show emoji|quick N`) no longer falls back to the last page: nothing opens and a short notice is shown instead.
- Deleting a keymap now moves its file to the system trash when supported, falling back to permanent deletion where trash is unavailable (such as network drives), and reports the outcome in a toast notification.
- Action picker and rule/layer labels: unified "Inherit", "Do not process", and "Not set" into "Not set" across the Behavior selector, unassigned rule tap cells, and layer key descriptions.
- UI labels: shortened the keymap card button from "Edit keymap" to "Edit", and changed the empty page name placeholder in Emoji and Quick actions editors to "Untitled" (Russian: "Без названия").

- Keymaps: closing a keymap in the editor now clears its editing state so reopening it reads the latest file from disk; starting the mapper reloads an unmodified open active keymap from disk while keeping unsaved edits intact; added a Refresh list icon button to the Keymaps page toolbar.
- On Windows, enter mapped Unicode text in Tecloid's settings fields and ignore synthetic key presses when the Emoji and Quick actions popups gain focus.
- The manual Windows VM launcher can build the portable ZIP from the working tree with `--build` and ensures English and Russian keyboard layouts are available in the test profile.
- Settings: the separate Accessibility tab is gone. High contrast and Reduce animations moved next to Theme in a new Appearance group on the Main tab; they still follow the system by default.
- KDE global shortcuts (`kde:`) and application actions (`xdg:`) are available in the action picker and run without the in-development setting.
- The separate paste shortcut for terminals applies without the in-development setting, as the visible setting suggests.
- The Text action hint no longer claims that text input is unavailable on Windows.
- Layers no longer mix: when a second layer is held on top of another, only the last held layer applies, and keys it leaves unassigned work as on the base level (their rules or the plain key) instead of taking the lower layer's assignment.
- Layers in a keymap may share a name; only an empty name is refused.
- Deleting a layer clears the hold of the rules that activated it as if the hold were set to nothing: holding the trigger passes the key through again, and a held key such as Caps Lock as Ctrl keeps working.
- Report when a Windows popup cannot type into an application that runs with higher privileges.
- Keep the default keymap picker in automatic mode fully reachable at the minimum window size with enlarged text.
- UI polish and copy consistency: renamed "Launch on startup" to "Launch at login", unified Russian "Duplicate…" to "Дублировать…", always label the device picker button "Select devices…", removed the duplicate Start/Stop button from the Mapper settings status card (now showing uptime on the right when running, startup blockers or readiness when stopped), removed redundant popup header titles in Emoji and Quick actions popups, replaced the Keymaps top-bar icon with a map icon, and matched the Settings hold-detection selector and label with the Rule advanced settings without the "(better for typing)" suffix.
- The keymaps folder path can now be changed in Settings (`settings.keymaps.folder` in `config.json`) via the folder picker. Russian translations now use "папка" instead of "каталог".
- The keymaps folder opens directly in the system picker. Switching libraries validates the destination, protects unsaved edits, immediately reloads keymaps from the new folder, closes any keymap open for editing, activates the first keymap in the new folder (when present), and clears previous command permissions. Automatic rules targeting keymaps are kept disabled for review.
- The Mapper settings label specifies that automatic mapper activation happens when the application launches.
- `sys:showClipboardHistory` falls back to `Meta+V` on Linux desktops without a built-in clipboard history backend.
- On X11, center the Emoji and Quick actions popups on the monitor under the pointer.
- On X11, give clients more time to receive Unicode characters, including emoji typed by layer actions.
- The bundled Left Hand Control keymap displays capitalized layer names.
- The action picker lists "Show … menu page N" and "Activate keymap N" only for existing pages and keymaps, with their names (for example "Activate keymap 2 — Blender"), instead of always offering numbers 1–10. A binding to a number with nothing behind it keeps working as before and is marked "no such page" or "no such keymap".
- The bundled Left Hand Control keymap uses `edit` as the layer ID for Caps Lock hold.
- Emoji and Quick actions popups give page names more room and wrap longer names. The header shows the page number, and PgUp/PgDn still switch pages.
- The trigger picker always shows the full key catalog. The action picker uses shorter labels for keymap activation and calls the desktop action categories KDE and XDG.
- The Linux device picker opens groups with a shared checkbox collapsed and all other groups expanded.
- Cut, copy and paste work after clicking cells in the Emoji and Quick actions editors.
- On KDE Plasma Wayland, GNOME Wayland with the Tecloid extension, and X11, clicking the tray icon restores minimized settings on the current desktop in one click.
- The Linux Devices tooltip explains when mouse selection is needed for modifier combinations.
- On X11, moving the active window to the next or previous workspace wraps at the ends and follows the window.
- Cinnamon X11 shows the held-layer key grid and uses Cinnamon’s on-screen display for keymap changes and copy commands.

- Page previews for Quick actions and Emoji use equal margins on both sides of the grid.

- The held-layer key grid on GNOME Wayland follows Tecloid’s appearance and high-contrast settings.

- GNOME Wayland shows the held-layer key grid and native on-screen hints for keymap changes and copy commands through the Tecloid Shell extension.

- The Linux device picker refreshes automatically in the background without shifting the list to show a progress message. The Refresh button has been removed.

- On Linux, the Devices card has a help icon in its header that explains which devices to select and how the mapper uses mouse input.

- On Linux, list HID macro pads and other keyboard interfaces even when access is denied. The picker explains whether to install the permissions rules or check the local session. Updated udev rules cover separate HID key interfaces.
- On Linux, overlapping clicks on different pointers reach their own virtual devices. Disconnecting one pointer leaves the other pointer's held button in place.

- On Linux, capture and remap the full evdev mouse button block and uncatalogued keyboard keys, including gaming-device macro keys.

- On KDE Plasma Wayland, GNOME Wayland with the Tecloid extension, and X11, clicking the tray icon brings an open settings window to the current desktop. Clicking again hides it.
- The typing method list shows direct EIS and GNOME input first, then libei with clipboard fallback, clipboard paste, and the remaining methods.

- On Linux, selected input devices update their connection status while the Mapper tab is open. The device picker also shows when an input is connected.

- Header navigation buttons keep their backgrounds wide enough for translated labels.

- When the mapper cannot apply saved changes, the settings window shows one notification instead of a toast and two identical banners. The message no longer suggests restarting the mapper, which would not help; the cause is written to the application log.

- Fixed the bundled LHC1 keymap so Right Shift on the function-key layer inserts 👀.
- On Linux, the multi-device mapper forwards extended keyboard keys and stamps replayed pointer frames at delivery so they follow their modifiers. It rejects remote actions while waiting for every selected input and releases both virtual outputs when a physical click overlaps a mapped press of the same button.

- Updated Slint to 1.19.1. Building from source now requires Rust 1.95 or later.
- Updated the Linux system and X11 libraries and the Windows and macOS tray and hotkey libraries.

- On Linux, select multiple input devices in one dialog. Related interfaces appear together, and receivers with ambiguous child devices offer individual selection. Each selected node can reconnect independently.
- The device dialog keeps a stable order by kind and name. "All devices" groups interfaces under their physical device: clicking a selectable group selects the whole device, and its chevron expands it. A group header shows how many of its interfaces are selected, and groups with a selection open expanded. "Keyboards" and "Mice" list only real keyboards and mice, flat, with the physical device named on the right. Power buttons and hotkey devices fold under "Other devices" in "All devices", device paths stay hidden unless "Show paths" is on, and a help icon next to the title explains which interfaces to select.
- The typing method description in Settings uses the full card width. The settings card shows each selected device with its icon, kind and connection status; devices are added and removed in the dialog.

- On Linux, trigger and layer key pickers can filter the catalog to keys reported by the selected input devices. Capture uses the original key or side button before remapping while the mapper is running.

- Extra mouse buttons are available as triggers, layer keys and actions in regular mode. The action picker can capture keys and side buttons in regular mode.
- On Linux, the mapper can start with only a mouse or touchpad selected. It sends assigned clicks through a virtual pointer dedicated to actions.
- On Linux, keyboard interfaces with wheel or volume axes can be selected, and their axes are replayed through a virtual clone.

- On Linux, starting the mapper while the selected keyboard is unplugged no longer fails: the mapper waits for the keyboard, as it does after a disconnect.
- On Linux, a keyboard or mouse saved under another path to the same device (such as `/dev/input/event5`) is shown as connected in the device pickers instead of "Not connected".
- On Linux, denied access to power buttons and hotkey devices no longer shows the input access warning; only keyboards, mice and touchpads count.
- On Linux, a mouse path that leads to a device that is not a mouse, or to another device, is no longer opened every second while the mapper runs, and a different device at the mouse path is recognised after the keyboard reconnects too.
- A device saved by another system (a Windows id on Linux, a Linux path on Windows) counts as not selected instead of failing the start. On Windows an unknown mouse no longer stops the mapper, and the settings show whether mouse input is active.
- On Linux, the keyboard and mouse pickers list only devices the mapper can use in that role, so a device chosen from the list is never refused for its kind. A saved or typed device that does not fit is marked "Not suitable" with the reason, such as a touchpad interface that must be chosen as the mouse; devices without access are listed and marked "No access".
- On Linux, choosing the keyboard's own device as the mouse no longer stops the mapper: the keyboard keeps working and the mouse status says why the mouse is not used. Devices without keys (lid switches, speakers) can no longer be chosen as the keyboard.
- On Linux, finding input devices and checking the mouse no longer open the devices, so they do not wake suspended devices or wait on a slow driver.
- The EIS settings explain that paste shortcuts control the Paste action, and typing method descriptions wrap without clipping.
- The app icon has a friendlier expression, and the tray shows the same hand mascot in both active and paused states.
- Linux text input settings list primary methods first and clipboard methods last. The wider selector shows the default marker, and the direct UTF-8 mode names the EIS request it uses (ei_text.utf8).
- Linux text input settings always show the paste shortcuts, since the Paste action uses them with every typing method. The permission reset button explains itself in an info tip instead of a separate heading and paragraph.
- Clicks and wheel steps use held modifiers even when typing is queued behind a macro, text entry, or a popup. Scrolling also resolves pending keyboard combinations before sending the wheel step.
- Scrolling the mouse wheel while a dual-role key is held uses its modifier (Ctrl+wheel zoom, Shift+wheel pan) instead of scrolling plainly and typing the key's tap afterwards.
- On Linux, clicks of the selected mouse are no longer held behind macros, text input or opening popups, so they land where the pointer is; a mouse button released during a key combo is no longer delayed.
- On Linux, touchpad touches and tool codes of the selected device pass through as pointer data instead of acting as key presses, and pointer frames keep their misc data. Touchscreens, pen tablets and game controllers can no longer be selected as the mouse.
- On Linux, the virtual pointer keeps the name and the vendor and product id of the selected mouse, so its hwdb DPI and wheel settings and the desktop's settings for that mouse still apply; clickpads are no longer given extra buttons.
- A click or wheel step while a layer key is still undecided counts as holding it: the layer applies and the key no longer types its tap afterwards (into the clicked field).
- On Linux laptops, "disable touchpad while typing" keeps working while the built-in keyboard is remapped.
- On Linux, a mouse with letter keys on the same input node is offered as a mouse rather than as a keyboard that cannot start. A mouse held down while the mapper starts is grabbed once released and is never replaced by another device at the same path; its own held modifiers no longer block text input.
- On Windows, the selected mouse processes clicks and wheel steps after their modifiers. Button assignments replace native clicks, and actions can send the three primary buttons and both X buttons.
- The action picker's capture records the mouse Back and Forward buttons.
- On Linux, a touchscreen, pen tablet or controller chosen as the mouse is reported as unsupported as soon as it is selected.
- On Linux, a mouse button held through a system permission dialog or mapper stop is released, and a key mapped to the same button no longer lifts it while the physical button is still held. A clickpad button is sent after the touch position of its frame.
- The mouse settings explain that dual-role and layer keys need the mouse to see clicks and the wheel and, when no mouse is selected, what a quick click after such a key does. The Windows note lists what mouse interception does not do yet.

- Advanced rule options omit hidden fields from the layout instead of leaving blank gaps.

- On Linux, the held-layer hint follows theme, contrast, motion and language changes when popups use the default window backend.

- Linux popup text targets the window that was active when the popup opened. On KDE and GNOME Wayland, winit popups can start insertion as soon as the compositor reports the focus returning.

- New Linux configurations prefer direct UTF-8 text via EIS on KDE Plasma Wayland when KWin and the RemoteDesktop portal advertise support. Otherwise they prefer libei with clipboard fallback when available.
- Linux text input settings list methods supported by the session, including compatible tools that still need installation. Portal permissions and paste shortcuts appear with the methods that use them. Plain libei, NotifyKeyboardKeycode and ydotool are listed in In development or when currently selected.
- GNOME Wayland clipboard-only text input uses the active XKB keymap from the Tecloid Shell extension to resolve the paste shortcut.

- Linux text actions, including single characters, use the selected typing method. Only libei + clipboard may paste when a character is missing. New X11 configurations select xdotool; GNOME Wayland offers direct text commits through the Tecloid extension.

- On Wayland, a clipboard that once failed to save in time no longer makes every later paste of emoji or text fail with "The clipboard is too large or too slow"; Tecloid reconnects to the clipboard after a timeout and logs which format was slow.

- Tecloid has a new mascot-based application icon and a dedicated tray keycap with distinct active and paused states.

- On Cinnamon 6.6, keyboard layout actions use Cinnamon's input-source API so the desktop keeps the selected layout active.
- On X11, Quick Actions and Emoji popups request keyboard focus once their windows are mapped.

- X11 is now supported, with Cinnamon on Linux Mint as the tested desktop. On X11 Tecloid follows and switches the keyboard layout (up to four XKB layouts), runs desktop and window system actions (switch/move to desktop, close, minimize, maximize, keep above, show desktop; on Cinnamon also tiling, Expo, the menu and screen lock) and types `text:` with `xdotool` without a permission dialog. The DEB and RPM recommend `xdotool`, `xprop` and `xset`.

- Key bindings can open a numbered or last-used Emoji or Quick Actions page in standard mode.

- Application conditions in trigger rules require In development. Standard mode keeps keyboard-layout conditions and skips rules scoped to applications.

- Interface translations were reviewed against the Russian and English texts: missing strings translated, mistranslations and inconsistent terms fixed in all languages except Russian.

- Standard mode offers the system actions assigned in the bundled Left Hand Control keymap, including its Desktop layer actions. Other system actions and the copy hint require In development.

- Automatic keymap switching shows exceptions directly on each rule, identifies rules overridden by earlier ones, and clarifies the fallback with an inline help icon and a “Keys unchanged” option. The add-rule button shows a plus.

- The automatic switching panel keeps its title and rules at the top when the list is short.

- On Linux, the System appearance no longer turns dark when the desktop reports no colour scheme preference (the default light GNOME theme, or no XDG portal). Tecloid then checks the KDE colour scheme and the GTK theme name, and falls back to light. This also fixes a dark layer hint under a light theme.

- On Linux, `sys:copy` sends Ctrl+Insert in Konsole and Yakuake, where Ctrl+Shift+C without a selection interrupts the running program, and when the focused window cannot be determined.

- On Wayland, focusing Tecloid settings updates the active keymap. Emoji and Quick actions popups keep the keymap of the window they were opened from.

- Empty, unnamed Emoji and Quick actions pages can be deleted directly when no numbered menu action is affected. Macro deletion confirmations show the macro name or explain why it is still in use.

- Confirmations in the Emoji, Quick actions and Macros editors dim the entire settings window, including the toolbar and tabs. Dialogs close on the first click outside the card, and dimming is softer in the standard light theme.

- On Unix, a second launch waits for settings IPC during startup, and distinct IPC sockets cannot open the same settings directory concurrently. On Linux, the mapper is exclusive across sessions of the same account and reports system errors when its lock fails.

- Updated Rust dependencies within the workspace version constraints.

- Settings buttons release keyboard focus after pointer use. Tab and Shift+Tab reach the top navigation from keymap editors and leave drop-downs without saving a provisional value. Escape consistently cancels pending transfers and closes the device picker after clearing its search. After a click, Tab continues from the clicked control instead of the top of the window, and the first Enter or Space shows the keyboard focus without pressing the button again. Scrolling with the mouse wheel or touchpad no longer resets the keyboard position.

- Mouse input and button assignments are available with In development features off. Previously selected mice and saved button assignments work in normal mode. On Linux, keyboard rules can also emit mouse clicks without capturing a physical mouse.
- Normal mode hides experimental Quick action cells and skips game-mode rules. Experimental assignments and invalid experimental data no longer intercept keys or block mapper startup. Standard system shortcuts are available in the action picker's sidebar.

- Colour emoji are shown on Fedora and other systems whose Noto Color Emoji is the COLRv1 build: the app bundles its own copy of Noto Color Emoji (SIL OFL 1.1) and no longer requires the system emoji font package.

- System theme follows desktop color scheme updates automatically, including when the scheme first becomes available after startup.

- Manual Linux VM launcher accepts `--build` to build the shared Linux release packages before starting acceptance.

- Use “Rules” consistently for the rules tab and rule deletion; “Trigger” remains the key or combination field.

- Trigger headers show an explicitly configured late-tap duration, including 0 when late tap is disabled.

- Portable standard shortcuts as `sys:` actions, so keymaps work on any OS and keyboard layout: `copy`, `cut`, `paste`, `undo`, `redo`, `selectAll`, `find`, `save`, `print`, `newTab`, `closeTab`, `reopenClosedTab`, `nextTab`, `previousTab`, `zoomIn`, `zoomOut`, `zoomReset`, `toggleComment` (Ctrl+/ in code editors; on a Cyrillic layout the `/` key of the Latin layout), `moveWordLeft`/`Right`, `selectWordLeft`/`Right`, `deleteWordBackward`/`Forward`, `moveToLineStart`/`End`, `moveToDocumentStart`/`End` and `switchWindow`. Editing commands pick their key from the active layout (Dvorak, Colemak, QWERTZ), use Ctrl+Shift variants in terminals (undo, redo, save, print, reopen closed tab and toggle comment do nothing there, since Ctrl+Z, Ctrl+S, Ctrl+P and Ctrl+/ control the terminal; tabs switch with Ctrl+PageDown/PageUp, on Windows Ctrl+Tab) and the platform's redo (`Ctrl+Y` on Windows). On Windows, terminals (Windows Terminal, console windows) copy with Ctrl+Insert, so copying without a selection does not interrupt the program. Zoom in uses Ctrl++ on layouts without an unshifted `=` (QWERTZ). The shortcuts honour the modifier delay and leave modifiers held by hold rules down; they are available without the in-development setting. They replace `builtin:copy`, `paste`, `cut`, `undo`, `redo`, `selectAll`, `find`, `save`, `newTab` and `closeTab`, which are removed; existing keymaps must update these ids manually.
- New desktop action `sys:maximizeWindowHorizontally` (KDE, Windows; GNOME where Mutter exposes partial maximization), the counterpart of `maximizeWindowVertically`.
- New desktop actions `sys:tileWindowLeft`/`Right`/`Top`/`Bottom`, `sys:activateTaskManagerEntry1`–`10` and `sys:showClipboardHistory` (KDE, Windows; side tiling and task entries 1–9 on GNOME).
- Built-in macros that copy, cut, paste or move by words use these shortcuts, so they follow the layout and terminal windows.
- New `sys:selectToLineStart` and `sys:selectToLineEnd` (Shift+Home/End). Built-in macros move and select within a line through `sys:moveToLineStart`/`End` and these actions instead of raw Home/End keys; the keys sent on Linux and Windows are unchanged, and the macros are ready for macOS chords (Cmd+Arrow).
- Linux paste setting: new `auto` (default: Ctrl+V, Ctrl+Shift+V in terminals) and `Paste` (the Paste key) values; `terminalPasteShortcut` defaults to `sameAsPaste`. The setting is shown for every typing method and also selects the keys of `sys:paste`; values other than `auto` are sent exactly as chosen, and copy and cut do not depend on it. A separate terminal shortcut is behind a checkbox. Configs that store explicit values keep them.
- The bundled LHC1 keymap uses these portable actions instead of Ctrl/Meta chords, maps `sys:redo` to Z on the select layer and uses `sys:maximizeWindowHorizontally` instead of a KDE shortcut and `sys:toggleComment` instead of `Ctrl+Slash`.

- Mapper: a layer key whose tap runs a shortcut (CapsLock: tap `Ctrl+KeyV`, hold a layer) stays the layer when it is released just before a key the layer maps, if both were held together for at least 50 ms. A quick CapsLock+J or CapsLock+Period no longer pastes and types the key itself ("ю" on a Russian layout). Typing taps (Space, Tab, `text:`) and short typing rolls are unchanged.
