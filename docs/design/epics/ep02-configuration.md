# EP2: The store configuration

## When it is done

pinax.toml and the per-machine local.toml are validated by one registry of keys and shown by `pinax config`, with the precedence brain has.

## Acceptance criteria

- **AC1** `test`: (ST04) `pinax config --check` validates pinax.toml: unknown keys with a did-you-mean (close-match cutoff 0.6), type/enum/range errors, cross-key errors, TOML syntax errors with normalised line:column, typed exit status. Kernel sequence matcher over a maintained crate (D-003).
- **AC2** `test`: (ST05) layered resolution default < pinax.toml < local.toml `[stores."<abs path>"]` (key resolves symlinks). Local-only and machine keys (incl. new activity.budget_seconds, hooks.warm). Retired keys ui.order/show/hide accepted with a warning. contexts.meetings/workspaces = auto|on|off. `config` (effective values and their source), `config --json`, `config --defaults` (scaffold text rendered from the registry; also the source of the store's pinax.toml).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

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

Not in ST05: brain's built-in rows (`_builtin_rules`, brain.py:1408–1420: `log.max_lines / log.keep_entries`, `inbox.age_days`, `log.quiet_days`, `digest.age_days / digest.min_size`, `page.oversize_lines`, `now.max_lines / now.stale_days`, `snooze.days`, shape tags, encryption scope), which `config` prints after the keys as `built-in (not configurable)` and its JSON lists under `builtin`. Each is a constant of a context not built yet (Capture, Attention, Workspaces, Pages, Encryption), which Configuration does not read; until they exist, the table has no such rows and `builtin` is `[]`. The rows come to `config` from their owners, through the composition root, once the last of them lands: a follow-up for David to place in an epic.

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

