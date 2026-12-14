# S12: What now: promises, day, health, review and notify

## When it is done

`pinax day`, `health`, `review` and `notify` give brain's briefing, from one computation, with the dstask promises.

## Acceptance criteria

- **AC1** `test`: (E25) task reading (`dstask show-open --`, dstask found by PINAX_DSTASK > baked path > PATH, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled). Task dates in their own offset. Person tags. Owed/waiting classification. Task context. `mv` retag hints. `capture --item`. Support: dstask stub.
- **AC2** `test`: (E26, E45) dated items (pages, milestones, tasks), owed/waiting with alert thresholds, quiet with resolved thresholds, limits and balance, pick and reasons, flags, workload tokens. The pinax.day/1 document with `actions: []`. Store tokens come in E27.
- **AC3** `test`: (E27) store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked). Locked/empty documents. `pinax day [--full] [--no-dstask]` text from the same view. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.
- **AC4** `test`: (E28) `pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.
- **AC5** `test`: (E29) `pinax notify [--claim] [--status]`: slots from notify.days/at, local time across DST changes, ledger XDG_STATE_HOME/pinax/notify.json under flock, repeat always|change with `new:` markers, token ids sha256(key\0count)[:16]. Exit 0 due / 3 not due / 1 error.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E25: Promises: dstask

task reading (`dstask show-open --`, tasks.timeout_seconds, states Ok/Unavailable/Off/Skipped/Absent, DSTASK_GIT_REPO, tasks.enabled). Task dates in their own offset. Person tags. Owed/waiting classification. Task context. `mv` retag hints. `capture --item`. Support: dstask stub.

Ports (brain.py lines): 6600–6684, 8384–8418, 14774–14829, 5193–5212.

Brain tests to cover: test_fast_dstask, mv-hint cases of test_fast_series.

- **Size**: M
- **Status**: open
- **Depends on**: E14, E15
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/dstask.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-promises/Cargo.toml`
    - `crates/pinax-promises/clippy.toml`
    - `crates/pinax-promises/src/lib.rs`
    - `crates/pinax-promises/src/ports.rs`
    - `crates/pinax-promises/src/task.rs`
    - `crates/pinax-promises/src/read.rs`
    - `crates/pinax-promises/src/people.rs`
    - `crates/pinax-promises/src/context.rs`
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

### E26: Attention I: quiet, limits, items, pick, tokens

dated items, owed/waiting with alert thresholds, quiet with resolved thresholds, limits and balance, pick and reasons, flags, the token table, workload tokens, as pure functions. The seam is pinax-attention's API with in-memory inputs.

Ports (brain.py lines): 7927–8003, 8155–8297, 8360–8484, 8514–8526.

Brain tests to cover: test_fast_day (sections, pick, limits).

- **Size**: M
- **Status**: open
- **Depends on**: E25, E21, E20, E10
- **Open decisions**: none
- **Done when**: `scripts/dev test crates/pinax-attention/tests/pick.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-attention/Cargo.toml`
    - `crates/pinax-attention/clippy.toml`
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/quiet.rs`
    - `crates/pinax-attention/src/limits.rs`
    - `crates/pinax-attention/src/item.rs`
    - `crates/pinax-attention/src/pick.rs`
    - `crates/pinax-attention/src/token.rs`
    - `crates/pinax-attention/tests/pick.rs`

### E45: Attention II: the briefing, pinax.day/1, day --json

The workload briefing over E26's functions, read from pages, milestones and tasks through attention's ports. The pinax.day/1 document with `actions: []`; `pinax day --json`. Store tokens come in E27.

Ports (brain.py lines): 8617–8921 (workload parts), 9583–9612, 9965–9974.

Brain tests to cover: test_fast_contracts (day schema), test_slow_day (workload parts).

- **Size**: M
- **Status**: open
- **Depends on**: E26
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day_state.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/ports.rs`
    - `crates/pinax-attention/src/briefing.rs`
    - `crates/pinax-views/Cargo.toml` — pinax-attention
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.day/1
    - `crates/pinax-views/src/day.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-attention
    - `crates/pinax-cli/src/args.rs` — `day [--json]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/day.rs`
    - `tests/tests/day_state.rs`

### E27: Attention II: store tokens, hygiene, day text, health

store tokens (encryption, version_drift, hooks, config, inbox, log_quiet, log_size, undigested, digest_drift, unreadable, links, now_rot, behind/ahead, dstask, clock, locked). Locked/empty documents. `pinax day [--full] [--no-dstask]` text from the same view. `pinax health [--stale --no-fetch --json --class --hook --notify]` (pinax.health/1; exit 0/1/2). Day and health goldens.

Ports (brain.py lines): 6566–6575, 6893–6992, 8527–8616, 9512–9711, 9977–10113.

Brain tests to cover: test_fast_day, test_fast_contracts (day/health goldens), test_slow_day, health parts of test_fast_config / test_fast_gate / test_fast_horizon / test_slow_config / test_slow_encryption.

Also: fixtures: tests/fixtures/golden/{day,day-minimal,day-plain,health}.json

Fallback split: day text (day_text.rs, cmd/day.rs, tests/tests/day.rs) into its own epic (edge, about 1,330 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E45
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/day.rs && scripts/dev test tests/tests/health.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-attention/src/lib.rs`
    - `crates/pinax-attention/src/hygiene.rs`
    - `crates/pinax-attention/src/store_tokens.rs`
    - `crates/pinax-attention/src/health.rs`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs` — pinax.health/1
    - `crates/pinax-views/src/day_text.rs`
    - `crates/pinax-views/src/health.rs`
    - `crates/pinax-cli/src/args.rs` — `day --full --no-dstask`; `health` and its flags
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/day.rs`
    - `crates/pinax-cli/src/cmd/health.rs`
    - `tests/tests/day.rs`
    - `tests/tests/health.rs`

### E28: Attention III: review

`pinax review [--stale N] [--log N] [--json]` and `review --since N` (the weekly cut). Text and JSON come from one ReviewView.

Ports (brain.py lines): 8922–9312.

Brain tests to cover: review cases of test_fast_day, test_fast_activity, test_fast_horizon, test_fast_dates, test_slow_activity.

- **Size**: M
- **Status**: open
- **Depends on**: E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/review.rs && scripts/dev check`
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
- **Status**: open
- **Depends on**: E27
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/notify.rs && scripts/dev check`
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

