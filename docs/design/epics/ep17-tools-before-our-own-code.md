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
a refactor. Beside the open stories of EP11 to EP15, each conflicts where both change the same crate's modules; each
conflict is a rebase, as every pair of lanes has had, never a wrong result. By crate, with the open stories that
touch each when this was written (any later story that touches the crate conflicts the same way):

- ST81: pinax-kernel's dates (ST32 adds months), pinax-pages' `new.rs` and pinax-links' `relocate.rs` (ST31's
  `new --series` and `mv --neutral`), pinax-config's dates (ST34 reads `reviews.anchor`; build ST81 before it),
  pinax-lifecycle's `version.rs` (ST35 and ST37 read the stamp), pinax-capture. It runs beside a story that changes
  none of them (ST27, ST28, ST29, ST30, ST33).
- ST82: pinax-cli's `cmd/` and the harness (`tests/src/`), which every story adding a verb or a test helper changes,
  pinax-clock (ST27's `fetched_at`, ST29's local slots) and pinax-dstask: run it in a lane alone, between stories.
- ST83: pinax-git's probes, listings and `objects.rs` (ST27's remote state, ST30's `DirProbe`, ST33's HEAD texts,
  ST35's sync, ST24's `RepoSetup`), pinax-encryption's `state.rs`, and the kernel and pinax-pages for `repr`. It
  runs beside ST28, ST29, ST31, ST32 and ST34.
- ST84: pinax-git's `staged.rs` and pinax-gate (ST33's prepend-only successors in check --staged). It runs beside
  the other open stories.
- ST85: pinax-encryption's `unlock.rs` and pinax-git's `repo.rs` (ST44's clone and unlock, ST24's init). It runs
  beside EP12 to EP14's stories.

## When it is done

The landed code uses git, the standard library and the workspace's crates wherever they do the job: the git adapter asks
each question once a run and parses each of git's formats once, the gate's added lines come from the two texts it holds,
the unlock leaves its index to `git checkout-index`, and the command line, the harness, the clock and dstask's reading
are each written once over a library; the gate decrypts each staged page once a check, and pattern matching runs on its
library's fast engines. Every black-box test passes unchanged, except those the gate's swap rewrites, and a store whose
`filter.git-crypt.required` is set with no value reads as git reads it.

## Acceptance criteria

- **AC1** `check`: (ST81) Every black-box test passes, unchanged, after the content contexts' swaps; what each swap
  deletes is ST81's Refactor field, which the general reviewer judges against the diff.
- **AC2** `test`: (ST81) A config date the kernel's Date cannot hold (year 0, which Python's `date` cannot hold
  either) gets brain's verdict on it.
- **AC3** `check`: (ST82) Every black-box test passes, unchanged, no file under `tests/tests/` edited, after the
  command line's, the harness's, the clock's and dstask's swaps; what each deletes is ST82's Refactor field, which the
  general reviewer judges against the diff.
- **AC4** `check`: (ST83) Every black-box test passes, unchanged but for the filter's new case (AC5), after the git
  adapter's swaps; what each deletes is ST83's Refactor field, which the general reviewer judges against the diff.
- **AC5** `test`: (ST83) `filter.git-crypt.required` reads as git reads it: set with no value it is true, so the store
  is not refused for it; `false` and unset still refuse with `filter.git-crypt.required is not true`.
- **AC6** `test`: (ST84) The gate's added lines come from HEAD's text and the index's, so reading them no longer
  depends on the textconv: a textconv that fails leaves `pinax check --staged`'s verdict as it was, and a modified
  page's added lines and a page HEAD lacks (every line added) are judged as before. A `diff.git-crypt.textconv`
  that names no git-crypt still makes the store Locked, and G1 still refuses it (`tests/tests/encrypt_status.rs`
  273–274). The glossary's check paragraph says so.
- **AC7** `check`: (ST85) Every black-box test of the unlock passes, unchanged, after its refresh is left to
  `git checkout-index`; what it deletes is ST85's Refactor field, which the general reviewer judges against the diff.
- **AC8** `doc`: (ST85) The glossary's unlock paragraph says the decrypted files are refreshed by
  `git checkout-index` and no longer lists the two refusals of a moved entry.
- **AC9** `check`: (ST107) Every black-box test of the gate, the commit, the hooks and the procedures passes,
  unchanged, after the gate decrypts each staged page once a check and the git adapter asks each question once an
  invocation; what it deletes is ST107's Refactor field, which the general reviewer judges against the diff.
- **AC10** `person`: (ST107) ST104's count of the git processes the black-box suite starts falls by 30% or more
  against the run before ST107 (a count, the same on every machine), as the gate's report shows.
- **AC11** `check`: (ST109) Every black-box test passes, unchanged, once the commands that read every page's links and
  states run on the matching library's fast engines; that the build takes each engine it needs, with the reason for any
  feature it leaves out beside it, is for the general reviewer to judge against the diff.
- **AC12** `person`: (ST109) On a copy of a store of about 200 pages, `day`, `check`, `health` and `review` each run
  in a tenth of the instructions they took before ST109 or fewer, counted by instructions so the machine's load does
  not move it.

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from.

The audits of 2026-12-19, by area (adapters, content, workflow, tooling), and David's decisions on them that day: the
gate's diff swap (ST84) is accepted with its glossary change. Each story is a refactor (index.md, the Refactor field and
"Slicing"), built through the loop once ST78 gives it a path, except ST84, which changes the published language, and
the fixes the swaps themselves make (ST81's year-0 date, ST83's valueless boolean), each with its red test. Considered
and kept, each with the reason a tool cannot meet: the frontmatter codec, Python's whitespace and `repr`, strict dates,
`UtcOffset`'s display, the wikilink and verbatim rules, directory cells, `PINAX_NOW`'s grammar, `cat-file --batch
--filters` for decrypts (it would run git-crypt serially and lose each blob's verdict), gix or git2 in place of git,
and the hook shims (the hook protocol).

## Stories

### ST81: Tools first I: the content contexts' own code swapped

A refactor bundle, its swaps in the contexts of pages and their configuration, each a few lines, judged together
because each is too small for a build of its own and all keep every behaviour:

- strum for the hand-kept name tables, as pages and attention already do: `RefusalCode`'s `refusal_codes!` macro
  (kernel `refusal.rs` 7–28) by `VariantArray`, `IntoStaticStr` and `Display`; `Switch`'s three copies of
  auto/on/off and the test comparing them (config `switches.rs` 19–41, 88–97, rule 4) by `EnumString`,
  `IntoStaticStr` and `VariantNames`, lowercase, and `ContextSwitch::ALL` by `VariantArray`; `PerPage::name` (links
  `inherit.rs` 33–44) by `IntoStaticStr`, snake case. Kernel, config and links gain strum, already the workspace's.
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

- **Size**: M: a bundle of small swaps in six contexts, each a few lines; two move a verdict, the year-0 config date
  (to brain's) and the pattern caches (a broken constant pattern fails loudly where it turned its check off), and the
  rest move none; one build because each alone would pay a build's fixed cost for a few minutes' work.
- **Risk**: medium: no path of it is a trigger, and it is raised, judged, by the verdicts it moves (the year-0 date, the
  pattern caches, which decide two checks) and by the stamp, which the commit gate's skew guard and `pinax version`'s
  exit read; the general reviewer reads that each other swap keeps its verdicts.
- **Status**: done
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
  (program, cwd, environment, stdin), every old name kept as a one-line wrapper over it, so no file under
  `tests/tests/` changes (the gate refuses a refactor that edits one). `copy_tree` (lib.rs 251)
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
- **Status**: done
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
  `universe.rs` 41–47, `index.rs` 31–34, `remote.rs` 77–80, `objects.rs` 176–179, `staged.rs` 218 and 254): one.
  `entries` (repo.rs 104–111) and `records` (staged.rs 108–115) are the same ls-files/ls-tree record parser: one.
  `added_blobs` (objects.rs 93–105) reads `--raw -z` apart from `raw_changes` (history.rs 41–62), taking any field
  that starts with `:` as a record: it reads through `raw_changes`.
- One worker pool: `decrypt_all_by` (staged.rs 351–384) and `judge_all` (objects.rs 140–158) each split their work
  into eight and scope threads: one `parallel_map` (rayon is not worth a dependency for two callers), and `judge`
  (objects.rs 130–137) classifies what `plaintext_by` (staged.rs 314–338) reads. ST84 removes the third pool.
- A push's blobs (`PushRange::blobs`, objects.rs 216–255) are listed with every object, then typed by a second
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
- **Status**: done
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
ports.rs` 93–95, gives HEAD's texts instead), testable in memory, and the third worker pool goes with the diff waves.

- The verdicts are brain's (glossary, `pinax check --staged`) except where git's indent heuristic and similar's Myers
  diff place a run of identical inserted lines differently: the finding is the same, its `path:N:` may move by a line,
  a difference "The reference behaviour" allows.
- The published language changes, by David's yes of 2026-12-19 (AGENTS.md rule 7): the glossary's check paragraph
  (line 134) says the added lines come from HEAD's text and the index's, and drops `git diff --cached -U0
  --textconv`, "at most 200 pages a diff, each failing closed after 120 s" and the two staged-diff failures (`cannot
  read the staged diff of <path>: …` and `… git shows a page as binary (the git-crypt textconv did not run)`), keeping
  `<path>: does not decrypt (…)`; the staged tree's entry (line 24, "decrypted through textconv") says how it is read.
- The black-box test of a textconv that fails (`tests/tests/check_staged.rs` 446–460) is rewritten in the tests commit
  to the new behaviour, a textconv set to fail leaving the verdict as it was (one that names no git-crypt still
  makes the store Locked, which G1 refuses before any read, `encrypt_status.rs` 273–274), and is red until the swap;
  the adapter's unit tests of the diff's sections and of a page git shows as binary (staged.rs 643–660) go with the
  code. G5's refusal of an attribute that switches the filter off (check_staged.rs 462–483) stays as it is.

- **Size**: S: one behaviour, the lines the gate counts as added, in the Gate and the adapter that feeds it, with its
  glossary lines.
- **Risk**: high: `crates/pinax-gate/**` and `crates/pinax-git/**` are high triggers, and it changes how the commit
  gate reads what a commit adds, and its published wording.
- **Status**: done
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
- **Status**: done
- **Depends on**: ST84
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/unlock.rs tests/tests/auto_unlock.rs tests/tests/encrypt.rs && scripts/dev check`
- **Contexts**: Encryption; git adapter
- **Read**: `crates/pinax-encryption/src/unlock.rs` — `resmudge`, `stale_plaintext` and `refresh` (255–366);
  `crates/pinax-encryption/src/ports.rs` — `re_add` and `restore_entries`; `crates/pinax-git/src/repo.rs` — their
  adapter; `docs/design/architecture/glossary.md` — the unlock paragraph (82); `tests/tests/unlock.rs` — the guard
- **Refactor**: every unlock's files, index, output and exit stay, the unlock's black-box tests unchanged; it deletes
  the re-add, the index read after it, `restore_entries` and the two refusals of a moved entry, with their unit test.

### ST107: Tools first VI: the gate reads each staged page once, and Pinax asks git each question once

The profile of the black-box suite (2026-12-21) counted what a run of Pinax asks git: git's batch object reader
started 846 times, its comparison of the working tree with the index 643 times and git-crypt's filter configuration
read 591 times over the suite, many within one invocation; and the gate's check of a staged tree read each page about
ten times through git's filtered read, one process each and through it one git-crypt process each, so a commit of 201
pages started about 2,400 processes. These are the questions the git adapter still asks again, in its reading of a
staged tree and of the repository's state.

- Within one invocation, Pinax asks git each question once while nothing it did could change the answer (AC9, AC10).
- The gate decrypts each staged page once per check, however many of its rules read it, each page keeping its own
  verdict: a page that does not decrypt is named as it is today. The decrypts stay one git-crypt run per page, as EP17's
  Reference keeps them (a batched filtered read would run git-crypt serially and lose each page's verdict); what goes
  is reading the same page again.
- Every verdict, refusal, message, exit code and `--json` output stays as it is: the gate's and the commit's black-box
  tests (`tests/tests/check_staged.rs`, `commit.rs`, `hooks.rs`, `procedures.rs`) unchanged.

Expectations, by ST104's measure on one machine: the black-box suite's git processes −30% or more (counted, the same on
every machine), and its CPU −10%.

- **Size**: M: one concern, the git questions a run of Pinax asks, across the git adapter and the gate.
- **Risk**: high: `crates/pinax-gate/**` and `crates/pinax-git/**` are high triggers, and it changes how every commit's
  staged tree is read and checked.
- **Status**: done
- **Depends on**: ST106
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/check_staged.rs tests/tests/commit.rs tests/tests/hooks.rs tests/tests/procedures.rs && scripts/dev check`
- **Contexts**: Gate; git adapter
- **Refactor**: every command's output, refusals and exits stay, the black-box tests unchanged; it deletes the repeated
  reads and the per-page filtered reads a batch replaces.

### ST109: Tools first VII: reading every page's links costs a tenth of what it does

The commands that read every page's links and states run no faster than brain's. A trial on a copy of a real store (192
pages, 2.3 MB, 2026-12-21) measured `day` at 3,529 million instructions and 782 ms against brain's 2,197 million,
`check` at 5,498 million, `health` and `review` at about 3,530 million and `q` at 1,063 million. A profile put three
quarters of `day`'s CPU in pattern matching, on the slowest of the matching library's engines, as the workspace builds
the library today; the same build with the library's own fast engines took `day` to 234 million instructions and 180
ms and `check` to 370 million, every output the same.

Expectations: `day` about −75% wall and −93% instructions on a store of 200 pages; every command that reads every
page's links (`check`, `health`, `review`, `day`) alike; a commit's gate faster in proportion to the pages it reads.

- **Size**: XS: one behaviour, how much the commands that read every page's patterns cost, from one build setting.
- **Risk**: low: no trigger's paths; the matching library returns the same matches whichever of its engines runs, and
  the black-box suite holds every pattern's results.
- **Status**: done
- **Depends on**: none
- **Open decisions**: none
- **Done when**: `scripts/dev check`
- **Contexts**: Links; Pages; Promises
- **Refactor**: every command's output, refusals and exits stay, the black-box tests unchanged; it deletes nothing, the
  library's own engines in place of its slowest.

### ST152: Tools first VIII: the browser tests drive Playwright through its Rust bindings

The web app's tests reach their browser by a maintained library in place of a program and messages of our own, as D-058 says, and the declaration lets the tests' part do so.

- **AC152a** `check`: the program and the messages of our own are gone, and every black-box test passes with its text unchanged, each with a browser of its own as before.
- **AC152b** `check`: tests of the harness hold what the trial met: a text to evaluate that is the name of a function is read and never called; the last answer the page had is among what was heard; a clock let run
  past a timer that repeats fires it each time it is due. They pass before the swap and after it.
- **AC152c** `check`: the declaration grants the tests' part the loopback socket and the asynchronous runtime, for the browser's library and for the requests a test makes with no browser, and grants them to no crate of the product it did not have them for.
  The generated bans and the reason they print say so.
- **AC152d** `check`: nothing is downloaded when the library is built or run: the browser and Playwright's driver are the ones the flake and the web app's lock pin.
- **AC152e** `doc`: AGENTS.md says how the tests reach the browser, and D-043 that what it keeps in the web server adapter alone is so for the product's crates.

- **Size**: S: one swap in the tests' harness and what the declaration must grant for it.
- **Risk**: high: every test of the web app runs through it, and the declaration changes; nothing of the product does.
- **Status**: done
- **Depends on**: ST141
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/web_live.rs tests/tests/web_session.rs tests/tests/web_pictures.rs && scripts/dev check`
- **Contexts**: Build and verification
- **Refactor**: every test keeps its text and what it proves; it deletes our own link to Playwright, the program and the messages it is sent.

### ST200: Tools first IX: a test of the web app waits for what it checks, by the library's own checks

A build is no longer held up by a test that looked at the page a moment too soon, and a test written so again fails the check, here and in CI.

At least seven tests of the browser failed now and then on 2026-12-26, most on a busy machine, and each cost builds another round. None waits on time, which is refused already. They do not wait at all: on that day the web app's tests read the page at one instant in 636 places, about 300 of them straight into an assertion, and pressed keys in 345, sent to whatever had the focus. The library that drives the browser has checks that look again until they hold or a limit passes, for the text, the value, the count, the focus and the address, and none is used.

- **AC200a** `check`: what a test says of the page, its text, a list's items, a value, a count, the focus, the title, the address, is said by a check that waits, made of the library's where it has one. A failure says what was wanted and what the page had last.
- **AC200b** `check`: a key and typed text name the field, the box or the part of the page they are for, and are sent once it has the focus.
- **AC200c** `test`: a test that reads the page at one instant, or sends a key that names nothing, fails `scripts/dev check`, which CI runs, by the same generated bans that refuse a sleep, with the reason and what to write instead. A tree with one of each is refused, and the harness's own tests pass.
- **AC200d** `doc`: where one instant is what is meant, the place says why, in the lint's own way of allowing it once, never for a file as a whole. That something did not happen is said after a sign that it would have by then, which the test waits for. That something is so at once keeps its instant, so that no wait hides a fault. The reviewers judge these places, listed in the change.
- **AC200e** `check`: no test is deleted, and none proves less than it did.
- **AC200f** `test`: `scripts/dev test --repeat <n> <path>…` runs each test n times and says of each that failed how often it did. It fails when one did. AGENTS.md's line for the command has it.
- **AC200g** `doc`: every test that opens a browser, those of the site and its videos among them, passes 50 times of 50 with every core of the machine at work. What fails is put right at its cause: in the test, in the harness, or in the app when the fault is the app's, with a test that shows it. The change's description says that the 50 runs were made on its last version, how long they took, and each test put right with its cause.
- **AC200h** `doc`: AGENTS.md's rule 9 says that a test waits for what it checks, and how one is written that may not.

- **Design**: none: nothing a person sees changes, but where the app is found at fault
- **Size**: M: one edit of one kind in the fifteen or so files of the browser's tests, which the bans find one by one. The bans cannot come first, since they refuse every place that is left, nor last, since tests written meanwhile would be left out.
- **Risk**: medium: it changes how every test of the web app checks, where a slip makes one prove less, and the generated bans. The product changes only where a fault is found.
- **Status**: done
- **Depends on**: ST197, ST198
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test/dev-check.test.mjs tests/tests/archcheck.rs tests/tests/browser.rs tests/tests/web.rs tests/tests/web_change.rs tests/tests/web_changed.rs tests/tests/web_day.rs tests/tests/web_design.rs tests/tests/web_find.rs tests/tests/web_lists.rs tests/tests/web_live.rs tests/tests/web_meeting.rs tests/tests/web_page.rs tests/tests/web_person.rs tests/tests/web_pictures.rs tests/tests/web_privacy.rs tests/tests/web_reviews.rs tests/tests/web_session.rs tests/tests/web_tasks.rs tests/tests/web_walk_inbox.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST214: Tools first X: what is long is split, and what nothing uses, or React's rules refuse, is caught

A build reads less to change one thing, two builds meet in the same file less often, and what grew long unseen until now is named by a tool or asked about at a retro. A mistake with React's hooks, or a promise nobody waits for, fails the check before a person meets it.

D-086 has the evidence, the limits and what was turned down. Nothing a person or an agent sees of Pinax changes: no command, output, screen or file of a store. It has no Refactor field, since tests change files.

- **AC214a** `test`: `scripts/dev check` fails when a context's `reads` names a module of another context that has a crate and no file of the first's crate imports it, and names the context and the module. A tree with one such module is refused, one where a test alone imports it passes, a read of or by a context with no crate is not asked about (the web server's of the web app's built files stays), and the project's own declaration passes with those nothing uses taken out.
- **AC214b** `check`: no function that puts the briefing together is over the limit, and what it says is unchanged. Every test of the day, the review, the health, the notifications and the session's start passes as it is, its golden outputs byte for byte.
- **AC214c** `test`: a function of the product's code over 150 lines fails clippy, by clippy's own lint, in a context's crate, an adapter's and a tool's alike, at that one limit. A tree with one in a context and one in an adapter is refused for each, a function of 120 lines passes in both, and so does a test of 160. The bans of each crate stay as they are. No function is let off by an exception.
- **AC214d** `test`: the lint of the web app refuses a hook called under a condition, an effect that leaves out something it uses, and a promise neither awaited, handled nor marked as let go. A tree with one of each is refused for each, its file and line named, and the app passes with none let off. The change's description says how long the check of the web app took before and after on the same machine.
- **AC214e** `check`: the four longest files of the browser's tests are split by what they are about: changes to work, finishing a task, and what the other windows see; the meeting's page, and its notes and closing; a session's start and lists, its moves and end, and its large view and keys; a page's text, what is beside it, and its sections and lists. None is over 1,500 lines. What two of them need is in the harness, once.
- **AC214f** `doc`: each test of those files keeps its name and its text, but for the names of the helpers that moved. The change's description says so by a comparison made before and after: the same tests by name, none added, lost or left unrun, and each text that differs, listed. The times that balance CI's shares follow each test to its new file, so the shares stay as even as they were.
- **AC214g** `test`: the tally lists, under a decision of its own, each file of code written by hand that is over 1,000 lines, or over 1,500 for the tests, the loop and the scripts, with its lines, its limit and how many merges changed it since the last retro, the longest first. Generated files and documents are not counted, and with none over it says so. Nothing else warns of it: no gate, no check.
- **AC214h** `test`: a retro is asked about the files listed, as it is asked its other questions, and answers each by a proposal to split it or by why it stands whole. An answer that leaves one out is not recorded. One said to stand whole is listed apart with its reason, and asked about again only once it has grown by a quarter since. A retro with none to judge is not asked.
- **AC214i** `doc`: AGENTS.md has the limit of a function, the lint's three rules, that a read nothing uses is refused, and that a long file is a retro's question. The loop's README has the measure and the question.

- **Design**: none: nothing a person sees changes
- **Size**: M: two outcomes, that what is long or unused is put right and named from now on, and three rules of a lint the app passes already, too small for a build of their own and in the same checks. The tests' files move whole and a comparison shows it, so what a reviewer reads closely is small: one function, one check, the limit and the generator that writes it, three lint rules, one list of the tally and one question.
- **Risk**: high: every crate's generated bans gain the limit, those of the gate, the commits and the encryption among them, where a slip of the generator would lift a ban, though no code of theirs changes. It takes from the declaration and adds to its check, to the lint and to the loop's tally, and it moves about 11,000 lines of tests, where one lost would not show. What the briefing says is held by its tests, which do not change.
- **Agreed**: 2026-12-29, D-086
- **Status**: done
- **Depends on**: ST213
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/archcheck.rs tests/tests/day.rs tests/tests/day_tasks.rs tests/tests/day_state.rs tests/tests/meet_day.rs tests/tests/review.rs tests/tests/health.rs tests/tests/notify.rs tests/tests/session_hooks.rs tests/tests/design_checks.rs tests/tests/web_change.rs tests/tests/web_change_tasks.rs tests/tests/web_change_windows.rs tests/tests/web_meeting.rs tests/tests/web_meeting_notes.rs tests/tests/web_session.rs tests/tests/web_session_moves.rs tests/tests/web_session_large.rs tests/tests/web_page.rs tests/tests/web_page_beside.rs tests/tests/web_page_sections.rs .claude/skills/pinax/test/tally.test.mjs .claude/skills/pinax/test/retro.test.mjs .claude/skills/pinax/test/retro-questions.test.mjs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Web app (the browser's side); Build and verification
