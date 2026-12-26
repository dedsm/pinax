---
status: accepted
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
5. **The commands in pages are run by a maintained crate that tests commands in markdown** (`trycmd`), set up as it needs to run in the tests' sandbox. It was not tried there on 2026-12-26: if it cannot, the build stops and asks, and writes no runner of its own.

## Rejected

- **Doctocat.** The site would say it is GitHub's. Taking that out means keeping a changed copy of its header and footer.
- **Pages in the README alone.** GitHub plays a video there only when it was uploaded by hand, so none could be remade by a job.
- **Recording by hand.** A video would be wrong from the first change of a screen, and nothing would say so.

## Costs

A second set of npm packages to keep up to date, and Astro, which nothing else here uses. The site looks like the app without using its components, so a change of Primer's look beyond its
variables is followed by hand.

## Reversal

Doctocat taking a mark and a footer of one's own, with its components wanted in a page; or Starlight no longer maintained.
