# EP1: The binary, the clock, enforced boundaries and the store files

## When it is done

The pinax binary runs with a controllable clock and picks its store; the architecture declaration is enforced by the build (planted crossings fail it); pinax reads a store's files, knows a locked one, and reports versions.

## Acceptance criteria

- **AC1** `test`: (ST01, ST38) `pinax today`. Store selection --store > PINAX_DIR > ~/pinax (a warning when --store overrides PINAX_DIR). FixedClock from PINAX_NOW (date-only = 12:00 local; an offset is converted to local time; `pinax: clock overridden` on stderr). Real-store guard (fixed clock + default store path → RealStoreGuard). Usage errors exit 2. `scripts/dev test|check`. Nix package and flake checks. The tests crate with a minimal support library.
- **AC2** `test`: (ST02) tools/archcheck reads docs/design/architecture/architecture.toml and checks A1 (every path in exactly one context), A2 (a crate's Pinax deps are among its `reads`, and equal them once every declared crate exists: D-004), A3 (imports only through declared `surface` modules, using syn), A4 (no domain crate depends on an adapter). It generates every non-adapter crate's clippy.toml (disallowed-methods/types: std::fs, std::process, std::net, std::env, SystemTime::now, Instant::now, third-party now(), and std::thread::sleep in every one: brain's "no sleeps in tests" rule, the tests crate included), and `scripts/dev check` fails on drift (A5). Planted-crossing fixtures prove each rule: undeclared-read, past-the-public-surface, domain-depends-on-adapter, io-outside-an-adapter, code-outside-every-context, sleep-in-a-test, unused-read-while-building (passes with a note), unused-read-at-parity (fails); and a passing tree.
- **AC3** `test`: (ST03) `pinax version` prints `cli v23, store vN`, `unstamped`, or `unknown (locked)`, and exits 0 only when equal. StoreFiles port with an in-memory store. Disk adapter with ciphertext detection (\0GITCRYPT\0 → Locked). RelPath. RefusalCode and its exit mapping.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST01: Dates and the clock

The kernel's date types and its Clock port; the clock adapter crate with SystemClock (the local time zone) and FixedClock, parsed from a PINAX_NOW value: `YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]]`, a date alone meaning 12:00 local, an offset or `Z` converted to local time, anything else refused with what was expected. Brain parses BRAIN_NOW with Python's `fromisoformat`, which accepts `Z`, so Pinax does too (the harness's DEFAULT_NOW ends in `Z`), and the glossary's grammar says so. Pick the date-time library here and prove TZ/TZDIR handling, a fixed time in a DST gap included (notes.md §1.3). The seam is the two crates' public API: no binary yet, so their tests live under each crate's `tests/`.

Brain's behaviour (brain.py lines): 390–512 (clock part).

Brain tests to cover: test_fast_clock (the parsing and local-time cases).

- **Size**: M
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test crates/pinax-kernel/tests/date.rs && scripts/dev test crates/pinax-clock/tests/fixed.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml`
    - `docs/design/architecture/glossary.md`
    - `crates/pinax-kernel/Cargo.toml`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/clock.rs`
    - `crates/pinax-kernel/src/date.rs`
    - `crates/pinax-kernel/tests/date.rs`
    - `crates/pinax-clock/Cargo.toml`
    - `crates/pinax-clock/src/lib.rs`
    - `crates/pinax-clock/src/system.rs`
    - `crates/pinax-clock/src/fixed.rs`
    - `crates/pinax-clock/tests/fixed.rs`

### ST38: today, --store, the real-store guard, and the flake's checks

`pinax today`. Store selection --store > PINAX_DIR > ~/pinax (a warning when --store overrides PINAX_DIR). The composition root picks FixedClock when PINAX_NOW is set (ST01's parser; `pinax: clock overridden` on stderr) and SystemClock otherwise. Real-store guard (fixed clock + default store path → RealStoreGuard, exit 1; the RefusalCode enum arrives in ST03, so this story's refusal is a local type the root maps). Usage errors exit 2. The tests crate's minimal support library: a way to run with PINAX_DIR unset (the default path and the guard), and the time zone each run sees.

The flake gains a check that runs the packaged binary (`pinax today` under PINAX_NOW, with --store pointing into the build directory) besides building it, and CI runs `nix flake check` (today it runs only `nix build`), so CI proves the package runs. Brain's "no sleeps in tests" rule is ST02's: clippy's disallowed-methods, generated for every non-adapter crate (the tests crate included), bans `std::thread::sleep` with the real clock.

Brain's behaviour (brain.py lines): 365–389, 9361–9366, 15094–15156, 15639–15656.

Brain tests to cover: test_fast_clock (the binary's cases), test_fast_store_flag, test_fast_harness (support parts).

- **Size**: M
- **Status**: done
- **Depends on**: ST01
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/clock.rs && scripts/dev test tests/tests/store_flag.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `scripts/dev`
    - `flake.nix`
    - `nix/package.nix`
    - `.github/workflows/ci.yml`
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

### ST02: Architecture enforcement

tools/archcheck reads docs/design/architecture/architecture.toml and checks A1 (every path in exactly one context), A2 (a crate's Pinax deps are among its `reads`, and equal them once every declared crate exists: D-004), A3 (imports only through declared `surface` modules, using syn), A4 (no domain crate depends on an adapter). It generates every non-adapter crate's clippy.toml (disallowed-methods/types: std::fs, std::process, std::net, std::env, SystemTime::now, Instant::now, third-party now(), and std::thread::sleep in every one: brain's "no sleeps in tests" rule, the tests crate included), and `scripts/dev check` fails on drift (A5). Planted-crossing fixtures prove each rule: undeclared-read, past-the-public-surface, domain-depends-on-adapter, io-outside-an-adapter, code-outside-every-context, sleep-in-a-test, unused-read-while-building (passes with a note), unused-read-at-parity (fails); and a passing tree.

A2 (D-004): while a context that declares a `crate` has no crate directory yet, a crate's dependencies on Pinax crates are among the crates of its `reads` (nothing more), and each declared read it does not use is printed as a note; once every declared crate exists, they equal its `reads` (nothing more, nothing less) and an unused read fails. Contexts with no `crate` key (tooling, acceptance, docs) never hold the switch back. Fixtures prove both modes: `unused-read-while-building` (a declared crate missing: passes with a note) and `unused-read-at-parity` (every declared crate present: fails).

clippy.toml is generated for each non-adapter context crate and for the tests crate; tooling crates (xtask, tools/*) get none. Bans follow `uses` and name specific paths (std::process::Command, never ExitCode). The tests crate keeps std::fs, std::process and std::env (the harness spawns processes and writes temp dirs) and is banned only std::thread::sleep and the real clock. cli keeps std::env.

The cli's one file-system call moves behind the fs adapter, as the declaration has it (cli `uses` no file system): the real-store guard's symlink-resolving store comparison (`store_key`, brain.py:1134, today `std::fs::canonicalize` in crates/pinax-cli/src/root.rs) becomes `pinax_fs::store::store_key`, in a new pinax-fs crate holding only that; ST03 adds the rest of pinax-fs. tests/tests/store_flag.rs keeps passing unchanged.

scripts/dev builds archcheck with pinax-cli and exports PINAX_ARCHCHECK for tests/tests/archcheck.rs.

Established libraries (D-003): `cargo_metadata` for A2, `globset` for A1, `toml` + serde for the declaration and `syn` for A3. The bans stay clippy `disallowed-*`.

Brain's behaviour (brain.py lines): — (new).

Brain tests to cover: test_fast_suite_rules (no sleeps in tests, as a clippy ban); otherwise new (replaces brain's suite-rule scans with architecture rules).

Also: fixtures: tests/fixtures/archcheck/{passing,undeclared-read,past-the-public-surface,domain-depends-on-adapter,io-outside-an-adapter,code-outside-every-context,sleep-in-a-test,unused-read-while-building,unused-read-at-parity}/**

- **Size**: M
- **Status**: done
- **Depends on**: ST38
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/archcheck.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `docs/design/architecture/architecture.toml`
    - `docs/design/decisions/d-004-reads-arrive-with-their-crates.md` — A2 as a subset rule
    - `Cargo.toml`
    - `scripts/dev`
    - `scripts/check.d/archcheck` — runs archcheck (A1–A5, clippy.toml drift) in `scripts/dev check`
    - `nix/package.nix` — the fileset gains `../tools`
    - `tools/archcheck/Cargo.toml`
    - `tools/archcheck/src/main.rs`
    - `tools/archcheck/src/declaration.rs`
    - `tools/archcheck/src/paths.rs`
    - `tools/archcheck/src/deps.rs`
    - `tools/archcheck/src/surface.rs`
    - `tools/archcheck/src/clippy.rs`
    - `tools/archcheck/src/report.rs`
    - `crates/pinax-fs/Cargo.toml`
    - `crates/pinax-fs/src/lib.rs`
    - `crates/pinax-fs/src/store.rs` — `store_key`, moved from the cli
    - `crates/pinax-cli/Cargo.toml` — pinax-fs
    - `crates/pinax-cli/src/root.rs` — the guard calls `pinax_fs::store::store_key`
    - `crates/pinax-kernel/clippy.toml`
    - `crates/pinax-cli/clippy.toml`
    - `tests/clippy.toml`
    - `tests/src/lib.rs`
    - `tests/tests/archcheck.rs`

### ST03: Store files, typed refusals, version

`pinax version` prints `cli v23, store vN`, `unstamped`, or `unknown (locked)`, and exits 0 only when equal. StoreFiles port with an in-memory store. Disk adapter with ciphertext detection (\0GITCRYPT\0 → Locked). RelPath. RefusalCode and its exit mapping. The in-memory store lives in store.rs behind `testing`. pinax-fs exists from ST02 (holding `store_key`); ST03 adds the disk StoreFiles to it.

Brain's behaviour (brain.py lines): 3345–3420 (worktree read), 3421–3436 (read path), 7433–7466.

Brain tests to cover: test_fast_encryption (locked-read cases), version cases of test_slow_encryption.

- **Size**: M
- **Status**: done
- **Depends on**: ST02
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/version.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/relpath.rs`
    - `crates/pinax-kernel/src/store.rs`
    - `crates/pinax-kernel/src/refusal.rs`
    - `crates/pinax-fs/Cargo.toml`
    - `crates/pinax-fs/src/lib.rs`
    - `crates/pinax-fs/src/store.rs`
    - `crates/pinax-lifecycle/Cargo.toml`
    - `crates/pinax-lifecycle/clippy.toml`
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/version.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-fs, pinax-lifecycle
    - `crates/pinax-cli/src/args.rs` — `version`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/main.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/version.rs`
    - `tests/tests/version.rs`

