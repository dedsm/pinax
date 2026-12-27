# Changelog

What changed in Pinax for who uses it, release by release. It is written from the notes in [`changelog.d/`](changelog.d/),
never by hand.

<!-- towncrier release notes start -->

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
