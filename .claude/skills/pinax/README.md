# Pinax build-loop skills

A skills-directory plugin: Claude Code finds it in place, in each worktree's `.claude/skills/pinax/`, and names its
skills `/pinax:<name>`. No marketplace and no install step.

| Skill           | Runs            | What it does                                                                                        |
| --------------- | --------------- | --------------------------------------------------------------------------------------------------- |
| `/pinax:feat`   | `loop/loop.mjs` | builds an epic's next ready story in one session: brief, tests, red, code, gate, review, push (its pull request), CI, land, report |
| `/pinax:review` | `loop/loop.mjs` | reviews a story's change with fresh read-only reviewers the script briefs, and records their findings |
| `/pinax:retro`  | `loop/loop.mjs` | tallies every run's report with a script; one agent proposes the loop's next move, with its arithmetic |

## The shape

One Claude Code session, in the checkout, is both the builder and the driver: it writes the tests and the code, runs
every command itself, and fixes its own review findings while it still has the context. Order is held by scripts, not
by the session's good behaviour: each step reads git and the records of the steps before it (`tmp/loop/<story>/`),
refuses out of turn, and writes its own record. Judgment stays with models; every fact a script can give is given by
one. Reviewers are fresh read-only agents (`.claude/agents/pinax-reader.md`), each told only to read the brief the
script wrote, and a script reads their findings from their own transcripts.

```
brief → tests commit → red → code commit → gate → review → fixes (→ gate) → ready → push → ci → land → report
```

A story lands on `main` as one commit through its pull request, merged with a merge commit (D-026): `main` takes no
direct push, only a tree CI passed on a branch up to date with it (the ruleset on `main` asks for a pull request and
every CI check, strict), and `git log --first-parent main` lists the stories, each merge carrying its story's title, a
short description and its `Story:` and `Fixes-story:` trailers. `push` sends only a HEAD with its ready record whose base is `origin/main`'s tip (else
the build rebases and gates first): it squashes the story into one commit on that tip with HEAD's tree (`git
commit-tree`, signed as `git commit` would sign it; its title and body as "Each step" below says, at Push), pushes it
to `story/<id>` (`story/<record id>` for a change to the specs alone, with no `Story:`) and opens the pull request,
with the same title and body; a later push of the
story (a CI fix) squashes it again and replaces the branch with a lease on the head the loop last knew (`push.json`'s
`pr_head`), the one forced push the loop makes, never to `main`. `ci` follows the pull request's checks, the runs of
the head it holds now. `land` merges it once they passed (`gh pr merge --merge`, the merge's subject the squashed
commit's title and the pull request's number, its body the short description and the trailers) and resets the checkout to `origin/main`, writing
`land.json`; a branch GitHub refuses as behind `main` is rebased by GitHub (`gh pr update-branch --rebase`, no local
rebase and no new gate: CI's full check on both platforms is the proof), its new head recorded and its checks followed
again, and a rebase GitHub cannot make sends the build to rebase, gate and push again. The report reads the story's own
commits from `land.json`, never from `main`, which holds one commit of them, and records its pull request (number,
URL, branch), the squashed commit, the merge and those commits (`pull_request`, absent from a report written before).
The story's own commits stay in the clone under `refs/pinax/landed/<id>` (a local ref, never pushed), and by sha and
subject in the pull request's text, `land.json` (with their paths, which the report reads from another clone) and the
report.

`node loop/loop.mjs next` names the one step the change is at, so a session that stopped picks the work up there. A
change to the epics and docs alone takes a shorter path: the gate and one spec reviewer (and the architecture
reviewer when it touches the declaration), with no red. So does a refactor (a story whose Refactor field says what it
keeps and what it deletes, changing no behaviour): its tests commit, when it has one, holds tests that pass on the code
as it is, and red says it has no red rather than failing it (one whose tests commit holds a failing test, a fix the
swap makes, is red as any); with no tests commit it goes from its code to its gate. The gate holds it to the tests
already there, judged on the net change from the base: it refuses one that deletes a black-box test file or a golden
it did not add, edits a golden, or removes or changes a line of such a test file, and names a test file it only adds
lines to for the reviewer, who checks the deletion the field names against the diff.

Records survive a rebase that leaves the change as it was: a red proof and a review are found by their commit, and
else by the patch-id (`git patch-id --stable`) of the change from its base, and a change to the specs alone is named
after its first commit's patch-id. The gate, keyed by its commit, runs again on the rebased head. A change pushed by
hand, as it is or as the same patches (`git cherry`), is found in the base from its newest gated head, and still gets
its CI verdict and its report (a change to the specs alone by its gate record at HEAD); CI is followed at the base's
commit that holds that head, so a hand push carries no commit past what the gate saw. An answer to a finding keeps its
fix's commit and the commit's patch-id: after a rebase `next` and the briefs name the fix by the commit that holds it
now, and an answer the branch holds neither way is stale, asked again before `ready` (AC95).

A red CI run on a story's pushed head does not end the story there: `next` asks for its fix, a commit carrying the
story's `Story:` and `Fixes-story:` trailers, and takes it through the gate, the fix reviewer on the commits since the
red head, `ready`, `push` and `ci`; while HEAD builds on a red head the story's push record names, the change is told
from the base that push left, so its red proof, gate and reviews stand. A pull request's red head stays off `main`, so
the fix's range begins at the red head itself, found after a rebase by its own patch-id (D-026). The story lands once its newest head's CI
passed, and its report keeps each red head (`ci.red`, `ci.red_heads`), counted as any landed build (AC93). The fix's
range and its size are its own commits from the base HEAD left, so a rebase onto a base another lane moved adds none
of that lane's, and a fix review stands through it by the fix's own patch-id. A fix pushed by hand with no gate is
named by `next`, with the way through: build it again on the red head, gate and review it, and the landing finds it in
the base by its patches. A red run
whose failing jobs failed the same way at the head it was stacked on, another story's commit, is that run's: `ci`
records it (`inherited`) with no verdict against this one, and passes once the base's CI passes at a commit that holds
this head, for a pull request one past the head it was stacked on (`passed_at`), the record still following this head
(AC94); `land` then finds the branch behind and has GitHub rebase it, its checks followed again.

The loop is Proofhouse's (`packs/sdlc/loop/` at 6945572, its method and measured costs in Proofhouse's
`docs/platform/development/index.md`), taken whole and adapted: a story goes out as one squashed commit in a pull
request (D-026) and `ci` follows GitHub's runs for its head, returning within its bound with a run still going reported
as still running; red reads nextest's JUnit report
(`scripts/dev test --junit`), and node's for the loop's own tests, so the loop builds its own changes too; a story declares the contexts it works in (`epic.contexts`, D-010); the criteria naming a story are those whose text
opens with its id. It replaced a Workflow-tool loop of 13 to 41 agents a story (relays, a triage, a test author, an
implementer, review lenses and an arbiter), whose harness and relays cost more than the builds.

## How a build session starts and reads

A build session is started by `node loop/loop.mjs start <epic> <story>`, which prints its command line: `claude
--model <model> --effort <effort> '/pinax:feat <epic> <story>'`, at the model and the effort the story's brief sets the
builder (its declared risk's, or the effort trial's for an XS or S story while the trial runs; P36). Nothing inside a
session changes its effort, so the trial and the risk's effort hold only when the session starts at them: a session
started at another effort builds at that one, and the tally counts it so. `start` refuses a story the brief would, and
writes nothing; the session briefs the story itself.

How the builder prepares and builds is its own (D-024, D-028). The brief prints the story's section and brain's cited
lines as a reference, never their text and never an instruction (`brain: lines … define the behaviour at the published
language`); nothing in the brief, the skill or the story says how to build: which files to read, which seams, crates,
libraries or tools to use, which tests to port. Quality comes from what judges the change instead: the architecture's
deterministic checks (archcheck, the generated clippy files), the criteria and red's proof that a test named for each
failed, the tests reviewer before the code, and the reviewers after it. Which files to read was the brief's from D-010
to D-024 (a computed Read list in a 32 KB facts file, P16 and P37), a scout agent was the builder's to start from D-024
to D-028, and a scout's step on M builds was P51's trial (ST86); none measured a saving, and all are gone (the report
still counts a past build's `scout` role, by its description). Claude Code's own limits bound what a read returns
(Read caps it, and a long shell output is saved to a file with a preview); the loop adds no hook or setting of its own
(D-024).

## Each step

What each step of the feat skill does, as its script runs it. `next` names the step, the reason and the command.

- **Brief**: refuses a story that is not ready (an open decision, a dependency not done, a story already done, a story
  `origin/main`'s epic does not hold or whose risk it does not declare with a reason). Otherwise it prints, and keeps in
  its record, the story, the criteria naming it, its done check's commands, the size and the risk the story declares
  with their reasons as the epic reader gives them at `origin/main` (D-007), the risk never below what its diff already
  triggers or a spec's own `Risk: high.` (no list of paths predicts a trigger or calls a reviewer before the code: the
  diff's paths do, D-010), the contexts its Contexts line declares, the models (the builder's, at the risk's effort or
  the effort trial's, and each reviewer's), and the story's own section of its epic with brain's cited lines as a
  reference. A size declared with no reason is a gap it names. A flag (a done check long enough to prescribe its
  proofs, or one that runs more than the black-box tests and `scripts/dev check`) never stops the build.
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
- **Tests review**: every story with a red (D-028) has a reviewer read its tests commits before any code, on Opus,
  whatever its risk: each criterion proven by a test that failed for the right reason, a wrong implementation that
  would pass named, the published language asserted and nothing behind it, brain's cases (its tests and goldens beside
  brain.py) that the criteria reach and no test covers, and the text against brain's cited lines and the glossary. Its
  brief gives each criterion with the tests named for it that failed at red, the tests already passing by name, brain's
  reference and where its tests are. `next` names `build` only once every one of its findings is answered: a fix is a
  tests-only commit, answered `--fixed`, which red proves again; a rejected critical or high finding stops for David.
  Code committed before the review skips nothing: the review of the tests commits stays due.
- **Build**: a test fixed after red keeps the proof, and the gate lists it for the reviewer.
- **Gate**: once per commit, on a clean tree: the formatter must change nothing, the full check (`scripts/dev check`)
  runs once, each command of the done check runs, the size is measured (one number, the lines of code and of tests
  together, the loop's own included; no line count refuses or flags a story), the story must be marked done in its
  epic, no decision record it adds may take a number `origin/main` already holds in another file, every test path
  changed since the red commit is listed (a fixture and the harness named as such), and each dependency the change adds
  is listed (the lock file's packages from outside the workspace whose name the base holds none of, the config's
  `dependencies.lock`; D-028), a fact the general reviewer judges. A refactor may not edit or delete a black-box test or
  a golden it did not add, judged on the net change from the base; a test file it only adds lines to is named for the
  reviewer. A change that touches the loop's paths must have its loop tests run by the full check. A rebase that leaves
  the change as it was (the same patch-id) keeps its red proof and its reviews, and asks only for the gate again.
- **Review**: general always, which re-rates the size and the risk from the code, each with a reason (a review without
  it is not recorded); docs when the change touches the docs; security once the general review is in and the risk is
  high (the highest re-rating, never below its floors); architecture, on Opus, when the change touches the declaration,
  its check or a decision record. Each brief is the script's, from the story, the criteria, the facts and the diff
  (inlined, each file's diff up to 32 KB and 96 KB in all), never the builder's notes. `review record` reads the
  reviewer's findings from its own transcript and numbers them (R1, R2, …); a block that does not parse is reported
  with the parser's message.
- **Fix**: an answer keeps its fix's commit and patch-id: after a rebase, `next` and the briefs name each fix by the
  commit that holds it now, and an answer whose commit the branch no longer holds is stale (`ready` refuses until it
  is answered again). At high risk, or when a critical or high finding was fixed in any record, `next` asks for a
  reviewer of the fixes, and no other review stands in for it. A fix after the architecture review that changes the
  declaration, its check or a decision record calls the architecture reviewer again.
- **Ready**: the gate's record for HEAD passed and the review is settled; it writes the record `push` looks for.
- **Push**: only with its ready record and only when `origin/main`'s tip is under HEAD. It squashes the story into one
  commit on that tip (HEAD's tree), signed as `git commit` would sign it (`-S`, with the key `user.signingkey` names,
  when `commit.gpgsign` is true; a signature that fails ends the push with its message, never an unsigned commit in its
  place), pushes it to `story/<id>` and opens the pull request into `main`. The pull request and the squashed commit
  have the story's own title as a Conventional Commit (`feat(<scope>): <the story's title>`; `fix`, `refactor`, `docs`
  or `test` by what the story is; its scope the one its code commits name most; a change to the specs alone titled by
  its first commit) and a body that says what was done: the story's outcome and its criteria, what changed by area (its
  commits grouped by scope), the reviews' findings and their answers, its size and risk, and its own commits last; the
  squashed commit's trailers follow (`Story:` and each `Fixes-story:` once). A later push squashes it again and
  replaces `story/<id>` with a lease on the head the loop last pushed, keeping the commit the branch holds when it is
  the same one.
- **CI**: follows the pull request's checks, every run GitHub made for its head, and returns within 240 s; `next` names
  `ci` again while a run goes on. A job that never ran for want of a runner is rerun once. A red run on the story's
  pushed head is fixed before the next story, in a commit carrying `Story: <id>` and `Fixes-story: <id>`, then the gate,
  the fix reviewer on the commits since the red head, ready, push and `ci` again; a red run whose failing jobs failed the
  same way at the head it was stacked on, another story's, is that run's.
- **Land**: merges the pull request with a merge commit, its subject the story's title with `(#n)`, its body a short
  description (the outcome and what changed by area) and the story's trailers, so `git log --first-parent main` says
  what each story did; then resets the checkout to `origin/main`. A branch behind `main` is rebased by GitHub
  (`gh pr update-branch --rebase`) and its checks followed again; GitHub cannot sign its commit, so when commits are
  signed here `land` signs it again (its tree, parent, message and dates kept) and sends it in its place with a lease;
  a rebase GitHub cannot make, or a signature that fails, is the builder's.
- **Report**: `landed` is refused until the pull request has merged. It reads the session's records and its
  reviewers', and prints one line: dollars, tokens, minutes, agents, full checks and the loop's own faults; `health`
  compares the recent runs with the baseline and says when a retro is due, which the session that started the build
  runs (`/pinax:retro`).

## The steps run as origin/main has them

Every step takes the loop's folder from `origin/main` into `tmp/loop/loop/<commit>/` and runs that copy,
so a change that edits the loop is never graded by its own edit. `PINAX_LOOP=branch` runs the checkout's own copy
instead, for the change that first brings a loop to `main`; the records then name the source `branch`, and `ready`
refuses that once `main` has a loop.

## config.json

Everything that is Pinax's own is in `loop/config.json`:

- `base`, `launcher`, `records`, `epics`, `proposals`, `home`: where things are; `commands`: the launcher's fmt,
  check and test argument lists (`scripts/dev check` stops at its first failure itself, so the gate runs no fast
  checks of its own).
- `doneCommand`: the form of a done check's command the gate runs (a code span joined by `&&` gives each command).
  The gate runs the full check once and counts a done command equal to it from that run; a `scripts/dev test <paths>`
  command whose every test file (a loop test file, each of a folder's, a black-box or crate test file) the full check's
  own JUnit reports of that run name, at the same commit and passing, is counted from it too, recorded as reused with
  those files (P35); one any of whose files the reports do not name runs as before.
- `docsPaths`, `docsSkip`, `specPaths`: what calls for the docs reviewer, and what a change to the specs alone may
  touch.
- `testPaths`: what a tests commit may hold, and every path the gate lists when it changed after red;
  `testsChanged`: how the gate names a fixture and the harness among them (the black-box tests' `tests/src/` and the
  loop tests' `harness.mjs`); `checkReports`: the arguments that ask `scripts/dev check` for the JUnit reports of the
  tests it runs, and the folder they go to, where the gate names a failure from and reads which test files the check
  ran; `red`: the test files red runs, how it asks for the JUnit report
  (`junit`, `report`), the exit statuses that say the tests did not build (`buildFailed`: a verdict, not red), and
  what counts as a failure on an assertion (`assertion`), and what a failure raised while a test was being set up
  looks like (`setup`: what was being set up, its sandbox, git identity, GnuPG home, the binary or the test's world,
  and the harness's panic text; such a failure is named, and the run is not red; the harness's helpers that build a
  world, and a test's own `Run::set_up`, fail with `setting up the test: `).
- `decisions`: the path of a decision record, its first group the number; the gate refuses a record the change adds or
  changes whose number `origin/main`, fetched, holds in another file, naming both (AC97).
- `epic`: how Pinax's epic reader maps onto the loop (`contexts`: the story's field that names the contexts it
  declares, D-010; `criteria`: the pattern of the story ids a criterion opens with). The reader (`scripts/dev epic`,
  `xtask/`) is the one parser of an epic's Markdown: it gives a story's status, its size and its risk each with its
  reason, its done check's commands (each code span split at `&&`), the risk its done check's own `Risk:` sentence
  states, its Refactor field and the lines of its section, as the tree has them or, with `--at <rev>`, as a commit
  does; the brief asks it at `origin/main` for the declared calls and the done check, the gate at HEAD for the
  status, and neither reads an epic itself (EP16's AC112).
- `measure`: what the size counts: the lines of code and of tests a story adds, the loop's own scripts and tests
  among them, which the gate and the review brief report as one number. No line count refuses or flags a story: its
  size is what it risks and holds (EP16's AC9). `specs`: the done check's word cap.
- `reference`: where brain.py is (`file`, `~/` under the home) and the pattern of the line a story's section cites
  it on (`cited`, `Brain's behaviour (brain.py lines):`): the brief's `brain:` pointer names the cited ranges and
  that file, and says so when it is not there (D-024). The brief prints no file's text: it names where to read.
- `bounds`: what each reviewer's brief prints, in
  bytes: a file's diff whole up to `file` (32 KB), cut at a line's end past it with its line
  count and where it stopped, and nothing past `total` (96 KB) in all, each one left named with its size and line
  count, so each stays one read (P16); the whole is what is printed, the headings, the line numbers and
  a reviewer's brief before its diff counted. Each reviewer's brief inlines the diff of the range it reviews (the whole
  change, the tests commit, the fixes from where they begin or since the last review of their own kind, or, for a
  reviewer the paths call again, the fixes since its last review; a change to the specs' alike), the code and the tests
  before the paths `measure` skips, each file cut or left out named with the `git diff` that shows the rest.
- `blackBox`: what a story's done check may run, its full check (`check`) and the black-box tests (`tests`: the
  harness's, and the loop's own, its black box); the brief flags any other command, a crate's own tests most of all
  (the epics index's "Slicing"). The spec reviewer judges slicing by the same section.
- `risk`, `deletions`: the path table of known risk factors: the floor under a story's risk from the paths its diff
  changes, never a prediction from a list of paths: before the code the risk the story declares is the call (D-007,
  D-010); a row's `paths` a list of globs, or the name of another key whose list it takes (the loop's row reads
  `loopPaths`); a row's `reviewer` the reviewer its
  paths call whatever the risk, a story's or a specs-only change's (`architecture`, on the declaration, its check and
  the decision records, which as docs raise no risk), and call again on a fix after its review that touches them, on
  the fixes since (P27); `loopPaths`: the loop's own paths, one list (its scripts, skills, tests and agent, the dev
  and check scripts its tests drive, CI's workflow and actions, and the docs its tests hold to their words), which the
  risk table's loop row, `scripts/check.d/loop` and CI's loop jobs read (through `loop/touches.mjs`): the loop's
  tests run, in the check and in CI, only when a change touches the loop's paths; `refactor`: what a refactor keeps
  (`kept`, a pattern of the black-box tests and the goldens), which the gate refuses its change to delete or edit when
  it did not add them, judged on the net change from the base, save lines added to a test file (`grows`, a pattern of
  those that may gain lines and lose none: a test of the fix the swap makes), which it names for the reviewer. The loop keeps no map of the tree
  of its own: the declaration's contexts and their paths are the one map (D-010), and `loopPaths` the loop's files.
- `models`: the builder's model and effort by risk (and `trial`: an effort tried on some sizes for a number of
  builds, which the tally judges by review findings, a build counted only when every builder request ran at the
  trial's effort on the configured model), each reviewer's model; `prices`: dollars per million tokens,
  dated;
  `health`: the baseline per size, a decision recorded with its date (`at`), the loop commit whose tally computed it
  (`commit`) and the builds it was taken from (`builds`): the median dollars and minutes of the size's landed builds
  on the builder's configured model, as the tally counts them; provisional while a size has fewer than `settle`
  builds, it then settles at the median of its first five. Health names each. The threshold and the retro's rhythm
  (`retro`). `health.ci`: CI's baseline, recorded with its date as the dollar baselines are (provisional until
  `settle` warm runs are recorded, then the median run wall of the last `last` landed warm runs), the `threshold` a
  run's wall must pass it by to be flagged, and the `ceiling` no job may pass.
- `checkTime`: how far a phase of the full check must grow against the same phase in the base's last gated build for
  the gate to name it: its own CPU past `threshold` times the base's, and by `least` CPU seconds at least.
- `measures`: every measure the report and the tally keep of the loop, each with the decision David makes with it
  (`decision`), where it has one the point at which it retires (`retires`: `when`, in words, and `rule`, how the tally
  knows it), and whether ST80's table set it or its build found it beyond the table (`from`). The table is below, in
  "What the report and the tally measure".
- `costs`: the unit costs of CI and check time the general reviewer is given (a loop step, a test world, a black-box
  test that starts the binary), each with the platform it was measured on, its date (`at`) and what measured it
  (`from`): a unit measured again keeps its own date (the test world, ST71's after its templates; the others ST68's).
- `retro`: its rhythm (`every`); the loop's files that are generated from elsewhere (the config's top-level `generated`, which also names every
  `clippy.toml` and the declaration's table, which archcheck regenerates for a product story, so such
  a story is no loop change);
  the guarantees and the files that enforce each (`guarantees`: red, the gate, review, ready and push, ci, land, the done
  check, the risk floor, the judge), which `retro brief` and `retro facts` give the proposer; the judge (`judge`: how
  many builds before a change it compares, the `least` each side of a window must hold, and each quality signal's threshold, `quality`, in findings, red runs or defects a build: 0 for critical and high
  findings, red runs and later defects, so a single one in a window of builds is a regression, and 1 for findings);
  and how often a miss
  (a declared call re-rated) must repeat before the tally names it (`misses.repeat`).
- `cache`: the cache-lifetime measure: over how many recent builds the tally sums it (`builds`), and the wait in
  seconds a 5-minute cache would not outlive (`wait`).
- `ci`: how many runs a push makes, how long to wait for them to appear, how often to look (`poll`), and the most
  the step waits (`timeout`, 240 s: no builder's wait outlives a 5-minute cache). A run still going then is reported as
  still running, and `next` names `ci` again. Each run's jobs are shown, queued, running or done; a job cancelled
  before any step ran had no runner, so its run is rerun once (`gh run rerun --failed`) and the verdict stays open,
  never "CI failed". Once a story's pushed head is in the base and the base has moved past
  it, `next` says the story landed and points at `scripts/dev epic next`. The step of a job that names what its
  compile cache restored (`cacheStep`, a pattern whose group is `warm`, `partial` or `cold`); and the jobs that run the
  loop's tests (`loopJob`, a pattern of their names).

## CI and check time

CI and check time are measures every change answers to, as its dollars and minutes are: the loop waits for CI before
a build counts as landed, so CI's wall is in every build's minutes, and the full check runs at every gate.

- The full check writes when each of its phases (formatting, clippy, the build, the tests, the doctests, each
  conformance check) started and ended to `phases.tsv` beside its JUnit reports (`CHECK_TIMES`, `scripts/dev` and
  `scripts/conformance`), with each one's own CPU (the user and system seconds of its processes, from bash's `time`,
  which counts the processes it waited for and so never another lane's work) and, for clippy and the build, the
  dependencies and the workspace's crates they compiled; the gate records each phase's wall and own CPU in its record
  (`suite.phases`), with its checkout, whether the build was warm (`suite.warm`: no dependency compiled) and whether
  it compiled the workspace's crates (`suite.rust`), sets each phase against the same phase in the base's last gated
  build measured alike (the latest landed report that keeps them measured warm in this checkout, its check compiling
  the workspace's crates or none of them as this one did: a loop-only build's clippy is no measure of a product
  build's; clippy and the build, whose CPU scales with the crates they compile, only against the same phase that
  compiled as many, named apart otherwise, `suite.apart`), and names a phase whose own CPU grew past `checkTime`'s threshold, so a slow test or a new dependency shows
  in the build that added it: the gate flags a phase by its own CPU, never by its wall, which another lane's load
  stretches. A check measured cold is set against nothing.
- The `ci` step records in `tmp/loop/<story>/ci.json` each run's wall (from its start to its last job's end), each
  job's start, end and wall, and what each check job's compile cache restored, read from its cache, never predicted:
  a step after rust-cache's restore in `ci.yml` runs for warm (an exact hit, its `cache-hit`), partial (a previous
  cache under a new key: the target directory came back without it) or cold (nothing), the others skipped, and the
  step reads which ran (`cacheStep`). A package job reads Cachix, which says nothing of the kind, and is never named
  cold (a nixpkgs bump, its one cold case, shows once in health as a slow run). The report keeps them (`ci.runs`,
  each job's `cache` and `cold`, and `ci.cold`, when any job was), and a report written before records none and is
  read so.
- The tally sets beside each build its run's wall, its longest job, each job's wall and the check's wall per phase;
  `health` flags the latest build when its run passes the CI baseline by `health.ci.threshold`, a job passes the
  `ceiling`, or a loop share runs longer than every other job (add a share, within GitHub's macOS runners, or make the
  tests cheaper). A run with a cold job (not a partial one), about 110 s more once, is named, and left out of the
  baseline and the flags.
- The general reviewer's brief asks whether the change adds CI or check time, with the phases' deltas and the unit
  costs of `costs`; added time is a finding like any other, answered before `ready`.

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

## What the report and the tally measure

A run's report says what the run is (`kind`: `feat` for a story's build, `specs` for a change to the specs alone, the
line's first word too); a specs-only run counts the session's work from its first edit of a path it changes or its
first commit, whichever came first, never from a shell command that only names the path, nor the retro or the task
before it. Each report is also kept in the clone's shared git directory (`pinax-loop/reports/<story>--<session>.json`,
one per run, beside the retros' dates), and the tally reads it there as well as in every live worktree, counting a run once, so a build whose
worktree is gone is still tallied. For the builder it records the longest wait between two requests and its cache writes as billed
against the 5-minute rate, and its reading before its first write (`reading`, P38): the first request that writes
through any tool (an Edit or Write, or a shell command that writes, as `sed -i`, `python3`, `tee` or a redirection
to a file do), its context there less its opening context, in tokens, and the requests before it (a report from before
D-024 also holds the bytes of the facts file read, which nothing reads now). The judge sets each
window's median of them beside dollars, on each side of a loop change, even too early, and never as a regression. The tally, `health` and the retro's rhythm count landed stories alone, never a stopped run or
a specs-only one. The tally counts each role's reads (a file read through `rtk read` among them), and lists each
build's cache measure, summed over the last few, for David to set the cache lifetime from.

A report counts its own run (P32, `span.mjs`): a feat build from its first brief in the session, a change to the specs
alone from its own first event (its first edit of a path it changes or its first commit), less any other run of the
session nested in it, which the report reads from every report of the session the clone keeps, the shared copies
among them; an agent counts when its first request falls in the span, never by its transcript's first line, which
carries the parent session's start. The report records its span (`span`, with the runs nested in it), and a later
report of a run never starts later. Each report records its findings by reviewer kind and severity
(`review.by_kind`). The tally reads every report as it is written, in one shape (EP16's AC109): one from before D-012
(its story an E id), the span or the kind is never mapped or read again from transcripts, but named with why
(`passed_over`) and passed over. The records of the builds before were rewritten once into today's shape (ST79,
by a throwaway script whose before and after tallies the story's records keep).

A report counts each build as it ran. For every role it records the requests its transcripts show at each model and
effort, request by request (`usage.roles.<role>.ran`), beside the model and effort the brief set the builder
(`models.builder`) and the builder's requests off either (`models.off`). Nothing in the loop sets a session's effort:
the brief only says it, so the report's line and `next` name a builder that ran off its brief, with its split (`next`
in a `note:` line, and in its JSON as `off_brief`, counting this session's requests since the story was first briefed). A build
any of whose builder requests ran a model other than the configured one is kept out of health, the size baselines, the
effort trial, the judge's verdicts on loop changes and the verdict on a role's model, and the tally lists it apart with
its split (`apart`); a report written before reports kept the split is read from its transcripts while they remain.
The effort trial counts a build only when every builder request ran at the trial's effort, the brief keeps briefing XS
and S stories into it until that many have, and `health` says how many of the builds briefed into it ran off its effort.
`report --status landed` refuses (exit 2), naming the step the change is at, a run whose CI on its pushed head has not
passed: still running, rerun for want of a runner, failed, or not yet seen.

A story's size and risk are judged, each with a reason, by the agent that writes it, and re-rated from its code
(D-007): the brief reads both as `origin/main`'s epic has them and refuses a story with no risk or a risk with no
reason; what runs before the code (the builder's effort) follows the declared
risk, never below its floors (what the diff's paths trigger, a spec's own `Risk: high.`); the general reviewer
re-rates both from the facts its brief gives (the calls with their reasons, the diff's triggers, the lines measured,
the contexts reached, and the changed files of a context with published parts that no part names, P31), giving the
re-rating flat beside its findings (P29; the nested form of earlier briefs is still read), and `review record` refuses
its review without them, and tells a findings block that does not parse, with the parser's message, from a missing
one; the highest re-rating, at the same floors and never below the risk the story declared (a raise declared so a
reviewer reads the change holds, ST80), sets the security reviewer and the reviewer of the fixes. The reviewer
of the fixes is due at high risk, or once a critical or high finding of any record was fixed, the tests reviewer's
included, and only a review of its own kind closes it: one first due after the fixes never stands in for it (P27).

Each report also sets what was predicted beside what happened (`forecast`): the risk the brief took, with the level
and reason the story declared, beside the general reviewer's re-rating with its reason and the level the story's diff
raises, and whether the prediction ran over or under; the declared size and its reason beside its re-rating and the
lines the gate measured; and the declared size's baseline beside what the build cost. It names the loop its brief ran
on (`ran_on`), where the tally places the build, and the pushed heads whose CI went red (`ci.red`). The tally names a
declared size or risk its re-ratings set lower or higher in two builds or more.

### Each measure and the decision it serves

David's decision of 2026-12-19 (ST80): every measure the loop keeps of itself names the decision he makes with it, and
one that informs no decision is deleted. The config's `measures` declares each once; the tally prints each measure's
lines under its decision (`== <decision>`), names one past its retirement `due for deletion`, and prints a measure
with no entry under `== no decision declared`, which the loop's tests refuse. The table as ST80 left it, for David to
confirm (the rows its build found beyond the story's table are marked so):

| Measure (`key`) | The decision it serves | Retires | Here |
|---|---|---|---|
| A build's dollars, minutes and agents, health by size against its baselines, the retro's rhythm (`health`) | when a retro is due | never | keep |
| The judge: each loop change on cost, time and quality, defects and red CI among it (`judge`) | keeping or reverting a landed loop change | never | keep |
| The effort trial (`trial`) | the effort XS and S builders run at | once it has counted its builds | keep until then |
| The cache measure: the builder's longest wait and its cache writes at the 5-minute rate, P4 (`cache`) | the builder's cache lifetime | once it has measured the cache rule's builds, and David sets the rule | keep until then |
| The reading before the first write, its requests and its context (P38), and the read requests right after another (P43) (`reading`) | D-024: the builds after the builder prepares its own reading against those before, by the judge | never | keep; D-024's comparison |
| The forecast: declared size and risk beside their re-ratings, a miss named twice (`forecast`) | how stories declare size and risk | never | keep |
| A build run off its model or effort, `apart` and `off_brief` (`apart`) | which builds the baselines and the trial count | never | keep |
| The check's phases, each its wall and its own CPU (`phases`) | the general reviewer's added-time finding | never | keep, by each phase's own CPU |
| CI's run and job walls, each check job's cache as its step read it, health's CI flags (`ci`) | a change to CI (a share, a cache) | never | keep, its cold jobs read from the caches |
| The unit costs, `costs.units` (`costs`) | the general reviewer's added-time finding | never | keep |
| Each role's dollars by kind of token, turns, tool calls and reads (`roles`) | which role a retro's proposal works on | never | keep; found by ST80's build, for David to confirm |
| The builder's shell commands by kind and what they carried into later turns (`shell`) | which shell reads a script takes over | never | keep; found by ST80's build, for David to confirm |
| Each role's model and effort judged before and after their last change (`models`) | keeping a role's model and effort | never | keep; found by ST80's build, for David to confirm |
| The reports kept in a shape from before, passed over (`passed_over`) | whether a kept report is rewritten into the current shape | never | keep; found by ST80's build, for David to confirm |
| The proposals' states (`proposals`) | what the next retro proposes | never | keep; found by ST80's build, for David to confirm |
| Each story's spec weight: its done check's length and its tests against its code, in the tally's JSON (`specs`) | how much a story's spec prescribes (index.md's Slicing) | never | keep; found by ST80's build, for David to confirm |
| The facts file's bytes read and read again before the first write (`reading.facts_bytes`, `reread_bytes`), P38 | none: the facts file is gone (D-024) | — | deleted by D-024; past reports keep them, unread |
| The scout's trial, P51 (`scout`): its builds against the M builds before it, with the bytes read of the files its digest named (`reading.digest_bytes`) | none: the scout's step is gone (D-024) | — | deleted by D-024 |
| The price of a move that gives a role its facts from a script, P2 | none: the fact sheet is decided (P16 landed in ST62, P1 dropped) | — | deleted by ST80 |
| A story's size measured again by lines (`remeasure`) | none: a size is judged, never counted (AC9) | — | deleted (ST79 removed it) |
| A risk trigger predicted over or under its diff, in reports from before stories declared their calls | none: those reports' shape goes (ST79) | — | deleted by ST80 |
| The machine's CPU and load (the gate's CPU seconds of the whole machine, the load column of `phases.tsv` and the check's load reader, the config's load bound, the gate's phases begun under load) | none: the machine's, not the change's | — | deleted by ST80 |
| CI's cold cache predicted from the diff (`coldOf`, `pinsChanged`, `lockPackages`, `lockUpdates`, `ci.cache`) | none: the cache says what it restored | — | deleted by ST80, read from the caches instead |

## Loop changes are judged, and wait for David

Loop changes are judged: each landed loop change (a story whose commits change a file of the loop's paths, `loopPaths`) is set by
the tally against the builds before it, like with like (P33): each size and declared risk is a window of its own (the risk
its forecast declared), judged once each side holds five builds, and a
thinner one reads too early, naming the builds each side holds. It compares dollars and minutes, and quality
(critical and high findings and all findings, the general reviewer's alone, every other kind's shown apart and never a
regression; CI runs red on the pushed head; and defects later found in their landed code, which a fix names with its
`Fixes-story:` trailer, AGENTS.md's Commits). A cost or time past
the health threshold, or a quality signal past its own, is a regression named with both sides; each accepted
proposal's expectations are set against what was measured; changes that share a window of builds are named as a set.
Before the retro's proposer proposes, `retro brief` gives it each file of the loop with the guarantees it enforces;
each proposal it records carries its files with those facts, its expectations in the tally's units and its advice, and
`retro record` refuses a block in which one lacks them. Every proposal, and any revert of a loop change, waits for
David: the loop reverts nothing and builds no proposal by itself.

## Tests

`scripts/dev test .claude/skills/pinax/test` (and `scripts/check.d/loop`, so every check and CI that a change to the
loop reaches) runs the loop offline
with `node --test`, every test file at once (P34): one file per step (red, the gate, review, ready and push, ci, the
report, the tally, its judge and the retro, the brief and its reference, CI's and the check's time), each within the brief's per-file bound, over
one harness module, `harness.mjs`, which is no test file; red runs only the files its tests commit changes. Each test
builds throwaway clones under `tmp/loop-test/<its file>/`, each with a bare remote as its origin and the loop
committed as `origin/main` has it, a stand-in for `scripts/dev` and for `gh` whose answers are files, and Claude Code's
records under a folder of their own. Run it after any change to the loop.

In the full check, `scripts/check.d/loop` says in its header `# check.d: beside the build`: it needs nothing the
check builds, so `scripts/conformance` (the conformance checks' runner `scripts/dev check` calls) starts it with the Rust
phases, keeps its output and prints it in its turn; a failure anywhere, formatting's or a loop test's, ends every part
still running, no process left behind, and its JUnit report (`loop.xml`, which the gate reads) is written whole or not
at all. The loop's tests run, in the check and in CI, only when a change touches the loop: `scripts/check.d/loop`
asks `loop/touches.mjs` whether the change touches the loop's paths (the config's `loopPaths`), against `origin/main`
with the working tree's changes in a local check, against the pushed range in CI (`--since <rev>`); when it does not,
the check says it skipped them and why and writes no `loop.xml`, which the gate takes as no loop change only when no
loop path changed (a change that touches the loop and whose check wrote none is refused), and where it cannot tell
they run. Files given always run. `scripts/check.d/loop --shard <i>/<n> [--since <rev>] [files…]` runs the i-th of n
shares of the test files (of those given, or all), every file once across the n shares. CI (`.github/workflows/ci.yml`) runs on each pull request into `main` and each push to `main` (a merge), one run at a time
per pull request, its older run cancelled by its newer one, and each push to `main` a group of its own; it runs `scripts/dev check --without loop` on
Linux and on macOS, which leaves the loop's tests out and says so, on macOS in two jobs, each a share of the
workspace's tests (`--tests-share <i>/<n>`, nextest's partition: the build in each, formatting, clippy and the
conformance checks in the first, the doctests in the last), and the loop's tests in jobs of their own beside it:
one on Linux, two shares on macOS, each of which first fetches the pull request's or the push's base and asks `loop/touches.mjs` whether the
push touches the loop's paths, and when it does not ends there, in seconds, in a step that says so; with the macOS check's two shares and the macOS package job, a run holds five macOS
jobs, as many as the runners a free account holds at once (when five ran before, the package job waited 79 s for one,
so the `ci` step's record of each job's start shows whether one waits); the flake's
checks run in a package job per platform. Compiled dependencies are cached by `Swatinem/rust-cache`, keyed by the
lockfile, the manifests and the toolchain. CI's Nix jobs read a binary cache of their own, the Cachix cache
`dedsm-pinax`, and nothing outside CI uses it (no developer's machine; the flake names no cache): it holds what the
package jobs built on `main` (the patched git-crypt, the crates' dependencies, built in a derivation of their own by
crane in `nix/package.nix`, and the package). Nix takes from it only paths signed by the public key the workflow
pins; only the package jobs write it, on a push to `main` alone, naming the environment `cachix` that only `main` may
deploy to, the token given to their push step alone. A cache that is down or slow fails no job: Nix builds what it
cannot fetch, giving up on a cache it cannot reach after 5 s and on a download that stalls after its own timeout, and a
failed push is not the job's failure. A cold cache (empty, or after a
change to `flake.lock`, `flake.nix`, `nix/package.nix`, the lockfile or a manifest; the loop never names a package job cold, as Cachix says nothing of what it served) costs one run its dependencies' build,
about 220 s. A loop step runs `origin/main`'s copy in its own process (one node, one
`git cat-file --batch`); a copy that fails to load ends the step with exit status 3, naming the file that failed.
