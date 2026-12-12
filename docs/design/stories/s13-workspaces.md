# S13: Workspaces

## When it is done

`pinax where`, `track`, `ignore` and `snooze` tie repositories to pages, as brain's workspaces do.

## Acceptance criteria

- **AC1** `test`: (E30) `pinax where [--dir --json --hook --session --all]`, `track P [--dir --subdir]`, `ignore`, `snooze [--days]`. Identity, claims, workspaces.md, suggestions, the where --hook text (with store lines). Claim field rule and claim-uniqueness finding. Off-switch refusals (ContextOff).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E30: Workspaces (optional context)

`pinax where [--dir --json --hook --session --all]`, `track P [--dir --subdir]`, `ignore`, `snooze [--days]`. Identity, claims, workspaces.md, suggestions, the where --hook text (with store lines). Claim field rule and claim-uniqueness finding. Off-switch refusals (ContextOff).

Ports (brain.py lines): 13359–13762, 9613–9639.

Brain tests to cover: test_slow_hooks (where --hook), test_slow_encryption (where/track on locked), test_fast_remedies (where).

- **Size**: M
- **Status**: open
- **Depends on**: E27, E09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/workspaces.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-workspaces/Cargo.toml`
    - `crates/pinax-workspaces/clippy.toml`
    - `crates/pinax-workspaces/src/lib.rs`
    - `crates/pinax-workspaces/src/ports.rs`
    - `crates/pinax-workspaces/src/identity.rs`
    - `crates/pinax-workspaces/src/claims.rs`
    - `crates/pinax-workspaces/src/file.rs`
    - `crates/pinax-workspaces/src/suggest.rs`
    - `crates/pinax-workspaces/src/hook.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/probe.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/where_.rs`
    - `crates/pinax-cli/src/cmd/track.rs`
    - `crates/pinax-cli/src/cmd/ignore.rs`
    - `crates/pinax-cli/src/cmd/snooze.rs`
    - `tests/tests/workspaces.rs`

