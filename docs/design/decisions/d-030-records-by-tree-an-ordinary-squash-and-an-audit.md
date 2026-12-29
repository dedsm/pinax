---
status: accepted, amended by D-035, and on 2026-12-22 (decision 11), D-040 (item 9), D-062 (decisions 4 and 6), D-069 (decisions 1 and 3), D-087 (decisions 7, 8 and 11)
date: 2026-12-20
---

# D-030: The loop's records by tree, an ordinary squash, an audit before ready, and declared model trials

Amends D-026 (how `push` squashes, and land's path for a branch behind `main`) and the loop's measures of D-024 and
P4 (retired with their verdicts, P55).

## Context

By 2026-12-20 the loop had landed about seventy builds, and its retro, its reads review and its own records showed
where its guarantees and measures no longer held:

- **Records keyed by commit.** The gate's, the reviews' and ready's records named the commit they read, so a reword
  or a squash that left the tree as it was ran the gate and the reviews again, and `push` had to build its squash with
  `git commit-tree` beside HEAD rather than move HEAD: `commit.gpgsign` and the hooks applied only through the loop's
  own copy of what `git commit` does, and HEAD was not what was pushed.
- **Fixes and answers.** The reviewer of the fixes read only fixes of critical and high findings: a low or medium
  fix reached `ready` unread. An answer's fix commit was looked for by its sha, so a rebase left it stale or, worse,
  standing on a commit the branch no longer held. Once a critical or high finding had been fixed, every later commit
  called another spec or fix review (one change to the specs ran six).
- **A reviewer's lost block.** A reviewer whose transcript ended without its JSON block was a dead end: the builder
  started another, paying for a whole review again.
- **What the builder says it did.** Nothing compared the builder's own claims (tests run, checks passed, an answer's
  fix) with its transcript and the records; the reviewers read the diff alone.
- **Model choice.** A build run on a model other than the configured one was kept apart from every measure, so trying
  a model for a role could not be measured at all.
- **Measures past their decision.** The cache measure (P4) and the reading measures (P38, P43) had given their
  verdicts (the 1-hour cache stays, P18; D-024's comparison was made) and still printed; the reads review showed what
  costs the builder most is carrying tool results through later requests, which no measure counted.
- **Merge methods.** `main` allows merge commits alone (rebase and squash merges off). Land's path for a branch behind
  `main` asks GitHub to rebase it (`gh pr update-branch --rebase`), an operation of its own, not one of the merge
  methods.

## Decision

1. **Records by tree.** The gate's, the reviews' and ready's records are keyed by the tree they read
   (`HEAD^{tree}`), a commit-named record of a build from before still read. Red's proof stays keyed by its tests
   commit (found again by tree or patch-id after a rebase). A reword or a squash that leaves the tree keeps them all.
2. **An ordinary squash.** `push` keeps the story's commits under `refs/pinax/landed/<id>`, then squashes them onto
   `origin/main`'s tip as anyone does by hand: `git reset --soft <tip>` and `git commit`, so `commit.gpgsign` and the
   hooks apply and HEAD is the commit pushed. A commit that fails (a signature, a hook) puts HEAD back where it was
   and ends the push with its message. `push.json` records the commits the squash stands for, with their files; the
   steps after it (the fix of a red CI head, ci, land, the report) read the squash as those commits.
3. **Answers through a rebase.** An answer's fix is found by its commit, and else by its patch-id among the branch's
   commits; an answer the branch holds neither way is stale, and `ready` refuses until it is answered again.
4. **Every fix read once.** Any fixed finding, a low or medium one too, calls the reviewer of the fixes before ready.
   The read is owed once: settled by a review of the fixes made after the last commit that fixed a finding (at high
   risk, after every commit since its review). A change to the specs alone that fixed a critical or high finding owes
   one spec re-read, settled the same way.
5. **Asked once more.** `review record` asks a reviewer whose transcript ends without its block, or with one that does
   not parse, once more (SendMessage, in words it prints); a second miss starts another reviewer on a fresh brief.
6. **The audit.** Last before ready, once the other reviews are settled, a read-only reviewer on Sonnet (`audit`)
   reads the builder's trail, which a script writes into its brief from the transcripts of every session that briefed
   the story, since its first brief (what it said, the commands it ran with how each ended, the files it wrote), with
   the gate's record and the tests changed since red. It looks for verification claimed but never run, a test changed after red that
   weakens what red proved, an answer whose fix does not do what the answer says, and a check skipped or weakened. Its
   findings are recorded and answered as any review's; its cost is its role's in the report. An audit stands for the
   trail up to its head: a commit after it, other than a fix of its own findings, calls another.
7. **Declared model trials.** The config's `models.trials` names each trial: its role (the builder, or
   `reviewer:<kind>`), its model, the builder's effort when it sets one, and the stories it names or how many builds
   (of which sizes) it counts. The brief puts a story in one, `start` prints its model, and a build briefed into it and
   run on its model is counted in the trial (`model_trials` in the tally), never kept apart as off-model; in a trial of
   two models only a build that counts for one of them is (decision 11). A build off the configured model in no
   declared trial stays apart.
8. **Measures.** The cache and reading measures retire with their verdicts. The report records what the builder's
   reads cost to carry (each tool result's tokens times the requests that carried it, priced, by tool and by loop
   step), each compaction (P41), and the CI wait apart from the build's own minutes (P22); the tally keeps a baseline
   per size and declared risk (P40), reads dollars against what a build's measured lines predict (P48), lists the
   specs-only runs apart (P46), counts no defect for a story's fix of its own red CI head (P56), gives the effort
   trial a verdict it can reach (P17), and prints one line per window of builds in the judge.
9. **The start line.** `loop.mjs start` prints `SKIP_BRAIN_HOOK=1 claude …`: brain's session-start hook stays silent
   in a build session, whose work it never is.
10. **Behind `main`.** Land keeps asking GitHub to rebase a branch behind `main` (`gh pr update-branch --rebase`);
    when GitHub refuses (a conflict, or a repository setting that withholds it), land names the local path it has for
    a conflict: rebase here, gate again, ready and push. With merge commits alone allowed, this path has not been
    exercised against GitHub yet; the first build that meets a branch behind `main` shows which way it goes.
11. **A trial that compares takes its two models in turn** (2026-12-22). The first builder's trial (Sonnet for five
    builds of low or medium risk) took every story of its risks and ended on one critical or high finding, one red run
    or one later defect. Its seven builds were about 30% cheaper in as long, and one had a high finding; so had one of
    the last 16 Opus builds at the same risks, so a longer trial would most likely be ended by chance whichever model
    is better, and nothing was built on the other model beside it. It is inconclusive. A trial may now name two models,
    each by its full version, since builds on two versions of a family are not one sample:
    - **In turn.** Of the two models, a story goes to the one with fewer counted builds of its declared size, the model
      tried when level, so that both see the same weeks, the same loop and the same mix of sizes. Stories being built
      in the clone hold their turns; a story briefed again keeps its model.
    - **What counts.** A build whose every builder request ran on its model's very version at the trial's effort. Any
      other counts for neither, is named with what it ran on, and is kept apart when it ran off the configured model.
    - **Need before the turn.** Each model is asked the same number of builds, some of them of the product's stories,
      since the loop's own say little of how a model writes Pinax. A model that alone needs a story takes it; one that
      neither needs is built as outside the trial.
    - **What ends it.** A later defect in a build on the model tried, which reached `main` past every reviewer; or that
      model's builds with a critical or high finding of the general reviewer, when they outnumber the other's by three, a lead chance seldom
      gives in eight builds each. One such finding is what the reviewers are there for, and a red CI run is as often
      the runner's; neither ends it. With its builds counted the trial is due a decision, which the owner makes.

## Rejected

- **Draw each story's model at random**: over eight builds a side chance leaves the sizes uneven; turns by size do not.
- **Compare with the other model's past builds**: they ran on another loop and other stories, as the first trial's did.
- **Keep `git commit-tree` and teach it the hooks**: a second copy of what `git commit` does, which drifts; HEAD would
  still not be what was pushed.
- **Key red by tree too**: red proves a tests commit fails before the code exists; its tree is the tests commit's own,
  and a later tree holds the code, so the commit is the fact.
- **An audit on every reviewer's model, or by the general reviewer**: the audit reads a transcript, not code; a cheap
  model does it, and a general reviewer given the trail would read far more for the same findings.
- **Let any off-model build count**: a build run on another model by accident would move every baseline; a trial is
  declared before it runs.
- **Turn rebase merges on for `update-branch`**: it would allow a merge method `main` refuses on purpose; the local
  path already exists.

## Costs

The audit adds one Sonnet review a build, priced in its report. The reviewer of the fixes now reads low and medium
fixes too, about one more Sonnet review on the builds that fix any. Builds from before keep commit-named records,
which the loop still reads. The window baselines of a size and risk start provisional until a window has five builds.

## Reversal

The audit's findings over its first ten builds: none that a reviewer had not found, at its cost, retires it. A
declared model trial's verdict decides its model; none declared costs nothing. A trial of two models that is due a
decision and gives none, its sides too close to tell, would reverse its count of builds (decision 11). A tree-keyed record that let a change
past a gate it had not run on (a tree the gate never saw) would reverse decision 1.
