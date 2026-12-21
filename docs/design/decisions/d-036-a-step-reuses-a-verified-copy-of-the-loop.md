---
status: accepted
date: 2026-12-21
---

# D-036: A step reuses a verified copy of the loop

## Context

Every step takes the loop's folder from `origin/main` into `tmp/loop/loop/<commit>/` and runs that copy, so a change to
the loop is never graded by its own edit (README, "The steps run as origin/main has them"). Taking it meant one
`git cat-file --batch` and a write of every file on every step, never reused, and node compiled each module afresh: a
step was about 200 ms of CPU, three quarters of it its start (ST105's profile of 2026-12-21).

## Decision

- A copy already in the records is run again when each of its files hashes to the blob `origin/main` holds (git's own
  blob hash, computed in the step's process from `git ls-tree -r`'s ids) and it holds no other file; anything else is
  taken again. A copy edited in the records still judges nothing.
- The step turns on node's compile cache (`module.enableCompileCache`, node 22.1 and later) in
  `tmp/loop/loop/.compiled/` before it loads the copy: node checks each entry against the module's bytes on
  load, so a stale entry is never used. That check guards against staleness, not forgery: the cache sits in the
  records, which the builder can write as it can write the gate's own records, so it guards the copy no less than the
  records already do.
- Each git question a step asks is answered once between two of its writes (`lib.mjs`'s `run`): any program but a git
  command that only reads, gh and the launcher's epic reader, tests and full check is a write and forgets the answers: the launcher's cargo, the formatter, rewrites the tree.

## Rejected

- Reusing the copy by its folder's name alone: a copy edited in the records would then judge.
- Bundling the loop into one file: a build step and its freshness check for what node's cache gives.

## Costs

A step still asks git for `origin/main`'s tree on every run, and reads every file of the copy to hash it.

## Reversal

A step's start measured no cheaper than before this change on the same machine.
