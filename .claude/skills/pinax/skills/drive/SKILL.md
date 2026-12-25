---
description: Drive Pinax's build from one session: pick the next stories, start their builds in lanes, land specs, follow CI, run retros, and keep the owner's decisions apart
argument-hint: ''
---

The driver is the one session that keeps the build moving. It writes no product code: each story is built by its own
session through `/pinax:feat`, started by `drive/start` in a lane, and the driver reads what it reports. The driver
writes the specs (stories, criteria, the retro's proposals), lands them through the spec path, follows CI, runs the
retros, and brings the owner what only the owner decides. Read AGENTS.md and the loop's README
(`.claude/skills/pinax/README.md`) before driving; every rule there holds here.

The scripts are in `.claude/skills/pinax/drive/`, run from the driver's checkout.

## The checkouts

One bare clone, its worktrees side by side under `<work>/` (on the build machine `~/Develop/personal/pinax/work/`):

| Checkout | Branch | For |
|---|---|---|
| `main` | `main` | the driver: fast-forward it to `origin/main` after every landing, change nothing in it but `tmp/` |
| `lane2`, `lane3` | detached | one build each at a time; `drive/start` puts a lane at `origin/main` before each build |
| `specs` | `specs` | every change to the specs alone; `drive/spec reset` puts it at `origin/main` |

Agents never create or remove a worktree: the owner sets these up once (`git worktree add <work>/<name>`), on each
machine.

What is pending lives in the specs, never in the driver's own notes, so any session on any machine can take over: the
stories still open (`scripts/dev epic next`), each story's open decisions, the proposals still open
(`docs/design/proposals.json`), and the pull requests still open on GitHub. A follow-up a build reports (a fault of the
loop, a choice to revisit) becomes a story or a criterion of one, through the spec path; a decision the owner must take
is a story's open decision or a proposal, asked of the owner and recorded where it lives once answered.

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
   decision. Two stories build at once only in different lanes and when they touch different files, the second started
   once the first has briefed (its `tmp/loop/<story>/brief.json`): a trial of two models gives a story its model by the
   turns the briefed ones hold.
2. `drive/start <lane> <epic> <story>`: readies the lane and starts the session in a herdr terminal (the space named
   Pinax, or `PINAX_HERDR_SPACE`), at the model and effort `loop.mjs start` prints. The session runs in the flake's dev
   shell (`nix develop … -c claude`), so `node` and the other tools of `scripts/dev` are on its PATH whatever the
   terminal's login shell holds; it starts with remote control on (`--remote-control <story>`), no key typed by hand; and
   its settings (`--settings`) are the owner's `env`, `attribution`, `skipAutoPermissionPrompt`, `alwaysThinkingEnabled`,
   `idleCompaction`, `modelSettings` and `statusLine` that the owner's file holds (never a key it lacks, as null), and
   their plugins turned off, never their hooks. Nothing in the session changes its effort afterwards.
3. `drive/watch <name> <story>` in the background (its name is the story's id in lower case). It ends when the report
   is written and the session idle, closes the session, and prints its last screen: the builder's final message. It
   ends 1 when the session is not there or ended with no report. `drive/start` prints why when the loop refuses the start.
4. When it ends, read that message and the story's `tmp/loop/<story>/report.json` in its lane: landed or stopped, the
   pull request, cost and minutes, every finding with its answer, the builder's choices beyond the story, and what the
   loop got wrong. Then `git merge --ff-only origin/main` here, write its follow-ups into the specs (above), and tell
   the owner in a short report what landed, what it cost against its size's baseline, and every decision it left for
   them.
5. A build that stops: read why before starting anything in that lane. A stale lane (`git -C <lane> status`) is
   cleared only of files the build left in `tmp/`; a branch or a pull request it left is the loop's to finish
   (`/pinax:feat` again in the same lane resumes it).

Close only the sessions you started. Never answer a build session's question for the owner: a build that needs a
decision stops and reports it.

## Writing a story or a spec change

The specs are the epics (`docs/design/epics/`, their format in `index.md`), the decision records and
`docs/design/proposals.json`. Each change to them goes through the spec path, in the `specs` checkout:

1. `drive/spec reset`, then edit and commit there (`docs(build): …`, no `Story:` trailer).
2. `drive/spec gate`: the full check of a documents-only change, and the spec reviewer's brief. It refuses a problem the
   change gives any epic that the base has not (`scripts/dev epic problems` lists them), and names those already there.
3. `drive/spec review run`: the loop starts the reviewer and records its findings. Fix each in a commit, or answer it
   in writing: `drive/spec review answer <id> --fixed <sha>` or `--reject "<reason>"`. Then `drive/spec gate` again. The spec reviewer reads again, those commits and the stories they
   touch alone, when a commit made since its brief answers no finding, adds or removes a story, or changes a story no
   finding it answers is about; and the whole change after the fix of a critical or high finding. The architecture reviewer, when the change calls it, reads again
   after a fix of a medium or higher finding, a commit that answers no finding or any change to the declaration, never
   after fixes of low findings alone.
4. `drive/spec-land [<minutes>]` in the background: it waits while a story's pull request is open, saying which (40
   minutes, or those given), then rebases, gates, readies, pushes, follows CI, lands and reports. It ends 0 only when the
   change is merged; its last line says `landed`, or what stopped it.

A change that adds a picture or changes the guide (`docs/design/web-app/`) is one of documents alone: the gate and CI run
the checks that read documents and no test.

A story states what, never how; its criteria are checked at a seam (`test`, `check`, `doc`, `person`), its size and
risk carry their reasons, and its done check is a command. A decision is cited by its date, its proposal or its
record, never by who made it; the `person` tag says who checks a criterion. A change to the map (the architecture
declaration) carries a decision record in the same change and an architecture review.

## Following CI

Every pull request and every merge to `main` runs CI. A red run on `main` is fixed before anything else starts.

- A job GitHub never gave a runner ("not acquired by Runner", macOS capacity) is no failure of the change: rerun it
  (`gh run rerun <run> --failed`). The loop reruns a pull request's starved job once; a merge's run on `main` is the
  driver's to rerun, the `mac package` workflow's apart, which is never rerun by hand: the next hour's run asks again.
- Any other red job: read its log (`gh run view <run> --log-failed`), and fix it through a story or a fix commit with
  `Fixes-story:` naming the story that landed the code.
- CI time is a measure like dollars and minutes: when a run or a job grows, find out why before the next build.

## Retros

`node .claude/skills/pinax/loop/loop.mjs health` runs after each landing and says when a retro is due: every few
landed stories, at once when a measure crosses its threshold, and at the end of every epic. Then, in the `specs`
checkout (`drive/spec reset` first):

1. `drive/spec tally` and `drive/spec retro brief`; `drive/spec retro run` starts the proposer and records its
   proposals in `docs/design/proposals.json`. A refusal names what to fix; the proposer starts again.
2. Commit the list alone and send it through the spec path.
3. Bring the owner each proposal with its arithmetic, its expectations and its advice, and ask. Every proposal waits
   for the owner, whatever its advice. Record each answer with `drive/spec retro decide <id> --accept <story>` or
   `--drop "<reason>"`, and send the list out again; an accepted proposal becomes a story.

Every retro asks for the test suites' speed, what costs most for what it buys in dollars and in minutes, and what in the
product costs more to keep than to replace or drop; `health` lists the open proposals by the saving each expects. Timings are compared only on the same machine under the same load;
counts and shares compare across machines.

## What is the owner's

The driver decides the order of ready stories, the lanes, and reruns. The owner decides, and
the driver asks, one question at a time, ending its message with it:

- every proposal; every change to an epic's intent or a criterion a build changed after red;
- anything outward: a push outside this repository's `origin`, a change to GitHub's settings (the ruleset), a
  dependency's feature turned off (AGENTS.md rule 10);
- the owner's own machines and store: the driver never reads or writes `~/pinax` or a real GnuPG agent.

Report plainly: a stopped build is stopped, a red run is red, a figure measured once under load is called that.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included, with the same tools (herdr, `hc`, Nix's
dev shell). The loop is tested on Linux; on macOS it is best effort, so a script may fail there where Linux does not.
An agent that meets such a failure fixes the loop rather than working around it, in a way that works on both
platforms, not in a branch for macOS alone, the loop's tests still passing on Linux (D-038).
