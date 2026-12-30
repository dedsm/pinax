---
description: Write or change a page of Pinax's site, or its video, when a change alters what a person sees or runs, or when a check of the site fails
argument-hint: '[<page or guide>]'
---

A change of what a person sees or runs changes its page in the same story (AGENTS.md, "A page of the site"). The site is
in `site/` (D-074), its pages in `site/src/content/docs/`. Read a page of the same part before you write one:
`guides/hold-a-one-to-one.mdx` for a guide, `tutorials/your-first-store.mdx` for a tutorial,
`explanation/why-plain-files.md` for an explanation.

## Find the page

`grep -rn '<the command, the button or the screen>' site/src/content/docs site/public` finds the pages that name what changed.
`site/public/install-with-an-agent.md` is no page: an agent follows it, with nothing else read, to install Pinax with a person. It says what `pinax init`, `clone`,
`encrypt`, `hooks` and `setup` do and what to make of some of the words they print (`unlocked`, `locked (no key on this checkout)`, the questions of `pinax setup`), so it changes with what they do and with what they print, and holds for the latest release, which its install line brings: it gives each command itself and leans on nothing `pinax init` prints. And it sends its reader to no page of the site. What is chosen while installing (a switch of the Home Manager module, an option or a question of `pinax setup`) is named by it and by the install guides, `your-first-store.mdx` or `connect-an-agent.md`.
`site/unnamed.yaml` lists the commands and screens no page names yet, each with the story that writes its page or the
reason it needs none. A new command or screen goes in a page, or on that list. One that got a page leaves the list.

## The four parts

Each page is in one part, by what its reader wants. Do not mix them: link to the other part instead.

| Part | Its reader | How it is written |
|---|---|---|
| `tutorials/` | is new, and learns by doing | One path from an empty start to something that works, in one store. Every step is there, the install included, and shows what it prints. No choices, and why only in a sentence. It ends with where to go next |
| `guides/` | knows Pinax a little, and wants one thing done | The title is the thing: `Empty the Inbox`. First when a person needs it and what they need before. Then numbered steps in the app with their video, the commands that do the same, and last `Have your agent do it`, with what to tell the agent, in a quote |
| `reference/` | looks one thing up | Never written by hand: `scripts/dev conform site-reference --write` makes it from what Pinax declares. A wrong sentence there is mended where the command, the field, the setting or the web app's shortcut (`web/src/shared/shortcuts.ts`) is declared |
| `explanation/` | wants to know why | What is gained, what it costs and what it does not do. No steps and no commands to follow |

In all of them:

- Short sentences and plain words, to `you`. Say what a person does and sees, not how Pinax does it.
- Write a name as the screen has it, letter for letter: in bold in a step of the app, as code for a command.
- Write only what you did or read in the code. Run each step before you write it, and look at the result.
- People and work are invented: those of the port in `tests/src/filmed.rs`. Never a real name or a real store.
- What a reader has otherwise than the page (an id, a date) is said to be theirs. Never ask them to type one of ours.

## Commands

A block of commands is `console`, at the line's start: `$ ` before each line that is typed, and under it what it prints,
`...` for lines left out. `tests/tests/site.rs` runs them in the page's order in one store made for the page, its clock
at 2027-01-11, and compares what they print. A command that cannot run there is `sh unrun="<reason>"`, with no `$ `. A
sentence may name a command, but never tells the reader to run it: that needs a block.

## Pictures

`<Screen of="<state>" shows="<what is in it>" />` is a screen in a state of `scripts/dev draw --list`, light and dark. Look at the
drawing first (`scripts/dev draw tmp/drawn <state>`): some are crowded on purpose. It is what names a screen for the check; a video does not.

## A video

`<Video of="<name>" shows="<what is in it>" />` stands under the numbered steps it shows. It is a walk of `WALKS` in `tests/src/filmed.rs`, of
the guide's own name, in the list by name. A walk holds what is done, never what it is done to: that is the next name in bold of
the page's steps, in their order.

1. Write the page's steps. Everything in bold in them is done or seen in the video, so each step has at least one name, and nothing else is bold.
2. Write the walk, one thing for each name: `Opens` a link, `Presses` a role, `Picks` a choice of a list, `Ticks` the
   button at a row's end, `Writes` into a field, `Fills` one that holds something or a day, `Tells` a session, `Sees`
   what is only read. `IsShown` waits for what a press brings, `IsGone` for what it takes away: these two take no name.
3. What the video needs in the store goes in that file's store, which every video shares: walk the others after it.
4. Add a test that walks it and asks what the store holds after, beside those of `tests/tests/site_guides.rs`, and run it.
5. Record it and watch it: `scripts/dev site --videos tmp/site`, then `tmp/site/videos/<name>.webm`. About a minute at most.

A video is never committed. The publishing workflow records them all after the merge.

## When a check fails

| What it says | What to do |
|---|---|
| `guides/….mdx, step 3, “…”`, from a test or a recording | The app no longer has that name there, or the step and the walk are out of order. Open the screen, and mend the page, or the walk when the page is right |
| `named and never come to`, or `no step names what is done next` | The steps and the walk differ in number. Add or remove on the side that is wrong |
| `step 3 names nothing, so the video cannot show it` | Put in bold what the step presses or shows, and give the walk what is done with it. A step with nothing to show is a sentence under the steps |
| A command of a page `failed`, with what it printed | When the change meant it, put what is printed now in the page and read the sentences around it. When not, the change broke the command |
| `is named by no page` | Name it in the page it belongs to, or in `site/unnamed.yaml` with a story or a reason |
| `the choice … is not named by the install guides`, or `by the text an agent installs from` | Name it there as code, with what it does, or in `site/unnamed.yaml` under `choices` with why nobody who installs needs it |
| `has a page, …: take it off this list`, or `is named by both …` | Take it out of `site/unnamed.yaml` |
| `not run by the tests, and no reason said`, `told to be run in a sentence` | Give the command a block, as above |
| `is no state of a screen` | A state was renamed: `scripts/dev draw --list` has them |
| `the site is not built`, with a link | The link goes to no page or part. A heading that was reworded has a new address |
| `… is not what Pinax declares` | `scripts/dev conform site-reference --write` |

`scripts/dev test tests/tests/site.rs tests/tests/site_guides.rs tests/tests/site_videos.rs tests/tests/site_shortcuts.rs tests/tests/asks_site.rs` runs the pages and walks. `scripts/dev conform site` runs the rest, once
`scripts/dev draw --list` and `scripts/dev cargo build -p xtask` ran. No check knows whether a sentence is true. Read each page your change touches from its first line, as someone who follows it.
