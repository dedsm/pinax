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
