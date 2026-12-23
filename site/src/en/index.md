---
title: Tecloid — GUI Keyboard & Mouse Remapper for Linux & Windows
titleTemplate: false
layout: landing
description: A keyboard mapper with layers, macros, popup action and emoji menus, a convenient user interface, and cross-platform keymaps.

blocks:
  - type: hero
    id: top
    variant: split
    padding: lg
    glow: true
    eyebrow: Keyboard Mapper · Linux & Windows
    title: 'Tecloid — a keyboard <span class="ln-accent">control deck</span> for your computer'
    text: Remap keys on keyboards, mice, and other input devices, build layers and macros, and type UTF symbols, emoji, and snippets regardless of your keyboard layout. Remap your application shortcuts and create powerful cross-platform keymaps in a convenient user interface.
    note: GPL-3.0 · KDE Wayland, GNOME Wayland, Cinnamon X11 & Windows 11 · Written in Rust and Slint.
    image:
      src: /media/mascot.webp
      alt: Tecloid mascot — a keyboard hand with keycaps and trackballs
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
    title: More than just a mapper
    text: Powerful capabilities to boost your computer productivity and plenty of room to experiment
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Layers and triggers
        text: Single and double tap handling, layer activation by holding a key or chord, any key combinations, and fine-grained tuning for individual rules
      - icon: fa6-solid:language
        title: Insert any symbols and text
        text: Bind shortcuts to insert symbols that are not even on your language layout. Insert emoji and text snippets from a visual popup menu
      - icon: fa6-solid:pen-nib
        title: Advanced text editor in any text field
        text: Built-in text-editing macros turn even the simplest text editor or an ordinary browser text field into an advanced editor, and unified <code>Ctrl+C</code> and <code>Ctrl+V</code> work the same way in Linux terminals too.
      - icon: fa6-solid:sliders
        title: Separate rules for different languages
        text: Scope rules so they only trigger when a specific language layout is active. For example, replace the straight apostrophe in English QWERTY with a typographic <code>’</code>
      - icon: fa6-solid:desktop
        title: Cross-platform system actions
        text: Many system functions are wrapped into cross-platform actions — switching virtual desktops, controlling volume, screen brightness, and more. No need to maintain a separate keymap for each OS
      - icon: fa6-solid:keyboard
        title: Any keyboards and mouse buttons
        text: Tecloid works with built-in laptop keyboards, traditional and split keyboards, macropads, and extra mouse buttons

  - type: feature-split
    id: spotlight
    align: center
    eyebrow: In Detail
    title: Three ideas that set Tecloid apart
    text: Tecloid is a complete rethinking of what a keyboard mapper is for, with extra capabilities that take working at a computer to the next level.
    mediaRatio: '16/10'
    items:
      - badge: Native UI
        title: A visual editor instead of hand-editing configs
        text: The ideal balance between configuration power and user interface. Manage your keymap library, rules, layers, emoji menus, and quick actions in a convenient editor.
        bullets:
          - Edits apply on the fly
          - Wide room for experimentation
          - Cross-platform keymaps that work identically on Linux and Windows
          - Standardized keymaps you can share online and import from other users
        image:
          src: /media/feature-editor.webp
          alt: Tecloid visual layer editor showing the Symbols layer of the Left Hand Control keymap
          fit: contain
        actions:
          - text: Interface overview
            link: /en/doc/interface
            variant: alt
          - text: Creating your own keymaps
            link: /en/doc/custom-keymap
            variant: ghost
      - badge: 5×3 On-Screen Menus
        title: Fast visual selection of emoji, UTF symbols, snippets, and system actions
        text: Popup panels open via a shortcut over any application — pick a system action or insert an emoji, symbol, or any text. Insertion happens right where the text cursor is in your app window.
        bullets:
          - Insert your favorite emoji
          - Any UTF symbols — mathematical, scientific, financial, typographic
          - Insert snippets in two keystrokes — frequent phrases, customer reply templates, prompts for AI agents
          - One consistent menu of system commands across different OSes and laptops — volume, brightness, microphone, clipboard history, and more
          - The bundled Left Hand Control keymap includes a ready-made page of semantic emoji using Ivan K’s MarkEmo method for effective work with texts and task lists
        image:
          video: /media/feature-popups.mp4
          poster: /media/feature-popups-poster.webp
          alt: Tecloid 5×3 on-screen popup menus for picking emoji and system actions
          autoplay: true
          fit: cover
        actions:
          - text: Emoji and phrases
            link: /en/doc/emoji
            variant: alt
          - text: Quick actions
            link: /en/doc/quick-actions
            variant: alt
          - text: MarkEmo method
            link: /en/doc/markemo
            variant: ghost
      - badge: Bundled Ergonomic Method
        title: Left-hand computer control and text editing with Left Hand Control
        text: Ivan K’s built-in Left Hand Control (LHC) keymap turns your keyboard into a computer control deck and turns even the simplest text editor into a professional one. It is a complete rethink of how you work with a computer and text — packed with improvements that boost both productivity and comfort, reduce fatigue, and help you stay in flow.
        bullets:
          - Your left hand controls the computer and edits text, while your right hand stays on the mouse and moves to the keyboard only to type
          - Unified symbol layers independent of language layouts
          - Fully compatible with ten-finger touch typing, as well as Dvorak and Colemak layouts
          - Effortless workflow across 4 virtual desktops
          - Works even on minimalist 42-key keyboards
          - Gentle learning curve — keep your existing habits and add new features step by step
        image:
          src: /media/feature-lhc.webp
          alt: Comparison between standard workflow with constant right-hand travel between mouse and keyboard vs Left Hand Control with left-hand control zone and right hand on mouse
          fit: contain
        actions:
          - text: About Left Hand Control
            link: /en/doc/lhc
            variant: brand
          - text: Gradual learning plan
            link: /en/doc/lhc-recommendations#learning-plan
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Comparison
    title: How Tecloid differs from other solutions
    text: All tools in one application — without programmable hardware lock-in and without external workarounds for text input.
    stickyHead: false
    rowsLabel: Capability
    note: Comparison reflects built-in out-of-the-box capabilities without third-party scripts or add-ons.
    columns:
      - title: Tecloid
        text: Desktop mapper with GUI
        featured: true
        badge: All-in-one
      - title: Vial / QMK
        text: Keyboard firmware
      - title: KMonad / Kanata
        text: Console mappers
    rows:
      - group: Core capabilities
        label: Layers, tap-hold, double taps, and macros
        values: [true, true, true]
      - group: Hardware
        label: Built-in laptop keyboards and any standard keyboards
        values: [true, false, true]
      - group: Hardware
        label: Mouse buttons in rules and layers
        values: [true, false, Partial]
      - group: Hardware
        label: Programs the keyboard hardware itself
        values: [false, true, false]
      - group: Usability & features
        label: Native graphical editor for rules and layers
        values: [true, true, false]
      - group: Usability & features
        label: Arbitrary UTF-8 symbols, emoji, and snippets
        values: [true, Limited, Via external tools]
      - group: Usability & features
        label: On-screen popup menus for emoji and quick actions
        values: [true, false, false]
      - group: Usability & features
        label: Rule conditions by active window and language layout
        values: [true, false, Via external tools]
      - group: Usability & features
        label: Cross-platform system actions (windows, desktops, volume)
        values: [true, Limited, Via external tools]
      - group: Platforms
        label: Layout-independent punctuation and symbols
        values: [true, false, Difficult]
      - group: Platforms
        label: Shared keymap format for Linux and Windows
        values: [true, true, Partial]
      - group: Platforms
        label: macOS support
        values: [Planned, true, true]

  - type: features
    id: security
    variant: bordered
    cols: 3
    align: start
    eyebrow: Security
    title: Privacy by architecture
    text: Because a keyboard mapper works with low-level input, transparency, privacy, and least privilege are strict engineering rules in Tecloid.
    items:
      - icon: fa6-solid:code
        title: Open source
        text: Open source under GPL-3.0. Anyone can inspect the code, and you can also run a security audit with your AI agent
      - icon: fa6-solid:shield-halved
        title: Security architecture
        text: The application makes no internet requests, collects no telemetry, and does not log keystrokes. There are no plugins, so its behavior cannot be secretly altered
      - icon: fa6-solid:file-shield
        title: Safe keymaps
        text: You can safely download keymaps from other users — they cannot execute shell commands

  - type: code
    id: install
    bg: soft
    variant: stacked
    align: center
    width: default
    chrome: false
    eyebrow: Installation
    title: Ready to use right after install
    text: The .deb, .rpm, and .pkg.tar.zst packages for Linux automatically configure input device access rules — no reboot or extra setup required. For Windows, a portable build is available with no installation needed.
    items:
      - label: Debian / Ubuntu
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Debian 13+, Ubuntu 24.04+, Kubuntu 25.04+, Linux Mint (Cinnamon X11), KDE neon, TUXEDO OS.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Automatically configures /dev/uinput access for the current local session.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
        caption: Supports openSUSE Tumbleweed and Leap 16 (KDE Plasma 6 and GNOME).
      - label: Arch
        lang: bash
        code: sudo pacman -U ./tecloid-*.pkg.tar.zst
        caption: Arch Linux, EndeavourOS, CachyOS, Manjaro. Automatically configures /dev/uinput access for the current local session.
      - label: .tar.gz
        lang: bash
        code: |
          Extract the archive and run
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: "For Bazzite, atomic systems, and other distros: installs the binary into ~/.local without sudo; the permissions command adds the udev rule once."
      - label: Windows
        lang: text
        code: Extract the ZIP archive from GitHub Releases and run tecloid.exe
        caption: Portable build for Windows 11 x64 (uses system Microsoft Visual C++ Redistributable v14).
    actions:
      - text: Download from GitHub Releases
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
        icon: fa6-brands:github
      - text: Installation guide
        link: /en/doc/installation
        variant: alt

  - type: faq
    id: faq
    align: center
    eyebrow: FAQ
    title: Key questions answered
    exclusive: true
    items:
      - question: Do I have to learn the Left Hand Control keymap to use Tecloid?
        answer: Not at all. Tecloid is a general-purpose keyboard mapper. You can create your own keymap or download any other one from the internet.
        open: true
      - question: Is it safe to use a mapper? Why can antivirus tools flag mappers as unsafe?
        answer: Any keyboard mapper intercepts keyboard events, so antivirus tools and SmartScreen treat such utilities more strictly than usual. Safety is ensured by Tecloid’s principles — the source code is fully open under GPL-3.0, the app makes no network requests, does not log keystrokes to disk, and does not load third-party plugins.
      - question: Which Linux desktop environments are supported?
        answer: Officially tested and supported are <strong>KDE Plasma 6 on Wayland</strong> (direct UTF-8 input via EIS starts with KWin 6.8), <strong>GNOME 46+ on Wayland</strong> (with the bundled Tecloid extension), and <strong>Cinnamon on X11</strong> (Linux Mint). On many other distributions not yet officially supported, much will still work — issues usually arise with text insertion and some minor features. See the <a href="/en/doc/os-support">OS and desktop environment matrix</a> for details.
      - question: What are the specifics of the Windows 11 version?
        answer: All features work on Windows 11, but due to Windows limitations you cannot select individual devices for remapping — all devices are selected together. Also, the mapper does not work in elevated administrator windows unless run as administrator.
      - question: Is macOS supported?
        answer: macOS is not supported at the moment, but is planned for the future.
    actions:
      - text: Quick start after install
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
    title: Take your productivity and comfort at the computer to the next level
    text: Download now and start boosting your productivity right away
    note: Free and open source · GPL-3.0-or-later
    actions:
      - text: Download for free
        link: https://github.com/bozonx/tecloid/releases
      - text: Open documentation
        link: /en/doc
        variant: alt
---
