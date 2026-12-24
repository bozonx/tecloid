---
title: About Tecloid
description: Features of the Tecloid keyboard mapper and the principles behind the Left Hand Control keymap.
---
# About Tecloid

Tecloid is a keyboard mapper for remapping keys, typing characters, emoji, and text snippets, and running macros and actions on key presses.

Key highlights:

- Tecloid comes with a graphical interface and runs on Linux and Windows (macOS is planned)
- It lets you build cross-platform keymaps so you get the same experience across different computers and operating systems
- Keymaps go well beyond simple key remapping: they support typing UTF characters, emoji, launching macros, running system and app actions, fine-tuning rules, and setting activation conditions
- Tecloid works with any keyboard, mouse, or other device with buttons
- It includes advanced features such as an emoji menu for visually picking emoji and symbols, and a quick actions menu for browsing and triggering actions or inserting text snippets

![Tecloid visual layer editor](/media/feature-editor.webp)

## Why Tecloid

Tecloid started because its author couldn't find a feature-rich keyboard mapper with a good user interface that also supported cross-platform keymaps.

Even more importantly, the author wanted a platform to bring the ideas behind [Left Hand Control](./lhc) (LHC) to life. LHC rethinks how we use a computer with a keyboard — a whole new approach to working productively at a PC.

That said, LHC isn't Tecloid's only purpose. First and foremost, Tecloid is a general-purpose, full-featured keyboard mapper.

## What Tecloid gives users

Basic key remapping and layers are nothing new for a mapper, of course. What's rare is finding all of Tecloid's extra capabilities in a single cross-platform app — working out of the box without extra glue layers or workarounds.

Popular features include:

- **Easy app shortcut remapping** — rearrange awkward default shortcuts in any app so they sit comfortably where you want them. Remapping in Tecloid is simpler than inside individual apps, where you have to juggle conflicts. Many power users move common shortcuts to the left side of the keyboard so their right hand can stay on the mouse
- **Hidden OS capabilities** — Tecloid encourages you to use the great features built into modern operating systems that often go untouched because their default shortcuts are awkward or inconsistent: virtual desktops, switching to a specific keyboard layout, opening clipboard history, and more
- **Symbols on a dedicated layer** — solve the long-standing problem of punctuation and symbols jumping around between language layouts. For example, English QWERTY and Spanish QWERTY have nearly identical letter placement, yet very different symbol layouts; the same happens with Cyrillic and other layouts. It's far more convenient to keep common symbols on a single language-independent layer, like in [LHC](./lhc#layer-symbols)
- **Emoji** — type frequently used emoji quickly, something that's usually much harder on a desktop than on a phone
- **Snippets** — insert text snippets in a couple of keystrokes, which is especially handy in the age of AI (for example, "Continue from where you left off" or "Do everything you recommend")
- **Unified system actions menu** — keep one consistent menu of system actions across all your machines, whether you're switching between operating systems or between a desktop and a laptop. Adjust speaker volume, display brightness, mute/unmute audio and microphone, and more in a couple of presses
- **Visual picker for actions and emoji** — instead of memorizing dozens of rarely used shortcuts or where every emoji and snippet lives on your keyboard, pick them visually from a popup menu
- **Fixing Ctrl+C and Ctrl+V in Linux terminals** — for historical reasons, `Ctrl+C` cancels the running command in terminals instead of copying text. With Tecloid, copy is copy and cancel is cancel. You also don't need a separate `Ctrl+Shift+V` shortcut to paste into terminals — the same paste action (`sys:paste`) works everywhere
- **Built-in text-editing macros** — a curated set of macros by Ivan K that work across any text editor, browser, and OS. Copy an entire line, cut/copy/replace the text to the left or right of the cursor, trim the left or right half of a word, insert onto the line above or below, and much more — all in a single key press. For many workflows, this unlocks text-editing power without needing to learn a complex editor like Vim
- **Conditional rules** — a feature you rarely see in other mappers. Scope rules to a specific keyboard layout: replace the apostrophe with a typographic `’` in the [English layout](./lhc-recommendations#english-layout), put `¿` and `¡` in better spots in the [Spanish layout](./lhc-recommendations#spanish-layout), or bring `ё` closer in the [Russian layout](./lhc-recommendations#russian-layout)

## How Tecloid compares to other mappers

For a full side-by-side feature table and guidance on when to pick each tool, see [Tecloid vs Kanata, KMonad, Input Remapper, and QMK / Vial](./comparison).

Let's look at a few well-known alternatives.

### Vial

Vial is an excellent, very flexible mapper that supports a lot of great ideas. However, it's designed exclusively for programmable open-source keyboards, so it won't work with standard keyboards or laptop keyboards. It also can't type arbitrary UTF characters or emoji.

### KMonad

A great mapper — in fact, it's where the author of Tecloid and Left Hand Control started, and the bulk of LHC was originally built on it. KMonad operates at the OS level, so it works with any keyboard. It can also run external commands, which lets you type characters and emoji using tools like `xdotool` or `ydotool` on Linux.

The downsides are the lack of a graphical UI (everything is configured in text files) and missing features like conditional rules tied to the active keyboard layout. Most importantly, as Linux distributions moved from X11 to Wayland, typing certain characters stopped working reliably — the biggest pain point being `.` and `,`, which neither `xdotool` nor `ydotool` can type consistently across different keyboard layouts.

### Other mappers

Other mappers, such as Kanata, run into the same limitations. No other single tool combines everything Tecloid offers or lets you fully implement the ideas behind LHC.

## Tecloid's philosophy and goal

Tecloid is first and foremost a universal key mapper, though because it grew out of LHC, it inherited part of LHC's philosophy — specifically, prioritizing the left hand. You can see this in the emoji and quick actions menus, where items are selected with keys under the left hand. Beyond that:

- Tecloid goes beyond traditional remapping and aims to put **full control over your computer**, apps, and text editing at your fingertips
- In that sense, Tecloid isn't just a mapper — it's a **command center** for driving your computer from the keyboard
- **Portability and cross-platform consistency** — build your keymaps once, copy them to your other machines, and get the exact same experience across operating systems and devices
- **Power without sacrificing usability** — flexibility and a clean UI rarely go hand in hand, and Tecloid aims to be the exception, giving you both a great experience and the freedom to build whatever you imagine

Ultimately, Tecloid's main goal is to tackle a huge, long-standing problem: awkward, inconsistent shortcuts across operating systems and everyday apps.

Tecloid's author, Ivan K, encourages rethinking shortcuts across desktop OSes and apps to establish shared standards — and Tecloid makes that practical. People can design standardized keymaps for video editors, DAWs, graphics editors, and more, and share them so anyone can download one, use it on their OS, and move smoothly between platforms and apps.

And that's where you come in: build keymaps, discuss ideas online, find better solutions, and share your keymaps with others.

## Security and privacy

Because keyboard mappers intercept and remap keystrokes, some antivirus tools may mistakenly flag them as keyloggers. Here are the security and privacy principles Tecloid follows:

- [Open source](https://github.com/bozonx/tecloid) — anyone (human or AI) can inspect the code
- No built-in AI (a rarity these days 😉)
- Zero network requests — Tecloid never connects to the internet
- No log files and no keystroke logging anywhere. On disk, Tecloid only touches its configuration file and your keymap files — nothing else
- No plugin system — the program's behavior can't be altered by third-party code

You can verify all of this yourself: clone the repository (`git clone https://github.com/bozonx/tecloid.git`) and ask your AI agent to check every claim above.
