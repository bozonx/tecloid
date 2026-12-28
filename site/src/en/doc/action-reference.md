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

| Action                                                | Name                            | Limitations                                                                                         |
| ----------------------------------------------------- | ------------------------------- | --------------------------------------------------------------------------------------------------- |
| `sys:copy`                                            | Copy                            |                                                                                                     |
| `sys:cut`                                             | Cut                             |                                                                                                     |
| `sys:paste`                                           | Paste                           |                                                                                                     |
| `sys:undo`                                            | Undo                            |                                                                                                     |
| `sys:redo`                                            | Redo                            |                                                                                                     |
| `sys:selectAll`                                       | Select all                      |                                                                                                     |
| `sys:find`                                            | Find                            |                                                                                                     |
| `sys:save`                                            | Save                            |                                                                                                     |
| `sys:print`                                           | Print                           |                                                                                                     |
| `sys:newTab`                                          | Open new tab                    |                                                                                                     |
| `sys:closeTab`                                        | Close tab                       |                                                                                                     |
| `sys:reopenClosedTab`                                 | Reopen closed tab               |                                                                                                     |
| `sys:nextTab`                                         | Switch to next tab              |                                                                                                     |
| `sys:previousTab`                                     | Switch to previous tab          |                                                                                                     |
| `sys:zoomIn`                                          | Zoom in                         |                                                                                                     |
| `sys:zoomOut`                                         | Zoom out                        |                                                                                                     |
| `sys:zoomReset`                                       | Reset zoom                      |                                                                                                     |
| `sys:toggleComment`                                   | Toggle comment                  |                                                                                                     |
| `sys:moveWordLeft`                                    | Go to previous word             |                                                                                                     |
| `sys:moveWordRight`                                   | Go to next word                 |                                                                                                     |
| `sys:selectWordLeft`                                  | Select to previous word         |                                                                                                     |
| `sys:selectWordRight`                                 | Select to next word             |                                                                                                     |
| `sys:deleteWordBackward`                              | Delete previous word            |                                                                                                     |
| `sys:deleteWordForward`                               | Delete next word                |                                                                                                     |
| `sys:moveToLineStart`                                 | Go to line start                |                                                                                                     |
| `sys:moveToLineEnd`                                   | Go to line end                  |                                                                                                     |
| `sys:selectToLineStart`                               | Select to line start            |                                                                                                     |
| `sys:selectToLineEnd`                                 | Select to line end              |                                                                                                     |
| `sys:moveToDocumentStart`                             | Go to document start            |                                                                                                     |
| `sys:moveToDocumentEnd`                               | Go to document end              |                                                                                                     |
| `sys:switchWindow`                                    | Switch window                   |                                                                                                     |
| `sys:closeWindow`                                     | Close window                    |                                                                                                     |
| `sys:minimizeWindow`                                  | Minimize window                 |                                                                                                     |
| `sys:maximizeWindow`                                  | Maximize window                 |                                                                                                     |
| `sys:maximizeWindowVertically`                        | Maximize window vertically      |                                                                                                     |
| `sys:maximizeWindowHorizontally`                      | Maximize window horizontally    |                                                                                                     |
| `sys:tileWindowLeft`                                  | Tile window left                | Unavailable with the generic X11 backend.                                                           |
| `sys:tileWindowRight`                                 | Tile window right               | Unavailable with the generic X11 backend.                                                           |
| `sys:tileWindowTop`                                   | Tile window top                 | Unavailable on GNOME and Windows. Unavailable with the generic X11 backend.                         |
| `sys:tileWindowBottom`                                | Tile window bottom              | Unavailable on GNOME and Windows. Unavailable with the generic X11 backend.                         |
| `sys:keepWindowAbove`                                 | Keep window above others        |                                                                                                     |
| `sys:moveWindowToNextDesktop`                         | Move window to next desktop     | Unavailable on Windows.                                                                             |
| `sys:moveWindowToPreviousDesktop`                     | Move window to previous desktop | Unavailable on Windows.                                                                             |
| `sys:moveWindowToNextScreen`                          | Move window to next screen      | Unavailable on Cinnamon and with the generic X11 backend.                                           |
| `sys:moveWindowToPreviousScreen`                      | Move window to previous screen  | Unavailable on Cinnamon and with the generic X11 backend.                                           |
| `sys:switchToNextDesktop`                             | Switch to next desktop          |                                                                                                     |
| `sys:switchToPreviousDesktop`                         | Switch to previous desktop      |                                                                                                     |
| `sys:showDesktop`                                     | Show desktop                    | Unavailable on GNOME.                                                                               |
| `sys:showOverview`                                    | Show window overview            | Unavailable with the generic X11 backend.                                                           |
| `sys:showAppLauncher`                                 | Open application launcher       | Unavailable with the generic X11 backend.                                                           |
| `sys:showClipboardHistory`                            | Show clipboard history          | On GNOME, Cinnamon, and with the generic X11 backend, requires a clipboard manager bound to Super+V. |
| `sys:turnOffScreen`                                   | Turn off screen                 |                                                                                                     |
| `sys:lockSession`                                     | Lock screen                     |                                                                                                     |
| `sys:switchToDesktopN` (in the list: N = 1…10)        | Switch to desktop N             | Unavailable on Windows.                                                                             |
| `sys:switchToKeyboardLayoutN` (in the list: N = 1…10) | Switch to keyboard layout N     | On KDE, Cinnamon, and with the generic X11 backend, only layouts 1–4 are available.                 |
| `sys:moveWindowToDesktopN` (in the list: N = 1…10)    | Move window to desktop N        | Unavailable on Windows.                                                                             |
| `sys:activateTaskManagerEntryN` (in the list: N = 1…10) | Activate taskbar item N       | On GNOME, items 1–9 are available. Unavailable on Cinnamon and with the generic X11 backend.        |

### How system wrappers work {#system-wrappers}

Wrappers around system functions are designed to provide a consistent experience across different operating systems and applications, and in some cases compensate for limitations of the native system functions.

#### Editing, tab, and zoom actions

`sys:copy`, `sys:cut`, `sys:paste`, `sys:undo`, `sys:redo`, `sys:selectAll`, `sys:find`, `sys:save`, `sys:print`, `sys:newTab`, `sys:closeTab`, `sys:reopenClosedTab`, `sys:nextTab`, `sys:previousTab`, `sys:zoomIn`, `sys:zoomOut`, `sys:zoomReset`, and `sys:toggleComment` pick the right shortcut on the fly — taking into account the operating system, active keyboard layout, and active window:

- **Non-standard layouts.** The letter or symbol key (`C`, `X`, `V`, `Z`, `A`, `F`, `S`, `/`, `=`, `-`, etc.) is matched to your active keyboard layout (for example, Dvorak or QWERTZ; `sys:zoomIn` looks for `=` or `+`, which matters on QWERTZ). If the active layout has no Latin letters (for example, Russian or Greek), Tecloid falls back to the standard physical QWERTY keys
- **OS differences.** For example, `sys:redo` sends `Ctrl+Shift+Z` on Linux and `Ctrl+Y` on Windows; tab switching (`sys:nextTab` / `sys:previousTab`) uses `Ctrl+PageDown` / `Ctrl+PageUp` in regular windows and Linux terminals, and `Ctrl+Tab` / `Ctrl+Shift+Tab` in Windows terminals
- **Terminals.** In terminals, standard `Ctrl` shortcuts control running programs (`Ctrl+C` interrupts a command, `Ctrl+Z` suspends it, `Ctrl+S` stops output), so Tecloid substitutes safe alternatives:
  - **`sys:cut`, `sys:selectAll`, `sys:find`, `sys:newTab`, and `sys:closeTab`** — send `Ctrl+…` in regular windows and `Ctrl+Shift+…` in terminals
  - **`sys:undo`, `sys:redo`, `sys:save`, `sys:print`, `sys:reopenClosedTab`, and `sys:toggleComment`** — ignored in terminals so control signals or unintended terminal actions aren't triggered by mistake
  - **`sys:zoomIn`, `sys:zoomOut`, and `sys:zoomReset`** — sent the same way in all windows
  - **`sys:copy` and `sys:paste`** — follow dedicated shortcut rules (see below)
- **Integrated terminals in editors and IDEs** (VS Code, JetBrains IDEs, etc.) belong to the editor's own window, so Tecloid sees them as a regular window and sends standard shortcuts

#### Text navigation and window switching

`sys:moveWordLeft/Right`, `sys:selectWordLeft/Right`, `sys:deleteWordBackward/Forward`, `sys:moveToLineStart/End`, `sys:selectToLineStart/End`, `sys:moveToDocumentStart/End`, and `sys:switchWindow` resolve to OS-standard chords (such as `Ctrl+ArrowLeft` or `Alt+Tab`). Because they work like ordinary key chords, the **[Hold modifiers](./layers#hold-modifiers)** (`holdModifiers`) option is available for them: when enabled on a layer key, the chord's modifier stays held while you hold the layer trigger — for example, `sys:switchWindow` keeps `Alt` held so you can cycle through windows with repeated presses, just like regular `Alt+Tab`.

#### Window manager and desktop actions

Window, workspace, display, and layout actions (`sys:closeWindow`, `sys:tileWindow*`, `sys:switchToDesktopN`, `sys:switchToKeyboardLayoutN`, `sys:showOverview`, `sys:lockSession`, etc.) are invoked directly through OS and desktop APIs — D-Bus / `kglobalaccel` on KDE Plasma, the Shell extension on GNOME, EWMH/XKB on X11, and Win32 on Windows (falling back to system shortcuts only where no direct API exists). Because of this, they don't depend on the active keyboard layout and generally work even if you've rebound or disabled the desktop's default hotkeys.

One exception is `sys:showClipboardHistory`: on desktop environments without a built-in clipboard history backend (GNOME, Cinnamon, generic X11), it sends `Super+V`.

### Copy, cut, and paste {#clipboard-actions}

Clipboard actions (`sys:copy`, `sys:cut`, `sys:paste`) have two additional behaviors.

#### Shortcut selection in terminals and when pasting

- **`sys:copy`** — sends `Ctrl+C` in regular windows. In most Linux terminals it sends `Ctrl+Shift+C`, while in Konsole, Yakuake (where `Ctrl+Shift+C` with no selection interrupts a running program), and Windows terminals it sends `Ctrl+Insert`. The same shortcut (`Ctrl+Insert`) is used on Linux if the active window cannot be detected
- **`sys:cut`** — sends `Ctrl+X` in regular windows, and `Ctrl+Shift+X` in terminals
- **`sys:paste`** — sends `Ctrl+V` in regular windows. On Linux, it follows the **Paste shortcut** setting (**Settings → Mapper → Text input**): in **Automatic** mode, regular windows receive `Ctrl+V` and terminals receive `Ctrl+Shift+V` (you can set a separate shortcut for terminals if needed, such as `Shift+Insert`). In Windows terminals it sends `Ctrl+V`

#### Waiting for clipboard updates after Copy and Cut

Applications often write copied text to the clipboard asynchronously — tens or hundreds of milliseconds after the shortcut is pressed. If you immediately switch a window, tab, or desktop, or paste right after `sys:copy` or `sys:cut`, the previous window may lose focus before writing to the clipboard, and the old contents will be pasted instead.

To prevent this, Tecloid briefly holds actions that follow **`sys:copy`** or **`sys:cut`**:

- **Outside macros**, only Tecloid's own wrappers wait:
  - System actions that switch focus, windows, desktops, or tabs (`sys:switchWindow`, `sys:switchToDesktopN`, `sys:moveWindowToDesktopN`, `sys:showOverview`, `sys:closeWindow`, `sys:minimizeWindow`, `sys:nextTab`/`sys:previousTab`/`sys:closeTab`/`sys:newTab`, `kde:`, `xdg:`, `app:`, etc.)
  - `sys:paste`
  - Running commands (`cmd:`)
  - Text input (`text:`) when the active input method uses the clipboard
- **Inside a macro**, **any next step** after `sys:copy` or `sys:cut` (except `pause:`) waits for the clipboard update, without guessing what that step does

Plain key shortcuts (`Ctrl+C`, `Ctrl+V`, `Ctrl+W`, `Ctrl+Tab`, `Alt+Tab`, etc.) as well as ordinary typing and navigation (arrows, `Enter`, letters) are never interpreted or delayed — their meaning varies across operating systems and apps (for example, `Ctrl+C` in a terminal interrupts the running process).

On **KDE Plasma (Wayland)**, **GNOME (Wayland, with extension v6+)**, **X11 (Cinnamon, etc.)**, and **Windows**, Tecloid tracks the clipboard ownership change itself (without reading its contents) and releases the hold as soon as the app updates the clipboard — typically within 10–40 ms, but no longer than 200 ms (for example, if no text was selected and the clipboard didn't change). In environments without such a signal, a short fixed 100 ms pause is used.
