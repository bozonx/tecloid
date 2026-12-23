---
title: Tecloid
layout: landing
description: A native desktop keyboard mapper with layers, macros, 5×3 popup menus, and portable keymaps for Linux (Wayland & X11) and Windows 11.

blocks:
  - type: hero
    id: top
    variant: split
    padding: lg
    glow: true
    eyebrow: Desktop Keyboard Mapper · Linux & Windows 11
    title: 'Tecloid — your keyboard <span class="ln-accent">control deck</span>'
    text: Remap keys and mouse buttons, build layers and macros, and insert any Unicode symbol, emoji, or snippet regardless of your active layout. Configured in a fast native Rust & Slint UI — no hand-written config files required.
    note: GPL-3.0 · KDE Wayland, GNOME Wayland, Cinnamon X11 & Windows 11 · zero network requests
    image:
      src: /media/mascot.webp
      alt: Tecloid mascot — a mechanical keycap hand with dual trackballs
      fit: contain
      width: 563
      height: 642
    actions:
      - text: Download
        link: '#install'
        variant: brand
        icon: fa6-solid:download
      - text: Documentation
        link: /en/doc
        variant: alt
      - text: GitHub
        link: https://github.com/bozonx/tecloid
        variant: ghost
        icon: fa6-brands:github

  - type: features
    id: features
    bg: soft
    align: center
    eyebrow: Capabilities
    title: Everything you need in one native app
    text: System-level input remapping, an approachable visual editor, and built-in daily productivity tools for coding, writing, and desktop control.
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Layers & expressive triggers
        text: Tap, double tap, hold, long hold, chords, retro tap, and per-rule tap/hold timing decisions tailored to your typing rhythm.
      - icon: fa6-solid:language
        title: Layout-independent symbols
        text: Brackets, punctuation, <code>#</code>, <code>|</code>, and any UTF-8 symbol stay on the exact same keys across every language layout — including on Wayland.
      - icon: fa6-solid:pen-nib
        title: IDE-grade editing everywhere
        text: Built-in macros to copy, cut, or replace lines and words in any browser or chat field, plus unified <code>Ctrl+C</code> and <code>Ctrl+V</code> in Linux terminals.
      - icon: fa6-solid:sliders
        title: App, layout & game awareness
        text: Switch keymaps automatically by active application or window title, scope rules to a specific language layout, and step aside in game mode.
      - icon: fa6-solid:desktop
        title: Direct desktop & OS actions
        text: Jump straight to virtual desktop 1–4 or switch directly to your 1st, 2nd, or 3rd input language instead of cycling, alongside window tiling and media controls.
      - icon: fa6-solid:keyboard
        title: Any keyboard or mouse
        text: Works with built-in laptop keyboards, standard full-size boards, split keyboards, and extra mouse buttons or scroll-wheel layer triggers.

  - type: feature-split
    id: spotlight
    align: center
    eyebrow: Closer Look
    title: Three ideas that set Tecloid apart
    text: No compromise between low-level remapping power and everyday visual comfort.
    mediaRatio: '16/10'
    items:
      - badge: Native GUI & Clean JSON
        title: A visual editor instead of fragile config files
        text: Manage your keymap library, rules, layers, and timings in a lightweight Rust and Slint window. Edits to your active keymap apply live to the running mapper, so you can test every key immediately before saving to disk.
        bullets:
          - Real-time rule validation in the UI backed by published, versioned JSON Schemas
          - One portable JSON file delivers the same layer workflow across Linux and Windows 11 — ideal for Git and sharing
          - 21 interface languages, 5 themes (including E-ink and high-contrast), and full keyboard navigation
        image:
          src: /media/feature-editor.svg
          alt: Tap and hold rule cards in the Tecloid editor paired with a clean versioned JSON keymap
          fit: contain
        actions:
          - text: Explore the interface
            link: /en/doc/interface
            variant: alt
          - text: Custom keymap guide
            link: /en/doc/custom-keymap
            variant: ghost
      - badge: 5×3 On-Screen Grids
        title: Emoji, AI prompts, and system actions without memorization
        text: Floating popup grids appear over your current window and insert the chosen symbol, snippet, or command right back where your cursor was. Pick any of the 15 cells with a single left-hand key (<code>Q…B</code>) or a mouse click.
        bullets:
          - Insert frequent replies, boilerplate, and AI agent prompts in two keystrokes
          - Includes a ready-made MarkEmo page — 15 semantic emoji for reviewing Markdown drafts and triaging task lists
          - Keep one consistent system menu (volume, brightness, mic mute, screenshot, clipboard) across OSes and machines
        image:
          src: /media/feature-popups.svg
          alt: Tecloid 5×3 Quick actions snippet grid and MarkEmo semantic emoji popup
          fit: contain
        actions:
          - text: Emoji & phrases
            link: /en/doc/emoji
            variant: alt
          - text: Quick actions
            link: /en/doc/quick-actions
            variant: alt
          - text: MarkEmo method
            link: /en/doc/markemo
            variant: ghost
      - badge: Bundled Ergonomic Keymap
        title: Left Hand Control — full control under your left hand
        text: The bundled Left Hand Control (LHC) keymap places shortcuts, cursor navigation, symbol layers, and 4 virtual desktops under your left hand — so your right hand rests naturally on the mouse until you start typing text.
        bullets:
          - At most two keys per shortcut — no multi-modifier finger gymnastics or leaving the home row
          - 'Leaves letter positions untouched: works seamlessly with touch typing, QWERTY, Dvorak, Colemak, and non-Latin layouts'
          - Completely optional — adopt LHC one layer at a time, or build your own minimal keymap from scratch
        image:
          src: /media/feature-lhc.svg
          alt: Left Hand Control layout diagram showing left-hand control zone and right-hand mouse workflow
          fit: contain
        actions:
          - text: Discover Left Hand Control
            link: /en/doc/lhc
            variant: brand
          - text: Gradual learning plan
            link: /en/doc/lhc-recommendations
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Comparison
    title: How Tecloid compares to other mappers
    text: All essential capabilities in one cohesive app — without custom keyboard firmware or external Wayland typing scripts.
    stickyHead: false
    rowsLabel: Capability
    note: Comparison reflects built-in out-of-the-box features without third-party daemons or helper scripts.
    columns:
      - title: Tecloid
        text: Desktop mapper with GUI
        featured: true
        badge: All-in-one
      - title: Vial / QMK
        text: Keyboard firmware
      - title: KMonad / Kanata
        text: Config-file mappers
    rows:
      - group: Core
        label: Layers, tap-hold, double tap, and macros
        values: [true, true, true]
      - group: Hardware
        label: Built-in laptop keyboards and standard keyboards
        values: [true, false, true]
      - group: Hardware
        label: Mouse buttons and scroll wheel in rules & layers
        values: [true, false, Partial]
      - group: Hardware
        label: Works without OS software (BIOS, any computer)
        values: [false, true, false]
      - group: Workflow & Features
        label: Native graphical editor for rules and layers
        values: [true, true, false]
      - group: Workflow & Features
        label: Arbitrary UTF-8 symbols, emoji, and text snippets
        values: [true, Limited, Via external tools]
      - group: Workflow & Features
        label: Visual 5×3 emoji and quick-action popup menus
        values: [true, false, false]
      - group: Workflow & Features
        label: Active-window, layout, and game-mode conditions
        values: [true, false, Via external tools]
      - group: Workflow & Features
        label: Cross-platform system actions (windows, desktops, volume)
        values: [true, Limited, Via external tools]
      - group: Platforms
        label: Layout-independent punctuation & symbols on Wayland
        values: [true, false, Depends on OS layout]
      - group: Platforms
        label: Shared keymap format across Linux & Windows 11
        values: [true, true, Partial]
      - group: Platforms
        label: macOS support
        values: [Planned, true, true]

  - type: features
    id: security
    variant: bordered
    cols: 3
    align: start
    eyebrow: Security & Architecture
    title: Private and minimal by design
    text: Because a keyboard mapper sits at the input layer, auditability, least privilege, and data safety are core engineering rules in Tecloid.
    items:
      - icon: fa6-solid:shield-halved
        title: Zero network, zero keystroke logs
        text: Fully open source under GPL-3.0. Tecloid makes no network requests, ships no telemetry or plugin loader, and writes no log files — only your settings and keymaps.
      - icon: fa6-solid:microchip
        title: Clean Linux session model
        text: Uses <code>evdev</code>/<code>uinput</code> with <code>logind uaccess</code> permissions scoped to the active local session (no <code>input</code> group required) and native Wayland UTF-8 text delivery (EIS / CommitText).
      - icon: fa6-solid:box-archive
        title: Frozen, versioned config contract
        text: Strict versioned JSON files with automatic backups on migration. Upgrading or uninstalling Tecloid never deletes or overwrites your user keymaps.

  - type: code
    id: install
    bg: soft
    variant: split
    width: default
    eyebrow: Installation
    title: Ready right after install — no reboot needed
    text: The Linux .deb, .rpm, and .pkg.tar.zst packages configure input device permissions automatically. On Windows 11, Tecloid runs as a clean portable executable from a ZIP archive.
    items:
      - label: Debian / Ubuntu / Mint
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Debian 13+, Ubuntu 24.04+, Kubuntu 25.04+, Linux Mint (Cinnamon X11), KDE neon, TUXEDO OS.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Automatically configures /dev/uinput access for your active local session.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
        caption: Tested with openSUSE Tumbleweed and Leap 16 (KDE Plasma 6 and GNOME).
      - label: Arch / Manjaro
        lang: bash
        code: sudo pacman -U ./tecloid-*.pkg.tar.zst
        caption: Arch Linux, EndeavourOS, CachyOS, Manjaro. Automatically configures /dev/uinput access for your active local session.
      - label: Other / .tar.gz
        lang: bash
        code: |
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: "For Bazzite, immutable systems, and other distros: installs into ~/.local without sudo; permissions sets up the udev rule once."
      - label: Windows 11
        lang: text
        code: Extract the ZIP archive from GitHub Releases and run tecloid.exe
        caption: Portable Windows 11 x64 build (uses Microsoft Visual C++ Redistributable v14).
    actions:
      - text: Download on GitHub Releases
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
        icon: fa6-brands:github
      - text: Full installation guide
        link: /en/doc/installation
        variant: alt

  - type: faq
    id: faq
    align: center
    eyebrow: FAQ
    title: Common questions
    exclusive: true
    items:
      - question: Is it safe? Why do antivirus tools sometimes inspect keyboard mappers closely?
        answer: Any keyboard mapper intercepts low-level key events, which naturally attracts extra scrutiny from antivirus tools and Windows SmartScreen. Tecloid is 100% open source under GPL-3.0, makes zero network calls, records no keystroke logs, and has no plugin system — you can audit the repository directly or ask your AI coding agent to verify it.
        open: true
      - question: Do I have to use the Left Hand Control keymap?
        answer: Not at all. Tecloid is a general-purpose keyboard mapper. You can create a blank keymap in seconds, remap just two or three keys, or borrow individual ideas from LHC (such as a dedicated symbol layer or snippet popup).
      - question: Which Linux desktop environments are supported?
        answer: <strong>KDE Plasma 6 on Wayland</strong> (primary target, with direct EIS UTF-8 input on KWin 6.8+), <strong>GNOME 46+ on Wayland</strong> (via the bundled Shell extension), and <strong>Cinnamon on X11</strong> (Linux Mint) are officially tested and supported. Core key remapping via <code>evdev</code>/<code>uinput</code> works across most Linux systems — see the <a href="/en/doc/linux-support">Linux distribution &amp; desktop matrix</a> for details.
      - question: How does Windows 11 support compare, and what about macOS?
        answer: On Windows 11, layers, triggers, macros, Unicode text output, active-window/language rules, and popups all work; remapping applies session-wide across connected keyboards (rather than per-USB device) and does not inject into elevated administrator windows unless Tecloid itself runs elevated. macOS is outside the current release scope and planned for future work.
    actions:
      - text: Getting started guide
        link: /en/doc/getting-started
        variant: alt
      - text: Troubleshooting
        link: /en/doc/troubleshooting
        variant: ghost

  - type: cta
    variant: card
    bg: brand
    surface: soft
    id: cta
    title: Configure your keyboard once — enjoy it everywhere
    text: Download Tecloid, try a symbol layer or popup menu, and shape your own keyboard control deck in minutes.
    note: Free and open source · GPL-3.0-or-later
    actions:
      - text: Get latest release
        link: https://github.com/bozonx/tecloid/releases
      - text: Read the docs
        link: /en/doc
        variant: alt
---
