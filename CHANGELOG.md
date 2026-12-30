# Changelog

What changed in Pinax for who uses it, release by release. It is written from the notes in [`changelog.d/`](changelog.d/),
never by hand but to take out
the part of a version that was never published (D-077).

<!-- towncrier release notes start -->

## 0.6.1 (2026-12-30)

### New

- A meeting is prepared from what moved since the last one: `pinax meet --prep` and the pages of regular meetings show the news of the work it is about and what was done between you, and a group's promises are those of that meeting.
  Try it: `pinax meet <person> --prep`, or open the page of a regular meeting in the app.
- `Prepare with an agent`, beside `Since you last met` on the page of a regular meeting and of the next one, opens an agent on the page and asks it to prepare the meeting.
  Try it: in the app, open the page of a regular meeting and press **Prepare with an agent**. It is shown in https://dedsm.github.io/pinax/guides/hold-a-one-to-one/
- Pinax can be an app in your menu, on Linux and on a Mac: a window of its own with every screen of the web app, no address to copy, and Ctrl+T, Ctrl+N and Ctrl+W for your session.
  Get it with Nix: set `programs.pinax.app.enable = true` in Home Manager and rebuild; what an Ubuntu asks for is at https://dedsm.github.io/pinax/guides/open-pinax-as-an-app/
  Get it without Nix: run `pinax setup` in a terminal, and answer `y` when it asks about the app; `pinax web` has the same screens in your browser.
- A store that is not in `~/pinax` can be named once, in this computer's settings, and every command, the app and the reminders find it there. `PINAX_DIR` still names another when it is set.
  Get it: write `store = "~/notes"`, with your folder, at the top of `~/.config/pinax/local.toml`.
- `pinax setup` offers the Pinax app: it fetches Electron from its makers, about 125 MB, refuses one that is not what this Pinax was made with, and puts the app in your menu. Run it again after an update of Pinax, and it brings the app up to date; `pinax setup --remove` and `pinax uninstall` take it away.
  Get it without Nix: run `pinax setup` in a terminal and answer `y` to its last question; `pinax setup --yes` does not add it.
- Pinax says when the manual your agent reads is not the one of the Pinax you installed, in `pinax health`, in `pinax check` and in the app, and `pinax sync` then names the files where what you wrote for your agent may go against the new one. From this version on, a computer whose Pinax is older than the one that last synced the store says so, and leaves the manual as it is.
  Try it: `pinax health`; a line about the store's manual is there only while it is not the one of your Pinax.
- After Pinax is brought up to date, `pinax sync` tells you what is new in it, each thing once, with how to get or try it. `pinax health` and the app say when something waits to be told.
  Try it with Nix: rebuild, then run `pinax sync`.
  Try it without Nix: run the install line again, then `pinax sync`.

### Changed

- `pinax meet --prep --json` is `pinax.prep/4`: it has what moved since the last meeting, and each promise says whether it is of this one.
- `pinax init` says what opens the new store: the command that writes its key to a file for you to put away, or the GPG key you must not lose.
- The web app has colours of its own, wood, wax and paper in light and in dark, in place of blue and grey, and an icon in the browser's tab.
- The reminders find git where your terminal finds it, with Homebrew on a Mac too, and say so when they do not. Before, the day's reminder could be lost.
  Get it without Nix: run `pinax setup` again, in a terminal; it says `nothing to change` when your reminders found it already.
- A rebuild with Home Manager looks after the store that `store` in `~/.config/pinax/local.toml` names, and the one in `~/pinax` when it names none.

### Fixed

- A `pinax find` that runs while the store is being locked no longer leaves words of its pages in clear on this computer, and two first searches at once both answer.
- `pinax init` no longer takes an SSH signing key for a GPG key: it asks for `--gpg-key` or `--no-gpg` in place of failing with what gpg says of it.
- A milestone reached since the last meeting is told, by `pinax meet --prep` and on the meeting's page, when an older one was tidied away.
- On a meeting shown alone, `Show` pressed with the keyboard leaves you at the part it shows, and no longer at the top of the page now and then.
- A task that came from a meeting with several people names that meeting, and says `your 1:1` of a meeting with one person alone.
- A page that went from an idea to planned, or back, is told on the meeting's page too: `Now planned`, `Now an idea`.
- Why a meeting's notes were not saved is said beside them, also when the page was being read again as the answer came.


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
