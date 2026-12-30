---
status: accepted, amended by D-062 (a fix after the round of reviews) and D-066 (what the base's clone starts from)
date: 2026-12-24
---

# D-047: A screen is judged by looking at it

## Context

The first screens of the web app passed every check and every reviewer, and were poor to look at: the day ended in a
line of plain text naming what it left out, and a page opened with ten fields under their raw names before its first
word. Primer's lint, the accessibility audit and the reviewers read code, and none of these faults is in the code. The
approved design and its guide (`docs/design/web-app/`) now say what a screen should be; nothing held a change to them.

## Decision

- A story that works in the web context or the browser's side of it names the pictures it was approved by, and the day, in its `Design` field, or says
  why no eye would notice it, or that a screen's words change and its look does not. The epic reader refuses the story without it, and the brief shows the builder the pictures
  before any code.
- `scripts/dev draw` draws the app's screens from the built binary over invented stores. Each screen declares its states
  beside those stores, in the acceptance tests' crate, whose sandbox and browser it uses; a screen that declares none
  fails the command.
- A change to what the browser draws, or to the words it is given, calls a design reviewer: an agent that opens the
  pictures of the change and of its base, and judges them by the guide's checklist against the approved ones. Its
  findings are answered as any reviewer's. A drawing that fails fails the review.
- The base is drawn in a clone kept inside the checkout, which borrows this repository's objects. It
  goes with the build's worktree (D-066). At a build's first look it starts as a copy of the compiled `main`, as the worktree
  does, or with nothing compiled where no such copy can be had; later looks find it built.
- The pictures stay in the build's records on the machine. The published report keeps their names.

## Rejected

- **Comparing each picture with a stored one, pixel by pixel.** It refuses every change that was wanted and passes an ugly
  screen for as long as nobody touches it; what it does tell, that something changed, the reviewer's brief says without
  refusing anything.
- **More rules in the linter.** A rule can refuse a plain control or a colour outside the tokens. None can say that a line
  reads as debris, or that nothing on the screen says where to look.
- **Asking the owner to look at each change.** A build runs unattended; the owner approves the design, before it.
- **Drawing every screen in the full check.** Every change would pay for it and nobody would look. The check draws one, to
  prove the command.
- **Publishing the pictures with the report.** The records' branch is public and keeps everything for good.

## Costs

One more reviewer, near the general one's cost, on a change that touches a screen, and none on any other. The first
drawing of a base that could not start as a copy of `main` (D-066) builds it from nothing, some minutes, and a second build
folder is on disk either way, its blocks shared with `main`'s when it is a copy. The states are kept by hand,
as the app's screens grow. An agent's eye is a judgment: two runs on one screen may differ in the small things.

## Reversal

The design reviewer's findings answered with a reason more often than with a fix over ten builds that called it, or
faults of a screen still found by people after it landed as often as before.
