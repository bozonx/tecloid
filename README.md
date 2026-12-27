<div align="center">

<img src="site/src/public/img/home-logo.svg" alt="Tecloid logo" width="84" height="84" />

# Tecloid

**Native desktop keyboard & mouse remapper with a visual GUI, layers, tap-hold, macros, layout-independent Unicode typing, and on-screen popup menus for Linux (Wayland & X11) and Windows 11.**

[![Latest Release](https://img.shields.io/github/v/release/bozonx/tecloid?label=release)](https://github.com/bozonx/tecloid/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Linux%20(Wayland%20%26%20X11)%20%7C%20Windows%2011-informational)](https://bozonx.github.io/tecloid/en/doc/os-support)

[**Website**](https://bozonx.github.io/tecloid/) · [**Documentation (EN)**](https://bozonx.github.io/tecloid/en/doc) · [**Документация (RU)**](https://bozonx.github.io/tecloid/ru/doc) · [**Documentación (ES)**](https://bozonx.github.io/tecloid/es/doc) · [**Download**](https://github.com/bozonx/tecloid/releases) · [**Developer Docs**](docs/README.md)

</div>

---

<p align="center">
  <img src="site/src/public/media/feature-editor.webp" alt="Tecloid keymap editor" width="860" />
</p>

**Tecloid** intercepts physical keyboard and mouse inputs at the OS level, applies your layers, dual-role triggers, macros, and text/system actions, and emits the result through a virtual input device.

Unlike firmware mappers (**QMK / Vial / ZMK**), Tecloid works on **any built-in laptop keyboard, standard USB/Bluetooth keyboard, or mouse** — and types arbitrary UTF-8 symbols, emoji, and text snippets. Unlike config-file daemons (**Kanata**, **keyd**, **KMonad**, **xremap**) or single-OS tools (**Input Remapper**, **AutoHotkey**), Tecloid combines a **fast native graphical editor** (Rust + Slint), cross-platform keymaps, reliable **layout-independent punctuation on Wayland**, **5×3 on-screen popup grids**, and **context-aware rules** that react to the active window, keyboard layout, and game mode. See the [detailed comparison](https://bozonx.github.io/tecloid/en/doc/comparison).

## Who is Tecloid for?

- **You want layers, tap-hold, and custom shortcuts on any keyboard** — turn `Caps Lock` or `Space` into a dual-role layer/modifier key without custom firmware or hand-written config files.
- **You type in multiple languages** — keep brackets, `.`, `,`, `#`, `|`, and any Unicode symbol on the exact same physical keys regardless of whether your OS is currently in English, Russian, Spanish, or another layout (including on Wayland).
- **You use both Linux and Windows (or multiple PCs)** — share one clean, versioned JSON keymap across machines, unify `Ctrl+C` / `Ctrl+V` between apps and Linux terminals, and use the same shortcuts everywhere.
- **You insert emoji, AI prompts, or text snippets daily** — open a 5×3 floating popup grid over your active window and insert any snippet, symbol, or system command in two keystrokes.
- **You want ergonomics without relearning how to type** — optionally use the bundled [**Left Hand Control (LHC)**](https://bozonx.github.io/tecloid/en/doc/lhc) keymap to put navigation, editing, symbols, and virtual desktops under your left hand while your right hand stays on the mouse.

## Key features

- **Native visual GUI & portable JSON:** Configure rules, layers, timings, and popups in a lightweight desktop window with live validation and instant testing — backed by strict, versioned JSON files and published [JSON Schemas](schemas/) that work cleanly with Git.
- **Expressive triggers & layers:** Tap, hold, double tap, long hold, multi-key chords, retro tap, configurable tap/hold timing decisions, transparent layer keys, and held modifiers (`Alt+Tab`-style window switching).
- **Rich actions out of the box:** Key chords, literal Unicode text and multi-line snippets (`text:`), multi-step macros with pauses, curated **built-in text-editing macros** (copy/cut/replace lines and words anywhere), shell/PowerShell commands, cross-platform system actions (virtual desktops, window tiling, direct layout switching `1..N`, media, screen lock), KDE global shortcuts, and freedesktop app actions.
- **5×3 Emoji & Quick actions popups:** Visual on-screen menus triggered by a hotkey; pick any of the 15 cells with a single left-hand key (`Q…B`) or mouse click to insert text or run an action directly in the previously focused window.
- **App, layout & game awareness:** Switch keymaps automatically by active application or window title, scope individual rules to a specific input language, and pause remapping automatically in **Game Mode** (Feral GameMode, Steam, Lutris, Heroic, umu, gamescope, fullscreen).
- **Mouse & extra buttons:** Remap mouse buttons and use mouse clicks or scroll-wheel steps to trigger pending dual-role / layer holds (e.g., hold a key + scroll wheel = `Ctrl+Scroll` zoom).
- **Accessible & localized UI:** System, light, dark, E-ink, and high-contrast themes; reduced-motion support; **21 interface languages**.
- **Private & minimal by design:** 100% open source (`GPL-3.0-or-later`), **zero network requests**, no telemetry, no plugin loader, and **zero keystroke or runtime log files** on disk.

## Supported platforms

| Platform | Status | Notes |
| --- | --- | --- |
| **KDE Plasma 6 (Wayland)** | Supported (primary) | `evdev`/`uinput`, direct EIS UTF-8 text input (KWin 6.8+), layer-shell popups, KWin active-window & D-Bus layout integration |
| **GNOME 46+ (Wayland)** | Supported | `evdev`/`uinput`, bundled GNOME Shell extension (`CommitText`, window/layout tracking, workspace & system actions) |
| **Cinnamon on X11** (Linux Mint) | Supported | `evdev`/`uinput`, EWMH window/desktop actions, XKB layout switching, XTEST (`xdotool`) text input; generic X11 backends also run on Xfce/MATE (best effort) |
| **Windows 11 (x64)** | Supported | Portable executable; session-wide keyboard/mouse hooks, layers, macros, Unicode `SendInput`/clipboard text, active-window & language detection, popups |
| **macOS** | Planned | Outside the current release support scope |

Full capability matrix and platform notes: [**OS Support & Limitations**](https://bozonx.github.io/tecloid/en/doc/os-support) · [Developer platform matrix](docs/platforms.md).

## Installation

Download the latest package for your system from [**GitHub Releases**](https://github.com/bozonx/tecloid/releases):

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

- **User documentation:** [**English**](https://bozonx.github.io/tecloid/en/doc) · [**Русский**](https://bozonx.github.io/tecloid/ru/doc) · [**Español**](https://bozonx.github.io/tecloid/es/doc)
  - [Installation](https://bozonx.github.io/tecloid/en/doc/installation) · [Getting Started](https://bozonx.github.io/tecloid/en/doc/getting-started) · [Comparison](https://bozonx.github.io/tecloid/en/doc/comparison) · [OS Support & Limitations](https://bozonx.github.io/tecloid/en/doc/os-support) · [Troubleshooting](https://bozonx.github.io/tecloid/en/doc/troubleshooting)
  - [Keymaps](https://bozonx.github.io/tecloid/en/doc/keymaps) · [Rules & Triggers](https://bozonx.github.io/tecloid/en/doc/rules) · [Layers](https://bozonx.github.io/tecloid/en/doc/layers) · [Actions](https://bozonx.github.io/tecloid/en/doc/actions) · [Emoji & Phrases](https://bozonx.github.io/tecloid/en/doc/emoji) · [Quick Actions](https://bozonx.github.io/tecloid/en/doc/quick-actions)
  - [Left Hand Control (LHC)](https://bozonx.github.io/tecloid/en/doc/lhc) · [MarkEmo](https://bozonx.github.io/tecloid/en/doc/markemo) · [Custom Keymap Tips](https://bozonx.github.io/tecloid/en/doc/custom-keymap)
- **Developer documentation:** [docs/README.md](docs/README.md)
  - [Architecture](docs/architecture.md) · [Development & Build](docs/development.md) · [Testing](docs/testing.md) · [Platforms](docs/platforms.md) · [Config Format & Compatibility](docs/config-format.md) · [Translations (i18n)](docs/i18n.md) · [UI Principles](docs/ui-principles.md) · [Release](docs/release.md)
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

| Path | Contents |
| --- | --- |
| `crates/tecloid-core/` | Domain model, config/keymap storage, mapper engine, platform & text-input backends |
| `apps/slint-shell/` | Slint UI, tray, popups, CLI/IPC, packaging (`tecloid` binary) |
| `schemas/` | Published JSON Schemas and compatibility contract snapshots |
| `docs/` | Developer and architecture documentation |
| `site/` | User documentation and landing website (VitePress) |

## License and trademarks

- **Source code:** [GPL-3.0-or-later](LICENSE).
- **Trademarks and branding:** Use of the **Tecloid** name, logos, icons, and official identifiers is governed by [TRADEMARK.md](TRADEMARK.md). Linux distributions and community package repositories are welcome to package unmodified Tecloid under its original name; unofficial publication in app stores under the Tecloid brand is not permitted.
- **Contributions:** Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Contributor License Agreement (CLA)](CLA.md) before submitting a pull request.
