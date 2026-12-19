# EP10: The activity clock

## When it is done

Pinax knows when each page last had substantive activity, from git history, with brain's rename pairing, cache and time budget, and `pinax config --page P` shows a page's settings, the layers they resolve through, and its activity.

## Acceptance criteria

- **AC1** `test`: (ST19) last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: ST20.)
- **AC2** `test`: (ST20) rename pairing (similarity ratio ≥ 0.5). Cache .git/pinax/activity-v2.json (paths, dates, ids only). Time budget from the Clock port's elapsed time. Partial/stale clock state. Machine key activity.budget_seconds (read by the first bounded readers, ST45 and ST27). `pinax activity --warm`.
- **AC3** `test`: (ST51) `pinax config --page P [--json]`: each per-page setting the page takes, the layer that sets it and the chain of layers that could (inheritance through its ancestors), its dates, and its activity date with the clock's state.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST19: Activity I: the activity clock, activity [--json], q --stale

last substantive change per page from `git log --raw`. Frontmatter churn folded away. Mechanical commits ignored (both forms). Uncommitted changes count today. Areas include descendants. `pinax activity [--json]`. `q --stale N`. (Renames: ST20.)

History comes from git's `-z` output (`log --raw -z`) instead of a port of `_git_unquote` (D-003).

The Activity context's crate begins here; the git adapter implements its History port. The harness gains a commit at a given date (GIT_AUTHOR_DATE and GIT_COMMITTER_DATE).

Brain's behaviour (brain.py lines): 6993–7168, 7605–7926 (minus cache/budget), 11990–12016.

Brain tests to cover: test_fast_activity, test_slow_activity (non-cache, non-rename parts).

- **Size**: M
- **Risk**: low: a read of git history into a new command and a new q filter, writing nothing; its git adapter files (`crates/pinax-git/**`, a high trigger) add a read of the log, not the write set or the gate.
- **Status**: done
- **Depends on**: ST17, ST43
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity.rs && scripts/dev check`
- **Contexts**: Activity; git adapter; Command line (composition root)
- **Commands**: `pinax activity`, `pinax q`

### ST20: Activity II: renames, cache, budget, activity --warm

rename pairing (similarity ratio ≥ 0.5 by kernel::difflib's ratio (D-003)). Cache .git/pinax/activity-v2.json (paths, dates, ids only). Time budget from the Clock port's elapsed time. Partial/stale clock state. Machine key activity.budget_seconds. `pinax activity --warm`.

The kernel's Clock port gains the elapsed time, which the system and the fixed clock both give.

No command this story touches is bounded: brain reads `activity`, `--warm` and `q --stale` with no budget, so the budget is built in the clock and the git adapter and shown by their own tests, and the machine key activity.budget_seconds is read by the first readers brain bounds, the day (ST45) and health (ST27), each showing it through the binary. A read past its budget is brain's degraded state, `time budget exceeded (<seconds> s)` (the partial state); a cache whose head HEAD has moved past is extended, one it no longer descends from recomputed (the stale state).

Brain's behaviour (brain.py lines): 7169–7347, cache/budget parts of 7605–7860, 11985–11989.

Brain tests to cover: test_slow_activity (cache, renames, budget), test_fast_activity (rename pairing).

- **Size**: M
- **Risk**: medium: it extends the Clock port and the fixed clock that every command and test reads (the PINAX_NOW seam), and writes a cache under .git/pinax/; its git adapter file (`activity_cache.rs`, under a high trigger) holds that cache outside the store's commits, not their write set.
- **Status**: done
- **Depends on**: ST19
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/activity_renames.rs && scripts/dev test tests/tests/activity_cache.rs && scripts/dev check`
- **Contexts**: Kernel; Activity; git adapter; clock adapter; Command line (composition root)
- **Commands**: `pinax activity`

### ST51: config --page P: a page's settings, their chain, and its activity

`pinax config --page P [--json]`: for one page with frontmatter, each per-page setting it takes (quiet_days and lead_days for a work kind, lead_days for a page with a due date, owed_alert_days, review_cycle and review_anchor for a person, grace_days for a series), the value that applies and the layer it comes from, and the chain of layers that could set it, the one that applies marked (field inheritance through the page's ancestors, with brain's quiet_days rule). Beside them: the page's kind, status, attention and dates, its activity date and the evidence for it with the clock's state when that is not ok, and a person's or series' dstask tag (its own, else the filename stem). A page without frontmatter is refused.

Field inheritance arrives here, with the first command that shows it; the day's quiet thresholds (ST45) and the owed alerts (ST52) read it. The page is resolved as ST08 resolves it; the activity is ST19's clock, unbounded by the time budget (ST20).

Brain's behaviour (brain.py lines): 2374–2444 (resolved fields and inheritance), cmd_config --page branch (11910–11968).

Brain tests to cover: config --page cases of test_fast_config.

- **Size**: S
- **Risk**: low: a new read-only command; the field inheritance it adds is read by the day only later.
- **Status**: done
- **Depends on**: ST20, ST10
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/config_page.rs && scripts/dev check`
- **Contexts**: Links; Command line (composition root)
- **Commands**: `pinax config`
