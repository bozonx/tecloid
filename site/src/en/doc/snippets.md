---
title: Text snippets
description: How to save frequently used phrases and insert them from the emoji menu or a key shortcut.
---
# Text snippets

A snippet is a pre-saved piece of text designed to speed up typing phrases you repeat all the time.

In Tecloid, you can create one or more pages of phrases in your keymap under the [Quick actions](./quick-actions) menu, then pick a snippet to paste straight into any application window. The [Left Hand Control](./lhc) keymap also includes a sample snippets page you can use as inspiration for building your own.

For example, instead of typing "Pick up where you left off" or "Go ahead with everything you suggested" to your AI agent every single time, just save those phrases and drop them in with a couple of presses.

## Why bother with snippets?

Snippets are often quite short—50 characters or less—so it can feel like you’re not saving much time and might as well type them out. Even for short phrases, though, there are solid reasons to use them:

- **Less fatigue.** What wears you down isn’t just thinking and typing—it’s friction. Doing the same repetitive thing over and over when you *know* it could be simpler drains energy and takes the joy out of working. Turning even a short phrase like "Continue" into a snippet cuts down that fatigue and gives you a tiny hit of satisfaction from streamlining your workflow
- **No unnecessary hand trips.** Typing even a short word means pulling your right hand off the mouse and back to the keyboard, which adds pointless movement. A snippet can be opened and inserted entirely with your left hand
- **Better than maintaining AI skills for tiny prompts.** With AI, you constantly repeat prompts like "Continue," "Go ahead with everything you recommend," and other small prompt fragments. Writing a formal skill for each one is overkill—you have to maintain it, it goes stale, and keeping skills in sync across multiple AI agents is a pain. Snippets work much better here: they aren’t tied to any specific AI agent, and every time you insert one you see the exact text and can tweak it on the spot

## Build your own snippets page

1. Open your keymap for editing and go to the **Quick actions** tab
2. Create a page—for example, "Client replies"—and enter one phrase per cell
3. Assign a shortcut to open that page in [Rules](./rules). Under the **Tecloid** category, choose **Show Quick Action Menu page N**, where `N` is your page number
4. Place your cursor in any text field, press your shortcut, and pick a cell. Tecloid will insert the phrase right into the original field

## How to pick your phrases

Pay attention to your own habits over a workday—you’ll quickly notice phrases you repeat every day or every week.

You may also spot parts of your workflow you can standardize around snippets.

Take a look at what you type in:

- Task trackers like Jira, Confluence, Linear, and similar
- AI agent conversations
- Team chats
- Messages to clients and customers
- Tools like Git

If nothing jumps to mind, browse the examples below.

## Snippet examples

Here are a few starter ideas—pick the ones that fit you or use them to spark your own list.

### Prompts for AI agents

- Pick up where you left off
- Go ahead with everything you suggested
- Fix all of it
- Dig deeper and give a detailed answer with links to sources
- Save this to memory
- Give me a short summary
- Fix typos as well as grammar, syntax, and punctuation errors. Do not change the meaning, word choices, or tone
- Before you start, ask me clarifying questions if anything is unclear

Instead of creating full skills for recurring tasks or sub-tasks, you can make snippets. For example, developers can keep a couple of quick code-audit prompts handy:

- Audit this code for quality issues: duplication, god objects, overly broad component responsibilities, style violations, and similar problems
- Audit this code for bugs: poor edge-case handling, weak error handling, race conditions, and async issues

### Snippets for developers and sysadmins

- // TODO:
- // FIXME:
- npm run dev (or any command you run constantly)
- docker compose down && docker compose up
- ~/cleanup.sh — the path to a cleanup script you often paste into a terminal

If you still write code by hand, you can also keep snippets for `if/else` blocks, `switch` statements, `for` loops, and so on.

### Git commit messages

If you work solo in a repository, you’ll rarely read old commit descriptions—so there’s little reason to write essays. A simple trick is to use a single verb in its base form:

- Add — when you added something
- Fix — when you fixed something
- Change — when you changed something
- Refactor — when you refactored code
- Test — when you added, removed, or updated tests
- Doc — when you worked on documentation
- Delete — when you deleted something

### Quick replies for clients and team chats

- I’ll call you back
- Thanks!
- Good morning, team!
- Let’s discuss this in the meeting
- Dear colleagues
- Done—please check
- Could you please
- Sorry for the inconvenience
- Best regards
- Looking forward to your reply
- Give me a couple of minutes, I’ll get back to you shortly

Also, if you use different email sign-offs depending on who you’re writing to, save each signature as a snippet.

### Phrases for assistants and secretaries

- Got it, I’m on it
- Checking on this, I’ll get back to you
- Reminder: the meeting starts in 15 minutes
- The document is ready—sending it over for approval
- Someone called and asked you to call back—it was...
- Please confirm if this time works for you

### Phrases for men texting their wife

- Pick up some bread on the way home
- Put the coffee on
- Leaving work in 5 minutes
- Love you 😘
- I’ll call you back 😗
- Book a table for tonight at
- Pick up the kid from daycare (better to use your child’s name)

### Phrases for women texting their husband

- Of course, honey
- Whatever you say, love
- I’m heading to the store after work—need anything?
- Call me at lunch if you’re free
- Love you 😘
- Leaving work in 5 minutes
- I booked a table at
- I’ll pick up the kid from daycare (better to use your child’s name)

### Websites and social media

A few more ideas:

- Save your personal details as snippets for web forms—full name, address, phone number, email
- On LinkedIn, save the word `Interested` for replying to `#we_are_hiring` posts
- If you blog, save your post footer so you don’t have to retype it every time
- Save your go-to hashtags as one snippet, then just delete the ones you don’t need before posting
- If you regularly post prices or exchange rates, save a post template and just plug in the updated numbers
- You can do the same for any other recurring announcements or listings
