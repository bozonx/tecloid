---
title: Application Interface
description: Overview of the Tecloid main window, top bar, keymap editor bar, system tray, autostart, and keyboard navigation.
---
# Application Interface

The Tecloid interface consists of three parts:

- **Main window** — manage your keymap library, edit the open keymap, and configure general application settings
- **System tray icon** — keep the app running in the background, quickly start or stop the mapper, and quit the application completely
- **Popups** — compact 5×3 on-screen menus for inserting [emoji and symbols](./emoji) and running [quick actions](./quick-actions)

![Tecloid main window and keymap editor](/media/feature-editor.webp)

![Tecloid 5×3 on-screen popup menu](/media/feature-popups-poster.webp)

## Top Bar {#top-bar}

The top bar is always visible in the main window and gives you access to the main sections and mapper status:

- **Keymaps** tab — opens the library of all your [keymaps](./keymaps), where you can create, import, export, activate, rename, reorder, duplicate, delete, and open them for editing
- **Settings** tab — opens general [application settings](./settings) (language, theme, autostart, device selection, text input, and timing)
- **Active keymap** dropdown — shows the name of the active keymap the mapper is currently using. Click it to open a dropdown list and switch the active keymap
- **[Start] / [Stop] button** — turns the mapper on or off. The button becomes enabled once at least one input device is selected under **Settings → Mapper → Devices**

## Keymap Editor Bar {#keymap-editor}

The editor bar appears below the top bar whenever a keymap is open for editing.

It contains:

- The name of the open keymap and the [Save] button (`Ctrl+S`) with a [⌄] menu (**Save as…** (`Ctrl+Shift+S`) and **Reset current changes**)
- Keymap section tabs: [Rules](./rules), [Layers](./layers), [Emoji](./emoji), and [Quick actions](./quick-actions) (a dot `•` next to a tab name marks unsaved changes)
- Close button `×` on the right — closes the keymap editor

For more details on using the editor, saving behavior, and other aspects, see [Keymaps](./keymaps#editor).

## Notifications and Errors {#notifications}

Brief toast notifications in the bottom-right corner report completed actions and one-off errors, while persistent issues (such as a broken rule or missing device permissions) appear as a prominent bar at the top of the current page and on the status card under **Settings → Mapper**.

## System Tray and Background Operation {#tray}

Tecloid is designed to run continuously in the background. How the tray works:

- **Closing the window minimizes the app to the tray.** Clicking the main window's close button simply hides it to the system tray — Tecloid and the running mapper keep working
- **Status indicator.** The Tecloid tray icon shows the current interception state: a normal bright icon means the mapper is running, and a dimmed paused icon means the mapper is stopped
- **Clicking the tray icon** shows or hides the main window

The tray icon's context menu has four items:

- **Open Tecloid** — open the main application window
- **Quick actions** — open the [quick actions menu](./quick-actions) popup on the last opened page
- **Mapper on / off** — quickly start or stop the mapper without opening the window
- **Quit** — stop the mapper and exit Tecloid completely (if you have unsaved edits in the editor, a save prompt opens before exiting)

::: info ℹ️ Tray icon in GNOME
In GNOME, the system tray may not work out of the box — see [Tecloid icon in the GNOME top bar](./installation#gnome-tray-icon) for how to enable it.
:::

### Autostart Setup {#autostart}

When Tecloid starts, it automatically activates the keymap that was active before the previous exit. To have Tecloid launch and start the mapper automatically when you log in, enable these settings:

1. **Settings → Main → Launch at login** — starts Tecloid automatically in the background in the system tray
2. **Settings → Mapper → Start the mapper when the application launches** — begins key interception as soon as Tecloid starts

## Keyboard Navigation {#keyboard-navigation}

You can operate both the Tecloid main window and the keymap editor entirely from the keyboard, without a mouse.

### General Navigation, Saving, and Reordering

| Shortcut | What it does |
| --- | --- |
| `Ctrl+S` | Save the keymap currently open in the editor |
| `Ctrl+Shift+S` | Save the open keymap as a new one (**Save as…**) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`, `Ctrl+PageDown` / `Ctrl+PageUp` | Switch to the next or previous tab in the keymap editor (**Rules**, **Layers**, **Emoji**, **Quick actions**) |
| `Tab` / `Shift+Tab` | Move between sections, panels, control groups, and input fields |
| Arrow keys (`←`, `→`, `↑`, `↓`) | Move inside tabs, lists, the visual layer keyboard, and menu cell grids |
| `Home` / `End` | Jump to the first or last item in the current group |
| `Enter` / `Space` | Press a button, switch a tab, open a tooltip ( i ), or open editing for the selected key / cell |
| `Esc` | Close an open dialog or popup menu, or cancel dragging / copying |
| `Alt+←` / `Alt+→` | Move the selected layer tab or menu page tab left or right |
| `Alt+↑` / `Alt+↓` | Move a card or row up or down in a list |

Note that keyboard navigation only works when an element has focus.

### Editing Layer Keys and Menu Cells

These actions only work when focus is on a key on the visual keyboard in the [Layers](./layers) tab, or on a cell in the [Emoji](./emoji) or [Quick actions](./quick-actions) editor:

| Shortcut | What it does |
| --- | --- |
| `Ctrl+C` | Copy the key or cell assignment |
| `Ctrl+X` | Cut (mark the key or cell to be moved) |
| `Ctrl+V` | Paste the assignment onto the current key or cell (replaces the previous value; works across different layers or menu pages, and clears the original slot after `Ctrl+X`) |
| `Delete` / `Backspace` | Clear the key or cell assignment |
