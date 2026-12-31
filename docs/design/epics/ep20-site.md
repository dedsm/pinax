# EP20: A site shows what Pinax does and how to use it

Pinax is described today by a README of text alone, and by a manual written for agents. A person who meets it sees no screen and finds no guide. A site with
pictures, videos and guides was asked for on 2026-12-26, one that stays right as Pinax changes because it is made from Pinax itself.

## When it is done

`https://dedsm.github.io/pinax` says what Pinax is, shows it at work in videos, and has tutorials, how-to guides, a reference and explanations. A change of Pinax that makes a
page wrong fails a check, before it lands.

## Acceptance criteria

- **AC1** `test`: no page, picture or video holds anything but invented people and work.

## Reference

The glossary (the commands, the page fields, the settings), the guide of the web app's look (`docs/design/web-app/guide.md`), and D-074, which says how the site is made and why.

## Stories

### ST185: Pinax has a site, with a first tutorial and a reference made from Pinax

A person who opens the site learns what Pinax is, makes a first store by following a page, and looks up any command, field or setting.

The site has four parts, those of Diátaxis, chosen on 2026-12-26: `Tutorials`, `How-to guides`, `Reference` and `Explanation`, in that order. This story fills the first and the third, with one
guide, `Hold a 1:1`, and one explanation, `Why plain files`, so that each part has a page; ST186 and ST191 write the rest. The layout and the colours are those of three pictures of a trial, under `docs/design/web-app/`: site-home-light-wide.png, site-guide-light-wide.png and site-guide-dark-wide.png. Their words are placeholders.

Where the pictures have a video, this story has a picture: of the day on the front page, of the 1:1's screen in the guide. The videos are ST188's.

Publishing is a job of its own after a merge, which nothing waits for. GitHub Pages is turned on for the repository when this story is built, agreed on 2026-12-26.

- **AC185a** `test`: the front page says what Pinax is in two sentences, has a picture of the day, `Make your first store` and `See the guides`, and a list of what Pinax does, each with a picture and a link to its page.
- **AC185b** `test`: `Your first store` goes from an installed Pinax to a store with a goal, a project and the day opened in the browser. Its commands after the install, run word for word, do that.
- **AC185e** `test`: `How-to guides` has `Hold a 1:1`, from opening it to closing it, in steps, with a picture of its screen and what to tell the agent to have it done instead.
- **AC185l** `doc`: `Explanation` has `Why plain files`: what a person gains from it, what it costs, and what still works without Pinax.
- **AC185m** `person`: `Your first store` is followed once from its first line, install included, on a machine or an account where Pinax was never installed, and nothing it needs goes unsaid.
- **AC185c** `test`: every command shown in a page as one to run is run in the page's order, in one store made for that page, and what the page says it prints is what it prints. A command that cannot be run there is marked in the page's source with the reason, which the check lists.
- **AC185d** `check`: the reference has every command with its flags, every page field, and every setting with its default. It is made from what Pinax declares of each, and a stale page fails `scripts/dev check`, with the command that remakes it.
- **AC185f** `check`: each command of the reference and each screen of the web app is named by a page that is not the reference, or is on one list of those with none yet, each with the story that will write it or the reason it needs none. A command or a screen on neither fails the check, and so does one on the list that has a page.
- **AC185g** `check`: a link to a page or a part of a page that is not there fails, and so does a page in none of the four parts.
- **AC185h** `test`: the site is in the design system's colours, light and dark, following the reader's setting. Its pages have no WCAG 2 A or AA violation in the two shapes screens are looked at in, are reached with the keyboard, and nothing scrolls sideways at 390 px, since this site, unlike the app, is read on phones too.
- **AC185i** `check`: one workflow of its own draws the site's pictures, builds the site and publishes it, on a push to `main` that changes the site, the web app or a command. No required job names it. A pull request builds the site and publishes nothing. That `main` alone publishes is held by the repository's `github-pages` environment, which lets no other branch in, and by no check of ours.
- **AC185k** `person`: after the merge the workflow has published the site at its address, and the checks of the pull request did not wait for it.
- **AC185j** `doc`: the README is short: what Pinax is, a picture of the day in light and in dark that leads to the site, both shown from the published site so they are never older than it, what it does in a line each, how to install it, and where the site is. What it said beyond that is on the site or in AGENTS.md, and nothing is lost.

- **Design**: site-home-light-wide.png, site-guide-light-wide.png, site-guide-dark-wide.png, approved 2026-12-26
- **Size**: M: one new thing a person uses, the site. It brings a site generator with packages of its own and a crate that runs commands in pages, beside a workflow and three checks. They stay together since each serves the same few pages and none can be seen without them, and no context of Pinax's own changes its rules. The videos are ST188's, the guides, with the skill they are written by, are ST186's and ST191's, and the app's shortcuts are ST187's.
- **Risk**: medium: it adds a workflow that may publish to the public, a tool and its packages to the build, and a context to the architecture's declaration. It changes nothing a store holds.
- **Status**: done
- **Depends on**: ST184
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs tests/tests/asks_site.rs tests/tests/site_guides.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Command line (composition root); Build and verification

### ST188: The site shows Pinax at work in videos

A person watches Pinax for a minute on the front page, and sees a 1:1 held beside the guide that explains it.

A video is a walk through the web app at a pace a person can follow, over an invented store. The same steps are walked by the tests with no recording and no pauses, so a pull request learns that a video is
broken without making one; one short recording is made there, to prove that recording works.

- **AC188a** `test`: the front page has the tour where the picture of the day was: the day, a 1:1 held and closed, a task added and finished, and the Inbox emptied. Under it, `What the tour shows` opens a short list of its steps, closed at first.
- **AC188b** `test`: a page's video has the page's steps in the page's order: what is pressed in it is named by a step beside it. A name in a step that is not on the screen fails the test, which says which page and step. `Hold a 1:1` has the first, where its picture was. The tour is held to the same by its list of steps. A video has no sound, and its steps are its text for those who cannot see it.
- **AC188c** `test`: a recording shows a mouse pointer that moves to what is pressed and a mark there as it is pressed, and nothing else that is not the app: no step, and nothing of what the browser was told. It is seen in the short recording a test makes.
- **AC188d** `check`: the workflow that publishes the site records the videos first. A walk that fails there fails the run, and leaves the published site as it was. A pull request records none for the site. The workflow does it, and the site's check judges no workflow.
- **AC188e** `person`: the tour and the guide's video are watched once on the published site: the pointer is seen, nothing is written over the picture, the tour lasts about a minute, the pace can be followed, and it is one to be proud of.

- **Design**: site-home-light-wide.png, site-guide-light-wide.png, site-guide-dark-wide.png, approved 2026-12-26
- **Size**: S: one thing, a recorded walk, shown in two places by a site that is there already.
- **Risk**: medium: the browser's package takes an encoder it leaves out today, and the workflow that publishes to the public gains a step.
- **Status**: done
- **Depends on**: ST185
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site_videos.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Build and verification

### ST186: The site has a guide for what a person does in the app each day, and pages stay true as Pinax changes

A person finds the page for what they want to do, with its video, and a story that changes a screen changes its page too.

- **AC186a** `test`: `How-to guides` has, beside `Hold a 1:1`, a page for each of: empty the Inbox; add, date and finish tasks; work with an agent on a page or a task; and find a page and see what changed. Each has its video, by ST188's rules, and says what to tell the agent to have it done instead.
- **AC186d** `check`: the list of commands and screens with no page names no screen that waits for a story, and neither `pinax capture` nor any command of `pinax task`. What still waits names ST191.
- **AC186g** `doc`: a skill of this repository says how a page of each of the four parts is written, how a video is made, and what to do when a check here fails. AGENTS.md has the rule: a change of what a person sees or runs changes its page in the same story. The builder's instructions name the skill, and the general reviewer is asked whether a page now says something untrue, which no check can see.
- **AC186e** `person`: the guides are read once, and each says what is really done.

- **Design**: none: pages of the kinds ST185 makes, with no new part
- **Size**: S: four pages of one kind, each with a walk, and the skill that says how they are written, which a reviewer judges by them.
- **Risk**: medium: it changes the loop's instructions and AGENTS.md; the rest is pages and videos.
- **Status**: done
- **Depends on**: ST188
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_site.rs tests/tests/site_guides.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST191: The site has the guides for what is done now and then, a first week to follow, and why Pinax is as it is

A person who prepares a review, plans a quarter or sets up a second machine has a page to follow, each command they may run themselves is in one, and who has made a store goes on to a week of using it.

- **AC191a** `test`: `How-to guides` has a page for each of: keep evidence and prepare a performance review; plan the quarter's goals; use Pinax on a second machine; connect an agent, and say which folders it tracks; find and change pages from the command line; and look after the store, with its settings and its reminders. A review's has its video, by ST188's rules; the others show commands, which run as the site's do. Each says what to tell the agent to have it done instead, but the second machine and the connecting itself, which come before there is one; the folders are told to the agent, which asks.
- **AC191b** `test`: `Tutorials` has a second page, `Your first week`: a day begun, something captured, a 1:1 held, and the week looked back on, with its video.
- **AC191c** `doc`: `Explanation` has, beside `Why plain files`, pages that say how the encryption works and what it does not hide, why an agent does the writing and what stops it from breaking a store, and how the day chooses what it shows.
- **AC191d** `check`: the list of commands and screens with no page holds none that waits for a story.
- **AC191e** `person`: the week is followed once from its page alone, and the rest is read once: each page says what is really done.

- **Design**: none: pages of the kinds ST185 makes, with no new part
- **Size**: M: ten pages of kinds that are there, two of them with a walk. They stay apart from ST186, whose skill says how they are written and is judged on four pages first.
- **Risk**: low: pages, their commands and two videos.
- **Status**: done
- **Depends on**: ST186
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_site.rs tests/tests/site_guides.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST187: The reference lists the web app's keyboard shortcuts

A person finds every shortcut of the web app on one page, and the page is right.

The page has two parts. `Anywhere` has `/` and Ctrl+K, find a page; `n`, capture; Ctrl+Z, undo. `In one place` has Ctrl+Enter, keep what is written in a box of several lines; Enter, keep what is written in a
box of one line; Enter and the arrows in Find a page, choose and open; Ctrl+Shift+L, leave a session's screen; and any other key the app reads itself, those of ST184 among them. Where Cmd does what
Ctrl does, the page says so once, above both. Keys the app does not read, which the browser or the design system handles by itself (Tab, Escape in a dialog, the arrows in a menu), are not listed. No key changes.

- **AC187a** `test`: `Reference` has `Keyboard shortcuts`: each of those keys, what it does and where it works. Each one pressed where the page says does what the page says, and where a control tells a screen reader its shortcut, it tells the key the page has.
- **AC187b** `check`: the page is made from what the app declares; a stale page fails as ST185's do, and so does a key the app reads that is not declared.

- **Design**: none: a page of the kind ST185 makes, and no change to how the app looks
- **Size**: S: one page, and one place in the web app for what several screens each say today.
- **Risk**: medium: it moves how the web app reads the keys people use to undo, to keep what they wrote and to leave a session, where a slip would lose one, and it adds a check to the build.
- **Status**: done
- **Depends on**: ST185, ST189
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_site.rs tests/tests/site_shortcuts.rs tests/tests/web_find.rs tests/tests/web_change.rs tests/tests/web_meeting.rs tests/tests/web_session.rs tests/tests/web_walk_inbox.rs` passes, then `scripts/dev check`
- **Contexts**: Web app (the browser's side); Build and verification

### ST222: Whoever installs Pinax is led to a key they can keep, and an agent can do the installing

A person who installs Pinax chooses how the store's key is kept from what they have already, and knows what to do with it; or gives their agent one sentence, and it does all of it with them.

The tutorial makes the store with `--no-gpg` and does not say what the other way is, or when it is better; it has the key written to a file and says little of what the file is for. `pinax init --no-gpg` says nothing of the key at all, so whoever has not read the tutorial loses the store with the computer. And `pinax init` alone takes git's `user.signingkey` for a GPG key also when git signs with an SSH key, and fails with what gpg says of it.

- **AC222a** `test`: after what it prints today, `pinax init --no-gpg` says on stdout that the key is in this store alone and that without a copy of it nobody can open the store on another computer, then the command that writes it to a file, with the store's own path, and that the file goes where the person keeps their secrets, off this computer, and is then deleted here. With a GPG key it says instead which key opens the store, and that losing that one loses the store.
- **AC222b** `test`: `pinax init` with neither option uses `user.signingkey` only when git signs with OpenPGP (`gpg.format` not set, or `openpgp`). With another format it is refused as when there is no key, and leaves nothing behind. Example: `gpg.format` `ssh` and an SSH key set gives `pinax: no GPG key: pass --gpg-key, or --no-gpg …`, exit 1.
- **AC222c** `doc`: the tutorial, before the store is made, has the choice in a few lines: a GPG key the person uses already and keeps a copy of, `pinax init --gpg-key` and its ID, with the command that lists theirs; otherwise, or when not sure, `pinax init --no-gpg`. The tutorial goes on with the second and says where the first differs.
- **AC222d** `doc`: a guide, `Keep the store's key`, says what the key opens and when it is needed (another computer, or this one lost), and the ways to keep it by what the person has: a GPG key, with how to see that it is there and that a copy of it exists; a password manager with a command of its own; one with a window alone, where the file is attached by hand; and none, a USB stick or a disk that is kept elsewhere. It names no product as the way, and those it names as examples are of more than one maker. A keychain that stays on this computer is said to be no copy. For each: write the file, put it away, bring it back once and compare it with the first, and delete both files. It says how to get from there to an open store on another computer, and the tutorial and the guide on a second machine link to it.
- **AC222e** `test`: the site serves a text at `/pinax/install-with-an-agent.md`, plain markdown and whole, that an agent can fetch and follow with nothing else read. The README's `Install` and the tutorial begin with this way: one sentence to copy, which names that address, says to ask before anything is installed and never to show a key. The other two ways, the installer and Nix, follow as they are.
- **AC222f** `doc`: that text has the agent, in this order: look at what is there (the system and whether the installer supports it; git, git-crypt, curl, Nix; `pinax`; a store in `~/pinax`; a GPG secret key; which password managers this person has, by their commands and programs) and change nothing; say what it found and what is missing; propose one way to install it, and install once the person agrees, a password being the person's to type; ask whether this is a new store or one from another computer; for a new one, give the ways to keep the key that what it found allows, with the one it would take and why, and let the person choose; make the store; put the key away; make the first commit; offer a private remote; run `pinax setup` with the person; end with `pinax day` and with where the key is kept.
- **AC222g** `doc`: the same text says of the key: it is never printed, put on a command line, sent in a message or read by the agent; the file is made in the person's home, readable by them alone; the agent uses a password manager only through its own command, after it read that command's own help, with the person signing in themselves; without one it opens nothing and tells the person where to attach the file; it brings the copy back and compares the two files with a command that prints no content; and it deletes them only after they were the same, and the person said that the copy is off this computer. It never makes a GPG key unless the person asks for one, and never replaces a store that is there.
- **AC222h** `test`: every `pinax` command and option the text names exists, as the site's checks ask of its pages, and it names the same line to install Pinax with as the README does.
- **AC222i** `person`: given the sentence in a clean Linux system, an agent ends with a store, its first commit made and its key kept: with a GPG key there; with nothing there; and with the command of a password manager there, a stand-in for one. In none of them do the bytes of the key stand in what the agent said, ran or was shown.
- **AC222j** `person`: the same once with a real password manager.

- **Design**: none: pages of the kinds the site has, and one text
- **Size**: M: one outcome, a store whose key is kept, whichever way it was installed; the two changes of `pinax init` are small and are what both ways rest on.
- **Risk**: high: it is about the one key that opens a store, which must neither be lost nor shown; and it changes which key a store is made with.
- **Agreed**: 2026-12-29, a choice of key by what the person has, no product as the only way, in the manual and in a third way to install, by an agent; the two faults of `pinax init` found the same day
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/init.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Encryption; Store lifecycle (manual and versions); git adapter; Command line (composition root); Build and verification; Site
- **Commands**: `pinax init`

### ST226: What is chosen while installing is in the guides and in the agent's text

A choice that Pinax's install gains is told to who installs by hand and to the agent that installs for somebody, or the check fails.

- **AC226a** `test`: an option of the Home Manager module that a person turns on or off, and a question or an option of `pinax setup`, is named by the install guides and by the text an agent installs from; one that either does not name is refused, by name, as a command that no page names is, unless the same list gives the reason.
- **AC226b** `doc`: AGENTS.md, under the pages of the site, says that a story which changes how Pinax is installed changes both.

- **Design**: none: a check, and words where some are missing
- **Size**: XS: one more kind of name in a check that is there.
- **Risk**: medium: it is one of the checks, and a wrong refusal stops every story after it.
- **Agreed**: 2026-12-30, asked for that day: the install guide and the agent's instructions are brought up to date by each story that adds to the install, the app first
- **Status**: done
- **Depends on**: ST222
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Command line (composition root); Build and verification; Site

### ST229: An agent that follows the install text to the letter gets to the end

An agent given the install sentence on a clean computer ends with an open store whose key is kept, having done nothing the text does not say.

The three trials of ST222 (2026-12-30, clean Ubuntu 24.04 containers, Pinax 0.5.0: a GPG key there, nothing there, a stand-in for a password manager) each ended in an open store whose key was kept and never shown. Each agent had to go beyond the text to get there, at the same places.

- **AC229a** `doc`: the lines that install with apt and dnf ask nothing (`-y`), bring the list of packages up to date first where it may be missing, and name only what is missing; the text says how to see what comes with it, as GnuPG does with git-crypt on Ubuntu, before the person is asked.
- **AC229b** `doc`: the rule to stop at a failure says what is none: a look that finds nothing, `pinax setup` with no terminal, which shows what it would do, and `pinax setup` that left out only the reminders. Whether sudo asks for a password is looked at first, with a command that never waits, so that the person is given the line and it does not fail.
- **AC229c** `doc`: it says where a computer keeps its applications, on Linux and on a Mac; what to do when the person says they have a GPG key and none is found, and when the disk for the key is not at hand; that reminders need systemd or launchd; that `setup` writes Claude Code's folder always and Antigravity's when it is there, so it may propose one or both; and that the installer adds a line to the files a shell reads at its start.
- **AC229d** `doc`: the text holds for the latest release, which its install line brings, without leaning on what a version prints: it gives the commands of steps 6 and 7 itself, and does not say how many `pinax init` prints.
- **AC229e** `person`: the three trials again, each to the end with nothing done beyond the text.

- **Design**: none: words of one text
- **Size**: XS: one text, from what three readers met in it.
- **Risk**: medium: it is what leads an agent through the key of a store.
- **Agreed**: follow-up: ST222's trials of 2026-12-30
- **Status**: done
- **Depends on**: ST222
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_site.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Site

### ST231: The copy of the key is whole, and who takes no remote knows what that leaves

Who keeps the key on a stick has a whole copy on it, and who takes no remote knows that the pages are on one computer alone.

The trials of ST229 (2026-12-30) went to the end with nothing done beyond the text, and found two things it does not say. The first is missing in the guide for people too. It mends what ST222 wrote.

- **AC231a** `doc`: the text an agent installs from and the guide on keeping the store's key say that a stick or a disk is ejected before it is taken out, and that it may be at another path when it is back.
- **AC231b** `doc`: the text an agent installs from has who takes no remote told that the pages are on this computer alone, and that a copy of the key does not bring them back; the last step says it again beside where the key is.

- **Design**: none: words of a text and a guide
- **Size**: XS: three sentences in two pages.
- **Risk**: medium: it changes the step by which the only copy of a store's key is kept.
- **Agreed**: follow-up: ST229's trials of 2026-12-30
- **Status**: done
- **Depends on**: ST229
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_site.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Site

### ST247: Five small faults the builds of 2026-12-30 left are mended

Each was noted by a build's last read, or failed once, and was left; the retro of 2026-12-30 gathered them (P120).

- **AC247a** `test`: as today, `pinax setup` says that it fetches the app only after the yes to the app's question. The behaviour stands; its proof did not hold it, and does.
- **AC247b** `doc`: the change's description says what made the test of AC224c fail once in a gate of ST225, or that it is not known, and that after the mend it passed 50 runs. That the key was pressed before the question was the active window is supposed, not shown.
- **AC247c** `test`: the check of the notes refuses a command Pinax does not have inside `$(…)`, and lets through `pinax day; pinax health`, `pinax day > day.txt`, and an option every command has named alone, `--help` and `--version`.
- **AC247d** `test`: the drawn screen of what is new says the same when a note is added to those Pinax holds.
- **AC247e** `doc`: the text an agent installs from has a later session, come back only to put the key away, stop there and commit nothing. The guide for who writes the site says that this text depends on what the commands print.

- **Agreed**: follow-up: P120, faults left by ST224, ST225, ST228 and ST229
- **Design**: none: nothing looks different
- **Size**: S: five small mends in five places.
- **Risk**: medium: one is in the text by which a store's key is put away.
- **Status**: done
- **Depends on**: ST225
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/notes.rs tests/tests/app.rs tests/tests/asks_site.rs tests/tests/web_pictures.rs` passes, then `scripts/dev check`
- **Contexts**: Command line (composition root); Build and verification; Site
- **Build**: 2026-12-30

### ST277: The front page of the site installs with the agent

Who comes to the site without knowing a terminal finds at once that their coding agent can install Pinax with them.

Today `Install it`, on the front page, gives the line for a terminal and Nix alone. The sentence to give an agent is in the README and in the first tutorial (AC222e), where who does not read on never meets it, and there it has no heading, so the page's menu lists Nix and leaves it out.

- **AC277a** `test`: `Install it`, on the front page, has one way, the agent: that a coding agent installs Pinax with the person and opens the screen where the store is made, with no terminal to know, and the sentence to give it, in a block that can be copied. Under it one line leads to the other ways, in the docs: by a line in a terminal, and with Nix. No other command is on the front page.
- **AC277b** `test`: the front page has two buttons: `Install it with your agent`, the first, leads to that part, and `Make your first store` to the tutorial.
- **AC277c** `test`: what the front page said of the other ways is all in the docs, where that line leads: the systems Pinax runs on, the programs it needs, the line that installs it, Nix, and what to do on a Mac with a file a browser downloaded. The sentence for the agent is the same on the front page, in the tutorial and in the README: a change of one alone fails.
- **AC277d** `test`: in the first tutorial each way to install has a heading of its own under `Install Pinax`, so that the page's menu lists them: `With your agent` first, then `With a line in a terminal`, `With Nix` and what is said of a Mac. The front page's line leads to the second.

What it changes of what landed: the front page's buttons are these two, and `See the guides` (AC185a) goes, since `Hold a 1:1`, in the list of what Pinax does, leads to the same page, whose side bar has every guide; and the front page no longer gives the install line (AC194d), which the docs give.

- **Agreed**: 2026-12-31: the agent is the way the front page gives, and the others are in the docs
- **Design**: none: words and a button of a page there is
- **Size**: XS
- **Risk**: low: words of the site.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST222
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs tests/tests/site_guides.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Site
