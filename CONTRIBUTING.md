# Contributing to Tecloid

Thank you for your interest in contributing to **Tecloid**! Contributions of
code, bug reports, translations, documentation, and testing are all welcome.

## Ways to Contribute

- **Report bugs** or **propose features** by opening a GitHub issue. Include your
  OS, desktop environment / display server (e.g., KDE Plasma 6 Wayland, GNOME
  Wayland, Cinnamon X11, Windows 11), and Tecloid version.
- **Submit pull requests** for bug fixes, platform improvements, documentation,
  or translations.
- **Report security vulnerabilities** privately following [SECURITY.md](SECURITY.md)
  — please do not open public issues for security bugs.

## Before Making Large Changes

Please open an issue first to discuss the design before investing time in a large
change, especially if it involves:

- changes to the on-disk `config.json` or keymap formats (formats are frozen
  from `0.5.0` onward — see [docs/config-format.md](docs/config-format.md));
- renaming or removing action IDs, CLI commands, IPC messages, or settings;
- changing defaults that affect input timing or tap/hold behaviour;
- adding new crate dependencies (keep in mind [deny.toml](deny.toml) and
  licensing requirements for store builds).

## Development Setup

See [docs/development.md](docs/development.md) for prerequisites, device
permissions, and run modes, and [docs/architecture.md](docs/architecture.md) for
the codebase layout (`tecloid-core` vs `slint-shell`).

Key conventions:

- Keep domain and platform logic in `crates/tecloid-core/`; keep
  `apps/slint-shell/` focused on UI and shell integration.
- Follow [docs/ui-principles.md](docs/ui-principles.md) for Slint UI changes.
- All user-visible UI text must go through `@tr(...)` and update every PO
  catalog — see [docs/i18n.md](docs/i18n.md).
- Debug builds store state in `dev-files/` inside the repo; never commit
  `dev-files/` or personal configuration files.

## Checks Before Opening a Pull Request

Run the CI checks from the repository root:

```sh
cargo fmt -p tecloid-core -p slint-shell --check
cargo clippy --locked -p tecloid-core -p slint-shell \
  --features slint-shell/spell --all-targets --no-deps -- -D warnings
cargo test --locked --workspace --features slint-shell/spell
cargo check --locked -p slint-shell --all-targets
cargo deny check
```

For UI changes, also run the graphical smoke tests documented in
[docs/testing.md](docs/testing.md):

```sh
cargo run --locked -p slint-shell --example editor -- --smoke
cargo run --locked -p slint-shell --example interactions
```

For user-visible changes, add a short entry under `## [Unreleased]` in
[CHANGELOG.md](CHANGELOG.md).

## License, CLA, and Trademarks

- **Source code license:** Tecloid is licensed under
  [GPL-3.0-or-later](LICENSE).
- **Contributor License Agreement:** To keep official Tecloid builds
  distributable on platforms whose store terms conflict with pure GPLv3 (such as
  the Mac App Store), all contributors must agree to the
  [Individual Contributor License Agreement (CLA)](CLA.md) before a pull request
  can be merged.
- **Trademarks:** Use of the Tecloid name, logos, and icons is governed by
  [TRADEMARK.md](TRADEMARK.md).
