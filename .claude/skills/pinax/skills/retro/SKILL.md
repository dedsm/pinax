---
description: Look back over every feat run in this checkout, and propose a guardrail for what repeats
argument-hint: ''
---

Runs the `pinax:retro` workflow (`.claude/skills/pinax/workflows/retro.js`) over the report of every
`/pinax:feat` run made in this checkout: each `tmp/pinax/feat-*/result.json`. It reports, per cause (spec
gap, test defect, implementation, environment, runner, by the name each report gives it, so a cause feat adds is
counted too), the runs and the time it cost (the steps its items cover: a retried attempt, an objection's arbiter and
narrowed tests, the fix round that answered a kept finding, the last try that stopped a run);
the attempts per epic; the findings per review lens; the declared size against the triage's and the actual; and the
timing: each run's wall time and each phase's, the time lost to retries and to each cause, the runs that hung or timed
out with the load they ran under, the minutes per hundred changed lines of code and of tests, per size and per risk, over the runs whose lines
were measured (a run that stopped has none, and is listed as unmeasured), and each phase's minutes by the model its
steps ran on (`phaseModels`, `phasesByModel`), from the model and the effort each step of `timing` records.

Its agents run on their own models (retro's `ROLES`): the agent that lists the reports, each report's reader and the
agents that take the checkout's state Sonnet at low (each reads with the Read tool, or runs its command as
`rtk bypass <command>` where rtk is installed, so no output filter cuts what it reads); the agent that writes the
guardrails Opus at high.

It flags a run over twice its size's median wall time, and a phase whose share of the run grew across three runs in a
row, each with the runs that show it. A cause seen twice or more, any spec gap, or a flag seen in two runs or more
becomes a proposed guardrail: a decision record written from `docs/design/decisions/_template.md`, with
`status: proposed`, in `docs/design/decisions/`, with its evidence and a suggested change (a check, the story template,
the runner, a phase's effort, a slow tool). The records are left uncommitted and nothing else may change: the workflow takes the checkout's state
(HEAD, and each changed or untracked file with its hash) before and after the records are written, and names every
other path that changed, and a moved HEAD, as a stray. Each guardrail is decided by the session that runs the build, after the run: accepted (applied, the record set to `accepted` and committed with the change) or dropped (the record set to `rejected` with the reason). This skill commits nothing.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **Run directory**: `<run-dir>` = `<checkout>/tmp/pinax/retro-<date +%Y%m%d-%H%M%S>`, made with `mkdir -p`.
   `<checkout>` is the absolute path of this checkout.
2. **Run**: this skill authorizes the Workflow tool. Call it by name, or with
   `scriptPath: "<checkout>/.claude/skills/pinax/workflows/retro.js"` when the name is unknown:

   ```
   Workflow({ name: "pinax:retro",
              args: { checkout: "<checkout>", configScript: "<checkout>/.claude/skills/pinax/workflows/config.js" } })
   ```

   Wait for its completion notification. Write the result to `<run-dir>/result.json`. Its `tokens` sums each run's
   `usage` per epic, and per phase and per cause by time share (runs without usage are listed in `tokens.unknown`). Its
   `loop` counts each loop fault kind across runs; a kind seen in two runs or more is a candidate guardrail for the loop
   itself (`loop.epic` names them: together, a loop epic to build).
3. **Leave it**: commit nothing, and change nothing the workflow did not: the guardrails it wrote stay uncommitted in
   `docs/design/decisions/`, for the session that runs the build to accept or reject.

## Report

```markdown
## Retro: <n> feat runs

### Causes
| Cause | Seen | Runs | Minutes |
<one row per cause, unnamed last>

### Attempts and sizes
<per epic: each run's status, attempts and retries; declared, triage's and actual size, when they differ>

### Lenses
<per lens: found, kept>

### Timing
<each run's wall time and its longest phase; the time lost to retries and to each cause; each hung or timed-out run
with its load; minutes per hundred changed lines of code and of tests, per size and per risk; runs with no timing, and
runs with no measured lines>

### Flags
<each flag, with the runs that show it>

### Guardrails proposed
<each record written, by its path and title, uncommitted; each candidate skipped, with why; or none>

<!-- When `strays` is not empty, say so first, in bold: each path the run changed outside a new record, a moved HEAD,
or a state it could not take, to undo. -->
```

## Never

- Never commit or push, never accept a guardrail, and never edit the workflow's result or a record it wrote.
