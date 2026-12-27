---
title: Getting Started
description: Select your devices, try Left Hand Control, and create your own keymap in Tecloid.
---
# Getting Started

If you're new to keyboard mappers, take a look at the [Glossary](./glossary) and the [App interface](./interface) overview.

After [installing Tecloid](./installation), select the devices you want the mapper to manage and create a keymap — then you're ready to go.

## Select your keyboard and mouse

1. Open **Settings → Mapper**
2. Under **Devices**, click [Select devices…]
3. In the window that opens, select the keyboards, mice, and other button devices you want Tecloid to manage

If you run into issues, check [Troubleshooting](./troubleshooting).

## Create a keymap

A good way to start is with the [Left Hand Control](./lhc) (LHC) keymap: go to the **Keymaps** page and click [+ Left Hand Control].

In normal mode, the first keymap in your library is automatically marked **Active**. If you already have other keymaps, activate LHC from its card. Click [Start] in the top bar if the mapper is stopped. [How to activate and test a keymap](./keymaps#activate)

If you already have a `.tecloid-keymap` file (or JSON text), you can load it right away with [Import] on the **Keymaps** page (see [Transferring keymaps and backups](./keymaps#transfer)).

## Create a blank keymap and add your own rules

1. On the **Keymaps** page, click [Blank], enter a name, and click [Create]. [How to create and open a keymap](./keymaps#create)
2. On the **Rules** tab, click [Add rule]. Choose a [trigger](./rules#trigger), such as `F8`, and an [action](./rules#actions), such as `Escape` for a short press
3. Click [Save] or press `Ctrl+S`. [How to save changes](./keymaps#save)
4. Make sure the new keymap is marked **Active**. If a different keymap is active, click [Activate] on the new one's card
5. If the mapper is stopped, click [Start]. Press `F8` on the selected keyboard and confirm that Tecloid sends `Escape`. [How to test a binding](./keymaps#activate)

## Recommended settings after first launch

- On the **Main** tab in Settings, pick your language and theme
- On the **Main** tab you can also enable launching Tecloid at login, and on the **Mapper** tab enable **Start the mapper when the application launches**. That way your keymap is ready right after you log in (see [System tray and background operation](./interface#tray))
- On the **Mapper** tab, adjust the text insertion mode if automatic mode causes issues. Pick the shortcut to simulate for pasting text (for example, `Ctrl+V`), and optionally set a separate shortcut for terminals
