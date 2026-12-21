# Tecloid

A desktop keyboard mapper written in Rust and Slint. Tecloid intercepts a
physical keyboard (and optionally a mouse), applies layers, rules, macros and
commands, and emits the result through a virtual device. It provides a settings
window, a system tray icon, and Emoji / Quick actions popups.

Supported Linux environments include **KDE Plasma 6 and GNOME on Wayland**
(GNOME requires the bundled Shell extension) and **Cinnamon on X11**. Windows 11
has a mapper backend and a portable x64 ZIP. GitHub releases ship Linux
packages and the Windows ZIP. macOS is outside the current support scope. See
[platforms](docs/platforms.md) for the full capability matrix.

## Capabilities

- **Rules per physical key:** tap, hold, double tap, long hold, chords, retro
  tap, configurable tap/hold decision.
- **Layers** with transparent keys, extra keys and held modifiers (Alt+Tab-style
  window switching).
- **Actions:** key chords, literal Unicode text, macros with pauses, built-in
  editing macros, shell/PowerShell commands, system actions (desktops, windows,
  layouts, lock), KDE global shortcuts, freedesktop application actions.
- **Popups:** Emoji and Quick actions grids that insert into the previously
  focused window.
- **Keymap library** with manual or automatic selection by active application,
  window title, keyboard layout and game mode.
- **Game mode** detection (GameMode, Steam, Lutris, Heroic, umu, gamescope,
  fullscreen) — experimental.
- **UI:** system, light, dark, E-ink and high-contrast themes; 21 interface
  languages.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/tecloid-core/` | Domain model, config/keymap storage, mapper engine, platform & text-input backends |
| `apps/slint-shell/` | Slint UI, tray, popups, IPC, packaging; produces the `tecloid` binary |
| `apps/slint-shell/vendor/` | Patched `i-slint-core` and `spell-framework` (see each crate's `PATCHES.md`) |
| `schemas/` | Published JSON Schemas and compatibility contract snapshots |
| `docs/` | Developer documentation (architecture, development, testing, release, etc.) |
| `site/` | User documentation site |

## Build and run

**Prerequisites:** Rust stable ≥ 1.95 (edition 2024; CI/release toolchain pinned
in `rust-toolchain.toml`). On Linux, install `clang`, `cmake`, `ninja`, Python,
and the Fontconfig, FreeType, Wayland, and xkbcommon development libraries. The
mapper also needs access to `/dev/input` and `/dev/uinput`. Full setup
instructions: [development guide](docs/development.md).

Linux device permissions use logind `uaccess` for keyboards, mice and touchpads
in the active local session, without adding users to `input` or requiring a new
login. This grants access to every active local user and does not prevent
keylogging by processes in that session. The `input` group remains an explicit
fallback for systems without logind or use outside an active local session.

```sh
cargo run --locked -p slint-shell
TECLOID_POPUPS=auto cargo run --locked -p slint-shell --features spell   # layer-shell popups
```

Launching `tecloid` opens the settings window (or focuses the running instance);
`--minimized` starts hidden in the tray. See `target/debug/tecloid --help` for
launch flags.

Debug builds store their config and data in `dev-files/` inside the repository
and never touch your real user settings.

## Checks and tests

```sh
cargo fmt -p tecloid-core -p slint-shell --check
cargo clippy --locked -p tecloid-core -p slint-shell \
  --features slint-shell/spell --all-targets --no-deps -- -D warnings
cargo test --locked --workspace --features slint-shell/spell
cargo check --locked -p slint-shell --all-targets                      # build without Spell
cargo test --locked -p tecloid-core --test mapper_e2e -- --ignored     # needs /dev/uinput
```

UI scenarios, desktop checks and VM acceptance stands:
[testing guide](docs/testing.md).

## Documentation

- [Developer documentation index](docs/README.md) — full list of guides:
  - [Architecture](docs/architecture.md) — crates, processes, IPC, config flow, events, mapper, popups
  - [Development](docs/development.md) — environment, device permissions, running, paths, env vars, troubleshooting
  - [Testing](docs/testing.md) & [Manual acceptance](docs/manual-acceptance.md)
  - [Platforms](docs/platforms.md) — capability matrix, Linux desktop and Windows specifics
  - [Config format](docs/config-format.md) — `config.json`, keymaps, compatibility contract, schemas
  - [Translations (i18n)](docs/i18n.md) & [UI principles](docs/ui-principles.md)
  - [Release](docs/release.md) — release flow, compatibility gate, artefacts
- [Instructions for AI agents](AGENTS.md)
- [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Security policy](SECURITY.md)

User documentation is published on the documentation site (`site/`).

## License and trademarks

- **Source code:** [GPL-3.0-or-later](LICENSE).
- **Trademarks and branding:** Use of the **Tecloid** name, logos, icons, and
  official identifiers is governed by [TRADEMARK.md](TRADEMARK.md). Linux
  distributions and community package repositories are welcome to package
  unmodified Tecloid under its original name; unofficial publication in app
  stores under the Tecloid brand is not permitted.
- **Contributions:** Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the
  [Contributor License Agreement (CLA)](CLA.md) before submitting a pull
  request.
