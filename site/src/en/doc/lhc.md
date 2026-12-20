---
title: Left Hand Control Keymap
description: An introduction to the Left Hand Control keymap by Ivan K.
---
# Left Hand Control Keymap {#left-hand-control}

Author: Ivan K.

The name Left Hand Control (LHC for short) speaks for itself — it is a keymap built around the left hand: all computer control and text editing are handled by your left hand, while your right hand rests on the mouse by default and moves to the keyboard only to type text.

Left Hand Control is a complete rethink of how you work with a keyboard — specifically, everything that is *not* typing text. That is the boundary of LHC: it handles shortcuts, layers, symbols, macros, and actions, not text-entry layouts. As a result, Left Hand Control is fully compatible with touch typing, ergonomic layouts like Dvorak and Colemak, and any keyboard layout for any language.

Please read the recommendations for [getting started with LHC](./lhc-recommendations#getting-started). That page also includes a suggested [LHC learning plan](./lhc-recommendations#learning-plan). You can also inspect the [JSON](https://github.com/bozonx/tecloid/blob/main/crates/tecloid-core/assets/LHC1_by_Ivan_K.json) for this keymap.

## Goals of Left Hand Control {#goals}

Left Hand Control is the result of a year and a half of research and experimentation by Ivan K to find the optimal placement for every element of a keymap: symbols, macros, actions, and layer triggers.

The main goals were:

- **Dramatically reduce how often your right hand leaves the mouse for the right side of the keyboard** by moving shortcuts and macros to the left side. This finally resolves the right-hand conflict (should the right hand live on the mouse or on the keyboard?): in LHC, the right hand's home position is the mouse, and it moves to the keyboard only when you need to type.
- **Rework inefficient operating-system shortcuts** that cause great modern OS features, such as virtual desktops, to go unused.
- **Provide a set of text-editing macros** that replace awkward standard shortcuts requiring you to reach for the arrow cluster. Even better, these text macros turn the simplest text editor — or even a browser input field — into a power editor.
- **Standardize symbol placement** on dedicated layers so symbols always live in the exact same positions regardless of the active keyboard layout.
- **Build a keymap** that works well on **both traditional and split keyboards**. LHC works great on any keyboard, though [peak comfort](./lhc-recommendations#keyboard-recommendations) comes from split keyboards or traditional boards with a short spacebar.
- Make [**virtual desktops**](#virtual-desktops) effortless and genuinely useful in everyday work.

All of this boosts efficiency. Just as importantly, LHC cuts down the fatigue that builds up over a long day at the computer from tiny moments of friction every time you hit an obstacle, such as:

- pressing needlessly awkward or complex key combinations;
- remembering scattered, historically arbitrary shortcuts across layers;
- pulling your hand off the home row for a shortcut and then having to feel your way back while touch typing;
- moving your right hand back and forth because certain hotkeys live on the right side of the keyboard.

Beyond those practical goals, there are subjective meta-goals:

- eliminating the feeling that you are constantly fighting your computer;
- achieving a sense of harmony between human and computer;
- helping you stay in a state of flow by removing interruptions that pull you out of it.

Ultimately, the aim is for the computer to feel like an extension of your own thinking. The author of LHC believes this is achievable with today's technology simply by rethinking how we control and feed input to our computers — no waiting required for brain–computer interfaces that let us type at the speed of thought.

## Core Principles of Left Hand Control {#principles}

- **Fewer right-hand trips** — as the name implies, LHC prioritizes the left hand, so the right hand stays mostly on the mouse and moves to the keyboard only to type. It also reduces right-hand travel by offering text navigation on the right side of the `Edit` layer and keyboard-based selection on the `Select` layer.
- **Language-layout independent** — every symbol and punctuation mark stays in the same place across all keyboard layouts.
- **At most two keys per combination** — LHC never uses chords of more than two keys: every combination is either a single key or a layer trigger plus a key on that layer.
- **Active use of the thumbs** — on standard keymaps, thumbs mostly just hit the spacebar; in LHC, they do a lot more work.
- **No unreachable keys off the home row.** The only exception is `Escape`, which may sit too far away depending on your keyboard, though there are [recommendations for remapping it](./lhc-recommendations#escape-key). All of LHC fits into just 42 keys (aside from `Escape` and the optional number row): 3 thumb keys and 18 finger keys per hand.
- **The top number row is not used for typing digits**, because it is hard to reach with the common posture where your wrists rest on the desk rather than hovering ergonomically above it. In LHC, digits live on the [Symbols](#layer-symbols) layer under the right-hand letter keys.
- **A gentle learning curve** — LHC is an addition rather than a replacement for your standard keymap, so you can adopt it right away without breaking your existing workflow, picking up new features layer by layer.

### Standardized Hand and Finger Position {#hand-position}

- Your right hand rests on the mouse by default and moves to the right side of the keyboard only when typing text. Your left hand always stays on the left side of the keyboard.
- Your left thumb rests over the `Desktop` key (`AltLeft`, just to the left of `Space`) by default; while typing, both thumbs rest over the spacebar, one on each side.
- Your other fingers always stay on the home row without shifting away, so all typing and computer control happens within easy finger reach.
- Finger numbering and home-row placement match standard touch typing. On a QWERTY layout, for example:
  - Left hand:
    - finger 1 — `F`
    - finger 2 — `D`
    - finger 3 — `S`
    - finger 4 — `A`
  - Right hand:
    - finger 1 — `J`
    - finger 2 — `K`
    - finger 3 — `L`
    - finger 4 — `'`

### 4 Virtual Desktops {#virtual-desktops}

LHC encourages working across four virtual desktops, each with a dedicated purpose and its own set of apps:

1. Desktop 1 — **Notes**. Keep your note-taking and task app here: Obsidian, Zettel Notes, etc.
2. Desktop 2 — **Browser**. Keep your main web browser open here.
3. Desktop 3 — **Work**. Do your main work in apps like your IDE, DAW, video editor, etc.
4. Desktop 4 — **Files**. Keep your file manager open here — ideally one with tabs, such as Dolphin — along with any other apps that don't fit into the main groups.

## Trigger Keys and Their Functions {#trigger-keys}

In LHC, each layer has a name, and that same name belongs to its [layer trigger](./glossary#layers) key. These names are worth memorizing, as every key has a fixed position on the keyboard.

Here are all the trigger keys, going counterclockwise:

### Select {#trigger-select}

- Location: `Tab`
- Layer: [Select](#layer-select), with macros for selecting text and advanced editing
- Single press: types `Tab`

### Edit {#trigger-edit}

- Location: `CapsLock`
- Layer: [Edit](#layer-edit), for text editing and mouseless navigation
- Single press: **pastes from the clipboard**

### `ShiftLeft` {#trigger-shiftleft}

- Hold: acts as a regular `Shift`
- Single press: types `Enter`

### App {#trigger-app}

- Location: the key to the left of `AltLeft`, usually `MetaLeft`
- Hold: acts as a regular `Control` (in app-specific keymaps you can replace this layer with your own and put the app's shortcuts there)
- Single press: opens the **first page of the quick actions menu**

### Desktop {#trigger-desktop}

- Location: `AltLeft`
- Layer: [Desktop](#layer-desktop), for desktop and window management
- Single press: **copy**
- Double press: **cut**

### Symbols {#trigger-symbols}

- Location: `AltRight`
- Layer: [Symbols](#layer-symbols), for symbols and digits
- Single press: types `,`
- Double press: types `.`

### F-keys {#trigger-f-keys}

- Location: the key to the right of `AltRight`, usually `ContextMenu` or `ControlRight`
- Layer: [F-keys](#layer-f-keys), for additional symbols, emoji, and `F1`–`F12`
- Single press: types `.`

### `ShiftRight` {#trigger-shiftright}

- Hold: acts as a regular `Shift`
- Single press: types a **minus** (`-`)

### Additional Notes {#additional-keys}

- The spacebar has no extra function — it simply types a space as usual.
- `Escape` works as usual (you can [remap it](./lhc-recommendations#escape-key) on keyboards where it is awkwardly placed or missing).
- The number row is not used for typing digits, but on the [Select](#layer-select) layer keys `1`–`9` switch keyboard layouts by index, and on the [Desktop](#layer-desktop) layer the same keys activate apps by their position on the taskbar.
- So you don't lose access to `Alt`, it is recommended to remap `AltLeft` to `ControlLeft`, and `MetaLeft` to `ControlRight`.

## Layers {#layers}

The layers are not as hard to memorize as they might look: there are only 5 of them, and most essentials sit on the left side. Memorizing them is much easier because keys are grouped logically within each layer, and several groups mirror each other across layers.

Browse the layers below and pick what will help you right away — start learning those keys first. In general, starting with the left sides of the [Symbols](#layer-symbols) and [Desktop](#layer-desktop) layers gives you the biggest immediate payoff.

## Select Layer {#layer-select}

This layer contains macros for selecting text and editing it with copy, cut, and paste.

### Left Side {#select-left}

The main group sits under fingers 2 and 3. `W` and `E` act like compass directions: **W** for west (left), **E** for east (right):


| Finger 3 (left / west)                              | Finger 2 (right / east)                            |
| --------------------------------------------------- | -------------------------------------------------- |
| `KeyW` — cut everything from cursor to line start   | `KeyE` — cut everything from cursor to line end    |
| `KeyS` — copy everything from cursor to line start  | `KeyD` — copy everything from cursor to line end   |
| `KeyX` — replace everything from cursor to line start | `KeyC` — replace everything from cursor to line end |


#### Other Keys {#select-other-keys}

- `KeyQ` — Undo
- `KeyR` — `PageDown`
- `KeyT` — `PageUp`
- `KeyA` — sends `Control+Slash`, commonly used in IDEs to toggle code comments
- `KeyF` — macro to cut the entire line including its newline (placed in the same spot as line deletion via `Control+Shift+KeyK` on the Edit layer; use this macro if the Edit-layer shortcut doesn't work in a particular app)
- `KeyG` — select the entire line
- `KeyZ` — Redo (also available via `Shift+Tab+KeyQ`). Tecloid sends `Control+KeyY` on Windows or `Control+Shift+KeyZ` on Linux
- `KeyV` — replace the entire line with the clipboard contents
- `KeyB` — replace the current word with the clipboard contents

### Right Side {#select-right}

The right side largely mirrors the right side of the [Edit](#layer-edit) layer, making it easy to remember.

Groups:


| Action 1                               | Action 2                              |
| -------------------------------------- | ------------------------------------- |
| `KeyY` — select to start of line       | `KeyO` — select to end of line        |
| `KeyN` — select word to the left       | `Period` — select word to the right   |
| `KeyP` — select 5 lines up             | `Slash` — select 5 lines down         |
| `KeyU` — select one screen down        | `KeyI` — select one screen up         |


The home row also mirrors the [Edit](#layer-edit) layer:

- `KeyH` — select character to the left
- `KeyJ` — select down one line
- `KeyK` — select up one line
- `KeyL` — select character to the right
- `Quote` — select the word under the cursor

Other keys:

- `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9` — switch to the keyboard layout at that ordinal position in the system

## Edit Layer {#layer-edit}

This layer holds text-editing and navigation macros.

### Left Side {#edit-left}

The main groups here are paired actions on the top and bottom rows.


| Top row                                                                                                                                    | Bottom row                                                                                                                               |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `KeyQ` — insert a blank line above the current line and move the cursor there (works best from the middle or end of the current line)      | `KeyZ` — insert a blank line below the current line and move the cursor there                                                            |
| `KeyR` — paste the clipboard contents above the current line (works best from the middle or end of the current line)                       | `KeyV` — paste the clipboard contents below the current line (mnemonic: `V` looks like an arrow pointing down)                           |
| `KeyT` — jump to the start of the document (mnemonic: **T**op)                                                                             | `KeyB` — jump to the end of the document (mnemonic: **B**ottom)                                                                          |


The home row mostly contains line actions:

- `KeyA` — open the emoji popup on its first page (pressing again cycles to the next page and wraps around)
- `KeyS` — cut the line without removing its newline (mnemonic: **S**trip)
- `KeyD` — duplicate the line (mnemonic: **D**uplicate)
- `KeyF` — delete the entire line by sending `Control+Shift+KeyK`. Some editors and IDEs support this out of the box; if yours doesn't, bind `Control+Shift+KeyK` to line deletion in its settings
- `KeyG` — copy the entire line to the clipboard

Word operations:

- `KeyW` — delete the left part of the word or the previous word (mnemonic: **w**est — left)
- `KeyE` — delete the right part of the word or the next word (mnemonic: **e**ast — right)
- `KeyX` — cut the word (cursor can be at the start or in the middle of the word, not at the end; mnemonic: standard cut uses `KeyX`)
- `KeyC` — copy the word to the clipboard (cursor can be at the start or in the middle of the word, not at the end; mnemonic: standard copy uses `KeyC`)

Other keys:

- `Space` — sends `Backspace`
- `AltLeft` (Desktop) — sends `Delete`
- `MetaLeft` (App) — cut to clipboard (handy if you dislike double-pressing `Desktop`)

::: tip 💡
To remember this pair, picture `Space` trying to eat `Desktop` and `Desktop` trying to eat `Space`.
:::

### Right Side {#edit-right}

Groups:


| Action 1                                          | Action 2                                         |
| ------------------------------------------------- | ------------------------------------------------ |
| `KeyY` — `Home`                                   | `KeyO` — `End`                                   |
| `KeyN` — jump one word left                       | `Period` — jump one word right                   |
| `KeyP` — move 5 lines up                          | `Slash` — move 5 lines down                      |
| `KeyU` — move cursor to the end of the line below | `KeyI` — move cursor to the end of the line above |
| `KeyM` — move cursor to the start of the line below | `Comma` — move cursor to the start of the line above |


The home row provides Vim-style arrow navigation:

- `KeyH` — left
- `KeyJ` — down
- `KeyK` — up
- `KeyL` — right
- `Quote` — right + space (handy for stepping out of brackets or quotes)

Notice that the column under finger 1 moves downward, while the column under finger 2 moves upward.

## Desktop Layer {#layer-desktop}

Everything related to managing the desktop environment lives here.

### Left Side {#desktop-left}

Switching [virtual desktops](#virtual-desktops):

- `KeyF` — Desktop 1 (Notes)
- `KeyD` — Desktop 2 (Browser)
- `KeyS` — Desktop 3 (Work)
- `KeyA` — Desktop 4 (Files)

Switching keyboard layouts:

- `KeyV` — first keyboard layout
- `KeyC` — second keyboard layout
- `KeyX` — third keyboard layout

Other keys:

- `KeyW` — sends `Control+KeyA` (select all)
- `KeyT` — toggle always-on-top for the active window
- `KeyG` — move the active window to the next virtual desktop
- `KeyZ` — take a screenshot (`PrintScreen`)
- `KeyB` — show clipboard history
- `Tab` — application switcher carousel (standard `Alt+Tab`)
- `CapsLock` — switch directly to the previous application
- `ShiftLeft` — sends `ShiftLeft+Enter`
- `Enter` — toggle Caps Lock
- `Backspace` — turn off the screen

::: info ℹ️
`KeyQ`, `KeyE`, `KeyR`, and `MetaLeft` are reserved for an AI companion for text work and voice input (a separate, not-yet-released app from the developer of Tecloid).
:::

::: info ℹ️
`Desktop+CapsLock` switches straight to the previous app without the switcher animation, unlike `Desktop+Tab`, which cycles through the animated app switcher. This usually works out of the box.
:::

### Right Side {#desktop-right}

Groups:


| Action 1                               | Action 2                                |
| -------------------------------------- | --------------------------------------- |
| `KeyU` — minimize window               | `KeyI` — maximize window                |
| `KeyO` — zoom out                      | `KeyP` — zoom in                        |
| `KeyN` — decrease screen brightness    | `KeyM` — increase screen brightness     |
| `Comma` — decrease speaker volume      | `Period` — increase speaker volume      |


Home row keys:

- `KeyH` — tile window to the left
- `KeyJ` — tile window to the bottom
- `KeyK` — tile window to the top
- `L` — tile window to the right
- `Semicolon` — maximize window vertically
- `Quote` — maximize window horizontally

Other keys:

- `KeyY` — behaves like `Alt+F4`, closing the active window
- `Slash` — mute/unmute speakers
- `ShiftRight` — mute/unmute microphone
- `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9` — activate the app at that position on the system taskbar

## Symbols Layer {#layer-symbols}

### Left Side {#symbols-left}

```
< { [ ( |
# : ! ? &
$ ` ' " @
```

#### Top Row: Opening Brackets {#symbols-top-row}

- `KeyQ` — `<`
- `KeyW` — `{`
- `KeyE` — `[`
- `KeyR` — `(`
- `KeyT` — `|`

The brackets follow three ideas:

- Opening brackets live on the Symbols layer, and closing brackets live on the [F-keys](#layer-f-keys) layer, which makes them easy to remember.
- `<>` is grouped with the brackets because it is used that way all the time, for instance in `<HTML>` tags.
- To remember the order, look at `< { [ ( |` — there is a visual progression. Picture `|` as a flattened bracket; moving left, each bracket bends farther outward to the left.

#### Home Row {#symbols-home-row}

- `KeyA` — `#`
- `KeyS` — `:`
- `KeyD` — `!`
- `KeyF` — `?`
- `KeyG` — `&`

The logic here:

- `: ! ?` are the most frequent punctuation marks after the period and comma. They are ordered from most to least frequent moving right to left: the question mark is the most common of the three, followed closely by the exclamation mark.
- `#` is quick to memorize if you write Markdown, where it marks headings. In fact, `#` sparked the original idea for LHC: the author got tired of switching keyboard layouts just to type `#` while writing Markdown in his native language.
- `&` sits directly under `|` because both are boolean operators in programming.

#### Bottom Row {#symbols-bottom-row}

- `KeyZ` — `$`
- `KeyX` — `` ` ``
- `KeyC` — `'`
- `KeyV` — `"`
- `KeyB` — `@`

Here:

- The quote marks are grouped together. The "fullest" quote mark — the double quote `"` — sits under finger 1, the single quote `'` sits to its left, and the backtick `` ` `` sits farthest left.
- `$` and `@` simply need to be memorized — there is no strict rule behind them. If it helps, notice that on QWERTY `#` and `$` sit side by side; in LHC they stay together, just stacked vertically.

### Right Side {#symbols-right}

```
^ 7 8 9 + -
* 4 5 6 = %
0 1 2 3 / _
```

Most of the right side is a numpad, which is effortless to learn — it copies a full-size keyboard's numpad, with `1` in the bottom-left corner and `0` right to its left.

- `0` — `KeyN`
- `1` — `KeyM`
- `2` — `Comma`
- `3` — `Period`
- `4` — `KeyJ`
- `5` — `KeyK`
- `6` — `KeyL`
- `7` — `KeyU`
- `8` — `KeyI`
- `9` — `KeyO`

The remaining symbols surrounding the numpad are for math, except `_`:

- `^` — `KeyY`
- `+` — `KeyP`
- `-` — `BracketLeft` — a duplicate minus key so you can type math expressions without releasing the Symbols trigger
- `*` — `KeyH`
- `=` — `Semicolon`
- `%` — `Quote`
- `/` — `Slash`
- `_` — `ShiftRight`

Unfortunately, there isn't a neat mnemonic for all of these, so you just have to learn them. One loose pattern: the top-left corner (`^ + *`) holds operators that tend to make numbers larger, while the bottom-right corner (`- % /`) holds operators that make them smaller.

## F-keys Layer {#layer-f-keys}

This layer mirrors much of the Symbols layer. It also includes emoji designed for [task lists and note-taking](./markemo).

### Left Side {#f-keys-left}

```
>  }  ]  )  ☝️
№  ;  ‼️ ❓ ❌
€  ~  ⏩ ✅ ℹ️
```

#### Top Row {#f-keys-top-row}

This row holds the closing brackets, directly mirroring the opening brackets on the [Symbols](#symbols-top-row) layer.

- `KeyQ` — `>`
- `KeyW` — `}`
- `KeyE` — `]`
- `KeyR` — `)`
- `KeyT` — `☝️`

#### Home Row {#f-keys-home-row}

- `KeyA` — `№`
- `KeyS` — `;`
- `KeyD` — `‼️`
- `KeyF` — `❓`
- `KeyG` — `❌`

`№` mirrors `#` on the [Symbols](#layer-symbols) layer, `;` mirrors `:`, and the emoji `‼️` and `❓` mirror `!` and `?`.

#### Bottom Row {#f-keys-bottom-row}

- `KeyZ` — `€`
- `KeyX` — `~`
- `KeyC` — `⏩`
- `KeyV` — `✅`
- `KeyB` — `ℹ️`

`€` sits in the same spot as `$` on the Symbols layer, and `~` shares the position of `` ` `` (matching English QWERTY, where tilde and backtick live on the same key).

The checkmark `✅` visually resembles the letter `V`, and `ℹ️` sits in the same place as `@` on the [Symbols](#layer-symbols) layer (think *internet* / *information*).

### Right Side {#f-keys-right}

```
F12 F7 F8 F9 ⬆️ ⬇️
F11 F4 F5 F6 ≠ ⚡
F10 F1 F2 F3 \ 👀
```

The right side is mostly function keys: `F1`–`F9` match digits `1`–`9` on the [Symbols](#layer-symbols) layer, `F10` sits where `0` is, and `F11` and `F12` continue upward in ascending order above `F10`.

- `F1` — `KeyM`
- `F2` — `Comma`
- `F3` — `Period`
- `F4` — `KeyJ`
- `F5` — `KeyK`
- `F6` — `KeyL`
- `F7` — `KeyU`
- `F8` — `KeyI`
- `F9` — `KeyO`
- `F10` — `KeyN`
- `F11` — `KeyH`
- `F12` — `KeyY`

Symbols and emoji:

- `⬆️` — `KeyP`
- `⬇️` — `BracketLeft`
- `≠` — `Semicolon`
- `⚡` — `Quote`
- `\` — `Slash`
- `👀` — `ShiftRight`

`≠` and `\` sit in the same spots as `=` and `/` on the Symbols layer.

## Emoji Menu {#emoji-menu}

The LHC keymap includes 2 emoji pages:

The first page contains the [MarkEmo](./markemo) emoji for working with text and task lists:

```
☕ 🎯 👀 ⏰ ☝️
🪶 💪 ‼️ ❓️️️ ❌
⬇️ ⬆️ ⏩ ✅ ℹ️
```

The second page contains a set of frequently used chat emoji (in the author's opinion):

```
🔥 💯 🤝 👍 👌
😅 😉 😂 😁 😆
🤦 🤷‍♂️ 🤔 🤯 😘
```

If this set doesn't suit you, swap them out for your own favorites.

::: tip 💡
Press `Edit+KeyA` to open the first page, or press `Edit+KeyA` twice to jump to the second page.
:::

## Quick Actions Menu {#quick-actions-menu}

The LHC keymap includes 2 quick actions pages:

1. Example text snippets. You are encouraged to customize this page to fit your workflow — see [Text Snippets](./snippets) for details.
2. A set of system actions. You can customize these too, swapping out anything you don't use — for example, replacing `D` (Overview) with another action like show desktop (`sys:showDesktop`).

::: tip 💡
Press `App` to open the first page, or press `App` twice to open the second page of quick actions.
:::

---

Next, check out the [LHC customization recommendations and suggested learning plan](./lhc-recommendations).
