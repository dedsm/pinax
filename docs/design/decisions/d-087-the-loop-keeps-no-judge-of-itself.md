---
status: accepted
date: 2026-12-29
---

# D-087: The loop keeps no judge of its own changes, no trial of models and one way to record a review

Amends D-030 (decisions 7 and 11 end, and decision 8's line for each window of builds), D-035 (a reviewer or a
proposer started by hand is no longer briefed or recorded) and D-037 (a story's brief and its start no longer fetch the
shared records, which they did to count a trial's builds).

## Context

On 2026-12-29 three reviewers, each on its own, read the loop for what costs more to keep than it gives.

- **The judge of loop changes** sets each landed change of the loop against the builds before it. It prints 129 KB of
  the tally's 172 KB. 74 of its lines say `regression`, many of them laid on a set of about 90 stories, since the
  changes land closer together than the five builds each window needs. No fix was found that came from one.
- **It is also most of the wait.** The tally's figures take 8.7 s to work out; in a copy without the judge and the
  trials they take 2.8 s, on the same machine and the same records. Health, which runs after each landing, works out the
  same figures.
- **The trials of models.** Two were held, of 7 and 11 builds. Both ended inconclusive and the builder's model stayed.
  Choosing a story's model by turns, counting each side and ending a trial early are code in the brief, the tally and
  the driver's scripts, for a trial nobody has asked for since.
- **Recording by hand.** `review record` and `retro record` read the answer of an agent someone started. Both were last
  used on 2026-12-21, the day the loop began to start its own (D-035).
- **Two measures** were found when each was given its decision, and kept until somebody confirmed theirs: a role's
  model before and after its last change, and a story's spec weight. No decision was taken on either.

## Decision

1. **The judge goes**: its windows, its verdicts, the sets of changes, and the comparison of what a proposal expected
   with what was measured. What is wrong is still said by what looks at the loop as it is now: health against its
   baselines, the time of CI and of the suites, the misses, and the defects found in landed code. Those get a measure of
   their own, for the decision `what a retro proposes against the defects that reach main`. Dollars against lines keep
   the decision health reads them for, when a retro is due, and lose the judge's.
2. **A proposal still says what it expects.** The open ones are ordered by it, and it makes the proposer do the
   arithmetic. Nothing measures it afterwards.
3. **The trials go**, with their settings and what a brief and a report keep of them. Every story is built on the
   configured model. A build of a past trial on another model is listed apart, as any build off that model is; one on
   the configured model counts as it did. The same 167 builds count before and after, so no baseline moves. A story's
   brief and its start then choose nothing by another machine's records, and fetch none; the tally, health and the retro
   still do.
4. **A review and a retro's proposals are recorded one way**, by the run that starts the agent. Every check of an answer
   stays. The two commands that write a brief and start nothing go: they were for an agent started by hand, and the
   gate and the run each write what they need.
5. **The two measures go.** The third nobody confirmed, the reports left out of the figures for their shape or their
   prices, stays: without its line a report would be dropped and nobody told.
6. **What the loop no longer reads goes too**: settings, exports and helpers that nothing uses.

An earlier record that says a change of the loop is weighed by the judge is read against health's figures instead.

## Rejected

- **Make the judge faster and keep it.** It can be, but nobody acts on what it says.
- **Judge a change only once enough builds ran on it alone.** The loop's changes land together, so few ever would.
- **Keep the trials' code for the next one.** Two models can be compared again by setting the configured one for some
  weeks and reading the figures, or by building this again from its history for a trial somebody wants.
- **The rest of the report that led to this**: shared helpers, merged test files and fewer calls to git save at most
  0.6 s each, and three of them change a result in rare cases.
- **Delete the carrying of old records and the older price table.** A machine may still hold records that were never
  carried, and old reports are priced by that table.

## Costs

Nothing says by itself that a change of the loop made builds dearer or worse, or that a proposal gave what it promised.
A rise shows in health, with no change named for it. A proposer that wants to know works it out from the reports, which
keep all they kept but what these measures alone read.

A reviewer's brief names the past stories of a context as last fetched. The brief's fetch kept that list fresh too; now
health does, after each landing, so a story another machine landed since is missing from it until the next one. The list
is a pointer for the reviewer and decides nothing.

## Reversal

A rise in cost, time or defects that health showed and nobody could trace to a change of the loop, where the judge's
windows would have named it. A trial of two models is wanted again.
