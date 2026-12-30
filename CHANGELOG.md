# Changelog

All notable changes to tecloid are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
New entries go under `[Unreleased]`; `cargo release` turns it into a dated version section.

## [Unreleased]

## [0.8.3] - 2026-12-30

### Fixed

- Fixed overlapping tabs in the top bar and keymap editor after changing the interface language.

## [0.8.2] - 2026-12-29

- Changed post-copy/cut clipboard waiting to apply only after `sys:copy` / `sys:cut`: outside macros only Tecloid wrappers wait (`sys:` focus/window/desktop/tab actions and `sys:paste`, `kde:`, `xdg:`, `cmd:`, `app:`, and clipboard-backed `text:`), and inside macros any subsequent step except `pause:` waits. Raw keyboard shortcuts (`Ctrl+C`, `Ctrl+V`, `Ctrl+W`, `Ctrl+Tab`, `Alt+Tab`, etc.) and ordinary typing are no longer intercepted or delayed.
- Fixed `sys:` edit shortcuts (`sys:paste`, `sys:save`, `sys:find`, etc.) to preserve held modifiers instead of temporarily releasing them, restoring combinations such as `Shift` + `sys:paste` (paste without formatting) while still deduplicating left/right modifiers.

## [0.8.1] - 2026-12-27

- Added keyboard tab switching (`Ctrl+Tab` / `Ctrl+Shift+Tab` and `Ctrl+PageDown` / `Ctrl+PageUp`) for keymap editor tabs (Rules, Layers, Emoji, Quick actions), matching `sys:nextTab` and `sys:previousTab`.
- Enhanced empty states

## [0.8.0] - 2026-12-26

- Changed user keymap files (library storage, import, and export) to use the `.tecloid-keymap` extension instead of `.json`. The on-disk `config.json` and keymap file formats are now frozen starting from `0.8.0`.
- Fixed system action wrappers across KDE, GNOME, X11/Cinnamon, and Windows:
  - Fixed KDE one-shot layout and `kde:` shortcut enumeration D-Bus connections to use bounded timeouts and reconnect on transport errors, fixed inverted `kde:` shortcut picker filtering so desktops 1–10 are no longer duplicated alongside `sys:` actions while desktops 11–20 remain available, enforced KDE (1–20 desktops, 1–4 layouts) and GNOME (1–20 desktops, 1–10 layouts) slot limits, and checked KDE `setLayout` failures.
  - Added a 500 ms release delay (with deduplication and stop cancellation) for `sys:turnOffScreen` on Linux (KDE, GNOME, X11) and switched Windows `sys:turnOffScreen` off `HWND_BROADCAST` so key release does not immediately wake the display.
  - Fixed GNOME extension boundary actions (`switchToNextDesktop`/`PreviousDesktop`, `moveWindowToNextScreen`/`PreviousScreen`) to be no-ops instead of reporting errors, guarded window actions while Overview or a Shell modal dialog is open, made `showAppLauncher` toggle the app grid, propagated `turnOffScreen` D-Bus errors, guarded `Meta.MaximizeFlags` on GNOME Shell 49+ and sticky windows in `moveWindowToDesktopN`, reconnected the GNOME D-Bus bridge after transport errors, and fell back to X11/EWMH/XKB (including keyboard layout tracking and switching) on GNOME X11 sessions.
  - Fixed X11 `maximizeWindow` toggling partially maximized windows, rejected desktop and dock windows for X11 window actions, treated missing EWMH desktop counts, `BadWindow` races and unsupported DPMS as logical errors instead of reconnecting, reconnected Cinnamon's layout D-Bus bus on transport failures, added stale-job expiry, transport-only reconnects and worker recovery to the X11 and D-Bus workers, keyed `turnOffScreen` deduplication by mapper generation, and stopped resolving desktop actions in TTY sessions.
  - Moved Windows system actions off the mapper loop onto a recoverable worker thread, serialized `SendInput` across the mapper and background shortcut workers, masked synthetic `Win`/`Alt` releases (including in `sys:` edit shortcuts and `sys:showClipboardHistory`), reconciled the optimistic layout cache after `switchToKeyboardLayoutN`, aligned foreground layout reads with UWP `ApplicationFrameHost.exe` child windows, switched `maximizeWindowVertically` to `SetWindowPos` (skipping non-resizable/minimized windows and scoping restore coordinates to each monitor), expanded the Windows shell-window filter, removed misleading `tileWindowTop`/`tileWindowBottom` bindings on Windows (`Win+Up`/`Down` maximize/minimize), and added a 1 ms tap gap to synthetic Windows system shortcuts.
  - Fixed `sys:` edit shortcuts (`sys:undo`, `sys:copy`, etc.) to respect right-side modifiers and temporarily release unwanted held `Ctrl`/`Shift`/`Alt`/`Meta`, respected `Path=`, rejected `Terminal=true` non-D-Bus entries, validated D-Bus bus names/object paths, preserved XDG directory precedence for subdirectory desktop ids, dropped quoted `%u`/`%f` field codes, unescaped `%c`/`%i`, launched `xdg:` `Exec=` apps detached via a shared reaper (avoiding per-app polling threads and late exit errors), and reported system process action failures as mapper action errors.

## [0.7.0] - 2026-12-25

- Added keymap import (**Import** menu button to import from a `.json` file or paste JSON) and export (in each keymap card's actions menu) in the Keymap Library.
- Focus-switching (including tab switches/closes, moving windows across desktops, and custom `kde:` shortcuts), Paste, shell command, and clipboard-backed text actions triggered right after Copy or Cut — including steps inside macros — now wait briefly (up to 200 ms with live clipboard-owner detection on Wayland data-control, GNOME Shell extension v6+, X11 XFixes, and Windows, releasing early as soon as the clipboard updates, or 100 ms fallback elsewhere) so the focused app finishes writing to the clipboard before losing focus or being pasted.
- `Control` is now accepted as a case-insensitive alias for `Ctrl` in triggers and action chords and normalized to `Ctrl` when saved.
- Fixed pressing Enter in the ActionPicker trigger/action input field not applying the value and closing the dialog.
- Native passthrough rules (without a tap/hold action or layer) placed above another rule for the same trigger now act as conditional exceptions instead of being dropped during compilation.
- Rule overlap and shadowing diagnostics now expand side-neutral modifier triggers (`Ctrl`, `Shift`, `Alt`, `Meta`) using the mapper's priority order and compare keyboard layout conditions case-insensitively.
- Fixed the Keymap Library toolbar and Automatic switching rules panel remaining visible in Auto mode when no keymaps exist.
- Deleting the active keymap in single mode or switching the keymaps folder now clears the active keymap instead of automatically activating another one.
- Fixed the "Press Start at the top to apply it" step in the empty Keymap Library getting-started card not being marked done when the mapper is already running.

## [0.6.0] - 2026-12-24

- Linux Bluetooth and other input devices without udev `by-id`/`by-path` symlinks are now stored by stable hardware identity (`evdev:` id) instead of raw `/dev/input/eventN` paths, so they stay selected and reconnect automatically after sleeping or power-cycling.
- Linux packages (`.deb`, `.rpm`, `.pkg.tar.zst`) now install the GNOME Shell extension system-wide into `/usr/share/gnome-shell/extensions/tecloid@bozonx.dev/` automatically, removing the manual `install-gnome-extension.sh` step.
- Fixed text insertion on GNOME 46 when the clipboard already contains data.
- Added a documentation link to the new keymap dialog when creating a bundled keymap with documentation (such as Left Hand Control).
- Simplified the About tab in Settings into a single Links card with the tagline and links to documentation, Left Hand Control, source code, and issue tracker.

## [0.5.0] - 2026-12-21

- Added a native Arch Linux `.pkg.tar.zst` release package (`sudo pacman -U ./tecloid-*.pkg.tar.zst`) with automatic udev and `uinput` setup alongside `.deb`, `.rpm`, and `.tar.gz`.