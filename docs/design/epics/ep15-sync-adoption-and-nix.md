# EP15: Sync, adopting a brain store, and the Nix module

## When it is done

`pinax sync` keeps a store current and adopts a brain v22 store; the flake's Home Manager module installs Pinax as brain's module did, ready for nixos-config to switch to it.

## Acceptance criteria

- **AC1** `test`: (ST35) plan (fixed/exclude/mkdir/create/replace/remove), dry run, refusals (plain, dirty, skew ahead), apply, normalize, gitkeeps, untrack ignored, staged reindex, log entry, mechanical commit, put-back on failure, stamp last, warm. An unstamped store is not stamped, and says why. A store stamped below v22 is refused (VersionSkew, exit 1), the store unchanged.
- **AC2** `test`: (ST37) `pinax sync` on a store with .brain-version 22 / brain.toml:; Renames brain.toml → pinax.toml and .brain-version → .pinax-version (23, stamped last).; Rewrites .gitattributes (G4 still accepts brain's released blobs in history).; Replaces the manual files and converts generated-region markers.; Reinstalls the hook shims and re-points the filters.; Rebuilds the activity cache into .git/pinax/ (the old .git/brain/ is left alone).; Reports the machine-config moves: ~/.config/brain/local.toml store table and notify state, with exact remedies.; Makes one mechanical commit `pinax sync: adopt brain v22 (v22 → v23)` with the Pinax-Mechanical trailer, passing the gate. `--dry-run` lists all of the above.; Refuses brain stores below v22 ("run brain sync first"), plain stores, and dirty trees.; History stays readable: brain mechanical commits stay mechanical, and brain-gate messages stay generated.
- **AC3** `test`: (ST36) what brain.nix plus agent-harness/default.nix do:; git-crypt with the short-files patch baked into the package together with dstask and Neovim (tool paths compiled in through build env; no source placeholders).; `home.packages` = pinax + the patched git-crypt.; An activation step that runs `pinax hooks --install` and `pinax encrypt --repoint` on every switch when ~/pinax/.git exists, and otherwise prints the init hint.; A systemd user timer (`*:0/15`, Persistent) and a launchd agent (0/15/30/45) running `notify --claim` (rc 3 → exit), then `health --notify`, through notify-send / the macOS notifier.; Claude Code skill + templates and a SessionStart health hook (jq systemMessage + additionalContext; `where --hook --dir --session claude-code:<sid>`).; An Antigravity plugin (plugin.json, skill, hooks.json SessionStart, timeout 15).; Hook wrappers switch on the typed exit statuses (0 ok, 1 tokens, 2 internal error); no guessing from output.; No herdr mod.; `scripts/dev check --nix` runs `nix flake check` (module eval test + hook-script tests + package checks).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST35: Lifecycle III: sync [--dry-run]

`pinax sync [--dry-run]`: plan (fixed/exclude/mkdir/create/replace/remove), dry run, refusals (plain, dirty, skew ahead), apply, normalize, gitkeeps, untrack ignored, staged reindex, log entry, mechanical commit, put-back on failure, stamp last, warm. An unstamped store is not stamped, and says why.

Pinax accepts no store below v22: a Pinax store is v23 from `pinax init`, and ST37 refuses a brain store below v22. So brain's migrations of earlier versions are dead code for Pinax and are not carried over: no `inbox` action (the v21 → v22 inbox, brain.py 13864–13909, its plan entry 13986–13990 and its apply 14039–14040; the dry run never lists it), and no judgment-migration table (`JUDGMENT_MIGRATIONS`, brain.py 13814–13861: v8, v11, v12, v14, v16 and v17, every one below v22). The stamp (brain.py 14099–14105, 14134–14153) keeps the one case left: a store with no stamp is NOT stamped, with brain's reason ("the store has never been stamped — its schema state is unknown"); a stamped store is stamped v23. Pinax is not in use, so nothing it landed is owed such a migration either. So that no store below v22 reaches a sync that has dropped them, `pinax sync` (and its dry run) refuses a store whose `.pinax-version` reads below 22 before it plans anything, the store unchanged: VersionSkew, exit 1, its message naming the store's version and that sync starts at v22, with the remedy ST37 gives a brain store below v22 (bring it to v22 with brain sync first). It is a new refusal of the published language, which the glossary names with `pinax sync` in this story (AGENTS.md rule 7), and a black-box test in tests/tests/sync.rs shows it.

The put-back after a refused mechanical commit is git's, scoped as brain's is (brain.py 14112–14131, `_sync_put_back`): one `git restore --source=HEAD --staged --worktree --pathspec-from-file=- --pathspec-file-nul`, fed the paths `git diff --cached --name-only -z` lists, which are sync's own (the dirty check ran first). Restore's default no-overlay mode deletes from the index and the working tree a path HEAD lacks and removes the folders it empties, so no per-path loop of checkout, `rm --cached`, unlink and rmdir is ported; never `reset --hard`, which would take another session's unstaged edit with it. A test shows a file and the folder sync created for it gone after a refused commit, and an unstaged edit to another page kept. Two of brain's reads become git's machine forms: the dirty check reads `git status --porcelain -z`, parsed once in the git adapter (brain's `ln[3:]` on the quoted form misses a path git quotes, brain.py 14015–14029), and the newly ignored files are untracked by one `git rm -r --cached -q --pathspec-from-file=- --pathspec-file-nul` (brain.py 14075–14078 runs one per file).

Brain's behaviour (brain.py lines): 13763–14156 (minus adoption, minus the pre-v22 migrations above).

Brain tests to cover: test_slow_sync, sync cases of test_slow_encryption / test_slow_config / test_slow_gate_clock.

- **Size**: M
- **Risk**: high: sync rewrites a whole store and commits the result itself, putting it back on failure.
- **Status**: open
- **Depends on**: ST24, ST34, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs && scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax sync`

### ST37: Adopting a brain v22 store with pinax sync

`pinax sync` on a store with .brain-version 22 / brain.toml:
- Renames brain.toml → pinax.toml and .brain-version → .pinax-version (23, stamped last).
- Rewrites .gitattributes (G4 still accepts brain's released blobs in history).
- Replaces the manual files and converts generated-region markers.
- Reinstalls the hook shims and re-points the filters.
- Rebuilds the activity cache into .git/pinax/ (the old .git/brain/ is left alone).
- Reports the machine-config moves: ~/.config/brain/local.toml store table and notify state, with exact remedies.
- Makes one mechanical commit `pinax sync: adopt brain v22 (v22 → v23)` with the Pinax-Mechanical trailer, passing the gate. `--dry-run` lists all of the above.
- Refuses brain stores below v22 ("run brain sync first"), plain stores, and dirty trees.
- History stays readable: brain mechanical commits stay mechanical, and brain-gate messages stay generated.

The harness builds the brain-v22 repository (git, git-crypt, brain-form commits) from the fixture files; a fixture cannot hold a .git directory.

The kernel's message language gains the adopt subject, which the glossary names among the mechanical subjects (AGENTS.md rule 7). A store whose working stamp is still `.brain-version` is read as one, and the workspaces' hook takes such a store as the store enclosing a folder (notes §1.11).

Brain's behaviour (brain.py lines): 13763–14156 (structure of a sync), every renamed constant in the glossary table.

Brain tests to cover: test_slow_sync (migration pattern), test_slow_activity (history with brain messages), test_slow_crypt_gate (released blobs).

Also: fixtures: tests/fixtures/stores/brain-v22/**

- **Size**: M
- **Risk**: high: it rewrites .gitattributes, re-points the git-crypt filters of a person's real, encrypted brain store, and commits.
- **Status**: open
- **Depends on**: ST35, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/adopt.rs && scripts/dev check`
- **Contexts**: Kernel; Store lifecycle (manual and versions); Workspaces; Command line (composition root)
- **Commands**: `pinax sync`, `pinax where`

### ST36: Nix Home Manager module

what brain.nix plus agent-harness/default.nix do:
- git-crypt with the short-files patch baked into the package together with dstask and Neovim (tool paths compiled in through build env; no source placeholders).
- `home.packages` = pinax + the patched git-crypt.
- An activation step that runs `pinax hooks --install` and `pinax encrypt --repoint` on every switch when ~/pinax/.git exists, and otherwise prints the init hint.
- A systemd user timer (`*:0/15`, Persistent) and a launchd agent (0/15/30/45) running `notify --claim` (rc 3 → exit), then `health --notify`, through notify-send / the macOS notifier.
- Claude Code skill + templates and a SessionStart health hook (jq systemMessage + additionalContext; `where --hook --dir --session claude-code:<sid>`).
- An Antigravity plugin (plugin.json, skill, hooks.json SessionStart, timeout 15).
- Hook wrappers switch on the typed exit statuses (0 ok, 1 tokens, 2 internal error); no guessing from output.
- No herdr mod.
- `scripts/dev check --nix` runs `nix flake check` (module eval test + hook-script tests + package checks).

package.nix runs the cli crate's pinax-schemas bin and installs share/pinax/schemas (D-001 §11), and sets the compile-time tool paths ST40, ST22, ST23 and ST25 read. Plugin and hooks JSON are generated with `builtins.toJSON`; the hook-script tests run as flake checks. The flake gains a home-manager input for the module's eval test.

It stays whole though its notifier and its agents' hooks could be used apart: nixos-config switches from brain's module to this one in a single step (the epic's outcome), so no part ships to anyone before the whole, and every part is proven by the one `nix flake check`.

Brain's behaviour (brain.py lines): brain.nix (462 lines), agent-harness/default.nix (brain parts).

Brain tests to cover: brain.nix hookTests and notifyTests.

- **Size**: M
- **Risk**: high: it builds the patched git-crypt every store encrypts with, and runs hooks --install and encrypt --repoint on every switch.
- **Status**: open
- **Depends on**: ST35, ST29, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev check --nix`
- **Contexts**: Build and verification
- **Read**: `flake.nix` — the flake's outputs and checks the module joins; `nix/package.nix` — the package the module
  installs and where the tool paths are baked; `nix/git-crypt.nix` — the patched git-crypt it puts in `home.packages`

