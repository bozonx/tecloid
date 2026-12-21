---
title: Settings
description: What you can configure in Tecloid — language and theme, autostart, devices, text input, key timings, and accessibility.
---
# Settings

Open Settings with the [Settings] button in the [app's top bar](./interface#top-bar) (or via **Settings** in the system tray menu). Changes to settings fields are saved automatically.

## General tab

- **Language** — the interface language. **Automatic** uses your system language
- **Theme** — **System**, **Light**, or **Dark**. **System** follows your OS setting. This section also holds the accessibility options **High contrast** and **Reduce motion**, both of which follow your system setting by default
- **Launch at login** — when enabled, Tecloid starts automatically when you log in

### Paths {#paths}

The folders where Tecloid stores its settings and keymaps. Each path has buttons to copy it or open the folder in your file manager.

- **Settings directory** — stores the application's settings file
- **Keymaps folder** — stores your keymaps

You can change the keymaps folder by clicking [Choose folder…] and picking a new location. Tecloid does not move your existing keymaps there, so you'll need to copy or move them yourself. After you pick a new folder, Tecloid immediately loads keymaps from it, closes any keymap currently open for editing, and activates the first keymap found in the new folder (if there is one).

## Mapper tab

The mapper is Tecloid's core: it intercepts and simulates key presses.

The top of the Mapper page shows its current state: while running, it displays uptime since the last start; when stopped, it shows the reason for any error. Use the button in the top bar of the app window to start and stop the mapper.

The **Start the mapper when the application launches** checkbox starts the mapper automatically as soon as Tecloid opens.

### Devices

Device selection works differently depending on your OS:

#### Choosing devices on Linux {#linux-devices}

Under **Settings → Mapper → Devices**, click [Select devices…] and check the keyboards, macropads, mice, or touchpads whose buttons you want to remap.

One physical device may appear as several entries. For instance, a keyboard's **Consumer Control** interface sends media keys, and an interface labeled **Mouse** can show up even on a keyboard without a pointer. Check the entries that carry the events you need — or simply select every entry with your device's name; selecting extra entries won't hurt anything.

Even if you don't plan to remap mouse buttons, it's still a good idea to select your mouse — and your touchpad too, if you use it regularly. This helps the mapper work better in situations that need to account for clicks or scroll wheel events, not just key remapping.

#### On Windows

Windows doesn't let you pick individual devices because the OS doesn't distinguish specific keyboards and mice at the input-interception level. Instead, there are two checkboxes: **Intercept all keyboards** and **Intercept buttons of all mice**.

::: info ℹ️
Tecloid's mapper is not aimed at gaming devices, and minimal latency in games is not guaranteed.
:::

### Text input (Linux only) {#text-input}

These settings control how Tecloid sends text into apps for [text actions (`text:`)](./actions#text) and cells picked from the [emoji menu](./emoji), as well as the **Paste** system action ([`sys:paste`](./action-reference#system-actions)) (which uses **Paste shortcut**).

- **Typing method** — the mechanism used to send text to the active window. Only methods available in your current environment appear in the list; usually it's best to leave the default. For details, see [Text input methods](./advanced#text-input-methods)
- **Reset saved permissions** — shown for methods that go through the Wayland system portal. The first time Tecloid types text, the system asks for permission and Tecloid remembers your answer. If you accidentally denied the prompt or text input stopped working, reset permissions and the system will ask again next time
- **Paste shortcut** — the key combination Tecloid sends to paste from the clipboard (used by clipboard-based typing methods and by `sys:paste`). In **Automatic** mode, regular windows get `Ctrl+V` and terminals get `Ctrl+Shift+V`. For details, see [Paste shortcut](./advanced#paste-shortcut)
- **Use a separate paste shortcut in terminals** — lets you manually set a different paste shortcut for terminals than for other windows
- **xdotool path** — appears when **XTest (xdotool)** is selected. Leave this blank if `xdotool` is installed in a standard location

## Timing {#timing}

This tab sets global mapper intervals and default values. Any modified field can be returned to its default using the reset button.

### General settings

These apply to the entire active keymap and cannot be overridden in individual rules:

| Setting | Default | What it does |
| --- | --- | --- |
| [Macro time limit](./advanced#builtin-macros) | 10 s | Maximum duration a built-in macro is allowed to run before it is forcibly stopped |

### Default values

These set global defaults for rules and built-in macros. For a specific rule, you can override tap and hold timings in its [advanced settings](./rules#advanced-settings):

| Setting | Default | What it does |
| --- | --- | --- |
| [Double-tap window](./advanced#double-tap) | 200 ms | How long to wait for a second press after the first release (for rules with a double-press action assigned) |
| [Hold detection when another key is pressed](./advanced#hold-threshold) | After another key is released | When to treat a single-key trigger as a hold if another key is pressed before the threshold expires: **After another key is released** (guards against accidental triggers while typing fast) or **As soon as another key is pressed** (faster response for dedicated layer keys and modifiers) |
| [Hold threshold](./advanced#hold-threshold) | 200 ms | How long a trigger must be held with no other keys pressed before it triggers a hold or layer instead of a short press |
| [Pause between steps](./advanced#builtin-macros) | 20 ms | Interval between consecutive steps of a built-in macro |
| [Modifier delay](./advanced#builtin-macros) | 5 ms | Pause between pressing a modifier (`Ctrl`, `Shift`, etc.) and the main key in a macro step |

If keys feel sluggish or a layer activates accidentally while typing fast, see [Troubleshooting](./troubleshooting#accidental-layer).
