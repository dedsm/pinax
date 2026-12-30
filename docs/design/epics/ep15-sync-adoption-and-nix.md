# EP15: Sync and the Nix module

## When it is done

`pinax sync` keeps a store current; the flake's Home Manager module installs Pinax; and nothing in the repository leans
on another program.

## Acceptance criteria

Each story holds its own criteria, under it (D-028).

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`.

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
Pinax refuses, and Pinax has no users owed a migration (as decided). The refusal of a store below v22 is new published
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
stopped the adoption. Departure from brain, decided on 2026-12-20 after the spec review, by the build and not as a person's
answer: brain leaves the file empty, and an encrypted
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

### ST118: Nothing of the discarded interface is left, and sync clears its settings

Pinax offers, writes and installs nothing that only brain's discarded interface used, and `pinax sync` takes that
interface's settings out of a store that still holds them. One bundle: each part is a few lines nobody reads, they go
for one reason (D-039), and the settings can go only with the step that clears them from a store. Its outcomes: the
capture's view, the empty `actions` and the `badge`, the settings, the message part, and the editor in the package.

- **AC118a** `test`: `pinax capture --from today "x"` is a usage error (exit 2, nothing written), and `pinax capture
  --help` names no view. `--item` and what it finds stay as they are. An inbox capture already committed that
  holds `from:` is left as it is: `pinax check` gives it the warning of any other unknown key, which now names
  `captured, about, item`, and it stops no later commit, sync or adoption. One not yet committed is refused by the gate
  as any capture with an unknown key is; its text is captured again.
- **AC118b** `test`: `pinax day --json` is `pinax.day/2`, with no `actions` in an item and no `badge` in `summary`;
  `pinax meet --series --json` is `pinax.series/2`, `pinax meet <series> --prep --json` `pinax.prep/2` and `pinax perf
  --list --json` `pinax.reviews/2`, with no `actions` anywhere. Every other key, value and order of the four is
  unchanged, as is the text of each command, and the other contracts keep their versions.
- **AC118c** `test`: `ui.order`, `ui.show`, `ui.hide` and `session.agent` are settings no longer: `pinax config` lists
  none of them. A file that still holds `ui` (`pinax.toml`, or this store's table of `local.toml`) or `session` (that
  table) gets one warning for each, whatever is under it, saying it is no setting and what removes it: `pinax sync` for
  `pinax.toml`, deleting it for `local.toml`. Every other setting of the file stays in force and no commit is refused
  for it. `session` in `pinax.toml`, never allowed there, is an unknown key.
- **AC118d** `test`: `pinax sync` of a v23 store whose `pinax.toml` holds a `[ui]` table (or `ui.` keys) removes it in
  its mechanical commit. What goes is the table's header, everything down to its last key, and the blank lines right
  after that; every other byte stays, a comment above the header or after the last key included. So `# mine\n[ui]\n#
  tabs\norder = ["today"]\n\n# rest\n[quiet]\nfocus = 5\n` becomes `# mine\n# rest\n[quiet]\nfocus = 5\n`. A dotted
  `ui.order = …` line goes alone. `--dry-run` names the step and changes nothing; a second sync finds nothing to
  do. Until then a store with `[ui]` and an uncommitted page
  commits that page as usual, then syncs. A `pinax.toml` that is not valid TOML is left as it is
  and reported as today.
- **AC118e** `test`: adopting a brain v22 store whose `brain.toml` holds `[ui]` gives a `pinax.toml` without it, in the
  adoption's one commit, and `pinax check` then reports nothing about it.
- **AC118f** `test`: `pinax sync` changes no `local.toml`. When this store's table there holds `session` or `ui`, sync
  names the file and what to delete, a table with its header (`[stores."/s".session]` and the `agent` under it), and
  goes on. With that deleted the warning is gone. A brain `local.toml` holding them, moved as the adoption says, gives
  the same warning and keeps its other settings (`notify.enabled = false` still holds).
- **AC118g** `test`: a generated commit message counts a file under `modules/` as `store`, as any path outside the
  store's own folders. A message already in history that holds a `modules` part (`modules: 2 files`) is still
  recognised as generated, so the checks over history accept what they accepted.
- **AC118h** `check`: the package carries no Neovim, and the Home Manager module has no `nvim` option; git, git-crypt,
  gpg and dstask stay compiled in as they are.
- **AC118i** `doc`: the store's manual names no Claude Code pane, view, `from` or `session.agent`. The glossary drops
  each part above, and its claim that the manual names verbs still to be built (`update`, `template`), which it does
  not. The declaration follows as D-039 lists. The architecture's notes no longer say
  that `actions` is always `[]`, that `ui.*` is retired with a warning, or that Neovim is baked in for an editor to come.

Brain's behaviour (brain.py lines): — (new)

Departures from brain, decided 2026-12-24 (D-039): brain has each of these for its interface. An interface of Pinax's
own is being designed; what it needs is specified with it, not kept from the old one.

- **Size**: M: one outcome in small removals over several contexts, whose only new behaviour is sync's step; split, each
  part would pay a build's fixed cost for a few deleted lines.
- **Risk**: medium: sync edits the owner's own `pinax.toml`, which it never did, and four contracts change version.
- **Status**: done
- **Depends on**: ST35, ST37
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/capture.rs tests/tests/day.rs tests/tests/meet_day.rs tests/tests/meet_contracts.rs tests/tests/reviews.rs tests/tests/config.rs tests/tests/config_check.rs tests/tests/sync.rs tests/tests/adopt.rs tests/tests/commit_messages.rs tests/tests/manual.rs && scripts/dev check --nix`
- **Contexts**: Kernel; Attention (day, health, review); Configuration; Capture; Store lifecycle (manual and versions); Views; Command line (composition root); Build and verification
- **Commands**: `pinax capture`, `pinax day`, `pinax meet`, `pinax perf`, `pinax config`, `pinax check`, `pinax commit`, `pinax sync`

### ST119: Pinax stands alone: nothing in it leans on brain, and its code holds no comments

Every store has moved from brain and brain is installed nowhere, so Pinax's rules, glossary, code, tests, help and build
loop describe Pinax by itself, and `pinax sync` adopts no brain store. One bundle, nearly all of it deletion, for one
reason (D-040): the reference, the adoption and the mentions go together, since each part left behind would name what
the others removed. The comments go whole, not brain's alone, since the same pass reads every one (D-041).

- **AC119a** `test`: `pinax sync` keeps a Pinax store current and adopts nothing. A store whose only stamp is
  `.brain-version` is, to every command, a store never stamped, and no command reads `brain.toml` or brain's files in
  the home. A stamp below 23 in `.pinax-version` is refused, exit 1 and nothing written: `pinax: store is v<N>, and
  pinax sync starts at v23` (VersionSkew). The step that removes `[ui]`, and its warning, stay (D-039).
- **AC119b** `test`: a store that was adopted keeps working as it is. Its history's brain messages, trailers and fixed
  files are accepted by the checks over history and passed over by the activity clock as today; a `PERSONAL.md` that is
  still brain's template gives no owner's-instructions line, known by its hash, with no copy of it kept; `pinax sync` of it, current, finds nothing to do.
- **AC119c** `test`: no command's `--help` names brain but in "second brain". `pinax q --help` says how dates compare
  and what `--json` gives in its own words. No message or manual page dates a rule by a version before 23: the
  tracker-linked page's error loses its `(v14)`.
- **AC119d** `test`: a story with no `Brain's behaviour` line gives briefs that name no brain, no missing reference and
  no gap, and the loop's config has no `reference`; a finished story that holds the line is still read. The sessions the
  loop and the drive skill start have `SKIP_PINAX_HOOK=1`, which silences the installed session hook, and no
  `SKIP_BRAIN_HOOK`.
- **AC119e** `test`: archcheck always holds a crate's dependencies equal to its declared reads: an unused read is
  refused, never a note, and the declaration has no `parity` and no `adopts`.
- **AC119f** `doc`: AGENTS.md says the glossary, the black-box tests and the decision records define what Pinax does,
  and that where they are silent the story decides and the glossary records it. The epic format, its template, the
  loop's README, its skills and its reviewers' instructions ask for no brain lines and no departures from brain. Each
  epic's Reference section points at the same three, and this epic's outcome no longer adopts; their finished stories
  stay as they are.
- **AC119g** `doc`: the glossary defines every entry in its own words, the store format whole: where one says "brain's",
  "as brain" or "unlike brain", it says what the binary does. The rename table, the adoption and the list of what was
  removed go; one entry keeps the brain forms a store's history may hold. The architecture's notes keep only what still
  holds, in Pinax's terms; the declaration changes as D-040 lists; `code-map.md`, the map from brain.py to the crates,
  is deleted, and nothing names it.
- **AC119h** `check`: the code, tests, tools, scripts, Nix files, skills, loop and living documents hold nothing of
  brain, named or not: its name, its functions (`_balance`, `cmd_capture`), its line numbers, its version numbers before
  23, "parity" with it, or "as Python does" for a reason. What stays is "second brain" and "my brain"; what recognises
  a store's history, and its tests; the file names a test plants to show they are not read (AC119a); and the old line
  of a finished story, where the loop still reads past it (AC119d). Outside the Rust code, where AC119i holds, a comment
  that mentions any of these goes, unless it gives a reason the file cannot show, which then stays in Pinax's terms; Python's own rules are named only where the store's
  text depends on one (D-022). A test is named for what it shows and asserts what it did. The full check passes on the
  result, and the general reviewer searches the tree for each of these and names every file left.

- **AC119i** `test`: `scripts/check.d/prose` refuses a comment in any of the repository's Rust code (the
  workspace's, its tests, tools and xtask included), naming the file and the line, but for two: a `///` that a program prints or writes (a command's or a flag's
  help, a description in a contract's JSON schema), and a line that is only the number of a decision record (`//
  D-031`). A `//` inside a string is no comment. `tests/fixtures/` holds a planted failure of each kind and is skipped.
  The checkout passes, its help and its JSON schemas unchanged but for what AC119c and AC119h change.
- **AC119j** `doc`: rule 11 says the same, for the Rust code. A reason that would be lost, and that no name, test or
  record holds, is given one of the three before its comment goes; the general reviewer reads the deletions for it.

- **Size**: M: it touches every context and could be reverted in parts, two signs against one story, and stays whole:
  outside `pinax sync` no context's rules change, only words, and most of it is deletion; split, each part would pay a
  build's fixed cost and leave text naming what another part removed. What must be written is the glossary's entries
  and the rules' account of the reference.
- **Risk**: high: it edits comments in the gate, the encryption state, the commits and their adapters, whose floor is
  high whatever the edit, and what is left must still read stores that were adopted.
- **Status**: done
- **Depends on**: ST118
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs tests/tests/version.rs tests/tests/health.rs tests/tests/push_rules.rs tests/tests/activity.rs tests/tests/channel.rs tests/tests/skill.rs tests/tests/manual.rs tests/tests/where.rs tests/tests/check.rs tests/tests/archcheck.rs tests/tests/prose.rs .claude/skills/pinax/test && scripts/dev check --nix`
- **Contexts**: Kernel; Pages; Links; Gate; Encryption; Commits; Activity; Attention (day, health, review); Configuration; Capture; Promises; Store lifecycle (manual and versions); Workspaces; Meetings and reviews; Views; File system adapter; git adapter; git-crypt adapter; gpg adapter; dstask adapter; clock adapter; process toolkit; Command line (composition root); Build and verification
- **Commands**: `pinax sync`, `pinax version`, `pinax where`, `pinax check`, `pinax q`

### ST227: Pinax says when the store's manual is behind, and a sync looks for guidance that disagrees with it

After Pinax is brought up to date, a person or an agent is told to run `pinax sync` whenever the manual in the store is not that of the Pinax that runs; and after it, what the owner wrote for agents is read against the new manual (D-091).

- **AC227a** `test`: when a file of the manual in the store differs from this Pinax's, is missing, or is one it no longer has, `pinax health` has one token of the store, `the store's manual is not this Pinax's — run pinax sync`, in text, `--json` and `--hook`; `pinax check` notes it as it notes the format number; the app has it under `About your store`. After `pinax sync` it is gone. A store behind in its format number has that one alone.
- **AC227b** `test`: `pinax sync` writes `.pinax-synced`, the version and the source's date of the Pinax that ran, in the sync's commit; with nothing else to change and the same Pinax it writes nothing. A store with none is as one synced by an older Pinax.
- **AC227c** `test`: when the store was synced by a newer Pinax than the one that runs, the token is `the store was synced by a newer Pinax — bring this machine up to date`, and `pinax sync`, `--dry-run` too, refuses with it, exit 1, nothing written.
- **AC227d** `test`: a sync that replaced or removed a file of the manual ends with `check against the new manual:` and the store's own files for agents, by path, one a line: `PERSONAL.md`, when it holds more than Pinax put there, and what is under `.claude/`, `.agents/` but its `rules/`, `CLAUDE.local.md` and `GEMINI.md`. With none it says nothing of it. `--dry-run` says it too.
- **AC227e** `doc`: the skill's sync has a step for it, after the sync and before the report, and `maintaining.md` says the same in short: each of those files is read against the manual as it is now; a line conflicts when following it has an agent skip, replace or go around what the manual says; a line that asks for more, or is about what the manual leaves open, is the owner's; each conflict is told with its file and line, what the manual says and the words proposed; nothing is changed before the owner agrees.
- **AC227f** `check`: Home Manager's switch ends with the line of AC227a when it is so, and says nothing else of it; a locked store or none says nothing.
- **AC227g** `test`: the files of the store are read once for it, and no program is started.
- **AC227h** `doc`: the glossary has the token, the file and what sync prints; the site's page on bringing Pinax up to date has the step.

The trial, 2026-12-30: two throwaway stores with an older manual, a `PERSONAL.md` with a line to search with `rg`, and a skill of the store's with `rg` and `git commit -am`; one agent with the skill's sync as it is, one with the step. Both named all three and changed nothing, and neither called a stricter line of the owner's a conflict. So the step is not what made them see it in a store this small, one run each; it is kept, and kept short, because it was asked for on 2026-12-30, after a larger store in use where agents went on searching with `rg`; sync naming the files is what every agent gets.

- **Design**: none: a line more in a part of the day that has such lines
- **Size**: M: one outcome, a store that does not fall behind unseen, told in four places that have such lines already; the order of two Pinaxes, with the refusal that rests on it, is the part that holds something new.
- **Risk**: medium: it writes a new file in every store, and a wrong answer would have a machine put an old manual back.
- **Agreed**: 2026-12-30, D-091
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs tests/tests/health.rs tests/tests/check.rs tests/tests/asks_day.rs tests/tests/skill.rs tests/tests/one_reading.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Store lifecycle (manual and versions); Attention (day, health, review); Web; Web app (the browser's side); Command line (composition root); Build and verification; Site
- **Commands**: `pinax sync`, `pinax health`, `pinax check`, `pinax web`

### ST228: A sync says what is new in Pinax, and how to get it

After Pinax is brought up to date, `pinax sync` tells what this store was not told yet, each thing once, with what to do to have it.

- **AC228a** `test`: `pinax sync` ends with `New in Pinax since the last sync:` and each note of the kinds `new` and `changed` that this store was not told, newest first: its line, and under it `Get it: …` or `Try it: …` when it has one. `fixed`, `removed` and `internal` are not told. Run again, it tells nothing; a note told before a release is not told again after it. With none there is no heading. `--dry-run` tells them and marks none as told.
- **AC228b** `test`: a note may say how to get it in two ways, for who installed with Nix and for who did not, and only the one that fits the Pinax that runs is told.
- **AC228c** `test`: when there is something not told yet, `pinax health` has a token of the store for it, `<n> new in Pinax — run pinax sync`, where AC227a's is not there already; the app has it under `About your store`.
- **AC228d** `test`: a store that was never synced by a Pinax with this is told only what the running version brought, not the whole changelog.
- **AC228e** `test`: a note of the kind `new` with no line on how to get or try it is refused, naming the file; a command, an option or a setting that such a line names and Pinax does not have is refused, as on a page of the site. The changelog and a release's text have the line too, and the pull request of a release keeps the notes under their names (D-091, point 5).
- **AC228f** `doc`: the skill's sync has the agent tell the person what is new in its own report, and offer to set up what needs it; it does so only on their word, and where the setting is in the person's Nix configuration it shows the line and leaves it to them. `changelog.d/README.md` says how the line is written: what is typed, pressed or set, in one line, with the site's page when that is not enough.

- **Design**: none: a line more in a part of the day that has such lines
- **Size**: S: the notes are there; this carries them to the store and keeps which were told.
- **Risk**: medium: it widens the check of notes, which every story passes, and what a release's text is made from.
- **Agreed**: 2026-12-30, D-091 (point 5)
- **Status**: done
- **Depends on**: ST227
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/sync.rs tests/tests/health.rs tests/tests/asks_day.rs tests/tests/notes.rs tests/tests/skill.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Store lifecycle (manual and versions); Attention (day, health, review); Command line (composition root); Build and verification; Site
- **Commands**: `pinax sync`, `pinax health`, `pinax web`

### ST230: The checks pass on the branch of a release on the day it is made

A release can be merged on any day, its first one included, and so can a story on the day of a release.

CI is red on the release's branch on the day its changelog is gathered (0.6.0, 2026-12-30), and so is `main` until that day ends in UTC when the release is merged on it. The test of a release's notes gathers the notes of that version with that date a second time, over a changelog that has them, which towncrier refuses. The next day it passes. The release's own steps work.

- **AC230a** `test`: the test of a release's notes passes on the day a release is made, with its changelog in the checkout, as on any other day. It asserts all it does today: each note kept under its name, and worded in the changelog and in the release's text.
- **AC230b** `person`: once this has landed, CI is green on the release's pull request on a day its changelog was gathered.

- **Design**: none: a test of the build's own
- **Size**: XS: one test.
- **Risk**: low: no product code changes.
- **Agreed**: follow-up: CI's red run of the release's branch, 2026-12-30
- **Status**: done
- **Depends on**: ST228
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/notes.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification
