# EP14: Meetings, evidence and performance reviews

## When it is done

Series and meetings with carried topics, evidence lines and performance reviews, with neutral ids for pages about people.

## Acceptance criteria

- **AC1** `test`: (ST31) derived neutral ids. Sensitive set. `new resource --series --with P [--cadence --grace-days --dstask-tag]`. `mv --neutral` with the N2 split. v20/N1/N2 findings in check. ContextOff when switched off.
- **AC2** `test`: (ST32) `pinax meet REF [--date --topic --prep --list --series]`: topics (carried/struck/ticked; id date#sha1[:6]), series state, meeting bodies. meetings.md generated file: one line per series with its cadence, last and next meeting.
- **AC3** `test`: (ST32) `meet --json`: pinax.series/1, prep/1, meetings/1. Meeting items and the `meetings` token in day/health through DatedSource/TokenSource.
- **AC6** `test`: (ST32) N1 judges a sensitive page's whole path under its bucket: a neutral stem in a folder (`resources/<name>/<neutral id>.md`) is an N1 error, in `check` and in the gate; `pinax mv <page> --neutral` moves such a page to `resources/<id>.md` under a fresh neutral id.

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. ST33's and ST34's criteria are under their stories (D-028). The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`.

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
brain.py 4796–4805), a bug here, not behaviour to match (ST31's review, R19; decided 2026-12-20). N1's remedy, `pinax mv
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
- **Status**: done
- **Depends on**: ST33
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/perf.rs && scripts/dev test tests/tests/reviews.rs && scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Command line (composition root)
- **Commands**: `pinax perf`, `pinax new`, `pinax day`, `pinax health`

### ST220: A meeting is prepared from what moved since the last one

Before a meeting a person, or an agent, reads what became of the work it is about since they last met, and what they promised each other for it. It is there for every regular meeting, a 1:1 or a group's, with a next date or without (D-088). `pinax meet <ref> --prep` prints it, and the web app shows it. Nothing is written.

"The last meeting" is the latest one held; "its day" ends at midnight. With none held there is no `Since you last met` anywhere.

- **AC220a** `test`: `pinax meet <ref> --prep` has, after the line of the last and next date, `Since you last met (<date>)`. Its pages are the goals, initiatives, projects and areas that the series' page, its last meeting or its planned ones link to, and those that link to the series or to one of its meetings, planned or held. A page linked only to a person the meeting is with is not one of them. Each that has news is `  [[<page>]] <title> · <status>`, then its news, a line each. Those blocked come first, then the ones not finished, then the finished, each by title. With no news at all and nothing done the part is the one line `  nothing new`.
- **AC220b** `test`: the news of a page is, in this order: `    now <status>`, when its status is another than on that day; `    reached: <milestone>`, one ticked since; `    decided <date>: <decision>`, one of its `Decisions` dated after that day and not struck; `    next: <next>`, when that is another. The page of that day is the last one committed by its end. A page made since says `    new` first, then its decisions and next step. A page moved since is the same page. Anything else that changed is no news: a page whose text was put in order, or whose `updated` moved, is not listed. When the store's history does not reach that day, only decisions are told.
- **AC220c** `test`: then `  Done between you`, left out when empty: the tasks owed or waited for, of the series' people, finished after that day, `    I: <text> (<date>)` or `    They: <text> (<date>)`, the latest first.
- **AC220d** `test`: of a series `with` more than one person, `Promises` and `Done between you` hold the tasks that one of its meetings names (`task:<id>`, outside what Pinax generates), or whose page is the series, one of its meetings or one of the pages of AC220a, with news or not. Under `Promises` a line then says how many others are open with these people: `  <n> more with them, not of this meeting: pinax task list --with <person>`. A task that belongs to another series, named on one of its meetings or put under it or one of its meetings, and not to this one in the same way, is in neither list nor in that number, whatever its other ties. One that belongs to both is of this meeting. Of a series with one person all are there, as today. What `pinax meet` writes on a meeting's page does not change.
- **AC220e** `test`: `--json` is `pinax.prep/4`: `since`, null when no meeting was held, with the date, the pages, each with its status and its news as typed entries, and the tasks done; and each open promise says whether it is of this meeting, the ones the text only counts among them. The same store and clock give the same bytes.
- **AC220f** `test`: a review or an evidence page is never among the pages, no line that links to one is shown, and a task tied to one is left out, not even counted. The preparation of a group's meeting, its text, its `--json` and its screens, holds no topic, decision, note or promise of a 1:1, and no count tells of one. Example: a task promised in Pat's 1:1, whose page is a project that the leads' meeting links to, is nowhere in the leads' preparation; named on a leads' meeting too, it is among their promises.
- **AC220g** `test`: in the web app the page of a regular meeting that is active has `Since you last met`, with its date, then `Between you`, before `Held`. The page of a meeting not held yet has it between `To talk about` and `Between you`. Each page is its icon, its title, which opens it, how it stands at the right edge, and its news; `Done between you` is last, each task a line `You: <text>`, or `<first name>: <text>` for one that was waited for (`They` when it is with nobody or with several), and its date at the right edge. Six pages, then `Show <n> more`. With nothing to tell it says `Nothing new on the work of this meeting.` A regular meeting with no next date and no meeting planned has the band `Last met <date>, <n> days ago` with `No next date`. A meeting held or set aside has no such part.
- **AC220h** `test`: `Between you` of a group, on both pages, has the tasks of AC220d, with `From this meeting and its work` beside its heading, and a button `Show <n> more with <first names>`, which shows the others in place. The sides are `You owe them` and `They owe you`.
- **AC220i** `test`: with `Show only this page` the part is closed, with `Show`, and what it holds is asked for when that is pressed, as `Between you` is. While what is private is hidden no answer holds a word of it.
- **AC220j** `test`: opening the page of a meeting whose work is thirty pages runs as many git processes as one whose work is one page, and `--prep` opens no file of the store twice.
- **AC220k** `test`: both screens at the two shapes a screen is looked at in, with the keyboard, and no WCAG 2 A or AA violation. The part follows a change of the pages it tells of while the screen is open, and is marked as other parts taken from other pages are.
- **AC220l** `doc`: the manual's rule file on meetings says how an agent prepares one when asked: run `--prep`; open whole the pages it names, and what `pinax find` gives for what the topics speak of; propose at most five topics, each with why now and the page it comes from, and say which open topic is settled already; add with `pinax meet --topic` those the person agrees to, and make no page for the next meeting unless they say when it is. For a meeting the store does not know it searches by its title and by each person who comes, and says so. Nothing of a review, of evidence or of a 1:1 is said for a group's meeting. A store with its own way to read a calendar or a chat adds what it finds after this and starts from it. The skill sends there who asks to prepare a meeting.
- **AC220m** `doc`: the site's guide on holding a 1:1 shows the part before the meeting, and the glossary has the text, the contract and the screens.
- **AC220n** `person`: asked on a store in use to prepare a meeting, an agent runs `--prep`, opens the pages it names and proposes topics before it writes anything.

The pictures hold but for this: `Prepare with an agent` is ST221's; a page that is blocked says `Blocked`, with no date, and comes first; a milestone reached has no date; what a blocked page waits for is its next step, and is told as `Next: …`; and what was done between you is told by the task's own words, after who did it, with its date.

- **Design**: meeting-prepared-light-wide.png, meeting-prepared-dark-narrow.png, series-no-date-light-wide.png, series-no-date-dark-wide.png, approved 2026-12-29
- **Size**: M: one answer, what moved since the last meeting, which the command and the two screens read alike; the shorter promises of a group are part of it, since they are told by the same work.
- **Risk**: high: it gathers from many pages onto one that others in the room may see, so what of a review, of evidence or of a 1:1 stays out is what matters most; and it reads older versions of encrypted pages.
- **Agreed**: 2026-12-29, D-088
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs tests/tests/meet_contracts.rs tests/tests/web_meeting.rs tests/tests/web_privacy.rs tests/tests/one_reading.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Activity; Tasks; Store lifecycle (manual and versions); Meetings and reviews; Views; Web; Web app (the browser's side); git adapter; Command line (composition root); Site
- **Commands**: `pinax meet`, `pinax web`

### ST234: What moved since the last meeting is told, and the keyboard keeps its place

Who prepares a meeting is told of the milestones reached and the changes of status, a task says which meeting it came from, and who uses the keyboard stays where they were (P116).

Four faults that the last read of ST220 and ST221 noted.

- **AC234a** `test`: a milestone ticked since the last meeting is told, whatever became of others, unless one ticked that day is gone and had the same date: it is then that one reworded. One with no date is always told: a rewording told as reached misleads less than a milestone left out. Example: `- [x] 2026-11-01 — A crew` tidied away and `- [x] 2026-12-20 — The first week` added since: `reached: The first week`. Given up: of two with the same date, one tidied away hides one newly ticked.
- **AC234b** `test`: a task named on a meeting of a series that is with more than one person never says `your 1:1`, whether each has a page or not; it names the meeting.
- **AC234c** `test`: a page that went from `idea` to `planned`, or back, is told on the screen as `pinax meet --prep` tells it: `Now planned`, `Now an idea`. Other statuses are worded as they are.
- **AC234d** `test`: on a meeting shown alone, `Show` pressed with the keyboard leaves the focus on the heading of the part it shows, and there it stays once the part is drawn. The fault is shown first: the focus was on the page's top in 9 of 40 runs.
- **AC234e** `doc`: the glossary says the same.

- **Agreed**: 2026-12-30, P116, plain faults, mended without being shown first: a rewording is known by its date, and `planned` and `idea` are told by their names
- **Design**: none: a line of words where there was none, on a screen drawn already
- **Size**: S: four faults, each in one place.
- **Risk**: medium: it changes what a person is told before a meeting.
- **Status**: done
- **Depends on**: ST220, ST221
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs tests/tests/asks_prepared.rs tests/tests/asks_tasks.rs tests/tests/web_privacy.rs` passes, then `scripts/dev check`
- **Contexts**: Views; Web; Web app (the browser's side)
- **Build**: 2026-12-30

### ST243: Milestones that share their words are told apart

Who prepares a meeting is told of a milestone reached although an earlier one reads the same, as a `Report sent` that comes back every month does.

That holds while the earlier one is still on the page. ST234 can leave the new one out when another ticked line went the same time. Read in the code, not run.

- **AC243a** `test`: of two ticked milestones with the same words, the one ticked since the last meeting is told, once, whatever the order of the lines, and also when another ticked line, of another date than its own, was tidied away. Example: that day `- [x] 2026-11-01 — Report sent` and `- [x] 2026-11-01 — A crew`; now `- [x] 2026-12-01 — Report sent`, then `- [x] 2026-11-01 — Report sent`, `A crew` gone: `reached: Report sent`, once.
- **AC243b** `test`: one that stood on the page that day, not ticked, is told when it is ticked, as today, unless a ticked line of its own date was tidied away, which hides it, as ST234 has it. With the earlier one gone, a ticked one of the same words and another date that was not on the page that day is taken for it given another date and is not told, as today: a page reads the same in both cases. Given up here.
- **AC243c** `test`: the same date and other words, the old one gone, stays a rewording, as ST234 has it.

- **Agreed**: follow-up: a milestone ST234 can still leave out when another is tidied away
- **Design**: none: a line told where it was not
- **Size**: S: one comparison.
- **Risk**: medium: it changes what a person is told before a meeting.
- **Status**: open
- **Depends on**: ST234
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/meet.rs tests/tests/asks_prepared.rs` passes, then `scripts/dev check`
- **Contexts**: Views
