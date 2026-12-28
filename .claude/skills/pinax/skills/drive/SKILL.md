---
description: Drive Pinax's build from one session: pick the next stories, start each build in a worktree of its own, land specs, follow CI, run retros, and keep the owner's decisions apart
argument-hint: ''
---

The driver is the one session that keeps the build moving. It writes no product code: each story is built by its own
session through `/pinax:feat`, started by `drive/start` in a worktree of its own, and the driver reads what it reports. The driver
writes the specs (stories, criteria, the retro's proposals), lands them through the spec path, follows CI, runs the
retros, and brings the owner what only the owner decides. Read AGENTS.md and the loop's README
(`.claude/skills/pinax/README.md`) before driving; every rule there holds here.

The scripts are in `.claude/skills/pinax/drive/`, run from the driver's checkout.

## The checkouts

One bare clone, its worktrees side by side under `<work>/` (on the build machine `~/Develop/personal/pinax/work/`):

| Checkout | Branch | For |
|---|---|---|
| `main` | `main` | the driver: kept at `origin/main` and compiled there by `drive/compile-main`; change nothing in it but `tmp/` |
| `st<n>` | detached | one story's build; `drive/start` makes it at `origin/main`, `drive/watch` removes it once the story landed |
| `specs` | `specs` | every change to the specs alone; `drive/spec reset` puts it at `origin/main` |

The owner sets `main` and `specs` up once (`git worktree add <work>/<name>`), on each machine. No agent makes or removes a
worktree by hand: `drive/start` makes each build's, and `drive/watch` and `drive/remove` remove it (D-066).

A build's worktree starts as a copy of `main`'s compiled files, so only what the story changes compiles. `main` stays
compiled by `drive/compile-main`, which `drive/watch` and `drive/spec-land` run after each landing, one at a time, saying
when it is done: start the next build after that, or its worktree compiles from nothing. When it says `main` is left as it
is, something was changed there: put it where it belongs, then run `drive/compile-main`. Run it too after a landing neither
script watched.

What is pending lives in the specs, never in the driver's own notes or in what it remembers, so any session on any machine
can take over: the
stories still open (`scripts/dev epic next`), each story's open decisions, the proposals still open
(`docs/design/proposals.json`), and the pull requests still open on GitHub. A follow-up a build reports (a fault of the
loop, a choice to revisit) becomes a story or a criterion of one, through the spec path; a decision the owner must take
is a story's open decision or a proposal, asked of the owner and recorded where it lives once answered. A way of working
that changes is written into this skill, the drive scripts or the specs in the same session; a fault of the loop goes into
a story with the next change of the specs. Before a session ends, whatever a next one would need is moved out of its
scratch files and its memory into one of those.

The loop's records (each run's report, each retro's entry) are shared the same way, on a branch of `origin` of their own,
`loop-records` (D-037): `report` and the retro push them, and `health`, the tally and the retro fetch them first, so each
counts every machine's builds with nothing done by hand. A line that says a record waits needs nothing: it goes with the
next push. A line that says a record is not pushed names the file and the field to clean by hand. What a machine recorded
before they were shared is carried once in each clone, by the owner, since the repository is public and a push cannot be
taken back: `node .claude/skills/pinax/loop/loop.mjs records carry` shows what it would publish and writes it under
`tmp/loop/carry/` to be read, and `records carry --push` publishes it. The same command shows, and with `--push` replaces,
a record already published that holds what cleaning takes out today; one that holds an email address or a key it names and
leaves for a person, exiting 1. The driver never runs it with `--push` unasked.

## Building a story

1. `scripts/dev epic next` (or `--story <id>`) says which stories are ready: their dependencies landed, no open
   decision. As many stories build at once as change different files, since none runs the whole suites here (D-069): CI
   does. The machine's load is what limits them: start another only while the load stays under its cores (`uptime`, `nproc`),
   since past that a run is noisy and is judged by nothing. Each one more has a price at every landing too: the others are brought up to
   date with `main` and run in CI again. While a trial of two models runs, each is started once the one before has briefed
   (its `tmp/loop/<story>/brief.json`), since the trial gives a story its model by the turns the briefed ones hold.
   A story whose Contexts name Build and verification alone does not start until ten stories that name another context
   have landed after the one that wrote this rule (2026-12-26, "Loop LXVI" in `git log --first-parent main`), so the loop's last
   changes are judged by builds of the product before it changes again. The one exception is a fault that stops a build or has the loop judge one wrongly: its story starts at once.
2. `drive/start <epic> <story>`: makes the story's worktree and starts the session there in a herdr terminal (the space named
   Pinax, or `PINAX_HERDR_SPACE`), at the model and effort `loop.mjs start` prints. The session runs in the flake's dev
   shell (`nix develop … -c claude`), so `node` and the other tools of `scripts/dev` are on its PATH whatever the
   terminal's login shell holds; it starts with remote control on (`--remote-control <story>`), no key typed by hand; and
   its settings (`--settings`) are the owner's `env`, `attribution`, `skipAutoPermissionPrompt`, `alwaysThinkingEnabled`,
   `idleCompaction`, `modelSettings` and `statusLine` that the owner's file holds (never a key it lacks, as null), and
   their plugins turned off, never their hooks. Nothing in the session changes its effort afterwards.
3. `drive/watch <name> <story>` in the background (its name is the story's id in lower case). It ends when the report
   is written and the session idle at two looks in a row, `send` no longer writing that report, closes the session, and prints its last screen: the builder's final message. Once
   the story landed it keeps the build's records in the clone (`pinax-loop/builds/`), removes the worktree and compiles
   `main`; a worktree that holds what `origin/main` has not stays, and it says why. Its last lines are the report's line,
   what is due (a retro, a decision on a trial) and `main`'s last CI run. It
   ends 1 when the session is not there, was paused or ended with no report. `drive/start` prints why when the loop refuses the start.
4. When it ends, read that message and the story's report (`report.json` in the records `drive/watch` says it kept, or in
   the worktree's `tmp/loop/<story>/` when that stays): landed or stopped, the
   pull request, cost and minutes, every finding with its answer, the builder's choices beyond the story, and what the
   loop got wrong. Then write its follow-ups into the specs (above), and tell
   the owner in a short report what landed, what it cost against its size's baseline, and every decision it left for
   them.
5. A build that stops keeps its worktree: read why. A branch or a pull request it left is the loop's to finish
   (`/pinax:feat` again, in a session started in that worktree, resumes it). `drive/remove <story>` removes a worktree once
   it is ready to go, as `drive/watch` does, and says why it stays: a session still at work is one reason. One whose work is given up goes with `drive/remove <story> --abandon`, which
   prints the changes and commits it loses: only on the owner's word. Neither removes one while `hc` gives no answer.

### While something builds

Every 20 minutes, look once: with the first build, start a schedule of this session (a recurring job of its own, such as
`/loop 20m` or CronCreate makes) that runs `drive/pulse`, and end it when the look says `nothing builds`. Each look is
that one command and one or two sentences to the owner. Look closer only at a build with nothing new for 40 minutes (no
step, commit or changed file since the looks before), at a red CI run, at a red run of a workflow nothing waits for, or at a session idle with no report: read its
screen (`hc read <name>`), its records or the run's log then, and nothing else of it otherwise. A session idle while a
review runs waits for it, and `drive/pulse` says that one runs.

`drive/pulse` prints each build with a session (its state, how long it has run, how full its context is, its last steps
and how long ago each was, whether a review runs, what it changed), each build paused or whose worktree stayed, each open pull request with its
checks, `main`'s last CI run, and how the last run on `main` ended of each workflow nothing waits for: the site's, the Mac
package's and the next release's pull request's.

### Pausing a build

`drive/pause <story> [<minutes>]`, in the background, asks the session to let a review that runs end, commit its finished
tests, write what it knows and what it was about to do in `tmp/loop/<story>/paused.md`, and stop; then it closes the
session, reports what it spent as a build that stopped, and keeps the worktree. A `drive/watch` that ran on it says it is
paused and ends 1. A session that has not done so in an hour, or the minutes given, is left open, and it says
why: never close it by hand, which loses what the build knew. `drive/start <epic> <story>` takes the story up again, in its
worktree and at the model and effort of its brief: the new session reads those notes, brings the branch to `origin/main`
and goes on from where the loop says. Watch it again with `drive/watch`.

Close only the sessions you started. Never answer a build session's question for the owner: a build that needs a
decision stops and reports it.

## Writing a story or a spec change

The specs are the epics (`docs/design/epics/`, their format in `index.md`), the decision records and
`docs/design/proposals.json`. Each change to them goes through the spec path, in the `specs` checkout:

1. `drive/spec reset`, then edit and commit there (`docs(build): …`, no `Story:` trailer).
2. `drive/spec-land [<minutes>]` in the background takes it the whole way: it waits while a story's pull request is open,
   saying which (40 minutes, or those given; a story's is open from its first round to its landing, so give it more while one builds), rebases, then runs what the loop names next: the gate, and `send`, which has the specs' reviewers
   read it beside CI, lands it and writes its report. The gate refuses a problem the
   change gives any epic that the base has not (`scripts/dev epic problems` lists them), and names those already there. A
   commit made while it runs is gated and read before anything lands. It ends 0 only when the change is merged, its last
   line `landed`.
3. Where it needs you it ends 1, its last line what stopped it and how to go on; run it again then, and it takes up from
   there. A conflict: mend it, `git rebase --continue`. A gate or a CI run that failed:
   mend it in a commit, or ask it again with `drive/spec gate` or `drive/spec ci`. A finding: fix it in a commit, or answer it
   in writing: `drive/spec review answer <id> --fixed <sha>` or `--reject "<reason>"`. The spec reviewer reads again, those commits and the stories they
   touch alone, when a commit made since its brief answers no finding, adds or removes a story, or changes a story no
   finding it answers is about; and the whole change after the fix of a critical or high finding. The architecture reviewer, when the change calls it, reads again
   after a fix of a medium or higher finding, a commit that answers no finding or any change to the declaration, never
   after fixes of low findings alone.

A change that adds a picture or changes the guide (`docs/design/web-app/`) is one of documents alone: the gate and CI run
the checks that read documents and no test.

A design is shown to the owner on one page before a story of it is written: what is kept where, what each command reads and writes, each second
way to do one thing, and what was left out. What they agree to, and the day, is each story's `Agreed` line, which the gate
asks of every open one.

A story states what, never how; its criteria are checked at a seam (`test`, `check`, `doc`, `person`), its size and
risk carry their reasons, and its done check is a command. A decision is cited by its date, its proposal or its
record, never by who made it; the `person` tag says who checks a criterion. A change to the map (the architecture
declaration) carries a decision record in the same change and an architecture review.

## Following CI

Every pull request and every merge to `main` runs CI. A red run on `main` is fixed before anything else starts.

- A job that ended before a step of ours ran, with no runner ("not acquired by Runner", macOS capacity), given up on or
  cancelled as it was set up, is GitHub's failure and none of the change's: rerun it
  (`gh run rerun <run> --failed`). The loop reruns a pull request's such job once, and the second time its `send` ends and asks for it by hand; a merge's run on `main` is the
  driver's to rerun, the `mac package` workflow's apart, which is never rerun by hand: the next hour's run asks again.
- A red run of a workflow nothing waits for (the site's, the Mac package's, the release pull request's), which
  `drive/pulse` tells, is looked at as a red CI run is, while builds go on: read its log, run again a job that never
  ran, the Mac package's apart, and fix any other as below. Nobody else is told of it.
- Any other red job: read its log (`gh run view <run> --log-failed`), and fix it through a story or a fix commit with
  `Fixes-story:` naming the story that landed the code.
- CI time is a measure like dollars and minutes: when a run or a job grows, find out why before the next build.

## Retros

`node .claude/skills/pinax/loop/loop.mjs health` runs after each landing and says when a retro is due: every ten
landed builds, at once when a measure crosses its threshold, and at the end of every epic. Then, in the `specs`
checkout (`drive/spec reset` first):

1. `drive/spec tally` and `drive/spec retro brief`; `drive/spec retro run` starts the proposer and records its
   proposals in `docs/design/proposals.json`. A refusal names what to fix; the proposer starts again.
2. Commit the list alone and send it through the spec path.
3. Bring the owner each proposal with its arithmetic, its expectations and its advice, and ask. Every proposal waits
   for the owner, whatever its advice. Record each answer with `drive/spec retro decide <id> --accept <story>` or
   `--drop "<reason>"`, and send the list out again; an accepted proposal becomes a story.

Every retro asks for the test suites' speed, what costs most for what it buys in dollars and in minutes, and what in the
product costs more to keep than to replace or drop; `health` lists the open proposals by the saving each expects. Timings are compared only on the same machine in the same power state under the same load;
counts and shares compare across machines.

## What is the owner's

The driver decides the order of ready stories, how many build at once, and reruns. The owner decides, and
the driver asks, one question at a time, ending its message with it:

- every proposal; every change to an epic's intent or a criterion a build changed after red;
- anything outward: a push outside this repository's `origin`, a change to GitHub's settings (the ruleset), a
  dependency's feature turned off (AGENTS.md rule 10);
- the owner's own machines and store: the driver never reads or writes `~/pinax` or a real GnuPG agent.

How the two of you work:

- A design is settled with the owner before it goes to review: a reviewer reads what was agreed, not what is still asked.
- Before they choose, say what each choice gives up, and of each figure whether it was measured or is an estimate.
- A figure compares the whole time a person waits, before and after, never a part of it alone.
- What is meant to change what agents do is tried with it and without it, on the same requests, before the next story is
  built on it.
- The larger waste goes first: order what you propose by what it costs today.
- An order you settled goes into the stories the same day, as their dependencies and open decisions.

Report plainly: a stopped build is stopped, a red run is red, a figure measured once under load is called that.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included, with the same tools (herdr, `hc`, Nix's
dev shell). The loop is tested on Linux; on macOS it is best effort, so a script may fail there where Linux does not.
An agent that meets such a failure fixes the loop rather than working around it, in a way that works on both
platforms, not in a branch for macOS alone, the loop's tests still passing on Linux (D-038).
