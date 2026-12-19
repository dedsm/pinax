# EP17: Tools before our own code: the landed code's swaps

Brain maps what Pinax does, never how (David, 2026-12-19): only the published language must match brain, and behind it
git, git-crypt, gpg, dstask, the standard library or a maintained crate come first (AGENTS.md rule 10). The
reinvention audits of 2026-12-19, read at 5c56964, found where the landed code does by hand what one of them already
does: the git adapter asks git the same question a dozen times a commit and parses each of its formats in several
places, the gate parses `git diff --textconv` where it already holds both texts, the unlock re-adds files and checks
that nothing moved, which `git checkout-index` never needs, and small copies elsewhere (name tables, a second date
type, three `repr`s). Pinax is not in use, so none of it is owed compatibility; each swap keeps the published
language as it is, or says in the glossary what changes.

The stories run in order, the riskiest last (the unlock, ST85), each after ST78, which gives the loop its path for
a refactor. Beside EP11 to EP15's open stories they conflict where both touch the same adapter or module; each
conflict is a rebase, as every pair of lanes has had, never a wrong result:

- ST81 conflicts with ST31 (`pinax new --series` and `mv --neutral` reach `stem_unique` in pinax-pages and
  `destination` in pinax-links' relocate), ST32 (the kernel's Date gains months) and ST34 (`reviews.anchor`, a
  config date, which ST81 makes the kernel's): build it before ST34, and beside ST31 or ST32 only with a rebase. It
  runs beside ST27, ST28, ST29, ST30, ST33 and ST35.
- ST82 touches every verb module in pinax-cli and the harness's runners, which every open story adds to, and the
  clock's zone, which ST27 (`fetched_at`) and ST29 (local slots) read: run it in a lane alone, between other stories.
- ST83 conflicts with ST27 (the remote's state, in `remote.rs`, whose path splitter ST83 merges, and `FETCH_HEAD`
  found through the git directory), ST30 (Workspaces' `DirProbe`, which the git adapter implements), ST33 (HEAD's
  texts through `objects.rs`), ST35 (sync's status, `rm --cached` and `restore`), ST24 (`RepoSetup`, the git
  adapter's) and ST55 (the deep findings walk `objects.rs`'s ranges). It runs beside ST28, ST29, ST31, ST32 and ST34.
- ST84 conflicts with ST55 (the gate's deep findings) and ST33 (check --staged's evidence successors read the staged
  renames in `staged.rs`); it runs beside EP12 to EP14's other stories.
- ST85 conflicts with ST44 (a clone, then its unlock) and ST24 (init, through the git adapter); it runs beside EP12 to
  EP14's stories.

## When it is done

The landed code uses git, the standard library and the workspace's crates wherever they do the job: the git adapter
asks each question once a run and parses each of git's formats once, the gate's added lines come from the two texts it
holds, the unlock leaves its index to `git checkout-index`, and the command line, the harness, the clock and dstask's
reading are each written once over a library. Every black-box test passes unchanged, except those the gate's swap
rewrites, and a store whose `filter.git-crypt.required` is set with no value reads as git reads it.

## Acceptance criteria

- **AC1** `check`: (ST81) The content contexts' swaps: refusal codes, the config's switches and `PerPage` named by
  strum; the pattern caches fail loudly on a bad constant; the verbatim blanking walks the spans once; parent cycles
  are found once a check; the dead `ratio` is gone; one stem lookup and one slug rule; the config's dates are the
  kernel's Date; the version stamp is matched by one pattern and valued by std's integer parse; capture lists a
  folder's pages once. Every black-box test passes unchanged.
- **AC2** `test`: (ST81) A config date the kernel's Date cannot hold (year 0, which Python's `date` cannot hold
  either) gets brain's verdict on it.
- **AC3** `check`: (ST82) The verbs return their refusal and `cmd::run` prints it once; the config is loaded and a
  named path read against the store by one helper each; the harness runs every program through one builder and walks
  trees with walkdir; the clock finds the local zone through jiff; dstask's tasks are a serde type. Every black-box
  test passes unchanged.
- **AC4** `check`: (ST83) The git adapter asks for the git directory, the index file and the common directory once a
  run; splits `-z` listings, reads ls-files/ls-tree records and `--raw` records each in one place; runs its decrypts
  through one worker pool; lists a push's blobs with one `rev-list --filter=object:type=blob`; and the kernel holds the
  one Python `repr`. Every black-box test passes unchanged.
- **AC5** `test`: (ST83) `filter.git-crypt.required` reads as git reads it: set with no value it is true, so the store
  is not refused for it; `false` and unset still refuse with `filter.git-crypt.required is not true`.
- **AC6** `test`: (ST84) The gate's added lines come from HEAD's text and the index's: a textconv or diff setting the
  person has configured never changes `pinax check --staged`'s verdict; a modified page's added lines and a page HEAD
  lacks (every line added) are judged as before. The glossary's check paragraph says so.
- **AC7** `check`: (ST85) The unlock's decrypted files whose ciphertext is their index entry's are written and their
  index entries refreshed by `git checkout-index`; the re-add, its comparison, `restore_entries` and the refusals of a
  moved entry are gone, and the glossary's unlock paragraph says so. Every black-box test of the unlock passes
  unchanged.

## Reference

The audits of 2026-12-19, by area (adapters, content, workflow, tooling), and David's decisions on them that day: the
gate's diff swap (ST84) is accepted with its glossary change. Each story is a refactor (index.md, the Refactor field and
"Slicing"), built through the loop once ST78 gives it a path, except ST84, which changes the published language, and
the fixes the swaps themselves make (ST81's year-0 date, ST83's valueless boolean), each with its red test. Considered
and kept, each with the reason a tool cannot meet: the frontmatter codec, Python's whitespace and `repr`, strict dates,
`UtcOffset`'s display, the wikilink and verbatim rules, directory cells, `PINAX_NOW`'s grammar, `cat-file --batch
--filters` for decrypts (it would run git-crypt serially and lose each blob's verdict), gix or git2 in place of git,
and the hook shims (the hook protocol). Brain's lines are cited only where its behaviour decides a swap.

## Stories

### ST81: Tools first I: the content contexts' own code swapped

A refactor bundle, its swaps in the contexts of pages and their configuration, each a few lines, judged together
because each is too small for a build of its own and all keep every behaviour:

- strum for the hand-kept name tables, as pages and attention already do: `RefusalCode`'s `refusal_codes!` macro
  (kernel `refusal.rs` 7–28) by `VariantArray`, `IntoStaticStr` and `Display`; `Switch`'s three copies of
  auto/on/off and the test comparing them (config `switches.rs` 19–41, 88–97, rule 4) by `EnumString`,
  `IntoStaticStr` and `VariantNames`, lowercase, and `ContextSwitch::ALL` by `VariantArray`; `PerPage::name` (links
  `inherit.rs` 33–44) by `IntoStaticStr`, snake case. Kernel and config gain strum, already the workspace's.
- The pattern caches that silently turn a check off when a constant pattern fails to compile (pages
  `field_findings.rs` 29–41 and `validate.rs` 86–93, `.ok()`): config's `registry::Pattern`, which panics on a bad
  pattern, or `expect`.
- `lintable` (links `verbatim.rs` 74–77) tests every character against every span, on every page of every lint: one
  walk of the spans, already sorted. `cycles_through` (links `graph.rs` 103–112) walks the parent cycles twice: once.
- The kernel's `difflib::ratio` (13–15), which nothing calls, goes with its tests.
- "The store's files with stem X" written twice (pages `new.rs` `stem_unique` 460–474, links `relocate.rs`
  `stems_stay_unique` 236–261): one, in pages. Links' `destination` (relocate.rs 214–232) repeats `Slug::parse`'s
  rule (pages `slug.rs` 43–53): it parses the slug, then checks its parts and bucket.
- The config's date is `toml::value::Date` (config `value.rs` 5, 15), the pages' the kernel's (jiff's); links turns
  page dates into toml's (`inherit.rs` `own`, 142–160). One type: the kernel's Date, converted once where a value is
  checked (config `validate.rs` 202–207). A date toml reads and the kernel cannot hold (year 0) is the one input whose
  verdict moves, to brain's (Python's `date` cannot hold it, so brain refuses the file): the fix this swap makes, its
  test red, its wording brain's.
- The version stamp (lifecycle `version.rs` 18–93) is an integer of our own (sign, digit string, a hand `Ord`), so
  that `.pinax-version` reads as Python's `int` does (glossary, `pinax version`). The grammar stays brain's and the
  glossary's, matched by one regex (optional sign, digits with single underscores); the value is std's integer parse
  of its digits, a number past `u64` reading newer than the CLI and shown as Python prints it, so
  `v99999999999999999999` stays (tests/tests/version_stamp.rs).
- Capture's "the `.md` files directly in a folder" twice (`inbox.rs` `captures` 9–22, `log.rs` `archives` 104–117):
  one.

Left out on purpose: `LocalDateTime` over jiff's civil type (little gain, and it touches the clock adapters), and the
gate's page loop written twice (`worktree.rs` against `staged.rs`), a refactor of the Gate's logic that belongs with a
change to it.

- **Size**: M: a bundle of small swaps in six contexts, none changing a rule, each a few lines; one build because each
  alone would pay a build's fixed cost for a few minutes' work, and one reviewer holds them all since none changes
  what a context decides.
- **Risk**: medium: no path of it is a trigger, and it is raised, judged, by the stamp, which the commit gate's skew
  guard and `pinax version`'s exit read, and by the pattern caches, which decide two checks; the general reviewer reads
  that each keeps its verdicts.
- **Status**: open
- **Depends on**: ST78
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/version.rs tests/tests/version_stamp.rs tests/tests/config_check.rs tests/tests/fields.rs tests/tests/mv.rs tests/tests/links.rs tests/tests/parent_cycles.rs tests/tests/capture.rs && scripts/dev check`
- **Contexts**: Kernel; Pages; Links; Configuration; Capture; Store lifecycle (manual and versions)
- **Read**: `crates/pinax-kernel/src/refusal.rs` — the macro strum replaces; `crates/pinax-config/src/switches.rs` —
  the name tables; `crates/pinax-links/src/inherit.rs` — `PerPage::name` and the dates it converts;
  `crates/pinax-pages/src/field_findings.rs` — a cache that drops a bad pattern; `crates/pinax-links/src/relocate.rs`
  — `destination` and the stem check; `crates/pinax-pages/src/new.rs` — `stem_unique`;
  `crates/pinax-config/src/validate.rs` — where a config date is checked; `crates/pinax-lifecycle/src/version.rs` —
  the stamp; `crates/pinax-capture/src/log.rs` — `archives`
- **Refactor**: every behaviour but a year-0 config date's verdict stays, the black-box tests unchanged; it deletes
  the refusal-code macro, the three hand name tables and the test comparing two of them, the dead `ratio`, the second
  stem lookup and slug reader, the config's own date type, the stamp's own integer and capture's second folder lister.

### ST82: Tools first II: the command line, the harness, the clock and dstask

A refactor bundle of the composition root and the adapters it starts, with the harness every test runs through:

- The verbs: about twenty sites in `crates/pinax-cli/src/cmd/` write `pinax: {refusal}` and return its exit status by
  hand, and the "`<path>`: cannot be written (`why`)" loop over a write set is copied into each writer. Verbs return
  `Result<u8, Refusal>` and `cmd::run` prints a refusal once; one `apply` takes a write set; one refusal for
  "`<store>` is not a git repository" (`commit.rs` 51–57 and `hooks.rs` 38–43 build it twice).
- The config is loaded by `fields::names()` and `resolved::load` in seven places (`cmd/mod.rs` 128 and 137,
  `check.rs` 71 and 157, `config.rs` 28, `day.rs` 36, `hook.rs` 78): `Context::config()` and one over a snapshot.
  A named path read against the store three ways (`cmd/mod.rs` `in_store` 103 and `page` 113, `commit.rs`
  `store_path` 104–124): one `Context::store_rel`, each caller keeping its own refusal text.
- The harness: ten entry points over `Sandbox::command`, the stdin writer copied (`tests/src/lib.rs` `pinax` 360,
  `pinax_in` 365, `pinax_with_env` 371, `pinax_env` 382, `start` 392, `pinax_with_input` 419; `hooks.rs` `hook_in`
  111; `git.rs` `git_in` 13, `git_env` 45, `git_with_input` 97, `git_bytes_in` 121): one runner builder
  (program, cwd, environment, stdin), the old names one-line wrappers where callers are many. `copy_tree` (lib.rs 251)
  and `Sandbox::tree` (501) walk by hand, their comment saying no crate is worth adding: walkdir is already the
  workspace's. `assert_cmd` was weighed and left: the harness's worth is its sandbox, which it does not give.
- The clock: `LocalZone::from_tz` and `tzif` (`crates/pinax-clock/src/system.rs` 16–20, 48–82) port how the C
  library finds the zone from TZ, TZDIR and `/etc/localtime`, behind an uninhabited `ZoneError` (29, 145–151) the root
  unwraps (`root.rs` 432). jiff, already the clock's, does it with its `tz-system` and `tzdb-zoneinfo` features:
  `TimeZone::try_system()`, UTC when it fails; the unit tests keep their explicit TZ and TZDIR through
  `TimeZoneDatabase::from_dir` and `TimeZone::posix`, and the glossary's "TZ and TZDIR as the C library reads them"
  holds. jiff reads a POSIX rule before a zone file of the same name (`EST5EDT`), and the two agree; the clock's tests
  and the DST cases are the guard for the rest.
- dstask's tasks (`crates/pinax-dstask/src/parse.rs` 70–107) are walked out of a `serde_json::Value`: a
  `#[derive(Deserialize)]` task in the adapter, each element of the list deserialized alone so a non-object is still
  passed over, brain's `str(t.get(…))` (a number as its text, null as empty, brain.py 6616–6647) in one small
  deserializer for the text fields, the id an untagged enum.

Left out, each a few lines to do when its file is open for something else: one PATH lookup by `which`, one std
`Command` builder in pinax-exec, one civil-date conversion in the clock.

- **Size**: M: a bundle of swaps over the composition root, the harness and two adapters, none changing a behaviour;
  kept whole because each is mechanical and alone would pay a build's fixed cost for little.
- **Risk**: medium: `crates/pinax-cli/src/root.rs` is a medium trigger (the zone it unwraps), every black-box test
  runs through the harness's runners, and the clock's zone reaches every local date and the activity clock; the
  general reviewer reads that no verb's exit, stream or text moved.
- **Status**: open
- **Depends on**: ST81
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/clock.rs tests/tests/day_tasks.rs tests/tests/dstask.rs tests/tests/commit.rs tests/tests/harness.rs && scripts/dev check`
- **Contexts**: dstask adapter; clock adapter; Command line (composition root)
- **Read**: `crates/pinax-cli/src/cmd/mod.rs` — `Context` and `cmd::run`; `crates/pinax-cli/src/cmd/commit.rs` —
  `store_path` and the repository refusal; `tests/src/lib.rs` — the runners and the walks; `tests/src/git.rs` — git's
  runners; `crates/pinax-clock/src/system.rs` — the zone's discovery; `crates/pinax-dstask/src/parse.rs` — the task
  reader
- **Refactor**: every verb's output, exit and refusal stays, the black-box tests unchanged; it deletes the refusal
  printing and write-set loop copied into each verb, six copies of the config's load, two of the store path, nine of
  the harness's ten runners' bodies and its two walks, the clock's zone discovery and `ZoneError`, and dstask's hand
  walk of JSON.

### ST83: Tools first III: the git adapter asks once and parses each format once; git reads its own boolean

A refactor bundle of the git adapter, with the one fix its config swap makes:

- The git directory once: before every index operation (tracks, staged, add, staged text, listed, place, has
  staged, commit) `index_file` asks `rev-parse --absolute-git-dir` (`crates/pinax-git/src/index.rs` 37–41), and with
  a hook's index `own_index` asks again (`staged.rs` 187–200): about a dozen git processes a `pinax commit` for an
  answer a run cannot change. One cached `git_dir()` (with `--no-optional-locks`, so the activity clock can use it:
  today `repo.rs` 183–191 and a second copy in `activity_cache.rs` 21–28, filled by `history.rs` 125), asked by
  `checkout` (repo.rs 135–149) and `list` (staged.rs 207–212) too, and one `common_dir()` (`--path-format=absolute`,
  repo.rs 193–197); `hooks_dir.rs`'s own relative `common_dir` (21–27), which shadows the trait's, goes.
- One parser per format: git's NUL-separated path lists are split in seven places (`repo.rs` 177 and 237,
  `universe.rs` 41–47, `index.rs` 31–34, `remote.rs` 77–80, `objects.rs` 151–154, `staged.rs` 218 and 254): one.
  `entries` (repo.rs 104–111) and `records` (staged.rs 108–115) are the same ls-files/ls-tree record parser: one.
  `added_blobs` (objects.rs 68–80) reads `--raw -z` apart from `raw_changes` (history.rs 41–62), taking any field
  that starts with `:` as a record: it reads through `raw_changes`.
- One worker pool: `decrypt_all_by` (staged.rs 351–384) and `judge_all` (objects.rs 115–133) each split their work
  into eight and scope threads: one `parallel_map` (rayon is not worth a dependency for two callers), and `judge`
  (objects.rs 105–112) classifies what `plaintext_by` (staged.rs 314–338) reads. ST84 removes the third pool.
- A push's blobs (`PushRange::blobs`, objects.rs 184–219) are listed with every object, then typed by a second
  process, `cat-file --batch-check`, whose answers are parsed and checked for gaps:
  `git rev-list --objects --filter=object:type=blob --filter-provided-objects <range>` (git 2.32 on; the flake ships
  2.56) lists the blobs alone with their paths, and the second process, its parse and its `no answer for` error go.
- Python's `repr` three times (`crates/pinax-encryption/src/state.rs` `py_repr` 312–332 with its test,
  `crates/pinax-clock/src/fixed.rs` 143, `crates/pinax-pages/src/py.rs` `repr` 34): one in the kernel, which all three
  read; pages' is the one moved, since it writes store bytes.
- The fix: the crypt state reads `filter.git-crypt.required` from `config --get-regexp`'s values (repo.rs 152) and
  matches `true|yes|on|1` by hand (state.rs 144–145), so a key set with no value (`[filter "git-crypt"]` then
  `required`), which git reads as true, reads as not required, and the store is refused as if its filter were wrong.
  The adapter asks `git config --type=bool --get filter.git-crypt.required` (as repo.rs 279 already does for another
  key) and the probe gives a boolean. Its black-box test (tests/tests/encrypt_status.rs, beside the `false` and `yes`
  cases at 278–281) is red.

- **Size**: M: a bundle of swaps inside one adapter, with one fix in the encryption state it feeds; one reviewer
  holds them, since only the fix changes what a context decides.
- **Risk**: high: `crates/pinax-git/**` and `crates/pinax-encryption/**` are high triggers; the git directory found
  once decides which index every read of the commit gate uses, a hook's own index among them, and the filter's
  boolean is the crypt state every writer obeys.
- **Status**: open
- **Depends on**: ST82
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt_status.rs tests/tests/commit.rs tests/tests/check_staged.rs tests/tests/hooks.rs tests/tests/push_rules.rs tests/tests/activity_cache.rs && scripts/dev check`
- **Contexts**: Kernel; Pages; Encryption; git adapter; clock adapter
- **Read**: `crates/pinax-git/src/repo.rs` — the probes, `entries` and the config reads; `crates/pinax-git/src/index.rs`
  — `index_file`; `crates/pinax-git/src/staged.rs` — `own_index`, `records`, the decrypt pool;
  `crates/pinax-git/src/objects.rs` — `added_blobs`, `judge_all`, `PushRange::blobs`;
  `crates/pinax-git/src/history.rs` — `raw_changes`; `crates/pinax-encryption/src/state.rs` — the filter check and
  `py_repr`; `tests/tests/encrypt_status.rs` — the filter's cases
- **Refactor**: every behaviour but a valueless `filter.git-crypt.required`'s reading stays, the black-box tests
  unchanged; it deletes the repeated git-directory probes and `hooks_dir.rs`'s `common_dir`, six of seven NUL-list
  splitters, the second record parser and the second `--raw` parser, two of three worker pools, the `cat-file
  --batch-check` round trip and two of three `repr`s.

### ST84: Tools first IV: the gate's added lines from the two texts

The gate judges some rules on the lines a commit adds. The git adapter gets them by running `git diff --cached -U0
--textconv --full-index` in chunks of 200 pages, eight at once, each failing closed after 120 s, and parsing the
unified diff by hand (`crates/pinax-git/src/staged.rs`: `CHUNK` 69, `DIFF_LIMIT` 73, `hunk_lines` 118–129,
`sections` 132–144, `staged_diff` 388–419, `added_lines` 530–564), git-crypt's textconv running twice a page and the
read depending on the person's `diff.*` and textconv settings. The gate already holds each written page's staged
text (the snapshot decrypts it), and HEAD's plaintext comes through the decrypt the adapter already runs in parallel
(`plaintext`, `decrypt_all`, as `at_head` reads). The added lines are `similar`'s, already the workspace's through the
kernel's `difflib::changes` (29): its insertions and replacements between HEAD's text and the index's, a page HEAD
lacks all added, as now. The rule moves into the Gate (its `StagedTree::added_lines` port, `crates/pinax-gate/src/
ports.rs` 92–94, gives HEAD's texts instead), testable in memory, and the third worker pool goes with the diff waves.

- The verdicts are brain's (glossary, `pinax check --staged`) except where git's indent heuristic and similar's Myers
  diff place a run of identical inserted lines differently: the finding is the same, its `path:N:` may move by a line,
  a difference "The reference behaviour" allows.
- The published language changes, by David's yes of 2026-12-19 (AGENTS.md rule 7): the glossary's check paragraph
  (line 134) says the added lines come from HEAD's text and the index's, and drops `git diff --cached -U0
  --textconv`, "at most 200 pages a diff, each failing closed after 120 s" and the two staged-diff failures (`cannot
  read the staged diff of <path>: …` and `… git shows a page as binary (the git-crypt textconv did not run)`), keeping
  `<path>: does not decrypt (…)`; the staged tree's entry (line 24, "decrypted through textconv") says how it is read.
- The black-box test of a textconv that fails (`tests/tests/check_staged.rs` 446–460) is rewritten in the tests commit
  to the new behaviour, a textconv set to fail leaving the verdict as it was, and is red until the swap; the adapter's
  unit tests of the diff's sections and of a page git shows as binary (staged.rs 643–660) go with the code. G5's
  refusal of an attribute that switches the filter off (check_staged.rs 462–483) stays as it is.

- **Size**: S: one behaviour, the lines the gate counts as added, in the Gate and the adapter that feeds it, with its
  glossary lines.
- **Risk**: high: `crates/pinax-gate/**` and `crates/pinax-git/**` are high triggers, and it changes how the commit
  gate reads what a commit adds, and its published wording.
- **Status**: open
- **Depends on**: ST83
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/check_staged.rs tests/tests/commit.rs tests/tests/hooks.rs tests/tests/state_lint.rs && scripts/dev check`
- **Contexts**: Gate; git adapter
- **Commands**: `pinax check`
- **Read**: `crates/pinax-git/src/staged.rs` — the diff and its parse, and the decrypts; `crates/pinax-gate/src/ports.rs`
  — `StagedTree`; `crates/pinax-gate/src/staged.rs` — where the gate takes the added lines (113–116);
  `crates/pinax-kernel/src/difflib.rs` — `changes`, over similar; `docs/design/architecture/glossary.md` — the check
  paragraph (134) and the staged tree (24); `tests/tests/check_staged.rs` — the failing-closed tests (446–483)

### ST85: Tools first V: the unlock leaves its decrypted files' index to git

After decrypting a working file whose ciphertext is its index entry's blob, the unlock re-adds it through the clean
filter so that only its stat data changes, reads the index again, and puts back any entry that moved, with two
refusals of its own (`refresh`, `crates/pinax-encryption/src/unlock.rs` 327–366; the ports `re_add` and
`restore_entries`, `ports.rs` 76–81; the adapter's `update-index --stdin` and `--index-info`, `crates/pinax-git/src/
repo.rs` 259–268), as brain's does (brain.py 12918–13019). For those files, found as now by `hash_files(…, false)`,
`git checkout-index -f -u -- <paths>` writes the plaintext from the index blob through git's own smudge and refreshes
the stat data itself: nothing is cleaned again, so no entry can move, and the moved-entry branch, `restore_entries`
and both its refusals go. A file whose ciphertext differs from its index entry keeps the own-bytes `git-crypt smudge`
path; every `decrypted <path>` line stays, in the same order; a file that will not decrypt still stops the unlock with
its refusal, the files before it refreshed; and the heal of an interrupted unlock (`stale_plaintext`, 309–321) still
finds its files by `hash_files(…, true)` and refreshes them the same way.

- The published language changes in one place (rule 7): the glossary's unlock paragraph (line 82) drops the two
  refusals of a re-add that moved an entry (brain's, which cannot occur once nothing is re-added) and says the files
  are refreshed by `git checkout-index`; a refresh git refuses keeps its refusal, `the files are decrypted, but git's
  index could not be refreshed: <why>`.
- The epic's riskiest swap, built last and alone: the unlock is the flow with most to lose (a file left as
  ciphertext, or plaintext staged for a commit), built and reviewed in ST22 and ST23. Its guard is the unlock's
  black-box tests as they stand (`tests/tests/unlock.rs`: a resumed unlock, a file whose ciphertext is not HEAD's, a
  linked worktree, a wrong key; `tests/tests/auto_unlock.rs`), unchanged.

- **Size**: S: one behaviour, how the unlock leaves its files' index entries, in the encryption context and the git
  adapter.
- **Risk**: high: `crates/pinax-encryption/**` and `crates/pinax-git/**` are high triggers, and it changes how every
  unlock writes the plaintext and the index of a person's encrypted store.
- **Status**: open
- **Depends on**: ST84
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/unlock.rs tests/tests/auto_unlock.rs tests/tests/encrypt.rs && scripts/dev check`
- **Contexts**: Encryption; git adapter
- **Read**: `crates/pinax-encryption/src/unlock.rs` — `resmudge`, `stale_plaintext` and `refresh` (255–366);
  `crates/pinax-encryption/src/ports.rs` — `re_add` and `restore_entries`; `crates/pinax-git/src/repo.rs` — their
  adapter; `docs/design/architecture/glossary.md` — the unlock paragraph (82); `tests/tests/unlock.rs` — the guard
- **Refactor**: every unlock's files, index, output and exit stay, the unlock's black-box tests unchanged; it deletes
  the re-add, the index read after it, `restore_entries` and the two refusals of a moved entry, with their unit test.
