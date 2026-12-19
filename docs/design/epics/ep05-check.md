# EP5: Checking a store

## When it is done

`pinax check` gives brain's verdicts on a working tree, versions are stamped, `pinax reindex` regenerates the index and the directories, and `pinax q` answers structured queries.

## Acceptance criteria

- **AC1** `test`: (ST09) `pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), link lint, PERSONAL.md rules.
- **AC2** `test`: (ST10) in `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings, parent cycles.
- **AC3** `test`: (ST53) in `check`: the version note (a store whose stamp differs from the format the binary writes, behind, newer or unstamped, gets a note, never an error). `pinax version --stamp` (a writer).
- **AC4** `test`: (ST11, ST43) `pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. `pinax q` with every filter except --stale (ST19), and `--json`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST09: Page validation and check (working tree)

`pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), link lint, PERSONAL.md rules.

Parent cycles arrive with the horizon rules that walk the same parents (ST10). Judging added lines only arrives with the staged tree that has them (ST16), not as a parameter ahead of it.

Brain's behaviour (brain.py lines): 2445–2486 (field values), 2487–2724, 3109–3342 (working-tree path).

Brain tests to cover: test_fast_fields (validation), test_fast_gate (working-tree cases), test_fast_config (check of config), check cases of test_slow_config.

- **Size**: M
- **Risk**: high: it opens the Gate context, its verdict and G1 (a locked or plain store fails), on which the commit gate AGENTS.md rule 8 protects is built.
- **Status**: done
- **Depends on**: ST08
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
    - `docs/design/architecture/glossary.md` — `check`'s findings, output and exit status

### ST10: Page state in check: state lint, milestones, horizon and parent cycles

In `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings (a goal's horizon against the goal it sits under), and parent cycles. The gate runs pages' state lint.

The reference graph (a page's parent, its ancestors and descendants) arrives here, with the first rules that walk it.

Open from the architecture review of its map change (D-008), with no story that needs them yet (ST16 takes the two its staged rules need): `py.rs`, which formats pinned text, is not in Pages' published output; milestones compares Config's work kinds as strings rather than Pages' typed kinds, and Config's owns do not name them; the Gate reads the whole of Links' region module, where ST11 adds reindex's rewriter. For David to place.

The version note and `pinax version --stamp` are ST53, and the skew and stamp-drop errors ST16's, in the staged gate where brain raises them: Lifecycle's rules, apart from the Pages and Links rules here.

Brain's behaviour (brain.py lines): 1946–2162, 2301–2373 (the reference graph and parent cycles), 6689–6892 (a page's lines with generated sections blanked, milestones).

Brain tests to cover: test_fast_horizon, test_fast_gate (state lint), test_fast_dates (milestones), test_fast_fields (ancestors and parent cycles).

- **Size**: M: four rules over the same pages in one check, which share the reference graph and the text the lints read; split, each would wire the same Gate seam alone.
- **Risk**: high: it changes what the gate runs (`crates/pinax-gate/src/worktree.rs`, a high trigger), adding the pages' state lint's errors to the verdict every commit will meet, the logic of Gate (AGENTS.md rule 8).
- **Status**: done
- **Depends on**: ST09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/state_lint.rs && scripts/dev test tests/tests/milestones.rs && scripts/dev test tests/tests/horizon.rs && scripts/dev test tests/tests/parent_cycles.rs && scripts/dev check`
- **Files**:
    - `Cargo.toml` — regex's unicode-case, which `(?i)` needs
    - `Cargo.lock`
    - `crates/pinax-config/src/registry.rs` — the work kinds, one list Pages reads
    - `crates/pinax-pages/Cargo.toml` — pinax-config
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/page.rs` — a page's reference as a link names it, one source
    - `crates/pinax-pages/src/py.rs`
    - `crates/pinax-pages/src/resolve.rs` — RefIndex and ref_target, where Links can read them
    - `crates/pinax-pages/src/validate.rs`
    - `crates/pinax-pages/src/rules.rs`
    - `crates/pinax-pages/src/statelint.rs`
    - `crates/pinax-pages/src/milestones.rs`
    - `crates/pinax-pages/src/horizon.rs`
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/graph.rs` — parent, ancestors, descendants, parent cycles
    - `crates/pinax-links/src/region.rs` — generated regions blanked for the lints of what the author wrote
    - `crates/pinax-gate/src/worktree.rs` — gate runs pages' state lint, milestones and horizon nesting and links' parent cycles (gate reads them, D-008)
    - `tests/tests/state_lint.rs`
    - `tests/tests/milestones.rs`
    - `tests/tests/horizon.rs`
    - `tests/tests/parent_cycles.rs`
    - `crates/pinax-views/src/links.rs` — the page reference from Pages
    - `docs/design/architecture/architecture.toml` — the four rules' files publish their text; Gate reads milestones, horizon and region (D-008)
    - `docs/design/decisions/d-008-the-gate-reads-the-page-state-rules.md`
    - `.claude/skills/pinax/loop/declaration.json`
    - `docs/design/architecture/glossary.md` — check's state readings, milestones, parent cycles and horizon nesting

### ST53: The version note in check, and version --stamp

Two outcomes, bundled for the store's stamp they share; the reviewers judge each, and a revert takes both:

- In `check`: the version note, whenever the store's stamp differs from the format the binary writes (behind, newer: "rebuild this machine", or unstamped), a note and never an error (brain.py 3327–3335). ST16 gives the same note from the staged stamp.
- `pinax version --stamp` (a writer) stamps `.pinax-version` with the format the binary writes.

Lifecycle's verdict on the stamp carries its own message, severity and remedy (lifecycle owns that rule); lifecycle does not read kernel::finding, so the root only wraps the verdict as a finding, with no logic of its own. The skew and stamp-drop errors are not here: brain raises them only in the staged gate and in commit (3166–3172, 12316), so they arrive with ST16.

Brain's behaviour (brain.py lines): 3327–3335, and the stamp parts of 3345–3436.

Brain tests to cover: the `version --stamp` refusals in test_fast_encryption (line 33) and test_slow_encryption (line 661); the note's cases in a working-tree check.

- **Size**: S
- **Risk**: low: a note that never changes check's verdict, and a new verb that writes the one stamp file; the errors that read the stamp come with ST16.
- **Status**: done
- **Depends on**: ST09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/version_stamp.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/stamp.rs`
    - `crates/pinax-cli/src/args.rs` — `version --stamp` (class: writer)
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/version.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — the version note in check
    - `tests/tests/version_stamp.rs`
    - `docs/design/architecture/glossary.md` — `version --stamp` and check's version note

### ST11: Links II: reindex [--check]

`pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. (`pinax q` is ST43.)

Brain's behaviour (brain.py lines): 3455–3633, 3634–3731.

Brain tests to cover: reindex cases in test_fast_horizon, test_fast_dates, test_slow_encryption (refusals).

- **Size**: M: the index's region and the directories' column are one pass over one parsed store, which the provider point serves; split, each would rebuild that pass and the verb alone.
- **Risk**: medium: it rewrites a generated region inside the store's own index.md, people.md and orgs.md, where a wrong marker match would overwrite a person's text.
- **Status**: done
- **Depends on**: ST10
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
    - `crates/pinax-cli/src/cmd/normalize.rs` — the "cannot be read" refusal, shared with reindex
    - `crates/pinax-pages/src/schema.rs` — a goal's horizon and the shapes catalogued elsewhere, which Links reads
    - `crates/pinax-pages/src/horizon.rs`
    - `tests/tests/reindex.rs`
    - `docs/design/architecture/glossary.md` — `reindex [--check]`: the region, the directories' column, its output and exit status

### ST43: Pages: q

`pinax q` with every filter except --stale (ST19), and --json in brain's page-JSON shape.

`--due-within` is the first filter that adds to a date (brain.py 3829), so the kernel's date arithmetic arrives here, on jiff::civil (no clock), as D-003 weighed: a refactor this story needs, which changes neither the date grammar nor the PINAX_NOW handling ST01 pinned. ST19, ST45, ST28 and ST32 use it.

Brain's behaviour (brain.py lines): 3771–3904.

Brain tests to cover: q cases of test_fast_horizon, test_fast_dates, test_fast_series, test_slow_encryption.

- **Size**: S
- **Risk**: low: a new read-only command; the date arithmetic it adds keeps the date grammar and PINAX_NOW handling ST01's tests pin.
- **Status**: done
- **Depends on**: ST11
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/query.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/Cargo.toml` — jiff
    - `crates/pinax-kernel/src/date.rs` — date arithmetic on jiff::civil
    - `crates/pinax-kernel/tests/date.rs` — the arithmetic's own tests
    - `crates/pinax-pages/Cargo.toml` — serde, for the page JSON
    - `crates/pinax-pages/src/page.rs` — a frontmatter value as JSON
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/query.rs`
    - `crates/pinax-cli/src/args.rs` — `q` and its filters
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/q.rs`
    - `crates/pinax-cli/src/cmd/links.rs` — the page resolution, moved to the verbs' context for `q --under`
    - `tests/tests/query.rs`
    - `docs/design/architecture/glossary.md` — `pinax q`: its filters, its order, its text rows and its page JSON
