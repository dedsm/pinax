---
status: accepted, amended by D-037 (only in the same power state)
date: 2026-12-25
---

# D-066: A build has a worktree of its own, a copy of a compiled `main`

Amends D-028 (decision 4: no session creates or removes a worktree), D-047 (the base's clone stays built because a
checkout outlives its build) and D-037 (two checks are compared only within one checkout).

## Context

Two checkouts were made once, by hand, and every build ran in one of them in turn. On 2026-12-25 they held 94 and 105 GB,
nearly all of it what the compiler left, and their number was how many builds could run at once. A build in a folder made
for it alone would first compile everything: 3 minutes 12 seconds on the build machine, that day.

## Decision

- **The loop's scripts make a build's worktree and remove it; no agent does either by hand.** `drive/start` makes one
  named after its story, at `origin/main`. `drive/watch` removes it once the story landed, its report is on `origin` and
  the worktree holds nothing `origin/main` has not, its session no longer at work; `drive/remove` does the same by hand, and with `--abandon` removes one
  whose work is given up. The scripts remove only what `drive/start` made, which it marks in git's own folder for the
  worktree. The records of the build, its pictures among them, are kept in the clone's shared folder.
- **`main` is kept compiled**, by `drive/compile-main` after each landing, and a new worktree starts as a copy of its
  compiled files, whose blocks the two share on a file system that can. Cargo knows a source by its time, so each has the
  time it has in `main`. A lock (`flock`, which the declaration names among what the build uses, and the dev shell gives
  on macOS too) keeps one compile at a time, and none under a copy. A source that holds the folder it was compiled in (`env!("CARGO_MANIFEST_DIR")`) is the
  exception: it compiles again, or a test of the copy would read `main`'s fixtures and run `main`'s program.
- **Where no such copy can be had, the worktree compiles from nothing**, at once and beside the session: a file system that
  shares no blocks, a `main` behind `origin/main`, changed or being compiled.
- **A check's phases are set against the last landed build of the same machine in the same power state** (D-037), not of the same checkout, which is gone.
- **The base a design reviewer looks at starts as the same copy** (2026-12-30; until then with nothing built, which took 6 to
  11 minutes of each build that drew screens). One script makes the copy, for a worktree and for that tree
  (`loop/copy-main`), so what makes it safe is said once: `main` compiled at the very commit the tree is at, unchanged, and not
  compiling. Else that tree compiles from nothing, at its first drawing. It stays built for that build's later looks alone.
  `scripts/dev draw` builds by the choices of packages `main` is compiled with, since cargo compiles the dependencies again
  for another: by its own, a copy compiled 71 crates again before its first screen; by those, 14, all the workspace's, in a
  minute (that day, other builds beside it).

## Rejected

- **One folder of compiled files for every checkout** (`CARGO_TARGET_DIR`). Cargo locks it, so builds would wait for each
  other, and a program compiled for one checkout would be run by another's tests.
- **A compile cache** (sccache). It spares the compiler's work and not the linker's, which is most of what is left once the
  dependencies are compiled, and it is one more program to keep.
- **Emptying the two checkouts from time to time.** Their number would still be the number of builds at once.
- **Copying where blocks are not shared.** Some 10 GB for each build, written before it may start.

## Costs

After each landing the machine compiles `main` once more, and a story started before that ends compiles from nothing. The
sources clippy read are linted again in each copy, since clippy names the workspace's manifest by its whole path. A
screen's first look at its base costs that compile again where `main` has moved on from the commit the change sits on.

## Reversal

Builds that start with nothing compiled more often than with a copy, or a test of a copy found to have run something of
`main`'s.
