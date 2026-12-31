---
title: Installation
description: How to download, install, update, and uninstall Tecloid on Linux and Windows.
---
# Installation

Tecloid runs on **Linux** and **Windows** (macOS is not yet supported). Download the build for your system from the [GitHub Releases page](https://github.com/bozonx/tecloid/releases).

Quick jump:

- [Linux](#linux)
- [Windows](#windows)
- [Updating and uninstalling](#update-uninstall)
- [OS support and limitations](./os-support)

## Linux {#linux}

### Package repository (recommended, automatic updates)

For Debian, Ubuntu, Fedora, and openSUSE, install Tecloid from the [Bozonx Packages repository](https://bozonx.github.io/packages) so updates arrive automatically with your regular system upgrades:

```sh
# Debian 12+, Ubuntu 22.04+, Kubuntu, Linux Mint, KDE neon, TUXEDO OS
sudo curl -fsSL https://bozonx.github.io/packages/bozonx.sources -o /etc/apt/sources.list.d/bozonx.sources
sudo apt update && sudo apt install tecloid

# Fedora / RHEL
sudo curl -fsSL https://bozonx.github.io/packages/bozonx.repo -o /etc/yum.repos.d/bozonx.repo
sudo dnf install tecloid

# openSUSE Tumbleweed / Leap 16
sudo rpm --import https://bozonx.github.io/packages/gpg.key
sudo zypper addrepo --refresh https://bozonx.github.io/packages/rpm bozonx
sudo zypper refresh && sudo zypper install tecloid
```

### Manual download

Alternatively, download the package for your distribution from the [releases page](https://github.com/bozonx/tecloid/releases) and install it:

| Distribution | File | Install command |
| --- | --- | --- |
| Debian, Ubuntu, Kubuntu, Linux Mint, KDE neon, TUXEDO OS | `tecloid_*_amd64.deb` | `sudo apt install ./tecloid_*.deb` |
| Fedora | `tecloid-*.x86_64.rpm` | `sudo dnf install ./tecloid-*.rpm` |
| openSUSE | `tecloid-*.x86_64.rpm` | `sudo zypper install ./tecloid-*.rpm` |
| Arch Linux, EndeavourOS, CachyOS, Manjaro | `tecloid-*.pkg.tar.zst` | `sudo pacman -U ./tecloid-*.pkg.tar.zst` |
| Bazzite, Fedora Silverblue / Kinoite, and others | `tecloid-*-linux-x86_64.tar.gz` | See [Installing from the archive](#archive) |

The `.deb`, `.rpm`, and `.pkg.tar.zst` packages automatically configure input device permissions — no reboot is required.

For [GNOME](#gnome), as well as for [X11](#x11) when installing from the archive or `.pkg.tar.zst`, an extra setup step is needed — see below.

For the list of tested distributions and desktop environments, see [OS Support and Limitations](./os-support).

### Installing from the archive (.tar.gz) {#archive}

Extract `tecloid-*-linux-x86_64.tar.gz` and run from the extracted folder:

```sh
./install-linux.sh
```

This installs Tecloid into `~/.local` without `sudo`. To grant access to `/dev/uinput`, run once:

```sh
./install-linux.sh permissions
```

The command asks for your root password, installs a udev rule for the active local session, and configures the `uinput` module to load. No reboot is required.

Make sure desktop portals are installed (most systems already have them): `xdg-desktop-portal`, plus `xdg-desktop-portal-kde` (for KDE Plasma) or `xdg-desktop-portal-gnome` (for GNOME).

### Extra step for GNOME {#gnome}

On GNOME, Tecloid uses a GNOME Shell extension to read the active window and keyboard layout and run system actions.

**When installing from a package (`.deb`, `.rpm`, `.pkg.tar.zst`)**, the extension is installed system-wide automatically (`/usr/share/gnome-shell/extensions/tecloid@bozonx.dev`) and updated with the package:

1. Log out and log back in
2. Enable the extension: `gnome-extensions enable tecloid@bozonx.dev` (or via the **Extensions** app)

**When installing from the archive (`.tar.gz`)**, install the extension manually:

1. Run `./install-gnome-extension.sh` from the extracted archive
2. Log out and log back in
3. Enable the extension: `gnome-extensions enable tecloid@bozonx.dev`

When updating from an archive to a release that updates the extension, re-run step 1 and log out and back in. To remove the archive-installed extension, run the same script with `uninstall`.

#### Tecloid icon in the GNOME top bar {#gnome-tray-icon}

In GNOME, Tecloid's tray icon and menu are shown by a separate extension, **AppIndicator and KStatusNotifierItem Support**. It is not installed automatically with Tecloid; if it's already installed and enabled, you're all set.

To install it:

- **Debian and Ubuntu** — `sudo apt install gnome-shell-extension-appindicator`
- **Fedora** — `sudo dnf install gnome-shell-extension-appindicator`
- **In a browser** — open the [AppIndicator page on GNOME Extensions](https://extensions.gnome.org/extension/615/appindicator-support/) and turn the toggle on

If you installed it via a package manager, enable it in the **Extensions** app (if it doesn't appear yet, log out of GNOME and log back in).

### Extra step for X11 {#x11}

When installing from `.deb` or `.rpm`, `xdotool` is pulled in automatically. If you installed from `.pkg.tar.zst` or the `.tar.gz` archive and want to type text (`text:`) in an X11 session, install `xdotool` manually:

- **Debian, Ubuntu, Linux Mint** — `sudo apt install xdotool`
- **Fedora** — `sudo dnf install xdotool`
- **Arch Linux, EndeavourOS, Manjaro** — `sudo pacman -S xdotool`

## Windows {#windows}

Download the portable `tecloid-*-windows-x86_64.zip` archive from the [releases page](https://github.com/bozonx/tecloid/releases), extract it to any folder, and run `tecloid.exe`.

What to keep in mind on first launch:

- **Visual C++ Redistributable:** requires [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) (x64). Most computers already have it; if you see a missing `VCRUNTIME140.dll` error, install it.
- **Windows SmartScreen:** the executable is unsigned, so SmartScreen may show a warning. Click **[More info]** → **[Run anyway]** after confirming you downloaded the archive from the official Tecloid releases page.

For platform details and limitations on Windows, see [OS Support and Limitations](./os-support#windows-limitations).

## Updating and uninstalling {#update-uninstall}

- **Linux (`.deb`, `.rpm`, `.pkg.tar.zst`):** update and uninstall using your regular package manager. If you installed from the package repository, new releases arrive automatically with `sudo apt upgrade`, `sudo dnf upgrade`, or `sudo zypper update`.
- **Linux (`.tar.gz`):** to update, quit Tecloid and run `./install-linux.sh` from the new release archive. To uninstall, run:

```sh
~/.local/lib/dev.bozonx.tecloid/install-linux.sh remove-permissions   # optional
~/.local/lib/dev.bozonx.tecloid/install-linux.sh uninstall
```

- **Windows:** to update, replace the files from the new ZIP archive; to uninstall, simply delete the folder containing `tecloid.exe`.

::: info ℹ️
Your settings and keymaps are preserved when you update or uninstall Tecloid.
:::

Next: follow the [Getting Started](./getting-started) guide.

If you prefer to build Tecloid from source, see [docs/development.md](https://github.com/bozonx/tecloid/blob/main/docs/development.md) in the repository.
