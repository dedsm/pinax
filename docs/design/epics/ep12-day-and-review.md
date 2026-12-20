# EP12: What now: promises, day, health, review and notify

## When it is done

`pinax day`, `health`, `review` and `notify` give brain's briefing, from one computation, with the dstask promises.

## Acceptance criteria

- **AC1** `test`: (ST25) task reading (`dstask show-open --`, dstask found by PINAX_DSTASK > baked path > PATH, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled). `mv` retag hints. `capture --item`. Support: dstask stub.
- **AC2** `test`: (ST45) `pinax day [--json] [--full] [--no-dstask]`: dated items (pages, milestones), quiet with resolved thresholds, limits and balance, pick and reasons, flags, workload tokens. The pinax.day/1 document with `actions: []`, and the text from the same view. Store tokens come in ST27, tasks' sections in ST52.
- **AC3** `test`: (ST52) in the day: task dates in their own offset, person tags, owed/waiting with alert thresholds, task items among the dated items, task context.
- **AC4** `test`: (ST27) store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked). The remote's state: a fetch bounded by PINAX_FETCH_TIMEOUT (BatchMode ssh), ahead/behind and fetched_at, skipped by --no-fetch. Locked/empty documents. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.
- **AC5** `test`: (ST28) `pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.
- **AC6** `test`: (ST29) `pinax notify [--claim] [--status]`: slots from notify.days/at, local time across DST changes, ledger XDG_STATE_HOME/pinax/notify.json under flock, repeat always|change with `new:` markers, token ids sha256(key\0count)[:16]. Exit 0 due / 3 not due / 1 error.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST25: dstask: mv retag hints and capture --item

Two outcomes, bundled for the dstask read they share; the reviewers judge each, and a revert takes both:

- `pinax mv` of a person or series page with no `dstask_tag` prints, for each open task tagged with its old stem, the `dstask <id> modify -<old> +<new>` line that retags it, and says so when dstask cannot be read (through the RelocationHook ST14 left for it).
- `pinax capture --item dstask:<uuid>` records the item, and a capture given no --about is about the page its task's project names, when one page carries that name.

The task read arrives with them: `dstask show-open --`, dstask found by PINAX_DSTASK > baked path > PATH, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled. Support: dstask stub. The Promises context's crate and the dstask adapter's begin here, and the root gives Capture the item's key and its project page.

What the day makes of the tasks (task dates in their own offset, person tags, owed/waiting classification, task context) is ST52: nothing shows it before the day does, so it arrives after the day, as an outcome of its own.

Brain's behaviour (brain.py lines): 6600–6649, 5193–5212, 14829–14842 (a capture item's project page).

Brain tests to cover: test_fast_dstask (the mv retag lines), mv-hint cases of test_fast_series, capture --item cases of test_slow_capture, the dstask-context case of test_slow_day (`show-open --`).

- **Size**: M: two outcomes over one new read, kept whole because a revert takes both with the read they share.
- **Risk**: low: it reads dstask without writing to it, prints retag lines for a person to run, and gives capture one more key.
- **Status**: done
- **Depends on**: ST14, ST15
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/dstask.rs && scripts/dev check`
- **Contexts**: Capture; Promises; dstask adapter; Command line (composition root)
- **Commands**: `pinax mv`, `pinax capture`

### ST45: day: the workload briefing, as text and as pinax.day/1

`pinax day [--json] [--full] [--no-dstask]`: the workload briefing from pages, milestones and the task read's state: dated items with their due states, quiet pages with their resolved thresholds, limits and balance, the pick and its reasons, flags, the token table and the workload tokens, in brain's order (notes §1.8). `--json` is the pinax.day/1 document with `actions: []`; the text renders the same view. Store tokens come in ST27; what the tasks owe and are owed comes in ST52.

The day reads the activity clock within the machine key activity.budget_seconds (0: no limit), ST20's time budget, which this story is the first to read: a store whose local.toml table names a small budget, over a git that hangs (PINAX_GIT), shows the degraded clock, `time budget exceeded (<seconds> s)`, through `pinax day` (brain's BRAIN_TEST_CLOCK_BUDGET case of test_slow_activity).

The Attention context's crate begins here. Attention's quiet, limits, pick and token rules are pure functions over values (AGENTS.md rule 2); the attention crate's own tests cover pick and limits with in-memory inputs, written with the code, and the black-box tests show them through `pinax day`.

Brain's behaviour (brain.py lines): 7927–8003, 8155–8297, 8360–8383, 8419–8484, 8514–8526, 8617–8921 (workload parts), 9583–9612, 9965–10113 (the day document and its text).

Brain tests to cover: test_fast_day (sections, pick, limits, the text), test_fast_contracts (day schema), test_slow_day (workload parts), the source-state cases of test_fast_dstask that read the day.

- **Size**: M: one read-only command, kept whole because its document and its text render one view, over the clock, inheritance and limit keys earlier stories built.
- **Risk**: low: a new read-only command and its contract, writing no store file.
- **Status**: done
- **Depends on**: ST25, ST21, ST20, ST10, ST51
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_state.rs && scripts/dev test tests/tests/day.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Views; Command line (composition root)
- **Commands**: `pinax day`

### ST52: Tasks in the day: owed, waiting, their people and their context

In `pinax day [--json]`: the tasks I owe (`tasks.owed_tag`) and those owed to me (`tasks.waiting_tag`), only open ones, keyed by uuid and showing dstask's id, each with its people (a person page's `dstask_tag`, else its filename stem; a series' tag stands for the people it is `with`), its dates in their own offset, and its context (the page its dstask `project:` names when one page carries that name, the pages that mention it with their dates and the mentioning line, its creation date). An owed task alerts past the smallest non-zero `owed_alert_days` among its people (a person without one takes the store's), else the store's. Tasks with due dates join the dated items.

Nothing shows these before the day does, so they arrive after it, as a thinner outcome of their own: Promises' logic and Attention's. The harness's dstask stub gains tasks with people, projects and mentions.

Brain's behaviour (brain.py lines): 6650–6672 (task dates), 8384–8418 (person tags, the owed threshold, task age), 14774–14828 (task mentions and context), the task parts of 8256–8297 (dated items).

Brain tests to cover: test_fast_dstask (Owed: the alert threshold, the owed and waiting sections; People: a task matches a person or a series by tag; a task item), test_fast_day (a task's project page, sources and creation date).

- **Size**: M
- **Risk**: low: new sections in the day's read-only briefing, from a dstask read ST25 already made.
- **Status**: done
- **Depends on**: ST45, ST25
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_tasks.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Promises; Views; Command line (composition root)
- **Commands**: `pinax day`

### ST27: health and the store tokens

store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked), in the day and in health. Locked/empty documents. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.

Health reads the activity clock within the same budget, the machine key activity.budget_seconds, except under `--notify`, which reads it with none (brain.py 9670).

The remote's state arrives here, with the first command that shows it: fetch with PINAX_FETCH_TIMEOUT (BatchMode ssh), ahead/behind, fetched_at, as methods of the Remote port ST21 opens for the hooks' push. The ahead and behind counts come from one `git rev-list --left-right --count HEAD...origin/<branch>` (the branch HEAD is on, as brain counts), not a call each. fetched_at is the fetch head's modification time, the fetch head found through git (`git rev-parse --git-path FETCH_HEAD`), so it is right in a store that is a linked git worktree too: a departure from brain, which reads `.git/FETCH_HEAD` directly and so reports a linked worktree's remote as never fetched, its state stale (David, 2026-12-19). The day's text arrived with its JSON (ST45).

Brain's behaviour (brain.py lines): 6566–6575, 6893–6992, 8485–8513 (git and remote sources), 8527–8616, 9512–9711 (incl. 9534–9572, the remote state).

Brain tests to cover: test_fast_day (store tokens), test_fast_contracts (day/health goldens), test_slow_day, health parts of test_fast_config / test_fast_gate / test_fast_horizon / test_slow_config / test_slow_encryption, the source-state and timeout cases of test_fast_dstask that read health.

Also: fixtures: tests/fixtures/golden/{day,day-minimal,day-plain,health}.json (insta snapshots, `.snap`); day-minimal is a day of brain's minimal seed store, which the templates build, so it arrives with ST24.

- **Size**: M
- **Risk**: medium: health's tokens and exit status are what the session hooks and the notifier act on, and it fetches from the remote; it changes the Commits context's Remote port and the git adapter (high triggers) only for a fetch and its ahead and behind counts, which write no commit, so not the write set rule 8 protects.
- **Status**: done
- **Depends on**: ST45, ST52
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day.rs && scripts/dev test tests/tests/health.rs && scripts/dev check`
- **Contexts**: Commits; Attention (day, health, review); Views; git adapter; Command line (composition root)
- **Commands**: `pinax health`, `pinax day`

### ST28: Attention III: review

`pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.

Brain's behaviour (brain.py lines): 8922–9312.

Brain tests to cover: review cases of test_fast_day, test_fast_activity, test_fast_horizon, test_fast_dates, test_slow_activity.

- **Size**: M
- **Risk**: low: a new read-only command.
- **Status**: done
- **Depends on**: ST27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/review.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Views; Command line (composition root)
- **Commands**: `pinax review`

### ST29: Attention IV: notify

`pinax notify [--claim] [--status]`: slots from notify.days/at, local time across DST changes, ledger XDG_STATE_HOME/pinax/notify.json under flock, repeat always|change with `new:` markers, token ids sha256(key\0count)[:16]. Exit 0 due / 3 not due / 1 error.

The ledger lock is std `File::lock`/`try_lock`, not a flock crate or libc; token ids use the `sha2` crate (D-003).

The ledger is written whole or not at all, as brain's `_notify_write` behaves (brain.py 9768–9779): by `tempfile::NamedTempFile::new_in` beside it, then `persist` over it (tempfile is already the workspace's, and the activity cache and the disk writer replace their files the same way), never a temporary-file routine of our own. The file holds what brain's holds (brain.py 9737–9779): its keys sorted at every level, as brain's `sort_keys=True` writes them (serde_json's map, a `BTreeMap`, gives that order); `schema` and `stores`, each store's entry with `claimed_slot` (a date-time) and `sent` (a list of strings), each optional; a key absent from an entry stays absent when it is written back, and a key Pinax does not know is kept as it was. It is read and written once in the adapter, through serde, and what it cannot read is brain's refusal (not valid JSON, or not a pinax notify state file, each "delete it to start over"). The slots stay brain's wall-clock arithmetic, on jiff's civil types (brain.py 9798–9827): a cron crate works in zoned time, where brain compares naive local times so that a skipped 02:30 fires at the first reading after it.

Brain's behaviour (brain.py lines): 9712–9959.

Brain tests to cover: test_fast_notify.

- **Size**: M
- **Risk**: low: a new command with its own ledger outside the store, which only ST36's timer reads.
- **Status**: done
- **Depends on**: ST27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/notify.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); File system adapter; Command line (composition root)
- **Commands**: `pinax notify`

### ST92: A task's context pages carry their sensitivity

In `pinax day --json`, each task's context names its pages, the one its dstask `project:` names and each page that
mentions it, with the `sensitive` flag every other page reference in the day carries: true for a page of the store's
sensitive set, so a consumer counts it and never names it.

- **AC92a** `test`: a task mentioned in a sensitive page (a 1:1 meeting of a series) lists that page in
  `context.sources` with `sensitive: true`, and a task whose `project:` names a sensitive page has `context.project`
  with `sensitive: true`; pages outside the set stay `false`.
- **AC92b** `test`: the text `pinax day` is unchanged by it.

Brain's behaviour (brain.py lines): 14800–14826.

A fix of ST52's context, which set every context page's flag false.

- **Size**: XS: one flag carried to two page references.
- **Risk**: medium: the sensitive flag is what keeps a person's page names out of what a consumer shows.
- **Status**: open
- **Depends on**: ST52
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_tasks.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Promises; Views; Command line (composition root)
- **Commands**: `pinax day`
