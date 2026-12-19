# EP3: Git and the encryption state

## When it is done

Pinax tells a store's encryption state (unlocked, locked, plain), with `pinax encrypt --status` and the refusal each state gives.

## Acceptance criteria

- **AC1** `test`: (ST40) `pinax encrypt --status [--json]`: the state Off/Plain/Locked/Unlocked with its remedy and the filter problems, the fixed files and released blob ids, through git found by PINAX_GIT > baked path > PATH, and the remedy when that git does not run. The command-class refusal table, applied by the root to every later command. Support: git with a fixed identity, gnupg + git-crypt keys.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST40: The encryption state: encrypt --status, the refusal table, and the git and process plumbing it runs on

`pinax encrypt --status [--json]`. CryptState Off/Plain/Locked/Unlocked with remedies and filter problems (git-crypt's filter as git config names it, never run). Fixed files and released blob ids. The command-class refusal table, applied by the root to every command; each command states its class once, beside its name, so a later verb joins the table by stating its own. Harness: git with a fixed identity, a GnuPG key, a git-crypt store.

The plumbing arrives with this first command that needs it: running a process (RunOutcome Ok/Unavailable/TimedOut), finding a tool (its PINAX_* variable > a baked path the Nix package sets in ST36, unset in dev builds, > PATH; git's here, git-crypt's in ST22, gpg's in ST23, dstask's in ST25, each with the first verb that runs it), the git adapter (the one place git runs, clearing inherited GIT_* variables), and reading a path's bytes at HEAD and in the index, as status reads HEAD's `.gitattributes`. A git that PINAX_GIT points at and that does not run gives its remedy, black-box. A process that times out cannot be shown through the binary: the exec crate's own tests cover it, written with the code. The git adapter's refusal of commit-recording verbs under the fixed clock arrives with the first verb that commits (ST17).

Brain's behaviour (brain.py lines): 513–661 (processes, tools), 7348–7432, 7467–7604, 13339–13358 (status), 14157–14261, 14297–14343 (minus auto-unlock).

Brain tests to cover: test_fast_run, test_slow_tools (git, git-crypt), test_fast_encryption (state, remedies), test_fast_remedies, test_slow_encryption (status cases).

- **Size**: M
- **Status**: done
- **Depends on**: ST03, ST49 (the loop it is built with)
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_status.rs && scripts/dev check`
- **Files**:
    - `Cargo.toml` — shlex, wait-timeout, sha1_smol
    - `Cargo.lock`
    - `crates/pinax-kernel/Cargo.toml`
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
    - `crates/pinax-cli/src/cmd/config.rs` — its tests hold the new Context fields
    - `docs/design/architecture/glossary.md` — encrypt --status, the refusal table, PINAX_GIT, the fixed .gitattributes
    - `docs/design/epics/ep09-commit-gate.md` — ST21 joins the hooks check to the crypt state; ST16 honours a hook's index
    - `crates/pinax-fs/src/store.rs` — StoreFiles::read_prefix on disk: the ciphertext sign reads ten bytes
    - `tests/src/lib.rs`
    - `tests/src/git.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/encrypt_status.rs`
