# EP15: Sync, adopting a brain store, and the Nix module

## When it is done

`pinax sync` keeps a store current and adopts a brain v22 store; the flake's Home Manager module installs Pinax as brain's module did, ready for nixos-config to switch to it.

## Acceptance criteria

Each story holds its own criteria, under it (D-028).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate). The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`.

## Stories

### ST35: Lifecycle III: sync [--dry-run]

`pinax sync` brings a Pinax store's mechanical files up to the current templates and commits the result itself, and
`--dry-run` shows what it would do.

- **AC1a** `test`: `pinax sync --dry-run` prints the plan, each entry one of fixed, exclude, mkdir, create, replace or
  remove, and changes nothing.
- **AC1b** `test`: `pinax sync` refuses a plain (unencrypted) store, a dirty tree, and a store stamped ahead of the
  binary, exit 1 and the store unchanged; and a store whose `.pinax-version` reads below 22, before it plans anything:
  VersionSkew, exit 1, naming the store's version, that sync starts at v22, and the remedy (bring it to v22 with
  brain sync first).
- **AC1c** `test`: `pinax sync` applies the plan, normalizes the pages, keeps the `.gitkeep` files, untracks the files
  now ignored, reindexes, logs an entry, and makes one mechanical commit that passes the gate, then stamps
  `.pinax-version` last (23) and warms the activity cache. A store with no stamp is not stamped, and sync says why
  ("the store has never been stamped — its schema state is unknown").
- **AC1d** `test`: when the commit is refused, sync puts back what it changed: a file and the folder sync created for
  it are gone, and an unstaged edit to another page is kept.
- **AC1e** `test`: the dirty check and the untracking take a path git quotes (a space, a non-ASCII name) as any other.

Departures from brain: no `inbox` action and no judgment migrations: every one migrates a store below v22, which
Pinax refuses, and Pinax has no users owed a migration (David). The refusal of a store below v22 is new published
language, which the glossary names with `pinax sync`. Brain misses a path git quotes in its dirty check (brain.py
14015–14029), a bug here.

Brain's behaviour (brain.py lines): 13763–14156 (sync, minus adoption, minus the migrations below v22), 14099–14105
and 14134–14153 (the stamp), 14112–14131 (the put-back).

- **Size**: M: one command and its dry run, in one context with the git adapter; the put-back on a refused commit is
  part of the sync it undoes, never usable apart.
- **Risk**: high: sync rewrites a whole store and commits the result itself, putting it back on failure.
- **Status**: done
- **Depends on**: ST24, ST34, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs && scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); git adapter; Command line (composition root)
- **Commands**: `pinax sync`

### ST37: Adopting a brain v22 store with pinax sync

`pinax sync` adopts a brain store at v22 as a Pinax store at v23, in one mechanical commit, its history still
readable.

- **AC2a** `test`: on a store with `.brain-version` 22 and `brain.toml`, `pinax sync` renames `brain.toml` to
  `pinax.toml` and `.brain-version` to `.pinax-version` (23, stamped last), rewrites `.gitattributes` (the gate still
  accepts brain's released blobs in history), replaces the manual files, converts the generated-region markers,
  reinstalls the hook shims, re-points the git-crypt filters, and rebuilds the activity cache into `.git/pinax/`
  (`.git/brain/` left as it was).
- **AC2b** `test`: it reports the machine configuration that moves (`~/.config/brain/local.toml`'s store table and the
  notify state), each with its exact remedy.
- **AC2c** `test`: it makes one mechanical commit, `pinax sync: adopt brain v22 (v22 → v23)` with the Pinax-Mechanical
  trailer, which passes the gate, and the glossary names the subject among the mechanical ones; `--dry-run` lists all
  of the above and changes nothing.
- **AC2d** `test`: it refuses a brain store below v22 ("run brain sync first"), a plain store and a dirty tree.
- **AC2e** `test`: after adoption, `pinax activity` reads brain's mechanical commits as mechanical and brain-gate
  messages as generated; a store whose working stamp is still `.brain-version` is read as one, and `pinax where`
  takes it as the store enclosing a folder.

Brain's behaviour (brain.py lines): 13763–14156 (a sync's structure), and every renamed constant in the glossary's
table.

- **Size**: M: one capability, adopting a brain store, though it reaches four contexts: each change is a step of the
  one adoption commit, which ships and is reverted whole.
- **Risk**: high: it rewrites .gitattributes, re-points the git-crypt filters of a person's real, encrypted brain
  store, and commits.
- **Status**: done
- **Depends on**: ST35, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/adopt.rs && scripts/dev check`
- **Contexts**: Kernel; Store lifecycle (manual and versions); Workspaces; Command line (composition root)
- **Commands**: `pinax sync`, `pinax where`

### ST36: Nix Home Manager module

The flake's Home Manager module installs Pinax as brain's module installed brain (brain.nix and agent-harness's
default.nix), so nixos-config can switch to it in one step.

- **AC3a** `check`: the package carries git-crypt with the short-files patch, dstask and Neovim at paths compiled in,
  and installs the JSON schemas under `share/pinax/schemas`; `home.packages` holds pinax and the patched git-crypt.
- **AC3b** `check`: on every switch, when `~/pinax/.git` exists, an activation step runs `pinax hooks --install` and
  `pinax encrypt --repoint`; otherwise it prints the init hint.
- **AC3c** `check`: a systemd user timer (`*:0/15`, Persistent) and a launchd agent (0, 15, 30, 45) run `pinax notify
  --claim` (exit 3 ends the run), then `pinax health --notify`, through notify-send or the macOS notifier.
- **AC3d** `check`: the Claude Code skill and its templates, and a SessionStart hook that runs `pinax where --hook
  --dir <dir> --session claude-code:<sid>` and gives jq's systemMessage and additionalContext; an Antigravity plugin
  (plugin.json, the skill, hooks.json's SessionStart, timeout 15). Each hook wrapper acts on the typed exit statuses
  (0 ok, 1 tokens, 2 internal error), never on the output's words. No herdr mod.
- **AC3e** `check`: `scripts/dev check --nix` runs `nix flake check`: the module's evaluation, the hook scripts' tests
  and the package's checks.

It stays whole though its notifier and its agents' hooks could be used apart: nixos-config switches from brain's
module to this one in a single step (the epic's outcome), so no part ships to anyone before the whole, and every part
is proven by the one `nix flake check`.

Brain's behaviour (brain.py lines): — (brain.nix and agent-harness/default.nix's brain parts, and their hookTests and
notifyTests, in nixos-config beside brain.py)

- **Size**: M: one module nixos-config switches to in one step; its notifier and its agents' hooks could be used apart
  but ship to no one before the whole, as above.
- **Risk**: high: it builds the patched git-crypt every store encrypts with, and runs hooks --install and encrypt
  --repoint on every switch.
- **Status**: done
- **Depends on**: ST35, ST29, ST30
- **Open decisions**: none
- **Done when**: `scripts/dev check --nix`
- **Contexts**: Build and verification

### ST91: The flake tracks the stable channel

Pinax's flake builds against the stable NixOS channel, `nixos-26.11`, and Home Manager's `release-26.11`, the channels
the systems that install it run, so its checks and CI test Pinax with the tools those systems build it with; and the
module puts on `PATH` the dstask the package bakes in, so the agents' `dstask` and Pinax's are one build.

- **AC91a** `check`: `flake.nix`'s `nixpkgs` input is `nixos-26.11` and its `home-manager` input `release-26.11`,
  and `flake.lock` locks both; the package, the dev shell and every check build from them, the module's checks
  evaluating it with that Home Manager.
- **AC91b** `check`: `.github/tools.env` matches the dev shell's pins on that channel (`scripts/check.d/tools`), and
  CI's downloads are checked against them.
- **AC91c** `check`: the patched git-crypt builds from that channel's git-crypt, and the module's and the package's
  checks pass on it (`scripts/dev check --nix`), the tests that drive dstask among them, on that channel's dstask.
- **AC91d** `check`: the module's `home.packages` hold the dstask the package bakes in, the same store path, so a
  system that installs the module needs no dstask of its own; the module's checks say so.

Brain's behaviour (brain.py lines): — (no behaviour: the channel the package and its tools are built from)

- **Size**: XS: one flake input, the pins generated from it, and one package the module installs.
- **Risk**: medium: every tool the package bakes in, the patched git-crypt among them, is rebuilt from another
  channel. The versions match but dstask's, which goes from 1.1.0 to 1.0.1 (the version brain baked in and the
  systems put on `PATH`), so the tests that drive dstask run on it for the first time.
- **Status**: done
- **Depends on**: ST36
- **Open decisions**: none
- **Done when**: `scripts/dev check --nix`
- **Contexts**: Build and verification

### ST93: A manual's untouched template is no owner's instructions

A session is pointed at `PERSONAL.md` as the owner's instructions only when it says something its template does not,
as brain's health judges it against its template: a store Pinax made, whose `PERSONAL.md` is Pinax's template, and an adopted brain store,
whose `PERSONAL.md` is brain's v22 template, give no owner's-instructions line; a `PERSONAL.md` holding the owner's
own text still gives it.

- **AC93a** `test`: a store `pinax init` made, its `PERSONAL.md` untouched, gives no owner's-instructions line in
  `pinax health --hook` nor in the session hook's context.
- **AC93b** `test`: a brain v22 store whose `PERSONAL.md` is brain's template, adopted by `pinax sync`, gives none
  either.
- **AC93c** `test`: a store whose `PERSONAL.md` holds the owner's own text gives the line, and adoption keeps that
  text unchanged.

Brain's behaviour (brain.py lines): 9598–9610.

A fix of ST27's health, which gives the line for any `PERSONAL.md` that is not blank, its own template included.
Departure from brain, which compares with its one template: Pinax recognises brain's v22 template too, which an
adopted store keeps (sync replaces no `PERSONAL.md`) and which differs from Pinax's only in naming its own sync; the
trial adoption of the owner's store found it.

- **Size**: XS: one judgment of the manual's text, against the templates it may still be.
- **Risk**: medium: what every session is told to read before writing to the store.
- **Status**: done
- **Depends on**: ST27, ST37
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/health.rs tests/tests/adopt.rs tests/tests/session_hooks.rs && scripts/dev check`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); Command line (composition root)
- **Commands**: `pinax health`

### ST94: The skill answers to "my brain"

The skill's description names the words its owner says for the store, "my brain" among them ("store this in my
brain", "what's in my brain about X"), beside "second brain", so a session picks it for them as it picked brain's
skill by its name.

- **AC94a** `doc`: `skills/pinax/SKILL.md`'s description holds "my brain" and "second brain" with those examples.

Brain's behaviour (brain.py lines): — (brain's skill, named `brain`: the word itself chose it)

A fix of ST36's skill, which lost the word "brain" with the rename.

- **Size**: XS: one description.
- **Risk**: low: the words that choose the skill, nothing it does.
- **Status**: done
- **Depends on**: ST36
- **Open decisions**: none
- **Done when**: `scripts/dev check`
- **Contexts**: Build and verification

### ST95: A raw/ .gitkeep is no captured input

An empty `.gitkeep` under `raw/` is filled like every other empty `.gitkeep`, and the commit gate lets that fill
through: a `.gitkeep` keeps a folder in git and holds nothing captured. Every other edit under `raw/` is refused as
before. So `pinax sync` adopts a brain v22 store whose `raw/.gitkeep` is empty in one commit, where today its own
gate refuses the fill it made, and a v23 store's sync fills one the same way.

- **AC95a** `test`: a brain v22 store with an empty, tracked `raw/.gitkeep` is adopted by `pinax sync`: one
  adoption commit, `raw/.gitkeep` holding the `.gitkeep` text, the store at v23.
- **AC95b** `test`: `pinax sync` of a v23 store with an empty, tracked `raw/.gitkeep` fills it and commits.
- **AC95c** `test`: the gate still refuses a commit that edits a captured file under `raw/`, a `raw/.gitkeep` that
  already holds text, or an empty `raw/.gitkeep` given any text but the `.gitkeep` text.

Brain's behaviour (brain.py lines): 14060–14074, 4712–4724, 1594–1602 (sync fills only the `.gitkeep`s among the
tracked `.md` files, so none), 3248–3270 (the gate refuses every in-place edit under `raw/`).

A fix of ST37's adoption, found adopting a second brain store: its `raw/.gitkeep`, empty since its first commit,
stopped the adoption. Departure from brain, the build driver's decision of 2026-12-20 after the spec review (David's
to overrule): brain leaves the file empty, and an encrypted
empty file looks changed to git for good and breaks `git merge` (the gate's own rule on empty files), so Pinax fills
it and the gate's `raw/` rule leaves out the `.gitkeep` fill alone.

- **Size**: XS: one exception in one gate rule, which sync's existing fill then passes.
- **Risk**: high: it changes the commit gate's logic (rule 8), narrowing the rule that keeps captured inputs as they
  were received.
- **Status**: done
- **Depends on**: ST37
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/adopt.rs tests/tests/sync.rs tests/tests/commit.rs && scripts/dev check`
- **Contexts**: Gate; Store lifecycle (manual and versions); Command line (composition root)
- **Commands**: `pinax sync`, `pinax commit`
