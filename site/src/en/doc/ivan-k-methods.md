---
title: Overview of Ivan K’s personal productivity methods
description: Approaches to boosting personal productivity at the computer with Tecloid.
---
# Overview of Ivan K’s personal productivity methods

> Hey everyone, I’m Ivan K—welcome! It’s especially great that you, just like me, care about working more efficiently and finding a smoother rhythm at the computer.
>
> There’s no dry documentation on this page. Instead, let’s talk about how to be more productive at the computer—and in your work overall—in the age of AI. I’ll share the methods I developed and use myself, and I’m sure you’ll find them useful too.

Here are all of Ivan K’s methods for boosting productivity at the computer with Tecloid:

- [Left Hand Control](./lhc) — a keymap built for efficient computer navigation and working with text
- [MarkEmo](./markemo) — a method for marking up text and task lists with emoji
- [Text snippets](./snippets) — quick insertion of frequently used phrases and text fragments

Before diving into the methods themselves, let’s take a step back and look at what productivity approaches existed before, and where we’ve actually ended up.

## Has anything really changed in the age of AI?

The parts of personal productivity I want to look at are controlling your computer from the keyboard, working with text, and managing tasks.

Interestingly, in the age of AI, all three have either barely changed at all or turned out to resist automation.

### Controlling your computer from the keyboard

Keyboard-driven computer control hasn’t changed a bit—in fact, it’s barely changed in decades. We’re still stuck with awkward shortcuts invented a long time ago.

### Working with text

When it comes to working with text, the undisputed king has always been Vim, which lets you edit without ever touching the mouse. That’s genuinely impressive, yet it’s starting to feel like overkill. AI has taken much of the copy-editing burden off our hands: we now spend more time writing and rewriting than tinkering line by line. In my view, the need for complex modal text editors has largely faded—especially for programmers, many of whom barely even look at code anymore and just read the AI agent’s reports.

Still, the need to write and edit text hasn’t gone away. Raw AI-generated text isn’t good enough to publish, so the core stages of working with text—writing, proofreading, editing, and final polishing—are all still here. The proofreading and cleanup stage has just gotten a lot easier.

### Managing tasks

Task-management approaches did evolve: methods originally designed for paper, like [*Zettelkasten*](https://en.wikipedia.org/wiki/Zettelkasten) or [Getting Things Done](https://en.wikipedia.org/wiki/Getting_Things_Done), moved into desktop apps and online services. Yet AI has done almost nothing to automate task management—everything works pretty much the way it always has.

Despite AI providers claiming that AI can handle your tasks, reply to messages on your behalf, or—even crazier—buy things and book hotels for you, that has turned out to be pure marketing hype. AI is an automation tool, not a replacement for a human. Honestly, I can’t believe people actually trust an AI agent to blindly make purchases or answer messages under their name—though I’ve heard of businesses handing procurement over to AI with blind trust, and the results were entirely predictable.

Sure, you can ask AI to review your notes, add cross-links, or do light maintenance on your notes and task lists—nothing more. The moment you ask it to "organize" your notes or files, you immediately lose control. It’s like when your spouse moves your socks to a different drawer and you spend half an hour trying to find them. Completely absurd.

And letting AI reply to your messages isn’t just a loss of control—it’s a risk to your reputation. AI can help you draft replies, but you can’t dump the responsibility on it completely. You still need to run your own affairs—or hire an assistant if you want to delegate parts of them.

## Which problems are still unsolved?

So when it comes to personal productivity, nothing fundamental changed with the arrival of AI. Yes, AI sped up certain tasks—to the point where you never want to do them manually again—but it also added more chaos.

### Keyboard control problems are still unsolved

- Inefficient shortcuts in desktop environments across operating systems
- Inconsistent modifier keys across OSes and desktop environments. A classic example is `Meta`: only KDE uses the standard name; GNOME calls it `Super`, Windows calls it `⊞ Win`, and macOS calls it `⌘ Command`
- Inconsistent and often awkward shortcuts in pro apps—video editors, IDEs, DAWs, 3D tools, and graphics editors. Different vendors use completely different bindings, often so inefficient that power users remap every core action and buy macropads
- Having to memorize piles of shortcuts with no quick visual way to pick them. Yes, `Alt` lets you navigate menu items in some apps, but for non-English users (or localized menus) that feature is often practically useless
- Text-editing shortcuts force you to move your right hand over to the arrow cluster, which breaks your flow and gets annoying. The same goes for other shortcuts that pull either hand off the home row
- On top of that, your right hand bounces back and forth between the mouse and the keyboard far too often because many shortcuts live on the right side of the keyboard

### Not enough expressive tools for text and task lists

- For working with text, you mostly get color highlighting—and even that isn’t available everywhere
- For task lists in SaaS tools, you can usually add colors, tags, and project labels, which is nice, but SaaS takes away the flexibility of a plain text file
- Plenty of people are moving from SaaS to Markdown for more flexibility and control. Still, Markdown has its own drawbacks (more on that below)

And as noted above, AI doesn’t help with actually managing tasks, and the core workflow of producing text hasn’t changed either.

### Repetitive text entry

There’s another friction point that came with AI: we’ve started typing the same phrases over and over—"Go ahead with everything you suggested," "Pick up where you left off," and so on. There are plenty of other situations where pre-saved text fragments save effort too, like replying to clients.

## The triumph of Markdown

Markdown has become the go-to format for anyone who works seriously with text. It’s flexible, works seamlessly with Git, is easy for scripts and LLMs to process, opens in any editor on any OS, and has a dead-simple syntax you can learn in a couple of minutes.

Still, for all its strengths, Markdown has a few rough edges. One major annoyance is that headings require the `#` symbol, which isn’t even present on every keyboard layout—for instance, Cyrillic layouts don’t have it, so you have to switch to English, type `#`, and switch back. That certainly doesn’t help productivity.

The second drawback is the lack of any semantic markup for working with text—there isn’t even color highlighting. Editors add extra features through plugins, but those plugins tend to inject non-standard HTML, making your Markdown file less portable.

## Three approaches to boosting personal productivity

With the problems laid out, here’s what I propose:

### The Left Hand Control keymap

With my [Left Hand Control](./lhc) (LHC) keymap, you only move your right hand to the keyboard when you’re actually typing; the rest of the time, it stays on the mouse by default. In my opinion, this completely solves the right-hand problem—something that previously only had radical workarounds like ditching the mouse altogether in editors like Vim.

Many people will probably disagree with me here, but I believe that in the age of AI, we no longer need Vim or mouse-free text-editing philosophies. Yes, Vim solves the right-hand problem 100%, and a lot of people love that idea—I used to love it too. But the world has moved on. Now we can polish text with AI, so we do less manual fiddling and more writing, rewriting, and reviewing. It’s hard to justify investing all that time into learning a demanding editor just to get up to speed.

Vim solves moving your right hand not just to the mouse, but also to the arrow keys. I solved both problems in the LHC keymap—and added macro layers for text editing that turn even the simplest text editor or browser text field into a surprisingly capable, pro-grade editor.

And the right-hand problem is only one of the annoyances LHC solves. It also tackles layout quirks—like symbols moving around across different language layouts. It’s especially weird when two layouts are nearly identical, like English and Spanish: the letters match almost one-to-one, yet the symbols sit in different places. Having the parentheses shifted by a key is particularly frustrating.

Beyond that, LHC thoughtfully selects shortcuts and layer bindings to eliminate tiny everyday irritations. Over time, that means less fatigue, more focus and satisfaction on the work that actually matters, and no more feeling like you’re constantly fighting your computer.

### MarkEmo: semantic markup for text and task lists

The idea is simple: use colorful emoji like these—‼️✅💪👀 (15 in total)—to:

- Group tasks, label task types, and scan a task list at a glance
- Flag rough spots and mark finished sections while working on a text, highlight key points, and make the whole writing workflow smoother

See the full guide to the [MarkEmo](./markemo) method.

### Snippets

Finally, I recommend using text snippets for phrases you type all the time—like prompts to an AI agent such as "Pick up where you left off," "Go ahead with everything you recommend," and similar. Snippets are handy in lots of other situations too; see the [Text snippets](./snippets) page for details.

## Where to start

Even applying just these tips, you’ll notice not only a boost in productivity, but also less irritation and less drained energy at the computer. By "energy," I mean that mix of motivation, willpower, mental freshness, and drive to get things done.

As it turns out, poorly organized, repetitive tasks drain that energy—and not just in business processes. How fast can you find a problem you already spotted in a draft? Or do you have to hunt for it all over again and wonder if it was even there? How often do you move your right hand from the mouse to the keyboard—and more importantly, is each trip worth it? Pointless, unproductive actions drain your energy; purposeful ones don’t, aside from normal end-of-day fatigue.

These approaches are simple—and just as effective. You can start using emoji markup and text snippets right away; all you need is Tecloid and a few minutes of setup.

LHC does take a few days to learn. The good news is you don’t have to grind drills like you would in a touch-typing tutor. You can adopt pieces of LHC gradually, and before you know it, you’ll realize you’re using the whole thing naturally.
