---
status: accepted
date: 2026-12-26
---

# D-075: A folder for each feature of the web app, held by dependency-cruiser

Amends D-043, on how the browser's side is laid out.

## Context

`web/src` has its screens in one folder and, beside it, files that each hold one part of every feature: `changing.ts` every change and the state of every box, `network.ts` every request, `opening.ts` every
screen's opening, `app.tsx` every screen's kind. Of the stories landed from 2026-12-20 to 2026-12-26, sixteen changed `opening.ts`, sixteen `network.ts` and twelve `app.tsx`. Two stories of the app cannot be built at once
without meeting there, and nothing stops a screen from importing any other. The rest of the code has its boundaries checked (AGENTS.md rule 1); the browser's side has only those of the design system, the network, the storage and the clock.

## Decision

1. **`web/src/features/<name>/` for each thing a person does**: `day`, `lists`, `page`, `meetings`, `reviews`, `inbox` (with capture), `tasks`, `work` (the state, the date, the focus and the next step of a page,
   with their boxes and a row's menu), `changed`, `find`, `sessions`. Each has its screens, boxes, changes and requests, and an
   `index.ts` with what it offers.
2. **`web/src/shared/` for what several use**: opening and following a screen, saving a change and its undo, the frame's pieces, text and links, a list's row with what narrows a list, and
   how a screen with a sheet and what stands beside it is laid out, which the tasks' screens use as the lists and the pages do. It imports no feature. `web/src/ui/` stays the design system's one place, and the
   network, the storage, the clock and the page's address, with its history, each keep one file, which holds how they are reached and no feature's request. The address and the history leave `opening.ts` for
   `web/src/history.ts`, and `uses` in the declaration names it; the other three stay where they are. `network.ts` takes the host it calls from there, and the lint that keeps the clock, the storage and the network each to its file keeps the address too.
3. **`web/src/app.tsx` is the root**: the one file that imports every feature. A screen's kind and a box are each looked up in what the features offer, never in a list of cases elsewhere. A screen's file has a name no other screen's
   has, whatever their folders: the pictures are named by it, and `scripts/dev draw` refuses two.
4. **The features stand in rows, and one uses only those in a row under its own**, through their `index.ts`: `day` and `changed`; under them `page`; then `meetings`, `reviews`, `lists` and `inbox`; then `tasks`; then `work`; then `sessions` and `find`. So the day
   starts a session and finishes a task, a list opens a row's menu, a page shows its talks and its reviews, a meeting finishes a promise and a task takes a date in the box a project's has, as today, and no two features can make a circle. The configuration of point 5 holds the rows from then on, and this record why
   there are rows. Moving a feature to another row is a decision record.
5. **`dependency-cruiser` holds it**, run by the web app's check over `web/src`, with the features and what each may use declared once in its configuration. It reads types' imports too. A feature with no row is refused wherever it is used, or no rule would hold it, and so is a feature used by any file
   outside the features but the root. It refuses files that import each other in a circle, but in
   `web/src/shared/text/`, which draws a page's text: a text holds topics and marks, and each of those holds text. A break of each rule is planted and seen refused by the check's own test, since a rule whose path matches nothing passes in silence.

The declaration keeps one context for the browser's side: a folder is no context, since they share one bundle and one owner.

## Rejected

- **`eslint-plugin-boundaries`.** It would hold the rows, inside the lint that is there already. Asked on 2026-12-26 whether `dependency-cruiser` was not better, both were run on a copy of `web/src`. The plugin judges each import alone, so files that
  come to import each other through a third are never seen; `dependency-cruiser` 18.9.1 saw the five such circles there are, all in the drawing of text, and took a second for 106 modules. Six breaks planted in a small tree of features, one of them an
  import of a type, were each refused, and what is allowed was not. It was chosen that day for seeing the whole, at the price of a second program.
- **`eslint-plugin-import`**, which a plugin of ours installs already. Its `no-cycle` and `no-restricted-paths` could hold most of this in the lint, by their documentation; neither was run here. It leaves imports of types out of a circle, and the rows would be
  zones written out pair by pair in one rule and the circles in another, where `dependency-cruiser` has both in one list and reads types.
- **A package for each feature.** Each needs a manifest and a build, for one bundle that ships whole.
- **Moving a feature when a story next touches it.** Two layouts would stand side by side for months, and the rule could hold neither.

## Costs

One change that moves most of the browser's files, during which no other story of the app is built. The history of a moved file is followed with `git log --follow`.

## Reversal

A feature that cannot be added without changing the shared place, more than once.
