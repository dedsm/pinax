# EP16: The build loop

## When it is done

The loop's own changes, from the retros' proposals that were accepted (by the owner, or by the driver where one only mends a plain fault: ST235), are built through `/pinax:feat` like any story: the
tally prices its moves honestly, a published-language change that leaves the glossary unchanged is named to its reviewer, the
tally measures what the cache lifetime should be, and a retro or a specs-only change never counts as a build. The
loop runs at once all that judges a change, once its code is ready: CI's whole suites, which run nowhere else, and
its reviewers, followed by one command that says each result as it comes, ends within 50 minutes and lands the change once all have
answered; it knows a landed story, judges a story's size by what it risks and
holds rather than its lines, keeps every story a black-box slice, counts every read, and takes the published language's
paths from the architecture declaration instead of a copy, holding every published part to the files and to the glossary.
The tally sees every landed build at its true cost, a rebase that leaves the change as it was keeps its red proof and its
reviews, a runner shortage never reads as a failure, the gate shows every test change made after red, and a change to the declaration is reviewed with the
architecture lens. What the loop costs, how long it takes and which defects reach `main` are measured as it is now, no landed change of it by itself (D-087), and no loop proposal, and no revert of a loop change, lands without the owner: the driver may accept a proposal that only mends a plain fault and write its story, and none is built before a person says so (ST235); each build's report sets what was predicted beside what happened; and a story's risk, and its size's reason, are declared when it is written, read from `origin/main`, and re-rated from its code.
The builder is given the files it would read and each reviewer the diff it reads; the numbers count each build as it
ran, name a single severe event, and call no run landed before its CI passed; and a fix that changes the map is read by
the architecture reviewer again, while naming a published file is bookkeeping, not a map change. A story declares the
contexts it works in rather than predicting its files, and the builder's Read list is computed from `origin/main` when
its build starts. Each report counts its own run alone, the loop's tests run by step, in parallel and once a gate, and health measures
each size against Pinax's own builds. The specs name their units as the usual agile usage does, under letters never
used before, and every past record stays readable through one mapping (D-012). The check and CI run their independent
parts side by side, the program's tests on Linux and macOS and the loop's on Linux alone, and CI's time is a measure the loop records for every build,
flags when it rises, and asks every change about; CI's Nix jobs fetch
what a binary cache holds, trusted by its key alone and written only by runs on `main`, its token held by an
environment only `main` may use once the owner moves it there. The builder is given what it must read word for word
and an outline of the rest, reads large files by range and known reads together, and is started at the model and
effort its brief sets; a story whose CI went red lands through its fix, an answer survives a rebase, red never counts
a test's setup, two lanes never share a decision's number, CI's and the check's time are read per job and like for
like, and the tests reach their sandboxes through a link, as macOS does. Brain maps what Pinax does, never how: a
story cites brain's lines as the behaviour to match, the builder and the reviewers ask what a tool already does, a
refactor that swaps our own code for one is built through the loop, and the loop's tests run only when the loop
changes. The loop reads one shape of its records, the epics through one reader and the tree through the declaration
alone; every measure names the decision it serves or goes, the check's phases are timed by their own CPU and CI's
cold caches read from the caches. The builder's reading before its tests goes to a scout on Haiku that hands it where each
thing is, tried on a few M builds and judged against the builds before it.

## Acceptance criteria

- **AC1** `check`: (ST48) The tally prices a move that gives a role its facts from a script by the requests it would
  remove (their cache reads and output at the role's prices, and the cache write of the facts added), not by the
  share of calls times the role's dollars (proposal P2).
- **AC2** `check`: (ST48) The brief reports a spec gap when a story's Files change the published language (a command,
  flag, exit or refusal code, store file, contract or hook protocol: by a path table in the loop's config, which ST50
  replaces with the published parts each context of the declaration owns, AC12) and do not list
  `docs/design/architecture/glossary.md` (proposal P3). ST65 replaces the Files here with the diff, AC45.
- **AC3** `check`: (ST48) The tally records, for each build, the builder's longest wait between two requests and what
  its cache writes would have cost at the 5-minute rate against what they cost, so a later retro can choose the cache
  lifetime from five runs (proposal P4).
- **AC4** `check`: (ST48) A specs-only change sent through the loop (a retro's proposals, an epic edit) is reported as
  what it is, not as a feat build, and its report counts only its own session's work since it began; `health`, the
  tally's builds and the retro rhythm count landed stories only, never a stopped run or a specs-only one.
- **AC5** `doc`: (ST48) The epics index says that a story whose Files change the published language lists the
  glossary too (proposal P3). ST65 replaces it with AC46: no story lists files, and the gate names a published file the
  change touches without the glossary.
- **AC6** `check`: (ST48) A brief written right after another story landed (HEAD equal to `origin/main`, no brief of
  its own yet) takes its risk from its own Files, never from the previous story's diff. ST65 replaces the risk from the
  Files with the declared call alone, AC44.
- **AC7** `check`: (ST49) The command that follows CI returns within its bound, 50 minutes (240 s until ST159, when a cache
  lived five minutes): what has not answered is named, and the same command takes it up again (proposal P5).
- **AC8** `check`: (ST49) Once a story's pushed head is in the base, `next` says the story landed and points at the
  next ready story, never at rebuilding it (proposal P6). Since ST235 it points at `drive/next`, whose ready stories are
  those a person said to build.
- **AC9** `check`: (ST49) The gate reports one size number, the lines of code and of tests together, for the
  builder and the review brief; it measures the loop's own scripts and tests too; and no line count refuses or flags
  a story. The brief reports the contexts a story's Files reach, from the declaration, beside its size (proposal P7,
  as it was decided: size is what a story risks and holds, not lines). ST65 replaces the contexts the Files reach with
  those the story declares, AC44.
- **AC10** `check`: (ST49) The tally counts a file read through `rtk read` as a read (proposal P9).
- **AC11** `check`: (ST49) The brief flags a story of Pinax whose done check runs anything but black-box tests and
  `scripts/dev check` (a crate's own tests, under `crates/*/`), and the spec reviewer judges slicing by the epic
  format's "Slicing": each story a vertical slice seen through `pinax`, its tests naming no crate's internals.
- **AC12** `check`: (ST50) Each context of the architecture declaration names the published-language parts it owns.
  The brief's glossary gap and the contexts it reports beside a story's size follow a table archcheck derives from the
  declaration, never a copy kept in the loop's config, and `scripts/dev check` fails when that table is stale against
  the declaration (proposal P8).
- **AC13** `doc`: (ST50) A decision record says why the declaration gains the published parts each context owns.
- **AC14** `check`: (ST54) archcheck holds a published path to an existing file once its crate exists (a note before),
  every fact the glossary pins has a context publishing it, the parts express environment variables and the version
  output, and archcheck refuses an unknown key in a context and a glossary path that does not exist; a black-box test
  plants each rule's break. D-005 says a part may be split between contexts and an adapter may publish.
- **AC15** `check`: (ST57) Every landed run's report is also kept in the clone's shared git directory, so the tally
  reads a build whose worktree is gone; a spec run is charged from its first edit of a changed path or its first commit,
  never from a shell command that only names the path (proposal P10).
- **AC16** `check`: (ST57) After a rebase that leaves a change byte-identical, `next` asks for neither red nor the
  reviews again, and a spec run keeps its records; a change pushed outside `loop.mjs push` still gets its CI verdict
  and report once it is in the base. The gate runs again on the rebased head (proposal P11).
- **AC17** `check`: (ST57) `ci` reads each run's jobs: a job cancelled before any step ran, for want of a runner, is
  rerun once and the verdict stays open, never "CI failed"; its text shows each job queued, running or done
  (proposal P12).
- **AC18** `check`: (ST57) The gate lists every test path changed since red, fixtures and the harness included and
  named as such (proposal P13).
- **AC19** `check`: (ST57) A change, a story's or the specs', that touches the declaration or its check
  (`architecture.toml`, `tools/archcheck/**`, a `clippy.toml`) needs a review by an architecture reviewer (Opus) on
  AGENTS.md rules 1 to 5, the declaration against the code, the generated files and a decision record in the same
  change, before it is ready (proposal P14).
- **AC20** `check`: (ST58) Before the retro's proposer proposes, a script gives it each file of the loop with the
  guarantees it enforces (red, the gate, review, ready and push, ci, the done check, the risk floor, the judge), and
  `retro facts` gives the same for any path. Each recorded proposal names the files it would touch, with the script's
  facts for them, its expectations in the tally's units (a size, dollars or minutes, a change per build) and its
  advice (obvious or design, with a reason). A block in which a proposal lacks them is refused, and none of it is
  recorded. Every proposal waits for the owner, whatever its advice, but one that only mends a plain fault, which the driver
  accepts and writes as a story; none is built before a person says so (ST235).
- **AC21** `check`: (ST58) Once five builds of a size have run on a landed loop change (a story whose commits change
  the loop), the tally sets them against that size's builds before it. It compares dollars and minutes, and three
  quality signals: review findings per build by severity (critical and high apart), CI runs red on the pushed head,
  and defects later found in their landed code (a fix's `Fixes-story:` trailer). A cost or time past the health
  threshold, or any quality signal past its own, is named a regression with both sides. Each proposal's expectations
  are set against what was measured. Changes that share a window of builds are named as a set. Nothing reverts itself.
  ST66 counts the findings signals from the general reviewer alone and sets windows by size and declared risk, AC51
  and AC52.
- **AC22** `check`: (ST58) Each build's report sets what was predicted beside what happened: the brief's risk and
  triggers against the diff's, the declared size beside the measured lines, and the declared size's baseline against
  the build's cost. The tally names a risk trigger predicted over or under its diff in two builds or more. ST65
  replaces the triggers predicted from the Files with none, AC44: the misses count only the reports that predicted
  some.
- **AC23** `check`: (ST60) The brief reads a spec's `Risk: high.` only as a sentence outside a code span.
  `review record` refuses a finding with no title or with a severity outside critical, high, medium and low, and asks
  for the review again. Red counts only a failed assertion as red: a failure raised while a test was being set up (its
  sandbox, git identity, GnuPG home, or the binary) is not red, and is named.
- **AC24** `doc`: (ST58) AGENTS.md's Commits says that a fix of code an earlier story landed carries
  `Fixes-story: <that story>` beside its own `Story:`, and the loop's README says loop changes are judged and wait for
  the owner.
- **AC25** `check`: (ST59) The brief takes a story's Risk (its level and reason) and its Size (with any reason) from
  `origin/main`'s epic, never from the checkout's. It refuses a story with no Risk, or a Risk with no reason, naming
  what is missing. A size with no reason is a gap it names. What runs before the code (the builder's effort, a
  reviewer of the tests at high risk) follows the declared risk, never below what the diff already triggers or a
  spec's own `Risk: high.`.
- **AC26** `check`: (ST59) The general reviewer is given the declared calls with their reasons, the risk the diff's
  paths trigger, the lines measured and the contexts the diff reaches, and it re-rates the size and the risk, each
  with a reason. `review record` refuses a general review without the re-rating. After the code, the risk is the
  highest re-rating, never below its floors, and the security reviewer and the reviewer of the fixes follow it. The
  spec reviewer judges each story's calls and their reasons against the epics index.
- **AC27** `check`: (ST59) Each report holds the declared size and risk with their reasons beside the re-rated ones
  with theirs, and the tally names a declared size or risk that its re-ratings set lower or higher in two builds or
  more.
- **AC28** `doc`: (ST59) The epics index says how a story declares its risk and its size's reason, and D-007 says why.
- **AC29** `check`: (ST61) The epic reader reads a criterion, a field and a Files entry whole when they wrap onto
  lines indented under them, as the epics wrap them (a criterion by two spaces, a Files entry by more than its own
  dash), so every brief carries each criterion as written; a list item is never taken for a continuation. ST65
  replaces the Files entry with the Contexts and Read lines, AC41.
- **AC30** `check`: (ST62) The brief gives the builder, in one file its output names and the feat skill has it read
  before any other, the story's own section of its epic, the current text of each file its Files list, and the lines
  of brain.py its `Brain's behaviour (brain.py lines):` line cites (`Ports` before ST78), each with its line numbers. A file or a cited range up to 32 KB is
  given whole; a larger one to its first 32 KB, cut at a line's end, with its line count and the line it stopped at;
  once the whole reaches 96 KB, the files left are named with their size and line count alone. A path the Files list
  that does not exist yet, a directory and a binary file are named as such, never printed; brain.py not where the
  loop's config says is named, and the brief goes on (proposal P16). ST65 replaces the text of the files the Files list
  with the Read list it computes, AC42.
- **AC31** `check`: (ST62) Each reviewer's brief, a story's and a change to the specs' alike, inlines the diff of the
  range it reviews (the whole change, the tests commit, or the fixes since the last review), bounded per file and in
  all as AC30 bounds the brief's files, each file cut or left out named with the `git diff` that shows the rest
  (proposal P16). ST217 ends it: no brief holds a diff, AC217b.
- **AC32** `check`: (ST63) Each report takes every role's model and effort from its transcript, request by request: how
  many requests ran at each model and effort, beside the model and effort the brief set the builder. A build any of
  whose builder requests ran a model other than the configured one is kept out of health, the size baselines, the
  effort trial, the judge's verdicts on loop changes and the verdict on a role's model, and the tally lists it apart
  with its split. A report written before is read from its transcripts while they remain (proposal P28).
- **AC33** `check`: (ST63) The effort trial counts a build only when every builder request of its transcript ran at the
  trial's effort, and the brief keeps putting XS and S stories in the trial until that many builds have. Nothing in the
  loop sets a session's effort, so the report and `next` name a build whose builder ran at an effort other than the
  one briefed, with its split, and health says how many of the trial's briefed builds ran off its effort (proposal P20).
- **AC34** `check`: (ST63) The judge names a regression at the first critical or high finding, red CI run on the pushed
  head or defect later found in a window of builds: those three signals' thresholds go from 0.2 to 0, still crossed
  only by a rise past them; findings keep their threshold of 1 (proposal P23).
- **AC35** `check`: (ST63) `report --status landed` refuses (exit 2), naming the step the change is at, a run, an
  story's or a change to the specs', whose CI on its pushed head has not passed: still running, rerun for want of a
  runner, failed, or not yet seen.
- **AC36** `check`: (ST64) Once the architecture reviewer has read a change, a story's or the specs', a fix after its
  review that changes the declaration, its check or a decision record calls it again, on the fixes since its review
  with the findings so far, before the change is ready. A review first due after the fixes (the security reviewer a
  re-rating called) never stands in for the reviewer of the fixes, and a critical or high finding fixed in any record,
  the tests reviewer's included, calls the reviewer of the fixes (proposal P27).
- **AC37** `check`: (ST64) The general reviewer's brief asks for its re-rating flat in its findings block (`size`,
  `size_reason`, `risk` and `risk_reason` beside `findings`), and `review record` still reads a nested `rerating`. A
  block that does not parse is reported as one, with the parser's message, apart from a review that ended with no
  block (proposal P29).
- **AC38** `doc`: (ST64) AGENTS.md rule 1 and D-005 say that naming a file in a context's published part is rule 7's
  bookkeeping, done in the story whose finding asks for it, not a change to the map: a context, its paths, what it owns,
  what it reads and the outside systems it uses stay the map, and changing any of them still takes a decision record
  and a second reviewer (proposal P31).
- **AC39** `check`: (ST64) The general reviewer's brief lists each file the change touches in a context that owns
  published parts which none of that context's parts names (proposal P31).
- **AC40** `check`: (ST64) The loop's risk table counts a decision record (`docs/design/decisions/**`) in its
  architecture row, so a change that writes or amends one calls the architecture reviewer at its first review.
- **AC41** `check`: (ST65) The epic reader returns each story's `contexts`, the names its `Contexts:` line gives, in
  place of `files`, `commands`, the verbs its optional `Commands:` line names, and `read`, each path its optional
  `Read:` line names with its reason. An open story with no Contexts, with a name the declaration does not hold (named,
  beside the names it holds), or with a Files list is a problem of its epic; a done story's Files are history, neither
  read nor required.
- **AC42** `check`: (ST65) The brief computes the builder's Read list from `origin/main` when it runs: for each command
  on the story's Commands line (each a verb the glossary's Command-line surface lists, its `· verb` entries included, or
  one the story adds; prose never counts), the verb's module under `crates/pinax-cli/src/cmd/` when it has one, the
  verb's entry in the Command-line surface and the glossary's paragraphs naming it; the brain.py lines its `Ports
  (brain.py lines):` cite; the files its Read line names; then, for each declared context in the declaration's order,
  its crate root, the file declaring each port the declaration gives the context, wherever the port's `defined_in`
  places it, and the files its published parts name. A helper module under `cmd/` (`json.rs` and the like) is never a
  command. Each file is given once, only if it exists at `origin/main`, bounded as AC30 bounds the brief's files, and
  the facts file prints the list where it printed the Files' text; the same story on the same `origin/main` gives the
  same list.
- **AC43** `check`: (ST65) archcheck's derived table gives each context's crate and the names of its ports, and
  `scripts/dev check` fails when the table is stale against the declaration.
- **AC44** `check`: (ST65) The brief reports the declared contexts beside the size and predicts no risk from paths: it
  computes no triggers from a list of paths, the reviewers paths call come from the diff's paths alone, a report
  predicts no triggers, and the tally's trigger misses count only the reports that predicted some.
- **AC45** `check`: (ST65) The gate and the general reviewer's brief name each file the change touches in a published
  part when the change leaves the glossary unchanged (AGENTS.md rule 7), as a fact, never a refusal; the brief no
  longer looks for the gap in a list of paths.
- **AC46** `doc`: (ST65) The epics index's Format has the Contexts field and the optional Read field in place of
  Files, and its size guidance reads the Contexts line; every open story carries a Contexts line and may carry a Read
  line, with what its Files said beyond their paths in its prose, and none carries a Files list; D-010 says why, and
  D-005 and D-007 point at it where they relied on Files.
- **AC47** `check`: (ST65) The brief refuses a story, as not ready and naming the path, whose Read line names a file
  that does not exist at `origin/main`, so a stale entry is caught when the build starts.
- **AC48** `check`: (ST66) A report counts its own run: an agent from its first request, never its transcript's first
  line; a feat build from its first brief in the session, less the span of any other run nested in it; a change to the
  specs from its own first event (its first edit of a changed path or its first commit, AC15), never from the end of
  another run's report. A later report of a run never starts later than an earlier report of it (proposal P32).
- **AC49** `check`: (ST66) The session's other runs are read from the reports kept in the clone's shared git directory
  (AC15), not only from the live worktree's events, so a run in another worktree of the same session is neither charged
  to this one nor charged from the session's start (proposal P32).
- **AC50** `check`: (ST66) A report written before AC48's span is read by the tally from its transcripts while they
  remain, by the same span the report computes, and never rewritten. A report whose transcripts are gone is counted
  as it was written, and the tally names it (proposal P32).
- **AC51** `check`: (ST66) The judge's findings signals (findings per build, critical and high among them) count the
  general reviewer's findings alone. Each report records its findings by reviewer kind and severity, an earlier one
  read from its review records while they remain, and the tally shows each other kind's findings per build beside
  them, apart, never as a regression (proposal P33).
- **AC52** `check`: (ST66) The judge sets a change's builds of a size and declared risk against the builds of the same
  size and declared risk before it (a build from before risks were declared, by the risk its brief ran at), each pair
  a window of its own. A window is judged once each side holds the judge's `least` builds (5); a thinner one reads too
  early, naming the builds each side holds, and never falls back to a window that mixes risks (proposal P33).
- **AC53** `check`: (ST66) The loop's tests are split by step (red, the gate, review, ready and push, ci, report and
  tally, the brief), a step in more than one file when its tests pass the bound, over one shared harness module that is
  not a test file. Every test of `loop.test.mjs` keeps its name and its assertions, and none is lost. Each file of the
  test folder is within the brief's per-file bound (`bounds.file`, 32 KB), and a loop test, reading the bound from the
  loop's config, fails when one passes it (proposal P34). Since ST217, which ends the brief's bound, the bound is the config's
  `testSteps.file`. Since ST250 `scripts/check.d/loop` refuses a file past it, at a gate as in CI, and no test does.
- **AC54** `check`: (ST66) Red runs only the loop's test files a tests commit changes; `scripts/check.d/loop` runs every
  test file of the folder at once, in parallel, each file's throwaway clones apart from every other's; and the gate
  names a change to the harness module since red as the harness (AC18, proposal P34).
- **AC55** `check`: (ST66) `scripts/dev check` writes JUnit reports of the tests it runs (cargo's and the loop's), as
  `scripts/dev test --junit` does, where the gate reads them. The gate counts the full check's pass for a done command
  `scripts/dev test <paths>` when the check passed at the same commit and its own JUnit reports of that run name every
  test file those paths hold, and records the command as reused with those files. A done command any of whose files the check's reports do not
  name runs as before. What the check ran is read from its own run, never from a second list (AGENTS.md rule 4,
  proposal P35).
- **AC56** `check`: (ST66) Health reads each size's baseline from the loop's config as recorded there, with the date,
  the loop commit whose tally computed it and the builds it was taken from, and names them; a provisional baseline (a
  size with fewer than five landed builds) settles at the median of its first five once it has them. The judge, which
  sets builds against builds and never against a baseline, moves no verdict for a baseline.
- **AC57** `person`: (ST66) the owner checks, after the build, that the tally counts ST64's report as ST64's builder and
  reviewers ran (about $11.47 and 62.7 minutes) and the spec runs' as their own work and their reviewers
  (spec-1d3c9a3bf691 no longer from its session's start), as AC48 to AC50 correct them (proposal P32).
- **AC58** `person`: (ST66) the owner checks the baselines the story records: for each size, the median dollars and minutes
  of its landed builds on the builder's configured model (as the tally counts them, AC4 and AC32) as AC48 to AC50
  correct them, in place of Proofhouse's values; a size with fewer than five such builds the median of those it has
  (Proofhouse's value while it has none), marked provisional; and the verdicts past retros recorded left as they were.
- **AC59** `check`: (ST67) The specs are read from `docs/design/epics/`, one file `epNN-<name>.md` per epic (today's
  story), the index and the template beside them, by `scripts/dev epic <epic id | path | next> [--story <id>]`: an
  epic is `# EPn: <title>` with its `## Stories`, each `### STnn: <title>` (today's epic), each criterion tagged
  `(STnn)`, this story's own criteria among them as `(ST67)`, and the reader's JSON, usage and problems name the epic
  and the story to build in those words. Story ids are unique across every epic. `scripts/dev story` is gone (D-012).
- **AC60** `check`: (ST67) `/pinax:feat <epic> <story>` (`/pinax:feat EP6 ST12`) and `/pinax:review` take the new ids;
  a new run's records are under its ST id and their fields name its story and epic in the new words; the brief and red
  ask for, and the tally, the judge and the defect count read, the trailers `Story: <ST id>` and
  `Fixes-story: <ST id>`; `retro decide <id> --accept` takes an ST id (D-012).
- **AC61** `check`: (ST67) What was written before the rename is read through the mapping (`Enn` as `STnn`, `Sn` as
  `EPn`), never rewritten: a commit's `Epic: E12` as `Story: ST12` and `Fixes-epic: E12` as `Fixes-story: ST12`, a run
  directory named by an E id and a report or shared report carrying old ids as that ST id's, a proposal accepted into
  an E id as accepted into its ST id. The tally over the same history counts the same builds, costs, defects and
  verdicts before the rename and after it, each keyed by its ST id. One module of the loop holds the mapping (`Sn` →
  `EPn`, `Enn` → `STnn`, `Epic:` → `Story:`, `Fixes-epic:` → `Fixes-story:`), and every reader of an id or a trailer
  (the tally, the judge, the defect count, the proposals, the records, the reports, the brief, red) and the rename
  script derive from it, keeping no copy of their own (AGENTS.md rule 4, D-012).
- **AC62** `check`: (ST67) A build that crosses the rename completes: a run whose brief, records and tests commit the
  loop wrote in the old words (`tmp/loop/E67/`, `Epic: E67`, its section in `docs/design/stories/` at `origin/main`)
  is found, gated, reviewed, pushed and reported as ST67's by the renamed loop for as long as `origin/main` still
  holds the old layout.
- **AC63** `doc`: (ST67) Every living document speaks the new words and ids: the epics, their index and template, the
  glossary's ids, AGENTS.md (its table, Commands and Commits: `Story: <id>`, `Fixes-story: <that story>`), the loop's
  README, skills and plugin description, and `tools/archcheck` (its comments and its table text). Decision records, the
  proposals' past text, and the prose of E67's section and of its criteria, which describe the rename in the words
  before it, stay as written, while E67's heading, the ids of its fields and its criteria's tags are renamed like
  every other; only product crates, their tests and the harness keep the old ids their comments cite, read through
  the mapping. The prose is renamed by a deterministic script committed with the change as a tool of the build,
  `scripts/d012-rename.mjs`, cited from D-012, which, run again on the renamed tree, refuses and changes nothing
  (D-012).
- **AC64** `person`: (ST67) the owner reads the renamed specs, the index and AGENTS.md's Commits after the build and finds
  no swapped word that reads wrong (a quotation, a word the script should not have touched), and runs the next
  `/pinax:feat` and `/pinax:retro` in the new words.
- **AC65** `check`: (ST68) A loop step costs about half of what it did, measured by the loop's tests: each step still
  runs the loop's scripts as `origin/main` holds them, its output and exit status as before, and a base copy that fails
  to load ends the step with exit status 3, naming the file that failed.
- **AC66** `check`: (ST68) The conformance checks that need nothing the check builds (the loop's tests; a check says so
  in its header) start with the full check, beside formatting, clippy, the build and the tests, and each prints its
  output in its turn; a failure anywhere ends the check and every check still running, no process left behind; the
  loop's JUnit report is written whole or not at all, so the gate never reads part of one. The runner of the
  conformance checks is a script of its own that `scripts/dev check` calls, so the loop's tests drive it on planted
  checks and a planted failing phase.
- **AC67** `check`: (ST68) `scripts/check.d/loop --shard <i>/<n>` runs the i-th of n shares of the loop's test files
  (or of the files given), the n shares together running every test file once, proven by a loop test on planted test
  files; `scripts/dev check --without <check>` leaves that conformance check out and says so, proven on the runner
  (AC66); a name that is no check is a usage error.
- **AC68** `person`: (ST68) The `ci` step's listing of the pushed head's jobs shows CI running the loop's tests in jobs
  of their own (one on Linux, as many shares on macOS as keep a run within GitHub's macOS runners) beside
  `scripts/dev check --without loop` on each platform, and the flake's checks in a Linux job of their own, every job
  passing; together they run every test and lint on both platforms, and no job runs another's work after its own.
- **AC69** `person`: (ST68) CI caches compiled dependencies with `Swatinem/rust-cache`, keyed by the lockfile, the
  manifests and the toolchain, in place of the `actions/cache` of `~/.cargo/registry`, `~/.cargo/git` and `target`,
  which never refreshed once its key hit; the Nix store is not cached (measured: its restore cost what it saved). Seen
  in the pushed head's run: the cache restored in seconds, and a run after a lockfile change rebuilt once.
- **AC70** `doc`: (ST68) AGENTS.md's Commands and `scripts/check.d` row, and the loop's README, give `--without`,
  `--shard`, the header that starts a check beside the build, and which CI job runs what.
- **AC71** `person`: (ST68) the owner runs `scripts/dev check` on a Mac, a failing formatting check among its runs, and
  finds the loop's tests run beside the build and stop with it, no process left behind.
- **AC72** `check`: (ST69) The `ci` step records, for each run on the pushed head, the run's wall time and each job's
  name, start, end and wall, and whether the run's compile cache was cold (the lockfile, a manifest or the toolchain
  changed since the base, as the cache's key reads them); the report keeps them, and a report written before this
  story records none and is read as such.
- **AC73** `check`: (ST69) The tally sets CI beside dollars and minutes for each build: the run's wall, its longest
  job, each job's wall, and the full check's wall per phase (AC74); health keeps a CI baseline (the median run wall
  of the last landed builds, recorded with its date as the dollar baselines are) and flags a build whose run wall
  passes it by the config's threshold, any job past the config's ceiling (ST102 replaces it with a warm job past its own
  median by the threshold, the ceiling a printed target), and a loop shard longer than the longest
  other job; a cold-cache run is named and left out of the baseline and the flags.
- **AC74** `check`: (ST69) The gate records the full check's wall per phase (formatting, clippy, the build, the tests,
  the doctests, each conformance check), and names the phases that grew past the config's threshold against the same
  phase in the base's last gated build, so a slow test shows in the build that added it.
- **AC75** `check`: (ST69) The closing reviewer's brief asks whether the change adds time, giving, from CI's first run of
  it, as far as that run had come when the fixes were pushed, the wall of the tests it adds and each job's against its median (AC159i, AC179d), and the unit costs the config records as ST68 measured them, each with the platform it was
  measured on (a loop step about 130 ms and a test world about 175 ms of CPU, on Linux, the test world measured again
  by ST71 at about 25 ms, each unit dated; a black-box test that starts the binary about twice as costly on macOS as on
  Linux); added time is a finding like any other, answered before a
  landing.
- **AC76** `doc`: (ST69) AGENTS.md and the loop's README say that CI and check time are measures every change answers
  to, where the loop records them and what flags a rise.
- **AC77** `check`: (ST70) The flake's package builds the crates' dependencies apart from Pinax's own source, and the
  package and the flake's checks reuse that build: `scripts/dev check --nix` passes.
- **AC78** `person`: (ST70) In the pushed head's CI run, the package jobs fetch the dependencies' build from the
  binary cache `dedsm-pinax.cachix.org` and build Pinax alone; CI trusts only the cache's pinned public key
  (`dedsm-pinax.cachix.org-1:DPl6UdGwvhXgUAO+w1VDLhMCdMTpXi8ZgADNdqcTsfE=`); only a run on `main`, after a merge
  or at the hour (a Mac asked for when the cache lacks the package: ST151), writes to it, never a pull request's; a
  Cachix failure or outage never fails a job, which then builds what it cannot fetch. The owner reads it in the run's logs.
- **AC79** `person`: (ST70) `CACHIX_AUTH_TOKEN` is held only by a GitHub environment that only `main` may deploy to,
  and the repository holds no secret of that name, so no pull request's job, from this repository or a fork, can read
  it. The writer job names that environment; until the owner moves the token into it, the job reads the repository
  secret, which any job in this repository could read, so the build neither waits for the move nor checks it, and the move needs no change
  to the code. The owner reads the repository's environment settings once it is moved.
- **AC80** `doc`: (ST70) AGENTS.md, the loop's README and CI's workflow header say what the cache holds, who writes
  it, the key CI trusts, that nothing outside CI uses it, and what a run does when it is down or cold.
- **AC81** `check`: (ST71) `.github/tools.env` names the bash the flake pins (`GNU_BASH`), and the SHA-256 of each
  file CI downloads instead of installing it (the bash source and its patches, node's archive for each platform),
  written by `scripts/check.d/tools --write` from the dev shell's pins and checked by `scripts/check.d/tools` like
  every other line; never a sum fetched beside the file it checks.
- **AC82** `person`: (ST71) In the pushed head's CI run, the macOS jobs build that bash once and keep it in GitHub's
  cache, and take node from nodejs.org, each download checked against its pinned SHA-256 (AC81) and refused on a
  mismatch, in place of Homebrew and `setup-node`. The owner reads it in the run's logs.
- **AC83** `check`: (ST71) The loop's tests copy each test's world from a template built once per test file, and every
  test stays isolated: a loop test shows one test's change to its world unseen by the next; the config's unit cost of
  a test world, which the general reviewer is given (AC75), is measured again and recorded with its date.
- **AC84** `doc`: (ST71) AGENTS.md and CI's workflow header say what CI downloads, where from, and the pinned sums it
  checks.
- **AC85** `check`: (ST72) The builder's facts file prints whole only what it must work from word for word: the
  story's section, the glossary's text of its commands, the lines of brain.py its Ports cite and the files its Read
  line names. Every other file it computes (each declared context's crate root, ports and published files) it gives as
  an outline: its path, size and why, and its public items (a Rust file's `pub` items, a script's exports) each with
  its line number, never its text; a generated file (a `clippy.toml`, the loop's `declaration.json`) by its path and
  size alone. The file stays within 32 KB; a Read file past that is outlined and named so. The loop's tests show it on
  a planted checkout.
- **AC86** `check`: (ST72) Each outline is computed from the file as `origin/main` holds it when the brief runs
  (D-010), never written ahead or by hand, so a story that changes a file is outlined from what the base holds.
- **AC87** `check`: (ST72) The report records the builder's reading before its first write, through any tool (an Edit
  or Write, or a shell command that writes, as `sed -i` or `python3` do): its context there less its opening context,
  the requests it took, the bytes of the facts file it read, and the bytes it read again of files the facts file
  printed whole; the tally sets them by loop change beside dollars.
- **AC88** `doc`: (ST72) The feat skill and the loop's README say what the facts file prints whole, what it outlines,
  and that the builder opens an outlined file at the ranges it needs.
- **AC89** `check`: (ST73) In the loop's sessions alone (a builder and the reviewers it starts, never a session the owner
  starts outside the loop), reading a file over about 32 KB whole, by the Read tool without a range or a shell command
  that prints it whole, is refused with its remedy (search it, then read the range); a ranged read passes, and so does
  the read an Edit needs before it, made by range.
- **AC90** `check`: (ST73) The tally counts, for each role of each build, the read requests that directly follow
  another read request (P43's measure: a request whose every tool call only reads, after one that did too), and sets
  them by loop change beside dollars, so the next retro sees whether reads went together.
- **AC91** `check`: (ST73) The loop gives the command that starts a build session: `loop.mjs start <epic> <story>`
  prints the session's command line, `claude` with the model and the effort the brief sets the story (its declared
  risk's, or the effort trial's for an XS or S story while the trial runs), and `/pinax:feat <epic> <story>` as its
  first message; the loop's tests show each case.
- **AC92** `doc`: (ST73) AGENTS.md and the loop's README say that a build session is started by that command, and why:
  nothing inside a session can change its effort, so the trial and the risk's effort hold only when the session starts
  at them; the feat skill and the reader agent ask the builder and the reviewers to issue together the reads they
  already know they need, as several tool calls in one message or one shell command that prints several ranges,
  because each request re-reads the whole context (AC90 counts it); the retro skill's steps give the proposer the
  brief `retro brief` writes, as the loop records it, never a prompt of their own.
- **AC93** `check`: (ST74) After a red CI run on a story's pushed head, `next` names the fix's steps (gate, the fix
  reviewer on the commits since that head, ready, push), the fix commits carrying `Fixes-story` and the story's trailer;
  the loop's landing follows the newest head it gated and the base holds, patch-equal ones included, and `ci` follows
  that head; the story reports landed once its newest head's CI passed, its `ci.red` keeping each red head, and counts
  in health, the baselines and the judge as any landed build.
- **AC94** `check`: (ST74) A red run whose failing jobs fail at a head another run pushed (a run stacked on it) is
  named as that run's, not this one's: `next` waits for the base's CI to pass again and then follows its own head,
  never asking this run to fix another's change.
- **AC95** `check`: (ST74) An answer to a finding names its fix by commit; after a rebase, `next` and the reviewers'
  briefs name each fix by the commit that holds it now (by patch identity), and an answer whose commit the branch no
  longer holds, by hash or by patch, is refused as stale before `ready`, naming the finding.
- **AC96** `check`: (ST74) A test that fails while it is set up is never counted red: the harness's helpers that build
  a test's world fail with a message the config's `red.setup` names, and red counts such a failure as setup, with the
  test named, as it counts a collection error; a failure on an assertion past setup is still red.
- **AC97** `check`: (ST74) The gate refuses a decision record (`docs/design/decisions/d-NNN-*.md`) whose number
  `origin/main` already holds in another file, naming both files, so two lanes that took the same number find it at
  their gate, not after a rebase.
- **AC98** `check`: (ST76) `scripts/dev check --tests-share <i>/<n>` runs the i-th of n shares of the workspace's
  tests (nextest's partition), every test in exactly one share of n, as `scripts/check.d/loop --shard <i>/<n>` runs the
  loop's (AC67); the loop's tests show that the shares together list every test once.
- **AC99** `check`: (ST76) A CI job is named cold by its own cache alone: a check job only when its toolchain changes
  or `Cargo.lock` changes a package it already held (an added package or crate keeps its previous cache warm), a
  package job only when its Nix inputs change; health flags a warm job past the ceiling even in a run where another
  job was cold (ST102 replaces the ceiling with the job's own median).
- **AC100** `check`: (ST76) The gate sets a phase's time against the base's only when both were measured in the same
  checkout with a warm build, and records the machine's load beside each; a phase measured cold, or under a load
  past the base's same phase by more than the config's bound (the one-minute load carries the check's own earlier
  phases, which raise both alike), is named so, never flagged as grown.
- **AC101** `check`: (ST76) The harness reaches each test's sandbox through a symbolic link (the store, HOME and
  GNUPGHOME given under the link, the real directory elsewhere), so code that resolves links names another path on
  Linux as macOS's `/var` → `/private/var` does; a test shows a path resolved through the link refused or named as the
  store's, and every black-box test passes under it.
- **AC102** `person`: (ST76) In the pushed head's CI run, the macOS check runs in two jobs, each a share (AC98), and the
  `ci` step's record lists both with their walls (AC72). The owner reads it in the run's record.
- **AC103** `check`: (ST78) Every story's line citing brain is `Brain's behaviour (brain.py lines):`, and no epic, the
  template or the loop holds `Ports (brain.py lines):`; the facts file finds the line by the config's pattern and
  prints the cited lines under a heading that calls them brain's behaviour to match at the published language, never
  code to translate. The loop's tests show it on a planted epic.
- **AC104** `doc`: (ST78) index.md's format names that line and what it cites, each epic's Reference says its stories
  cite the brain.py lines whose behaviour they match, and the feat skill and the builder's brief say: before writing a
  parser, a format, a matcher, a date or path routine, a worker pool or a test helper, use the standard library, a
  crate the workspace has, a maintained crate or a feature of git, git-crypt, gpg or dstask; our own code only where
  none does the job, with the reason in a comment where it is written (AGENTS.md rule 10). AGENTS.md and the loop's
  README say the loop's tests run, in the check and in CI, only when a change touches the loop (AC107).
- **AC105** `check`: (ST78) The general reviewer's and the spec reviewer's briefs each ask "what here does a tool, the
  standard library or a maintained crate already do?", and name a port of brain's internals where one does as a
  finding (the general reviewer in the diff, the spec reviewer in a story that asks for one). The loop's tests show
  the question in each brief.
- **AC106** `check`: (ST78) The epic reader gives a story's Refactor field (index.md, Format), and the loop builds such
  a story: its tests commit, when it has one, holds tests that pass on the code as it is, and red says the story is a
  refactor with no red rather than failing it; the gate refuses its change when it edits or deletes a black-box test
  (`tests/tests/*.rs`) or a golden it did not add, naming each; the brief and the general reviewer's brief name it a
  refactor with the deletion its field names. A refactor whose tests commit holds a failing test (a fix the swap
  makes) is red as any story. `tests/tests/story.rs` shows the field, the loop's tests each case.
- **AC107** `check`: (ST78) `scripts/check.d/loop` runs the loop's tests only when the change touches the loop's paths,
  one list in the loop's config (which the risk table's loop row reads too): against `origin/main` with the working
  tree's changes in a local check, against the pushed range in CI. Otherwise it prints that it skipped them and why,
  and writes no `loop.xml`, which the gate takes as no loop change only when no loop path changed; a change that
  touches the loop runs them all, as before. The loop's tests show both.
- **AC108** `person`: (ST78) In CI, a push that touches no loop path ends its loop jobs (Linux and both macOS shares)
  in a step that says so, in seconds; a push that touches the loop runs them in full on Linux and macOS. The owner reads
  it in two runs' records.
- **AC109** `check`: (ST79) No reader of the loop takes a record, an id, a folder, a trailer or a report in a shape
  from before D-012, P32, P33 or the `kind` field: `loop/mapping.mjs`, `scripts/d012-rename.mjs` and their tests are
  gone, the tally reads each report as it is written (no recount, no fallback), and a record in an old shape is named
  and passed over, never mapped. The loop's tests show it.
- **AC110** `check`: (ST79) No path of Proofhouse's Python project remains in the loop or its config: pytest's node
  ids and report, the precheck step, ruff's and the advisory reports, Touches, `story_criteria` and estimates; red
  reads nextest's and node's JUnit reports alone.
- **AC111** `check`: (ST79) The loop keeps no map of the tree of its own: the config's `domains`, `loop/domains.mjs`,
  the brief's domain sheet and the check that every file of the checkout is in a domain are gone; the loop's own files
  are the config's loop paths (AC107), which the tally's loop changes and the retro's facts read.
- **AC112** `check`: (ST79) The epics have one reader: `scripts/dev epic` gives, for a story, its size and its risk each
  with its reason, its done check's commands (each code span, split at `&&`), its status and its Refactor field, and
  with `--at <rev>` reads the epics as that commit holds them; the loop takes them from it alone and parses no epic's
  Markdown. `tests/tests/story.rs` shows each field and `--at`; the loop's tests a brief and a gate on the reader's
  planted answers.
- **AC113** `person`: (ST79) Before the deletion lands, a throwaway script under `tmp/scratch/` rewrites the kept
  records (the clone's shared reports, each live worktree's reports, and `docs/design/proposals.json`) once into the
  current shape, and the tally run before and after it lists the same landed builds with the same dollars and minutes;
  both outputs are kept in the build's records, and the owner reads them.
- **AC114** `check`: (ST80) Every measure the report and the tally keep is declared once in the loop's config with the
  decision made with it and, where it has one, the point at which it retires; the tally prints each under its
  decision and names one past that point as due for deletion, and the loop's tests refuse a measure the tally prints
  with no entry. The measures ST80's table marks deleted are gone with their tests.
- **AC115** `check`: (ST80) The check records each phase's own CPU (user and system, from bash's `time` over the
  phase's processes) beside its wall, and the gate flags a phase whose own CPU grew past `checkTime`'s threshold
  against the base's same phase measured warm in the same checkout; the machine's CPU and load (`cpu_seconds`, the
  load column of `phases.tsv`, `load_now`, `checkTime.load`, `suite.loaded`) are gone. The loop's tests show a phase
  flagged by its own CPU and one left unflagged under a loaded machine.
- **AC116** `check`: (ST80) A CI check job's compile cache is read, never predicted: warm on an exact hit
  (rust-cache's `cache-hit`), partial when it restored a previous cache under a new key, cold when it restored
  nothing, each from a step after the restore that the `ci` step sees in the job's steps; the prediction from the diff
  (`coldOf`, `pinsChanged`, `lockPackages`, `lockUpdates`) and the config's `ci.cache` are gone, and health leaves out
  of the baseline a cold job alone. The loop's tests show each on planted job steps.
- **AC117** `check`: (ST80) `base()` passes over a push record whose run has a report (stopped or landed) or whose red
  head a later CI run of the base passed, so a stopped run's red push never claims later commits; a review recorded
  again numbers its new findings from the highest id recorded, so no id repeats and an answer reaches its own finding.
  The loop's tests show both.
- **AC118** `check`: (ST80) A risk a story declares above the level its diff's paths trigger is a floor, as those are:
  the general reviewer's re-rating never calls fewer reviewers than it; index.md's Risk says so. The loop's tests show
  ST76's case (declared high for the security reviewer, re-rated medium, the security reviewer still due).
- **AC119** `check`: (ST80) The facts file names, before any file, each published part of a declared context whose
  files do not exist yet at `origin/main` (a context the story creates), with the glossary that lists it, as it names
  an existing context's parts.
- **AC120** `doc`: (ST80) The loop's README lists each measure with the decision it serves and when it retires, and
  AGENTS.md's paragraph on CI and check time says the gate flags a phase by its own CPU and CI's cold job is read from
  its cache.

- **AC121** `check`: (ST86) A scout agent, `.claude/agents/pinax-scout.md`, runs on Haiku with the read tools
  and the loop's read guard. For a build the trial covers (the loop config's `models.scout`: its model, the sizes it
  covers, M alone, and the builds it counts, 3), `next` names a scout step between the brief and the tests, and its
  brief (`tmp/loop/<story>/scout-brief.md`) gives the facts file and asks for a digest of where things are: for each
  thing the story's code will call, extend or follow (the harness's helpers, the closest command of the same kind, each
  declared context's ports and published parts, where each refusal code and config key it touches is declared, a tool
  or crate that already does a job the story needs), its path, its line range and its signature or first line, any
  code quoted only as a command printed it, never paraphrased; brain's behaviour and the glossary's text are not
  restated (the facts file prints them); about 20,000 tokens at most. The loop's tests show the step named and its
  brief written for an M build, and neither for an S build or after the trial has counted its builds.
- **AC122** `check`: (ST86) The report counts the scout as a role of its own (its dollars by kind of token, its
  requests, its model) and, for a build the trial covers, the bytes the builder read before its first write of files
  the digest named, beside the reading before the first write every feat report already keeps (`reading`: its
  requests and its context). The loop's tests show both on planted transcripts.
- **AC123** `check`: (ST86) The scout's measure is declared in the loop config's measures with the decision it serves
  (keeping the scout on Haiku, moving it to Sonnet, or dropping it) and retires at the retro after the trial has counted
  its builds; the tally sets the trial's builds against the M builds before ST86 on dollars, the reading before the
  first write (its requests and its context, from `reading`, which both sides' reports hold) and the general
  reviewer's findings.
- **AC124** `doc`: (ST86) The feat skill's first step says to start the scout when `next` names it and to write the
  tests from its digest, opening only the ranges it will edit; the loop's README names the scout's role, its trial
  and its measure; AGENTS.md's table names the agent's file.
- **AC125** `person`: (ST86) After the first build the trial covers, the owner reads its digest beside the builder's
  reads before its first write and finds that the digest named what the builder then opened, and that the report's
  line counts those reads as the transcript shows them.
- **AC126** `check`: (ST86) The facts file gives brain's cited lines whole before the glossary's text and every
  outline, and leaves a cited range out only when it alone passes the bound; the glossary's text of a command the
  story only touches (one its section adds a finding or a refusal to, as `check`) is what is cut first. The loop's
  tests show ST30's case: brain.py 9613–9639 and 13359–13762 printed whole, where at 2e92d94 both were left out.

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from.

The proposals and their arithmetic: `docs/design/proposals.json` (P2, P3, P4, from the EP1 retro; P5 to P9, from the EP2
retro; P10 to P14, from the EP3 retro). P7 is accepted as it was decided, not as its record's title reads: the gate reports one number, and no line
count refuses or flags a story (AC9). The loop: `.claude/skills/pinax/README.md`. Proofhouse's loop is the design it
follows; this epic changes only what Pinax needs now. ST58 and ST59 are not a retro's proposals: they port Proofhouse's M0.01u (6c2ab82), M0.01zt (b3daaed), M0.01zu (4b12869) and M0.01zs (bbb9b0f, its ADR 0011), as decided on 2026-12-15, with three faults Proofhouse met in them fixed before they could reach Pinax (ST60). ST62 to ST64 carry the proposals
accepted on 2026-12-19: P16, P20 and P23 (the retros of 2026-12-16), and P27, P28, P29 and P31 (the retro of
2026-12-18); P1 is dropped, superseded by P16. ST65 builds the decision of 2026-12-19 (D-010): a story declares
its contexts and the brief computes the Read list; P24 (the Files' misses measured against the diff, from the EP4 retro
of 2026-12-16) is dropped, superseded by it. ST66 carries P32 to P35 (the retro of 2026-12-19), accepted
on 2026-12-19 together with a reset of health's baselines to Pinax's own builds; P36 stays open. ST67 builds the
decision of 2026-12-19 (D-012), which renames the units the specs and the loop name. ST68 and ST69 build the
direction of 2026-12-19, that CI's time is taken into account in the loop and in what is developed from then on, with the
loop's tests kept on macOS, where Pinax will be built too: ST68 lands what the experiments on the branch
`perf/ci-speed` (draft pull request #2, never merged) measured to pay, and ST69 makes CI time a measure of the loop. ST70 and ST71 land the second round, on the branch `perf/nix-cache` (draft pull request
#3, never merged): a binary cache for CI's Nix jobs, trusted by its pinned key and written only by pushes to `main`, and
CI's downloads held to sums the repository pins. ST78 to ST80 build the decisions of 2026-12-19 after the
reinvention audits of that day (read at 5c56964, the loop's files unchanged since): the reference says what Pinax does, never
how, and the loop asks for it on every story (ST78, with the loop's tests run only when the loop changes, and the
Refactor field EP17's swaps need); the loop's compatibility code, Proofhouse's leftovers, its second parser of the
epics and its second map of the tree go (ST79); every measure names the decision it serves, the gate's CPU figure,
which was the whole machine's, and CI's cold-cache guess are replaced by what was measured, and four faults found
since ST74 are closed (ST80). They are three stories, not more, by the question of 2026-12-19 on why the last
round had so many: the loop is one capability, split only by what it risks (index.md, "Slicing"), and each holds one
concern. ST75 and ST77 were merged away; their numbers are not reused. ST86 builds P51, accepted on
2026-12-20 as a trial with the reader on Haiku, after ST30's builder made about 30 reading requests before its tests
although P43 asks for known reads together.

## A pause of the loop's changes

Agreed on 2026-12-30: the loop is shared with another project, and two builds of it at once would step on each other. ST260 was the last story of this epic, and ST259, on how a release is rehearsed, the last of another that changed the loop. No story that changes the loop's files is built until a person says so, whatever epic holds it. Retros go on, and what they and the driver find waits in the list of proposals, plain faults among it. One that stops builds is brought to the person at once.

## Stories

### ST48: Loop I: honest move pricing, the glossary gap, the cache-lifetime measure, specs runs apart

The EP1 retro's accepted proposals P2, P3 and P4, and the fault it met: its own specs-only run was filed as a feat run
and counted in `health`. It needs no other story's code; it is built right after ST04 by name
(`/pinax:feat EP16 ST48`), since `scripts/dev epic next` takes the first ready story in epic order.

- **Size**: M
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/tally.mjs` — moves priced by requests removed; longest wait and the 5-minute price
    - `.claude/skills/pinax/loop/report.mjs` — a specs-only run reported apart; the builder's longest wait
    - `.claude/skills/pinax/loop/lib.mjs` — what counts as a landed story; the base of a story with no brief yet
    - `.claude/skills/pinax/loop/brief.mjs` — the glossary gap; the risk of a brief written right after a landing
    - `.claude/skills/pinax/loop/config.json` — the published-language path table
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/README.md` — the new config key and measures
    - `docs/design/epics/index.md` — the glossary rule for Files

### ST49: Loop II: a short CI wait, landed stories, size by what a story holds, black-box slices, rtk reads

The EP2 retro's accepted proposals P5, P6, P7 and P9, with P7 as it was decided (a story's size is what it risks
and holds, never its lines), and the slicing rule of the epic format that EP3's ST06 showed the loop lacked: a done
check that ran a crate's own tests in crates that did not exist yet, which no tests-only commit could make red. Built
by name (`/pinax:feat EP16 ST49`); EP3's ST40 depends on it.

- **Size**: M
- **Status**: done
- **Depends on**: ST48
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/loop.mjs` — next names ci again while a run goes on
    - `.claude/skills/pinax/loop/lib.mjs` — a landed story
    - `.claude/skills/pinax/loop/gate.mjs` — the ci step's bound; one size number, no line refusal
    - `.claude/skills/pinax/loop/brief.mjs` — the contexts a story reaches; the done check's black-box flag; the spec focus
    - `.claude/skills/pinax/loop/review.mjs` — the size in the review brief
    - `.claude/skills/pinax/loop/tally.mjs` — rtk read
    - `.claude/skills/pinax/loop/config.json` — ci.timeout, measure, sizes
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the ci step's repeat; size
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/README.md`

### ST50: Loop III: the published language's paths from the declaration

The EP2 retro's proposal P8. The loop's table of which paths are published language is a second copy of what the
declaration gives each context (AGENTS.md rule 4), and it drifted: ST48's review found rows naming paths no context
declares, and it still misses local.toml's files. ST49 also read the declaration's contexts with a reader of its own
(no TOML library in the loop); archcheck already parses the declaration, so the loop takes both from the table
archcheck derives. A change to the declaration: a decision record in the same change and a review with the
architecture lens. Built by name (`/pinax:feat EP16 ST50`); it needs no code but ST49's.

- **Size**: M
- **Status**: done
- **Depends on**: ST49
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/archcheck.rs && scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `docs/design/architecture/architecture.toml` — each context's published parts
    - `docs/design/decisions/d-005-published-parts-in-the-declaration.md`
    - `tools/archcheck/src/main.rs`
    - `tools/archcheck/src/declaration.rs` — the published parts a context owns
    - `tests/tests/archcheck.rs` — what the loop reads, stale against the declaration
    - `tests/fixtures/archcheck/` — a stale derived table
    - `.claude/skills/pinax/loop/declaration.json` — the table archcheck derives (generated: contexts, paths, published parts)
    - `scripts/check.d/archcheck`
    - `.claude/skills/pinax/loop/brief.mjs` — the glossary gap and the contexts a story reaches, from archcheck
    - `.claude/skills/pinax/loop/config.json` — its published table and its declaration key removed
    - `.claude/skills/pinax/test/loop.test.mjs`
    - `.claude/skills/pinax/README.md`

### ST57: Loop V: every build tallied, records that survive a rebase, honest CI, the architecture reviewer

The EP3 retro's proposals P10 to P14, accepted together, as a loop story carries one retro's proposals. Built
before ST54, so ST54's change to the declaration is the first the architecture reviewer reads, and by name
(`/pinax:feat EP16 ST57`). Each behaviour is proven through the loop's scripts, its black box.

- The tally reads a build whose worktree is gone: every landed report is also kept in the clone's shared git directory
  (P10); a spec run is charged for its own work, from its first edit of a changed path or its first commit.
- A rebase that leaves the change byte-identical keeps its red proof, its reviews and a spec run's records; the gate
  runs again; a hand push still reaches its CI verdict and report (P11).
- `ci` tells a job that never ran for want of a runner from a failure, reruns it once and keeps the verdict open, and
  shows each job queued, running or done (P12).
- The gate's list of test changes since red includes fixtures and the harness (P13).
- An architecture reviewer kind, due on any change to the declaration or its check, a story's or the specs' (P14).

- **Size**: M
- **Status**: done
- **Depends on**: ST50
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/report.mjs` — the run's own span; the copy in the shared git directory
    - `.claude/skills/pinax/loop/tally.mjs` — reports from the shared git directory
    - `.claude/skills/pinax/loop/lib.mjs` — records matched by patch-id; a spec run's id
    - `.claude/skills/pinax/loop/brief.mjs` — reviews matched by patch-id; the architecture reviewer due
    - `.claude/skills/pinax/loop/gate.mjs` — ci by job, the runner-shortage rerun; fixtures and harness listed
    - `.claude/skills/pinax/loop/review.mjs` — the architecture reviewer's brief
    - `.claude/skills/pinax/loop/config.json` — the reviewer kind and the paths that call it
    - `.claude/skills/pinax/test/loop.test.mjs`
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the architecture review
    - `.claude/skills/pinax/skills/review/SKILL.md`
    - `.claude/skills/pinax/README.md`

### ST54: Loop IV: published parts held to the files and to the glossary

The findings of ST50's review with the architecture lens, which ran after it landed (the loop has no reviewer of that
kind). A change to the declaration: D-005 amended in the same change, and a review with the architecture lens.

- A published path that names no file is a note while its crate does not exist yet and a failure once it does, as
  D-004 treats a read, so a rename or another module layout never silences the glossary gap.
- Every fact the glossary pins is published by the context that owns it: the commit message language, the gate's mark
  and check's exit status, the activity, notify and unlock state files, and the `--json` shapes that are not contracts
  (q, where, encrypt --status, activity).
- The parts can express everything the glossary pins, environment variables and the version output included, and
  AGENTS.md rule 7 names the same parts.
- D-005 says a part may be split between contexts and an adapter may publish.
- archcheck refuses an unknown key in a context and a glossary path that does not exist, and its black-box tests prove
  each of its rules fails when broken: a matched file outside the context, a path that is not a glob, an unknown part.
- No hand-kept copy of the parts remains in the loop's README or the tests.

- **Size**: M
- **Status**: done
- **Depends on**: ST50, ST57
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/archcheck.rs && scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `docs/design/architecture/architecture.toml` — the missing published parts
    - `docs/design/decisions/d-005-published-parts-in-the-declaration.md` — split parts, adapters, missing files
    - `docs/design/architecture/glossary.md`
    - `AGENTS.md` — rule 7's parts
    - `tools/archcheck/src/declaration.rs`
    - `tools/archcheck/src/paths.rs`
    - `tests/tests/archcheck.rs`
    - `tests/fixtures/archcheck/` — one planted break per rule
    - `.claude/skills/pinax/loop/declaration.json` — regenerated
    - `.claude/skills/pinax/README.md`

### ST60: Loop VIII: three faults in what the loop records closed

Three faults Pinax's loop shares with Proofhouse's, which Proofhouse met while building the changes ST58 and ST59 port
(the decision of 2026-12-15), closed before those stories read the facts they spoil. A fix story of its own, since a
fix and a feature never share one (index.md, "Slicing"), built first and by name (`/pinax:feat EP16 ST60`). Each
behaviour is proven through the loop's scripts, its black box.

- A spec's `Risk: high.` counts only as a sentence outside a code span, so a story that quotes the rule does not rate
  itself high.
- `review record` refuses a finding with no title, or with a severity outside critical, high, medium and low, and asks
  for the review again; it never records it.
- Red counts only a failed assertion: a failure raised while a test was being set up (its sandbox, git identity, GnuPG
  home, or the binary) is not red, and is named.

- **Size**: S
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger), red and review among them, and no product code.
- **Status**: done
- **Depends on**: ST54
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — a spec's `Risk: high.` outside code spans
    - `.claude/skills/pinax/loop/review.mjs` — a finding without a title or a known severity refused
    - `.claude/skills/pinax/loop/red.mjs` — a failure in a test's setup is not red
    - `.claude/skills/pinax/loop/config.json` — red's setup failures
    - `.claude/skills/pinax/test/loop.test.mjs` — each fault's test

### ST61: Loop IX: the epic reader reads a wrapped criterion and Files entry whole

A fix found while ST58 and ST60 were written and built: `scripts/dev epic` keeps only the first line of a criterion
that wraps (the epics wrap them by two spaces, the reader takes four), so every brief of an EP16 story, the one epic
that wraps its criteria, has carried them cut short; and it keeps only the first line of a Files list whose entry wraps by six spaces (it takes eight).
The reviewers read the epic itself, which limited the harm. Built by name before ST58 (`/pinax:feat EP16 ST61`), whose
criteria all wrap. Its black box is `scripts/dev epic`'s own command, `cargo run -p xtask -- epic`, run by
`tests/tests/story.rs` on a planted epics tree, as the archcheck tests run cargo on theirs. It needs no binary built
beforehand (and builds in a target directory of its own, never waiting on the cargo that runs the tests), so red sees the reader's answers, never a missing binary, and neither `scripts/dev` nor the loop changes.
A first build stopped at red because the loop takes no test under `xtask/tests/`.

- A criterion or a field that wraps onto lines indented under it is read whole, joined by single spaces.
- A Files entry that wraps onto lines indented deeper than its dash is one entry, its path still its code span.
- `scripts/dev epic` prints each criterion as the epic writes it, all its lines joined, and a nested list item under
  a criterion or a field is never joined to it.

- **Size**: XS
- **Risk**: medium: it changes how the epic reader reads every epic (`xtask/**`, no trigger in the table), so every brief and readiness answer, and no product code.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev check`
- **Files**:
    - `xtask/src/main.rs` — continuation lines for criteria, fields and Files entries
    - `tests/tests/story.rs` — the reader run on planted epics: wrapped criteria, fields and Files entries, nested items

### ST58: Loop VI: loop changes judged on cost, time and quality, and each build's forecast

Proofhouse's M0.01u (6c2ab82), M0.01zt (b3daaed) and M0.01zu (4b12869), ported as decided on 2026-12-15, after
ST60 closes the three faults Proofhouse met in them. Built by name (`/pinax:feat EP16 ST58`). Each
behaviour is proven through the loop's scripts, its black box. It shows a sign (several loop scripts and skills
change) and stays whole: every part feeds the one verdict on a loop change, and the parts would be reverted together.

- Before the retro's proposer proposes, a script gives it the loop's files and the guarantees each enforces. Each
  proposal it records carries its files with those facts, its expectations in the tally's units and its advice. The
  record refuses one without them. Every proposal waits for the owner (M0.01u), but for the acceptance of one that only mends
  a plain fault, the driver's since ST235.
- The tally judges each landed loop change, a story whose commits change the loop, once five builds of a size have run
  on the loop it brought. It sets cost and time against that size's builds before the change, and each proposal's
  expectations against what was measured. A run's report names the loop its brief ran on, so a build whose worktree
  is gone is still placed (M0.01u).
- The judge also weighs quality: findings per build by severity, CI runs red on the pushed head, and defects found
  later in landed code, which a fix names with a `Fixes-story:` trailer beside its `Story:`. Any signal past its
  threshold is a regression, whatever cost and time did. Changes that share a window of builds are judged as a set
  (M0.01zu).
- Each build's report sets the brief's risk, its declared size and that size's baseline beside the diff's risk, the
  measured lines and the build's cost. The tally names a risk trigger predicted over or under its diff in two builds
  or more, and changes nothing itself (M0.01zt).
- No loop proposal, and no revert of a loop change, lands without the owner; nothing reverts itself. Since ST235 the driver
  accepts a proposal that only mends a plain fault, and it too is built only once a person says so.

- **Size**: M
- **Risk**: medium: it changes the loop's own scripts and skills (`.claude/**`, a medium trigger) and AGENTS.md's Commits, and no product code.
- **Status**: done
- **Depends on**: ST60, ST61
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/tally.mjs` — retro brief and facts; proposals assessed; the changes judge, quality and sets; defects from the trailer; the misses
    - `.claude/skills/pinax/loop/report.mjs` — the forecast; the loop the brief ran on; CI runs red after the push
    - `.claude/skills/pinax/loop/lib.mjs` — the loop's files from its domain; the diff's own risk
    - `.claude/skills/pinax/loop/loop.mjs` — `retro brief`, `retro facts`
    - `.claude/skills/pinax/loop/config.json` — the guarantees, the judge's quality thresholds and fix trailer, the misses' repeat
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/retro/SKILL.md` — brief, propose, record with expectations and advice; the changes judged
    - `.claude/skills/pinax/skills/feat/SKILL.md` — when a fix carries `Fixes-story:`
    - `.claude/skills/pinax/README.md` — loop changes are judged; the new keys and measures
    - `AGENTS.md` — Commits: the `Fixes-story:` trailer

### ST59: Loop VII: a story's size and risk declared with a reason and re-rated from its code

Proofhouse's M0.01zs (bbb9b0f, its ADR 0011), ported as decided on 2026-12-15, by D-007. Judgement makes each
call and writes its reason. Scripts give the facts and set floors that judgement cannot go below. Built by name
(`/pinax:feat EP16 ST59`), after ST58, whose judge reads it as its first loop change. It stays whole: the prediction,
the re-rating and the records that set them side by side are one call made before the code and judged after it, and
neither half could be seen alone. Every open story declares its risk before it lands (D-007).

- The brief takes a story's Risk and its Size, each with its reason, as `origin/main`'s epic has them, never as the
  checkout changes them. It refuses a story with no Risk or no reason for it, naming what is missing. A size without
  a reason is a gap. The Files' triggers are facts beside the call, never the call.
- What runs before the code follows the declared risk. Once the code is committed, the general reviewer re-rates the
  size and the risk, each with a reason, from the facts a script gives. Its review is not recorded without them. The
  security reviewer and the reviewer of the fixes follow the highest re-rating, never below what the diff triggers or
  a spec's own `Risk: high.`. The architecture reviewer is still called by paths alone.
- The spec reviewer judges each story's size and risk and their reasons against the epics index.
- Each report holds the declared and re-rated calls with their reasons, and the tally names a declared size or risk
  that its re-ratings keep moving.

- **Size**: M
- **Risk**: medium: it changes the loop's own scripts and skills and the epic reader's size field, and no product
  code.
- **Status**: done
- **Depends on**: ST58
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — size and risk from `origin/main`'s epic; the refusal; the general reviewer's re-rating brief; the spec reviewer's calls
    - `.claude/skills/pinax/loop/review.mjs` — the re-rating, required of the general reviewer
    - `.claude/skills/pinax/loop/lib.mjs` — the risk now: declared, or the highest re-rating, at its floors
    - `.claude/skills/pinax/loop/report.mjs` — the forecast's declared and re-rated calls
    - `.claude/skills/pinax/loop/tally.mjs` — misses: a declared call re-rated
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the brief's refusal; the re-rating and the reviewers after it
    - `.claude/skills/pinax/skills/review/SKILL.md` — the general reviewer re-rates
    - `.claude/skills/pinax/skills/retro/SKILL.md` — the misses
    - `.claude/skills/pinax/README.md`
    - `xtask/src/main.rs` — a Size with its reason, the size before the colon
    - `docs/design/epics/index.md` — Format: the size's reason on its line
    - `docs/design/epics/_template.md` — the same

### ST62: Loop X: the builder's facts in its brief, the diff in each reviewer's

Proposal P16, which re-prices P1 on ten builds and supersedes it. Reading files is still the largest cost the loop
could remove: over ten builds, 280 of the builder's 685 requests only read facts ($1.74 a build), whole-file reads of
named paths carry 82% of what reads cost every role, and the general reviewer spends $0.61 a build the same way, a
diff too long for the shell costing it another read. The brief already holds the story's criteria and a fact sheet per
domain; it now holds what the builder opens first. Exploring (grep, ls, find) is no fact a script can give, and stays
the builder's. Built by name (`/pinax:feat EP16 ST62`). Each behaviour is proven through the loop's scripts, its black
box. A declared bundle: what the builder is given and what each reviewer is given are two outcomes of one proposal,
printed by the same script under the same bound, and a revert takes both.

- The brief writes the story's facts to one file, which its output names and the builder reads before any other: the
  story's own section of its epic, the current text of each file its Files list, and the lines of brain.py its
  `Brain's behaviour (brain.py lines):` line cites (`Ports` before ST78), each with its line numbers, brain.py found where the loop's config says.
- A file or a cited range up to 32 KB is given whole, a larger one to its first 32 KB cut at a line's end with its line
  count and where it stopped, and past 96 KB in all the rest are named with their size and line count alone, so the file stays one
  read. A path not there yet, a directory and a binary file are named, never printed.
- Each reviewer's brief inlines the diff of the range it reviews, bounded the same way, each file cut or left out named
  with the `git diff` that shows the rest.

- **Size**: S: one proposal, what the brief and the reviewers' briefs print, in one script with its config and the feat skill; nothing it changes judges a build.
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger), the brief among them, which
  carries the review, done check and risk floor guarantees, though only what the builder and the reviewers read
  changes; no product code, and nothing raises it.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — the story's facts file: its section, its Files' text, the brain.py lines
      its Ports cite, bounded; each reviewer's brief with its range's diff inlined, bounded
    - `.claude/skills/pinax/loop/config.json` — where brain.py is; the bounds
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the brief: read its facts file first, a file only for what it lacks
    - `.claude/skills/pinax/README.md` — the facts file, the inlined diff, the new keys

### ST63: Loop XI: honest numbers: each build counted as it ran, a severe event named, landed only once CI passed

Proposals P28, P20 and P23, and a fault in the report. The report takes the builder's model and effort from its brief,
not from what ran: ST53 ran wholly on Sonnet and ST11 began on it while their reports say Opus, so a Sonnet build is one
of the five that set Pinax's S baseline (S health $4.66 with it, $7.84 without), and the tally reads an accident of a
global default as a deliberate move of the builder's model (P28). The effort trial judges a treatment that never ran:
ST60, ST61 and ST43 were briefed at medium in the trial and ran every request at high (P20). The judge needs a rise
strictly past 0.2, so a single critical or high finding, red CI run or later defect in a window of five never crosses
(P23). And `report --status landed` takes the word given: a change to the specs was once reported landed while its
macOS check was still rerunning, and health counted it. The fault's code came with the loop's port (3a389c7), before
any story, so its fix names no earlier story. Built by name (`/pinax:feat EP16 ST63`). Each behaviour is proven through the
loop's scripts, its black box. It shows a sign (the report, the tally and the brief change) and stays whole: every part
corrects what the tally counts from the same reports, as ST48 carried its own run's fault beside its retro's proposals,
and a revert of one part would leave the others counting builds the first one keeps out.

- Each report records, for every role, the requests at each model and effort its transcript shows, beside what the
  brief set the builder.
- A build any of whose builder requests ran off the configured model is kept out of health, the size baselines, the
  effort trial, the judge's verdicts on loop changes and the verdict on a role's model, and listed apart with its
  split; an earlier report is read from its transcripts while they remain.
- The effort trial counts a build only when every builder request ran at the trial's effort, and the brief keeps
  briefing XS and S stories into it until that many have; the report, `next` and health name a build that ran off the
  effort it was briefed at.
- By these, ST53 (all on Sonnet) and ST11 (begun on Sonnet) leave health and the baselines while their transcripts
  remain, and ST60, ST61 and ST43, briefed into the trial and run at high, are not trial builds.
- The judge's thresholds for critical and high findings, red CI runs and later defects go from 0.2 to 0; findings keep
  theirs of 1.
- `report --status landed` refuses a run whose CI on its pushed head has not passed, naming the step it is at.

- **Size**: M: it changes what health, the baselines, the trial and the judge count, and when a run may be called landed; four behaviours of the loop's numbers, bundled since each corrects what the tally reads from the same reports.
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger), the judge's guarantee and the
  report's landed status among them, and no product code; nothing raises it: it changes what is counted, refuses one
  more report, and keeps XS and S builds briefed at the trial's effort longer, which changes no rule a build is held to.
- **Status**: done
- **Depends on**: ST58
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/report.mjs` — each role's models and efforts by request, beside the brief's; landed
      refused before CI passed
    - `.claude/skills/pinax/loop/tally.mjs` — builds off the configured model kept out of health, the baselines, the
      trial, the judge and the models' verdict, and listed apart; the trial counted by the transcript's effort
    - `.claude/skills/pinax/loop/brief.mjs` — the trial's builds counted by the effort they ran at
    - `.claude/skills/pinax/loop/lib.mjs` — whether a run ran as configured, for the brief and the tally
    - `.claude/skills/pinax/loop/config.json` — the judge's quality thresholds
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the report: landed only once CI passed
    - `.claude/skills/pinax/skills/retro/SKILL.md` — the builds kept apart; the trial by the effort run
    - `.claude/skills/pinax/README.md` — the models by request, the builds kept apart, the thresholds

### ST64: Loop XII: review holes closed: the architecture reviewer on the fixes, a re-rating that records, published files named

Proposals P27, P29 and P31. `next` counts the architecture review as done once any exists, and asks for the reviewer of
the fixes only when the latest record is not at HEAD and holds a severe finding fixed: in ST10 the security review, due
only after the fixes, ran at HEAD and stood in for it, the tests reviewer's fixed high finding sat in an earlier record,
and D-008's change to the declaration, made in a fix, was read by no architecture reviewer (in four of the five builds
that had one, the declaration changed after its review) (P27). Three of EP5's seventeen reviews failed to record at
first, two of them the general reviewer's nested re-rating closed in the wrong place, which ST11's record reported as "no
findings block" though a block was there (P29). Builders reject findings that ask to name a published output file
because rule 1 reads as if every edit of the declaration were a map change, so the declaration drifts and the
glossary gap cannot see an unnamed file: `crates/pinax-pages/src/py.rs`, behind published messages, is in no part
(P31). Built by name (`/pinax:feat EP16 ST64`). Each behaviour is proven through the loop's scripts, its black box, and
the rule by AGENTS.md and D-005. It stays whole: the three close holes in the one review guarantee, mostly in the same
script and the general reviewer's brief, and P31's fact for the reviewer rests on the line its rule draws.

- Once the architecture reviewer has read a change, a fix after its review that changes the declaration, its check or
  a decision record calls it again, on the fixes since its review, before the change is ready.
- A review first due after the fixes never stands in for the reviewer of the fixes, and a critical or high finding
  fixed in any record, the tests reviewer's included, calls it.
- The general reviewer gives its re-rating flat beside its findings, the nested form still read; `review record`
  reports a block that does not parse, with the parser's message, apart from a missing one.
- AGENTS.md rule 1 and D-005 say that naming a file in a context's published part is rule 7's bookkeeping, fixed in the
  story whose finding asks for it: contexts, their paths, `owns`, `reads` and `uses` stay the map, and changing them
  still takes a decision record and a second reviewer.
- The general reviewer's brief lists each changed file of a context with published parts that no part of it names.
- The risk table's architecture row takes decision records (`docs/design/decisions/**`), so a change that writes or
  amends one is read by the architecture reviewer at its first review too, not only after a fix.

- **Size**: M: three holes in the review guarantee (when a review is due, what records, what the reviewer is shown) and the line between the map and the published language in AGENTS.md rule 1 and D-005; bundled because they share the review's state and the general reviewer's brief.
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger) where the review guarantee is
  met, asking for more reviews and never fewer, and rule 1's line between the map and the published language, which
  was drawn in accepting P31, amending D-005; no product code and no declaration, so nothing raises it. A change never
  grades itself, so the architecture row this story adds cannot read its own D-005 amendment: the parent session gives
  it an architecture-lens review by hand after it lands, as it gave D-008's.
- **Status**: done
- **Depends on**: ST57, ST59
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — the architecture reviewer again on the fixes; the reviewer of the fixes
      never stood in for, called by a severe fix in any record; the flat re-rating asked for; the unnamed published
      files in the general reviewer's brief
    - `.claude/skills/pinax/loop/review.mjs` — the flat re-rating read, the nested still; a block that does not parse
    - `.claude/skills/pinax/loop/lib.mjs` — the final block's parser message
    - `.claude/skills/pinax/loop/config.json` — the paths whose fix calls the architecture reviewer again
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the architecture reviewer and the reviewer of the fixes after a fix
    - `.claude/skills/pinax/skills/review/SKILL.md` — the same
    - `.claude/skills/pinax/README.md` — the reviews after the fixes; the flat re-rating
    - `AGENTS.md` — rule 1: naming a published file is no map change
    - `docs/design/decisions/d-005-published-parts-in-the-declaration.md` — the same, amended

### ST65: Loop XIII: a story declares its contexts, and the brief computes what the builder reads

Decided on 2026-12-19 and recorded in D-010. A story's Files are a prediction written weeks before its build:
thirteen of the fourteen product builds changed files their lists left out (ST09 20, ST10 16, ST41 14, ST08 12), a path the
lists named was never changed in any EP5 build, and files move between drafting and building (ST10 created a file ST11's
list gave to ST11; ST43 moved page resolution). A list of files to change also says where the code lands, which is the
declaration's and the builder's to say. A story now declares only what stays true until it is built: the contexts it
works in, the commands it adds or extends (its Commands line), and, if it likes, existing files worth reading first
(most useful where its contexts give nothing to read: the loop, the tools). What the builder reads is computed when its
build starts, from `origin/main`, so it is never stale and steers nothing. P24, which would have measured the lists'
misses, is dropped, superseded. Built by name (`/pinax:feat EP16 ST65`), after ST62, whose facts file it changes, and ST64,
with which it shares the review guarantee: ST64 lists the unnamed published files of the diff in the general reviewer's
brief and changes what the risk table's architecture row calls, and ST65 moves the glossary gap onto the same diff and
takes the Files out of what calls a reviewer. Each behaviour is proven through its black box: the epic reader by
`tests/tests/story.rs`, the derived table by `tests/tests/archcheck.rs`, the loop by its own scripts.

It lands second. A change to the specs before it, reviewed against the epic format as any is, gives every open story
its Contexts line, and a Read line where useful, and moves into its prose the words its Files entries said beyond their
paths, while every story keeps its Files list: the epic reader on `origin/main` ignores a field it does not know, so
every brief reads the Files as before. ST65 then teaches the reader and the brief the new fields, and once they no
longer read Files it removes the open stories' Files lines and the Files rule of the epics index and the template.

It replaces criteria of this epic built on Files: AC2 and AC5 (the glossary gap from the Files) with AC45 and AC46,
AC6, AC9 and AC22 (risk, contexts and triggers predicted from the Files) with AC44, AC29's Files entry with AC41, and
AC30's text of the listed files with AC42. The tests that pin them, the loop's and `tests/tests/story.rs`, change in a
commit of their own, which the gate lists for the reviewer (AGENTS.md, "Never").

- The epic format: an open story carries `- **Contexts**: <name>; <name>…`, the declaration's names of the runtime
  contexts it works in (Build and verification when it changes the loop, the epic reader, archcheck, the dev commands,
  Nix or CI), separated by semicolons since a name may hold a comma, and no Files. It may carry ``- **Commands**: `pinax
  <verb>`, …``, the commands it adds or extends, and `- **Read**: `path` — why; …`, existing files worth reading as
  context, each with its reason, never a list of files to change. A done story's Files stay as history.
- The epic reader returns `contexts` in place of `files`, `commands`, and `read`, each path with its reason, taking the
  context names from the loop's table of the declaration; an open story with no Contexts, a name the declaration does not
  hold, or a Files list is a problem of its epic.
- archcheck's derived table also gives each context's crate and the names of its ports: those its `ports` key lists
  and those a `[[port]]` entry's `defined_in` gives it, so the Kernel's ports count.
- The brief computes the Read list at `origin/main`: for each command on the story's Commands line (prose never counts),
  the verb's module under `crates/pinax-cli/src/cmd/` when it has one, the verb's entry in the Command-line surface and
  the glossary's paragraphs naming it; the brain.py lines its Ports cite; the files its Read line names; then for each
  declared context, in the declaration's order, its crate root, the file declaring each port the declaration gives the
  context, wherever the port's `defined_in` places it, and the files its published parts name. A helper module under
  `cmd/` is never a command. Each file is given once, only if it exists at `origin/main`, bounded as ST62 bounds its
  files, and ST62's facts file prints this list where it printed the Files' text. A Read path that does not exist at
  `origin/main` makes the story not ready, named, so a stale entry is caught at brief time, never trusted. The brief's
  fact sheet per domain covers the domains the declared contexts' paths reach.
- Risk before the code is the declared call (D-007): the brief computes no triggers from a list of paths, the reviewers
  that paths call (the architecture reviewer) are called by the diff's paths, the report predicts no triggers, and the
  tally's trigger misses count only the reports that predicted some.
- The glossary gap is found on the diff: the gate and the general reviewer's brief name each file the change touches in
  a published part when the change leaves the glossary unchanged (AGENTS.md rule 7), a fact for the reviewer, never a
  refusal.
- D-005 and D-007 are amended where they rely on Files, each with a line pointing at D-010: D-005's contexts a story's
  Files reach, D-007's Files' triggers beside the call and its Reversal, which returned them as the prediction.
- The open stories' Files lines go, and with them the Files rule of the epics index and the template; the index's
  Size, Risk and Slicing text, the feat and review skills, the loop's README and archcheck's table text read the
  Contexts and Read lines instead.

Its own section carries the form it brings, its Contexts and Read lines, beside the Files list that the reader on
`origin/main` still requires of every story; its own change removes that list with the others.

- **Size**: M: a loop story, split only by what it risks (index.md, "Slicing"), and it changes no declaration
  (archcheck's table gains derived fields, no context, path or read), so nothing goes apart for an architecture
  review. The conversion of the epics is already a change of its own. What is left is one switch: the reader and the
  brief must stop reading Files together, since either alone leaves a brief with no field to read; the glossary gap on
  the diff and archcheck's crates and ports could each land alone, but each serves only that switch: alone, the first
  would double the gap the brief still finds in the Files, and the second would give a table nothing reads.
- **Risk**: medium: it changes what every brief and readiness answer reads (`.claude/**` and archcheck's table, medium
  triggers, archcheck's calling the architecture reviewer; `xtask/**`, no trigger), moves the glossary gap from the
  Files to the diff and drops the Files' triggers, which no floor relies on; no product code, and the risk floor, the
  reviews and the done check keep every guarantee they hold from the diff.
- **Status**: done
- **Depends on**: ST62, ST64
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev test tests/tests/archcheck.rs && scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/brief.mjs` — where the Files are read today: the touches, the contexts beside
  the size, the glossary gap, the triggers and the reviewers they call; `.claude/skills/pinax/loop/gate.mjs` — what the
  gate already reads from the diff; `.claude/skills/pinax/loop/report.mjs` — the forecast's predicted triggers;
  `.claude/skills/pinax/loop/tally.mjs` — the trigger misses; `xtask/src/main.rs` — the epic reader's fields and
  problems; `tools/archcheck/src/table.rs` — the table archcheck derives for the loop

### ST66: Loop XIV: each run counted as it ran, like judged with like, the loop's tests split and run once, new baselines

Proposals P32 to P35, from the retro of 2026-12-19, and the reset of health's baselines decided with them: the
loop and how Pinax is built have changed a lot, so each size's price is now set against Pinax's own builds. P36 stays
open. Built by name (`/pinax:feat EP16 ST66`). Each behaviour is proven through the loop's scripts, its black box.

- A report counts its own run (P32). It starts a run at the end of the session's last report for another run, so ST64,
  whose follow-up change to the specs reported first, was counted from 05:25:03 alone: $0.12, 0 minutes and 0 agents,
  against $11.47 and 62.7 minutes in its transcripts. It dates an agent by its transcript's first line, now stamped
  with the parent session's start, so a report with a finite start drops every agent: spec-6e2e0d2e7ff8 lost its four
  reviews ($1.14), and the four architecture reviews P27 called in ST64's session never reached the judge. It reads
  only its own worktree's events, so spec-1d3c9a3bf691 was charged $365.04 and 9,424 minutes from its session's start,
  against its six siblings' $1.76 to $5.98. Now an agent counts from its first request, a feat build from its first
  brief in the session, less any run nested in it, and a change to the specs from its own first event; the session's
  other runs come from the shared reports; a later report of a run never narrows an earlier one. The three faults
  came with the loop's port (3a389c7), before any story (ST57 changed only where a spec run's first edit is found), so
  their fix names no earlier story and carries no `Fixes-story:`.
- The reports already written are corrected by the tally, not rewritten: it reads a report written before the new
  span from its transcripts while they remain, by the same span the report computes, as ST63 reads an earlier report's
  models (AC32). A `report` rerun on a landed run was the other way: it would rewrite a landed record, would need the
  events of worktrees since removed, and would meet the rule that a later report never narrows an earlier one, which
  spec-1d3c9a3bf691's correction must do. A report whose transcripts are gone stays as written, and is named.
- The judge compares like with like (P33). All ten changes judged on M read "regressed", nine on findings and three on
  a severe one, because their after-windows hold the four high-risk M builds, which call four to six reviewers instead
  of two (all findings 4.2 a build to 8.0), while the general reviewer, the one every build has, held at 3.8 a build
  throughout; the one high finding behind every severe verdict was the tests reviewer's on ST10's tests commit. Quality
  now counts the general reviewer's findings, the other kinds shown apart, and each window holds builds of one size and
  one declared risk; matched so, the medium M rise P33 measured stays ($8.33 to $11.62), and the mix goes.
- How thin a window may be: each side must hold the judge's `least` builds, five, where today the side before needs
  one. Five is what health settles a baseline on and what the judge already asks of the side after: a median of fewer
  is one or two builds' accident (ST53 alone moved S health from $7.84 to $4.66), and a side of one build is part of what
  misread these verdicts. A thinner window reads too early, naming its builds, and never falls back to the mixed
  window, which would bring back what P33 removes. The cost is known: the high-risk M window (four builds) and most S
  and XS windows read too early for longer, while the medium M window, where most loop changes land, is judged now.
- The loop's tests split by step (P34). `loop.test.mjs` is one file of 154 KB, its tests run one after another, past
  the fact sheet's 32 KB bound, so every loop story's builder reads it in ranges; red runs it whole (ST62's red took 9.8
  minutes against 0.1 for a product red). Split by step over one harness module, red runs the files a tests commit
  changes, and `scripts/check.d/loop` runs them all at once. A test file passing the bound fails a test (since ST250, the loop's check), so it never
  grows back. It is a refactor the story needs, declared with what must not change: every test keeps its name and
  its assertions, and none is lost. The tests that move pass as they did; red proves the new ones.
- The done check's tests run once (P35). The gate reuses the full check only for a done command equal to it, so every
  EP16 gate runs the loop's suite twice, about six minutes a loop M build. Now `scripts/dev check` writes JUnit reports
  of the tests it runs, as `scripts/dev test --junit` already does (today it writes none, and the gate looks for
  failures in reports nothing writes), and a `scripts/dev test` done command whose every test file those reports name,
  at the same commit and passing, is counted from that run. The evidence stays the check's own run (AGENTS.md rule 4):
  no list of what the check runs is kept beside it, and a done command the reports do not cover runs as before.
- The baselines reset. Health's baseline for each size becomes the median dollars and minutes of its landed
  builds on the builder's configured model, as the tally already counts them (stopped runs, changes to the specs and
  builds off the model left out), taken once P32's corrections apply, so ST64 and the others count as they ran. Each is
  recorded in the loop's config with its date, the loop commit whose tally computed it and the builds it was taken
  from, in place of Proofhouse's values; it is a decision taken at a date, kept as one, not a copy of a fact kept in
  step. A size with fewer than five such builds gets the median of those it has, provisional, and settles on its first
  five as today. The judge sets builds against builds, never against a baseline, so the reset moves none of its
  verdicts, and those past retros recorded stay as they were.

It stays whole, as a loop story carries the proposals accepted together from one retro (by the owner, or, since ST235, by the driver, where one only mends a plain fault) and is split only by what it
risks (index.md, "Slicing"): P32, P33 and the reset change what the numbers count, each read by the next (the judge
and the baselines from the corrected reports), and P34 and P35 change how the same suite runs, P35's reuse reading the
reports of the files P34 splits.

- **Size**: M: four proposals of one retro and the baseline reset, in the report, the tally, the gate, the full
  check's JUnit reports (`scripts/dev`), the loop's config and its tests; a loop story split only by what it risks, and
  it changes no declaration, so nothing goes apart.
- **Risk**: medium: it changes the loop's own scripts, its check and the dev commands (`.claude/**`,
  `scripts/check.d/loop` and `scripts/dev`, medium triggers), the judge's and the done check's guarantees among them,
  and no product code; nothing raises it: the judge and health change what they count, never a rule a build is held
  to, `scripts/dev check` only adds the reports of the tests it already runs, and the done check counts a command only
  on the check's own evidence that its tests ran and passed at the same commit, so no test goes unrun.
- **Status**: done
- **Depends on**: ST65
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/report.mjs` — the span: where a run starts, agents dated by their first line,
  the session's other runs from this worktree's events; `.claude/skills/pinax/loop/tally.mjs` — the judge's windows and
  quality signals, health's baselines, the earlier reports read from their transcripts;
  `.claude/skills/pinax/loop/gate.mjs` — the done check's reuse of the full check, and where it looks for the check's
  JUnit reports, which nothing writes today; `scripts/dev` — what `check` runs, and how `test` writes its JUnit
  reports;
  `.claude/skills/pinax/loop/config.json` — health's baselines, the judge's `least`, the bounds and `testsChanged`;
  `.claude/skills/pinax/test/loop.test.mjs` — the loop's tests and the helpers they share; `scripts/check.d/loop` —
  how the full check runs them

### ST67: Loop XV: stories become epics and epics stories

Decided on 2026-12-19 and recorded in D-012. The specs name the large unit a story (S1 to S16) and the slice one
build delivers an epic (E01 to E67), the inverse of the usual agile usage, so everyone who knows that usage and every agent the loop briefs
read them backwards. The large unit becomes an **epic**, EP1 to EP16, and the slice a **story**, ST01 to ST67, the
numbers kept, under letters never used before so that every old id reads one way: an old `E12` is `ST12`, an old `S6`
is `EP6`. Built by name (`/pinax:feat S16 E67`), after E66, since both change the report and the tally. The prose of
this section and of its criteria (AC59 to AC64) describes the rename in the words before it and stays as written once
it lands, as a decision record does; its heading, the ids of its fields and its criteria's tags are renamed like every
other, so the loop finds ST67's criteria (AC59, AC63).

- The specs, by their new names: the epics under `docs/design/epics/`, each with its stories and its criteria tagged
  by story, read by `scripts/dev epic` (AC59).
- The loop in the new words: its commands, its records, the trailers it asks for and reads, and the proposals it
  accepts (AC60).
- History read through the mapping, never rewritten: old trailers, run records, shared reports and accepted proposals
  read as their ST or EP ids, and the tally's numbers the same before and after the rename; the mapping is held once,
  in one module of the loop every reader derives from (AC61).
- The build crosses its own rename: it starts from the loop and the layout `origin/main` holds and ends in the new
  ones, so the renamed loop takes up a run begun in the old words and carries it to landing (AC62).
- The living documents in the new words, renamed by a deterministic script committed with the change as a tool of
  the build, `scripts/d012-rename.mjs`, which D-012 cites, so its reviewers read it and a rebuild on a new base
  reruns it in place of resolving conflicts by hand; run on a tree it
  has already renamed, it refuses and changes nothing, since a swap run twice would swap back. A draft prepared for an
  earlier plan (stories to milestones) exists; nothing depends on it. Decision records stay whole, and the proposals'
  past text as written (AC63).
- What keeps its old ids: commit messages, run records, accepted decision records and the proposals' past text; and
  the product crates, their tests and the harness, whose comments cite old ids as history (`(from E21)`), read through
  the mapping as a commit message is. The rename changes no product code: a comment in `crates/pinax-gate/**` alone
  would floor the diff at high.

It stays whole, as a loop epic is split only by what it risks (index.md, "Slicing"): the move, the reader and the loop
cannot land apart, since a reader that does not find the files the specs moved to, or a loop that reads the reader's
answer in the other words, stops every build, and each would be reverted with the rest; the prose is one script's run.

- **Size**: M: one change of names across the specs, the reader and the loop's scripts, config, skills and tests, with
  history read through a mapping and a build that crosses its own rename; a loop epic split only by what it risks, and
  it changes no declaration (archcheck changes its comments and its table's text, no context, path or read), so
  nothing goes apart.
- **Risk**: medium: `.claude/**` (the loop's scripts, config, skills and generated table), `scripts/**`
  (`scripts/dev`'s command and the rename script) and `tools/archcheck/**` (its comments and the table's text, which
  calls the architecture reviewer) are medium triggers; `xtask/**`, the specs, AGENTS.md and the glossary trigger
  none, and `docs/design/decisions/**` fired only for D-012 itself, in the change to the specs before the build, since
  the build changes no record. It changes what every build writes and reads (the reader, the trailers, the records)
  and crosses its own rename, so not low; nothing raises it: no product code changes, AGENTS.md's commit
  rules keep every rule and change their trailers' words, the glossary changes the epic ids its prose cites and no
  published word of `pinax`, and history is read, never rewritten, with the tally's numbers pinned equal before and
  after.
- **Status**: done
- **Depends on**: ST66
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `xtask/src/main.rs` — the story reader: its command, its JSON fields, the heading and criterion forms, its
  problems; `tests/tests/story.rs` — the reader's black-box test and the stories it plants;
  `.claude/skills/pinax/loop/lib.mjs` — the `Epic:` trailer a commit is read by, the records' folder per epic, the
  shared reports, the epic a branch builds; `.claude/skills/pinax/loop/brief.mjs` — how it runs the reader and reads an
  epic's size, risk and done check from the base's stories folder, and the trailer it asks for;
  `.claude/skills/pinax/loop/tally.mjs` — the trailers it greps history for, `Fixes-epic` in the judge's defects, and
  `retro decide --accept`; `.claude/skills/pinax/loop/report.mjs` — the ids a report records;
  `.claude/skills/pinax/loop/config.json` — the stories folder, the records folder and the judge's `fixes` key;
  `scripts/dev` — the `story` command; `tools/archcheck/src/table.rs` — the table's text naming the story reader

### ST68: Loop XVI: the check and CI run their parts side by side

The direction of 2026-12-19: CI and the local check faster, every test and lint still run on both platforms, the
loop's tests kept on macOS. Experiments outside the loop, on the branch `perf/ci-speed` (draft pull request #2), measured
each change against main's runs (run 50462987087 at f5b2c2c and the ten before it); this story lands those that paid.
The builder may take that branch's commits as its starting point, its tests first, as any story's code. Built by name
(`/pinax:feat EP16 ST68`). The check's parts are proven by the loop's tests, which drive the conformance checks' runner and `scripts/check.d/loop` on planted trees (AC66, AC67); what only a CI run shows is read from the `ci` step's listing of the pushed head's jobs (AC68, AC69).

- Where CI's time went: the Linux job 219 to 343 s (median about 312), the macOS check 344 to 528 s (about 428), of
  which Pinax's 757 tests took about 10 s and the loop's 117 took 85 s on Linux and 251 s on macOS (481 CPU s on a
  three-core runner); the flake's checks ran after the Linux check in the same job; the cargo cache held 1.2 GB of
  stale output and never refreshed, as `actions/cache` saves nothing when its key hits.
- The loop in one process (AC65): each loop step started a second node and ran one `git cat-file` per loop file, 259 ms
  a step against 122 ms run in its own process; the loop's tests make about 730 steps, so their CPU fell 27% (macOS
  441 to 324 s, Linux 168 to 121 s; locally 40 to 27 s wall).
- The loop's tests beside the build (AC66): locally, after a change to Rust, the check's median fell from 46.6 to
  36.8 s, faster in each of three interleaved rounds; with nothing to rebuild, within the noise. In CI, before
  sharding, the macOS check fell 250 to 190 s and Linux 127 to 108 s.
- Jobs of their own (AC67, AC68): the loop's tests in one Linux job and two macOS shares, the flake's checks in a Linux
  job beside the check: the macOS check fell to about 117 s and Linux to about 121 s. Three macOS shares asked for five
  macOS runners at once and kept the package job waiting 79 s, so two.
- The dependency cache (AC69): restore fell from 27 to 50 s to 6 to 8 s, the doctest phase (no doctests, but serde,
  schemars and the proc-macros recompiled each run) from 12 to 22 s to 2 to 4 s; a run after a lockfile or toolchain
  change is cold, once (196 and 236 s measured).
- Tried and left out: caching the Nix store (its restore took 67 s on macOS, about what it saved, and saving a new key
  70 s more); one template world per test file (about 8% of the loop's CPU, and conflicting with ST67's harness);
  splitting nextest across jobs (compiling dominates). The next lever, not in this story: the macOS package job
  (about 156 s) now sets the run's wall, which splitting the package's dependencies into a derivation of their own
  would cut.
- Measured after, from two and three runs, so approximate: the whole run about 160 s against about 428, set by the
  macOS package job; check jobs about 90 to 140 s; macOS loop shares at most about 120 s; Linux loop job 46 to 58 s.

- **Size**: S: the same tests run faster, in `scripts/dev`, the conformance checks' runner, `scripts/check.d/loop`,
  `loop.mjs` and CI's workflow, the code already measured on a branch. It adds guarantees to how the check stops (a
  failure ends every running check, the loop's report whole or absent) and two options (`--without`, `--shard`), and
  removes none. AC65 could ship apart from the rest; it stays, as a loop story is split only by what it risks
  (index.md, "Slicing"), and it carries the same medium risk as the rest, for about twenty lines of `loop.mjs`.
- **Risk**: medium: `scripts/**`, `.claude/**` and `.github/**` are medium triggers; it changes how the check that
  every gate reads runs and stops (process groups, a report written whole), and the loop's dispatch to the base's copy;
  nothing raises it: every test still runs once per platform, and the gate reads the same reports.
- **Status**: done
- **Depends on**: ST67
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `scripts/dev` — what `check` runs, in what order, and its options; `AGENTS.md` — Commands and the
  `scripts/check.d` row; `scripts/check.d/loop` — how the loop's
  tests run and write their JUnit report; `.github/workflows/ci.yml` — the jobs, their caches and what each runs;
  `.claude/skills/pinax/loop/loop.mjs` — how a step runs the base's copy of the loop;
  `.claude/skills/pinax/test/harness.mjs` — the stand-in for `scripts/dev` the loop's tests drive

### ST69: Loop XVII: CI time measured, flagged and weighed

The direction of 2026-12-19, that CI's time is taken into account in the loop and in what is developed from then on: the
loop records CI's time for every build as it records dollars and minutes, health flags a rise, and every change is
asked whether it adds time. Built by name (`/pinax:feat EP16 ST69`). Each behaviour is proven through the loop's
scripts, their black box.

- What CI costs a build: the loop waits for CI before a build counts as landed (ST63), so CI's wall is in every
  build's minutes; until ST68 it was about seven minutes a run, and nothing recorded it. The `ci` step already reads
  each run's jobs from `gh run view --json jobs` and keeps only their names and states; their start and end are in the
  same answer (AC72).
- What the tally then sets beside each build (AC73), against ST68's figures: the run about 160 s, the macOS package job
  about 156 s, the check jobs about 90 to 140 s, the macOS loop shares at most about 120 s. A loop share longer than
  the longest other job is the signal to add a share, within GitHub's macOS runners, or to make the tests cheaper.
  A cold-cache run costs about 110 s more, once, and is named rather than flagged.
- The local side (AC74): the gate records what the full check spent in all (its wall, CPU and load); per phase, a slow
  test or a new dependency shows in the build that added it rather than months later.
- The reviewers (AC75): the unit costs ST68 measured, a loop step about 130 ms of CPU, a test world about 175 ms, a
  black-box test that starts the binary about twice as much on macOS as on Linux, are recorded in the loop's config
  with their date, as a decision taken at a date, and given to the general reviewer with the gate's deltas; a new
  dependency, job or test world is CI time too. (ST71 measured a test world again, about 25 ms once copied from its
  file's template, and dates each unit on its own.)

- **Size**: M: what the `ci` step records, the report, the tally and health, the gate's phases, the general
  reviewer's brief and the loop's config, with their tests; one concern across the loop's records, so it stays whole.
- **Risk**: medium: `.claude/**` and `scripts/**` (the check's phase timings) are medium triggers; it adds measures
  and a kind of finding the general reviewer may raise, added time, which a build answers before `ready` as any
  other; no gate, check or floor changes, so nothing raises it.
- **Status**: done
- **Depends on**: ST68
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/gate.mjs` — the `ci` step's reading of runs and jobs, and the full check's
  record; `.claude/skills/pinax/loop/report.mjs` — what a report keeps; `.claude/skills/pinax/loop/tally.mjs` —
  health's baselines and thresholds, and what it sets beside each build; `.claude/skills/pinax/loop/brief.mjs` — the
  general reviewer's brief; `.claude/skills/pinax/loop/config.json` — the baselines, thresholds and bounds; `scripts/dev`
  — the full check's phases

### ST70: Loop XVIII: CI's Nix jobs from a binary cache

The direction of 2026-12-19 again, after ST68: CI faster still, every test and lint run on both platforms, the
cache trusted by its key alone and used only in CI. A second round of experiments outside the loop, on the branch
`perf/nix-cache` (draft pull request #3, never merged), measured each change against main's runs after ST68 and
ST69; this story lands the cache and the split it needs, and ST71 the rest. The builder may take that branch's
commits as its starting point (its two temporary commits and their reverts excepted), its tests first, as any story's
code, and improvements on it that are measured are welcome. Built by name (`/pinax:feat EP16 ST70`). AC77 is proven
by `scripts/dev check --nix`; what only a CI run or GitHub's settings show (AC78, AC79) the owner reads in the run's logs
and the repository's settings, the `ci` step's record giving the jobs' times alone.

- Where CI's time was after ST68 and ST69: a run about 170 s warm, set by the macOS package job (155 to 172 s: about
  30 s installing Nix, 34 s fetching nixpkgs and evaluating, 29 s fetching some 90 crates one derivation each, 44 s
  building) and the macOS check (150 to 166 s).
- The dependencies built apart (crane, the usual tool) are slower alone (macOS package 224 s against 156, one small
  derivation per crate); with the cache they pay: the macOS package job falls to 74 to 131 s (87 to 131 s when a
  crate changed, as most stories change one), the Linux package job from about 95 s to 17 to 55 s; locally a rebuild
  after a change to Pinax's source fell from 92 to 133 s to 63 to 66 s. Writing the cache costs 4 to 8 s a Nix job,
  on pushes to `main` only. A cold cache (empty, or a nixpkgs bump, which the `ci` record already names cold through
  `flake.lock`) costs one run about 220 s.
- After it and ST71: a run 118 to 157 s, set by the macOS check (about 45 s compiling, 68 s running the tests).
- Trust: Nix takes a path from the cache only signed with the pinned key; the token can write any path to it, so it is
  held by an environment only `main` may use. GitHub creates an environment a workflow names, unrestricted, if it does
  not exist, and gives a repository secret to a pull request from this repository, so the environment's rule and the
  secret's removal close the gap (AC79): the owner makes them at a time of their choosing, the writer job already naming the
  environment. Until then the token stays a repository secret, which a pull request from this repository could
  read, as today, but its reach grows: today no job uses the cache, and after ST70 main's CI runs what the cache
  holds, so whoever reads the token can change what main's CI tests until the move. Only the owner and the sessions they
  start push branches here, and the move is the owner's to make soon after ST70 lands. A poisoned path
  would reach CI's builds alone (the patched git-crypt, the dependencies, Pinax), never a developer's machine.

- **Size**: S: one capability, CI's Nix jobs taking the dependencies' build from a cache, with the split of the
  package that the cache needs to pay; the code already measured on a branch, and nothing removed.
- **Risk**: high: `flake.nix`, `flake.lock`, `nix/**`, `.github/**` and `scripts/**` are medium triggers, and it is
  raised because CI then runs binaries it did not build, the patched git-crypt the encryption tests rely on among
  them: whoever can write the cache can change what CI tests, so the trust rule the diff holds (the pinned key, writes
  from pushes to `main` alone, the writer job naming the environment, nothing outside CI) is the security reviewer's
  to read, and the token's move into that environment, which no diff shows, is the owner's (AC79), the gap until then
  named in the prose above.
- **Status**: done
- **Depends on**: ST69
- **Open decisions**: none
- **Done when**: `scripts/dev check --nix`
- **Contexts**: Build and verification
- **Read**: `nix/package.nix` — how the package and its checks build; `flake.nix` — its inputs and checks;
  `.github/workflows/ci.yml` — the jobs, their caches and tools; `AGENTS.md` — Commands and the CI paragraph

### ST71: Loop XIX: CI's downloads pinned by their sums, and template test worlds

The rest of the second round (ST70): CI's macOS jobs take bash and node as downloads checked against sums the
repository pins, in place of Homebrew and `setup-node`, and the loop's tests build each world from a template. Built by
name (`/pinax:feat EP16 ST71`), from the same branch, with the same welcome to measured improvements. AC81 and AC83
are proven by `scripts/dev check` and the loop's tests; AC82 the owner reads in the run's logs.

- bash built once from the flake's pin and kept in GitHub's cache: 8 to 16 s to about 2 s a macOS job (about 70 s the
  first run on a new version, fetched from ftp.gnu.org); node from nodejs.org: 6 to 12 s to 3 to 5 s on macOS, 4 to 2
  s on Linux. The branch fetched bash unchecked and node against sums from the same host, which catches corruption
  and not a changed source; the sums are pinned in the repository instead (AC81), as tools.env already pins versions.
- Template worlds: ST68 left them out because they would collide with ST67's rewrite of the harness, which has since
  landed. 8% less CPU for the loop's tests, within noise in CI's wall, kept for the local check and the red and gate
  steps, which run under the load of builds side by side (ST19's gates ran at load 36 to 87).

- **Size**: S: two small changes the second round measured, CI's downloads and the harness's worlds, each in a few
  files; one story because each is too small for a build of its own and both carry the same medium risk (index.md,
  "Slicing", for a loop story).
- **Risk**: medium: `.github/**`, `scripts/**` and `.claude/**` are medium triggers; it changes which binaries CI's
  macOS jobs run, held to pinned sums, and how the loop's tests build their worlds, each test still isolated; nothing
  raises it.
- **Status**: done
- **Depends on**: ST70
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.github/workflows/ci.yml` — the macOS jobs' tools; `.github/tools.env` and `scripts/check.d/tools` — the
  pinned versions and their check; `.claude/skills/pinax/test/harness.mjs` — how a test world is built;
  `.claude/skills/pinax/loop/config.json` — the unit costs

### ST72: Loop XX: the builder's facts as an outline, and its reading measured

The direction of 2026-12-19, after the tally showed where a build's dollars go: the builder is 80% of a build's
cost (its 20 last builds $311.76 of $391.82), and 70% of that is reading its own context again, which every request
sends whole ($217.18 of cache reads, about 207k tokens a request). A file read early rides every later request. The
facts file P16 added prints whole the files of the story's contexts, up to about 96 KB (ST21's 99 KB, about 25k
tokens, its generated `clippy.toml` among them), and builders then read the files it left out, or read again the ones
it held. This lands P37 (the outline) and P38 (the reading it changes, measured). Built by name (`/pinax:feat EP16
ST72`). The other levers chosen land in ST73 (reading by range, reads together, the session's model and effort); starting fresh agents for each phase of a build was left out, because an agent's opening context is written
to the cache at 12.5 times what reading it again costs, and it reads the files again.

- The facts file's text is what the builder cannot read more cheaply elsewhere: the story's section, the glossary's
  text, brain.py's lines (outside the checkout), and the files the Read line names because the story needs them; the
  rest it shows where things are, and the builder opens the range it needs.
- P37's arithmetic: a M build makes about 128 requests, so a token read before its 20th rides about 108 more; each
  10k tokens costs about $0.64; cutting the file from about 24.5k tokens to 8k saves about $1.06 a M build, less the
  ranged reads it then makes: about $0.7 a M build and $0.3 a S build expected.
- P38 records the reading before the first write, so the next retro judges the outline apart from which stories
  happened to be built.

- **Size**: M: the facts file's outline and its bounds (the brief, the config, the skill's wording), and the report's
  and tally's new measure, with their tests; one concern, what the builder reads first and what that costs.
- **Risk**: medium: `.claude/**` is a medium trigger; it changes what the builder is given and what the report
  records, no gate, check or floor, so nothing raises it.
- **Status**: done
- **Depends on**: ST71
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/brief.mjs` — the builder's facts file and its bounds; `.claude/skills/pinax/loop/report.mjs`
  — what a report keeps; `.claude/skills/pinax/loop/tally.mjs` — the measures set by loop change;
  `.claude/skills/pinax/loop/config.json` — the facts bounds; `docs/design/proposals.json` — P37 and P38 as proposed

### ST73: Loop XXI: how a build session reads and starts

The rest of the levers chosen on reading (ST72), and the session's start: a read guard (P19), the reads a builder or
reviewer already knows it needs issued together (P43), and the command that starts a build at its brief's model and
effort (P36). Built by name (`/pinax:feat EP16 ST73`).

- P19: 17 whole reads of 10 to 24k tokens over 12 builds (the loop's own scripts, a saved diff) rode every later
  request, $0.66 a build; the skill already asks for ranges, and builders still read whole. A guard enforces it in the
  loop's sessions alone, since a project hook would also bind the owner's own sessions.
- P43: the builder makes 1.08 tool calls per read request and the general reviewer 1.13, so reads go one a request,
  each paying the whole context again (about 240k tokens for a builder answering findings); a median 23.5 read
  requests directly after another in a M build, $1.93 of cache reads; about $0.8 a M build and $0.4 a S build
  expected if 30% merge. P19, P37 and P43 share their saving; they do not add up.
- P36: the brief sets the builder's model and effort, but nothing in the loop starts the session, and nothing inside
  one changes its effort: 7 of 9 builds briefed into the effort trial ran at high, so after a week it had counted none
  (EP9's retro). A command line does it, `claude --effort <level>`, for the whole session, which is the build's; the
  session that drove ST71 passed it by hand, and ST71 was the trial's first build.
- The retro skill's steps still gave the proposer an inline prompt that `retro record` refuses (EP9's retro);
  the loop's `retro brief` is the one source.

- **Size**: M: three capabilities usable apart (a read guard in the loop's sessions, the start command, the measure
  of reads together) and their wording, each a few lines in the same files (the feat skill, the loop's commands, the
  tally); kept in one story because three builds would each pay an opening context for one build's work.
- **Risk**: medium: `.claude/**` is a medium trigger; the guard refuses a kind of read and must leave every step's
  own reads (the facts file, the brief, Edit's read before it) working, so the general reviewer reads that it does.
- **Status**: done
- **Depends on**: ST71
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/skills/feat/SKILL.md` — what the builder is asked to do; `.claude/agents/pinax-reader.md`
  — the reviewers' agent; `.claude/skills/pinax/loop/loop.mjs` — the
  loop's commands; `.claude/skills/pinax/skills/retro/SKILL.md` — the retro's steps

### ST74: Loop XXII: the loop's records hold through a red CI, a rebase and two lanes

The direction of 2026-12-19, bundling the loop's faults before EP11. P44: after a red CI the loop answers "stop"
at the first pushed head forever, and gives the fix no way through gate, ready, push and ci; ST18's fix 23417d6 was
pushed by hand, its CI passed, and the build was still recorded stopped ($37.93, 59 minutes, M high, out of the tally),
so the judge's red-CI signal (P23) can never fire. A spec run stacked on ST18's red push inherited it and was told to
fix it. And answers recorded before a rebase name commits the branch no longer holds: ST13, ST20, ST21 and ST70's
reviewers were given pre-rebase hashes. Built by name (`/pinax:feat EP16 ST74`).

And two faults of parallel builds and the red step (AC96, AC97), each a few lines. ST20's red counted a test failing
in its setup (a `git mv` into a folder it had not made) as proven red; red.mjs already refuses a setup failure when it
can tell one, and for Rust any panic reads as an assertion. ST18 and ST19 both wrote D-013 in two lanes the same hour,
and nothing noticed until a rebase.

- **Size**: M: four small outcomes that could ship apart (the landing after a red run, an answer's commit after a
  rebase, red telling setup from an assertion, a decision's number checked at the gate), merged by the choice of
  2026-12-19 because each build pays a fixed overhead (its brief, red, its checks, its reviewers, a CI wait) of about
  $3 to 5 and 10 to 15 minutes; each is a few lines in the loop's scripts (lib.mjs, review.mjs, red.mjs, gate.mjs) or
  the harness's setup helpers, and all keep the loop's record true when builds run side by side.
- **Risk**: medium: `.claude/**` is a medium trigger; it changes when a story counts landed, which commits a
  finding's answer names and what red counts, all read by the judge, and the harness's setup helpers, which no trigger
  names, so the general reviewer reads the landing against ST18's and ST70's cases and the tests reviewer that no
  assertion past setup is lost.
- **Status**: done
- **Depends on**: ST72
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/lib.mjs` — the landing a run follows; `.claude/skills/pinax/loop/brief.mjs` —
  what `next` names; `.claude/skills/pinax/loop/gate.mjs` — ready, push and ci; `.claude/skills/pinax/loop/review.mjs`
  — answers and their commits; `.claude/skills/pinax/loop/report.mjs` — when a report lands;
  `.claude/skills/pinax/loop/red.mjs` — what counts as red; `tests/src/lib.rs` — the harness's helpers

### ST76: Loop XXIII: macOS in CI and locally: its check split, time read truly, its paths shown on Linux

CI's run is now set by the macOS check: 150 s at ST69, then 183, 202, 204, 233, 187 and 218 s as EP9's tests landed,
past the 180 s ceiling, and never flagged, because the `ci` step named each of those runs cold (P45: its cache key
names `Cargo.lock` and every manifest, which most stories change, while rust-cache restores the job's previous cache).
Locally, every build this session had its phases flagged as grown against a base measured warm in another checkout
under another load (build 0.6 s against 15.5 s), and reviewers spent turns explaining them away. Built by name
(`/pinax:feat EP16 ST76`).

- Splitting the macOS check in two, as the loop's tests are, should bring a run back to about 130 to 150 s; each
  share pays its own setup (about 30 to 45 s of compiling), which the cache keeps warm.

And macOS's paths shown on Linux (AC101): ST18's red CI came from git resolving the store's path through macOS's
`/var` → `/private/var` link (fix 23417d6), which the Linux sandbox has no link to show; git-adapter and store-path
stories keep coming (P47).

- gpg's socket path has a length limit (about 107 bytes on Linux), so the link's path must stay within it, and the
  harness's guard that a test never reaches a real store must hold under the link.

- It runs beside ST74 in the other lane, on purpose: both touch the gate's `ci` step (ST74 which head it follows,
  this its cold rule per job) and the harness (ST74 its setup helpers, this its sandbox), in different functions, so
  the second to land rebases onto the first and keeps both, as every pair of lanes has this session; ordering them
  would cost a round of wall time for a rebase.

- **Size**: M: CI's macOS check in shares, the `ci` step's cold rule per job, the gate's phase comparison, and the
  harness's sandbox reached through a link, with their tests; one concern, what macOS costs and shows, merged by
  the choice of 2026-12-19 to save a build's fixed overhead (ST74). Merged, its medium parts run at the link's
  high risk too: high effort, a tests reviewer before the code and the security reviewer, about $1 of reviewers in
  the tally's last builds (tests $6.52, security $6.45 over 20) against the $3 to 5 and 10 to 15 minutes a second
  build would cost; that trade was taken.
- **Risk**: high: `.github/**`, `scripts/**` and `.claude/**` are medium triggers, and it is raised, judged, by the
  harness's link: every black-box test and every red step runs through it, the encryption tests among them, and the
  real-store guard (`crates/pinax-cli/src/root.rs`, `crates/pinax-fs/src/store.rs`, a medium trigger if a fix must
  touch it) resolves links, so a sandbox whose link resolved outside it would reach a real home; the security reviewer reads
  the guard under the link.
- **Status**: done
- **Depends on**: ST73
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sandbox_link.rs .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: File system adapter; Command line (composition root); Build and verification
- **Read**: `.github/workflows/ci.yml` — the jobs and their shares; `.claude/skills/pinax/loop/gate.mjs` — the `ci`
  step's cold rule and the gate's phases; `.claude/skills/pinax/loop/tally.mjs` — health's CI flags;
  `.claude/skills/pinax/loop/config.json` — the CI thresholds and cache key;
  `tests/src/lib.rs` — the harness's sandbox; `crates/pinax-cli/src/root.rs` — the real-store guard;
  `crates/pinax-fs/src/store.rs` — how a store's path is resolved through its links

### ST78: Loop XXIV: brain maps what, not how; refactors through the loop; the loop's tests when the loop changes

The principle of 2026-12-19: brain maps what Pinax does, never how. Only the published language (the glossary)
must match brain; behind it git, git-crypt, gpg, dstask, the standard library or a maintained crate come first, and
our own code only where none does the job (AGENTS.md rule 10 and "The reference behaviour"). The reinvention audits of
that day found the loop invites ports: every story cites brain on a line called "Ports", the facts file prints those
lines whole as the first thing a builder reads, and no reviewer asks what a tool already does. ST29, ST32, ST34 and
ST35 had their swaps written into their text by hand in the change that wrote this story; this story makes the loop
ask on every story. Built by name (`/pinax:feat EP16 ST78`).

- The line: `Ports (brain.py lines):` becomes `Brain's behaviour (brain.py lines):` on every story of EP1 to EP15 (45
  lines), in the template and in index.md's format (which names it and says it cites what brain does, for the
  builder to match at the published language), in each epic's Reference ("the brain.py lines whose behaviour it
  matches", in place of "the lines it ports"), in one commit with the config's pattern (`facts.ports`) and the facts
  file's tests, so no brief reads a line its config no longer names. The epic reader does not read the line (the
  facts file does, by the config's pattern), so xtask is unchanged by it.
- The facts file prints brain's cited lines under a heading that says what they are: the behaviour to match where the
  glossary pins it (what a command prints, refuses, writes and exits with), never code to translate; brain's loops,
  parsers and Python types carry over only where the published result depends on them.
- The feat skill and the builder's brief: before writing a parser, a format, a matcher, a date or path routine, a
  worker pool or a test helper, look for the standard library, a crate the workspace already has, a maintained crate,
  or a feature of the programs Pinax runs; write our own only where none does the job, with the reason in a comment
  where it is written (D-003). The general and spec reviewers' lenses (`FOCUS`) each ask it of what they read.

And refactors (index.md: the Refactor field and "Slicing", written with this story's spec). EP17's swaps change no
behaviour, and the loop has no path for a story with no red: red refuses a tests commit whose tests all pass, and the
one exception is a story that reshapes the tests alone. Three review findings after ST10 stayed open for want of one.
A refactor's guard is the black-box tests already there, kept unchanged, which the gate holds it to.

And the loop's tests only when the loop changes (the decision of 2026-12-19). At 5c56964 they were the check's
longest phase (68 to 99 s of wall beside Rust phases of 35 to 75 s), 759 test-seconds a check against the product's
437, and in CI three jobs a push (one Linux, two macOS shares, about 300 s of runner time, 240 of it macOS), whatever
the change touched. When a change touches the loop they still run in full, on Linux and macOS both, kept
for building Pinax on a Mac. The loop's paths become one list in its config, which the risk table's loop row,
`scripts/check.d/loop` and CI's loop jobs read (through the script), and which ST79's tally and retro facts read in
place of the domain map. CI's loop jobs keep their names and run their first step on every push, so a run's record
still lists them; the checkout fetches the range the step compares.

- **Size**: M: four parts of one concern, what the loop asks of a story and runs for it (the line and its framing,
  the tools-first wording, the refactor path, the loop's tests by path), each a few lines in the same files (the brief,
  red, the gate, the feat skill, `scripts/check.d/loop`, CI's loop job) and the 45-line rename; one build, as was
  asked of this round, rather than four paying the same opening.
- **Risk**: medium: `.claude/**`, `scripts/**` and `.github/**` are medium triggers; it changes what red counts and
  what the gate refuses for a refactor, and when the loop's tests run, so the general reviewer reads that a change
  touching a loop path never skips them and that a refactor never passes with a black-box test it changed; nothing
  raises it.
- **Status**: done
- **Depends on**: ST76
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/brief.mjs` — the facts file's reference lines (`portsOf` 369, `referenceUnits`
  642) and the reviewers' lenses (`FOCUS` 1316–1330); `.claude/skills/pinax/loop/config.json` — `facts.ports` and the
  risk table's loop row; `.claude/skills/pinax/loop/red.mjs` — what counts as red; `.claude/skills/pinax/loop/lib.mjs`
  — `testsOnly` (624–640), the one story with no red today; `.claude/skills/pinax/loop/gate.mjs` — the test paths
  changed since red and the JUnit reports it reads; `scripts/check.d/loop` — the loop's tests in the check;
  `.github/workflows/ci.yml` — the loop jobs (158–181); `xtask/src/main.rs` — the story fields the reader gives
  (270–296); `.claude/skills/pinax/skills/feat/SKILL.md` — the builder's steps

### ST79: Loop XXV: one shape, one reader, one map

The tooling audit of 2026-12-19 (at 5c56964): the loop carries about 1,050 lines of scripts and tests that read
shapes no run writes any more, a second parser of the epics (rule 4: two parsers of one format) and a second map of
the tree beside the declaration. Pinax is not in use and the loop's records owe nothing beyond what the next retro
reads, so they go, with one throwaway rewrite of the kept records. Built by name (`/pinax:feat EP16 ST79`).

- The D-012 rename layer: `loop/mapping.mjs` (102 lines), `scripts/d012-rename.mjs` (132), `test/rename.test.mjs`
  (301 lines, 28 s of test time) and about 63 call sites (`storyIds`, `SPECS.before`, the `Epic:` and `Fixes-epic:`
  trailers, the brief's saved records, the report's earlier copies); the nested re-rating (`review.mjs` 35–47); the
  span read from a report before spans (`span.mjs` 135–143); stamps before milliseconds (`lib.mjs` 146–155); the
  README's mapping.mjs section. Defects named only by old `Fixes-epic:` trailers are no longer counted: the judge's
  windows from before D-012 lose them, which the rewrite's before-and-after tally shows.
- The tally's recounts of old reports: `tally.mjs` 81–253 (reports read from `result.json`, `recount`, `specOf`,
  `ranOn`, `riskOf`'s fallbacks), 346–366 (`ranOf`'s transcript fallback), 494–507 (`remeasure`, which ST80's
  table also deletes).
- Proofhouse's leftovers: `red.mjs` 43–110 (pytest's node ids, `.py`, its `--junitxml` default, `.run/red`);
  `lib.mjs` 510–521 (`precheck`, with its calls in red and the gate and the config's `precheck: {}`) and
  `junitFailures`' advisory property and ruff's naming (453–509); `brief.mjs` 60–72 (`story_criteria`), the Touches
  and estimate gaps (880–903, 945) and the Touches lines (1533); `lib.mjs` 157–162 (`estimateOf`, the config's
  `epic.estimates`).
- The domain map: the config's `domains`, `lib.mjs` 657–757 (`files`, `domains`, `touchedAll`, `headOf`, `byName`,
  `byPath`, `inNoDomain`, `loopGlobs`), `loop/domains.mjs`, the brief's domain sheet (`facts`, 189–237, and its
  lines, 880–903), and the check that every file of the checkout is in a domain (`scripts/check.d/loop`, the brief's
  test). The builder's files come from the declaration through the computed Read list (D-010); where the loop needs
  its own files (the tally's loop changes, the retro's facts, `factsOf` in `tally.mjs` 666–675) it reads the config's
  loop paths (ST78). If a reviewer's brief reads the domain sheet's past stories, that line is computed from the
  declared contexts instead.
- One epic reader, xtask, by the audit's first option: xtask gains `--at <rev>` (the epics as that commit holds them,
  through git) and gives each story's size and risk with their reasons, its done check's commands, its status and its
  Refactor field; the loop's parser goes (`brief.mjs` 86–185: `sectionIn`, `fieldIn`, `fieldsAtBase`,
  `sectionAtBase`, the reading in `declaredOf`, `doneCommands`, `specRisk`; `gate.mjs` 354–377, `epicStatus`).
  Chosen over moving the reader into the loop, which would save more (xtask and `tests/tests/story.rs`'s 24
  test-seconds) but drops a path of the declaration's Build and verification context (`xtask/**`), a map change that
  goes apart with its decision record (index.md, "Slicing"); and it keeps the loop's tests free of Markdown, since they
  plant the reader's answers already.
- The rewrite: a script under `tmp/scratch/`, run once by the builder before the deletion lands and never committed,
  rewrites the clone's shared reports (`<git-common-dir>/pinax-loop/reports/`), each live worktree's
  `tmp/loop/*/report.json` and `docs/design/proposals.json` into the current shape (ids and fields in D-012's words,
  the span and the re-rating flat, a run recounted by today's rules while its transcripts remain), so the next
  retro's tally reads only that shape.

- **Size**: M: deletion across the loop's scripts, tests and config, the epic reader's fields moved into xtask, and
  one rewrite of the records; one concern, one shape of every record, one reader of the epics and one map of the tree.
- **Risk**: medium: `.claude/**` and `scripts/**` are medium triggers and the deletions one too; it changes where the
  brief reads the size, the risk and the done check (which set the builder's effort and the gate's commands) and what
  the tally counts, so the general reviewer reads that a brief and a gate on a planted epic take the same calls as
  before, and the before-and-after tallies (AC113); nothing raises it.
- **Status**: done
- **Depends on**: ST78
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/mapping.mjs` — the rename layer and what reads through it;
  `.claude/skills/pinax/loop/tally.mjs` — the reports, the recounts and the loop changes (81–253, 346–366, 494–507,
  666–675); `.claude/skills/pinax/loop/brief.mjs` — the epic parser (86–185), story_criteria (60–72), the domain sheet
  (189–237, 880–903); `.claude/skills/pinax/loop/lib.mjs` — precheck (453–521), the domain map (657–757);
  `.claude/skills/pinax/loop/red.mjs` — pytest's paths (43–110); `.claude/skills/pinax/loop/gate.mjs` — `epicStatus`
  (354–377); `xtask/src/main.rs` — the reader and its fields; `tests/tests/story.rs` — the reader's black-box tests;
  `.claude/skills/pinax/README.md` — the mapping.mjs section

### ST80: Loop XXVI: every measure names its decision; phases by their own CPU, CI's caches read; four faults

Decided on 2026-12-19: every measure the loop keeps of itself names the decision made with it, and one
that informs no decision is deleted. At 5c56964 the self-measurement (the report, its span, the tally and its judge,
the trial, the baselines, the cache lifetime, the misses, the phase timing, CI's cold-cache inference) was about
2,400 lines of scripts and 1,800 of tests, twice the part that guards a build, and each measure came in by a proposal
of its own with nothing to retire it. Two measure the wrong thing: the gate's `cpu_seconds` is the whole machine's
busy time (`lib.mjs` 164–181: 4,595 s for a 200 s check, every lane's work counted), and its phase flag fired on 26
of 64 gates, mostly other lanes' load; CI's cold cache is predicted from the diff, a hand reader of `Cargo.lock`
among it (`gate.mjs` 639–713), where the cache itself says what it restored. And four faults found since ST74
(below). Built by name (`/pinax:feat EP16 ST80`).

The measures and the decision each serves, as this story's spec found them (the table is confirmed with the spec):

| Measure | The decision it serves | Here |
|---|---|---|
| A build's dollars, minutes and agents (the report, its span) | when a retro is due, and every verdict below | keep |
| Health's baselines by size, and its flags | when a retro is due | keep |
| The judge (each loop change on cost, time and quality, defects and red CI among it) | keeping or reverting a landed loop change | keep |
| The effort trial | the effort XS and S builders run at | keep until it has counted its builds |
| The cache measure (the builder's longest wait, its writes at the 5-minute rate, P4) | the builder's cache lifetime | keep until it is set (the config's `cache` rule) |
| The reading before the first write (P38) and the reads together (P43) | the verdicts on P37 and P43 | keep until the retro after this story judges them |
| The forecast: declared size and risk beside their re-ratings, a miss named twice | how stories declare size and risk | keep |
| A build run off its model or effort (`apart`, `off_brief`) | which builds the baselines and the trial count | keep |
| The check's phases | the general reviewer's added-time finding | keep, by each phase's own CPU |
| CI's run and job walls, health's CI flags | a change to CI (a share, a cache) | keep, its cold jobs read from the caches |
| The unit costs (`costs.units`) | the general reviewer's added-time finding | keep |
| The price of a move that gives a role facts from a script (P2) | the fact sheet: decided (P16 landed in ST62, P1 dropped) | delete |
| A story's size measured again by lines (`remeasure`) | none: a size is judged, never counted (AC9) | delete (ST79 removes it) |
| A risk trigger predicted over or under its diff, in reports from before stories declared their calls | none: those reports' shape goes (ST79) | delete |
| The machine's CPU and load (`cpu_seconds`, `load_now`, `checkTime.load`, `suite.loaded`) | none: the machine's, not the change's | delete |

- A phase's own CPU: `scripts/dev`'s `timed` (194–208) and `scripts/conformance`'s (53–67) run each phase under bash's
  `time` keyword (`TIMEFORMAT`, which reports the waited-for children's user and system time, so another lane's work
  never counts), and `phases.tsv` carries it beside the wall in place of the load; the gate's comparison
  (`gate.mjs` 214–317) sets CPU against CPU, as AC100 set wall against wall, in the same checkout and warm.
- CI's caches: a step after each check job's `Swatinem/rust-cache` restore (ci.yml 67, 152) records what came back:
  an exact hit by its `cache-hit` output, a partial one when the target directory came back without it, nothing
  otherwise; the `ci` step reads which of the job's steps ran. The package jobs read their dependencies from Cachix,
  which says nothing of the kind, and are never named cold: a nixpkgs bump, their one cold case, shows once in health.

The four faults (loop-problems, ST74 to ST25):

- `base()` (`lib.mjs` 192): a push record whose head CI recorded red, and which is an ancestor of HEAD, gives its old
  base even when its run has a report or a later base passed CI past it; in the specs worktree a stopped spec run's red
  push made the next proposals commit read as ST74's. Its fix carries `Fixes-story: ST74`.
- `review.mjs` 132 numbers new findings from the count of those recorded, so a review recorded again repeats ids and
  answers reach the oldest copy (ST22's builder recorded three times to get past it).
- A judged raise loses its reviewers: ST76 declared high so the security reviewer would read the harness's link, the
  general reviewer re-rated medium, and `riskNow` (`lib.mjs` 643–652) took the re-rating, below the declared level, so
  `next` never asked for the security review (run by hand after landing).
- The brief names the published parts of a declared context that exists, but not of one the story creates (ST25):
  their files do not exist at `origin/main`, so the facts file passes over them, and the builder learns of them at
  review.

- **Size**: M: one concern, what the loop measures of itself and whether it is true (the measures' table and its
  deletions, the phases' CPU, CI's caches), with four faults of a few lines each in the same scripts, carried here by
  the choice of fewer builds for this round.
- **Risk**: medium: `.claude/**`, `scripts/**` and `.github/**` are medium triggers and the deletions one too; it
  changes the reviewers a story gets (a declared raise held) and what health and the gate flag, so the general reviewer
  reads that no deleted measure feeds a kept one and that a declared raise holds; nothing raises it.
- **Status**: done
- **Depends on**: ST79
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/config.json` — `health`, `retro`, `cache`, `checkTime`, `ci`, `costs`;
  `.claude/skills/pinax/loop/tally.mjs` — the measures it prints; `.claude/skills/pinax/loop/gate.mjs` — the phases
  (214–317) and CI's cold rule (639–713); `.claude/skills/pinax/loop/lib.mjs` — `machine` (164–181), `base` (192),
  `riskNow` (643–652); `.claude/skills/pinax/loop/review.mjs` — how findings are numbered (132); `scripts/dev` —
  `timed` (194–208); `scripts/conformance` — `load_now` and its `timed` (53–67); `.github/workflows/ci.yml` — the
  rust-cache steps (67, 152); `.claude/skills/pinax/README.md` — "What the report and the tally measure"

### ST86: Loop XXVII: a scout on Haiku reads before the builder's tests (P51's trial)

Decided on 2026-12-20. The builder reads before its tests one request at a time: ST30's made about 30 reading
requests before its first write, joining commands with `;` in half of them but rarely issuing calls together, because
each read decides the next. P43 (read what you know together) had no measured effect (69% of reads still follow a
read), and P37's outline moved reads from the facts file into requests (21 to 29 before the first write). Every token
read stays in the builder's context for its ~80 later requests, and cache reads are 71% of its dollars (P51). A scout
on Haiku does that exploring in a context of its own and hands the builder where each thing is; what must be exact,
brain's behaviour and the glossary's text, the facts file already prints whole, and the builder still opens the ranges
it edits. P51's arithmetic, with the scout at Haiku's price ($1 in, $5 out, $0.10 cache read, the config's `prices`):
the builder's 102k of reading becomes a 20k digest over ~80 requests (−$3.28 of cache reads), the scout's ~25 requests
and digest cost about a fifth of an Opus reader's ($1.9 → about $0.4): about −$3.5 a M build net of the builder's
ranged re-reads, against −$2.0 with the reader on Opus. A trial, not a rule: three M builds, judged by the retro after
them; if the builder re-reads most of what the digest named, the scout moves to Sonnet before it is dropped. Only the
reading before the tests: the builder's later reads are of exact ranges it edits, fixes or a finding names. And what
must be exact must reach it: ST30's facts file filled its 32 KB with the glossary's text and outlines and left both of
brain's cited ranges out, so its builder read brain.py again in 11 requests.

- **Size**: M: one concern, what the builder has in hand before its tests: a role added to its first step and
  measured (the brief, the report, the tally, the config and an agent file) and the facts file's order.
- **Risk**: medium: `.claude/**` is a medium trigger; it changes what every M builder reads before its tests, and a
  digest that misleads gives tests aimed wrong, which red and review still catch; it touches no product code and no
  published language.
- **Status**: done
- **Depends on**: ST80
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/config.json` — `models` (its `trial`), `prices`, `measures`;
  `.claude/agents/pinax-reader.md` — the agent file the scout's follows; `.claude/skills/pinax/loop/span.mjs` — how a
  role is named (206–240); `.claude/skills/pinax/skills/feat/SKILL.md` — step 1; `.claude/skills/pinax/loop/report.mjs` —
  `readingOf` (123–175)

### ST97: Loop XXIX: a change's checks scale with what it touches

Decided on 2026-12-20, with P59 accepted into it. Every change today pays for the whole product suite: a change
to the specs alone, markdown under `docs/design/`, ran four full Rust checks and CI's whole Rust suite (PR #23: $9.57,
36.5 min for two stories' text), and ST94, one skill description, the same. CI's Linux check is the run's longest job
(370 s on ST93's run, against 223 and 281 s for macOS's two shares), and every merge to `main` runs the whole check
again on the tree its pull request already passed. One concern, what a change's checks cost, in the files that hold it:
`scripts/dev check`, its conformance checks and CI's workflow.

- **AC97a** `test`: `scripts/dev check` on a change whose files are all documents (the class below) runs the
  conformance checks that read documents, prose and archcheck, and not formatting, clippy, the workspace's build, its
  tests or its doctests, and says which it left out and why; the gate takes it as that change's full check.
- **AC97b** `test`: a change that touches any file outside the class runs every check, as today.
- **AC97c** `test`: the class of documents is declared once, in the loop config beside `loopPaths`, and holds no
  path of `loopPaths`, no file the loop or its tests read (the epics' index and template, the decision records the
  loop's tests cite, the proposals), and no path of a context the declaration names; a test holds each.
- **AC97d** `person`: on a pull request of documents alone, CI's check jobs run the same checks and end their other
  steps saying so, each job still reporting success for the ruleset (the owner reads that run).
- **AC97e** `person`: CI's Linux check runs the workspace's tests in two shares (`--tests-share 1/2`, `2/2`), as
  macOS's does, formatting, clippy and the conformance checks in the first; the step walls of the Linux job before the
  split are recorded beside its walls after, and the loop config's CI baseline is the first warm run after it (P59).
- **AC97f** `person`: a push to `main` whose tree is its merged pull request head's tree runs no tests in its check
  jobs, saying so, and runs clippy only when its compile cache's key is new (a changed lock file, manifest or
  toolchain), so the cache it saves holds what pull requests then restore; any other push to `main` runs every
  check.
- **AC97g** `doc`: AGENTS.md (its Commands and CI paragraphs), the loop's README and the workflow's header say which
  changes run which checks, that Linux runs in two shares, and what a merge's run on `main` runs.

Brain's behaviour (brain.py lines): — (the loop's own checks)

P59's arithmetic: Linux's check median 224 s over ten warm runs against macOS's shares' 193.5 and 176 s; the tests'
474 CPU s on a 4-vCPU runner, about 120 s, halved by a second share. Its expectations: an M or S build's minutes −0.5,
its dollars −0.15 (the builder's wait on CI).

- **Size**: M: one concern, a change's checks by what it touches, across the check, its conformance checks and CI's
  workflow.
- **Risk**: medium: `scripts/**` and `.github/**` are medium triggers; a class drawn too wide lets a product change
  skip its tests, which AC97b and the reviewers guard.
- **Status**: done
- **Depends on**: ST86
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST96: Loop XXVIII: every run priced at today's rates

The config's `prices` are the previous generation's, read on 2026-12-13 from Proofhouse's config: Opus 5.5 at $5 in,
$25 out, $0.50 a cached read, where its price is $4, $20 and $0.20; Sonnet 5.5 at $3, $15, $0.30 for $2, $10, $0.10;
Haiku 5.5 at $1, $5, $0.10 for $0.10, $0.50, $0.01. Cached reads are most of every build's dollars, so every report
since has said about 1.9 times what the run cost, and every judgment made in dollars (health against its baselines, the
judge's verdicts, the retro's arithmetic) read the wrong prices. Changing the table alone would set new runs against
runs and baselines priced the old way and read the difference as a gain. So every measure in dollars reads today's
rates: a report written before this change was priced at the table of 2026-12-13 (Fable 5.2's at its own, unchanged),
and each kind of its dollars (input, output, cached reads, cache writes) is that kind's dollars times the model's new
rate over the old one. A report keeps one count of cache writes, the 5-minute and 1-hour ones together, and each
model's two write rates fall by the same factor, so its write dollars reprice exactly.

- **AC96a** `test`: the config's `prices` hold today's rates, with the day they were read and where: Opus 5.5 $4 in,
  $20 out, $0.20 a cached read, $5 and $8 a cache write (5 minutes, 1 hour); Sonnet 5.5 $2, $10, $0.10, $2.50, $4;
  Haiku 5.5 $0.10, $0.50, $0.01, $0.125, $0.20; Fable 5.2 as it is.
- **AC96b** `test`: a run's report prices at those rates: a million Opus 5.5 cached reads is $0.20 in it.
- **AC96c** `test`: the tally, health and the judge read a report written before this change at today's rates, so it
  and a new report of the same tokens and cache writes show the same dollars.
- **AC96d** `test`: each of health's fixed dollar baselines (the config's `health.baseline`) says the prices it was
  measured at, and health reads it at today's rates by AC96c's rule, so a build that cost what its baseline's builds
  cost is not read as cheaper.

Brain's behaviour (brain.py lines): — (the loop's own measures)

- **Size**: S: one table, one rule for reading a report's dollars, and the baselines it sets.
- **Risk**: medium: `.claude/**` is a medium trigger; every measure in dollars moves, though no gate, verdict on code
  or product file does.
- **Status**: done
- **Depends on**: ST86, ST97
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST98: Loop XXX: the builder's model and effort by risk, and Sonnet tried at low and medium risk

Decided on 2026-12-21, with P49, P57 and P60 accepted into it. The builder's effort follows the declared risk
alone (medium at low risk, high at medium and high), and the effort trial that ran XS and S builders at medium has
counted its five builds and held (0.6 findings of medium or higher a build against 1.25 at the default), so XS and S
builders went back to high with nobody choosing it (P60). Medium-risk builders at medium effort cost 38 to 40% less on
the two builds that ran so (P49). And P57, accepted on 2026-12-20, was never declared, so every build since ran on Opus:
the builder is 78% of a build's role dollars, Sonnet's price is half of Opus's on every kind of token at today's rates,
and the one M build that ran wholly on Sonnet (ST34, at high effort) had no critical or high finding, no red run and no
later defect. The reviewers run at the build session's effort, so a cheaper builder makes a weaker review; the
decision of the same day sets every reviewer at high, whatever the builder runs at. One concern, which model and
effort each role runs at, in the files that set and count it: the loop config's `models`, the brief, `start`, the
reviewers' agent and the tally.

- **AC98a** `test`: outside a model trial, the builder runs on Opus at the effort its risk and size set: medium at low
  and medium risk; at high risk, medium for an XS or S story and high for an M one. The brief and `start` say the
  model and effort.
- **AC98b** `test`: a declared model trial can name the risks it takes and an effort for each; a story of another risk
  is never briefed into it. The config declares P57's: the builder on Sonnet for five builds of low or medium risk, at
  the efforts Opus ran them at before this change (medium for low risk, high for medium: the call of 2026-12-21,
  one variable at a time), high risk and every reviewer staying on their models. Until the trial has counted its five
  builds, a low or medium story goes to it, so AC98a's medium effort at medium risk reaches the builds after it; the
  effort Sonnet keeps if the trial holds is the next retro's to propose.
- **AC98c** `test`: the tally counts that trial's builds as D-030's trials are counted and gives its verdict by the
  judge's quality signals against the counted builds of the same sizes and risks on Opus at the trial's effort for
  that risk (the builds of the effort trial, at another effort, left out): a critical or high finding,
  a red run on the pushed head or a later defect in its builds ends it as a regression; its dollars and minutes are
  set beside theirs.
- **AC98d** `test`: the effort trial is gone: no story is briefed into it, the tally prints no measure of it and its
  entry leaves the config's measures; a report written while it ran is still read.
- **AC98e** `test`: every reviewer the loop starts (general, tests, security, architecture, docs, fix, audit, spec)
  runs at high effort whatever the build session's effort, on its configured model; a review's record shows its
  requests at high.
- **AC98f** `doc`: AGENTS.md (`loop.mjs start`), the loop's README and the epics' index (what a story's size and risk
  set) say how the builder's model and effort are set, that a declared trial can name its risks, and that the
  reviewers run at high.

Brain's behaviour (brain.py lines): — (the loop's own models)

P57's arithmetic: Opus builder at low and medium risk, $0.145 a request over the last 11 M builds; ST34 on Sonnet $0.090
a request with 4 to 25% more requests: −$5 an M build, −$2.5 an S build. P49's: −$2.4 and −2 min an M build, −$1 an S
build. P60's: 0.

- **Size**: M: one concern, the model and effort each role runs at, but four parts across the config, the brief,
  `start`, the reviewers' agent and the tally: the builder's table by risk and size, a trial filtered by risk with its
  verdict, the effort trial removed, and the reviewers at high (which could ship apart, kept here since it guards the
  cheaper builder from its first build). Not past M: each part is a value or a filter on code that exists.
- **Risk**: medium: `.claude/**` is a medium trigger; the builder's model changes for most builds, which the trial's
  verdict guards, while no gate, refusal or risk floor changes.
- **Status**: done
- **Depends on**: ST96
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST99: Loop XXXI: no doctests phase while no crate holds a doc example

Decided on 2026-12-21, with P64 accepted into it. No `///` or `//!` comment in the workspace holds a code
example (rule 11 keeps them to clap's help, generated schemas and public APIs; behaviour is the black-box tests'), so
the doctests run no test, yet `scripts/dev check` builds every library's doctests at each gate and in CI's last share
on both platforms: a median 21.1 s of a build's gates (36.7 s for M) and 41 s of CI's second Linux share.

- **AC99a** `test`: `scripts/dev check` on a workspace whose crates hold no doc example runs no doctests and builds
  none, and says it left them out and why.
- **AC99b** `test`: a crate that holds a doc example has it run by `scripts/dev check`, and a failing example fails the
  check: an example added later is never silently left unrun.
- **AC99c** `person`: CI's second shares on Linux and macOS no longer spend the doctests' build (the owner reads the step's
  time in the first run after it).
- **AC99d** `doc`: AGENTS.md (the check's paragraph) and the loop's README say when the doctests run.

Brain's behaviour (brain.py lines): — (the loop's own checks)

P64's arithmetic: the doctests' wall summed over a build's gates, median 36.7 s for M, 13.4 s for S, 14.7 s for XS;
CI 0 to −41 s a run, as often as a second share is its longest job. Expectations: M −0.6, S −0.2, XS −0.25 build
minutes; no dollars.

- **Size**: S: one phase of the check, when it runs.
- **Risk**: medium: `scripts/**` and `.github/**` are medium triggers; a phase left out wrongly would hide a failing
  example, which AC99b guards.
- **Status**: done
- **Depends on**: ST97
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST100: Loop XXXII: a story in a high context declares high

Decided on 2026-12-21, with P61 accepted into it. Three stories declared medium were re-rated high from their
code (ST27, ST44, ST30), each because its diff reached a crate the risk table's high rows hold whole (the git adapter,
Gate, Commits); ST30's own Contexts line named the git adapter, so its brief could have known before any code. The
brief already refuses a story that adds a crate below the risk the new crate sets (P39); a story's Contexts are its own
declaration, not a prediction of its paths, so they set a floor the same way.

- **AC100a** `test`: the brief refuses a story whose Contexts name a context whose crate a high row of the risk table
  holds whole, when the story declares a risk below high, naming the context and the row, as it refuses P39's case.
- **AC100b** `test`: the same story declared high is briefed; a story whose Contexts name only contexts no high row
  holds whole is briefed at the risk it declares.
- **AC100c** `doc`: the epics' index (its Risk text) says which contexts set a story's floor at high and names the
  store's selection among the medium floors; D-010 says that a story's own Contexts are its declaration, which a floor
  may read, while no list of paths predicts a trigger before the code.

Brain's behaviour (brain.py lines): — (the loop's own risk floor)

P61's arithmetic: 3 of 3 declared-medium misses had a high trigger in their diffs. Health's M medium window without
ST27 and ST30 has a median of $22.89, not $27.91. Expected change in cost: 0; the effect is in the forecast and the
windows.

- **Size**: S: one refusal of the brief and the rule it reads.
- **Risk**: medium: `.claude/**` is a medium trigger; the risk floor's guarantee widens, and never narrows.
- **Status**: done
- **Depends on**: ST98
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST101: Loop XXXIII: the builder's own cost by loop step

Decided on 2026-12-21, with P63 accepted into it. Fixing review findings is the builder's largest cost no
measure prices: over the 59 Opus builds since ST63, each fixed finding goes with $0.53 and 7.2 builder requests, and
adding fixed findings to lines raises the fit's R² from 0.59 to 0.77. `carry` splits by step only what the builder's
tool results cost to carry, about 30% of its dollars; every request's re-read of its context, its output and its cache
writes have no split by step. P42, P50, P52 and P62 each estimate the cost from the review to ready by hand.

- **AC101a** `test`: a run's report records the builder's own requests by loop step, by the step attribution `carry`
  uses: each step's requests, its dollars by kind of token, its mean context, and the findings answered in it.
- **AC101b** `test`: the tally sums them over the counted builds, by size, under a measure whose entry in the config's
  measures names the decision it serves (who fixes findings and at what context, when to compact).
- **AC101c** `test`: a report written before this change is read, its steps shown as not measured.

Brain's behaviour (brain.py lines): — (the loop's own measures)

P63's arithmetic: at the M median of 7 fixed findings, about $3.6 of the M median builder's $9.66 goes with fixing;
carry is $2.72 a build of it. Expected change in cost: 0.

- **Size**: S: one measure, recorded and summed.
- **Risk**: medium: `.claude/**` is a medium trigger; no verdict reads the new measure.
- **Status**: done
- **Depends on**: ST98
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST102: Loop XXXIV: a CI job flagged against its own time

Decided on 2026-12-21, with P65 accepted into it. Health flags a warm CI job past a fixed 180 s ceiling, to say
a share should be added or the tests made cheaper. Since the Linux split every check job passes it on every run (35 of
35 in the last 11 runs, 219 to 435 s: a share's setup, its build and its tests take about 280 s), so the flag names
every job and cannot tell a job that slowed from one that did not.

- **AC102a** `test`: health flags a warm CI job past its own median over the last runs it counts (the config's
  `health.ci.last`) by the CI threshold, naming the job, its time and its median; a job that did not slow is not
  flagged, however long it runs.
- **AC102b** `test`: a job with fewer warm runs than that is set against none, and says so.
- **AC102c** `test`: the ceiling is printed once a run as the target, with the longest job's gap to it, and flags
  nothing.
- **AC102d** `doc`: AGENTS.md and the loop's README say what health flags in CI.

Brain's behaviour (brain.py lines): — (the loop's own measures)

P65's arithmetic: the flag fired on 100% of the last 11 runs. Expected change in cost: 0.

- **Size**: XS: one flag's rule.
- **Risk**: medium: `.claude/**` is a medium trigger; health's flags change, never a verdict on a loop change.
- **Status**: done
- **Depends on**: ST101
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST103: Loop XXXV: each step names the next, and the reviewers' briefs come with the gate

Decided on 2026-12-21, with P52 accepted into it. The builder drives the loop at its largest context: over 14
builds it spent a median of 26.5 requests ($3.30) that only ran a loop step or started an agent, and 7.5 that only said
it was waiting. Many exist only because a step does not say the next: `next` ran alone 2 to 9 times a build, `review
brief` alone 1 to 4 times, and `review record` once for each reviewer as it arrived; the gate ran in the background in
4 of 14 builds, each costing a waiting turn and a notification turn. The steps' order, their records and their refusals
stay as they are; only what each prints and how many calls they take change. The decision of the same day adds
the builder's waiting: a command past the shell's default two minutes is moved to the background, and the builder then
polls it with `sleep` and `cat` of its output file instead of waiting for the notification that comes when it ends (ST99's
builder: five rounds of `sleep 60` to `sleep 120` on its tests, then a blind `sleep 240`; six of the last eight build
sessions of the lanes slept). Each round is a request at the builder's whole context, the output it reads is carried
by every later request, and a blind sleep holds the build past the command's end. Every command the loop runs ends
within ten minutes, so the foreground holds them all.

- **AC103a** `test`: every loop step a build runs ends with the step `next` would name after it, in `next`'s words.
- **AC103b** `test`: a passing gate writes the briefs of the reviewers then due and prints the line that starts each,
  as `review brief` does; `review brief` run after it writes nothing new.
- **AC103c** `test`: `review record` with no agent id records every finished review agent of the session whose brief
  was written and whose review is not recorded, each as recording it alone would, and refuses as that would.
- **AC103d** `doc`: the feat skill asks for every command a step runs (the gate, the tests, the full check, `ci`) in
  the foreground at the shell's longest timeout, the background only for work whose result the next step does not
  need, never a `sleep` to wait, and, when a command is moved to the background, the turn ended until its notification;
  that every command, in the foreground or the background, prints what the next step needs (a loop step its summary, a
  test or a check its result and its failures), a longer log going to a file of which the builder reads the lines it
  needs (its end, a failure), never the whole; and for the reviewers a step names to be started in one message. The
  loop's README says what each step prints.
- **AC103e** `test`: the shell measure, which already counts the builder's `sleep` commands among its kinds, gives
  beside them the seconds they slept and the builder's commands the shell moved to the background, read from its
  transcript, and the tally sums them by size; the measure's entry in the config's measures names how the builder
  waits, and how much of a command's output it carries, among the decisions it serves.

Brain's behaviour (brain.py lines): — (the loop's own steps)

P52's arithmetic: per build, 6 lone `next` calls, 2.5 lone `review brief` calls and about 1 `review record` call saved,
9 requests at $0.125; a third of the 7.5 waiting turns at $0.12. Expectations: M −$1.2, S −$1, −1 minute each. The
waiting rule's own, apart from P52's: ST99's five polling rounds at about $0.04 a request and its blind four-minute
sleep, about −$0.2 and −2 minutes an M or S build where the builder polled, credited to this story beside P52's.

- **Size**: M: one concern, how many calls a build's steps and waits take, across the step's output, the gate, the
  review record, the skill's waiting rule and its measure.
- **Risk**: medium: `.claude/**` is a medium trigger; the gate, review and ready guarantees' files change what they
  print and write, never what they refuse, which AC103c and the reviewers guard.
- **Status**: done
- **Depends on**: ST100
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST104: Loop XXXVI: the test suites' speed measured, and asked of every retro

Decided on 2026-12-21: the test suites' speed is a focus of every retro. Today the gate records each check
phase's wall and own CPU and the `ci` step each job's wall, but nothing records which tests and files cost the time,
what bounds a phase's wall (the longest test for the black-box suite, the longest file for the loop's, whose tests run
one after another), or whether a suite grows. A profile of 2026-12-21 found the loop's tests 2,514 s summed and 299 s
of wall under a machine loaded past its cores, and 848 s and 62 s with the load gone: wall time moved threefold with
load while nothing in the suite changed. The checks also run on more than one machine (the lanes, the specs checkout,
a Mac, CI's runners, whose processors vary), so a second is comparable only on the machine that measured it; a count
or a share is comparable anywhere.

- **AC104a** `test`: each full check records, for each test of the workspace and each test file of the loop, its wall
  and its CPU time (user and system, the processes it started included), the machine it ran on (an identity of its
  system, processor model, core count and power state: the governor or power profile and the clock at the time) and
  the load average at the phase's start and end; the gate keeps them and the report carries them.
- **AC104b** `test`: each check first times a small fixed workload, its speed factor for this run on this machine in
  this state, and records each test's and file's CPU both as measured and divided by that factor; health and the
  tally read the divided figure, so a change of power profile, boost or throttling moves no flag.
- **AC104c** `test`: each check also records what no load or machine changes: each suite's test count, each test's
  share of its suite's CPU, and for the loop's tests the steps each ran.
- **AC104d** `test`: the `ci` step records the per-test wall times of each CI check job, from that job's JUnit report
  (CI gives no per-test CPU), with its runner's machine identity; they are set only against CI runs of the same runner
  kind.
- **AC104e** `test`: health sets a suite's CPU, its critical path and a test's CPU only against measurements of the
  same machine, by their median over the last builds it counts; a local measurement taken under a load past the
  machine's cores is kept, marked noisy, and enters no baseline and raises no flag; a flag needs growth past the
  threshold that holds over consecutive builds of that machine, never one reading. Counts and shares are compared
  across machines.
- **AC104f** `test`: the tally ranks the suites' costliest tests and files by local CPU and, apart, by CI's wall on
  each runner kind, and names the tests each build added with their cost.
- **AC104g** `test`: the retro's brief asks its proposer, every retro, for the test suites' speed: a proposal with its
  arithmetic from this measure, or the measure's reason that none is needed; `retro record` refuses a block that
  answers neither.
- **AC104h** `doc`: AGENTS.md ("CI and check time") and the loop's README name the test suites' speed as a measure
  every change answers to, and say how it is measured: by CPU, counts and shares, by machine, load recorded.
- **AC104i** `test`: proposal P67 (the retro of 2026-12-21), accepted: the loop config's `health.baseline`
  holds a settled M medium entry, the medians at today's rates of the last ten counted M medium builds before this
  story that ran at the risk they declared (ST27 and ST30, the declared-medium misses P61 now refuses, left out),
  naming its builds; health and the tally read it, a test shows a run set against it, and the README's health
  paragraph names the settled windows and the decision that set each. Today the window's baseline is its first five
  builds (ST03, ST04, ST05, ST48, ST49: $4.67 and 27.6 min), so health reads every M medium run as crossed (+146% for
  the last four) and, a crossing once recorded at a retro never making a retro due again, misses a real regression;
  the last ten M medium builds, ST27 and ST30 among them, have a median of $13.46 and 37.8 min, and the baseline
  without those two is lower; the config names the figures it settles on.

Brain's behaviour (brain.py lines): — (the loop's own measures)

The profile's own caution, which this measure answers: the same test took 6.8–8.2 s alone and 22.8 s inside its suite;
a step 0.2 s quiet and 1–3.5 s loaded. Expected change in cost: 0 (a measure; it sets the figures ST105 and ST106 are
judged by); AC104i (P67): 0, health's M medium line within ±30% of its new baseline for the last four runs.

- **Size**: M: one concern, the suites' speed as a measure, across the check's records, the `ci` step, health, the
  tally and the retro's brief.
- **Risk**: medium: `.claude/**`, `scripts/**` and `.github/**` are medium triggers; health's flags and the retro's
  brief change, never a verdict on code.
- **Status**: done
- **Depends on**: ST102
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST105: Loop XXXVII: the loop's tests and steps do each thing once

Decided on 2026-12-21, from the profile of the loop's tests (244 tests then, 848 s summed, 62 s of wall on a
quiet machine). A step is a fresh process of about 200 ms of CPU, three quarters of it starting node, loading the loop and
taking `origin/main`'s copy; it makes about 23 git calls, half of them a question it already asked (`rev-parse HEAD`,
`--show-toplevel` and `origin/main` three times each, `patch-id`, `merge-base`, `log` and two `diff`s twice), in the
builds as in the tests. 630 of the suite's 1,599 steps only replay the same opening (a story taken to pushed, or to
gated) before a test checks its own thing: 67% of `land`'s steps, 60% of `ci`'s. And every loop story's builder
opens by finding its way through the loop's files, whole files read into its context (`cat loop.mjs`, `ls -R`,
`wc -l` over every file) and carried by every later request: the reading before red is the largest carry the tally
prices, $17.59 over 11 builds.

- **AC105a** `test`: a loop step asks git each question once between two of its own writes: a test counts a step's git
  calls and finds no two with the same arguments between writes.
- **AC105b** `test`: the loop's tests that start from the same state do not each replay the steps that reach it; a
  test holds the suite's step count under a ceiling set by this change at least 350 below the count before it (1,599
  when ST105 was written), every test still passing and asserting what it did. ST260 gives the ceiling up.
- **AC105c** `person`: a step's start costs less CPU than ST104's measure of it before this change, on the same
  machine, as the gate's report shows the owner; a step still runs `origin/main`'s copy of the loop; anything generated to that end is checked for freshness
  (AGENTS.md rule 4), and a tool it adds has a decision record (rule 10).
- **AC105d** `test`: a named set of tests proves a step runs `origin/main`'s copy of the loop, and the rest may run
  the branch's, so the copy is proven once and paid for there.
- **AC105e** `test`: the brief of a story that changes the loop gives a map of the loop's code, generated from it and
  checked for freshness (rule 4): each file with what it does and its exported functions with their line ranges, so
  the builder reads the lines it needs; a stale map fails the check. It reverses D-024 for the loop's own stories,
  in a decision record that says so and takes D-024's Reversal section as its own measure: the builds after it against
  those before, by their reading before the first write, dollars and the general reviewer's findings.
- **AC105f** `test`: the loop starts each reviewer and the retro's proposer itself (as the pinax-reader agent, at the
  role's model and high effort, through Claude Code's non-interactive mode with its output held to a schema), so the
  answer is a findings or proposals document Claude Code validated against a schema generated from the type `review record` and `retro record`
  check (rule 4), recorded from that output: a reviewer can no longer end without its block, and the "ask it once
  more" step and its fresh second reviewer go. The reviewer keeps read-only tools only, given explicitly; its cost,
  tokens and transcript are read from its own run and counted under its role as today; a run that fails or ends
  without valid output is reported as such and started again once, never recorded empty. A decision record says why
  the loop, not the builder's Agent tool, starts them.
- **AC105g** `test`: a review runs as one command the builder starts and waits for without polling or
  sleeping (in the background when it may outlast the foreground limit, the builder's turn ending until it finishes), the reviewers a
  step needs running side by side; the builder spends no turn relaying a reviewer's messages.

Brain's behaviour (brain.py lines): — (the loop's own tests and steps)

Expectations, by ST104's measure on one machine: the loop suite's CPU −20% from AC105b, a step's CPU −30 to −40% from
AC105a and AC105c, in the builds' own steps as in the tests; the brief step's carry (ST101's measure) −$0.5 a loop
build from AC105e; no reviewer asked again or started twice for a missing block (today: ST100's fix reviewer twice,
ST103's once), and the builder's review turns −50% from AC105f and AC105g.

- **Size**: M: one concern, the loop doing each thing once: each git question, each test's opening, each step's start,
  each finding of its way through the loop's files and each reviewer's answer. Kept whole because every part changes
  the same steps and their tests and is judged by ST104's one measure; the decision records of AC105e and AC105f are
  its two design calls.
- **Risk**: medium: `.claude/**` is a medium trigger; a step's git answers and start change, and how a reviewer is
  started, never what review, the gate or a step refuses.
- **Status**: done
- **Depends on**: ST104
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST106: Loop XXXVIII: the black-box tests build each starting store once, and CI compiles them once

Decided on 2026-12-21, from the profile of the black-box suite (1,160 tests). A sandbox costs 6 ms; what
costs is git-crypt, one process per file it encrypts (about 11 ms each; 14,242 runs in 357 tests, about 40% of the
suite's quiet time, 8,083 of them the harness's own setup) and the commits that build a test's starting state (an
encrypted, committed store 0.8–0.9 s). The 72 test binaries relink at about 80 MB each on a harness edit (20.7–29 s)
where one binary takes 5.4–7.1 s. Helper agents reported four overlaps the profile did not verify: commit::ac95c's
"doc, edited" step against check_staged::a_raw_file_is_added_or_removed_never_modified, session_hooks::ac93a, sync::
ac1d's unstaged-edit case against its every-kind case, and adopt's ac2a, ac2c and ac95a over an identical store.
CI's check jobs split the tests by count (nextest's `count:` partition) and each share compiles the workspace's tests
itself (about 127 s of a share's ~280 s floor): pull request #36's test-only changes, real locally, moved no CI job
past the runners' own spread (check shares 202–275 s against 206–348 s), since CI's 3–4 cores make CPU and the
build, not the slowest file, what a job waits on.

- **AC106a** `test`: each kind of starting store the harness offers (encrypted, committed, hooked) is built once per
  test run and copied into each test that asks for it, each test still in a sandbox of its own: a test holds the
  git-crypt runs the harness's setup starts under a ceiling set by this change at half the count before it (8,083 when
  ST106 was written) or lower, every test still passing and asserting what it did.
- **AC106b** `test`: the black-box tests build as one test binary; a test still runs alone by its file and name
  (`scripts/dev test tests/tests/<name>.rs[::<test>]` keeps its meaning).
- **AC106c** `person`: compiling the workspace's tests once per platform, each check share running from that build, is
  tried on a pull request's run and kept only if the run's wall does not grow against the runs before it (a build job
  ahead of the shares adds its own setup to the run's path, so it saves runner minutes before it saves wall); the owner
  reads the two runs' jobs. Kept or not, a merge's run and a documents-only run keep what ST97 gave them.
- **AC106d** `test`: the check shares are balanced by the tests' measured time (CI's per-test wall on the platform's
  runners, ST104's local CPU for a test CI has not timed), not by count, a test with no measure placed by count; formatting, clippy and the conformance checks count in
  the first share's load; every test still runs in exactly one share.
- **AC106e** `test`: with the black-box tests in one binary, the gate still finds each test file a done command names
  among the tests the full check ran, and still refuses a done check whose file ran no test; the loop's tests show it.
- **AC106f** `person`: each reported overlap is checked: a test whose assertions another makes on the same path is cut,
  the assertions it alone made moved into the other; tests that rebuild one store per table row share it. Each cut
  and merge is a commit of its own, which the gate lists for the tests reviewer, who judges that no assertion is lost;
  the owner reads the list.

Brain's behaviour (brain.py lines): — (the tests' harness)

Expectations, by ST104's measure on one machine: the black-box suite's CPU −15 to −20% from AC106a; a harness edit's
rebuild 26 s → about 6 s and 5.6 GB less disk a build from AC106b; 70–110 s summed (loaded) from AC106f; each check
share −40 to −80 s from AC106b on CI (each share links one binary, not 72; CI's link time not yet measured); runner
minutes, not wall, from AC106c; the two shares within 10% of each other from AC106d. The run: about 325–365 s today,
about 210–240 s once ST105 and this story land.

- **Size**: M: one concern, how the black-box tests are set up, built and shared out, across the harness, the
  layout, `scripts/dev` and CI's check jobs.
- **Risk**: medium: `scripts/**` and `.github/**` are medium triggers; the tests' harness, layout and sharing change,
  never the product; the gate's evidence of which test files ran changes and is held by AC106e; a cut is held to
  AC106f's rule; the ruleset's required job names stay (AGENTS.md, Commits).
- **Status**: done
- **Depends on**: ST104, ST108
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST108: Loop XXXIX: a change confined to the loop's own files runs no Rust phase

Proposal P66 (the retro of 2026-12-21), accepted. Five of the last seven builds (ST96, ST98, ST100, ST101,
ST102) touched only the loop's own files, yet every gate's full check and every CI run compiled and ran the whole
workspace's tests: 568–606 CPU s a check locally, 1,100–4,800 CPU s a build, and in CI four check jobs (about 1,070
runner seconds a run) that outlast the loop's test jobs by a median of 95 s. ST97's class of documents alone shows
the pattern this follows.

- **AC108a** `test`: the loop config declares a class of the loop's own files (`.claude/**`, AGENTS.md, the epics
  index, the loop's epic and the decision records it reads, none of which a Rust phase reads), and a test holds each path the class must never take: anything a Rust phase reads:
  the scripts, CI's workflows, Cargo's manifests and lock, the product's crates, the black-box tests, the epic reader,
  the tools, the Nix files and the flake, and any file generated from the declaration that a Rust phase or a test
  reads.
- **AC108b** `test`: `scripts/dev check` on a change in that class alone (against `origin/main` with the working tree's
  changes, or since `<rev>`) runs the loop's tests and the checks that read documents, no Rust phase, and says what
  it left out and why; the gate takes it as that change's full check, as it does a change of documents alone.
- **AC108c** `person`: CI's check jobs on such a pull request end in seconds, saying why, while the loop's test jobs
  run (the owner reads the run's jobs); a merge's run keeps what ST97 gave it, and the ruleset's required job names stay.
- **AC108d** `test`: the gate's time flags and health's CI baseline set a run of this class only against runs of the
  same class, as they do a change of documents alone.
- **AC108e** `doc`: AGENTS.md (Commands, CI) and the loop's README say which changes run no Rust phase.

Brain's behaviour (brain.py lines): — (the loop's own check)

Expectations (P66): CI's run −95 s (median) and about −1,070 runner seconds for a loop-only change; minutes 0 and
dollars −$0.03 a build at every size (CI's wait is outside build minutes).

- **Size**: S: one class of change, declared once and read by the check, the gate, CI and health.
- **Risk**: medium: `.claude/**`, `scripts/**` and `.github/**` are medium triggers; it narrows what the full check
  runs, held by AC108a's test of the paths the class never takes.
- **Status**: done
- **Depends on**: ST102
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST110: Loop XL: a story lands after main moves

Two lanes, spec merges and merges outside the loop move `main` while a story sits between `push` and `land`, and
three builds in a row met what follows. `land` asks GitHub to bring the pull request up to date, reads its head before
GitHub has rebased it, takes the rebase that worked for one that failed and sends the builder to rebase by hand, which
`push`'s lease then refuses, its recorded head no longer the branch's: ST101's builder forced its branch by hand, and
ST104 stopped with its pull request green, merged by hand later, its report left "stopped". After `push` squashes, a
rebase onto the moved `main` loses red's proof: the gate takes the tests commit's patch against the new base, and
`main`'s newer commits come into it, so ST104 rebuilt its branch from the story's kept commits. And a story that adds a
measure never shows it on its own records, the steps running `origin/main`'s copy of the loop.

- **AC110a** `test`: when GitHub brings the pull request up to date, `land` waits for the head GitHub reports to change
  (or says why it gave up), records the new head as the pushed one, and follows its CI; a test makes GitHub answer
  late, and the build lands without the builder rebasing or forcing anything.
- **AC110b** `test`: `push` replaces a head GitHub's own rebase made (the story's one squashed commit on the moved
  base) and still refuses a head anyone else pushed; a test pushes each and finds the first replaced, the second
  refused.
- **AC110c** `test`: red's proof survives a rebase after `push`: the gate proves the tests commit against the code as
  it stood before the build, wherever `main` has moved, and never counts `main`'s newer commits in it.
- **AC110d** `test`: a story whose pull request merged outside the loop (its head on `main`, its CI passed) can be
  reported landed, the report naming how it landed; a story merged by hand never stays "stopped".
- **AC110e** `test`: after landing, the report runs the landed loop's own measures once over the story's records, so a
  story that adds a measure shows it on its own build.

Brain's behaviour (brain.py lines): — (the loop's own landing)

Expectations: no build stopped, forced or merged by hand for `main` moving (three in the last five); a landing after
`main` moved costs one CI wait, not a rebase, a gate and a push (about −$0.5 and −10 min a build that meets it).

- **Size**: M: landing a story through to its report when the world moves under it: after `main` moves (AC110a,
  AC110b, AC110c), after a merge outside the loop (AC110d), and after the loop itself changed in it (AC110e). Kept whole
  because each is a way the same last steps, `push`, `land` and the report, end a build wrongly today, and the three
  builds that met them are its measure; across `land`, `push`, the gate's proof of red and the report.
- **Risk**: medium: `.claude/**` is a medium trigger; it changes two of the loop's guards, how the gate finds red's
  proof after a rebase and what `push`'s lease refuses, and when the report takes a story as landed, so the reviewers
  weigh each against the guarantee it holds.
- **Status**: done
- **Depends on**: ST104
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST111: Loop XLI: the loop is tested on Linux alone, and a merge runs none of its tests

The decision of 2026-12-21: what CI proves on macOS is the program, Pinax, on both platforms as before; the build
loop is tested on Linux, and on macOS, where developing Pinax stays supported, it runs as best effort: a failure
there is a bug of the loop, fixed when an agent meets it. It reverses, for the loop's tests only,
the direction of 2026-12-19 that kept them on macOS (ST68). GitHub runs at most five macOS jobs of this account at
once, and a run that touches the loop asks for five (two check shares, two loop shares, the package job): a spec's
pull request, another lane's or a merge's run waits for a runner meanwhile, pull request #47's macOS check shares 7 and
9 minutes, and three merges' runs on `main` on 2026-12-21 (#42, #43, #47) failed on a macOS job that never got one.
The macOS loop shares are also a run's longest jobs (246 and 235 s on #48, against health's 180 s target), and a third
share would ask for a sixth runner. And a merge whose tree is its pull request head's runs the loop's tests again on
`main`, though the check jobs already run no tests there.

- **AC111a** `test`: CI runs the loop's tests on Linux alone: no job of the workflow runs them on macOS, and the Linux
  loop jobs run every loop test file when the change touches the loop's paths.
- **AC111b** `test`: a push to `main` whose tree is its pull request head's runs none of the loop's tests, its loop job
  ending in seconds and saying why, as the check jobs do; a test plants such a merge and one whose tree differs, and
  finds the first skipped, the second run.
- **AC111c** `doc`: AGENTS.md, the loop's README and the skills that run the loop (`/pinax:feat`, `/pinax:review`,
  `/pinax:retro`) say that developing Pinax on macOS is supported, its loop included, but that the loop is tested on
  Linux alone, so on macOS it may fail where Linux does not; an agent that meets such a failure fixes the loop, not
  works around it, in a way that works on both platforms rather than a branch for macOS alone, the loop's tests
  still passing on Linux.
  A decision record states the decision and what it gives up. What the loop's records, health's advice, AGENTS.md and
  the decision records that rest on CI proving both platforms (D-026's landing after GitHub's rebase) say of CI's jobs
  names the jobs that remain.
- **AC111d** `person`: before the pull request merges, `main`'s ruleset requires the jobs that remain, the two macOS
  loop jobs no longer among them; the merge's run on `main` shows no macOS loop job, and the pull request's run shows
  the Linux loop jobs within health's CI target (one job, or as many Linux shares as keep each within it).

Brain's behaviour (brain.py lines): — (the loop's own CI)

Expectations: a run that touches the loop asks for three macOS runners, not five; no merge's run on `main` fails for a
macOS loop job; the run's longest job is no longer a macOS loop share (246 s on #48), the Linux loop job 149–157 s.

- **Size**: S: two outcomes, the loop's tests on Linux alone (AC111a, AC111c, AC111d) and a merge running none of them
  (AC111b), kept together because both decide where and when CI runs the loop's tests and which macOS runners a run asks
  for, in one workflow job and the documents that name it.
- **Risk**: medium: `.github/**`, `.claude/**` and the decision records (`docs/design/decisions/**`, which call the
  architecture reviewer) are medium triggers, and it changes which jobs guard `main` and the platform the loop's own
  guards are proved on, so the reviewers weigh each against the guarantee it holds.
- **Status**: done
- **Depends on**: ST110, ST117
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST112: Loop XLII: a done check of `scripts/dev check --nix` runs the full check once

Proposal P69 (the retro of 2026-12-21), accepted on 2026-12-21. The gate counts a done command from its own full check
only when the command is exactly `scripts/dev check` or names test files that check ran. `scripts/dev check --nix` is
neither, so every gate of a story whose done check names it runs the whole sandboxed check a second time before
`nix flake check`: ST104, ST106 and ST108 lost 80–190 s a gate to it, about 1,100 CPU s of repeated tests each, over
about 20 gates.

- **AC112a** `test`: when a done command is `scripts/dev check --nix`, the gate's own full check is that command: the
  full check and the flake's checks each run once at the gate's commit, and the done command is recorded as reused
  with that run's exit; a test with a check that counts its runs finds one.
- **AC112b** `test`: a failing `nix flake check` in that run fails the gate, naming the done command and its exit, as
  a failing full check does; a passing full check never stands for a flake check that did not run.
- **AC112c** `test`: a done check without `--nix` runs no flake check in the gate, as today.
- **AC112d** `doc`: the loop's README (the config's `doneCommand`) says the gate counts `scripts/dev check --nix` from
  its own full check when the done check names it.

Brain's behaviour (brain.py lines): — (the loop's own gate)

Expectations (P69): about −3 minutes on the median build at M medium and at S, from gates whose done check names
`--nix`; no change elsewhere.

- **Size**: XS: one behaviour of the gate, which done command it counts from its own full check.
- **Risk**: medium: `.claude/**` is a medium trigger, and the change touches what the gate takes as the done check's
  proof, held by AC112b's refusal of a flake check that did not run.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST113: Loop XLIII: the epic reader runs on a fresh machine, and a decision on a proposal runs no Rust phase

Two faults met on 2026-12-21 while driving from a new machine. `scripts/dev epic` runs cargo offline without the
fetch `test`, `check` and `cargo` make first, so on a cargo home that never fetched the workspace's crates it fails
("no matching package named `regex`") before it reads an epic. And the proposals list is in neither the class of
documents nor the class of the loop's own files, so a spec change that records a retro's decision (every
`retro decide`) runs every Rust phase: ST112's spec gate ran clippy, the build and 1,727 tests, 120 s of wall, for a
change no Rust phase reads.

- **AC113a** `test`: `scripts/dev epic next` on a cargo home that holds none of the workspace's crates fetches them
  and prints the next ready story, as `scripts/dev test` does on the same home.
- **AC113b** `test`: the proposals list is in the class of the loop's own files, and the test of the paths that class
  never takes still holds: `scripts/dev check` on a change of the proposals list and the loop's epic alone runs no
  Rust phase and says what it left out and why.
- **AC113c** `doc`: AGENTS.md (Commands) and the loop's README name the proposals list among the loop's own files.

Brain's behaviour (brain.py lines): — (the loop's own commands)

Expectations: a spec change that records a proposal's decision runs about 120 s less of the full check (measured
cold once, on one machine); a new machine reads the epics without a hand-made fetch.

- **Size**: S: two small corrections of what `scripts/dev` decides before it runs, kept together because both met
  the same new machine and each alone would pay a build's fixed cost for little.
- **Risk**: medium: `scripts/**` and `.claude/**` are medium triggers, and AC113b narrows what the full check runs,
  held by the test of the paths the class never takes.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST114: Loop XLIV: a build session `drive/start` opens starts clean on any machine

Three faults met by both builds driven from a new macOS machine on 2026-12-21 (ST112, ST113), and one in the loop's
own steps. The session's shell held none of the dev shell's tools, `node` among them, so every loop command failed
until the builder reached them through the dev shell by hand. The settings `drive/start` hands the session copy keys
the owner's settings do not hold, as null, and Claude Code reported a settings error the builder took for a request
from the owner. `drive/start` types `/remote-control` into the session once it is idle, yet ST113's session ran
without remote control until the owner had it typed again. And when a commit's `Story:` trailer is not in its last
paragraph (beside the attribution lines it must share it with), the loop's commands say "no story" without saying
why.

- **AC114a** `test`: a build session `drive/start` opens runs the loop's commands as the skills write them
  (`node .claude/skills/pinax/loop/loop.mjs …`, `scripts/dev …`) on a machine whose login shell holds none of the
  dev shell's tools.
- **AC114b** `test`: the settings `drive/start` hands the session hold only the keys the owner's settings hold, never a
  null, and none of their hooks or plugins; a test with owner settings missing those keys finds none of them passed.
- **AC114c** `person`: the session `drive/start` opens has remote control on from its start, with no key typed by
  hand (the owner opens the next two build sessions from a phone).
- **AC114d** `test`: when a commit holds a `Story:` trailer that git does not read as one (not in its last paragraph),
  every loop command that finds no story for the branch (red, `next`, the gate, review and the report) says so and
  how to fix it, instead of a bare "no story".
- **AC114e** `doc`: the drive skill and the loop's README say what the session starts with.

Brain's behaviour (brain.py lines): — (the loop's own session)

Expectations: no builder command spent on a missing `node` or a settings error (both builds of 2026-12-21 lost
several to them); remote control on from the session's start.

- **Size**: S: how a build session starts, in `drive/start` and the settings it hands on (AC114a to AC114c), and one
  message of the loop's (AC114d), kept together because each met the same two builds and alone would pay a build's
  fixed cost for little.
- **Risk**: medium: `.claude/**` is a medium trigger, and AC114b changes what of the owner's settings reaches an
  unattended session, held by its test that hooks and plugins never do.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST115: Loop XLV: the loop's records are kept in the repository, on a branch of their own

The decision of 2026-12-21: the loop's records (each run's report and the retros' log) travel between machines in this
repository, so the tally, health and the retro count every machine's builds. Today they sit in the clone's own git
directory (`pinax-loop/`), which git does not track: a second machine starts with none, the three builds of
2026-12-21 driven from a new machine (ST112 to ST114) are missing from the first one's tally, and a clone deleted takes
its history with it. They cannot go on `main`, which takes no direct push and would run CI for each, so they get a
branch of their own, `loop-records`. The repository is public and what is pushed cannot be taken back, so a record is
safe to publish when it is written. Measured on 2026-12-22 over the 133 reports of one clone (7.4 MB; the largest
1.2 MB, the median 15 KB): 71 hold an absolute path under a home directory, nearly all in the full check's `checkout`;
six quote a person's name in a forecast's reason; seven hold the machine's host name, which can itself hold a person's
name; none holds an email address or a key.

- **AC115a** `test`: a report or a retro's entry the loop writes holds no path under a home directory, no person's name
  and no host name, wherever in the record it stood; a build's records that hold each of them give a report free of
  them. A person's name is, in any case, each word of the git identity's name, the machine account's name, and the names
  the prose check refuses: with the identity "Ada Byron" and the account `ada`, "Byron asked for it" is cleaned and
  "Adaptive" is left alone. What the measures compare by still holds: a full check is set only against one of the same machine and the
  same checkout, two machines whose checkouts have the same name are never taken for one, and a machine keeps one
  identity from run to run.
- **AC115b** `test`: once a run's report or a retro is recorded, the next tally, health or retro in another clone of
  the same `origin` counts it, with no step made by hand; two clones that record at the same time both keep their
  records, and a run or a retro is counted once. Only the builds landed after the latest retro on any machine count
  towards the next: with 20 landed builds in one clone and 3 in another that then records a retro, the first says none
  has landed since it.
- **AC115c** `test`: a record that still holds a home path, a person's name or a host name (as AC115a means them), an
  email address or a key (a private key's block, or a GitHub, Anthropic, AWS or Cachix token) is never pushed: the
  loop names the record and the field, never the value. The step that recorded it still succeeds, the clean records
  waiting beside it are pushed, and the refused one stays in the clone, counted there and named again at each push
  until it is clean.
- **AC115d** `test`: with `origin` out of reach, or its push refused, the step that recorded still succeeds and says
  the record waits, the tally, health and the retro read what the clone has and say it may be behind, and the
  waiting record goes with the next one that is pushed.
- **AC115e** `test`: one command carries a clone's records written before this story onto the branch, cleaned as
  AC115a's are: it first shows what it would publish and pushes only when told to, run again it adds nothing, and
  the tally over the branch counts the same builds, with the same dollars and minutes, as the tally before it. The
  build proves it on planted records and never runs it on the clone's own.
- **AC115f** `test`: a measure the tally reads from a session's transcripts, which stay on the machine that ran it, names
  each run whose transcripts are not there as not measured, and never gives the report's smaller count in its place.
- **AC115g** `doc`: a decision record says why the records are public, on a branch of `origin` that shares no history
  with `main`, and what a record never holds; the loop's README and the drive skill say where the records are, when
  they are fetched and pushed, and how a machine's earlier records are carried over. A push to the branch runs no CI
  and needs no pull request, and `main`'s ruleset is as it was.
- **AC115h** `person`: each machine's earlier records are carried onto the branch once what the command shows was
  read, and a tally on either machine then counts ST112, ST113 and ST114 beside the builds before them.

Brain's behaviour (brain.py lines): — (the loop's own records)

Expectations: every machine's builds in every tally, health and retro, and none lost with a clone; no change in a
build's dollars, and a few seconds for the fetch and the push.

- **Size**: M: one capability, the loop's records shared through the repository, held whole because writing them clean
  (AC115a, AC115c), waiting out a push that fails (AC115d) and carrying the earlier ones over (AC115e) are of no use
  apart from it, and sharing them without the cleaning is unsafe.
- **Risk**: high: it publishes, on a public repository and past recall, what the loop records of a person's machine,
  and moves the records every measure reads, so a security reviewer reads what leaves the machine; `.claude/**` alone
  would be medium.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST116: Loop XLVI: the records name no hardware, today's models are priced, and the step ceiling holds warm

Three faults of the records and the measures met by ST115's build on 2026-12-22, before any machine's earlier records
are carried onto the public branch. The first changes what D-037 decided (that the processor, the clock and the power
settings are published as measured), by the decision of 2026-12-22: a record names no hardware past its core count. The
copy of ST115's report already published is replaced, and stays readable in the branch's history, which is accepted: the
branch is never force-pushed. Each suite measure of a record names the machine's processor model, its power state
(the governor and the profile) and its clock, which say what hardware a person uses and which no measure needs: the
machine's identity tells machines apart, its core count and load say whether a run was noisy, and the speed factor sets
its seconds. The builders and reviewers now run on Opus 5.6 and Sonnet 5.6, which the loop's price table lacks, so
ST115's 31 million tokens count as $0.00 and pull down the median of its window. And the ceiling of the loop tests'
steps (1,700) is checked against the steps a run made, which are fewer when its snapshots are warm: ST115's suite
passed warm at 1,699 steps while the same suite ran 1,751 cold.

- **AC116a** `test`: a report or a retro's entry the loop writes holds no processor model, no power state and no clock,
  as a field or in a sentence (a measure's line that says what the check was measured on); it keeps the operating
  system, the architecture, the core count, the load and the speed factor. A machine's builds from before and after
  this story, whose records do and do not name the processor, are still set against each other, and two machines'
  never are.
- **AC116b** `test`: what `records carry` writes and publishes holds none of them either; and a record already on the
  branch that holds what cleaning takes out (a home path, a person's name, a host name, or a detail AC116a names) is
  shown by it, with the fields named, and replaced there by its cleaned copy, in a new commit on the branch's tip,
  with `--push`, whichever machine wrote it: run again it adds and replaces nothing, and the run is counted once, with
  the same dollars and minutes. A published record that holds an email address or a key is named, with its field, and
  left as it is for a person, the command exiting 1. The build proves it on planted records and never runs it on the branch `origin` holds.
- **AC116c** `test`: a request on Opus 5.6 or Sonnet 5.6 is priced at the rates the pricing page gives (read on
  2026-12-22, dollars per million tokens: Opus 5.6 input 4, output 20, cache read 0.20, cache write 5 for five minutes
  and 8 for an hour; Sonnet 5.6 input 2, output 10, cache read 0.10, cache write 2.50 and 4), and a landed build whose
  report was written while its models had no price is counted by health and the tally at its tokens' price, never at
  $0.00. Such a report keeps one count of cache writes, so all of them are priced at the hour's rate, the same in every
  clone (ST115's builder wrote 561,204 tokens to the cache: $4.49), and its dollars by step, which it kept no tokens
  for, are named as not measured. One whose models still have no price is named and left out of every median of dollars.
- **AC116d** `test`: the ceiling of the loop tests' steps gives one verdict for one suite, whether its snapshots are
  cold or warm: a suite past the ceiling when cold fails when warm too, and the count printed is the same. ST260 gives up
  the ceiling and the count.
- **AC116e** `doc`: D-037, amended with the decision of 2026-12-22 and what the branch's history still holds, and the
  loop's README say which of a machine's details a record holds and which it never
  does, and that `records carry` also replaces a published record; the README says how the ceiling counts. ST260
  gives up the ceiling, and what the README said of it.
- **AC116f** `person`: ST115's published report is replaced by its cleaned copy once what the command shows was read,
  and the branch's tip then names no processor, power state or clock.

Brain's behaviour (brain.py lines): — (the loop's own records and measures)

Expectations: no change in a build's dollars or minutes; ST115's build counted at its price; the suite within its
ceiling when cold, 51 steps fewer than ST115 left it, by tests that start at a stage the harness snapshots.

- **Size**: S: three small corrections of what a build records and is judged by, kept together because each was met by
  the same build, the carried records wait for the first, and each alone would pay a build's fixed cost for little.
- **Risk**: high: AC116a and AC116b decide what is published on a public repository, past recall, and AC116b rewrites
  records another machine published, so a security reviewer reads them; `.claude/**` alone would be medium.
- **Status**: done
- **Depends on**: ST115
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST117: Loop XLVII: a builder's trial sets two models side by side, and Sonnet 5.6 is tried against Opus 5.6

The decision of 2026-12-22 on the trial of P57 (Sonnet as the builder at low and medium risk): it is inconclusive, and
the trial goes on, on today's models. Its seven builds on Sonnet 5.5 (ST100 to ST103 and ST112 to ST114) cost about 30%
less than the baselines of their sizes in as long, and one of them had a high finding of the general reviewer (ST103),
which ends a trial by its rule. But of the last 16 Opus builds at the same risks one had one too (ST97), so a longer
trial would most likely be ended by chance whichever model is better. The trial also takes every story of its risks, so
nothing is built on the other model beside it; it ran at high effort at medium risk, where Opus runs at medium; it names
its model by a family (`sonnet`), so builds on 5.5 and 5.6 would count as one; and all seven changed the loop alone,
never Pinax. A trial that compares takes both models in turn.

- **AC117a** `test`: a builder's trial that names two models gives a story of its risks to the one with fewer counted
  builds of the story's declared size, and to the model tried when they are level: with none counted, the first S story
  is built on Sonnet, the second on Opus, and the first XS on Sonnet whatever the S ones did. Every machine's landed
  builds count, and a story briefed into the trial in any checkout of the clone and still being built holds its turn: of
  two S stories briefed side by side with none counted, the first is built on Sonnet and the second on Opus. A story
  briefed again keeps its model, a stopped run counts for neither, and a story of a risk the trial does
  not take is built as outside it.
- **AC117b** `test`: a build counts for a model of the trial only when every builder request ran on that very version at
  the trial's effort: a build on Sonnet 5.5, or one that Claude Code moved to another version, is counted for neither
  and named with what it ran on.
- **AC117c** `test`: the trial runs until each model has counted the builds it asks, at least so many of them of
  stories whose Contexts name more than Build and verification (the product's), and a model with its builds counted but
  too few of the product's takes product stories alone; a story neither model needs is built as outside the trial. Need
  comes before the turn: the turn is between the models that still need the story, and one that alone needs it takes it.
  With Opus at 8 builds, 3 of them the product's and one of size M, and Sonnet at 6, two of size M, the next M story is
  built on Sonnet. It
  ends early only when a build on the model tried has a later defect in its landed code, or when the builds on it with a
  critical or high finding of the general reviewer outnumber the other's by 3; one such finding, or a red CI run, never
  ends it.
- **AC117d** `test`: the tally and health give the trial's state for the two models side by side: the builds counted
  and still asked, the product's among them, and, a build, the median dollars by size, the builds with a critical or
  high finding, the red CI runs and the later defects; build minutes are set side by side only between builds of one
  machine. An ended trial says which rule ended it; a finished one says it is due a decision and makes none.
- **AC117e** `check`: the config holds the trial of Sonnet 5.6 against Opus 5.6 at low and medium risk, both at medium
  effort, 8 builds each, 3 of them the product's; the trial of P57 is kept as ended with its seven builds, shown as
  inconclusive by the decision of 2026-12-22 and never as regressed, and takes no story. ST111, briefed after this story lands with no build counted, is given Sonnet 5.6.
- **AC117f** `doc`: D-030, amended, says why a comparing trial takes its models in turn and what ends it; the loop's
  README, AGENTS.md and the retro skill say how a trial with two models gives a story its model and what ends it.

A build on Opus within the trial is a build on the configured model, and stays in health and the baselines as today; one
on Sonnet stays out of them. A trial of a reviewer, or one that names one model, runs as today.

Brain's behaviour (brain.py lines): — (the loop's own trial)

Expectations: no change in what a build does; about $1.50 less on a small story built on Sonnet if P57's builds hold on
5.6, which the trial is there to tell. The verdict comes after 16 stories at low and medium risk, six of them the product's,
and no product story is open when this one is written: the trial stays running, saying how many of them it still waits
for, until the product's next stories are planned; none is written for its sake.

- **Size**: M: one capability, a trial that compares two models, across the brief that gives the model, the counting and
  the verdict; kept whole because a trial that takes turns and still ends on one finding, or one that ends well with
  nothing beside it, gives no answer.
- **Risk**: medium: `.claude/**` and the decision records (`docs/design/decisions/**`, which call the architecture
  reviewer) are medium triggers; it changes which model builds a story, never a gate, a review or a
  risk floor, and high risk stays on Opus.
- **Status**: done
- **Depends on**: ST116
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST124: Loop XLVIII: reviewers cost less and wait less, and a spec that breaks its epic never lands

Six changes of the loop, accepted on 2026-12-24: the retro's P71 to P74, and two met that day. The first four keep each
reviewer a change is due and each form a test covers. ST119's spec landed with text the epic reader refuses, which stopped
every story of its epic until a build corrected it. And EP18's spec was read by the architecture reviewer three times more
after the only findings left were low ones about single sentences.

- **AC124a** `test`: (P71) each session the loop starts for a reviewer or for the retro's proposer has
  `FORCE_PROMPT_CACHING_5M=1` in its environment and no variable that asks for the hour, whatever the environment the
  loop runs in holds. The builder's own session, and a person's, keep what they had.
- **AC124b** `test`: (P72) reviewers already due start in one `review run`: the security reviewer beside the general one
  when the declared risk or a floor the diff's paths set is high before any re-rating, its brief giving that as the
  reason, and the reviewer of the fixes beside a reviewer called again by the same fixes. Where only the general
  reviewer's re-rating makes the story high, security still comes after it; the audit stays last. Each reviewer due
  before this change is due after it.
- **AC124c** `test`: (P73) the span of a change to the specs alone starts no earlier than the first edit made since the last
  commit, other than the run's own, that touched the same path in the base the change started from. Example: an epic edited on
  Monday for a change landed on Tuesday, then edited on Thursday for another, starts the second at Thursday, reported
  before or after its own merge, and with another lane's landing on that epic in between. A build's span is as it was.
- **AC124d** `test`: (P73) the reports of spec-88f3729d56bc, spec-2dc9ff9ef9ee, spec-8bda9925a775 and spec-109de865f7c4 stay as
  they were written, and the tally leaves them out of what writing and reviewing stories costs, naming each and why.
- **AC124e** `check`: (P74) every form of a doc example tested before is tested after, committed and not, as are the check with
  no example at all and one with a failing example, and the loop's suite starts at least 20 whole runs of the check fewer.
- **AC124f** `test`: the gate refuses a change to the specs alone that gives any epic, one it does not touch included, a problem
  the epic reader did not have with the base, naming the epic and the problem. Examples: an open story whose text names a
  source path is refused before any review, and so is a new story whose id another epic holds; a change to an unrelated
  epic lands while a problem already on the base stands, which the gate names and does not refuse.
- **AC124g** `test`: in a change to the specs alone, a reviewer its paths call is not called again by fixes that answer low
  findings alone. It is called again, as now, by a fix of a medium or higher finding, whoever made it, by a commit that
  answers no finding, and by any change to the declaration. Example: two low findings on a decision record, fixed in one
  commit, leave the change ready once gated. A story's build keeps its rule.
- **AC124h** `check`: a review of this build, run by the loop as the story leaves it, wrote nothing to its cache at the hour's
  rate, by its own record.
- **AC124i** `doc`: D-035, amended, says which cache a reviewer writes and what that review recorded. The loop's README, and the
  skills where they say it, tell the order reviewers start in, when a change to the specs alone starts being counted, which reports
  the tally leaves out, what the gate asks of the epics and when a reviewer of specs is called again. D-031 says where the
  scan of doc examples is.

Expectations: about $1.40 less on an M story at medium risk, $0.90 on an S and $0.40 on an XS (P71); 2 minutes less on an M
(P72); about 30 CPU seconds less in the loop's suite (P74); EP18's spec would have had three architecture reads fewer.

- **Size**: M: six small changes of the loop in one story, since each alone would pay a build's fixed cost for little; each is
  named, tested and could be reverted by its own commits.
- **Risk**: high: AC124b and AC124g change when a review is due, and the guarantee of a review must hold for all but the
  case AC124g names; `.claude/**` alone would be medium.
- **Status**: done
- **Depends on**: ST119
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST127: Loop XLIX: a screen is designed before it is built, and looked at before it lands

A change of what the web app shows is held to a design, as a change of behaviour is held to its tests. Decided on
2026-12-24: every reviewer read code and none looked at the screen, so the day and the page landed correct, accessible and plain.
A story that changes a screen starts from pictures a person approved, its build draws the screens it made, and a
design reviewer looks at them before it can land. A story that changes no screen pays nothing for it. The design guide,
`docs/design/web-app/guide.md`, the flows beside it and the first pictures, approved 2026-12-24, are what it starts from.

- **AC127a** `test`: a story has a field `Design`, needed when its Contexts name `Web`: `<picture>, <picture>, approved <date>`, each a
  picture under `docs/design/web-app/`, or `none: <reason>` for a change no eye would notice. The epic reader names as a problem
  an open story whose Contexts name `Web` with no such field, a picture that is not there, no approval, a date that is
  none, or a `none` with no reason. Any other story may have the field and needs none. The brief names each picture and
  the guide for the builder to look at before it writes code.
- **AC127b** `test`: one command of `scripts/dev` draws the app's screens from the built binary over invented stores, into a folder it
  is given, a picture for each state the screens declare, light and dark, 1440 and 760 pixels wide, in the sandbox, and
  lists them. The same code gives the same list, and a screen that declares no state fails it by name. The full check
  draws one screen to prove the command, never all of them.
- **AC127c** `test`: a reviewer `design` is due on a change that touches what the browser draws (the web app's source but its
  generated types) or the words it is given, Views' for the day and a page included, and on no other. `review run` draws the
  screens first, at the change and at its base, and briefs it with both, the guide, the story's criteria and its approved
  pictures, or says there are none, when the base's are what it judges against. A drawing that fails is a failed review
  run with its reason, never a review skipped. It starts beside the general reviewer.
- **AC127d** `test`: its findings are recorded, answered, fixed and counted as every reviewer's, each naming the picture it is
  seen in; a high or medium one is open until a commit fixes it or a reason answers it, and after a fix that changes
  what is drawn the screens are drawn again for the reviewer of the fixes. Its cost is a role of its own in the report and the tally.
- **AC127e** `test`: the pictures stay in the build's own records on the machine; the report published keeps their names and how many, never
  an image, and the check of what a record may hold passes.
- **AC127f** `doc`: the design reviewer judges by the guide's checklist, which its brief points at and never copies. A decision record
  says why a screen is judged by looking at it and what was not taken (a comparison of pixels with a stored picture, which
  refuses every wanted change and passes an ugly one). The epic format and its template hold the field, the loop's README
  the reviewer and when it is due, AGENTS.md the command.
- **AC127g** `check`: the design reviewer, run by the loop as this story leaves it on the busy day and a project's page as commit 9e632a4
  draws them, names both of these: on the day, `Not in the list:` and its counts as a line of plain text; on the page, ten
  fields listed raw before the page's text. If it misses one, the guide or the brief is corrected and it is run again; the build's
  report says how many runs it took.

Expectations: one more reviewer, about the general one's cost, on a story that changes a screen and nothing on any other;
fewer stories that only correct how an earlier one looks (ST125 cost $10.36 and was one).

- **Size**: M: a field, a command and a reviewer. The field could ship alone, but it is a few lines beside the reviewer that reads
  the pictures it names, and a build of its own would cost more than it.
- **Risk**: medium: it adds a reviewer and a field to the loop's own scripts, and lets no change land that could not before.
- **Status**: done
- **Depends on**: ST122, ST123
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/web_pictures.rs tests/tests/pictures.rs && scripts/dev check`
- **Contexts**: Build and verification

### ST150: Loop L: one round of reviews, two full checks, and a retro that asks what to end

Eight faults met on 2026-12-24 while the web app's stories were written and built. The first let two whole stories, ST145 and
ST146, land with no reviewer having read them: they were committed onto a change whose review was over, and `next` called
it gated and reviewed. A review of them afterwards found three high findings.

The first four criteria make a build cheaper. Over the fourteen builds before 2026-12-25 noon, reviewers called again cost $71 of $344: those of the fixes, the audit and the architecture raised nothing critical or high in any of them.
A build ran 3 to 20 full checks; in ST152 seven of them took 46 of its 125 minutes.

- **AC150k** `test`: in a build (a change to the specs alone keeps its own way, AC150a), each reviewer the change calls reads it once, in one round. Their findings are all answered, then one closing reviewer reads the fixes and the builder's trail together, in place of the reviewer of the fixes, the audit and the architecture reviewer called again; where a fix touches
  what the architecture reviewer guards, its brief asks that too. It is called again only on the fix of a critical or high finding of its own, or as AC150l says. The tests reviewer's read before the code stays as it is.
- **AC150l** `test`: after the closing read, a commit that answers one of its medium or low findings, or changes documents alone, calls nobody, but for one that touches the declaration, its check or a decision record, which the architecture reviewer reads as now (AGENTS.md rule 1). A commit of code or of tests for any other reason (the last check failed, a red run in CI, a conflict of a
  rebase settled by hand) calls the closing reviewer on that commit alone. Example: a build with thirty findings, none high, fixed in four commits, has one closing read.
- **AC150m** `test`: the whole suites run at the first gate and at the one `ready` asks for, on the tree that is pushed. A gate between them runs formatting, clippy, the conformance checks, the tests the story adds or changes and those that failed last, says so in its record, and `ready` never takes it for a full one.
- **AC150n** `test`: the tally judges the builds on this loop as it judges any loop change, by dollars, minutes, high findings, red CI runs and later defects, and the report says what the closing read cost and raised.

The next three make the loop find such things by itself. On 2026-12-25 it had to be asked why a small story cost four times what it did, and said that tasks need no other program: the retros had proposed trims and never an end, and nobody had asked whether dstask was worth
the 900 lines that hid it, its decision amended twice in two days.

- **AC150o** `test`: the tally gives what each reviewer's first read and its later ones cost and raised by severity, and the full checks' share of a build's minutes. `health` lists the open proposals by what they are expected to save, the largest first, which the driver puts to the person after each retro.
- **AC150p** `test`: every retro answers three questions as it answers for the test suites, each with a proposal or with the figures that say why none: what costs most for what it buys, in dollars and in minutes, a rise past health's threshold accounted for; and what in the product costs more to keep than to replace or drop, from the
  code that works around an outside program and the decisions amended again and again. Its brief says that any rule, reviewer, check, dependency or feature may be proposed for removal, and that ending a thing is weighed before trimming it. A block that leaves one unanswered is not recorded.
- **AC150q** `test`: the spec reviewer's brief asks of each story and decision record whether something simpler would do what was asked, and what in it nobody asked for; either is a finding.
- **AC150r** `doc`: AGENTS.md has that rule in a line: the simplest thing that does what was asked, and nothing more. What makes a story one or two is said once, in the loop's own README, which the epics' index points to: one purpose, split only when one
  reviewer could not hold it or a part must wait. Nothing of the loop asks whether a part could be reverted, and a loop change that makes things worse is fixed forward.

- **AC150a** `test`: in a change to the specs alone, the spec reviewer is due again when a commit made after its last brief answers no
  finding, adds or removes a story, or changes the text of a story that none of the findings it answers is about; `next`, `ready`
  and `push` each refuse until it ran. That second brief is those commits alone, with the stories they touch. The re-read a fixed
  critical or high finding owes stays as it is, its brief included, and where both are due one run of the whole change is both.
  Examples: two stories added after every finding was answered are read before the change can land; a commit that fixes a low
  finding of one story and rewrites a criterion of another calls the reviewer; one that fixes two medium findings in the
  stories they are about calls nobody.
- **AC150b** `test`: `docs/design/web-app/**` is of the config's `documents`: a change of the specs that adds a picture runs, in the
  gate and on CI, the checks a change of documents runs, and no test. A build whose change holds code runs all of them.
- **AC150c** `test`: a gate that fails names each check and each test that failed, in its record and in what it prints. A test whose
  output holds a conformance check's own line of failure has that line beside its name. Example: `prose::ac119i_the_checkout_passes`
  fails since `prose` refused a comment in `work.rs`: the gate prints the test's name and the line of `prose` that names the file.
- **AC150d** `test`: after a push refused because `main` moved, `next` names the rebase and the gate, not the push.
- **AC150e** `test`: `drive/spec-land` waits while a story's pull request is open, saying which, for the time it is given (40 minutes without one until ST233, as long as there is one since: AC233c);
  when that runs out it lands nothing and ends with 1. It ends 0 only when the change is merged, and its last line says `landed`,
  or what stopped it. A step that refuses ends it there.
- **AC150f** `test`: `drive/start` prints why the loop refused a start, and `drive/watch` ends with 1 for a session that is not there or
  that ended with no report.
- **AC150i** `test`: a commit of tests alone made after red's last proof and before the story's first commit of code is owed its red
  still when code is committed over it: `next` names red and the commit, and the gate refuses until red proved it. A test
  changed after the first commit of code stays as it is now: listed by the gate for the reviewer. Example: red proved the first
  tests commit, two commits correct tests, and a commit of code follows: today `next` goes on to the gate, which passes; it must
  name red and the second of the two.
- **AC150j** `test`: the commit `next` says a story landed at is on `main`. Example: a story was pushed at 9ecd350 and GitHub rebased its
  pull request to 380b313, which was merged: `next` says `landed at 380b313`, where today it says 9ecd350.
- **AC150h** `doc`: the loop's README and the skills say who reads a change and when, and which check runs at each gate, and so do AGENTS.md and the epics' index where they name the reviewer of the fixes. A decision record, kept short, says what of the earlier ones on reviews, the audit and the gate this changes. The README and the drive skill say when a spec is read again, what a picture's change runs and how the
  driving scripts end; the feat skill says that a test corrected before the first commit of code is proved red again; AGENTS.md and the workflow's comments list the pictures and the guide among the documents.

Expectations: a build falls by about 15% in dollars, the closing read counted, and an S build by a quarter in minutes, with no more red CI runs or later defects; no story lands unread; a spec with pictures takes minutes less on CI.

- **Size**: M: one purpose, a loop that spends its reads, its checks and its stories where they buy something, and says so by itself; the small faults and what the retro asks share its files, and the retro is what keeps the loop so.
- **Risk**: high: it takes reads and checks away from every later build, and changes when a review and the tests' proof are due.
- **Status**: done
- **Depends on**: ST127
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST151: A Mac is asked for only when the cache lacks the package

The Mac package is built into the cache after each merge, so that a Mac downloads it. On 2026-12-24, of 15 runs 3 failed since GitHub had no
Mac free, 7 were cancelled by the next merge, and none failed on the code; most were for merges of documents, whose package is the
one the cache already held. What `main` needs and what the cache holds are both known without a Mac.

- **AC151a** `test`: a job on Linux asks Nix for the store path of the Mac package at `main`'s tip and asks the cache whether it holds it.
  A Mac is asked for when it does not, or when the cache gives no clear answer, and otherwise the run ends green in that job, saying
  the path and that it is there. Examples, on a stubbed cache: held, no Mac; not held, a Mac; an answer of 500 or none, a Mac.
- **AC151b** `check`: the path Nix gives is what decides, with no list of files kept. `scripts/dev check --nix` shows that a tree that
  differs from this one by an epic alone gives the same path, and that ones that differ by a crate's source, by `flake.lock` and by
  the patch of git-crypt each give another.
- **AC151c** `test`: it runs after each merge and once an hour, each time for `main`'s tip then, so a package no Mac took is asked for
  again by the next hour's run and nothing is rerun by hand. The Mac's job is alone in its group, cancels none in progress, and of
  those waiting the last is kept: whichever it is, it builds `main`'s tip as it is when a Mac takes it. A package built meanwhile
  is downloaded, not built again.
- **AC151d** `person`: after a day of merges, the workflow's runs show: green in the Linux job alone where the package was held; red where GitHub
  had no Mac, and green in a later hour's run once it was built; cancelled where a newer run took a waiting one's place; and red
  with the build's words where the package does not build.
- **AC151e** `test`: the job on Linux holds no secret and writes nothing to the cache; only the Mac's job has the cache's environment, as now.
- **AC151f** `doc`: AGENTS.md, the workflows' comments, the loop's README, D-026 and AC78 of this epic say that the cache is written by a
  run on `main`, after a merge or at the hour, and never by a pull request's, and when a Mac is asked for; the drive skill no longer
  tells the driver to rerun this workflow.
- **AC151g** `test`: the loop's tests run when the workflow changes, or what decides whether a Mac is asked for.

- **Size**: S: one workflow and the one question it asks first.
- **Risk**: medium: it changes a workflow that holds the token of the cache Macs install from, at the hour as well as after a merge; the branch that may write there is `main` alone, as now.
- **Status**: done
- **Depends on**: ST127
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST153: The web app's tests share one browser

A run of the tests starts one browser, and each test works in it in a private window of its own. A declared bundle of two outcomes in the same files: the browser is shared, and what tests start
or check twice is done once, which is the first two parts of P84. Its third, a screen of fewer states drawn by the full check, is not taken: no test loses a state, a scheme, a width or an assertion.
On 2026-12-25 each test of a screen starts a browser, some of them five or ten, and those tests are three fifths of the suite's CPU.

- **AC153a** `test`: in one run, of `scripts/dev test`, of `scripts/dev draw` or of a share of `scripts/dev check`, the tests that need a browser use one started for the run, in the sandbox,
  once the first asks for it; a run that needs none starts none. It is stopped when the run ends, whatever the end: passed, failed or interrupted.
- **AC153b** `test`: no test sees another's cookies, storage, windows, clock or held answers. Example: two tests open the app at once and each sets a cookie and stops
  its page's clock; each reads its own cookies alone, and the other's clock stays where it was put. What a test opened is closed when the test ends, one that fails or is killed included.
- **AC153c** `test`: a test that uses what one browser has only once, the clipboard among it, has a browser of its own, and says in the test that it asks for one; so does one that ends its browser.
- **AC153d** `test`: when the shared browser ends early or cannot start, each test it fails says that the browser of the run is gone, or why it did not start, never that the
  screen lacked something, and the run fails. No test is run again by itself.
- **AC153e** `test`: a test run alone passes as it does beside the others, by the same command as now.
- **AC153f** `test`: the CPU of the shared browser is counted in the tests phase and has a line of its own in the record of each test's time, so the sum of that record stays the
  suite's cost; the loop's tally reads that line as the browser's and never as a test, and health names it.
- **AC153g** `check`: no test starts a browser for each scheme or width it looks at: one window is opened after the other in the same browser. Where a look asks both what breaks
  the accessibility rules and what the rules could not decide, the rules run once.
- **AC153h** `check`: the pull request says the suite's CPU before and after, of one full check each on the same machine, the browser's included.
- **AC153i** `doc`: AGENTS.md and the loop's README say how the run's browser starts and ends, when a test asks for its own, and that the browser's CPU is told apart.

Expectations, from the trial D-058 records: a simple test falls from 2.3 to about 1.5 CPU s, and the suite by 10 to 15%.

- **Size**: M: a declared bundle of two outcomes in the same files, bound by the fixed cost of a build; spare starts are what sharing makes needless.
- **Risk**: high: tests that ran apart now share a program, and what the loop records of their cost changes.
- **Status**: done
- **Depends on**: ST152
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/web_live.rs tests/tests/web_session.rs .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification

### ST154: What passes here passes in CI, and the browser tests wait less

What passes at the desk passes in CI. On 2026-12-25 two large builds had a red run in CI after a full check that passed, for the width of a line in the fonts of CI's machines. The tools and the browser
are the same in both places already; the fonts and the sandbox are not. Nor is the pace of an answer: a test that hangs on how fast the app answers passes here and fails on CI's slower machines, which was the red run of three builds that day.

The second outcome is in the same scripts and harness: the browser tests wait for each other less. All of a run's tests share one browser, whose main process fills one core while others are idle, and each test starts a program it never uses.

- **AC154a** `test`: the tests' browser and `scripts/dev draw`'s draw with fonts the flake pins and with no other, on every Linux machine: those the web app's own list of fonts names first there, for text and for code.
  Example: the same text has the same width to the pixel here and in CI, pinned in a test. Without the pinned fonts the test says so and fails; it never draws with the machine's.
- **AC154b** `test`: CI's Linux check runs in the same sandbox as the desk's: no network, an empty home, the system read-only, none of the job's variables but those the check reads. Example: a test that
  reads a file planted in the machine's home, or reaches an address outside, fails in both. Where the sandbox cannot start, with CI's variable set or without it, the check fails and says why, and runs nothing outside it.
- **AC154c** `test`: what the sandbox shows of the machine's own settings is a short list, the same everywhere, which the tests need, and nothing else of them. Example: a system-wide git setting of the machine changes no test.
- **AC154d** `check`: what lets the sandbox start on CI's machines, whose system forbids it to every program, is granted to the sandbox's program alone, in the Linux check jobs alone, for the job's life; the restriction stays on for every other program there. The
  workflow's comments say what is granted and why. Each Linux check job proves it, in a step before its check that fails
  when the sandbox does not start or when another program that asks for the same is let through; the pull request's CI run shows that step passed. The loop's tests hold that both jobs have the step, before the check.
- **AC154e** `doc`: `scripts/dev`'s own help, AGENTS.md, the workflow's comments and the loop's README say what is the same here and in CI, and what is not: the machine's speed, macOS, which has no such sandbox and draws with its own fonts, and
  the loop's own tests, which CI runs without Nix. None says that CI runs outside the sandbox, as the help of `scripts/dev` does now.
- **AC154f** `test`: `scripts/dev test --late <ms> <path>…` runs the tests with each answer the app gives a browser that much later. Order and content stay as they were, and what the app sends as it goes
  (what changed, a session's screen) comes later too. A test about how long an answer takes says so with its reason, and is left out by name in what the command prints.
- **AC154g** `test`: `scripts/dev check` runs a second time, with answers 1,500 ms late and in the same sandbox, every browser test but those AC154f leaves out of each test file the change adds or edits, here and in
  CI's shares, each share its own. A change that adds or edits no such file runs none and says so. Example: a change to a screen and to `tests/tests/web_day.rs` runs that file's
  tests late and no other; one to a screen alone runs none. A failure names the test and that it failed with late answers.
- **AC154h** `check`: every browser test but those AC154f leaves out, each named with its reason, passes once with answers 1,500 ms late in this story. Those that did not are fixed, never loosened: each says in its commit what it raced with.
  A test already on `main` is fixed under `Fixes-story:` with the story that wrote it. Only tests are mended here: one that fails late because the app is wrong is left out by name with that reason, and the report says so, for a story of its own.
- **AC154i** `test`: a late run is a phase of its own in what the check records. Its tests are in no record of each test's time, so the suite's CPU, the slowest test, the count of tests and the times CI's shares are balanced by
  stay those of the first run; its own wall and CPU are told apart, by the gate and by health.
- **AC154j** `check`: the pull request says what AC154g adds to a full check and to each of CI's shares, for a change that edits the largest of those files.
- **AC154l** `test`: a run's tests share several browsers on a machine with the cores for it, and one on a small one: how many cores a browser is for is said in one place. Example: at twelve, a machine of 24 cores has two and one of 4 has one. Each test has its private window in one of them, the tests
  spread evenly over them, and a browser starts only when a test is given to it. One that ends early fails its own tests alone, each saying so. The CPU of all of them together is the one line `browser` of today.
- **AC154m** `check`: the pull request gives the wall and the CPU of the same web tests with one, two and three browsers on the desk, taken in turns so a busy machine favours none, and with one and two in CI. The cores for a browser are chosen from them: the fewest browsers within 5% of the fastest on
  the desk, provided CI's machine then gets no number slower for it by more than 5%.
- **AC154n** `test`: a test in a shared browser starts no program of its own to reach it; one with a browser of its own may.
- **AC154o** `doc`: AGENTS.md, the loop's README and D-058 say how many browsers a run has and how that is chosen, and none says any longer that each client of a shared browser costs a start.
- **AC154k** `doc`: AGENTS.md and the loop's README say what a late run is, when the check makes one, and how a test about time is left out of it.

Expectations: no run in CI red for a font, a setting of the machine or, in a test the change edits, the order of answers, after a check that passed; such a run cost the last builds about ten minutes each. The web tests end sooner: in the one trial on a quiet desk two browsers took 91 s where one took 145 s.

- **Size**: M: two outcomes in the same scripts and harness, a check here that CI agrees with and browser tests that wait less; the second is a few dozen lines, and alone would pay a whole build and be tested by the same files. How many of the 357 browser tests fail when late is not known, and only a test's own wait is mended. The fonts and the sandbox could go first, and wait for ST153 because both parts change the same scripts and tests as it does.
- **Risk**: high: it changes the sandbox every check runs in and what CI proves before a merge, grants one program what CI's machines forbid, adds a phase to the check, changes tests already on `main`, spreads every browser test over several browsers, and reaches a part of a library that its releases may break (D-058).
- **Status**: done
- **Depends on**: ST153
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/web_change.rs .claude/skills/pinax/test && scripts/dev test --late 1500 tests && scripts/dev check --nix`
- **Contexts**: Build and verification

### ST158: A build has a worktree of its own, gone when it landed

Two lanes were made once and never emptied: on 2026-12-25 they held 94 and 105 GB, nearly all of it what the compiler left. Builds are to run as many at once as are wanted, later beside a validator with a copy of its own, so each gets a worktree that goes when it landed, not lanes emptied one by one. `main` is kept compiled, and each new worktree starts as a copy of it: tried on 2026-12-25, the first compile took 27 s in the copy where it takes 3 minutes from nothing, and the copy a few seconds and no room on the disk.

- **AC158a** `test`: `drive/start <epic> <story>` makes a worktree named after the story, in lower case, beside the others and at `origin/main`, with the Claude Code settings `main` has that git does not hold, and starts the build there. One already there is refused, with how to go on with its build or remove it.
- **AC158b** `test`: the new worktree starts with `main`'s compiled files and its installed web packages, copied without taking room where the file system can, each source file with the time it has in `main`, so only what a story changes compiles again. Where it cannot, or `main` is not compiled at that commit, it starts compiling at once while the session reads.
- **AC158h** `test`: after each landing, a story's or the specs', the script that landed or watched it brings `main` to `origin/main` and compiles there what the full check compiles, clippy's part and the tests', one such run at a time, and says when it is done; a copy is never taken while it runs. Past 30 GB its compiled files are emptied first. A `main` that holds changes is left as it is, and that is said.
- **AC158i** `test`: the tests of a copy run the copy's own program, fixtures and web app, never those of the checkout it was copied from. Example: a test in the copy passes with `main` out of its sight.
- **AC158c** `test`: once the story landed and its report is shared, `drive/watch` closes the session, keeps the story's records with its report in the clone's own folder, the pictures of its last run among them, and removes the worktree. One whose story did not land, or that holds a change or a commit `origin` has not, stays, and why is said.
- **AC158d** `test`: `drive/remove <story>` removes one that is ready to go as AC158c does. With `--abandon` it removes one that is not, after printing the changes and commits that go with it, its records kept. Neither ever removes `main`, `specs` or a worktree `drive/start` did not make.
- **AC158e** `test`: a check's phases are set against the last landed build measured alike on the same machine, whichever worktree made it.
- **AC158f** `check`: the pull request gives how long a new worktree takes until its first test runs, copied and from nothing, and the design reviewer's first look at the base, which starts with nothing built too.
- **AC158g** `doc`: a decision record amends D-028 and D-047 where they say a lane makes no worktree and keeps the base built. AGENTS.md says that agents make and remove none by hand: the loop's scripts do. The drive skill and the loop's README say worktree where they said lane and how `main` stays compiled, and the clearing of old test binaries goes. Both say a check is compared with one of the same machine, no longer of the same checkout.
- **AC158j** `person`: the two lanes, which no script made, are removed by hand once no build is in them; the pull request gives the command.

- **Size**: M: making a worktree and removing it are the two halves of one thing, what it starts from is what makes it worth having, and what each build is compared with must follow it.
- **Risk**: medium: it removes folders, and one removed too early loses a build's work.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST159: Loop LI: once the code is ready, all that judges it runs at once

In two builds of 2026-12-25 the code was ready for its first check after 59 and 50 minutes, and landed after 140 and 109: the check, the reviewers, the fixes, the check again and CI each waited for the one before. The whole suite also ran both here and in CI, over the same tree, and with ST154 the two give the same
answer. A pull request is now opened as soon as the code is ready, CI runs the whole suite, and the reviewers read meanwhile. The nine builds since D-062 ran 2 full checks where the twelve before ran 7, and 7 agents where they ran 15, and still took as long for their size: what is left is the waiting.

- **AC159j** `test`: once red is proved, the code is written while the tests reviewer reads. Its findings are answered before the change is sent (AC159a), and a critical or high one that is rejected still stops for the person, before it is sent. A test changed for a critical or high finding is proved red again, on the tree red was proved on, which holds none of the code; any other test corrected once the code has begun, for a lesser finding or by the builder's own eye, stays as AC160d has it.
- **AC159a** `test`: once the story's own tests, every test of the workspace that opens no browser (some 2,000, about 30 s here by an estimate the pull request replaces; five of the six faults that only whole checks had found were in them), formatting, clippy and the conformance checks pass here, one command sends the change to its pull request, as a draft, and starts every reviewer the change calls; the design reviewer alone waits for the screens to be drawn, and a screen that cannot be drawn stops no other. A test among those that open no browser fails when it asks for one. The whole suite runs in CI alone; no step of a build asks for it here: a done check's `scripts/dev check` is proven by CI's whole run on the exact head, and of `--nix` only what CI does not run runs here, beside the reviewers.
- **AC159b** `test`: that command says each result as it comes, a job that failed with the tests that failed in it, a reviewer with its findings, and ends once every reviewer has answered with a finding open, whatever still runs (AC179a; when all had answered until ST179), or with none open when all have answered, what of `--nix` runs here among them, or after 50 minutes, naming what still has not and taken up again by the same command: this replaces the bound of 240 s in AC7 and in this epic's outcome, which kept a cache that lived five minutes and now lives an hour. The round is over then, and what came back is one list to answer.
- **AC159c** `test`: the fixes pass the same quick checks and those tests of CI's that failed, then the same command sends them, and CI and the closing reviewer run at once on that commit.
- **AC159d** `test`: a change lands when CI, and what of `--nix` runs here, passed whole on its exact head and no read is owed and no finding is open, whichever ends last; the command that waited merges it, with no request of the builder's between. A failure or a finding goes back to AC159c. Nothing merges a draft, or a head CI has not passed.
- **AC159e** `test`: a change of documents alone, of the loop's own files alone, or to the specs alone goes the same way, with the checks each has today.
- **AC159g** `check`: the pull request says, for the build of this story, the minutes from the code ready to its landing, and what CI and the reviewers each took.
- **AC159i** `test`: added time is still answered before a landing (AC75), from CI's first run of the change: the closing reviewer's brief gives the wall of the tests the change adds, in all and the slowest ones, and each job's against its median, and asks whether the change adds time. The general reviewer's brief asks it only of what can be read: a dependency, a job, a step. Health stays as it is.
- **AC159k** `test`: a commit whose patch a rebase changed, whether git settled it by itself or a conflict was settled by hand, calls neither red nor the tests reviewer again: the closing reviewer reads what the rebase made of it, a conflict's resolution against both sides, in the one read it makes. Where that read is over, it reads that commit alone. An answer to a finding is never asked again for a rebase.
- **AC159l** `test`: the report names what caused each round after the second (a finding, a failed job, a rebase, a new commit), and the tally sums them by cause.
- **AC159h** `doc`: a decision record amends D-062 where it asks for two whole runs here and D-026 where a change is pushed only once it is reviewed and lands by steps of its own, and says what is given up: reviewers may read code CI then refuses, the suite's CPU is no longer measured at each build here, and a red CI run is a build's ordinary news. It amends D-028, which has the tests read before any code, and D-062 where a commit changed by a rebase owes the read it had, and says what each gives up: code written against a test that then changes, and a test changed by a rebase that is not shown to fail again. This epic's outcome, AC7 and AC75, the epics index where it says what proves a done check and when the tests are read, AGENTS.md, the loop's README and the skills say the new order, and the drive skill that up to three builds run at once, where they touch different files, since none runs the whole suite here any more.

Expectations: from the code ready to its landing, about 35 minutes where these two builds took 81 and 59; from red proved to the code ready, the minutes the tests' review and its answers take today, which the pull request gives for this build and the one before.

- **Size**: M: one order of steps in place of another; half of it would leave a build that waits twice. The measure of CI's time comes with it, since CI's run becomes the only whole run there is to measure; so do the code written beside the tests' review and what a rebase owes, which are the same order seen earlier and later, and the cause of each round, which shows whether it paid.
- **Risk**: high: it changes what proves a change before it merges, when the tests are read and what a rebase owes, and merges with no one asking.
- **Status**: done
- **Depends on**: ST160, ST161, ST168, ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST160: Loop LII: CI in four parts, and no run that tells nothing new

The records of 254 whole checks and 219 builds, read on 2026-12-25, show where a build waits for little. CI's longest job takes about ten minutes in two shares. A builder runs other stories' browser tests by hand, 6.7 minutes in one build, though the check and CI run them. A test corrected while the code is being written is proved to fail a second time, 6 to 8 minutes in each of two
builds. And the run with late answers, up to 162 s a share of CI, found one test of 379 that hung on how fast the app answers. After it CI answers sooner, and no build waits for a run that tells it nothing new.

- **AC160a** `test`: CI's Linux check runs the workspace's tests in more shares than two, each test in exactly one, and the job `main` requires passes only when every share did. Example: with one share failed, cancelled or skipped for no stated reason, that job fails.
- **AC160f** `check`: the pull request gives the wall of CI's longest check job and of the whole run in two, three and four shares, and takes the fewest whose longest is within 10% of the best. Expected: four, and about 6 minutes where two take 10.
- **AC160b** `test`: `scripts/dev check` runs no browser test a second time with late answers, here or in CI, whatever the change edits (this replaces AC154g and AC154i), and the gate, the ci step, the report and health no longer tell such a run apart. A report that holds one is still read. `scripts/dev test --late` stays, to look into a test by hand.
- **AC160c** `doc`: the build skill says that a builder runs the tests of its own story while it writes and after its fixes, and leaves the others to the check and to CI.
- **AC160d** `doc`: the build skill says that a test found wrong once the code has begun is corrected in a commit made after the first commit of code, which keeps the proof there is and is listed for the reviewer. A new test, for a criterion not yet proved, is still seen failing first.
- **AC160e** `doc`: AGENTS.md, the loop's README, the workflow's comments, D-038 and the help of `scripts/dev` say how many shares CI has. They and D-058 say that a late run is made by hand alone, and D-058 why. D-058 and the README say what is given up: a test that hangs on the pace of an answer is met when it fails, and a test corrected late is judged by the reviewer, not proved again.

- **Size**: S: four small changes that share no code, none of which leaves anything half done; they come together so that one build pays for them, not four.
- **Risk**: medium: a share left out of what `main` requires would let a failing test merge, and two proofs go: the late run, and the second red of a test corrected late.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/browser.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST167: Any session drives as this one does

A driver is a session, and what it learned went with it: on 2026-12-25 the look at the builds every 20 minutes, the one command that sends a change of the specs, the way a build is paused and taken up again, and the ways of working settled with the person were in one session's scratch files and memory. A new session with the drive skill now works the same, on either machine.

- **AC167a** `test`: `drive/pulse` prints, for each build with a session: its story, the session's state, how long it has run, its last steps and how long ago the last one was, what it changed, how full its context is; then each build paused or whose worktree stayed, each open pull request with its checks, and `main`'s last CI run. With nothing building it says so in a line of its own.
- **AC167b** `doc`: the skill has the driver look every 20 minutes while something builds, on a schedule of its session that it starts with the first build and ends when nothing builds: one run of `drive/pulse`, one or two sentences to the person, and a closer look only at a build with nothing new for 40 minutes, a red CI run or a session idle with no report.
- **AC167c** `test`: `drive/spec-land` takes a committed change of the specs the whole way: it starts the review too when one is due, where today it is run by hand before. It stops at what needs the driver (a finding, a rebase with a conflict), says which and how to go on, and a commit made while it runs is gated and read before anything lands. ST159 changes the steps behind it, not what the driver runs.
- **AC167d** `test`: `drive/pause <story>` asks the build's session to let a review that runs end, commit its finished tests, write what it knows and what it was about to do in the story's records, and stop; once it did, it closes the session and keeps the worktree. `drive/start` of a paused story starts a session in its worktree that reads those notes, brings the branch to `origin/main` and goes on from where the loop says.
- **AC167e** `test`: when a build ended, `drive/watch` prints also its report's line, what is due (a retro, a trial's end) and `main`'s CI run.
- **AC167f** `doc`: the skill says what is new in how the driver works with the person: a design is settled with them before it goes to review; what is given up, and whether a figure is measured or an estimate, is said before they choose; the larger waste goes first; an order they settled goes into the stories the same day, as dependencies and open decisions. What AGENTS.md and the README say already is not said again.
- **AC167g** `doc`: the skill says that a way of working that changes is written into the skill, the drive scripts or the specs in the same session, and that nothing a next session needs is left in a scratch file or in what a session remembers: a fault of the loop goes into a story with the next change of the specs, as the skill has it. The loop's README follows.

- **Size**: S: two short scripts, two that do a little more, and the skill's text.
- **Risk**: medium: it closes sessions, and one closed too early loses what a build knew.
- **Status**: done
- **Depends on**: ST158
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST168: Loop LIV: the suite tests what the app's use meets, each thing once

The browser's tests are 400 of 2,450 and three quarters of the suite's time in CI (1,430 of 1,907 s summed over tests, ST162's run of 2026-12-25). A reading of them on 2026-12-26 found some that prove a case one person's store does not meet (AGENTS.md, "Who it is for"), some that prove one rule again for each kind of change, and most screens looked at in four shapes. What goes and what stays was decided that day.

- **AC168a** `check`: these tests go, with what of the harness and the loop they alone need, and no code of the app: what it does in those cases stays as it is and as the glossary has it, with no test, which is what is given up: answers that cross because a page is left, or a key held, within a fraction of a second; the count of git's processes with forty pages new, where AC162a counts them; the tests of the harness that prove no fault a run meets; requests built by hand that the page never sends; an unlock that passes its bound, or whose browser is closed; the variants of the line a screen no longer followed shows, but for the app that stopped; the note of what was seen torn or impossible to write; a malformed capture put back in the browser, where the gate's own test of it stays; pages moved twice, or made just like one removed; pages that cannot be read as text in the browser; and a paste into a program that asks for no marks. Each is read before it goes, and one that shows a real use stays: the pull request lists what went, by its criterion, and what stayed, with why.
- **AC168b** `check`: one rule is proved once. An undo refused because something changed since is tried in the browser once, and for each other kind of change where the server decides it, with no browser. A write that is stopped is tried with git's lock taken, with another session's file staged, with a page made invalid by hand and with a change the gate refuses. As in AC168a, a test that shows a real use stays, and the pull request says what went. A network that does not answer is tried once.
- **AC168f** `test`: the run with late answers is gone with its scripts: `scripts/dev test --late` is refused as any unknown flag is, and the help does not list it.
- **AC168c** `check`: a screen's contrast and its fit are looked at light at 1440 px and dark at 760 px, both of which are used, wherever a test looks at it in all four shapes today. A test that looks at fewer, or at another width, stays as it is, and so does the keyboard, walked in one. What this gives up is a fault only the other two pairs show.
- **AC168d** `check`: these stay whatever they cost: another session's edit is not lost, no page's text reaches a remote in the clear, a locked store stays shut, a sensitive page is not named on another screen, and a request without the app's token, from another origin or host, or for a path that is no page the change takes, is refused.
- **AC168e** `doc`: the pull request gives, before and after, the number of tests, their CPU here with the browser's, their seconds in CI and CI's longest job. AGENTS.md says in which shapes a screen is looked at; it, the loop's README, the workflow's comments and the help of `scripts/dev` no longer say that a late run can be made; the decision records that asked for what went say so.

Expectations: about a sixth of the suite's seconds in CI, an estimate from the times of the tests named.

- **Design**: none: no screen changes.
- **Size**: M: one purpose, a suite that holds what is used; the deletions touch many files, and each needs its test read.
- **Risk**: medium: a test taken for needless would leave a fault of the app unseen. No behaviour a person meets is to change.
- **Status**: done
- **Depends on**: ST161
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/web.rs tests/tests/web_live.rs tests/tests/web_change.rs tests/tests/web_changed.rs tests/tests/web_inbox.rs tests/tests/web_meeting.rs tests/tests/web_session.rs tests/tests/web_day.rs tests/tests/web_lists.rs tests/tests/web_find.rs tests/tests/web_page.rs tests/tests/web_person.rs tests/tests/web_reviews.rs tests/tests/browser.rs tests/tests/harness.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST169: Loop LV: a screen is judged once it stands still, and the Inbox is tested in walks

A screen is judged only once it stands still, so no build is stopped by a test that looked too soon. The Inbox, and each new screen, is tested in walks, which cost half and catch more. And what the shared browsers cost is counted whole, since a figure that goes from 5 to 21 s for one file compares no two builds, the next trial's and this story's among them.

Two trials of 2026-12-26 led here. Held to four cores, the Inbox's browser tests written as three walks, with a table of its writes asked of the server, took 52% of the CPU of those there are, caught ten planted faults of ten where the others caught seven, and failed in none of ten runs. In CI, compiling once for the four shares made a run 95 s longer, and the compiler's shorter debug lines took 7.5 s off its longest job: neither is taken. The runs of that trial also showed a test on `main` that fails in about a quarter of them: `ac134h_no_wcag_violation_in_light_or_dark` judges the side bar's contrast at 760 px while the side bar comes in, as far as was seen.

- **AC169a** `test`: whatever judges a screen's contrast and fit in the browser first waits until nothing on it moves any more, one way for every test, by what the harness has for it. A thing that never ends moving is not waited for. The pull request gives forty runs of that test, held to four cores, with no failure.
- **AC169b** `check`: the walks and the table of the trial stand in place of the Inbox's tests, with every claim those hold. They are in the commit `b13481a9`, on the branch `trial/inbox-walks` of the clone the builds here are made from, written on `main` as ST168 left it. The longest there has 26 steps and is split: a walk has at most some twelve, so that a step that fails hides few, and each starts from a store and a window of its own; its failure names the step; and after each step no sideways overflow, no complaint of the browser and no line over the page's end or a session is found. The pull request says which step or row proves what each test that went proved, and gives again, for what lands, the CPU against the tests it replaces (at most 60%, held to four cores, in turns), the ten planted faults, all caught, and ten runs with no failure. If the split misses one of these, the Inbox keeps its tests and the pull request says so.
- **AC169d** `test`: the CPU of a run's shared browsers, as the check's report gives it, holds that of every process of theirs, one killed at the end among them. The pull request gives the figure of ten runs of one file, where they went from 5 to 21 s.
- **AC169e** `check`: `scripts/test-times.json` holds times measured with this story's tests in place.
- **AC169f** `doc`: AGENTS.md, rule 9, says that what a new screen needs of the browser is a walk or a step of one, at most about twelve steps long, and what the server decides a row of a table; D-058 holds both trials' figures, those of what landed beside them, and why the tests of other screens are not rewritten (under 35% of the CPU was asked for) and CI still compiles in each share, and says of the browsers' CPU what is counted now.

- **Design**: none: no screen changes.
- **Size**: S: the walks are written but for the split of one; the rest is one wait and one count. The three come together since the count is what the walks are measured by and the wait is what they and every other test look through.
- **Risk**: medium: tests are replaced, and a wait that ends too soon lets the failure back in.
- **Status**: done
- **Depends on**: ST156, ST168
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_lists.rs tests/tests/asks_inbox.rs tests/tests/web_walk_inbox.rs tests/tests/browser.rs .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST170: Loop LVI: nothing of our own where a tool does the job, unless a person said so

An exception written with the change it excuses let an own version of a known tool pass twice (the records of D-061 and of the browser's driver), though both reviewers ask what a tool already does. And the retros come faster than what they proposed can be judged.

- **AC170a** `test`: the spec reviewer's and the general reviewer's briefs say that a tool, a library or a feature of either turned down for a rare case passes only with a person's answer that names the case, dated, in the decision record: without it, it is a high finding, so one the builder rejects stops for the person. A record written with the change is not that answer.
- **AC170b** `test`: both briefs ask what is there only for a case the use does not meet (AGENTS.md, "Who it is for"); each such thing is a finding.
- **AC170c** `test`: the general reviewer's answer names each thing the change adds of our own for a job a tool, a library or a feature of one does, with that tool and the reason it was not taken, or the word that there is none, whether a decision record says it or not; the report lists them, and an answer without it is not recorded.
- **AC170d** `test`: a retro is due every ten landed builds; a measure that newly crosses its threshold makes one due at once, as now.
- **AC170e** `doc`: AGENTS.md, rule 10, and the epics index say whose answer lets such an exception stand.

- **Design**: none: the loop has no screen.
- **Size**: S
- **Risk**: medium: it changes what two reviewers are asked, and takes no question away.
- **Status**: done
- **Depends on**: ST159
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST171: Loop LVII: saving a change and what changed are tested in walks

The Inbox's browser tests, written as walks, took 52% of the CPU and caught ten planted faults where they had caught seven (ST169). The rest are written so too, asked for on 2026-12-26 where D-058 had held it back. The 98 tests of `tests/tests/web_change.rs`, `tests/tests/web_changed.rs` took 352 of the browser tests' some 1,280 seconds in a CI run of that day. Four stories do this, since no reviewer holds what 376 tests claimed in one reading; each has files of its own, so none waits for another. What all four ask is said here once.

- **AC171a** `check`: the browser tests of these files are walks, or steps of one, as AGENTS.md's rule 9 has them: at most some twelve steps each, each step named in its failure, each walk with a store and a window of its own, the store a copy of one built once a run where several start alike; what the server alone decides is a row asked of the server. The files keep their names, the rows in them too. Every claim the tests that went held is still held, and none is loosened: a list, in the change the reviewers read, says for each test that went which step or row holds what it held (AC171d says where).
- **AC171b** `check`: for each file, the CPU of the new tests is set against the old, its browser's processes counted, held to the same four cores, in turns, three times each. A file whose new tests take more than 75% keeps its old ones.
- **AC171c** `check`: for each file, five faults planted one at a time in the app, of the kinds its tests are there for, are each caught by the new tests. The new tests pass five times of five.
- **AC171d** `check`: the story's own section here says, under a line `Found:`, for each file, the CPU, the faults the new tests caught and the old ones missed, and whether it kept its old tests and why; and it holds the list of AC171a too, which the squash of the story's commits would lose. The story changes test files and this epic alone, as the loop asks of a change to the tests alone.

Found: both files are written as walks and rows asked of the server. `tests/tests/web_change.rs` holds 32 tests where it held 56, 16 of them walks of at most 11 steps; `tests/tests/web_changed.rs` 24 where it held 42, 9 of them walks of at most 11. Neither keeps its old tests: both are under the 75%.

| File | CPU, old, three runs | CPU, new, three runs | New of old | Instructions, new of old |
|---|---|---|---|---|
| `tests/tests/web_change.rs` | 179, 159, 202 s | 116, 92, 95 s | 56% | 58% |
| `tests/tests/web_changed.rs` | 78, 73, 74 s | 41, 42, 42 s | 55% | 51% |

Each run is the whole of `scripts/dev test` for the file, compiled before, its browser's processes counted, on the same four cores in turns, beside other builds; the instructions are those run outside the kernel, counted since the seconds move with the machine's load. The new tests passed five runs of five.

The faults, planted one at a time, all ten caught by the new tests and seven by the old:

| File | The fault | New | Old |
|---|---|---|---|
| `web_change` | the line at the foot stays for three pages, not two | caught | caught |
| `web_change` | a second click while a change is on its way asks for it again | caught | missed |
| `web_change` | the days offered start from a date that is today, too | caught | caught |
| `web_change` | Ctrl+Z undoes while something is typed | caught | caught |
| `web_change` | the line at the foot takes no room, so it covers the page | caught | missed |
| `web_changed` | going back in the window does not note the page left as seen | caught | caught |
| `web_changed` | `verified` is news | caught | caught |
| `web_changed` | a page left keeps its marks | caught | caught |
| `web_changed` | the line that says what changed has no room at the page's end | caught | missed |
| `web_changed` | a row does not say how many more words it has | caught | caught |

The new tests first missed two, and were mended: the second click was looked for in the commits, where the server's own refusal hides it, and is counted now by what was asked; and a commit just before a page was left had it read again, which hid the marks it kept. The fault of the room was first planted as 32 px of it, which covers nothing, and passed both; it is planted as none.

A run of CI failed in the old `ac146d_the_list_says_when_the_latest_first_and_what_is_not_committed_before_all`, a page's row lacking one of its two changes for good. By the code, not made to happen again, the fault is the app's: a commit made by another while a screen is drawn can fall between the listing of the index and the asking which files differ from it (`reads_what_is_clean`, `crates/pinax-git/src/staged.rs`), and the page's new text is then kept as that of the version it had. The claim is asked of the server now, with no screen drawn beside its commits. The app is as it was.

What holds what each test of `tests/tests/web_change.rs` that went held, a test named by the start of its name, a step or a row by its own in quotes:

| The test that went | What holds it now |
|---|---|
| `ac143a_the_status_the_date_and_the_focus_under_a_title_are_what_changes_them` | `ac143a_the_status_the_date_and_the_focus_under_a_title_are_what_changes_them`, a step for each page: "active work with a date to come", "an initiative not started, in focus, with no date", "blocked work that is late", "a goal has no focus", "an area offers none", "a resource offers none"; no complaint of the browser: every step |
| `ac143a_a_row_of_work_has_a_menu_shown_on_hover_or_focus_whose_place_is_always_kept` | `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: the menus on the day "on the day each row of work has its menu, and an area and a task none"; on the lists "the list of goals has it", "the list of areas has none", "the list of projects has it, and work long quiet can be set aside there too"; hover, focus and the place kept "it is shown on hover or focus, in a place always kept" and "it is shown there on hover or focus too" |
| `ac143a_a_row_s_menu_moves_the_date_the_focus_and_what_blocks_it` | `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "the date is moved from it"; blocked, active, focus given and taken, a first date "what blocks work, its focus and a first date are changed from it" |
| `ac143a_the_date_s_dialog_offers_days_from_the_date_it_has_or_from_today_and_any_other` | `ac143a_the_status_the_date_and_the_focus_under_a_title_are_what_changes_them`: the days offered, in order, the day held and nothing to save "active work with a date to come" (31 January), "work due today", "blocked work that is late", "a goal has no focus" (no date), "work due next December"; `ac143a_ac143b_the_date_the_status_and_the_focus_are_changed_by_mouse_and_what_a_page_says_already_changes_nothing`: "a day offered is the date, and its dialog is shut", "another day is, and none takes it away", "a day half written is not saved", "a day of another year is said with it" (four commits) |
| `ac143b_a_change_writes_what_pinax_set_does_and_commits_it_under_the_message_pinax_commit_makes` | `ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second`: rows "active" (and the day it started), "blocked", "not started", "in focus", "out of focus", "a date", "no date", each beside a twin changed by the command line; the clicks and the words `ac143a_ac143b_the_date_the_status_and_the_focus_are_changed_by_mouse_and_what_a_page_says_already_changes_nothing`: "each status is chosen from the menu, and the focus given and taken", "another day is, and none takes it away" |
| `ac143b_a_change_to_what_the_page_says_already_writes_nothing_and_says_nothing` | `ac143b_a_change_to_what_a_page_says_already_writes_nothing`: "what it says already", for pages idea, planned and active; the silence, the request and the one commit of what follows `ac143a_ac143b_the_date_the_status_and_the_focus_are_changed_by_mouse_and_what_a_page_says_already_changes_nothing`: "the status and the date it has already write nothing and say nothing" |
| `ac143c_the_commit_holds_the_change_alone_and_what_others_wrote_or_staged_stays_theirs` | `ac143c_ac143f_ac144e_the_commit_and_its_undo_hold_the_change_alone_and_what_others_wrote_or_staged_stays_theirs`: from "git diff shows the agent's text and nothing else" to "the page is committed encrypted" |
| `ac143c_the_fact_changed_is_the_same_in_the_commit_and_in_the_file_whatever_each_held` | `ac143c_ac143f_ac144e_the_commit_and_its_undo_hold_the_change_alone_and_what_others_wrote_or_staged_stays_theirs`: "the commit" and "the file", whatever each held; "the fact changed is the same in both" |
| `ac143c_a_page_another_session_staged_or_nobody_ever_saved_is_not_changed` | `ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do`: rows "a session staged the page", "the page was never saved", "a session staged a page not saved before"; the red line `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "a page another session staged is not changed", "nor one nobody ever saved, said where a narrow window shows it below the page's end", "another page is, beside them" |
| `ac143d_a_change_is_made_against_what_the_screen_shows` | `ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do`: rows "the date shown is another by now", "the status shown is another by now", "it is in focus by now"; `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "a date is moved from the one the screen showed, or not at all", "a status, a focus and a step too"; what others changed elsewhere stops nothing `ac143d_ac143g_ac144e_an_unrelated_edit_stops_nothing_and_an_undo_that_waits_can_be_asked_again`: its first lines (SAIL) |
| `ac143e_a_green_line_at_the_foot_names_the_change_and_leaves_by_its_cross_the_next_change_or_the_second_page` | `ac143b_ac143e_a_green_line_at_the_foot_names_the_change_and_ctrl_z_undoes_it_but_not_while_something_is_typed`: "a green line at the foot of the window names the change", "the next change takes its place", "its cross takes it away", "it stays on the first page opened after it", "it leaves on the second, and takes its undo with it" |
| `ac143b_a_change_is_pushed_as_any_commit_is_and_its_line_and_what_others_changed_do_not_cover_each_other` | `ac143b_ac143e_a_green_line_at_the_foot_names_the_change_and_ctrl_z_undoes_it_but_not_while_something_is_typed`: "a change is pushed, and what others changed meanwhile and its line do not cover each other" |
| `ac162f_what_the_push_of_a_change_refuses_is_said_where_the_app_runs_with_the_way_back` | `ac162f_what_the_push_of_a_change_refuses_is_said_where_the_app_runs_with_the_way_back`, as it was |
| `ac156f_a_task_changed_in_the_app_that_was_not_sent_says_so_where_the_app_runs` | `ac156f_a_task_changed_in_the_app_that_was_not_sent_says_so_where_the_app_runs`, as it was |
| `ac143e_ctrl_z_is_undo_but_not_while_something_is_typed` | `ac143b_ac143e_a_green_line_at_the_foot_names_the_change_and_ctrl_z_undoes_it_but_not_while_something_is_typed`: "Ctrl and Z undoes the change, once", "nor while something is typed", "its button undoes it on another page" |
| `ac143e_ctrl_z_belongs_to_the_session_that_has_the_keys` | `ac143e_ctrl_z_belongs_to_the_session_that_has_the_keys`: "the line of a change covers no row of the session's", "with the keys its own, Ctrl and Z is the session's, and undoes nothing" |
| `ac143f_undo_is_a_second_commit_that_puts_back_what_the_change_replaced_and_nothing_else` | `ac143c_ac143f_ac144e_the_commit_and_its_undo_hold_the_change_alone_and_what_others_wrote_or_staged_stays_theirs`: "a date" (two commits, "in the commit what was committed", "in the file what the file had", the other page as it was, the message); the screen after an undo `ac143b_ac143e_a_green_line_at_the_foot_names_the_change_and_ctrl_z_undoes_it_but_not_while_something_is_typed`: "Ctrl and Z undoes the change, once"; `ac144c_ac144d_a_goal_and_an_initiative_are_finished_and_set_aside_and_closed_work_is_opened_again`: "finished work offers but to be opened again, and is" |
| `ac143f_undo_takes_back_what_the_change_stamped_and_leaves_what_was_committed_since` | `ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second`: row "active", "undone"; `ac143c_ac143f_ac144e_the_commit_and_its_undo_hold_the_change_alone_and_what_others_wrote_or_staged_stays_theirs`: "the status, and what it stamped", "what was committed since stays" |
| `ac143f_undo_refuses_when_what_it_would_put_back_changed_since_and_updated_alone_never_refuses_it` | `ac143f_ac144e_undo_is_refused_whole_when_what_it_put_there_changed_since_and_updated_alone_never_refuses_it`: row "the date", and "the day it was updated, alone"; the red line with no Undo `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "an undo of what changed since is refused, and is offered no more" |
| `ac143a_a_review_or_evidence_that_is_a_project_too_is_changed_neither_on_its_page_nor_by_asking` | `ac143a_ac143h_ac144b_ac144c_ac144d_no_kind_of_change_is_made_or_offered_on_a_page_that_is_no_open_work`: both pages among NO_WORK (404 to each kind of change), and "offers no change" |
| `ac143g_when_nothing_can_be_written_all_is_as_it_was_and_a_red_line_says_what_to_do` | `ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do`: rows "another program holds the index", "the page is not valid", "the gate refuses", each with its remedy and "no lock is left behind"; the red line `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`, `ac143k_ac144f_ac145e_the_menus_the_dialogs_and_the_lines_are_read_in_dark_at_760_pixels`: "a green line and a red one" |
| `ac143g_an_undo_of_a_page_another_session_staged_since_leaves_all_as_it_was_and_can_be_asked_again` | `ac143d_ac143g_ac144e_an_unrelated_edit_stops_nothing_and_an_undo_that_waits_can_be_asked_again`: "a session staged the page since", "the page, saved"; `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "one that must wait can be asked again" |
| `ac143g_a_store_locked_meanwhile_takes_no_change_and_says_how_to_unlock_it` | `ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do`: row "the store is locked"; `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "a store locked meanwhile takes no change, names nothing and says how to unlock it" |
| `ac143g_after_a_lock_that_took_a_dialog_away_a_change_on_its_way_says_so_again` | `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "after a lock took a dialog away, a change on its way says so again" |
| `ac143g_a_change_on_its_way_says_so_after_300_ms_no_sooner_and_a_second_click_makes_none` | `ac143g_a_change_on_its_way_says_so_after_300_ms_no_sooner_and_a_second_click_makes_none`: "nothing is said for 299 ms, and then that it is saving", "a second click meanwhile makes no change" |
| `ac143h_ac144b_ac144c_ac144d_no_kind_of_change_is_made_to_a_page_that_is_no_open_work` | `ac143a_ac143h_ac144b_ac144c_ac144d_no_kind_of_change_is_made_or_offered_on_a_page_that_is_no_open_work`: each change over NO_WORK, and the page of work that takes one |
| `ac143h_a_change_needs_the_token_and_the_app_s_own_origin_and_names_a_page_of_work` | `ac143h_ac145d_a_change_a_finishing_and_their_undoing_need_the_token_and_the_app_s_own_origin`: a change, and its undo, "with no token" and each header of elsewhere, then let in; `ac143a_ac143h_ac144b_ac144c_ac144d_no_kind_of_change_is_made_or_offered_on_a_page_that_is_no_open_work`: a date over NO_WORK, the sensitive page "offers no change", "a page that became sensitive" |
| `ac143k_every_change_and_its_undo_are_made_by_keyboard_alone` | `ac143k_ac144f_every_change_and_its_undo_are_made_by_keyboard_alone`: "the status", "the date, typed, after which the focus is on the page", "the focus, and its undo", "a row's menu, whose dialog gives the focus back to it" |
| `ac143k_ac144f_ac145e_no_wcag_violation_in_light_wide_or_in_dark_narrow_with_the_menus_the_dialogs_and_the_lines_open` | dark at 760 px `ac143k_ac144f_ac145e_the_menus_the_dialogs_and_the_lines_are_read_in_dark_at_760_pixels`: "the day", "a row's menu", "the dialog of its date", "the dialog of its step", "a page's band, and its status", "a green line and a red one", "the status of finished work"; light at 1440 px `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "on the day each row of work has its menu, and an area and a task none", "the step is done from it, in a dialog that strikes it through", "the date is moved from it"; `ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole`: "work with a step can have it done, and work with none have one set", "closed work and an area have no band", "a step done and the next are said, and the history has it", "the whole is finished from its status, and leaves the day and the side bar until it is undone"; `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "a page another session staged is not changed" |
| `ac144a_the_band_and_a_row_s_menu_open_one_dialog_for_the_step_done_and_the_one_that_comes_next` | `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "on the day each row of work has its menu, and an area and a task none", "the step is done from it, in a dialog that strikes it through"; `ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole`: "work with a step can have it done, and work with none have one set", "with no step before and none written there is nothing to save, nor to finish by it", "what is pasted from a table is one line, and the band has a step", "closed work and an area have no band" |
| `ac144b_a_step_done_and_the_next_are_one_commit_as_pinax_set_and_commit_log_write_them` | `ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole` (all but the last) and `ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second` (the last): rows "a step and the next", "a step to be done again", "a step and none next", "a first step", each beside its twin with a line of the log nobody committed; `ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole`: "a step done and the next are said, and the history has it", "a step may be done again", "a step done with none next says no more than that, and a first one is set" |
| `ac144b_the_line_of_the_text_that_says_the_next_step_changes_with_it_and_one_that_says_another_stays` | `ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole` (the first two below) and `ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second` ("a first step"): rows "a step and the next", "a step and none next", "a first step" (what each holds, and "undone"); `ac144b_ac144e_the_text_s_line_that_says_another_step_stays_and_an_undo_leaves_the_entries_of_others`: "in the file, the agent's", "in the commit, the step's", "in the file what the file had", "a new page says how to fill it" |
| `ac144b_what_stops_an_entry_leaves_the_page_and_the_log_as_they_were` | `ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do`: rows "a session staged the log" (a step, the whole finished, set aside, and "a change with no entry needs no log"), "the step shown is another by now" (a step and the last one); `ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked`: "a status, a focus and a step too" |
| `ac144c_the_whole_of_it_is_finished_from_the_dialog_a_row_s_menu_or_the_status` | `ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole`: rows "finished", "finished with its last step"; from the status `ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole`: "the whole is finished from its status, and leaves the day and the side bar until it is undone"; from the dialog `ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole`: "it is finished with its last step from the dialog, whose field is not kept"; from a row `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "all of it is done from it, and it leaves the day and the side bar until it is undone" |
| `ac144c_a_goal_and_an_initiative_are_stepped_finished_and_set_aside_as_a_project_is` | `ac144c_ac144d_a_goal_and_an_initiative_are_stepped_finished_and_set_aside_with_an_entry_each`: rows "a goal's step", "a goal finished", "a goal finished with its last step", "a goal set aside", "an initiative's step", "an initiative finished with its last step", "an initiative set aside"; `ac144c_ac144d_a_goal_and_an_initiative_are_finished_and_set_aside_and_closed_work_is_opened_again`: "an initiative's step is done, and the whole finished and undone", "it is set aside from its status", "a goal's step is done, and the whole finished and undone", "the goal is set aside from its status"; a goal from its row `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "all of it is done from it, and it leaves the day and the side bar until it is undone" |
| `ac144d_work_is_set_aside_from_its_status_or_when_quiet_from_its_row` | `ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole`: row "set aside"; `ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it`: "on the day each row of work has its menu, and an area and a task none", "the list of projects has it, and work long quiet can be set aside there too", "work long quiet is set aside from it, where it stays, and leaves the day"; from the status `ac144c_ac144d_a_goal_and_an_initiative_are_finished_and_set_aside_and_closed_work_is_opened_again`: "it is set aside from its status", "the goal is set aside from its status" (the log, the latest first) |
| `ac144d_finished_work_and_work_set_aside_is_opened_again_from_its_status` | `ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second`: rows "finished work opened again", "a goal set aside opened again, not started" (no entry, one page touched, "undone"); `ac144c_ac144d_a_goal_and_an_initiative_are_finished_and_set_aside_and_closed_work_is_opened_again`: "finished work offers but to be opened again, and is", "so does a goal set aside, and is not started then" |
| `ac144e_undo_takes_back_the_fields_and_the_entry_together_and_leaves_none_of_its_own` | `ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole`: rows "a step and none next", "finished with its last step", "set aside", each "undone" by a second commit of the page and the log; an entry of another `ac144b_ac144e_the_text_s_line_that_says_another_step_stays_and_an_undo_leaves_the_entries_of_others`: "a step, once another logged" |
| `ac143f_ac144e_undo_is_refused_whole_when_what_it_stamped_its_step_or_its_entry_changed_since` | `ac143f_ac144e_undo_is_refused_whole_when_what_it_put_there_changed_since_and_updated_alone_never_refuses_it`: rows "the step", "the entry", "the entry, taken out", "the day it finished", "the day it started", "the status", "the focus", "the status it was set aside with", "the status it was opened again with" |
| `ac144e_undo_waits_for_a_session_that_staged_the_log` | `ac143d_ac143g_ac144e_an_unrelated_edit_stops_nothing_and_an_undo_that_waits_can_be_asked_again`: "the log is staged", "the log, saved" |
| `ac144f_a_step_is_done_and_undone_and_the_whole_finished_by_keyboard_alone` | `ac143k_ac144f_every_change_and_its_undo_are_made_by_keyboard_alone`: "the step, left once and done, from a row's menu, and its undo", "the whole finished from the band, and opened again" |
| `ac145a_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow` | `ac145a_ac145b_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow`: "each task has a tick at its row's end, always shown, and work none", "one sent leaves with a green line at the foot, and the next moves up unmarked", "one waited for leaves its list", "the last of a list takes the list with it", "the last owed too long leaves the sentence", "an undo puts it back unmarked, and is not undone itself", "what another changed is marked, and that alone" |
| `ac145b_undo_makes_the_task_what_it_was_and_keeps_every_other_change` | `ac145b_undo_makes_the_task_what_it_was_and_keeps_every_other_change`: each key of the task, the others' changes; the green line and no undo of an undo `ac145a_ac145b_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow`: "one sent leaves with a green line at the foot, and the next moves up unmarked", "an undo puts it back unmarked, and is not undone itself"; the other window `ac145b_ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window_and_a_task_follows_in_each`: "another window has the task gone with its next load, and back once it is undone" |
| `ac145b_undo_takes_back_only_the_finishing_this_run_made` | `ac145b_undo_takes_back_only_the_finishing_this_run_made_after_a_rebase_on_another_machine_s_tasks_too`: "is open already", "changed since it was finished" |
| `ac145b_undo_takes_a_finishing_back_after_the_tasks_were_rebased_on_another_machine_s` | `ac145b_undo_takes_back_only_the_finishing_this_run_made_after_a_rebase_on_another_machine_s_tasks_too`: "rebased on another machine's" |
| `ac145c_what_stops_a_finishing_is_said_as_pinax_task_says_it_and_the_rows_say_what_the_tasks_do` | `ac145c_what_stops_a_finishing_is_said_as_pinax_task_says_it_and_leaves_the_task_as_it_was`: "a commit that cannot be signed", "a file that cannot be read", "a task that is gone"; the red line and the row `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "a finishing that could not be kept says why, and its row stays"; the row of one gone `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "one finished elsewhere, or gone, leaves with no line" |
| `ac145c_a_click_that_comes_after_the_task_left_changes_nothing_and_says_so_only_when_it_is_gone` | `ac145c_what_stops_a_finishing_is_said_as_pinax_task_says_it_and_leaves_the_task_as_it_was`: "it is finished already", "a task that is gone" |
| `ac145c_with_tasks_off_the_red_line_says_so_and_no_task_is_shown` | `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "with tasks off the red line says so, and no task is shown" |
| `ac145c_a_task_finished_elsewhere_leaves_with_no_red_line_and_a_second_click_changes_nothing_more` | `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "one finished elsewhere, or gone, leaves with no line", "a task is asked for once however often it is clicked while it is on its way", "the second press of a double click does nothing to the row that moved up" |
| `ac145c_a_store_locked_meanwhile_finishes_no_task_and_says_how_to_unlock_it` | `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "a store locked meanwhile finishes none, names none and says how to unlock it" |
| `ac145c_an_undo_that_could_not_be_kept_says_why_and_can_be_asked_again` | `ac145c_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red`: "an undo that could not be kept says why, and can be asked again" |
| `ac145d_a_task_is_finished_and_undone_with_the_token_and_from_the_app_s_own_origin_alone` | `ac143h_ac145d_a_change_a_finishing_and_their_undoing_need_the_token_and_the_app_s_own_origin`: the finishing and its undoing, "with no token" and each header of elsewhere, then let in; "the tasks' branch is sent, and nothing else"; the page that came during the push is told of (is_told_of) |
| `ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading` | `ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading`: "to the next row, and undone, to its own", "from the last task to the one before, and then to the work after it", "to the day's heading once its list is gone", "on a person's page the same, and to the heading of the list" |
| `ac145e_a_row_with_no_button_is_no_next_row` | `ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading`: "a row with no button is no next row" |
| `ac161a_after_a_change_its_window_asks_once_for_the_page_and_once_for_the_side_bar` | `ac161a_after_a_change_its_window_asks_once_for_the_page_and_once_for_the_side_bar`: "of a task", "of a page's status", "of a page's step", "of a meeting's topics", "of the Inbox" |
| `ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window` | `ac145b_ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window_and_a_task_follows_in_each`: "while a change is committed", "while its page is asked for again", "while an undo is committed", "while a capture is", "while a task is" |

And of `tests/tests/web_changed.rs`:

| The test that went | What holds it now |
|---|---|
| `ac146a_a_page_is_seen_once_another_screen_is_opened_in_the_window_that_showed_it` | walk `ac146a_ac146d_ac146f_a_page_is_seen_once_it_is_left…`: "a page is seen once another screen is opened from it", "and once the window goes back", "of two pages each as it is left, for a page and for a list"; that another run counts none: walk `ac146i_two_windows…`, its check "a run that ends keeps what was seen" |
| `ac146a_a_reload_an_address_typed_and_a_window_closed_leave_it_unseen` | the same walk: "a reload, an address typed and a window closed leave it unseen", its row then in "the list draws each with its icon, its words and when" |
| `ac146a_a_version_shown_is_forgotten_when_the_store_is_locked_though_no_window_asks` | kept as it was |
| `ac146a_a_store_locked_while_a_page_is_open_leaves_it_unseen` | walk `ac146a_a_store_locked_or_lost…`: "a page with news is open", "the store is locked, another screen is opened, and nothing is counted", "unlocked, it is news still" |
| `ac146a_a_store_lost_while_a_page_is_open_leaves_it_unseen` | the same walk: "and so it is once the store is lost and found while it is open" |
| `ac146a_on_the_first_run_every_page_counts_as_seen_as_it_is` | `ac146a_ac146c_what_was_there_on_the_first_run…`: "on the first run every page counts as seen as it is" and "there on the first run, in no commit, and changed since"; that the list then says nothing is new: walk `ac146a_ac146d_ac146f…`, "marked all as seen, what landed since the list was drawn stays new" |
| `ac146b_what_is_news_and_its_words` | `ac146b_ac146d_each_thing_that_changed…`: the 16 rows of `PLANNER`, named by what is replaced, and the two of the history, named by its lines |
| `ac146b_a_date_given_and_a_focus_taken_away_say_so_and_a_page_never_seen_says_that_alone` | the same table: the two rows of `GIVEN`, and "a page never seen" |
| `ac146b_work_taken_up_again_and_a_first_next_step_say_so` | the same table: the two rows of `WAITING` |
| `ac146b_they_come_in_order_and_past_three_say_how_many_more` | same name, asked of the server: "the history before the other fields", "a section before both", "the sections as they stand", "the step, the focus and the introduction before them", "the status and the date before all"; drawn, with how many more: walk `ac146b_ac146l…`, "by its keys the list is opened" |
| `ac146c_dates_kept_by_pinax_whitespace_a_generated_region_and_a_line_put_in_the_archive_are_no_news` | `ac146a_ac146c_what_was_there_on_the_first_run…`: its eight rows, named by what is replaced, and "a line put in the archive" |
| `ac146c_a_page_moved_keeps_what_was_seen_of_it_and_a_link_that_followed_it_is_no_news` | same name, asked of the server: "a link to another page", "and back", "moved, and the link that followed it", "another page", "the page moved, changed since", "a page removed" |
| `ac162d_a_page_moved_and_rewritten_in_one_commit_reads_as_a_new_page` | `ac146c_ac162d_a_page_moved_then_rewritten…`: "in one commit" |
| `ac146c_a_page_moved_and_then_rewritten_keeps_what_was_seen_of_it` | the same: "moved first" |
| `ac162d_what_was_read_before_it_was_committed_is_news_again_once_the_page_is_rewritten` | `ac162d_what_was_read_before_it_was_committed…told_from_what_git_had`, asked of the server: "read", "committed as it was read", "rewritten", and what its page is told from; that a page read in the window is off the list: walk `ac146a_ac146d_ac146f…`, "a page opened from the list is off it once the window is back" |
| `ac146d_a_commit_alone_changes_when_on_a_list_that_is_open` | walk `ac146a_ac146d_ac146f…`: "a commit alone changes when, on the list that is open" |
| `ac146d_the_list_says_when_the_latest_first_and_what_is_not_committed_before_all` | `ac146d_ac146f_the_latest_is_first…`: its last answer, the five rows in order; the entries of the side bar: walk `ac146a_ac146d_ac146f…`, "the day, with nothing new"; the way there by its counted entry, and the icons: "the list draws each with its icon, its words and when"; a page opened and left: "a page opened from the list is off it once the window is back" |
| `ac146e_a_review_and_an_evidence_page_say_no_more_than_that_they_changed` | same name, asked of the server: "a review", then the seven rows together, and that the list, the side bar and the changes hold no word of them |
| `ac146e_a_person_s_row_says_nothing_of_a_review_and_no_words_of_a_line_of_the_history` | `ac146e_a_line_of_the_history_that_links_to_a_review_is_told_nowhere…`: "a review planned, and lines that link to it and to evidence", the two pages with nothing marked, "a line that names no review" |
| `ac146e_a_line_that_links_to_a_review_torn_or_no_longer_tagged_is_told_nowhere` | the same: "one review torn, one no longer tagged", and the two pages with nothing marked |
| `ac146f_what_was_worked_on_in_two_weeks_and_has_no_news_is_folded_away_with_its_date` | which pages, with which dates and what the list says of them: `ac146d_ac146f_the_latest_is_first…`, "worked on in two weeks, with no news, no review and no evidence, by no commit of Pinax's own"; that it is folded, and opens: walk `ac146a_ac146d_ac146f…`, "what was worked on lately is folded away, with its date" |
| `ac146f_marked_all_as_seen_what_landed_since_the_list_was_drawn_stays_new` | walk `ac146a_ac146d_ac146f…`: "marked all as seen, what landed since the list was drawn stays new" |
| `ac146g_an_open_page_marks_what_is_new_against_the_version_seen_until_it_is_left` | walk of the same name: "each block that changed is marked, and the line at the foot names where", "what a block said before opens in its place", "the line goes to the first", "what changes while it is open is marked too", "its cross hides the line alone", "left and opened again it has no mark" |
| `ac146g_what_was_taken_away_since_it_was_seen_is_said_and_opens_in_its_place` | the same walk: "what was taken away is said, and opens in its place" |
| `ac146g_a_fact_that_is_never_news_is_not_marked_on_an_open_page_and_what_an_agent_changed_stays_marked` | walk `ac146g_ac146h_what_others_changed…`: "a fact that is never news is not marked on an open page", "what the agent changed there stays marked after a step done" |
| `ac146h_a_step_done_and_a_status_chosen_after_an_agent_s_leave_every_other_mark_on_the_page` | the same walk: "a page an agent changed", "a status chosen after the agent's leaves every other mark", "and so does a step done, which is marked beside them" |
| `ac146g_a_person_a_review_and_a_meeting_open_with_what_is_new_marked_too` | the same walk: "a person's page marks what is new", "a review's page marks what is new", "a meeting's page marks what is new" |
| `ac146g_a_section_has_one_name_in_the_list_and_on_the_page_however_its_heading_is_written` | walk `ac146g_an_open_page…`: "a section has one name in the list and on the page, however its heading is written" |
| `ac146g_a_page_never_seen_and_one_with_nothing_new_have_no_mark` | the same walk: "a page never seen has no mark, but what changes while it is open", "a page with nothing that is news has none" |
| `ac146h_a_change_made_in_the_app_its_entry_and_its_undo_are_no_news` | walk `ac146h_ac162d_a_change_made_in_the_app…`: "a date moved from its row on the day", "a step done on its page, with its entry, marks nothing", "nor is its undo news", "what another changes since is, of its own page and of that one" |
| `ac162d_a_change_made_in_the_app_to_a_page_with_news_shows_beside_the_rest_until_the_page_is_left` | the same walk: "a step done from its row on a page with news shows beside the rest", "undone, the rest alone is news", "on its page both are marked", "and left, all of it is seen" |
| `ac146h_what_an_agent_writes_in_a_session_beside_the_page_is_news` | walk of the same name: "a session beside a page", "what its agent writes on the page is marked", "and is news in the list, the page left seen" |
| `ac161d_a_click_asks_for_its_page_first_and_the_page_left_is_still_seen_and_said_to_be` | walk of the same name: "another page is clicked", "the day is clicked", "the list is clicked", "the list left before it was told so does not show it once it is back" |
| `ac162d_what_is_noted_of_a_page_seen_is_one_small_file_with_no_word_of_it_that_is_never_pushed` | kept as it was |
| `ac162d_what_was_read_is_no_news_until_its_text_changes_and_then_all_that_differs_is` | kept as it was |
| `ac146i_two_windows_and_two_runs_lose_nothing_of_each_other_and_a_run_that_ends_keeps_it` | walk `ac146i_two_windows…a_version_lost_marks_nothing`: "two windows of one run and one of another, each on a page of its own", "all three are left at once, and all are seen", and its check "a run that ends keeps what was seen" |
| `ac146i_two_runs_that_note_pages_as_seen_at_once_lose_none` | kept as it was |
| `ac146i_a_version_that_cannot_be_read_any_more_says_so_and_marks_nothing` | walk `ac146i_two_windows…`: "a version that cannot be read any more says so in the list", "and on its page, where nothing is marked", "left, the page is seen" |
| `ac146i_nothing_but_the_web_app_writes_it` | kept as it was |
| `ac162a_each_other_page_with_news_adds_at_most_4_programs_once_and_none_of_pinax_s_own` | kept as it was |
| `ac146l_both_screens_read_in_light_wide_and_in_dark_at_760_pixels` | walk `ac146b_ac146l…`: "the keyboard comes to what marks all…" (the list, light), "what a block said before is opened by a key" (the page, light), "the list, dark and narrow", "a page marked, dark and narrow" |
| `ac146l_the_list_a_page_and_its_line_are_used_by_keyboard_alone` | the same walk: its first five steps, each action by a key |

- **Design**: none: no screen changes.
- **Size**: M: 98 tests in 2 files, one purpose; what a reviewer holds is the list of what went and what holds it now.
- **Risk**: medium: a claim lost in the rewriting would leave a fault of the app unseen; no behaviour a person meets is to change.
- **Status**: done
- **Depends on**: ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_change.rs tests/tests/asks_change.rs tests/tests/web_changed.rs tests/tests/asks_changed.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST172: Loop LVIII: the pages, the people and the lists are tested in walks

The Inbox's browser tests, written as walks, took 52% of the CPU and caught ten planted faults where they had caught seven (ST169). The rest are written so too, asked for on 2026-12-26 where D-058 had held it back. The 88 tests of `tests/tests/web_page.rs`, `tests/tests/web_person.rs`, `tests/tests/web_lists.rs` took 304 of the browser tests' some 1,280 seconds in a CI run of that day. It is one of the four stories ST171 tells of, which says what they ask.

- **AC172a** `check`: what ST171 asks in AC171a, AC171b, AC171c and AC171d holds for these files.

- **Design**: none: no screen changes.
- **Size**: M: 88 tests in 3 files, one purpose; what a reviewer holds is the list of what went and what holds it now.
- **Risk**: medium: a claim lost in the rewriting would leave a fault of the app unseen; no behaviour a person meets is to change.
- **Status**: done
- **Depends on**: ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_page.rs tests/tests/asks_page.rs tests/tests/web_person.rs tests/tests/asks_person.rs tests/tests/web_lists.rs tests/tests/asks_lists.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

Found:

All three files are walks and rows now, and none kept its old tests: none takes more than 75% of their CPU. Old and new were run in turns, three times each, on 2026-12-26, each file held to four cores of its own (8 to 19, the three at once), beside other builds (a load of 60 to 99 on 24 cores). CPU seconds, the browser's processes among them:

| File | Tests, old and new | Old | New | New against old, by medians |
|---|---|---|---|---|
| `tests/tests/web_page.rs` | 35, 21 | 227.2, 176.0, 195.9 | 131.4, 125.3, 115.3 | 64% |
| `tests/tests/web_person.rs` | 27, 20 | 126.3, 123.2, 118.8 | 54.5, 61.8, 29.1 | 44% |
| `tests/tests/web_lists.rs` | 26, 11 | 129.3, 97.8, 145.7 | 67.0, 76.9, 76.8 | 59% |

`web_page.rs` holds in both the three tests that count the programs the app starts, which use no browser and stay as they were (two of the three are in `asks_page.rs` since ST218). The new tests passed five times of five.

Five faults were planted in each file's part of the app, one at a time, chosen before the new tests were read. The new tests caught all fifteen, and so did the old: none was missed by the old ones alone.

- `web_page.rs`: "Show n more" shows nothing; a decision no longer in force is not struck; the bar does not follow the scrolling; the work under a page is in no order; Back goes to the top of the page left.
- `web_person.rs`: a promise owed too long is not red; the meetings held stand oldest first; the evidence is still open after Back; a review with no page does not say so; of two regular 1:1s neither is named.
- `web_lists.rs`: narrowing minds accents; what is folded is not remembered; the rows of a list are in no order; the side bar counts what is finished; the side bar over the page stays open once a list is chosen.

The last fault of `web_page.rs` was first planted where the app reads the place a page was left at from the browser's history, which it does only when Back follows a reload. Neither the old tests nor the new saw it there: Back after a reload to a page left lower down is tested by neither.

A store made of a few files written, with no commit, is written again by each test: a copy of it would write the same files. Those with commits that several tests start from are built once a run.

What holds each test that went from `tests/tests/web_page.rs`:

- `ac121a_a_page_s_body_is_rendered_at_its_store_path`: walk `ac121a_ac138h_a_body_is_drawn_as_markdown_says_…`, "a page's body at its store path, the same once loaded again" (address, heading, tab, every mark of markdown, ticks, the title once, again after a reload) and "a page with no fields" (heading, tab, no field, its section).
- `ac121a_a_page_kept_with_a_meeting_that_is_none_shows_its_kind_s_fields`: rows `ac121a_ac138g_ac138h_each_kind_s_fields_…`, `plan.md`: all seven fields in order; that such fields are drawn: walk `ac121b_ac138g_beside_a_page_…`, "a page of a meeting: its fields, …" (all eight of another page of a meeting).
- `ac138h_a_wikilink_goes_to_its_page_or_its_file_…`: walk `ac121a_ac138h_a_body_is_drawn_…`, "a wikilink goes to its page or its file, and an unresolved one nowhere" (every link, the unresolved words, the source field, table, code), "to a file that is no page, the same once loaded again" (address, heading, tab, nothing beside it), "from it to a page, and back", "to the log"; the child's page above it: the row at that walk's end.
- `ac121a_what_a_body_holds_is_shown_as_text_and_never_run`: the same walk, "what a body holds is shown as text and never run" and "a quote as deep as anyone writes, and deeper".
- `ac121b_beside_a_page_of_a_meeting_are_the_pages_that_link_to_it_…`: walk `ac121b_ac138g_beside_a_page_…`, "a page of a meeting: its fields, and the pages that link to it, those above it and its log" (the three lists whole, the first against `pinax links`, the last against `pinax log`) and "each of them is gone to".
- `ac121c_a_sensitive_page_is_read_like_any_other_…`: walk `ac121c_ac121e_a_sensitive_page_…`: "from the day to a meeting", "to all of its meetings, the same once loaded again", "to a page that names it, and back by its link", "to a review and to evidence", "the browser keeps the neutral id of each, and no title" (all eleven entries), "a meeting whose series cannot be read keeps its neutral id".
- `ac121d_a_path_that_names_no_markdown_file_answers_404_…`: walk of the same name: "without the token nothing of a page is told", "nor that there is none" (told alike), "a link out of the store is no page", "nor is a file that is none" (each: its words, a 404, no secret); all eleven paths as rows (404 of the page's answer, the document's own status, no secret in either).
- `ac121e_a_pick_opens_its_page_and_back_returns_to_the_day_where_it_was`: walk of the same name, "a pick opened by the keyboard, and back where it was", "one of a list opened whole, through the day again, and back to the list as it was", "and opened again by its link".
- `ac121e_a_milestone_and_a_meeting_open_the_page_they_are_on_and_a_task_none`: walk `ac121c_ac121e_a_sensitive_page_…`, "a milestone and a meeting of the day name the page they are on, and a task none" and "a milestone of the day opens the page it is on".
- `ac121d_a_page_of_a_locked_store_is_the_locked_page_and_the_unlock_shows_it`: walk of the same name: "the locked page in place of the day", "the locked page in place of a page, and no answer holds it", "the page once the store is unlocked".
- `ac138a_above_the_title_are_the_pages_above_it_and_under_it_what_to_know_of_it`: rows `ac138a_what_to_know_of_each_page_…`, all fourteen pages (title, the pages above it in order, facts in order, the icon's name, whether the focus is offered); drawn: walk `ac138a_ac138c_a_sheet_…`, "a project in focus with a due date, under three pages", "to one of the pages above it: blocked, with no focus to give" (gone to by its link), "a late one that can be put in focus, with no next step", "a finished one, which has none", "a page that is no work, and a file that is no page" (each: heading, pages above, facts, one icon).
- `ac138b_a_bar_goes_to_each_section_and_marks_the_one_being_read`: walk `ac138b_ac138i_a_bar_…`: "a name for each section, the first being read", "each is gone to on the page itself", "what is scrolled to is marked", "the history is a section of the bar", "one section needs no bar".
- `ac138c_a_sheet_holds_the_next_step_the_summary_and_the_sections_that_hold_something`: order, headings, bar and empty sections: walk `ac138a_ac138c_a_sheet_…`, "the next step, the summary, the text and the sections that hold something, in this order"; the five summaries and the eight kinds' next steps: rows `ac138c_a_summary_the_text_says_is_said_once_…`; none set, and none at all, drawn: that walk's "a late one…" and "a finished one…".
- `ac138d_milestones_are_a_line_of_steps_with_the_next_one_marked`: walk `ac138d_ac138e_milestones_decisions_…`, "milestones are a line of steps with the next one marked and their dates at the right" and "twelve steps, then the rest".
- `ac138d_decisions_stand_newest_first_and_what_was_struck_after_them`: the same walk, "decisions stand newest first, and what was struck after as many as were before it" and "five decisions, then the rest".
- `ac138d_a_heading_with_an_impossible_date_or_struck_in_part_is_no_struck_decision`: rows `ac138d_ac138e_what_is_not_the_usual_…`, `odd.md`: every decision in order, its words, its day and whether it is struck.
- `ac138d_a_long_list_shows_twelve_items_and_the_date_verified_stands_beside_the_state`: walk `ac138d_ac138e_milestones_decisions_…`, "twelve items of each list, then the rest, and the date it was verified beside the state"; the page with nothing in its state: rows `ac138d_ac138e_what_is_not_the_usual_…`, `none.md`.
- `ac138e_history_has_the_log_lines_newest_first_five_then_the_rest`: the same walk, "the lines of the log, newest first, five then the rest" and "to a page a line of it names".
- `ac138f_a_goal_has_the_open_work_under_it_that_no_other_open_goal_or_initiative_holds`: walk `ac138f_the_work_under_a_goal_and_an_area_…`: "a goal has the open work under it…" (rows, headings, bar, no finished), "a row opens its page, and a project has no such list", "with no milestones the work stands before the sections, eight rows then the rest".
- `ac138f_work_not_started_is_open_work_and_what_is_planned_or_blocked_holds_its_own`: rows `ac138f_which_work_is_under_a_page_…`, `goals/sail.md` and `areas/sea.md`: the block's name and all its rows.
- `ac138f_an_area_has_its_open_work_first_eight_then_the_rest_then_the_finished`: walk `ac138f_the_work_under_a_goal_and_an_area_…`: "an area has its open work first, eight rows then the rest", "then the finished", "to a goal in it", "an area with none has no such list".
- `ac138f_an_area_s_rows_say_what_the_lists_do_and_its_finished_work_shows_alone`: the rows' words: rows `ac138f_which_work_is_under_a_page_…`, `areas/shore.md`; the finished alone: the walk's "finished work shows alone, and says when it was done".
- `ac138g_details_hold_what_the_title_does_not_say_of_each_kind_and_people_whom_a_field_alone_names`: rows `ac121a_ac138g_ac138h_each_kind_s_fields_…`: status and due of the area, the reference, the one set aside and the finished one, and the boat's people.
- `ac138g_beside_the_sheet_are_the_other_fields_the_people_and_the_pages_that_mention_it`: walk `ac121b_ac138g_beside_a_page_…`: "beside a sheet: six of its other fields then the rest, its people, and the pages that mention it", "a person beside it is gone to", "six people and six mentions, then the rest", "a block with nothing is not there".
- `ac138h_a_link_to_a_review_or_evidence_keeps_its_name_and_its_title_is_never_sent`: rows `ac121a_ac138g_ac138h_each_kind_s_fields_…`: the next step, summary, text, history, mentions and source of `route.md`, the page above `below.md`, and no title in seven whole answers; what the page itself asks and is answered, in the browser: walk `ac121b_ac138g_beside_a_page_…`, "beside a sheet: …".
- `ac138h_a_template_s_comment_is_not_shown_and_any_other_is_shown_as_text`: rows `ac138h_a_template_s_comment_is_not_told_…`: the thirteen pages, no comment in the whole answer and none of the empty sections, and the three sections of `kept.md`; a comment drawn as text: walk `ac121a_ac138h_a_body_is_drawn_…`, "what a body holds is shown as text and never run".
- `ac138d_nothing_of_a_page_is_lost_where_its_sections_steps_and_fields_are_not_the_usual_ones`: walk `ac138d_ac138e_milestones_decisions_…`, "nothing is lost where the sections and the steps are not the usual ones" (headings, steps, the item counted nowhere, the due date as written); the same count on the goal above it, and the history and mentions of a page with no fields: rows `ac138d_ac138e_what_is_not_the_usual_…`, `sail.md` and `bare.md`.
- `ac138f_a_row_names_no_review_above_it_and_not_the_page_it_stands_on`: rows `ac121a_ac138g_ac138h_each_kind_s_fields_…`, `goals/sail.md`, and no title of a review in the whole list of projects.
- `ac138b_no_name_in_the_bar_moves_when_another_section_is_read_and_a_long_one_is_cut_short`: walk `ac138b_ac138i_a_bar_…`, "a long name is cut short, and none moves when another is read".
- `ac138i_a_page_reads_in_light_wide_and_in_dark_narrow_where_what_is_beside_it_falls_below`: walks `ac138i_a_page_reads_in_light_wide_…` and `ac138i_a_page_reads_in_dark_narrow_…`: "a page of work, with every block" (and where what is beside it stands), "a goal", "an area", "a page that is no work".
- `ac138i_no_line_of_a_page_or_beside_it_holds_more_than_eighty_characters`: the same two walks (1440 and 1270 px in the first, 760 in the second), "a page of work, with every block", "a goal" and "what mentions a page, its fields and its title hold no long line".
- `ac138i_back_returns_to_a_page_where_it_was_left_with_what_was_opened_of_it`: walk `ac138b_ac138i_a_bar_…`, "back returns to a page where it was left, with what was opened of it".
- Kept as they were, with no browser: `ac162a_a_change_a_page_a_list_and_a_commit_…`, `ac162a_what_a_commit_made_beside_the_app_…`, `ac162b_what_another_program_does_…`.

What holds each test that went from `tests/tests/web_person.rs`:

- **W-person** `ac139a_ac139b_ac139c_ac139e_a_person_s_page_has_what_is_planned_owed_held_and_written_with_them` (9 steps)
- **W-series** `ac139d_ac139g_a_regular_meeting_s_page_is_drawn_left_and_come_back_to_and_a_session_stands_beside_a_person` (4 steps)
- **W-marks** `ac139g_a_change_is_marked_where_it_stands_and_a_meeting_that_makes_room_is_not_told_as_removed` (9 steps)
- **W-reads** `ac139g_ac145e_ac140g_both_pages_and_the_evidence_shown_read_in_light_wide` (5 steps) and `…_in_dark_narrow` (3 steps)
- **W-review** `ac139f_a_review_is_told_beside_a_person_and_their_1_1_by_its_neutral_path_alone` (3 steps)
- **W-dates** `ac140f_performance_has_the_dates_of_the_reviews_and_how_much_was_saved_and_no_word_of_them` (4 steps)
- **W-counted** `ac140f_evidence_is_counted_from_the_last_finished_review_and_is_not_there_when_there_is_none` (3 steps)
- **W-evidence** `ac140g_ac139g_evidence_shown_is_closed_on_the_next_visit_and_a_lock_takes_all_of_both_pages` (7 steps)
- **W-settled** `ac145a_ac145b_a_promise_is_settled_on_the_person_s_page_and_back_on_today_it_is_not_there` (5 steps)
- **R-band** `ac139a_the_band_has_the_first_meeting_planned_with_them_and_how_far_off_it_is`; **R-group** `ac139a_a_group_s_meeting_is_named_and_one_with_them_alone_has_all_its_topics`
- **R-owed** `ac139b_what_each_owes_the_other_is_told_by_age_and_as_too_long_past_the_limit`; **R-limits** `ac139b_the_limit_the_tags_and_the_tasks_there_are_say_what_stands_between_you`
- **R-held** `ac139c_the_last_held_with_them_alone_and_the_groups_they_are_part_of`; **R-two** `ac139c_two_regular_1_1s_are_each_named_and_one_that_ended_leaves_what_was_held`
- **R-often** `ac139d_a_regular_meeting_says_how_often_it_is_and_when_the_next_one_is`
- **R-same** `ac139f_a_person_with_a_review_and_evidence_is_told_as_one_without_but_for_its_dates_and_so_are_their_meetings`; **R-topic** `ac139f_a_topic_or_a_decision_that_names_a_review_or_evidence_is_told_on_its_meeting_s_page_alone`
- **R-next** `ac140f_the_next_review_says_how_far_off_it_is_and_whether_it_has_a_page`

Each test that was, and what holds each of its claims:

- `ac139a_the_band_has_the_meeting_planned_with_them_that_comes_first_a_group_s_named`: the group's band by its words (four topics, "2 more", what was struck, talked through or carried), not Sam's own: R-group, and drawn in W-person "the band names the group and leads to its meeting", with the way to it. The 1:1's own once the group's is removed, not named, all its topics: R-group; drawn unnamed in W-marks "a topic added to the one planned".
- `ac139a_the_band_says_today_and_how_late_and_is_not_there_when_nothing_is_planned`: the five days and their words, and nothing planned (archived, held, or of a series that ended): R-band. No band drawn: W-person "all that was decided, two regular 1:1s…"; "Today" drawn: W-marks "a topic added to the one planned".
- `ac139b_between_you_has_what_each_owes_the_other_and_for_how_long`: who owes what, by age, by the group's tag, "too long", what is not between them, and the day alerting to the same two: R-owed. Drawn, red against not red, side by side: W-person "what each owes the other, side by side, what is too long in red".
- `ac139b_a_person_s_own_limit_stands_before_the_store_s_and_none_is_no_limit`: R-limits, its three limits.
- `ac139b_a_side_with_nothing_says_so_and_one_whose_tag_is_not_set_is_not_there`: the sides there are: R-limits ("a side with nothing is there", "a side whose tag is not set is not", "with no task"). "Nothing" drawn: W-person "all that was decided, two regular 1:1s…"; one side alone drawn: W-reads "one side alone has the whole sheet"; no block drawn: W-person "a regular 1:1 with nothing held yet says so" (its only heading is 1:1s).
- `ac139b_without_tasks_to_read_or_their_tags_there_is_no_such_block`: no tag, tasks off, a task that cannot be read: R-limits, the whole answer holding no "owe". No block drawn: as above.
- `ac139c_the_last_three_held_with_them_alone_have_their_date_their_decisions_and_their_topics`: which three, their words, how often, four held, the groups: R-held. Drawn: W-person "the last three held with them alone, and the groups"; the ways to a meeting and a group: "a day leads to its meeting, and a group to its page"; to all four: "all that were held leads to the page of the 1:1, laid out like it".
- `ac139c_all_that_was_decided_is_there_and_a_meeting_with_nothing_written_says_so`: R-held "all that was decided"; drawn piece by piece: W-person "all that was decided, two regular 1:1s…"; "No topics or decisions here": W-person "the last three held…".
- `ac139c_two_regular_1_1s_are_each_named_and_with_none_there_is_no_such_block`: both named with how many, not how often; one ended, a group ended; Sam's none, a group alone, one ended with nothing held, then with one: R-two. Drawn, with the way to one: W-person "all that was decided, two regular 1:1s…".
- `ac139c_a_regular_1_1_with_nothing_held_yet_says_so`: R-two "with nothing held yet"; drawn and followed: W-person "a regular 1:1 with nothing held yet says so".
- `ac139d_a_regular_meeting_s_page_has_how_often_the_next_one_and_every_one_held_then_its_sections`: order, bar, headings, purpose, people: W-series "how often it is, the next one, those held, then its sections"; 14, twelve then the rest: "twelve of those held, then the rest"; the way to the oldest: "Back returns to where it was left…". One with no rhythm, one today, one late: R-often.
- `ac139e_the_rest_is_as_on_the_pages_of_work_with_no_status_while_active_and_no_details`: the person's page (above, icon, facts, order, bar, headings, context, history, mentions, words not there): W-person "the person's page, in the order of a page of work…", with no details for `owed_alert_days` in "a regular 1:1 with nothing held yet…"; the 1:1's page: "all that were held leads to the page of the 1:1, laid out like it"; "Set aside" on both: "a page set aside says so".
- `ac139f_a_person_with_a_review_and_evidence_reads_as_one_without_but_for_its_dates_and_so_do_their_meetings`: R-same: four pages' answers equal but for Performance (and the version), with the contexts as they are and off, and no secret word in the person's. Performance drawn with those three words alone: W-review "the person's page, which names no topic, decision, task or sentence of a review".
- `ac139f_a_topic_or_a_decision_that_names_a_review_or_evidence_is_told_on_its_meeting_s_page_alone`: R-topic, every claim over whole answers; drawn: W-review, its first step (context, band, promises, 1:1s) and "both written beside the page of their 1:1".
- `ac139f_a_review_or_evidence_written_beside_an_open_page_is_told_by_its_neutral_path_alone`: W-review "both written beside the person's page" and "both written beside the page of their 1:1".
- `ac139f_a_sentence_that_names_a_review_beside_the_person_is_not_told_on_their_page`: W-review, its first step, shown and in every answer the page was given.
- `ac139g_a_change_is_marked_where_it_stands_and_a_meeting_that_makes_room_is_not_told_as_removed`: W-marks, the same changes in the same order, a step each.
- `ac139g_ac145e_both_pages_read_in_light_wide_and_in_dark_narrow`: W-reads "a regular meeting's page", "a person's page, and where what is beside it stands", "one side alone has the whole sheet"; the buttons counted in both; what cannot be decided of the contrast is now a failure too.
- `ac139g_back_and_a_session_work_as_on_the_pages_of_work`: W-series "Back returns to where it was left, with what was opened", "a session beside a person moves what is beside the page below it".
- `ac139g_a_locked_store_replaces_both_pages_and_tells_nothing_of_them`: W-evidence "a lock takes the evidence and the page away…" and "a lock takes the page of the 1:1 away".
- `ac140f_performance_has_the_dates_of_the_reviews_and_how_much_was_saved_and_no_word_of_them`: W-dates "the dates and the count, and no word", "each date leads to its review", "with none known there is no such block".
- `ac140f_the_next_review_says_how_far_off_it_is_and_whether_it_has_a_page`: R-next, the nine people, the page each leads to and the list of reviews; no page drawn as no link: W-dates "a review to come with no page is no link"; a page as one: W-dates "each date leads to its review".
- `ac140f_a_cycle_a_finished_review_covers_is_no_review_to_come`: R-next, its last row.
- `ac140f_evidence_is_counted_from_the_last_finished_review_and_is_not_there_when_there_is_none`: W-counted, its three steps.
- `ac140g_show_evidence_shows_the_lines_counted_in_place_and_they_are_closed_on_the_next_visit`: W-evidence: "closed at first, then shown in place…", "hidden again", "closed after another page and Back", "closed after a reload", "a lock takes the evidence and the page away…", "all that was ever saved is a page of its own".
- `ac140g_evidence_shown_follows_a_change_and_reads_in_light_wide_and_in_dark_narrow`: W-reads "the evidence shown" in both shapes, "the evidence shown follows a change".
- `ac145a_ac145b_a_promise_is_settled_on_the_person_s_page_and_back_on_today_it_is_not_there`: W-settled, its five steps.

What holds each test that went from `tests/tests/web_lists.rs`:

- SIDE: `ac134a_ac134b_the_side_bar_marks_the_open_list_and_your_work_unfolds_to_the_open_page`
- KEYS: `ac134g_ac134h_ac135d_the_keyboard_reaches_every_row_and_a_narrow_window_tucks_the_side_bar_away`
- KEPT: `ac134g_what_is_shown_and_unfolded_is_remembered_by_neutral_id_with_no_title_or_path`
- SESSION: `ac134g_beside_an_open_session_the_side_bar_is_tucked_away_and_the_session_stays_in_view`
- DRAWN: `ac134c_ac134h_ac135a_ac135b_ac135d_each_list_is_drawn_in_its_groups_and_reads_in_light_and_in_dark`
- LEFT: `ac134d_ac134e_a_list_narrows_keeps_its_address_and_comes_back_as_it_was_left`
- LIVE: `ac134f_ac135d_people_meetings_and_other_pages_fold_and_narrow_and_every_list_shows_a_change_with_no_reload`
- LOCKED: `ac134f_a_locked_store_shows_neither_titles_nor_counts`
- rows WORDED: `ac134c_ac135a_ac135b_the_server_words_groups_and_orders_the_lists_and_says_which_holds_a_page`
- rows OFTEN: `ac135b_ac135c_how_often_is_said_in_words_and_a_review_kept_as_a_meeting_is_in_neither_list`
- rows OTHER: `ac135c_other_pages_are_the_open_ones_no_other_list_holds_and_never_a_review_or_evidence`

Each test that was:

- `ac134a_every_screen_has_a_side_bar_of_the_lists_that_exist_with_the_open_one_marked`: SIDE: the lists, their counts and "Your work" in "the day, with the lists that exist and the open work"; goals, projects and areas marked in "each list is marked while it is open"; the area in "a page the tree does not hold marks its list"; the finished initiative and goal in "so does a finished page"; the nine entries with no page, and the project marked in the tree alone, in "a path with no page keeps the side bar, and a page the tree holds is marked there alone".
- `ac134b_your_work_is_the_open_work_under_the_nearest_open_one_with_focus_and_the_way_to_the_open_page_unfolded`: SIDE: the whole tree in "the day, …"; unfolded to the open page in "the tree is unfolded down to the open page"; "Night plan" unfolded and the click in "a branch is unfolded, and a click opens the page".
- `ac134c_the_lists_group_order_and_word_their_rows_and_show_twenty_of_a_group_at_first`: DRAWN: headings, order and every word in "projects, in light", "goals, in light", "areas, in light"; that the words are the server's: WORDED, rows of `projects`; twenty at first and the rest on a click: LEFT, "a list has an address that opens it, reloaded too" (20 of 33) and "Back from a page returns …" (33), and LIVE's first three steps.
- `ac134d_the_box_narrows_to_the_titles_that_hold_the_words_case_and_accents_aside`: LEFT: "the box narrows to the titles that hold the words, case and accents aside" (each word tried, one row past the first twenty, none found and no heading left) and "another list narrows the same way".
- `ac134e_each_list_has_an_address_that_opens_it_reloads_and_goes_back_to_as_it_was_left`: LEFT: "a list has an address that opens it, reloaded too"; "Back from a page returns to the list where it was left, all of it shown" (scroll and rows); "and Back from the day"; "what it was narrowed to comes back too"; "a list there is none of, …".
- `ac134e_a_page_in_a_folder_named_lists_keeps_its_address_and_a_stray_percent_names_nothing`: LEFT: "a list there is none of, a stray percent, and a page in a folder named lists".
- `ac134f_a_page_made_finished_renamed_or_moved_shows_in_the_side_bar_and_an_open_list_with_no_reload`: LIVE: "a project made shows in its list, in the side bar and in the tree"; "one finished leaves them"; "one renamed and moved is where it goes" (with no reload).
- `ac134f_a_locked_store_shows_neither_titles_nor_counts`: LOCKED: "a store never unlocked here shows neither" (the day) and "nor does a list loaded there" (the entries with no count, the text, the tree, and no answer with the title or ciphertext), over a clone never unlocked.
- `ac134f_a_store_locked_while_a_list_is_open_takes_the_counts_and_the_titles_away`: LOCKED: "a store locked while a list is open takes the counts and the titles away".
- `ac134g_under_1280_pixels_the_side_bar_is_tucked_away_and_a_button_opens_it_over_the_page`: KEYS: "under 1280 pixels the side bar is tucked away" (1279); "its button opens it over the page, and a list opened from it shuts it"; "at 1280 pixels it stands beside the page".
- `ac134g_beside_an_open_session_the_side_bar_is_tucked_away_at_any_width`: SESSION: "with no session the side bar stands beside the page" (1900); "beside a session it is tucked away at any width"; "the side bar opens over the page".
- `ac134g_an_open_session_stands_between_the_top_bar_and_the_windows_foot`: SESSION: "the session stands between the top bar and the window's foot, wherever the page is" (1440 by 700, then scrolled).
- `ac134g_what_is_shown_and_unfolded_is_remembered_by_neutral_id_with_no_title_or_path`: KEPT: "what was folded and unfolded is so after a reload"; "the browser keeps no title and no path of it"; "a side bar put away stays away after a reload, until it is asked for".
- `ac134g_what_was_folded_is_still_folded_at_the_next_run_on_another_port`: KEPT: "and at the next run, on another port" (put away still); "where what was folded is still folded" (and the cookie names nothing).
- `ac134g_the_side_bar_opened_over_the_page_stays_shut_on_back`: KEYS: "opened over a page and left, it stays shut on Back" (loaded at 1000).
- `ac134h_the_keyboard_reaches_every_row_and_the_tree_is_moved_in_with_the_arrow_keys`: KEYS: "the arrow keys move in the tree and fold it"; "Enter opens a page, and the focus stays in the tree" (one Tab stop too); "Tab reaches every row of a list" (nine).
- `ac134h_the_focus_stays_in_the_tree_when_a_page_is_opened_from_it`: KEYS: "Enter opens a page, and the focus stays in the tree".
- `ac134h_no_wcag_violation_in_light_or_dark`: DRAWN: projects at 1440 in light and 760 in dark, goals and areas at 1440 in both, and "the side bar over the page" at 760 in both: rules broken, fit, complaints of the browser.
- `ac135a_people_are_those_met_regularly_then_everyone_else_with_the_next_meeting_planned`: DRAWN: "people, in light" (groups, order, words, the entry marked); the counts and that a person's page is of the people's list: WORDED, counts and `resources/bo.md`. That the side bar marks the list a page names is drawn in SIDE.
- `ac135b_meetings_are_every_one_still_planned_by_date_then_the_regular_ones`: DRAWN: "meetings, in light"; the lists of a regular meeting's and of a held meeting's page: WORDED, `resources/n-aaaaaa.md` and `resources/n-cccccc/…`; the row that opens its meeting: LIVE, "a planned meeting opens its own page".
- `ac135b_how_often_a_regular_meeting_is_held_is_said_in_words_up_to_ten`: OFTEN, the group "Regular meetings".
- `ac135c_a_review_or_evidence_kept_as_a_meeting_is_in_neither_list_of_meetings_and_nobody_s_next`: OFTEN, the whole lists of meetings and of people.
- `ac135c_other_pages_are_the_open_ones_no_other_list_holds_and_never_a_review_or_evidence`: OTHER: the whole list; the counts; no word of a review or evidence in the answers of the four lists, the side bar and the changes; title and list of each of the six pages. Drawn in DRAWN, "other pages, in light".
- `ac135d_the_three_narrow_down_fold_after_twenty_keep_their_address_and_show_a_change_within_a_moment`: LIVE: "people fold after twenty and narrow", "so do meetings", "and other pages" (address, reload, 20, the rest, narrowed, none); "a person renamed and a meeting planned show in the people"; "a regular meeting renamed and one planned show in the meetings"; "a new organisation shows in the other pages, and in their count"; with no reload to the walk's end.
- `ac135d_the_keyboard_reaches_every_row_of_the_three`: KEYS: "and of the people, the meetings and the other pages" (8, 10, 2).
- `ac135d_no_wcag_violation_in_the_three_in_light_or_dark`: DRAWN: people and other pages at 1440 and meetings at 760, in light and in dark.

### ST173: Loop LIX: meetings, reviews and sessions are tested in walks

The Inbox's browser tests, written as walks, took 52% of the CPU and caught ten planted faults where they had caught seven (ST169). The rest are written so too, asked for on 2026-12-26 where D-058 had held it back. The 86 tests of `tests/tests/web_meeting.rs`, `tests/tests/web_reviews.rs`, `tests/tests/web_session.rs` took 266 of the browser tests' some 1,280 seconds in a CI run of that day. It is one of the four stories ST171 tells of, which says what they ask.

- **AC173a** `check`: what ST171 asks in AC171a, AC171b, AC171c and AC171d holds for these files.

- **Design**: none: no screen changes.
- **Size**: M: 86 tests in 3 files, one purpose; what a reviewer holds is the list of what went and what holds it now.
- **Risk**: medium: a claim lost in the rewriting would leave a fault of the app unseen; no behaviour a person meets is to change.
- **Status**: done
- **Depends on**: ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_meeting.rs tests/tests/asks_meeting.rs tests/tests/web_reviews.rs tests/tests/asks_reviews.rs tests/tests/web_session.rs tests/tests/asks_session.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

Found:

86 tests became 51: 22 walks, 26 rows asked of the server and 3 kept. No file keeps its old tests: each one's new tests take less than 75% of the CPU.

The CPU, in seconds: the middle of three runs, the old tests and the new in turns on the same four cores (8 to 11 for meetings, 12 to 15 for reviews, 16 to 19 for sessions), the three files side by side and other builds on the machine. It is what the run's whole cgroup took, so the browser's processes are in it, less a run that names no test (about 1).

| File | Tests before | Now | CPU before | Now | Share | Each turn's share |
|---|---|---|---|---|---|---|
| `web_meeting.rs` | 28 | 17 | 96.5 | 48.3 | 50% | 46%, 51%, 60% |
| `web_reviews.rs` | 23 | 20 | 54.6 | 21.7 | 40% | 39%, 43%, 35% |
| `web_session.rs` | 35 | 14 | 102.3 | 57.3 | 56% | 57%, 51%, 63% |

The new tests passed five times of five. Fifteen faults were planted in the app one at a time, five a file, chosen before the new tests were written. The new tests caught each of them, and so did the old ones: they missed none.

- Meetings: a struck topic is not drawn struck; the box loses the focus once a topic is added; a struck decision counts among an earlier meeting's; what is beside the page stays there when a session opens; Ctrl and Enter in the reason decides nothing.
- Reviews: a group counts the rows shown, not all; promises that could not be read are told as new or gone; the list narrows by accents too; a finished review offers a session; the tab says a review's title.
- Sessions: the menu of sessions that wait is not amber; those that wait are not first; a session hidden leaves the focus nowhere; a paste keeps its control characters; a session that cannot start takes away the one that was open.

The new tests of `tests/tests/web_meeting.rs`, by a short name:

- M1: `ac148a_ac148e_a_meeting_says_how_it_stands_when_and_how_often_and_its_topics_are_boxes_from_its_day_until_it_is_held`
- M2: `ac148a_the_meetings_before_it_are_the_ones_held_of_its_own_series_with_what_stands_there`
- M3: `ac148b_its_parts_stand_in_the_order_of_its_day_and_one_with_nothing_is_not_there_but_what_you_decided`
- M4: `ac148b_once_held_what_was_decided_comes_first_and_the_band_says_when_they_meet_again`
- M5: `ac148c_a_carried_topic_says_since_when_and_between_you_has_the_tasks_pinax_meet_lists_read_now`
- M6: `ac148d_the_page_of_a_series_or_a_person_takes_a_topic_for_the_next_meeting_named_when_which_is_not_plain`
- M7: `ac148d_ac148e_ac148f_each_change_is_one_commit_of_its_own_line_as_pinax_meet_writes_it_and_undone_once_byte_for_byte`
- M8: `ac148d_ac148e_ac148f_what_stops_a_change_is_said_and_nothing_is_changed`
- M9: `ac148d_ac148e_ac148f_an_undo_is_refused_when_what_it_takes_back_changed_and_a_page_written_on_since_stays`
- M10: `ac148d_ac148e_ac148f_a_request_names_a_meeting_the_change_takes_and_no_other_page`
- M11: `ac148g_nothing_of_a_review_or_evidence_is_told_beyond_what_the_page_itself_says`
- M12: `ac148a_ac148b_ac148c_ac148d_ac148g_before_its_day_it_is_read_and_followed_and_a_topic_is_added_where_the_next_is_told`
- M13: `ac148b_ac148c_ac148d_ac148e_ac148f_on_its_day_topics_are_ticked_and_added_and_decisions_made_until_it_is_held`
- M14: `ac148g_what_others_change_is_marked_where_it_stands_and_back_finds_the_page_as_it_was_left`
- M15: `ac148g_a_session_beside_it_leaves_it_whole_and_a_locked_store_takes_it_away`
- M16: `ac148g_by_keyboard_alone_a_topic_is_added_and_ticked_and_a_decision_made`
- M17: `ac148g_it_reads_in_light_wide_and_in_dark_narrow_before_during_and_after`

What holds each test there was:

- `ac148a_under_the_title_it_says_how_it_stands_its_date_and_how_often_it_is`: every day and status, the title without its date, the neutral tab, a series with no cadence: rows of M1; drawn, with `document.title`: "how it stands, and its parts, with what to talk about first" of M12; "All meetings" followed: "when they meet again, and all their meetings" of M12.
- `ac148a_beside_it_are_the_six_held_before_it_and_the_rest_when_asked_for`: which are listed, their order and counts, those before an earlier one, none before the first: M2; six, then the rest by the button: "the six held before it, and the rest when asked for" of M12; followed, its own earlier ones, and no list on the first: "one of them has those before it, and the first of all has none" of M12.
- `ac148a_a_decision_counts_once_whatever_is_under_it_and_a_struck_one_neither_counts_nor_leads`: the count, the lead, what the held page has under its decisions in order, a line across: second half of M2.
- `ac148b_set_aside_with_no_topic_what_is_between_you_still_comes_first`: "set aside, with no topic" of M3. Drawn: "one set aside with no topic has what is between you first" of M12.
- `ac148b_before_it_what_to_talk_about_comes_first_and_what_you_decided_is_always_there`: headings, bar, count, order, the words before any section, the decision's button over "Nothing decided yet.": "how it stands, and its parts, with what to talk about first" of M12; no comment of the file and no "Decided last time": "a carried topic says since when, a struck one is struck and last, and no mark of the file is shown" of M12; with a promise, a decision, a note, and with nothing: the rows before its day of M3; the box alone with no count drawn: "the next one, late, is led to by its page, which has nothing to talk about" of M13.
- `ac148b_on_its_day_and_after_the_band_has_what_was_decided_last_and_the_notes_come_before`: on its day and after it, nothing decided last time, notes that say nothing: the rows on its day of M3; drawn, the lead followed: "what was decided last time leads, and its notes come before what is decided" of M13.
- `ac148b_once_held_the_band_says_when_they_meet_next_and_what_was_decided_comes_first`: each next day, with a page and with none, a series ended or with no cadence, the parts, counts and words: M4; headings, bar, count, icons, no box, no topic taken, a date that opens nothing: "once held, what was decided comes first and nothing is ticked or added but a decision" of M13; the late one followed: "the next one, late, is led to by its page, which has nothing to talk about" of M13; one to come followed: "when they meet again, and all their meetings" of M12.
- `ac148c_a_carried_topic_says_since_when_and_a_struck_one_is_struck_and_last`: both before its day and held: M5; drawn exactly, struck, with no mark of the file: "a carried topic says since when, a struck one is struck and last, and no mark of the file is shown" of M12; the count: "how it stands, and its parts, with what to talk about first" of M12; the page it names followed: "a page a topic names, and back" of M12.
- `ac148c_between_you_has_the_tasks_pinax_meet_lists_for_the_series_read_now`: who owes what and since when, the kept block not told and what was written beside it told, the tags of a group and of a person, unreadable tasks: M5; a new one appears by itself: "a promise is settled there and comes back, and a new one appears by itself" of M13.
- `ac148c_a_promise_is_settled_on_the_meeting_s_page`: "a promise is settled there and comes back, and a new one appears by itself" of M13.
- `ac148d_a_topic_is_added_as_pinax_meet_adds_it_in_one_commit_and_undone`: the bytes `pinax meet` writes, one commit of one file, others' text left, undone byte for byte: M7; the button that waits, Enter, the box emptied and focused, no mark, undone: "a topic is added by Enter, the box is ready for the next one, and it is undone" of M13.
- `ac148d_what_pinax_meet_refuses_is_said_beside_the_box_and_the_words_stay`: each refusal and a page staged, nothing changed, made once saved: M8; each said beside the box with its words kept, and gone once made: "what is refused is said beside the box and the words stay, until it is saved" of M13.
- `ac148d_ac148e_ac148f_an_undo_of_a_topic_a_tick_or_a_decision_is_refused_when_it_changed_since`: first table of M9, as it was.
- `ac148d_a_next_meeting_with_no_page_is_made_with_the_topic_and_undo_removes_it`: the bytes `pinax meet` writes, one commit, removed by undo, nothing left over: M7; refused with no page made: "a topic struck, of a meeting with no page" of M8; drawn, no news of it: "a next meeting with no page takes a topic, or says beside the box why not" and "undone, the page is gone" of M12.
- `ac148d_ac148f_a_page_made_with_a_topic_stays_when_more_was_written_on_it_and_all_of_it_when_linked_to`: second table and last case of M9.
- `ac148d_a_next_date_that_passed_or_is_today_is_today_and_none_without_a_cadence_or_when_it_ended`: last part of M6, on the series' page and the person's.
- `ac148d_a_person_s_page_takes_a_topic_for_the_first_of_their_meetings_named_when_which_is_not_plain`: every case and both commits: M6; drawn, and a topic added there: "a person's page names which meeting it is and takes a topic for it" of M12.
- `ac148d_ac148e_ac148f_a_request_names_a_meeting_the_change_takes_and_no_other_page`: each change by each other page and from elsewhere: M10.
- `ac148e_before_its_day_and_once_held_a_topic_is_no_box_and_in_between_it_is_one`: each day and status, and a series that ended: M1; drawn: no box in "how it stands, and its parts, with what to talk about first" of M12, boxes but for a struck one in "what was decided last time leads, and its notes come before what is decided" and none in "once held, what was decided comes first and nothing is ticked or added but a decision" of M13.
- `ac148e_a_tick_writes_its_own_line_and_nothing_else_and_so_does_its_undo`: ticked, unticked in a line written oddly, its mark back by undo, ticked and unticked again: M7; drawn with the count, no mark, undone: "a topic is ticked by its box, and the tick is undone" of M13. The same step unticks a topic whose line has odd spaces, as the page must send it, and undoes that.
- `ac148e_a_topic_no_longer_there_or_in_no_commit_changes_nothing_and_says_so`: M8; the held answer, the red line, the box as it was, made once saved: "a topic no longer there, or in no commit, is not ticked, and it says so" of M13; already so: last lines of M8 and "what another did in the meantime is written by nobody" of M13.
- `ac148f_a_decision_is_asked_for_with_its_reason_and_appended_in_one_commit`: the line, one commit, others' text left, undone: M7; the dialog's words, its button that waits, the list: "a decision is asked for with its reason, and what stops it is said in the dialog"; by Enter, after the first, undone: "a decision with no reason is made by Enter and undone", both of M13.
- `ac148f_a_meeting_held_or_with_no_such_section_takes_one_too_and_what_stops_it_is_said_in_the_dialog`: the section made on a meeting held: M7; the marker in either field, nothing changed: M8; said in the dialog, which keeps its words: "a decision is asked for with its reason, and what stops it is said in the dialog" of M13; the dialog of a meeting held with nothing decided opens: "the decision's dialog" of M17.
- `ac148g_nothing_of_a_review_or_evidence_is_told_beyond_what_the_page_itself_says`: M11; nothing sent to the browser nor drawn as "Mentioned in": "nothing a review or evidence holds was sent" and "a carried topic says since when, a struck one is struck and last, and no mark of the file is shown" of M12.
- `ac148g_what_others_change_is_marked_where_it_stands_and_back_finds_the_page_as_it_was_left`: kept, in the five steps of M14.
- `ac148g_a_session_beside_it_leaves_it_whole_and_a_locked_store_takes_it_away`: kept, in the four steps of M15.
- `ac148g_by_keyboard_alone_a_topic_is_added_and_ticked_and_a_decision_made`: kept, in the five steps of M16.
- `ac148g_it_reads_in_light_wide_and_in_dark_narrow_before_during_and_after`: kept, every state in both shapes, in the five steps of M17 for each shape.

The new tests of `tests/tests/web_reviews.rs`, by a short name:

- R1: `ac140a_the_list_has_those_coming_by_date_then_those_past_and_tells_nothing_of_what_they_say`
- R2: `ac140a_the_day_says_the_time_a_review_covers_as_the_list_does`
- R3: `ac140a_an_open_review_is_soon_from_a_week_ahead_and_a_date_has_its_year_only_when_more_than_half_a_year_away`
- R4: `ac140a_a_review_of_nobody_is_named_by_whom_it_names_and_one_with_no_date_is_last`
- R5: `ac140b_an_open_review_says_what_is_still_to_be_written_part_by_part`
- R6: `ac140b_the_band_says_when_it_is_due_or_how_late_and_what_is_missing`
- R7: `ac140c_the_evidence_of_a_person_s_review_is_what_pinax_perf_gathers_in_groups_the_newest_first`
- R8: `ac140c_the_evidence_of_your_own_review_is_your_work_its_history_and_your_promises`
- R9: `ac140c_what_the_page_holds_outside_the_kept_region_follows_and_a_group_with_nothing_is_not_there`
- R10: `ac140c_when_the_tasks_cannot_be_read_or_are_turned_off_one_line_says_so_and_why`
- R11: `ac140d_a_finished_review_keeps_its_evidence_as_the_page_kept_it`
- R12: `ac140d_a_part_a_finished_review_never_had_is_not_there_and_unread_lines_stay_as_kept`
- R13: `ac140e_beside_a_review_are_the_others_of_the_same_person_by_date`
- R14: `ac140h_nowhere_else_is_a_review_or_evidence_told_but_by_its_neutral_id`
- R15: `ac140a_the_side_bar_has_reviews_and_its_list_narrows_keeps_its_place_and_shows_a_change_with_no_reload`
- R16: `ac140b_ac140c_ac140d_ac140e_ac140h_a_review_is_read_written_and_finished_with_no_reload_and_only_news_is_marked`
- R17: `ac140b_ac140c_ac140e_ac140h_your_own_review_is_read_and_an_evidence_page_has_every_line_the_newest_first`
- R18: `ac140b_the_screens_of_reviews_read_in_light_wide`
- R19: `ac140b_the_screens_of_reviews_read_in_dark_narrow`
- R20: `ac140h_a_locked_store_replaces_a_review_and_tells_nothing_of_it`

What holds each test there was:

- `ac140a_the_side_bar_has_reviews_and_its_list_those_coming_by_date_then_those_past`: rows of R1 (both groups whole, their paths, the counts of the side bar, nothing told by the list, the side bar or the day); "the side bar leads to the reviews, those coming, then those past" of R15 (address, the three last entries, headings, Coming whole, where rows lead, tab, what the window heard); "a review with no other has nothing beside it" of R15 (Sam's review, its address, its list marked); "an evidence page has every line and whom it is about, marks the reviews, and is kept by its id" of R17 (evidence marks the list).
- `ac140a_the_list_narrows_keeps_its_place_and_shows_a_change_with_no_reload`: "the side bar leads to the reviews, those coming, then those past" (20 rows, "Show 5 more"), "narrowed, it has those of the words typed", "a review marks its list, and back finds what was typed", "a review finished meanwhile goes to those past", "one written meanwhile takes the place of the one to write, and nothing is marked" and, for no reload, "a review with no other has nothing beside it" of R15.
- `ac140a_the_day_says_the_time_a_review_covers_as_the_list_does`: row, same name (the day's and the list's words); "the day says the time a review covers" of R15 (drawn on the day).
- `ac140a_an_open_review_is_soon_from_a_week_ahead_and_says_today`: rows of Coming of R3 (all eight dates).
- `ac140a_a_review_of_nobody_is_named_by_whom_it_names_and_one_with_no_date_is_last`: row, same name (Coming whole, "Judged weak" untold, the others of the review).
- `ac140a_a_review_s_dates_have_their_year_only_when_more_than_half_a_year_away`: rows of Past of R3.
- `ac140b_an_open_review_says_what_is_still_to_be_written_part_by_part`: row, same name (a review `pinax new` made: title, crumbs, facts, band, parts and the words under each, no other, nothing of the file's marks); "your own review, none of it written, with no other beside it" of R17 (drawn: crumbs, bar, headings with nothing beside, order of the band, the words under each part, none of the untold); the order for a person's review in "an open review says when it is due and what is missing, then its parts, the evidence in groups" of R16.
- `ac140b_the_assessment_once_begun_stands_above_the_evidence_and_the_bar_follows`: "an open review says when it is due and what is missing, then its parts, the evidence in groups" (bar before, the words under What is judged), "the assessment once begun stands above the evidence, the bar follows, and both are marked" and "once seen nothing is marked, and the browser keeps nothing of it but its id" (no marks, the assessment, headings) of R16; no reload in its "a promise made meanwhile appears".
- `ac140b_the_band_says_when_it_is_due_or_how_late_and_what_is_missing`: rows, same name (six bands, and one with no date); the band drawn in order in "an open review says when it is due and what is missing, then its parts, the evidence in groups" of R16.
- `ac140c_the_evidence_of_a_person_s_review_is_what_pinax_perf_gathers_in_groups_the_newest_first`: row, same name (groups in order, each row, against `pinax perf --json`, no one else's); "an open review says when it is due and what is missing, then its parts, the evidence in groups" (order and counts drawn), "each group shows its first rows, and the rest when asked" and "a 1:1 and a page a row names are followed, and nothing there tells of the review" of R16.
- `ac140c_the_evidence_of_your_own_review_is_your_work_its_history_and_your_promises`: row, same name (title, crumbs, days covered, the groups in order, their rows, what is not told); title, crumbs and the groups' order drawn in "your own review, none of it written, with no other beside it" of R17.
- `ac140c_each_group_of_your_own_review_is_counted_and_shows_five_rows_then_the_rest`: "each group of it is counted and shows five rows, then the rest" of R17 (whole).
- `ac140c_what_the_page_holds_outside_the_kept_region_follows_and_a_group_with_nothing_is_not_there`: row, same name (the one group and its rows, the words outside, nothing of the region); that those words are drawn after the groups in "an open review says when it is due and what is missing, then its parts, the evidence in groups", and the line added and the one removed in "a line of evidence saved meanwhile is marked, and one removed is told as such", of R16; no reload in its "a promise made meanwhile appears".
- `ac140c_when_the_task_program_cannot_say_one_line_says_so_and_why`: row of R10 (why, once, the rest there); drawn in "promises that cannot be read any more are not told as removed" of R16.
- `ac140c_promises_that_cannot_be_read_any_more_are_not_told_as_removed_nor_as_new_once_they_can`: "promises that cannot be read any more are not told as removed", "nor as new once they can" and "a promise made meanwhile appears" of R16.
- `ac140c_with_tasks_turned_off_the_line_says_so`: row of R10.
- `ac140d_a_finished_review_has_its_outcome_first_and_its_evidence_as_the_page_kept_it`: row R11 (facts, parts, outcome, every group's rows whatever changed since, the others, what is not told); "finished, its outcome is first, its evidence is as the page kept it, and no session starts" of R16 (drawn: band, bar, headings, order of the evidence and the words by hand, no session to start, the open one followed, where one starts); that a session starts from it while open in its "an open review says when it is due and what is missing, then its parts, the evidence in groups".
- `ac140d_a_part_a_finished_review_never_had_is_not_there_and_unread_lines_stay_as_kept`: rows, same name (both reviews).
- `ac140e_beside_a_review_are_the_others_of_the_same_person_by_date`: rows, same name (four reviews); "beside it are the others of the same person" of R16 (drawn, followed); "a review with no other has nothing beside it" of R15.
- `ac140e_an_evidence_page_has_every_line_the_newest_first_and_whom_it_is_about`: "an evidence page has every line and whom it is about, marks the reviews, and is kept by its id" and "a page a line names is followed" of R17; "About you" in the row R8.
- `ac140h_nowhere_else_is_a_review_or_evidence_told_but_by_its_neutral_id`: row, same name (a project, a meeting, a series, the side bar, the day and Find a page tell nothing; the tab is the id; both pages renamed by `mv --neutral`, and the list's path); Find a page drawn in "a 1:1 and a page a row names are followed, and nothing there tells of the review", what the browser keeps of a review in "once seen nothing is marked, and the browser keeps nothing of it but its id", the changed page named by its id in "finished meanwhile, another page names it by its id alone", of R16; what it keeps of evidence in "an evidence page has every line and whom it is about, marks the reviews, and is kept by its id" of R17.
- `ac140b_the_screens_of_reviews_read_in_light_wide_and_in_dark_narrow`: R18 and R19, each with "the list", "an open review" (and what stands beside or below), "a finished one", "an evidence page"; the audit now refuses what it cannot decide too.
- `ac140h_a_locked_store_replaces_a_review_and_tells_nothing_of_it`: test of the same name: "the list of reviews", "a review", "an evidence page".

The new tests of `tests/tests/web_session.rs`, by a short name:

- S1: `ac123a_where_hook_names_the_page_beside_its_store_lines_whatever_the_workspaces_switch_says`
- S2: `ac123g_a_label_of_the_wrong_form_and_either_key_in_the_store_s_file_are_refused`
- S3: `ac128a_hc_ends_the_opening_of_a_screen_with_the_mode_its_end_is_known_by`
- S4: `ac123a_ac123g_the_agent_and_its_labels_are_those_local_toml_names_and_a_wrong_one_starts_none`
- S5: `ac123a_ac138i_ac141c_a_session_runs_beside_its_page_stays_as_it_was_dragged_and_is_hidden_without_ending`
- S6: `ac138i_with_a_session_beside_a_page_on_a_wide_screen_no_line_holds_more_than_eighty_characters`
- S7: `ac123a_ac123b_ac128a_ac141c_bytes_pass_both_ways_unchanged_with_colours_keys_the_size_and_a_marked_paste`
- S8: `ac141b_ac141c_ac141e_ac141f_the_menus_have_the_store_s_sessions_and_the_page_s_those_that_wait_first`
- S9: `ac123d_ac141b_ac141c_only_the_store_s_sessions_are_listed_or_reached_each_by_the_title_its_page_may_tell`
- S10: `ac141b_a_locked_store_tells_no_page_s_title_in_the_menu`
- S11: `ac123c_ac123e_ac141a_ac141e_ac142b_a_session_outlives_the_browser_and_pinax_web_and_is_shown_again_as_it_stands`
- S12: `ac141c_ac141d_ac141e_ac141f_at_760_pixels_a_switch_shows_the_page_or_its_session_and_one_not_started_says_why`
- S13: `ac141e_ac141f_without_an_hc_that_answers_a_note_last_beside_the_page_says_why_and_that_everything_else_works`
- S14: `ac141f_the_keyboard_alone_goes_into_a_session_and_out_of_it`

What holds each test there was:

- `ac123a_a_session_started_from_a_page_runs_the_agent_in_the_store_beside_it_and_takes_what_is_typed`: S5 (hc started with another store's variables, workspaces off): "a session starts beside it, and says so until its program is known" (the program, its folder, page and variables, the start hook's lines), "it takes what is typed, and its bar says what it does", "it stays beside the day, and names its page" (the day starts none, what was typed is still shown); no complaint of the browser: every step.
- `ac123a_where_hook_names_the_page_beside_its_store_lines_whatever_the_workspaces_switch_says`: kept.
- `ac123a_the_agent_is_the_one_program_local_toml_names`: S4 (asked of the server: the program named, each of the four settings that start none and its words, no "os error", no session more, another store's setting, the four names `config --check` refuses); its words drawn, and the page left as it was: "one that cannot start says why under its button…" of S12; the named program on the screen: "the program local.toml names draws in its colours" of S7.
- `ac123b_bytes_pass_both_ways_unchanged_with_colours_keys_and_the_size`: S7: "the program local.toml names draws in its colours", "it is told the size of its screen at each change", "each key reaches it as it is".
- `ac128a_a_marked_paste_reaches_the_program_whole_and_cannot_end_itself`: S7: "a marked paste reaches the program whole and cannot end itself", "so is one made in a later run".
- `ac128a_a_paste_made_before_a_reopened_session_s_screen_is_drawn_is_marked_as_its_program_asked`: S7: "a paste made before a reopened session's screen is drawn is marked as its program asked".
- `ac128a_hc_ends_the_opening_of_a_screen_with_the_mode_its_end_is_known_by`: kept.
- `ac123a_what_is_said_of_a_change_covers_no_row_of_the_session_s_screen`: "what is said of a change covers no row of its screen" of S5.
- `ac138i_with_a_session_beside_a_page_what_was_beside_it_stands_below_it`: S5: "a page, with what is beside it" (beside), "a session starts beside it…" (below), "its own page shows it again, as wide as it was" (hidden, beside again).
- `ac138i_with_a_session_beside_a_page_on_a_wide_screen_no_line_holds_more_than_eighty_characters`: kept, in two steps: what it measures is one page made for it, at a width of its own; its window opens at the page, not at the day first.
- `ac123b_an_output_past_any_window_is_shown_to_its_end`: "an output past any window is shown to its end" of S7.
- `ac123c_a_session_outlives_the_browser_and_pinax_web_and_is_shown_again_as_it_stands`: S11: "a session starts" (Running), "the first is opened from the menu, and works" (Working), then between the steps `pinax web` ends saying nothing and the session is live, "it shows the one that works as it stands, which then waits" (the line for a terminal and the session it names), between the steps live with no browser, "a later run shows the one that waits", "a later run shows the one that ended" (its last words, and listed on another page).
- `ac142b_once_the_run_ended_the_line_alone_says_what_to_do`: S11, after its first run is interrupted (outside a step, since the browser then complains of the server that is gone).
- `ac123d_only_the_app_s_sessions_of_this_store_are_listed_or_reached`: S9: two sessions of others run from the start and every menu is exact without them; "no request reaches another's session, or is answered without the token or from elsewhere" (each request the page made, no session more).
- `ac123g_a_session_carries_the_store_s_label_and_the_machine_s_own`: S4, the first start (all its labels, exactly).
- `ac123g_a_label_of_the_wrong_form_and_either_key_in_the_store_s_file_are_refused`: kept.
- `ac123e_the_session_gets_the_store_s_own_start_hook_which_names_its_page`: "another carries the page it was started from, which the store's start hook names" of S11.
- `ac141a_a_session_carries_the_page_it_was_started_from_and_a_later_run_knows_it`: the same step (its labels, exactly), and "a later run knows the page each was started from" (the menu, and the page's own button).
- `ac141b_every_screen_has_the_store_s_sessions_in_a_menu_those_that_wait_first`: S8: "with no session there is no menu", "the one that waits is first, then the one started last", "every screen says in amber that one waits", "two wait, then none".
- `ac141b_a_session_with_no_page_there_is_has_its_program_s_title_or_name_and_opens_all_the_same`: S9: "one with no page there is has its program's name, and opens all the same", "an open menu follows a page's title, and has the program's once the page moved".
- `ac141b_a_review_s_or_an_evidence_page_s_session_has_the_page_s_neutral_id_for_a_title`: S9: "a review's or an evidence page's has its page's neutral id…" (the day and the review's own page), "so it has when its page cannot be read or is gone", "and when the titles are not told".
- `ac141b_a_locked_store_tells_no_page_s_title_in_the_menu`: kept as a walk: "unlocked, a session has its page's title", "locked, it has its program's, and a review's its neutral id", "nothing told to a window opened then holds the title", "unlocked again, it has its page's".
- `ac141c_a_finished_review_shows_its_sessions_and_starts_none`: "a finished review shows its sessions and starts none" of S9.
- `ac141c_a_session_starts_at_the_right_of_any_page_s_title`: "a session starts at the right of any page's title, and from no day" of S12 (the three pages at both widths, each opened once and resized).
- `ac141c_a_page_with_sessions_shows_the_one_that_waits_else_the_last_and_offers_the_others_and_another`: S8: "a page shows the one of its sessions that waits, and offers the others and another", "else it shows the one started last, and one of the others is picked", "another starts from the page" (how many there are, its page, and once all ended the button that starts one).
- `ac141c_an_open_session_is_as_high_as_the_window_and_as_wide_as_it_was_dragged_whatever_page_is_opened`: S5: "it is as high as the window and as wide as it was dragged", "it takes what is typed…" (its page unnamed beside itself), "it stays beside the day, and names its page", "it stays beside another page, and is hidden", "its own page shows it again, as wide as it was".
- `ac141c_a_session_that_starts_says_so_until_its_program_is_known`: "a session starts beside it, and says so until its program is known" of S5.
- `ac141c_a_session_s_bar_names_its_program_and_state_and_its_cross_hides_it_without_ending_it`: S5: "a session starts beside it…" (program, Running, the line for a terminal), "it takes what is typed, and its bar says what it does" (Working, Waiting for you), "it stays beside another page, and is hidden" and "its own page shows it again…" (hidden, live, its page left), "ended, it says so, and still does once hc forgot it"; a program with no name of its own: "the program local.toml names draws in its colours" of S7.
- `ac141d_at_760_pixels_one_of_the_page_and_the_session_shows_and_a_switch_says_when_the_session_waits`: S12: "a session starts at the right…" (no switch), "the session that starts shows alone, and the switch says when it waits", "the page is left where it was", "a link followed shows its page, and a wide window both", "the menu brings the session to the front, and hidden it leaves the page alone".
- `ac141e_a_core_that_does_not_answer_or_refuses_is_said_in_the_note`: S13: "hc does not answer", "hc refuses".
- `ac141e_another_session_that_cannot_start_says_why_where_it_was_asked_for`: "another that cannot start says why at the title, until a session is shown" of S8; with `pinax web` gone: S11, after its first run is interrupted.
- `ac141e_without_hc_a_note_last_beside_the_page_says_why_and_that_everything_else_works`: S13: "hc is not on this computer, as every kind of page says" (the four pages), "hc is not where PINAX_HC says", "hc is of another generation" (each: the note's exact words, last beside the page, no start, no menu, the day with no place of a session's, no complaint).
- `ac141e_a_session_that_cannot_start_says_why_at_its_button_and_leaves_the_one_that_was_open`: S12: "one that cannot start says why under its button, and leaves the one that was open", "so it does at 760 pixels, on the page", "it is not said again to who comes back, or once one started".
- `ac141f_a_session_its_menus_and_its_notes_read_in_light_wide_and_in_dark_at_760_pixels`: light at 1440 in S8: "the one that waits is first…" (the sessions), "a page shows the one of its sessions that waits…" (the page's sessions, a session), "else it shows the one started last…" (a session that works), "on a note that is no page of the store's, one that cannot start says why at its button" (a session not started); dark at 760 in S12: "the menu brings the session to the front…" (the sessions), "its page has a menu to start another" (the page's sessions), "the session that starts shows alone…" (a session that works, a session), "the page is left where it was" (the page of a session), "so it does at 760 pixels, on the page" (a session not started); the note in S13: light in "hc is not on this computer…", dark in "hc refuses".
- `ac141f_the_keyboard_alone_goes_into_a_session_and_out_of_it`: kept as a walk of four steps.

### ST174: Loop LX: today, finding a page, live updates and the frame are tested in walks

The Inbox's browser tests, written as walks, took 52% of the CPU and caught ten planted faults where they had caught seven (ST169). The rest are written so too, asked for on 2026-12-26 where D-058 had held it back. The 104 tests of `tests/tests/web_live.rs`, `tests/tests/web_day.rs`, `tests/tests/web_find.rs`, `tests/tests/web.rs` took 230 of the browser tests' some 1,280 seconds in a CI run of that day. It is one of the four stories ST171 tells of, which says what they ask.

- **AC174a** `check`: what ST171 asks in AC171a, AC171b, AC171c and AC171d holds for these files.

- **Design**: none: no screen changes.
- **Size**: M: 104 tests in 4 files, one purpose; what a reviewer holds is the list of what went and what holds it now.
- **Risk**: medium: a claim lost in the rewriting would leave a fault of the app unseen; no behaviour a person meets is to change.
- **Status**: done
- **Depends on**: ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_live.rs tests/tests/web_day.rs tests/tests/asks_day.rs tests/tests/web_find.rs tests/tests/asks_find.rs tests/tests/web.rs tests/tests/asks_web.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

Found:

All four files are walks and rows now, and none kept its old tests: by medians none takes more than 75% of their CPU. Old and new were run in turns on 2026-12-26, held to the same four cores (8 to 11), beside other builds (a load of 53 to 143 on 24 cores), so single turns vary widely; every turn of the tests as they are is here. CPU seconds, the browser's processes among them:

| File | Tests, old and new | Old | New | New against old, by medians |
|---|---|---|---|---|
| `tests/tests/web_live.rs` | 33, 9 | 105.1, 135.0, 70.3 | 62.0, 58.4, 43.8 | 56% |
| `tests/tests/web_day.rs` | 30, 11 | 49.0, 78.2, 40.4, 78.0 | 12.4, 31.8, 20.6, 22.5 | 34% |
| `tests/tests/web_find.rs` | 16, 8 | 68.2, 43.8, 49.2, 36.7 | 35.3, 40.5, 26.1, 19.8 | 66% |
| `tests/tests/web.rs` | 25, 10 | 69.8, 123.6, 59.2, 50.2, 108.1, 74.4, 101.4, 102.9, 119.3 | 38.3, 68.7, 30.0, 50.4, 53.0, 62.0, 63.2, 62.1, 65.0 | 61% |

Three turns were past 75% by themselves: one of `web_find.rs` (92%) and two of `web.rs`, the fourth (100%), for which it was given five turns more, and one of those five (83%). `web_live.rs` was measured first with ten walks, at 126%, 64%, 81% and 66% of the old in four turns; two of its walks in dark were then made one, and the figures above are of that. One assertion was added to it after them, which asks the page once more.

Five faults were planted in each file's part of the app, one at a time. The new tests catch all twenty; the old caught fourteen:

- `web_live.rs`: a change marked as read is forgotten as the one to compare with; an answer on its way when the store locks brings its lines back; the room at the foot for the lines is gone (the old missed it); a mark is told by where it stands alone; a shape shows after 600 ms. The first went by the new tests at first, where the old caught it: the row that came back was marked as new, which the step did not look at. It does now, and catches it.
- `web_day.rs`: the row's link does not cover the row; a group shows one row too many; "Show more" of the dates leaves one out; a blocked row says no due date (the old missed it); the sentences beside the sheet are wider than a narrow window. The last was first planted on the limits, at a width that made nothing overflow, and neither old nor new failed; planted wide enough to be seen, both do.
- `web_find.rs`: with nothing typed a row is chosen (the old missed it); spaces alone are searched for (the old missed it); the page chosen is lost when a late answer comes; words captured are about no page; a lock does not take what was found away.
- `web.rs`: a request from another origin is let in; the key stays in the address bar; what to type is told as opening by itself where it does not; the line that the run has ended overflows a narrow window (the old missed it); a store that turns out locked is asked for its changes again, with no token (the old missed it).

The new tests, as they are now, passed five times of five.

What holds each test of `tests/tests/web_live.rs` that went (33 tests, now 9). The walks: **page** (what changed on a page is marked), **programs** (an editor, another pinax, git), **day** (a row new or read differently), **far** (a change out of view), **lock** (a store that locks), **light shapes**, **dark shapes**, **own** (a change of one's own, two windows), **tasks**.

- `ac122a_a_change_by_an_editor_another_pinax_or_git_reaches_the_open_page`: programs, "git takes a commit back, and an editor writes", "an editor writes beside it and moves that over", "another pinax sets a field", "a page in a new folder links to it", "the page is removed, and written again" (which allows the 404 alone)
- `ac122a_the_message_names_what_changed_…_a_write_of_the_same_bytes_sends_nothing`: page, "the message names what changed, holds none of its text, and the same bytes send nothing"
- `ac122b_the_block_that_changed_is_marked_…_shown_on_request`: page, "a page with no news has no mark", "each block that changed is marked, …" (four of its five changes, at once, each with what it was); the fifth, two sentences of one paragraph, in "what a page is read as is marked where it stands"; what each was is shown for all five
- `ac122b_an_added_block_…_and_a_removed_one_leaves_a_line_that_shows_it`: page, "what is added is marked, …", "what is removed leaves a line where it was, which shows it"
- `ac122b_what_stands_around_the_body_is_marked_too_and_a_mark_outlives_the_next_change`: page, "what stands around the text is marked too, …"
- `ac138i_what_a_page_is_read_as_is_marked_where_it_stands`: page, "what a page is read as is marked where it stands" (step, title, reason, status, due, tags, item), "a decision of another day is marked whole", "what is added is marked, …" (the decision), "what is removed leaves a line …" (the decision), "a line of the log is new in the history", "a decision removed from those behind Show more is told too"
- `ac122c_on_the_day_a_pick_new_or_read_differently_is_marked_until_read_or_left_and_one_gone_leaves_no_line`: day, "a new pick is marked, …", "a pick that is gone leaves no line", "marks are marked as read", "a screen that was left has no mark"
- `ac137h_a_row_new_or_read_differently_is_marked_in_the_group_it_is_in_now_and_in_the_lists`: day, "a row that moves is marked in the group it is in now", "and in the lists, where a new row opens its page"
- `ac122d_a_change_out_of_view_moves_nothing_and_a_line_offers_to_show_it`: far, "a change above what is read moves nothing, …", "a change below it neither", "a page's own change is told by its one line"
- `ac122d_a_pick_that_changes_out_of_view_…`: far, "a pick that changes out of view moves nothing, …"
- `ac122d_the_lines_of_many_pages_cover_nothing_of_the_end_of_the_page`: far, "the lines of many pages cover nothing of the end of the page"
- `ac122d_a_change_to_a_page_the_screen_does_not_show_is_a_line_that_opens_it`: day, "a change to a page it does not show moves nothing, …"
- `ac122c_a_mark_read_while_a_change_is_on_its_way_stays_read`: day, the step of that name
- `ac146g_a_markdown_file_that_is_no_page_keeps_its_words_and_is_marked_as_read`: programs, "a markdown file that is no page keeps its words, …"
- `ac122e_a_store_locked_while_the_browser_is_open_replaces_every_screen_with_the_locked_page`: lock, "every screen gives way to the locked page, …", "every screen waits for an unlock, …" (it comes back), "the day locks again"
- `ac122e_an_answer_on_its_way_when_the_store_locks_brings_nothing_back`: lock, the step of that name
- `ac122e_a_page_still_loading_when_the_store_locks_never_shows_what_it_read`: lock, the step of that name
- `ac133b_every_screen_waits_for_the_unlock_and_shows_with_no_reload_when_it_ends`: lock, "every screen waits for an unlock, …"
- `ac122b_marks_and_lines_read_in_light_and_dark_at_700_pixels`: light: page, "every sort of mark, … reads in light at 700 pixels", and day, "a mark and a line read in light at 700 pixels"; dark: dark shapes, "the day, with a mark and a line, at 700 pixels" and "a page, with every sort of mark opened, …"
- `ac142a_a_screen_not_there_within_300_ms_shows_its_shape_until_it_is_and_no_sooner`: light shapes, "the first load shows the day's shape after 300 ms, …", "a quick screen never shows its shape", "a list shows its shape, then comes", "a page its own, …", "the day its own"
- `ac142b_when_the_run_ends_a_line_over_the_screen_says_since_when_…`: day, "a run that goes on says nothing of its end", "a line over the screen says since when the run has ended, …", "another run is followed anew"
- `ac142b_the_line_stays_in_view_of_a_reader_far_down_the_page_…`: far, "the line that the run has ended stays in view, …"
- `ac142b_far_down_a_sheet_the_line_covers_no_part_of_its_sections_…`: far, "far down a wide sheet …", "and of a narrow one"
- `ac142b_a_locked_store_no_longer_followed_does_not_say_it_opens_by_itself`: lock, the step of that name
- `ac142b_a_run_that_ends_over_a_screen_of_no_store_…`: lock, "a run that ends over a screen of no store says so, …"
- `ac142c_a_path_that_holds_a_backquote_is_told_apart_from_the_words`: programs, the step of that name
- `ac142a_a_page_awaited_offers_no_session_until_it_is_known_to_be_one`: with no hc, light shapes, "a quick screen …" (sessions are off), "a page its own, …", "the shape of a page, …"; with hc, dark shapes, "with hc a page offers a session", "the shape of a page, …"
- `ac142e_the_shape_and_the_line_read_in_light_wide_and_in_dark_at_760_pixels`: light shapes and dark shapes, "the shape of a list reads", "the shape of a page, …", "the shape of the day", "the day / a page / a list, once the run ended"
- `ac143i_a_change_shows_at_once_in_its_groups_and_the_side_bar_unmarked_and_marked_in_another_window`: own, its first seven steps
- `ac143i_a_change_shows_in_its_own_window_before_any_news_of_the_store_comes`: own, "a change shows in its own window before any news …", "and so does a page's status"
- `ac161b_a_row_another_program_writes_while_the_app_saves_another_is_marked`: own, the last step
- `ac156h_a_store_s_first_task_and_one_after_a_lock_show_on_the_open_page`: tasks, "a store's first task …", "a lock takes it away, …"
- `ac156h_a_task_changed_by_a_command_or_in_another_window_shows_on_the_open_page`: tasks, "a task added by a command …", "a task changed by a command, …"

What holds each test of `tests/tests/web_day.rs` that went (30 tests, now 11). Rows are asked of `/api/day` with no browser: *groups* (`ac137a_ac137b_ac137d_each_item…`), *dates* (`ac137e_what_has_a_date…`), *sentence* (`ac137c_ac137f_one_sentence…`). Walks: *light* (`ac137c_ac137h_ac137i_…light_and_wide`), *dark* (`ac137c_ac137i_…dark_and_narrow…`), *drawn* (`ac137a_ac137d_ac137e_ac137f_ac137g_the_day_is_drawn…`). Each step of *drawn* that changes the store holds what is on the screen (the sentence, each row, each count, dates and limits) against the server's own words, so a word a row holds is a word drawn.

- `137a the picks stand in one sheet…`: *drawn*, steps "the picks stand in one sheet under their groups, in order, each with its count" and "the rest of each group is behind its Show more"; *groups*, row "four groups, two picks"
- `137a a project due tomorrow is soon…`: *groups*, row "due tomorrow, with no setting of dates"
- `137a a due soon past seven days and quiet work picked…`: *groups*, row "due soon past seven days, and quiet work, picked"
- `137a a due lead past seven days is soon…`: *groups*, row "in its lead past seven days, picked or not"; the button in *drawn*, "the rest of each group is behind its Show more"
- `137b a meeting of today is picked before all that is not late…`: `ac137b_…in_the_text_and_the_document`; the page in *groups*, row "a meeting of today"
- `137b the manual a store holds…`: kept as it was
- `137c a row has its title, one second line and one time`: *light*, step "each row has its title, one second line and one time" (17 rows); the colours in *light* and *dark*, step "what is late, soon and neither has its colour"
- `137d what the sheet does not hold…`: *drawn*, step "what the sheet does not hold stands once in one of two lists…"; *groups*, row "what the sheet does not hold", now with every word of each row
- `137e coming up has what has a date…`: *dates*, row "what has a date"; *drawn*, step "six dates are coming up, then Show more"
- `137e a date of several is written once`: *dates*, row "a date of several"
- `137e a review still to be scheduled today…`: *dates*, row of that name
- `137f one sentence under the date…`: *sentence*, its first five rows; where it stands in *drawn*, each step
- `137g how much you carry…`: *drawn*, step "how much you carry has each limit, and how much is over it in amber"
- `137g about your store is there only for a source's token…`: a test of that name, asked of the server; *drawn*, step "about your store says what a source's token does and what to type"
- `137g the page says neither the balance…`: `ac137g_the_page_is_told_neither…`, over the whole answer
- `137i the groups, order, dates and words come from the server`: *groups*, row "by due date"
- `137i the day reads in light wide and in dark narrow…`: *light* and *dark*, step "the day reads, what is beside the sheet…"
- `137h the whole row opens its page…`: *light*, step "the whole row opens its page, and one with no page opens nothing"
- `137i the whole day is reached by keyboard alone`: *light*, steps "the End key brings the last row of a low window into view" and "Tab reaches each control"
- `137b the day's own text…`: kept as it was
- `137a a clean store shows only the date…`: *drawn*, step of that name
- `137b a meeting of today stands in soon though an older one was never closed`: *groups*, row "a meeting of today, an older one never closed"; its reasons in `ac137b_…in_the_text_and_the_document`
- `137a what is owed or in focus and due within seven days…`: *groups*, row "owed or in focus, and due within seven days"
- `137f work in its lead past seven days…`: *sentence*, row "in its lead past seven days"
- `137a a focus area no pick shows…`: *groups*, row "an area in focus that no pick shows"
- `137e a milestone of a page that is not work…`: *dates*, row of that name, over the whole answer
- `137c a person is named by their own page…`: *sentence*, row "two of one first name, and a project of a person's"
- `137e a review says whose it is`: *dates*, row of that name
- `137f with no pick the day says so above…`: *drawn*, step "with no pick the day says so above what no pick shows"; *groups*, row "no pick"
- `137a quiet work due beyond what counts as soon…`: *groups*, row of that name

What holds each test of `tests/tests/web_find.rs` that went (16 tests, now 8). "the box" is the walk `..._the_box_opens_over_each_screen_...` (light, 1440), "typed" the walk `..._what_is_typed_goes_in_the_body_...` (dark, 760), "locked" the walk `..._a_store_locked_while_the_box_is_open_...`, "session" the walk `ac135e_a_session_gets_both_keys`; "rows" are asked of `/api/find` with no browser.

- `135e a button and either key open the box over the screen and escape gives the focus back`: the box, "its button opens it…" and "either key opens it over each screen…"
- `135e neither key opens the box while something is typed in a field`: the box, "neither key opens it while something is typed in a field"
- `135e a session gets both keys`: session, its three steps
- `135f it finds by title and file name…`: rows of `135f what is found holds every word…` (HARBOUR cafe to projects); that rows and none are drawn: the box, "a row says its title and its line…", and "the words that find nothing…"
- `135f open pages come first…`: the same test, rows PORT, port pl, plan port
- `135f arrow keys choose and enter opens and at most twenty…`: the box, "twenty are shown with how many more…" and "Enter pressed before the answer…, and so does a click on a row"; the twenty and "And 3 more" also a row (going)
- `135f the page chosen stays chosen when the answer… comes after the arrow key`: the box, step of that name
- `135f enter opens the page chosen even when the late answer no longer holds it`: the box, step of that name
- `135g with nothing typed it shows the six worked on last…`: rows of `135g with nothing typed it holds the six…`, with what is told of `/api/side`, `/api/changes` and `/api/page`; that they are drawn, go with a word and come back: the box, "with nothing typed it shows what was worked on lately…"
- `135h a row has the title and the page above or the summary…`: rows of the test of that name, and that nothing else of a review is told; each kind of line drawn: the box, "a row says its title and its line…"
- `135i what is typed goes in the body with the token and is kept by neither side`: typed, "what is typed goes in the body alone…", "nor is it kept once the box is shut…", "nor once it opened a page…", and what is asserted once the run ended (its output, the store, the files)
- `142b once the run ended the box says so`: typed, "once the run ended the box says so"
- `135i of a locked store nothing is found`: rows of `135i of a locked store nothing is found and nothing is told`; locked, "loaded again, the box says that nothing is found…"
- `135i a store locked while the box is open takes what was found away`: locked, "the lock takes it away and leaves the words"
- `135e no WCAG violation in the box in light or dark`: nothing typed, rows, and none at 400 px: the box (light, 1440) and typed (dark, 760, by the two shapes AGENTS.md names), three steps each
- `147a when nothing is found the words can be captured`: the box, "the words that find nothing are captured…"

What holds each test of `tests/tests/web.rs` that went (25 tests, now 10). Walks: **Address** (`..._an_address_opens_pinax_once_for_its_run_alone`), **Locked** (`..._a_locked_store_shows_nothing_until_it_is_wholly_unlocked`), **Unlock** (`..._an_unlock_that_opens_nothing_leaves_the_locked_page_and_one_that_ends_is_followed`), **Cloned** (`..._a_store_cloned_while_it_serves_is_read_as_it_is_on_the_next_load`), **Waiting** (`..._while_a_screen_waits_for_an_unlock_the_app_opens_and_refuses_as_at_any_time`). Table: **Closed** (`ac142c_what_keeps_a_store_or_a_page_locked_says_what_to_type`), asked of the server.

- `ac120a_it_prints_the_address…`, `ac120a_the_port_is_the_one_given…`, `ac120a_the_default_store…`, `ac120c_it_listens_on_the_loopback…`: kept as they were (no browser)
- `ac120c_a_request_without_the_token_or_from_elsewhere…`: Address, "its address opens the day, and is told to nobody" (no request holds the key) and "what holds the store's text is refused without the token or from elsewhere"
- `ac120c_every_answer_is_checked_and_carries_the_policy…`: Address, "every answer is checked and carries the policy, and none sets a cookie" and "the side bar folded is the one cookie, and holds no token"
- `ac120c_the_token_ends_with_the_run`: Address, "the token ended with its run, and the new address opens the day"
- `ac120h_reloading_keeps_the_page_open_and_a_used_address…`: Address, "its address opens the day" (the key leaves the address bar), "a reload keeps the page open, twice", "the address used again says how to get back in", "and a reload after it opens the day", "in another window the address used says so…", "with no key it says how to get in"
- `ac120d_a_locked_store_says_so_with_its_remedy_and_the_page_follows…`: Locked, "a locked store says so, with what to type", "unlocked, it opens by itself and at a load", "locked again, it says so again"
- `ac120d_a_store_cloned_while_it_serves…`: Cloned, its first three steps
- `ac120d_a_load_waits_for_an_unlock_still_decrypting…`: Unlock, "a load waits for an unlock still decrypting" and "an interrupt waits for neither"
- `ac120d_no_store_says_so…`: Cloned, "no store says so, and how to have one, dark and narrow"; Waiting, "where there is no store it says so, light and wide"
- `ac120d_a_store_not_encrypted_is_read…`: Address, "its address opens the day" (its store is one)
- `ac133a_while_a_screen_waits… the_app_opens_in_that_browser_and_in_another`: Waiting, its first four steps
- `ac133a_a_request_without_the_token_is_refused_while_a_screen_waits…`: Waiting, "both show the change once the unlock ends" and "a request without the token, or from elsewhere, is refused while a screen waits"
- `ac133b_an_unlock_that_ends_with_the_store_still_locked…`: Unlock, its first three steps
- `ac133c_a_store_half_unlocked_is_never_shown…`: Locked, "an unlock still asking for its key is not waited for", "a store half unlocked is waited for…", "nor is a page of it shown…", "it is shown with no reload once the unlock ends"
- `ac142c_no_such_page_says_where_it_looked…`: Address, "where no page is, it says where it looked and leads to finding one"
- `ac142c_a_locked_store_says_what_to_type…`: Locked, "a locked store says so, with what to type" (`--unlock`) and "unlocked, it opens by itself"; Closed, rows "unlocked, its filter not required" and "… and without its hook"
- `ac142c_what_an_unlock_alone_does_not_open…`: Closed, rows "locked, without its hook", "unlocked, but for one page", "where git does not run"; the page's screen is drawn in Waiting, "a page still locked says so on its screen"; two commands are drawn in the steps of no store
- `ac142c_a_page_asked_of_a_run_that_has_ended…`: Address, "a page asked of a run that has ended says so" and "the token ended with its run…"
- `ac142c_a_store_being_unlocked_and_no_store…`: Waiting, "a load waits too, and has the app's files" and "where there is no store…"
- `ac142c_an_address_that_does_not_open…`: Address, "in another window the address used says so…" (no bar over it) and "with no key it says how to get in"
- `ac142d_with_no_token_a_page_there_and_one_there_is_not…`: Address, "in another window the address used says so, and tells no page that is there apart"; Locked, "it names neither a page there is nor one there is not"
- `ac142e_each_screen_reads…`: light at 1440: Address (no page of a long name, address used), Locked (locked, unlocking), Waiting (no store); dark at 760: Unlock (locked, unlocking), Cloned (no store, no page of a long name, address used)

### ST175: Loop LXI: what the walks found is written down, and the shares know their times

ST171 to ST174 rewrote tests alone, so what they found and how long the new tests take could not be written where they belong. It is done once, after the last of them. Until then CI's shares place the new tests by count, since they have no measured time, and long walks can fall together in one share.

- **AC175a** `doc`: D-058 gives what each of the four found, from their sections here.
- **AC175b** `check`: `scripts/test-times.json` holds a measured time for every browser test of the files the four wrote again, and none for a test that went. The pull request names the CI runs the times came from.

- **Refactor**: every test and what it proves stays; the new tests' times are added, by `scripts/test-times`, and those of the tests that went are deleted.
- **Design**: none: no screen changes.
- **Size**: XS
- **Risk**: medium: `scripts/` is CI's; of it the times alone change, which place tests in CI's shares and decide nothing else.
- **Status**: done
- **Depends on**: ST171, ST172, ST173, ST174
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test/dev-shares.test.mjs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST176: Loop LXII: CI compiles the unit tests once, restores its cache beside Nix, and shares six ways

Each of CI's Linux shares compiles every crate's unit tests, which take ten seconds to run, and waits for Nix before it restores its compile cache. In a trial of 2026-12-26, five pairs of runs begun together, the four changes below took a run from a median of 342 s to 246 s, faster in every pair by 82 to 137 s, with the same 2,441 tests run once each. The compile of the tests fell from 75 to 28 s in every share but the first, and the time before the check from 66 to 44 s. Its commits, `fb8ad3fa`, `738350fb`, `68797842` and `985b0025` on the branch `trial/ci-steps` of this clone, are the start of the build.

- **AC176a** `test`: the crates' unit tests are built and run in share 1 alone, and every other share builds the black-box tests alone. For any number of shares, the shares together hold every test of the workspace once.
- **AC176b** `test`: share 1's load counts the unit tests' times and what building them takes it longer, and `scripts/test-times` works that out from CI's reports.
- **AC176c** `test`: CI runs six Linux shares, and `check (linux, nix)` passes only when all six did, so the ruleset stays as it is.
- **AC176d** `test`: the workflow restores the compile cache while Nix installs and the dev shell is fetched, and its key holds what pins the compiler, `flake.lock`. A run that restores nothing (documents alone, the loop's own files alone, a merge that compiles nothing) still passes, as the trial's three such runs did; the pull request names them.
- **AC176e** `test`: only share 1 of a push to `main` saves the compile cache, and it builds first what every other share builds, so the cache holds what each needs. The first warm run after the landing shows it: no share compiles a crate of the registry, which the loop's `ci` step records of the next story's run.
- **AC176f** `test`: a check job may take 15 minutes. The first runs after this one start with no cache, and a share 1 with none took 519 s of the 600 allowed: stopped, it saves nothing, and every later run stays cold. ST218 made it 40: with no compile cache each library is now compiled optimised, which took more than 15 minutes on a slow runner.
- **AC176g** `test`: health judges a run of CI against runs of as many Linux shares alone. Until five warm ones of six are recorded it has no baseline for them, says so and flags none, so the slower runs of four shares hide no slowdown.
- **AC176h** `doc`: the texts that say four shares, or what share 1 runs, say what is.

- **Design**: none: no screen changes.
- **Size**: S
- **Risk**: medium: a test left out of every share would go unseen; the trial's reports and AC176a show each in one.
- **Status**: done
- **Depends on**: ST159
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST177: Loop LXIII: the browser keeps the app's own files, and a test's page costs less to load

Every page a browser test opens fetches the app's script and stylesheet again, 1.9 MB, since the app tells the browser to keep nothing, and the harness then copies both out of the browser though almost no test reads them. The 299 browser tests of `main` at c37a66cc, measured on 2026-12-26 with and without what is below, three pairs of runs in turns, took 27% fewer instructions, 28% less CPU and 23% less time.

- **AC177a** `test`: the app's script, stylesheet and icon, whose names change with their bytes, are answered as kept for good. Every other answer, the page itself and all that holds a store's text among them, is still answered `no-store`, one refused and one not found too.
- **AC177b** `test`: a page opened again in a window asks for neither file again.
- **AC177c** `test`: the harness reads the body of the script or the stylesheet only when a test asks for it, and a test that asks gets it whole. Every other answer is held as it is today.
- **AC177d** `doc`: D-058 says that the tests' browser runs scripts without V8's optimising compilers, which a page that lives a second or two pays for and does not use (6% of `web_page`'s CPU over five rounds), as `tests/driver/browser.json` has it.
- **AC177e** `test`: the test of the browsers' CPU (ST169) compares its two figures at the coarser one's precision: it failed on GitHub with 3.09 s against 3.091 s, one counted in hundredths, in a run whose change had nothing to do with it.
- **AC177f** `doc`: D-056 says that every answer that holds a store's text is `no-store`, where it says every answer is, and that the app's two built files are the exception.
- **AC177g** `test`: while the store is locked, what changed in it is told with no page named, to a page opened after the lock too. Slow loads hid this: with the files kept, `web::ac120d_a_locked_store_says_so…`, as it was at 24d8e9d0, was told the path of a page in 9 runs of 30.
- **AC177h** `test`: a test that interrupts the server itself takes `ERR_EMPTY_RESPONSE` for what it takes `ERR_CONNECTION…` for, that nobody answers any more, and only from then on. With the files kept the browser opens fewer connections, and says it so in most runs of three tests (`web::ac120a_ac120c_…`, `web_live::ac122d_ac142b_…`, `web::ac120d_ac133b_ac142e_…`). So it holds of every test that interrupts it and hears what the browser complains of, `web_find.rs`'s too, which takes `ERR_CONNECTION_REFUSED` alone. The pull request says how often each of them passed of 20 runs.

The commits `46f2240a`, `8d368ec2` and `c49ca0fa` on the branch `trial/cheap-loads-now` of this clone are the start of the build. A shorter wait between two looks for a text was measured too, saved nothing and is left out.

- **Design**: none: no screen changes.
- **Size**: S
- **Risk**: medium: a store's text the browser keeps would outlive the session; AC177a names the files that may be kept and holds every other answer to `no-store`, and AC177g keeps a page's name from a locked store's answers.
- **Status**: done
- **Depends on**: ST169
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/asks_web.rs tests/tests/web_live.rs tests/tests/web_find.rs tests/tests/browser.rs tests/tests/harness.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web server adapter; Command line (composition root); Build and verification

### ST178: Loop LXIV: the loop's tests run in half the time, and not for a story's text

The loop's 84 test files take some 760 s one after another. CI runs them three at a time in one job, 4 min 13 s of the 4 min 20 s that job took on 2026-12-26 (run 51915392850), so a change of the loop waits for it alone. And a change to this epic's text runs them all, though only two of its tests read it, both in `pointers.test.mjs`: each story and each change to the specs here paid for all of them, on the desk and in CI.

- **AC178a** `test`: a change that touches of the loop's paths nothing but this epic runs none of the loop's tests, on the desk or in CI, and says why. The checks that read a document still run on it. Any other path of the loop still runs them all.
- **AC178e** `test`: what those two tests refuse, in any epic, `scripts/dev epic problems` refuses, which the gate asks of every change to the specs: an open story with a `Read` line or a "Brain's behaviour" line, and `brain.py` in an epic's Reference. The two tests go.
- **AC178b** `test`: CI runs the loop's tests in two jobs on Linux, which together run each file once, and `loop tests (linux, 1/1)`, the name `main` requires, passes only when both did, so the ruleset stays as it is. One that was skipped, cancelled or failed does not pass it. In the pull request's own CI run each of the two takes at most 2 min 10 s, half of today's 4 min 20 s, and the pull request gives both: files dealt more evenly, or a long one split (`send.test.mjs` takes 51 s), are means to it.
- **AC178c** `test`: a job that runs only the loop's tests runs as many files at once as it has cores. Beside a check's other parts it leaves one, as today.
- **AC178d** `doc`: AGENTS.md, the loop's README and D-038 say which changes run the loop's tests and that two jobs do.

- **Design**: none: no screen changes.
- **Size**: S
- **Risk**: medium: a test of the loop left out of both jobs, or a path wrongly taken for text, would let a broken loop land; AC178a, AC178b and AC178e hold each.
- **Status**: done
- **Depends on**: ST170
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST179: Loop LXV: findings are mended while CI still runs

`send` ends when CI and every reviewer have answered (D-069), so findings lie unread while CI finishes. On 2026-12-26 the reviewers had answered 1 to 2 min 24 s after the push, and the builder was given their findings 1 min 55 s to 3 min 44 s later, in all three rounds of ST170 and ST176 that had some. The whole of ST170 took 19.5 min. The next push starts a new CI run whatever the old one says, so nothing is gained by the wait.

- **AC179a** `test`: when every reviewer a round called has answered and any finding is open, `send` ends there with the findings as one list, says that CI still runs on that head, and lists the jobs that failed so far. With no finding open it goes on following CI, as today.
- **AC179b** `test`: before the fixes are pushed, `send` takes up what the older head's CI has answered. A job that failed there, whose failure the fixes' gate has not run again, is said once, as part of the same round: `send` pushes nothing, names it and ends as it does with findings open, the pull request's head as it was. Run again, it pushes whatever was done about that job. A run still going is not waited for: the push ends it, and the new head's run answers for it.
- **AC179c** `test`: a change lands as today, only on a CI run that passed whole on its exact head. A run ended by a push is no red run and no round of its own in the report.
- **AC179d** `test`: the closing reviewer starts as soon as the fixes are pushed, beside their CI run, and waits for no run, the first one ended by that push or not. Its brief gives the times of the older run's jobs that had ended and names those that had not, whose added time it is not asked about: health, which sets each run against its baseline, answers for them once the story lands.
- **AC179e** `doc`: D-069 says so in its third and seventh decisions, with what is given up: a failure only the ended run would have shown is met in the next one, and added time in a job that had not ended is seen after landing. The loop's README, the build skill's steps of sending and fixing, the review skill, AGENTS.md ("CI and check time") and AC75, where they speak of CI's first run, say the same. The pull request gives, once, the minutes between the last reviewer's answer and the end of `send`, before and after.

- **Design**: none: no screen changes.
- **Size**: S
- **Risk**: medium: it changes when the loop's one sending command ends; what lets a change land stays as it is, held by AC179c.
- **Status**: done
- **Depends on**: ST159
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST181: Loop LXVI: test CPU is compared as measured, and the loop rests for ten stories

Health and the retro read each test's CPU divided by a speed factor: how long a small hashing job took just before the check. The factor was to even out power settings. With several builds on one machine it adds noise instead. The last gates of ST171, ST173, ST174, ST176 and ST177 ran the same 2,041 tests within 13% of each other as measured, and 93% apart once divided, where growth of 25% raises a flag.

The rest is what was decided with it on 2026-12-26 (P96 and P98): the loop's own stories pause, and the trial of two builder models is over. The limit of three builds at once goes too: it was set by hand while each build still ran the whole suites here, which none does now (D-069), and four built side by side that day.

- **AC181a** `test`: the gate, the report, health and the tally give and compare the CPU of tests and suites as measured, and nothing divides it. The speed factor and the job that times it are gone from the check, the records it writes from now on and the texts. A record written before is still read, by the CPU it holds as measured. The desk's times that the check's shares are dealt by are as measured too: `scripts/test-times` divides none, and those already in its file are measured again by the story.
- **AC181b** `test`: a run is set only against runs of the same machine in the same power state, and a run whose state is not known against none. A published record tells the state apart by an identity made as the machine's own is, and never names it.
- **AC181c** `test`: the trial of Sonnet 5.6 beside Opus 5.6 is recorded as ended on 2026-12-26, with the builds it read and why: a later defect in ST137, and no second change of what is measured while the loop's own is new. Every story is briefed to the configured builder, Opus, and health asks for no decision on the trial.
- **AC181d** `doc`: the drive skill says that no story whose Contexts name Build and verification alone starts until ten stories that name another context have landed after this one, but for a fault that stops a build or has the loop judge one wrongly.
- **AC181e** `doc`: the drive skill says that as many stories build at once as change different files, in place of three, while the machine's load stays under its cores: past that a run is noisy and is judged by nothing. Each landing also has the others brought up to date and run in CI again.
- **AC181f** `doc`: D-037 names what a record now keeps of a machine: the identity of its power state, in place of the speed factor, and why that identity, made with the clone's own secret, tells nobody the state.

- **Design**: none: no screen changes.
- **Size**: S
- **Risk**: medium: it changes what health flags, and what is published of a machine, which cannot be taken back; no check, reviewer or rule of landing changes.
- **Status**: done
- **Depends on**: ST179
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST192: A pull request stands open with the next release's version and changelog

Who wants to make a release reads one pull request: its number follows from the commits, and its changelog from a line each story wrote. It waits there until a release can be installed (ST194), and is not merged before.

It is the way Pinax is worked on that changes: what a commit and a story hold, and what CI does after a merge. How a release is made from it is EP21's.

The driver is told when such a job fails: the one this adds, and the two there are, which run after a merge with nobody waiting for them.

- **AC192a** `check`: `scripts/dev check` fails on a commit since `origin/main` that is no Conventional Commit, and names it, by an established linter with the types this repository uses. A merge commit is let through.
- **AC192b** `check`: `scripts/dev check` fails when what a release holds changed since `origin/main` with no note of it, and says how to add one. A note is a file of its own, named by the story, a line in the words of who uses Pinax, of one kind: new, changed, fixed or removed. A change nobody who uses Pinax meets says so in one named by the story too, which the changelog leaves out.
- **AC192h** `test`: `send` titles a story that changes nothing a release holds with `build` where it would be `feat` or `fix` today, so that it raises no version: `build(site): The site shows Pinax at work in videos`. A release holds the program, the web app, the agent's skill and the Nix folder, as D-077 lists them; a story that changes one of them keeps its type and is the one asked for a note. A story that changes none, but a manifest, a lock file or the flake, keeps its type when it wrote a note for who uses Pinax, as one that mends a fault by a newer library does, and is `build` when it did not.
- **AC192i** `test`: a story with a commit marked `!` is titled with `!`: `fix(gate)!: <the story's title>`.
- **AC192c** `person`: after a merge into `main` a pull request stands open with the next version in `Cargo.toml` and `Cargo.lock` and the notes gathered into `CHANGELOG.md`, their files gone, and the next merge renews it. The checks `main` requires run on it. A story that changes nothing a release holds opens none and raises nothing.
- **AC192d** `person`: a pull request whose title is no Conventional Commit has a red check. Until the key of the GitHub App that opens it is stored (D-077), the job says that it waits for the key, and passes.
- **AC192f** `test`: `drive/pulse` tells how the last run on `main` ended of each workflow that runs after a merge and that nothing waits for: the site's, the Mac package's and the release pull request's, each in the form of `main`'s CI line: `site: last run failure at 1a2b3c4d5e6f, begun 12 min ago: <url>`.
- **AC192g** `doc`: the driver's skill says to look at a red one as at a red CI run, while builds go on: its log is read, a job that got no runner is run again and any other is fixed. The Mac package's that got no runner is left to the next hour's run, as today.
- **AC192e** `doc`: AGENTS.md says that a story writes its note, and that a change which breaks a command, a file or a contract is marked `!`; the builder's instructions and the general reviewer's ask for both. The decision record says, step by step, how the App is made and its key stored.

- **Design**: none: nothing on a screen
- **Size**: M: the pull request of a release, the titles its number follows from, and the driver told of the jobs that run after a merge. It takes three programs of others, the most a story here has: each is configured and none is written, and without the linter, the notes or the titles the pull request's number or its text is wrong. The driver's look stays in: it is a line for each such job, and the one this adds would fail with nobody told.
- **Risk**: medium: it changes CI, the loop's instructions and how `send` titles every later story, which decides the version, and gives a program of others leave to write to a branch of this repository.
- **Status**: done
- **Depends on**: ST186
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test/drive-pulse.test.mjs .claude/skills/pinax/test/title.test.mjs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST201: A build waits for what matters: a test that fails now and then is caught first, and GitHub's own failures are no fault of its

A build is held up less, and only by what it did. On 2026-12-26 builds were sent another round by tests that fail now and then, none of them their own, and one by a job that GitHub gave up on while it was being set up.

It takes P101, P103 and P104, and of P102 the grouping of the planted faults: the keyboard goes through every page of the site as before. P100 is dropped. Each was decided on 2026-12-26.

A test that fails now and then:

- **AC201a** `test`: once a story is sent, each test of the browser it adds or changes is run 20 times beside its reviewers, by `scripts/dev test --repeat`. One that fails once stops the landing, named with how often it failed. A story with none runs nothing, and the report says how long it took.
- **AC201b** `test`: a test that failed and then passed on the same code, in a gate or in CI, is kept in the report by name as one that fails now and then. `tally` lists each with the builds it failed in, and the retro's brief asks for those not put right since. Nothing runs a failed test again by itself.

GitHub's own failures:

- **AC201c** `test`: a job that ended before a step of ours ran, with no runner, given up on or cancelled by GitHub, is no red run of the change. `send` asks for it again once and waits for the new answer. The second time it stops and says so, as it does today for a job no runner took. A run asked for again by hand is looked at again too.
- **AC201d** `doc`: when `main` moved while a sent story's findings were being fixed, `send` asks for a rebase and a gate before it takes the fixes, and the builder's skill says that no rebase is made here once a story was sent. The skill says it as `send` does: a rebase here before fixes are sent, and none while a change that has passed waits to land, which GitHub brings up to date.

Less that holds a build or is kept for little:

- **AC201e** `test`: a low finding of the closing reviewer asks for no answer and holds nothing: the report and the pull request's text have it as noted. With a medium or a higher one in the same read it may be fixed in that round. The other reviewers' low findings stay as they are.
- **AC201f** `check`: the tests of the site's check plant the faults that touch different things in one tree, and each is still named in words of its own. What each proved is proved.
- **AC201g** `check`: the site's check no longer judges the workflows, and its two tests of that are gone. That `main` alone publishes is held by the `github-pages` environment, which on 2026-12-26 lets only `main` in. The criteria of the site's stories that said otherwise say so, and D-074.
- **AC201i** `doc`: what says otherwise today is put right: D-062 and the loop's README on the answer each finding is owed and on fixes that land unread, D-062 saying too that the retro looks at the noted findings again, and AGENTS.md's row of the site's check.
- **AC201h** `test`: `health` counts a measure as crossed only with five builds or more of its size and risk among those it looks at, and prints the others as too early to say. S medium is measured against its last eight builds, with their figures in the config.

- **Design**: none: nothing on a screen
- **Size**: M: small changes of the loop's scripts and of one check. Each alone would cost a build of its own, and most are in `send`, the report and the tally.
- **Risk**: medium: it changes what may stop a landing, and what no longer does.
- **Status**: done
- **Depends on**: ST200
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification; Site

### ST205: A build does no work twice, its minutes are those it worked, and a release waits for a Mac by itself

Takes P105 and P106, accepted on 2026-12-27, and two faults met that day. Over the last 20 builds 22 gates began on a `main` that had already moved, and each ran whole to be refused at the push: about 58 minutes. A build that worked 24 minutes was counted as 606, since its report was written the next morning. The release of 0.3.0 was run again by hand twice, since GitHub had no Mac for the job that tries it. And the formatter's check does not see the black-box tests, which a build script names: a badly formatted line in one passes.

- **AC205a** `test`: the gate asks where `main` is before it runs anything. When the change does not hold its tip, and is not sent yet or has fixes to send, it runs nothing, says that `main` moved, names the rebase and exits 1; `next` says the same before it names the gate. A change that has passed and only waits to land is not refused. With no network the gate runs as today and says that `main` was not asked. The push refuses as today what moved while the gate ran.
- **AC205b** `test`: `send` writes the report once it has merged. The builder's last message stays as it is.
- **AC205c** `test`: a landed build's minutes end at its merge. A stretch longer than an hour in which no request, step or command of the run was going is left out of them, and the report says how long it was. A long command, as a set of repeated tests, is work and is counted. For a build already landed the tally and `health` end its minutes at its merge, which its record holds. Its idle stretches are left out only where its transcripts are still there, and it is named where they are not.
- **AC205d** `test`: when a job of a release ends because no machine took it, the release's run asks for what is missing again by itself, at most five times, and publishes as soon as all of it passed. A job that ran and failed is not asked for again. After the fifth it stays a draft, and the run says how it is started again.
- **AC205e** `test`: `scripts/dev check` fails on a black-box test file, `tests/tests/<name>.rs`, that rustfmt would change, and names it. The command that formats the workspace formats them too. Those there today are formatted in a commit of its own, with nothing else in it.
- **AC205f** `doc`: the skills and the loop's README say when the gate refuses for a moved `main`, who writes the report and what its minutes are. D-077 says that a release asks again for a machine, in place of the run by hand. AGENTS.md's row on formatting has the command.
- **AC205g** `person`: at a release for which GitHub has no Mac at first, it is published with nobody running anything again.

- **Design**: none: nothing on a screen
- **Size**: M: four small changes with nothing in common but the tools a build and a release use. They stay together since each is a few lines and their tests, and one build costs less than four.
- **Risk**: medium: it changes when the gate runs, and what runs again before a release is published.
- **Status**: done
- **Depends on**: ST201, ST204
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/install.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST210: What was settled before a story is written down, and a second way to do one thing is asked about

The design of EP22 went to review before it was settled: eight rounds and 45 findings, many on text that was then replaced. The driver's skill already asked for the design to be settled first, in words that nothing held. Three things in it were found by questions asked of it, by no reviewer: a page read up to four times a run, a check of each page's path against a case that is not met, and an optional part that gave three commands a second way to go. Agreed on 2026-12-28, with three faults of the loop met that day.

- **AC210a** `test`: a story has an `Agreed` line: the day, and what was agreed or the decision record that says it; or `follow-up: <what it mends>` for a fault of a landed story, or `proposal: <id>` for an accepted one. An open story without it, or with a day that is none, is a problem of its epic, so its change does not pass the gate. A done story needs none. The epics' index and the template hold the field with its three forms.
- **AC210b** `doc`: the sentence of AGENTS.md's rule 4 on a second way to do what the program already does takes its one exception, and says that an option, a fallback or a mode is such a way too: it stands only with a person's answer, dated, in the story or the decision record.
- **AC210c** `test`: the spec reviewer's brief asks of each story which commands would have two ways to go, and who asked for the second. The general reviewer's asks of each check, guard and fallback the change adds or touches who meets its case, and what it costs each command that does not.
- **AC210d** `doc`: the driver's skill says that a design is shown on one page before a story is written: what is kept where, what each command reads and writes, each second way to go, and what was left out. It says that a figure compares the whole time a person waits, never a part alone; and that what is meant to change what agents do is tried with it and without it, on the same requests, before the next story is built on it.
- **AC210e** `test`: when a change adds a decision record under a number that `origin/main` has taken, the gate says so before it runs anything long.
- **AC210f** `test`: in a story's build, as in a change to the specs already, a fix that changes the declaration after the architecture reviewer last read it is read by that reviewer before the closing read, whatever the finding it answers. A fix that touches only the rest of what that reviewer guards stays the closing reviewer's. D-062, whose first point said it starts no other, and the loop's README say so.
- **AC210g** `test`: the test that no record names a machine passes over a random name that only holds a processor's number among its letters and digits, and still fails on the number by itself.

- **Agreed**: 2026-12-28: a check that a story says what was agreed; a rule and a reviewer's question on second ways; a question on what each guard is for and costs; the one page, the whole time and the trial with and without in the driver's skill; and the three repairs
- **Design**: none: nothing on a screen
- **Size**: M: a field the epic reader holds, two questions in the briefs, the words that go with them, and three small repairs of the same scripts. One build costs less than several, and one reviewer reads them all in the loop's own files.
- **Risk**: medium: it changes what the gate refuses and when a reviewer is called.
- **Status**: done
- **Depends on**: ST209
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test xtask` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST215: The loop keeps no judge of its own changes, no trial of models, and one way to record a review

The tally says less and is worked out in less than half the time, and there is less of the loop to read and to test. Three reviewers read the loop on 2026-12-29; D-087 has what they found, what goes and what is given up. More than ten product builds have landed since the loop's own stories were put on hold (ST181), so this one may start.

What stays as it is: the health line, its baselines and what crosses them; CI's time and the suites'; the misses; when a retro is due, the questions it answers and what a proposal must carry; and every check of a reviewer's or a proposer's answer. This ends AC21, AC34, AC51, AC52, AC98b, AC98c, AC103c, AC117a to AC117f and AC181c; what AC20, AC24 and AC32 say of a judge or of a verdict on a role's model; what AC98f and AC167e say of a trial; and what AC23 says of `review record`, whose refusals the run makes.

- **AC215a** `test`: the tally, as text and as JSON, holds no verdict on a landed change of the loop and no comparison of what a proposal expected with what was measured, over builds on both sides of such a change. The retro's brief no longer speaks of one, and no guarantee named for the judge is among those a file enforces. The defects found in landed code are printed as before, under the decision `what a retro proposes against the defects that reach main`, and dollars against lines under `when a retro is due` alone.
- **AC215b** `test`: every story is briefed on the configured builder and every reviewer on its configured model, and nothing in the settings, a brief, a new report, the tally, health or what the driver is told is due speaks of a trial. A story whose earlier brief put it in one is briefed as any other. A past report of a trial is still read: a build that ran on another model is listed apart with what it ran on, and one on the configured model counts in its window's baseline and in health. A brief and a start fetch no records from the remote; the tally, health and the retro still do.
- **AC215c** `doc`: over the project's own records, the builds that count, each baseline, the health line, what is crossed and whether a retro is due are the same before and after. The change's description says so, by a comparison made on the same records.
- **AC215d** `test`: `review record`, `review brief`, `retro record` and `retro brief` are refused as any unknown step is, and the usage names none of them. A reviewer's or a proposer's answer is recorded by the run that starts it alone. Each reason for which an answer is refused today refuses it there, with nothing recorded after the second try, and each has its test. The gate and the run write the briefs they wrote.
- **AC215e** `test`: the measures of a role's model before and after its last change and of a story's spec weight are gone from the settings and the tally. A report left out of the figures, for its shape or its prices, is still named with why.
- **AC215f** `doc`: what nothing reads is gone from the loop's scripts, its settings and its tests' helpers, what this story leaves unread among it. What a report or a brief kept for these measures alone is no longer written. The change's description lists what went, and how many lines of code and of tests.
- **AC215g** `doc`: the tally's figures take at most half the time they took, on the same machine and the same records. The change's description has both times, and health's. A copy without the judge and the trials took 2.8 s against 8.7 s.
- **AC215h** `doc`: AGENTS.md, the loop's README, the epics' index, the skills of the retro, of the review and of the driver, the reader agent and the words at the head of the proposals' list describe the loop without these parts. The retro's skill has one command that briefs, starts and records. The driver's skill no longer has the hold on the loop's own stories, whose ten builds have landed.

- **Agreed**: 2026-12-29, D-087: delete the judge of past loop changes, the trials of models, the recording of reviews by hand, and the dead code with the measures nobody used
- **Design**: none: nothing on a screen
- **Size**: M: one outcome, that the loop holds less, in four parts that meet in the same scripts, tests and documents. Built apart, each would change them again.
- **Risk**: medium: it takes code from the tally and the brief, and from how a reviewer's answer is recorded, where a check lost would let a bad answer through; the tests of each check are kept, by the way that stays. No product code changes.
- **Status**: done
- **Depends on**: ST214
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST217: A build says where its minutes go, a reviewer reads the change itself, and an unfinished fix is not passed over

Four small changes of the loop, from the retro of 2026-12-29 and two older proposals (P81, P89, P108, P112). They meet in the reviewers' briefs, the report and the tally.

Medium builds went from 33 to 46 minutes and no record says in which step. A reviewer's brief prints up to 96 KB of the change; 11 of the last 17 builds were larger, and in the two last ones the general reviewer ran 21 commands each to read diffs and commits all the same. A medium finding answered as fixed was found unfinished by the closing reviewer, rated low, and landed (ST207). And a long file whose split was accepted is written down as one that stands whole. This ends AC31, and what AC150k and AC150l say of the fix of a medium finding.

- **AC217a** `test`: a build's report says how many minutes each of its steps took: red, each gate, each round of reviews with the reviewer that took longest, and the builder's own work between them. What ran at once is counted once, so they add up to the build's own minutes, which leave the wait for CI out as they do today. That wait is said apart: the time in which nothing but CI ran. The tally prints each step's median by size, under the decision `which step a retro's proposal on minutes works on`; a report from before is left out of it, and the tally says how many are. The shared records hold durations alone, never when a step began or ended (D-037).
- **AC217b** `test`: no reviewer's brief holds a diff, a story's or a change to the specs' alike, nor what a rebase made of a commit. It says that the change is the branch against `origin/main`, for the reviewer to read with git. Two kinds of reader are named the commits they read, since the branch does not tell them: the tests reviewer, the tests commit red proved; and one that reads what came after an earlier read, the closing reviewer among them, those commits. Of a commit a rebase changed, its reader is also named the commit it was and the base's commits to the same files (D-069).
- **AC217c** `test`: the script alone finds those commits, from red's record and from what each review read: no argument of `review run` names one. Each review is still recorded with the commit it read at and the commits it read.
- **AC217d** `doc`: the code that ordered, cut and printed the diffs is gone, with the settings and the tests nothing else needs. The change's description says how many lines.
- **AC217e** `test`: the closing reviewer's brief asks that what is left of an earlier finding answered as fixed is reported with that finding's id and at its severity, and lower only with why what is left matters less.
- **AC217f** `test`: a commit that fixes a medium finding of the closing reviewer's is read again by it, as the fix of a high one is. The fix of a low one alone, and a change of documents alone, still call nobody.
- **AC217g** `test`: a retro answers a long file that has an accepted split with that proposal's id. The file is not asked about while the proposal's story is still to be built, and the tally lists it as waiting for it. It is asked about again once that story has landed and the file is still past its limit, or once the proposal is dropped.
- **AC217h** `doc`: D-062, the loop's README and the skills of the review and of the retro say the same.

- **Agreed**: 2026-12-29: P81, P89 as a deletion with the two commits found by the script, P108 with the fixes of medium findings read again, and P112
- **Design**: none: nothing on a screen
- **Size**: M: four changes, each small, in the same briefs, records and tally. Built apart, each would change them again.
- **Risk**: medium: it changes what a reviewer is given and which commits are read again; no product code changes.
- **Status**: done
- **Depends on**: ST215
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST218: A test is in a browser's file only when it opens a browser, and the tests' libraries are built optimised

The gate leaves the browser's tests to CI and tells them by their file. Run with the browser forbidden on 2026-12-29, 171 of the 360 tests in those files passed: they never open one. So nearly half of what a build learns only from CI, minutes after it was sent, could be told before; and `send` runs such a test 20 times when a story changes it, for nothing. They are in 20 files and take 278 s of CPU together, some 10 s more of a gate on 24 cores. A test elsewhere that asks for a browser is refused already; the other side is not, which is how they gathered (P110).

The tests also run every library they use unoptimised but four. With all of them optimised the whole suite took 1,558 s of CPU where it took 1,713 (9% less, two runs each) and the check ended 10 s sooner; a compile from nothing took 474 s where it took 271, which one CI run in 24 and almost no build here makes (P88). A lighter level gave 7% for 386 s.

- **AC218a** `test`: a test in a file of the browser's (`browserFiles`) that ends without having asked for a browser fails, in a run of it alone as in any other, and says to move it to a file of another name. One that stays says why in the test itself, and that reason is what lets it pass.
- **AC218b** `doc`: each of the 171 runs in the gate, with its words and what it proves unchanged. Two kinds may stay, and say so: a test that takes more than 10 s of CPU by itself, five of them on 2026-12-29, and one about how a browser is given to a test, three of them.
- **AC218c** `doc`: `tests/tests/site.rs` is no longer over the limit of a long file. What still opens a browser there is split by what it is about when it is: the site's pages, its guides, its videos, its shortcuts.
- **AC218d** `doc`: every library the tests are built with is optimised in the `dev` profile, the workspace's own crates as before. It stays when the tests themselves, the compile aside, take no longer on CI's machines than in the last runs before it; the change's own runs compile every library again, since the setting is in the cache's key, so their whole time tells nothing. The change's description has both times, and D-058 what holds.
- **AC218e** `doc`: the change's description says how many tests moved, how many stay and why, and the gate's wall and CPU before and after, on this machine.
- **AC218f** `doc`: AGENTS.md rule 9 and D-069 say that a file of the browser's holds only tests that open one, and what refuses another. The names of tests and files that epics, guides and `scripts/test-times.json` cite follow the move.

- **Agreed**: 2026-12-29: P110 with a refusal that keeps it from coming back, and P88 where it was measured to help
- **Design**: none: nothing on a screen
- **Size**: M: one refusal in the harness and one line of the manifest; the rest is tests that move whole.
- **Risk**: medium: the harness refuses more, and tests that move could be lost on the way, which their number before and after shows; no product code changes.
- **Status**: done
- **Depends on**: ST215
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/browser.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification; Site

### ST219: The loop's two longest scripts are split by step

`gate.mjs` and `brief.mjs` are the longest files of the loop, about 1,600 and 1,700 lines, and each holds steps that change apart (P111). Nothing the loop does changes: this is a move.

- **AC219a** `doc`: each step the two hold is in a file of its own: the gate with its checks, the push with the pull request's title and description, the landing, and CI; the story's brief with its start, what a review leaves owed with the one next step, and the reviewers' briefs. None is over the limit for a long file.
- **AC219b** `test`: the loop's tests pass as they are but for the names of the files they import or cite, and each step prints what it printed.
- **AC219c** `test`: each guarantee names the file that now enforces it, and none names a file that enforces nothing of it, so a change to one step is told to touch that step's guarantee alone.
- **AC219d** `doc`: the loop's map, its README and AGENTS.md name the files as they are.

- **Agreed**: 2026-12-29, P111: split both by step
- **Design**: none: nothing on a screen
- **Size**: M: two long files moved into one for each step, with what imports them; the lines are many and none is new.
- **Risk**: medium: the files hold the gate, the push and the landing; the loop's own tests, unchanged, hold what they do.
- **Refactor**: nothing the loop does changes, so its tests pass before and after
- **Status**: done
- **Depends on**: ST217
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST232: The screens before a change are drawn from a copy of the compiled `main`

A build that changes a screen compiles Pinax once, not twice, and its first round of reviews ends sooner (P113).

A new worktree starts as a copy of `main`, compiled. The tree the screens are drawn from as they were before the change does not: it is a clone made at the first look, and compiles everything. In five builds that drew screens that took about 6 to 11 minutes by subtraction, and the round of reviews waited for it.

- **AC232a** `test`: where `main` is compiled at the commit the change sits on and the file system shares blocks, the tree of the screens before the change starts with `main`'s compiled files, as a new worktree does.
- **AC232b** `test`: where it is not (another commit, `main` being compiled, or no shared blocks) the tree is compiled from nothing as today, and what was half copied is gone. The pictures are the same either way.
- **AC232c** `doc`: one script makes the copy, for a new worktree and for that tree; D-047, D-066 and the loop's README say so where they say the base is built from nothing.
- **AC232d** `person`: on the first build after it that draws screens, the drawing of the base takes about as long as that of the change, from the build's own log.

- **Agreed**: 2026-12-30, P113
- **Design**: none: nothing on a screen
- **Size**: S: a copy that is there already, used in a second place.
- **Risk**: medium: a stale copy would show a reviewer the wrong screens; no product code changes.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST233: The loop raises no false alarm, and specs wait their turn

Four small faults of the loop, met in the night of 2026-12-30: two figures that mislead (P114, P115), a wait that gives up, and a test that fails now and then. None changes what a build must pass. Of that last one, what the test plants lost the finding, not `send`: its stand-in for a reviewer failed on another reviewer's note, half written or just gone, and was started again with its answer spent, so it found nothing. A pause put there gives CI's failure word for word, and with ST223's change of the stand-in, landed since, it does not. AC159a's test then passed 50 runs, ten side by side on a machine other builds had loaded.

- **AC233a** `test`: a check is noisy, set against nothing and raising no flag, when the load was past the machine's cores as it began or as its tests ended. One with neither is judged as today.
- **AC233b** `test`: a job of CI that ran no test of those it is there for enters no median of its time and is set against none, so that a job of the loop's tests is compared with runs that ran them. A job that runs no tests by its nature is judged as today.
- **AC233c** `test`: `drive/spec-land` waits for the open pull requests of stories as long as there are any, and says which when that changes rather than every minute; given minutes, it stops after them as today.
- **AC233d** `test`: `send` neither merges a change nor says that a reviewer found nothing when that reviewer's answer holds a finding, whichever of the reviewers and CI ends first. In CI's run 52654268421 of 2026-12-30 the test of AC159a had its reviewer's finding missing and the change merged; whether `send` or what the test plants lost it is not known.
- **AC233g** `doc`: the change's description says which of the two it was, and that AC159a's test then passed 50 runs side by side with others.
- **AC233e** `doc`: the loop's README, AGENTS.md and the driver's skill say the same.

- **Agreed**: 2026-12-30: P114, P115, and the two faults the driver met that night
- **Design**: none: nothing on a screen
- **Size**: S: four small changes, in the gate, the tally, a script and a test.
- **Risk**: medium: `send` merges; what a figure is compared with never decides whether a gate passes.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST235: What is built is a list a script reads, and a new session drives as the last one did

A new session that drives the build, on any machine, does what the last one had learned to do, asks a person only what is a person's to decide, and builds only what they said to build, read from the specs and not from what a session remembers.

The skill was set beside what the driver of 2026-12-29 and 30 did: its commands and scripts are as they are run, and these are missing or say otherwise. Which stories a person said to build stood only in that session's conversation: `scripts/dev epic next` offers any open story whose dependencies landed, one being built among them, and `drive/start` starts any.

- **AC235a** `doc`: what is asked. For a plain fault the driver writes the story without asking, takes the small choices in it, and lands it as a spec; so it does for a retro's proposal that does nothing else, which it then accepts itself. No build starts on its own: a person says which stories are built, one by one or as a batch, and the driver starts those alone, in the order and as many at once as it decides, and names the ones that wait. A person is asked before the story too where it changes how Pinax is used, gives up a check or a feature in use, costs notable money, or touches their machines, their store or an outside setting; any other proposal, and a revert, waits for them as today. The skill, the loop's README and the retro's skill agree, where today every design is shown first, every proposal waits, and a ready story may be started unasked.
- **AC235i** `test`: what the retro's brief and its record print of who decides a proposal says the same: one that only mends a plain fault is the driver's to accept and write as a story, any other a person's; and none is built before a person says so.
- **AC235j** `doc`: this ends, for the acceptance of such a proposal alone, what this epic says at its head, in AC20 and wherever else it says that every proposal, or every one of the loop, waits: each of those lines says so. That none is built or lands without a person stands.
- **AC235b** `doc`: a build that goes astray. Beside a build with nothing new for 40 minutes, as today, one whose files change but that has taken no step of the loop for an hour is looked at, by what its session says it is doing. The driver may write to it with `hc send <name>`, to bound a search or to pass on what a person decided, and never to answer for a person or to have a finding left out.
- **AC235c** `doc`: after a landing. A `person` criterion is one no test can show, checked by hand: by the driver where that needs nothing of the owner's (a clean container, a store made for it, with no key or name of theirs), else by the owner, to whom the driver names it. The epics' index and the skill say so where they say that only the owner can. The screens of a story that changes one are drawn and looked at beside the approved pictures. What either finds becomes a story at once.
- **AC235d** `doc`: the release. Its pull request is merged on a person's word alone, and is not brought up again once they have said they will see to it; a red check on it is mended all the same, since it would stop them.
- **AC235e** `doc`: writing a story. A fault's cause, and each figure and run it cites, is read from its log before it is written down, and what is only supposed is called so. A small fix waits for no story that is not built. The done check names the test files that hold what changes.
- **AC235f** `doc`: the `specs` checkout holds one thing at a time: a retro starts once what is on its way there has landed. A list of proposals names no person. `drive/watch` is started once `drive/start` has ended.
- **AC235g** `doc`: while a person is away the driver goes on with the stories they said to build and starts no other, keeps what is theirs to decide, and tells them on their return what landed, how they get it and what waits for them.
- **AC235h** `doc`: it is kept so, whether a person is there or not. What the driver learns while it drives (a step that failed, a wait that was wasted, a rule that was wrong or missing) it writes down when it learns it, as a story or a criterion of an open one, landed as a spec and built when a person says so; it tells them in its next message, or on their return. A person's correction is written down the same way before the driver says it will be followed. Nothing learned waits for a conversation, for a retro or for the session's end.
- **AC235k** `test`: a story may hold `- **Build**: <YYYY-MM-DD>`, the day a person said to build it. One command of the driver's writes it, for one story or several, and it lands as any change of the specs. The epic reader names a day that is none as a problem, and the epics' index has the field. `drive/start` refuses an open story without the line on `origin/main`, saying so; a paused one is taken up again as today. The stories said to be built on 2026-12-30 get the line with this change, those of them still open: ST225, ST232, ST233, ST234, ST236, ST237, ST239, ST240, ST241 and ST242; ST238 gets it once its screens are approved.
- **AC235l** `test`: `drive/next` prints, from the specs and the worktrees and with no agent, the stories building; those to build that are ready, in order; those to build that wait, and for what; the open ones no person said to build; and the `person` criteria of landed stories still owed; and the machine's load beside its cores, by which the driver judges whether another build fits. `drive/pulse` prints the same list, shortened. A story being built is never offered as ready.
- **AC235m** `test`: the watch of a build begins with its start by `drive/start`, with nothing else to run.
- **AC235n** `test`: a `person` criterion is owed from its story's landing until one command records the day it was looked at and what came of it. Those of stories landed before this one are not listed unless they are named to it.
- **AC235q** `doc`: a new session can take over. One started with `/pinax:drive` alone, on a checkout of `origin/main` and told nothing else, is asked, starting nothing, what builds, what it would start next and why, what waits for a person, what it would do with a plain fault, with a build that has stood still for an hour and with a release that is ready, what it does after a landing. Its answers are set beside the driver's, and each difference is mended in the skill or a script and asked again of another new session. The change's description holds the questions and what differed.
- **AC235t** `test`: `drive/start` says a build started only once its session has taken up its first message; when it has not, it says so and ends 1.
- **AC235u** `doc`: how a question is put to a person: what happens today, what each choice gives and costs, what would break, and a recommendation, all found out before asking, among it why the thing is as it is and what depends on it. What they decide is recorded with what was turned down and why, where the retro and a later proposal read it.
- **AC235v** `doc`: the skill has what is Pinax's alone (its checkouts, GitHub, its CI, its releases) in sections of their own.

- **Agreed**: 2026-12-30: plain faults are written as stories unasked, and none is built before a person says so; the skill is kept up to date by the driver, with a person there or not; the list of what to build is read by a script; a new session, here or on another machine, builds as this one does; and the driver is written once, for Proofhouse to take over
- **Design**: none: nothing on a screen
- **Size**: M: the list and the rules stand together, since the rules say what the list is for and the trial of a new session proves both; nothing of the product is at stake.
- **Risk**: medium: it says what is done without a person's word.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST236: What the loop says of a change is what the change is

Small faults of what the loop prints and titles, seen by the driver in the builds of 2026-12-29 and 30.

- **AC236a** `test`: a change whose commits only mend what a landed story built is titled `fix`, not `feat`; ST216's was titled `feat`.
- **AC236b** `test`: a change's scope names what most of it changes, never the type again (`build(build)`, as ST226's was).
- **AC236c** `test`: the quick gate says that it left the loop's own suite out, when the change touches the loop's paths.
- **AC236d** `test`: when a job of CI fails and with it the job that only sums it up, `send` asks for an answer on the first alone.
- **AC236e** `test`: a pull request's description holds, under each commit's title, that commit's body whole, without its trailers. Example: a commit `docs(build): the trial` with the body `Seen: the reminder came whole.` gives its title and that line under it. In ST239 a trial's results stood in such a body and were left out, which cost a round of review.

- **Agreed**: follow-up: what the loop prints and titles
- **Design**: none: nothing on a screen
- **Size**: S: five small changes of what is printed and titled.
- **Risk**: medium: the next release's version and its changelog follow from a title's type.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST240: No text names a person, and a decision has no subject

Who reads Pinax's documents, or copies from them, finds what was decided, when and why, and nobody's name.

The name is in some 200 lines of 25 files, most of them of history that the check `prose` leaves out: this epic (92), the proposals (49), the loop's config (17) and its tally (11). Agents copy what they read.

- **AC240a** `doc`: AGENTS.md says the rule. No text holds a person's name, email address or home path, epics, decision records and the proposals among them. A decision is itself, its date and its reason, with no one it is by and no words of a person's quoted; `the owner` stays only where the text is about who acts.
- **AC240b** `doc`: every text there is follows it, reworded where it stands and nothing decided changed by it. The licence, the authors of commits and git's history stay as they are, and so do the names a test needs to prove that one is refused or taken out.
- **AC240c** `test`: what the loop prints (its briefs, the tally, the retro) names no person: it says who decides by what they are, the owner.
- **AC240d** `doc`: where a rule asks for a person's answer (AGENTS.md rules 4 and 10, the epics' index), it is known by where it stands and by its date: a story's `Agreed` line or an accepted record, which names the case and quotes nobody. What a builder chose is told apart, in the change's description, and is never written as such an answer.
- **AC240e** `doc`: no new check is made for it; `prose` stays as it is, since the loop reads from it the names it takes out of the records it publishes (D-037).

- **Agreed**: 2026-12-30: no personal information in any text, a decision without a subject, no words of a person's quoted, one cleanup and no new check; that a person's answer was quoted, by which a reviewer told it from an agent's words, is given up for its date, its case and the place it stands in
- **Design**: none: nothing on a screen
- **Size**: M: a decision reworded wrongly is a decision changed, in every epic and record that has one.
- **Risk**: medium: a reworded decision could say something else than was decided.
- **Status**: done
- **Depends on**: ST235
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST241: The retro judges the driver

What the driver costs, leaves waiting and gets wrong is seen and mended as the builds' is.

The retro measures the builds and nothing of the session that drives them.

- **AC241a** `test`: each retro judges the driver too. Its tally holds, since the last retro and from the driver's own session on that machine: what the driver cost, by kind of work where that can be told; how long a ready story that was to be built waited for its start; the builds that stopped or went an hour with no step; and the rounds of review a change of the specs took. Its brief gives the proposer the skill beside these and the changes of the specs, of the driver's skill and of its scripts since the last retro, where the corrections it was given and what it learned stand (AC235h), and asks what of the skill is wrong, missing, or better done by a script. What is not known is said to be, and holds up no retro.
- **AC241b** `test`: what is shared of it on `loop-records` is counts, minutes and dollars alone: no words of a person's or of the session's, and nothing D-037 keeps out.

- **Agreed**: 2026-12-30: the retro judges the driver too
- **Design**: none: nothing on a screen
- **Size**: S: a section of the tally and of the brief.
- **Risk**: medium: a figure of the driver's could carry private words to a public branch.
- **Status**: done
- **Depends on**: ST235
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST242: An idea becomes a story the same way every time

Who has an idea brings it to any session and gets the simplest design that serves it, before a story is written.

- **AC242a** `doc`: from an idea to a story. A skill of its own, `/pinax:idea <the idea>`, which the driver's names and follows too, says the way, each step taken only as far as the idea needs: what it is for, how it would be used on an ordinary day and what Pinax has already that does part of it; what library or tool does it and how others solve it, looked up and not remembered; the simplest version first, with one or two others and what each gives up; a small trial or a measure where the answer is not known, before any story; the design on one page, as today, and its screens drawn over an invented store and approved; as few stories as can be, one where the files and the outcome are the same, and their order. It ends with the stories landed as specs and the question whether to build them, and starts nothing. A plain fault takes none of these steps.
- **AC242b** `doc`: that skill says what went wrong when this was done by habit: more was proposed than was asked for, code of our own where a tool was there, and a defence against what the way Pinax is used never meets.
- **AC242c** `doc`: a new session given only the skill and an idea takes the steps; what it does is set beside what the driver would do, and each difference is mended in the skill. The change's description says what differed.

- **Agreed**: 2026-12-30: the way from an idea to a story is a skill of its own
- **Design**: none: nothing on a screen
- **Size**: S: one short skill.
- **Risk**: medium: what is asked of a person, and when, is decided by it.
- **Status**: done
- **Depends on**: ST235
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST245: A look at the builds answers at once, and calls no ended build paused

Who asks what builds is answered in seconds, while `main` compiles too, and is told truly how a build ended.

Since ST235 `drive/pulse` and `drive/next` read the epics by a program compiled in `main`'s own folder, which cargo keeps to one user at a time. After a landing `main` is compiled there for several minutes: on 2026-12-30 a look had waited over two when it was read why, with nothing said of it. And the notes of a pause stay when the session answers late: once it has ended, the build is called paused, and a start would go on from the old notes. That is read in the scripts, not met.

- **AC245a** `test`: `drive/pulse` and `drive/next` answer while `main` is being compiled, and no compile waits for them.
- **AC245b** `test`: as today, what they print is of the specs on `origin/main`, compiled or not. When the stories cannot be read, `drive/pulse` prints the builds and the pull requests all the same and says so of the list.
- **AC245c** `test`: a paused build that was taken up again, whose session answered only after `drive/start` had stopped waiting, and has ended since, is told by how it ended, landed, stopped or with no report, and not as paused. One whose session never answered stays paused, its notes kept.

- **Agreed**: follow-up: the list ST235 added to the look, and the notes of a pause it leaves
- **Design**: none: nothing on a screen
- **Size**: S: where the reader the look uses comes from, and when one file is put aside.
- **Risk**: medium: what is started is read from it.
- **Status**: done
- **Depends on**: ST235
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST246: The driver's figures count what they say

Who reads what driving cost and how long stories waited reads figures that are right.

The closing read of ST241 noted three ways they can be wrong, and the retro of 2026-12-30 read each in the code (P119).

- **AC246a** `test`: a story whose build was stopped or paused, and whose worktree stayed, is told among those that wait, with its time counted from the build's end.
- **AC246b** `test`: a request by which the driver ran one of its scripts is counted as that script's kind of work also when the script is quoted, named by a variable set in the same command, run in a subshell, or run inside a loop or a condition. A session that ran them only so is counted.
- **AC246c** `test`: a build whose record is kept in its worktree and in the builds' folder too is counted once, and no wait is negative.

- **Agreed**: follow-up: P119, the figures ST241 brought
- **Design**: none: nothing on a screen
- **Size**: S: three figures of one kind that are miscounted.
- **Risk**: medium: a retro judges by these figures.
- **Status**: done
- **Depends on**: ST241
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST250: The loop's checks and steps end as they should

Six small faults of the loop that the builds of 2026-12-30 met, each of which costs a round or a wait.

- **AC250a** `test`: the gate refuses a file of the loop's tests past the size limit, as CI does. ST232's went through the gate and failed in CI.
- **AC250b** `test`: a step of the loop that has printed all it had to say ends, with its own status, however slowly its output is read, and also when the reader stops early. The first was tried with the same logic in a script on 2026-12-30: with 65,536 bytes and then 9,000 it never ended. The second was told, and not seen here.
- **AC250c** `test`: two drawings of the web app's screens from one tree and one store give the same pictures. ST232 met some that differ, `tasks-new` and `inbox-project` among them, so a design reviewer may be told of a change that is none. The difference is shown first, by drawing those two again and again.
- **AC250d** `doc`: the change's description says what made them differ. When 30 drawings of each show no difference, it says so, and AC250c is taken out.
- **AC250e** `doc`: the loop's tests of the turns no longer wait a set time for what they can wait to see, 8 s of it in the test of AC253c; the change's description gives their time before and after. ST253's two files added 33.8 s of tests to CI.
- **AC250f** `test`: when the design reviewer gives no answer, what `send` says at its end gives the reviewer's reason, not the first lines of the drawing (ST232).
- **AC250g** `doc`: the idea skill says, as the drive skill does, that a setting outside the repository is no plain fault, and that a person is asked first (ST242).

- **Agreed**: follow-up: faults of the loop met by ST232 and by who drives
- **Design**: none: nothing looks different
- **Size**: S: six small faults, the cause of one still to be found.
- **Risk**: medium: a gate and the pictures a reviewer judges by.
- **Status**: done
- **Depends on**: ST232, ST253
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test tests/tests/web_pictures.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST253: Full checks take turns, two at a time

Who builds several stories on one machine, of one project or of two, waits less for each check, since no more run at once than the machine has cores for.

In the ten builds before the retro of 2026-12-30, 2 of 29 full checks ran with a load under the machine's cores, and by an estimate each build lost about four minutes to it (P117). One gate's check, measured that day on a crowded machine, kept about 12 of its 24 cores busy, so two fit and a third does not. P117 asked for one at a time, so that a check's speed could be judged as well; two were chosen, so a check beside another may still count as noisy, and this story promises no more of the measure.

- **AC253a** `test`: a gate's check that builds or tests waits while as many run as the machine has turns: one for every 12 cores, at least one. It starts as soon as one ends, also one that was killed.
- **AC253b** `test`: a gate that waits says so at once, and after five minutes with no turn ends by saying that none was free and that it is asked again; nothing is recorded as failed.
- **AC253c** `test`: the time waited is recorded apart from the check's own, in the build's report and in the tally.
- **AC253d** `test`: the turns are the machine's, not a clone's: another project's program that holds one with `flock` counts as one that runs. `drive/pulse` says who has a turn and who waits.
- **AC253e** `test`: a check with nothing to build or test, the red step, a builder's own tests and the repeated runs of a browser's test wait for nothing and hold no turn, as today. One whose turn has come starts at once, whatever the load.
- **AC253f** `doc`: the driver's skill says how many builds fit with turns, in place of its rule on the load, and where another project finds the turns. A program that needs more than one takes them in the order of their numbers, so that two such never wait for each other. The repeated runs, 51 to 811 s in seven builds, would keep a turn too long; the change's description says so, for a retro to judge by the figures.

- **Agreed**: 2026-12-30: turns, shared with the other project on the machine, two at once on this one (P117)
- **Design**: none: nothing on a screen
- **Size**: S: a wait before one step, and its time in the figures.
- **Risk**: medium: a turn that is never given back would stop every build.
- **Status**: done
- **Depends on**: ST236
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST254: The next release's pull request lists each story once

Who reads the next release's pull request before merging it reads each change once.

A story's commit and its merge commit carry one title, a Conventional Commit, and the list is made of both: #250 had each story twice, and its breaking change twice. D-077 left it so, since it changes no version and no changelog; D-028 titles the merge.

- **AC254a** `test`: a story's merge commit is titled `Merge #270: <the story's title without its type and scope>`, which is no Conventional Commit, with the body and the trailers it has today; the story's own commit and its pull request keep their titles. Example: `Merge #283: Why a meeting's notes were not saved is said beside them`. A change of the specs alone is merged the same way.
- **AC254b** `doc`: D-026, D-028 and D-077 say so, and so do the loop's README, the comments and AGENTS.md wherever they say that the merge carries the title.
- **AC254c** `person`: the next version follows from the stories' own commits as before, and the first release's pull request made only of merges of the new form lists each story once.

- **Agreed**: 2026-12-30: each change once, with the merges in `main`'s history titled so
- **Design**: none: nothing on a screen
- **Size**: S: one title, and the texts that name it.
- **Risk**: medium: the next version is counted from these commits.
- **Status**: done
- **Depends on**: ST236
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST258: A change of documents and the loop's own files together runs no Rust phase

Who changes the stories of several epics, the loop's among them, waits for the checks that read those files and for no other.

A change of documents alone runs no Rust phase, and one of the loop's own files alone runs none; one of both runs everything, though no Rust phase reads any file of either. On 2026-12-30 three of five changes of the specs were of both, at 3.2 minutes a gate against 1.3, and about 4 minutes more of each CI run (P122).

- **AC258a** `test`: a change whose every file is a document or one of the loop's own runs each check that reads either kind, and no Rust phase, and says what it left out and why. The loop's tests run when it touches a loop path they read, as today.
- **AC258b** `test`: a change that holds any other file besides runs every check, as today.
- **AC258c** `test`: in CI the first share runs the checks of the documents for such a change and the other shares end in seconds; the loop's jobs decide for themselves, as today.
- **AC258d** `test`: the gate takes that check as the change's own and takes no turn of the machine for it.
- **AC258e** `doc`: AGENTS.md and the loop's README say so, where they say that a change of both runs every check, and which changes take no turn.

- **Agreed**: 2026-12-30: such a change runs the checks that read its files, and no other (P122)
- **Design**: none: nothing on a screen
- **Size**: S: one more class of a change, in one place.
- **Risk**: medium: what a gate leaves out is what it cannot catch.
- **Status**: done
- **Depends on**: ST250
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30

### ST260: The loop keeps what it learned, and says what it cost

Who drives the builds reads what a failed check said after its session is gone, and what the driving itself cost.

Four faults met on 2026-12-30. Of a test that failed at a gate, a build's records keep its name and the first three lines of what it said: ST247 found the true cause of an old failure only in that session's own log. The tally needs a tool that the dev shell alone has, so run as the driver and the retro run it, it says that the driver's cost is not known. A gate asked for before the tests are committed ends as a fault of the loop. And the slow reader of one test waits for ever when the step it reads records nothing.

The limit on how many steps the loop's tests run goes: it is asked only when the suite is run whole, and neither the gate nor CI, which runs it in two shares, ever does. The limit on one file's size, which both ask, stays.

- **AC260a** `test`: for each test that failed at a gate, a build's records keep what it said past its first lines, what it printed among it, up to a bound: a failure whose cause stands on its tenth line can be read there once the build's worktree is gone. It stays on the machine, and nothing more is shared of it than today.
- **AC260b** `test`: the tally says what the driver cost when it is run outside the dev shell.
- **AC260c** `test`: a gate asked for a story whose tests are not committed yet refuses, saying so, with a refusal's status.
- **AC260d** `test`: a run of the loop's whole suite is no longer refused for how many steps its tests ran, and AGENTS.md and the loop's README no longer name that limit.
- **AC260e** `doc`: the slow reader of ST250's test ends when its step does, whatever that recorded, and waits no set time longer than the test needs; the change's description says how each was shown.
- **AC260f** `doc`: D-096 says that the other project takes no turn as of 2026-12-30, so that its checks are seen in the machine's load alone; a program that takes one still counts, as today. The drive skill says that where the loop's epic says its changes are paused, a loop story is neither written nor started, a plain fault among them: it goes to the list of proposals, and one that stops builds is brought to a person at once.

- **Agreed**: 2026-12-30: these mends in one story, and the limit on the tests' steps given up
- **Design**: none: nothing on a screen
- **Size**: S: four small mends of the loop's scripts and tests, a limit deleted, and what two documents say.
- **Risk**: medium: the gate and its records are what every build is judged by.
- **Status**: done
- **Depends on**: ST258
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30
