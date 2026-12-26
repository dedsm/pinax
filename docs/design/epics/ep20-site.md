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

### ST185: Pinax has a site, with a tour, a first tutorial and a reference made from Pinax

A person who opens the site learns what Pinax is, watches it for a minute, makes a first store by following a page, and looks up any command, field or setting.

The site has four parts, those of Diátaxis, chosen on 2026-12-26: `Tutorials`, `How-to guides`, `Reference` and `Explanation`, in that order. This story fills the first and the third, with one
guide and one explanation, so that each part has a page; ST186 writes the rest. The layout and the colours are those of three pictures of a trial, under `docs/design/web-app/`: site-home-light-wide.png, site-guide-light-wide.png and site-guide-dark-wide.png. Their words are placeholders.

A video is a walk through the web app at a pace a person can follow, over an invented store. The same steps are walked by the tests with no recording and no pauses, so a pull request
learns that a video is broken without making one.

Publishing is a job of its own after a merge, which nothing waits for. GitHub Pages is turned on for the repository when this story is built, agreed on 2026-12-26.

- **AC185a** `test`: the front page says what Pinax is in two sentences, has the tour, `Make your first store` and `See the guides`, and a list of what Pinax does, each with a picture and a link to its page. The tour is about a minute: the day, a 1:1 held and closed, a task added and finished, and the Inbox emptied.
- **AC185b** `test`: `Your first store` goes from an installed Pinax to a store with a goal, a project and the day opened in the browser. Its commands after the install, run word for word, do that.
- **AC185m** `person`: the page is followed once from its first line, install included, on a machine or an account where Pinax was never installed, and nothing it needs goes unsaid.
- **AC185c** `test`: every command shown in a page as one to run is run in the page's order, in one store made for that page, and what the page says it prints is what it prints. A command that cannot be run there is marked in the page's source with the reason, which the check lists.
- **AC185d** `check`: the reference has every command with its flags, every page field, and every setting with its default. It is made from what Pinax declares of each, and a stale page fails `scripts/dev check`, with the command that remakes it.
- **AC185e** `test`: a video has a page's steps in the page's order: what is pressed in the video is named by the step beside it. A name in a step that is not on the screen fails the test, which says which page and step. A line under the picture says each step in the page's words, so a video needs no sound; the steps beside it are its text for those who cannot see it.
- **AC185f** `check`: each command of the reference and each screen of the web app is named by a page that is not the reference, or is on one list of those with none yet, each with the story that will write it or the reason it needs none. A command or a screen on neither fails the check, and so does one on the list that has a page.
- **AC185g** `check`: a link to a page or a part of a page that is not there fails, and so does a page in none of the four parts.
- **AC185h** `test`: the site is in the design system's colours, light and dark, following the reader's setting. Its pages have no WCAG 2 A or AA violation in the two shapes screens are looked at in, are reached with the keyboard, and nothing scrolls sideways at 390 px, since this site, unlike the app, is read on phones too.
- **AC185i** `check`: one workflow of its own records the videos, builds the site and publishes it, on a push to `main` that changes the site, the web app or a command. It alone holds the permission to publish, on that event alone, and no required job names it. A pull request builds the site without the videos.
- **AC185k** `person`: after the merge the workflow has published the site at its address, tour included, and the checks of the pull request did not wait for it.
- **AC185j** `doc`: the README is short: what Pinax is, a picture of the day in light and in dark that leads to the tour, both shown from the published site so they are never older than it, what it does in a line each, how to install it, and where the site is. What it said beyond that is on the site or in AGENTS.md, and nothing is lost.
- **AC185l** `person`: the tour is watched once, on the published site, and is one to be proud of.

- **Size**: M: one new thing a person uses, the site. It shows one of the signs: it brings a site generator with packages of its own, an encoder for the browser already pinned, and a crate that runs commands in pages, beside a workflow and three checks. They stay together since each serves the same few pages and none can be seen without them, and no context of Pinax's own changes its rules. The guides, with the skill they are written by, are ST186's, and the app's shortcuts are ST187's.
- **Risk**: medium: it adds a workflow that may publish to the public, a tool and its packages to the build, and a context to the architecture's declaration. It changes nothing a store holds.
- **Status**: open
- **Depends on**: ST184
- **Open decisions**: the look in the three pictures, shown on 2026-12-26 and not yet answered
- **Done when**: `scripts/dev test tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Command line (composition root); Build and verification

### ST186: The site has a guide for each thing a person does, and says why Pinax is as it is

A person finds the page for what they want to do, with its video, and can read why Pinax works the way it does.

- **AC186a** `test`: `How-to guides` has a page for each of: hold a 1:1 and close it; prepare a performance review; keep evidence as it happens; empty the Inbox; add, date and finish tasks; work with an agent on a page or a task; see what changed; plan the quarter's goals; use Pinax on a second machine; and connect an agent. Each done in the web app has its video, by ST185's rules, and each says what to tell the agent to have it done instead.
- **AC186b** `test`: `Tutorials` has a second page, `Your first week`: a day begun, something captured, a 1:1 held, and the week looked back on, with its video.
- **AC186c** `doc`: `Explanation` says why plain files, how the encryption works and what it does not hide, why an agent does the writing and what stops it from breaking a store, and how the day chooses what it shows.
- **AC186d** `check`: the list of commands and screens with no page holds none that waits for a story.
- **AC186g** `doc`: a skill of this repository says how a page of each of the four parts is written, how a video is made, and what to do when a check here fails. AGENTS.md has the rule: a change of what a person sees or runs changes its page in the same story. The builder's instructions name the skill, and the general reviewer is asked whether a page now says something untrue, which no check can see.
- **AC186e** `person`: the guides are read once, and each says what is really done.

- **Design**: none: pages of the kinds ST185 makes, with no new part
- **Size**: M: pages of one kind, each with a walk; long to write and simple to judge. It holds a second thing, the skill with its rule and the loop's two instructions, in files of its own: it stays because it says how such pages are written, these pages are the first written by it, and a reviewer judges each by the other.
- **Risk**: medium: it changes the loop's instructions and AGENTS.md; the rest is pages and videos.
- **Status**: open
- **Depends on**: ST185
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs` passes, then `scripts/dev check`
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
- **Status**: open
- **Depends on**: ST184, ST185
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/site.rs tests/tests/web_find.rs tests/tests/web_change.rs tests/tests/web_meeting.rs tests/tests/web_session.rs tests/tests/web_walk_inbox.rs` passes, then `scripts/dev check`
- **Contexts**: Web app (the browser's side); Build and verification
