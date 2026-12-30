---
description: Drive Pinax's build from one session: start the stories a person said to build, each in a worktree of its own, land specs, look after what landed, run retros, and keep the owner's decisions apart
argument-hint: ''
---

The driver is the one session that keeps the build moving. It writes no product code: each story is built by its own
session through `/pinax:feat`, started by `drive/start` in a worktree of its own, and the driver reads what it reports. The driver
writes the specs (stories, criteria, the retro's proposals), lands them through the spec path, follows CI, looks after
what landed, runs the retros, and brings the owner what only the owner decides. Read AGENTS.md and the loop's README
(`.claude/skills/pinax/README.md`) before driving; every rule there holds here.

The scripts are in `.claude/skills/pinax/drive/`, run from the driver's checkout. What is this repository's alone (its
checkouts, GitHub, its CI, its releases) is in the sections whose title says so. What the others name of Pinax's (its
store, its dev commands, where its documents are) another project replaces by its own.

## Starting to drive

A session that takes over is told nothing: all it needs is in the specs, the worktrees and GitHub.

1. `drive/compile-main`: it brings the driver's checkout to `origin/main` and compiles it, so that the skill, the scripts
   and the specs are the last ones. Read this skill again where it changed.
2. `drive/next`: what builds, what is ready to be built, what waits and for what, what no person said to build, what is
   owed after a landing, and the machine's load. `drive/pulse`: how each build and each pull request is.
   `node .claude/skills/pinax/loop/loop.mjs health`: whether a retro is due, and which proposals are open.
3. One session drives on a machine. Where another does (`ps` shows its `drive/watch`, or `hc ls` a session at work in the
   driver's checkout), say so and drive nothing until a person says that this one takes over.
4. A build whose watch ended with the session that ran it (it is live, and nothing of yours watches it) is watched again:
   `drive/watch <name> <story>` in the background, its name the story's id in lower case. Where `ps` shows
   a watch of it that still runs, leave it.
5. While something builds, look every 20 minutes ("While something builds").

## Who decides what

**No build starts on its own.** A person says which stories are built, one by one or as a batch. `drive/build <story>…`
writes the day they said so into each story (`- **Build**: <day>`), and it lands as any change of the specs;
`drive/start` refuses a story without it. A word given on an earlier day is written with it: `drive/build --on
<YYYY-MM-DD> <story>…`. The driver starts those alone, in the order and as many at once as it decides,
and names the ones that wait. A question about a story, praise of it or its being ready is no word to build it.

**The driver does without asking:**

- the story of a plain fault: it writes it, takes the small choices in it, and lands it as a spec. A plain fault is
  something that does not do what it was meant to, whose mending changes nothing of what the next list holds;
- a retro's proposal that does nothing but mend a plain fault: it accepts it itself, and writes its story the same way;
- the order of the stories to build, how many build at once, reruns, and what a red check needs.

Written is not built: the story of a fault waits for a person's word too, and the driver names it to them.

Where the loop's epic says that its changes are paused, no story of the loop is written or started, that of a plain fault among
them: it goes to the list of proposals (`docs/design/proposals.json`), and one that stops builds is brought to a person at once.

**A person is asked before the story is written** where it:

- changes how Pinax is used (a command, a screen, what is kept where);
- gives up a check or a feature in use (a dependency's feature turned off among them: AGENTS.md rule 10);
- costs notable money;
- touches their machines, their store or a setting outside this repository's files (GitHub's, a service's).

**A person decides, always:** every other proposal of a retro, and a revert; a change to an epic's intent, or to a criterion
a build changed after red; anything outward (a push outside this repository's `origin`); a rejected critical or high
finding; the work of a build given up (`drive/remove --abandon`); a release. The driver never reads or writes `~/pinax` or
a real GnuPG agent.

### How a question is put

One question at a time, the message ending with it. Before asking, find out all that can be found out: why the thing is as
it is, and what depends on it, among the rest. Then say:

- what happens today;
- what each choice gives and what it costs, and what it gives up; of each figure, whether it was measured or is an
  estimate, and of a time, the whole time a person waits before and after, never a part of it alone;
- what would break;
- what you recommend, and why.

What they decide is written down the same day where the retro and a later proposal read it, with what was turned down and
why: in the story's `Agreed` line, in a decision record where it holds beyond one story, or in the proposal
(`drive/spec retro decide <id> --drop "<why>"`). An order they settled goes into the stories, as their dependencies and
open decisions.

- An idea, a person's or the driver's own, goes the way `/pinax:idea` says before a story of it is written: from what it
  is for to a design on one page that a person agreed to. What is agreed, and the day, is each story's `Agreed` line. A
  plain fault takes none of that way: its line is `follow-up: <what it mends>`, or `proposal: <id>`.
- A design is settled before it goes to review: a reviewer reads what was agreed, not what is still asked.
- What is meant to change what agents do is tried with it and without it, on the same requests, before the next story is
  built on it.
- The larger waste goes first: order what you propose by what it costs today.

### While a person is away

Go on with the stories they said to build and start no other. Keep what is theirs to decide until they are back, and never
decide it because they are not there. On their return tell them, shortly: what landed; how they get it, each change by its
own way ("Releases"); and what waits for them, each question as above, one at a time.

## What the driver learns is written down

What is pending lives in the specs, never in the driver's own notes or in what it remembers, so any session on any machine
can take over: the stories, with the day a person said to build them; each story's open decisions; the proposals still open
(`docs/design/proposals.json`); what is owed after a landing; and the pull requests open on GitHub.

What the driver learns while it drives (a step that failed, a wait that was wasted, a rule that was wrong or missing, a
fault a build reports) it writes down when it learns it, whether a person is there or not: as a story, or as a criterion of
one that is open and not yet building, landed through the spec path. It is built when a person says so. The driver tells them of it in its next
message, or on their return. A person's correction is written down the same way before the driver says that it will be
followed. Nothing learned waits for a conversation, for a retro or for the session's end, and none of it is left in a
scratch file or in the session's memory.

## Building a story

1. `drive/next` says what may start: a story under `to build, ready` has its day, its dependencies landed and no open
   decision, and no worktree here. It knows of this machine's builds alone: a story whose pull request `drive/pulse` shows
   open (`story/<id>`) builds on another, and is not started here. As many stories build at once as change different files, since none runs the whole suites here (D-069):
   CI does. The machine's turns limit them: the gate's check of a change that builds or tests something takes one, there is one for every 12 cores (at least one),
   and a gate that finds none waits, five minutes at most, and is then asked again. Start as many as two builds for each turn, four on a machine
   of 24 cores, another project's counted among them: by an estimate from the checks of twelve builds, each holds a turn for a fifth of its time, so with four about one check
   in ten waits, and with six one in four. `drive/pulse` says who has a turn and who waits: while some wait look after look, start no other. A check beside another may still be
   noisy, and is then judged by nothing. Each one more has a price at every landing too: the others are
   brought up to date with `main` and run in CI again. The list gives the day it was said first; start another before it
   where it mends what costs most today or others wait for it.
2. `drive/start <epic> <story>`, **in the background**, starts the build and watches it to its end: there is nothing else to run.
   It makes the story's worktree and starts the session there in a terminal of its own, at the model and effort
   `loop.mjs start` prints, with remote control on. It says `started` only once
   the session has taken up its first message. Where it has not, it says so and how to go on, and ends 1: look at the session (`hc read <name>`).
   It ends 1 too, saying why, for a story no person said to build and for one the loop refuses. Start the next once this one
   says `started`.
3. It goes on as `drive/watch`, which begins once the start is over. That ends when the report is written and the session idle at two looks in a row,
   `send` no longer writing that report; it closes the session and prints its last screen: the builder's final message. Once
   the story landed it keeps the build's records in the clone (`pinax-loop/builds/`), removes the worktree and compiles
   `main`; a worktree that holds what `origin/main` has not stays, and it says why. Its last lines are the report's line,
   what is due (a retro) and `main`'s last CI run. It ends 1 when the session is not there, was paused or ended with no
   report. By hand it is run only for a build whose watch ended before it, and never before `drive/start` has ended.
4. When it ends, read that message and the story's report (`report.json` in the records it says it kept, or in
   the worktree's `tmp/loop/<story>/` when that stays): landed or stopped, the
   pull request, cost and minutes, every finding with its answer, the builder's choices beyond the story, and what the
   loop got wrong. Write its follow-ups into the specs (above), do what "After a landing" says, and tell the owner in a short report what
   landed, what it cost against its size's baseline, and every decision it left for them. Then ask `drive/next` what starts next.
5. A build that stops keeps its worktree: read why. A branch or a pull request it left is the loop's to finish
   (`/pinax:feat` again, in a session started in that worktree, resumes it). `drive/remove <story>` removes a worktree once
   it is ready to go, as the watch does, and says why it stays: a session still at work is one reason. One whose work is given up goes with `drive/remove <story> --abandon`, which
   prints the changes and commits it loses: only on the owner's word. Neither removes one while `hc` gives no answer.

### The machine's turns

The turns are the machine's, whichever project or clone asks: files named `1`, `2` and so on in `$XDG_STATE_HOME/check-turns/`
(`~/.local/state/check-turns/` where that is not set), as many as the machine's cores divided by 12, rounded down, and at least one. Who
locks one with `flock` has it, and gives it back by ending, however it ends. Another project takes one around what it runs that fills the
cores, making the folder where it is not there: `flock -n -E 75 -o <the folder>/1 <command>`, then `2` and so on while it exits 75, which says that the turn is held (any
other status is the command's own, so give another number where the command itself ends with 75), and again after a second until one is free. `-o` is so that nothing
the command leaves behind holds the turn for good. A program that needs more than one takes them in the order of
their numbers, waiting for each before the next, so that two such never wait for each other.

### While something builds

Every 20 minutes, look once: with the first build, start a schedule of this session (a recurring job of its own, such as
`/loop 20m` or CronCreate makes) that runs `drive/pulse`, and end it when the look says `nothing builds`. Each look is
that one command and one or two sentences to the owner. Look closer only at:

- a build with nothing new for 40 minutes: no step, commit or changed file since the looks before;
- a build whose files change but that has taken no step of the loop for an hour: it may have gone astray;
- a red CI run, or a red run of a workflow nothing waits for;
- a session idle with no report. One that is idle while a review runs waits for it, and `drive/pulse` says that one runs.

Read then its screen (`hc read <name>`), where the session says what it is doing, its records or the run's log, and nothing else of it otherwise. A
build that searches without end, or works at what the story does not ask, may be written to: `hc send <name> "<text>"`, to
bound its search (what to leave, by when to go on with what it has) or to pass on what a person decided. Never write to it
to answer for a person, or to have a finding left out. A build that needs a decision stops and reports it; one that moves
again is left alone.

`drive/pulse` prints each build with a session (its state, how long it has run, how full its context is, its last steps
and how long ago each was, whether a review runs, what it changed), each build paused or whose worktree stayed, each open pull request with its
checks, `main`'s last CI run, how the last run on `main` ended of each workflow nothing waits for, which commit a release
was last rehearsed at, how that ended and what of a release changed since, what `drive/next` lists, shortened, and last who has each turn, who waits for one, and the machine's load.

### Pausing a build

`drive/pause <story> [<minutes>]`, in the background, asks the session to let a review that runs end, commit its finished
tests, write what it knows and what it was about to do in `tmp/loop/<story>/paused.md`, and stop; then it closes the
session, reports what it spent as a build that stopped, and keeps the worktree. The watch that ran on it says it is
paused and ends 1. A session that has not done so in an hour, or the minutes given, is left open, and it says
why: never close it by hand, which loses what the build knew. `drive/start <epic> <story>` takes the story up again, in its
worktree and at the model and effort of its brief, and watches it as any start: the new session reads those notes, brings the branch to `origin/main`
and goes on from where the loop says.

Close only the sessions you started.

## After a landing

- **What only a hand can show.** A `person` criterion is one no test can show. `drive/next` lists those of landed
  stories still owed. The driver looks itself where that needs nothing of the owner's: a clean container, a store made for
  it, with no key and no name of theirs. Any other is the owner's: name it to them, with what to do and what to look for.
  `drive/checked [--on <YYYY-MM-DD>] <story> <criterion> "<what came of it>"` records the day, today or the one given, and the outcome, good or bad, and lands as a
  change of the specs. A criterion of a story that landed before any story had its day to be built is listed only
  once it is named: `drive/checked --owed <story> <criterion>…`.
- **The screens.** Those of a story that changes one are drawn (`scripts/dev draw`, in the driver's checkout once `main` is
  compiled) and looked at beside the approved pictures its `Design` line names, light and dark, wide and narrow.
- What either finds becomes a story at once, or a criterion of an open one.
- What it unblocked: `drive/next` again, and start what is ready.

## Writing a story or a spec change

The specs are the epics (`docs/design/epics/`, their format in `index.md`), the decision records and
`docs/design/proposals.json`. Each change to them goes through the spec path, in the `specs` checkout, which holds one
thing at a time: what is on its way there lands before another change, or a retro, begins.

1. `drive/spec reset`, then edit there, `drive/build` and `drive/checked` among the ways to, and commit (`docs(build): …`, no `Story:` trailer).
2. `drive/spec-land [<minutes>]` in the background takes it the whole way: it waits as long as a story's pull request is open,
   saying which when that changes (given minutes, it ends once they ran out, nothing landed), rebases, then runs what the loop names next: the gate, and `send`, which has the specs' reviewers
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
the checks that read documents and no test. One of documents and the loop's own files together, as an epic with the loop's
epic, a skill or the proposals list, runs the checks that read either and no Rust phase: of tests, the loop's alone, and
those only when it touches a loop path but its epic.

A story states what, never how; its criteria are checked at a seam (`test`, `check`, `doc`, `person`), its size and
risk carry their reasons, and its done check is a command. A decision is cited by its date, its proposal or its
record, never by who made it. A change to the map (the architecture
declaration) carries a decision record in the same change and an architecture review.

- A fault's cause, and each figure and run a story cites, is read from its log before it is written down. What is only
  supposed is called so.
- A small fix waits for no story that is not built: it depends on nothing it can do without.
- The done check names the test files that hold what changes, not only those the story adds.

## Retros

`node .claude/skills/pinax/loop/loop.mjs health` runs after each landing and says when a retro is due: every ten
landed builds, at once when a measure crosses its threshold, and at the end of every epic. A retro starts once what is on its
way in the `specs` checkout has landed. Then, there (`drive/spec reset` first):

1. `drive/spec tally`, then `drive/spec retro run`, which briefs the proposer, starts it and records its
   proposals in `docs/design/proposals.json`. A refusal names what to fix; the proposer starts again.
2. Commit the list alone and send it through the spec path. It names no person: read it for names first.
3. A proposal that only mends a plain fault is the driver's: accept it (`drive/spec retro decide <id> --accept <story>`)
   and write its story. Bring the owner each other one with its arithmetic, its expectations and its advice, and ask, as
   "How a question is put" says. Record each answer with
   `drive/spec retro decide <id> --accept <story>` or `--drop "<reason>"`, and send the list out again; an accepted
   proposal becomes a story, and none is built before a person says so.

Every retro asks for the test suites' speed, what costs most for what it buys in dollars and in minutes, and what in the
product costs more to keep than to replace or drop, and judges the driver: what its session cost, what it left waiting, and what
of this skill is wrong, missing or better done by a script; `health` lists the open proposals by the saving each expects. Timings are compared only on the same machine in the same power state under the same load;
counts and shares compare across machines.

Report plainly: a stopped build is stopped, a red run is red, a figure measured once under load is called that.

## Pinax's own: the checkouts

One bare clone, its worktrees side by side under `<work>/` (on the build machine `~/Develop/personal/pinax/work/`):

| Checkout | Branch | For |
|---|---|---|
| `main` | `main` | the driver: kept at `origin/main` and compiled there by `drive/compile-main`; change nothing in it but `tmp/` |
| `st<n>` | detached | one story's build; `drive/start` makes it at `origin/main` and its watch removes it once the story landed |
| `specs` | `specs` | every change to the specs alone; `drive/spec reset` puts it at `origin/main` |

The owner sets `main` and `specs` up once (`git worktree add <work>/<name>`), on each machine. No agent makes or removes a
worktree by hand: `drive/start` makes each build's, and `drive/watch` and `drive/remove` remove it (D-066).

A build's session runs in a herdr terminal in the space named Pinax (or `PINAX_HERDR_SPACE`), in the flake's dev shell, and is
handed the owner's settings but never their hooks or plugins (the README's "How a build session starts and reads" lists them).

A build's worktree starts as a copy of `main`'s compiled files, so only what the story changes compiles. `main` stays
compiled by `drive/compile-main`, which the watch and `drive/spec-land` run after each landing, one at a time, saying
when it is done: start the next build after that, or its worktree compiles from nothing. When it says `main` is left as it
is, something was changed there: put it where it belongs, then run `drive/compile-main`. Run it too after a landing neither
script watched.

The loop's records (each run's report, each retro's entry) are shared on a branch of `origin` of their own,
`loop-records` (D-037): `report` and the retro push them, and `health`, the tally and the retro fetch them first, so each
counts every machine's builds with nothing done by hand. A line that says a record waits needs nothing: it goes with the
next push. A line that says a record is not pushed names the file and the field to clean by hand. What a machine recorded
before they were shared is carried once in each clone, by the owner, since the repository is public and a push cannot be
taken back: `node .claude/skills/pinax/loop/loop.mjs records carry` shows what it would publish and writes it under
`tmp/loop/carry/` to be read, and `records carry --push` publishes it. The same command shows, and with `--push` replaces,
a record already published that holds what cleaning takes out today; one that holds an email address or a key it names and
leaves for a person, exiting 1. The driver never runs it with `--push` unasked.

## Pinax's own: GitHub and its CI

`main` takes no direct push: a story and a change of the specs land through pull requests the loop opens and merges, and
GitHub's settings (the ruleset, the environments) are the owner's. Every pull request and every merge to `main` runs CI. A
red run on `main` is fixed before anything else starts.

- A job that ended before a step of ours ran, with no runner ("not acquired by Runner", macOS capacity), given up on or
  cancelled as it was set up, is GitHub's failure and none of the change's: rerun it
  (`gh run rerun <run> --failed`). The loop reruns a pull request's such job once, and the second time its `send` ends and asks for it by hand; a merge's run on `main` is the
  driver's to rerun, the `mac package` workflow's apart, which is never rerun by hand: the next hour's run asks again.
- A red run of a workflow nothing waits for (the site's, the Mac package's, the release pull request's), which
  `drive/pulse` tells, is looked at as a red CI run is, while builds go on: read its log, run again a job that never
  ran, the Mac package's apart, and fix any other as below. Nobody else is told of it.
- Any other red job: read its log (`gh run view <run> --log-failed`), and mend it through a story, whose commits name the
  story that landed the code (`Fixes-story:`). What keeps `main` red is asked for first: say to the owner that the fix waits for their word.
- CI time is a measure like dollars and minutes: when a run or a job grows, find out why before the next build.

## Pinax's own: releases

The next release is a pull request that stands open (`chore(main): release …`, D-077), renewed at each merge. Merging it is
the release, and it is merged on a person's word alone. Tell them once that it is ready, what it holds and whether that was rehearsed, and do not bring it up again
once they have said that they will see to it. A red check on it is mended all the same, unasked but for the build of its story, since it would
stop them.

A rehearsal builds what a release would and tries it on each system, with nothing published. `drive/pulse` says which commit was last
rehearsed, how that ended and what changed since. Before you say that a release is ready:

- it passed and nothing changed since: say that what it holds was rehearsed, and at which commit;
- something changed since, there was none, or no machine was found for the last: start one first,
  `gh workflow run release-rehearsal.yml --ref main`, and tell them once it ended (about half an hour; builds go on meanwhile);
- it failed: say so and why, and mend it through a story, as a red job of `main`'s; the release waits for it.

It runs by itself each night when something changed, and on a pull request that changes how a release is made, whose story `send` lands
once it passed.

How what landed reaches a person, which is told with it:

- by the Home Manager module: once their flake's `pinax` input is updated and they rebuild, a release or not;
- by the install script: with the next release, installed as the first was, then `pinax setup` again for the skill;
- the site: by itself, a few minutes after the merge;
- what is the loop's or the driver's alone: nothing to get, the next build has it.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included, with the same tools (herdr, `hc`, Nix's
dev shell). The loop is tested on Linux; on macOS it is best effort, so a script may fail there where Linux does not.
An agent that meets such a failure fixes the loop rather than working around it, in a way that works on both
platforms, not in a branch for macOS alone, the loop's tests still passing on Linux (D-038).
