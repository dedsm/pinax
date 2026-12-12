# Pinax build-loop skills

A skills-directory plugin: Claude Code finds it in place, in each worktree's `.claude/skills/pinax/`, and names its
skills `/pinax:<name>` and its workflows `pinax:<name>`. No marketplace and no install step.

| Skill          | Workflow              | What it does                                                                                                       |
| -------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `/pinax:feat`   | `workflows/feat.js`   | builds a story's next ready epic: a triage of size and risk, failing tests, the code, a review, the done check run |
| `/pinax:review` | `workflows/review.js` | reviews a change: lenses by size and risk, one verifier, the checks                                                |
| `/pinax:retro`  | `workflows/retro.js`  | reads every feat run's report: causes, attempts, lenses, sizes and timing; proposes a guardrail for what repeats   |

The commands the workflows run themselves go through `workflows/run.sh` (started detached, polled to a compact JSON
result of facts: each run's verdict, exit, stamps and one computed fact, never its output; long runs through
`workflows/watch.sh`), relayed by an agent whose report the workflow checks against digests run.sh wrote. Every command
the workflows give an agent to type is one plain command, by its absolute path: the dev command, `run.sh`, or a script
in `bin/` (an agent's Bash tool may run outside the checkout; `run.sh start -C <checkout>` runs its commands from the
checkout itself). None goes
through `bash -c` or a `cd` chain, which would ask the person at the desk for approval; `timed()` in each workflow
refuses to build one. The feat skill copies the workflows into `<run-dir>/loop/` (`bin/freeze.sh`) and launches that
copy's feat.js with its config.js, the first time and on a resume alike, so the run uses only that copy and a resume
replays from the cache.

## The core and the project

The loop's core (feat.js, review.js, retro.js, run.sh, watch.sh, `bin/`) holds nothing project-specific. Everything
that is lives in `workflows/config.js`, a workflow script that only returns data and that each workflow loads with
`workflow({ scriptPath: args.configScript })`: the dev command and its COMMAND forms (`devNote` says how it runs from anywhere), the full check, how a test is run
alone, the red rule (`red` and `notRed` EREs that run.sh applies to a failed run's output), the risk triggers, the size
rule, the seam text, the base, unbase and measure commands, the measure's rules (which paths are tests, which count
in neither), the paths the loop's own files live under (`ignore`: left out of the tree's hash, the measure and the
retro's state), the CPU source (`cpu`: a command given the run's session id and command line whose last line is a
number that moves while a run works; empty sums the run's process tree; here `bin/cpu.sh`, which adds nix-daemon's
builders for a `--nix` run), the teardown after a stopped run (`onStop`), the review lenses' focus, the reports and
decisions directories, and the prompt text that names the project's own files. Another project takes the core and
writes its own config.js; the harness's `alt-config` and `alt-on-stop` scenarios run the core under another project's
config: its dev command elsewhere, a pytest-like red rule, a CPU source and a teardown of its own, its run directories
and ignored paths under `build/`, its own measure rules and decision records.

Left in the core, because the Workflow runtime needs it literal: each workflow's `meta` (a pure literal, so its
`pinax:<name>`).

## result.json

The session that ran feat writes its result to `<run-dir>/result.json`. Beside the epic's own fields (status, why,
causes, timing, attempts, reviews, size, files), two sections measure the run itself, and another project's report
carries the same shape:

- `usage`: `{subagent_tokens, agents, tool_uses, duration_ms}` from the workflow's completion notice, each null when
  the notice does not give it (the workflow writes null; the session fills it in).
- `loop`: the loop's own efficiency and correctness, apart from the epic's, on every stop:
  - `faults`: one entry per loop-fault event, `{kind, step, label, at, end, detail, agents}`. `kind` is one of
    `rejected-relay` (a relay's report did not check out), `relay-retry` (another relay on the same run), `hung`,
    `timed-out` (a run run again for an environment verdict), `runner-stop` (no relay gave a valid report),
    `environment-stop`, `workflow-error` (the run stopped for the environment or an error of the workflow itself),
    `stale-folder` (run.sh moved an earlier run folder aside) or `forms-retry` (the test author asked again for a
    command form). `step` is the run's label (a review's prefixed `review-<n>:`), `label` the agent's, `at` and `end`
    run.sh's stamps of what the fault cost (null when none), `agents` the agent calls it cost.
  - `counts`: each kind and how often.
  - `minutes`: the minutes the faults cost, from their stamps (a rerun's runs, a retried author's answer), and
    `minutesByKind`, the same per kind.
  - `agents`: the agent calls the faults cost.
  - `tokens`: the tokens they cost, null until the session fills it from the relay agents' usage.
  - `relays`: every relay agent's label, so its tokens can be attributed.
  - `summary`: `loop: clean`, or each kind's count and the minutes, which the run logs and the report prints.

The retro sums `usage` per epic, phase and cause, counts `loop` faults per kind across runs (with each kind's own
minutes), and proposes a loop guardrail (one per kind, together a loop epic) for any kind seen in two runs or more.

## Tests

`scripts/dev test .claude/skills/pinax/workflows/test[::<scenario>]` (or `node workflows/test/run.mjs [scenario…]`)
runs the workflows offline: every hook stubbed, a relay that behaves as the Bash tool and rtk do (leading blank lines
dropped, a cut past 2,000 characters), and run.sh, watch.sh and `bin/` for real in a throwaway checkout under
`tmp/workflow-test/`, with `workflows/test/fake-dev.sh` as its dev command (it refuses exactly the argument lists the
real dev command refuses, which the `dev-args` scenario checks against it). Every relay and every agent stub runs
its commands from a directory outside the throwaway checkout, as a real agent's Bash tool may, so a relative path in a
prompt fails; the `cwd-elsewhere` scenario also checks that every path a prompt gives is absolute, that no prompt
names a cd or a `bash -c` but to forbid it, and that the implementer's must-pass commands run from there. Each feat run is launched as the skill
launches it (frozen copy first), and a resume is a replay of the first run's recorded calls, in order, up to where it
broke off, as the runtime's cache gives them. It prints `N of M scenarios passed`. The
fixtures are `workflows/test/config.mjs`, which takes the project's values from config.js. Run it after any change to
the workflows.
