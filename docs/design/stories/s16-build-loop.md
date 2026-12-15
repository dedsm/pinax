# S16: The build loop

## When it is done

The loop's own changes, from the retros' proposals David accepted, are built through `/pinax:feat` like any epic: the
tally prices its moves honestly, the brief catches a published-language change whose Files leave out the glossary, the
tally measures what the cache lifetime should be, and a retro or a specs-only change never counts as a build. The
loop never waits on CI past a short cache's lifetime, knows a landed epic, judges an epic's size by what it risks and
holds rather than its lines, keeps every epic a black-box slice, counts every read, and takes the published language's
paths from the architecture declaration instead of a copy, holding every published part to the files and to the glossary.
The tally sees every landed build at its true cost, a rebase or a runner shortage never costs a build its records or
its verdict, the gate shows every test change made after red, and a change to the declaration is reviewed with the
architecture lens.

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
- **AC16** `check`: (E57) A rebase that leaves a change byte-identical keeps its red proof and its reviews (matched by
  `git patch-id --stable`); a spec run is known by its first commit's patch-id; a change pushed outside `loop.mjs push`
  still gets its CI verdict and report once it is in the base. The gate runs again on the rebased head (proposal P11).
- **AC17** `check`: (E57) `ci` reads each run's jobs: a job cancelled before any step ran, for want of a runner, is
  rerun once and the verdict stays open, never "CI failed"; its text shows each job queued, running or done
  (proposal P12).
- **AC18** `check`: (E57) The gate lists every test path changed since red, fixtures and the harness included and
  named as such (proposal P13).
- **AC19** `check`: (E57) A change, an epic's or the specs', that touches the declaration or its check
  (`architecture.toml`, `tools/archcheck/**`, a `clippy.toml`) needs a review by an architecture reviewer (Opus) on
  AGENTS.md rules 1 to 5, the declaration against the code, the generated files and a decision record in the same
  change, before it is ready (proposal P14).

## Reference

The proposals and their arithmetic: `docs/design/proposals.json` (P2, P3, P4, from the S1 retro; P5 to P9, from the S2
retro). P7 is accepted as David decided it, not as its record's title reads: the gate reports one number, and no line
count refuses or flags an epic (AC9). The loop: `.claude/skills/pinax/README.md`. Proofhouse's loop is the design it
follows; this story changes only what Pinax needs now.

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
- Red and review records survive a rebase that leaves the change byte-identical, matched by its patch-id; the gate runs
  again; a spec run keyed by its first commit's patch-id; a hand push still reaches its CI verdict and report (P11).
- `ci` tells a job that never ran for want of a runner from a failure, reruns it once and keeps the verdict open, and
  shows each job queued, running or done (P12).
- The gate's list of test changes since red includes fixtures and the harness (P13).
- An architecture reviewer kind, due on any change to the declaration or its check, an epic's or the specs' (P14).

- **Size**: M
- **Status**: open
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
- **Status**: open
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
