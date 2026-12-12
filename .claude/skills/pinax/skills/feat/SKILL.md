---
description: Build the next ready epic of a story, tests first, then review it, then commit and push it
argument-hint: <story id or path> [epic id]
---

Builds one epic of a story with the `pinax:feat` workflow (`.claude/skills/pinax/workflows/feat.js`). There is no plan and no approval step: the design is settled in the story before this
runs, and an epic that is not ready goes back to its story.

- **Triage** (read-only, Opus): sizes the epic from the code (files, those the list misses, lines of code and tests, the
  contexts' crates it crosses) by the stories index's rules (feat's `SIZE_RULE`: XS one behaviour, up to 3 files, in
  one context's crates; S up to 10 files and about 400 lines, in one context's crates; M up to 25 files, about 1,200
  lines and at most two contexts' crates; the kernel types they add, the adapters implementing their ports, the
  composition root's wiring of their verbs and the harness do not count as more) and rates its risk with each trigger
  it finds from a fixed list. It stops the build (`blocked`) when the epic is bigger than M, its files list misses a
  file, or its done check cannot hold.
- **Tests first** (Opus): black-box tests at the seam the story names, driving the binary named by `PINAX_BIN`; every
  run must fail on an assertion (cargo test's summary counts a failed test; a compile error never counts). Then frozen
  by hash.
- **Build** (Opus, effort by risk): one implementer makes the tests and `scripts/dev check` pass without touching them,
  or objects to a test once per build before an arbiter (Opus) that wrote neither.
- **Review**: lenses by size (XS correctness, S adds docs, M adds architecture; any risk trigger adds security), Opus
  except the docs lens (Sonnet), then one verifier (Opus). Fix rounds by risk (one, two at high) and one more for M.
  A kept finding no fix round answered (none was left, or the fixer gave it no answer) is listed in `unfixed`; one at
  or above the risk's threshold for another review (`RISKS`' `again`) stops the build (`escalate`), never `done`.
  A review whose checks gave no result (its relays failed) or an environment verdict runs again once, in
  `review-<n>-again`: that is never a fix round.
- **Done check**: the epic's own commands run on the branch; one that does not pass stops the build (`escalate`). The
  full check among them is reported as reused, not run again, while the tree's hash is the one the last passing check
  ran on.
- **Report**: `result.json` with the triage, the actual size, every check run, the attempts, the timing of each step
  (with the model and the effort it ran on) and a cause for every retry, objection and kept finding; `/pinax:retro`
  reads them all.

## Models

Each agent runs on the model and at the effort its role's table names (feat's `ROLES` and `RISKS`, review's and
retro's `ROLES`): the triage, the test author and the arbiter Opus at high; the implementer and the fixers Opus at the
risk's effort (low medium, medium high, high xhigh); the agent that names the causes Sonnet at medium; the runner,
which only relays run.sh, Sonnet at low. The result's `knobs.roles` records them, and each step of `timing`, review's
included, the model and the effort it ran on.

## Commands: run.sh

The commands the workflow runs itself (each test command, the full check, the frozen tests' hashes and their
comparison, the copy of HEAD for the red run, the tree's hash, the measure) go through
`.claude/skills/pinax/workflows/run.sh`, in a directory of their own under `<run-dir>/runs/<label>`. One runner agent
runs `run.sh start <dir> -- <command>…` as the workflow wrote it (detached; it returns at once), then
`run.sh poll <dir>` until its JSON is final, then each `run.sh tail <dir> <n>` read the workflow asked for, and returns
what they printed verbatim; its prompt carries no procedure of its own. The poll's JSON is compact and carries no
output (each run's command, exit, verdict, stamps, load, byte count and `output_file`), and a read stays under 1,800
bytes, so a command-output filter (rtk, which cuts past about 2,000 characters) cuts neither; where rtk is installed the
runner runs each command as `rtk bypass <command>` as well. run.sh prints the list's `count` and `digest`, a `sig`
over the runs and each read's byte trailer, and the workflow derives them again from what the runner returned: a
runner that dropped, reordered or invented a run, changed a stamp or cut a read is no report. The stamps are run.sh's,
never an agent's.

A runner with no valid report is followed by another on the same directory, at most twice: `start` is idempotent
(the same command list in the same directory starts nothing; another list, or a dead run, is stopped and moved aside
to `<dir>.stale-<n>`, so two live runs never share a directory, and a driver that starts late is waited on) and a
poll of a run that ended prints the same result. A relay failure never costs an attempt and never reads as a red run,
a pass or changed tests: past its retries the run is the runner's failure (`escalate`). A run with an environment
verdict (`hung`, `timed out`, killed) runs again once, as `<label>-rerun`, without counting an attempt. A test
command the workflow does not run (not `scripts/dev test <paths>`, `scripts/dev check` or `scripts/dev check --nix`)
goes back to the test author once. The frozen tests are compared by path and hash in no order (`bin/compare.sh`
against the freeze's output file); no agent copies a hash.

run.sh takes each test command and the full check on through `watch.sh` (`hung` when neither the output nor the
CPU time of the run's processes moved for 5 minutes, `timed out` past 30), and `run.sh stop <dir>` stops a run and
its watched runs. Every command an agent types itself is one plain command (`scripts/dev`, `run.sh`, or a script under
`.claude/skills/pinax/workflows/bin/`) under `timeout`, never through `bash -c` and never after a `cd`: either would
ask the person at the desk for approval, and the build runs unattended (run.sh runs the commands it is given through
bash itself, which asks nobody).

The workflows' offline tests run them with every hook stubbed and run.sh, watch.sh and `bin/` for real in a throwaway
checkout: `node .claude/skills/pinax/workflows/test/run.mjs [scenario…]` (no dependency; the project's side is
`test/config.mjs`). Run them after any change to the workflows, before one runs a build.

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

   Wait for its completion notification; the launch reply is not the result. Write the result to
   `<run-dir>/result.json` whatever its status (done, escalate or blocked), attempts included: the retro reads every
   `tmp/pinax/feat-*/result.json`.

   A run that failed part-way is relaunched with the same args and `resumeFromRunId`. Resume replays the longest
   unchanged prefix of agent calls from the cache: when the script changed in between, every call from the first
   changed one onward runs fresh, so never write a resume patch that keeps a later call's old options. A runner that
   runs again finds its run directory: the same commands are not started again, and a directory holding other
   commands is stopped and moved aside.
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
`git worktree remove`) and `unsettled` (a run no runner reported, to stop with `run.sh stop <dir>`); each finding in
`unfixed`, with why; or none>
```

## Never

- Never change a test the test author wrote, edit the workflow's result, or soften a finding.
- Never build an epic that is done, waits on a decision, or depends on an epic that is not done.
