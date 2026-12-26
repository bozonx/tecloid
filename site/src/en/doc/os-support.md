---
title: OS Support and Limitations
description: Tecloid support across Linux distributions, Wayland and X11 desktop environments, and known limitations on Linux and Windows.
---
# OS Support and Limitations

Tecloid supports **Linux** (Wayland and X11) and **Windows**. macOS is not yet supported.

## Linux distribution and desktop environment support

On Linux, what matters most isn't the distribution itself — it's the desktop environment and display server (Wayland or X11).

Because Linux distributions ship with many different desktop environments and system quirks, it's hard to test every single combination. Even if yours isn't listed as tested, Tecloid may still run fine: basic key remapping (via `evdev` and `uinput`) generally works on any Linux distro. However, typing UTF characters/emoji/text (the trickiest part), active window detection, and a few minor features may work poorly or not at all.

### Legend

- ✅ **Tested.** Every feature has been verified with automated and manual tests
- 🟢 **Should work.** Not tested directly, but uses a tested desktop environment and a similar system stack, so full functionality is expected
- ❌ **Not supported.** Not officially supported — either the distribution/desktop environment hasn't been tested by the developers, or there are known incompatibilities (see table notes)

### Distributions

The table below lists popular Linux distributions and the desktop environments they ship with. If you run a different desktop environment on one of these distros, check the desktop environments table [below](#linux-desktop-environments).

| Distribution | Desktop | Support | Notes |
| --- | --- | --- | --- |
| Arch Linux | GNOME | 🟢 | |
| Arch Linux | KDE Plasma 6 | 🟢 | |
| Bazzite | KDE Plasma 6 | 🟢 | Archive install recommended |
| Bazzite | GNOME | 🟢 | Archive install recommended |
| CachyOS | KDE Plasma 6 | 🟢 | |
| CachyOS | GNOME | 🟢 | |
| Debian | GNOME | 🟢 | Requires GNOME Shell 46+ (Debian 13 and newer) |
| Debian | KDE Plasma 6 | ✅ | Debian 13 and newer |
| Elementary OS | Pantheon | ❌ | |
| EndeavourOS | Cinnamon (X11) | 🟢 | X11 session only |
| EndeavourOS | GNOME | 🟢 | |
| EndeavourOS | KDE Plasma 6 | 🟢 | |
| Fedora | GNOME | 🟢 | |
| Fedora | Cinnamon (X11) | 🟢 | Fedora Cinnamon Spin, X11 session only |
| Fedora | KDE Plasma 6 | ✅ | |
| Fedora Kinoite | KDE Plasma 6 | 🟢 | Archive install recommended |
| Fedora Silverblue | GNOME | 🟢 | Archive install recommended |
| KDE neon | KDE Plasma 6 | 🟢 | |
| Kubuntu | KDE Plasma 6 | 🟢 | 25.04 and newer |
| Linux Mint | Cinnamon (X11) | ✅ | |
| Linux Mint | MATE (X11) | ❌ | |
| Linux Mint | XFCE (X11) | ❌ | |
| Manjaro | GNOME | 🟢 | |
| Manjaro | KDE Plasma 6 | ✅ | |
| Manjaro | XFCE (X11) | ❌ | |
| MX Linux | XFCE (X11) | ❌ | Uses SysVinit by default (no systemd) |
| MX Linux | Fluxbox (X11) | ❌ | |
| MX Linux | KDE Plasma 6 | ❌ | Uses SysVinit by default (no systemd) |
| NixOS | Any | ❌ | Non-FHS paths and declarative udev; no Nix package and the archive installer doesn't work |
| openSUSE Leap 16 | GNOME | 🟢 | |
| openSUSE Leap 16 | KDE Plasma 6 | 🟢 | |
| openSUSE Tumbleweed | GNOME | 🟢 | |
| openSUSE Tumbleweed | KDE Plasma 6 | 🟢 | |
| Pop!\_OS | COSMIC | ❌ | |
| SteamOS (Steam Deck) | KDE Plasma 6 | 🟢 | Wayland session only; Desktop Mode defaults to X11 |
| TUXEDO OS | KDE Plasma 6 | 🟢 | |
| Ubuntu | GNOME | ✅ | Requires GNOME Shell 46+ (Ubuntu 24.04 and newer) |
| Zorin OS | GNOME | ❌ | Heavily modified/outdated GNOME; Zorin OS Lite uses XFCE |

### Desktop environments {#linux-desktop-environments}

The best-tested setups are **KDE Plasma 6** on Wayland (starting with KWin 6.8.0, which adds direct UTF‑8 input via EIS), **GNOME** on Wayland (version 46+, where text input uses `CommitText`), and **Cinnamon** on X11.

| Desktop | Session | Support | Notes |
| --- | --- | --- | --- |
| Budgie | Wayland | ❌ | Experimental session |
| Budgie | X11 | ❌ | |
| Cinnamon | Wayland | ❌ | Experimental session |
| Cinnamon | X11 | ✅ | |
| COSMIC | Wayland | ❌ | |
| Deepin (DDE) | Wayland | ❌ | Experimental session (Treeland) |
| Deepin (DDE) | X11 | ❌ | |
| GNOME | Wayland | ✅ | |
| Hyprland | Wayland | ❌ | |
| i3 | X11 | ❌ | |
| KDE Plasma 5 | Wayland | 🟢 | Outdated version (e.g., Kubuntu 24.04 and Debian 12) |
| KDE Plasma 5 | X11 | 🟢 | Outdated version (e.g., Kubuntu 24.04 and Debian 12) |
| KDE Plasma 6 | Wayland | ✅ | Best experience with direct UTF‑8 input via EIS starting with KWin 6.8.0 |
| KDE Plasma 6 | X11 | 🟢 | Likely works without issues |
| LXQt | Wayland | ❌ | Experimental session |
| LXQt | X11 | ❌ | |
| MATE | Wayland | ❌ | Experimental session (Wayfire) |
| MATE | X11 | ❌ | |
| Niri | Wayland | ❌ | |
| Openbox / Fluxbox / IceWM | X11 | ❌ | |
| Pantheon | Wayland | ❌ | |
| Pantheon | X11 | ❌ | |
| Sway | Wayland | ❌ | |
| XFCE | Wayland | ❌ | Experimental session |
| XFCE | X11 | ❌ | |

## Known limitations {#known-limitations}

### Permissions for typing text and emoji on Wayland

When typing text or emoji through the portal input method, the Remote Desktop portal asks for permission to control the keyboard. If the chosen method also uses the portal for clipboard access, it will ask for clipboard permission too. Typing via `CommitText` on GNOME and `xdotool` on X11 works without these prompts.

### KDE Plasma 6 (Wayland)

- Direct UTF-8 input via EIS requires KWin 6.8 or newer with EIS support and a compatible Remote Desktop portal. On older KWin versions, choose **libei + clipboard** under **Typing method** in the mapper settings: short single-line phrases using characters from the current layout are typed by simulating key presses, while longer text is pasted through the clipboard, which introduces slight delays

### GNOME (Wayland)

- Unavailable actions: "Show desktop" and tiling a window to the top or bottom edge of the screen. For left (`sys:tileWindowLeft`) and right (`sys:tileWindowRight`) tiling, Tecloid sends `Super+←` and `Super+→`; for activating taskbar items 1–9, it sends `Super+1…9`. If you rebind those shortcuts in GNOME Settings, the corresponding actions may stop working
- "Show clipboard history" (`sys:showClipboardHistory`) sends `Super+V`. By default, GNOME binds that shortcut to the notification list. To open clipboard history instead, unbind it in GNOME Settings and assign it to a third-party clipboard manager
- Direct typing via `CommitText` only works in Wayland apps. For XWayland apps, pick another available typing method

### Cinnamon (X11)

- System actions for moving a window to the next or previous monitor aren't available in Tecloid
- Activating taskbar items by number isn't available
- For window edge tiling, Tecloid sends `Super+←`, `Super+→`, `Super+↑`, and `Super+↓`. If you change these bindings in Cinnamon, the corresponding Tecloid actions may stop working
- "Show clipboard history" (`sys:showClipboardHistory`) sends `Super+V`. To open clipboard history with this shortcut, assign it in a third-party clipboard manager
- When typing via `xdotool`, Tecloid adds a 100 ms interval between characters whenever the text contains at least one non-ASCII character. On long strings, the delay can be noticeable
- XKB supports up to four keyboard layouts in an X11 session
- Typing text (`text:`) in an X11 session requires `xdotool` (`.deb` and `.rpm` packages pull it in automatically; archive installs need it manually — see [X11 Setup](./installation#x11)). Active window conditions (including title and fullscreen state) and the "Turn off screen" action work directly through X11 with no extra tools

### Windows {#windows-limitations}

- Individual keyboards and mice can't be selected separately — remappings apply to all keyboards and mice at once
- Remappings don't work on the sign-in or lock screens, the `Ctrl+Alt+Del` screen, or User Account Control (UAC) prompts on the secure desktop. When Tecloid isn't running as administrator, Windows blocks it from sending remapped keys and text to elevated apps
- Tecloid passes through keyboard and mouse events that Windows marks as programmatically generated (including input from automation tools) without remapping them
- You can switch to the next or previous virtual desktop, but Windows doesn't let you jump to a specific virtual desktop or move an app between virtual desktops
- Tiling a window to the top or bottom edge (`sys:tileWindowTop`, `sys:tileWindowBottom`) isn't available on Windows

If you run into an unlisted issue, please [open an issue](https://github.com/bozonx/tecloid/issues).
