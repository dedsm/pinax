---
description: Review a story's change with fresh read-only reviewers the loop's script briefs, and record their findings
argument-hint: '--epic=<epic id or path> --story=<story id> [--kind=general|docs|design|security|tests|architecture|closing]'
---

Reviews the change a story's commits make ahead of `origin/main` (each with its `Story: <id>` trailer), as
`/pinax:feat`'s review step does, run on its own: each reviewer is a fresh agent the session did not brief, read-only,
whose brief a script writes from the story, the criteria naming it and the scripts' facts, and whose findings
the run that started it records from its own answer. This skill starts the reviewers and records what they found; it
never reviews, retells or re-judges anything itself. The scripts are the build loop's
(`.claude/skills/pinax/loop/loop.mjs`, run with `node`, as `origin/main` has them).

Which reviewers: the general one always (correctness, each criterion's clauses mapped to an assertion, architecture,
docs, a re-rating of the size and the risk from the code, each with a reason, and what the change adds of our own where
a tool does the job, or that there is none, without which its review is not recorded); the docs one when the change touches the docs; the security one when the risk is high (the
highest re-rating, never below what the story declares, what the diff triggers or a spec's `Risk: high.`): beside the
general one when it is high before any re-rating, after it when the re-rating alone makes it high, on the paths that
raised it, or on the whole diff by the reason its brief gives; the design one (Opus) when the change touches what the
browser draws or the words it is given: it looks at the screens `review run` draws at the change and at its base, by the
guide's checklist and the story's approved pictures, each finding naming its picture (D-047); the
architecture one (Opus) when the change, a story's or the specs', touches the declaration, its check or a decision
record (`architecture.toml`, `tools/archcheck/**`, a `clippy.toml`, `docs/design/decisions/**`): AGENTS.md rules 1 to
5, the declaration against the code, the generated files and a decision record in the same change; a commit after its
read that changes `architecture.toml` calls it again before the closing reviewer, on that commit alone, whatever it answers; a commit
made after the closing read that touches those paths and that the closing reviewer is not given calls the architecture reviewer again,
on that commit alone (in a change to the specs alone, a fix after its review calls it, but for fixes of low findings alone that
leave the declaration as it was). A `tests` reviewer (Opus) reads the
tests commits of every story with a red while its code is written (D-069), whatever its risk (D-028): each criterion proven by a test
named for it that failed at red, a wrong implementation that would pass named, the published language asserted alone,
the glossary's cases the criteria reach that no test covers, and the text against the glossary; its findings are
answered before the change is sent. Each of these reads the
change once, but for the architecture one's reads again, beside CI, `send` starting each (D-069). The `closing` reviewer (Sonnet) comes once every finding is answered: it reads the commits no reviewer has
read, and the builder's own trail, which its brief gives from the builder's transcript, against the records:
verification claimed but never run, a test changed after red, an answer whose fix does not do what it says, a check
skipped or weakened; what a rebase made of a commit, against both sides; and whether the change adds time, by CI's first run
of it as far as that had come when the fixes were pushed, since it waits for no run then (D-069). What is left of an earlier finding answered as fixed it reports with that finding's id and at its severity, lower only with why
what is left matters less. It is called again on the fix of a critical, high or medium finding of its own and on a later commit of code
or tests that answers none of its findings, that commit alone (D-062; the loop's README, "Closing review"). The spec
reviewer of a change to the specs alone reads again a commit that goes past the findings it answers, that commit and the
stories it touches alone. The general reviewer's brief lists the changed files of a context with
published parts that no part names, and the glossary gap found on the diff: each file the change touches in a published
part while it leaves the glossary unchanged, a fact to judge, never a refusal (AGENTS.md rule 7, D-010); it gives its
re-rating flat beside its findings. A review stands by the tree it read, through a reword or a squash, and through a
rebase, one that changed a commit owing only the closing reviewer's read of what it made of it.

No brief prints the change: it is the branch against `origin/main`, which the reviewer reads with git. A brief names commits only
to the tests reviewer (those red proved) and to one that reads what came after an earlier read (those), each a rebase changed with
the commit it was and the base's commits to the same files. The script finds them from its records; `review run` takes kinds, never a commit.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Branch: !`git branch --show-current`
- Status: !`git status --short`

## Input

$ARGUMENTS

## Sequence

1. **The story**: `node .claude/skills/pinax/loop/loop.mjs brief <epic> <story id>` keeps the story, the criteria
   naming it, its done check, the facts and the risk in the story's records (it also takes a story its epic marks
   done, from the brief it was built from).
2. **Who reviews**: `--kind` when given; else `node .claude/skills/pinax/loop/loop.mjs next --story <story id>` names
   the reviewers still due.
3. **Reviewers**: `node .claude/skills/pinax/loop/loop.mjs review run [<kind>…] --story <story id>` writes each brief,
   starts each reviewer side by side (the loop starts them itself, as the pinax-reader agent through Claude Code's
   non-interactive mode, its answer held to a schema, D-035) and records its findings, in the reviewer's own words,
   numbered R1, R2, …. Run it in the background (the Bash tool's `run_in_background`) and end the turn until it
   finishes, never polling. A reviewer that fails or ends without its answer is started again once by the loop.

## Report

The findings as `review run` printed them, each with its id and severity, and which reviewers found nothing. Each
finding is answered by the builder (`review answer <id> --fixed <commit>` or `--reject "<why>"`); a critical or high
finding rejected stops the build for the owner. A low finding of the `closing` reviewer is noted: it asks for no answer and
holds nothing (D-062).

## Never

- Never edit a record, change a finding's severity, or report fewer findings than the reviewers gave.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included. The loop is tested on Linux alone, so on macOS
a script may fail where Linux does not. An agent that meets such a failure fixes the loop rather than working around
it, in a way that works on both platforms, not in a branch for macOS alone, the loop's tests still passing on Linux
(D-038).
