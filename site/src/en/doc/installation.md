---
title: Installation and OS Support
description: How to install, run, update, and uninstall Tecloid on Linux and Windows.
---
# Installation and OS Support

Tecloid supports **Linux** (with popular desktop environments) and **Windows**. macOS is not yet supported.

Download installers from the [releases page](https://github.com/bozonx/tecloid/releases).

## Linux

For the full list of tested distributions and desktop environments, see [Linux Distribution Support](./linux-support).

### Choose an installation method for your distribution

| Distribution | File | How to install |
| --- | --- | --- |
| Debian, Ubuntu, Kubuntu, Linux Mint, Pop!\_OS, Zorin OS, Elementary OS, KDE neon, MX Linux, TUXEDO OS | `.deb` | `sudo apt install ./tecloid_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./tecloid-*.rpm` |
| openSUSE | `.rpm` | `sudo zypper install ./tecloid-*.rpm` |
| Arch Linux, EndeavourOS, CachyOS, Manjaro | `.pkg.tar.zst` | `sudo pacman -U ./tecloid-*.pkg.tar.zst` |
| Bazzite, Fedora Silverblue / Kinoite, and other distributions | `.tar.gz` | See [Installing from the archive](#install-from-archive) |

::: info ℹ️ Ready to use after package installation
The `.deb`, `.rpm`, and `.pkg.tar.zst` packages automatically set up device permissions for remapping during installation, so everything works right away without rebooting.

If you're on GNOME and don't see the Tecloid tray icon after installing the package, install or enable AppIndicator. See [Tecloid icon in the GNOME top bar](#gnome-tray-icon).
:::

### Installing from the archive (.tar.gz) {#install-from-archive}

Extract the archive and run this script from the extracted folder:

```sh
./install-linux.sh
```

This installs Tecloid into `~/.local` without `sudo`.

To grant access to input devices under `/dev/uinput`, run once:

```sh
./install-linux.sh permissions
```

The command will ask for your root password, install a udev rule for the active local session, and configure the `uinput` module to load. No reboot is required.

Make sure these dependencies are installed (most systems already have them):

- `xdg-desktop-portal` — required on all desktop environments
- For KDE Plasma — `xdg-desktop-portal-kde`
- For GNOME — `xdg-desktop-portal-gnome`

#### GNOME

On GNOME (whether installed from a package or the archive), install the Tecloid Shell extension so it can read the active window and keyboard layout and run system actions:

1. Run `/usr/share/tecloid/install-gnome-extension.sh` (for `.deb`, `.rpm`, `.pkg.tar.zst`) or `./install-gnome-extension.sh` (from the extracted `.tar.gz` archive)
2. Log out and log back in
3. Enable the extension: `gnome-extensions enable tecloid@bozonx.dev`

When updating Tecloid to a release that updates the extension, re-run step 1 and log out and back in. To remove the extension, run the same script with `uninstall`.

##### Tecloid icon in the GNOME top bar {#gnome-tray-icon}

In GNOME, Tecloid's tray icon and menu are displayed by a separate extension, **AppIndicator and KStatusNotifierItem Support**. Installing Tecloid from `.deb`, `.rpm`, `.pkg.tar.zst`, or the archive does not install AppIndicator automatically. If it's already installed and enabled, you're all set.

To install it:

- **Debian and Ubuntu** — `sudo apt install gnome-shell-extension-appindicator`
- **Fedora** — `sudo dnf install gnome-shell-extension-appindicator`
- **In a browser** — open the [AppIndicator page on GNOME Extensions](https://extensions.gnome.org/extension/615/appindicator-support/) and flip the toggle on the page

If you installed it via a package manager, enable it in the **Extensions** app. If AppIndicator doesn't appear in the list yet, log out of GNOME and log back in.

#### X11

When installing from `.deb` or `.rpm`, `xdotool` is pulled in automatically as a recommended dependency. If you installed from `.pkg.tar.zst` or the `.tar.gz` archive and want to type text (`text:`) in an X11 session, install `xdotool` manually:

- **Debian, Ubuntu, Linux Mint** — `sudo apt install xdotool`
- **Fedora** — `sudo dnf install xdotool`
- **Arch Linux, EndeavourOS, Manjaro** — `sudo pacman -S xdotool`

Active window conditions (including title and fullscreen state) and the "Turn off screen" action work directly through X11 with no extra tools required.

### Updating and uninstalling

Update and uninstall `.deb`, `.rpm`, and `.pkg.tar.zst` packages using your regular package manager.

To update a Tecloid installation from the archive, quit the app and run `install-linux.sh` from the extracted folder of the new release.

To uninstall an archive installation, run:

```sh
~/.local/lib/dev.bozonx.tecloid/install-linux.sh remove-permissions   # optional
~/.local/lib/dev.bozonx.tecloid/install-linux.sh uninstall
```

::: info ℹ️
Your settings and keymaps are kept when you update or uninstall Tecloid.
:::

## Windows

### Installation

Download the ZIP archive, extract it to any folder, and run `tecloid.exe`.

Requirements:

- [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) (x64). Most computers already have it installed alongside other apps. If you get an error about a missing `VCRUNTIME140.dll`, install it
- The executable is unsigned, so Windows SmartScreen may show a warning on first launch. Click [More info], then [Run anyway]. Just make sure you downloaded the file from a trusted source — the official Tecloid releases page

### Windows limitations {#windows-limitations}

- Individual keyboards and mice can't be selected separately — remappings apply to all keyboards and mice at once
- Remappings don't work on the sign-in or lock screens, the `Ctrl+Alt+Del` screen, or User Account Control (UAC) prompts on the secure desktop. When Tecloid isn't running as administrator, Windows blocks it from sending remapped keys and text to elevated apps
- Tecloid passes through keyboard and mouse events that Windows marks as programmatically generated (including input from automation tools) without remapping them
- You can switch to the next or previous virtual desktop, but Windows doesn't let you jump to a specific virtual desktop or move an app between virtual desktops
