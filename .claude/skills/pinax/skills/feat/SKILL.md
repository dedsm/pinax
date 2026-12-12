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
- **Build** (Opus, effort by risk): one implementer makes the tests, `scripts/dev check` and the done check's own
  commands pass without touching the tests, or objects to a test once per build before an arbiter (Opus) that wrote
  neither. Its own tests and checks run under `timeout -k 10s 9m`, below the Bash tool's 10-minute cap; anything longer
  is the workflow's, through run.sh.
- **Review**: lenses by size (XS correctness, S adds docs, M adds architecture; any risk trigger adds security), Opus
  except the docs lens (Sonnet), then one verifier (Opus). Fix rounds by risk (one, two at high) and one more for M.
  A kept finding no fix round answered (none was left, or the fixer gave it no answer) is listed in `unfixed`; one at
  or above the risk's threshold for another review (`RISKS`' `again`) stops the build (`escalate`), never `done`.
  A review whose checks gave no result (its relays failed) runs its checks alone once more, in `review-<n>-checks`,
  after the lost check is stopped: never its lenses, never a fix round, and at most two full checks a review. A check
  with an environment verdict (hung, timed out) runs again once inside the review; a second one stops the build with
  the cause `environment`.
- **Done check**: the epic's own commands run on the branch; one that does not pass stops the build (`escalate`). The
  triage's commands must name each form the done check names, whole (`scripts/dev check` never stands in for `scripts/dev
  check --nix`). The full check among them is reported as reused, not run again, while the tree's hash is the one the last passing check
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

## Paths

An agent's Bash tool runs in its session's working directory, which need not be `<checkout>` (a build in a worktree,
launched from the main checkout's session). So every command the workflows write into a prompt names its paths
absolutely (`run.sh`, its run directory, `bin/` scripts, the dev command), run.sh runs the commands it is given from
the checkout it is given (`-C`), and every agent is told: "Your checkout is `<checkout>`. The Bash tool's working
directory may be elsewhere: never cd. Run project commands by absolute path (…), use `git -C <checkout>` for git, and
read and edit files by absolute path." Only the commands the test author and the triage report stay as typed at the
checkout's root (`scripts/dev test …`, the forms COMMAND checks); the workflow puts the checkout in front when it runs
them. A checkout or run directory whose path is not plain (a space, a `#`) stops the build with the cause workflow.

## Commands: run.sh

The commands the workflow runs itself (each test command, the full check, the frozen tests' hashes and their
comparison, the copy of HEAD for the red run, the tree's hash, the measure) go through `run.sh`, in a directory of its
own under `<run-dir>/runs/<label>-<key>`. One relay agent runs `run.sh start <dir> -C <checkout> [--red ERE --not-red
ERE] [--cpu COMMAND] [--on-stop COMMAND] -- <command>…` as the workflow wrote it (detached; it returns at once; run.sh
runs every command from `<checkout>` itself), then `run.sh poll <dir>` until its JSON is final, and returns that JSON;
when the start or the poll cannot run at all (exit 126 or 127, "No such file or directory"), it returns `final: false`
and invents nothing, and the workflow rejects that result. Start prints the list's digest, and the relay's prompt gives the
one it must be: a start typed wrong is typed again at once (which stops the wrong run and moves it aside), never caught
only once that run ended. No command output passes through a relay: run.sh computes what the workflow needs as
each run's fact (`red` or `no` by the project's red rule, or the output's last line cleaned and cut to 120
characters: a tree hash, a comparison's `same` or `differs <n> touched <m>`, the measure's numbers), and an agent that
needs a run's output gets its file's path and reads it. The poll's JSON (`final`, `count`, `digest`, `t0`, `moved`,
`sig` and each run's number, verdict, exit, stamps, load and fact) stays far under the 2,000 characters a
command-output filter (rtk) cuts at, whatever the commands; run.sh prints a digest of the list and a `sig` over the
runs, and the workflow derives both again: a relay that dropped, reordered or invented a run, or changed a stamp, a
fact or a digit, is no report. The stamps are run.sh's, never an agent's.

`<key>` is a short hash of every non-relay agent's answer so far, so a rerun whose tests or code differ runs fresh in a
new directory, and a resumed run with the same answers finds its runs. A relay with no valid report is followed by
another on the same directory, at most twice: `start` is idempotent (the same list in the same directory starts
nothing; another list, or a dead run, is stopped and moved aside to `<dir>.stale-<n>`; a driver that has not started
within 60 s is given up, and the folder moved aside on the next start). A relay failure never costs an attempt and
never reads as a red run, a pass or changed tests: past its retries the run is the runner's failure (`escalate`).
Before its next run the workflow stops a run no relay saw to its end. A run with an environment verdict (`hung`,
`timed out`, killed) runs again once, as `<label>-rerun`, without counting an attempt; a second one stops the build
with cause `environment`. A review whose checks gave no result runs its checks alone once more (at most two full
checks a review). A test command the workflow does not run (not one of the config's forms) goes back to the test author
once. Each test path is run red on its own, and only the red rule's lines make a run red (a compile error or a missing
test file never does). An error inside the workflow itself, or an empty diff after a build, stops with cause
`workflow`, never one that blames the code.

Before launching, the skill copies the loop (feat.js, review.js, retro.js, config.js, run.sh, watch.sh, `bin/`) into
`<run-dir>/loop/` (`bin/freeze.sh`) and launches the copy's feat.js with the copy's config.js, the first time and on a
resume alike: the args and every prompt are the same both times, so a resume replays from the cache, and the run uses
only that copy, review included, whatever changes in the checkout's workflows meanwhile. feat launched any other way
stops at once (cause `workflow`).

run.sh takes each test command and the full check on through `watch.sh` (`hung` when neither the output nor the run's
CPU time moved for 5 minutes, `timed out` past 30; the CPU time is the config's `cpu` command's last line, here
`bin/cpu.sh`: the run's process tree by parent pid, and for a command with `--nix` the nix-daemon and its builders,
which build outside that tree), and `run.sh stop <dir>` stops a run and its watched runs. The config's `onStop` runs
after a hung or timed-out run is stopped (none here). The copy of HEAD for a narrowed test's red run is made at a path
that carries the resume key, and `bin/base.sh` removes a worktree registered there first.
Every command an agent types itself is one plain command under `timeout`, never through `bash -c` and never after a
`cd`: either would ask the person at the desk for approval, and the build runs unattended.

Everything project-specific (the dev command, the command forms, the red rule, risk triggers, the size rule, the seam,
the base and unbase commands, the measure's rules, the ignored paths, the CPU source, the teardown, the reports and
decisions directories, prompt text) is in
`workflows/config.js`, which feat, review, retro and the harness load; run.sh, watch.sh and the workflow logic hold none
of it. The workflows' offline tests run them with every hook stubbed, a relay that behaves as the Bash tool and rtk do,
and run.sh, watch.sh and `bin/` for real in a throwaway checkout under `tmp/`: `scripts/dev test
.claude/skills/pinax/workflows/test[::<scenario>]` (or `node …/test/run.mjs [scenario…]`), which prints `N of M
scenarios passed`. Run them after any change to the workflows, before one runs a build.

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
4. **Copy the loop**: `<checkout>/.claude/skills/pinax/workflows/bin/freeze.sh <run-dir>/loop`, by its absolute path. It prints `copied <run-dir>/loop`
   (or `kept`, when the copy is there already).
5. **Build**: this skill authorizes the Workflow tool. Call it with the copy's feat.js and config.js:

   ```
   Workflow({ scriptPath: "<run-dir>/loop/feat.js",
              args: { checkout: "<checkout>", runDir: "<run-dir>", story: "<checkout>/<the JSON's path>",
                      epic: <the JSON's epic>, criteria: <the JSON's criteria>,
                      configScript: "<run-dir>/loop/config.js" } })
   ```

   Wait for its completion notification; the launch reply is not the result. Write the result to
   `<run-dir>/result.json` whatever its status (done, escalate or blocked), attempts included: the retro reads every
   `tmp/pinax/feat-*/result.json`. Fill in its `usage` from the completion notice first: `{subagent_tokens, agents,
   tool_uses, duration_ms}`, each null when the notice does not give it; and its `loop.tokens`, when the notice gives the
   tokens of the relay agents its `loop.relays` names (otherwise leave null). Print its `loop.summary` line (`loop:
   clean`, or each loop fault kind's count and the minutes they cost) in the report.

   A run that failed part-way is relaunched exactly as it was launched (the same scriptPath, the same args) with
   `resumeFromRunId`; run step 4 again first if the copy might be gone (it keeps one that is there). Resume replays the longest
   unchanged prefix of agent calls from the cache: when the script changed in between, every call from the first
   changed one onward runs fresh, so never write a resume patch that keeps a later call's old options. A runner that
   runs again finds its run directory: the same commands are not started again, and a directory holding other
   commands is stopped and moved aside.
6. **Commit**, only when `status` is `done`:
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
