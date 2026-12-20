# EP14: Meetings, evidence and performance reviews

## When it is done

Series and meetings with carried topics, evidence lines and performance reviews, with neutral ids for pages about people.

## Acceptance criteria

- **AC1** `test`: (ST31) derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.
- **AC2** `test`: (ST32) `pinax meet REF [--date --topic --prep --list --series]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. meetings.md generated file: one line per series with its cadence, last and next meeting.
- **AC3** `test`: (ST32) `meet --json`: pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.
- **AC4** `test`: (ST33) `new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.
- **AC5** `test`: (ST34) `new resource --perf-review --due D [--subject P]`. `pinax perf [REF] [--write --json --list --new]` (pinax.perf/1, pinax.reviews/1). Review cycles (reviews.cycle/anchor, review_cycle/review_anchor). The review_missing token. The Prepare section in day.
- **AC6** `test`: (ST32) N1 judges a sensitive page's whole path under its bucket: a neutral stem in a folder (`resources/<name>/<neutral id>.md`) is an N1 error, in `check` and in the gate; `pinax mv <page> --neutral` moves such a page to `resources/<id>.md` under a fresh neutral id.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST31: Meetings I: neutral ids, series shape, new --series, mv --neutral, N1/N2

derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.

meetings.md lists each series' last and next meeting, which the series state gives; it arrives with that state (ST32).

The Meetings context's crate begins here. Neutral ids use the `sha2` crate and `data-encoding` for base32 (D-003).

The sensitive set reaches the contracts here: pinax.links/1 (ST08) writes `sensitive: false` for every PageRef until it does, and from this story each PageRef of a sensitive page (a series page, a meeting under a series, a review or evidence page about a person: brain.py's `_sensitive_paths`) says `true`, as brain's `_link_ref` does.

Brain's behaviour (brain.py lines): 5213–5331, 6043–6133, neutral parts of 4946–5192, series branch of 4206–4367.

Brain tests to cover: test_fast_series (shape, neutral, rules), test_slow_series (mv --neutral, N2 commits).

- **Size**: M
- **Risk**: high: neutral ids and the N1 and N2 rules keep a person's name out of file paths, which git-crypt leaves in plaintext, so a wrong id or rename leaks it.
- **Status**: done
- **Depends on**: ST25, ST14, ST11, ST17
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/series_shape.rs && scripts/dev test tests/tests/neutral.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax new`, `pinax mv`, `pinax check`, `pinax links`

### ST32: Meetings II: meet in text and JSON, meetings.md, and meetings in the day and health

Three outcomes, bundled for the series state they all show (who a series is with, its last and next meeting, whether it is overdue); the reviewers judge each, and a revert takes them whole:

- `pinax meet REF [--date --topic --prep --list --series --json]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. Its reads give text and, with `--json`, pinax.series/1 (`--series`), pinax.prep/1 (`--prep`) and pinax.meetings/1 (`--list`), each pair rendered from one view (AGENTS.md rule 6). Topic ids use `sha1_smol`, the SHA-1 crate the workspace already has (Capture's inbox ids), never a second one (D-003).
- `pinax reindex` keeps `mocs/meetings.md`: one line per series (its title through an alias, who it is with, the cadence, the last and the next meeting), through the GeneratedFile provider point ST11 opened. It depends on the pages alone, never on the date, and a planned meeting makes it stale.
- `pinax day` and `pinax health` show the meetings: an active series whose next meeting is overdue or within `meetings.lead_days` is a meeting item, and the `meetings` token counts the overdue ones, contributed through the dated-item and token sources the day (ST45) and health (ST27) read.

And one fix of ST31's, carried here as index.md's Slicing allows a small fix (its commits name `Fixes-story:
ST31`): N1 judges a sensitive page's whole path under its bucket, never its stem alone, so a neutral id inside a
folder that names the person (`resources/jane-doe/n-7k3q9x.md`) is an N1 error. git-crypt leaves every folder name in
plaintext, and N1 exists to keep a person's name out of paths; brain judges the stem alone (`_stem_is_neutral`,
brain.py 4796–4805), a bug here, not behaviour to match (ST31's review, R19; David, 2026-12-20). N1's remedy, `pinax mv
<page> --neutral`, then moves such a page to `resources/<id>.md` under a fresh neutral id, never the one the folder
path already tied to the name in history; plain `mv` and `mv --neutral` judge "at its neutral path" as N1 does, so
neither refuses it as already neutral, and the glossary's `mv` entries say so (rule 7).

The three meet outcomes stay whole though a person could use meet and the day's meetings apart: the day's part is a contributor through ports the day already has, about 35 lines of brain (8298–8332) that alone would pay a build's fixed cost for little, and every part shows the one series state.

A series' next meeting is the earliest planned one, else the last held one (or the series' creation) plus the cadence (Nd, Nw or Nm, the day clamped to the month's end), on the kernel's date arithmetic (ST43). Brain adds months by its own `_add_months` (brain.py 624–632); the kernel's Date is jiff's civil date, whose month arithmetic already clamps the day to the month's end (`Date::checked_add` with a span of months), so the kernel gains adding months as one call to it, never a port of brain's index arithmetic; the kernel's own tests cover the cadence cases.

Brain's behaviour (brain.py lines): 5332–5814, 3732–3770, 624–645 (cadence arithmetic), 8298–8332 (meeting items), 10690–10733 (a series' entry and the series list; its `actions` are always `[]`, D-001), 10734–10794 (the series, prep and meetings documents).

Brain tests to cover: test_fast_series (meet, meetings.md), test_slow_series (meet, meetings.md in a commit), test_fast_dates (cadence arithmetic), test_fast_contracts (series/prep/meetings goldens).

Also: fixtures: tests/fixtures/golden/{series,prep,meetings}

- **Size**: M: meet's three outcomes, one series state, bundled as above, and N1's fix of a few lines in Meetings'
  rules and relocation.
- **Risk**: high: N1 decides whether a person's name reaches a plaintext path, in `check` and the gate, and a wrong
  judgement or a `mv --neutral` that keeps the exposed id leaks it (ST31's reason); meet also writes topics into
  meeting pages and adds three contracts, and its item and token change what day and health report.
- **Status**: open
- **Depends on**: ST31, ST27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs && scripts/dev test tests/tests/meetings_md.rs && scripts/dev test tests/tests/meet_contracts.rs && scripts/dev test tests/tests/meet_day.rs && scripts/dev test tests/tests/neutral.rs && scripts/dev check`
- **Contexts**: Kernel; Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax meet`, `pinax reindex`, `pinax day`, `pinax health`

### ST33: Meetings III: evidence

`new resource --evidence [--subject P]`. `pinax evidence WORDS [--page --from --date]`. `evidence --list --json` (pinax.evidence/1). Evidence line format and prepend-only successors in check.

Brain's behaviour (brain.py lines): 5830–6042, 6213–6306, 10795–10867.

Brain tests to cover: test_fast_reviews (evidence), test_fast_contracts (evidence golden), test_fast_fields (evidence fields).

Also: fixtures: tests/fixtures/golden/evidence

- **Size**: M
- **Risk**: low: a new command and its contract, with check findings on evidence pages alone.
- **Status**: open
- **Depends on**: ST32
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/evidence.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax evidence`, `pinax new`, `pinax check`

### ST34: Meetings IV: perf reviews and cycles

`new resource --perf-review --due D [--subject P]`. `pinax perf [REF] [--write --json --list --new]` (pinax.perf/1, pinax.reviews/1). Review cycles (reviews.cycle/anchor, review_cycle/review_anchor). The review_missing token. The Prepare section in day.

A review cycle's next date is the first of the anchor, the anchor plus one cycle, plus two… that is not before today, each counted from the anchor so a month clamped short does not drag the later ones down (brain.py 6134–6153, `_next_cycle_date`). jiff's `Date::series` over the cycle's span gives exactly that series (it computes the start plus the span times the step, the month clamp included), so the next date is its first not before today, reached through the kernel's Date (ST32 gives it months); no loop of our own. Brain's guard against a cycle that does not advance is the cycle's grammar (N at least 1), which its pattern already holds.

Brain's behaviour (brain.py lines): 6134–6212, 6307–6552, 8333–8359, 10868–10960.

Brain tests to cover: test_fast_reviews, test_fast_contracts (perf/reviews goldens).

Also: fixtures: tests/fixtures/golden/{perf,reviews}

- **Size**: M
- **Risk**: low: a new command and its contracts, with a token and a day section that appear only for people with review cycles.
- **Status**: open
- **Depends on**: ST33
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/perf.rs && scripts/dev test tests/tests/reviews.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax perf`, `pinax new`, `pinax day`

