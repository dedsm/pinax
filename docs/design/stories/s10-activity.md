# S10: The activity clock

## When it is done

Pinax knows when each page last had substantive activity, from git history, with brain's rename pairing, cache and time budget.

## Acceptance criteria

- **AC1** `test`: (E19) last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: E20.)
- **AC2** `test`: (E20) rename pairing (similarity ratio ≥ 0.5). Cache .git/pinax/activity-v2.json (paths, dates, ids only). Time budget from the Clock port's elapsed time. Partial/stale clock state. Machine key activity.budget_seconds. `pinax activity --warm`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E19: Activity I: the activity clock, activity [--json], q --stale

last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: E20.)

History comes from git's `-z` output (`log --raw -z`) instead of a port of `_git_unquote` (D-003).

Ports (brain.py lines): 6993–7168, 7605–7926 (minus cache/budget), 11990–12016.

Brain tests to cover: test_fast_activity, test_slow_activity (non-cache, non-rename parts).

Fallback split: the domain (fold, substance, clock over an in-memory History, crate tests) apart from git history, effective, the command and q --stale (edge, about 1,290 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E17, E43
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-activity/Cargo.toml`
    - `crates/pinax-activity/clippy.toml`
    - `crates/pinax-activity/src/lib.rs`
    - `crates/pinax-activity/src/ports.rs`
    - `crates/pinax-activity/src/fold.rs`
    - `crates/pinax-activity/src/substance.rs`
    - `crates/pinax-activity/src/clock.rs`
    - `crates/pinax-activity/src/effective.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-activity
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/history.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-activity
    - `crates/pinax-cli/src/args.rs` — `activity [--json]`, `q --stale N`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/activity.rs`
    - `crates/pinax-cli/src/cmd/q.rs`
    - `tests/src/git.rs` — a commit at a given date (GIT_AUTHOR_DATE / GIT_COMMITTER_DATE)
    - `tests/tests/activity.rs`

### E20: Activity II: renames, cache, budget, activity --warm

rename pairing (similarity ratio ≥ 0.5 by kernel::difflib's ratio (D-003)). Cache .git/pinax/activity-v2.json (paths, dates, ids only). Time budget from the Clock port's elapsed time. Partial/stale clock state. Machine key activity.budget_seconds. `pinax activity --warm`.

Ports (brain.py lines): 7169–7347, cache/budget parts of 7605–7860, 11985–11989.

Brain tests to cover: test_slow_activity (cache, renames, budget), test_fast_activity (rename pairing).

- **Size**: M
- **Status**: open
- **Depends on**: E19
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity_renames.rs && scripts/dev test tests/tests/activity_cache.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-activity/src/lib.rs`
    - `crates/pinax-activity/src/renames.rs`
    - `crates/pinax-activity/src/cache.rs`
    - `crates/pinax-activity/src/budget.rs`
    - `crates/pinax-kernel/src/clock.rs` — elapsed time on the Clock port
    - `crates/pinax-clock/src/system.rs`
    - `crates/pinax-clock/src/fixed.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/activity_cache.rs`
    - `crates/pinax-cli/src/args.rs` — `activity --warm`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/activity.rs`
    - `tests/tests/activity_renames.rs`
    - `tests/tests/activity_cache.rs`

