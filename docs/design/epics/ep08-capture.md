# EP8: Capture and the log

## When it is done

`pinax capture`, `log` and `rotate-log` work as brain's, one file per inbox capture.

## Acceptance criteria

- **AC1** `test`: (ST15) `pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title. Inbox findings in check. (`--item` arrives in ST25.)
- **AC2** `test`: (ST56) `pinax log MSG`, `log --for P` (incl. archives). `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives; prints the `pinax commit -m` line).

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST15: Capture: capture and the inbox findings

`pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title, and `check` reports the inbox findings. (`--item` arrives in ST25.)

The log is ST56: capture and the log are two capabilities a person uses apart, so each ships, and is reverted, alone. The Capture context's crate begins here. Inbox ids use the `sha1` crate (D-003).

Brain's behaviour (brain.py lines): 9313–9360, 6673–6684 (inbox ids), 6685–6688 (the inbox count), 10961–11000, 14752–14773, 14830–14993 (render/title parts).

Brain tests to cover: test_fast_capture_line, test_slow_capture (plain capture and refusals only).

- **Size**: M
- **Risk**: low: a new writer that only adds files under raw/, and inbox findings in check.
- **Status**: done
- **Depends on**: ST09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/capture.rs && scripts/dev check`
- **Contexts**: Capture; Command line (composition root)
- **Commands**: `pinax capture`, `pinax check`

### ST56: The log: log, log --for, rotate-log

`pinax log MSG` adds an entry to log.md. `pinax log --for P` lists the entries that name P, the yearly archives included, P resolved as ST08 resolves a page. `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives) moves the older entries into the archives and prints the `pinax commit -m` line that commits them.

It is apart from capture (ST15): the two are capabilities a person uses apart, so each ships, and is reverted, alone.

rotate-log prints a mechanical subject, so the kernel's message enum begins here with the rotate-log subject (ST17 completes it).

Brain's behaviour (brain.py lines): 9367–9511 (log, rotate-log), 6576–6603 (the recent and archived log, its dates).

Brain tests to cover: test_fast_commit_msg (rotate line), rotate cases of test_slow_activity, the log cases of test_fast_encryption and test_slow_encryption (refused on a locked store).

- **Size**: S: two verbs over one file and its archives, in the Capture crate and the composition root
- **Risk**: low: new verbs over log.md alone; rotate-log moves old entries into the yearly archives, with git keeping the text, and commits nothing itself.
- **Status**: done
- **Depends on**: ST15, ST08
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs && scripts/dev check`
- **Contexts**: Kernel; Capture; Command line (composition root)
- **Commands**: `pinax log`, `pinax rotate-log`

### ST87: Capture V: the log's file names have one source

The activity log's file name and its archive folder's name are declared once, in Kernel, which every context reads:
the code that reads or matches the log's paths (Capture, the link lint, the commit message's buckets, activity's
history read, the commit's log path) takes them from there instead of a copy of its own. The published text that names
the log (messages, help, the scaffold's manual) stays as it is; nothing a person sees changes.

- **AC1** `check`: every black-box test passes unchanged, and `scripts/dev check` passes with the declaration's reads
  as the change leaves them (a decision record where a context's reads change).

Brain's behaviour (brain.py lines): — (no behaviour changes)

- **Size**: S: one fact read from its owner instead of its copies, across the contexts that name it; no behaviour.
- **Risk**: high: the commit's log path changes where it reads its name, under the risk table's path floor for Commits;
  Kernel, which every context reads, gains a published fact, and the declaration's reads may change.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs tests/tests/links.rs tests/tests/commit_messages.rs tests/tests/activity.rs tests/tests/commit.rs tests/tests/perf.rs && scripts/dev check`
- **Contexts**: Kernel; Links; Commits; Activity; Capture
- **Refactor**: every command's output, exit and files stay, their black-box tests unchanged; it deletes the copies of
  the log's names outside Kernel. It answers ST56's rejected R1, with `Fixes-story: ST56`.

### ST255: The log archives itself

Who keeps a store never has to think of the length of its log.

Today `log.md` past 400 lines is told by `pinax health`, and somebody runs `pinax rotate-log`, which keeps the newest 150 entries and moves the older ones, word for word, to the archive of their year.

- **AC255a** `test`: a commit that writes a log entry, by `pinax commit --log` or from the web app, and leaves `log.md` past the limit, archives the older entries in that same commit, as `pinax rotate-log` does. No entry is lost, changed or put twice. The commit of `pinax sync` archives nothing and leaves it to the next.
- **AC255b** `test`: while `log.md` holds what another session has not committed, nothing is archived and that text stays as it is; the next commit that finds none of it does.
- **AC255c** `test`: `Undo` of a change of the web app that archived takes its own entry out and leaves the archive as it is.
- **AC255d** `test`: `pinax rotate-log` and its options work as today, and `pinax health` tells of a log past the limit as today. A page's activity says the same before and after.
- **AC255e** `test`: `pinax log --for` lists an entry the same before and after it is archived, also when it links the page by its path, which it finds in `log.md` alone today. Example: `- 2026-01-01 — Moved: [[resources/x/y]]`, in `log-archive/2026.md`, is listed for `resources/x/y.md`.
- **AC255f** `doc`: the manual, the agent's skill, the glossary and the site say that the log archives itself, where they said to run the command, and the site's guide on the history tells of the yearly archives.

- **Agreed**: 2026-12-30: the older entries are moved by Pinax when it commits
- **Design**: none: nothing on a screen
- **Size**: S: what one command does, done by a commit too.
- **Risk**: high: it adds to what a commit writes, and the log is the only account in words of what happened.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs tests/tests/commit.rs tests/tests/asks_change.rs tests/tests/activity.rs` passes, then `scripts/dev check`
- **Contexts**: Commits; Capture; Store lifecycle (manual and versions); Web; Command line (composition root); Site
- **Commands**: `pinax commit`, `pinax log`
- **Build**: 2026-12-30

### ST275: Agents write down what went wrong with Pinax, where a person asked for it

Who wants to know when Pinax gets in an agent's way finds it written down by the agent, and does not have to read its session.

Today it is found out by looking at what a session does. On 2026-12-31 two of twenty-four agents said by themselves that something was missing. What goes wrong cannot be listed beforehand, so agents are told how each feature is meant to be used and judge for themselves.

- **AC275a** `test`: the setting `reports.wanted`, in `pinax.toml`, is off when nobody set it. `pinax report --on` and `--off` set it, every other byte of the file kept, in a commit of that file alone, and print `reports are on` or `reports are off`; one that is so already is said to be and nothing is committed.
- **AC275b** `test`: `pinax report fault|wish|around "<text>" [--used "<feature>"] [--instead "<what was done>"] [--page PAGE]` keeps one report in a file of its own, `reports/<id>.toml`, with the moment and what it was given, `--page` being the page the work was about. It prints `reported <id>: <text>`. The id is four letters or digits, derived from the moment and the ids there are, never from the text; the file is encrypted as a page is, and is committed alone with the message `reports: 1 file`: neither its name nor the message says a word of it. Refused with nothing written, exit 1: `reports are off: a person turns them on with pinax report --on` (ContextOff) while the setting is off, and an empty text or one of several lines (BadValue). A locked store is refused as every writer refuses it.
- **AC275c** `test`: `pinax report` lists those that are there, the newest first, a line each, `<id>  <date> <HH:MM>  <kind>  <text>`, and under it `used: …`, `instead: …` and `page: [[<page>]]` for what it has; `no reports` when there is none. It lists them while the setting is off too. `--json` is `pinax.reports/1`: the head, `wanted` (true, false, or null when nobody set it) and `reports`, each with `id`, `at`, `kind`, `text`, `used`, `instead` and `page`, null for what it has not. `pinax report done ID` takes one away in a commit of the same message and prints `done <id>`; an id that is not there is `no report <id>`, exit 1 (NotFound). A report is no page: it is in no list of pages, no search, no check and no news.
- **AC275d** `test`: a session that begins in a store where it is on is told, in the text it is given at its start, to write a report when a feature of Pinax fails, is missing something or is gone around, once for each cause, and where to read how each is meant to be used. Where it is off, nothing is said.
- **AC275e** `test`: a sync of a store where nobody has set it asks: at a terminal, `Should agents write down what goes wrong with Pinax? They stay in this store, and nothing is sent. [y/N]`, once the sync is done, and the answer is kept as AC275a does. Where nobody can be asked, its last lines say to ask the person, with the two commands. Once it was answered, on or off, no sync asks. `--dry-run` asks nothing.
- **AC275f** `doc`: a file of the manual says in two or three lines for each feature an agent uses what it is for and how it is meant to be used, and what makes a good report: what was wanted, what happened, what was done instead, and nothing of what the store holds. The skill's part on a sync passes the question on. The site says what the setting does.

- **AC275g** `doc`: a decision record says that a report is Capture's, kept as what came in, where it lives and why it is no page; the declaration has the fact.

A report is written down and sent nowhere: whether it becomes an issue is a person's to do.

- **Agreed**: 2026-12-31: off until a person turns it on, the first sync asks, the reports stay in the store
- **Design**: none: the app's part is ST276
- **Size**: M: one capability. A report without the setting would be asked of everyone, and the setting without the instruction gives none.
- **Risk**: high: a new kind of file in the store, which must be encrypted as the rest and is committed by its own command, and a question at the end of a sync.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST272, ST273
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/report.rs tests/tests/sync.rs tests/tests/config.rs tests/tests/session_hooks.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/one_reading.rs` passes, then `scripts/dev check`
- **Contexts**: Commits; Attention (day, health, review); Configuration; Capture; Store lifecycle (manual and versions); Views; Command line (composition root); Site
- **Commands**: `pinax report`, `pinax sync`
