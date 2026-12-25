---
title: Action reference
description: Complete list of built-in macros, Tecloid actions, and system actions with their IDs.
---
# Action reference

This page lists every action in the **Built-in macros**, **Tecloid**, and **System actions** categories of the action picker. The first column of each table shows the value stored in the **Action** field and in the keymap file; the second column shows the name displayed in the action picker.

::: info ℹ️
For an overview of categories and the action picker, see [Actions](./actions). Keys and shortcuts are covered in [Key codes, modifiers, and shortcuts](./key-codes). **KDE** and **XDG** actions come directly from your system, so they aren't listed here.
:::

## Built-in macros {#builtin-macros}

Prefix: `builtin:`. Text-editing macros. They work across operating systems, browsers, and text editors because they rely on standard editing shortcuts.


| Action                                    | Name                                      |
| ----------------------------------------- | ----------------------------------------- |
| `builtin:goToPreviousLineStart`           | Move to previous line start               |
| `builtin:goToPreviousLineEnd`             | Move to previous line end                 |
| `builtin:goToNextLineStart`               | Move to next line start                   |
| `builtin:goToNextLineEnd`                 | Move to next line end                     |
| `builtin:goTo5LinesUp`                    | Move 5 lines up                           |
| `builtin:goTo5LinesDown`                  | Move 5 lines down                         |
| `builtin:insertEmptyLineAbove`            | Insert empty line above                   |
| `builtin:insertEmptyLineBelow`            | Insert empty line below                   |
| `builtin:duplicateLine`                   | Duplicate line                            |
| `builtin:pasteOnNewLineAbove`             | Paste on new line above                   |
| `builtin:pasteOnNewLineBelow`             | Paste on new line below                   |
| `builtin:insertSpaceAfterNextChar`        | Insert space after next character         |
| `builtin:selectWord`                      | Select word                               |
| `builtin:selectLineText`                  | Select line text                          |
| `builtin:select5LinesUp`                  | Select 5 lines up                         |
| `builtin:select5LinesDown`                | Select 5 lines down                       |
| `builtin:copyWord`                        | Copy word                                 |
| `builtin:copyToLineStart`                 | Copy to line start                        |
| `builtin:copyToLineEnd`                   | Copy to line end                          |
| `builtin:copyLineText`                    | Copy line text                            |
| `builtin:cutWord`                         | Cut word                                  |
| `builtin:cutToLineStart`                  | Cut to line start                         |
| `builtin:cutToLineEnd`                    | Cut to line end                           |
| `builtin:cutLineText`                     | Cut line text                             |
| `builtin:cutLine`                         | Cut whole line                            |
| `builtin:replaceWordWithClipboard`        | Replace word with clipboard               |
| `builtin:replaceToLineStartWithClipboard` | Replace text to line start with clipboard |
| `builtin:replaceToLineEndWithClipboard`   | Replace text to line end with clipboard   |
| `builtin:replaceLineTextWithClipboard`    | Replace line text with clipboard          |


::: info ℹ️ Notes on specific macros

- `builtin:cutLineText` cuts only the text and leaves an empty line behind, whereas `builtin:cutLine` also removes the newline character
- `selectWord`, `copyWord`, `cutWord`, and `replaceWordWithClipboard` jump to the end of the word and select backward: the cursor can be at the start or in the middle of the word; if it's already at the very end, the next word will be selected instead
- `builtin:insertSpaceAfterNextChar` moves the cursor one character to the right and inserts a space — handy for stepping out of brackets or quotes
:::

## Tecloid

Prefix: `app:`. Here `N` is a menu page number or a [keymap position in the library](./keymaps#switch-by-key).


| Action                    | Name                                                |
| ------------------------- | --------------------------------------------------- |
| `app:showEmojiMenuN`      | Show Emoji & Symbols menu page N                    |
| `app:showEmojiMenuRecent` | Show Emoji & Symbols menu on the last used page     |
| `app:showQuickMenuN`      | Show Quick Action Menu page N                       |
| `app:showQuickMenuRecent` | Show Quick Action Menu on the last used page        |
| `app:activateKeymapN`     | Activate keymap N                                   |
| `app:showAppWindow`       | Show the application window                         |


## System actions {#system-actions}

Prefix: `sys:`. Cross-platform system actions. Tecloid runs these through system commands or keyboard shortcuts. Because of OS-specific differences, some actions may be unavailable; when that happens, a warning appears under the action's name in the picker.

The table lists limitations for Windows, KDE Plasma, GNOME, Cinnamon, and other environments using the generic X11 backend. Support in other Wayland environments may vary. You can also read about OS limitations on [OS Support and Limitations](./os-support).


| Action                                               | Name                         | Limitations                                                                                         |
| ---------------------------------------------------- | ---------------------------- | --------------------------------------------------------------------------------------------------- |
| `sys:copy`                                           | Copy                         |                                                                                                     |
| `sys:cut`                                            | Cut                          |                                                                                                     |
| `sys:paste`                                          | Paste                        |                                                                                                     |
| `sys:undo`                                           | Undo                         |                                                                                                     |
| `sys:redo`                                           | Redo                         |                                                                                                     |
| `sys:selectAll`                                      | Select all                   |                                                                                                     |
| `sys:zoomIn`                                         | Zoom in                      |                                                                                                     |
| `sys:zoomOut`                                        | Zoom out                     |                                                                                                     |
| `sys:toggleComment`                                  | Toggle comment               |                                                                                                     |
| `sys:moveWordLeft`                                   | Go to previous word          |                                                                                                     |
| `sys:moveWordRight`                                  | Go to next word              |                                                                                                     |
| `sys:selectWordLeft`                                 | Select to previous word      |                                                                                                     |
| `sys:selectWordRight`                                | Select to next word          |                                                                                                     |
| `sys:deleteWordBackward`                             | Delete previous word         |                                                                                                     |
| `sys:deleteWordForward`                              | Delete next word             |                                                                                                     |
| `sys:moveToDocumentStart`                            | Go to document start         |                                                                                                     |
| `sys:moveToDocumentEnd`                              | Go to document end           |                                                                                                     |
| `sys:switchWindow`                                   | Switch window                |                                                                                                     |
| `sys:closeWindow`                                    | Close window                 |                                                                                                     |
| `sys:minimizeWindow`                                 | Minimize window              |                                                                                                     |
| `sys:maximizeWindow`                                 | Maximize window              |                                                                                                     |
| `sys:maximizeWindowVertically`                       | Maximize window vertically   |                                                                                                     |
| `sys:maximizeWindowHorizontally`                     | Maximize window horizontally |                                                                                                     |
| `sys:tileWindowLeft`                                 | Tile window left             | Unavailable with the generic X11 backend.                                                           |
| `sys:tileWindowRight`                                | Tile window right            | Unavailable with the generic X11 backend.                                                           |
| `sys:tileWindowTop`                                  | Tile window top              | Unavailable on GNOME. Unavailable with the generic X11 backend.                                     |
| `sys:tileWindowBottom`                               | Tile window bottom           | Unavailable on GNOME. Unavailable with the generic X11 backend.                                     |
| `sys:keepWindowAbove`                                | Keep window above others     |                                                                                                     |
| `sys:moveWindowToNextDesktop`                        | Move window to next desktop  | Unavailable on Windows.                                                                             |
| `sys:showOverview`                                   | Show window overview         | Unavailable with the generic X11 backend.                                                           |
| `sys:showAppLauncher`                                | Open application launcher    | Unavailable with the generic X11 backend.                                                           |
| `sys:showClipboardHistory`                           | Show clipboard history       | On GNOME, Cinnamon, and with the generic X11 backend, requires a clipboard manager bound to Super+V. |
| `sys:turnOffScreen`                                  | Turn off screen              |                                                                                                     |
| `sys:switchToDesktopN` (N = 1…4)                     | Switch to desktop N          | Unavailable on Windows.                                                                             |
| `sys:switchToKeyboardLayoutN` (in the list: N = 1…9) | Switch to keyboard layout N  | On Cinnamon and with the generic X11 backend, only layouts 1–4 are available.                       |
| `sys:activateTaskManagerEntryN` (in the list: N = 1…9) | Activate taskbar item N    | Unavailable on Cinnamon and with the generic X11 backend.                                           |

### How Copy, Cut, and Paste work {#clipboard-actions}

Editing actions (`sys:copy`, `sys:cut`, `sys:paste`, `sys:undo`, `sys:redo`, `sys:selectAll`, `sys:toggleComment`, etc.) pick the right shortcut on the fly — taking into account the operating system, active keyboard layout, and active window.

#### Adapting to keyboard layouts and terminals

- **Non-standard layouts.** The letter key (`C`, `X`, `V`, `Z`, `A`, etc.) is matched to your active keyboard layout (for example, Dvorak or QWERTZ), so `sys:copy` and `sys:paste` work outside QWERTY too. If the active layout has no Latin letters (for example, Russian or Greek), Tecloid falls back to the standard physical QWERTY keys
- **Terminals.** In terminals, standard `Ctrl` shortcuts control running programs (for example, `Ctrl+C` interrupts a command and `Ctrl+Z` suspends it), so Tecloid substitutes safe alternatives:
  - **`sys:copy`** — sends `Ctrl+C` in regular windows. In Linux terminals it sends `Ctrl+Shift+C`, and in Konsole, Yakuake, and Windows terminals it sends `Ctrl+Insert` to avoid interrupting a running program when nothing is selected. The same shortcut (`Ctrl+Insert`) is used on Linux if the active window cannot be detected
  - **`sys:cut` and `sys:selectAll`** — send `Ctrl+X` and `Ctrl+A` in regular windows, and `Ctrl+Shift+X` and `Ctrl+Shift+A` in terminals
  - **`sys:paste`** — sends `Ctrl+V` in regular windows. On Linux, it follows the **Paste shortcut** setting (**Settings → Mapper → Text input**): in **Automatic** mode, regular windows receive `Ctrl+V` and terminals receive `Ctrl+Shift+V` (you can set a separate shortcut for terminals if needed, such as `Shift+Insert`). In Windows terminals it sends `Ctrl+V`
  - **`sys:undo`, `sys:redo`, and `sys:toggleComment`** — ignored in terminals so control signals (such as `Ctrl+Z`) aren't triggered by mistake
- **Integrated terminals in editors and IDEs** (VS Code, JetBrains IDEs, etc.) belong to the editor's own window, so Tecloid sees them as a regular window and sends standard `Ctrl+C` / `Ctrl+V`

#### Waiting for clipboard updates after Copy and Cut

Applications often write copied text to the clipboard asynchronously, tens of milliseconds after receiving the shortcut. If a window, tab, or desktop switch—or a Paste—fires immediately after Copy or Cut (via `sys:copy`, `sys:cut`, raw `Ctrl+C`/`Ctrl+X`, or a macro step such as `builtin:duplicateLine`), the previous window can lose focus before writing to the clipboard, or Paste can insert the previous clipboard contents.

To prevent this, Tecloid briefly holds the following actions triggered right after Copy or Cut (including subsequent steps inside a macro):
- focus and tab switches (windows, desktops, moving a window to another desktop, overview, taskbar, closing or minimizing a window, switching or closing tabs like `Ctrl+Tab`/`Ctrl+W`/`Ctrl+F4`, custom `kde:` shortcuts, etc.);
- Paste actions (`sys:paste`, `Ctrl+V`, `Ctrl+Shift+V`, `Shift+Insert`);
- shell commands (`cmd:`);
- literal text insertion (`text:`) when the active text input mode uses the clipboard.

On **KDE Plasma (Wayland)**, **GNOME (Wayland, with extension v6+)**, **X11 (Cinnamon, etc.)**, and **Windows**, Tecloid watches clipboard ownership changes (without reading clipboard contents) and releases the hold as soon as the app updates the clipboard—typically within 10–40 ms, capped at 200 ms (for example, when nothing was selected and the clipboard did not change). In environments without a live signal, it uses a short 100 ms fallback pause. Ordinary typing and navigation (arrows, `Enter`, letters) are never delayed.
