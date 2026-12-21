---
title: Application Interface
description: Overview of the Tecloid main window, top bar, keymap editor bar, system tray, autostart, and keyboard navigation.
---

# Application Interface

The Tecloid interface consists of three parts:

- **Main window** — manage your keymap library, edit the open keymap, and configure general application settings
- **System tray icon** — keep the app running in the background, quickly start or stop the mapper, and quit the application completely
- **Popups** — compact 5×3 on-screen menus for inserting [emoji and symbols](./emoji) and running [quick actions](./quick-actions) on top of other programs

## Top Bar {#top-bar}

The top bar is always visible in the main window and gives you access to the main sections and mapper status (when the window gets narrow, buttons automatically switch to compact icon mode):

- **Keymaps** (left) — opens the library of all your [keymaps](./keymaps), where you can create, activate, rename, reorder, duplicate, delete, and open them for editing
- **Settings** (left) — opens general [application settings](./settings) (language, theme, autostart, device selection, text input, and timing). These settings apply globally, are not stored in keymap files, and save automatically as soon as you change them
- **Active keymap menu** (right) — shows the name of the keymap the mapper is currently using. Click it to open a dropdown list and switch the active keymap from anywhere in the window (Tecloid also reloads the file list from the `keymaps` folder at the same time)
- **[Start] / [Stop] button** (right) — turns mapper key interception on or off. The button becomes enabled once at least one input device is selected under **Settings → Mapper → Devices** (an active keymap is not required to start — the mapper picks it up live as soon as you create or activate one)

## How to Open and Edit a Keymap {#keymap-editor}

The **Rules**, **Layers**, **Emoji**, and **Quick actions** tabs belong to a specific keymap, so by default they are **not shown** in the top bar.

To open them:

1. Go to **Keymaps** on the left side of the top bar
2. Click [Edit] on the card of the keymap you want (or double-click the card; creating a new keymap opens the editor automatically)

A second row — the **keymap editor bar** — appears directly below the top bar:

- **Name of the open keymap** and the [Save] button (`Ctrl+S`) with a dropdown menu [⌄] (**Save as…** and **Reset current changes**). Unlike general application settings, keymap changes are saved to disk manually so you can experiment freely and revert edits
- **Keymap section tabs:** [Rules](./rules), [Layers](./layers), [Emoji](./emoji), and [Quick actions](./quick-actions). A dot `•` next to a tab name means that section has unsaved changes
- **Close editor button `×`** (at the right end of the editor bar) — closes only the keymap editor and hides the editor bar (if there are unsaved changes, Tecloid prompts you to save or discard them)

::: info ℹ️ The edited keymap and the active keymap are not the same thing
Opening a keymap for editing **does not** make it active for the mapper: you can comfortably edit one keymap while continuing to use another.

If the keymap you are editing is not currently active, a banner appears under the editor bar saying *“You are editing ‘…’, but ‘…’ is active.”* with a [Make active] button. If you are editing the active keymap itself, any changes apply to the running mapper live — even before you press [Save].
:::

## Where to Find Things in the Interface {#where-to-find}

| Task | Where in Tecloid |
| --- | --- |
| Create, rename, duplicate, delete, or reorder keymaps | Top bar → **[Keymaps](./keymaps)** |
| Switch the active keymap | Active keymap dropdown in the top bar, or the [Activate] button on a card in **Keymaps** |
| Configure triggers, layout conditions, layers, emoji pages, and quick action pages | Top bar → **Keymaps** → [Edit] on the desired keymap → **[Rules](./rules)**, **[Layers](./layers)**, **[Emoji](./emoji)**, **[Quick actions](./quick-actions)** tabs |
| Change language, theme, contrast, autostart, or the keymaps folder | Top bar → **[Settings](./settings)** → **Main** tab |
| Choose intercepted keyboards, mice, and touchpads; check mapper status; configure text input method and paste shortcut (Linux) | Top bar → **[Settings](./settings)** → **Mapper** tab |
| Change global hold and double-press thresholds or built-in macro delays | Top bar → **[Settings](./settings)** → **Timing** tab (per-rule overrides are set in the rule's [advanced options](./rules#advanced-settings)) |

Brief toast notifications in the bottom-right corner confirm completed actions and one-off errors. Persistent issues (such as a broken rule or missing device permissions) appear as a prominent banner at the top of the current page and on the status card under **Settings → Mapper**.

## System Tray and Running in the Background {#tray}

Tecloid is designed to stay out of the way and run continuously in the background:

- **Closing the window does not quit the app.** Clicking the window's close button simply hides it to the system tray — Tecloid and the running mapper keep working
- **Status indicator.** The Tecloid tray icon shows the current interception state: a normal bright icon means the mapper is running, and a dimmed paused icon means the mapper is stopped
- **Tray controls.** Clicking the tray icon shows or hides the main window. Its context menu has four items:
  - **Settings** — open the main application window
  - **Quick actions** — open the [quick actions menu](./quick-actions) popup on the last opened page (the emoji menu is triggered via a keymap hotkey so clicking the tray doesn't steal focus from your text field)
  - **Mapper on / off** — quickly start or stop the mapper without opening the window
  - **Quit** — stop the mapper and exit Tecloid completely (if you have unsaved keymap changes in the editor, a save prompt appears before exiting)

::: info ℹ️ Tray icon in GNOME
GNOME hides the system tray by default. To display the Tecloid icon, install and enable the **AppIndicator and KStatusNotifierItem Support** extension (see [Tecloid icon in the GNOME top bar](./installation#gnome-tray-icon)). Even without a tray icon, you can always reopen the window by launching Tecloid again from the application menu or running `tecloid`.
:::

### Recommended Autostart Setup {#autostart}

To have your keyboard immediately follow your keymap after logging in — without opening the window or clicking [Start] — enable two separate settings:

1. **Settings → Main → Launch at login** — starts Tecloid automatically in the background in the system tray (with `--minimized`, keeping the main window hidden once initial setup is complete)
2. **Settings → Mapper → Start the mapper when the application launches** — begins key interception right as Tecloid starts

## Keyboard Navigation {#keyboard-navigation}

You can operate both the Tecloid main window and the keymap editor entirely from the keyboard, without a mouse:

### General Navigation and Saving

| Shortcut | What it does |
| --- | --- |
| `Ctrl+S` | Save the keymap currently open in the editor |
| `Tab` / `Shift+Tab` | Move between sections, panels, control groups, and input fields |
| Arrow keys (`←`, `→`, `↑`, `↓`) | Move inside tabs, lists, the visual layer keyboard, and menu cell grids |
| `Home` / `End` | Jump to the first or last item in the current group |
| `Enter` / `Space` | Press a button, switch a tab, or open editing for the selected key / cell |
| `Esc` | Close an open dialog or popup menu, or cancel dragging / copying |
| `F1` | Show a brief tooltip for the currently focused element |

### Editing Layer Keys and Menu Cells

When focus is on a key on the visual keyboard in the [Layers](./layers) tab, or on a cell in the [Emoji](./emoji) or [Quick actions](./quick-actions) editor:

| Shortcut | What it does |
| --- | --- |
| `Ctrl+C` | Copy the key or cell assignment |
| `Ctrl+X` | Cut (mark the key or cell to be moved) |
| `Ctrl+V` | Paste the assignment onto the current key or cell (replaces any existing one; works across different layers or menu pages, and clears the original slot after `Ctrl+X`) |
| `Delete` / `Backspace` | Clear the key or cell assignment |
| `Esc` | Cancel the current copy or cut |

### Reordering Tabs and List Items

| Focus location | Shortcut | What it does |
| --- | --- | --- |
| Layer and menu page tabs | `Alt+←` / `Alt+→` | Move the selected tab left or right |
| Drag handle in a list (keymaps, rules, extra layer keys) | `Alt+↑` / `Alt+↓` | Move the card or row up or down in the list |
