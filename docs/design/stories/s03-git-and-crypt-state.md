# S3: Git and the encryption state

## When it is done

Pinax tells a store's encryption state (unlocked, locked, plain), with `pinax encrypt --status` and the refusal each state gives.

## Acceptance criteria

- **AC1** `test`: (E40) `pinax encrypt --status [--json]`: the state Off/Plain/Locked/Unlocked with its remedy and the filter problems, the fixed files and released blob ids, through git and git-crypt found by PINAX_GIT/PINAX_GITCRYPT/PINAX_GPG/PINAX_DSTASK > baked path > PATH, a missing tool's remedy. The command-class refusal table, applied by the root to every later command. Support: git with a fixed identity, gnupg + git-crypt keys.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E40: The encryption state: encrypt --status, the refusal table, and the git and process plumbing it runs on

`pinax encrypt --status [--json]`. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems; RepoProbe implemented by git. Fixed files and released blob ids. The command-class refusal table, applied by the root to every command. Each verb's class is `Command::class()` in args.rs, beside `Command::name()`, so later verbs change only args.rs. Harness: git with a fixed identity, a GnuPG key, a git-crypt store.

The plumbing arrives with this first command that needs it: running a process (RunOutcome Ok/Unavailable/TimedOut), tool resolution (PINAX_GIT/PINAX_GITCRYPT/PINAX_GPG/PINAX_DSTASK > baked path, a compile-time `option_env!` the Nix package sets in E36 and unset in dev builds, > PATH), the git adapter (the one place git runs, clearing inherited GIT_* variables), and Revisions (a path's bytes at HEAD and in the index, as status reads HEAD's `.gitattributes`), in-memory in kernel store.rs. A tool PINAX_GIT or PINAX_GITCRYPT points at that does not run gives its remedy, black-box. A process that times out cannot be shown through the binary: the exec crate's own tests cover it, written with the code. The git adapter's refusal of commit-recording verbs under the fixed clock arrives with the first verb that commits (E17).

Ports (brain.py lines): 513–661 (processes, tools), 7348–7432, 7467–7604, 13339–13358 (status), 14157–14261, 14297–14343 (minus auto-unlock).

Brain tests to cover: test_fast_run, test_slow_tools (git, git-crypt), test_fast_encryption (state, remedies), test_fast_remedies, test_slow_encryption (status cases).

- **Size**: M
- **Status**: open
- **Depends on**: E03
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_status.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `docs/design/architecture/glossary.md` — PINAX_GPG in the tool row
    - `crates/pinax-kernel/src/store.rs` — Revisions port and its in-memory implementation
    - `crates/pinax-exec/Cargo.toml`
    - `crates/pinax-exec/src/lib.rs`
    - `crates/pinax-exec/src/run.rs` — with the tests a timeout needs
    - `crates/pinax-exec/src/tool.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-encryption
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/cmd.rs`
    - `crates/pinax-git/src/repo.rs`
    - `crates/pinax-encryption/Cargo.toml`
    - `crates/pinax-encryption/clippy.toml`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/ports.rs`
    - `crates/pinax-encryption/src/state.rs`
    - `crates/pinax-encryption/src/fixed.rs`
    - `crates/pinax-encryption/src/refusal.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-exec, pinax-git, pinax-encryption
    - `crates/pinax-cli/src/args.rs` — `encrypt --status [--json]`; `Command::class()`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/src/lib.rs`
    - `tests/src/git.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/encrypt_status.rs`
