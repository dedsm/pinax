---
description: Tally every landed story's run with a script, and have one agent propose what to change in the loop next
argument-hint: ''
---

Looks back over every landed story's `/pinax:feat` report from every machine (this clone's own, and those on `origin`'s
`loop-records` branch, fetched first; a stopped run and a change to the specs alone count not), and proposes the loop's
next move. The tally is a script's,
`node .claude/skills/pinax/loop/loop.mjs tally`, the same every time, each measure printed under the decision it
serves (`== <decision>`, as the loop config's `measures` declares it), one past its retirement named `due for
deletion` (the owner decides whether it goes), and one with no entry under `== no decision declared`: health by size
against each size's baseline
(provisional, from Proofhouse's builds, until each size has five Pinax runs) and the measures that crossed their
threshold; where each role's work went, ranked by dollars and split by kind of token (cache writes, cache reads,
input, output), with its turns, its tool calls and its reads, the shell's reads included; the builder's shell commands
by kind, with the tokens each output carries into later turns; the misses, from each report's forecast, named once they repeat in two builds: a declared size or
risk the general reviewer's re-rating from the code set lower or higher (D-007); the defects found later in landed code, which a fix names with its `Fixes-story:` trailer; and
every past proposal with its state. It reads each run's own transcripts for what a report does not keep, naming the runs another machine ran as not measured. No reader
agents read the reports. Each build counts as it ran: one any of whose builder requests ran off the configured model
is kept out of health and the baselines, and listed apart with its requests by model and effort.

One agent judges what the tally cannot: it proposes what to change, each proposal with the arithmetic that justifies
it from the tally, its expectations and its advice, after a script has given it the loop's facts (which file enforces
which guarantee). Its proposals go into the project's list,
`docs/design/proposals.json`, each with an id and the state open; the list is committed and pushed as a change to the
specs alone, and each is accepted, naming the story that builds it, or dropped with a reason
(`loop.mjs retro decide`). One that only mends a plain fault is the driver's to accept and to write as a story
(`/pinax:drive`, "Who decides what"); any other waits for the owner, whatever its advice. None is built before a person says so. An accepted proposal is built through `/pinax:feat`, as any story is.

`node .claude/skills/pinax/loop/loop.mjs health`, which runs after each landed story, says when a retro is due: every
ten landed builds, or at once when a measure crosses its threshold.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **Tally**: read its text from `node .claude/skills/pinax/loop/loop.mjs tally`.
2. **Propose and record**: `node .claude/skills/pinax/loop/loop.mjs retro run` briefs, starts and records: it writes the
   proposer's brief and the tally beside it (`tmp/loop/retro/`), with the facts first, each file of the loop and the
   guarantees it enforces (red, the gate, review, ready and push, ci, land, the done check, the risk floor; `retro facts
   <path>...` gives the same for any path), and starts the proposer on that brief
   itself (the pinax-reader agent on Opus at high effort, through Claude Code's non-interactive mode, its answer held to
   the proposals schema, D-035): the brief the loop wrote is the proposer's one source, never a prompt of your own.
   Run it in the background (the Bash tool's `run_in_background`) and end the turn until it finishes. Each proposal
   names its files, its expectations in the tally's units (a size, dollars or minutes, a change per build) and its
   advice, obvious or design with a one-line reason; its answer also answers five questions, every retro, each by
   the title of one of its proposals or by the figures that say why none: the test suites' speed (`test_speed`), what
   costs most for what it buys in `dollars` and in `minutes`, and what in the product costs more to keep than to replace
   or drop (`product`), and what of the driver's skill is wrong, missing or better done by a script (`driver`, whose reason needs no figures and is printed, never recorded). With files of code past their limit to judge, it answers for each of them too (`long_files`, D-086): a
   proposal to split it, the id of an earlier one still open or accepted and not built yet, or why it stands whole; one whose
   split is accepted then waits for its story, unasked. Any rule, reviewer, check, dependency or feature may be proposed for removal, and ending a thing
   is weighed before trimming it. The brief also names the tests that failed and then passed on the same code and were not
   put right since, and the low findings the closing reviewers noted since the last retro. The loop records them in `docs/design/proposals.json`, each with its id, the state open, the
   script's facts for its files (never the proposer's word), its expectations and its advice, and marks the retro done;
   it records none of an answer in which a proposal lacks them, or that leaves a question unanswered, and a run
   that fails is started again once. Who decides each is as above, whatever its advice.
3. **Send**: the list is a spec, and names no person. Commit `docs/design/proposals.json` alone, as a change to the specs alone, and send it
   through the spec path `next` names: the gate, then `send`, which has a spec reviewer read it beside CI and lands it.
4. **Decide**: when a proposal is decided, by the driver where it only mends a plain fault and by the owner else, record it with
   `node .claude/skills/pinax/loop/loop.mjs retro decide <id> --accept <story>` or `--drop "<the reason>"`, and send
   the list out the same way.

## Report

The tally's health line, each move with its arithmetic, each miss it names, each proposal as recorded with its id, and
the commit that carries the list.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included. The loop is tested on Linux alone, so on macOS
a script may fail where Linux does not. An agent that meets such a failure fixes the loop rather than working around
it, in a way that works on both platforms, not in a branch for macOS alone, the loop's tests still passing on Linux
(D-038).
