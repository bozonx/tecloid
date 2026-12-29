---
title: MarkEmo
description: How Ivan K uses emoji to annotate drafts while proofreading and to organize task lists.
---
# MarkEmo

**MarkEmo** is a method for semantically marking up text and task lists, created by Ivan K. It uses [Tecloid](./about) and the [first page of the emoji menu](./lhc#emoji-menu) from the Left Hand Control keymap. It works just as well in plain Markdown files as in online (SaaS) tools for writing, notes, and tasks.

Who this method is for:

- Anyone who works heavily with text
- Anyone who keeps task lists
- Anyone running personal projects

## The core problem

The core problem is the lack of semantic markup for text blocks while a draft is in progress, along with weak semantics in task lists—making large lists hard to scan and manage.

### Not enough semantic markers for working with text

These days, a lot of professionals write in Markdown—and for good reason. It’s portable, standardized, easy for humans, scripts, and AI to read, and ideal for Git. But standard Markdown has no built-in semantic markup at all—not even color highlighting. Commercial SaaS writing and note apps do offer richer formatting, including colored highlights.

Markdown only gives you formatting meant for the *finished* document—**bold**, *italic*, or `inline code`—not for the process of writing it.

While you’re actively working on a draft, you need markers that stand out visually so you can spot them while skimming. In a typical proofreading-and-editing cycle, for example, it’s hugely helpful to flag problem spots during proofreading so you can jump straight back to them during editing.

### The portability problem

Sure, you can install editor plugins to extend Markdown until it feels closer to a commercial SaaS app. The catch is that you lose portability, and editing the raw Markdown gets messy because of all the custom HTML those plugins inject.

With SaaS tools, documents aren’t portable at all: they use their own proprietary format and only let you export to something else.

### Weak semantics in task lists

Most task-management apps let you label tasks with colors, tags, or project badges. That’s genuinely useful—if you live in an online service. If you keep your tasks in Markdown files, you don’t get any of that. And even inside SaaS apps, the semantics often still feel limited.

## Why semantics matter

Semantic markup in text gives you:

- Clear meaning that everyone on a team understands. In MarkEmo, emoji read unambiguously—unlike color highlights, where one color can mean too many things. For example, what does yellow text mean? Is it a key point, a warning about an issue, or just something to double-check?
- Fast navigation across multiple rounds of proofreading and editing. You want to jump straight back to problem spots—and mark *different* problems differently so there’s no confusion. Missing facts, a paragraph to cut, and a section to rephrase are very different things.
- Visible progress. Marking finished paragraphs or headings as done shows how far along you are and gives a nice boost of satisfaction as you wrap up a piece.

Semantic markup in task lists gives you:

- Instant scannability—you can tell what kind of task something is at a glance without re-reading the whole list
- Clear task characteristics: goal-driving, quick and easy, heavy and demanding, and so on
- Easy batching. You can knock out all document reviews in one sitting, or handle quick research and messages over a cup of coffee

So, meet 🥳:

## The MarkEmo method

The core idea is to use **colorful emoji** to highlight parts of a text that need attention and to mark tasks in your lists. The markup is *semantic*—each emoji carries a specific meaning for the block of text or task it’s attached to.

Unlike color highlighting—where you’re limited to a handful of basic colors with fuzzy meanings—MarkEmo gives you 15 semantic markers with clear meanings.

::: tip 😉
If the intro made this sound complicated, don’t worry—it’s actually dead simple. The whole method comes down to using 15 emoji.
:::

## Why it works so well

- It works everywhere—in every editor and online service, on every OS—and moves cleanly between tools and documents because they’re just emoji. Nothing to install.
- No Markdown extensions or editor plugins required
- Just 15 semantic markers, all intuitive enough that you don’t need a long legend or team meetings to agree on what they mean
- Large task lists become noticeably easier to manage
- Because emoji are colorful, they pop off the page. You don’t have to squint to find flagged spots in a draft, and you can scan and group task lists by type in seconds
- Inserting emoji is effortless through [Tecloid](./about)’s emoji menu, whether you use the keyboard or the mouse. If you use the LHC keymap, the MarkEmo [menu page](./lhc#emoji-menu) is already built in—no manual setup needed

## Semantic emoji {#semantic-emoji}

Here are all 15 emoji and what they mean. Some carry slightly different meanings in task lists versus in text.


| Emoji     | Meaning in task lists                                                                              | Meaning in text                                                                                                              |
| --------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| ‼️        | A task to keep on your radar, or a task that has run into a problem                                | Signals that something is wrong with this block of text                                                                      |
| ❓         | Needs clarification from colleagues, management, or clients—or it’s unclear what the task even is  | When you look at this spot, all you can think is "WTF?!" and you’re tempted to drop three of them: ❓❓❓                     |
| ❌         | Canceled, rejected, or no longer relevant                                                          | A paragraph or passage to cut, merge elsewhere, or remove because it’s redundant or duplicates another section               |
| ✅         | Completed task or group of tasks                                                                   | Proofread, verified, and ready to go                                                                                         |
| ℹ️        | Need to look up information before you can do the task                                             | Need to fact-check, gather more info, or add a link                                                                          |
| 👀        | Worth looking over (e.g., documents)                                                               | A passage to revisit or rephrase                                                                                             |
| ⏩         | Task in progress                                                                                   | —                                                                                                                            |
| 💪        | Heavy, demanding task                                                                              | —                                                                                                                            |
| 🪶        | Quick, easy task                                                                                   | —                                                                                                                            |
| ☕         | Something you can do over coffee/lunch, or a meeting                                               | —                                                                                                                            |
| ⏰ (or ⚡) | Has a specific date/time, or is urgent                                                             | —                                                                                                                            |
| 🎯        | Goal-driving task that moves the main goals of a project or your life forward                      | —                                                                                                                            |
| ☝️        | Today’s focus, or the focus of a specific task list                                                | Key point to keep in focus                                                                                                   |
| ⬆️, ⬇️    | —                                                                                                  | Paragraphs that should move higher up or lower down                                                                          |


::: warning ☝️
You don’t need to memorize these meanings. They’re already pretty universal—just skim the table once to calibrate your understanding of each symbol.
:::

::: tip 💡
You can combine more than one emoji, especially on tasks. A task might easily look like `⏩☕ℹ️`—guess what that means 😉
:::

## Working effectively with task lists

Let’s talk about modern task management—both MarkEmo and a few broader habits that pair well with it.

### The problem with labeling tasks "important"

Older productivity systems leaned heavily on the word "important," but I suggest dropping it—it creates a psychological barrier. Splitting tasks into "important" and "unimportant" is also kind of odd: what are you supposed to do with the unimportant ones? Why are they even on the list? Can you just delete them?

That split only makes sense when you have a small list for a single project. Once a project grows to hundreds of tasks, it falls apart. Instead of marking individual tasks by importance, keep *several* lists.

If you’re working on a personal project—and probably using Markdown files—keep your main active list in one file, like `PLAN.md`, even if it gets long. Put the rest in `backlog.md`, and optionally split out `ideas.md` if the backlog grows too big.

Every so often, move stale tasks and ideas out of the main file into the others. Only move things that are genuinely inactive and safe to park in the backlog and forget—you probably won’t open the backlog very often. Still, review it occasionally: sometimes an old task becomes relevant again and moves back into the main plan, while others can be deleted outright.

That way, active tasks stay front and center, you can handle a huge volume of work, and you don’t have to delete deferred ideas out of fear of losing them. It works a lot like human memory: working memory holds what needs focus right now, and everything else goes into long-term storage.

As a rule, backlog and ideas lists don’t need semantics—you can strip the emoji when moving tasks out of your main list.

Inside the main list, though, semantics shine. Once you’ve sorted tasks across files, everything in your main list is already active and relevant. You don’t need extra "importance" labels—instead, mark tasks by *type* and *group*.

### Core semantics and task types

- 🎯 — Goal-driving tasks: the ones that directly advance your main objectives, so you don’t drown in busywork. It’s not about labeling them "important," it’s about spotting what actually moves the needle in a big pile of tasks
- ☝️ — Focus tasks within a list. You don’t always need this marker if you simply drag your focus tasks to the top of the list
- ⏩ — Tasks in progress. You can even stack two or three (`⏩⏩⏩`) to show momentum on a task or a block of tasks
- 💪 — Demanding tasks best tackled with a fresh head, usually in the morning. Be careful not to over-label tasks here or you’ll create a mental block—break hard tasks into smaller pieces. Save this marker for work that truly needs deep focus and the right setting: quiet and a clear mind
- ⏰ (or ⚡) — Anything with a date or deadline, so it stays visible and doesn’t slip through the cracks
- ‼️ — Not an "importance" badge, but an *attention* marker. Use it for tasks to keep an eye on, or to flag a problem like a blocked task

### Grouping tasks for batching

Grouping lets you knock out several tasks of the same kind in a single session:

- ℹ️ — Do all your research/lookup tasks in one batch
- 👀 — Review documents, projects, or links in one sitting
- ☕ — Handle light phone-friendly tasks over coffee or lunch: quick searches, tidying task lists, replying to someone, booking a table, placing an order, and so on
- 🪶 — Clear out a handful of easy, quick wins in a single pass

::: tip 💡 What to do with finished or canceled tasks?
There are two good approaches:

1. Delete them as soon as they’re done
2. Leave everything—both ✅ completed and ❌ canceled tasks—until the end of the day. That lets you do a quick evening retrospective, see how effective the day was, and plan tomorrow better. It’s also a nice way to celebrate small wins, give yourself credit, and get a little dopamine hit when you finally clear the list

What about finished tasks in a project?

- If you’re on a team using a SaaS task tracker, leave them alone. Completed tasks don’t get in the way, and well-kept ones can help when searching the archive later
- For a personal project in Markdown files, though, you’ll almost never need to dig through archived tasks—so just delete them. It keeps project search cleaner and confuses AI agents less
:::

## Working effectively with text

Getting a piece ready to publish takes a long drafting and revision phase, and that’s where semantic markers really pay off:

- While writing, mark key thoughts ("beacons") that anchor each section (in MarkEmo that’s ☝️, though color highlighting works too)
- While proofreading, flag problem spots *without* stopping to edit them, so you don’t break your reading flow
- While editing, jump straight back to the flagged spots and work through them
- As sections come together, mark finished parts with ✅

### AI can help, but it won’t do the job for you

By now, I think most people have realized that no matter how much AI providers hype the dream, AI is an automation tool—not a replacement for a human. Anyone who actually publishes knows that LLMs are weak writers: the output isn’t ready to publish, they miss what truly matters, put emphasis in the wrong places, churn out AI slop, and write in a muddled way that only looks polished at first glance.

So the classic writing process hasn’t gone anywhere: write, proofread, revise a few rounds, and then do a final polish.

AI shines at the beginning—outlining a structure and gathering facts—and at the end, catching typos and handling formatting. It’s also great for routine chores like reordering blocks, cross-linking documents, and spotting logical gaps. But you can’t hand the whole draft over to AI; you still have to write it yourself, the old-fashioned, pre-AI way.

### Keep key points in focus

A lot of writers struggle with staying focused while drafting and end up drifting off on tangents. The worst part is that those tangents can actually be well written—they just don’t fit the structure, so you have to cut them.

To prevent that, mark your key thought:

- With a color highlight, if your editor supports it
- Or by dropping `☝️` right before the key thought or word
- Or by wrapping it: `☝️key thought☝️`

During early proofreads, these markers help you judge whether the text stays focused. Once you’re done, you just remove them.

::: info ℹ️
Conceptually, these markers act like "beacons" (or lighthouses). We don’t use the actual lighthouse emoji (`🛙`) because it doesn’t stand out nearly as well as `☝️`.
:::

### Annotate while proofreading

The trap with editing while you proofread is that it knocks you out of reading mode and ruins your concentration. Instead, strictly separate the two stages: during proofreading, make *zero* edits—only drop markers on problem spots so you can zip back to them during editing.

Use the symbols from the table [above](#semantic-emoji). We already covered `☝️`, and the table explains `❓`, `‼️`, `✅`, and `ℹ️` clearly enough. Here’s a bit more on the rest:

- ❌ — Use this during proofreading for paragraphs that are redundant, repeat something said elsewhere, or need to be dismantled and folded into other sections. Early in a draft, you can ask AI to absorb or redistribute all ❌ paragraphs in a single prompt—then check the diff to make sure everything landed in the right place
- 👀 — Mark paragraphs or headings you want to revisit later. Maybe it needs a fresh pair of eyes, a bit of tightening, or a rephrase—nothing badly broken, just not quite done. AI can be handy here too, especially for offering alternate phrasings
- ⬆️ and ⬇️ — Quickly flag a paragraph that feels out of place and belongs higher up or lower down. AI is great at this: it can find the right spot and smooth the transitions above and below, and you can process several moves in one prompt. As always, check the diff afterward

::: tip 💡 AI superpower
As you’ve probably noticed, these emoji aren’t just markers for you and your teammates—they’re markers for your AI agent, too. You can ask it to tackle a whole class of issues at once, like looking up facts for every spot marked with `ℹ️`.

And when you’re wrapping up a piece, the only symbols left will usually be `✅` and `☝️`. Just ask your AI agent to clean them out: "Remove the ✅ and ☝️ emoji from the text. Don’t make any other changes."
:::

## What else helps with text and lists

- As mentioned earlier, if your editor has a color-highlighting plugin, it can still be useful—though with emoji, you’ll need it far less
- I strongly recommend using editors or plugins that let you drag and drop text blocks and list items with the mouse
- Don’t forget the handy text-editing macros built into the [LHC](./lhc) keymap

With that toolkit plus emoji, you can work efficiently on almost any piece of writing and manage personal projects—even large, complex ones.

If you ever feel short on semantics, you can create another emoji page. Just keep in mind that too many meanings will make you lose track of them and cancel out the whole benefit of using emoji.

You can also replace emoji from the main list if there are some you don’t use. For example, if you don’t need ☕, you can swap it for 🏙️ or 🖼️—in task lists that could mean errands to run in the city, and in text, a placeholder for an image.

Any remaining tips are mostly about working with AI when writing—which is a story for another day. Just keep a clear head: let AI take the busywork, and keep the creativity for yourself.
