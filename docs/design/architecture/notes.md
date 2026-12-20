# Pinax — hard parts, deliberate departures, open decisions

## 1. Hard parts (brain.py lines)

### 1.1 Frontmatter codec, byte parity (1436–1561)
The quirks below are the format specification. Write them down as grammar tests in ST41.
- A page must start with `---\n`. The end is `find("\n---", 3)`, which also matches `\n----`.
- Key regex `^([A-Za-z0-9_-]+):\s?(.*)$`. `#` comment lines are skipped. Rejected lines are recorded with line number +2.
- Block lists use `^\s*-\s+` and split on the first `-`. Inline `[a, b]` splits on commas with no quote awareness. `_unquote` strips only matching outer quotes and does no escapes.
- Serialisation order is FIELD_ORDER, then the original order. `tags` is always inline; an empty list is `[]`.
- `_needs_quote`: the first char is one of `"'#[]{}>|*&!%@\``, or the value contains ":", or it has surrounding whitespace. Quoting uses `"` with no escaping.
- The body gets one blank line after the frontmatter unless it already starts with "\n".
- Python `str.splitlines()` splits on \r, \x0b, \x0c, \x1c–\x1e, \x85,   and  , not only \n. Find every splitlines call site (e.g. `_log_insert` 9375) and decide per site. G7 uses split("\n").

### 1.2 The difflib similarity matcher (7098, 7169, 990, 2487)

**Superseded by D-003:** the exact CPython port below is no longer required. Use a maintained crate (for example `similar`) behind `kernel::difflib`, with brain's cutoffs (0.5 renames, 0.6 config, 0.8 fields); results may differ from brain's in edge cases. What follows is what brain does, for reference.
- `_log_diff` opcodes and `_pair_renames` use ratio ≥ 0.5 after the real_quick_ratio/quick_ratio prefilters.
- `get_close_matches` is used at cutoff 0.6 (config) and 0.8 (fields).
- Port CPython's SequenceMatcher exactly into kernel/difflib.rs: find_longest_match, the junk/popular rules with autojunk off, matching blocks, opcodes, ratio = 2M/T, and close-match ordering (score, then reverse order). Off-the-shelf diff crates use other algorithms, so the activity dates and suggestions would differ.
- Test against vectors produced once from CPython and stored as fixtures.

### 1.3 Time
- brain uses local naive time everywhere.
- generated_at is `astimezone().isoformat(timespec="seconds")` (9970).
- `_fetched_at` is the FETCH_HEAD mtime in local time with an offset (8495).
- dstask dates keep their own offset (`s[:10]`, 6650).
- notify slots must hold across DST changes (9712–9959).
- Tests run with TZ=Europe/Amsterdam and need TZDIR. In ST01, pick the date-time library and prove TZ/TZDIR handling, including a fixed time that falls in a DST gap.

### 1.4 Staged reads fail closed (1161–1357, 2163–2267)
- Brain reads every staged text through textconv (git-crypt diff), so a missing filter must fail. Pinax decrypts each blob through git's smudge filter (`cat-file --filters`), failing closed the same way. StagedTreeError → the verdict fails.
- Brain takes the added lines from `diff --cached -U0 --textconv` in chunks of 200 paths ("Binary files" fails closed). Pinax diffs HEAD's decrypted text against the index's itself (`similar`, ST84), so no textconv runs and no diff is parsed.
- The snapshot is cached by index stat in brain. In Pinax it is a value built once per command.

### 1.5 git-crypt (7348–7604, 12918–13358)
- Files under 22 bytes (e.g. .pinax-version, short captures) need the patched git-crypt 0.8.0. The patch guards `std::cout << rdbuf()` with `good() && peek() != eof`. The Nix package must carry it, and test_slow_tools proves it.
- The commit path uses `--no-textconv` for "nothing to commit".
- Re-smudge: write a temp file, replace, then `update-index --refresh`.
- Unlock is serialised by a flock with a 120 s wait. Every command first waits for an unlock in progress.
- `--lock` is refused when diff.cachetextconv is on.
- Filters must use absolute paths with required=true. They are re-pointed on every Home Manager switch because Nix store paths change.

### 1.6 Fixed files and released blobs (7348–7432, 2725–3106)
- G4 accepts the current bytes and any released blob id:
  - .gitattributes 2ddd4e18…
  - .gitignore bb16f8af… and c92fb9d0…
  - .git-crypt/.gitattributes 665b10e8…
- Pinax's .gitattributes text drops the word "brain:", so v23 adds a new id and keeps brain's. Otherwise P1 and --deep fail on old history.

### 1.7 The activity clock (6993–7347, 7605–7926)
- History is parsed from `git log --raw` with NUL separators.
- Renames are paired by content similarity.
- "Substance" ignores frontmatter churn (`_fold`).
- Mechanical commits are recognised by subject or trailer, in both brain and pinax forms.
- Uncommitted changes count for today. Areas take the newest of their descendants.
- The cache stores paths, dates and ids only (no content, because the store is encrypted). It is keyed by algorithm version 2.
- A budget of 2.0 s per call (unbounded for review) gives a partial state and the `clock` token.
- Shallow clones need a remedy (fetch --unshallow).

### 1.8 The briefing (8155–8921, 9512–9711, 9960–10113)
- One computation feeds day, health and review. Token order, flag order and reason order are part of the output.
- health exits 1 when tokens exist and 2 on an internal error. The hook text and the notify text derive from the same tokens.
- Goldens (day, day-minimal, day-plain, health) must match after the `schema` rename.

### 1.9 Command refusals and auto-unlock (14157–14343)
- The command classes (writer, page reader, contract read) decide what a locked or plain store refuses.
- Contract reads return their own locked document.
- Auto-unlock happens only when a pinentry can ask: brain checked DISPLAY/WAYLAND_DISPLAY/GPG_TTY, plus BRAIN_TEST_PINENTRY in tests.

### 1.10 Hooks (12417–12731)
- post-commit must never fail the commit.
- On a push rejection it runs pull --rebase. On conflict it aborts and leaves a clear message.
- The warm runs detached.
- Under git, the hooks run with GIT_EXEC_PATH set, and GIT_DIR/GIT_INDEX_FILE may leak into child processes. The git adapter clears inherited GIT_* variables for invocations aimed at the store.

### 1.11 Adoption (ST37)
These old forms must be read as well as the new ones:
- GEN_BEGIN marker
- mechanical subject and trailer
- GENERATED_MESSAGES
- the gate mark
- the hook shim marker
- RELEASED_FIXED
- the version file name
- the config file name

Machine state that moves:
- local.toml
- notify ledger
- activity cache
- unlock lock

`_enclosing_store` (9613) finds a store by its version file, so it must accept .brain-version during adoption.

### 1.12 Other parity traps
- TOML error positions (957): brain normalises Python tomllib messages, and Rust TOML errors read differently. Pin Pinax's own format, then normalise the goldens once.
- `config --defaults` must equal the scaffold. Pinax renders both from the registry, so they can no longer drift.
- `die()` prints `brain: msg` and exits 1 from anywhere. Pinax returns typed refusals to the root.
- Python `json.dumps(indent=2)` escapes non-ASCII (`ensure_ascii=True`) unless brain overrides it. Check every --json call site and match it byte for byte.
- Within a key, sorting must follow Python's code-point order for strings (`sorted`), never locale.

## 2. brain.py practices deliberately NOT carried over

| brain.py practice | where | replaced by |
|---|---|---|
| One 15,656-line module; the store found through a global `brain_dir()` and the environment everywhere | 365, passim | One crate per context. The store root is a value inside the adapters, built once at the composition root. The domain sees only RelPath. |
| `BRAIN_TEST` branches spread through the clock, commit refusal, pinentry, warm, self command, seed, clock budget and real-store guard | 403–513, 568–611, 14215–14296, 12417–12731 | One test seam: FixedClock chosen at the root from PINAX_NOW. Budget and warm become real machine keys. The pinentry probe uses real env vars and a test gpg-agent. The shim uses current_exe. Fixed-clock commits need the store's git config opt-in. |
| Random neutral ids with a seeded RNG for tests | 5236 | Derived ids: `n-` + 6 chars of base32(sha256("pinax.neutral/1\0" + shape + "\0" + local creation time + "\0" + n)), with n the smallest unused. Deterministic and contain no name. |
| Hand-kept JSON schema files beside the code, plus a contract test comparing them | schemas/, test_fast_contracts | Schemas derived from the Views types and printed by the cli crate's `pinax-schemas` bin. Tests validate against the generated schemas. Goldens remain for content. |
| templates/brain.toml as a hand copy, checked against `config --defaults` | 1392, test | One renderer in Configuration; the store's pinax.toml is rendered at init/sync. |
| Docs/manual tables of verbs, keys, fields and tokens hand-written, with tests checking coverage | test_fast_docs, test_fast_manual | Generated tables in the manual from ManualTable contributors (registries). Prose stays hand-written. |
| Message formats (MSG_*) separate from their recogniser regexes (GENERATED_MESSAGES) | 12184–12300 | One message enum in the kernel that both formats and parses (legacy variants included). |
| Stringly typed outcomes: RunResult.state "ok"/"unavailable"/"timeout", crypt state strings, dstask states, findings as strings | 568, 7544, 6620 | Enums (RunOutcome, CryptState, TaskRead, Finding with a rule id) and RefusalCode. |
| `die()` / `sys.exit` deep inside helpers | 1562–1738 and everywhere | Typed `Result<_, Refusal>` up to the root, which maps to exit statuses in one place. |
| Exit-code guessing in the Nix wrapper ("≥2, or 1 with no text, = failure") | brain.nix healthRun | Documented exit statuses (glossary); the wrapper switches on them. |
| Dicts as records (`_item` with `_ITEM_BLANK`, the `S` state dict, `_ReadCtx` lazies) | 8155–8921, 10430 | Structs with serde field order equal to the contract order. |
| Subprocess output parsed in many places (porcelain, diff, log --raw, gpg colons, dstask JSON) | 1196, 2163, 7613, 12790, 6620 | One adapter per program parses its output once into types. |
| Domain functions doing IO (parse_page reads files; `_state` runs git/dstask/fetch; validate reads the store) | passim | Pure domain over snapshots and ports. IO happens only in adapters. Domain tests use in-memory adapters. |
| Contexts reaching into each other (`validate_page`→`_claim_problem`; `check`→modules/inbox/v20; `mv`→`_retag_hints`; reindex→meetings.md; `_state`→everything) | see code-map tangles | Public surfaces only, enforced by archcheck, with hook/contributor traits for plug-ins. |
| UI concerns inside domain documents (`_actions_enabled`, actions, handoffs, `_ui_store` in read models) | 8004–8154, 10116–10374 | Dropped. StoreHead comes from Encryption and Lifecycle. `actions: []`. |
| Module-level caches keyed by stat (`_snapshot`) | 1196 | An explicit snapshot value per command. |
| Placeholder substitution in source (`@git@`, `@dstask@`, `@nvim@`, `@self@`) | brain.nix, 14994 | Tool paths compiled in through build-time env vars set by nix/package.nix; PINAX_* env overrides at runtime. |
| argparse prefix abbreviation, and special handling of `--store` abbreviations | 15094 | clap without abbreviation (open decision 4.2). |
| Broad `except Exception` in commands, printing "internal error" | 10109, health | Typed errors. The root turns unexpected errors into exit 2 with the same message shape. |
| Tests importing brain internals in-process (the fast tier) | tests/test_fast_* | Domain unit tests with in-memory adapters, plus black-box acceptance tests through PINAX_BIN. |
| Python-version shims (py39, lazy imports) | test_fast_py39 | Not applicable. |
| Crypt state carrying the hooks flag (`_crypt_state(hooks=True)`) | 7544 | Two facts with two owners, combined only when rendered. |
| BRAIN_TODAY and BRAIN_NOW as two inputs that may disagree (and die) | 403–513 | A single PINAX_NOW (open decision 4.3). |
| Random Python `random.Random` anywhere | 390–512 | No randomness port at all; every id is derived. |

Tactical DDD is used only where an invariant needs protecting:
- Gate: a Verdict aggregate over a StagedTree.
- Encryption: CryptState as a state machine.
- Commits: the CommitWriteSet (own paths only, no plaintext for encrypted paths, log on both sides).
- Pages: WriteSet as a value object.

Everything else is plain functions over types.

## 3. Determinism rules
- Same input gives the same bytes.
- BTreeMap/ordered structs everywhere, never HashMap iteration in output.
- Sorting uses code-point order.
- JSON key order is the struct field order.
- The time in every document comes from the Clock port.
- Ids are derived: capture `e-`+sha1[:8], topic date#sha1[:6], notify token sha256[:16], neutral ids as above.

## 4. Open decisions for David
1. **`actions` in day/series/prep/reviews:** always `[]`. Their argv run through the out-of-scope `do`. Alternative: drop the key and bump to /2.
2. **Flag abbreviation:** brain accepts unique prefixes (argparse default). Pinax proposes exact flags only. This is a visible surface change.
3. **PINAX_NOW only**, with no PINAX_TODAY; a date-only value means 12:00 local, as brain's TEST_TIME_OF_DAY.
4. **`capture --json`:** brain's emits the out-of-scope brain.write/1, so Pinax drops it with --commit/--drop/--module.
5. **ui.\* keys:** retired (accepted with a warning) rather than errors, so brain v22 stores validate after adoption.
6. **Context switches:** default `auto` reproduces brain's detection (series/perf/evidence pages; workspaces.md). `off` hides the commands (ContextOff) and their tokens, findings and generated files.
7. **Editor adapter:** not built. The Nix module still bakes in Neovim, as asked; it is unused until an edit command exists.
8. **Notifications:** sent by the Nix wrapper (notify-send / the macOS notifier), as brain does, not by the binary.
9. **Fixed-clock commits:** a store-local opt-in (`git config pinax.fixedClockCommits true`) replaces BRAIN_TEST_ALLOW_COMMIT.
10. **Adoption and machine files:** sync reports the moves of ~/.config/brain/local.toml and ~/.local/state/brain/notify.json rather than performing them (one-time `mv` remedies printed). The alternative is to copy them.
11. **Contract schemas:** generated by schemars-style derivation and not committed; Nix installs them under share/pinax/schemas. This assumes no consumer needs them committed, since the UI is out of scope.
