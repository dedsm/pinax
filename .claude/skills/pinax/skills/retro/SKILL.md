---
description: Tally every landed epic's run with a script, and have one agent propose what to change in the loop next
argument-hint: ''
---

Looks back over every landed epic's `/pinax:feat` report in every worktree of this clone (each epic's
`tmp/loop/<epic>/report.json`; a stopped run and a change to the specs alone count not), and proposes the loop's
next move. The tally is a script's,
`node .claude/skills/pinax/loop/loop.mjs tally`, the same every time: health by size against each size's baseline
(provisional, from Proofhouse's builds, until each size has five Pinax runs) and the measures that crossed their
threshold; where each role's work went, ranked by dollars and split by kind of token (cache writes, cache reads,
input, output), with its turns, its tool calls and the share of them that read facts a script could give, the shell's
reads included; the builder's shell commands by kind, with the tokens each output carries into later turns; each
role's model and effort judged on the builds before and after the last change of either ("too early" until enough
builds ran); each epic's size measured again with today's rule; the moves, each priced by the requests it would remove (their cache
reads and output, less the cache write of the facts added), with its arithmetic; each build's cache lifetime (the
builder's longest wait between two requests, and its cache writes as billed against the 5-minute rate), summed over the
last few builds; and every past proposal with its state. It reads each run's own transcripts for what a report does not keep. No reader agents read the
reports.

One agent judges what the tally cannot: it proposes what to change, each proposal with the arithmetic that justifies
it from the tally. Its proposals, read from its own transcript, go into the project's list,
`docs/design/proposals.json`, each with an id and the state open; the list is committed and pushed as a change to the
specs alone, and David accepts each one, naming the epic that builds it, or drops it with his reason
(`loop.mjs retro decide`). An accepted proposal is built through `/pinax:feat`, as any epic is.
`node .claude/skills/pinax/loop/loop.mjs health`, which runs after each landed epic, says when a retro is due: every
few landed epics, or at once when a measure crosses its threshold.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **Tally**: `node .claude/skills/pinax/loop/loop.mjs tally --json`, its output written to `tmp/loop/tally.json`
   (put the redirect in a script under `tmp/scratch/` if the shell asks), then read its text from
   `node .claude/skills/pinax/loop/loop.mjs tally`.
2. **Propose**: start one agent with the Agent tool, as `subagent_type: pinax-reader` on Opus, its description
   `retro: proposals`, its prompt: read `<checkout>/tmp/loop/tally.json`, `<checkout>/AGENTS.md` and
   `<checkout>/.claude/skills/pinax/README.md`; the tally's `proposals` hold every past proposal with its state: never
   propose again one David dropped (its `reason` says why) or one he accepted; a proposal that adds or splits agents
   prices the cache writes and re-reads it causes, from each role's dollars by kind of token; propose at most five
   changes to the loop (a script that gives a role the facts it reads, a model, an effort, a story rule, a check), each
   with the arithmetic from the tally that justifies it; end with one fenced JSON block,
   `{"proposals": [{"kind": "...", "title": "...", "why": "...", "arithmetic": "..."}]}`.
3. **Record**: `node .claude/skills/pinax/loop/loop.mjs retro record <agent id>` puts its proposals in
   `docs/design/proposals.json`, each with its id and the state open, and marks the retro done.
4. **Send**: the list is a spec. Commit `docs/design/proposals.json` alone, as a change to the specs alone, and send it
   through the spec path `next` names: the gate, a spec reviewer, ready, push.
5. **Decide**: when David decides on a proposal, record it with
   `node .claude/skills/pinax/loop/loop.mjs retro decide <id> --accept <epic>` or `--drop "<his reason>"`, and send
   the list out the same way.

## Report

The tally's health line, each move with its arithmetic, each proposal as recorded with its id, and the commit that
carries the list.
