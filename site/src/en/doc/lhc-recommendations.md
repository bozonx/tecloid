---
title: Guide to using, customizing, and learning Left Hand Control
description: Tips on setup, choosing a keyboard, adapting LHC to different keyboard layouts, and learning the Left Hand Control keymap step by step.
---
# Guide to using, customizing, and learning Left Hand Control

For an overview of the keymap itself, see [Left Hand Control keymap](./lhc).

## Getting started {#getting-started}

To add the Left Hand Control (LHC) keymap to Tecloid, open the **Keymaps** page, click [+ Left Hand Control], and then click [Create] in the dialog.

Next, check the bottom-row key layout on your keyboard as described below.

### Remap the bottom-row keys

LHC assumes the standard bottom-row key order around the spacebar: `[MetaLeft] [AltLeft] [Space] [AltRight] [ContextMenu]`. If your keyboard uses a different order, you will need to remap those triggers.

Start by checking the [F-keys layer trigger](./lhc#trigger-f-keys). If the second key to the right of your spacebar is not a context-menu key — for example, if it is [Ctrl], which is common on laptops — edit your new keymap, go to the **Rules** page, find the rule triggered by `ContextMenu`, and change its trigger to `ControlRight` (or whichever physical key sits second to the right of your spacebar).

Do the same for the second key to the left of your spacebar: if it isn't [Win], remap the rule triggered by `MetaLeft`.

Finally, check the keys immediately to the left and right of the spacebar. They are usually Alt keys; if not, remap the rules triggered by `AltLeft` and `AltRight`.

### Bind line deletion in your text editors

With the mapper enabled and LHC active, test whether `Edit+D` deletes the entire current line in your text editor. If it doesn't, open your editor or IDE settings and bind `Ctrl + Shift + K` to delete line.

::: info ℹ️
`Ctrl + Shift + K` is the default line-deletion shortcut in some editors, but unfortunately not all of them, so you may need to assign it manually. That is the shortcut Tecloid sends when you press `Edit+D` with LHC active.
:::

### Add `Ctrl` layer shortcuts if needed {#ctrl-recommendations}

By default, LHC leaves the `Ctrl` layer untouched so it doesn't break existing habits, but there are a few functions that Ivan K (the author of LHC) recommends adding:

| Trigger             | Action            | Description                                                                |
| ------------------- | ----------------- | -------------------------------------------------------------------------- |
| `MetaLeft+KeyQ`     | `sys:closeWindow` | Close the window, just like clicking the [×] close button in the title bar |
| `MetaLeft+KeyA`     | `sys:nextTab`     | Switch to the next tab                                                     |
| `MetaLeft+CapsLock` | `sys:previousTab` | Switch to the previous tab                                                 |

::: tip 💡
If you replaced the `Ctrl` layer on the `App` key with your own layer, simply place these actions on your layer.
:::

## Keyboard recommendations {#keyboards}

LHC works on any keyboard, but a few hardware choices will give you the best experience.

### Traditional (unibody) keyboards

Traditional keyboards are laptop keyboards and standalone one-piece boards with staggered rows.

In general, for serious work a standalone keyboard is better than a laptop keyboard. Look for standard-sized keys, durable switches, crisp tactile feedback, and enough actuation force that keys don't trigger accidentally under the weight of your resting fingers.

Even better, because LHC puts your thumbs to heavy use, a keyboard with a short spacebar makes a huge difference in comfort.

#### Short spacebar

The problem on many regional keyboards is that the spacebar is overly wide. Reaching the keys on either side without shifting your hand forces your thumbs to curl sharply inward — especially for the second key out from the spacebar: [Win] on the left and [Menu] on the right.

As LHC grows more popular, short-spacebar keyboards may become easier to find. In the meantime, consider a Japanese-layout keyboard, which typically comes with a narrow 2.5u–4u spacebar (1u is the width of a standard letter or number key).

### Split keyboards

Split keyboards separate the left and right halves for each hand. They avoid the spacebar problem entirely — the spacebar is usually the same width as other keys, and there are two or more comfortable thumb keys on each side.

Their trade-off is fewer keys overall: they often omit the cluster near `Enter`, the function row, and on some minimalist models even the number row and `Escape`.

Missing keys are not an issue for LHC, because it packs everything from a standard layout — and much more — into the keys your fingers already reach without leaving the home row. All of LHC fits on 42 keys, so even minimalist boards work great. The only real snag is a missing `Escape` key; see the solutions below.

## Solving the `Escape` key {#escape-key}

On standard keyboards, `Escape` sits in the top-left corner so you can hit it without worrying about missing.

On split keyboards that include a number row, `Escape` is conveniently placed to the left of `1`. That's a great spot, so there is no need to move it.

If your keyboard has an extra row above the numbers (an F-row), reaching `Escape` is less comfortable. It's up to you whether to leave it there or move it somewhere closer (see below).

If you use a minimalist board with no rows above the letters at all, you will definitely need to place `Escape` elsewhere.

There is no single right answer, just several good options — pick one or invent your own:

- If you rarely open the quick actions menu, put `Escape` on the [App](./lhc#trigger-app) key. You can move quick actions to the standard [Ctrl layer](#unused-ctrl-keys), such as `Ctrl + A`, giving you a nice pair: `App + A` for quick actions and `Edit + A` for emoji.
- Put `Escape` itself on the standard `Ctrl` layer — for instance, on `Ctrl + A`. Since `Escape` isn't pressed constantly, putting it behind a modifier can work well, even if it feels unusual at first.
- Put `Escape` on double-pressing `Desktop` if you don't use that gesture for cut (cut is also available on `Edit + App`).
- On split keyboards without a number row, put `Escape` on one of the extra thumb keys that these boards commonly offer.

## Reusing unused keys on the standard `Ctrl` layer {#unused-ctrl-keys}

Because LHC takes over many standard shortcuts, several keys on the regular `Ctrl` layer become free to reuse.

You can safely remap these:

- `A` — select all. Moved to `Desktop + W`.
- `Z` — Undo. Moved to `Select + Q`.
- `X` — cut. Moved to double-pressing `Desktop` and to `Edit + App`.
- `V` — paste. Moved to tapping `Edit`.
- `Caps Lock` — a great candidate for remapping, as `Ctrl + CapsLock` is usually unused.

These can also be remapped if you find you don't use them:

- `Q` — quit application from within the app. `Ctrl + Q` behaves inconsistently across apps and operating systems, which limits its usefulness. If you want apps to close the same way as clicking the [×] button in the title bar, assign `sys:closeWindow` here — or bind it to something else entirely.
- `W` — close tab. Free to remap if you don't use it.
- `S` — typically save document. Free to remap if you don't use it.
- `D` — deletes or duplicates a line in some editors. Free to remap if you don't use it.
- `C` — copy is already on a single press of `Desktop`, but it uses `sys:copy`, which only copies and doesn't cancel a running command in a Linux terminal. If you prefer one key that both copies and interrupts terminal commands, rebind the single-press action on `Desktop` from `sys:copy` to `ControlLeft+KeyC` — then `Ctrl + C` is free for whatever you like.

::: tip 💡
To remap these keys, you can either add individual rules on the **Rules** page, or create your own layer, assign it to the `App` key, and populate it with both your new actions and standard shortcuts like `Ctrl+KeyF`, `Ctrl+KeyR`, and so on.
:::

::: warning ⚠️
When remapping, keep in mind that the `App` key is on the physical `MetaLeft` key, so triggers will look like this: `MetaLeft+KeyQ`.
:::

See also the [`Ctrl` layer recommendations](#ctrl-recommendations) from the author of LHC.

## Recommendations for the English layout {#english-layout}

On English QWERTY, the apostrophe `'` is placed awkwardly for how often it's used. On top of that, the straight quote isn't the officially preferred apostrophe character.

In English typography, the recommended apostrophe is the right single quotation mark: `’` (`U+2019`).

Because LHC moves the semicolon and colon to the [Symbols](./lhc#layer-symbols) layer, the key under your right pinky is completely free — an ideal home for the apostrophe. No more stretching your pinky for contractions like *aren’t*, *don’t*, *John’s*, or *’90*.

To put the proper apostrophe under your right pinky, create a rule in your keymap:

- Trigger: `Semicolon`
- Condition: English layout
- Tap action: `text:’`

## Recommendations for the Spanish layout {#spanish-layout}

On the Spanish layout, `¿`, `¡`, and `ü` sit in awkward positions.

While `¿` and `¡` are often skipped in casual chat, they matter in published writing. Of course, proofreading with an LLM reduces how often you need to type them by hand — but if you do want them handy, the bottom row has ideal spots: put `¡` on `Period` and `¿` on `Slash`.

That leaves one more unused key on the bottom row, `Comma`, which is a great place for `ü`, with `Ü` on `Shift+Comma`.

Create the rules below, each with the Spanish-language layout condition:


| Trigger       | Action    |
| ------------- | --------- |
| `Comma`       | `text:ü`  |
| `Shift+Comma` | `text:Ü`  |
| `Period`      | `text:¡`  |
| `Slash`       | `text:¿`  |


## Recommendations for the Russian layout {#russian-layout}

The Russian JCUKEN layout has two awkward keys: `ё` and the hard sign `ъ`.

Because `ё` is so far out of the way, people rarely type it and write `е` instead — fine for casual messaging, less ideal for published writing (though again, LLM proofreading helps here).

The hard sign is a bigger problem: nothing can replace it, it sits far out on the right so the pinky frequently misses it, and split keyboards often lack that column altogether.

There are two ways to handle this:

### Move only the hard sign

In LHC, the period is typed by double-pressing `Symbols` or single-pressing `F-keys`, which leaves `Slash` unused in the Russian layout. Put `ъ` there, with uppercase `Ъ` on `Shift+Slash`.

Create these rules, each with the Russian-language layout condition:

| Trigger       | Action    |
| ------------- | --------- |
| `Slash`       | `text:ъ`  |
| `Shift+Slash` | `text:Ъ`  |

### Move both `ё` and `ъ`

Put `ё` on `Slash` (and uppercase `Ё` on `Shift+Slash`), and move the hard sign `ъ` to `Shift+KeyM` — the same key as the soft sign `ь`. Both signs share one key, trading away uppercase versions that you almost never need.

Create these rules, each with the Russian-language layout condition:

| Trigger       | Action    |
| ------------- | --------- |
| `Slash`       | `text:ё`  |
| `Shift+Slash` | `text:Ё`  |
| `Shift+KeyM`  | `text:ъ`  |

### What to do with the old hard-sign key?

Leave it as is, or block it so you don't accidentally type a hard sign when reaching for `х`.

To block it, create a rule triggered by `BracketRight` and set **Tap action** to **Swallow**.

## Tips on the `Alt` keys

Non-English users rarely use `AltLeft` directly these days — it opens an app's menu bar, but triggering items from that menu requires switching to the app's language, which is inconvenient.

Rather than using `AltLeft` directly, [create a separate keymap for your main work apps](./custom-keymap#app-keymaps) (like a video editor) and put the actions you use most on it, including shortcuts that send `Alt` under the hood.

### Tips on `AltGr`

Several European keyboard layouts have an `AltGr` layer on the right `Alt` key full of extra symbols. Most people only ever use a handful of them.

LHC doesn't use `AltGr`. Instead, take only the symbols you actually need and [put them on the F-keys layer](#f-keys) in place of emoji — or add a page to the [emoji and symbols menu](./emoji) so you can pick rarely used symbols visually without having to memorize where they live.

## Tips on complex system shortcuts

LHC covers the core system functions, though operating systems still have actions bound to `Meta`, `Shift + Meta`, `Alt + Shift + Meta`, and similar chords.

In the spirit of LHC, it's best to move away from those awkward multi-modifier chords altogether. A few options:

- Remap them to [unused keys on the `Control` layer](#unused-ctrl-keys)
- Place them on the [Desktop](./lhc#layer-desktop) layer in place of keys you don't use
- Best of all, create a [quick actions](./quick-actions) page and trigger rarely used shortcuts from the quick actions popup

## Preventing accidental `Enter` presses

On keymaps that make heavy use of the key just to the left of `Enter`, touch typists often hit `Enter` by mistake when typing fast.

Traditional keyboards cram too many keys into the right pinky's zone, and the pinky simply isn't accurate enough to hit them cleanly every time.

Because LHC moves `Enter` to `ShiftLeft`, you can safely disable the regular `Enter` key.

Create a rule triggered by `Enter` and set **Tap action** to **Swallow**.

## Customizing the F-keys layer {#f-keys}

Besides function keys and symbols, the [F-keys](./lhc#layer-f-keys) layer includes emoji — all of which are also available from the emoji and symbols popup.

If you frequently type specialized Unicode symbols (math, scientific, financial, typographic, or symbols from your language's `AltGr` layer), consider replacing the emoji on the F-keys layer with those symbols instead of adding another layer.

Keep only symbols you use often on the layer itself, since you'll need to remember their positions. For symbols you use rarely, it's better to create a page in the [emoji and symbols menu](./emoji) so you can pick them visually.

## LHC learning plan {#learning-plan}

To learn LHC smoothly, take it in small, steady steps. The stages below are ordered by payoff, so you learn the most useful things first.

### Stage 1

Get used to the rearranged bottom row — especially `ControlLeft` sitting under your left thumb where `MetaLeft` (`Win`) usually lives. Take note of where `Alt` and `Meta` (`Win`) are now: `Alt | App(Ctrl) Desktop Space Symbols F-keys | Win`.

### Stage 2

Start using the [layer triggers](./lhc#trigger-keys) whose single presses perform actions or type punctuation:

- Paste: single press of `Edit`
- `Enter`: `ShiftLeft`
- Copy: `Desktop`
- Cut: double press of `Desktop`, or `Edit+App`
- Comma: `Symbols`
- Period: double press of `Symbols`, or single press of `F-keys`
- Minus: `ShiftRight`

Learn how to open the two popups right away as well:

- Emoji: `Edit+A`
- Quick actions: `App`

Also memorize switching keyboard layouts with `Desktop + V, C, X, Z`.

And try working across the [four virtual desktops](./lhc#virtual-desktops), switching between them with `Desktop + F, D, S, A`.

### Stage 3

Memorize the [digits](./lhc#symbols-right) and matching [F-keys](./lhc#f-keys-right), along with the math symbols — there aren't many of them.

### Stage 4

Learn the remaining symbols on the left sides of the [Symbols](./lhc#symbols-left) and [F-keys](./lhc#layer-f-keys) layers.

### Stage 5

Learn the left side of the [Edit](./lhc#edit-left) layer. The macros are arranged logically, so most of them stick quickly.

### Stage 6

Look through the [Select](./lhc#layer-select) layer. You may not need every macro there — just pick the ones that feel useful and practice them while editing text.

### Stage 7

Browse the rest of the [Desktop](./lhc#layer-desktop) layer to see what else looks handy beyond what you already know.

### Celebrate

Congratulations 🥳 — you've learned the Left Hand Control keymap!
