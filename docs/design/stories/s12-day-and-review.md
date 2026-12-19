# S12: What now: promises, day, health, review and notify

## When it is done

`pinax day`, `health`, `review` and `notify` give brain's briefing, from one computation, with the dstask promises.

## Acceptance criteria

- **AC1** `test`: (E25) task reading (`dstask show-open --`, dstask found by PINAX_DSTASK > baked path > PATH, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled). `mv` retag hints. `capture --item`. Support: dstask stub.
- **AC2** `test`: (E45) `pinax day [--json] [--full] [--no-dstask]`: dated items (pages, milestones), quiet with resolved thresholds, limits and balance, pick and reasons, flags, workload tokens. The pinax.day/1 document with `actions: []`, and the text from the same view. Store tokens come in E27, tasks' sections in E52.
- **AC3** `test`: (E52) in the day: task dates in their own offset, person tags, owed/waiting with alert thresholds, task items among the dated items, task context.
- **AC4** `test`: (E27) store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked). The remote's state: a fetch bounded by PINAX_FETCH_TIMEOUT (BatchMode ssh), ahead/behind and fetched_at, skipped by --no-fetch. Locked/empty documents. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.
- **AC5** `test`: (E28) `pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.
- **AC6** `test`: (E29) `pinax notify [--claim] [--status]`: slots from notify.days/at, local time across DST changes, ledger XDG_STATE_HOME/pinax/notify.json under flock, repeat always|change with `new:` markers, token ids sha256(key\0count)[:16]. Exit 0 due / 3 not due / 1 error.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E25: dstask: mv retag hints and capture --item

Two outcomes, bundled for the dstask read they share; the reviewers judge each, and a revert takes both:

- `pinax mv` of a person or series page with no `dstask_tag` prints, for each open task tagged with its old stem, the `dstask <id> modify -<old> +<new>` line that retags it, and says so when dstask cannot be read (through the RelocationHook E14 left for it).
- `pinax capture --item dstask:<uuid>` records the item, and a capture given no --about is about the page its task's project names, when one page carries that name.

The task read arrives with them: `dstask show-open --`, dstask found by PINAX_DSTASK > baked path > PATH, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled. Support: dstask stub. The Promises context's crate and the dstask adapter's begin here, and the root gives Capture the item's key and its project page.

What the day makes of the tasks (task dates in their own offset, person tags, owed/waiting classification, task context) is E52: nothing shows it before the day does, so it arrives after the day, as an outcome of its own.

Ports (brain.py lines): 6600–6649, 5193–5212, 14829–14842 (a capture item's project page).

Brain tests to cover: test_fast_dstask (the mv retag lines), mv-hint cases of test_fast_series, capture --item cases of test_slow_capture, the dstask-context case of test_slow_day (`show-open --`).

- **Size**: M
- **Risk**: low: it reads dstask without writing to it, prints retag lines for a person to run, and gives capture one more key.
- **Status**: open
- **Depends on**: E14, E15
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/dstask.rs && scripts/dev check`
- **Contexts**: Capture; Promises; dstask adapter; Command line (composition root)
- **Commands**: `pinax mv`, `pinax capture`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-promises/Cargo.toml`
    - `crates/pinax-promises/clippy.toml`
    - `crates/pinax-promises/src/lib.rs`
    - `crates/pinax-promises/src/ports.rs`
    - `crates/pinax-promises/src/task.rs`
    - `crates/pinax-promises/src/read.rs`
    - `crates/pinax-promises/src/retag.rs`
    - `crates/pinax-dstask/Cargo.toml`
    - `crates/pinax-dstask/src/lib.rs`
    - `crates/pinax-dstask/src/parse.rs`
    - `crates/pinax-capture/src/capture.rs` — the item key and its project page, given by the root
    - `crates/pinax-cli/Cargo.toml` — pinax-promises, pinax-dstask
    - `crates/pinax-cli/src/args.rs` — `capture --item`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mv.rs`
    - `crates/pinax-cli/src/cmd/capture.rs`
    - `tests/src/lib.rs`
    - `tests/src/dstask.rs`
    - `tests/tests/dstask.rs`

### E45: day: the workload briefing, as text and as pinax.day/1

`pinax day [--json] [--full] [--no-dstask]`: the workload briefing from pages, milestones and the task read's state: dated items with their due states, quiet pages with their resolved thresholds, limits and balance, the pick and its reasons, flags, the token table and the workload tokens, in brain's order (notes §1.8). `--json` is the pinax.day/1 document with `actions: []`; the text renders the same view. Store tokens come in E27; what the tasks owe and are owed comes in E52.

The Attention context's crate begins here. Attention's quiet, limits, pick and token rules are pure functions over values (AGENTS.md rule 2); the attention crate's own tests cover pick and limits with in-memory inputs, written with the code, and the black-box tests show them through `pinax day`.

Ports (brain.py lines): 7927–8003, 8155–8297, 8360–8383, 8419–8484, 8514–8526, 8617–8921 (workload parts), 9583–9612, 9965–10113 (the day document and its text).

Brain tests to cover: test_fast_day (sections, pick, limits, the text), test_fast_contracts (day schema), test_slow_day (workload parts), the source-state cases of test_fast_dstask that read the day.

- **Size**: M
- **Risk**: low: a new read-only command and its contract, writing no store file.
- **Status**: open
- **Depends on**: E25, E21, E20, E10, E51
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_state.rs && scripts/dev test tests/tests/day.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Views; Command line (composition root)
- **Commands**: `pinax day`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-attention/Cargo.toml`
    - `crates/pinax-attention/clippy.toml`
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/ports.rs`
    - `crates/pinax-attention/src/quiet.rs`
    - `crates/pinax-attention/src/limits.rs`
    - `crates/pinax-attention/src/item.rs`
    - `crates/pinax-attention/src/pick.rs`
    - `crates/pinax-attention/src/token.rs`
    - `crates/pinax-attention/src/briefing.rs`
    - `crates/pinax-attention/tests/pick.rs` — pick and limits over in-memory inputs
    - `crates/pinax-views/Cargo.toml` — pinax-attention
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.day/1
    - `crates/pinax-views/src/day.rs`
    - `crates/pinax-views/src/day_text.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-attention
    - `crates/pinax-cli/src/args.rs` — `day [--json] [--full] [--no-dstask]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/day.rs`
    - `tests/tests/day_state.rs`
    - `tests/tests/day.rs`

### E52: Tasks in the day: owed, waiting, their people and their context

In `pinax day [--json]`: the tasks I owe (`tasks.owed_tag`) and those owed to me (`tasks.waiting_tag`), only open ones, keyed by uuid and showing dstask's id, each with its people (a person page's `dstask_tag`, else its filename stem; a series' tag stands for the people it is `with`), its dates in their own offset, and its context (the page its dstask `project:` names when one page carries that name, the pages that mention it with their dates and the mentioning line, its creation date). An owed task alerts past the smallest non-zero `owed_alert_days` among its people (a person without one takes the store's), else the store's. Tasks with due dates join the dated items.

Nothing shows these before the day does, so they arrive after it, as a thinner outcome of their own: Promises' logic and Attention's. The harness's dstask stub gains tasks with people, projects and mentions.

Ports (brain.py lines): 6650–6672 (task dates), 8384–8418 (person tags, the owed threshold, task age), 14774–14828 (task mentions and context), the task parts of 8256–8297 (dated items).

Brain tests to cover: test_fast_dstask (Owed: the alert threshold, the owed and waiting sections; People: a task matches a person or a series by tag; a task item), test_fast_day (a task's project page, sources and creation date).

- **Size**: M
- **Risk**: low: new sections in the day's read-only briefing, from a dstask read E25 already made.
- **Status**: open
- **Depends on**: E45, E25
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_tasks.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Promises; Views; Command line (composition root)
- **Commands**: `pinax day`
- **Files**:
    - `crates/pinax-promises/src/lib.rs`
    - `crates/pinax-promises/src/task.rs` — task dates in their own offset
    - `crates/pinax-promises/src/people.rs`
    - `crates/pinax-promises/src/context.rs`
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/item.rs` — tasks among the dated items
    - `crates/pinax-attention/src/briefing.rs` — the owe and owed sections, owed alerts
    - `crates/pinax-cli/src/root.rs`
    - `tests/src/dstask.rs` — tasks with people, projects and mentions
    - `tests/tests/day_tasks.rs`

### E27: health and the store tokens

store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked), in the day and in health. Locked/empty documents. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.

The remote's state arrives here, with the first command that shows it: fetch with PINAX_FETCH_TIMEOUT (BatchMode ssh), ahead/behind, fetched_at, as methods of the Remote port E21 opens for the hooks' push. The day's text arrived with its JSON (E45).

Ports (brain.py lines): 6566–6575, 6893–6992, 8485–8513 (git and remote sources), 8527–8616, 9512–9711 (incl. 9534–9572, the remote state).

Brain tests to cover: test_fast_day (store tokens), test_fast_contracts (day/health goldens), test_slow_day, health parts of test_fast_config / test_fast_gate / test_fast_horizon / test_slow_config / test_slow_encryption, the source-state and timeout cases of test_fast_dstask that read health.

Also: fixtures: tests/fixtures/golden/{day,day-minimal,day-plain,health}.json

- **Size**: M
- **Risk**: medium: health's tokens and exit status are what the session hooks and the notifier act on, and it fetches from the remote; it changes the Commits context's Remote port and the git adapter (high triggers) only for a fetch and its ahead and behind counts, which write no commit, so not the write set rule 8 protects.
- **Status**: open
- **Depends on**: E45, E52
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day.rs && scripts/dev test tests/tests/health.rs && scripts/dev check`
- **Contexts**: Commits; Attention (day, health, review); Views; git adapter; Command line (composition root)
- **Commands**: `pinax health`, `pinax day`
- **Files**:
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/hygiene.rs`
    - `crates/pinax-attention/src/store_tokens.rs`
    - `crates/pinax-attention/src/health.rs`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.health/1
    - `crates/pinax-views/src/health.rs`
    - `crates/pinax-commits/src/ports.rs` — the Remote port's fetch, ahead/behind and fetched_at
    - `crates/pinax-commits/src/remote.rs`
    - `crates/pinax-git/src/remote.rs`
    - `crates/pinax-cli/src/args.rs` — `health` and its flags
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/day.rs` — locked and empty documents
    - `crates/pinax-cli/src/cmd/health.rs`
    - `tests/tests/day.rs` — store tokens in the day; locked and empty documents
    - `tests/tests/health.rs`

### E28: Attention III: review

`pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.

Ports (brain.py lines): 8922–9312.

Brain tests to cover: review cases of test_fast_day, test_fast_activity, test_fast_horizon, test_fast_dates, test_slow_activity.

- **Size**: M
- **Risk**: low: a new read-only command.
- **Status**: open
- **Depends on**: E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/review.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Views; Command line (composition root)
- **Commands**: `pinax review`
- **Files**:
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/review.rs`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/review.rs`
    - `crates/pinax-cli/src/args.rs` — `review [--since N] [--stale N] [--log N] [--json]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/review.rs`
    - `tests/tests/review.rs`

### E29: Attention IV: notify

`pinax notify [--claim] [--status]`: slots from notify.days/at, local time across DST changes, ledger XDG_STATE_HOME/pinax/notify.json under flock, repeat always|change with `new:` markers, token ids sha256(key\0count)[:16]. Exit 0 due / 3 not due / 1 error.

The ledger lock is std `File::lock`/`try_lock`, not a flock crate or libc; token ids use the `sha2` crate (D-003).

Ports (brain.py lines): 9712–9959.

Brain tests to cover: test_fast_notify.

- **Size**: M
- **Risk**: low: a new command with its own ledger outside the store, which only E36's timer reads.
- **Status**: open
- **Depends on**: E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/notify.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); File system adapter; Command line (composition root)
- **Commands**: `pinax notify`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — sha2
    - `crates/pinax-attention/Cargo.toml` — sha2
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/ports.rs`
    - `crates/pinax-attention/src/notify.rs`
    - `crates/pinax-fs/Cargo.toml` — pinax-attention (fs implements NotifyLedger)
    - `crates/pinax-fs/src/lib.rs`
    - `crates/pinax-fs/src/ledger.rs`
    - `crates/pinax-cli/src/args.rs` — `notify [--claim] [--status]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/notify.rs`
    - `tests/tests/notify.rs`
