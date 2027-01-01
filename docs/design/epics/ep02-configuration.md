# EP2: The store configuration

## When it is done

pinax.toml and the per-machine local.toml are validated by one registry of keys and shown by `pinax config`, with the precedence brain has.

## Acceptance criteria

- **AC1** `test`: (ST04) `pinax config --check` validates pinax.toml: unknown keys with a did-you-mean (close-match cutoff 0.6), type/enum/range errors, cross-key errors, TOML syntax errors with normalised line:column, typed exit status. Kernel sequence matcher over a maintained crate (D-003).
- **AC2** `test`: (ST05) layered resolution default < pinax.toml < local.toml `[stores."<abs path>"]` (key resolves symlinks). Local-only and machine keys (incl. new activity.budget_seconds, hooks.warm). Retired keys ui.order/show/hide accepted with a warning. contexts.meetings/workspaces = auto|on|off. `config` (effective values and their source), `config --json`, `config --defaults` (scaffold text rendered from the registry; also the source of the store's pinax.toml).

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST04: Config I: registry, validation, config --check

`pinax config --check` validates pinax.toml: unknown keys with a did-you-mean (close-match cutoff 0.6), type/enum/range errors, cross-key errors, TOML syntax errors with normalised line:column, typed exit status. kernel::difflib over `similar` (ratio, get_close_matches; D-003), cutoff 0.6. TOML syntax-error positions come from the `toml` crate's error span, not a hand-written parser.

Not in ST04: brain's refusal of a `schema.extra_fields` item that is already a built-in field (`"title" is already a built-in field`, test_fast_config's `extra_fields` cases). The built-in fields are the Pages context's field registry, which Configuration does not read; ST41 builds that registry and adds the refusal.

Brain's behaviour (brain.py lines): 662–1035.

Brain tests to cover: test_fast_config (registry, validation, near-miss, TOML errors).


- **Size**: M
- **Status**: done
- **Depends on**: ST03
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/config_check.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — workspace deps `similar`, `toml`
    - `crates/pinax-kernel/Cargo.toml` — similar
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/difflib.rs`
    - `crates/pinax-config/Cargo.toml`
    - `crates/pinax-config/clippy.toml`
    - `crates/pinax-config/src/lib.rs`
    - `crates/pinax-config/src/registry.rs`
    - `crates/pinax-config/src/value.rs`
    - `crates/pinax-config/src/validate.rs`
    - `crates/pinax-config/src/toml_error.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-config
    - `crates/pinax-cli/src/args.rs` — `config --check`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/config.rs`
    - `tests/tests/config_check.rs`

### ST05: Config II: layers, local.toml, config [--json] [--defaults]

layered resolution default < pinax.toml < local.toml `[stores."<abs path>"]` (key resolves symlinks). Local-only and machine keys (incl. new activity.budget_seconds, hooks.warm). Retired keys ui.order/show/hide accepted with a warning. contexts.meetings/workspaces = auto|on|off. `config` (effective values and their source), `config --json`, `config --defaults` (scaffold text rendered from the registry; also the source of the store's pinax.toml). ST05 parses and shows contexts.* (auto|on|off); resolving `auto` against a store comes with ST30 and ST31.

Not in ST05: brain's built-in rows (`_builtin_rules`, brain.py:1408–1420: `log.max_lines / log.keep_entries`, `inbox.age_days`, `log.quiet_days`, `digest.age_days / digest.min_size`, `page.oversize_lines`, `now.max_lines / now.stale_days`, `snooze.days`, shape tags, encryption scope), which `config` prints after the keys as `built-in (not configurable)` and its JSON lists under `builtin`. Each is a constant of a context not built yet (Capture, Attention, Workspaces, Pages, Encryption), which Configuration does not read; until they exist, the table has no such rows and `builtin` is `[]`. The rows come to `config` from their owners, through the composition root, once the last of them lands: a follow-up for the owner to place in an epic.

Brain's behaviour (brain.py lines): 1036–1160, 1358–1435, 11908–11989, 12017–12068 (minus --page).

Brain tests to cover: test_fast_config (layers, defaults, local), test_slow_config (non-git parts).

- **Size**: M
- **Status**: done
- **Depends on**: ST04
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/config.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-config/src/lib.rs`
    - `crates/pinax-config/src/layer.rs`
    - `crates/pinax-config/src/local.rs`
    - `crates/pinax-config/src/resolved.rs`
    - `crates/pinax-config/src/scaffold.rs`
    - `crates/pinax-config/src/switches.rs`
    - `crates/pinax-config/src/ports.rs`
    - `crates/pinax-fs/Cargo.toml` — pinax-config (fs implements MachineConfig)
    - `crates/pinax-fs/src/lib.rs`
    - `crates/pinax-fs/src/machine.rs`
    - `crates/pinax-cli/src/args.rs` — `config [--json] [--defaults]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/config.rs`
    - `tests/tests/config.rs`

### ST284: Nineteen settings nobody needs are gone

Who looks at the settings of Pinax finds those that change something for them.

Of the fifty settings nineteen have outlived their reason, or never had one a person meets. `tasks.enabled`, `tasks.owed_tag` and `tasks.waiting_tag` are of the time when tasks were kept by another program, which a computer might lack and whose tags were the person's own. `web.labels` was there to put a session in a space of herdr's, which Pinax does by itself. `activity.budget_seconds` and `hooks.warm` are how Pinax works inside. `contexts.meetings` hides commands that are in nobody's way. And of each of the three limits, `kinds`, `statuses`, `attentions` and `owner` say anew what the limit's name says already; how many it allows stays.

- **AC284a** `test`: the nineteen are no settings any more: `pinax config`, its `--json`, `--defaults` and `--page`, the scaffold of a new store and the manual do not have them, and Pinax does in every store what each one's usual value did: tasks are read, `owed` and `waiting` are the tags, the meeting and review commands are on, each limit counts what it counts by default, the dates of activity take two seconds at most, and a commit of Pinax's warms them in the background.
- **AC284b** `test`: a store or a computer that still sets one is as one that sets a name cleared before: it is ignored with one warning each, the other settings of the file hold, and no command or commit is refused for it. For `pinax.toml` the warning names `pinax sync`, and for `local.toml` that it is to be deleted.
- **AC284c** `test`: `pinax sync` takes those of `pinax.toml` out, in its commit, every other byte kept, and a table that this leaves empty goes too. For those of `local.toml` it says what to delete by hand, as it does for a name cleared before.
- **AC284d** `test`: where the store had another tag than `owed` or `waiting`, the same sync puts the usual one in its place on every task that has it, open or finished, in the same commit, and changes nothing else of a task. `--dry-run` says how many. Until that sync the warning says that tasks with the old tag count as neither. One that had been set to nothing is taken out, and no task is changed.
- **AC284e** `test`: a second sync has nothing to do, and a store that set none of them is changed in its manual alone.
- **AC284f** `doc`: a decision record has the nineteen, why each goes, and that they went with no release in which they only warned. The records that speak of one say that it is gone (D-043, D-054, D-057, D-067, D-071), and so do the glossary, the declaration and the guides, which no longer have them.

What it gives up: a store that had a limit count other pages than the usual ones, as those of one owner alone, has them counted as everyone does, and its count may change.

- **Agreed**: 2027-01-01: these nineteen go at once, with no release that only warns, since every computer that uses Pinax has the newest version
- **Design**: none: no screen changes
- **Size**: M: one cut through the contexts that read a setting, each a small one; in parts, the same files and the same page of the manual would be written several times.
- **Risk**: medium: a sync changes the tags of tasks where a store had its own, and a default that is missed would change what a store shows.
- **Status**: open
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/config.rs tests/tests/config_check.rs tests/tests/config_page.rs tests/tests/sync.rs tests/tests/task.rs tests/tests/day.rs tests/tests/day_state.rs tests/tests/day_tasks.rs tests/tests/health.rs tests/tests/review.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/hook_post_commit.rs tests/tests/asks_session.rs tests/tests/neutral.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Configuration; Tasks; Store lifecycle (manual and versions); Meetings and reviews; Views; Web; hc adapter; Command line (composition root); Site
- **Commands**: `pinax config`, `pinax sync`, `pinax task`, `pinax day`, `pinax meet`
