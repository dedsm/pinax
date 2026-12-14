# S16: The build loop

## When it is done

The loop's own changes, from the retros' proposals David accepted, are built through `/pinax:feat` like any epic: the
tally prices its moves honestly, the brief catches a published-language change whose Files leave out the glossary, the
tally measures what the cache lifetime should be, and a retro or a specs-only change never counts as a build.

## Acceptance criteria

- **AC1** `check`: (E48) The tally prices a move that gives a role its facts from a script by the requests it would
  remove (their cache reads and output at the role's prices, and the cache write of the facts added), not by the
  share of calls times the role's dollars (proposal P2).
- **AC2** `check`: (E48) The brief reports a spec gap when an epic's Files change the published language (a command,
  flag, exit or refusal code, store file, contract or hook protocol, by a path table in the loop's config) and do not
  list `docs/design/architecture/glossary.md` (proposal P3).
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

## Reference

The proposals and their arithmetic: `docs/design/proposals.json` (P2, P3, P4, from the S1 retro). The loop:
`.claude/skills/pinax/README.md`. Proofhouse's loop is the design it follows; this story changes only what Pinax
needs now.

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
