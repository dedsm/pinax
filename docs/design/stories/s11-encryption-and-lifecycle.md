# S11: Encryption verbs and starting a store

## When it is done

`pinax encrypt` unlocks, locks, re-points and verifies keys; `pinax init` and `clone` make an encrypted store with its manual.

## Acceptance criteria

- **AC1** `test`: (E22) unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s; every command waits for an unlock in progress), re-smudge (temp file + replace + update-index --refresh), --lock (refused with cachetextconv), --repoint, --deep (gate deep findings), --key-file. Auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY).
- **AC2** `test`: (E23) gpg colon-listing parsing in one place. Recipient key resolution. `--verify-key` (the key opens the store key).
- **AC3** `test`: (E24) embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit, filters (absolute, required), normalize, stamp, hooks, roll back on failure. `pinax clone URL [DIR] [--key-file F]`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E22: Encryption II: git-crypt adapter, encrypt --unlock|--lock|--repoint|--deep, auto-unlock

unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s; every command waits for an unlock in progress), re-smudge (temp file + replace + update-index --refresh), --lock (refused with cachetextconv), --repoint, --deep (gate deep findings), --key-file. Auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY).

Ports (brain.py lines): 12918–13170, 13171–13358, 14262–14296.

Brain tests to cover: test_slow_encryption, test_fast_encryption (unlock), test_slow_procedures (conflict procedure from the shipped encryption.md).

- **Size**: M
- **Status**: open
- **Depends on**: E21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt.rs && scripts/dev test tests/tests/auto_unlock.rs && scripts/dev test tests/tests/procedures.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-gitcrypt/Cargo.toml`
    - `crates/pinax-gitcrypt/src/lib.rs`
    - `crates/pinax-gitcrypt/src/cli.rs`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/ports.rs`
    - `crates/pinax-encryption/src/unlock.rs`
    - `crates/pinax-encryption/src/lock.rs`
    - `crates/pinax-encryption/src/repoint.rs`
    - `crates/pinax-encryption/src/filters.rs`
    - `crates/pinax-encryption/src/auto_unlock.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/classes.rs`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/encrypt.rs`
    - `tests/tests/auto_unlock.rs`
    - `tests/tests/procedures.rs`

### E23: Encryption III: gpg adapter, encrypt --verify-key

gpg colon-listing parsing in one place. Recipient key resolution. `--verify-key` (the key opens the store key).

Ports (brain.py lines): 12790–12807, recipient/verify parts of 12918–13170.

Brain tests to cover: test_fast_encryption (key resolution), verify-key cases of test_slow_encryption.

- **Size**: M
- **Status**: open
- **Depends on**: E22
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/verify_key.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-gpg/Cargo.toml`
    - `crates/pinax-gpg/src/lib.rs`
    - `crates/pinax-gpg/src/colons.rs`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/keys.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/tests/verify_key.rs`

### E24: Lifecycle II: manual and templates, init, clone

embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit, filters (absolute, required), normalize, stamp, hooks, roll back on failure. `pinax clone URL [DIR] [--key-file F]`.

Ports (brain.py lines): 12732–12917, 13785–13830 (manual constants), templates/.

Brain tests to cover: test_fast_manual, test_fast_docs (manual part), test_fast_placeholders, init/clone cases of test_slow_encryption and test_slow_hooks.

Also: docs: crates/pinax-lifecycle/templates/**

- **Size**: M
- **Status**: open
- **Depends on**: E23, E21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/init.rs && scripts/dev test tests/tests/clone.rs && scripts/dev test tests/tests/manual.rs && scripts/dev check`
- **Files**:
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/manual_table.rs`
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/ports.rs`
    - `crates/pinax-lifecycle/src/manual.rs`
    - `crates/pinax-lifecycle/src/init.rs`
    - `crates/pinax-lifecycle/src/clone.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/setup.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/init.rs`
    - `crates/pinax-cli/src/cmd/clone.rs`
    - `tests/tests/init.rs`
    - `tests/tests/clone.rs`
    - `tests/tests/manual.rs`

