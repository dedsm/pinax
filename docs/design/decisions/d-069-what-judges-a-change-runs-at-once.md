---
status: accepted, amended on 2026-12-27 (decision 3, the browser's tests run 20 times and the jobs that never ran; decision 9, added) and on 2026-12-29 (decision 1, a test in a browser's file opens one)
date: 2026-12-26
---

# D-069: What judges a change runs at once, and its whole suites run in CI alone

Amends D-062 (decision 4, the whole suites run twice here; decision 3, a commit a rebase changed owes the read it had),
D-026 (a change is pushed once it is ready, and lands by steps of its own), D-028 (decision 1, the tests are read before
any code) and D-030 (decision 1, ready writes a record that push reads; decision 3, an answer whose fix a rebase changed is
stale). The rest of the four stands.

## Context

In two builds of 2026-12-25 the code was ready for its first check after 59 and 50 minutes, and landed after 140 and
109: the check, the reviewers, the fixes, the check again and CI each waited for the one before. The whole suites ran
here and in CI over the same tree, in one sandbox with the same tools and fonts (D-065), so the second run told nothing
new. The nine builds since D-062 ran 2 full checks where the twelve before ran 7, and 7 agents where they ran 15, and
still took as long for their size: what is left is the waiting.

## Decision

1. **The gate is quick.** It runs formatting, clippy, the build, the conformance checks and every test of the workspace
   that opens no browser (`scripts/dev check --no-browser`: 2,041 tests in 33 s of a check of 1 min 56 s, measured
   2026-12-26), then the story's own tests and those that failed last, here or in CI. A test it runs that asks for a
   browser fails. Which tests open one is told by their file (`web*`, `browser*` and `site*` of the black-box tests), so that no
   list is kept. The file is held to it from both sides: a test in one of those that never asks for a browser fails too,
   wherever it runs, and says to move it, unless it says itself why it stays. `scripts/nextest-timed` refuses it, the program of ours nextest runs every test
   through: the harness notes there that the test asked for a browser, or why it stays, and one that passed with nothing noted fails. Which files
   those are `scripts/dev` reads from the config once a run and hands on. nextest and the
   test runner have no word for what a test used. On 2026-12-29, 171 of the 360 tests in those files opened none; 164 moved to files the gate runs, and seven stay, each
   saying why: five take more than ten seconds of CPU alone, and two are about how a browser is given to a test. The gate's tests took 29 s of wall and 427 CPU s before and 36 s and 600 after, on
   24 cores, the libraries they use optimised between the two (D-058).
2. **The whole suites are CI's.** No step of a build runs them here. A done check's `scripts/dev check` is proven by
   CI's run on the exact head that lands, and of `--nix` only what CI does not run runs here (`scripts/dev mac-paths`),
   beside the reviewers.
3. **One command sends the change.** `send` pushes a gated change to its pull request as a draft, starts each reviewer it
   calls as a process of its own, and follows CI meanwhile. It says each result as it comes. It ends with one list to
   answer once every reviewer has answered and a finding is open, naming the jobs that failed so far while CI goes on: the
   fixes start a new run whatever that one says. With no finding open it ends when CI has answered too, or after 50
   minutes, naming what has not; the same command takes the round up again. The fixes are gated and sent the same way.
   Before it pushes them it looks once at the older head's run: a job that failed there, not yet said and whose failure the
   gate of the fixes has not run again, is said once, in the same round, and nothing is pushed until the command is run
   again. A run still going is not waited for: the push ends it. CI and the closing reviewer run at once on the fixes.
   Beside the reviewers, each test of the browser the change adds or changes is run 20 times here
   (`scripts/dev test --repeat`), and the round waits for them. One that fails once stops the landing, named with how
   often it failed; one that passed them all and is as it was is not run again.
   A CI job that ended before a step of ours ran, with no runner, given up on or cancelled, is GitHub's failure and no red
   run: `send` asks for it again once and waits; the second time it ends and says so, and a person asks for it again.
4. **The command that waited lands it.** With no read owed, no finding open and CI passed on the exact head, it takes the
   pull request out of draft and merges it, whichever answer came last. A draft is never merged, and a branch behind
   `main` is rebased by GitHub and its new head followed by the same command.
5. **The code is written while the tests are read.** Once red is proved the build goes on. The tests reviewer's findings
   are answered before the change is sent, and a rejected critical or high one still stops for the owner. A test
   changed for a critical or high finding, by the commit its answer names, is proved red again on the tree red was
   proved on, which holds none of the code; any other test corrected once the code has begun keeps the proof there is, listed for the reviewers.
6. **A rebase calls no reader twice.** A commit whose patch a rebase changed keeps its red, its tests review and the
   answers that name it. The closing reviewer reads what the rebase made of it, against both sides, in its one read, or
   that commit alone where that read is over.
7. **Added time is asked of CI's first run, as far as it came.** The closing brief gives the wall of the tests the change
   adds and each job's against its median. Sent with fixes, the closing reviewer waits for no run: its brief gives the jobs
   of the older run that had ended and names those that had not, whose added time it is not asked about; health sets
   each run against its baseline once the story lands. Where nothing was fixed there is no older run, and its first read
   waits for the one that goes on. The general reviewer is asked of what can be read: a dependency, a job, a step.
8. **Rounds are counted by cause**: each head sent to CI, with what caused it (a finding, a failed job, a rebase, a new
   commit), in the report, and summed by the tally after the second. A build that keeps them has no `ci_red` signal.
9. **A test that fails now and then is kept by name.** One that failed and then passed on the same code, in a gate or in CI,
   is in the report, the tally lists it with the builds it failed in, and the retro's brief asks for it until its words
   change or it is gone. One mended in the harness or in the code it checks keeps its words, so it stays there, with how many
   builds landed since it last failed, by which the retro judges it. Nothing runs a failed test again by itself, which would hide it.

## What is given up

- Reviewers may read code CI then refuses, and that read's dollars are spent on a tree that does not land.
- The suites' CPU is no longer measured at each build here: what a gate measures is the tests that open no browser, and
  CI gives each test's wall alone.
- A red CI run is a build's ordinary news, no sign of a poor gate, and no longer ends a model trial or asks for a
  `Fixes-story:` trailer; a red run of a head `main` holds still does.
- Code may be written against a test that then changes, and be written again.
- A test changed by a rebase is not shown to fail again.
- A failure only the run a push ended would have shown is met in the next run, a round later.
- Added time in a job that had not ended when the fixes were pushed is seen by health, after the story landed.

## Rejected

- **`syn`, which the workspace has, to tell which tests a story changed**: the loop is node and asks at every look at the change's state, so each would build and start a Rust
  program over two commits' files. All that is asked is where a test begins and ends, which rustfmt's layout tells: a reader of lines finds it, and where it finds
  no end it goes on to the next test, so it misses no change.
- **Let nextest or CI run a failed test again**: the change would land, and the test would go on failing for the builds after it.
- **Keep one whole run here, before the change is sent**: the same tests, tools and fonts as CI's, for the minutes they
  take, and three builds could not run beside each other.
- **A list of the tests that open a browser**: a second source that a new test would leave stale; the file's name and
  the two refusals hold it.
- **Merge by GitHub's auto-merge**: it knows the checks, not the reads owed nor the findings open.
- **End the command at the first failure**: the builder would fix one thing and send again, a round for each.

## Costs

A round costs a CI run, so a build that answers one thing at a time pays the most. A story's pull request is open for the
whole of its rounds, so a change to the specs that waits for it waits longer. A failure in a test that opens a browser is
met minutes later than a gate would have met it.

## Reversal

Rounds after the second that grow, most of them from a failed job a whole gate would have met; reads spent on trees CI
refused that cost more than the minutes saved are worth; or a later defect traced to a commit a rebase changed.
