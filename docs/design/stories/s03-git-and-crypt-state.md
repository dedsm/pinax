# S3: Git and the encryption state

## When it is done

Pinax runs git through one adapter and tells a store's encryption state (unlocked, locked, plain), with `pinax encrypt --status` and the refusal each state gives.

## Acceptance criteria

- **AC1** `test`: (E06) `pinax encrypt --status [--json]`. Tool resolution (PINAX_GIT/PINAX_GITCRYPT/PINAX_DSTASK > baked path > PATH). RunOutcome Ok/Unavailable/TimedOut. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems. Fixed files and released blob ids. The command-class refusal table, applied by the root to every later command. Commit verbs refused under the fixed clock unless the store opts in. Revisions port (HEAD/index bytes). Support: git with a fixed identity, gnupg + git-crypt keys.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E06: Processes, git plumbing, crypt state, encrypt --status, refusal table

`pinax encrypt --status [--json]`. Tool resolution (PINAX_GIT/PINAX_GITCRYPT/PINAX_DSTASK > baked path > PATH). RunOutcome Ok/Unavailable/TimedOut. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems. Fixed files and released blob ids. The command-class refusal table, applied by the root to every later command. Commit verbs refused under the fixed clock unless the store opts in. Revisions port (HEAD/index bytes). Support: git with a fixed identity, gnupg + git-crypt keys.

Ports (brain.py lines): 513–661, 7348–7432, 7467–7604, 13339–13358 (status), 14157–14261, 14297–14343 (minus auto-unlock).

Brain tests to cover: test_fast_run, test_fast_encryption (state, remedies), test_fast_remedies, test_slow_tools (git, git-crypt), test_slow_encryption (status cases).

- **Size**: M
- **Status**: open
- **Depends on**: E03
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/run.rs && scripts/dev test tests/tests/encrypt_status.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-exec/Cargo.toml`
    - `crates/pinax-exec/src/lib.rs`
    - `crates/pinax-exec/src/run.rs`
    - `crates/pinax-exec/src/tool.rs`
    - `crates/pinax-git/Cargo.toml`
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
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/classes.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/src/lib.rs`
    - `tests/src/git.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/run.rs`
    - `tests/tests/encrypt_status.rs`

