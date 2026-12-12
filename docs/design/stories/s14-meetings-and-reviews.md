# S14: Meetings, evidence and performance reviews

## When it is done

Series and meetings with carried topics, evidence lines and performance reviews, with neutral ids for pages about people.

## Acceptance criteria

- **AC1** `test`: (E31) derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. meetings.md generated file. ContextOff when switched off.
- **AC2** `test`: (E32, E47) `pinax meet REF [--date --topic --prep --list --series --json]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.
- **AC3** `test`: (E33) `new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.
- **AC4** `test`: (E34) `new resource --perf-review --due D [--subject P]`. `pinax perf [REF] [--write --json --list --new]` (pinax.perf/1, pinax.reviews/1). Review cycles (reviews.cycle/anchor, review_cycle/review_anchor). The review_missing token. The Prepare section in day.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E31: Meetings I: neutral ids, series shape, new --series, mv --neutral, N1/N2, meetings.md

derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. meetings.md generated file. ContextOff when switched off.

Neutral ids use the `sha2` crate and `data-encoding` for base32 (D-003).

Ports (brain.py lines): 5213–5331, 6043–6133, 3732–3770, neutral parts of 4946–5192, series branch of 4206–4367.

Brain tests to cover: test_fast_series (shape, neutral, rules), test_slow_series (mv --neutral, N2 commits).

Edge: about 1,180 lines.

- **Size**: M
- **Status**: open
- **Depends on**: E25, E14, E11, E17
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/series_shape.rs && scripts/dev test tests/tests/neutral.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — data-encoding (base32); sha2, unless E29 has added it
    - `crates/pinax-meetings/Cargo.toml`
    - `crates/pinax-meetings/clippy.toml`
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/neutral.rs`
    - `crates/pinax-meetings/src/sensitive.rs`
    - `crates/pinax-meetings/src/series.rs`
    - `crates/pinax-meetings/src/rules.rs`
    - `crates/pinax-meetings/src/generated.rs`
    - `crates/pinax-meetings/src/relocate.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-meetings
    - `crates/pinax-cli/src/args.rs` — `new --series --with --cadence --grace-days --dstask-tag`, `mv --neutral`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — v20/N1/N2 findings
    - `crates/pinax-cli/src/cmd/new.rs`
    - `crates/pinax-cli/src/cmd/mv.rs`
    - `tests/tests/series_shape.rs`
    - `tests/tests/neutral.rs`

### E32: Meetings II: topics, series state, meet

`pinax meet REF [--date --topic --prep --list --series]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies, text output. Topic ids use the `sha1` crate (D-003).

Ports (brain.py lines): 5332–5814.

Brain tests to cover: test_fast_series (meet), test_slow_series (meet).

- **Size**: M
- **Status**: open
- **Depends on**: E31, E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-meetings/Cargo.toml` — sha1
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/topics.rs`
    - `crates/pinax-meetings/src/state.rs`
    - `crates/pinax-meetings/src/meet.rs`
    - `crates/pinax-cli/src/args.rs` — `meet`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/meet.rs`
    - `tests/tests/meet.rs`

### E47: Meetings III: series/prep/meetings contracts, meeting items, the meetings token

`meet --json`: pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.

Ports (brain.py lines): 8298–8332, 10734–10794.

Brain tests to cover: test_fast_contracts (series/prep/meetings goldens).

Also: fixtures: tests/fixtures/golden/{series,prep,meetings}

- **Size**: M
- **Status**: open
- **Depends on**: E32
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet_contracts.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-meetings/Cargo.toml` — pinax-attention
    - `crates/pinax-meetings/src/lib.rs`
    - `crates/pinax-meetings/src/items.rs`
    - `crates/pinax-views/Cargo.toml` — pinax-meetings
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs`
    - `crates/pinax-views/src/meet.rs`
    - `crates/pinax-cli/src/args.rs` — `meet --json`
    - `crates/pinax-cli/src/root.rs` — the DatedSource and TokenSource registrations
    - `crates/pinax-cli/src/cmd/meet.rs`
    - `tests/tests/meet_contracts.rs`

### E33: Meetings III: evidence

`new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.

Ports (brain.py lines): 5830–6042, 6213–6306, 10795–10867.

Brain tests to cover: test_fast_reviews (evidence), test_fast_contracts (evidence golden), test_fast_fields (evidence fields).

Also: fixtures: tests/fixtures/golden/evidence

Edge: about 1,170 lines.

- **Size**: M
- **Status**: open
- **Depends on**: E47
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/evidence.rs && scripts/dev check`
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

Fallback split: cycles, reviews/1, review_missing and Prepare (cycles.rs, prepare.rs, tests/tests/reviews.rs) into their own epic (edge, about 1,380 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E33
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/perf.rs && scripts/dev test tests/tests/reviews.rs && scripts/dev check`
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

