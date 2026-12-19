# S15: Sync, adopting a brain store, and the Nix module

## When it is done

`pinax sync` keeps a store current and adopts a brain v22 store; the flake's Home Manager module installs Pinax as brain's module did, ready for nixos-config to switch to it.

## Acceptance criteria

- **AC1** `test`: (E35) plan (fixed/exclude/mkdir/create/replace/remove), dry run, refusals (plain, dirty, skew ahead), apply, normalize, gitkeeps, untrack ignored, staged reindex, log entry, mechanical commit, put-back on failure, stamp last, warm. Judgment migrations reported, not applied.
- **AC2** `test`: (E37) `pinax sync` on a store with .brain-version 22 / brain.toml:; Renames brain.toml → pinax.toml and .brain-version → .pinax-version (23, stamped last).; Rewrites .gitattributes (G4 still accepts brain's released blobs in history).; Replaces the manual files and converts generated-region markers.; Reinstalls the hook shims and re-points the filters.; Rebuilds the activity cache into .git/pinax/ (the old .git/brain/ is left alone).; Reports the machine-config moves: ~/.config/brain/local.toml store table and notify state, with exact remedies.; Makes one mechanical commit `pinax sync: adopt brain v22 (v22 → v23)` with the Pinax-Mechanical trailer, passing the gate. `--dry-run` lists all of the above.; Refuses brain stores below v22 ("run brain sync first"), plain stores, and dirty trees.; History stays readable: brain mechanical commits stay mechanical, and brain-gate messages stay generated.
- **AC3** `test`: (E36) what brain.nix plus agent-harness/default.nix do:; git-crypt with the short-files patch baked into the package together with dstask and Neovim (tool paths compiled in through build env; no source placeholders).; `home.packages` = pinax + the patched git-crypt.; An activation step that runs `pinax hooks --install` and `pinax encrypt --repoint` on every switch when ~/pinax/.git exists, and otherwise prints the init hint.; A systemd user timer (`*:0/15`, Persistent) and a launchd agent (0/15/30/45) running `notify --claim` (rc 3 → exit), then `health --notify`, through notify-send / the macOS notifier.; Claude Code skill + templates and a SessionStart health hook (jq systemMessage + additionalContext; `where --hook --dir --session claude-code:<sid>`).; An Antigravity plugin (plugin.json, skill, hooks.json SessionStart, timeout 15).; Hook wrappers switch on the typed exit statuses (0 ok, 1 tokens, 2 internal error); no guessing from output.; No herdr mod.; `scripts/dev check --nix` runs `nix flake check` (module eval test + hook-script tests + package checks).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E35: Lifecycle III: sync [--dry-run]

`pinax sync [--dry-run]`: plan (fixed/exclude/mkdir/create/replace/remove), dry run, refusals (plain, dirty, skew ahead), apply, normalize, gitkeeps, untrack ignored, staged reindex, log entry, mechanical commit, put-back on failure, stamp last, warm. Judgment migrations reported, not applied.

Ports (brain.py lines): 13763–14156 (minus adoption).

Brain tests to cover: test_slow_sync, sync cases of test_slow_encryption / test_slow_config / test_slow_gate_clock.

- **Size**: M
- **Risk**: high: sync rewrites a whole store and commits the result itself, putting it back on failure.
- **Status**: open
- **Depends on**: E24, E34, E30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs && scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax sync`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-lifecycle/Cargo.toml` — pinax-capture, pinax-links
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/ports.rs`
    - `crates/pinax-lifecycle/src/sync_plan.rs`
    - `crates/pinax-lifecycle/src/sync_apply.rs`
    - `crates/pinax-lifecycle/src/migrations.rs`
    - `crates/pinax-git/src/setup.rs` — untrack ignored files
    - `crates/pinax-cli/src/args.rs` — `sync [--dry-run]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/sync.rs`
    - `tests/tests/sync.rs`

### E37: Adopting a brain v22 store with pinax sync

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

Ports (brain.py lines): 13763–14156 (structure of a sync), every renamed constant in the glossary table.

Brain tests to cover: test_slow_sync (migration pattern), test_slow_activity (history with brain messages), test_slow_crypt_gate (released blobs).

Also: fixtures: tests/fixtures/stores/brain-v22/**

- **Size**: M
- **Risk**: high: it rewrites .gitattributes, re-points the git-crypt filters of a person's real, encrypted brain store, and commits.
- **Status**: open
- **Depends on**: E35, E30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/adopt.rs && scripts/dev check`
- **Contexts**: Kernel; Store lifecycle (manual and versions); Workspaces; Command line (composition root)
- **Commands**: `pinax sync`, `pinax where`
- **Files**:
    - `crates/pinax-lifecycle/src/lib.rs`
    - `crates/pinax-lifecycle/src/adopt.rs`
    - `crates/pinax-lifecycle/src/legacy.rs`
    - `crates/pinax-lifecycle/src/sync_plan.rs`
    - `crates/pinax-lifecycle/src/sync_apply.rs`
    - `crates/pinax-lifecycle/src/version.rs` — reads .brain-version
    - `crates/pinax-kernel/src/message.rs` — the adopt subject
    - `docs/design/architecture/glossary.md` — the new mechanical subject (rule 7)
    - `crates/pinax-workspaces/src/hook.rs` — the enclosing store accepts .brain-version (notes §1.11)
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/sync.rs`
    - `tests/src/store.rs`
    - `tests/tests/adopt.rs`

### E36: Nix Home Manager module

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

package.nix runs the cli crate's pinax-schemas bin and installs share/pinax/schemas (D-001 §11), and sets the compile-time tool paths E40, E22, E23 and E25 read. Plugin and hooks JSON are generated with `builtins.toJSON`; the hook-script tests run as flake checks. The flake gains a home-manager input for the module's eval test.

It stays whole though its notifier and its agents' hooks could be used apart: nixos-config switches from brain's module to this one in a single step (the story's outcome), so no part ships to anyone before the whole, and every part is proven by the one `nix flake check`.

Ports (brain.py lines): brain.nix (462 lines), agent-harness/default.nix (brain parts).

Brain tests to cover: brain.nix hookTests and notifyTests.

- **Size**: M
- **Risk**: high: it builds the patched git-crypt every store encrypts with, and runs hooks --install and encrypt --repoint on every switch.
- **Status**: open
- **Depends on**: E35, E29, E30
- **Open decisions**: none
- **Done when**: `scripts/dev check --nix`
- **Contexts**: Build and verification
- **Read**: `flake.nix` — the flake's outputs and checks the module joins; `nix/package.nix` — the package the module
  installs and where the tool paths are baked; `nix/git-crypt.nix` — the patched git-crypt it puts in `home.packages`
- **Files**:
    - `flake.nix`
    - `flake.lock` — home-manager input for the module eval test
    - `nix/package.nix`
    - `nix/git-crypt.nix`
    - `nix/git-crypt-short-files.patch`
    - `nix/hm-module.nix`
    - `nix/session-hooks.nix`
    - `nix/notifier.nix`
    - `nix/antigravity.nix` — plugin.json and hooks.json via builtins.toJSON
    - `nix/checks.nix`
    - `skills/pinax/SKILL.md` — it lives under skills/, not docs/
    - `scripts/dev`

