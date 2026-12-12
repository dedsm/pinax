# S1: The binary, the clock, enforced boundaries and the store files

## When it is done

The pinax binary runs with a controllable clock and picks its store; the architecture declaration is enforced by the build (planted crossings fail it); pinax reads a store's files, knows a locked one, and reports versions.

## Acceptance criteria

- **AC1** `test`: (E01) `pinax today`. Store selection --store > PINAX_DIR > ~/pinax (a warning when --store overrides PINAX_DIR). FixedClock from PINAX_NOW (date-only = 12:00 local; an offset is converted to local time; `pinax: clock overridden` on stderr). Real-store guard (fixed clock + default store path → RealStoreGuard). Usage errors exit 2. `scripts/dev test|check`. Nix package and flake checks. The tests crate with a minimal support library.
- **AC2** `test`: (E02) tools/archcheck reads docs/design/architecture/architecture.toml and checks A1 (every path in exactly one context), A2 (Cargo deps equal `reads`), A3 (imports only through declared `surface` modules, using syn), A4 (no domain crate depends on an adapter). It generates every non-adapter crate's clippy.toml (disallowed-methods/types: std::fs, std::process, std::net, std::env, SystemTime::now, Instant::now, third-party now()), and `scripts/dev check` fails on drift (A5). Planted-crossing fixtures prove each rule: undeclared-read, past-the-public-surface, domain-depends-on-adapter, io-outside-an-adapter, code-outside-every-context; and a passing tree.
- **AC3** `test`: (E03) `pinax version` prints `cli v23, store vN`, `unstamped`, or `unknown (locked)`, and exits 0 only when equal. StoreFiles port with an in-memory store. Disk adapter with ciphertext detection (\0GITCRYPT\0 → Locked). RelPath. RefusalCode and its exit mapping.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E01: Workspace, dev script, clock, today, --store

`pinax today`. Store selection --store > PINAX_DIR > ~/pinax (a warning when --store overrides PINAX_DIR). FixedClock from PINAX_NOW (date-only = 12:00 local; an offset is converted to local time; `pinax: clock overridden` on stderr). Real-store guard (fixed clock + default store path → RealStoreGuard). Usage errors exit 2. `scripts/dev test|check`. Nix package and flake checks. The tests crate with a minimal support library.

Ports (brain.py lines): 365–389, 390–512 (clock part), 9361–9366, 15094–15156, 15639–15656.

Brain tests to cover: test_fast_clock, test_fast_store_flag, test_fast_suite_rules (as a scripts/dev check rule: no sleeps in tests), test_fast_harness (support parts).

- **Size**: M
- **Status**: open
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/clock.rs && scripts/dev test tests/tests/store_flag.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml`
    - `flake.nix`
    - `nix/package.nix`
    - `scripts/dev`
    - `crates/pinax-kernel/Cargo.toml`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/clock.rs`
    - `crates/pinax-kernel/src/date.rs`
    - `crates/pinax-clock/Cargo.toml`
    - `crates/pinax-clock/src/lib.rs`
    - `crates/pinax-clock/src/system.rs`
    - `crates/pinax-clock/src/fixed.rs`
    - `crates/pinax-cli/Cargo.toml`
    - `crates/pinax-cli/src/main.rs`
    - `crates/pinax-cli/src/args.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/today.rs`
    - `tests/Cargo.toml`
    - `tests/src/lib.rs`
    - `tests/src/env.rs`
    - `tests/src/store.rs`
    - `tests/tests/clock.rs`
    - `tests/tests/store_flag.rs`

### E02: Architecture enforcement

tools/archcheck reads docs/design/architecture/architecture.toml and checks A1 (every path in exactly one context), A2 (Cargo deps equal `reads`), A3 (imports only through declared `surface` modules, using syn), A4 (no domain crate depends on an adapter). It generates every non-adapter crate's clippy.toml (disallowed-methods/types: std::fs, std::process, std::net, std::env, SystemTime::now, Instant::now, third-party now()), and `scripts/dev check` fails on drift (A5). Planted-crossing fixtures prove each rule: undeclared-read, past-the-public-surface, domain-depends-on-adapter, io-outside-an-adapter, code-outside-every-context; and a passing tree.

Ports (brain.py lines): — (new).

Brain tests to cover: — (replaces brain's suite-rule scans with architecture rules).

Also: fixtures: tests/fixtures/archcheck/{passing,undeclared-read,past-the-public-surface,domain-depends-on-adapter,io-outside-an-adapter,code-outside-every-context}/**

- **Size**: M
- **Status**: open
- **Depends on**: E01
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/archcheck.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `docs/design/architecture/architecture.toml`
    - `Cargo.toml`
    - `scripts/dev`
    - `tools/archcheck/Cargo.toml`
    - `tools/archcheck/src/main.rs`
    - `tools/archcheck/src/declaration.rs`
    - `tools/archcheck/src/paths.rs`
    - `tools/archcheck/src/deps.rs`
    - `tools/archcheck/src/surface.rs`
    - `tools/archcheck/src/clippy.rs`
    - `tools/archcheck/src/report.rs`
    - `crates/pinax-kernel/clippy.toml`
    - `crates/pinax-cli/clippy.toml`
    - `tests/src/lib.rs`
    - `tests/tests/archcheck.rs`

### E03: Store files, typed refusals, version

`pinax version` prints `cli v23, store vN`, `unstamped`, or `unknown (locked)`, and exits 0 only when equal. StoreFiles port with an in-memory store. Disk adapter with ciphertext detection (\0GITCRYPT\0 → Locked). RelPath. RefusalCode and its exit mapping.

Ports (brain.py lines): 3345–3420 (worktree read), 3421–3436 (read path), 7433–7466.

Brain tests to cover: test_fast_encryption (locked-read cases), version cases of test_slow_encryption.

- **Size**: M
- **Status**: open
- **Depends on**: E02
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/version.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/relpath.rs`
    - `crates/pinax-kernel/src/store.rs`
    - `crates/pinax-kernel/src/memory_store.rs`
    - `crates/pinax-kernel/src/refusal.rs`
    - `crates/pinax-fs/Cargo.toml`
    - `crates/pinax-fs/src/lib.rs`
    - `crates/pinax-fs/src/store.rs`
    - `crates/pinax-lifecycle/Cargo.toml`
    - `crates/pinax-lifecycle/clippy.toml`
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/version.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/main.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/version.rs`
    - `tests/tests/version.rs`

