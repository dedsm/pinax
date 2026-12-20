# EP14: Meetings, evidence and performance reviews

## When it is done

Series and meetings with carried topics, evidence lines and performance reviews, with neutral ids for pages about people.

## Acceptance criteria

- **AC1** `test`: (ST31) derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.
- **AC2** `test`: (ST32) `pinax meet REF [--date --topic --prep --list --series]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. meetings.md generated file: one line per series with its cadence, last and next meeting.
- **AC3** `test`: (ST32) `meet --json`: pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.
- **AC6** `test`: (ST32) N1 judges a sensitive page's whole path under its bucket: a neutral stem in a folder (`resources/<name>/<neutral id>.md`) is an N1 error, in `check` and in the gate; `pinax mv <page> --neutral` moves such a page to `resources/<id>.md` under a fresh neutral id.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate). ST33's and ST34's criteria are under their stories (D-028). The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`.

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
- **Status**: done
- **Depends on**: ST31, ST27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs && scripts/dev test tests/tests/meetings_md.rs && scripts/dev test tests/tests/meet_contracts.rs && scripts/dev test tests/tests/meet_day.rs && scripts/dev test tests/tests/neutral.rs && scripts/dev check`
- **Contexts**: Kernel; Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax meet`, `pinax reindex`, `pinax day`, `pinax health`

### ST33: Meetings III: evidence

A person (or you) has one evidence page, and `pinax evidence` prepends a dated line to it that a later commit can
never take back; `--list` reads the lines, newest first.

- **AC4a** `test`: `pinax new resource <slug> --evidence` creates your own evidence page, and `--evidence --subject
  <person>` a person's under a neutral id; `--subject` without `--evidence` or `--perf-review` is refused ("--subject
  applies to --perf-review and --evidence").
- **AC4b** `test`: `pinax evidence [<person>] "<text>" [--page REF] [--from PERSON] [--date D|today]` prepends
  `- <date> — <text>[ — [[page]]][ (from [[person]])]` as the first line under the page's `## Evidence` heading (the
  heading added under the title when the page has none), sets `updated` to today, and prints the page's path. A first
  word that names a person page is the subject; otherwise the whole text is about you (`pinax evidence alice did X`
  with no person page `alice` writes "alice did X" to your own page).
- **AC4c** `test`: `pinax evidence` refuses, exit 1 and the page unchanged: no text; text holding a line break or a
  `[[link]]`; a date that is not YYYY-MM-DD; a `--page` that is no page; a `--from` that is no person page; a subject
  with no evidence page (naming the `pinax new resource` that makes one); a subject with two.
- **AC4d** `test`: `pinax evidence [<person>] --list` prints `<date>  <text>` per line, newest first, or `(no
  evidence)`; with `--json` it gives pinax.evidence/1, the same lines. `--json` without `--list`, and `--list` with
  `--page`, `--from`, `--date` or a text, are usage errors.
- **AC4e** `test`: `pinax check` and the commit gate report a line under `## Evidence` not of that form, and two
  evidence pages for one subject; the gate refuses a commit that removes or changes a committed evidence line, deletes
  a page holding committed lines or takes its `evidence` tag off, and accepts the lines moved to the page's renamed
  path or to the subject's one new page, kept as its last lines.

Brain's behaviour (brain.py lines): 6225–6306 (evidence), 5827–5923 (the line's form), 5924–6042 (prepend-only),
6213–6224 (the subject's page), 10795–10867 (pinax.evidence/1).

- **Size**: M: one command, its contract and the rules that keep its lines, which only make sense together.
- **Risk**: low: a new command and its contract, with check findings on evidence pages alone.
- **Status**: done
- **Depends on**: ST32
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/evidence.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax evidence`, `pinax new`, `pinax check`

### ST34: Meetings IV: perf reviews and cycles

A performance review page gathers its subject's evidence and milestones for its window, a declared review cycle says
when the next one is due, and the day and health say when its page is missing.

- **AC5a** `test`: `pinax new resource <slug> --perf-review --due D [--subject <person>]` creates a review page (a
  person's under a neutral id); with no `--due` it is refused (a review page is one per review date).
- **AC5b** `test`: `pinax perf <review>` prints the review's generated Evidence region, its subject's evidence lines
  and milestones in its window; `--json` gives pinax.perf/1; `--write` replaces the page's Evidence region and prints
  the page's path. It refuses a page that is not a perf review, and `--write` a review whose status is done ("a
  finished review is frozen").
- **AC5c** `test`: a review cycle is declared as `reviews.cycle` and `reviews.anchor` in `pinax.toml` (yours) or
  `review_cycle` and `review_anchor` on a person page; its next date is the first of anchor, anchor + 1 cycle, anchor
  + 2 cycles… not before today, each counted from the anchor (anchor 2026-01-31, cycle 1m, today 2026-03-01: the next
  date is 2026-03-31, never 2026-03-28). A person's `review_cycle` that is not Nd, Nw or Nm with N at least 1 is a
  check finding on their page.
- **AC5d** `test`: `pinax perf --new [<person>]` creates the page the cycle asks for, and refuses a person with no
  cycle declared and a due date that already has a page; `--new` with `--write` or `--json` is a usage error.
- **AC5e** `test`: `pinax perf --list` prints every subject's reviews, evidence and cycle, read only; `--json` gives
  pinax.reviews/1; `--list` with a review is a usage error.
- **AC5f** `test`: a cycle whose next review has no page is the `review_missing` token in `pinax health`, its remedy
  `pinax perf --new [<person>]`, and an item "Review of <person> to schedule" (yours: "Performance review to
  schedule") in the Prepare section of `pinax day`, beside each open review page due within `reviews.lead_days`.

Brain's behaviour (brain.py lines): 6515–6552 (perf), 6491–6514 (--new), 6307–6490 (the window, the evidence it
gathers and its region), 6134–6212 (review cycles), 8333–8359 (the day's Prepare), 7987 and 8791 (the token),
10868–10960 (pinax.perf/1 and pinax.reviews/1).

- **Size**: M: one command and its two contracts, with the cycle its token and its day section read.
- **Risk**: low: a new command and its contracts, with a token and a day section that appear only for people with
  review cycles.
- **Status**: open
- **Depends on**: ST33
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/perf.rs && scripts/dev test tests/tests/reviews.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax perf`, `pinax new`, `pinax day`, `pinax health`
