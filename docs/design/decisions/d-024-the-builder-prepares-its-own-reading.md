---
status: accepted, reversed for the loop's own stories by D-034, amended by D-040
date: 2026-12-20
---

# D-024: The builder prepares its own reading

Supersedes D-010's computed Read list (D-010's declared Contexts stand).

## Context

Since D-010 (2026-12-19) the brief has computed what the builder reads first and written it, with the story's
section, into a facts file of at most 32 KB (P16, P37, ST72); stories could name more on a `Read:` line, a path the
base did not hold making the story not ready. ST86 (P51) added a mandatory scout on Haiku for M builds, between the
brief and the tests, whose digest the builder was to write from; P19 (ST73) added a read guard, a hook refusing a
whole read of a file past 32 KB; P43 asked the builder to issue the reads it already knew together.

None of it measured as a saving:

- ST30 (M, $36.01): its facts file filled its 32 KB with the glossary's paragraphs about `pinax check`, a command the
  story only touched, and outlines of fourteen files, and left both of brain's cited ranges out (brain.py
  9613–9639 and 13359–13762, "left out … the facts reached 32768 bytes in all"), the one text its tests had to match.
  Its builder still made 72 requests before its first write, its context 187,116 tokens past the opening one
  (`tmp/loop/ST30/facts.md`, `report.json`).
- ST31, the first build with the scout: its builder read beside the scout while it ran, and read again after its
  digest came back.
- P37 (ST72) cut the facts file read before the first write by 72%, but the context at the first write fell 3%,
  the requests before it rose from 21 to 29, and dollars rose (M high $31.39 to $32.39, M medium $18.09 to $20.03).
  P43 (ST73) had no measured effect: 69% of the builder's reads still came right after another. Both verdicts are
  the retro's after ST80 (docs/design/proposals.json). The guard's effect was never separated from P37's, which
  landed with it.

The loop over-specifies the start of a build: it decides what the builder reads, and the builder reads its own way
regardless.

## Decision

The story's context is a guide; which files to read is the builder's to decide.

- The brief writes no facts file. It prints the story's own section (its epic's path and line range, then its text)
  and, as pointers only, never their text: the lines of brain's behaviour its section cites, with where brain is,
  and where the glossary has the commands its Commands line names. It still decides readiness, size and risk,
  models and effort, and the reviewers.
- The epic format's `Read:` field goes. `Contexts:` stays: which crates the story may touch, and the architecture
  reviewer's brief; it never chooses files. Done stories keep their Read lines as history, which the epic reader
  ignores.
- The scout step, its record (`loop.mjs scout record`, `scout-brief.md`, `scout.json`, `digest.md`), its trial and
  its measure go. The `pinax-scout` agent stays, as a tool: the builder may start one with a question ("where would I
  look to do X, given this story?") and it answers with where to look, changing nothing. The report counts it as a
  role of its own, as it counts every agent by its description.
- The read guard goes (P19, ST73): its effect was never separated from P37's, it split shell words by hand to guess
  what a command prints, and it started a node process on every Read and Bash call of a build. Claude Code's own
  limits stand in for it: Read caps what it returns, and a long shell output is saved to a file with a preview.
- The feat skill says how to prepare in a few lines: run the brief, read the story's section, read brain's cited
  lines and the glossary's entries when writing the tests (the published language must match exactly), and find the
  rest your own way.

The precision stays where it is proven: red, the gate, the reviews, ready, push and CI are unchanged.

## Rejected

- Fixing the facts file's order or bound again (ST86 did, putting brain's lines first): each fix met a story whose
  shape the computation did not foresee, and the builder read past it anyway.
- Keeping the scout as a step and moving it to Sonnet: the step's cost was the builder's reading beside it, not the
  scout's model.

## Costs

The builder may read more than a good computed list would have given it, at the cost of requests. The report's
reading before the first write (its requests and its context) and its dollars say whether it does. A builder that
never reads brain's cited lines can miss the published language; the tests reviewer at high risk, the general reviewer
and the golden tests catch it, later than a facts file would have.

## Reversal

The builds after this change against those before it, as the tally's judge compares a loop change (the same size and
risk, `retro.judge`): the reading before the first write, dollars, and the general reviewer's findings. Dollars or
findings rising past the judge's thresholds with the reading no lower reverses it; a story class that misses brain's
behaviour more often brings back a pointer, not a printed text.

## Superseded in part (D-028)

The brief no longer points the builder at the glossary's entries or tells it to read brain's cited lines when it
writes the tests: it prints them as a reference. The scout agent is gone. That the builder chooses its own reading
stands.
