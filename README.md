<div align="center">

<img src="site/src/public/img/home-logo.svg" alt="Tecloid logo" width="84" height="84" />

# Tecloid

**Native desktop keyboard remapper with a visual GUI, layers, tap-hold, macros, layout-independent Unicode typing, and on-screen popup menus for Linux (Wayland & X11) and Windows 11.**

[![Latest Release](https://img.shields.io/github/v/release/bozonx/tecloid?label=release)](https://github.com/bozonx/tecloid/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Linux%20(Wayland%20%26%20X11)%20%7C%20Windows%2011-informational)](https://bozonx.github.io/tecloid/en/doc/os-support)

[**Website**](https://bozonx.github.io/tecloid/) · [**Documentation (EN)**](https://bozonx.github.io/tecloid/en/doc) · [**Documentación (ES)**](https://bozonx.github.io/tecloid/es/doc) · [**Документация (RU)**](https://bozonx.github.io/tecloid/ru/doc) · [**Download**](https://github.com/bozonx/tecloid/releases) · [**Developer Docs**](docs/README.md)

</div>

---

<p align="center">

  <img src="site/src/public/media/feature-editor.webp" alt="Tecloid keymap editor" width="860" />

</p>

**Tecloid** intercepts physical keyboard and mouse inputs at the OS level, applies your layers, dual-role triggers, macros, and text/system actions, and emits the result through a virtual input device.

Unlike firmware mappers (**QMK / Vial / ZMK**), Tecloid works on **any built-in laptop keyboard, standard USB/Bluetooth keyboard,  mouse or any other devices with buttons**; and types arbitrary UTF-8 symbols, emoji, and text snippets.

Unlike config-file daemons (**Kanata**, **keyd**, **KMonad**, **xremap**) or single-OS tools (**Input Remapper**, **AutoHotkey**), Tecloid combines a **fast native graphical editor** (Rust + Slint), cross-platform keymaps, reliable **layout-independent punctuation on Wayland**, **5×3 on-screen popup grids**, and **context-aware rules** that react to the active window and keyboard layout. See the [detailed comparison](https://bozonx.github.io/tecloid/en/doc/comparison).

## Who is Tecloid for?

- **You want layers, tap-hold, and cleaner app shortcuts** — turn `Caps Lock` or `Space` into a dual-role layer/modifier key and remap awkward application or OS shortcuts on any keyboard or mouse, without custom firmware or hand-written config files.
- **You type in multiple languages** — keep brackets, `.`, `,`, `#`, `|`, and any Unicode symbol on the exact same physical keys across layouts, plus add layout-specific tweaks (like `’`, `¿`/`¡`, or `ё`).
- **You use both Linux and Windows (or multiple PCs)** — share one clean, versioned JSON keymap across machines, unify `Ctrl+C` / `Ctrl+V` between apps and Linux terminals, and use the same shortcuts everywhere.
- **You insert emoji, AI prompts, or text snippets daily** — open a 5×3 floating popup grid over your active window and insert any snippet, symbol, or run a system command in two keystrokes.
- **You want ergonomics without relearning how to type** — optionally use the bundled [**Left Hand Control (LHC)**](https://bozonx.github.io/tecloid/en/doc/lhc) keymap to put navigation, editing, symbols, and virtual desktops under your left hand while your right hand stays on the mouse.

## Key features

- **Native visual GUI & portable JSON:** Configure rules, layers, timings, and popups in a lightweight desktop window with live validation and instant testing — backed by strict, versioned JSON files and published [JSON Schemas](schemas/) that work cleanly with Git.
- **Expressive triggers, layers & devices:** Works with any keyboard, mouse, or button device. Supports tap, hold, double tap, long hold, multi-key chords, retro tap, configurable tap/hold timing decisions, transparent layer keys, and held modifiers (`Alt+Tab`-style window switching).
- **Context-aware rules:** Scope rules to specific **active windows/apps** or **keyboard layouts** — e.g. app-specific shortcuts, seamless `Ctrl+C`/`Ctrl+V` in Linux terminals, or per-language typography tweaks.
- **Rich actions out of the box:** Key chords, literal Unicode text and multi-line snippets (`text:`), multi-step macros with pauses, curated **built-in text-editing macros** (copy/cut/replace lines and words anywhere), cross-platform system actions (virtual desktops, window tiling, direct layout switching `1..N`, clipboard history, media/mic/brightness, screen lock), KDE global shortcuts, and freedesktop app actions.
- **5×3 Emoji & Quick actions popups:** Visual on-screen menus triggered by a hotkey; pick any of the 15 cells with a single left-hand key (`Q…B`) or mouse click to insert text or run an action directly in the previously focused window.
- **Private & minimal by design:** 100% open source (`GPL-3.0-or-later`), **zero internet requests**, no telemetry, no built-in AI, no plugin loader, and **zero keystroke or runtime log files** on disk.

## Installation

Capability matrix and platform notes: [**OS Support & Limitations**](https://bozonx.github.io/tecloid/en/doc/os-support).

Download the latest package for your system from [**GitHub Releases**](https://github.com/bozonx/tecloid/releases).

[Full installation guide](https://bozonx.github.io/tecloid/en/doc/installation) 

### Linux

The `.deb`, `.rpm`, and `.pkg.tar.zst` packages configure input device permissions automatically via `logind uaccess` for the active local session (no `input` group membership and no reboot required).

```sh
# Debian 13+, Ubuntu 24.04+, Kubuntu, Linux Mint, KDE neon, TUXEDO OS
sudo apt install ./tecloid_*.deb

# Fedora
sudo dnf install ./tecloid-*.rpm

# openSUSE Tumbleweed / Leap 16
sudo zypper install ./tecloid-*.rpm

# Arch Linux, EndeavourOS, CachyOS, Manjaro
sudo pacman -U ./tecloid-*.pkg.tar.zst
```

**Immutable & other Linux distributions** (Bazzite, Fedora Silverblue / Kinoite, etc.) — extract `tecloid-*-linux-x86_64.tar.gz` and install into `~/.local`:

```sh
./install-linux.sh
./install-linux.sh permissions   # one-time udev / uinput setup
```

> **GNOME Wayland note:** `.deb`, `.rpm`, and `.pkg.tar.zst` packages install the GNOME Shell extension automatically — just re-login and run `gnome-extensions enable tecloid@bozonx.dev` (for `.tar.gz`, run `./install-gnome-extension.sh` first). See the [full installation guide](https://bozonx.github.io/tecloid/en/doc/installation) for GNOME and X11 details.

### Windows 11

Download `tecloid-*-windows-x86_64.zip` from [**GitHub Releases**](https://github.com/bozonx/tecloid/releases), extract it to any folder, and run `tecloid.exe` (requires Microsoft Visual C++ Redistributable v14).

Next steps: [**Getting Started Guide**](https://bozonx.github.io/tecloid/en/doc/getting-started).

## Documentation

**User documentation:** [**English**](https://bozonx.github.io/tecloid/en/doc) · [**Español**](https://bozonx.github.io/tecloid/es/doc) · [**Русский**](https://bozonx.github.io/tecloid/ru/doc)

Most usefull articles:

- [Getting Started](https://bozonx.github.io/tecloid/en/doc/getting-started)
- [Comparison](https://bozonx.github.io/tecloid/en/doc/comparison)
- [Troubleshooting](https://bozonx.github.io/tecloid/en/doc/troubleshooting)
- [Tips for building your own keymaps](https://bozonx.github.io/tecloid/en/doc/custom-keymap)
- [Left Hand Control (LHC)](https://bozonx.github.io/tecloid/en/doc/lhc)

Also:
- **Developer documentation:** [docs/README.md](docs/README.md)
- **Project files:** [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security Policy](SECURITY.md) · [AI Agent Rules](AGENTS.md)

## Building from source

Requires **Rust ≥ 1.95** (edition 2024; pinned in `rust-toolchain.toml`) and platform system libraries (`clang`, `cmake`, `ninja`, Python, Fontconfig, FreeType, Wayland, and `xkbcommon` dev packages on Linux). Full setup, permissions, and test commands are documented in [docs/development.md](docs/development.md) and [docs/testing.md](docs/testing.md).

```sh
# Development runs (isolated config in dev-files/)
cargo run --locked -p slint-shell                                         # winit popups (Linux & Windows)
TECLOID_POPUPS=auto cargo run --locked -p slint-shell --features spell    # Wayland layer-shell popups (Linux)

# Release build (uses standard user config directory; omit --features spell on Windows)
cargo build --release --locked -p slint-shell --features spell
```

Debug builds store all configuration and keymaps inside `dev-files/` in the repository and never touch your real user settings.


| Path                   | Contents                                                                           |
| ---------------------- | ---------------------------------------------------------------------------------- |
| `crates/tecloid-core/` | Domain model, config/keymap storage, mapper engine, platform & text-input backends |
| `apps/slint-shell/`    | Slint UI, tray, popups, CLI/IPC, packaging (`tecloid` binary)                      |
| `schemas/`             | Published JSON Schemas and compatibility contract snapshots                        |
| `docs/`                | Developer and architecture documentation                                           |
| `site/`                | User documentation and landing website (VitePress)                                 |


## License and trademarks

- **Source code:** [GPL-3.0-or-later](LICENSE).
- **Trademarks and branding:** Use of the **Tecloid** name, logos, icons, and official identifiers is governed by [TRADEMARK.md](TRADEMARK.md). Linux distributions and community package repositories are welcome to package unmodified Tecloid under its original name; unofficial publication in app stores under the Tecloid brand is not permitted.
- **Contributions:** Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Contributor License Agreement (CLA)](CLA.md) before submitting a pull request.