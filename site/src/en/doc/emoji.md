---
title: Emoji, symbols, and short phrases
description: How to configure and open the menu for inserting emoji, symbols, and short phrases.
---
# Emoji, symbols, and short phrases

The emoji menu isn't just for emoji — you can also use it to insert any other symbols, including kaomoji and short snippets of text.

Configure the emoji and symbol menu on the **Emoji** page of the keymap you have open for editing.

You insert emoji and symbols through a popup, which you can [bind to open](#opening-emoji-popup) on any key combination.

![Tecloid 5×3 emoji popup menu](/media/feature-popups-poster.webp)

## Editing the emoji and symbols menu

On the **Emoji** page of your open keymap, you can create pages of emoji or other symbols. Each page has 15 cells, each mapped to a letter key on the left side of a QWERTY keyboard.

Page tabs sit along the top of the **Emoji** screen. Below them are two columns: on the left is the 5-column by 3-row cell grid; on the right are controls for the page and the selected cell, along with a library of sample emoji, kaomoji, UTF symbols, and short phrases.

### Managing pages

- To create a page, click the [+] button to the right of the page tabs. The new page starts out unnamed
- To rename a page, click its name in the right column — or, if it doesn't have one yet, click the "Untitled" placeholder
- To delete a page, click the delete button to the right of the page name field
- To reorder pages, grab one of the page tabs with the mouse and drag it left or right
- To preview what the current page will look like in the emoji popup, click the preview button to the right of the selected page's name

### Managing cells

- To assign a value to a cell, select it first, then either pick an item from the sample library — it will be placed in the cell's value field — or type your own value directly into that field
- To clear a cell, click the [Clear] button to the right of the cell value input field
- Reorder cells by dragging them with the mouse. You can also drag a cell onto another page — the two cells will swap places
- Right-click a cell to open the context menu: **Copy**, **Cut**, **Paste**, and **Clear**. The same actions work from the keyboard with `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, and `Delete` (see [keyboard navigation](./interface#keyboard-navigation)). Copy, cut, and paste work both within a page and across pages. Paste replaces the target cell's contents, and cut also clears the source cell

::: info ℹ️
Each cell holds up to 64 KiB of UTF-8 text. A value containing only spaces is not saved — such a cell is treated as empty.
:::

::: info ℹ️ Not all emoji are cross-platform
The cell library mostly includes cross-platform color emoji. If you paste your own emoji, keep in mind that they may not be cross-platform and might not display on other operating systems.
:::

## Opening the emoji popup {#opening-emoji-popup}

To display the emoji picker popup, assign an action to open it to a rule, a layer key, or a quick action cell. These actions are under the "Tecloid" category:

- "Show Emoji & Symbols menu page N" — opens page number N
- "Show Emoji & Symbols menu on the last used page" — opens the popup on whichever page you last opened or switched to

Their IDs are `app:showEmojiMenuN` and `app:showEmojiMenuRecent` (see the [Action reference](./action-reference)).

::: info ℹ️ Bound to page position
An action with a page number opens the emoji page at that position, not a specific page. If you reorder pages — for example, swapping page 1 and page 2 — invoking the popup for page 1 will show whichever page is now first. When you delete a page, subsequent pages shift down to fill the gap.
:::

## The emoji popup

The popup is a menu that opens in the center of the screen. Its header shows the current page's name, the current page index, and a close button.

The main area contains a 5×3 grid of buttons for picking an emoji on the current page. You can select one either by pressing one of the 15 keys — **Q W E R T**, **A S D F G**, **Z X C V B** — or by clicking it with the mouse. These letters refer to the physical keys printed with QWERTY labels. Key positions don't depend on the active keyboard layout, so you don't need to switch layouts before opening the menu.

Once you pick a cell, its contents are inserted into the window that was active before the popup opened — a text editor, browser, or any other program.

How Tecloid types the chosen text is configured in [Settings → Mapper → Text input](./settings#text-input); for details, see [Text input](./advanced#text-input) on the advanced page. If a character isn't inserted, see [Troubleshooting](./troubleshooting#text-and-emoji-input).

### Popup shortcuts

- `Esc` — closes the popup
- `Tab`/`Shift+Tab`, `PageUp`/`PageDown` — cycles through pages
- Keys `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9`, `0` — jump to pages 1 through 10

::: info ℹ️ How to open the popup in the LHC keymap
In the [LHC](./lhc) keymap, the emoji menu popup opens with `Edit+KeyA` — on the keyboard, that's `CapsLock+KeyA`.
:::

### Pressing the popup shortcut again

If the popup is already open and you press the key that opened it again — or a key bound to open the popup on the last used page — it switches to the next page, just like pressing `Tab`. A key bound to a different specific page jumps straight to that page.

## Usage ideas

Beyond emoji and kaomoji, the most obvious use for this menu is inserting typographic characters and symbols that usually aren't on keyboards but come up often — for example `→`, `•`, `…`, `€`, `≤`, `≥`, `≠`, `½`, `¼`.

For ideas on how to fill out your emoji pages, check out the [LHC keymap](./lhc#emoji-menu).

Tecloid and LHC author Ivan K also recommends trying the [emoji-based method for working with texts and to-do lists](./markemo).
