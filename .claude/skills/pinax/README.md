# Pinax build-loop skills

A skills-directory plugin: Claude Code finds it in place, in each worktree's `.claude/skills/pinax/`, and names its
skills `/pinax:<name>` and its workflows `pinax:<name>`. No marketplace and no install step.

| Skill          | Workflow              | What it does                                                                                                       |
| -------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `/pinax:feat`   | `workflows/feat.js`   | builds a story's next ready epic: a triage of size and risk, failing tests, the code, a review, the done check run |
| `/pinax:review` | `workflows/review.js` | reviews a change: lenses by size and risk, one verifier, the checks                                                |
| `/pinax:retro`  | `workflows/retro.js`  | reads every feat run's report: causes, attempts, lenses, sizes and timing; proposes a guardrail for what repeats   |

The commands the workflows run themselves go through `workflows/run.sh` (started detached, polled to a compact JSON
result, read in bounded tails; long runs through `workflows/watch.sh`), relayed by a runner agent whose report the
workflow checks against what run.sh wrote. Every command the workflows give an agent to type is one plain command:
`scripts/dev`, `workflows/run.sh`, or a script in `workflows/bin/`. None goes through `bash -c` or a `cd` chain, which
would ask the person at the desk for approval; `timed()` in each workflow refuses to build one.

`node .claude/skills/pinax/workflows/test/run.mjs [scenario…]` runs the workflows offline, every hook stubbed and
run.sh, watch.sh and `bin/` for real in a throwaway checkout under `tmp/workflow-test/`; the project's side is
`workflows/test/config.mjs`. Run it after any change to the workflows.
