# S3: Git and the encryption state

## When it is done

Pinax runs git through one adapter and tells a store's encryption state (unlocked, locked, plain), with `pinax encrypt --status` and the refusal each state gives.

## Acceptance criteria

- **AC1** `test`: (E06, E40) `pinax encrypt --status [--json]`. Tool resolution (PINAX_GIT/PINAX_GITCRYPT/PINAX_GPG/PINAX_DSTASK > baked path > PATH). RunOutcome Ok/Unavailable/TimedOut. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems. Fixed files and released blob ids. The command-class refusal table, applied by the root to every later command. Revisions port (HEAD/index bytes). Git verbs that record a commit refused under the fixed clock unless the store opts in (E06). Support: git with a fixed identity, gnupg + git-crypt keys.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E06: Processes and git plumbing: exec toolkit, tool resolution, git adapter, Revisions port

RunOutcome Ok/Unavailable/TimedOut. Tool resolution PINAX_GIT/PINAX_GITCRYPT/PINAX_GPG/PINAX_DSTASK > baked path (a compile-time `option_env!` the Nix package sets in E36; unset in dev builds) > PATH. The git adapter, the one place git runs, clears inherited GIT_* variables. Revisions (a path's bytes at HEAD and in the index), in-memory in kernel store.rs. The seam is the crates' public API; tests live under each crate's tests/.

The git adapter refuses every git verb that records a commit (commit, commit-tree, merge, cherry-pick, revert, rebase, pull, am: brain.py's GIT_COMMIT_VERBS, 404–405) with FixedClockCommit while the root says the fixed clock is in force and the store has not opted in (`pinax.fixedClockCommits=true`), as brain refuses in `_run` (580–581), so no later verb can slip past; its tests drive the adapter's API with a commit policy. E16 and E17 refuse at their own verbs too, earlier and with the verb's remedy. RunOutcome::TimedOut cannot be shown black-box, so `run.rs`'s tests live in the exec crate.

Ports (brain.py lines): 513–661.

Brain tests to cover: test_fast_run, test_slow_tools (git).

- **Size**: M
- **Status**: open
- **Depends on**: E03
- **Open decisions**: none
- **Done when**: `scripts/dev test crates/pinax-exec/tests/run.rs && scripts/dev test crates/pinax-git/tests/revisions.rs && scripts/dev test crates/pinax-git/tests/policy.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `docs/design/architecture/glossary.md` — PINAX_GPG in the tool row
    - `crates/pinax-kernel/src/store.rs` — Revisions port and its in-memory implementation
    - `crates/pinax-exec/Cargo.toml`
    - `crates/pinax-exec/src/lib.rs`
    - `crates/pinax-exec/src/run.rs`
    - `crates/pinax-exec/src/tool.rs`
    - `crates/pinax-exec/tests/run.rs`
    - `crates/pinax-git/Cargo.toml`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/cmd.rs`
    - `crates/pinax-git/src/repo.rs`
    - `crates/pinax-git/src/policy.rs` — the commit policy: commit-creating verbs refused under the fixed clock
    - `crates/pinax-git/tests/policy.rs` — the policy through the adapter's API
    - `crates/pinax-git/tests/revisions.rs`

### E40: Crypt state, encrypt --status, the refusal table

`pinax encrypt --status [--json]`. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems; RepoProbe implemented by git. Fixed files and released blob ids. The command-class refusal table, applied by the root to every command. Each verb's class is `Command::class()` in args.rs, beside `Command::name()`, so later verbs change only args.rs. Harness: git with a fixed identity, a GnuPG key, a git-crypt store.

Ports (brain.py lines): 7348–7432, 7467–7604, 13339–13358 (status), 14157–14261, 14297–14343 (minus auto-unlock).

Brain tests to cover: test_fast_encryption (state, remedies), test_fast_remedies, test_slow_tools (git-crypt), test_slow_encryption (status cases).

Edge: about 1,160 lines.

- **Size**: M
- **Status**: open
- **Depends on**: E06
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_status.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-encryption/Cargo.toml`
    - `crates/pinax-encryption/clippy.toml`
    - `crates/pinax-encryption/src/lib.rs`
    - `crates/pinax-encryption/src/ports.rs`
    - `crates/pinax-encryption/src/state.rs`
    - `crates/pinax-encryption/src/fixed.rs`
    - `crates/pinax-encryption/src/refusal.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-encryption
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/repo.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-exec, pinax-git, pinax-encryption
    - `crates/pinax-cli/src/args.rs` — `encrypt --status [--json]`; `Command::class()`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/encrypt.rs`
    - `tests/src/lib.rs`
    - `tests/src/git.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/encrypt_status.rs`
