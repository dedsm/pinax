# Pinax glossary — the published language

One line per term that crosses contexts or clashes. Owner in brackets.

## Terms
- **store** — the git repository Pinax manages; chosen by --store PATH (before the verb; absolute, `~` expanded; empty refused with `pinax: --store needs a path`) > PINAX_DIR (empty means unset) > ~/pinax; --store over a PINAX_DIR naming another store warns `warning: --store PATH wins over PINAX_DIR=VALUE`. [cli]
- **page** — a markdown file with frontmatter in a bucket; the unit everything else refers to. [Pages]
- **slug / stem** — a page's filename without .md; stems are store-unique. A *slug* may carry subdirectories (`resources/x/y`). [Pages]
- **page ref** — how a page is named to the user: a bare stem unless ambiguous, else a store path. [Pages]
- **bucket** — top-level page directory (goals, projects, areas, mocs, archive, resources). [Pages]
- **kind / status** — page enums (goal…moc / idea…archived). Not the same as *crypt state* or *source state*. [Pages]
- **attention (field)** — focus | tracking on a page. Clash: **Attention (context)** is the day/health/review context. [Pages]
- **shape** — a tag that gives a page extra rules (person, org, event, digest, series, perf-review, evidence). [Pages; series/perf-review/evidence interpreted by Meetings]
- **field registry** — the single declaration of every frontmatter field; validation, coercion, help and docs derive from it. [Pages]
- **live work** — work kinds with status active or blocked. [Pages]
- **milestone** — a `- [ ] YYYY-MM-DD — text` line in a page body. [Pages]
- **horizon** — a goal's time frame; drives index grouping and horizon findings. [Pages]
- **wikilink** — `[[target]]` / `[[target|label]]`; ignored inside a **verbatim span** (code fence, inline code, HTML comment). [Links]
- **parent / ancestor / inherit** — the reference graph; inheritable fields resolve up the parent chain. [Links]
- **generated region / generated file** — the region of index.md (and other mocs) between the marker lines, which pinax reindex rewrites; generated files: index.md, people.md, orgs.md, meetings.md. [Links; meetings.md by Meetings]
- **relocation** — `mv`: rename/move with link rewrite. [Links]
- **finding** — {error|warning, rule, path, line, message}; every context contributes them through FindingSource. [Kernel]
- **verdict** — the gate's ordered findings plus exit status. Clash: "check" is the command, the gate is the rule set. [Gate]
- **staged tree** — the index as the gate sees it (decrypted through textconv, fail closed); **added lines** — the only lines some rules judge under --staged. [Gate]
- **G1–G7 / P1** — gate rule ids (store state, plaintext/mode, decrypt, fixed bytes, attribute sources, generated message, conflict markers / pre-push). [Gate]
- **crypt state** — Off | Plain | Locked | Unlocked (+ remedy). Clash: not page status, not dstask source state. [Encryption]
- **fixed files / released blob** — files whose bytes Pinax dictates; released blob ids (brain's included) stay valid forever. [Encryption]
- **refusal** — a typed RefusalCode + message; exit 1. [Kernel; codes raised by owners]
- **command class** — writer | page reader | contract read | other; decides refusals by crypt state. [Encryption table, cli classifies]
- **write-set** — the complete set of files a writer will change, computed before writing (brain's "plan"). [Pages; commit write-set: Commits]
- **mechanical commit** — subject `pinax sync: …` / `pinax rotate-log: …` or trailer `Pinax-Mechanical: true` (brain forms recognised); ignored by the activity clock. [Kernel message language]
- **hook / shim** — the four git hooks and the tiny script that execs `pinax hook <name>`. [Commits]
- **activity / activity clock** — date of the last substantive change of a page. Clash: not the **fixed clock** (test seam). [Activity]
- **quiet / quiet days / threshold** — days without activity versus the resolved threshold. [Attention]
- **limit** — max pages per group (focus/active/tracking). [Attention]
- **item** — one entry in day sections (page, milestone, task, meeting, review). Clash: capture's `item` key (a task reference). [Attention]
- **pick / reason / flag** — the ranked shortlist, why each is there, the item markers. [Attention]
- **token** — a health signal {key, class store|workload, count, detail, remedy}. [Attention]
- **briefing** — the computed state behind day, health and review. [Attention]
- **capture / inbox** — raw/inbox/ capture files. Clash: the out-of-scope `inbox` read model; Pinax has no inbox command. [Capture]
- **raw** — raw/ notes, immutable once committed; **digest** — a resource page summarising a raw file (`digest_of`). [Pages rule, Capture writes]
- **log entry** — `- YYYY-MM-DD — text` in log.md, newest first; **rotate** — moving old entries to yearly archives. [Capture]
- **config key / layer / machine key / retired key** — registry entry; default < pinax.toml < local.toml; local-only keys (tasks.enabled, session.agent) and machine keys (notify.*, activity.budget_seconds, hooks.warm), which a store's local.toml table may set; retired keys (brain's ui.*), accepted with `warning: FILE: KEY: retired, ignored — …` and setting nothing. [Configuration]
- **local.toml** — this machine's configuration: `$XDG_CONFIG_HOME/pinax/local.toml` (`~/.config/pinax/local.toml` when XDG_CONFIG_HOME is unset or empty), holding `[stores."<absolute store path>"]` tables; a table applies to the store its path names once trailing slashes are dropped and symlinks resolved. [Configuration, read by the fs adapter]
- **context switch** — contexts.meetings / contexts.workspaces = auto|on|off. [Configuration]
- **promise / task / owed / waiting / person tag** — dstask tasks Pinax reads; owed = you owe, waiting = owed to you; person tag links a task to a person page. [Promises]
- **workspace / claim / snooze** — a directory identity; a page claiming it; a suppressed suggestion. Clash: `track` (claim) vs attention value tracking. [Workspaces]
- **series / meeting / topic** — recurring meeting, one occurrence, an agenda line (carried/struck/ticked). [Meetings]
- **neutral id / sensitive** — `n-xxxxxx` stem for pages about people; such pages are never named in paths. [Meetings]
- **evidence line / perf review / review cycle / review window** — [Meetings]. Clash: the `review` command is the weekly briefing (Attention), not a perf review.
- **version stamp / skew** — .pinax-version; store version ≠ cli version. [Lifecycle]
- **manual** — AGENTS.md, CLAUDE.md, .agents/rules/** shipped into the store. [Lifecycle]
- **sync / migration / adoption** — bring a store to v23; mechanical vs judgment migration; taking over a brain v22 store. Clash: not git sync. [Lifecycle]
- **contract / StoreHead** — versioned JSON document pinax.<view>/N; its head {schema, date, generated_at, store}. [Views]
- **fixed clock** — FixedClock chosen at the composition root when PINAX_NOW is set; the only test seam. [Clock adapter/cli]

## Published language (pinned)

Each part below is owned where its code is: the declaration's `published` key names, for every context that holds a
share of a part (an adapter's included), the paths that hold it, and archcheck holds those paths to the files (D-005).
A change to one of them updates this file (AGENTS.md rule 7). The parts themselves are declared once, archcheck's
`Part`, and listed with their words in the loop's table (`.claude/skills/pinax/loop/declaration.json`, `parts`).

### Command-line surface
pinax check [paths] [--staged] [--strict] [--commit-msg F] [--pre-push] · reindex [--check] [--staged] · links [--to P] [--strict] [--json] · mv P DEST [--neutral] [--event] [--parent P] · q [--status --kind --tag --overdue --due-before --due-within --attention --stale --unverified --all --under --json] · review [--since N] [--stale N] [--log N] [--json] · new KIND [SLUG] [--title --status --attention --summary --next --due --horizon --parent --tags --person --org --event --digest-of --series --with --cadence --grace-days --dstask-tag --perf-review --evidence --subject] · set P FIELD VALUE · unset P FIELD · done P · tag P (+t|-t)… · normalize [paths] · capture TEXT [--text --title --about --item --from] · log [MSG] [--for P] · rotate-log [--threshold --keep --force] · day [--json] [--full] [--no-dstask] · health [--stale --no-fetch --json --class --hook --notify] · notify [--claim] [--status] · activity [--warm] [--json] · config [--page P] [--json] [--defaults] [--check] · meet REF [--date --topic --prep --list --series --json] · evidence [WORDS] [--page --from --date --list --json] · perf [REF] [--write --json --list --new] · sync [--dry-run] · version [--stamp] · today · commit -m MSG [--log E] [paths] [--paths-from-stdin] · hooks [--install|--check] · hook NAME [args] · init [DIR] [--gpg-key K|--no-gpg] · clone URL [DIR] [--key-file F] · encrypt [--status|--unlock|--lock|--verify-key|--repoint|--deep] [--json] [--key-file F] · where [--dir D] [--json] [--hook] [--session S] [--all] · track P [--dir --subdir] · ignore [--dir --subdir] · snooze [--dir --subdir --days N] · global --store PATH.
Removed from brain: ui, pages, page, inbox, module, do, tick, edit, capture --module/--commit/--drop/--json. Flag prefix abbreviation is not accepted.

### Exit statuses
0 success · 1 refusal (any RefusalCode), check errors, health tokens present, version skew, notify error · 2 usage error, internal error · 3 notify: no slot due.

### Refusal codes (kernel::refusal::RefusalCode)
NoStore, NotARepository, StoreLocked, StorePlain, UnlockInProgress, KeyUnavailable, NotFound, Ambiguous, InvalidSlug, PageExists, StemClash, NoFrontmatter, InvalidPage, FieldNotSettable, BadValue, ContextOff, ConfigInvalid, VersionSkew, DirtyTree, ForeignStaged, PlaintextStaged, NothingToCommit, FixedClockCommit, RealStoreGuard, GateFailed, MissingArgument. Messages keep brain v22's text with the renames below.

### Store format v23
= brain v22 with: pinax.toml, .pinax-version = 23, pinax markers/messages/marks, manual text renamed. The fixed `.gitattributes`'s comment names pinax (`# pinax: every file is encrypted with git-crypt except the three below. Written by pinax; do not edit.`, blob 7f8ae4d0); `.gitignore` and `.git-crypt/.gitattributes` keep brain's bytes, and every form a released CLI wrote (brain's included) stays a released blob. Paths, frontmatter grammar, buckets, raw/, raw/inbox/, log.md, workspaces.md, mocs/* and .gitkeep text unchanged.

### Version
`pinax version` prints one line, `cli v23, store <shown>`: `vN` when the working `.pinax-version` reads as a whole number (Python's `int` in base 10, as brain reads it: whitespace around it dropped, an optional sign, ASCII digits with single underscores between them, leading zeros allowed, any size), `unknown (locked)` when it is still git-crypt's ciphertext (it starts with `\0GITCRYPT\0`), and `unstamped` otherwise (no store, no stamp, a stamp that cannot be read, is not UTF-8 or is not a number). It exits 0 only when the store's version is 23, and 1 otherwise (version skew, unstamped, locked).

### Encryption state
`pinax encrypt --status` prints `state: <state>` (then ` (<detail>)` when the detail says more than the state's name) and `remedy: <remedy>` when there is one; `--json` prints brain's document `{"state", "detail", "remedy", "hooks"}` (remedy null for off and unlocked). It exits 0 whatever the state. States: `off` (`not a git repository`), `plain` (remedy: create an encrypted store with `pinax init` and copy its content in), `locked` (`no key on this checkout` → `pinax encrypt --unlock (needs your GPG key)`; `the git-crypt filter cannot run (<problem>)` → `pinax encrypt --repoint`; `git cannot say where the repository is` → `check the repository: git -C <store> status`; `git does not run (<why>)` → how to get a git that runs), `unlocked`. A locked store whose hooks check fails (from E21) says `pinax hooks --install first, then …`. `encrypt` with no mode is a usage error (exit 2).
Command classes (each verb states its own): a writer refuses a locked or plain store (`normalize`), a page reader a locked one (`config` but `config --defaults`; `links`, but `links --to P --json`), a contract read (`links --to P --json`) and every other verb (`today`, `version`, `encrypt`, `config --defaults`) run whatever the state; the refusal comes from the root, before the verb reads anything: `pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)` (or `--repoint`; StoreLocked), `pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in` (StorePlain), `pinax: cannot tell whether the store is locked (<detail>): <remedy>` when git cannot place the repository or does not run (StoreLocked); exit 1.

### Normalize
`pinax normalize [paths]` (a writer) rewrites each page's frontmatter in brain v22's serialisation (the field registry's order, then the page's other keys in its order; `tags` inline, other lists as blocks, an empty one `[]`; values quoted with `"` as brain quotes them; comments and unread lines dropped; one blank line before the body) when the pass changes what it reads as: status and kind lowercased and their synonyms mapped (an absent one written empty), tags sorted once each, `owner: me` where none is, a bare `parent`/`with`/`subject` made `[[…]]` (`subject: me` stays), `created`/`updated` of `1970-01-01` made today. With no paths it reads the `.md` files under the buckets that git lists (`ls-files --cached --others --exclude-standard`; a walk of the store when the store has no `.git` or git fails), never under a hidden directory or the top-level `tmp/`, bucket by bucket then by path compared part by part, and fills every empty `.gitkeep` outside those with `# keeps this directory in git (an empty file cannot be stored encrypted)`. A file whose link leads out of the store is no file of it (brain wrote through a page link). Paths are read from the working directory, in the order given, a missing one skipped. Prints `normalized <path>` per file changed, else `nothing to normalize`; exit 0. Departures from brain: a path outside the store is refused (`pinax: <path> is not in the store <store>`, BadValue, exit 1; brain rewrote it), and a file that cannot be read stops the run before anything is written (`pinax: <path> is still ciphertext — run `pinax encrypt --unlock` (needs your GPG key)`, StoreLocked; `pinax: <path>: cannot be read (<why>)`, BadValue; brain had written the pages before it).

### Links
`pinax links [--strict] [--json]` (a page reader) lints the store's internal links. A `[[wikilink]]` (`[[target]]`, `[[target#heading]]`, `[[target|label]]`) names a markdown file of the store (what git sees, else a walk; never under a hidden directory or the top-level `tmp/`): a bare target by its stem, which one file must have, a path target by its path without `.md`. The links read are a page's `parent` (a bare `parent: hub` too), `source`, `links`, `with` and `subject`, and its body outside the verbatim spans: code fences (``` or ~~~ indented by at most three spaces, closed by the same character at least as long with nothing after, an unclosed one running to the end), HTML comments, inline code (a backtick to the next on its line); an indented code block is no span. The sources are the pages (bucket by bucket, then by path), then `index.md` and `PERSONAL.md` when git sees them (never through a link out of the store); AGENTS.md, CLAUDE.md, README.md, log.md, raw/ and log-archive/ are never linted, and a source that cannot be read is skipped (an `index.md` or `PERSONAL.md` still ciphertext refuses the run: StoreLocked). Errors: `<path>: broken link [[<target>]] — no such page` and `<path>: ambiguous link [[<target>]] — matches <paths, sorted>; use the path form`, a source's targets sorted. Warnings: `<path>: relative markdown link (<target>) — internal links are [[wikilinks]], external ones full URLs; a relative path breaks silently when either side moves`, for a `[text](target)` that is not an image's and whose target has no scheme and is no `#anchor`. Text: each warning as `warning: …`, then each error as `error: …`, on stderr, then `pinax links: <n> broken/ambiguous internal link(s)` when there are errors; `links ok` on stdout when there is neither. `--json` prints `{"errors": […], "warnings": […]}` instead (uncontracted, non-ASCII escaped). Exit 1 on errors, and on warnings with `--strict`; 0 otherwise.
`pinax links --to P` (a page reader; an empty P is none, so the lint runs) prints the pages that link to P (by its stem or its path; P itself never), one per line, each as a link writes it (the slug of a page directly under a bucket, the path without `.md` deeper), sorted; `(no pages link to <stem>)` when none does. `--json` (a contract read) prints pinax.links/1 instead. P is resolved as every command that names a page resolves it: the store file at its path (from the store's root, or absolute inside the store), then that path with `.md`, then the one page whose stem is P's; `pinax: no page matching 'P'` (NotFound) or `pinax: ambiguous ref 'P': <paths, in the pages' order>` (Ambiguous), exit 1, nothing on stdout. Departure from brain: an absolute path outside the store is resolved by its stem (brain read the file it named).

### Configuration check
`pinax config --check` refuses a `schema.extra_fields` item that names a field of the registry: `error: pinax.toml: schema.extra_fields: "<item>" is already a built-in field`, a value error like the registry's own (checked after the item's pattern, so the first item at fault is the one reported).

### Check
`pinax check [paths] [--strict]` (no command class: it judges the store's state itself) on the working tree. G1 first: a locked or plain store gives `error: <its refusal message>` and `pinax check: 1 error(s)`, exit 1, and nothing else is read; an unlocked store, or a directory that is no git repository, is judged. Then, in order: the configuration's findings (pinax.toml's problems as errors; local.toml's and the retired keys as warnings; a file that cannot be read, an error), and, in an unlocked store, `pinax.toml: untracked|ignored by .gitignore — commit it (pinax commit pinax.toml), or other machines keep the defaults` (a warning) for a pinax.toml not in the index; then each page: the paths named (from the working directory; one missing, outside the store or outside a bucket passed over), or every page of the store. A page directly in a required bucket must have frontmatter (`<path>: missing YAML frontmatter block`); one in `resources/` or nested deeper is judged only when it has some. A page's findings: a registry field off its shape (`'<field>' is allowed only on <shapes or kinds> pages`) or with a bad value (`<field> <why>`), `series without 'with' — …`, `perf-review without 'due' — …`, a near-miss key (an error: `key '<k>' looks like the field '<f>' — did you mean '<f>'? …`; its hyphen form, or a registry name at difflib ratio ≥ 0.8), an unknown key (a warning naming `[schema] extra_fields in pinax.toml`), a frontmatter line nothing could read (a warning, `<path>:<line>: frontmatter line not understood: <repr> (…)`), `missing required field '<f>'` (title, kind, status, created, updated), `kind|status|attention '<v>' not in [<names>]`, `<date field> '<v>' is not an ISO YYYY-MM-DD date`, `<tags|links|repos> must be a list`, `'progress' on a tracker-linked page (v14) — …`, and the warnings `status done but no 'finished' date`, `status active but no 'started' date` (goals, initiatives, projects), `live goal with no 'due' — …`, `live goal with no 'parent' — …`, a digest's pin (`digest without 'source' — …`, `digest source <s> is not a raw/ markdown file`, `digest without a valid 'sha256' of its source` as errors; `<raw> changed since it was digested — …` a warning), `<digest|event> with no 'parent' — …`, `summary is <n> chars (>200) — …`, `updated <u> precedes created <c>`. A page that cannot be read is an error: `<path>: still ciphertext — run `pinax encrypt --unlock`` or `<path>: cannot be read (<why>)`. With no path named, the store's pass follows: the link lint's errors and warnings (as `pinax links` words them), `<path>: '<with|subject>' names [[<target>]], which is not a person page (tag person)`, and PERSONAL.md (`missing — …` and `<n> bytes (> 8192) — …` warnings; `has YAML frontmatter — …` and `cannot be read: <why>` errors). While the store's stamp is not the CLI's format, a `kind` or tracked-`progress` error is a warning, `<finding>  [deferred until the store is synced]`, after its page's warnings. Output, on stderr: each warning as `warning: …`, then each error as `error: …`, then `pinax check: <n> error(s)` when it fails; nothing when it passes. `--strict` counts the warnings as errors. Exit 0 or 1 (the Gate's verdict).

### Tools
Each program Pinax runs is found as: its variable (PINAX_GIT, later PINAX_GITCRYPT, PINAX_GPG, PINAX_DSTASK; empty means unset) > the path the build baked in (`PINAX_BAKED_GIT`… read at compile time; none in a dev build, and none in the Nix package until E36 moves it from its wrapper's `--set-default PINAX_GIT` to this) > PATH. git runs on the store as `git --literal-pathspecs -C <store>`, without the variables `git rev-parse --local-env-vars` lists (GIT_DIR, GIT_WORK_TREE, GIT_INDEX_FILE…), so a caller's repository never moves the store; the index a commit hook on the store is given (GIT_INDEX_FILE under `git commit -a`) is the gate's to honour, with its staged reads (E16).

### Contracts
pinax.day/1, pinax.health/1, pinax.links/1, pinax.series/1, pinax.prep/1, pinax.meetings/1, pinax.evidence/1, pinax.perf/1, pinax.reviews/1. Shapes = brain v22's with `schema` renamed. `actions` lists are always []. Uncontracted --json outputs (q, links lint, review, where, encrypt --status, config, activity) keep brain's shapes. Every --json output is Python's `json.dumps(indent=2)` byte for byte, non-ASCII escaped unless brain's call site kept it (the writers' output).
Each document starts with its head: `schema` (`pinax.<view>/<major>`), `date` (today), `generated_at` (local time to the second with its UTC offset, `YYYY-MM-DDTHH:MM:SS±HH:MM`), `store` (the StoreHead: `path`, absolute with its links resolved; `version`, the stamp's number or null; `cli_version` 23; `state` unlocked, locked, plain or off; `interrupted` false; `remedy`). A store that is not there (no directory, or an empty one) is `off`, remedy “no pinax store at <path>: `pinax init` or `pinax clone <url>`”; a locked one has version null and its state's remedy; a plain one its refusal message (`this store is not encrypted: …`); an unlocked one, or a directory that is no git repository yet, remedy null. Every key is always present; a store that cannot be read (off, locked) gives the document with nothing in it.
pinax.links/1: the head, then `to` (a PageRef: `path`, `stem`, `title` (the frontmatter's, else the stem), `sensitive` (false until Meetings' sensitive set, E31)) and `from` (the PageRefs of the pages linking to it, sorted by path); `to` null and `from` [] when the store cannot be read.
Each contract's JSON schema is derived from its type (Views' `contract`) and printed by the `pinax-schemas` binary as one object keyed by contract id; `scripts/dev` writes it to `target/pinax-schemas.json` and names it in PINAX_SCHEMAS, which the black-box tests validate every document against. The goldens are under tests/fixtures/golden/.

### Hook protocol
Shim: `#!/bin/sh\n# pinax-hook {name} v1\nexec {pinax} hook {name} "$@"\n` in the hooks dir (core.hooksPath respected). pre-commit: staged reindex, then check --staged (nonzero blocks). commit-msg: G6 on the message file. pre-push: P1 over the pushed range. post-commit: never fails; pushes when PINAX_AUTOPUSH allows (PINAX_HOOK_PUSH=defer postpones); on rejection pull --rebase, abort on conflict; warms activity per `hooks.warm` (detach|inline|off). PINAX_DIR is set from `git rev-parse --show-toplevel`.
Session protocol (Nix): `pinax where --hook --dir D --session <agent>:<id>`, `pinax health --hook`, `pinax notify --claim` (0 due, 3 not due) then `pinax health --notify`.

### Test seam
PINAX_NOW=YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]] picks the FixedClock (date alone means 12:00 local; a date and time without an offset is local time as given, even in a daylight saving gap or overlap; an offset or `Z` is converted to local time in the zone TZ and TZDIR name, as the C library reads them; any other value is refused, naming the grammar: `pinax: PINAX_NOW='…' is not an ISO date-time (YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]])`, exit 1); an empty value is no override. stderr announces `pinax: clock overridden (PINAX_NOW, today = YYYY-MM-DD)`, once. When it is in force, a store at the default path (however it is named: --store, PINAX_DIR or neither) is refused for every command before it reads anything (RealStoreGuard, exit 1: `pinax: refusing `VERB` on the default store PATH: …`, naming --store as the remedy), and commit verbs are refused unless the store's git config has `pinax.fixedClockCommits=true`. Nothing else is test-only.

### Rename table (brain v22 → pinax)
| brain | pinax |
|---|---|
| command `brain`, error prefix `brain:` | `pinax`, `pinax:` |
| BRAIN_DIR, ~/brain | PINAX_DIR, ~/pinax |
| brain.<view>/1 | pinax.<view>/1 |
| brain.toml | pinax.toml |
| .brain-version (22) | .pinax-version (23) |
| ~/.config/brain/local.toml | ~/.config/pinax/local.toml |
| ~/.local/state/brain/notify.json, notify.lock | ~/.local/state/pinax/… |
| .git/brain/activity-v2.json, unlock.lock | .git/pinax/… |
| `# brain-hook {name} v1` | `# pinax-hook {name} v1` |
| `brain-gate:` | `pinax-gate:` |
| `brain sync: stamp v{n}` / `brain sync: mechanical refresh (v{a} → v{b})` / `brain rotate-log: {n} entries` | `pinax sync: …` / `pinax rotate-log: …` (brain forms still recognised) |
| `Brain-Mechanical: true` | `Pinax-Mechanical: true` (both recognised) |
| `<!-- BEGIN generated: run \`brain reindex\` … -->` | `… \`pinax reindex\` …` (both recognised; rewritten to pinax) |
| BRAIN_GIT, BRAIN_GITCRYPT, BRAIN_DSTASK | PINAX_GIT, PINAX_GITCRYPT, PINAX_DSTASK |
| BRAIN_FETCH_TIMEOUT, BRAIN_AUTOPUSH, BRAIN_HOOK_PUSH | PINAX_FETCH_TIMEOUT, PINAX_AUTOPUSH, PINAX_HOOK_PUSH |
| BRAIN_TEST, BRAIN_TODAY, BRAIN_NOW | PINAX_NOW |
| BRAIN_TEST_SEED | — (ids derived) |
| BRAIN_TEST_CLOCK_BUDGET | machine key activity.budget_seconds |
| BRAIN_TEST_WARM | machine key hooks.warm |
| BRAIN_TEST_PINENTRY | — (real GPG_TTY/DISPLAY/WAYLAND_DISPLAY + test gpg-agent) |
| BRAIN_TEST_SELF | — (shim uses current_exe) |
| BRAIN_TEST_ALLOW_COMMIT, BRAIN_ALLOW_REAL_STORE | store git config pinax.fixedClockCommits; guard as above |
| BRAIN_TEMPLATE_DIR | — (templates embedded) |
| skill /brain | skill /pinax |
