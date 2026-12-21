---
title: Tecloid
layout: landing
description: A desktop keyboard mapper with layers, macros, popup menus, and cross-platform keymaps for Linux and Windows.

blocks:
  - type: hero
    variant: centered
    padding: lg
    glow: true
    eyebrow: Desktop Keyboard Mapper · Linux & Windows
    title: 'Tecloid — your keyboard <span class="ln-accent">control deck</span>'
    text: Remap keys, build layers and macros, type any Unicode symbol, emoji, or snippet. Works with regular keyboards and mice, configures in a native UI, and travels with you across operating systems.
    note: Open source (GPL-3.0) · zero network requests, no telemetry, no keystroke logging
    actions:
      - text: Download
        link: /en/doc/installation
        variant: brand
      - text: Documentation
        link: /en/doc
        variant: alt
      - text: GitHub
        link: https://github.com/bozonx/tecloid
        variant: ghost
        icon: fa6-brands:github

  - type: stats
    bg: inverse
    cols: 4
    items:
      - value: '0'
        label: Network requests
        text: no telemetry or keystroke logs
      - value: Linux + Win
        label: Platforms
        text: KDE, GNOME, Cinnamon & Windows 11
      - value: '21 / 5'
        label: Languages & themes
        text: including E-ink and high-contrast
      - value: Rust + Slint
        label: Native stack
        text: fast UI and low input latency

  - type: features
    id: features
    align: center
    eyebrow: Capabilities
    title: Everything you need for keyboard mastery
    text: Tecloid combines the power of a system-level mapper, the comfort of a native GUI, and daily productivity tools in one app.
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Layers & flexible triggers
        text: Tap, double tap, hold, long hold, chords, retro tap, and configurable tap/hold decision timing.
      - icon: fa6-solid:language
        title: Layout-independent symbols
        text: Punctuation, brackets, and symbols stay on the exact same keys across every keyboard layout — including on Wayland.
      - icon: fa6-solid:bolt
        title: Emoji & quick action popups
        text: Visual grids for picking emoji, symbols, text snippets, and system actions with your keyboard or mouse.
      - icon: fa6-solid:sliders
        title: Context-aware rules
        text: Switch keymaps and rules automatically by active app, window title, keyboard layout, and game mode.
      - icon: fa6-solid:keyboard
        title: Built-in text editing macros
        text: Copy, cut, or replace lines and words in any editor or browser field, plus consistent Ctrl+C and Ctrl+V in Linux terminals.
      - icon: fa6-solid:file-code
        title: Cross-platform JSON keymaps
        text: One keymap file gives you the exact same workflow on Linux and Windows, on both laptops and desktops.

  - type: tabs
    id: highlights
    bg: soft
    variant: side
    align: center
    eyebrow: Core Ideas
    title: More than a key remapper
    text: Tecloid is built both as a universal mapper and as a platform for rethinking how you control your computer from the keyboard.
    items:
      - label: Left Hand Control
        icon: fa6-solid:hand
        badge: Signature Keymap
        title: Full control under your left hand
        text: The bundled Left Hand Control (LHC) keymap moves shortcuts, editing layers, symbols, and virtual desktop controls to the left side of the keyboard so your right hand stays on the mouse until you type.
        bullets:
          - At most two keys per shortcut — no awkward multi-key finger stretches
          - Compatible with touch typing, Dvorak, Colemak, and any language layout
          - Gentle learning curve — adopt it gradually, one layer at a time
        actions:
          - text: Explore Left Hand Control
            link: /en/doc/lhc
            variant: brand
          - text: Learning plan
            link: /en/doc/lhc-recommendations
            variant: alt
      - label: Popups & MarkEmo
        icon: fa6-solid:face-smile
        badge: Visual Menus
        title: Emoji, snippets, and actions without memorizing shortcuts
        text: Tecloid popups appear over your active window and insert the chosen symbol, snippet, or action right back where your cursor was. Pick items with left-hand keys or a click.
        bullets:
          - Insert frequent phrases and AI prompts in a couple of keystrokes
          - Ready-made page for MarkEmo — 15 semantic emoji for reviewing drafts and managing task lists
          - One consistent system menu (volume, brightness, mic mute, clipboard) across operating systems
        actions:
          - text: Emoji menu
            link: /en/doc/emoji
            variant: alt
          - text: MarkEmo method
            link: /en/doc/markemo
            variant: alt
          - text: Quick actions
            link: /en/doc/quick-actions
            variant: ghost
      - label: Native UI & JSON
        icon: fa6-solid:cubes
        badge: Visual & Portable
        title: A native editor instead of hand-editing config files
        text: Configure your keymap library, layers, rules, and timing in a lightweight Rust and Slint app while keeping every keymap in a clean, versioned JSON format.
        bullets:
          - Built-in rule validation and published JSON Schemas
          - 21 interface languages and 5 themes, including E-ink and high-contrast
          - Easy to track in Git and share standardized keymaps with others
        actions:
          - text: App interface
            link: /en/doc/interface
            variant: alt
          - text: Build custom keymaps
            link: /en/doc/custom-keymap
            variant: ghost

  - type: tabs
    id: scenarios
    variant: top
    align: center
    eyebrow: Use Cases
    title: How people use Tecloid every day
    items:
      - label: Coding & terminal
        icon: fa6-solid:terminal
        title: Brackets, navigation, and conflict-free terminals
        text: Programming symbols and cursor navigation stay on the home row no matter which language layout is active.
        bullets:
          - Opening and closing brackets, <code>#</code>, <code>|</code>, <code>&amp;</code>, and digits on dedicated layers
          - Vim-style cursor movement and built-in line-editing macros everywhere
          - Unified copy and paste in Linux terminals via <code>sys:paste</code> without <code>Ctrl+Shift+V</code>
        actions:
          - text: Action reference
            link: /en/doc/action-reference
            variant: alt
      - label: Writing & notes
        icon: fa6-solid:pen-nib
        title: IDE-grade text editing in every input field
        text: Built-in text macros work in browsers, messengers, and Markdown notes just as smoothly as in a code editor.
        bullets:
          - Cut, copy, or replace text to the left or right of the cursor in a single keystroke
          - Layout-conditional rules for typography and accented characters per language
          - Instant text snippets and MarkEmo semantic markers for editing drafts
        actions:
          - text: Text snippets
            link: /en/doc/snippets
            variant: alt
      - label: Desktop control
        icon: fa6-solid:desktop
        title: Modern OS features one keystroke away
        text: Virtual desktops, window tiling, and direct input-language switching become effortless daily habits.
        bullets:
          - Jump straight to a specific virtual desktop or move the active window across desktops
          - Switch directly to your 1st, 2nd, or 3rd keyboard layout instead of cycling
          - Control volume, brightness, microphone mute, screenshots, and clipboard history
        actions:
          - text: Linux distribution support
            link: /en/doc/linux-support
            variant: alt
      - label: Apps & gaming
        icon: fa6-solid:gamepad
        title: Tailored rules for every application
        text: Tecloid watches the active window and switches keymaps automatically — or steps aside when you launch a game.
        bullets:
          - Automatic keymap selection by application name and window title
          - Move awkward IDE, DAW, or graphics-editor shortcuts under your left hand
          - Experimental game mode detection (Steam, Lutris, Heroic, GameMode, fullscreen)
        actions:
          - text: Keymaps
            link: /en/doc/keymaps
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Comparison
    title: How Tecloid compares to other mappers
    text: All essential capabilities in one app — without programmable keyboard hardware or Wayland symbol workarounds.
    rowsLabel: Capability
    note: Comparison reflects out-of-the-box capabilities of each tool.
    columns:
      - title: Tecloid
        text: Universal mapper with GUI
        featured: true
        badge: All-in-one
      - title: Vial / QMK
        text: Keyboard firmware
      - title: KMonad / Kanata
        text: Config-file mappers
    rows:
      - group: Hardware
        label: Standard and laptop keyboards
        values: [true, false, true]
      - group: Hardware
        label: Mouse buttons and extra devices
        values: [true, false, Partial]
      - group: Capabilities
        label: Graphical configuration interface
        values: [true, true, false]
      - group: Capabilities
        label: Arbitrary Unicode symbols and emoji
        values: [true, false, Via external tools]
      - group: Capabilities
        label: Visual emoji and quick-action popups
        values: [true, false, false]
      - group: Capabilities
        label: Active-window and layout-conditional rules
        values: [true, false, false]
      - group: Platforms
        label: Layout-independent symbols on Wayland
        values: [true, false, Punctuation issues]
      - group: Platforms
        label: Cross-platform keymaps (Linux + Windows)
        values: [true, true, Partial]

  - type: bento
    id: security
    align: center
    eyebrow: Security & Architecture
    title: Private by design
    text: Keyboard mappers operate at a low level of input, so transparency and minimal privileges are core principles of Tecloid.
    cols: 3
    items:
      - icon: fa6-solid:shield-halved
        title: Zero network requests, zero keystroke logs
        text: Open source under GPL-3.0. Tecloid has no telemetry, no built-in AI, no plugin system, and no log files — it only reads and writes your config and keymap files.
        span: 2
      - icon: fa6-solid:microchip
        title: Native Linux integration
        text: Uses evdev/uinput, logind uaccess permissions without the input group, and native layer-shell popups on Wayland.
      - icon: fa6-solid:box-archive
        title: Stable, versioned format
        text: Strict versioned JSON configs with automatic migration backups. Upgrading or uninstalling never deletes your keymaps.
      - icon: fa6-solid:keyboard
        title: Any keyboard or mouse
        text: Works with laptop keyboards, standard full-size boards, split keyboards, and extra mouse buttons alike.
        span: 2

  - type: code
    id: install
    bg: soft
    align: center
    eyebrow: Installation
    title: Ready-to-install packages for Linux and Windows
    text: The .deb and .rpm packages configure input device permissions automatically — everything works right after install with no reboot.
    items:
      - label: Debian / Ubuntu / Mint
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Works on Debian, Ubuntu, Kubuntu, Linux Mint, Pop!_OS, KDE neon, and derivatives.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Configures /dev/uinput access automatically.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
      - label: Arch / tarball
        lang: bash
        code: |
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: Installs into ~/.local without sudo; permissions adds the udev rule once.
      - label: Windows
        lang: text
        code: Extract the ZIP archive from GitHub Releases and run tecloid.exe
        caption: Portable Windows 11 build (requires Visual C++ Redistributable v14 x64).
    actions:
      - text: Download latest release
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
      - text: Full installation guide
        link: /en/doc/installation
        variant: alt

  - type: steps
    id: start
    align: center
    eyebrow: Quick Start
    title: Up and running in 5 minutes
    variant: row
    items:
      - title: Install Tecloid
        text: Grab the package for your Linux distro or the portable ZIP archive for Windows.
      - title: Pick a keymap
        text: Enable the bundled Left Hand Control keymap or create your own in the editor.
      - title: Start small
        text: Try a few actions first — like the symbol layer, quick copy/paste, or the emoji menu.
      - title: Make it yours
        text: Add snippets, quick actions, and automatic keymap switching for your favorite apps.

  - type: collection
    id: docs
    bg: soft
    align: center
    eyebrow: Documentation
    title: Where to read next
    cols: 4
    items:
      - title: Getting started
        text: First launch, device selection, and verifying your layers.
        tags: [Guide]
        link: /en/doc/getting-started
        linkText: Open
      - title: Left Hand Control
        text: Full walkthrough of every layer and principle in the signature keymap.
        tags: [Method]
        link: /en/doc/lhc
        linkText: Explore
      - title: MarkEmo method
        text: 15 semantic emoji for reviewing drafts and managing task lists.
        tags: [Writing, Tasks]
        link: /en/doc/markemo
        linkText: Read
      - title: Linux support
        text: Tested distributions, Wayland, X11, and desktop environment matrix.
        tags: [Linux]
        link: /en/doc/linux-support
        linkText: View

  - type: faq
    id: faq
    align: center
    eyebrow: FAQ
    title: Frequently asked questions
    exclusive: true
    items:
      - question: Is it safe? Why do antivirus tools sometimes flag keyboard mappers?
        answer: Every keyboard mapper intercepts keyboard input, so security software may scrutinize it more closely. Tecloid is fully open source on GitHub, makes zero network requests, keeps no keystroke logs, and has no plugin system — you can verify all of this directly in the repository.
        open: true
      - question: Do I have to learn Left Hand Control?
        answer: No. Tecloid is a general-purpose keyboard mapper. You can build a keymap from scratch, remap just a few keys, or adopt individual LHC layers at your own pace.
      - question: Which Linux desktops are supported?
        answer: <strong>KDE Plasma 6 on Wayland</strong>, <strong>GNOME on Wayland</strong> (with the bundled Shell extension), and <strong>Cinnamon on X11</strong> (Linux Mint) are tested and supported, along with other X11 desktops. See the full matrix on the <a href="/en/doc/linux-support">Linux distribution support</a> page.
      - question: What about macOS?
        answer: Not yet — the current release supports Linux and Windows 11. macOS support is planned for the future.
      - question: Will upgrading or uninstalling delete my keymaps?
        answer: No. Config and keymap formats are versioned, and upgrading or uninstalling Tecloid never removes your user settings or keymaps.
    actions:
      - text: Troubleshooting
        link: /en/doc/troubleshooting
        variant: alt
      - text: Browse all docs
        link: /en/doc
        variant: ghost

  - type: cta
    variant: banner
    bg: brand
    title: Configure your keyboard once — use it everywhere
    text: Install Tecloid, try the built-in layers, and build your own keyboard control deck.
    note: Free and open source · GPL-3.0-or-later
    actions:
      - text: Install Tecloid
        link: /en/doc/installation
      - text: Read the docs
        link: /en/doc
        variant: alt
---
