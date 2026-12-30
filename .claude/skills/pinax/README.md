# Pinax build-loop skills

A skills-directory plugin: Claude Code finds it in place, in each worktree's `.claude/skills/pinax/`, and names its
skills `/pinax:<name>`. No marketplace and no install step.

| Skill           | Runs            | What it does                                                                                        |
| --------------- | --------------- | --------------------------------------------------------------------------------------------------- |
| `/pinax:feat`   | `loop/loop.mjs` | builds an epic's next ready story in one session: brief, tests, red, code, gate, send (its pull request, its reviewers and CI at once, and its landing), report |
| `/pinax:review` | `loop/loop.mjs` | reviews a story's change with fresh read-only reviewers the script briefs, and records their findings |
| `/pinax:retro`  | `loop/loop.mjs` | tallies every run's report with a script; one agent proposes the loop's next move, with its arithmetic |
| `/pinax:site`   |                 | says how a page of Pinax's site and its video are written, and what to do when a check of the site fails |
| `/pinax:idea`   |                 | takes an idea to the simplest design that serves it, agreed on one page, then to its stories, landed as specs; it starts no build |
| `/pinax:drive`  | `drive/`        | drives the build from one session: starts each story's build in a worktree of its own, keeps `main` compiled, lands the specs, follows CI, runs the retros, asks the owner what is theirs |

## The shape

One Claude Code session, in the checkout, is both the builder and the driver: it writes the tests and the code, runs
every command itself, and fixes its own review findings while it still has the context. Order is held by scripts, not
by the session's good behaviour: each step reads git and the records of the steps before it (`tmp/loop/<story>/`),
refuses out of turn, and writes its own record. Judgment stays with models; every fact a script can give is given by
one. Reviewers are fresh read-only agents (`.claude/agents/pinax-reader.md`), each told only to read the brief the
script wrote; the loop starts each itself through Claude Code's non-interactive mode and records the answer Claude Code
held to a schema (D-035).

```
brief → tests commit → red → code commit → gate → send → fixes → gate → send → … → landed → report
                           └ tests review ┘         ├ the reviewers it calls, then the closing one
                                                    ├ CI, the whole suites
                                                    └ what of --nix CI does not run
```

A story lands on `main` as one commit through its pull request, merged with a merge commit (D-026): `main` takes no
direct push, only a tree CI passed on a branch up to date with it (the ruleset on `main` asks for a pull request and
every CI check, strict), and `git log --first-parent main` lists the stories, each merge titled
`Merge #<n>: <its story's title without its type and scope>`, with a short description and its `Story:` and `Fixes-story:` trailers. `send` is the one command that takes a gated change there
(D-069), each part of it a step that runs alone too. Its push sends only a HEAD whose gate passed and whose
base is `origin/main`'s tip (else the build rebases and gates first): it squashes the story into one commit on that tip
as anyone squashes by hand (`git reset --soft` onto it, then `git commit`, so `commit.gpgsign` and the hooks apply; its
title and body as "Each step" below says, at Push), so HEAD is the commit it pushes; it pushes it to `story/<id>`
(`story/<record id>` for a change to the specs alone, with no `Story:`) and opens the pull request as a draft, with the same title
and body. A later push of the story (a CI fix) squashes it again and replaces the branch with a lease on the head the
loop last knew (`push.json`'s `pr_head`), or on GitHub's own rebase of that head, the one forced push the loop makes, never to `main`. `ci` follows the pull
request's checks, the runs of the head it holds now. `land` merges it once they passed and nothing is owed, out of draft only then (`gh pr ready`, `gh pr merge --merge`, the
merge's subject `Merge #<n>: ` and the squashed commit's title without its type and scope, its body the short description and the
trailers) and resets the checkout to `origin/main`, writing `land.json`. A branch GitHub refuses as behind `main` is
rebased by GitHub (`gh pr update-branch --rebase`, no local rebase and no new gate: CI's full check is the proof, on
both platforms while the macOS jobs are on, the loop's tests on Linux alone (D-038)), its new head recorded and its checks followed again; a rebase GitHub cannot make sends the build to
rebase, gate and push again. The report reads the story's own commits from `land.json`, never from `main`, which holds
one commit of them, and records its pull request (`pull_request`: number, URL, branch), the squashed commit, the merge
and those commits. The story's own commits stay in the clone under `refs/pinax/landed/<id>` (a local ref, never
pushed, set by `push` before it squashes), and by sha and subject in the pull request's text, `push.json` and
`land.json` (with their paths, which the report reads from another clone) and the report; the steps after a push read
the squash as the commits it stands for.

`node loop/loop.mjs next` names the one step the change is at, so a session that stopped picks the work up there; every step a build runs ends with what `next` would print after it, in its words, so the builder runs `next` alone only to resume. A
change to the epics and docs alone takes a shorter path: the gate and one spec reviewer (and the architecture
reviewer when it touches the declaration), with no red. So does a refactor (a story whose Refactor field says what it
keeps and what it deletes, changing no behaviour): its tests commit, when it has one, holds tests that pass on the code
as it is, and red says it has no red rather than failing it (one whose tests commit holds a failing test, a fix the
swap makes, is red as any); with no tests commit it goes from its code to its gate. The gate holds it to the tests
already there, judged on the net change from the base: it refuses one that deletes a black-box test file or a golden
it did not add, edits a golden, or removes or changes a line of such a test file, and names a test file it only adds
lines to for the reviewer, who checks the deletion the field names against the diff.

The gate's and the reviews' records are keyed by the tree they read (`HEAD^{tree}`), so a reword or a squash
that leaves the tree as it was keeps them all; red's proof stays keyed by its tests commit. Records survive a rebase
that leaves the change as it was: a red proof and a review are found by their commit or tree, and else by the patch-id
(`git patch-id --stable`) of the change from its base, and a change to the specs alone is named after its first
commit's patch-id. The gate runs again on the rebased head, whose tree is new. A change pushed by hand, as it is or as
the same patches (`git cherry`), is found in the base from its newest gated head, and still gets its CI verdict and its
report (a change to the specs alone by its gate record at HEAD); CI is followed at the base's commit that holds that
head, so a hand push carries no commit past what the gate saw. An answer to a finding keeps its fix's commit and the
commit's patch-id: after a rebase `next` and the briefs name the fix by the commit that holds it now, one whose patch the
rebase changed too, and an answer the branch holds no such way is stale, asked again before the change is sent.

A red CI run of a pull request is ordinary news (D-069): what failed joins the reviewers' findings in one list to answer,
and its fix is a commit with the story's `Story:` trailer, gated with the tests that failed in CI and sent. Only the fix of
a red run of a head `main` already holds, pushed there by hand, carries a `Fixes-story:` trailer beside it. While HEAD
builds on a red head the story's push record names, the change is told
from the base that push left, so its red proof, gate and reviews stand. A pull request's red head stays off `main`, so
the fix's range begins at the red head itself, found after a rebase by its own patch-id (D-026). The story lands once
its newest head's CI passed, counted as any landed build, its report keeping what caused each head after the first (`rounds`). The fix's range and its size are its own commits from the base HEAD left, so a rebase onto a base another build
moved adds none of that build's, and its review stands through it by the fix's own patch-id. A fix pushed by hand with
no gate is named by `next`, with the way through: build it again on the red head, gate and review it, and the landing
finds it in the base by its patches. A red run whose failing jobs failed the same way at the head it was stacked on,
another story's commit, is that run's: `ci` records it (`inherited`) with no verdict against this one, and passes once
the base's CI passes at a commit that holds this head, for a pull request one past the head it was stacked on
(`passed_at`), the record still following this head; `land` then finds the branch behind and has GitHub rebase it, its
checks followed again. `ci` follows, judges and reruns the runs of the one workflow the config's `ci.workflow` names, never
the Mac package's, which nothing waits for and a commit of the base carries beside CI's; and, for a pull request that changes how
a release is made (`release.made`), those of its rehearsal (`release.rehearsal`) with them.

`ci`, run alone, follows GitHub's runs for a story's head, returning within its bound with a run still going reported as still
running; red reads nextest's JUnit report (`scripts/dev test --junit`), and node's for the loop's own tests, so the
loop builds its own changes too; a story declares the contexts it works in (`epic.contexts`, D-010); the criteria
naming a story are those whose text opens with its id.

## How a build session starts and reads

A build session is started by `node loop/loop.mjs start <epic> <story>`, which prints its command line:
`SKIP_PINAX_HOOK=1 claude --model <model> --effort <effort> '/pinax:feat <epic> <story>'` (the variable silences
the installed session hook, whose lines on the owner's own store are never the build's: D-040), at the model and the effort the story's
brief sets the builder: the configured model (Opus) at the builder's effort its
declared risk and size set (`models.builder.effort`: medium at low and medium risk, and at high risk medium for an XS
or S story and high for an M one). Nothing inside a session changes its effort, so
the brief's effort holds only when the session starts at it: a session started at another effort builds at that one,
and the tally counts it so. Every reviewer the loop starts (general, tests, security, design, architecture, docs, closing,
spec) runs at high effort whatever the session's, on its configured model: the agent it runs as
(`.claude/agents/pinax-reader.md`, the retro's proposer's too, which runs at high as well) sets it, the brief's line names it, and `review run` keeps the reviewer's requests
by model and effort (`ran`) and says when it ran off it. `start` refuses a story the brief would, and writes nothing; the session briefs the story itself.

`drive/start <epic> <story>` first makes the build's worktree, `<work>/<story in lower case>`, at `origin/main` (D-066):
the scripts make and remove a build's worktree, never an agent by hand. It starts as a copy of `main`: its `target/`, its
`web/node_modules` and `web/dist`, their blocks shared on a file system that can (`cp --reflink=always`), each source with
the time it has in `main`, by which cargo tells what changed, all by `loop/copy-main`, and `.claude/settings.local.json`. A source that holds
`env!("CARGO_MANIFEST_DIR")` alone is made newer, so it compiles again and finds the copy's own files. Where there is no
such copy to take, `scripts/dev compile` starts there at once, beside the session, its output in the worktree's
`tmp/compile.log`.

What is built is a list the specs hold. `drive/build <story>…` writes the day a person said to build each story into the
`specs` checkout (`- **Build**: <day>`, at the end of the story's section), and `drive/start` refuses an open story that
has none on `origin/main`; a paused one is taken up again all the same. `drive/next` prints the list from the specs on
`origin/main` (`scripts/dev epic stories`) and this machine's worktrees, with no agent: the stories building, those to
build that are ready (the day said first, then as the specs hold them), those that wait and for what (a dependency, an
open decision, a problem of its epic, a pause, a worktree that stayed), the open ones no person said to build, the
`person` criteria of landed stories still owed, and the machine's load beside its cores. The epic reader is compiled in a folder of its own (`target/epic`), so a look
never waits for the compile of `main`, nor that for a look. A criterion is owed from the
landing of a story that has its day to be built until `drive/checked <story> <criterion> "<what came of it>"` writes the
day it was looked at (`- **Checked**:`; it and `drive/build` write today, or the day `--on <YYYY-MM-DD>` gives); one of a story landed before there were such days is owed once
`drive/checked --owed <story> <criterion>…` names it (`- **Owed**:`).

`drive/start` says a build started once the session's transcript holds its first message, and ends 1 when two minutes
bring none. It then goes on as `drive/watch`, in the same process, so one command run in the background starts a build
and ends when it did.

`main` stays compiled by `drive/compile-main`, which `drive/watch` and `drive/spec-land` run after each landing: it brings
`<work>/main` to `origin/main`, empties its `target/` past 30 GB but for the epic reader, runs `scripts/dev compile` there and leaves the commit in
`target/compiled-at`. One runs at a time, and a copy is taken only while none does (a lock in the clone's `pinax-loop/`).
A `main` that holds changes or commits of its own is left as it is, and it says so.

`drive/remove <story>` closes the session, keeps `tmp/loop/<story>/` in the clone's `pinax-loop/builds/`, and removes the
worktree, only when the story landed, its report is on `loop-records`, the worktree holds no change and no commit
`origin/main` has not, and its session is not at work; else it says why it stays. `drive/watch` runs it once the build ended. `--abandon` removes one all
the same, after printing what goes with it. With it or without, a worktree stays while `hc` does not say whether its
session runs. It never removes a worktree `drive/start` did not make, which it knows by
the file that one leaves in git's folder for the worktree (`pinax-build`).

`drive/pulse` is the driver's look at everything that builds, every 20 minutes while something does: for each worktree
`drive/start` made whose session is live, the session's state and how long it has run (herdr's), how full its context is
(its last request's tokens in its transcript, which `drive/start` names by the session id it gives, against the config's
`models.window`), its last four steps (`events.jsonl`) and what it changed since it left `origin/main`; then the builds
paused or whose worktree stayed, the open pull requests with their checks, the last run of the `ci` workflow on `main`, and how
the last run on `main` ended of each workflow nothing waits for (the config's `ci.afterMerge`), which commit a release was last rehearsed at, how that ended (passed, failed, or no machine found) and what of a release changed since (`loop/rehearsed.mjs`, D-077), `drive/next`'s list, shortened, and last who has each turn of the full checks (a program of
another project is said to be one, unnamed), who waits for one, and the machine's load.
`drive/watch` ends with the same line of `main`'s, after the report's line and what is due, which it takes from `health`.

`drive/pause <story>` closes a build's session without losing what it knows: it asks the session to let a running review
end, commit its finished tests, write `tmp/loop/<story>/paused.md` and stop, and closes it only once those notes are
written, no review runs (each `review run` notes itself in a `reviewing-<pid>.json` of its own while it does), and the session is idle. It then
reports what that session spent as a build that stopped is (`report --status stopped`), since the report of the session that
goes on counts its own alone, sets it aside in the worktree as `report-paused.json` (the loop takes a `report.json` newer
than the brief for the build's end), names what is left uncommitted, and gives up after an hour, or the minutes given, leaving the session as it is. A story is paused
by its `paused.md`, until a session opened since answers. `drive/start` of such a story makes no worktree: it starts a session in the one there, at the model and
effort of its brief, copies the notes to `resumed.md`, and tells the session to read them, rebase onto `origin/main` and go on
from `next`. The build is paused until that session answers, as its transcript tells, however late, though `paused.md` stays; one that
never does leaves it paused, and a later pause waits for notes newer than its asking.

`drive/spec-land` waits as long as a story's pull request is open (or the minutes it is given, then ends), saying which
when that changes, then takes a committed change to the specs to `main` by asking `next` what is due and running it, until it
is merged, so a reviewer that is due is started by it and a commit made meanwhile is gated and read. What only the driver
can do (a finding, a conflict) ends it, saying which and how to go on.

`drive/start` opens that session in a herdr terminal as the drive skill says: inside the flake's dev shell
(`nix develop … -c claude …`), because the terminal's login shell holds none of the dev shell's tools and every command
the skills write (`node .claude/skills/pinax/loop/loop.mjs …`, `scripts/dev …`) needs them; with remote control on from
its start (`--remote-control`); and with `--settings` holding only the keys the owner's own settings hold (a key it lacks
is left out, because Claude Code refuses a null where it expects a boolean), their plugins turned off and their hooks
never passed, the session loading the project's and the checkout's local settings alone (`--setting-sources project,local`).
The keys it hands on are `env`, `attribution`, `skipAutoPermissionPrompt`, `alwaysThinkingEnabled`, `idleCompaction`,
`modelSettings` and `statusLine`; any other key the owner holds (a theme, say) stays theirs.

A commit's `Story:` line is a trailer only where git reads it as one: in the commit's last paragraph, beside the
attribution lines (`git commit --trailer "Story: <id>" --trailer "Co-Authored-By: …"`, never a `-m` paragraph of its
own ahead of them). A commit whose `Story:` line sits elsewhere names no story, and every command that finds none for the
branch (`red`, `next`, `gate`, `review`, `report`) says which commit holds the line and how to move it.

How the builder prepares and builds is its own (D-024, D-028). The brief prints the story's section;
nothing in the brief, the skill or the story says how to build: which files to read, which seams, crates,
libraries or tools to use, which tests to port. Quality comes from what judges the change instead: the architecture's
deterministic checks (archcheck, the generated clippy files), the criteria and red's proof that a test named for each
failed, the tests reviewer while the code is written, and the reviewers after it. A story that changes the loop (its epic one of
the loop's own files) is given the loop's map, `loop/map.md`, which `loop/map.mjs` generates from the code: each file,
what it does and its exported functions with their lines, named stale when the code has moved on (D-034, reversing
D-024 for those stories). No computed reading list and no scout agent
exists; the report counts a `scout` role in an older build by its description. Claude Code's own limits bound what a
read returns (Read caps it, and a long shell output is saved to a file with a preview); the loop adds no hook or
setting of its own (D-024).

## What makes a story one or two

One purpose is one story. The outcomes that serve it, or that share the files or contexts they change, are built
together: every split pays a build's fixed cost again (a brief, the tests, the reviews, the full checks, CI). A story is
split only when one reviewer could not hold it all, or when a part of it must wait for something else, and then into
thinner outcomes, never by layer. What is wrong is fixed forward.

## Each step

What each step of the feat skill does, as its script runs it. `next` names the step, the reason and the command.

What each step prints: its own summary (a refusal goes to stderr, and prints no more), then, as its last lines, what `next` prints once the step has run (`<story>: <step>: <why>`, then `run: <command>`, and any fixes or note lines) for `brief`, `red`, `gate`, `review run`, `review answer`, `ready`, `push`, `ci`, `land` and `report`; a step whose verdict is against the change ends with it too. Every command the build runs prints what the next step needs and no more: a loop step its summary, a test or the check its result and its failures, with a longer log in a file the builder reads the lines it needs of (its end, a failure), never the whole.

- **Brief**: refuses a story that is not ready (an open decision, a dependency not done, a story already done, a story
  `origin/main`'s epic does not hold or whose risk it does not declare with a reason). Otherwise it prints, and keeps in
  its record, the story, the criteria naming it, its done check's commands, the size and the risk the story declares
  with their reasons as the epic reader gives them at `origin/main` (D-007), the risk never below what its diff already
  triggers or a spec's own `Risk: high.` (no list of paths predicts a trigger or calls a reviewer before the code: the
  diff's paths do, D-010), the contexts its Contexts line declares, the models (the builder's, at its risk's and
  size's effort, and each reviewer's), the approved pictures its Design field names with the guide, to look at before any code, or why it has none (D-047),
  and the story's own section of its epic. It refuses a story declared below high whose Contexts name
  a context whose crate a high row of the risk table holds whole, held by the base or not, and a story declared low whose
  Contexts name a context whose crate the base does not hold: creating the crate generates files the risk table raises. An M story's
  size declared with no reason is a gap it names; an XS or S needs none. A flag (a done check long enough to prescribe
  its proofs, or one that runs more than the black-box tests and `scripts/dev check`) never stops the build.
- **Tests**: the story opens with commits that hold test paths alone (the config's `testPaths`). A refactor's tests,
  when it adds any, pin what it keeps and pass on the code as it is; with none to add, its first commit is its code.
- **Red**: runs the tests the tests commits hold once, through `scripts/dev test --junit`, and reads its JUnit report
  (nextest's, and node's for the loop's own tests): red when at least one test failed on an assertion (Rust: it built,
  ran and panicked; the loop's tests: an AssertionError), none errored, none failed while it was set up (the harness's
  own panics the config's `red.setup` names, each named in red's output), and each `test` criterion naming the story has
  a test named for it (`ac<n>_…`, its label a word of the test's own name, any case) among those that failed on an
  assertion (D-028): a criterion none proves is named, and the run is not red. Tests that do not build are not red. Red
  proves the last of the tests-only commits the story opens with. A story that reshapes the tests alone has no red; a
  refactor whose tests all pass on the code as it is has none either (red says so, exit 0), one whose tests commit holds
  a failing test is red as any story, and one with no tests commit skips red.
- **Tests review**: every story with a red (D-028) has a reviewer read its tests commits while the code is written (D-069), on Opus,
  whatever its risk: each criterion proven by a test that failed for the right reason, a wrong implementation that
  would pass named, the published language asserted and nothing behind it, the glossary's cases that the
  criteria reach and no test covers, and the text against the glossary. Its brief gives each criterion with the tests
  named for it that failed at red, the tests already passing by name, and the glossary. Run it in the background: `next` names `build` meanwhile,
  and the gate. Its findings are answered before the change is gated and sent; a rejected critical or high one stops for the
  owner. A fix is a tests-only commit, answered `--fixed`. One made before the first code commit is proved red again. One made
  after it, for a critical or high finding, is proved on the tree red was proved on, in a worktree of its own that holds
  none of the code (`red-fix-<commit>.json`), and the gate refuses until it is. `send` waits for a read that still goes on.
- **Build**: the builder runs the tests of its own story, and leaves the others to the check and to CI. A test found wrong once
  the code has begun is corrected in a commit made after the first commit of code: it keeps the proof there is, and the
  gate lists it for the reviewer, who judges the correction. That is what is given up: it is not proved again, so a correction that makes a test
  prove less is caught by the reviewer or not at all. A new test, for a criterion not yet proved, is still seen failing first.
- **Gate**: it first asks `origin` where `main` is. When HEAD does not hold its tip, and is not sent yet or has fixes to
  send, it runs nothing, says that `main` moved, names `git rebase origin/main` and exits 1, and `next` says the same in
  place of the gate; the report counts no gate for it. A change that has passed and only waits to land is not refused, and with no answer from
  `origin` the gate runs and says that `main` was not asked. The push still refuses what moved while the gate ran. Then,
  on a clean tree, one quick check (D-069): formatting, clippy, the build, every test of the workspace that opens no
  browser and the conformance checks (`scripts/dev check --no-browser`), then, by name, the done check's own tests, the test
  files the story adds or changes, each crate whose changed source holds unit tests, and the tests that failed last, at the
  last gate or in CI. The check of a change that has something to build or test (any but one of documents, of the loop's own files,
  or of both and no other) first takes a turn on the machine (`loop/turns.mjs`): while every turn is held the gate says so and waits, and after
  `turns.wait` seconds it ends, 2, saying that none was free and that it is asked again, with no record and counted as no
  gate. The turn is given back when the check ends, or the gate however it ends; the tests run by name after the check, red,
  the builder's own tests and the repeated runs of the browser's tests take none. No gate runs a whole suite: a done check's `scripts/dev check` and a folder of the loop's tests are left
  to CI (`left` in its record), whose run on the exact head proves them, and a change of what the loop's tests read is told that their suite was left out. A test file a done check names that HEAD does not
  hold, or of which no test ran, fails the gate. A failing gate names each check, each phase and
  each test that failed, a conformance check's own line beside the test whose output holds it. What each such test said past the
  first lines the gate names it with, and what it printed, 16,000 characters of each at most, its beginning and its end, is added to
  `failed-tests.txt` in the story's records, which no later gate takes away and nothing shared is made from. A gate asked for before the story's tests are committed refuses, 2.
  The formatter must change nothing, the size is measured (one number, the lines of code and of tests
  together, the loop's own included; no line count refuses or flags a story), the story must be marked done in its
  epic, no decision record it adds may take a number `origin/main` already holds in another file, which is said before
  anything runs, every test path
  changed since the red commit is listed (a fixture and the harness named as such), and each dependency the change adds
  is listed (the lock file's packages from outside the workspace whose name the base holds none of, the config's
  `dependencies.lock`, and the npm packages the web app's manifest names, the others its lock gains counted,
  `dependencies.npm`; D-028), a fact the general reviewer judges. A change to the specs alone may give no epic, one it
  does not touch included, a problem the epic reader does not have with the base (`scripts/dev epic problems`, at HEAD
  and at the base the change left): each is refused by its epic and its words before any review, a problem already on
  the base is named and refuses nothing, by the reader's `key` for each, which stays while a problem's words list what
  changes elsewhere, and a reader that gives no list refuses. A refactor may not edit or delete a black-box test or
  a golden it did not add, judged on the net change from the base; a test file it only adds lines to is named for the
  reviewer. A tests commit made after red's last proof and before the first code commit is refused until red proves it, whatever
  was committed over it. A rebase that leaves the change as it was (the
  same patch-id) keeps its red proof and its reviews, and asks only for the gate again; a commit's patch is taken from
  where it left `main`'s line, and the commits a push squashed stay on the base they were built on, so after a rebase
  of the squash onto a `main` that moved, red's proof is still of the tests commit against the code as it stood before
  the build, and `main`'s newer commits never come into it. A tests commit may hold, beside
  its tests, the manifests that add only what the tests use: the lock file keeping every package it held, the root
  manifest adding `[workspace.dependencies]` entries only test manifests name.
- **Review**: one round, each reviewer once, on the whole change (D-062): general always, which re-rates the size and the risk from the code, each with a reason (a review without
  it is not recorded), and names each thing the change adds of our own for a job a tool, a library or a feature of one
  does, with that tool and why it was not taken, a decision record saying it or not, or that there is none (`own`; a
  review without it is not recorded, and the report lists them, `review.own`), and is asked whether a page of the site now says something untrue; docs when the change touches the docs; security when the risk is high: beside the general one
  when it is high before any re-rating (declared so, by the diff's paths or by the spec's own word), after it when its
  re-rating alone makes it high, its brief giving which as the reason it reads; architecture, on Opus, when the change touches the declaration,
  its check or a decision record. Each brief is the script's, from the story, the criteria and the facts, never the
  builder's notes, and prints nothing of the change: it says the change is the branch against `origin/main`, which its reader
  reads with git. It names commits only where the branch does not tell them: to the tests reviewer, the tests commits red
  proved; and to one that reads what came after an earlier read, the closing reviewer among them, those commits. One a rebase changed is
  named with the commit it was and the base's commits to the same files. The script finds them, from red's record and from the
  commits each review keeps (the commit it read at and those it read), and no argument names one. `review run` is the one command
  a review takes (D-035): it briefs the reviewers `next` names (or the kinds given), starts each side by side as
  `claude -p 'Read <brief> and do what it says.' --agent pinax-reader --model <its role's> --effort <its agent's>`, its
  tools those the agent's `tools:` line names, StructuredOutput aside (Bash, Read, Grep, Glob, given as `--tools`; the
  agent's line also names StructuredOutput, the tool a run with a schema answers by, which an `--agent` run is held to),
  what it may run without asking allowed by rule and the rest refused (`--allowedTools` and `--permission-mode
  dontAsk`: Read, Grep, Glob, and the shell only in commands that read, `lib.mjs`'s `READER_SHELL`; `--disallowedTools`
  refusing what writes whatever its first words, `READER_DENIED`), the agent's definition the base's, given whole
  (`--agents`), and none of the checkout's settings loaded (`--setting-sources ''`), its answer held to
  the JSON Schema `lib.mjs` generates from what an answer is held to (`--json-schema`: the severities, and the general
  reviewer's re-rating and what it names of our own), its session named (`--session-id`) so its transcript is found, the builder's session variables
  removed, the installed session hook silenced and its cache written for five minutes (`FORCE_PROMPT_CACHING_5M`, every
  variable that asks for another life taken out; the builder's session keeps its own); and records each from its structured output, numbering the findings (R1, R2, …),
  with its session, transcript and cost (dollars, turns, tokens), which the report counts under its role, every run's,
  a failed one's too, kept in the story's `reader-runs.jsonl`. A run that fails, ends without valid output or gives an
  answer the loop refuses (no findings block, a finding with no title or a severity outside the four, a design finding that
  names no picture drawn, a general review without its re-rating or what it names of our own) is started again once; twice, both reasons are printed and nothing of it is
  recorded, and `next` names it again. The builder runs it in the background when it may outlast the foreground's limit,
  its turn ending until it finishes. A passing gate writes the briefs of the reviewers then due and names each (`the
  <kind> reviewer's brief: …`); a brief the script already wrote with the same words stands as it was when `review run`
  asks for it. An answer is recorded by the run that started its reviewer alone (D-087).
- **Design review** (D-047): due on a change to what the browser draws (the web app's source but its generated types) or to
  the words it is given (the config's `design.paths`, and the files the declaration publishes for the contexts of
  `design.published`, less `design.except`), and on no other, on Opus, beside the general reviewer. `review run`
  first draws the app's screens with `scripts/dev draw`: at the change in the checkout, at the base in a clone the loop
  keeps in `tmp/base`. That clone starts as a copy of the compiled `main`, made by the script that makes a worktree's
  (`loop/copy-main`); where it can make none, the first build is from nothing and takes minutes. Later ones build what
  changed. The step says which it was and why, and how long each drawing took (`send-design.log` in the records). A drawing that fails ends the run with its
  reason, exit 1, no reviewer started and the review still due. The brief lists the pictures, those that differ from the
  base's first, and points at the guide, its checklist and the pictures the story was approved by, or says there are none
  and the base's are what it judges against. Each finding names the picture it is seen in, or is not recorded; it is
  answered as any other. After a fix that changes what is drawn, the screens are drawn again for the closing
  reviewer, beside those the design reviewer saw, and its brief tells it to look. The gate, which draws nothing, writes no brief for a reviewer that needs
  pictures and says so. The pictures stay in the story's records (`pictures/<commit>/`), never published: the report
  keeps their names and how many (`pictures`), and the reviewer's cost is its role's.
- **Closing review** (D-062): once every finding of the round is answered, one read-only reviewer on Sonnet reads the
  commits no reviewer of the round read, against the findings and their answers, together with the builder's own trail
  against the records: what it said, the commands it ran and how each ended, and the files it wrote, from the
  transcripts of every session that briefed the story, since its first brief (the script writes it into the brief,
  bounded by the config's `trail`, its latest entries kept), with the gate's record and the tests changed since
  red. In the trail it looks for verification claimed but never run, a test changed after red that weakens what red
  proved, an answer whose fix does not do what the answer says, and a check skipped or weakened. Where the commits touch
  what the architecture reviewer guards, its brief asks that too, as it asks what the docs or the security reviewer
  would when the round had none. A commit that changes the declaration itself, made after the architecture reviewer last
  read it or in a change whose round had none, is that reviewer's first, on it alone, whatever it answers: the closing one is refused until it has read, and
  so it is after the closing read too. What a rebase made of a commit it read is the closing reviewer's. What is left of an
  earlier finding answered as fixed it reports with that finding's id and at its severity, lower only with why what is left matters less.
  After it, who reads a commit:

  | A commit made after the closing read | Read by |
  |---|---|
  | the fix of a critical, high or medium finding of its own, whatever low one it fixes beside it | the closing reviewer, on it alone |
  | code or tests that answer none of its findings (a check that failed, a red CI run) | the closing reviewer, on it alone |
  | what a rebase made of a commit whose patch it changed, by itself or by a conflict settled by hand (D-069) | the closing reviewer, on it alone, against both sides |
  | the fix of its low findings alone, or a change of documents alone that fixes none above low | nobody |
  | either of those, touching the declaration's check or a decision record | the architecture reviewer, on it alone |
  | any commit that changes the declaration | the architecture reviewer, on it alone, before the closing reviewer when that one is due too |

  A low finding of its own is noted: it asks for no answer, holds nothing, and is in the report, in the pull request's text
  and in the next retro's brief. Beside a medium or higher one of the same read it may be fixed in that round, and answered.

  Each review keeps the commits its brief was made of, so a rebase that leaves them as they were calls nobody. A commit a
  rebase changed is known by its author, its author's date and its subject, and by HEAD's own log, where one amended by hand is another commit: it keeps its red, its tests review and the
  answers that name it, and before the closing read it is one more thing that read is given.
- **Fix**: an answer keeps its fix's commit and patch-id: after a rebase, `next` and the briefs name each fix by the
  commit that holds it now, one whose patch the rebase changed too, and an answer whose commit the branch holds no
  such way is stale (`next` asks it again). A critical or high finding of the tests reviewer is answered by the
  commit that corrects the test, the last where there are several, which red proves again. The fixes of the round are read once, by the closing reviewer. A change to the specs alone has no
  closing reviewer. Its spec reviewer reads it again whole after the fix of a critical or high finding, settled by a
  spec review made after the last commit that fixed one; and, on those commits alone, with the stories they touch, when
  a commit made since its last brief answers no finding, adds or removes a story, or changes a story none of the
  findings it answers is about: nothing lands until it ran, and one run serves both when both are
  due. Its architecture reviewer is called again by a fix of a medium or higher finding, whoever made it, a commit that
  answers no finding and any change to the declaration, never by a commit that answers low findings and no other, whose
  paths `next` and `ready` name.
- **Send** (D-069): the one command from a passed gate to `main`. It pushes HEAD when the pull request does not hold it,
  starts each reviewer the change calls as a `review run <kind>` of its own beside CI (`send-<kind>.log` keeps what each prints), and `mac-paths` when
  the done check names `--nix`: what CI does not run of it, kept by the head's tree. Beside them too, `repeat`: each test of the browser (by its file, `browserFiles`, which `scripts/dev check --no-browser` reads too) the story adds or changes, told by its own words
  against the base's, run `repeat.times` over by `scripts/dev test --repeat` in the checkout, which stays as it is until it ends. One that fails once is in the list,
  with how often it failed; what they said is kept in `repeats.json`, one that passed them all and is as it was is not run again, and the report says how long it took. The design reviewer alone waits for the
  screens to be drawn. It says each result once, as it comes: a failed job with its failed tests before its run ends, a
  reviewer with its findings. It ends with one list to answer (exit 1) once every reviewer it called has answered and a
  finding is open, saying that CI still runs and listing the jobs that failed so far; with none open it goes on until CI has
  answered and the closing reviewer has read, then lands the change and writes its report, by the loop as the merge left
  it on `main`. A report that could not be written undoes no landing: `send` says why, `next` names `report`, and `send` run again writes it. Before it pushes fixes over a head whose run gave no
  verdict, it looks at that run once: a failed job not said yet (`said.json` keeps those that were), whose tests the gate at
  HEAD did not run, by name or in its quick check, is said and nothing is pushed (exit 1); run again, it pushes, as `drive/spec-land` run again does. `mac-paths` still
  going on the older head is left to end, the new head's running apart from it. The push ends
  a run still going, which is no red run and no round. The closing reviewer starts beside the fixes' run and waits for none:
  its brief gives what CI's first run had measured when the fixes replaced it (`ci-first.json`). Only where nothing was fixed
  does its first read wait for that run's end, and never for a release's rehearsal beside it. At its bound it names what has not answered (exit 0); a reviewer
  it started goes on, and `send` again takes the round up, starting none twice. Run it in the background. Each head sent is a
  round, kept in `rounds.json` with what caused it.
- **Ready**: says whether anything but the checks is owed before HEAD may land: its gate passed, every read made, every finding
  answered but those noted, and judged by `origin/main`'s loop, not the branch's own. `land` asks it itself.
- **Push**: only a HEAD whose gate passed and only when `origin/main`'s tip is under it; when it is not, `next` names the
rebase, then the gate. It keeps the story's commits
  under `refs/pinax/landed/<id>`, then squashes them into one commit on that tip (`git reset --soft`, then `git commit`:
  signed when `commit.gpgsign` is true, the hooks run; a commit that fails ends the push with its message and HEAD back
  where it was, never an unsigned commit in its place), pushes it to `story/<id>` and opens the pull request into
  `main`. The pull request is a draft until it lands. HEAD is then the squash, the tree the gate read. The pull request and the squashed commit
  have the story's own title as a Conventional Commit (`feat(<scope>): <the story's title>`; `fix`, `refactor`, `docs`
  or `test` by what the story is, `fix` when a commit of it is one and none is `feat`; `build` in place of `feat` or `fix` when it changes nothing a release holds, so that it
  raises no version, a manifest, a lock file or the flake counting only with a note for who uses Pinax, nor when its notes are all `internal` (the config's
  `release`, D-077); `!` when a commit of it is marked so; its scope what most of the files it changes are under, by what its code commits name, or, where a commit names the type again, `loop` for one of the loop's paths and its folder for any other, the epics and the notes counted nowhere; a change to the specs alone titled by
  its first commit) and a body that says what was done: the story's outcome and its criteria, what changed by area (its
  commits grouped by scope), the reviews' findings and their answers, its size and risk, and its own commits last, each with its body without its trailers; the
  squashed commit's trailers follow (`Story:` and each `Fixes-story:` once). A later push squashes it again and
  replaces `story/<id>` with a lease on the head the loop last pushed, keeping the commit the branch holds when it is
  the same one; a head GitHub's own rebase made of it (one commit, the pushed squash's patch, on a commit `main` holds),
  which no record of the loop's may have seen, is replaced as that head is, and any other head on the branch refuses
  the lease.
- **CI**: one look at the pull request's checks, CI's run for its head and the rehearsal of a release where the change has one, each time `send` asks; run alone it
  follows them for `ci.timeout` at most. A job that ended before a step of ours ran is rerun once, and the second time `send` ends and says so (`ci`, below). A run read as red is
  looked at again by the next `send`, since a person may have asked for it again. A test that failed and then passed on the same code, here or in a gate,
  is kept (`now-and-then.json`) for the report, the tally and the retro; nothing runs it again by itself. A red run whose failing jobs failed the
  same way at the head it was stacked on, another story's, is that run's.
- **Land**: refuses while anything is owed or CI has not passed on the exact head; then takes the pull request out of draft and
  merges it with a merge commit, its subject `Merge #<n>: <the story's title without its type
  and scope>`, no Conventional Commit, so that the next release's pull request lists the story once, by its own commit (D-077), its body a short
  description (the outcome and what changed by area) and the story's trailers, so `git log --first-parent main` says
  what each story did; then resets the checkout to `origin/main`. A branch behind `main` is rebased by GitHub
  (`gh pr update-branch --rebase`) and its checks followed again; GitHub takes the update before it has made the
  rebase, so `land` waits for the head GitHub reports to change (the config's `ci.update` seconds at most, looking every
  `ci.poll`), records the new head as the pushed one, which `send` follows; when none shows in time it says so and
  `send` again follows the head GitHub shows by then (only its rebase of the pushed head: a head pushed there by
  other hands is refused, as `ci` refuses it), with no rebase here. A change to the specs alone that GitHub rebased has the
  epic reader's problems asked of its new head before the merge, against the base it now sits on: one the two together
  make (a story id each adds) is refused, named, and goes back to be mended here. GitHub cannot sign its commit, so when commits are
  signed here `land` signs it again (its tree, parent, message and dates kept) and sends it in its place with a lease;
  a rebase GitHub refuses (a conflict), or a signature that fails, is the builder's: `land` names the local path (rebase
  here, gate again, and send). `main` allows merge commits alone; GitHub's update by rebase is its own operation, not
  one of the repository's merge methods (D-030), and a refusal of it takes the same local path.
- **Report**: `send` writes a landed one; it is run by hand for a build that stopped, or one merged outside the loop. `landed` is refused until the pull request has merged. A pull request merged outside the loop (on
  GitHub, by hand: its pushed head, or GitHub's rebase of it, brought onto `main` by a merge commit) has landed as well
  once CI passed on the head that merged: `next` names `ci` for that head, then the report, which names how it landed
  (`pull_request.merged_by`: `the loop` or `outside the loop`); a landed story is reported landed whatever status is
  given, so one merged by hand never stays "stopped". A landed report runs the measures of the loop it runs as, the
  landed one (a report fetches `main` before it takes its copy), once over its own build's report (`measures`: the
  loop's commit and each measure's lines), so a story that adds a measure shows it on its own build. It reads the session's records and its
  reviewers', and prints one line: dollars, tokens, minutes, agents, gates, the loop's own faults and what the closing read cost and raised (each read of each
  reviewer with its dollars and severities in `review.reads`), then what caused each round after the second (`rounds`), a line for each thing of our own the general reviewer named or one saying there is none, a line for each finding noted (`review.noted`), what the runs of the browser's tests said and took (`repeated`), a line for each test that failed and then passed on the same code (`now_and_then`), and what became of its push ("Where the records are"); `health`
  compares the recent runs with the baseline and says when a retro is due, which the session that started the build
  runs (`/pinax:retro`). The report keeps the minutes in which nothing but CI ran apart from the build's own (`usage.ci_wait_minutes`
  and `usage.build_minutes`), where its own went (`usage.step_minutes`, printed under the report's line: red, the waits for a turn, each gate without its wait, each round of reviews, the reviewers that
  read at once, with the one that took longest, and the builder's own work, which is all the rest; what ran at once is counted once, a reviewer's under the red or the gate it ran beside
  and the builder's under any step it ran beside, so they add up to the build's own, and they are durations, never a time: D-037), what the builder's reads cost to carry (`carry`: each tool result's tokens times the
  requests that carried it, priced, by tool and by the loop step it ran in), each compaction of its context
  (`compactions`: when, in which step, the context before and after, the requests and findings after it),
  and the builder's own requests by loop step (`steps`: each step's requests, its dollars by kind of token, its mean context
  and the findings answered in it).

## Each step in a file of its own

Each step of a build is in a file of its own in `loop/`, named for it, and `loop/map.md`, generated from the code, says what each file does.
`start` is in `brief.mjs`; `next` is in `review-state.mjs`, since the one next step is what the change still owes, and `ready` in `push.mjs`. Pieces the gate,
the push, CI and the landing share are apart from them, in `pull-request.mjs`, `epic-problems.mjs` and `test-reports.mjs`, but for two:
`land` takes the pull request's text from `push.mjs` (`describe`), and `ci` what a job compiled from `gate.mjs` (`phasesOf`).
`config.json`'s `guarantees` say which files enforce each guarantee.

## The steps run as origin/main has them

Every step takes the loop's folder from `origin/main` into `tmp/loop/loop/<commit>/` and runs that copy,
so a change that edits the loop is never graded by its own edit. A copy taken before is run again when each of its files
hashes to the blob `origin/main` holds and it holds no other, and node's compile cache (`tmp/loop/loop/.compiled/`)
keeps the copy's modules compiled (D-036). Each git question a step asks is answered once between two of its writes
(any program but a git command that only reads, gh and the launcher's epic reader, tests, full check and drawing is a write: its cargo, the formatter, rewrites the tree). `PINAX_LOOP=branch` runs the
checkout's own copy instead, for the change that first brings a loop to `main`, and in the loop's own tests; the records
then name the source `branch`, and `ready` and `land` refuse that once `main` has a loop that the branch's differs from.

## config.json

Everything that is Pinax's own is in `loop/config.json`:

- `testSteps`: the most bytes a file of the tests' folder holds (`file`), which `scripts/check.d/loop` holds at a gate as in CI.
- `base`, `launcher`, `records`, `recordsBranch`, `epics`, `proposals`, `home`: where things are; `commands`: the launcher's fmt,
  check, test and draw argument lists (`scripts/dev check` stops at its first failure itself, so the gate runs no fast
  checks of its own) and, in `nix`, the flag that adds the flake's checks to the check (and, after them,
  `scripts/mac-paths`, which asks Nix what gives the Mac package another store path).
- `commands.quick`: the flag that leaves out of the check each test that opens a browser, for every gate; `commands.macPaths`:
  what of `--nix` CI does not run, for `send`.
- `doneCommand`: the form of a done check's command the gate runs (a code span joined by `&&` gives each command).
  The gate runs by name the paths of each `scripts/dev test <paths>` that are test files or crates; every other command names
  a whole suite, CI's to run.
- `design`: what calls the design reviewer (`paths`, and the published files the declaration lists for the contexts in
  `published`, less `except`), the `guide` and the heading of its `checklist`, the
  folder the pictures are drawn into before the records take them (`drawn`) and the clone the base is drawn in (`base`).
- `docsPaths`, `docsSkip`, `specPaths`: what calls for the docs reviewer, and what a change to the specs alone may
  touch.
- `testPaths`: what a tests commit may hold, and every path the gate lists when it changed after red;
  `testsChanged`: how the gate names a fixture and the harness among them (the black-box tests' `tests/src/` and the
  loop tests' `harness.mjs` and `harness-ci.mjs`); `checkReports`: the arguments that ask `scripts/dev check` for the
  JUnit reports of the tests it runs, and the folder they go to, where the gate names a failure from; `red`: the test files red runs, how it asks for the JUnit report
  (`junit`, `report`), the exit statuses that say the tests did not build (`buildFailed`: a verdict, not red), and
  what counts as a failure on an assertion (`assertion`), and what a failure raised while a test was being set up
  looks like (`setup`: what was being set up, its sandbox, git identity, GnuPG home, the binary or the test's world,
  and the harness's panic text; such a failure is named, and the run is not red; the harness's helpers that build a
  world, and a test's own `Run::set_up`, fail with `setting up the test: `).
- `decisions`: the path of a decision record, its first group the number; the gate refuses a record the change adds or
  changes whose number `origin/main`, fetched, holds in another file, naming both, before it runs anything.
- `epic`: how Pinax's epic reader maps onto the loop (`contexts`: the story's field that names the contexts it
  declares, D-010; `criteria`: the pattern of the story ids a criterion opens with). The reader (`scripts/dev epic`,
  `xtask/`) is the one parser of an epic's Markdown: it gives a story's status, its size and its risk each with its
  reason, its done check's commands (each code span split at `&&`), the risk its done check's own `Risk:` sentence
  states, its Refactor field, its Design field (the approved pictures and their day, or why there is none) and the lines of its section, as the tree has them or, with `--at <rev>`, as a commit
  does; the brief asks it at `origin/main` for the declared calls and the done check, the gate at HEAD for the
  status, and neither reads an epic itself. `scripts/dev epic` fetches the workspace's crates first, as `test`,
  `check` and `cargo` do, since the reader runs offline: a cargo home that never fetched them reads epics too.
- `measure`: what the size counts: the lines of code and of tests a story adds, the loop's own scripts and tests
  among them, which the gate and the review brief report as one number. No line count refuses or flags a story: its
  size is what it risks and holds. `specs`: the done check's word cap.
- `trail`: the bytes of the builder's trail the closing reviewer's brief holds, its latest entries kept.
- `blackBox`: what a story's done check may run, its full check (`check`) and the black-box tests (`tests`: the
  harness's, and the loop's own, its black box); the brief flags any other command, a crate's own tests most of all
  (the epics index's "Slicing"). The spec reviewer judges slicing by the same section.
- `risk`, `deletions`: the path table of known risk factors: the floor under a story's risk from the paths its diff
  changes, never a prediction from a list of paths: before the code the risk the story declares is the call (D-007,
  D-010); a row's `paths` a list of globs, or the name of another key whose list it takes (the loop's row reads
  `loopPaths`); a row's `reviewer` the reviewer its paths call whatever the risk, a story's or a specs-only change's
  (`architecture`, on the declaration, its check and the decision records, which as docs raise no risk), and call
  again after the closing read on a commit that touches them, on it alone; a row's `always` the paths of it that call it
  again whatever a commit answers (the declaration): in a story's build before any closing read, in a change to the
  specs alone even in a fix of low findings; `loopPaths`: the loop's own paths, one list
  (its scripts, skills, tests and agent, the dev and check scripts its tests drive, CI's workflow and actions, and the
  docs its tests hold to their words), which the risk table's loop row, `scripts/check.d/loop` and CI's loop jobs read
  (through `loop/touches.mjs`): the loop's tests run, in the check and in CI, only when a change touches the loop's
  paths; `release`: what a release holds, which decides a story's title and whether `scripts/check.d/notes` asks for a
  note, what makes one (`made`: a pull request that changes any of it has a rehearsal, whose workflow takes its paths from here, and `ci` follows it beside CI's run, so the story lands
  only once both passed on its head; its time is none of CI's) and the workflow that rehearses one (D-077); `loopText`: those of them no loop test reads (the loop's epic; a test holds it), so a change that touches no
  other loop path runs none of the loop's tests; `documents`: the files whose change no build, test, flake or loop test reads (the specs' epics, the decision
  records, the architecture notes, the web app's pictures and guide; never the README, which black-box tests read), save any of the loop's paths, which a document never is
  (`lib.mjs` `isDocument`): a change of documents alone runs, in the check and in CI, only the checks that read them,
  and the class holds no file the loop, its tests or the black-box tests read and no path of a context but the documentation's (a test
  holds each); `loopOwn`: the loop's own files (`.claude/`, AGENTS.md, the epics' index, the loop's epic, the
  proposals list and the decision records the loop reads), none of which a Rust phase reads, save any file generated
  from elsewhere (`lib.mjs` `isLoopOwn`): a change of these alone runs, in the check, the loop's tests (but for
  the epic alone, `loopText`) and the checks that read documents and no Rust phase, and in CI no check job's step but prose, and the class never takes a file a
  Rust phase or a test reads (a test holds each); the proposals list is no loop path, so a change of it alone, a
  decision on a proposal, runs prose, archcheck and commits and none of the loop's tests; a change of both kinds, `documents` and
  `loopOwn`, and no other file runs the checks that read either and no Rust phase (`lib.mjs` `classOf`); `long_files`: the most lines of a file of code by its
  paths (`limits`, the first row that holds it), what is no code written by hand (`skip`), and how much one that stands whole has to grow
  to be asked about again (`again`), for the tally and the retro alone (D-086); `refactor`: what a refactor keeps
  (`kept`, a pattern of the black-box tests and the goldens), which the gate
  refuses its change to delete or edit when it did not add them, judged on the net change from the base, save lines
  added to a test file (`grows`, a pattern of those that may gain lines and lose none: a test of the fix the swap
  makes), which it names for the reviewer. The loop keeps no map of the tree of its own: the declaration's contexts and
  their paths are the one map (D-010), and `loopPaths` the loop's files.
- `models`: the builder's model and its effort by risk, an entry by size where the size matters (at high risk), and
  each reviewer's model (the closing one's among them); `prices`: today's dollars per million tokens, dated, with the page they were read from, and the
  earlier tables (`earlier`), each by the day it was read. Every measure in dollars reads today's: a report names the
  table that priced it (`usage.prices`; one that names none, `unmarked`'s), and the tally reads an earlier table's
  dollars of each kind of token again at today's rate over that table's. A model that came after the table was read is
  added to it with the day its rates were read (`read`): a report written before names it (`usage.unpriced`) and is
  priced from its tokens, all its cache writes at the hour's rate, since it keeps one count of them; its dollars by step
  are named as not measured. A report whose agent ran on several models is not priced so, its tokens kept as one count,
  whatever the config prices. Such a build, or one whose models still have no price, is named by health and the tally
  and is in no median of dollars;
  `health`: the baseline of a window, a size and a declared risk (`M medium`), or a size alone for a build that
  declared none, a decision recorded with its date (`at`), the loop commit whose tally computed it (`commit`), the
  builds it was taken from (`builds`) and the prices it was measured at (`prices`; one at an earlier table holds its
  dollars by model and kind, `by_kind`, which health reads at today's rates). A window the config holds no settled baseline for takes the median dollars
  and build minutes of its first `settle` builds once it has them, and is provisional until then, never crossed. A window with fewer than `least` builds among the `last` health looks at is
  printed as too early to say, and never crossed.
  Health names each, and reads a window's dollars against what its builds' measured lines predict (the least-squares
  line of dollars on lines over every counted build). The threshold and the retro's rhythm (`retro`). A settled entry
  names the decision that set it (`decision`), which health prints beside it. The settled windows:
  `M`, settled by the reset of 2026-12-19 of the sizes' baselines;
  `M medium`, settled by the retro's proposal accepted on 2026-12-21: the medians at today's rates of its last ten counted builds that ran at the risk they declared (the declared-medium
  misses the risk floor now refuses left out), in place of its first five builds of the loop's first day;
  `S medium`, settled by the retro's proposal accepted on 2026-12-26 and measured on 2026-12-27: the medians at today's rates of its last eight counted builds.
  `health.speed`: how health judges the test suites' speed (below, "CI and check time"): the `threshold` a measure
  must grow past, against the median of the `last` quiet builds of the same machine in the same power state, in each of
  the last `consecutive` of them, by `least` CPU seconds at least (a share by `share_least`). `health.ci`: CI's
  baseline, recorded with its date as the dollar baselines are (provisional until `settle` warm runs are recorded, then
  the median run wall of the last `last` landed warm runs), the `threshold` a run's wall must pass it by to be flagged,
  and the `ceiling`, the target health prints with the longest job's gap to it and flags nothing by.
- `turns`: the turns full checks take on a machine: one for every `cores` cores, at least one, and the seconds a gate
  waits for one (`wait`, five minutes). Where they are is in the drive skill, "The machine's turns".
- `checkTime`: how far a phase of the full check must grow against the same phase in the base's last gated build for
  the gate to name it: its own CPU past `threshold` times the base's, and by `least` CPU seconds at least.
- `measures`: every measure the report and the tally keep of the loop, each with the decision the owner makes with it
  (`decision`), where it has one the point at which it retires (`retires`: `when`, in words, and `rule`, how the tally
  knows it), and where it came from (`from`). The table is below, in "What the report and the tally measure".
- `costs`: the unit costs of CI and check time the closing reviewer is given (a loop step, a test world, a black-box
  test that starts the binary), each with the platform it was measured on, its date (`at`) and what measured it
  (`from`): a unit measured again keeps its own date.
- `generated`: the files of the loop's paths and beyond that a tool writes from elsewhere (every `clippy.toml` and the
  declaration's table, which archcheck writes): a change of one is no change of the loop, and none is asked about as a long file.
- `retro`: its rhythm (`every`, ten landed builds); the guarantees and the files that enforce each (`guarantees`: red, the gate, review,
  ready and push, ci, land, the done check, the risk floor), which `retro run` and `retro facts` give the
  proposer; the driver's skill and the paths whose changes its part of the brief lists (`driver`); and how often a miss (a declared call re-rated) must repeat before the tally names it (`misses.repeat`).
- `ci`: how many runs a push makes, how long to wait for them to appear, how often to look (`poll`), and the most
  `send`, or `ci` alone, waits (`timeout`, 50 minutes: the builder's cache lives an hour); and how long `land` waits for the
  head GitHub's rebase of a pull request makes to show (`update`, 120 s). What has not answered then is
  named, and `send` again takes it up. Each run's jobs are shown, queued, running or done; a job that ended
  before a step of ours ran, with no runner, given up on or cancelled, is GitHub's failure, so its run is rerun once (`gh run rerun --failed`) and the verdict stays open,
  never "CI failed". `setUp` is the pattern of GitHub's own steps, which are none of ours; `sums` names the jobs that only say whether others passed, whose failure
  beside one of those that failed or never ran is none to answer: those are the jobs of its name up to the comma. Once a story's pushed head is in the base and the base has moved past
  it, `next` says the story landed and points at `drive/next`. The step of a job that names what its
  compile cache restored (`cacheStep`, a pattern whose group is `warm`, `partial` or `cold`); and the jobs that run the
  loop's tests (`loopJob`, a pattern of their names), and those that are there to run tests, the check's shares and the loop's
  (`testJob`, a pattern too; the jobs of `sums` are none, whatever it matches).

## On macOS

Developing Pinax on macOS is supported, its loop included. The loop is tested on Linux alone (D-038), so on macOS it may
fail where Linux does not. An agent that meets such a failure fixes the loop rather than working around it, in a way
that works on both platforms, not in a branch for macOS alone, the loop's tests still passing on Linux.

## CI and check time

CI and check time are measures every change answers to, as its dollars and minutes are: the loop waits for CI before
a build counts as landed, so CI's wall is in every build's minutes, and the whole suites run there alone (D-069).

- The full check writes when each of its phases (formatting, clippy, the build, the tests, the doctests, each
  conformance check) started and ended to `phases.tsv` beside its JUnit reports (`CHECK_TIMES`, `scripts/dev` and
  `scripts/conformance`), with each one's own CPU (the user and system seconds of its processes, from bash's `time`,
  which counts the processes it waited for and so never another build's work) and, for clippy, the build and a share's build of its tests, the
  dependencies and the workspace's crates they compiled; the gate records each phase's wall and own CPU in its record
  (`suite.phases`), with its checkout, whether the build was warm (`suite.warm`: no dependency compiled) and whether
  it compiled the workspace's crates (`suite.rust`), sets each phase against the same phase in the base's last gated
  build measured alike (the latest landed report that keeps them measured warm on this machine in the same power state, whichever worktree made it, its check compiling
  the workspace's crates or none of them as this one did: a loop-only build's clippy is no measure of a product
  build's; clippy and the build, whose CPU scales with the crates they compile, only against the same phase that
  compiled as many, named apart otherwise, `suite.apart`), and names a phase whose own CPU grew past `checkTime`'s
  threshold, so a slow test or a new dependency shows in the build that added it: the gate flags a phase by its own
  CPU, never by its wall, which another build's load stretches. A check measured cold, noisy (a load past the machine's cores as it began or as its tests ended, which raises its CPU too), or on a machine whose power state is not known, is set against nothing, and nothing against it.
- The `ci` step records in `tmp/loop/<story>/ci.json` each run's wall (from its start to its last job's end), each
  job's start, end and wall, and what each check job's compile cache restored, read from its cache, never predicted:
  a step after rust-cache's restore in `ci.yml` runs for warm (an exact hit, its `cache-hit`), partial (a previous
  cache under a new key: the target directory came back without it) or cold (nothing), the others skipped, and the
  step reads which ran (`cacheStep`). A package job reads Cachix, which says nothing of the kind, and is never named
  cold (a nixpkgs bump, its one cold case, shows once in health as a slow run). The report keeps them (`ci.runs`,
  each job's `cache` and `cold`, and `ci.cold`, when any job was), with the dependencies each check job compiled, by its own
  phases (`compiled`: none when the cache held all it needs), and a report with none is read so. It keeps the
  class of the change CI ran on (`ci.class`, `lib.mjs` `classOf` on the net change of the head CI checked, the story
  squashed onto its base: `all`, `loop`, `documents` or, of those two together, `both`), a report with none read as `all`.
- The tally sets beside each build its run's wall, its longest job, each job's wall and the check's wall per phase;
  `health` flags the latest build when its run passes the CI baseline by `health.ci.threshold`, a warm job is past its own median
  (its last `health.ci.last` warm runs) by the same threshold, or a loop share runs longer than every other job (add a
  Linux share, or make the tests cheaper); a job with fewer warm runs than that is set against
  none, and named. A job that ran none of the tests it is there for (`ci.testJob`: a share of the check or of the loop's
  tests, which ends in seconds where the change calls for none), or whose report of them did not reach the record, enters no median and is set against none, so a job of the
  loop's tests is compared with runs that ran them, in health and in the closing reviewer's brief; a job that runs none by its nature (a package, one of `ci.sums`) is judged as any. It prints the `ceiling` once a run as the target, with the longest job's gap to it. A run with a cold job (not a partial one), about 110 s more once, is named, and left out of the
  baseline and the flags. The latest run is set only against runs of its class: its baseline and its jobs' medians
  among them, so a run of the loop's own files alone, whose check jobs end in seconds, is never set against a run of
  every check nor one of those against it; the config's baseline is a run of every check's, so a run of another class
  has none until `settle` warm runs of its class landed. It is set only against runs of as many Linux shares too, by
  its jobs' names: until `settle` warm ones of that number landed there is no baseline, `health` says so and flags no run
  by one, but for the number the config's baseline names (`shares`), which that baseline stands for.
- The test suites' speed is a measure of its own, asked of every retro. The full check first writes
  `machine.json` (`scripts/machine.mjs`, outside the sandbox, which hides the power state): an identity of the
  system, its processor model and core count, its kind (what CI's runners of one label share), its power state (the
  CPU governor and the platform profile, each null where the system says none) and clock. Each phase's line in `phases.tsv` adds the load average at its start and end. `tests.tsv` holds
  each workspace test (nextest runs each through `scripts/nextest-timed`, a wrapper script, which also refuses one in a browser's file that opens none) and each loop test file
  (`scripts/check.d/loop` runs each file in a process of its own under bash's `time`) with its wall and own CPU, the
  processes it started included, and for a loop file the steps its tests ran (the harness notes each in
  `LOOP_TEST_STEPS`). The browsers a run's tests share (`scripts/with-browser`), one for every `cores` cores of
  the machine and at least one (`tests/driver/browser.json`, chosen by the measures D-058 holds), are each started when a test is first given to it and ended
  with the run, however it ends; a test in one starts no program to reach it, and a test that uses what a browser has only once, the clipboard, or that ends its browser,
  asks for one of its own, whose CPU is that test's. The shared ones have one line of their own there, `browser`, with the CPU of all their processes and of their server.
  The gate counts that line in the workspace's suite,
  which stays the suite's cost, and keeps it apart as that suite's `browser`, never a test: no count, critical path or
  ranking holds it, and health names it with its own median and flags its growth as a suite's. A record from before
  the tests shared one misses most of what their browsers spent (nobody waited for the processes that draw), so the
  first builds after it are set against figures that were too low.
  No run gives a browser test its answers late (D-058): a test that hangs on the pace of an answer is met when it fails, on a slower
  machine. A report from when the check made such a run is read as any, the run's time in its job's and its check's.
  The check runs in the same sandbox in CI as here, with the same tools and the flake's fonts (`scripts/dev`'s help): what differs is the machine's
  speed, macOS, which has no such sandbox and draws with its own fonts, and what CI runs without Nix, in no sandbox: the loop's own tests and, for a change of the loop's own files alone, prose.
  The gate keeps the measure of every test it ran in its record, the tests that open no browser (the suites' whole CPU is
  no longer measured at a build), and the report carries the last check's: each suite's test
  count, CPU and critical path (its costliest test, or the loop's costliest file, whose tests run one after another),
  each test's CPU as measured, and its share of its suite's CPU; a check with a load
  past the machine's cores when it began (`machine.json`'s `load`) or when its tests ended (their phase's, in
  `phases.tsv`: a quick check that ran undisturbed does not pass them) is kept and marked `noisy`: its phases, its suites and its
  tests are set against nothing, nothing is set against them, and it raises no flag. A record from when the load at the start alone was asked is
  read by both loads it holds. Seconds compare only on the machine
  that measured them, in the power state it was in, as the same suite's wall moved threefold with load alone: health sets a suite's CPU, its
  critical path and each test's CPU, as measured, only against the median of the same machine in the same power state, a noisy build entering no
  median and raising no flag, and flags only growth past `health.speed`'s threshold in consecutive builds of that
  machine and state. A build whose state is not known is set against none, and health says so: one on a system that says neither (macOS
  among them), and every record from before 2026-12-26, which held none; the CPU such a record measured is still read, for
  the tests each build added and, until a later build runs its suite, the costliest tests. Nothing divides a CPU figure. Counts and shares, which no machine or load changes, it sets across machines. CI's check and loop jobs
  upload their reports and machine as an artifact named for the job; the `ci` step reads each test's wall from it,
  with the runner's kind, and the tally ranks the costliest tests by local CPU, among the builds of the machine and state its suite last ran in, and, apart, by CI's wall on each runner
  kind, and names the tests each build added with their cost. The retro's brief asks for a proposal with its
  arithmetic from this measure, or the measure's reason none is needed, and `retro run` refuses a block that
  answers neither.
- The closing reviewer's brief asks whether the change adds time, by CI's first run of it, as far as that run had come when
  the fixes replaced it: the wall of the tests it adds, in all and the slowest, each job's against its median, and the unit
  costs of `costs`; added time is a finding like any other, answered before a landing. It names the jobs that had not ended
  and asks nothing of them: health sets each run against its baseline once the story lands (D-069). The general reviewer's asks it of what can be read: a dependency, a job or a step.

## declaration.json

The architecture declaration as the loop reads it: `loop/declaration.json`, which `tools/archcheck` derives from
`docs/design/architecture/architecture.toml` (`archcheck --write`) and `scripts/dev check` fails when it is stale, so
the loop keeps no copy of the declaration and no TOML reader of its own (D-005). It holds the glossary's path, every
part of the published language with its words (`parts`), and each context's id, name, crate, paths, ports (each with
the context that defines it) and the parts the context owns, each with its paths.
The epic reader holds a story's Contexts line to its names; the brief names the contexts a story declares, beside its
size, and computes from their crates, ports and published files what the builder reads first; and the gate and the
general reviewer's brief name each file a change touches in a published part while it leaves the glossary unchanged,
a fact for the reviewer, never a refusal (AGENTS.md rule 7, D-010). Like `config.json`, it is read as the loop that
runs has it: `origin/main`'s.

## Where the records are

Each run's report and each retro's entry are on `loop-records` (the config's `recordsBranch`), a branch of `origin` of
their own that shares no history with `main` (D-037): `reports/<story>--<run>.json` and `retros/<when>--<run>.json`, a
file each, the run a hash of the session's id. A clone keeps what it recorded in its shared git directory too (`pinax-loop/reports/`, `pinax-loop/retros.jsonl`),
and a story's own folder, `tmp/loop/<story>/`, keeps the rest (the gates, what their failed tests said, the reviews, the events, the pictures), which is never
shared and is kept in the clone's `pinax-loop/builds/<story>--<when>/` once its worktree goes.

- **Written clean.** The repository is public and a push cannot be taken back, so a record is cleaned as it is written: a
  path under a home directory, a person's name (the git identity's, the machine account's, those the prose check
  refuses, read from the rows of `scripts/check.d/prose` that say `a person's name`: with none it can read, no record is
  written) and a host name are each replaced by a mark (`<home path>`, `<name>`, `<host>`), and the machine and the
  checkout it was measured in are named by identities made with a secret the machine keeps
  (`~/.local/state/pinax-loop/identity`, made at first use; deleted, the machine's later checks are compared with none of
  its earlier ones). A full check is still set only against one of the same machine in the same power state. Of a machine a
  record holds its identity, its operating system and architecture, its core count, its load and the identity of its power
  state (`state`, made with the same secret from the machine and the state, and absent when the system says none),
  which are all the measures need. It never holds the processor's model, the power state (the governor, the platform
  profile) or the clock: the fields are left out, and in a sentence a mark stands in their place (`<processor>`,
  `<power state>`, `<clock>`; `loop/hardware.mjs` says how each is told). The gate's own record, in `tmp/loop/`, keeps
  them as measured.
- **Of the driver, figures alone.** A retro's entry holds the counts, minutes and dollars of its `driver` and nothing else of
  it: no story, no model, no reason why a figure is not known, and no word of the session's or of the proposer's answer.
- **Published without sessions or times.** The copy on the branch holds no session's or agent's id and no time a run, an
  agent, a CI job or a compaction began or ended: only when the record was made (`at`) and its merge landed (`landed_at`),
  which order the runs and say when a retro is due. How long each took stays. The clone's own copy keeps them, since the
  tally finds a session's transcripts by its id and the report leaves out a run nested in another by their times. A report
  whose start nothing tells is counted by no tally and is not published.
- **Pushed** by `report` and by `retro run`, with every record of the clone that still waits. Each is
  read again first: one that still holds any of those, an email address or a key is not pushed, and the step names the
  record and the field, never the value, at each push until it is cleaned by hand in the file it names. A push that
  fails, or an `origin` out of reach, fails no step: the record waits and goes with the next.
- **Fetched** by `tally`, `health` and `retro run` before they count, and by `report` before it pushes. When `origin` cannot be
  reached they count what the clone has and say it may be behind. A brief and a `start` fetch none. A reviewer's brief
  names the context's past stories as last fetched. A retro is due by the builds that landed after the latest retro on
  any machine, each by its merge's time, whenever it was reported.
- **Earlier records**, those a machine wrote before they were shared, are pushed by nothing until a person carries them:
  `loop.mjs records carry` prints what it would publish and writes each record, cleaned and whole, under
  `tmp/loop/carry/`; read them, then run `loop.mjs records carry --push`. Run again, it adds nothing. Run it once in each
  clone.
- **Published records are replaced** by the same command: one already on the branch, whichever machine wrote it, that holds
  what cleaning takes out today is shown with its fields and, with `--push`, replaced by its cleaned copy in a new commit
  on the branch's tip. The branch's history keeps the one before: the branch is never force-pushed by the loop. One that holds an
  email address or a key is named with its field and left as it is for a person, and the command exits 1.

A push to the branch runs no CI and needs no pull request, and `main`'s ruleset says nothing of it.

## What the report and the tally measure

A run's report says what the run is (`kind`: `feat` for a story's build, `specs` for a change to the specs alone, the
line's first word too); a specs-only run counts the session's work from its first edit of a path it changes or its
first commit, whichever came first, never from a shell command that only names the path, nor the retro or the task
before it. An edit made before the last commit to that path in the base the change started from is an earlier change's
and never its start; that base is the parent its first commit was first made on (read from the worktree's reflog, so a
rebase onto another build's landing, a squash or its own merge moves nothing). Each report is also kept in the clone's shared git directory and shared through `origin` ("Where the records
are"), and the tally reads it there as well as in every live worktree, counting a run once, so a build whose worktree is
gone, or that another machine ran, is still tallied. For the builder it records what its reads cost to carry
(`carry`, D-030): each tool result's tokens (the context's growth to the next request, less that request's output,
shared among the calls by their characters), times the requests that carried it until a compaction dropped it or the
run ended, priced as written once to the cache and read by each request after, by tool and by the loop step the call
ran in; each compaction (`compactions`); and every request of its own by the step it ran in (`steps`: the requests,
their dollars by kind of token, their mean context and the findings answered in the step, which the carry's split
leaves out: each request's re-read of its context, its output and its cache writes). The tally sums the carry by tool
and by step over the counted builds, sums the steps by size, naming a build whose report predates them as not
measured, and lists each compacted build with its compactions and the findings recorded after them. The tally, `health` and the
retro's rhythm count landed stories alone, never a stopped run; the runs of a change to the specs alone are listed
apart (`spec_runs`: their dollars and minutes by role, per run and in all), never in health. Four of them were
measured wrongly and cannot be measured again: the config's `specRuns.leftOut` names each with why, and the tally leaves
them out of those figures and lists them (`spec_runs_left_out`), their reports as they were written:
`spec-88f3729d56bc`, `spec-2dc9ff9ef9ee` and `spec-8bda9925a775`, charged from the start of their session, and
`spec-109de865f7c4`, whose span opened at an edit an earlier landed change had made. The tally counts each
role's reads (a file read through `rtk read` among them).

A report counts its own run (`span.mjs`): a feat build from its first brief in the session, a change to the specs
alone from its own first event (its first edit of a path it changes or its first commit), less any other run of the
session nested in it, which the report reads from every report of the session the clone keeps, the shared copies
among them; an agent counts when its first request falls in the span, never by its transcript's first line, which
carries the parent session's start. A landed build's minutes run from its first request to its merge, whenever it is reported. A stretch
longer than an hour in which nothing of the run was going (no request, no command, in the background or not, no step of the loop)
is left out of them, and the report's line and `usage.idle_minutes` say how long it was: a long command is work. A report from before
this was kept has its minutes ended at its merge as the tally and `health` read it, and such stretches left out where its
transcripts are on this machine; one longer than an hour whose transcripts are not is named. The report records its span (`span`, with the runs nested in it), and a later
report of a run never starts later. The tally reads every report as it is written, in one shape: a report in another (its story an
`E` id, from before D-012) is never mapped or read again from transcripts, but named with why (`passed_over`) and
passed over.

A report counts each build as it ran. For every role it records the requests its transcripts show at each model and
effort, request by request (`usage.roles.<role>.ran`), beside the model and effort the brief set the builder
(`models.builder`) and the builder's requests off either (`models.off`). Nothing in the loop sets a session's effort:
the brief only says it, so the report's line and `next` name a builder that ran off its brief, with its split (`next`
in a `note:` line, and in its JSON as `off_brief`, counting this session's requests since the story was first briefed).
A build any of whose builder requests ran a model other than the configured one is kept out of health and the size
baselines, and the tally lists it apart with its split (`apart`); one on the configured model counts, whatever trial of
models an old brief put it in (D-087). A session's
transcripts stay on the machine that ran it: a measure read from them (each role's reads, the builder's shell and its
waits) names each run whose transcripts are not here as not measured, and never gives the report's smaller count.

`report --status landed` refuses (exit 2), naming the step the change is at, a run whose CI on its pushed head has not
passed: still running, rerun for a job that never ran, failed, or not yet seen.

A story's size and risk are judged, each with a reason, by the agent that writes it, and re-rated from its code
(D-007): the brief reads both as `origin/main`'s epic has them and refuses a story with no risk or a risk with no
reason; what runs before the code (the builder's model and effort) follows the declared risk and size, never below its floors (what the
diff's paths trigger, a spec's own `Risk: high.`); the general reviewer re-rates both from the facts its brief gives
(the calls with their reasons, the diff's triggers, the lines measured, the contexts reached, and the changed files of
a context with published parts that no part names), giving the re-rating flat beside its findings, and `review run`
refuses its review without them; the highest re-rating, at the same floors and never below the risk the story declared (a raise declared
so a reviewer reads the change holds), sets whether the security reviewer reads it.

Each report also sets what was predicted beside what happened (`forecast`): the risk the brief took, with the level
and reason the story declared, beside the general reviewer's re-rating with its reason and the level the story's diff
raises, and whether the prediction ran over or under; the declared size and its reason beside its re-rating and the
lines the gate measured; and the declared size's baseline beside what the build cost. The tally names a
declared size or risk its re-ratings set lower or higher in two builds or more.

### Each measure and the decision it serves

Every measure the loop keeps of itself names the decision the owner makes with it, and one that informs no decision is
deleted. The config's `measures` declares each once; the tally prints each measure's lines under its decision
(`== <decision>`), names one past its retirement `due for deletion`, and prints a measure with no entry under
`== no decision declared`, which the loop's tests refuse. `roles`, `shell` and
`proposals` are kept until the owner confirms the decision each serves.

| Measure (`key`) | The decision it serves | Retires |
|---|---|---|
| A build's dollars, minutes and agents, health by size against its baselines, the retro's rhythm (`health`) | when a retro is due | never |
| The defects found later in landed code, each with the commit and the story that fixed it (`defects`) | what a retro proposes against the defects that reach main | never |
| Dollars against measured lines, the least-squares line health reads dollars against (`fit`) | when a retro is due | never |
| The minutes of each step of a build, red, its gates, its rounds of reviews and the builder's own work, what ran at once counted once, and apart those in which nothing but CI ran: each step's median by size, the reports from before left out and counted; and what the checks waited for a turn, in all and in how many builds (`step_minutes`) | which step a retro's proposal on minutes works on | never |
| The tests that failed and then passed on the same code, in a gate or in CI, each with the builds it failed in (`now_and_then`) | which test a retro asks to have put right | never |
| Each file of code written by hand past its limit, 1,000 lines, or 1,500 for the tests, the loop and the scripts, with its lines, its limit and the merges that changed it since the last retro, the longest first; apart, those a retro said stand whole, with why, and those that wait for the story that splits them (`long_files`) | which long file is split | never |
| What the builder's tool results cost to carry, by tool and by loop step (`carry`) | which reads a script takes over, and where a step feeds the builder more than it uses | never |
| Each compaction of the builder's context, with the findings recorded after it (`compactions`) | how a build handles its context | never |
| The builder's own requests by loop step, with their dollars by kind of token, their mean context and the findings answered in each, by size (`steps`) | who fixes findings and at what context, when to compact | never |
| The runs of a change to the specs alone, apart from the builds, and those left out, each with why (`spec_runs`, `spec_runs_left_out`) | what writing and reviewing stories costs | never |
| The forecast: declared size and risk beside their re-ratings, a miss named twice (`forecast`) | how stories declare size and risk | never |
| A build run off its model or effort, `apart` and `off_brief` (`apart`) | which builds the baselines count | never |
| The check's phases, each its wall and its own CPU (`phases`) | what the gate's quick check runs | never |
| The test suites' speed: each test's and loop file's CPU as measured, by machine and power state, noisy runs apart; counts, critical paths and shares; the costliest tests locally and on each CI runner kind; the tests each build added (`speed`) | what each retro proposes for the test suites' speed | never |
| CI's run and job walls, each check job's cache as its step read it, health's CI flags (`ci`) | a change to CI (a share, a cache) | never |
| The unit costs, `costs.units` (`costs`) | the closing reviewer's added-time finding | never |
| Each role's dollars by kind of token, turns, tool calls and reads (`roles`) | which role a retro's proposal works on | never |
| What each reviewer's first read of a story and its later ones cost and raised by severity, and the share of a build's minutes its gates' checks take (`reads`) | which reviewers read a story and how often, and what its gates run | never |
| The heads of a change CI ran on, those after the second summed by what caused each (`rounds`) | what a build's rounds are spent on, and so what the gate runs before the change is sent | never |
| The builder's shell commands by kind and what they carried into later turns, the seconds its `sleep` commands slept, the commands its shell moved to the background and those it asked to run there, by size (`shell`) | which shell reads a script takes over, how the builder waits, and how much of a command's output it carries | never |
| The reports kept in a shape from before, passed over (`passed_over`) | whether a kept report is rewritten into the current shape | never |
| The session that drives the builds, since the last retro and on this machine: its dollars by kind of work, how long each ready story a person said to build waited for its start, the builds that stopped or went an hour with no step, and the rounds of review each change of the specs took; what is not known is said to be (`driver`, read by the tally and the retro alone: `health` leaves it out) | what of the driver's skill a retro changes, or gives to a script | never |
| The proposals' states (`proposals`) | what the next retro proposes | never |

## Who decides a change of the loop

Nothing in the loop judges what a change of the loop brought (D-087): health says when the builds' cost or time passes
its baseline, whatever moved it, and a retro looks at why. The tally names each defect later found in landed code, which a
fix names with its `Fixes-story:` trailer (AGENTS.md's Commits): a story's fix of its own red CI head is none, a fix of
another story's landed code is one.
Before the proposer proposes, `retro run` gives it each file of the loop with the guarantees it enforces;
each proposal it records carries its files with those facts, its expectations in the tally's units and its advice, and
a block in which one lacks them is refused. `retro run` is the retro's one command (D-035): it writes the
brief, starts the proposer itself through `claude -p` as the pinax-reader agent on Opus at its agent's effort, its
answer held to the JSON Schema the tally generates from what a block is held to (`proposalsSchema`: the sizes, the
measures and the routes, and the answer to each question), and records it; a run that
fails, ends without valid output or gives a block the loop refuses is started again once, then reported, nothing of it recorded. Every retro answers five questions, each by a proposal of its block or by the figures that say why none, and a block
that leaves one unanswered is not recorded: the test suites' speed (`test_speed`); what costs most for what it buys, in
dollars (`dollars`) and in minutes (`minutes`), a rise past health's threshold accounted for; and what in the product
costs more to keep than to replace or drop (`product`), from the code that works around an outside program and the
decisions amended again and again (the config's `retro.product`), which the brief lists; and what of the driver's skill
is wrong, missing or better done by a script (`driver`), from the driver's figures and the changes of the specs, of that
skill and of its scripts since the last retro (the config's `retro.driver`), where what it was corrected in and what it
learned stand. The reason that nothing of the driver needs a change is printed and is in no record. A retro with a file past its limit to judge answers a sixth (`long_files`, D-086), for each such
file the tally lists: a proposal that names it in its files and splits it by what it is about, its title or, for one of an
earlier retro still open or accepted and not built yet, its id; or why it stands whole. A block that leaves a file out is not recorded. One said to stand whole is asked
about again once it has grown by a quarter (the config's `long_files.again`), and one whose split is proposed at every
retro until it is accepted: it then waits for its story, unasked, and the tally lists it so, until that story has landed with the file still past its
limit, or the proposal is dropped. No gate, no check and no build is told of a long file. Any rule, reviewer, check,
dependency or feature may be proposed for removal, and ending a thing is weighed before trimming it. A proposal
that only mends a plain fault is the driver's to accept and to write as a story; any other, and a revert, waits for the
owner; and none is built before a person says so (the drive skill's "Who decides what"). `health` lists the open ones by the saving each expects, the largest first. A loop change that makes
things worse is fixed forward: the loop undoes nothing and builds no proposal by itself.

## Tests

`scripts/dev test .claude/skills/pinax/test` runs the loop offline with `node --test`, every test file at once, and
`scripts/check.d/loop` (every check and CI job that a change to the loop reaches) runs each file in a `node --test`
process of its own, as many at once as there are cores (one fewer beside the check's other parts), each timed: a file or a few per step (red, the gate, review,
ready and push, ci, the report, the tally and the retro, the brief and its reference, CI's and the check's
time, and a landing after `main` moved), a step's split so that no file's tests, which run one after another, hold the
suite's wall far past the others', each within the config's `testSteps.file`, over the harness, `harness.mjs` and the CI
and pull request helpers with the stand-in for `gh` in `harness-ci.mjs`, which are no test files; red runs only the
files its tests commit changes. Each test builds throwaway clones under `tmp/loop-test/<its file>/`, each with a bare
remote as its origin and the loop committed as `origin/main` has it, a stand-in for `scripts/dev`, for `gh` and for
`claude -p` (`harness-claude.mjs`) whose answers are files, and Claude Code's records under a folder of their own. A
world runs the branch's loop (`PINAX_LOOP=branch`), which its clone holds as `origin/main` does; a named set, each world
`copy` (`dispatch.test.mjs` and the tests of a step's copy and its git questions), runs `origin/main`'s copy and proves
it there. A test that starts where many do (a story whose tests are proved, reviewed, gated, ready, pushed or landed) takes a
copy of a snapshot of that stage (`world(…, { at })`) rather than replaying its steps: built once, by the first test
file's process to want it, under a lock, and shared by every other and by later runs while what it is built by is the
same (`tmp/loop-test/.snapshots/<digest>`, the digest of the loop's folder, the harness's modules and the agent a world
copies), so a warm run replays fewer steps than a cold one. `scripts/check.d/loop` first checks the loop's map fresh
(`loop/map.mjs`, D-034) and each test file within its size. Run it after any change to the loop.

In the whole check, `scripts/check.d/loop` says in its header `# check.d: beside the build`: it needs nothing the
check builds, so `scripts/conformance` (the conformance checks' runner `scripts/dev check` calls) starts it with the Rust
phases, keeps its output and prints it in its turn; a failure anywhere, formatting's or a loop test's, ends every part
still running, no process left behind, and its JUnit report (`loop.xml`, which CI's artifacts hold; a gate runs none of these tests and has none) is written
whole or not at all. The loop's tests run, in the check and in CI, only when a change touches the loop, and more of it than its epic, which none of them reads: `scripts/check.d/loop`
asks `loop/touches.mjs` whether the change touches the loop's paths (the config's `loopPaths`, save the files generated
from elsewhere, and those of `loopText` when it touches no other), from where HEAD left `origin/main` with the working tree's changes in a local check, against the pushed
range in CI (`--since <rev>`); when it does not, the check says it skipped them and why and writes no `loop.xml`, which
and where it cannot tell they run. At a gate the check runs of the loop only its map's freshness and the size of its test files (`CHECK_LOOP_MAP_ALONE`): the
gate runs the loop test files the story changes, and CI's two loop jobs all of them. Files given always run.
`scripts/check.d/loop --shard <i>/<n> [--since <rev>] [files…]` runs the i-th of n shares of the test files (of those
given, or all), every file once across the n shares, dealt evenly by `scripts/shares.mjs`, the files' size standing for their time. As
many files run at once as there are cores, and one fewer beside the check's other parts (`CHECK_BESIDE`, which
`scripts/conformance` sets); the longest start first.

A change's checks scale with what it touches. `scripts/dev check` asks `loop/touches.mjs --class` the change's class
(`lib.mjs` `classOf`, from where HEAD left `origin/main` with the working tree's changes, or the range since `<rev>`
with `--since`, as CI asks). Three classes run no Rust phase: a change of documents alone (the config's `documents`) runs
only the conformance checks whose header says `# check.d: reads documents` (prose, archcheck, commits, icon), and a change of the
loop's own files alone (the config's `loopOwn`, the proposals list among them, so a spec change that records a retro's
decision runs no Rust phase) only those whose header says `# check.d: reads the loop's own files` (prose, archcheck, commits, rehearsal, the
loop's tests, which run only when the change touches a loop path but its epic), and a change of both kinds and no other file those
of either header, the loop's tests by the same rule; each builds archcheck alone for its own, leaves out
formatting, clippy, the build, the tests, the doctests and every other conformance check, and says which and why. The
gate takes that as the change's check, and sets its phases only against a base's check of the same class (every
check, the loop's own files with or without documents, or documents alone, read from the phases it ran), never one against another. A
change that holds any other file, one of no file, or one it cannot tell runs every check. The doctests,
which rustdoc builds for every library before it knows whether one holds an example, run only when a crate may hold a
doc example (the scan `scripts/doc-examples`, D-031: a fence anywhere on a `///` or `//!` comment's line or an indented code block
in one, a block doc comment or a doc attribute, split by rustfmt or not, in any Rust file git lists, committed or not;
where git cannot tell, they run); with none, the check leaves them out, says why, and times no doctests phase.

CI (`.github/workflows/ci.yml`) runs on each pull request into `main` and each push to `main` (a merge), one run at a
time per pull request, its older run cancelled by its newer one, and each push to `main` a group of its own; it runs
`scripts/dev check --without loop` on Linux, in six jobs, and on macOS, in two, which leaves the loop's tests out and says so, each job a share of the workspace's tests (`--tests-share <i>/<n>`, balanced by the tests' measured time: the build in each,
formatting, clippy, the conformance checks and the crates' unit tests in the first, every other building the black-box
tests alone, the doctests, when a crate holds a doc example, in the last; on Linux a job of the name the
ruleset on `main` requires, `check (linux, nix)`, passes when all six shares did), and the loop's tests in two jobs of
their own beside it, on Linux alone (D-038), each a share of the files (a job of the name the ruleset requires, `loop
tests (linux, 1/1)`, passes when both did). Each of the two first asks `loop/touches.mjs` whether the push is a merge whose tree
is its pull request head's, then fetches the pull request's or the push's base and asks whether the push touches the
loop's paths, and when it is such a merge, or touches none, or none but the loop's epic, ends there, in seconds, in a step that says so. Each check job's first step decides what it runs and says so, before anything is
installed: a pull request of documents alone runs their checks in share 1 and skips every other step (the other shares all of
them), each job still a success for the ruleset; a pull request of the loop's own files alone skips every step of every
share but prose on Linux's share 1, ending in seconds, while the loop jobs run its tests (none for the loop's epic alone; archcheck, which needs a
build, runs in the gate's check); a pull request of both kinds and no other file runs in share 1 what one of documents alone
does, the other shares ending in seconds, and the loop jobs decide as for any; a push to `main` whose tree is its merged pull request head's, which
passed on that tree, runs no tests, and in share 1 compiles (`scripts/dev check --no-run`: formatting, clippy, the build
and the tests' build, the black-box tests' alone too) only when its compile cache's key is new, so the cache it saves holds what pull requests then
restore; any other pull request or push runs every check. While the macOS jobs are on (off for now), a run holds three of
them, the macOS check's two shares and the package job, of the five runners a free account holds at once, so the `ci` step's record of each job's start shows whether
one waits; the flake's checks run in a package job per platform. Compiled dependencies are cached by
`Swatinem/rust-cache`, keyed by the lockfile, the manifests, the profiles of the root's (which it does not read itself: D-058) and the toolchain (`flake.lock` on Linux, where the cache
is restored while Nix installs and the dev shell is fetched). Only share 1 of a push to `main` saves it, and it builds
first what every other share builds (`--for-cache`, or `--no-run`), so the cache holds what each needs. A check job may
take 40 minutes, for one that compiles every library, every other 10. CI's Nix jobs read a binary cache of
their own, the Cachix cache `dedsm-pinax`, which a machine that installs Pinax may read too (the flake names no
cache): it holds what the package jobs built on `main` (git-crypt, the crates' dependencies, built in a
derivation of their own by crane in `nix/package.nix`, and the package). Nix takes from it only paths signed by the
public key the workflow pins; only the package jobs write it, on a run on `main` alone, after a merge or at the hour,
never a pull request's, naming the environment `cachix` that only `main` may deploy to, the token given to their push
step alone. macOS's is in a workflow of its own, `mac-package.yml`, which nothing waits for and which runs after each
merge and once an hour: its Linux job asks Nix for the Mac package's store path at `main`'s tip and the cache whether it
holds it (`scripts/mac-wanted.mjs`), and a Mac is asked for only when it does not, or gives no clear answer. A cache that is down or slow fails no
job: Nix builds what it cannot fetch, giving up on a cache it cannot reach after 5 s and on a download that stalls
after its own timeout, and a failed push is not the job's failure. A cold cache (empty, or after a change to
`flake.lock`, `flake.nix`, `nix/package.nix`, the lockfile or a manifest; the loop never names a package job cold, as
Cachix says nothing of what it served) costs one run its dependencies' build, about 220 s. A loop step runs
`origin/main`'s copy in its own process (one node, one `git cat-file --batch`); a copy that fails to load ends the
step with exit status 3, naming the file that failed.
