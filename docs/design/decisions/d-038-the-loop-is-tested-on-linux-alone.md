---
status: accepted
date: 2026-12-24
---

# D-038: The loop is tested on Linux alone

## Context

The owner's decision of 2026-12-21: what CI proves on macOS is the program, and the build loop is tested on Linux. It
reverses, for the loop's tests only, the decision of 2026-12-19 that kept them on macOS. GitHub runs at most five
macOS jobs of this account at once, and a run that touched the loop asked for five (two check shares, two loop shares,
the package job): other pull requests' and merges' runs waited for a runner, three merges' runs on `main` on
2026-12-21 failed on a macOS job that never got one, and the macOS loop shares were also a run's longest jobs (246 and
235 s against health's 180 s target). A merge whose tree is its pull request head's also ran the loop's tests again on
`main`, though the check jobs already ran no tests there.

## Decision

- CI runs the loop's tests on Linux alone. Developing Pinax on macOS stays supported, its loop included, as best
  effort: a failure there is a bug of the loop, fixed when an agent meets it, in a way that works on both platforms
  rather than a branch for macOS alone, the loop's tests still passing on Linux.
- A push to `main` whose tree is its pull request head's runs none of the loop's tests: the loop job's first step
  says so and ends it. `loop/touches.mjs --merge` answers whether a push is one, for that step and the check jobs'.
- A change that touches of the loop's paths its epic alone (the loop config's `loopText`) runs none of the loop's tests,
  on the desk or in CI, since none reads it: what two of them held of every epic's text, the epic reader refuses
  (`scripts/dev epic problems`). A change of any other of the loop's paths runs them all.
- Since 2026-12-26 two jobs run them, `loop tests (linux, 1/2)` and `loop tests (linux, 2/2)`, each file in one of them,
  dealt evenly by size by the check's own dealer (`scripts/shares.mjs`), as many at once as the runner has cores.
  `node --test-shard` deals by name alone, which left the shares uneven and the longest file for the end; the size needs
  no record of times to keep, and dealt the files measured in that run to within 2% of each other. One job had run them three at a time in 4 min 13 s (run
  51915392850), and a change of the loop waited for it alone.

The jobs that remain are the Linux check's six shares, `check (linux, 1/6)` to `check (linux, 6/6)` (two until
2026-12-25, four until 2026-12-26), `check (linux, nix)`, which passes when all six did, `package (linux, nix)`,
the loop's tests' two, `loop tests (linux, 1/1)`, the name `main` requires, which passes when both did, and, while the macOS jobs are on, `check (macos, 1/2)`, `check (macos, 2/2)` and
`package (macos, nix)`. This amends D-026's list of required checks and its proof for a landing after GitHub's rebase.

None of them runs a browser test again with late answers: there is no such run any more (D-058).

The number of Linux shares was four for a day, the fewest whose longest job is within 10% of the best, each number measured four times on 2026-12-25 on one
tree, its compile cache warm, the three numbers side by side:

| Linux shares | The longest check job, each run: s | Median | The whole run, each: s | Median |
|---|---|---|---|---|
| Two | 527, 582, 569, 558 | 564 | 542, 602, 586, 576 | 581 |
| Three | 451, 456, 400, 453 | 452 | 467, 476, 418, 471 | 469 |
| Four | 403, 420, 391, 417 | 410 | 421, 438, 410, 438 | 430 |

Four, by a second: 10% over its median is 451 s. By their means (440 and 408 s) three would have passed, so the two are close to even, and three is the number
to go back to if CI's jobs come to wait for a runner. One run in two shares had a browser test fail on a slow machine; its job took its whole time all the same.

Six since 2026-12-26, with three changes beside it: the crates' unit tests built and run in share 1 alone, the compile
cache restored while Nix installs, and that cache saved by share 1 of a push to `main` alone. Five pairs of runs begun
together, four shares as they were against six with the three changes: the whole run's median went from 342 s to 246 s,
faster in every pair by 82 to 137 s, the same tests run once each. More shares cost little once each but the first
compiles the black-box tests alone (28 s, from 75).

The times in `scripts/test-times.json`, Linux's tests and what share 1 alone does (`first`), are what `scripts/test-times` works out of CI's
runs 51918541017 and 51917499835 of 2026-12-26, once the browser tests were walks, less the one test that failed in the second, whose time was its wait's
limit. A desk's are one full check's of the same tests. No job runs on macOS, so its times are those of the refresh before,
put back by hand: `scripts/test-times` writes the whole file from the reports it is given, and drops the times of a platform it is given none of.

## Rejected

- **A third macOS loop share**, to bring each under the target: a sixth macOS job, past what the account runs at once.
- **The loop's tests on macOS on a push to `main` only**: the runner waits and red merges stay, found after landing.

## Costs

A change that breaks the loop on macOS alone is not seen until an agent working on macOS meets it. The guards the loop
proves (the sandbox apart, which macOS never had) are proved on Linux only.

## Reversal

The loop failing on macOS often enough to cost more in builds than the runners' waits did, or a macOS runner allowance
that no longer makes runs wait.
