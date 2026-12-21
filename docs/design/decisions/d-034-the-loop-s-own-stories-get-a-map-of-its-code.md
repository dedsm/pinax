---
status: accepted
date: 2026-12-21
---

# D-034: The loop's own stories get a map of its code

Reverses D-024 for the stories that change the loop (those of an epic that is one of the loop's own files, its
`loopPaths`); D-024 stands for every other story.

## Context

Every loop story's builder opens by finding its way through the loop's files: whole files read into its context
(`cat loop.mjs`, `ls -R`, `wc -l` over every file), carried by every later request. The tally prices that reading
before red as the largest carry of a loop build: $17.59 over 11 builds (ST105's profile of 2026-12-21). The loop is
about 16,000 lines in a dozen modules, four of them past 1,000 lines, and none of them names where its functions are.

D-024 took the computed reading list away because it chose files for the builder and the builder read its own way
regardless. A map is not a list: it says what is where, and the builder still chooses what to read.

## Decision

- `loop/map.mjs` generates `loop/map.md` from the loop's code: each file of the loop's folder, what it does (its header
  comment's first sentence), and its exported functions with their line ranges.
- `scripts/check.d/loop` checks it fresh before the loop's tests run (`map.mjs --check`; `--write` regenerates it), so
  a stale map fails the check (AGENTS.md rule 4).
- The brief of a story whose epic is one of the loop's own files names the map (`map: …`), and says so when the map is
  stale. Nothing tells the builder to read it, or which lines.
- The generator scans the text itself: node exposes no parser, and vendoring one (as the loop vendors sax) for a
  dozen of the loop's own files would weigh more than the scan, which follows strings, template literals, comments and
  regular expressions only to tell a declaration at the first column from a line inside a literal (rule 10, D-031).

## Rejected

- A reading list per story (D-010's, which D-024 ended): it chose the builder's files and was read past.
- A map of every file of the checkout: the reading that costs is the loop's own, and the crates have their docs.
- A map kept by hand: it would go stale the first time a function moved.

## Costs

A file to regenerate with every change to the loop's code, which the check enforces; the brief reads the map and the
loop's files once to say whether it is fresh.

## Reversal

D-024's own measure, set on the loop's builds: the builds after this change against those before it, as the tally's
judge compares a loop change (the same size and risk): the reading before the first write, dollars, and the general reviewer's findings.
The reading before the first write no lower, or dollars or findings rising past the judge's thresholds, reverses it.
