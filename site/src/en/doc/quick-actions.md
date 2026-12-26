---
title: Quick actions menu
description: How to configure and open the quick actions menu to run actions, keyboard shortcuts, and built-in macros.
---
# Quick actions menu

The quick actions menu lets you run any action available in the [action picker](./actions), including system actions and inserting text snippets.

Configure it on the **Quick actions** page of the keymap you have open for editing.

You trigger quick actions through a popup, which you can [bind to open](#opening-quick-actions-popup) on any key combination.

## Editing the quick actions menu

On the **Quick actions** page of your open keymap, you can create pages of action cells. Each page has 15 cells, each mapped to a letter key on the left side of a QWERTY keyboard.

Page tabs sit along the top of the **Quick actions** screen. Below them are two columns: on the left is the 5-column by 3-row cell grid; on the right are controls for the page and the selected cell.

### Managing pages

- To create a page, click the [+] button to the right of the page tabs. The new page starts out unnamed
- To rename a page, click its name in the right column — or, if it doesn't have one yet, click the "Untitled" placeholder
- To delete a page, click the delete button to the right of the page name field
- To reorder pages, grab one of the page tabs with the mouse and drag it left or right
- To preview what the current page will look like in the quick actions popup, click the preview button to the right of the selected page's name

### Managing cells

- To assign an action to a cell, select it and open the "Action" field in the right column. Pick what the cell should do in the [action picker](./actions)
- The "Label" field is filled in automatically when you assign an action. It's a good idea to put a short description of what the action does here. If you clear this field, the popup shows the raw assigned action itself
- To clear a cell, click the [Clear cell] button to the right of the selected key's name
- Reorder cells by dragging them with the mouse. You can also drag a cell onto another page — the two cells will swap places
- Right-click a cell to open the context menu: **Copy**, **Cut**, **Paste**, and **Clear**. The same actions work from the keyboard with `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, and `Delete` (see [keyboard navigation](./interface#keyboard-navigation)). Copy, cut, and paste work both within a page and across pages, carrying both the action and its label. Paste replaces the target cell's contents, and cut also clears the source cell

## Opening the quick actions popup {#opening-quick-actions-popup}

To display the quick actions popup, assign an action to open it to a rule, a layer key, or a quick action cell. These actions are under the "Tecloid" category:

- "Show Quick Action Menu page N" — opens page number N
- "Show Quick Action Menu on the last used page" — opens the popup on whichever page you last opened or switched to

Their IDs are `app:showQuickMenuN` and `app:showQuickMenuRecent` (see the [Action reference](./action-reference)).

You can also open the quick actions popup from the Tecloid system tray menu (the "Quick actions" item opens the last used page).

::: info ℹ️ Bound to page position
An action with a page number opens the quick actions page at that position, not a specific page. If you reorder pages — for example, swapping page 1 and page 2 — invoking the popup for page 1 will show whichever page is now first. When you delete a page, subsequent pages shift down to fill the gap.
:::

## The quick actions popup

The popup is a menu that opens in the center of the screen. Its header shows the current page's name, the current page index, and a close button.

The main area contains a 5×3 grid of buttons for picking an action on the current page. You can select one either by pressing one of the 15 keys — **Q W E R T**, **A S D F G**, **Z X C V B** — or by clicking it with the mouse. These letters refer to the physical keys printed with QWERTY labels. Key positions don't depend on the active keyboard layout, so you don't need to switch layouts before opening the menu.

When you select an action cell, the popup closes and then the action runs. If the action simulates key presses or inserts text, those go to the window that was active before the popup opened. There may be a brief delay between selecting the cell and the text being pasted.

### Popup shortcuts

- `Esc` — closes the popup
- `Tab`/`Shift+Tab`, `PageUp`/`PageDown` — cycles through pages
- Keys `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9`, `0` — jump to pages 1 through 10

::: info ℹ️ How to open the popup in the LHC keymap
In the [LHC](./lhc) keymap, the quick actions popup opens on page 1 with a short press of the `App` key — on the keyboard, that's the left Win key (`MetaLeft`).
:::

### Pressing the popup shortcut again

If the popup is already open and you press the key that opened it again — or a key bound to open the popup on the last used page — it switches to the next page, just like pressing `Tab`. A key bound to a different specific page jumps straight to that page.

## Usage ideas

- The most obvious use is a page for system actions like sleep, turn off screen, toggle fullscreen, take a screenshot, and so on. You can see an example page like this in the [LHC keymap](https://github.com/bozonx/tecloid/blob/main/crates/tecloid-core/assets/lhc1.tecloid-keymap)
- You can put together a page of frequently used text snippets for different situations — for example, working with AI agents. Check out [this page](./snippets) for ideas
- The quick actions menu is also great for holding keyboard shortcuts for the apps you use. It makes the most sense to put shortcuts you don't hit very often here: you can spot them visually instead of memorizing them all

- You don't have to organize pages strictly by type (like "snippets" or "system actions"). You can also group actions by workflow — a page of actions and snippets for client work, for your CRM or issue tracker, for coding, for calls, and so on
- If you only have a few pages, you can reach page 2 or even page 3 simply by pressing the page-1 shortcut twice or three times. Once you have more pages, consider binding separate keys to specific page numbers — or a key for page 4, from which repeated presses step on to pages 5 and 6
