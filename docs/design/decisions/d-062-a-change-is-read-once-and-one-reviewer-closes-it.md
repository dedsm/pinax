---
status: accepted, amended by D-069 (decisions 3 and 4), on 2026-12-27 (a low finding of the closing reviewer is noted) and on 2026-12-28 (a fix of the declaration is the architecture reviewer's)
date: 2026-12-25
---

# D-062: A change is read once, one reviewer closes it, and its whole suites run twice

Amends D-030 (decision 4, every fix read once by a reviewer of the fixes, and decision 6, the audit), and the records
that name that reviewer, the closing one in its place: D-007, D-026 (decision 2, a red run's fix) and D-028 (its costs).
Amends D-047: a fix after the round that changes what the browser draws calls no design reviewer again, the closing one
looks at its screens. Amends the gate's rule that every gate runs the full check. A change to the specs alone keeps
its own reviewers.

## Context

After its round of reviews, a build called a reviewer of the fixes, then an audit of the builder's trail, then the
architecture reviewer again when a fix touched its paths, each on a gated tree. Each fix of what one of them found was
a commit the others had not read, so it called them again, and each call waited for a gate that ran every suite. The
late reads mostly raised low findings, and what they cost grew with how many small fixes a build made, not with what
the change risked. The minutes went the same way: the whole suites ran at every gate, over trees no one pushed.

## Decision

1. **One round, then one closing reviewer.** The reviewers a story's paths and risk call read it once, side by side.
   Once every finding is answered, one `closing` reviewer (on Sonnet, as the two it replaces) reads the commits no
   reviewer of the round read together with the builder's trail. Where those commits touch what a reviewer the round
   did not have would guard, or what the architecture reviewer guards, its brief asks that too, and starts no other but one:
   a commit that changes the declaration after the architecture reviewer last read it, or in a change whose round had none, is read by that reviewer first,
   that commit alone, whatever the finding it answers, as in a change to the specs. A commit that touches only the rest
   of what that reviewer guards, the declaration's check or a decision record, stays the closing reviewer's. The
   round is over once every reviewer its commits call has read, and the closing reviewer is refused before that and
   while a finding is open: code written after a reviewer run early calls its own, and the trail is read whole.
   Every finding is owed an answer but one: a low finding of the closing reviewer is noted. It asks for none and holds
   nothing, and the report and the pull request's text have it as noted. Beside a medium or higher one of the same read it
   may be fixed in that round, and answered so. The retro looks at the noted findings again, each named in its brief.
2. **What calls a reader after it.** The fix of a critical or high finding of its own, and any commit of code or tests
   that answers none of its findings (a check that failed, a red CI run, a conflict settled by hand): the closing
   reviewer, on those commits alone. A commit it is not given that touches the declaration, its check or a decision
   record: the architecture reviewer, on that commit alone; one that changes the declaration, that reviewer
   before the closing one, given to it or not. The fix of its medium or low findings, and a change of
   documents alone: nobody.
3. **A commit is read by its patch.** Each review keeps the commits its brief was made of, so a rebase that changes
   none of them owes no read, and one that changed a commit owes that commit's. A commit the branch still holds stands
   for itself alone: code read, reverted and brought back is read again.
4. **The whole suites run twice**: at the first gate, and at the one `ready` asks for, on the tree that is pushed. A
   gate between them runs formatting, clippy, the conformance checks, the tests the story adds or changes and those
   that failed last, says so in its record, and `ready` never takes it for a whole one. A whole check that failed before a
   suite wrote its report counts as none.
5. **A change to the specs alone** is read again, on the commits that go past its findings: one that answers none, that
   adds or removes a story, or that changes a story no finding it answers is about.

## Rejected

- **Keep the three and let each spare low fixes**: each still waits for its own gate, and a rule of what each spares is
  three rules to keep.
- **No read after the round**: the fixes are commits no one else reads, and the trail is the one place where a claim
  never run shows.
- **Run the affected tests alone in every gate, the last too**: which tests a change affects is a guess; the tree that
  is pushed is proven whole.

## Costs

The fix of a medium finding of the closing reviewer's lands unread, and so does that of a low one fixed beside it; a low one
nobody fixes lands as it is, noted. A break a middle gate does not run is found at the
last one, which then costs one more whole run. The report says what the closing read cost and raised, and the tally
what each reviewer's first read and its later ones did.

## Reversal

Later defects or red CI heads that rise in the builds on this loop, traced to a commit no one read or to a gate that ran
a part: the judge names either.
