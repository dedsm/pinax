---
status: accepted, amended on 2026-12-27 (decision 4: what holds that `main` alone publishes), and by D-090 (its colours)
date: 2026-12-26
---

# D-074: The site is made by Starlight, in Primer's colours, from Pinax itself

## Context

A site with videos and guides was asked for on 2026-12-26, in the app's design system, organised by Diátaxis, and kept up to date by checks as Pinax changes. Two tools that make such
sites were tried that day, each with the same pages and the same video, built with no network:

- **Doctocat** (`@primer/doctocat-nextjs` 0.12.0), GitHub's own theme for Primer's documentation, on Next.js. It uses Primer's components. Its header has GitHub's mark and its footer
  `© GitHub, Inc.`, both fixed in its code. Its packages weigh 827 MB.
- **Starlight** (`@astrojs/starlight` 0.43.4), on Astro. Its colours are variables, set to those `@primer/primitives` publishes. It has a search that needs no server, and names no company. Its packages
  weigh 272 MB.

## Decision

1. **Starlight makes the site**, and its colours, light and dark, are Primer's own variables, never values copied from them.
2. **It stands apart from the app**: a folder and a lock file of its own. It imports nothing of the web app, and nothing Pinax ships needs it. The map gains one context, `Site`, kind `tooling`,
   paths `site/**`, reads nothing, uses Starlight. Its reference pages are generated files, written into it by Build and verification from what the owning contexts declare: the commands, the page fields, the settings, and the web
   app's one list of shortcuts, once it has one.
3. **The videos are recorded by the browser the tests use**, over the invented stores, by the library the tests already have. No program for editing videos is added. The browser's package takes
   the encoder the recording needs, which it leaves out today: `uses` of Acceptance tests gains ffmpeg, as Playwright packs it. `uses` of Build and verification gains GitHub Pages.
4. **Videos and pictures of the site are never committed.** They are made when the site is published, so the repository holds no large file and needs no Git LFS. The README shows them from the published site.
   That `main` alone publishes is held by the repository's `github-pages` environment, whose rule of branches let only `main` in on 2026-12-26. No check of ours judges who publishes, on what event or in which steps: until
   2026-12-27 the site's did, a linter of our own for one short file, whose tests took CI some 40 s.
5. **The commands in pages are run by a maintained crate that tests commands in markdown** (`trycmd`), set up as it needs to run in the tests' sandbox. It was not tried there on 2026-12-26: if it cannot, the build stops and asks, and writes no runner of its own.

## What was found when it was built

- `trycmd` runs in the tests' sandbox. It passes in silence over a block that is not exactly `console`, one that is indented, and a program it was not given. So each line is handed to a shell, as a
  terminal would be, and the site's check refuses a block of commands that `trycmd` would pass over.
- The reference's page of commands is written by `clap-markdown` from the argument parser's own declaration; those of the fields and the settings by the tables the store's manual already has.
- `starlight-links-validator` refuses, as the site is built, a link to a page or a part that is not there, the front page's buttons among them.
- The site's check reads the pages with the markdown parser the site's packages bring (`mdast-util-from-markdown`, with its MDX and frontmatter extensions), so a block in a quote or a list, which `trycmd`
  does not see, is found.
- Building the site takes about 2 s. Its packages, fetched where the web app's are and beside them, take about 8 s with an empty cache. In CI each share of the check fetches them, since which share has the site's
  tests is known only once they are built and listed: accepted for now.
- The publishing workflow reads the compile cache of CI's check and never writes it: its job has that job's name in the file, which is in the cache's key.
- **The videos** need no program for editing and no overlay of ours: Playwright's screencast records the page, and its own marks of an action draw the pointer, moved to what is pressed, and a mark there.
  The name it writes of each action is hidden by a style, as Playwright's own tools hide it. The encoder is the one Playwright packs, 5 MB.
- A walk holds what is done and what is typed, never the names of what is pressed: it takes those from the page's numbered steps, in bold, in their order. So a page and its video cannot say two things, and
  a test that walks the steps, with no pause and no recording, learns that either is wrong.
- A recording pauses between two presses so that a person can follow it. The pause is a timer of the page it records, which only a recording asks for.
- A video is 1280 by 800, with the layout of the approved pictures' 1440 by 900, so that its text and the pointer are larger where a page shows it at about half its size.
- A build that records nothing draws the first screen of each video all the same, and its page asks for a video only when it is played. The tour takes 55 s and 4.8 MB, the guide's 39 s and 3.8 MB.
- Build and verification's `uses` gains ffmpeg too: it starts and holds the browser the tests share (D-058), whose server runs the encoder.
- The videos have an invented store of their own (`tests/src/filmed.rs`), of the same port as the pictures'. The pictures' stores are crowded and odd on purpose, to show what a screen does with a long name or a full list, and stand on
  another day. A video needs one quiet day that a person can follow, with the 1:1 its guide is about held on it, and it changes the store as it goes.

## Rejected

- **Doctocat.** The site would say it is GitHub's. Taking that out means keeping a changed copy of its header and footer.
- **Pages in the README alone.** GitHub plays a video there only when it was uploaded by hand, so none could be remade by a job.
- **Recording by hand.** A video would be wrong from the first change of a screen, and nothing would say so.

## Costs

A second set of npm packages to keep up to date, and Astro, which nothing else here uses. The site looks like the app without using its components, so a change of Primer's look beyond its
variables is followed by hand.

## Reversal

Doctocat taking a mark and a footer of one's own, with its components wanted in a page; or Starlight no longer maintained.
