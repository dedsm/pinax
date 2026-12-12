# Pinax build-loop skills

A skills-directory plugin: Claude Code finds it in place, in each worktree's `.claude/skills/pinax/`, and names its
skills `/pinax:<name>` and its workflows `pinax:<name>`. No marketplace and no install step.

| Skill          | Workflow              | What it does                                                                                                       |
| -------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `/pinax:feat`   | `workflows/feat.js`   | builds a story's next ready epic: a triage of size and risk, failing tests, the code, a review, the done check run |
| `/pinax:review` | `workflows/review.js` | reviews a change: lenses by size and risk, one verifier, the checks                                                |
| `/pinax:retro`  | `workflows/retro.js`  | reads every feat run's report: causes, attempts, lenses, sizes and timing; proposes a guardrail for what repeats   |

Every command the workflows give an agent is one plain command: `scripts/dev`, `workflows/watch.sh`, or a script in
`workflows/bin/`. None goes through `bash -c` or a `cd` chain, which would ask the person at the desk for approval;
`timed()` in each workflow refuses to build one.
