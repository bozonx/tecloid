# Release

## Flow

1. **While working:** every user-visible change adds an entry under
   `## [Unreleased]` in `CHANGELOG.md` in the same commit.
2. **Before tagging:** start from a clean `main` synchronized with
   `origin/main`. Check that branch CI is green, run L3, and dispatch the Release
   workflow on that commit to exercise Linux packaging and container smoke
   tests. For changes to packaging, permissions, autostart, tray or portal
   integration, also run the affected L4 cases using the rehearsal packages.
   See [testing.md](testing.md#before-a-release).

   ```sh
   gh workflow run release.yml --ref main
   gh run list --workflow release.yml --event workflow_dispatch --branch main --limit 1
   gh run watch <run-id> --exit-status
   ```

3. **Version and tag:** preview with `cargo release minor`,
   `cargo release patch` or `cargo release X.Y.Z`. Run the same command with
   `--execute` after approval. It bumps `workspace.package.version` and
   `Cargo.lock`, moves the Unreleased entries under a dated version heading,
   adds the AppStream release, checks the metadata, commits `Release X.Y.Z`,
   and pushes the commit and `vX.Y.Z` tag. Wait for the tag run to create a
   **draft**.

   ```sh
   gh run list --workflow release.yml --event push --branch vX.Y.Z --limit 1
   gh run watch <run-id> --exit-status
   ```

4. **Accept the draft:** download the exact assets to a clean directory, verify
   their checksums and run L4 (`run-linux.py` / `run-linux-matrix.py`) and the
   physical KDE release smoke. See [the acceptance checklist](testing.md#before-a-release).

   ```sh
   release_assets=$(mktemp -d)
   gh release download vX.Y.Z --dir "$release_assets"
   (cd "$release_assets" && sha256sum -c SHA256SUMS)
   ```

5. **Publish** the draft in GitHub Releases after acceptance. Optionally add
   the short acceptance summary to the notes.
   See [Acceptance results](#acceptance-results). Publishing triggers
   `.github/workflows/notify-packages.yml` (requires the
   `PACKAGES_DISPATCH_TOKEN` repository secret) to rebuild
   `bozonx/packages`; verify that the **Publish Packages** workflow in
   `bozonx/packages` succeeds and updates the repository index.

For a transient workflow failure, rerun the failed jobs on the same tag. If a
fix changes the tagged source, make a normal commit and cut the next patch.
Keep published tags immutable.

Never edit the version in `Cargo.toml`, the CHANGELOG section header or the
metainfo `<release>` by hand. Configuration: `release.toml`,
`[package.metadata.release]` in `apps/slint-shell/Cargo.toml`
(`vendor/spell-framework` has `release = false`).

## Compatibility gate

Before every release check that nothing breaks existing users:

- `config.json` and keymap files of every released `version` still load
  (fixture tests), and no field, enum value or action id changed meaning;
- schemas in `schemas/` are current (`published_schemas` test);
- CLI commands and the IPC wire format are unchanged or only extended;
- an upgrade keeps `config.json` byte-identical (`run-linux.py --previous`).

See [config-format.md](config-format.md#compatibility-contract).

## CHANGELOG

[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Entries go under
`### Added`, `### Changed`, `### Fixed`, `### Removed`, in English, from the
user's point of view. Internal refactors, tests, and CI are not listed. Behavior
changes of defaults, removed or renamed features, and format version bumps must
be called out explicitly.

## Artifacts

| File | Contents |
| --- | --- |
| `tecloid-<ver>-linux-x86_64.tar.gz` | binary, `install-linux.sh`, GNOME extension + installer, desktop file, metainfo, udev rule, icons, `LICENSE`, `CHANGELOG.md`, `README.md` (`packaging/linux/README.md`) |
| `tecloid_<ver>_amd64.deb` | Debian 12+, Ubuntu 22.04+ |
| `tecloid-<ver>-1.x86_64.rpm` | Fedora, openSUSE |
| `tecloid-<ver>-1-x86_64.pkg.tar.zst` | Arch Linux, EndeavourOS, CachyOS, Manjaro |
| `tecloid-<ver>-vendor.tar.xz` | `cargo vendor` of registry crates for offline builds and GPL sources |
| `SHA256SUMS` | Linux checksums |
| `tecloid-<ver>-windows-x86_64.zip` | portable Windows x64 bundle (`tecloid.exe`, `LICENSE`, `README.md`) |
| `WINDOWS-SHA256SUMS` | Windows checksum |

The Windows ZIP is built in `release.yml` on `windows-latest` via
`package-windows.ps1` and smoke-checked with `check-windows-package.ps1`;
`check-release-artifacts.py --require-windows` makes it mandatory in releases.

`vendor.tar.xz` contains only crates.io dependencies. The path crates
(`vendor/i-slint-core`, `vendor/spell-framework`) are part of the source tree, so
an offline build extracts the tag's source archive and then `vendor.tar.xz` over it.

User documentation is not shipped in packages; it lives on the documentation
site. Packages install the udev rule and `uinput` autoload but never add the user
to group `input`; removal never touches user configuration.

Linux device permissions use logind uaccess for keyboards, mice and touchpads
in the active local session, without adding users to input or requiring a new
login. This grants access to every active local user and does not prevent
keylogging by processes in that session. The input group remains an explicit
fallback for systems without logind and use outside an active local session.

## Building locally

```sh
apps/slint-shell/scripts/release/package-linux.sh   # tar.gz for this machine → target/packages/
apps/slint-shell/scripts/release/release-linux.sh   # all Linux artifacts → target/release-artifacts/ (needs nfpm)
```

Portable Linux artifacts must be built in `ubuntu:22.04` like the workflow:

```sh
apps/slint-shell/scripts/release/release-linux-docker.sh   # → target/release-artifacts/
python3 apps/slint-shell/scripts/release/smoke-linux-docker.py target/release-artifacts/
```

The Ubuntu 22.04 build uses `target/release-container` for its Cargo cache and
build outputs. Keep it separate from host `target/debug` and `target/release`
because they link against the host libraries.

The smoke command accepts any directory of existing release artifacts, including
downloads from GitHub Actions. It uses the same
[`smoke-linux-matrix.json`](../apps/slint-shell/scripts/release/smoke-linux-matrix.json)
and Docker runner as `release.yml`. Both pull the listed image tags for
`linux/amd64` and run the same install, reinstall and remove checks. To
reproduce a single matrix failure, filter by image (and by package pattern for
the two Arch cases).

```sh
python3 apps/slint-shell/scripts/release/smoke-linux-docker.py target/release-artifacts/ --image fedora:latest
```

Windows (x64 MSVC):

```powershell
powershell -NoProfile -File apps/slint-shell/scripts/release/package-windows.ps1
powershell -NoProfile -File apps/slint-shell/scripts/windows/check-windows-package.ps1 -Archive target/release-artifacts-windows/tecloid-<ver>-windows-x86_64.zip -Desktop
```

PNG icons are generated by `apps/slint-shell/scripts/render-icons.sh` from
`assets/icon.svg`.

## release.yml

1. `verify` — calls `ci.yml` for Linux and Windows (fmt, clippy, tests,
   non-Spell build, UI scenarios, MSRV, mapper e2e, cargo-deny, Windows script
   syntax and portable build).
2. `metadata` — tag equals the workspace version; CHANGELOG has
   `## [<ver>] - <date>`; first metainfo `<release>` is this version.
3. `build-linux` (`ubuntu:22.04`) — `release-linux.sh`, `ldd`, lintian, checksums.
   `build-windows` (`windows-latest`) — `package-windows.ps1` and
   `check-windows-package.ps1`. Packaging runs alongside `verify` so one run can
   report failures in both.
4. `rpmlint` checks the RPM. `smoke-matrix` reads the shared matrix and
   `smoke-packages` runs install/reinstall/remove checks in eight containers.
5. `verify-artifacts` — `check-release-artifacts.py --require-vendor --require-windows`.
6. `draft-release` — requires CI and all package checks, verifies checksums,
   attests the build and creates a draft with notes from CHANGELOG. Only this
   job has write permissions.

A manual `workflow_dispatch` builds and checks the selected ref. Only a tag
push validates the dated release metadata and can create a draft.

CI and release builds read the Rust toolchain from `rust-toolchain.toml`.
The separate MSRV job follows `rust-version` in `Cargo.toml`.

## Acceptance results

L3/L4 run locally. Full logs, screenshots and VM runs stay outside Git
(`<vm>/runs/`, `target/test-results/`) and may be deleted once the release is
published or the defect is closed. The durable record is the short summary in
the GitHub release notes; it is not committed to the repository.
