# Changelog

What changed in Pinax for who uses it, release by release. It is written from the notes in [`changelog.d/`](changelog.d/),
never by hand but to take out
the part of a version that was never published (D-077).

<!-- towncrier release notes start -->

## 0.5.0 (2026-12-28)

### New

- In the web app an agent's session goes by the name you gave it, as with Claude Code's `/rename`, with its page under it, and **Open it large** shows it in a dialog over the page.

### Changed

- While you type in an agent's session, Shift+Enter starts a new line, Ctrl+Shift+C copies what is selected, and the browser no longer acts on keys such as F5 or Ctrl+Shift+K.


## 0.4.0 (2026-12-28)

### New

- An agent that starts in a folder a page tracks is told the live projects under that page, each with its next step.
- `pinax find` lists the pages that speak of some words, and `pinax find --changed <page>` those that a change of a page may have left out of date.
- What is over of a page can move to its history, a page named `<page>-history`, and `pinax review` lists each history that its page does not link to.
- `/pinax --consolidate [<subject>]` has your agent put a subject of the store, or all of it, in order: each fact on one page, what is over in the histories, and a second agent to look for what went missing. Run `pinax sync` to have its rules in your store.

### Changed

- `pinax commit` refuses a change of the status, summary, next step or current state of a live page until you say, with `--checked`, that you looked for other pages that still say the old thing, or, with `--same-facts`, that no fact changed.
- When `pinax commit` asks whether other pages still say the old thing, it names the search that finds them, `pinax find --changed`.
- A link among the pages is never taken for a page, wherever it leads: before, one that led to another page of the store was listed as a page of its own. `pinax day`, `health`, `review`, `check`, `links` and `q` read each file of the store once.
- `pinax review` lists the pages that are too long by their characters, not their lines: past 12,000, or what `pages.max_characters` says. A page with `kept_long: true` is never listed. `pinax find` says first how to read what it lists.


## 0.3.0 (2026-12-27)

### New

- `pinax uninstall` takes Pinax off when the one line installed it: what `pinax setup` wrote, the line in your shells' settings and the program, once you say yes. Your store stays, and it says how to go on with it.


## 0.2.0 (2026-12-27)

### New

- Pinax is installed with one line on Linux and on a Mac with Apple silicon, without Nix, and the same line brings the newest release.
- `pinax setup` connects Claude Code and Antigravity to your store, with Nix or without, and asks before it writes; `pinax setup --remove` takes it away.
- `pinax setup` offers reminders too, with Nix or without: a timer looks every 15 minutes whether one is due and shows it on your desktop, and `pinax setup --remove` stops it.

### Changed

- Without git, gpg or git-crypt on your machine, Pinax names the one that is missing and the package to install, and it works with git-crypt as it is released.
- Home Manager's module connects Claude Code with nothing in its settings, and `programs.pinax.claudeCode.sessionStart` is deprecated: it still works, warns who reads it, and is removed in a later release. If you put Pinax's SessionStart entry in `~/.claude/settings.json`, take it out when it suits you: its script says nothing any more.
- Home Manager's timer runs `pinax notify --show`, which shows a reminder itself: `programs.pinax.notify.sender` is empty unless you set a command of your own, which works as before.
- In a new store you can write down what you owe and what you wait for without setting the two tags first: they are `owed` and `waiting` unless you choose others.

### Fixed

- In the web app, Cmd+K opens Find a page on a Mac, Enter pressed right after typing in it opens the first page found, a page's section links no longer hide behind More when they fit, closing a meeting starts in the next date, and Details says Time frame and Last checked.
- In the web app, an area's page and a goal's count all the open work under them, as the list of areas does, and say how many are under the work they list; and notes changed since you opened them say that yours can take the place of what is there now.
