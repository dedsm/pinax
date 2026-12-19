# S9: The commit gate, commits and hooks

## When it is done

Every commit goes through the gate on the staged tree, `pinax commit` commits exactly its paths with a generated message, the encryption and push rules hold, and the hooks reindex, check, push and rebase as brain's do.

## Acceptance criteria

- **AC1** `test`: (E16) `pinax check --staged` refuses under the fixed clock. It refuses a store stamped newer than the binary, and a change that would leave a stamped store with no stamp it can read; the version note comes from the staged stamp. Pages are read from the index, decrypted through textconv, failing closed. The index is the one git commits: in a commit hook on the store, `git commit -a` and `git commit <paths>` name it in GIT_INDEX_FILE (`index.lock`, a temporary index), which the git adapter, clearing a caller's repository variables since E40, keeps for the staged reads when the hook's repository is the store's own; a hook test whose bad page is staged only by `-a` shows it. Config comes from the index. State lint and unknown-field errors judge added lines only (`diff --cached -U0 --textconv` in chunks of 200 paths; "Binary files" fails closed; quoted paths). Staged link universe. raw/ immutability. The snapshot is computed once per run. The working-tree check's output and exit status are unchanged. Under --staged a near-miss milestone line the commit adds is an error, and one already committed a warning.
- **AC2** `test`: (E17) `pinax commit -m MSG [--log E] [paths] [--paths-from-stdin]`. Stages only own paths and refuses foreign staged paths. Refuses on version skew with E16's verdict, as brain does (brain.py 12316). Stage text via hash-object --path (plaintext refused for encrypted paths). --log is applied to both the staged and the working log. NothingToCommit check (`diff --cached --quiet --no-textconv`). Staged reindex of generated files. `reindex --staged`. Kernel message enum (pinax and brain forms; mechanical trailer). FixedClockCommit refusal.
- **AC3** `test`: (E18) G2–G7 in check --staged. G6 via --commit-msg. P1 via --pre-push. Gate mark `pinax-gate:`. Released fixed blob ids, brain's included.
- **AC4** `test`: (E21) `pinax hooks --install|--check` (shim text, core.hooksPath problems, brain shims replaced). `pinax hook pre-commit` (silent staged reindex, then check --staged), `commit-msg`, `pre-push`, `post-commit` (push per PINAX_AUTOPUSH / PINAX_HOOK_PUSH=defer; on rejection pull --rebase; abort on conflict; warm per hooks.warm). PINAX_DIR from show-toplevel. Remote port: push, rebase, abort.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E16: Gate II: staged tree and check --staged

`pinax check --staged` refuses under the fixed clock. Pages are read from the index, decrypted through textconv, failing closed. Config comes from the index. State lint and unknown-field errors judge added lines only (`diff --cached -U0 --textconv` in chunks of 200 paths; "Binary files" fails closed; quoted paths). Staged link universe. raw/ immutability. The snapshot is computed once per run.

Skew and stamp-drop errors arrive here, in the staged gate where brain raises them (brain.py 3166–3172): a store stamped newer than the binary, and a change that would leave a stamped store with no stamp it can read, comparing HEAD's, the index's and the working stamp (3393–3407); and the version note (E53) from the staged stamp. Lifecycle owns the verdicts and their remedies; the root wraps each as a finding.

The added-lines filter on the state lint and the unknown-field errors arrives here, with the staged tree that has added lines (E09 no longer opens it ahead of this epic).

It stays whole though it changes the logic of Gate, Pages and Lifecycle, and Links' blanking with the declaration's reads for the refactor: each part is a rule of the staged check that nothing shows without it, and Gate is the one context of AGENTS.md rule 8 it changes.

It declares one refactor the staged rules need, from the architecture review of E10's map change (D-008), recorded in D-009. What must not change: the working-tree check's output and exit status, which `tests/tests/check.rs`, `state_lint.rs`, `milestones.rs`, `horizon.rs` and `parent_cycles.rs` pin and which pass unchanged.

- **One value for a page's texts.** The staged check judges a page's added lines in the same blanked forms the working-tree check reads. Today the Gate picks which blanked form each page rule gets (the cause of E10's 2edd885); the rules take a page's texts as one value instead, built in one place, and the Gate passes that value in both trees. Pages holds the value; Links' blanking module builds it, read-only, and the declaration gains the Gate's read of that module (the loop's table regenerated with it). D-009 records the value, who builds it and the Gate weighing milestones; D-008 is amended where it says the Gate weighs, and its status points at D-009.
- **The Gate weighs milestones.** Milestones hands back its values, as the state lint hands back readings, and the Gate makes them findings: warnings in the working tree; under `--staged`, an error for a milestone line the commit adds and a warning for one it does not (brain.py 3229–3244).

The FixedClockCommit refusal (unless `pinax.fixedClockCommits=true`) for check --staged, at the verb, before the git adapter's own refusal (E17) is reached; the glossary's test seam names the verbs the fixed clock refuses, and the harness gains a store that opts in to fixed-clock commits. Paths come from git's `-z` output (`diff --cached -z`) instead of a port of `_git_unquote` (D-003).

Ports (brain.py lines): 1161–1357, 2163–2267, 3109–3342 (staged branches), 3437–3454.

Brain tests to cover: test_fast_gate, test_slow_crypt_gate (non-crypt rules), test_slow_day's test_the_horizon_and_milestone_rules_on_the_staged_tree (an added near-miss milestone an error, one already committed a warning), test_slow_gate_clock (refusal), test_slow_commit's VersionSkew (the note from the staged stamp, a newer store refused, the hook blocking a commit, a garbled or deleted stamp), test_fast_commit_msg's Skew, test_slow_config (staged config).

- **Size**: M: the staged rules of one gate over one snapshot, with the refactor they need on the rules they share with the working tree (one Links module and the reads that follow it), near the top of M; split, the refactor could not be proven red and the staged rules would wire the old seam first.
- **Risk**: high: the staged check is the commit gate itself (AGENTS.md rule 8), reading decrypted pages through textconv and failing closed.
- **Status**: open
- **Depends on**: E56, E10, E53
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/check_staged.rs && scripts/dev check`
- **Contexts**: Pages; Links; Gate; Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax check`
- **Files**:
    - `Cargo.lock`
    - `docs/design/architecture/glossary.md` — the test seam names the verbs the fixed clock refuses
    - `crates/pinax-gate/src/lib.rs`
    - `crates/pinax-gate/src/ports.rs`
    - `crates/pinax-gate/src/staged.rs`
    - `crates/pinax-gate/src/raw_rule.rs`
    - `crates/pinax-pages/src/validate.rs` — unknown-field errors judged on added lines only
    - `crates/pinax-pages/src/statelint.rs` — state lint judged on added lines only; readings take the page's texts
    - `crates/pinax-git/Cargo.toml` — pinax-gate (git implements StagedTree)
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/snapshot.rs`
    - `crates/pinax-git/src/staged.rs`
    - `crates/pinax-git/src/diff.rs`
    - `crates/pinax-cli/src/args.rs` — `check --staged`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/check.rs`
    - `tests/src/git.rs` — a store that opts in to fixed-clock commits
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/skew.rs` — skew and stamp-drop verdicts
    - `tests/tests/check_staged.rs`
    - `crates/pinax-gate/src/worktree.rs` — one value of texts; weighs milestones
    - `crates/pinax-pages/src/page.rs` — a page's texts, one value
    - `crates/pinax-pages/src/milestones.rs` — takes the page's texts, hands back values the Gate weighs
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/authored.rs` — the blanking and the builder of a page's texts, read-only
    - `crates/pinax-links/src/region.rs`
    - `docs/design/architecture/architecture.toml` — the Gate's read of the module that builds a page's texts
    - `.claude/skills/pinax/loop/declaration.json`
    - `docs/design/decisions/d-009-a-page-s-texts-as-one-value.md` — the value, who builds it, the Gate weighing milestones; D-008 amended where it says the Gate weighs
    - `docs/design/decisions/d-008-the-gate-reads-the-page-state-rules.md` — its status points at D-009

### E17: Commits I: write-set, staging, message language, commit, reindex --staged

`pinax commit -m MSG [--log E] [paths] [--paths-from-stdin]`. Stages only own paths and refuses foreign staged paths. Refuses on version skew with E16's verdict, as brain does (brain.py 12316). Stage text via hash-object --path (plaintext refused for encrypted paths). --log is applied to both the staged and the working log. NothingToCommit check (`diff --cached --quiet --no-textconv`). Staged reindex of generated files. `reindex --staged`. Kernel message enum (pinax and brain forms; mechanical trailer). FixedClockCommit refusal.

The Commits context's crate begins here, and the kernel's message enum, begun by E56 with the rotate-log subject, is completed. The harness's opted-in store (E16) gains staged foreign paths.

The git adapter gets its first commit-recording verb here, and with it refuses every such verb (commit, commit-tree, merge, cherry-pick, revert, rebase, pull, am: brain.py's GIT_COMMIT_VERBS, 404–405) with FixedClockCommit while the root says the fixed clock is in force and the store has not opted in (`pinax.fixedClockCommits=true`), as brain refuses in `_run` (580–581), so no later verb can slip past. `pinax commit` refuses earlier, at the verb, so the adapter's refusal cannot be shown through the binary: pinax-git's own tests cover it, written with the code.

Ports (brain.py lines): 12069–12416, 3598–3633 (--staged).

Brain tests to cover: test_slow_commit, test_fast_commit_msg, test_fast_paths, test_slow_gate_clock (commit refusal), test_fast_clock (commit refusal), test_slow_commit's VersionSkew (commit refuses).

- **Size**: M
- **Risk**: high: it is the Commits context: the write set, staging, refusing plaintext for an encrypted path, and the fixed-clock refusal of every commit verb.
- **Status**: open
- **Depends on**: E16
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/commit.rs && scripts/dev test tests/tests/commit_messages.rs && scripts/dev check`
- **Contexts**: Kernel; Commits; git adapter; Command line (composition root)
- **Commands**: `pinax commit`, `pinax reindex`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/message.rs` — completes the message enum begun in E56
    - `crates/pinax-commits/Cargo.toml`
    - `crates/pinax-commits/clippy.toml`
    - `crates/pinax-commits/src/lib.rs`
    - `crates/pinax-commits/src/ports.rs`
    - `crates/pinax-commits/src/writeset.rs`
    - `crates/pinax-commits/src/commit.rs`
    - `crates/pinax-commits/src/reindex_staged.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-commits (git implements Index)
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/index.rs`
    - `crates/pinax-git/src/policy.rs` — commit-recording verbs refused under the fixed clock, with its tests
    - `crates/pinax-cli/Cargo.toml` — pinax-commits
    - `crates/pinax-cli/src/args.rs` — `commit -m MSG [--log E] [paths] [--paths-from-stdin]`, `reindex --staged`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/commit.rs`
    - `crates/pinax-cli/src/cmd/reindex.rs`
    - `tests/src/git.rs` — the opted-in store from E16, with staged foreign paths
    - `tests/tests/commit.rs`
    - `tests/tests/commit_messages.rs`

### E18: Gate III: encryption and push rules, check --commit-msg, check --pre-push

G2–G7 in check --staged. G6 via --commit-msg. P1 via --pre-push. Gate mark `pinax-gate:`. Released fixed blob ids, brain's included.

The flags are `check --commit-msg F` and `check --pre-push`; P1 reads the pushed range through the Gate's PushRange port, which the root wires to the git adapter.

The deep findings over history arrive with `pinax encrypt --deep`, the one verb that shows them (E55).

Ports (brain.py lines): 2725–3106.

Brain tests to cover: test_slow_crypt_gate, test_fast_encryption (rules), test_fast_gate (G7), gate cases of test_slow_encryption.

- **Size**: M
- **Risk**: high: the gate's encryption and push rules decide whether plaintext can reach a commit or leave by a push.
- **Status**: open
- **Depends on**: E17
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encryption_rules.rs && scripts/dev test tests/tests/push_rules.rs && scripts/dev check`
- **Contexts**: Gate; git adapter; Command line (composition root)
- **Commands**: `pinax check`
- **Files**:
    - `crates/pinax-gate/src/lib.rs`
    - `crates/pinax-gate/src/ports.rs` — PushRange
    - `crates/pinax-gate/src/crypt_rules.rs`
    - `crates/pinax-gate/src/message_rules.rs`
    - `crates/pinax-gate/src/push.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/objects.rs`
    - `crates/pinax-cli/src/args.rs` — `--commit-msg F`, `--pre-push`
    - `crates/pinax-cli/src/root.rs` — PushRange wiring
    - `crates/pinax-cli/src/cmd/check.rs`
    - `tests/src/crypt.rs`
    - `tests/tests/encryption_rules.rs`
    - `tests/tests/push_rules.rs`

### E21: Commits II: hooks and the push after a commit

`pinax hooks --install|--check` (shim text, core.hooksPath problems, brain shims replaced). `pinax hook pre-commit` (silent staged reindex, then check --staged), `commit-msg`, `pre-push`, `post-commit` (push per PINAX_AUTOPUSH / PINAX_HOOK_PUSH=defer; on rejection pull --rebase; abort on conflict; warm per hooks.warm). PINAX_DIR from show-toplevel. Remote port: push, rebase, abort.

The hooks check joins the crypt state here (brain's `_crypt_state(hooks=True)`): E40's state carries `hooks` and the `pinax hooks --install first, then …` remedy, judged true until this epic, whose root passes the hooks' problems through `CryptState::with_hooks`. A locked store without its hooks then says hooks first, in `encrypt --status` and in every refusal (brain's "a hookless clone says hooks first"): `tests/tests/encrypt_status.rs`'s locked-clone expectations change with it.

The harness gains a bare remote for the push, rebase and conflict cases.

The remote's state (fetch with PINAX_FETCH_TIMEOUT (BatchMode ssh), ahead/behind, fetched_at) is read only by the briefing, so it arrives with `pinax health` (E27), as methods of the Remote port this epic opens.

Ports (brain.py lines): 12417–12731.

Brain tests to cover: test_fast_hooks, test_slow_hooks.

- **Size**: M
- **Risk**: high: it installs the hooks that make the gate run on every commit and push, and pushes and rebases a person's store by itself.
- **Status**: open
- **Depends on**: E18, E20
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/hooks.rs && scripts/dev test tests/tests/hook_post_commit.rs && scripts/dev check`
- **Contexts**: Commits; git adapter; Command line (composition root)
- **Commands**: `pinax hooks`, `pinax hook`, `pinax encrypt`
- **Files**:
    - `crates/pinax-commits/src/lib.rs`
    - `crates/pinax-commits/src/ports.rs`
    - `crates/pinax-commits/src/hooks.rs`
    - `crates/pinax-commits/src/post_commit.rs`
    - `crates/pinax-commits/src/remote.rs` — push, rebase on rejection, abort on conflict
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/hooks_dir.rs`
    - `crates/pinax-git/src/remote.rs`
    - `crates/pinax-cli/src/args.rs` — `hooks`, `hook NAME`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/hooks.rs`
    - `crates/pinax-cli/src/cmd/hook.rs`
    - `crates/pinax-cli/src/cmd/mod.rs` — the crypt state's hooks check
    - `tests/tests/encrypt_status.rs` — a hookless locked store says hooks first
    - `tests/src/git.rs` — a bare remote for push, rebase and conflict cases
    - `tests/tests/hooks.rs`
    - `tests/tests/hook_post_commit.rs`
