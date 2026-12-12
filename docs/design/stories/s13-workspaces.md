# S13: Workspaces

## When it is done

`pinax where`, `track`, `ignore` and `snooze` tie repositories to pages, as brain's workspaces do.

## Acceptance criteria

- **AC1** `test`: (E30, E46) `pinax where [--dir --json --hook --session --all]`, `track P [--dir --subdir]`, `ignore`, `snooze [--days]`. Identity, claims, workspaces.md, suggestions, the where --hook text (with store lines). Claim field rule and claim-uniqueness finding. Off-switch refusals (ContextOff).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E30: Workspaces I: identity, claims, workspaces.md, track, ignore, claim rules

identity (normalised remote, git:<root[:12]>, ~/path) through DirProbe; claims including //sub; workspaces.md; `track P [--dir --subdir]`, `ignore [--dir --subdir]`; the claim FieldRule and the claim-uniqueness finding; ContextOff, with `auto` resolved by workspaces.md.

Remote normalisation is our own (identities persist in workspaces.md), with a comment saying why (D-003).

Ports (brain.py lines): 13359–13762 (identity, claims, workspaces.md, track, ignore; minus where, suggest, snooze and hook parts).

Brain tests to cover: track cases of test_slow_encryption (on a locked store); otherwise new (brain has no direct test of identity and claims).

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
    - `crates/pinax-git/Cargo.toml` — pinax-workspaces
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/probe.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-workspaces
    - `crates/pinax-cli/src/args.rs` — `track`, `ignore`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/track.rs`
    - `crates/pinax-cli/src/cmd/ignore.rs`
    - `crates/pinax-cli/src/cmd/check.rs`
    - `tests/tests/workspaces.rs`

### E46: Workspaces II: where, suggestions, snooze, where --hook

`pinax where [--dir --json --hook --session --all]`, `snooze [--days]`, suggestions, the where --hook text (with store lines).

Ports (brain.py lines): where, suggest, snooze and hook parts of 13359–13762, plus 9613–9639.

Brain tests to cover: test_slow_hooks (where --hook), test_slow_encryption (where on locked), test_fast_remedies.

- **Size**: S
- **Status**: open
- **Depends on**: E30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/where.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-workspaces/src/lib.rs`
    - `crates/pinax-workspaces/src/suggest.rs`
    - `crates/pinax-workspaces/src/hook.rs`
    - `crates/pinax-cli/src/args.rs` — `where`, `snooze`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/where_.rs`
    - `crates/pinax-cli/src/cmd/snooze.rs`
    - `tests/tests/where.rs`
