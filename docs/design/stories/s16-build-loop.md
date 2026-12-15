# S16: The build loop

## When it is done

The loop's own changes, from the retros' proposals David accepted, are built through `/pinax:feat` like any epic: the
tally prices its moves honestly, the brief catches a published-language change whose Files leave out the glossary, the
tally measures what the cache lifetime should be, and a retro or a specs-only change never counts as a build. The
loop never waits on CI past a short cache's lifetime, knows a landed epic, judges an epic's size by what it risks and
holds rather than its lines, keeps every epic a black-box slice, counts every read, and takes the published language's
paths from the architecture declaration instead of a copy, holding every published part to the files and to the glossary.
The tally sees every landed build at its true cost, a rebase that leaves the change as it was keeps its red proof and its
reviews, a runner shortage never reads as a failure, the gate shows every test change made after red, and a change to the declaration is reviewed with the
architecture lens. Every landed loop change is judged against what it promised, on cost, time and quality, and no loop proposal, and no revert of a loop change, lands without David; each build's report sets what was predicted beside what happened; and an epic's risk, and its size's reason, are declared when it is written, read from `origin/main`, and re-rated from its code.

## Acceptance criteria

- **AC1** `check`: (E48) The tally prices a move that gives a role its facts from a script by the requests it would
  remove (their cache reads and output at the role's prices, and the cache write of the facts added), not by the
  share of calls times the role's dollars (proposal P2).
- **AC2** `check`: (E48) The brief reports a spec gap when an epic's Files change the published language (a command,
  flag, exit or refusal code, store file, contract or hook protocol: by a path table in the loop's config, which E50
  replaces with the published parts each context of the declaration owns, AC12) and do not list
  `docs/design/architecture/glossary.md` (proposal P3).
- **AC3** `check`: (E48) The tally records, for each build, the builder's longest wait between two requests and what
  its cache writes would have cost at the 5-minute rate against what they cost, so a later retro can choose the cache
  lifetime from five runs (proposal P4).
- **AC4** `check`: (E48) A specs-only change sent through the loop (a retro's proposals, a story edit) is reported as
  what it is, not as a feat build, and its report counts only its own session's work since it began; `health`, the
  tally's builds and the retro rhythm count landed epics only, never a stopped run or a specs-only one.
- **AC5** `doc`: (E48) The stories index says that an epic whose Files change the published language lists the
  glossary too (proposal P3).
- **AC6** `check`: (E48) A brief written right after another epic landed (HEAD equal to `origin/main`, no brief of
  its own yet) takes its risk from its own Files, never from the previous epic's diff.
- **AC7** `check`: (E49) The ci step returns within 240 s: a run still going is reported as still running, and
  `next` names ci again (proposal P5).
- **AC8** `check`: (E49) Once an epic's pushed head is in the base, `next` says the epic landed and points at the
  next ready epic, never at rebuilding it (proposal P6).
- **AC9** `check`: (E49) The gate reports one size number, the lines of code and of tests together, for the
  builder and the review brief; it measures the loop's own scripts and tests too; and no line count refuses or flags
  an epic. The brief reports the contexts an epic's Files reach, from the declaration, beside its size (proposal P7,
  as David decided: size is what an epic risks and holds, not lines).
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
- **AC22** `check`: (E58) Each build's report sets what was predicted beside what happened: the brief's risk and
  triggers against the diff's, the declared size beside the measured lines, and the declared size's baseline against
  the build's cost. The tally names a risk trigger predicted over or under its diff in two builds or more.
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
  dash), so every brief carries each criterion as written; a list item is never taken for a continuation.

## Reference

The proposals and their arithmetic: `docs/design/proposals.json` (P2, P3, P4, from the S1 retro; P5 to P9, from the S2
retro; P10 to P14, from the S3 retro). P7 is accepted as David decided it, not as its record's title reads: the gate reports one number, and no line
count refuses or flags an epic (AC9). The loop: `.claude/skills/pinax/README.md`. Proofhouse's loop is the design it
follows; this story changes only what Pinax needs now. E58 and E59 are not a retro's proposals: they port Proofhouse's M0.01u (6c2ab82), M0.01zt (b3daaed), M0.01zu (4b12869) and M0.01zs (bbb9b0f, its ADR 0011), as David decided on 2026-12-15, with three faults Proofhouse met in them fixed before they could reach Pinax (E60).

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
criteria all wrap. Its black box is the story reader's own binary, run on a planted stories tree from `tests/tests/`
through the harness, as the build's other tool, archcheck, is driven: `scripts/dev` builds it and names it to the
tests (`PINAX_XTASK`), and the harness finds it. A first build stopped at red because the loop takes no test under
`xtask/tests/`; the harness's seam needs no change to the loop.

- A criterion or a field that wraps onto lines indented under it is read whole, joined by single spaces.
- A Files entry that wraps onto lines indented deeper than its dash is one entry, its path still its code span.
- `scripts/dev story` prints each criterion as the story writes it, all its lines joined, and a nested list item under
  a criterion or a field is never joined to it.

- **Size**: XS
- **Risk**: medium: it changes how the story reader reads every story (`xtask/**`, no trigger in the table) and the dev commands (`scripts/**`, a medium trigger), so every brief and readiness answer, and no product code.
- **Status**: open
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/story.rs && scripts/dev check`
- **Files**:
    - `xtask/src/main.rs` — continuation lines for criteria, fields and Files entries
    - `tests/tests/story.rs` — the reader run on planted stories: wrapped criteria, fields and Files entries, nested items
    - `tests/src/lib.rs` — the story reader's binary (`PINAX_XTASK`), found as archcheck's is
    - `scripts/dev` — builds xtask with the binaries the black-box tests drive, and names it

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
- **Status**: open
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
- **Status**: open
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
