# S11: Encryption verbs and starting a store

## When it is done

`pinax encrypt` unlocks, locks, re-points and verifies keys; `pinax init` and `clone` make an encrypted store with its manual.

## Acceptance criteria

- **AC1** `test`: (E22, E23) git-crypt is found here, by PINAX_GITCRYPT > baked path > PATH (E40 found git the same way). unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s; every command waits for an unlock in progress), re-smudge (temp file + replace + update-index --refresh), --lock (refused with cachetextconv), --repoint, --key-file. Auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY).
- **AC2** `test`: (E23) gpg colon-listing parsing in one place. Recipient key resolution. `--verify-key` (the key opens the store key).
- **AC3** `test`: (E24, E44) embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit, filters (absolute, required), normalize, stamp, hooks, roll back on failure. `pinax clone URL [DIR] [--key-file F]`.
- **AC4** `test`: (E55) `pinax encrypt --deep`: the gate's deep findings over every ref (P1's blob check over every local ref, refs/stash and refs/notes/* included, its message check over branches and remote-tracking refs, G5), each naming its ref; a locked store or a missing repository is a finding of its own, never a clean check.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E22: Encryption II: git-crypt adapter, unlock, --key-file, auto-unlock

`pinax encrypt --unlock [--key-file F]`: unlock (the adapter holds .git/pinax/unlock.lock for up to 120 s with std File::lock/try_lock; every command waits for an unlock in progress), re-smudge through the git adapter, --key-file, auto-unlock for writers and page readers when a pinentry can ask (GPG_TTY/DISPLAY/WAYLAND_DISPLAY). --lock, --repoint and --deep move to E23; procedures to E44.

The git-crypt adapter's crate begins here; the re-smudge is the git adapter's `update-index --refresh`. The harness gains a passphrase-less GnuPG key and a locked clone.

Ports (brain.py lines): 12918–13019 (re-smudge), 13071–13170 (the unlock lock), 13171–13248 (unlock), 14262–14296 (auto-unlock).

Brain tests to cover: test_fast_encryption (unlock), test_slow_encryption (unlock, re-smudge, --key-file, auto-unlock).

- **Size**: M
- **Risk**: high: it is the Encryption context: the git-crypt adapter, unlock and auto-unlock, holding the unlock lock every command waits on.
- **Status**: open
- **Depends on**: E21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/unlock.rs && scripts/dev test tests/tests/auto_unlock.rs && scripts/dev check`
- **Contexts**: Encryption; git adapter; git-crypt adapter; Command line (composition root)
- **Commands**: `pinax encrypt`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-gitcrypt/Cargo.toml`
    - `crates/pinax-gitcrypt/src/lib.rs`
    - `crates/pinax-gitcrypt/src/cli.rs`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/ports.rs`
    - `crates/pinax-encryption/src/unlock.rs`
    - `crates/pinax-encryption/src/auto_unlock.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/repo.rs` — update-index --refresh for re-smudge
    - `crates/pinax-cli/Cargo.toml` — pinax-gitcrypt
    - `crates/pinax-cli/src/args.rs` — `--unlock`, `--key-file`
    - `crates/pinax-cli/src/root.rs` — waiting on an unlock in progress; auto-unlock by class
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/src/crypt.rs` — a passphrase-less GnuPG key; a locked clone
    - `tests/tests/unlock.rs`
    - `tests/tests/auto_unlock.rs`

### E23: Encryption III: --lock, --repoint, gpg adapter, --verify-key

Three outcomes, bundled as modes of the `encrypt` command over the encryption state: `--lock`, `--repoint` and `--verify-key` (with the gpg adapter). The reviewers judge each, and a revert takes them whole. `--deep` is E55: it changes the gate's logic and ships alone.

--lock (refused with diff.cachetextconv), --repoint (filters absolute, required=true), gpg colon listings parsed in one place, recipient resolution, --verify-key. gpg is found here, by PINAX_GPG > baked path > PATH; PINAX_GPG is new in pinax (brain runs the gpg on PATH) and joins the glossary's tool row.

The gpg colon parser is our own (no maintained crate; gpgme binds C), with a comment saying why (D-003).

Ports (brain.py lines): 12790–12807, 13020–13070 (key sample, recipient key), 13289–13338 (lock, verify-key, repoint).

Brain tests to cover: test_fast_encryption (key resolution), test_slow_encryption (lock, repoint, verify-key).

- **Size**: M
- **Risk**: high: it locks and re-points a store's encryption and parses gpg's keys, where a wrong step leaves a store unreadable or encrypting to the wrong key.
- **Status**: open
- **Depends on**: E22
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt.rs && scripts/dev test tests/tests/verify_key.rs && scripts/dev check`
- **Contexts**: Encryption; git-crypt adapter; gpg adapter; Command line (composition root)
- **Commands**: `pinax encrypt`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-gpg/Cargo.toml`
    - `crates/pinax-gpg/src/lib.rs`
    - `crates/pinax-gpg/src/colons.rs`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/ports.rs`
    - `crates/pinax-encryption/src/lock.rs`
    - `crates/pinax-encryption/src/repoint.rs`
    - `crates/pinax-encryption/src/filters.rs`
    - `crates/pinax-encryption/src/keys.rs`
    - `crates/pinax-gitcrypt/src/cli.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-gpg
    - `crates/pinax-cli/src/args.rs` — `--lock`, `--repoint`, `--verify-key`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/tests/encrypt.rs`
    - `tests/tests/verify_key.rs`

### E55: Encryption IV: encrypt --deep, the gate's deep findings over history

`pinax encrypt --deep` shows the gate's deep findings, the one verb that does: P1's blob check over every local ref (refs/stash and refs/notes/* included), its message check over branches and remote-tracking refs, plus G5, each finding naming the ref it came from; a locked store or a missing repository is a finding of its own, never a clean check. The gate reads history through a port the git adapter implements here.

Ports (brain.py lines): 3084–3106 (deep findings), 13249–13258 (deep).

Brain tests to cover: test_slow_encryption (deep).

- **Size**: S
- **Risk**: high: it is the one check that says whether plaintext ever reached history, so a false clean hides a leak.
- **Status**: open
- **Depends on**: E22, E18
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_deep.rs && scripts/dev check`
- **Contexts**: Gate; git adapter; Command line (composition root)
- **Commands**: `pinax encrypt`
- **Files**:
    - `crates/pinax-gate/src/lib.rs`
    - `crates/pinax-gate/src/ports.rs` — reading history
    - `crates/pinax-gate/src/deep.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/objects.rs` — history over every ref
    - `crates/pinax-cli/src/args.rs` — `--deep`
    - `crates/pinax-cli/src/root.rs` — the history wiring
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/tests/encrypt_deep.rs`

### E24: Lifecycle II: the manual and init

embedded templates with generated tables (fields, statuses, config keys, verbs; contributors register ManualTable). `pinax init [DIR] [--gpg-key K|--no-gpg]`: templates minus examples, git init -b main, git-crypt init, add-gpg-user --no-commit, filters (absolute, required), normalize, stamp, hooks, roll back on failure. (`pinax clone` is E44.)

Config's registry implements ManualTable for the config keys; lifecycle builds the field and status tables itself from pages' schema (it reads kernel::manual_table and pages::schema), and the root only registers the contributors. The templates are embedded with `include_dir` (or `include_str!`) (D-003). The new store's pinax.toml is `config::scaffold::text()` (E05), the text `config --defaults` prints, never a template kept beside it. The Encryption context's GitCrypt port gains init and add-gpg-user, and the harness gains an initialised store.

Ports (brain.py lines): 12732–12898, 13785–13830 (manual constants), templates/.

Brain tests to cover: test_fast_manual, test_fast_docs (manual part), test_fast_placeholders, init cases of test_slow_encryption and test_slow_hooks.

Also: docs: crates/pinax-lifecycle/templates/**

- **Size**: M
- **Risk**: high: init sets up a new store's encryption (git-crypt init, the gpg user, the filters) and its hooks, so a wrong setup leaves a store that commits plaintext.
- **Status**: open
- **Depends on**: E23, E21
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/init.rs && scripts/dev test tests/tests/manual.rs && scripts/dev check`
- **Contexts**: Kernel; Encryption; Configuration; Store lifecycle (manual and versions); git adapter; git-crypt adapter; Command line (composition root)
- **Commands**: `pinax init`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — include_dir
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/manual_table.rs`
    - `crates/pinax-config/src/registry.rs` — config-keys ManualTable
    - `crates/pinax-lifecycle/Cargo.toml` — pinax-config, pinax-pages, pinax-encryption, pinax-commits, include_dir
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/ports.rs`
    - `crates/pinax-lifecycle/src/manual.rs`
    - `crates/pinax-lifecycle/src/init.rs`
    - `crates/pinax-lifecycle/templates/**` — store manual (docs); no pinax.toml template
    - `crates/pinax-encryption/src/ports.rs` — GitCrypt init and add-gpg-user
    - `crates/pinax-gitcrypt/src/cli.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-lifecycle (RepoSetup)
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/setup.rs`
    - `crates/pinax-cli/src/args.rs` — `init [DIR] [--gpg-key K|--no-gpg]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/init.rs`
    - `tests/src/store.rs` — an initialised store
    - `tests/tests/init.rs`
    - `tests/tests/manual.rs`

### E44: Lifecycle III: clone and the shipped procedures

`pinax clone URL [DIR] [--key-file F]`. The procedures the shipped manual describes (encryption.md's conflict procedure), run against the templates E24 ships.

Ports (brain.py lines): 12899–12917.

Brain tests to cover: clone cases of test_slow_encryption and test_slow_hooks, test_slow_procedures.

- **Size**: S
- **Risk**: medium: clone brings a store to a new machine through E22's unlock and E24's setup, changing neither, but a wrong step leaves the clone locked or without hooks; the table rates its git adapter change (`setup.rs`) high, and medium is the call because clone runs E24's setup rather than defining it.
- **Status**: open
- **Depends on**: E24
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/clone.rs && scripts/dev test tests/tests/procedures.rs && scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax clone`
- **Files**:
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/clone.rs`
    - `crates/pinax-lifecycle/src/ports.rs`
    - `crates/pinax-git/src/setup.rs`
    - `crates/pinax-cli/src/args.rs` — `clone URL [DIR] [--key-file F]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/clone.rs`
    - `tests/tests/clone.rs`
    - `tests/tests/procedures.rs`
