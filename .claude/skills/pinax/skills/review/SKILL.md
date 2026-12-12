---
description: Review a change with read-only lenses chosen by its size and its risk, one verifier, and the checks
argument-hint: '[<base>...<head>] [--size=XS|S|M] [--risk=low|medium|high] [--trigger=<trigger>]… [--story=<story id or path>]'
---

Runs the `pinax:review` workflow (`.claude/skills/pinax/workflows/review.js`): read-only lenses by size and
risk, in parallel (the size's: XS correctness, S adds docs, M adds architecture; any risk trigger adds security), then
one verifier that keeps or drops each finding against the code, then `scripts/dev check`, watched (feat alone hands
it a `passed` check with the working tree's hash, which it reports as reused while the tree is unchanged; run from
here, it always runs the check). No debate and no tie-breaks. This skill writes the inputs, runs it and reports what it
decided; it never reviews or re-judges anything itself.

The lenses run on their own models (review's `ROLES`: correctness, architecture and security Opus at high, docs Sonnet
at medium), the verifier on Opus at high, and the runner that relays run.sh on Sonnet at low; each step of the result's
`timing` records its model and effort. The diff and the checks go through `run.sh` as feat's commands do (see
`/pinax:feat`): the run directory is made first, the diff (`bin/diff.sh`) writes the patch and the list of changed
files, untracked files included, and a runner with no valid report is followed by another on the same directory, at
most twice. A diff that could not be taken, or a directory that could not be made, stops the review with an error: a
change is never passed as "nothing to review" because a command failed.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Branch: !`git branch --show-current`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **Target**: a `<base>...<head>` range when given; otherwise the uncommitted changes, untracked files included; with
   none, `HEAD~1...HEAD`. Resolve a range to commit ids before launching (`git rev-parse <base>` and `git rev-parse
   <head>`, each its own command), and pass `<base id>...<head id>`.
2. **Size**: `--size`, else the story's epic size (`scripts/dev story <story>`), else the size the change measures
   (`.claude/skills/pinax/workflows/bin/measure.sh`: XS up to 3 files, S up to 10, M beyond).
3. **Risk**: `--risk` and each `--trigger`, else judge them from the diff yourself: the risk (low, medium or high) and the
   triggers the change meets, from the project's list (`triggers` in `.claude/skills/pinax/workflows/config.js`). Any trigger adds the
   security lens. Nobody is asked: the build runs unattended.
4. **Run directory**: `<run-dir>` = `<checkout>/tmp/pinax/review-<date +%Y%m%d-%H%M%S>`, made with `mkdir -p`.
5. **Run**: this skill authorizes the Workflow tool. Call it by name, or with
   `scriptPath: "<checkout>/.claude/skills/pinax/workflows/review.js"` when the name is unknown:

   ```
   Workflow({ name: "pinax:review",
              args: { checkout: "<checkout>", runDir: "<run-dir>", size: "<XS|S|M>",
                      risk: { level: "<low|medium|high>", triggers: [<each trigger, or none>] },
                      target: "<local | base...head>",
                      story: "<the story's absolute path, or omit>",
                      configScript: "<checkout>/.claude/skills/pinax/workflows/config.js" } })
   ```

   Wait for its completion notification. Write the result to `<run-dir>/result.json`.

## Report

```markdown
## Review: <target> (<size>, <risk> risk<, its triggers>: <lenses>)

**Assessment**: <assessment> · **Checks**: <passed | failed: the failing lines>

### Findings
- [ ] **Fn — <severity>** — `file:line` — <what> · <why> (<lens>)

### Dropped
<each dropped finding, with the verifier's evidence>

### Not run
<lenses that did not answer; or none>
```

## Never

- Never edit the result, change a finding's verdict or severity, or report a better assessment than the workflow's.
