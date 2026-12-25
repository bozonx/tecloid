---
title: Keymaps
description: How to create, edit, activate, and transfer a Tecloid keymap.
---
# Keymaps

## What Is a Keymap {#overview}

Each keymap is stored in its own JSON file, `<keymap name>.json`. It contains your [rules](./rules), [layers](./layers), [emoji pages](./emoji), and [quick action pages](./quick-actions) — everything you configure while editing a keymap in the application.

::: info ℹ️
[Application settings](./settings) — such as selected input devices, key timing, language, and theme — are stored separately and are not included in keymap files.
:::

## Where Keymaps Are Stored {#folder}

By default, keymap files live in the `keymaps` folder:

- **Linux** — `~/.local/share/dev.bozonx.tecloid/keymaps/` (if `XDG_DATA_HOME` is set, `$XDG_DATA_HOME/dev.bozonx.tecloid/keymaps/` is used)
- **Windows** — `%APPDATA%\dev.bozonx.tecloid\keymaps\`

You can view the current path or choose another folder under **Settings → Main → Paths → Keymaps folder** (see [Paths in Settings](./settings#paths)).

## The Keymaps Page Interface

### New Keymap Bar {#create}

At the top of the page is the bar for adding a new keymap:

- **Blank** — creates an empty keymap from scratch
- **Left Hand Control** — creates the ready-made [Left Hand Control by Ivan K](./lhc) (LHC) keymap
- **Import** — imports a keymap from a `.json` file. The [⌄] arrow on the right opens a menu with **From file…** and **Paste JSON…** (if someone shared a keymap as text)

When creating a keymap, you enter a name and an optional description, and the new keymap opens right away in the editor on the [Rules](./rules) tab. If your library was empty, the newly created keymap immediately becomes active.

### Keymap Cards in the Library {#library-card}

Below is a numbered list of keymaps loaded from the `keymaps` folder. Each card shows:

- **Position number and drag handle** — drag cards to arrange them in the order you want to switch between them with [switch-by-number actions](#switch-by-key)
- **Name** — click the name to rename the keymap
- **Description** — your personal note, editable right on the card. Click it to edit
- **Content summary** — number of rules, layers, emoji pages, and quick action pages
- **[Activate] button** / **Active** badge — activates the keymap so the mapper uses it
- **Edit** (or double-click the card) — opens the keymap in the editor and displays the **Open for editing** badge on the card
- **`…` menu** — contains **Duplicate…**, **Export…** (saves a copy of the keymap to a `.json` file in a chosen location), and **Delete…** (deletes the keymap file from disk after confirmation)

### Keymap Editor Bar {#editor}

While a keymap is open for editing, the editor toolbar appears under the top bar and shows:

- its name
- the save button with a dropdown menu containing **Save as…** and **Reset current changes**
- the **Rules**, **Layers**, **Emoji**, and **Quick actions** tabs (a dot on a tab indicates unsaved changes in that section)
- the close button (`×`) on the right to close the keymap editor

## Good to Know When Working with Keymaps

### Editor Basics

- Only one keymap can be open for editing at a time
- Opening a keymap in the editor does not make it active

### Activating a Keymap and Starting the Mapper {#activate}

The mapper uses only one keymap at a time; for it to take effect, you must activate it.

- **Don't confuse the edited keymap with the active one.** A common mistake is having one keymap active while editing another and wondering why your changes aren't working. Click [Activate] on the card of the keymap you want (the **Active** badge will appear), or pick it from the active keymap menu in the top bar
- **Remember to start the mapper.** Even with the right keymap activated, nothing will happen if the mapper is stopped — click [Start] in the top bar
- **No need to restart the mapper** when switching the active keymap or editing it — everything updates live, and changes to the active keymap apply immediately even before you save. You can also start the mapper without an active keymap (as long as at least one input device is selected): as soon as you create or activate a keymap, it takes effect right away

If something isn't working, check the common causes in [Keymap changes aren't taking effect](./troubleshooting#keymap-assignment).

### Saving, Experimenting, and Duplicating {#save}

- **Remember to save your work** using the save button or `Ctrl+S`. Unlike application settings, which save automatically, keymaps intentionally use manual saving so you can roll back experiments. You won't lose your work by accident — if you switch to another keymap or quit the app with unsaved changes, a dialog asks whether to save or discard them
- **Control saving while you experiment.** The right side of the save button [⌄] opens a dropdown menu:
  - **Save as…** (`Ctrl+Shift+S`) — saves the current version including your edits as a new keymap and switches the editor to it
  - **Reset current changes** — reverts all unsaved edits back to the last saved version
- **Duplicate keymaps through the UI, not by copying files.** If you want to build a new keymap based on an existing one, don't manually copy the JSON file in your file manager — choose **Duplicate…** in the card's `…` menu and give the new keymap a name

## Switching Keymaps from the Keyboard {#switch-by-key}

You can maintain multiple keymaps and switch between them whenever you need by pressing a key or shortcut. To set this up:

- In your first keymap, create a [rule](./rules), assign a key on a [layer](./layers), or add a cell in the [quick actions menu](./quick-actions) to switch to the other keymap
- In the action picker, open the **Tecloid** category and choose **Activate keymap 2**
- In the second keymap, assign **Activate keymap 1** to switch back to the first one

::: warning ⚠️
If you reorder keymaps on the **Keymaps** page, remember to update the action so it still points to the right keymap number.
:::

::: tip 💡
You don't have to stop at two keymaps. Alongside your main keymap, it's handy to keep dedicated ones for video editing, 3D modeling, DAWs, and so on. See [Keymaps for work applications](./custom-keymap#app-keymaps) for ideas on organizing them.
:::

## Transferring Keymaps and Backups {#transfer}

To move a keymap to another computer or share it with friends:

- **On the source computer** — save the keymap in the editor if it has unsaved changes, then choose **Export…** in its card's `…` menu (or copy the `.json` file directly from the [keymaps folder](#folder))
- **On the target computer** — click **Import** on the **Keymaps** page and pick the `.json` file (or choose **Paste JSON…** from the [⌄] menu next to the button if the keymap was shared as text). You can also place the file into the [keymaps folder](#folder) manually and click [Refresh]

If the keymap uses **Activate keymap N** actions, check the keymap order in the new library.

When moving a keymap to another OS, check which assigned actions are supported on the target system. **KDE** actions are available only in KDE Plasma, and **XDG** actions only on Linux.

If you plan to reinstall your operating system, remember to back up your keymaps somewhere safe beforehand — via **Export…** or by copying the `keymaps` folder.

::: tip 💡
To keep your keymaps backed up or synced easily across computers, change the keymaps folder path in Settings to a folder managed by a file-sync tool such as Syncthing or similar.
:::

### External Changes to Keymap Files {#external-keymap-changes}

Tecloid does not watch the `keymaps` folder automatically, but you don't need to restart the app or mapper after copying or syncing files:

- Click [Refresh] (the arrows icon) in the top bar of the **Keymaps** page. Tecloid reloads the keymap list from disk, refreshes the active keymap in the mapper, and reloads the keymap open in the editor (if it has no unsaved changes)
- If you have unsaved edits in the editor and that keymap's file changed on disk, your edits will not be overwritten. When you save, the **Keymap changed on disk** dialog lets you choose **Load from disk**, **Save as new…**, or **Overwrite**
