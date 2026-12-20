---
title: Tips for building your own keymaps
description: Practical advice and patterns for creating comfortable, portable keymaps in Tecloid.
---
# Tips for building your own keymaps

Here are some recommendations for designing your own keymaps, avoiding common pitfalls, and picking up useful ideas. If you use [Left Hand Control](./lhc), it's also worth checking out the customization tips for the [LHC keymap](./lhc-recommendations).

## Choosing an action: priority order {#action-priority}

When an action can be triggered in more than one way, go through these options in order:

1. If what you want is in **System actions**, prefer it — Tecloid takes care of making those actions as cross-platform as possible
2. If it isn't there, look in **Media and launch** and **System**. These trigger key codes that usually aren't present on physical keyboards but are supported by the OS, and many of them work cross-platform
3. If you still haven't found what you need, simulate the keyboard shortcut that triggers the action in your app
4. If cross-platform compatibility doesn't matter to you, check what's available in **KDE** and **XDG**
5. If nothing else fits, consider launching external apps or scripts by [decoupling them through F13–F24](#decouple-with-f13)

## Should you use Space as a layer trigger?

Online, you'll often find guides and even utilities that let you use Space as a layer trigger — holding Space opens a layer where you can map all sorts of actions. The idea sounds tempting because Space feels underused doing just one job (typing a space), so you want to give it more. Tecloid supports this out of the box without any extra utilities.

However, using Space as a layer trigger only really makes sense for keymaps tailored to [specific applications](#app-keymaps), such as 3D editors, graphics editors, video editors, DAWs, and so on. There, it's practical and convenient.

For general-purpose keymaps used for writing text, it's better not to use Space as a layer trigger — leave it with its single job of typing a space. The main problem is key overlap caused by how our hands move during fast typing. It's very common for another finger to hit the next key while Space is still held down; if Space opens a layer, you get a layer action instead of the letter you meant to type.

## Decoupling scripts through F13–F24 {#decouple-with-f13}

To launch Bash or PowerShell scripts from Tecloid, it's best to decouple them using unused key codes. This keeps your keymap cross-platform and gives you a clean, safe way to run custom scripts.

In your OS settings, register global shortcuts using keys like `F13`**–**`F24` or other unused key codes, and assign them to run your scripts. To avoid potential conflicts, add a modifier — for example, bind a script to `ControlLeft+F13`.

## Keymaps for work applications {#app-keymaps}

Beyond general-purpose keymaps (like [Left Hand Control](./lhc)), Tecloid lets you create separate keymaps for specific applications — graphics editors, DAWs, 3D modeling software, video editors, and more.

### Why create separate app keymaps?

- One of the main reasons is to move core app actions to the left half of the keyboard so your right hand can stay on the mouse — especially useful in graphics and 3D editors
- It keeps app-specific actions out of your main general-purpose keymap
- You can create keymaps for different apps that put similar actions on the same keys; for instance, keeping zoom, tab switching, find and replace, and so on in the same spots across all your work tools
- An app-specific keymap is easy to move [between computers](./keymaps#transfer) and share with other people

### Common approaches

- If you use [LHC](./lhc), you can make a copy of LHC for each work app and replace the layer on the App key (which normally holds the left Ctrl layer) with a custom layer containing that app's main actions
- You can put all actions straight on the base layer as rules. Just keep in mind that if you need to type text inside the app, you'll have to switch back to your main keymap first
- Another great option is putting less-used shortcuts in the [quick actions](./quick-actions) menu, so you don't have to memorize them and can pick them visually by name from the popup
- If you only need a few actions, you can [replace some keys on the standard Ctrl layer](./lhc-recommendations#unused-ctrl-keys) with shortcuts for your apps

## Tips for setting up switching to custom keymaps

Technically, switching by keymap number is configured with the **Activate keymap N** action — see [Switching between keymaps with a key](./keymaps#switch-by-key) for details. Below are practical tips for setting up switching cleanly.

### Try this pattern

- Keep a general-purpose keymap for text, browsing, and everyday use, such as [Left Hand Control](./lhc)
- Create a separate keymap for special cases like [individual applications](#app-keymaps)
- Avoid cycling through three or more keymaps in a loop; instead, switch through your main keymap, e.g. LHC `<=>` VideoEditor, LHC `<=>` Blender
- Use the same key to toggle between your general-purpose keymap and a special one. It works just like Caps Lock on a standard layout: press once to switch to the uppercase keymap, press again to return to the original one. The same way, one key alternates between two keymaps
- To be able to jump from any keymap to any other, place the switching keys for all your keymaps inside every keymap

### Picking keys for switching

- Unused keys in the F1–F12 range are great candidates for switching to custom keymaps
- F1 is arguably the best choice of all — you probably can't even remember the last time you used it 😉
- Many other F-keys are also rarely or never used, except in terminal apps like Midnight Commander where they see heavy use
- If you use LHC, you can freely remap every F-key on your keyboard, since LHC gives you access to them on the F-keys layer
- Other keys unused in LHC also work well for switching keymaps: `Backquote` (to the left of `1`), `]`, `\`, `-`, `=`, `Backspace`, and `Enter`
