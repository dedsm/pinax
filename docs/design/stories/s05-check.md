# S5: Checking a store

## When it is done

`pinax check` gives brain's verdicts on a working tree, versions are stamped, `pinax reindex` regenerates the index and the directories, and `pinax q` answers structured queries.

## Acceptance criteria

- **AC1** `test`: (E09) `pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), parent cycles, link lint, PERSONAL.md rules. FindingSource composition. FieldRule hook. Added-lines filter parameter (fed by E16).
- **AC2** `test`: (E10) in `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings, skew and stamp-drop errors, the version note. `pinax version --stamp` (a writer).
- **AC3** `test`: (E11, E43) `pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. `pinax q` with every filter except --stale (E19), and `--json`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E09: Page validation and check (working tree)

`pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), parent cycles, link lint, PERSONAL.md rules. FindingSource composition. FieldRule hook. Added-lines filter parameter (fed by E16).

Ports (brain.py lines): 2487–2724, 3109–3342 (working-tree path).

Brain tests to cover: test_fast_fields (validation), test_fast_gate (working-tree cases), test_fast_config (check of config), check cases of test_slow_config.

Fallback split: move field near-miss, with/subject person refs, PERSONAL.md and the FieldRule hook (field_findings.rs, personal.rs, rules.rs, tests/tests/fields.rs) into their own epic (edge, about 1,330 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E42
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/check.rs && scripts/dev test tests/tests/fields.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/finding.rs`
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/validate.rs`
    - `crates/pinax-pages/src/field_findings.rs`
    - `crates/pinax-pages/src/personal.rs`
    - `crates/pinax-pages/src/rules.rs`
    - `crates/pinax-gate/Cargo.toml`
    - `crates/pinax-gate/clippy.toml`
    - `crates/pinax-gate/src/lib.rs`
    - `crates/pinax-gate/src/verdict.rs`
    - `crates/pinax-gate/src/sources.rs`
    - `crates/pinax-gate/src/worktree.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-gate
    - `crates/pinax-cli/src/args.rs` — `check [paths] [--strict]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/check.rs`
    - `tests/tests/check.rs`
    - `tests/tests/fields.rs`

### E10: Page rules II, version skew, version --stamp

in `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings, skew and stamp-drop errors, the version note. `pinax version --stamp` (a writer). Lifecycle's skew and stamp-drop verdicts carry their own message, severity and remedy (lifecycle owns those rules); lifecycle does not read kernel::finding, so the root only wraps each verdict as a finding, with no logic of its own.

Ports (brain.py lines): 1946–2162, 6735–6892, 3345–3436.

Brain tests to cover: test_fast_horizon, test_fast_gate (state lint), test_fast_dates (milestones), test_slow_gate_clock (skew parts).

Fallback split: state lint (+gate) apart from milestones, horizon, skew and --stamp (edge, about 1,270 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/state_lint.rs && scripts/dev test tests/tests/milestones.rs && scripts/dev test tests/tests/horizon.rs && scripts/dev test tests/tests/skew.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/statelint.rs`
    - `crates/pinax-pages/src/milestones.rs`
    - `crates/pinax-pages/src/horizon.rs`
    - `crates/pinax-gate/src/worktree.rs` — gate runs pages' state lint (gate reads pages statelint)
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/skew.rs`
    - `crates/pinax-lifecycle/src/stamp.rs`
    - `crates/pinax-cli/src/args.rs` — `version --stamp` (class: writer)
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/version.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — state lint, milestone, horizon and skew sources in check
    - `tests/tests/state_lint.rs`
    - `tests/tests/milestones.rs`
    - `tests/tests/horizon.rs`
    - `tests/tests/skew.rs`

### E11: Links II: reindex [--check]

`pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. (`pinax q` is E43.)

Ports (brain.py lines): 3455–3633, 3634–3731.

Brain tests to cover: reindex cases in test_fast_horizon, test_fast_dates, test_slow_encryption (refusals).

- **Size**: M
- **Status**: open
- **Depends on**: E10
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/reindex.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/region.rs`
    - `crates/pinax-links/src/index.rs`
    - `crates/pinax-links/src/directory.rs`
    - `crates/pinax-links/src/generated.rs`
    - `crates/pinax-cli/src/args.rs` — `reindex [--check]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/reindex.rs`
    - `tests/tests/reindex.rs`

### E43: Pages: q

`pinax q` with every filter except --stale (E19), and --json in brain's page-JSON shape.

Ports (brain.py lines): 3771–3904.

Brain tests to cover: q cases of test_fast_horizon, test_fast_dates, test_fast_series, test_slow_encryption.

- **Size**: S
- **Status**: open
- **Depends on**: E11
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/query.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/query.rs`
    - `crates/pinax-cli/src/args.rs` — `q` and its filters
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/q.rs`
    - `tests/tests/query.rs`
