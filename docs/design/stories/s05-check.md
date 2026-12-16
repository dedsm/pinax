# S5: Checking a store

## When it is done

`pinax check` gives brain's verdicts on a working tree, versions are stamped, `pinax reindex` regenerates the index and the directories, and `pinax q` answers structured queries.

## Acceptance criteria

- **AC1** `test`: (E09) `pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), link lint, PERSONAL.md rules.
- **AC2** `test`: (E10) in `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings, parent cycles.
- **AC3** `test`: (E53) in `check`: the version note (a store whose stamp differs from the format the binary writes, behind, newer or unstamped, gets a note, never an error). `pinax version --stamp` (a writer).
- **AC4** `test`: (E11, E43) `pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. `pinax q` with every filter except --stale (E19), and `--json`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E09: Page validation and check (working tree)

`pinax check [paths] [--strict]`: G1 (locked/plain fails), config errors, per-page validation (required fields, enums, dates, refs; with/subject must name person pages; field-name near-miss at cutoff 0.8; unknown keys), link lint, PERSONAL.md rules.

Parent cycles arrive with the horizon rules that walk the same parents (E10). Judging added lines only arrives with the staged tree that has them (E16), not as a parameter ahead of it.

Ports (brain.py lines): 2445–2486 (field values), 2487–2724, 3109–3342 (working-tree path).

Brain tests to cover: test_fast_fields (validation), test_fast_gate (working-tree cases), test_fast_config (check of config), check cases of test_slow_config.

- **Size**: M
- **Risk**: high: it opens the Gate context, its verdict and G1 (a locked or plain store fails), on which the commit gate AGENTS.md rule 8 protects is built.
- **Status**: done
- **Depends on**: E08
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

### E10: Page state in check: state lint, milestones, horizon and parent cycles

In `check`: state lint (key-near-status gap 60, pr-ledger gap 40, issue-tally, ratio, project-status; exempt sections; `~~` and `<!-- state-ok -->`), milestone findings, horizon findings (a goal's horizon against the goal it sits under), and parent cycles. The gate runs pages' state lint.

The reference graph (a page's parent, its ancestors and descendants) arrives here, with the first rules that walk it.

The version note and `pinax version --stamp` are E53, and the skew and stamp-drop errors E16's, in the staged gate where brain raises them: Lifecycle's rules, apart from the Pages and Links rules here.

Ports (brain.py lines): 1946–2162, 2301–2373 (the reference graph and parent cycles), 6689–6892 (a page's lines with generated sections blanked, milestones).

Brain tests to cover: test_fast_horizon, test_fast_gate (state lint), test_fast_dates (milestones), test_fast_fields (ancestors and parent cycles).

- **Size**: M: four rules over the same pages in one check, which share the reference graph and the text the lints read; split, each would wire the same Gate seam alone.
- **Risk**: high: it changes what the gate runs (`crates/pinax-gate/src/worktree.rs`, a high trigger), adding the pages' state lint's errors to the verdict every commit will meet, the logic of Gate (AGENTS.md rule 8).
- **Status**: done
- **Depends on**: E09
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

### E53: The version note in check, and version --stamp

Two outcomes, bundled for the store's stamp they share; the reviewers judge each, and a revert takes both:

- In `check`: the version note, whenever the store's stamp differs from the format the binary writes (behind, newer: "rebuild this machine", or unstamped), a note and never an error (brain.py 3327–3335). E16 gives the same note from the staged stamp.
- `pinax version --stamp` (a writer) stamps `.pinax-version` with the format the binary writes.

Lifecycle's verdict on the stamp carries its own message, severity and remedy (lifecycle owns that rule); lifecycle does not read kernel::finding, so the root only wraps the verdict as a finding, with no logic of its own. The skew and stamp-drop errors are not here: brain raises them only in the staged gate and in commit (3166–3172, 12316), so they arrive with E16.

Ports (brain.py lines): 3327–3335, and the stamp parts of 3345–3436.

Brain tests to cover: the `version --stamp` refusals in test_fast_encryption (line 33) and test_slow_encryption (line 661); the note's cases in a working-tree check.

- **Size**: S
- **Risk**: low: a note that never changes check's verdict, and a new verb that writes the one stamp file; the errors that read the stamp come with E16.
- **Status**: open
- **Depends on**: E09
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

### E11: Links II: reindex [--check]

`pinax reindex [--check]`: index.md generated region (Goals by quarter, Horizon, Areas, Projects, MOCs, Resources, Archive), people.md and orgs.md "Where they appear". Both region markers recognised, pinax marker written. GeneratedFile provider point. (`pinax q` is E43.)

It carries, as a declared bundle, the five findings of the architecture review of E10's map change (D-008), which sit on the files reindex builds on; no test proves them red, so they ride with the epic whose tests do. A revert takes them with it. Each fix commit names `Fixes-epic: E10`:

- **One value for a page's texts.** The state lint and milestones each take a pair of differently blanked strings, and the Gate decides which form goes to which rule (the cause of E10's 2edd885). Pages defines one value holding a page's raw text, its text with generated regions blanked and its lintable text; Links builds it in one function; `statelint::readings`, `milestones::scan` and `milestones::findings` take it and pick the form they need. The Gate passes one value.
- **The Gate reads a text module, not the region writer.** The blanking functions and the builder of that value move from `links::region` into a read-only module of Links (`authored`), and the Gate's read names it instead of `region`, which reindex's rewriter extends.
- **Typed work kinds.** Pages parses Config's list of work kinds into its own `Kind` once and compares typed kinds, so a renamed variant cannot silently match nothing; the declaration names the work kinds among Config's owns.
- **The Gate weighs milestones.** Milestones returns its values, or takes a severity as the state lint's readings do, and the Gate weighs them, as D-008 says; E16 makes a milestone line a commit adds an error.
- **`py.rs` is published.** It formats pinned text (milestone lines, state readings, field values), so it joins Pages' `output` part.

D-008's Costs name the value's contract and the readers it binds (Attention, E16's staged gate).

Ports (brain.py lines): 3455–3633, 3634–3731.

Brain tests to cover: reindex cases in test_fast_horizon, test_fast_dates, test_slow_encryption (refusals).

- **Size**: M: one command that rewrites three files' generated regions through one provider point, with the E10 review's riders on the text the lints read; the riders change no output, and split off they could not be proven red.
- **Risk**: high: the riders change what the gate runs (`crates/pinax-gate/src/worktree.rs`, a high trigger) and the declaration's reads; reindex itself rewrites a generated region inside the store's own index.md, people.md and orgs.md, where a wrong marker match would overwrite a person's text.
- **Status**: open
- **Depends on**: E10
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/reindex.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/page.rs` — a page's texts, one value
    - `crates/pinax-pages/src/statelint.rs` — readings take the page's texts
    - `crates/pinax-pages/src/milestones.rs` — takes the page's texts; typed work kinds; values the Gate weighs
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/authored.rs` — the blanking and the builder of a page's texts, read-only
    - `crates/pinax-links/src/region.rs`
    - `crates/pinax-links/src/index.rs`
    - `crates/pinax-links/src/directory.rs`
    - `crates/pinax-links/src/generated.rs`
    - `crates/pinax-cli/src/args.rs` — `reindex [--check]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/reindex.rs`
    - `tests/tests/reindex.rs`
    - `crates/pinax-gate/src/worktree.rs` — one value of texts; weighs milestones
    - `docs/design/architecture/architecture.toml` — Gate reads links::authored, not region; py.rs published; Config owns the work kinds
    - `.claude/skills/pinax/loop/declaration.json`
    - `docs/design/decisions/d-008-the-gate-reads-the-page-state-rules.md` — the value's contract and its readers
    - `docs/design/architecture/glossary.md` — reindex's output and exit status

### E43: Pages: q

`pinax q` with every filter except --stale (E19), and --json in brain's page-JSON shape.

`--due-within` is the first filter that adds to a date (brain.py 3829), so the kernel's date arithmetic arrives here, on jiff::civil (no clock), as D-003 weighed: a refactor this epic needs, which changes neither the date grammar nor the PINAX_NOW handling E01 pinned. E19, E45, E28 and E32 use it.

Ports (brain.py lines): 3771–3904.

Brain tests to cover: q cases of test_fast_horizon, test_fast_dates, test_fast_series, test_slow_encryption.

- **Size**: S
- **Risk**: low: a new read-only command; the date arithmetic it adds keeps the date grammar and PINAX_NOW handling E01's tests pin.
- **Status**: open
- **Depends on**: E11
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/query.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/Cargo.toml` — jiff
    - `crates/pinax-kernel/src/date.rs` — date arithmetic on jiff::civil
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/query.rs`
    - `crates/pinax-cli/src/args.rs` — `q` and its filters
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/q.rs`
    - `tests/tests/query.rs`
