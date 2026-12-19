# S16: The build loop

## When it is done

The loop's own changes, from the retros' proposals David accepted, are built through `/pinax:feat` like any epic: the
tally prices its moves honestly, a published-language change that leaves the glossary unchanged is named to its reviewer, the
tally measures what the cache lifetime should be, and a retro or a specs-only change never counts as a build. The
loop never waits on CI past a short cache's lifetime, knows a landed epic, judges an epic's size by what it risks and
holds rather than its lines, keeps every epic a black-box slice, counts every read, and takes the published language's
paths from the architecture declaration instead of a copy, holding every published part to the files and to the glossary.
The tally sees every landed build at its true cost, a rebase that leaves the change as it was keeps its red proof and its
reviews, a runner shortage never reads as a failure, the gate shows every test change made after red, and a change to the declaration is reviewed with the
architecture lens. Every landed loop change is judged against what it promised, on cost, time and quality, and no loop proposal, and no revert of a loop change, lands without David; each build's report sets what was predicted beside what happened; and an epic's risk, and its size's reason, are declared when it is written, read from `origin/main`, and re-rated from its code.
The builder is given the files it would read and each reviewer the diff it reads; the numbers count each build as it
ran, name a single severe event, and call no run landed before its CI passed; and a fix that changes the map is read by
the architecture reviewer again, while naming a published file is bookkeeping, not a map change. An epic declares the
contexts it works in rather than predicting its files, and the builder's Read list is computed from `origin/main` when
its build starts. Each report counts its own run alone, the judge sets builds of one size and risk against each other
by the general reviewer's findings, the loop's tests run by step, in parallel and once a gate, and health measures
each size against Pinax's own builds. The specs name their units as the usual agile usage does, under letters never
used before, and every past record stays readable through one mapping (D-012).

## Acceptance criteria

- **AC1** `check`: (E48) The tally prices a move that gives a role its facts from a script by the requests it would
  remove (their cache reads and output at the role's prices, and the cache write of the facts added), not by the
  share of calls times the role's dollars (proposal P2).
- **AC2** `check`: (E48) The brief reports a spec gap when an epic's Files change the published language (a command,
  flag, exit or refusal code, store file, contract or hook protocol: by a path table in the loop's config, which E50
  replaces with the published parts each context of the declaration owns, AC12) and do not list
  `docs/design/architecture/glossary.md` (proposal P3). E65 replaces the Files here with the diff, AC45.
- **AC3** `check`: (E48) The tally records, for each build, the builder's longest wait between two requests and what
  its cache writes would have cost at the 5-minute rate against what they cost, so a later retro can choose the cache
  lifetime from five runs (proposal P4).
- **AC4** `check`: (E48) A specs-only change sent through the loop (a retro's proposals, a story edit) is reported as
  what it is, not as a feat build, and its report counts only its own session's work since it began; `health`, the
  tally's builds and the retro rhythm count landed epics only, never a stopped run or a specs-only one.
- **AC5** `doc`: (E48) The stories index says that an epic whose Files change the published language lists the
  glossary too (proposal P3). E65 replaces it with AC46: no epic lists files, and the gate names a published file the
  change touches without the glossary.
- **AC6** `check`: (E48) A brief written right after another epic landed (HEAD equal to `origin/main`, no brief of
  its own yet) takes its risk from its own Files, never from the previous epic's diff. E65 replaces the risk from the
  Files with the declared call alone, AC44.
- **AC7** `check`: (E49) The ci step returns within 240 s: a run still going is reported as still running, and
  `next` names ci again (proposal P5).
- **AC8** `check`: (E49) Once an epic's pushed head is in the base, `next` says the epic landed and points at the
  next ready epic, never at rebuilding it (proposal P6).
- **AC9** `check`: (E49) The gate reports one size number, the lines of code and of tests together, for the
  builder and the review brief; it measures the loop's own scripts and tests too; and no line count refuses or flags
  an epic. The brief reports the contexts an epic's Files reach, from the declaration, beside its size (proposal P7,
  as David decided: size is what an epic risks and holds, not lines). E65 replaces the contexts the Files reach with
  those the epic declares, AC44.
- **AC10** `check`: (E49) The tally counts a file read through `rtk read` as a read (proposal P9).
- **AC11** `check`: (E49) The brief flags an epic of Pinax whose done check runs anything but black-box tests and
  `scripts/dev check` (a crate's own tests, under `crates/*/`), and the spec reviewer judges slicing by the story
  format's "Slicing": each epic a vertical slice seen through `pinax`, its tests naming no crate's internals.
- **AC12** `check`: (E50) Each context of the architecture declaration names the published-language parts it owns.
  The brief's glossary gap and the contexts it reports beside an epic's size follow a table archcheck derives from the
  declaration, never a copy kept in the loop's config, and `scripts/dev check` fails when that table is stale against
  the declaration (proposal P8).
- **AC13** `doc`: (E50) A decision record says why the declaration gains the published parts each context owns.
- **AC14** `check`: (E54) archcheck holds a published path to an existing file once its crate exists (a note before),
  every fact the glossary pins has a context publishing it, the parts express environment variables and the version
  output, and archcheck refuses an unknown key in a context and a glossary path that does not exist; a black-box test
  plants each rule's break. D-005 says a part may be split between contexts and an adapter may publish.
- **AC15** `check`: (E57) Every landed run's report is also kept in the clone's shared git directory, so the tally
  reads a build whose worktree is gone; a spec run is charged from its first edit of a changed path or its first commit,
  never from a shell command that only names the path (proposal P10).
- **AC16** `check`: (E57) After a rebase that leaves a change byte-identical, `next` asks for neither red nor the
  reviews again, and a spec run keeps its records; a change pushed outside `loop.mjs push` still gets its CI verdict
  and report once it is in the base. The gate runs again on the rebased head (proposal P11).
- **AC17** `check`: (E57) `ci` reads each run's jobs: a job cancelled before any step ran, for want of a runner, is
  rerun once and the verdict stays open, never "CI failed"; its text shows each job queued, running or done
  (proposal P12).
- **AC18** `check`: (E57) The gate lists every test path changed since red, fixtures and the harness included and
  named as such (proposal P13).
- **AC19** `check`: (E57) A change, an epic's or the specs', that touches the declaration or its check
  (`architecture.toml`, `tools/archcheck/**`, a `clippy.toml`) needs a review by an architecture reviewer (Opus) on
  AGENTS.md rules 1 to 5, the declaration against the code, the generated files and a decision record in the same
  change, before it is ready (proposal P14).
- **AC20** `check`: (E58) Before the retro's proposer proposes, a script gives it each file of the loop with the
  guarantees it enforces (red, the gate, review, ready and push, ci, the done check, the risk floor, the judge), and
  `retro facts` gives the same for any path. Each recorded proposal names the files it would touch, with the script's
  facts for them, its expectations in the tally's units (a size, dollars or minutes, a change per build) and its
  advice (obvious or design, with a reason). A block in which a proposal lacks them is refused, and none of it is
  recorded. Every proposal waits for David, whatever its advice.
- **AC21** `check`: (E58) Once five builds of a size have run on a landed loop change (an epic whose commits change
  the loop), the tally sets them against that size's builds before it. It compares dollars and minutes, and three
  quality signals: review findings per build by severity (critical and high apart), CI runs red on the pushed head,
  and defects later found in their landed code (a fix's `Fixes-epic:` trailer). A cost or time past the health
  threshold, or any quality signal past its own, is named a regression with both sides. Each proposal's expectations
  are set against what was measured. Changes that share a window of builds are named as a set. Nothing reverts itself.
  E66 counts the findings signals from the general reviewer alone and sets windows by size and declared risk, AC51
  and AC52.
- **AC22** `check`: (E58) Each build's report sets what was predicted beside what happened: the brief's risk and
  triggers against the diff's, the declared size beside the measured lines, and the declared size's baseline against
  the build's cost. The tally names a risk trigger predicted over or under its diff in two builds or more. E65
  replaces the triggers predicted from the Files with none, AC44: the misses count only the reports that predicted
  some.
- **AC23** `check`: (E60) The brief reads a spec's `Risk: high.` only as a sentence outside a code span.
  `review record` refuses a finding with no title or with a severity outside critical, high, medium and low, and asks
  for the review again. Red counts only a failed assertion as red: a failure raised while a test was being set up (its
  sandbox, git identity, GnuPG home, or the binary) is not red, and is named.
- **AC24** `doc`: (E58) AGENTS.md's Commits says that a fix of code an earlier epic landed carries
  `Fixes-epic: <that epic>` beside its own `Epic:`, and the loop's README says loop changes are judged and wait for
  David.
- **AC25** `check`: (E59) The brief takes an epic's Risk (its level and reason) and its Size (with any reason) from
  `origin/main`'s story, never from the checkout's. It refuses an epic with no Risk, or a Risk with no reason, naming
  what is missing. A size with no reason is a gap it names. What runs before the code (the builder's effort, a
  reviewer of the tests at high risk) follows the declared risk, never below what the diff already triggers or a
  spec's own `Risk: high.`.
- **AC26** `check`: (E59) The general reviewer is given the declared calls with their reasons, the risk the diff's
  paths trigger, the lines measured and the contexts the diff reaches, and it re-rates the size and the risk, each
  with a reason. `review record` refuses a general review without the re-rating. After the code, the risk is the
  highest re-rating, never below its floors, and the security reviewer and the reviewer of the fixes follow it. The
  spec reviewer judges each epic's calls and their reasons against the stories index.
- **AC27** `check`: (E59) Each report holds the declared size and risk with their reasons beside the re-rated ones
  with theirs, and the tally names a declared size or risk that its re-ratings set lower or higher in two builds or
  more.
- **AC28** `doc`: (E59) The stories index says how an epic declares its risk and its size's reason, and D-007 says why.
- **AC29** `check`: (E61) The story reader reads a criterion, a field and a Files entry whole when they wrap onto
  lines indented under them, as the stories wrap them (a criterion by two spaces, a Files entry by more than its own
  dash), so every brief carries each criterion as written; a list item is never taken for a continuation. E65
  replaces the Files entry with the Contexts and Read lines, AC41.
- **AC30** `check`: (E62) The brief gives the builder, in one file its output names and the feat skill has it read
  before any other, the epic's own section of its story, the current text of each file its Files list, and the lines
  of brain.py its `Ports (brain.py lines):` cite, each with its line numbers. A file or a cited range up to 32 KB is
  given whole; a larger one to its first 32 KB, cut at a line's end, with its line count and the line it stopped at;
  once the whole reaches 96 KB, the files left are named with their size and line count alone. A path the Files list
  that does not exist yet, a directory and a binary file are named as such, never printed; brain.py not where the
  loop's config says is named, and the brief goes on (proposal P16). E65 replaces the text of the files the Files list
  with the Read list it computes, AC42.
- **AC31** `check`: (E62) Each reviewer's brief, an epic's and a change to the specs' alike, inlines the diff of the
  range it reviews (the whole change, the tests commit, or the fixes since the last review), bounded per file and in
  all as AC30 bounds the brief's files, each file cut or left out named with the `git diff` that shows the rest
  (proposal P16).
- **AC32** `check`: (E63) Each report takes every role's model and effort from its transcript, request by request: how
  many requests ran at each model and effort, beside the model and effort the brief set the builder. A build any of
  whose builder requests ran a model other than the configured one is kept out of health, the size baselines, the
  effort trial, the judge's verdicts on loop changes and the verdict on a role's model, and the tally lists it apart
  with its split. A report written before is read from its transcripts while they remain (proposal P28).
- **AC33** `check`: (E63) The effort trial counts a build only when every builder request of its transcript ran at the
  trial's effort, and the brief keeps putting XS and S epics in the trial until that many builds have. Nothing in the
  loop sets a session's effort, so the report and `next` name a build whose builder ran at an effort other than the
  one briefed, with its split, and health says how many of the trial's briefed builds ran off its effort (proposal P20).
- **AC34** `check`: (E63) The judge names a regression at the first critical or high finding, red CI run on the pushed
  head or defect later found in a window of builds: those three signals' thresholds go from 0.2 to 0, still crossed
  only by a rise past them; findings keep their threshold of 1 (proposal P23).
- **AC35** `check`: (E63) `report --status landed` refuses (exit 2), naming the step the change is at, a run, an
  epic's or a change to the specs', whose CI on its pushed head has not passed: still running, rerun for want of a
  runner, failed, or not yet seen.
- **AC36** `check`: (E64) Once the architecture reviewer has read a change, an epic's or the specs', a fix after its
  review that changes the declaration, its check or a decision record calls it again, on the fixes since its review
  with the findings so far, before the change is ready. A review first due after the fixes (the security reviewer a
  re-rating called) never stands in for the reviewer of the fixes, and a critical or high finding fixed in any record,
  the tests reviewer's included, calls the reviewer of the fixes (proposal P27).
- **AC37** `check`: (E64) The general reviewer's brief asks for its re-rating flat in its findings block (`size`,
  `size_reason`, `risk` and `risk_reason` beside `findings`), and `review record` still reads a nested `rerating`. A
  block that does not parse is reported as one, with the parser's message, apart from a review that ended with no
  block (proposal P29).
- **AC38** `doc`: (E64) AGENTS.md rule 1 and D-005 say that naming a file in a context's published part is rule 7's
  bookkeeping, done in the epic whose finding asks for it, not a change to the map: a context, its paths, what it owns,
  what it reads and the outside systems it uses stay the map, and changing any of them still takes a decision record
  and a second reviewer (proposal P31).
- **AC39** `check`: (E64) The general reviewer's brief lists each file the change touches in a context that owns
  published parts which none of that context's parts names (proposal P31).
- **AC40** `check`: (E64) The loop's risk table counts a decision record (`docs/design/decisions/**`) in its
  architecture row, so a change that writes or amends one calls the architecture reviewer at its first review.
- **AC41** `check`: (E65) The story reader returns each epic's `contexts`, the names its `Contexts:` line gives, in
  place of `files`, `commands`, the verbs its optional `Commands:` line names, and `read`, each path its optional
  `Read:` line names with its reason. An open epic with no Contexts, with a name the declaration does not hold (named,
  beside the names it holds), or with a Files list is a problem of its story; a done epic's Files are history, neither
  read nor required.
- **AC42** `check`: (E65) The brief computes the builder's Read list from `origin/main` when it runs: for each command
  on the epic's Commands line (each a verb the glossary's Command-line surface lists, its `· verb` entries included, or
  one the epic adds; prose never counts), the verb's module under `crates/pinax-cli/src/cmd/` when it has one, the
  verb's entry in the Command-line surface and the glossary's paragraphs naming it; the brain.py lines its `Ports
  (brain.py lines):` cite; the files its Read line names; then, for each declared context in the declaration's order,
  its crate root, the file declaring each port the declaration gives the context, wherever the port's `defined_in`
  places it, and the files its published parts name. A helper module under `cmd/` (`json.rs` and the like) is never a
  command. Each file is given once, only if it exists at `origin/main`, bounded as AC30 bounds the brief's files, and
  the facts file prints the list where it printed the Files' text; the same epic on the same `origin/main` gives the
  same list.
- **AC43** `check`: (E65) archcheck's derived table gives each context's crate and the names of its ports, and
  `scripts/dev check` fails when the table is stale against the declaration.
- **AC44** `check`: (E65) The brief reports the declared contexts beside the size and predicts no risk from paths: it
  computes no triggers from a list of paths, the reviewers paths call come from the diff's paths alone, a report
  predicts no triggers, and the tally's trigger misses count only the reports that predicted some.
- **AC45** `check`: (E65) The gate and the general reviewer's brief name each file the change touches in a published
  part when the change leaves the glossary unchanged (AGENTS.md rule 7), as a fact, never a refusal; the brief no
  longer looks for the gap in a list of paths.
- **AC46** `doc`: (E65) The stories index's Format has the Contexts field and the optional Read field in place of
  Files, and its size guidance reads the Contexts line; every open epic carries a Contexts line and may carry a Read
  line, with what its Files said beyond their paths in its prose, and none carries a Files list; D-010 says why, and
  D-005 and D-007 point at it where they relied on Files.
- **AC47** `check`: (E65) The brief refuses an epic, as not ready and naming the path, whose Read line names a file
  that does not exist at `origin/main`, so a stale entry is caught when the build starts.
- **AC48** `check`: (E66) A report counts its own run: an agent from its first request, never its transcript's first
  line; a feat build from its first brief in the session, less the span of any other run nested in it; a change to the
  specs from its own first event (its first edit of a changed path or its first commit, AC15), never from the end of
  another run's report. A later report of a run never starts later than an earlier report of it (proposal P32).
- **AC49** `check`: (E66) The session's other runs are read from the reports kept in the clone's shared git directory
  (AC15), not only from the live worktree's events, so a run in another worktree of the same session is neither charged
  to this one nor charged from the session's start (proposal P32).
- **AC50** `check`: (E66) A report written before AC48's span is read by the tally from its transcripts while they
  remain, by the same span the report computes, and never rewritten. A report whose transcripts are gone is counted
  as it was written, and the tally names it (proposal P32).
- **AC51** `check`: (E66) The judge's findings signals (findings per build, critical and high among them) count the
  general reviewer's findings alone. Each report records its findings by reviewer kind and severity, an earlier one
  read from its review records while they remain, and the tally shows each other kind's findings per build beside
  them, apart, never as a regression (proposal P33).
- **AC52** `check`: (E66) The judge sets a change's builds of a size and declared risk against the builds of the same
  size and declared risk before it (a build from before risks were declared, by the risk its brief ran at), each pair
  a window of its own. A window is judged once each side holds the judge's `least` builds (5); a thinner one reads too
  early, naming the builds each side holds, and never falls back to a window that mixes risks (proposal P33).
- **AC53** `check`: (E66) The loop's tests are split by step (red, the gate, review, ready and push, ci, report and
  tally, the brief), a step in more than one file when its tests pass the bound, over one shared harness module that is
  not a test file. Every test of `loop.test.mjs` keeps its name and its assertions, and none is lost. Each file of the
  test folder is within the brief's per-file bound (`bounds.file`, 32 KB), and a loop test, reading the bound from the
  loop's config, fails when one passes it (proposal P34).
- **AC54** `check`: (E66) Red runs only the loop's test files a tests commit changes; `scripts/check.d/loop` runs every
  test file of the folder at once, in parallel, each file's throwaway clones apart from every other's; and the gate
  names a change to the harness module since red as the harness (AC18, proposal P34).
- **AC55** `check`: (E66) `scripts/dev check` writes JUnit reports of the tests it runs (cargo's and the loop's), as
  `scripts/dev test --junit` does, where the gate reads them. The gate counts the full check's pass for a done command
  `scripts/dev test <paths>` when the check passed at the same commit and its own JUnit reports of that run name every
  test file those paths hold, and records the command as reused with those files. A done command any of whose files the check's reports do not
  name runs as before. What the check ran is read from its own run, never from a second list (AGENTS.md rule 4,
  proposal P35).
- **AC56** `check`: (E66) Health reads each size's baseline from the loop's config as recorded there, with the date,
  the loop commit whose tally computed it and the builds it was taken from, and names them; a provisional baseline (a
  size with fewer than five landed builds) settles at the median of its first five once it has them. The judge, which
  sets builds against builds and never against a baseline, moves no verdict for a baseline.
- **AC57** `person`: (E66) David checks, after the build, that the tally counts E64's report as E64's builder and
  reviewers ran (about $11.47 and 62.7 minutes) and the spec runs' as their own work and their reviewers
  (spec-1d3c9a3bf691 no longer from its session's start), as AC48 to AC50 correct them (proposal P32).
- **AC58** `person`: (E66) David checks the baselines the epic records: for each size, the median dollars and minutes
  of its landed builds on the builder's configured model (as the tally counts them, AC4 and AC32) as AC48 to AC50
  correct them, in place of Proofhouse's values; a size with fewer than five such builds the median of those it has
  (Proofhouse's value while it has none), marked provisional; and the verdicts past retros recorded left as they were.
- **AC59** `check`: (E67) The specs are read from `docs/design/epics/`, one file `epNN-<name>.md` per epic (today's
  story), the index and the template beside them, by `scripts/dev epic <epic id | path | next> [--story <id>]`: an
  epic is `# EPn: <title>` with its `## Stories`, each `### STnn: <title>` (today's epic), each criterion tagged
  `(STnn)`, and the reader's JSON, usage and problems name the epic and the story to build in those words. Story ids
  are unique across every epic. `scripts/dev story` is gone (D-012).
- **AC60** `check`: (E67) `/pinax:feat <epic> <story>` (`/pinax:feat EP6 ST12`) and `/pinax:review` take the new ids;
  a new run's records are under its ST id and their fields name its story and epic in the new words; the brief and red
  ask for, and the tally, the judge and the defect count read, the trailers `Story: <ST id>` and
  `Fixes-story: <ST id>`; `retro decide <id> --accept` takes an ST id (D-012).
- **AC61** `check`: (E67) What was written before the rename is read through the mapping (`Enn` as `STnn`, `Sn` as
  `EPn`), never rewritten: a commit's `Epic: E12` as `Story: ST12` and `Fixes-epic: E12` as `Fixes-story: ST12`, a run
  directory named by an E id and a report or shared report carrying old ids as that ST id's, a proposal accepted into
  an E id as accepted into its ST id. The tally over the same history counts the same builds, costs, defects and
  verdicts before the rename and after it, each keyed by its ST id.
- **AC62** `check`: (E67) A build that crosses the rename completes: a run whose brief, records and tests commit the
  loop wrote in the old words (`tmp/loop/E67/`, `Epic: E67`, its section in `docs/design/stories/` at `origin/main`)
  is found, gated, reviewed, pushed and reported as ST67's by the renamed loop for as long as `origin/main` still
  holds the old layout.
- **AC63** `doc`: (E67) Every living document speaks the new words and ids: the epics, their index and template, the
  glossary's ids, AGENTS.md (its table, Commands and Commits: `Story: <id>`, `Fixes-story: <that story>`), the loop's
  README, skills and plugin description, and archcheck's table text. Decision records, the proposals' past text, and
  E67's own prose and criteria, which describe the rename in the words before it, stay as written; product crates,
  their tests and the harness keep the old ids their comments cite, read through the mapping (D-012).
- **AC64** `person`: (E67) David reads the renamed specs, the index and AGENTS.md's Commits after the build and finds
  no swapped word that reads wrong (a quotation, a word the script should not have touched), and runs the next
  `/pinax:feat` and `/pinax:retro` in the new words.

## Reference

The proposals and their arithmetic: `docs/design/proposals.json` (P2, P3, P4, from the S1 retro; P5 to P9, from the S2
retro; P10 to P14, from the S3 retro). P7 is accepted as David decided it, not as its record's title reads: the gate reports one number, and no line
count refuses or flags an epic (AC9). The loop: `.claude/skills/pinax/README.md`. Proofhouse's loop is the design it
follows; this story changes only what Pinax needs now. E58 and E59 are not a retro's proposals: they port Proofhouse's M0.01u (6c2ab82), M0.01zt (b3daaed), M0.01zu (4b12869) and M0.01zs (bbb9b0f, its ADR 0011), as David decided on 2026-12-15, with three faults Proofhouse met in them fixed before they could reach Pinax (E60). E62 to E64 carry the proposals
David accepted on 2026-12-19: P16, P20 and P23 (the retros of 2026-12-16), and P27, P28, P29 and P31 (the retro of
2026-12-18); P1 is dropped, superseded by P16. E65 builds David's decision of 2026-12-19 (D-010): an epic declares
its contexts and the brief computes the Read list; P24 (the Files' misses measured against the diff, from the S4 retro
of 2026-12-16) is dropped, superseded by it. E66 carries P32 to P35 (the retro of 2026-12-19), which David accepted
on 2026-12-19 together with a reset of health's baselines to Pinax's own builds; P36 stays open. E67 builds David's
decision of 2026-12-19 (D-012), which renames the units the specs and the loop name.

## Epics

### E48: Loop I: honest move pricing, the glossary gap, the cache-lifetime measure, specs runs apart

The S1 retro's accepted proposals P2, P3 and P4, and the fault it met: its own specs-only run was filed as a feat run
and counted in `health`. It needs no other epic's code; it is built right after E04 by name
(`/pinax:feat S16 E48`), since `scripts/dev story next` takes the first ready epic in story order.

- **Size**: M
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/tally.mjs` — moves priced by requests removed; longest wait and the 5-minute price
    - `.claude/skills/pinax/loop/report.mjs` — a specs-only run reported apart; the builder's longest wait
    - `.claude/skills/pinax/loop/lib.mjs` — what counts as a landed epic; the base of an epic with no brief yet
    - `.claude/skills/pinax/loop/brief.mjs` — the glossary gap; the risk of a brief written right after a landing
    - `.claude/skills/pinax/loop/config.json` — the published-language path table
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/README.md` — the new config key and measures
    - `docs/design/stories/index.md` — the glossary rule for Files

### E49: Loop II: a short CI wait, landed epics, size by what an epic holds, black-box slices, rtk reads

The S2 retro's accepted proposals P5, P6, P7 and P9, with P7 as David decided it (an epic's size is what it risks
and holds, never its lines), and the slicing rule of the story format that S3's E06 showed the loop lacked: a done
check that ran a crate's own tests in crates that did not exist yet, which no tests-only commit could make red. Built
by name (`/pinax:feat S16 E49`); S3's E40 depends on it.

- **Size**: M
- **Status**: done
- **Depends on**: E48
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/loop.mjs` — next names ci again while a run goes on
    - `.claude/skills/pinax/loop/lib.mjs` — a landed epic
    - `.claude/skills/pinax/loop/gate.mjs` — the ci step's bound; one size number, no line refusal
    - `.claude/skills/pinax/loop/brief.mjs` — the contexts an epic reaches; the done check's black-box flag; the spec focus
    - `.claude/skills/pinax/loop/review.mjs` — the size in the review brief
    - `.claude/skills/pinax/loop/tally.mjs` — rtk read
    - `.claude/skills/pinax/loop/config.json` — ci.timeout, measure, sizes
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the ci step's repeat; size
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/README.md`

### E50: Loop III: the published language's paths from the declaration

The S2 retro's proposal P8. The loop's table of which paths are published language is a second copy of what the
declaration gives each context (AGENTS.md rule 4), and it drifted: E48's review found rows naming paths no context
declares, and it still misses local.toml's files. E49 also read the declaration's contexts with a reader of its own
(no TOML library in the loop); archcheck already parses the declaration, so the loop takes both from the table
archcheck derives. A change to the declaration: a decision record in the same change and a review with the
architecture lens. Built by name (`/pinax:feat S16 E50`); it needs no code but E49's.

- **Size**: M
- **Status**: done
- **Depends on**: E49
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
    - `.claude/skills/pinax/loop/brief.mjs` — the glossary gap and the contexts an epic reaches, from archcheck
    - `.claude/skills/pinax/loop/config.json` — its published table and its declaration key removed
    - `.claude/skills/pinax/test/loop.test.mjs`
    - `.claude/skills/pinax/README.md`

### E57: Loop V: every build tallied, records that survive a rebase, honest CI, the architecture reviewer

The S3 retro's proposals P10 to P14, accepted by David together, as a loop epic carries one retro's proposals. Built
before E54, so E54's change to the declaration is the first the architecture reviewer reads, and by name
(`/pinax:feat S16 E57`). Each behaviour is proven through the loop's scripts, its black box.

- The tally reads a build whose worktree is gone: every landed report is also kept in the clone's shared git directory
  (P10); a spec run is charged for its own work, from its first edit of a changed path or its first commit.
- A rebase that leaves the change byte-identical keeps its red proof, its reviews and a spec run's records; the gate
  runs again; a hand push still reaches its CI verdict and report (P11).
- `ci` tells a job that never ran for want of a runner from a failure, reruns it once and keeps the verdict open, and
  shows each job queued, running or done (P12).
- The gate's list of test changes since red includes fixtures and the harness (P13).
- An architecture reviewer kind, due on any change to the declaration or its check, an epic's or the specs' (P14).

- **Size**: M
- **Status**: done
- **Depends on**: E50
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

### E54: Loop IV: published parts held to the files and to the glossary

The findings of E50's review with the architecture lens, which ran after it landed (the loop has no reviewer of that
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
- **Depends on**: E50, E57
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

### E60: Loop VIII: three faults in what the loop records closed

Three faults Pinax's loop shares with Proofhouse's, which Proofhouse met while building the changes E58 and E59 port
(David's decision of 2026-12-15), closed before those epics read the facts they spoil. A fix epic of its own, since a
fix and a feature never share one (index.md, "Slicing"), built first and by name (`/pinax:feat S16 E60`). Each
behaviour is proven through the loop's scripts, its black box.

- A spec's `Risk: high.` counts only as a sentence outside a code span, so an epic that quotes the rule does not rate
  itself high.
- `review record` refuses a finding with no title, or with a severity outside critical, high, medium and low, and asks
  for the review again; it never records it.
- Red counts only a failed assertion: a failure raised while a test was being set up (its sandbox, git identity, GnuPG
  home, or the binary) is not red, and is named.

- **Size**: S
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger), red and review among them, and no product code.
- **Status**: done
- **Depends on**: E54
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — a spec's `Risk: high.` outside code spans
    - `.claude/skills/pinax/loop/review.mjs` — a finding without a title or a known severity refused
    - `.claude/skills/pinax/loop/red.mjs` — a failure in a test's setup is not red
    - `.claude/skills/pinax/loop/config.json` — red's setup failures
    - `.claude/skills/pinax/test/loop.test.mjs` — each fault's test

### E61: Loop IX: the story reader reads a wrapped criterion and Files entry whole

A fix found while E58 and E60 were written and built: `scripts/dev story` keeps only the first line of a criterion
that wraps (the stories wrap them by two spaces, the reader takes four), so every brief of an S16 epic, the one story
that wraps its criteria, has carried them cut short; and it keeps only the first line of a Files list whose entry wraps by six spaces (it takes eight).
The reviewers read the story itself, which limited the harm. Built by name before E58 (`/pinax:feat S16 E61`), whose
criteria all wrap. Its black box is `scripts/dev story`'s own command, `cargo run -p xtask -- story`, run by
`tests/tests/story.rs` on a planted stories tree, as the archcheck tests run cargo on theirs. It needs no binary built
beforehand (and builds in a target directory of its own, never waiting on the cargo that runs the tests), so red sees the reader's answers, never a missing binary, and neither `scripts/dev` nor the loop changes.
A first build stopped at red because the loop takes no test under `xtask/tests/`.

- A criterion or a field that wraps onto lines indented under it is read whole, joined by single spaces.
- A Files entry that wraps onto lines indented deeper than its dash is one entry, its path still its code span.
- `scripts/dev story` prints each criterion as the story writes it, all its lines joined, and a nested list item under
  a criterion or a field is never joined to it.

- **Size**: XS
- **Risk**: medium: it changes how the story reader reads every story (`xtask/**`, no trigger in the table), so every brief and readiness answer, and no product code.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev check`
- **Files**:
    - `xtask/src/main.rs` — continuation lines for criteria, fields and Files entries
    - `tests/tests/story.rs` — the reader run on planted stories: wrapped criteria, fields and Files entries, nested items

### E58: Loop VI: loop changes judged on cost, time and quality, and each build's forecast

Proofhouse's M0.01u (6c2ab82), M0.01zt (b3daaed) and M0.01zu (4b12869), ported as David decided on 2026-12-15, after
E60 closes the three faults Proofhouse met in them. Built by name (`/pinax:feat S16 E58`). Each
behaviour is proven through the loop's scripts, its black box. It shows a sign (several loop scripts and skills
change) and stays whole: every part feeds the one verdict on a loop change, and the parts would be reverted together.

- Before the retro's proposer proposes, a script gives it the loop's files and the guarantees each enforces. Each
  proposal it records carries its files with those facts, its expectations in the tally's units and its advice. The
  record refuses one without them. Every proposal waits for David (M0.01u).
- The tally judges each landed loop change, an epic whose commits change the loop, once five builds of a size have run
  on the loop it brought. It sets cost and time against that size's builds before the change, and each proposal's
  expectations against what was measured. A run's report names the loop its brief ran on, so a build whose worktree
  is gone is still placed (M0.01u).
- The judge also weighs quality: findings per build by severity, CI runs red on the pushed head, and defects found
  later in landed code, which a fix names with a `Fixes-epic:` trailer beside its `Epic:`. Any signal past its
  threshold is a regression, whatever cost and time did. Changes that share a window of builds are judged as a set
  (M0.01zu).
- Each build's report sets the brief's risk, its declared size and that size's baseline beside the diff's risk, the
  measured lines and the build's cost. The tally names a risk trigger predicted over or under its diff in two builds
  or more, and changes nothing itself (M0.01zt).
- No loop proposal, and no revert of a loop change, lands without David; nothing reverts itself.

- **Size**: M
- **Risk**: medium: it changes the loop's own scripts and skills (`.claude/**`, a medium trigger) and AGENTS.md's Commits, and no product code.
- **Status**: done
- **Depends on**: E60, E61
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
    - `.claude/skills/pinax/skills/feat/SKILL.md` — when a fix carries `Fixes-epic:`
    - `.claude/skills/pinax/README.md` — loop changes are judged; the new keys and measures
    - `AGENTS.md` — Commits: the `Fixes-epic:` trailer

### E59: Loop VII: an epic's size and risk declared with a reason and re-rated from its code

Proofhouse's M0.01zs (bbb9b0f, its ADR 0011), ported as David decided on 2026-12-15, by D-007. Judgement makes each
call and writes its reason. Scripts give the facts and set floors that judgement cannot go below. Built by name
(`/pinax:feat S16 E59`), after E58, whose judge reads it as its first loop change. It stays whole: the prediction,
the re-rating and the records that set them side by side are one call made before the code and judged after it, and
neither half could be seen alone. Every open epic declares its risk before it lands (D-007).

- The brief takes an epic's Risk and its Size, each with its reason, as `origin/main`'s story has them, never as the
  checkout changes them. It refuses an epic with no Risk or no reason for it, naming what is missing. A size without
  a reason is a gap. The Files' triggers are facts beside the call, never the call.
- What runs before the code follows the declared risk. Once the code is committed, the general reviewer re-rates the
  size and the risk, each with a reason, from the facts a script gives. Its review is not recorded without them. The
  security reviewer and the reviewer of the fixes follow the highest re-rating, never below what the diff triggers or
  a spec's own `Risk: high.`. The architecture reviewer is still called by paths alone.
- The spec reviewer judges each epic's size and risk and their reasons against the stories index.
- Each report holds the declared and re-rated calls with their reasons, and the tally names a declared size or risk
  that its re-ratings keep moving.

- **Size**: M
- **Risk**: medium: it changes the loop's own scripts and skills and the story reader's size field, and no product
  code.
- **Status**: done
- **Depends on**: E58
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Files**:
    - `.claude/skills/pinax/loop/brief.mjs` — size and risk from `origin/main`'s story; the refusal; the general reviewer's re-rating brief; the spec reviewer's calls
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
    - `docs/design/stories/index.md` — Format: the size's reason on its line
    - `docs/design/stories/_template.md` — the same

### E62: Loop X: the builder's facts in its brief, the diff in each reviewer's

Proposal P16, which re-prices P1 on ten builds and supersedes it. Reading files is still the largest cost the loop
could remove: over ten builds, 280 of the builder's 685 requests only read facts ($1.74 a build), whole-file reads of
named paths carry 82% of what reads cost every role, and the general reviewer spends $0.61 a build the same way, a
diff too long for the shell costing it another read. The brief already holds the epic's criteria and a fact sheet per
domain; it now holds what the builder opens first. Exploring (grep, ls, find) is no fact a script can give, and stays
the builder's. Built by name (`/pinax:feat S16 E62`). Each behaviour is proven through the loop's scripts, its black
box. A declared bundle: what the builder is given and what each reviewer is given are two outcomes of one proposal,
printed by the same script under the same bound, and a revert takes both.

- The brief writes the epic's facts to one file, which its output names and the builder reads before any other: the
  epic's own section of its story, the current text of each file its Files list, and the lines of brain.py its
  `Ports (brain.py lines):` cite, each with its line numbers, brain.py found where the loop's config says.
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
    - `.claude/skills/pinax/loop/brief.mjs` — the epic's facts file: its section, its Files' text, the brain.py lines
      its Ports cite, bounded; each reviewer's brief with its range's diff inlined, bounded
    - `.claude/skills/pinax/loop/config.json` — where brain.py is; the bounds
    - `.claude/skills/pinax/test/loop.test.mjs` — each criterion's test
    - `.claude/skills/pinax/skills/feat/SKILL.md` — the brief: read its facts file first, a file only for what it lacks
    - `.claude/skills/pinax/README.md` — the facts file, the inlined diff, the new keys

### E63: Loop XI: honest numbers: each build counted as it ran, a severe event named, landed only once CI passed

Proposals P28, P20 and P23, and a fault in the report. The report takes the builder's model and effort from its brief,
not from what ran: E53 ran wholly on Sonnet and E11 began on it while their reports say Opus, so a Sonnet build is one
of the five that set Pinax's S baseline (S health $4.66 with it, $7.84 without), and the tally reads an accident of a
global default as a deliberate move of the builder's model (P28). The effort trial judges a treatment that never ran:
E60, E61 and E43 were briefed at medium in the trial and ran every request at high (P20). The judge needs a rise
strictly past 0.2, so a single critical or high finding, red CI run or later defect in a window of five never crosses
(P23). And `report --status landed` takes the word given: a change to the specs was once reported landed while its
macOS check was still rerunning, and health counted it. The fault's code came with the loop's port (3a389c7), before
any epic, so its fix names no earlier epic. Built by name (`/pinax:feat S16 E63`). Each behaviour is proven through the
loop's scripts, its black box. It shows a sign (the report, the tally and the brief change) and stays whole: every part
corrects what the tally counts from the same reports, as E48 carried its own run's fault beside its retro's proposals,
and a revert of one part would leave the others counting builds the first one keeps out.

- Each report records, for every role, the requests at each model and effort its transcript shows, beside what the
  brief set the builder.
- A build any of whose builder requests ran off the configured model is kept out of health, the size baselines, the
  effort trial, the judge's verdicts on loop changes and the verdict on a role's model, and listed apart with its
  split; an earlier report is read from its transcripts while they remain.
- The effort trial counts a build only when every builder request ran at the trial's effort, and the brief keeps
  briefing XS and S epics into it until that many have; the report, `next` and health name a build that ran off the
  effort it was briefed at.
- By these, E53 (all on Sonnet) and E11 (begun on Sonnet) leave health and the baselines while their transcripts
  remain, and E60, E61 and E43, briefed into the trial and run at high, are not trial builds.
- The judge's thresholds for critical and high findings, red CI runs and later defects go from 0.2 to 0; findings keep
  theirs of 1.
- `report --status landed` refuses a run whose CI on its pushed head has not passed, naming the step it is at.

- **Size**: M: it changes what health, the baselines, the trial and the judge count, and when a run may be called landed; four behaviours of the loop's numbers, bundled since each corrects what the tally reads from the same reports.
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger), the judge's guarantee and the
  report's landed status among them, and no product code; nothing raises it: it changes what is counted, refuses one
  more report, and keeps XS and S builds briefed at the trial's effort longer, which changes no rule a build is held to.
- **Status**: done
- **Depends on**: E58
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

### E64: Loop XII: review holes closed: the architecture reviewer on the fixes, a re-rating that records, published files named

Proposals P27, P29 and P31. `next` counts the architecture review as done once any exists, and asks for the reviewer of
the fixes only when the latest record is not at HEAD and holds a severe finding fixed: in E10 the security review, due
only after the fixes, ran at HEAD and stood in for it, the tests reviewer's fixed high finding sat in an earlier record,
and D-008's change to the declaration, made in a fix, was read by no architecture reviewer (in four of the five builds
that had one, the declaration changed after its review) (P27). Three of S5's seventeen reviews failed to record at
first, two of them the general reviewer's nested re-rating closed in the wrong place, which E11's record reported as "no
findings block" though a block was there (P29). Builders reject findings that ask to name a published output file
because rule 1 reads as if every edit of the declaration were a map change, so the declaration drifts and the
glossary gap cannot see an unnamed file: `crates/pinax-pages/src/py.rs`, behind published messages, is in no part
(P31). Built by name (`/pinax:feat S16 E64`). Each behaviour is proven through the loop's scripts, its black box, and
the rule by AGENTS.md and D-005. It stays whole: the three close holes in the one review guarantee, mostly in the same
script and the general reviewer's brief, and P31's fact for the reviewer rests on the line its rule draws.

- Once the architecture reviewer has read a change, a fix after its review that changes the declaration, its check or
  a decision record calls it again, on the fixes since its review, before the change is ready.
- A review first due after the fixes never stands in for the reviewer of the fixes, and a critical or high finding
  fixed in any record, the tests reviewer's included, calls it.
- The general reviewer gives its re-rating flat beside its findings, the nested form still read; `review record`
  reports a block that does not parse, with the parser's message, apart from a missing one.
- AGENTS.md rule 1 and D-005 say that naming a file in a context's published part is rule 7's bookkeeping, fixed in the
  epic whose finding asks for it: contexts, their paths, `owns`, `reads` and `uses` stay the map, and changing them
  still takes a decision record and a second reviewer.
- The general reviewer's brief lists each changed file of a context with published parts that no part of it names.
- The risk table's architecture row takes decision records (`docs/design/decisions/**`), so a change that writes or
  amends one is read by the architecture reviewer at its first review too, not only after a fix.

- **Size**: M: three holes in the review guarantee (when a review is due, what records, what the reviewer is shown) and the line between the map and the published language in AGENTS.md rule 1 and D-005; bundled because they share the review's state and the general reviewer's brief.
- **Risk**: medium: it changes the loop's own scripts (`.claude/**`, a medium trigger) where the review guarantee is
  met, asking for more reviews and never fewer, and rule 1's line between the map and the published language, which
  David drew in accepting P31, amending D-005; no product code and no declaration, so nothing raises it. A change never
  grades itself, so the architecture row this epic adds cannot read its own D-005 amendment: the parent session gives
  it an architecture-lens review by hand after it lands, as it gave D-008's.
- **Status**: done
- **Depends on**: E57, E59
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

### E65: Loop XIII: an epic declares its contexts, and the brief computes what the builder reads

David's decision of 2026-12-19, recorded in D-010. An epic's Files are a prediction written weeks before its build:
thirteen of the fourteen product builds changed files their lists left out (E09 20, E10 16, E41 14, E08 12), a path the
lists named was never changed in any S5 build, and files move between drafting and building (E10 created a file E11's
list gave to E11; E43 moved page resolution). A list of files to change also says where the code lands, which is the
declaration's and the builder's to say. An epic now declares only what stays true until it is built: the contexts it
works in, the commands it adds or extends (its Commands line), and, if it likes, existing files worth reading first
(most useful where its contexts give nothing to read: the loop, the tools). What the builder reads is computed when its
build starts, from `origin/main`, so it is never stale and steers nothing. P24, which would have measured the lists'
misses, is dropped, superseded. Built by name (`/pinax:feat S16 E65`), after E62, whose facts file it changes, and E64,
with which it shares the review guarantee: E64 lists the unnamed published files of the diff in the general reviewer's
brief and changes what the risk table's architecture row calls, and E65 moves the glossary gap onto the same diff and
takes the Files out of what calls a reviewer. Each behaviour is proven through its black box: the story reader by
`tests/tests/story.rs`, the derived table by `tests/tests/archcheck.rs`, the loop by its own scripts.

It lands second. A change to the specs before it, reviewed against the story format as any is, gives every open epic
its Contexts line, and a Read line where useful, and moves into its prose the words its Files entries said beyond their
paths, while every epic keeps its Files list: the story reader on `origin/main` ignores a field it does not know, so
every brief reads the Files as before. E65 then teaches the reader and the brief the new fields, and once they no
longer read Files it removes the open epics' Files lines and the Files rule of the stories index and the template.

It replaces criteria of this story built on Files: AC2 and AC5 (the glossary gap from the Files) with AC45 and AC46,
AC6, AC9 and AC22 (risk, contexts and triggers predicted from the Files) with AC44, AC29's Files entry with AC41, and
AC30's text of the listed files with AC42. The tests that pin them, the loop's and `tests/tests/story.rs`, change in a
commit of their own, which the gate lists for the reviewer (AGENTS.md, "Never").

- The story format: an open epic carries `- **Contexts**: <name>; <name>…`, the declaration's names of the runtime
  contexts it works in (Build and verification when it changes the loop, the story reader, archcheck, the dev commands,
  Nix or CI), separated by semicolons since a name may hold a comma, and no Files. It may carry ``- **Commands**: `pinax
  <verb>`, …``, the commands it adds or extends, and `- **Read**: `path` — why; …`, existing files worth reading as
  context, each with its reason, never a list of files to change. A done epic's Files stay as history.
- The story reader returns `contexts` in place of `files`, `commands`, and `read`, each path with its reason, taking the
  context names from the loop's table of the declaration; an open epic with no Contexts, a name the declaration does not
  hold, or a Files list is a problem of its story.
- archcheck's derived table also gives each context's crate and the names of its ports: those its `ports` key lists
  and those a `[[port]]` entry's `defined_in` gives it, so the Kernel's ports count.
- The brief computes the Read list at `origin/main`: for each command on the epic's Commands line (prose never counts),
  the verb's module under `crates/pinax-cli/src/cmd/` when it has one, the verb's entry in the Command-line surface and
  the glossary's paragraphs naming it; the brain.py lines its Ports cite; the files its Read line names; then for each
  declared context, in the declaration's order, its crate root, the file declaring each port the declaration gives the
  context, wherever the port's `defined_in` places it, and the files its published parts name. A helper module under
  `cmd/` is never a command. Each file is given once, only if it exists at `origin/main`, bounded as E62 bounds its
  files, and E62's facts file prints this list where it printed the Files' text. A Read path that does not exist at
  `origin/main` makes the epic not ready, named, so a stale entry is caught at brief time, never trusted. The brief's
  fact sheet per domain covers the domains the declared contexts' paths reach.
- Risk before the code is the declared call (D-007): the brief computes no triggers from a list of paths, the reviewers
  that paths call (the architecture reviewer) are called by the diff's paths, the report predicts no triggers, and the
  tally's trigger misses count only the reports that predicted some.
- The glossary gap is found on the diff: the gate and the general reviewer's brief name each file the change touches in
  a published part when the change leaves the glossary unchanged (AGENTS.md rule 7), a fact for the reviewer, never a
  refusal.
- D-005 and D-007 are amended where they rely on Files, each with a line pointing at D-010: D-005's contexts an epic's
  Files reach, D-007's Files' triggers beside the call and its Reversal, which returned them as the prediction.
- The open epics' Files lines go, and with them the Files rule of the stories index and the template; the index's
  Size, Risk and Slicing text, the feat and review skills, the loop's README and archcheck's table text read the
  Contexts and Read lines instead.

Its own section carries the form it brings, its Contexts and Read lines, beside the Files list that the reader on
`origin/main` still requires of every epic; its own change removes that list with the others.

- **Size**: M: a loop epic, split only by what it risks (index.md, "Slicing"), and it changes no declaration
  (archcheck's table gains derived fields, no context, path or read), so nothing goes apart for an architecture
  review. The conversion of the stories is already a change of its own. What is left is one switch: the reader and the
  brief must stop reading Files together, since either alone leaves a brief with no field to read; the glossary gap on
  the diff and archcheck's crates and ports could each land alone, but each serves only that switch: alone, the first
  would double the gap the brief still finds in the Files, and the second would give a table nothing reads.
- **Risk**: medium: it changes what every brief and readiness answer reads (`.claude/**` and archcheck's table, medium
  triggers, archcheck's calling the architecture reviewer; `xtask/**`, no trigger), moves the glossary gap from the
  Files to the diff and drops the Files' triggers, which no floor relies on; no product code, and the risk floor, the
  reviews and the done check keep every guarantee they hold from the diff.
- **Status**: done
- **Depends on**: E62, E64
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev test tests/tests/archcheck.rs && scripts/dev test .claude/skills/pinax/test && scripts/dev check`
- **Contexts**: Build and verification
- **Read**: `.claude/skills/pinax/loop/brief.mjs` — where the Files are read today: the touches, the contexts beside
  the size, the glossary gap, the triggers and the reviewers they call; `.claude/skills/pinax/loop/gate.mjs` — what the
  gate already reads from the diff; `.claude/skills/pinax/loop/report.mjs` — the forecast's predicted triggers;
  `.claude/skills/pinax/loop/tally.mjs` — the trigger misses; `xtask/src/main.rs` — the story reader's fields and
  problems; `tools/archcheck/src/table.rs` — the table archcheck derives for the loop

### E66: Loop XIV: each run counted as it ran, like judged with like, the loop's tests split and run once, new baselines

Proposals P32 to P35, from the retro of 2026-12-19, and the reset of health's baselines David decided with them: "we
have changed a lot the loop and how we build", so each size's price is now set against Pinax's own builds. P36 stays
open. Built by name (`/pinax:feat S16 E66`). Each behaviour is proven through the loop's scripts, its black box.

- A report counts its own run (P32). It starts a run at the end of the session's last report for another run, so E64,
  whose follow-up change to the specs reported first, was counted from 05:25:03 alone: $0.12, 0 minutes and 0 agents,
  against $11.47 and 62.7 minutes in its transcripts. It dates an agent by its transcript's first line, now stamped
  with the parent session's start, so a report with a finite start drops every agent: spec-6e2e0d2e7ff8 lost its four
  reviews ($1.14), and the four architecture reviews P27 called in E64's session never reached the judge. It reads
  only its own worktree's events, so spec-1d3c9a3bf691 was charged $365.04 and 9,424 minutes from its session's start,
  against its six siblings' $1.76 to $5.98. Now an agent counts from its first request, a feat build from its first
  brief in the session, less any run nested in it, and a change to the specs from its own first event; the session's
  other runs come from the shared reports; a later report of a run never narrows an earlier one. The three faults
  came with the loop's port (3a389c7), before any epic (E57 changed only where a spec run's first edit is found), so
  their fix names no earlier epic and carries no `Fixes-epic:`.
- The reports already written are corrected by the tally, not rewritten: it reads a report written before the new
  span from its transcripts while they remain, by the same span the report computes, as E63 reads an earlier report's
  models (AC32). A `report` rerun on a landed run was the other way: it would rewrite a landed record, would need the
  events of worktrees since removed, and would meet the rule that a later report never narrows an earlier one, which
  spec-1d3c9a3bf691's correction must do. A report whose transcripts are gone stays as written, and is named.
- The judge compares like with like (P33). All ten changes judged on M read "regressed", nine on findings and three on
  a severe one, because their after-windows hold the four high-risk M builds, which call four to six reviewers instead
  of two (all findings 4.2 a build to 8.0), while the general reviewer, the one every build has, held at 3.8 a build
  throughout; the one high finding behind every severe verdict was the tests reviewer's on E10's tests commit. Quality
  now counts the general reviewer's findings, the other kinds shown apart, and each window holds builds of one size and
  one declared risk; matched so, the medium M rise P33 measured stays ($8.33 to $11.62), and the mix goes.
- How thin a window may be: each side must hold the judge's `least` builds, five, where today the side before needs
  one. Five is what health settles a baseline on and what the judge already asks of the side after: a median of fewer
  is one or two builds' accident (E53 alone moved S health from $7.84 to $4.66), and a side of one build is part of what
  misread these verdicts. A thinner window reads too early, naming its builds, and never falls back to the mixed
  window, which would bring back what P33 removes. The cost is known: the high-risk M window (four builds) and most S
  and XS windows read too early for longer, while the medium M window, where most loop changes land, is judged now.
- The loop's tests split by step (P34). `loop.test.mjs` is one file of 154 KB, its tests run one after another, past
  the fact sheet's 32 KB bound, so every loop epic's builder reads it in ranges; red runs it whole (E62's red took 9.8
  minutes against 0.1 for a product red). Split by step over one harness module, red runs the files a tests commit
  changes, and `scripts/check.d/loop` runs them all at once. A test file passing the bound fails a test, so it never
  grows back. It is a refactor the epic needs, declared with what must not change: every test keeps its name and
  its assertions, and none is lost. The tests that move pass as they did; red proves the new ones.
- The done check's tests run once (P35). The gate reuses the full check only for a done command equal to it, so every
  S16 gate runs the loop's suite twice, about six minutes a loop M build. Now `scripts/dev check` writes JUnit reports
  of the tests it runs, as `scripts/dev test --junit` already does (today it writes none, and the gate looks for
  failures in reports nothing writes), and a `scripts/dev test` done command whose every test file those reports name,
  at the same commit and passing, is counted from that run. The evidence stays the check's own run (AGENTS.md rule 4):
  no list of what the check runs is kept beside it, and a done command the reports do not cover runs as before.
- The baselines reset (David). Health's baseline for each size becomes the median dollars and minutes of its landed
  builds on the builder's configured model, as the tally already counts them (stopped runs, changes to the specs and
  builds off the model left out), taken once P32's corrections apply, so E64 and the others count as they ran. Each is
  recorded in the loop's config with its date, the loop commit whose tally computed it and the builds it was taken
  from, in place of Proofhouse's values; it is a decision taken at a date, kept as one, not a copy of a fact kept in
  step. A size with fewer than five such builds gets the median of those it has, provisional, and settles on its first
  five as today. The judge sets builds against builds, never against a baseline, so the reset moves none of its
  verdicts, and those past retros recorded stay as they were.

It stays whole, as a loop epic carries the proposals one retro has David accept together and is split only by what it
risks (index.md, "Slicing"): P32, P33 and the reset change what the numbers count, each read by the next (the judge
and the baselines from the corrected reports), and P34 and P35 change how the same suite runs, P35's reuse reading the
reports of the files P34 splits.

- **Size**: M: four proposals of one retro and the baseline reset, in the report, the tally, the gate, the full
  check's JUnit reports (`scripts/dev`), the loop's config and its tests; a loop epic split only by what it risks, and
  it changes no declaration, so nothing goes apart.
- **Risk**: medium: it changes the loop's own scripts, its check and the dev commands (`.claude/**`,
  `scripts/check.d/loop` and `scripts/dev`, medium triggers), the judge's and the done check's guarantees among them,
  and no product code; nothing raises it: the judge and health change what they count, never a rule a build is held
  to, `scripts/dev check` only adds the reports of the tests it already runs, and the done check counts a command only
  on the check's own evidence that its tests ran and passed at the same commit, so no test goes unrun.
- **Status**: open
- **Depends on**: E65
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

### E67: Loop XV: stories become epics and epics stories

David's decision of 2026-12-19, recorded in D-012. The specs name the large unit a story (S1 to S16) and the slice one
build delivers an epic (E01 to E67), the inverse of the usual agile usage, so David and every agent the loop briefs
read them backwards. The large unit becomes an **epic**, EP1 to EP16, and the slice a **story**, ST01 to ST67, the
numbers kept, under letters never used before so that every old id reads one way: an old `E12` is `ST12`, an old `S6`
is `EP6`. Built by name (`/pinax:feat S16 E67`), after E66, since both change the report and the tally. This section
and its criteria (AC59 to AC64) describe the rename in the words before it, and stay as written once it lands, as a
decision record does: only the section's heading and the ids of its fields are renamed.

- The specs move: `docs/design/stories/` to `docs/design/epics/`, `sNN-<name>.md` to `epNN-<name>.md`, the index and
  the template with them; inside, `## Epics` becomes `## Stories`, each `### STnn: <title>`, each criterion tagged
  `(STnn)`, and the loop's config names the new folder. The reader becomes `scripts/dev epic <epic | path | next>
  [--story <id>]` (xtask's `epic`), its JSON, usage and problems in the new words. Its black-box test keeps its file,
  `tests/tests/story.rs`, since the reader still answers with the story to build, so the done check below runs on
  either side of the rename; its tests and the loop's change in a commit of their own, which the gate lists for the
  reviewer (AGENTS.md, "Never").
- The loop speaks the new words: `/pinax:feat <epic> <story>` (`/pinax:feat EP6 ST12`) and `/pinax:review` take the
  new ids; a new run's records are under its ST id, their fields naming its story and its epic; the brief and red ask
  for `Story: <ST id>`, and a fix of code an earlier story landed carries `Fixes-story: <that story>` (the judge's key
  in the loop's config); the brief, the gate, the reviewers' briefs, the report, the tally, health and the retro say
  story and epic in the new sense; `retro decide <id> --accept` takes an ST id, and `docs/design/proposals.json` keeps
  its past text.
- History is read through the mapping, never rewritten: an old trailer, a run directory named by an E id, a report or
  a shared report (AC15) carrying old ids, and a proposal accepted into an E id are each read as its ST or EP id. The
  tally over the same history counts the same builds, costs, defects and verdicts before and after the rename, keyed
  by the new ids.
- The build crosses its own rename. Its brief, its records and its tests commit come from the loop as `origin/main`
  has it, in the old words (`tmp/loop/E67/`, `Epic: E67`, this section in `docs/design/stories/s16-build-loop.md`,
  where the brief reads its size, risk and done check at the base); its later steps run the renamed loop, which must
  find them as ST67's while `origin/main` still holds the old layout, until it lands.
- The prose is renamed by a deterministic script, not by hand. The one prepared for an earlier plan to rename stories to
  milestones (the main checkout's `tmp/scratch/rename-milestones.mjs`, untracked) moves the files with `git mv`,
  rewrites the paths to them everywhere and the words in the living Markdown, and leaves decision records' and
  `proposals.json`'s words as written. The build adapts it to this rename:
  - two words change at once, each into the other, so it goes through a placeholder: `story` to a placeholder,
    `epic` to `story`, the placeholder to `epic`, with their plurals and capitals and the trailers' `Epic:` and
    `Fixes-epic:` among them; one after the other would turn both into one word. Ids move as `Sn` to `EPn` and `Enn`
    to `STnn`, which no new id matches;
  - it leaves decision records whole, their paths included (D-012 states the mapping in both words), `proposals.json`
    as written but for the paths to the moved files, and this section's prose and its criteria as written;
  - it refuses a tree it has already renamed (the specs no longer under `docs/design/stories/`), since a swap run
    twice swaps back. On a new base the build restores the base's prose and reruns it, which replaces resolving
    conflicts by hand.
  The script stays in the build's own `tmp/scratch/`, never committed. Code is the builder's, held by the tests:
  identifiers, regexes, the records' fields and the trailers need judgement, so the script leaves `.mjs`, `.rs`,
  `.json` and shell scripts to it, and archcheck's table text changes by hand, its generated table regenerated.
- What keeps its old ids: commit messages, run records, accepted decision records and the proposals' past text; and
  the product crates, their tests and the harness, whose comments cite old ids as history (`(from E21)`), read through
  the mapping as a commit message is. The rename changes no product code: a comment in `crates/pinax-gate/**` alone
  would floor the diff at high.

It stays whole, as a loop epic is split only by what it risks (index.md, "Slicing"): the move, the reader and the loop
cannot land apart, since a reader that does not find the files the specs moved to, or a loop that reads the reader's
answer in the other words, stops every build, and each would be reverted with the rest; the prose is one script's run.

- **Size**: M: one change of names across the specs, the reader and the loop's scripts, config, skills and tests, with
  history read through a mapping and a build that crosses its own rename; a loop epic split only by what it risks, and
  it changes no declaration (archcheck's table changes its text, no context, path or read), so nothing goes apart.
- **Risk**: medium: `.claude/**` (the loop's scripts, config, skills and generated table), `scripts/**`
  (`scripts/dev`'s command) and `tools/archcheck/**` (the table's text, which calls the architecture reviewer) are
  medium triggers, and `xtask/**`, the specs, AGENTS.md and the glossary trigger none, since the script leaves
  `docs/design/decisions/**` whole. It changes what every build writes and reads (the reader, the trailers, the
  records) and crosses its own rename, so not low; nothing raises it: no product code changes, AGENTS.md's commit
  rules keep every rule and change their trailers' words, the glossary changes the epic ids its prose cites and no
  published word of `pinax`, and history is read, never rewritten, with the tally's numbers pinned equal before and
  after.
- **Status**: open
- **Depends on**: E66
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
