# S14: Meetings, evidence and performance reviews

## When it is done

Series and meetings with carried topics, evidence lines and performance reviews, with neutral ids for pages about people.

## Acceptance criteria

- **AC1** `test`: (E31) derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.
- **AC2** `test`: (E32) `pinax meet REF [--date --topic --prep --list --series]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. meetings.md generated file: one line per series with its cadence, last and next meeting.
- **AC3** `test`: (E32) `meet --json`: pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.
- **AC4** `test`: (E33) `new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.
- **AC5** `test`: (E34) `new resource --perf-review --due D [--subject P]`. `pinax perf [REF] [--write --json --list --new]` (pinax.perf/1, pinax.reviews/1). Review cycles (reviews.cycle/anchor, review_cycle/review_anchor). The review_missing token. The Prepare section in day.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E31: Meetings I: neutral ids, series shape, new --series, mv --neutral, N1/N2

derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.

meetings.md lists each series' last and next meeting, which the series state gives; it arrives with that state (E32).

The Meetings context's crate begins here. Neutral ids use the `sha2` crate and `data-encoding` for base32 (D-003).

The sensitive set reaches the contracts here: pinax.links/1 (E08) writes `sensitive: false` for every PageRef until it does, and from this epic each PageRef of a sensitive page (a series page, a meeting under a series, a review or evidence page about a person: brain.py's `_sensitive_paths`) says `true`, as brain's `_link_ref` does.

Ports (brain.py lines): 5213–5331, 6043–6133, neutral parts of 4946–5192, series branch of 4206–4367.

Brain tests to cover: test_fast_series (shape, neutral, rules), test_slow_series (mv --neutral, N2 commits).

- **Size**: M
- **Risk**: high: neutral ids and the N1 and N2 rules keep a person's name out of file paths, which git-crypt leaves in plaintext, so a wrong id or rename leaks it.
- **Status**: open
- **Depends on**: E25, E14, E11, E17
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/series_shape.rs && scripts/dev test tests/tests/neutral.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax new`, `pinax mv`, `pinax check`, `pinax links`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — data-encoding (base32); sha2, unless E29 has added it
    - `crates/pinax-meetings/Cargo.toml`
    - `crates/pinax-meetings/clippy.toml`
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/neutral.rs`
    - `crates/pinax-meetings/src/sensitive.rs`
    - `crates/pinax-views/src/links.rs` — each PageRef's `sensitive` from the sensitive set
    - `crates/pinax-meetings/src/series.rs`
    - `crates/pinax-meetings/src/rules.rs`
    - `crates/pinax-meetings/src/relocate.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-meetings
    - `crates/pinax-cli/src/args.rs` — `new --series --with --cadence --grace-days --dstask-tag`, `mv --neutral`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — v20/N1/N2 findings
    - `crates/pinax-cli/src/cmd/new.rs`
    - `crates/pinax-cli/src/cmd/mv.rs`
    - `tests/tests/series_shape.rs`
    - `tests/tests/neutral.rs`

### E32: Meetings II: meet in text and JSON, meetings.md, and meetings in the day and health

Three outcomes, bundled for the series state they all show (who a series is with, its last and next meeting, whether it is overdue); the reviewers judge each, and a revert takes them whole:

- `pinax meet REF [--date --topic --prep --list --series --json]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. Its reads give text and, with `--json`, pinax.series/1 (`--series`), pinax.prep/1 (`--prep`) and pinax.meetings/1 (`--list`), each pair rendered from one view (AGENTS.md rule 6). Topic ids use the `sha1` crate (D-003).
- `pinax reindex` keeps `mocs/meetings.md`: one line per series (its title through an alias, who it is with, the cadence, the last and the next meeting), through the GeneratedFile provider point E11 opened. It depends on the pages alone, never on the date, and a planned meeting makes it stale.
- `pinax day` and `pinax health` show the meetings: an active series whose next meeting is overdue or within `meetings.lead_days` is a meeting item, and the `meetings` token counts the overdue ones, contributed through the dated-item and token sources the day (E45) and health (E27) read.

It stays whole though a person could use meet and the day's meetings apart: the day's part is a contributor through ports the day already has, about 35 lines of brain (8298–8332) that alone would pay a build's fixed cost for little, and every part shows the one series state.

A series' next meeting is the earliest planned one, else the last held one (or the series' creation) plus the cadence (Nd, Nw or Nm, the day clamped to the month's end), on the kernel's date arithmetic (E43), which gains adding months; the kernel's own tests cover the cadence cases.

Ports (brain.py lines): 5332–5814, 3732–3770, 624–645 (cadence arithmetic), 8298–8332 (meeting items), 10690–10733 (a series' entry and the series list; its `actions` are always `[]`, D-001), 10734–10794 (the series, prep and meetings documents).

Brain tests to cover: test_fast_series (meet, meetings.md), test_slow_series (meet, meetings.md in a commit), test_fast_dates (cadence arithmetic), test_fast_contracts (series/prep/meetings goldens).

Also: fixtures: tests/fixtures/golden/{series,prep,meetings}

- **Size**: M
- **Risk**: medium: meet writes topics into meeting pages and adds three contracts, and its item and token change what day and health report.
- **Status**: open
- **Depends on**: E31, E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs && scripts/dev test tests/tests/meetings_md.rs && scripts/dev test tests/tests/meet_contracts.rs && scripts/dev test tests/tests/meet_day.rs && scripts/dev check`
- **Contexts**: Kernel; Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax meet`, `pinax reindex`, `pinax day`, `pinax health`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/date.rs` — adding months, clamped to the month's end (brain.py 624–645)
    - `crates/pinax-kernel/tests/date.rs` — cadence cases
    - `crates/pinax-meetings/Cargo.toml` — sha1, pinax-attention
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/topics.rs`
    - `crates/pinax-meetings/src/state.rs`
    - `crates/pinax-meetings/src/meet.rs`
    - `crates/pinax-meetings/src/generated.rs` — meetings.md
    - `crates/pinax-meetings/src/items.rs` — meeting items and the `meetings` token
    - `crates/pinax-views/Cargo.toml` — pinax-meetings
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.series/1, prep/1, meetings/1
    - `crates/pinax-views/src/meet.rs`
    - `crates/pinax-cli/src/args.rs` — `meet` and `--json`
    - `crates/pinax-cli/src/root.rs` — the GeneratedFile, DatedSource and TokenSource registrations
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/meet.rs`
    - `tests/tests/meet.rs`
    - `tests/tests/meetings_md.rs`
    - `tests/tests/meet_contracts.rs`
    - `tests/tests/meet_day.rs` — meeting items and the `meetings` token in day and health

### E33: Meetings III: evidence

`new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.

Ports (brain.py lines): 5830–6042, 6213–6306, 10795–10867.

Brain tests to cover: test_fast_reviews (evidence), test_fast_contracts (evidence golden), test_fast_fields (evidence fields).

Also: fixtures: tests/fixtures/golden/evidence

- **Size**: M
- **Risk**: low: a new command and its contract, with check findings on evidence pages alone.
- **Status**: open
- **Depends on**: E32
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/evidence.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax evidence`, `pinax new`, `pinax check`
- **Files**:
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/evidence.rs`
    - `crates/pinax-meetings/src/successors.rs`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.evidence/1
    - `crates/pinax-views/src/evidence.rs`
    - `crates/pinax-cli/src/args.rs` — `evidence …`, `new --evidence --subject`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — evidence and successors findings
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/evidence.rs`
    - `crates/pinax-cli/src/cmd/new.rs`
    - `tests/tests/evidence.rs`

### E34: Meetings IV: perf reviews and cycles

`new resource --perf-review --due D [--subject P]`. `pinax perf [REF] [--write --json --list --new]` (pinax.perf/1, pinax.reviews/1). Review cycles (reviews.cycle/anchor, review_cycle/review_anchor). The review_missing token. The Prepare section in day.

Ports (brain.py lines): 6134–6212, 6307–6552, 8333–8359, 10868–10960.

Brain tests to cover: test_fast_reviews, test_fast_contracts (perf/reviews goldens).

Also: fixtures: tests/fixtures/golden/{perf,reviews}

- **Size**: M
- **Risk**: low: a new command and its contracts, with a token and a day section that appear only for people with review cycles.
- **Status**: open
- **Depends on**: E33
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/perf.rs && scripts/dev test tests/tests/reviews.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax perf`, `pinax new`, `pinax day`
- **Files**:
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/cycles.rs`
    - `crates/pinax-meetings/src/perf.rs`
    - `crates/pinax-meetings/src/prepare.rs`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — perf/1, reviews/1
    - `crates/pinax-views/src/day_text.rs` — the Prepare section
    - `crates/pinax-views/src/perf.rs`
    - `crates/pinax-cli/src/args.rs` — `perf …`, `new --perf-review --due --subject`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/perf.rs`
    - `crates/pinax-cli/src/cmd/new.rs`
    - `tests/tests/perf.rs`
    - `tests/tests/reviews.rs`

