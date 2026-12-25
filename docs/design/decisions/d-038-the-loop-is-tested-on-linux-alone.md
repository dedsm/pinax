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

The jobs that remain are the Linux check's four shares, `check (linux, 1/4)` to `check (linux, 4/4)` (two until
2026-12-25), `check (linux, nix)`, which passes when all four did, `package (linux, nix)`,
`loop tests (linux, 1/1)` and, while the macOS jobs are on, `check (macos, 1/2)`, `check (macos, 2/2)` and
`package (macos, nix)`. This amends D-026's list of required checks and its proof for a landing after GitHub's rebase.

None of them runs a browser test again with late answers: such a run is made by hand alone (D-058).

The number of Linux shares is the fewest whose longest job is within 10% of the best, each number measured four times on 2026-12-25 on one
tree, its compile cache warm, the three numbers side by side:

| Linux shares | The longest check job, each run: s | Median | The whole run, each: s | Median |
|---|---|---|---|---|
| Two | 527, 582, 569, 558 | 564 | 542, 602, 586, 576 | 581 |
| Three | 451, 456, 400, 453 | 452 | 467, 476, 418, 471 | 469 |
| Four | 403, 420, 391, 417 | 410 | 421, 438, 410, 438 | 430 |

Four, by a second: 10% over its median is 451 s. By their means (440 and 408 s) three would have passed, so the two are close to even, and three is the number
to go back to if CI's jobs come to wait for a runner. One run in two shares had a browser test fail on a slow machine; its job took its whole time all the same.

## Rejected

- **A third macOS loop share**, to bring each under the target: a sixth macOS job, past what the account runs at once.
- **The loop's tests on macOS on a push to `main` only**: the runner waits and red merges stay, found after landing.

## Costs

A change that breaks the loop on macOS alone is not seen until an agent working on macOS meets it. The guards the loop
proves (the sandbox apart, which macOS never had) are proved on Linux only.

## Reversal

The loop failing on macOS often enough to cost more in builds than the runners' waits did, or a macOS runner allowance
that no longer makes runs wait.
