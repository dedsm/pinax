# S10: The activity clock

## When it is done

Pinax knows when each page last had substantive activity, from git history, with brain's rename pairing, cache and time budget, and `pinax config --page P` shows a page's settings, the layers they resolve through, and its activity.

## Acceptance criteria

- **AC1** `test`: (E19) last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: E20.)
- **AC2** `test`: (E20) rename pairing (similarity ratio ≥ 0.5). Cache .git/pinax/activity-v2.json (paths, dates, ids only). Time budget from the Clock port's elapsed time. Partial/stale clock state. Machine key activity.budget_seconds. `pinax activity --warm`.
- **AC3** `test`: (E51) `pinax config --page P [--json]`: each per-page setting the page takes, the layer that sets it and the chain of layers that could (inheritance through its ancestors), its dates, and its activity date with the clock's state.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E19: Activity I: the activity clock, activity [--json], q --stale

last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: E20.)

History comes from git's `-z` output (`log --raw -z`) instead of a port of `_git_unquote` (D-003).

The Activity context's crate begins here; the git adapter implements its History port. The harness gains a commit at a given date (GIT_AUTHOR_DATE and GIT_COMMITTER_DATE).

Ports (brain.py lines): 6993–7168, 7605–7926 (minus cache/budget), 11990–12016.

Brain tests to cover: test_fast_activity, test_slow_activity (non-cache, non-rename parts).

- **Size**: M
- **Risk**: low: a read of git history into a new command and a new q filter, writing nothing; its git adapter files (`crates/pinax-git/**`, a high trigger) add a read of the log, not the write set or the gate.
- **Status**: open
- **Depends on**: E17, E43
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity.rs && scripts/dev check`
- **Contexts**: Activity; git adapter; Command line (composition root)
- **Commands**: `pinax activity`, `pinax q`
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

The kernel's Clock port gains the elapsed time, which the system and the fixed clock both give.

Ports (brain.py lines): 7169–7347, cache/budget parts of 7605–7860, 11985–11989.

Brain tests to cover: test_slow_activity (cache, renames, budget), test_fast_activity (rename pairing).

- **Size**: M
- **Risk**: medium: it extends the Clock port and the fixed clock that every command and test reads (the PINAX_NOW seam), and writes a cache under .git/pinax/; its git adapter file (`activity_cache.rs`, under a high trigger) holds that cache outside the store's commits, not their write set.
- **Status**: open
- **Depends on**: E19
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity_renames.rs && scripts/dev test tests/tests/activity_cache.rs && scripts/dev check`
- **Contexts**: Kernel; Activity; git adapter; clock adapter; Command line (composition root)
- **Commands**: `pinax activity`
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

### E51: config --page P: a page's settings, their chain, and its activity

`pinax config --page P [--json]`: for one page with frontmatter, each per-page setting it takes (quiet_days and lead_days for a work kind, lead_days for a page with a due date, owed_alert_days, review_cycle and review_anchor for a person, grace_days for a series), the value that applies and the layer it comes from, and the chain of layers that could set it, the one that applies marked (field inheritance through the page's ancestors, with brain's quiet_days rule). Beside them: the page's kind, status, attention and dates, its activity date and the evidence for it with the clock's state when that is not ok, and a person's or series' dstask tag (its own, else the filename stem). A page without frontmatter is refused.

Field inheritance arrives here, with the first command that shows it; the day's quiet thresholds (E45) and the owed alerts (E52) read it. The page is resolved as E08 resolves it; the activity is E19's clock, unbounded by the time budget (E20).

Ports (brain.py lines): 2374–2444 (resolved fields and inheritance), cmd_config --page branch (11910–11968).

Brain tests to cover: config --page cases of test_fast_config.

- **Size**: S
- **Risk**: low: a new read-only command; the field inheritance it adds is read by the day only later.
- **Status**: open
- **Depends on**: E20, E10
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/config_page.rs && scripts/dev check`
- **Contexts**: Links; Command line (composition root)
- **Commands**: `pinax config`
- **Files**:
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/inherit.rs`
    - `crates/pinax-cli/src/args.rs` — `config --page P`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/config.rs`
    - `tests/tests/config_page.rs`
