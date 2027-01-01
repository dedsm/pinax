# Changelog

What changed in Pinax for who uses it, release by release. It is written from the notes in [`changelog.d/`](changelog.d/),
never by hand but to take out
the part of a version that was never published (D-077).

<!-- towncrier release notes start -->

## 0.9.0 (2026-12-31)

### New

- `pinax find` looks in the history and in what was kept as it came too (`log.md`, `log-archive/`, `raw/`), and lists those files under `Sources`.
  Try it: `pinax find <words>`: https://dedsm.github.io/pinax/guides/find-and-change-pages-from-the-command-line/#find.
- `pinax milestone list` with no page lists every milestone that is not reached, of all the work that is not over, by date.
  Try it: `pinax milestone list`.
- Agents can write down what goes wrong with Pinax while they work, in your store and nowhere else, and `pinax report` lists it.
  Get it: `pinax report --on`: https://dedsm.github.io/pinax/guides/look-after-the-store/#know-what-gets-in-your-agents-way.
- The reports your agents write about Pinax are told on the day and read on a page of their own, where you copy them, put them away and turn them on or off.
  Try it: press the gear at the top right of any page, then Reports about Pinax: https://dedsm.github.io/pinax/guides/look-after-the-store/#know-what-gets-in-your-agents-way.

### Changed

- `pinax find` is shorter: each page is one line with its path and one excerpt, ten of `Current` and five of `Records` at most, and `--json` is `pinax.find/2`.
  Try it: `pinax find <words>`, and `--limit 20` for more of each: https://dedsm.github.io/pinax/guides/find-and-change-pages-from-the-command-line/#find.
- `pinax milestone list <page> --json` is `pinax.milestones/2`: each milestone names its own page.
  Try it: `pinax milestone list --json`.

### Fixed

- At the first start a GPG key is offered only when this computer could open the brain with it again, and `Stop` ends the fetch of a brain whatever git left running.


## 0.8.0 (2026-12-31)

### New

- An open Pinax, in the app or in your browser, looks once a day whether a newer one is out, and tells you what is new in it and how to get it.
  Try it: press the gear at the top right of any page. The first box says whether you have the newest one, and has the switch that turns the daily look off; that setting is at https://dedsm.github.io/pinax/reference/settings/.
- Pinax is updated with one press, in the app or in your browser, when you installed it with the install line: it brings your agents, the reminders and the app along, and starts again by itself.
  Try it: when a newer one is out, press the button that updates it, at the top of any page: https://dedsm.github.io/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax.

### Changed

- A new brain is made in three screens, and nobody is asked for a name.
  Try it: open the Pinax app, or run `pinax web`, on a computer that has no store yet: https://dedsm.github.io/pinax/tutorials/your-first-store/.

### Fixed

- A locked store that does not open on the screen says why: your GPG key is named only when it was the key, and an unlock that stops half way says what stopped it while what is private is hidden too.


## 0.7.0 (2026-12-31)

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
- The first start makes your store on the screen, in the app or in your browser: where it is kept, what opens it, and a copy of its key, with nothing typed in a terminal.
  Try it: open the Pinax app, or run `pinax web`, on a computer that has no store yet: https://dedsm.github.io/pinax/tutorials/your-first-store/.
- `pinax setup` takes your answers beforehand: `--app` adds the Pinax app, and `--no-reminders` leaves the reminders as they are. So an agent that installs Pinax with you asks in the chat, and you open no terminal for it.
  Get it without Nix: `pinax setup --yes --app`.
- A store opens with a password, for who has no GPG key and would rather keep no key file: `pinax init --password` offers six words chosen at random or takes your own, and on another computer the store's address and the password are all you need. `pinax encrypt --status` says what opens a store.
  Try it: `pinax encrypt --password`, in a terminal, gives one to the store you have, then `pinax commit .git-crypt/password.age` (https://dedsm.github.io/pinax/guides/keep-the-stores-key/).
- You open a store you have on the screen, in the app or in your browser: Pinax brings it from where you keep it online, and a locked store opens with its password, your GPG key or its key file, with nothing typed in a terminal.
  Try it: open the Pinax app, or run `pinax web`, and press "Open a brain you have" on a computer that has no store yet: https://dedsm.github.io/pinax/guides/use-a-second-machine/.
- Each milestone has a code of its own at the end of its line, `^m` and four letters or digits, and commands that add, reach, reopen and list them: it stays the same milestone when its words or its date change. The next `pinax commit` of a page gives its milestones their codes, and `pinax sync` gives them to all that you have.
  Try it: `pinax milestone add <page> 2027-01-31 "Report sent"`, then `pinax milestone list <page>`.
- The app changes the milestones of a goal, an initiative, a project or an area: each has `Reached` at its row's end, its day can be moved, and one is added under them, each with its `Undo`.
  Try it: open a goal in `pinax web` and press Reached, a day or Add a milestone under Milestones; https://dedsm.github.io/pinax/guides/plan-the-quarter/ shows how.
- When you make or open a store in the app or your browser for the first time, it offers to connect your agents and to start the reminders, with nothing typed in a terminal.
  Try it: open the Pinax app, or run `pinax web`, on a computer that has no store yet, and press Connect before the last screen. Later it is the gear at the top right of any page, or `pinax setup`: https://dedsm.github.io/pinax/guides/connect-an-agent/.
- A gear at the top right of every page of the app says which Pinax this computer has, syncs your store with it, and connects your agents and the reminders, with nothing typed in a terminal.
  Try it: open the Pinax app, or run `pinax web`, and press the gear: https://dedsm.github.io/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax.

### Changed

- `pinax meet --prep --json` is `pinax.prep/4`: it has what moved since the last meeting, and each promise says whether it is of this one.
- `pinax init` says what opens the new store: the command that writes its key to a file for you to put away, or the GPG key you must not lose.
- The web app has colours of its own, wood, wax and paper in light and in dark, in place of blue and grey, and an icon in the browser's tab.
- The reminders find git where your terminal finds it, with Homebrew on a Mac too, and say so when they do not. Before, the day's reminder could be lost.
  Get it without Nix: run `pinax setup` again, in a terminal; it says `nothing to change` when your reminders found it already.
- A rebuild with Home Manager looks after the store that `store` in `~/.config/pinax/local.toml` names, and the one in `~/pinax` when it names none.
- The log archives itself: once `log.md` is longer than 400 lines, the next change in the app that writes a line of it, or `pinax commit --log`, moves the older lines to a file for their year, so nobody has to run `pinax rotate-log`.
- Your tasks are files of the store, in its folder `tasks`, and each change of one is sent as any other commit. Until you run `pinax sync` once, after bringing Pinax up to date on each of your computers, your tasks wait to be moved and cannot be read.
  Get it: `pinax sync`.
- A line that says a store is locked names what opens the one at hand, a GPG key, its password or its key file, where it always named a GPG key; and `pinax encrypt --lock` says when `~/pinax.key` is still there and opens the store.

### Fixed

- A `pinax find` that runs while the store is being locked no longer leaves words of its pages in clear on this computer, and two first searches at once both answer.
- `pinax init` no longer takes an SSH signing key for a GPG key: it asks for `--gpg-key` or `--no-gpg` in place of failing with what gpg says of it.
- A milestone reached since the last meeting is told, by `pinax meet --prep` and on the meeting's page, when an older one was tidied away.
- On a meeting shown alone, `Show` pressed with the keyboard leaves you at the part it shows, and no longer at the top of the page now and then.
- A task that came from a meeting with several people names that meeting, and says `your 1:1` of a meeting with one person alone.
- A page that went from an idea to planned, or back, is told on the meeting's page too: `Now planned`, `Now an idea`.
- Why a meeting's notes were not saved is said beside them, also when the page was being read again as the answer came.
- What an agent's session printed last is on the page when it has ended: its last lines, which often say why it stopped, were lost now and then.
- A page's history, in the app and in `pinax log --for`, also has the archived lines that link the page by its path. `What changed` may list such a page once more.
- That a meeting's notes were not saved is said as soon as the meeting's page is gone or cannot be read, not only once you leave it.
- After an unlock, the open page and `pinax day` could say that the tasks cannot be read. They read them as soon as the store is unlocked.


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
