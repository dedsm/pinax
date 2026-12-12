---
description: Build the next ready epic of a story, tests first, then review it, then commit and push it
argument-hint: <story id or path> [epic id]
---

Builds one epic of a story with the `pinax:feat` workflow (`.claude/skills/pinax/workflows/feat.js`). There is no plan and no approval step: the design is settled in the story before this
runs, and an epic that is not ready goes back to its story.

- **Triage** (read-only, Opus): sizes the epic from the code (files, those the list misses, lines of code and tests, the
  crates it crosses) and rates its risk with each trigger it finds from a fixed list. It stops the build (`blocked`)
  when the epic is bigger than M, its files list misses a file, or its done check cannot hold.
- **Tests first** (Opus): black-box tests at the seam the story names, driving the binary named by `PINAX_BIN`; every
  run must fail on an assertion (cargo test's summary counts a failed test; a compile error never counts). Then frozen
  by hash.
- **Build** (Opus, effort by risk): one implementer makes the tests and `scripts/dev check` pass without touching them,
  or objects to a test once per build before an arbiter (Opus) that wrote neither.
- **Review**: lenses by size (XS correctness, S adds docs, M adds architecture; any risk trigger adds security), Opus
  except the docs lens (Sonnet), then one verifier (Opus). Fix rounds by risk (one, two at high) and one more for M.
- **Done check**: the epic's own commands run on the branch; one that does not pass stops the build (`escalate`).
- **Report**: `result.json` with the triage, the actual size, every check run, the timing of each step and a cause for
  every retry, objection and kept finding; `/pinax:retro` reads them all.

Every command an agent runs is one plain command (`scripts/dev`, `watch.sh`, or a script under
`.claude/skills/pinax/workflows/bin/`), never through `bash -c` and never after a `cd`: either would ask the person at
the desk for approval, and the build runs unattended. Test runs and the full check go through `watch.sh` (`hung` when
neither the output nor the CPU time of the run's processes moved for 5 minutes, `timed out` past 30).

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Branch: !`git branch --show-current`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **Ready**: `scripts/dev story <story> [--epic <id>]`. It prints the story and the epic to build as JSON. Exit 1 means
   nothing is ready: report its `not_ready` reasons and stop.
2. **Clean**: `git status --porcelain` must print nothing; otherwise stop and say so. `<checkout>` is the absolute path
   of this checkout.
3. **Run directory**: `<run-dir>` = `<checkout>/tmp/pinax/feat-<epic id>-<date +%Y%m%d-%H%M%S>`, made with `mkdir -p`.
4. **Build**: this skill authorizes the Workflow tool. Call it with
   `scriptPath: "<checkout>/.claude/skills/pinax/workflows/feat.js"`:

   ```
   Workflow({ scriptPath: "<checkout>/.claude/skills/pinax/workflows/feat.js",
              args: { checkout: "<checkout>", runDir: "<run-dir>", story: "<checkout>/<the JSON's path>",
                      epic: <the JSON's epic>, criteria: <the JSON's criteria>,
                      reviewScript: "<checkout>/.claude/skills/pinax/workflows/review.js" } })
   ```

   Wait for its completion notification; the launch reply is not the result. A run that failed part-way is relaunched
   with the same args and `resumeFromRunId`. Write the result to `<run-dir>/result.json`.
5. **Commit**, only when `status` is `done`:
   - in the story file, set the epic's `- **Status**: open` line to `done`;
   - run `scripts/dev check`: when it fails, commit and push nothing, and report what failed;
   - `git add` the result's `files` and the story file by name, never `-A`;
   - commit with a Conventional Commits subject, `<type>(<crate>): <what>` (`feat`, `fix`, `docs`, `refactor`, `test`,
     `chore`…; the crate the change is about, without its `pinax-` prefix, or `build` for the build loop and `nix` for
     the Nix files), a body saying why, and the epic's id in an `Epic: <epic id>` trailer, never in the subject; then
     push to `main`.

   Any other status: commit nothing and report `why`. A `blocked` triage names what the story must settle (split the
   epic, add a missed file, a done check that can hold): fix the story in its own commit, then run the epic again. An
   `escalate` names what went wrong: read its causes, fix what they name (the story, the test harness, the build loop),
   and run the epic again.

## Report

```markdown
## <epic id>: <title>

**Status**: done | escalate | blocked — <why, when not done>

### Criteria
- [x] ACn — proven by <test> | [ ] ACn (`person`) — the owner checks: <how>

### Tests
<test files; the red run's failing lines; each stand-in chosen (or the cheaper route) and why; a run that ended hung or
timed out, named as which, with its load average>

### Objections
<each objection (the test, its constraint, why the story does not require it, the simpler design it blocks) and the
arbiter's ruling; for an upheld one, the narrowed test and its red run; or none>

### Size and risk
<declared size; the triage's size and risk with each trigger (where it found it); the size built at; actual files and
changed lines of code and of tests apart, fixtures and docs aside, a moved file once; over the declared bound or not>

### Done check
<each run of the done check's commands on the branch (`doneCheck`): the command, its verdict and exit status; or, when
`doneCheck` is empty, that no command proves it, which goes to Left over>

### Review
<each review's assessment, and every kept finding as fixed (how) or wrong (why)>

### Causes and time
<each entry of `causes`: its kind (retry, escalation, blocked, objection, finding), its step, its cause and the
evidence; the run's wall time, from the first start in `timing` to the last end, and its longest steps>

### Left over
<uncertainties, findings not fixed, checks not run, a done check no command ran (an empty `doneCheck`), each run of the full check in `checkRuns` that ended hung or timed
out (which, with its load average), each of the result's `leftovers` (a copy of HEAD to remove with
`git worktree remove`) and `unsettled` (a watched run no runner reported, to stop with `watch.sh stop <dir>`); or none>
```

## Never

- Never change a test the test author wrote, edit the workflow's result, or soften a finding.
- Never build an epic that is done, waits on a decision, or depends on an epic that is not done.
