# Changelog

All notable changes to tecloid are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
New entries go under `[Unreleased]`; `cargo release` turns it into a dated version section.

## [Unreleased]
- Changed user keymap files (library storage, import, and export) to use the `.tecloid-keymap` extension instead of `.json`. The on-disk `config.json` and keymap file formats are now frozen starting from `0.8.0`.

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
