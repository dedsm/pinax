# Pinax glossary — the published language

One line per term that crosses contexts or clashes. Owner in brackets.

## Terms
- **store** — the git repository Pinax manages; chosen by --store PATH (before the verb; absolute, `~` expanded; empty
  refused with `pinax: --store needs a path`) > PINAX_DIR (empty means unset) > `store` in local.toml > ~/pinax; --store over a PINAX_DIR naming
  another store warns `warning: --store PATH wins over PINAX_DIR=VALUE`. [cli]
- **page** — a markdown file with frontmatter in a bucket; the unit everything else refers to. [Pages]
- **slug / stem** — a page's filename without .md; stems are store-unique. A *slug* may carry subdirectories
  (`resources/x/y`). [Pages]
- **page ref** — how a page is named to the user: a bare stem unless ambiguous, else a store path. [Pages]
- **bucket** — top-level page directory (goals, projects, areas, mocs, archive, resources). [Pages]
- **kind / status** — page enums (goal…moc / idea…archived). Not the same as *crypt state* or *source state*. [Pages]
- **attention (field)** — focus | tracking on a page. Clash: **Attention (context)** is the day/health/review context.
  [Pages]
- **shape** — a tag that gives a page extra rules (person, org, event, digest, series, perf-review, evidence). [Pages;
  series/perf-review/evidence interpreted by Meetings]
- **field registry** — the single declaration of every frontmatter field; validation, coercion, help and docs derive
  from it. [Pages]
- **live work** — work kinds with status active or blocked. [Pages]
- **milestone** — a `- [ ] YYYY-MM-DD — text ^mxxxx` line under a page's `## Milestones`, of a goal, an initiative, a project or an area. [Pages]
- **milestone's code** — `^m` and four lowercase letters or digits at the end of its line, which tells it from another whatever becomes of its words and its date (Milestone). [Pages]
- **horizon** — a goal's time frame; drives index grouping and horizon findings. [Pages]
- **wikilink** — `[[target]]` / `[[target|label]]`; ignored inside a **verbatim span** (code fence, inline code, HTML
  comment). [Links]
- **parent / ancestor / inherit** — the reference graph; inheritable fields resolve up the parent chain. [Links]
- **generated region / generated file** — the region of index.md (and other mocs) between the marker lines, which pinax
  reindex rewrites; generated files: index.md, people.md, orgs.md, meetings.md. [Links; meetings.md by Meetings]
- **relocation** — `mv`: rename/move with link rewrite. [Links]
- **finding** — {error|warning, rule, path, line, message}; every context contributes them through FindingSource.
  [Kernel]
- **quoted** — a text as a message shows one found in a page (a line, an evidence): in single quotes, or in double ones
  when it holds a single quote and no double one; a backslash, the quote it is in and what cannot be printed escaped
  (`\n`, `\x01`). [Kernel]
- **verdict** — the gate's ordered findings plus exit status. Clash: "check" is the command, the gate is the rule set.
  [Gate]
- **staged tree** — the index as the gate sees it (each blob decrypted through git's smudge filter, `cat-file
  --filters`, fail closed); **added lines** — the only lines some rules judge under --staged. [Gate]
- **G1–G3, G5–G7 / P1** — gate rule ids (store state, file mode, decrypt, attribute sources, generated message,
  conflict markers / pre-push: plaintext, fixed files, messages). [Gate]
- **crypt state** — Off | Plain | Locked | Unlocked (+ remedy). Clash: not page status, not the tasks' source state.
  [Encryption]
- **fixed files / released blob** — files whose bytes Pinax dictates; released blob ids (those an adopted history holds
  included) stay valid forever. [Encryption]
- **refusal** — a typed RefusalCode + message; exit 1. [Kernel; codes raised by owners]
- **command class** — writer | page reader | contract read | other; decides refusals by crypt state. [Encryption table,
  cli classifies]
- **write-set** — the complete set of files a writer will change, computed before writing. [Pages; commit write-set:
  Commits]
- **mechanical commit** — subject `pinax sync: …` / `pinax rotate-log: …` or trailer `Pinax-Mechanical: true`, or one of
  the forms an adopted history holds; ignored by the activity clock. [Kernel message language]
- **hook / shim** — the two git hooks Pinax writes: `pre-commit` refuses a commit made by hand, `pre-push` execs
  `pinax hook pre-push`. [Commits]
- **activity / activity clock** — date of the last substantive change of a page. Clash: not the **fixed clock** (test
  seam). [Activity]
- **quiet / quiet days / threshold** — days without activity versus the resolved threshold. [Attention]
- **limit** — max pages per group (focus/active/tracking). [Attention]
- **item** — one entry in day sections (page, milestone, task, meeting, review). Clash: capture's `item` key (a task
  reference). [Attention]
- **pick / reason / flag** — the ranked shortlist, why each is there, the item markers. [Attention]
- **token** — a health signal {key, class store|workload, count, detail, remedy}. [Attention]
- **briefing** — the computed state behind day, health and review. [Attention]
- **capture / inbox** — raw/inbox/ capture files. Clash: `inbox` is a health token, not a command. [Capture]
- **raw** — raw/ notes, immutable once committed; **digest** — a resource page summarising a raw file (`digest_of`).
  [Pages rule, Capture writes]
- **log entry** — `- YYYY-MM-DD — text` in log.md, newest first; **rotate** — moving old entries to yearly
  archives, which a commit that adds an entry does by itself. [Capture; Commits says when]
- **config key / layer / machine key / cleared name** — registry entry; default < pinax.toml < local.toml; local-only
  keys (tasks.enabled, web.agent, web.labels) and machine keys (notify.*, activity.budget_seconds, hooks.warm), which a store's local.toml
  table may set; cleared names (`ui` and `tasks.timeout_seconds` in pinax.toml; `ui` and `session` in this store's table of local.toml), names that
  are no setting, ignored whatever is under them with one warning each, `warning: pinax.toml: ui: no setting, ignored —
  `pinax sync` removes it` or `warning: local.toml: <name>: no setting, ignored — delete it`, the file's other settings
  holding and no commit refused; `session` in pinax.toml is an unknown name. [Configuration]
- **local.toml** — this machine's configuration: `$XDG_CONFIG_HOME/pinax/local.toml` (`~/.config/pinax/local.toml` when
  XDG_CONFIG_HOME is unset or empty), holding first what is of no one store, `store` (the store's path in quotes, from `/` or `~/`) and `fetch_timeout` (whole seconds) and `look_for_updates` (`true` or `false`: whether an open Pinax asks once a day for a newer one, on when it is not there; D-106), then `[stores."<absolute store path>"]` tables. Pinax writes two keys of it, `store`, only when a person chooses another place than the one it says on the first start, and `look_for_updates`, only when they press its switch (Web, below), the rest of the file as it was, comments included. A setting of Pinax's is in a file, and a variable that is set overrides it for
  the run: PINAX_DIR `store`, PINAX_FETCH_TIMEOUT `fetch_timeout`; the programs Pinax runs are no settings, and are PATH's (Tools). When neither `--store` nor PINAX_DIR names the store and this file cannot be read, or its `store` is no such path, the run is refused, exit 1 (BadValue): `pinax: <the file's error> — so the store
  it names is not known: mend it, or pass --store (or set PINAX_DIR) to the store you mean`; a table applies to the store
  its path names once trailing slashes are dropped and symlinks resolved. [Configuration, read by the fs adapter]
- **newest.json** — the newest Pinax this machine has seen (D-106), beside the notify ledger, changed under a lock on its sibling `newest.lock` and replaced whole; JSON, indented by two: `{schema: 1, asked: "YYYY-MM-DDTHH:MM:SS", answered: <the same>, newest: {version, new: [<line>…], changed, removed, fixed}, told: "<version>", updated: {from, to, parts: [{part, why_not}]}, reports: "<moment>"}`, each `null` until there is one: when a release was last asked for, when last with an
  answer, the release with its new things and how many of the others, the version whose message was closed, and what an update brought along (D-108): `part` is `app`, `claude-code`, `antigravity` or `reminders`, and `why_not` why it was not, or null; the run that goes on takes it out as it starts; and `reports` the moment, in UTC, of the newest report about Pinax there was when the day's message of them was closed, which never goes back (D-111). A file that is not that is as none. `pinax web` writes it, and `pinax setup --updated-from`. [Store lifecycle, kept by the fs adapter]
- **notify ledger** — this machine's `notify.json` under `$XDG_STATE_HOME/pinax/` (`~/.local/state/pinax/` when
  XDG_STATE_HOME is unset or empty), changed under an exclusive lock on its sibling `notify.lock` and replaced whole;
  JSON, indented by two, its keys sorted at every level: `{schema: 1, stores: {<store's real path>: {claimed_slot:
  "YYYY-MM-DDTHH:MM", claimed_at: "YYYY-MM-DDTHH:MM:SS", sent: [<token id>…]}}}`, each part of an entry optional, any
  other key kept as it was; a token id is the first 16 hex digits of the SHA-256 of `<key>\0<count>`. A file that is not
  JSON (`<path>: not valid JSON (<why>) — delete it to start over`), not that shape (`<path>: not a pinax notify state
  file — delete it to start over`) or not readable (`<path>: cannot be read: <why>`) is never repaired. [Attention, kept
  by the fs adapter]
- **context switch** — contexts.meetings / contexts.workspaces = auto|on|off; auto has meetings on, and workspaces on
  when the store has workspaces.md. [Configuration]
- **promise / task / owed / waiting / person tag** — the person's tasks, files of the store under `tasks/` (D-098); owed = you owe, waiting
  = owed to you; person tag links a task to a person page. A tag is matched in any case wherever a task is read
  (`tasks.owed_tag`, `tasks.waiting_tag`, `task_tag`, a page's stem), tags being kept in lower case. A task's **permanent id** is its UUID; its **reference**, in all
  Pinax writes, is `task:` and the id or its first eight characters. `dstask:<id>`, the old reference, names the same task wherever one is read: a
  page's text or `links`, an evidence line, a capture's `item`, `--item`, a task command's ID; none is rewritten. [Tasks]
- **report** — what an agent wrote down of Pinax itself, a feature that failed (`fault`), that lacks something (`wish`) or that was gone around (`around`): a file under
  `reports/`, and no page (D-110). Wanted, when a person said so with `reports.wanted`. [Capture]
- **workspace / claim / snooze** — a directory identity; a page claiming it; a suppressed suggestion. Clash: `track`
  (claim) vs attention value tracking. [Workspaces]
- **series / meeting / topic** — recurring meeting, one occurrence, an agenda line (carried/struck/ticked). [Meetings]
- **neutral id / sensitive** — `n-xxxxxx` stem for pages about people; such pages are never named in paths. A sensitive
  page is a series (tagged `series`), a meeting page (its `parent` a series; it sits at `resources/<series
  id>/<YYYY-MM-DD>-<series id>.md`) or a perf-review or evidence page whose `subject` is a person, not `me`. The id is
  `n-` and the first six characters of base32 in Crockford's lower-case alphabet (`0-9a-hjkmnp-tv-z`) of
  sha256(`pinax.neutral/1` NUL shape tag NUL local creation time `YYYY-MM-DDTHH:MM:SS` NUL n), n the smallest from 0
  whose id is no markdown file's stem and no folder's name under a bucket. [Meetings]
- **evidence line / perf review / review cycle / review window** — [Meetings]. Clash: the `review` command is the weekly
  briefing (Attention), not a perf review.
- **version stamp / skew** — .pinax-version; store version ≠ cli version. [Lifecycle]
- **manual** — AGENTS.md, CLAUDE.md, .agents/rules/** shipped into the store. [Lifecycle]
- **synced by** — .pinax-synced: which Pinax synced the store last, by its version and its source's date, and what is new that it was told. [Lifecycle]
- **note** — changelog.d/: one change for who uses Pinax, in their words, with how to get or try it; news is what a store was not told. [Documentation, Lifecycle]
- **sync** — brings a store's mechanical files up to the CLI's templates. Clash: not git sync. [Lifecycle]
- **adopted history** — the commits a store made before it was Pinax's, by the program it came from (see "What an
  adopted history holds"). [Kernel, Encryption, Lifecycle]
- **contract / StoreHead** — versioned JSON document pinax.<view>/N; its head {schema, date, generated_at, store}.
  [Views]
- **web app** — the store in the browser, served by `pinax web` to the person who ran it: the app in `web/`, built into
  the binary, and what serves it. [Web, Web app, Web server adapter]
- **what is private** — in the web app, what speaks of people, or may, and is left out of every answer while it is hidden
  (D-076; Hiding what is private). Clash: not the sensitive set, which is what the neutral ids and the gate look at. [Views, Web]
- **session** — an agent running in an hc terminal the web app started for this store; it outlives the app. Clash: not
  the agent's own session, which `--session` names. [Web, hc adapter]
- **fixed clock** — FixedClock chosen at the composition root when PINAX_NOW is set; the only test seam. [Clock
  adapter/cli]

## Published language (pinned)

Each part below is owned where its code is: the declaration's `published` key names, for every context that holds a
share of a part (an adapter's included), the paths that hold it, and archcheck holds those paths to the files (D-005).
A change to one of them updates this file (AGENTS.md rule 7). The parts themselves are declared once, archcheck's
`Part`, and listed with their words in the loop's table (`.claude/skills/pinax/loop/declaration.json`, `parts`).

### Command-line surface
pinax check [paths] [--staged] [--strict] [--commit-msg F] [--pre-push REMOTE URL] · reindex [--check] [--staged] ·
links [--to P] [--strict] [--json] · find WORDS… [--changed P] [--limit N] [--json] · mv P DEST [--neutral] [--event] [--parent P] · q [--status --kind --tag --overdue
--due-before --due-within --attention --stale --unverified --all --under --json] · review [--since N] [--stale N] [--log
N] [--json] · new KIND [SLUG] [--title --status --attention --summary --next --due --horizon --parent --tags --person
--org --event --digest-of --series --with --cadence --grace-days --task-tag --perf-review --evidence --subject] · set
P FIELD VALUE · unset P FIELD · done P · milestone add P DATE TEXT · milestone done|reopen P CODE · milestone list [P] [--json] · tag P (+t|-t)… · normalize [paths] · capture TEXT [--text --title --about
--item] · log [MSG] [--for P] · rotate-log [--threshold --keep --force] · day [--json] [--full] [--no-tasks] ·
health [--stale --no-fetch --json --class --hook --notify] · notify --claim|--status|--show [-- COMMAND…] · activity [--warm] [--json] ·
config [--page P] [--json] [--defaults] [--check] · meet REF [--date --topic --prep --list --series --json] · evidence
[WORDS] [--page --from --date --list --json] · perf [REF] [--write --json --list --new] · sync [--dry-run] · version
[--stamp] · task add TEXT [--owed|--waiting] [--with PERSON] [--page P] [--due DATE] [--tag T] [--note TEXT] · task list [--owed
--waiting --with PERSON --page P --tag T --json] · task done|start|stop|reopen ID · task set ID [add's flags,
--text TEXT, --untag T] · task show ID [--json] · report [--on|--off|--json] · report fault|wish|around TEXT [--used FEATURE] [--instead WHAT] [--page P] · report done ID ·
today · commit [-m MSG] [--log E] [paths] [--paths-from-stdin] [--checked|--same-facts] · hooks [--install|--check] · hook NAME
[args] · setup [--remove|--app --no-reminders] [--yes] · uninstall [--yes] · session-start claude-code|antigravity · web [--port N] · init [DIR] [--gpg-key K|--password|--no-gpg] · clone URL [DIR] [--key-file F] · encrypt
[--status|--unlock|--lock|--password|--verify-key|--repoint|--deep] [--json] [--key-file F] · where [--dir D] [--json] [--hook]
[--session S] [--all] · track P [--dir --subdir] · ignore [--dir --subdir] · snooze [--dir --subdir --days N] · global
--store PATH.
A flag is given whole: an abbreviation of one is not accepted.

### Exit statuses
0 success · 1 refusal (any RefusalCode), check errors, health tokens present, version skew, a sync that leaves the store
unstamped, notify error · 2 usage error, internal error · 3 notify: no slot due.

### Refusal codes (kernel::refusal::RefusalCode)
NoStore, NotARepository, StoreLocked, StorePlain, UnlockInProgress, KeyUnavailable, NotFound, Ambiguous, InvalidSlug,
PageExists, StemClash, NoFrontmatter, InvalidPage, FieldNotSettable, BadValue, ContextOff, ConfigInvalid, VersionSkew,
DirtyTree, ForeignStaged, NothingToCommit, RelatedUnchecked, FixedClockCommit, RealStoreGuard, GateFailed,
MissingArgument, PortTaken.

### Store format v24
A store is a git repository whose every file but the three fixed ones and `.git-crypt/` is encrypted by git-crypt. It
holds:

| Path | What |
|---|---|
| `.pinax-version` | the stamp: `24` and a newline |
| `.pinax-synced` | which Pinax synced the store last, or made it, as TOML: `version`, its release, and `source`, when the source it was built from was last changed, a date and time in UTC (left out by a build that was given none); and `told`, the names of the notes of what is new that this store was told, sorted (none in a record of before it) (see Sync) |
| `pinax.toml` | the store's configuration (see Configuration) |
| `goals/`, `projects/`, `areas/`, `resources/`, `mocs/`, `archive/` | the buckets: pages, one markdown file each, named by its slug. A goal's bucket is `goals`, an initiative's and a project's `projects`, an area's `areas`, a resource's `resources`, a moc's `mocs`; a finished page of any kind may move to `archive` |
| `raw/` | what was kept as it came: `<YYYY-MM-DD>-<slug>.md` files and any other, never changed once committed |
| `raw/inbox/` | captures waiting to be processed (see Capture) |
| `log.md`, `log-archive/` | the activity log, `- YYYY-MM-DD — <text>` a line, newest first, and its yearly archives |
| `index.md`, `mocs/people.md`, `mocs/orgs.md`, `mocs/meetings.md` | the generated files: a region Pinax rewrites in index.md and meetings.md, and the "Where they appear" cells of the tables in people.md and orgs.md, the rest the owner's (see Reindex) |
| `mocs/now.md`, `mocs/goals.md` | the current focus and the map of the goals, the owner's to write |
| `workspaces.md` | the folders ignored and snoozed (below) |
| `AGENTS.md`, `CLAUDE.md`, `.agents/rules/*.md` | the manual, the CLI's to write |
| `PERSONAL.md`, `README.md` | the owner's standing instructions and the store's introduction, once made the owner's |
| `.gitattributes`, `.gitignore`, `.git-crypt/.gitattributes` | the fixed files, plaintext, whose bytes the CLI dictates |
| `.git-crypt/password.age` | the store's key locked with a password, where it has one (Passwords): plaintext to git-crypt, an age file |
| `.gitkeep` | keeps an empty folder in git, holding `# keeps this directory in git (an empty file cannot be stored encrypted)` |

**A page** is UTF-8 text that starts with `---` on a line of its own, ends its frontmatter at the next line that starts
with `---`, and holds its body after that. A frontmatter line is `key: value`: the key letters, digits, `_` and `-`, at
its line's start, then a colon and at most one whitespace character that is no part of the value. A value in square
brackets is a list, split at each comma whatever is quoted; a key with no value followed by lines `- item`, indented or
not, is a list of those; anything else is text. Whitespace around a value or an item, then one pair of matching outer
quotes, single or double, comes off; there are no escapes. A blank line and one that starts with `#` are skipped, and a
line of no such form is reported and dropped when the page is next written. Whitespace is Unicode's and the four
information separators (U+001C to U+001F), as Python's `str.isspace` has it (D-022). A list where text belongs reads as
Python prints it, `['a', 'b']`, and `normalize` writes that text.

A page is written with the fields of the registry in its order, then its other keys in the page's own. `tags` is written
inline, `[a, b]`; another list as a block, `  - item` a line; an empty list as `[]`. A value or an item is put in double
quotes when it starts with one of ``"'#[]{}>|*&!%@` ``, holds a colon, or has whitespace around it, its text not
escaped. A blank line follows the closing `---` unless the body starts with one.

The fields, their types and the pages each belongs to are the registry's, which the manual's generated tables print
(`.agents/rules/schema.md` and AGENTS.md); every page has `title`, `kind`, `status`, `created` and `updated`.

**A new page's body** is `# <title>` over the skeleton of its shape, else of its kind: headings, each with a comment
that says what goes under it. The headings are, for a goal, `Why this goal`, `Success criteria`, `Milestones`,
`Decisions` and `Open`; for an initiative and a project, `Why this exists`, `Current state`, `Decisions`, `Open`,
`Tracker`, `Drift` and `Links & sources`; for an area, `The line I hold`, `Current state`, `Live threads`, `Decisions`,
`Wins` and `Links & sources`; for a moc, `Pages` and `Not here (and why)`; for a resource, `Takeaway`, `Relevance` and
`Source`; for a person, `Context` and `Where we overlap`; for an organisation, `Context`, `Relationship` and `History`;
for an event, `Before`, `What happened` and `Follow-ups`; for a digest, `Key facts`, `What it means here` and `Not
covered`; for a series, `Purpose` and `Agreements`; for an evidence page, `Evidence`; for a perf review, `What is judged`,
`Assessment`, `Evidence` and `Outcome`.

**workspaces.md** is text the owner may change above two sections, `## Ignored` and `## Snoozed`, each a list of
``- `<claim>` `` lines with a date in it (since when it is ignored, until when it is snoozed) or `_(none)_`.

**The fixed files.** `.gitattributes` is `# pinax: every file is encrypted with git-crypt except the three below.
Written by pinax; do not edit.`, then `* filter=git-crypt diff=git-crypt` and a `!filter !diff` line for
`/.gitattributes`, `/.gitignore` and `/.git-crypt/**` (blob 7f8ae4d0). `.gitignore` leaves out Obsidian's `.obsidian/`,
Python's bytecode, `tmp/` and `.playwright-mcp/`, each under a comment that says why (blob c92fb9d0).
`.git-crypt/.gitattributes` is the one git-crypt writes (blob 665b10e8). Every form a CLI released stays a released
blob, so a store's history keeps passing.

### The tasks of a store
One file for each task: `tasks/open/<permanent id>.toml` while it is open, `tasks/done/<permanent id>.toml` once it is finished (D-098), each encrypted as a page is. `tasks` is no bucket and a task's file no page: no list of pages, no index, no search, no activity of a page and no `What changed` has one,
and none makes a line of log.md. A file's name and a commit's message are not encrypted, so neither says a word of a task: the id is derived from the time and the ids there are, never from the text, and the message is `tasks: 1 file` or `tasks: <n> files`, a generated one, `<n>` the tasks.
`pinax task`, `pinax mv` and the web app write there, each change one commit of those tasks' files alone, on the store's own branch: what else is changed or staged in the store stays as it was. One that `pinax commit` is given is a file of the store like any other.

A store of format 23 had them on a branch of their own, `pinax-tasks`, which `pinax sync` moves here (Sync). Until it has, nothing reads the branch: what reads the tasks says `tasks unavailable: a Pinax of before kept them on a branch of their own, and they wait to be moved into the store`
with the remedy `pinax sync`, and what changes them says so and changes nothing. In a store never stamped they wait too, while it has the branch and its history has no move.

A task's file is TOML. Every key but `text` and `state` is left out when there is nothing to say, and one Pinax does not know makes the file unreadable:

```toml
text = "Send the audit"                   # one line
state = "started"                         # open, started or stopped; a finished task keeps the one it had
tags = ["owed", "pat-doe"]                # in lower case
project = "atlas"                         # the page it is tied to: its stem, or its path without .md
due = 2026-12-30
created = 2026-12-01T10:00:00+01:00
done = 2026-12-09T12:00:00+00:00          # a finished one alone
notes = """
Any number of lines."""

[fields]                                  # what the file holds that Pinax has no key for, each a text
priority = "P1"
```

### The reports of a store
One file for each report, `reports/<id>.toml`, encrypted as a page is (D-110). `reports` is no bucket and a report no page: no list of pages, no index, no search, no check, no activity and no `What changed` has one. The id is four letters or digits, derived from the moment
and the ids there are, never from the text, and the commit's message is `reports: 1 file`, a generated one: neither, which are not encrypted, says a word of it. `pinax report` and the page of the reports (`pinax web`) alone write there, each change one commit of that file alone. The file is TOML,
its last three keys left out when they were not given, and a key Pinax does not know makes it unreadable:

```toml
at = 2026-12-09T09:30:00+01:00            # the moment, in local time with its offset
kind = "fault"                            # fault, wish or around
text = "The move lost a link"             # one line
used = "pinax mv"                         # the feature it is about, one line
instead = "changed the link by hand"      # what was done, one line
page = "atlas"                            # the page the work was about: its stem, or its path without .md when another shares the stem
```

### What an adopted history holds
Some stores were kept by another program, `brain`, before Pinax adopted them. Nothing adopts one now (D-040), but a
history cannot be rewritten, so what it holds stays recognised, for good, and nothing writes it again:

- **Messages** (Kernel): `brain sync: stamp v<n>`, `brain sync: mechanical refresh (v<a> → v<b>)` (`v?` for a store then
  unstamped), `brain rotate-log: <n> entries`, and the adoption's own commit, `pinax sync: adopt brain v<a> (v<a> →
  v<b>)`. They are generated messages to the checks over history, and mechanical to the activity clock, as is any
  subject that starts `brain sync:`.
- **The trailer** (Kernel): `Brain-Mechanical: true`, read wherever `Pinax-Mechanical: true` is.
- **Fixed files** (Encryption): `.gitattributes` with brain's name in its comment (blob 2ddd4e18) and `.gitignore`
  before `.playwright-mcp/` was added (blob bb16f8af), released blobs like Pinax's own.
- **PERSONAL.md** (Lifecycle): brain's template, which an adoption left in place. One still untouched, known by the
  SHA-1 of its bytes, says nothing of the owner's and gives no owner's-instructions line.

A store of Pinax's own may hold a message nothing writes any more too: `pinax sync: the person pages' task tag (v<a> → v<b>)`
(`v?` for a store then unstamped), from when a field took its present name (D-072). It is a generated message and mechanical,
as the sync's others are.

### The manual
The manual (`AGENTS.md`, `CLAUDE.md`, `.agents/rules/*.md`) describes the whole of v24. Its tests check that it names
every verb the CLI has, not the reverse. Its tables of what the CLI declares are generated, each a markdown table where
its template's line `<!-- pinax:table <name> -->` stands: `statuses` in AGENTS.md (`| Field | Values |`, each choice
field of the registry, `kind`, `status`, `attention`, `horizon`, its values as code, comma-separated), `fields` in
`.agents/rules/schema.md` (`| Field | On | Value | What it means |`, each field beyond the core block), `config` in
`.agents/rules/config.md` (`| Key | Default | What it sets |`, every key, `(also local.toml)` or `(local.toml only)`
after a machine or local-only key's line) and `verbs` in `.agents/rules/tooling.md` (`| Verb | What it does |`, each
verb as `` `pinax <verb>` `` with its help's first clause, up to its first `:` or `;`). Its version comment is `<!--
pinax-template v24 — … -->`, the CLI's format. The scaffold beside it is what a new store starts with: the buckets, the
maps, `index.md`, `workspaces.md`, PERSONAL.md, README.md, a log.md whose first entry is `- Store created by `pinax init`.`, a
`pinax.toml` as `config --defaults` prints it, and the fixed files.

### Init
`pinax init [DIR] [--gpg-key K|--password|--no-gpg]` makes a new store at DIR (`~` expanded, read from the working directory;
without DIR, the store the run names: `--store`, PINAX_DIR, local.toml's, `~/pinax`). Refused before anything is made, exit 1: a place
that holds anything but an empty directory, or is a link, `pinax: <dest> exists and is not empty — init only creates a
new store` (BadValue); git that is missing (Tools, NotARepository), and on a Mac `/usr/bin/git` with none of Apple's developer tools there, `pinax: git is not installed: /usr/bin/git only offers Apple's developer tools: install git with `brew install git`, or those tools with `xcode-select --install``; git-crypt that is missing or not found, as the unlock says it (StorePlain); and, with `--password`, a password that was not chosen (Passwords, below; KeyUnavailable), asked for once the rest was looked at. Then, in order: the directory and `git
init -q -b main` in it (whatever init.defaultBranch says); the key, `--gpg-key K` as given, else git's `user.signingkey`
as the new repository reads it when git signs with OpenPGP (`gpg.format` not set, or `openpgp`), none with `--password` or `--no-gpg` (none, or a `gpg.format` of another kind: `pinax: no GPG key: pass --gpg-key, --password to open the store with a password, or --no-gpg for a
symmetric key you export yourself (git-crypt export-key)`, MissingArgument; two of `--gpg-key`, `--password` and `--no-gpg` are a usage
error, exit 2); the scaffold, the manual and `.pinax-synced` written; `git-crypt init`; with a key, `encrypting to <K>` on stderr and
`git-crypt add-gpg-user --no-commit <K>` (Pinax resolves and checks no key: a key git-crypt refuses is `pinax: git-crypt
add-gpg-user failed: <what git-crypt said>`, and where git-crypt itself finds no gpg on PATH and no variable or build names one, the refusal of a missing gpg (Tools); KeyUnavailable both); with `--password`, the key locked with it (Passwords); the filter as the unlock sets it (absolute, required);
normalize and the stamp, silently; the hooks, installed and checked (`pinax: the hooks do not verify: <problem>; …`,
GateFailed); the store unlocked (`pinax: the new store is <state> (<detail>), not unlocked`, StoreLocked). A step that
fails (`pinax: git init failed: …`, NotARepository; `pinax: git-crypt init failed: …`, StorePlain; a file that cannot be
written, `pinax: <path>: cannot be written (<why>)`, BadValue) removes what init made: the directory, with the folders
above it that were made for it, or what it holds when it was an empty directory before; exit 1. Nothing is committed. On stdout, exit 0: `initialised <dest> (branch
main, v24, encrypted, hooks installed); nothing is committed yet. First commit:` then `  git -C <dest> ls-files -z
--cached --others --exclude-standard | <pinax> commit --paths-from-stdin`, the store's path absolute and quoted as a
shell reads it, `<pinax>` being `pinax` when the store is the one a bare `pinax` reaches (PINAX_DIR, else local.toml's, else `~/pinax`),
else `PINAX_DIR=<dest> pinax`. Then what opens the store: with `--no-gpg`, `The key is in this store alone: without a copy of it, nobody can
open the store on another computer. Write it to a file:`, `  git -C <dest> crypt export-key ~/pinax.key` and `Put that file where you keep your secrets, off this
computer, then delete it here.`; with a GPG key, `The GPG key <K> opens this store: if you lose that key, you lose the store.`; with a password, `The password opens this store on any computer.` and `Nobody can set it again for who forgets it: keep it in a password manager, or on paper.` Its class is none the table refuses, and it waits on no unlock.
`pinax clone URL [DIR] [--key-file F]` brings a store to a new machine at DIR (read as init reads it; without DIR, the
store the run names). URL is git's: a URL or an scp-like address as given, a path (no `:`, or a `/` before the first
one) read from the working directory. Refused before anything is made, exit 1: a place that holds anything but an empty
directory, or is a link, `pinax: <dest> exists and is not empty` (BadValue). Then `git clone -q` into it; a clone git
refuses is `pinax: git clone failed: <what git said>` (NotARepository; git that is missing is refused as init refuses it), whatever it made removed as init removes it.
Then the hooks, installed (as `pinax hooks --install`). With `--key-file F`, the unlock, as `pinax encrypt --unlock
--key-file F` runs it under the unlock lock, its lines and refusals its own (a key that does not decrypt the store is
never installed; the clone stays, locked, its hooks installed). Without it, on stdout, exit 0: `cloned <dest> (hooks
installed; locked). Next: run `<pinax> encrypt --unlock`<note>`, the note saying what opens it (Encryption state), `<pinax>` as init's first commit names
it. Its class is none the table refuses, and it waits on no unlock before the clone.

### Version
`pinax version` prints one line, `cli v24, store <shown>`: `vN` when the working stamp reads as a whole number (base 10:
whitespace around it dropped, an optional sign, ASCII digits with single underscores between them, leading zeros
allowed, any size), `unknown (locked)` when it is still git-crypt's ciphertext (it starts with `\0GITCRYPT\0`), and
`unstamped` otherwise (no store, no stamp, a stamp that cannot be read, is not UTF-8 or is not a number). The working
stamp is `.pinax-version` alone. It exits 0 only when the store's version is 24, and 1 otherwise (version skew,
unstamped, locked). `pinax version --stamp` (a writer: a locked or plain store refuses it) writes `.pinax-version` as
`24` and a newline and prints `stamped .pinax-version = v24`, exit 0; while the tasks of a store wait on their branch (The tasks of a store) it writes nothing, `pinax: the tasks wait to be moved into the store: run `pinax sync` first, which moves them` (VersionSkew), exit 1; a stamp that cannot be written is `pinax:
.pinax-version: cannot be written (<why>)`, exit 1.

### Sync
`pinax sync [--dry-run]` brings the store's mechanical files up to this CLI's templates (a writer; `--dry-run` a page
reader). Without `--dry-run` the fixed clock (FixedClockCommit) and the table (a plain or locked store) refuse it first,
as they refuse any writer. Then, in either form, exit 1 and nothing written: `pinax: <store> is not a git repository`
(NotARepository); a stamp above 24, `pinax: store is v<N>, ahead of cli v24 — rebuild this machine first` (VersionSkew);
a stamp below 23, before anything is planned, `pinax: store is v<N>, and pinax sync starts at v23` (VersionSkew): a store of 23 is brought
up to 24 (The move of the tasks, below), and none older is; a store a newer Pinax synced, `pinax: the store was synced by a newer Pinax
— bring this machine up to date` (VersionSkew). Which Pinax synced it is `.pinax-synced` (a store with none, or with one that
cannot be read, was synced by an older one): of two, the newer has the greater version by Semantic Versioning's order, and at
one version the later source date; with a date missing neither is newer. The plan, in order: `fixed` for `.gitattributes` and `.gitignore` when
their bytes are not the CLI's; `exclude <line>` for each non-blank line of the store's `.gitignore` the CLI's lacks;
then the template's folders and files by path, part by part: `mkdir <dir>` for a folder not on disk, `create <path>` for
a file not there, and `replace <path>` for a manual file (AGENTS.md, CLAUDE.md, `.agents/rules/**`), or `.pinax-synced`, whose bytes differ;
then `remove <path>` for each file under `.agents/rules/` the template lacks; then `clear    pinax.toml (<names>, no
setting)`, the names it holds of `ui` (D-039) and `tasks.timeout_seconds`: each table's header, everything down to its last key and the blank
lines right after, or the line of a dotted name or a lone key alone, every other byte kept, in the sync's commit; a pinax.toml that is not
TOML is left as it is; then `move     pinax-tasks → tasks/` when the tasks wait on their branch, here or as last fetched, and, in a store of 23, `stamp    .pinax-version`. Everything else of the template (pinax.toml, PERSONAL.md, the scaffold's pages) is the owner's
once there. A sync never writes local.toml: for each cleared name this store's table in it holds, both forms end with a
line `delete by hand: <path>: <what>` (after the run when the sync succeeds), `<what>` being `delete [stores."<store as
written>".<name>] and the `<key>`, … under it` for a table under a header of its own (without the last part when empty),
else ``delete `<name>` and the `<key>`, … under it from [stores."<store>"]`` (a dotted or inline one; without the middle
part for a value that is no table). After it, and last of all, when the plan replaces or removes a file of the manual, both
forms end with `check against the new manual:` and the owner's own files for agents, `  <path>` each, by path, none there and
nothing said: PERSONAL.md when it holds more than Pinax put there, `CLAUDE.local.md` and `GEMINI.md`, git ignoring them or not, and what git sees under
`.claude/` and under `.agents/` but its `rules/`. Then, at the very end, both forms tell what is new, when something is:
`New in Pinax since the last sync:`, and each note (`changelog.d/`, built into Pinax) of the kinds `new` and `changed` that
`.pinax-synced` does not name in `told`, as `- <its first line>` and, under it, `  Get it: <how>` or `  Try it: <how>` when the note has a line for
who runs this Pinax: `Get it: `, or `Get it with Nix: ` when Nix built it and `Get it without Nix: ` when not, and the same of `Try it`. A record with no
`told` (none, or one of an older Pinax) is told the notes of no release yet and those of the running version alone. Newest first: those of no
release yet, then each release's, the greatest version first; within one, by the story's number, the greatest first, `new` before
`changed`. The sync that tells them writes the names of every note this Pinax holds of the two kinds into `told`, in its
commit; one that is refused, and `--dry-run`, write none. A new store has them all as told. `--dry-run` prints `pinax sync (dry run, v<a> → v24):` (`v?` for a store never
stamped), each step as `  <action padded to 8> <path or line>` or `  noop     template files all present and current`,
then `  codes    <path> (<n> milestones)` for each page git tracks whose milestones have no code yet, or one that another on the page has too (Milestone), by bucket and path,
then `  then: normalize, reindex, untrack newly-ignored, commit`, exit 0, and
changes nothing. Without it, each refused with exit 1 and nothing written: no commit yet, `pinax: no commit yet: commit
the store's files first (the manual's 'First commit')` (NothingToCommit); the gate not installed, as `pinax commit` says
it (GateFailed); a change git's status shows that is not untracked, `pinax: store has uncommitted changes — commit yours
first (pinax commit) so the sync commits stay tight and revertible; if they belong to another session, wait for it to
commit:` then each as `  <XY> <path>`, the path unquoted and a rename as its two halves (DirtyTree), a fixed file the
plan rewrites and a deleted pinax.toml or PERSONAL.md the plan puts back whose HEAD copy is the template's passing. Then
the plan is applied, a file there replaced in one step with its mode kept and never written through a link (a link stops
the sync, `<path>: cannot be written (…)`), a new one written (an excluded line appended to the repository's
`info/exclude` unless a line of it is that already, `moved to <file>: <line>` on stdout); each milestone the plan counts is given its code, the page's `updated` as it was; each tracked file the ignore
rules now cover is untracked and left on disk as it is; the pages among what the index then holds and what sync created
outside `.agents/` are normalized and their empty `.gitkeep`s filled (found as `pinax normalize` finds a whole store's:
none under `tmp/` or a hidden folder); what changed is staged and the generated files rebuilt from the staged tree (as
`pinax reindex --staged`).
When anything changed, the entry `- <today> — pinax sync: mechanical refresh, v<a> → v24`
goes into log.md and one commit is made, `pinax sync: mechanical refresh (v<a> → v24)` with the mechanical trailer, checked
before it is made and sent after (Hook protocol): `committed mechanical refresh: <n> template action(s), <n> file(s), <n> untracked`, the files counted once
each, the pages given codes among them, which are no template action, and neither the move nor the stamp one, then `moved <n> task(s) to tasks/` when it moved any; else `mechanical phase: nothing to do`. Once the phase has begun, anything that stops it puts back what it
changed: the index as it was before it, and each file it wrote or removed as it was (a file it created removed, with the
folders made for it; one there before, tracked or not, its bytes back), an edit to anything else left; the line appended
to `info/exclude` stays. A commit git does not record is `pinax: mechanical commit failed (pre-commit gate?), and the
store is as it was; fix what it names, then run `pinax sync` again:` and what git said (GateFailed); any other failure
is `pinax: sync stopped, and the store is as it was: <why>` under its own code; either `putting the store back failed
too (<why>)` in place of `the store is as it was` when the put-back fails; exit 1. Then the stamp, last: `store stamped v24` when the commit held it, else `store already
stamped v24`; a store never stamped is left so, `NOT stamped — check the store with `pinax check`, then stamp it with
`pinax version --stamp`:` and `the store has never been stamped — its schema state is unknown` on stderr, exit 1. Last,
the activity cache is rebuilt whole, silently. Exit 0.

*Whether reports are wanted* (D-110) is asked last of all, after what is told once and whatever the exit, by a sync that was done and that finds `reports.wanted` set nowhere and `pinax.toml` without an error. With a terminal on stdin, `Should agents write down what goes wrong with Pinax? They stay in this store, and nothing is sent. [y/N] `, and
the answer, a yes as `pinax setup` takes one and else a no, is kept and said as `pinax report --on` or `--off` does (Capture); an input that ends with no answer keeps nothing. With none, stdout ends with `ask the person: should agents write down what goes wrong with Pinax? They stay in this store, and nothing is sent.`, `  yes: pinax report --on`
and `  no: pinax report --off`. A sync that is refused or stopped, and `--dry-run`, ask nothing.

*The move of the tasks* (D-098), from a store of 23, or from one never stamped that has the branch, is part of the sync's one commit, with the stamp `24` (a store never stamped is left so). `origin` is asked for its two branches first, and what is not here is fetched; one that does not answer is gone without. When `origin` has a move
another computer made, a sync that would be let through (the gate installed, nothing uncommitted) takes it in first (`git pull --rebase`) and makes no second one. The tasks are what the branch here and `origin`'s hold together, joined as git joins two branches. They are written with the bytes they had, and before the commit each is read again
from the index and from its file. The message gains a line after its trailer, `Pinax-Tasks-Moved: <commit>…`, the tips that were moved, `origin`'s last when it had the branch: a sync knows the move by it. What stops the move changes nothing, exit 1: `pinax: <why>`, then `Nothing is changed, and the tasks wait to be moved into the store.` `<why>` is
`<folder> holds changes no command made, not committed: …` (DirtyTree), or, each BadValue, `` `pinax-tasks` here and on origin cannot be joined: <files> changed on both. `<command>` shows what each did: keep one of the two with git, then run `pinax sync` ``,
`<path> is in the store already, where the tasks go: move it, then run `pinax sync``, `` `pinax-tasks` holds <file>, which is no task: … ``, `<id> is on `pinax-tasks` twice, open and done: take one away`, `<file> is still ciphertext on `pinax-tasks``, what git said, or `the tasks were moved on another computer, and what it sent cannot be taken in here (<why>): …`. A task that is not
what it was, one that came meanwhile or a commit git refuses stops it as any sync is stopped (above): `<path> is not what it was on `pinax-tasks`: another program changed it, or took it away`.

Once a store is of 24, each sync takes away what is left of the branch, in a clone moved elsewhere too: the folder `pinax/tasks` of the repository's own directory with its key, and the local branch. `origin`'s is deleted once `origin` has the move's commit, never before, and only as it was seen (`--force-with-lease`); a move not sent
yet is sent first. An `origin` that cannot be reached is left to the next sync. A branch that holds what the move did not have is left, and stderr says ``pinax: `pinax-tasks`[ on origin] holds <n> change(s) of tasks that the move did not have, so it is left: `git -C <store> log -p …` shows them``; when `origin`'s tip that was moved is not here to compare it with, ``pinax: `pinax-tasks`[ on origin] is left: what was moved is not here, so what it holds beyond that cannot be told. `git -C <store> log -p …` shows it, and it may be tasks that were never moved. The next `pinax sync` looks again``, which counts nothing. A folder with changes no command
made is left with its branch, and said: `That folder is left, and `pinax-tasks` with it.` Anything else that stops this is ``pinax: `pinax-tasks` is left as it is, and the next `pinax sync` looks again: <why>``. None of it changes the exit.

### Encryption state
`pinax encrypt --status` prints `state: <state>` (then ` (<detail>)` when the detail says more than the state's name)
then, for a store that is unlocked or that a key would open, `opens with: ` and what opens it, by commas: `a GPG key` (it tracks a recipient's file), `a password` (`.git-crypt/password.age` is there), or `a key file alone` when it has neither;
and `remedy: <remedy>` when there is one; `--json` prints `{"state", "detail", "remedy", "hooks", "opens_with"}` (remedy null for off
and unlocked; `opens_with` a list of `gpg` and `password`, or `["key-file"]`, left out where the text has no such line: off, plain, and a git that cannot tell). It exits 0 whatever the state. States: `off` (`not a git repository`), `plain` (remedy: create an
encrypted store with `pinax init` and copy its content in), `locked` (`no key on this checkout` → `pinax encrypt
--unlock<note>`; `the git-crypt filter cannot run (<problem>)` → `pinax encrypt --repoint`; `git cannot
say where the repository is` → `check the repository: git -C <store> status`; `git is not on this machine` → `install the
package git` (Tools); `git does not run (<why>)` → how to get a git that runs), `unlocked`. A locked store whose hooks check fails (the hook protocol's) says `pinax hooks --install
first, then …` in its remedy and `run `pinax hooks --install` first, then …` in every refusal, and `hooks` is false in
its `--json` (true in every other state). The note after an unlock says what it needs, in this remedy and in every other line that has it: ` (needs your GPG key)`, ` in a terminal (needs its password)`,
` in a terminal (needs your GPG key or its password)`, or, with neither, ` (needs its key file: --key-file <file>)`. `encrypt` with no mode is a usage error (exit 2). `pinax encrypt --unlock
[--key-file F]` takes the unlock lock, then refuses a plain store (`pinax: this store is not encrypted: nothing to
unlock`, StorePlain) and a directory that is no repository (`pinax: <store> is not a git repository`, NotARepository),
finds git-crypt (PINAX_GITCRYPT > baked > PATH, named by its absolute path: `pinax: git-crypt not found (<program>) —
<its remedy>` for one a variable names or the build baked in, else the refusal of a missing one, Tools; StoreLocked), finds the key (git that cannot name the repository's directory: `pinax: git cannot say
where the repository is`, StoreLocked), installs the hooks silently once it has one, so that an unlock that found none changed nothing, and installs the key: F's (`~` expanded, read from the working directory;
`pinax: <F>: cannot be read (<why>)`, BadValue; `pinax: that is not a git-crypt key file`), else the one in the
checkout's git directory (`git-crypt/keys/default`), else a linked worktree's main checkout's (`using the key of <main
checkout>` on stdout), else the store's key decrypted by gpg (`gpg --quiet --batch --decrypt`, the file on its stdin; a
PIN asked by the person's pinentry) from the first of its GPG recipients that opens, the tracked
`.git-crypt/keys/default/0/*.gpg` in name order (none: `pinax: no GPG recipient in this store
(.git-crypt/keys/default/0/ is empty): unlock with --key-file`; none opens: `pinax: gpg could not decrypt the store key
with any key here (<last file>: <gpg's reason>) — is your GPG key available?`; gpg missing: its refusal, Tools; KeyUnavailable), else, when the store has one, the key its password opens (Passwords). Each key is tried on one
of the store's encrypted blobs before it is installed (staged beside it, 0600, renamed over it): `pinax: that key does
not decrypt this store (it belongs to another store, or the file is damaged) — nothing was installed; the checkout stays
locked`, `pinax: <key> holds a key that does not decrypt this store — remove it (`rm <key>`) and run `pinax encrypt
--unlock` again`, `replacing <key>: it does not decrypt this store` on stderr when F's replaces one that does not
(KeyUnavailable). Then the filter (`filter.git-crypt.clean`/`smudge`, `diff.git-crypt.textconv`: `<absolute git-crypt>
<verb>`, `filter.git-crypt.required true`, in the repository's own config), a checkout of HEAD when the index is empty
(a linked worktree made with `--no-checkout`), and the re-smudge: every tracked working file still ciphertext decrypted
from its own bytes by `git-crypt smudge` (a file beside it, the mode kept, renamed over it), `decrypted <path>` on
stdout each, and each whose ciphertext was its index entry's blob refreshed by `git checkout-index -f -u` (written from
that blob through git's smudge, so nothing is cleaned again and only its stat data changes; git takes a size change as a
change without reading the file, so `--refresh` would not do), with the plaintext files an interrupted unlock left
stat-dirty; a file that will not decrypt stops it, `pinax: <path>: could not be decrypted (<why>) — nothing else was
changed after the files already listed; restore it (`git -C <store> checkout -- <path>` drops its change) and run `pinax
encrypt --unlock` again` (StoreLocked), the files before it refreshed first; a refresh git refuses, `the files are
decrypted, but git's index could not be refreshed: <why>` (StoreLocked). Nothing is re-added, so no index entry moves.
`unlocked` on stdout, exit 0; `--key-file` without `--unlock` is `pinax: --key-file goes with --unlock` (BadValue), exit
1. The unlock lock is `pinax/unlock.lock` in the checkout's git directory (`.git` when it is a directory), held alone by
an unlock (`pinax: another command is unlocking the store: waiting for it`; past 120 s `pinax: another command is asking for
this store's PIN or password (waited 120 s): answer or cancel it, then run `pinax encrypt --unlock``,
UnlockInProgress). Every command, before anything else the root does with the store, waits on it while another command's
unlock is past its key (`pinax: another command is unlocking the store: waiting for it to finish`; past 120 s `pinax:
another command is still unlocking this store (waited 120 s): let it finish, then run this again`, UnlockInProgress),
never while that unlock is still locked for want of the key, and never when git runs it (GIT_EXEC_PATH set). The
auto-unlock: a writer or page reader the table would refuse in a store locked for want of its key (`no key on this
checkout`) runs the unlock first when it can be asked for (a password that no GPG key stands beside, at a terminal on stdin alone; else, by a pinentry, a terminal on stdin or GPG_TTY; else DISPLAY or
WAYLAND_DISPLAY, or any session on macOS, when none of SSH_CONNECTION, SSH_CLIENT, SSH_TTY is set), unless it is a
`--json` read, `activity --warm`, or run by git: under the lock (a second command waits, `… waiting for it`, then
carries on from the state the first left, or says `pinax: the other command's unlock did not finish` and is refused as
the table refuses it), `pinax: store is locked: unlocking it first (`pinax encrypt --unlock`; gpg asks for your PIN)`, without `; gpg asks for your PIN` in a store with no GPG key,
then `pinax: unlocked (<n> file(s) decrypted); carrying on` on stderr (`1 file`, else `<n> files`), the unlock's stdout
counted, never printed; an unlock that leaves the store locked says its refusal (`pinax: …`) and the command is refused
as the table refuses it. `pinax encrypt --lock` locks an unlocked checkout by `git-crypt lock` (the key removed from its
git directory, the filter unset, the encrypted files checked out as ciphertext), once the search's database (Find) is gone, and after it takes away the folder and the key of the branch the tasks were on, where a store of before still has them (Sync), and the database once more, for what a search beside it wrote until then (none is left with words of the pages: see Find), and prints `locked: the working tree is
ciphertext and the key is gone from this checkout`, exit 0; and, when `~/pinax.key`, the file init names for a copy, is this store's key, `~/pinax.key is this store's key, and whoever has it opens the store: put it where you keep your secrets, off this computer, then delete it here` (it is left there, and no other place is looked at). Refused, exit 1: a store that is not unlocked (`pinax:
nothing to lock: the store is <state>`; NotARepository, StorePlain or StoreLocked by the state; a locked one has a database or that folder left there taken away all the same), a repository where git
reads `diff.git-crypt.cachetextconv` as true (`pinax: diff.git-crypt.cachetextconv is true: git keeps decrypted diffs
under refs/notes/textconv/git-crypt, which `git-crypt lock` leaves behind — unset it (git config --unset
diff.git-crypt.cachetextconv) and delete that ref (git update-ref -d refs/notes/textconv/git-crypt) first`, BadValue),
a database that cannot be taken away (`pinax: words of the pages are still readable here, kept for a search: <file>: <why>`, BadValue; the first time nothing else is changed, and once more after the lock, the store is locked all the same),
a file under `tasks/` or `reports/` that git does not have (`pinax: <path> is not committed, and a lock would leave it readable: commit it (`pinax commit <path>`) or take it away first`, DirtyTree), the folder of the tasks' old branch with changes no command made (`pinax: <folder> holds changes no command made, not committed: …`, DirtyTree),
git-crypt not found (as the unlock says it) and a lock git-crypt refuses, a working tree with changes among them
(`pinax: git-crypt lock failed: <what git-crypt said>`, StoreLocked). `pinax encrypt --repoint`, in a checkout that
holds its key, points the filter at git-crypt by its absolute path again and requires it, as the unlock sets it, and
prints `git-crypt filter → <absolute git-crypt>`; in a directory that is no repository, or a checkout without its key,
it does nothing and prints nothing; exit 0 (git-crypt not found, or a key git will not set, `pinax: could not set <key>:
<why>`, StoreLocked, exit 1). `pinax encrypt --verify-key` decrypts each GPG recipient file of the store in name order
with gpg (`gpg --quiet --decrypt`) and compares it with the key the checkout holds, printing `<file>: decrypts to this
checkout's key` for each, exit 0; refused, exit 1, KeyUnavailable: `pinax: no GPG recipient in this store
(.git-crypt/keys/default/0/ is empty): no GPG key opens it`, `pinax: no local key to compare with: run `pinax
encrypt --unlock` first`, `pinax: <file>: gpg could not decrypt it: <gpg's reason>`, a missing gpg's refusal (Tools), `pinax: <file>: decrypts to a
different key than this checkout's`, each stopping it at the first. `pinax encrypt --deep [--json]` prints the state as
`--status` does, then the gate's deep findings over history, each a line `pinax-gate: <ref>: <finding>` on stderr, or
`deep: every blob is ciphertext that decrypts or a fixed file, every message is generated` on stdout when there is none;
exit 1 with any finding, else 0. The refs are every local ref `for-each-ref` lists, in its order (refs/stash and
refs/notes/* included), each walked once past what the refs before it reach: P1's blob check over each (`<commit>
<path>: not ciphertext|not a released form of this fixed file|does not decrypt|encrypted twice|empty`, or for `.git-crypt/password.age` `not a key locked with a password`, the commit the
one that brought the blob, else the ref), its message check over the branches and remote-tracking refs (`<commit>:
commit message is not generated`); a ref that cannot be read is `pinax-gate: <ref>: cannot be read: <why>` (a blob a ref
names directly, which no tree holds, among them: it cannot be judged), refs that cannot be listed `pinax-gate: cannot
list the refs: <why>`; then G5's findings, `pinax-gate: <finding>`. A store whose history cannot be checked is a finding
of its own, never a clean check: `pinax-gate: store is locked (git-crypt): the history cannot be decrypted here`, a missing git's refusal (Tools) after `pinax-gate: `,
`pinax-gate: <store> is not a git repository: there is no history to check`. `--json` prints `--status`'s document with
`findings`, the list of those lines (none on stderr). The modes exclude each other (two is a usage error, exit 2);
`--json` with any but `--status` and `--deep` is `pinax: --json goes with --status or --deep` (BadValue), exit 1, and
`--key-file` without `--unlock` is refused before it. gpg is found as PINAX_GPG > the path the build baked in > PATH,
never git's `gpg.program`, with the caller's environment (GNUPGHOME, GPG_TTY); it decrypts a recipient file and runs for
nothing else (D-018). Command classes (each verb states its own): a writer refuses a locked or plain store (`normalize`,
`reindex` but `reindex --check`, `new`, `set`, `unset`, `done`, `milestone add`, `done` and `reopen`, `tag`, `version --stamp`, `capture`, `log` but `log
--for P`, `rotate-log`, `mv`, `meet` but its reads), a page reader a locked one (`config` but `config --defaults`;
`links`, but `links --to P --json`; `find`, but `find --json`; `milestone list`; `log --for P`; `q`; `activity`; `review`; `meet --prep`, `--list` and `--series`), a
contract read (`links --to P --json`; `find --json`; `milestone list --json`; `meet --prep`, `--list` and `--series` with `--json`) and every other verb
(`today`, `version` without `--stamp`, `encrypt`, `config --defaults`, `day`) run whatever the state; the refusal comes
from the root, before the verb reads anything: `pinax: store is locked (git-crypt): run `pinax encrypt --unlock`<note>` (or `--repoint`; StoreLocked), `pinax: this store is not encrypted: create an encrypted store with `pinax
init` and copy its content in` (StorePlain), `pinax: cannot tell whether the store is locked (<detail>): <remedy>` when
git cannot place the repository or does not run, and the refusal of a missing git (Tools) when it is not on this machine
(StoreLocked); exit 1. `encrypt --unlock`, `--lock`, `--password`, `--repoint` and `--verify-key`, and `hooks`, are refused so too in a
store with a repository.

Passwords (D-099). `.git-crypt/password.age` is the store's key locked with a password: an age file with a passphrase, in age's armor (text), which any program that reads age opens with the password. A password is typed by a person: on a screen of the web app, as a store is made (Web, the first start) or opened (Web, a locked store), which shows it when they ask, or at a terminal, never shown, and
taken from no argument, variable or pipe. At a terminal, `init --password`, `encrypt --password` and an unlock that needs it are refused where stdin is no terminal, `pinax: a password is typed by a person, at a terminal, and there is none here: run `<command>` in one` (KeyUnavailable, exit 1). There what is asked and the six words are
written to the terminal itself (`/dev/tty`), never to stdout or stderr. One is chosen so: six words of the long list of the Electronic Frontier Foundation, picked by the system's source of randomness, are offered, and Enter takes them; or one of the person's own is typed, and typed again. Two that differ are
said on stderr, `The two are not the same.`, and asked for again, three times in all, then `pinax: the two passwords typed differ, three times over: nothing was changed` (KeyUnavailable). One of their own that takes fewer than ten thousand million guesses, as zxcvbn counts them, is taken, and told once on stderr:
`That password is easy to guess, and who gets a copy of the store can try passwords for as long as they like.` The key locked with it is opened again with it before it is kept.
`pinax encrypt --password` gives an unlocked store a password, or another in its place; its GPG keys stay. On stdout, exit 0: `the store has a password now, and its key locked with it is in .git-crypt/password.age: commit that file`, `  pinax commit .git-crypt/password.age`
and, in place of another, `A copy of the store from before, its history here among them, still opens with the old password.` A store that is not unlocked is refused as a writer is, before anything is asked (off: NotARepository). An unlock asks for the password only when no key file is named, no key is here or in the main checkout
and no GPG key here opens the store; what gpg failed with is said first, on stderr. A wrong one is said on stderr, `That is not the store's password.`, and asked for again, three times in all, then `pinax: the password typed is not this store's, three times over: nothing was changed`. Where gpg failed and there is no terminal, gpg's refusal has a second line, `Its password opens this store
too: run `pinax encrypt --unlock` in a terminal`. A file of that name that is no such key is `pinax: .git-crypt/password.age is not a key locked with a password: nothing was changed`, and one that cannot be read otherwise `pinax: .git-crypt/password.age cannot be opened (<why>): nothing was changed` (KeyUnavailable all).

### Normalize
`pinax normalize [paths]` (a writer) rewrites each page's frontmatter as the store format writes one (comments and
unread lines dropped) when the pass changes
what it reads as: status and kind lowercased and their synonyms mapped (an absent one written empty), tags sorted once
each, `owner: me` where none is, a bare `parent`/`with`/`subject` made `[[…]]` (`subject: me` stays),
`created`/`updated` of `1970-01-01` made today. With no paths it reads the `.md` files under the buckets of the store's files, never
under a hidden directory or the top-level `tmp/`, bucket by bucket then by path compared part by part, and fills every
empty `.gitkeep` outside those with `# keeps this directory in git (an empty file cannot be stored encrypted)`. A link is no file of it, wherever it
leads (D-082). Paths are read from the working
directory, in the order given, a missing one skipped. Prints `normalized <path>` per file changed, else `nothing to
normalize`; exit 0. A path outside the store is refused (`pinax: <path> is not in the store
<store>`, BadValue, exit 1), and a file that cannot be read stops the run before anything is written
(`pinax: <path> is still ciphertext — run `pinax encrypt --unlock``, StoreLocked; `pinax: <path>:
cannot be read (<why>)`, BadValue).

### New
`pinax new KIND [SLUG] [--title --status --attention --summary --next --due --horizon --parent --tags]
[--person|--org|--event|--digest-of RAW_FILE|--series --with P [--cadence --grace-days --task-tag]|--evidence
[--subject P]|--perf-review --due D [--subject P]]` (a writer) creates one page, `<bucket>/<slug>.md`, and prints that
path on stdout, exit 0; nothing else in the store changes. KIND, `--status`, `--attention` and `--horizon` take the
schema's names, and two shape flags together are a usage error (exit 2). The slug may carry directories; each part must
match `[A-Za-z0-9][A-Za-z0-9._-]*` (`.` parts, repeated and trailing slashes read away), else `pinax: invalid slug
'<slug>'` (InvalidSlug; an omitted slug too, but for a series or a person's evidence page). An event's last part gets
today's date, `YYYY-MM-DD-`, unless it starts with one. Refused, exit 1, nothing written: `pinax: page already exists:
<path>` (PageExists); `pinax: a page named '<stem>' already exists (<paths, sorted>) — bare [[<stem>]] links would be
ambiguous; pick another slug, or `pinax mv` the old page first` (StemClash: any markdown file of the store's,
outside hidden directories and `tmp/`); `pinax: --horizon applies to `new goal` (only a goal reaches beyond the
quarter)`, `pinax: --<shape> applies to `new resource` (a|an <shape> page is a resource)`, `pinax: a file in raw/inbox/
is a queue entry, not a source — file it into a page instead`, `pinax: --digest-of '<value>': not a raw/ markdown file
(a PDF is digested through its -fulltext.md sibling)` (BadValue); `pinax: refusing to write invalid page:` then each
error of the page's validation, and for a goal each horizon nesting error it would add, on its own line indented two
spaces (InvalidPage). The page: `title` (given, else the slug's last part less a date prefix, dashes made spaces, in
title case: each run of letters capitalised, the rest of it lowered; `Meeting series` for a series, `Evidence` for a
person's evidence page), `kind`, `status` (given, else `done` for an event, `active` for a series or an evidence page,
else `idea`), `owner: me`, `created` and `updated` today, `started` when active (never on a series or an evidence page),
`finished` when done, `horizon`, `summary`, `due`, `parent` (a bare one made `[[…]]`), the digest's `source:
"[[raw/…]]"` and `sha256`, `attention`, `next`, `tags` (the comma list stripped, the shape's tag added, sorted once
each); an empty text flag is no value. The body is `# <title>` over the skeleton of the shape (`--person` or a `person`
tag, `--org` or `org`, `--event` or `event`, `--digest-of`), else of the kind. `--series` (a recurring 1:1 or group
meeting) is refused first while `contexts.meetings = off`, `pinax: meetings and reviews are switched off
(contexts.meetings = off): set it to auto or on to use series, meetings and neutral IDs` (ContextOff); then, in this
order, each refused with exit 1 and nothing written (BadValue): `pinax: --series applies to `new resource``; `--with`,
`--cadence`, `--grace-days` or `--task-tag` without it, `pinax: <flag> applies to --series`; no `--with`, `pinax:
--series needs --with <person> (a comma list for a group)`; a value its field refuses, `pinax: <field> <why>` (`with` a
comma list made `[[…]]` references, `cadence` `[1-9]\d*[dwm]`, `grace_days` 0–30, `task_tag` `[A-Za-z0-9_.-]+`); a
slug given, `pinax: a sensitive page gets a neutral ID: omit the slug`. The page is `resources/<neutral id>.md` with
`with`, `cadence`, `grace_days` and `task_tag` as given and `tags: [series]`, and each `with` must name one person
page: `refusing to write invalid page:` with `<path>: broken link [[<p>]] — no such page`, `ambiguous link …` or `'with'
names [[<p>]], which is not a person page (tag person)` (InvalidPage). `--evidence` (the dated lines collected about
you, or about the person `--subject` names) is refused first while `contexts.meetings = off`, with the same ContextOff
refusal; then, in this order, each refused with exit 1 and nothing written (BadValue): `pinax: --evidence applies to
`new resource``; `--subject` without it, `pinax: --subject applies to --perf-review and --evidence`; `--subject` a value
its field refuses; for yourself (no `--subject`, an empty one or `me`) without a slug, `pinax: --evidence for yourself
needs a slug (a page about a person takes a neutral ID)`; about a person with a slug, `pinax: a sensitive page gets a
neutral ID: omit the slug`. Your own page is `resources/<slug>.md`, a person's `resources/<neutral id>.md` with
`subject: "[[<p>]]"` (which must name one person page, as `with` must), each with `tags: [evidence]` and the evidence
skeleton (`## Evidence` under the title and its comment). `--perf-review` (a performance review, one page per review
date) is refused first while `contexts.meetings = off`, with the same ContextOff refusal; then, in this order, each
refused with exit 1 and nothing written (BadValue): `pinax: --perf-review applies to `new resource``; no `--due` (or an
empty one), `pinax: --perf-review needs --due YYYY-MM-DD (a review page is one per review date)`; `--subject` a value
its field refuses; for yourself (no `--subject`, an empty one or `me`) without a slug, `pinax: --perf-review for
yourself needs a slug (a page about a person takes a neutral ID)`; about a person with a slug, `pinax: a sensitive page
gets a neutral ID: omit the slug`. Your own page is `resources/<slug>.md`, a person's `resources/<neutral id>.md` titled
`Performance review` with `subject: "[[<p>]]"` (which must name one person page), each `planned` with `due` and `tags:
[perf-review]` and the review skeleton (`## What is judged`, `## Assessment`, `## Evidence` over its comment, `##
Outcome`).

### Set, unset, done, tag
`pinax set P FIELD VALUE`, `pinax unset P FIELD`, `pinax done P` and `pinax tag P (+t|-t)…` (writers) rewrite one page's
frontmatter in place, P resolved as every command resolves a page (`pinax: no page matching '<P>'`, NotFound; `pinax:
ambiguous ref '<P>': <paths>`, Ambiguous), and print one line on stdout, exit 0; `updated` becomes today; a page whose
text would not change is not written. `set` (VALUE may start with a dash) prints `<path>: <field> = <value>` (a list `,
`-joined). Before the page is read: a field the registry does not mark settable is `pinax: field '<f>' is not settable
via `set` (settable: ['<name>', …, sorted])` (FieldNotSettable), a blank value `pinax: empty value
for '<f>' — use `pinax unset <P> <f>` to remove it` (BadValue). The value: `status` one of the schema's (`pinax: status
must be one of [<names>]`), crossing into active stamping `started`, into done `finished`, when the page has none
(setting the status it has stamps nothing); `attention` one of the schema's (`pinax: attention must be one of ['focus',
'tracking'] (unset it for ordinary work)`); a core date field (`started`, `finished`, `due`, `verified`) a real
YYYY-MM-DD or `today` (`pinax: <f> must be an ISO YYYY-MM-DD date (or 'today')`); a shape field coerced by its registry
row: stripped, `with` a comma list each made `[[…]]`, `subject` `me` or made `[[…]]`, a date `today`, else refused
`pinax: <f> <why>` as `check` words a bad value (all BadValue); `parent` made `[[…]]` when bare; the other core fields
as given. `unset` prints `<path>: <field> unset`, or `<path>: <field> already unset` and writes nothing; a required
field is `pinax: cannot unset required field '<f>' (required: ['title', 'kind', 'status', 'created', 'updated'])`
(FieldNotSettable). `done` sets `status: done` and `finished` today unless the page has one, and prints `<path>: done
(<finished>)`. `tag` takes `+tag` (`[a-z][a-z0-9-]*`) or `-tag`, each change in turn, and prints `<path>: tags = [<tags,
sorted, once each, `, `-joined>]`, the field dropped when none is left, or `<path>: tags unchanged` and writes nothing;
refused (BadValue): no change (`pinax: name the changes: +tag to add, -tag to remove`), a change without its sign or its
tag (`pinax: '<change>': write +tag to add a tag or -tag to remove one`), a tag that is none (`pinax: '<tag>' is not a
tag: lowercase letters, digits and hyphens, starting with a letter`). Refused, exit 1, nothing written: a page without
frontmatter (`pinax: <path> has no frontmatter`, NoFrontmatter); a page the write would break (InvalidPage): `pinax:
refusing to write invalid page:` (`done`: `pinax: refusing to write invalid page — these problems pre-date `done`; fix
the listed fields (or run /pinax --sync) and retry:`) then each error on its own line indented two spaces: the page's
validation errors as `check` words them (`tag` passes over a shape's missing field, so a series may be tagged before it
has its `with`); for `set` of `with`, `subject` or `parent`, each `with` or `subject` reference but `me` that names no
single file (`<path>: broken link [[<t>]] — no such page` or its ambiguous form, as `pinax links` words them), each that
names a page that is not a person (`<path>: '<with|subject>' names [[<t>]], which is not a person page (tag person)`),
each parent loop through the page (as `check` words it); for `set` or `unset` of a goal's `horizon` or `parent`, each
horizon nesting error the write would add (one already in the store blocks nothing). `tag` removing `person` from a page
another page's `with` or `subject` names: `pinax: refusing: other pages name this one as a person — repoint or clear
their field first:` then each new finding, indented (InvalidPage). A page that cannot be read: `pinax: <path> is still
ciphertext — run `pinax encrypt --unlock`` or `pinax: <path>: cannot be read (<why>)`.

### Move
`pinax mv P DEST [--event] [--parent P]` (a writer) moves the page P resolves (as every command resolves a page) to
`DEST.md` and rewrites every link to it. DEST is `<bucket>/<slug>`, `.md` optional, read as a path (slashes at its ends,
repeated slashes and `.` parts read away), each part in `new`'s whitelist `[A-Za-z0-9][A-Za-z0-9._-]*`. Checked in
this order, each refused with exit 1 and nothing written: no DEST, `pinax: give a destination (<bucket>/<slug>), or
--neutral for a sensitive page` (BadValue); while meetings are on, a sensitive page (outside raw/), `pinax: <path> is a
sensitive page with a neutral ID: a neutral ID never needs renaming — change what it says with `pinax set <stem> title
…`` when it sits at its neutral path (a series or a report directly under its bucket by a neutral stem,
`<bucket>/<id>.md`; a meeting page at its series' path for its date: the whole path is judged, as N1 judges it, so a
neutral stem in a folder that names the person, `resources/jane-doe/n-7k3q9x.md`, is not at its neutral path), else
`pinax: <path>: a sensitive page needs a neutral ID — `pinax mv <stem> --neutral` (it is never given a readable stem)`
(BadValue); a file of raw/ without `--event`, `pinax: '<path>' is in raw/, which is immutable — only a note you wrote
for yourself may leave it, as an event page: add --event`, or under raw/inbox/, `pinax: <path> is an inbox capture —
file it into a page and delete it instead` (BadValue); `--event` or a non-empty `--parent` elsewhere, `pinax:
--event/--parent apply only when moving a note out of raw/ (use `pinax set <page> parent …` on a page that is already
one)` (BadValue); a file under no bucket, `pinax: '<path>' is not a bucket page — only pages under
archive/areas/goals/mocs/projects/resources can move (index/log/raw stay put)` (BadValue); `pinax: invalid destination
'<DEST>' — use <bucket>/<slug>, e.g. archive/<stem>` (InvalidSlug: absolute, fewer than two parts, or a part outside the
whitelist); `pinax: destination bucket '<b>' must be one of ['archive', 'areas', 'goals', 'mocs', 'projects',
'resources']` (BadValue); a raw/ note sent elsewhere than resources/, `pinax: an event page lives in resources/ — use
resources/<slug>` (BadValue); `pinax: destination already exists: <path>` (PageExists); on a rename (the stem changes),
`pinax: renaming to '<new>' would make bare [[<new>]] links ambiguous with <paths, sorted> — pick another slug` and
`pinax: bare [[<old>]] links are ambiguous with <paths, sorted> — fix them to the path form first (pinax links shows
them)` (StemClash: any other markdown file of the store, as `new`'s StemClash counts them); a file it must read that is
still ciphertext, `pinax: <path> is still ciphertext — run `pinax encrypt --unlock``. The rewrite
is textual, in every markdown file of the store after the move (the moved page included) but raw/ and the root's
AGENTS.md, CLAUDE.md and README.md, frontmatter and body alike, outside the verbatim spans (`links`'): `[[`, optional
spaces or tabs, the old path without `.md` (always) or the old stem (on a rename), optional spaces or tabs, then `]`,
`|` or `#`, becomes `[[<ref>` and that character, `<ref>` being the new stem for a page directly under its bucket whose
stem no other markdown file shares, else its path without `.md`. The moved page, when it has frontmatter, is written
back canonically with `updated` today. `--event` adopts a raw/ note as an event page: one without frontmatter gets
`title` (its first `# ` heading, else its stem, dashes made spaces, in title case), `kind: resource`, `status:
done`, `owner: me`, `created` (the date its stem starts with, else today), `updated` today; either way `tags` gains
`event` (sorted, once each) and `--parent` sets `parent` (a bare one made `[[…]]`); a page that breaks the schema is
refused before anything moves, `pinax: the adopted frontmatter would be invalid (fix the note by hand, then run this
again):` then each error indented two spaces (InvalidPage). On stderr, a
note that never refuses: to archive/ with a status but done or archived, `note: status is '<status>' — archive/ holds
finished work; pinax set <ref> status archived`; elsewhere, a kind whose bucket is another, `note: kind '<kind>' pages
normally live in <bucket>/ — moved anyway`. On stdout: `moved <old path> → <new path> (<n> link(s) rewritten in <m>
file(s): <paths, sorted, `, `-joined>)` or `moved <old path> → <new path> (no links to rewrite)`, then reindex's lines
and notes (index.md rebuilt as `pinax reindex` rebuilds it); exit 0. The RelocationHook lets a context refuse a move
first, before its destination is read, and, once the move is computed (its paths, the moved page and the files
rewritten) and before anything is written, refuse it or give lines printed on stdout or stderr after reindex's (N2's
commit order). The tasks of a renamed page: a page with frontmatter tagged `person` or `series`, with no `task_tag`,
whose stem the move changes in more than its capitals, is known to the tasks by its stem in lower case, so once the move is written each open
task that carries the old one gets the new one in its place, all in one commit of those tasks (Task), and `<n> task(s) now tagged
+<new>` is the last line on stdout. They come after the rest of the move and never undo it, and change nothing of its exit: what could not be done is one line on
stderr, `note: <n> task(s) still tagged +<old> (<why>)`, none of them changed then, or `note: tasks tagged +<old> could not be read
(<why>)` when the task read (under Tools) is unavailable, then ` — `pinax task list --tag <old>` names them; for each, `pinax task set <id> --untag
<old> --tag <new>``. Tasks off, or none that carries it: nothing. They are read only for such a page. N2's commit order (while meetings are on): when the files the move rewrites, with the page itself, hold a
sensitive page and a person page it names (a meeting page standing for its series' people), after reindex's lines and
before what became of the tasks, `N2: these changes stage a sensitive page together with a person it names, so they cannot be one
commit — commit them in this order (each one passes the gate):` then a line `  pinax commit <paths>` for each of: the
new paths, the other files rewritten (index.md and the directories left out), the sensitive ones rewritten, the old
paths; a page that cannot stand beside its renamed copy for a commit (an evidence page, a meeting page, a page with
`repos`; a person page always can) is refused instead, `pinax: <path>: renaming it rewrites links in <people> and in
<sensitive pages> — a sensitive page and a person it names, which N2 refuses in one commit — and it cannot stand beside
its renamed copy for a commit (<why>). Do it in three commits:` then the three numbered steps (BadValue).

`pinax mv P --neutral` (a writer) gives the sensitive page P resolves its neutral id. Checked in this order, each
refused with exit 1 and nothing written: a DEST too, `pinax: --neutral picks the new name itself: give either a
destination or --neutral`; `--event` or a non-empty `--parent`, `pinax: --event/--parent do not combine with --neutral`
(BadValue); `contexts.meetings = off`, the ContextOff refusal `new --series` gives; a page that is not sensitive,
`pinax: <path> is not a sensitive page: only series, their meetings, and reviews or evidence about a person get neutral
IDs`; one at its neutral path (judged on its whole path, as plain `mv` and N1 judge it), `pinax: <path> already has its
neutral ID: a neutral ID never needs renaming — change what it says with `pinax set <stem> title …``; a meeting page of
a series with no neutral id, `pinax: <path> is a meeting page: its series gets the neutral ID (pinax mv <series stem>
--neutral), and every meeting page follows it`; a meeting page with no date in its file name and no valid `created`,
`pinax: <path> is a meeting page with no date (none in its file name, no valid `created`): set `created` to the
meeting's date, then run this again`; two meeting pages bound for one path, `pinax: two meeting pages would both move to
<path>: one page per series per date — merge them first`; `pinax: destination already exists: <path>`; N2's refusal
above (BadValue). A series or a report moves to `resources/<new id>.md`, a fresh id, never the one it had (one whose
neutral stem sat in a folder that names the person gets a new one too: history already ties that id to the name), each
meeting page of a series (its `parent` the series, wherever it sits) to `resources/<id>/<date>-<id>.md` (its date from
its file name, else `created`), and the series' emptied folder is removed; a meeting page of a neutral series moves to
its path there. Every link to a renamed page, in the files `mv` rewrites, keeps its form (`[[<old path>` becomes `[[<new
path>`, `[[<old stem>` `[[<new stem>`); the first page renamed gets `updated` today. On stdout: `renamed <old path> →
<new path>` for each, `<n> link(s) rewritten in <m> file(s)` (then `: <paths, sorted>` when there are any), reindex's
lines, N2's commit order, and what became of the tasks of the page's old stem, as above; exit 0.

### Find
`pinax find <words>… [--changed P] [--limit N] [--json]` (a page reader; `--json`, a contract read: pinax.find/2) lists the pages, and the files of the log and of `raw/`, that speak of the words, joined by spaces. A page is found when its title, its summary or its
text has one of them, in any of its English forms (Porter's stems), in any case, with or without accents. Words too common to tell pages apart (the English list of NLTK) are passed over, unless there is no
other. Not searched: HTML comments, generated blocks, `index.md` and the other generated files. First comes the page that has most of the words, a word given in several forms being one, however long it is; of those with as many, live work, then the one SQLite's `bm25` puts first, then by path. When it lists something, it first says how to
read it, `Excerpts only: open whole each page that could matter, once, before you answer, and name those you passed over that may matter too.`, and a blank line (not with `--changed`, nor in `--json`). It
has three groups, `Current`, `Records` (done, dropped and archived pages, those under `archive/`, event and digest pages) and `Sources`, at most N each (10, 5 and 5), under its name, an empty group left out, a blank line between them.
A page has up to three passages, those with most of the words first, then by `bm25`, then by line, each with the line of the file it starts on, at most 240 characters (a longer paragraph is cut at a word, `…` at the cut).
Per page: `<path> · <title>[ · <status>][ · updated <date>]`, then the first of its passages, `  <line>: <text>`, cut the same way at 160 characters.
`Sources` are `log.md`, the Markdown files directly in `log-archive/` and the Markdown files of `raw/`, at any depth, `raw/inbox/` among them: per file its path, then its passages, up to three, cut at 160 too. They are found, read and ordered as pages are, but weighed among themselves, so what they hold moves no page; one that is not UTF-8 is passed over, and one still encrypted stops the search.
A review or evidence page about a person is never listed, and neither is a file of `raw/` that such a page names, or that names such a page, as a capture's `about` does. Those that would have been listed otherwise are counted together, `left out: <n> review or evidence page[s] about a person`, last. An entry of the log
(from a line that begins with `- ` and a date to the next such line or a heading; one with no date, that no dated one stands before under the same heading, to the next line that begins with `- `) that names one of these pages or files is not searched, nor counted. To name is a `[[link]]` that leads there, or leads nowhere and has its file name in any case; its path written out; or a capture's `about` that resolves to it. A name a page had before it was moved is not known: `mv` rewrites the links of the log, but neither `raw/`, which is never edited, nor a path written out. `nothing found` when nothing is; exit 0.
`--changed P` lists the pages a change of P (resolved as `links --to` resolves it) may have left out of date, in one list with no heading, ` · found`, ` · linked` or ` · parent` ending each first line, which begins as above; under it all its passages, whole, then, active or blocked, `  next: <next>` and `  check: <what its `## Tracker` names, `, `-joined>`: at most N (20) the
words find, then every other page that links to P or that P links to, by path, but P's parent, which is last and always `parent` when the words did not find it. P and the records are left out, its parent too when it is one; the pages
about a person are left out and counted, the log and `raw/` have no part in it. `--limit` is a whole number, 1 or more (else a usage error); words with no letter or digit in them are `pinax: there is no word to look for in '<words>'`, exit 2.
A page that cannot be read stops it as it stops `q`.
What it reads is kept in `.git/pinax/find-v1.db`, an SQLite database that its owner alone may read, whose `user_version` is 2: for each page, and apart from them each file of `Sources`, its path, the SHA-256 of its text (the log's without the entries not searched), its words and its passages. It is
the one file of that folder that holds words of the pages (D-081). Nothing commits or sends it. Each run opens it, then reads every page (and, without `--changed`, every file of `Sources`) and brings the database up to date with those whose digest differs, so an edit made in any way is found. One that
is missing, of another version or no database is made again, by one search at a time: another waits for it and uses it. One that cannot be taken away to be made again, cannot be written (a lock took it away meanwhile), or is damaged further in, stops the search: `pinax: the search's database, .git/pinax/find-v1.db: <why>`, and for a damaged one `; delete it, and the next search makes it again`, exit 1; so does a store with no repository to keep it in, `pinax: <store> is not a git repository` (NotARepository). `pinax encrypt --lock` takes away every `find-v*` there.

### Milestone
**A milestone's code** (D-101) ends its line, `- [ ] 2027-01-31 — Report sent ^m7k2f`: a space, then `^m` and four lowercase letters or digits, on the line of the box when the text goes on under it. A line that ends otherwise has none, and the code is no part of its
text. It is given only on a page of a kind that has milestones (goal, initiative, project, area), to every box under `## Milestones` (outside verbatim spans and generated blocks), nested ones, those with no date and those `check` does not understand among them.
It is made as a neutral id is, its four characters those of `pinax.milestone/1`, the date (empty when it has none) and the text, NUL between them, and made again while another on the page has it, and it stays when they change. When two on a page have one code, the one with the text and the date it was
committed with keeps it (HEAD's text of the page; in the commit of a page that moved, that of the pages the commit takes away), or the first when neither or both do; each other is given another. A code is given by a commit (Reindex) to the pages it commits, never to a file of raw/ or another that is no page: the page in the store is given it too, on each line that still reads as what is committed, and what was written in it meanwhile stays as it is and out of the commit. It is given by a sync (Sync) and by the commands below, which write
what a commit would. A page's text without its codes is what its news (What changed), the page that is looked for where one was moved, and the lines a commit is judged to add (Check) go by.

`add`, `done` and `reopen` are writers, `list` a page reader and `list --json` a contract read. P is resolved as every command resolves a page. The three write the page alone, `updated` today, with every code it lacked,
and refuse what `set` refuses of a page (NoFrontmatter, InvalidPage, one that cannot be read).
`pinax milestone add P DATE TEXT` writes `- [ ] <date> — <text> <code>` before the first milestone of a later date that is not nested, else after the last one and what is of its item, as CommonMark has it, with the mark (`-` or `*`) of the first; under a heading that has none, after
what is written there; with no such heading, `## Milestones` is made before `## Decisions`, else at the page's end. It prints `added <code> of [[<page>]]: <date> — <text>`. Refused (BadValue), nothing written: `pinax: <path>: a page of kind '<kind>' has no milestones (kinds that have: goal, initiative, project, area)`;
`pinax: '<date>' is no date: a milestone's is an ISO YYYY-MM-DD date`; `pinax: a milestone's text is one line, and not empty`, the whitespace around it dropped; and `pinax: a line with this text is not read as a milestone with it: '<text>'`, as one that ends as a code does.
`pinax milestone done P CODE` ticks the milestone and prints `reached <code> of [[<page>]]: <date> — <text>` (without its date when it has none); `pinax milestone reopen P CODE` unticks it, `reopened …`. One already so is `<code> is reached already` or `<code> is not reached`, nothing written, exit 0.
CODE is taken with its `^` or without. One the page does not have is `pinax: no milestone ^<code> in [[<page>]]: it has <codes, `, `-joined, in the page's order>`, or `none` (NotFound).
`pinax milestone list P` prints a line for each, in the page's order: `<code>  [ ] <date> — <text>`, `[x]` for one reached, `(no code yet: a commit gives it one)` in the code's place; `no milestones` when there is none, as on a page of a kind that has none.
`pinax milestone list` with no P prints each milestone that is not reached of every page of a kind that has them and that is not over (its status `done` or `archived`, or the page under `archive/`): `<date>  <code>  [[<page>]] — <text>`, `no date` in the date's place when it has none, `(no code yet: a commit gives it one)` in the code's, by date, then by page as it is
written there, then in the page's order, those with no date last; `no open milestones` when there is none. A page is named by its path when another has its slug, as `find` names it. A page that cannot be read is refused, as `q` refuses it. `--json` of either is pinax.milestones/2.
Beside these commands the code is shown by `pinax find` alone, which quotes a line as it is written: not by the day, the review, a meeting, `check` or the app.

### Links
`pinax links [--strict] [--json]` (a page reader) lints the store's internal links. A `[[wikilink]]` (`[[target]]`,
`[[target#heading]]`, `[[target|label]]`) names a markdown file of the store (one of its files, as Pinax lists them; never under a
hidden directory or the top-level `tmp/`): a bare target by its stem, which one file must have, a path target by its
path without `.md`. The links read are a page's `parent` (a bare `parent: hub` too), `source`, `links`, `with` and
`subject`, and its body outside the verbatim spans: code fences (``` or ~~~ indented by at most three spaces, closed by
the same character at least as long with nothing after, an unclosed one running to the end), HTML comments, inline code
(a backtick to the next on its line); an indented code block is no span. The sources are the pages (bucket by bucket,
then by path), then `index.md` and `PERSONAL.md` when no rule ignores them (never through a link); AGENTS.md,
CLAUDE.md, README.md, log.md, raw/ and log-archive/ are never linted, and a source that cannot be read is skipped (an
`index.md` or `PERSONAL.md` still ciphertext refuses the run: StoreLocked). Errors: `<path>: broken link [[<target>]] —
no such page` and `<path>: ambiguous link [[<target>]] — matches <paths, sorted>; use the path form`, a source's targets
sorted. Warnings: `<path>: relative markdown link (<target>) — internal links are [[wikilinks]], external ones full
URLs; a relative path breaks silently when either side moves`, for a `[text](target)` that is not an image's and whose
target has no scheme and is no `#anchor`. Text: each warning as `warning: …`, then each error as `error: …`, on stderr,
then `pinax links: <n> broken/ambiguous internal link(s)` when there are errors; `links ok` on stdout when there is
neither. `--json` prints `{"errors": […], "warnings": […]}` instead (uncontracted, non-ASCII escaped). Exit 1 on errors,
and on warnings with `--strict`; 0 otherwise.
`pinax links --to P` (a page reader; an empty P is none, so the lint runs) prints the pages that link to P (by its stem
or its path; P itself never), one per line, each as a link writes it (the slug of a page directly under a bucket, the
path without `.md` deeper), sorted; `(no pages link to <stem>)` when none does. `--json` (a contract read) prints
pinax.links/1 instead. P is resolved as every command that names a page resolves it: the store file at its path (from
the store's root, or absolute inside the store), then that path with `.md`, then the one page whose stem is P's; `pinax:
no page matching 'P'` (NotFound) or `pinax: ambiguous ref 'P': <paths, in the pages' order>` (Ambiguous), exit 1,
nothing on stdout. An absolute path outside the store is resolved by its stem, never read.

### Task
`list` and `show` are page readers, the others writers (Encryption state), and none writes a page: a change is one commit of the task's own files (The tasks of a store), every other file and what is staged left as they were. A store that never had a task has none. An ID is the
task's permanent id or a start of it of eight characters or more, `task:` before it or not, looked up among the open and
the finished tasks; printed, it is `task:` and the first eight. A refusal is `pinax: <message>` on stderr, exit 1: `no
task <ID>` (NotFound), `ambiguous task <ID>: <whole ids>` (Ambiguous), `tasks off: local.toml — set tasks.enabled =
true in local.toml` (ContextOff), `tasks unavailable: <file>: <why> — git -C <store> checkout -- tasks/<file>` (BadValue; `<file>` is `open/<id>.toml` or `done/<id>.toml`, and the command puts it back as it was last committed), or, in a store of 23, that they wait to be moved (The tasks of a store). A change that cannot be committed changes nothing: `tasks not
changed: <why>. Put that right, then try again.`, `<why>` the first error git said, `tasks/<file> is staged, and not committed yet`, `store v<N> is newer than this CLI (v24): rebuild before committing`, or, when git's lock is taken there, `tasks not changed: another program is using git in this store: it holds `<lock>`. Let it finish, then try again. If none is running, remove that file.` Every other refusal here is BadValue
unless it says otherwise. What follows a change is said under Hook protocol.

`add TEXT` prints `added task:<id> <text>` and keeps the text as given. `--owed` and `--waiting` (one of them) put `tasks.owed_tag` or `tasks.waiting_tag` and need `--with`
(`<flag> needs --with <person>`, MissingArgument); an empty setting is `<key> is not set in pinax.toml: name the tag it
puts` (BadValue), in `list` and `set` too. The two are `owed` and `waiting` unless the store sets others, an empty one is off, and the same tag for both is an error of `pinax config --check`. `--with PERSON` puts the person page's `task_tag`, else its stem, in lower
case (another page: `<path> is not a person page (tag person)`). `--page P` ties the task to the page by its stem, or its
path without `.md` when the stem is not one page's (`<path>: a task cannot be tied to a page whose name has capitals`).
`--due` takes `YYYY-MM-DD` or `today` (`'<x>' is not YYYY-MM-DD (or 'today')`); `--tag` one word not starting `project:`,
put in lower case (`'<t>' is not a tag: one word, not starting with project:`). An empty text or one of several lines: `a task's
text is one line, and not empty`. `--note TEXT` writes its notes, of any number of lines.

`list` gives the open tasks every filter keeps, oldest first by creation date, then by id: `task:<id>  <text>`, then
` · ` before each it has of `owed to <names>`, `waiting on <names>` or `with <names>` (neither owed nor waiting), `due
<date>` and `<page's title>`; `no open tasks` when none. `--json` is pinax.tasks/1: the head and `tasks`, each `{id,
text, state: open|started|stopped, owed, waiting, with, page, tags, due, created, age_days}`: `owed`, `waiting` and
`with` lists of PageRefs (`with` everyone it is with; `owed` and `waiting` the same people when it carries that tag),
`page` a PageRef or null.

`done`, `start` and `stop` print `done|started|stopped task:<id> <text>`; one already so is `task:<id> is done already`,
`is started already` or `is not started`, exit 0. `start`, `stop` and `set` of a finished one are `task:<id> is done:
reopen it first`. `reopen` makes any finished task open again, started or stopped as it was when it was finished, and prints
`reopened task:<id> <text>`; an open one is `task:<id> is open already`.

`set ID` takes `add`'s flags and `--untag T`, `none` clearing `--due`, `--page` or `--with`; `--with` replaces everyone
it was with, `--owed` and `--waiting` each other (neither needs `--with`), `--untag` wins over a tag put; it prints
`changed task:<id> <text>`. `--text TEXT` changes what it says, by `add`'s rules; `--note TEXT` replaces its notes, an empty one takes them away. A `set` that changes nothing makes no commit. No flag is `set needs a flag saying what to change: --text, --owed, --waiting, --with, --page, --due, --tag, --untag or --note`
(MissingArgument).

`show ID` prints a task whole, open or finished: the line `list` prints for one; `open`, `started`, `stopped` or `done <date>`; `created <date>`; `<name>: <value>` for each of its `[fields]`, by name; then an empty line and its notes, when it has any. `--json` is pinax.task/1: the head and `task`, the keys
pinax.tasks/1 gives of one (`state` `done` too), then `done` (a date or null), `fields` (an object of texts) and `notes` (null when it has none). Its screen in the web app shows them too (The tasks, under Web). No other output or contract says a task has notes.

### Meet
`pinax meet REF [--date YYYY-MM-DD|today] [--topic TEXT]` (a writer) creates or refreshes the meeting page of a series
on a date (today without `--date`): REF is the series (a page tagged `series`) or a person page, meaning the one active
series whose `with` (the references that resolve) is exactly that person. Each refused with exit 1 and nothing written,
in this order: `--json` without a read, `pinax: --json goes with --series, --prep or --list (the reads)`; `--series`
with REF, `--date` or `--topic`, `pinax: --series lists every series: it takes no series, no --date and no --topic`;
`contexts.meetings = off`, the ContextOff refusal `new --series` gives; no REF, `pinax: name a series or the person it
is with: pinax meet <series|person> [--prep | --list | --date D], or pinax meet --series` (MissingArgument); `--topic`
with `--prep` or `--list`, `pinax: --topic adds a topic: it does not go with --prep or --list`; REF resolved as every
command resolves a page; `pinax: '<REF>' is not a page with frontmatter`; `pinax: '<REF>' is neither a series nor a
person page`; `pinax: no active series with <REF> (a 1:1 series has exactly that person in `with`; create one: pinax new
resource --series --with <stem> --cadence 1w)` (NotFound); `pinax: <n> active series with <REF>: <title> (<stem>), … —
name one by its ID` (Ambiguous); a series not active, `pinax: <path> is <status>, not active: a series that ended gets
no more meetings (pinax set <stem> status active to resume it)`; the topic (whitespace collapsed) empty, `pinax: the
topic is empty`, starting with `↩` or struck (`~~…~~`), `pinax: a topic cannot start with the carry arrow or be struck
through`, holding `<!--` or `-->`, `pinax: a topic cannot contain an HTML comment marker`; with `--topic` and no
`--date`, a series with no planned meeting and no next date, `pinax: <path> has no planned meeting and no cadence to
date the next one: name the date with --date`; `pinax: --date '<D>' is not YYYY-MM-DD (or 'today')`; a held meeting on
the date, `pinax: <path> is done: a held meeting is not rewritten`; a file at the meeting's path that is not the series'
meeting, `pinax: <path> exists but is not a meeting of <stem>: its `parent` should be [[<stem>]]`; a topic for a past
date with no page, `pinax: <date> is before today and has no meeting page: a topic goes on a meeting that has not
happened yet (name a later --date, or start that meeting first)`; a topic the page already has, `pinax: '<topic>' is
already a topic of this meeting` (each BadValue but where another code is named). A new page is
`resources/<id>/<date>-<id>.md`, its frontmatter `title` `<series title, else its stem> — <date>`, `kind` resource,
`status` planned (done for a past date, with `finished` the date), `owner` me, `created` and `updated` today, `parent`
`[[<id>]]`, `tags` [event], its body `# <title>`, `## Topics` with its comment (`<!-- Checkboxes: tick a topic once it
has been talked through. `pinax meet` copies every still-open` / `     topic of the series here, marked with an arrow.
Drop one on purpose by striking it: - [ ] ~~text~~ -->`) and a line `- [ ] ↩ <id> — <text>` for each topic still open
after the series' meetings held before the date, `## Promises` with its region, `## Notes`, `## Decisions` with its
comment (`<!-- APPEND. `- <what was decided>`. A decision that outlives the meeting also goes to the parent page's ##
Decisions. -->`). A planned page is refreshed: the Topics heading and comment after its H1 when it has none, the open
topics it lacks after the comment, its Promises region replaced (else put under `## Promises`, else before `## Notes`,
else at the end); `updated` today only when the text changes; nothing else is read or rewritten. A topic is a checkbox
line under `## Topics` (generated regions and verbatim spans blanked), open, ticked (`[x]`) or struck (`~~text~~`); its
id is `<the date of the meeting it was first raised on>#<the first 6 hex of the SHA-1 of its text, whitespace
collapsed>`, a carried one keeping the id it was carried with whatever its words say now; a topic is open when the
latest held meeting that has it neither ticks nor strikes it. `--topic` adds `- [ ] <topic>` last in the Topics section
of the series' next meeting (its earliest planned page, else its next date or today when that has passed; created when
it does not exist yet, or on `--date`). The Promises region: `<!-- BEGIN generated: pinax meet — open tasks for
this series on <today> -->`, then `I owe:` and the open tasks tagged `tasks.owed_tag`, `They owe:` and those tagged
`tasks.waiting_tag`, each `- <summary, whitespace collapsed, `-->` made `→`> (since <created date>) — task:<its id's
first 8>` by created date then uuid, or `- none`; the tasks being those carrying one of the series' task tags (its
`task_tag`, else each person's `task_tag`, else their stem); `tasks unavailable (<why>) on <today>` when they
cannot be read, `no task tags configured (tasks.owed_tag, tasks.waiting_tag in pinax.toml)` with both set empty; then `<!--
END generated -->`. On stderr, for each other planned meeting, `note: <path> is still planned — delete it if the meeting
moved, or `pinax done` it if it was held`, then `unchanged <path>` when nothing changed; on stdout the page's path when
it was written; exit 0.
`pinax meet REF --prep` (a page reader; `--json`, a contract read: pinax.prep/4) writes nothing: `<title> — prep
(<today>)`, `last <date|—> · next <date|—>[ · overdue]`, with a held meeting a blank line and `Since you last met` (below), a blank line, `Open topics (<n>)` and `  - ↩ <id> — <text>`
each (`  (none)`), a blank line, `Promises` and the region's lines indented two spaces, of a group those of this meeting alone (below) and, when others are open, `  <n> more with them, not of this meeting: pinax task list --with <person>`, then with a held meeting a blank
line, `Last decisions (<date>)` and the non-blank lines of its `## Decisions` indented two (`  (none)`), then a blank
line and the notes, `no ## Topics section on <path>` for the latest held page and each planned one without the section.
`--list` (likewise; pinax.meetings/1): `<date>  held   |planned  <path>` per meeting, newest first. `--series`
(likewise, no REF; pinax.series/2): `<stem>  <title>  last <date|—> · next <date|—>[ · overdue]` per series, in the
document's order, or `(no series)`. `--prep`, `--list` and `--series` are mutually exclusive (a usage error, exit 2).

*Since you last met* (D-088) is `Since you last met (<date>)`, the day of the latest held meeting, which ends at midnight, then the pages with
news and the tasks done, or `  nothing new`. **The work of a meeting** is the goals, initiatives, projects and areas that the series' page, its
last held meeting or its planned ones link to, and those that link to the series or to one of its meetings, planned or held; a page linked only to a person is not
of it. Each with news is `  [[<page>]] <title> · <status>` and its news, a line each: `    new`, a page made since, or `    now <status>`, when it was another that day; `    reached: <milestone>`,
one ticked since. A milestone is the one that had its code that day, whatever its words and its date were; two with codes that differ are never one. When either has no code, as in a page's text of before it had them, it is matched by its words and date: not told is one ticked already that was given another date; when one ticked that day is gone and had the same date, it is that one reworded and is not told (of two with one date, one tidied away hides one newly ticked; one with no date is always told); `    decided <date>: <decision>`, one of its `Decisions` dated after that day and not struck through whole; `    next: <next>`, when it was another. Those `blocked` come first, then those not finished, then the finished, each by title.
What a page was that day is its last version committed by the end of it, wherever the page was then; when the history does not reach that day only decisions are told. Then `  Done between you`,
the tasks owed or waited for, of the series' people, finished after that day, the latest first: `    I: <text> (<date>)`, or `    They: …` for one waited for.
Of a series `with` more than one person, **the promises of a meeting** (and what was done between them) are the tasks one of its meetings names (`task:<id>`, outside what Pinax generates), or put under the series, one of its meetings or its work. One that is another series' in the same way
(named on its meetings, put under it or under one of them) and not this one's is left out, and not counted. Of a series with one person they are all. What `pinax meet` writes on the page is all that is open with them, of either.
A review or an evidence page is never of the work; a line that links to one is left out, as is a task tied to one; and of a group, so is a line, or a task, whose words link to a series with one person, or to its meetings.
`pinax evidence [<person>] "<text>" [--page REF] [--from PERSON] [--date YYYY-MM-DD|today]` (a writer) prepends one
evidence line to the subject's evidence page and prints the page's path on stdout, exit 0. The words are the text,
joined by spaces, except that when there are two or more and the first names a person page, that person is the subject;
otherwise the subject is you. The line is `- <date> — <text>[ — [[<page>]]][ (from [[<person stem>]])]`, `<date>` today
unless `--date` gives one, `<page>` the page `--page` resolves to (its stem, its path less `.md` when its stem is shared
or it is not directly under its bucket), put on top of the page's `## Evidence` section, after its opening comment and
the blank lines after that (the section is added under the page's `# ` title, or at its top, when it has none), and the
page's `updated` becomes today; the file ends with a newline. The
subject's evidence page is the one page tagged `evidence` whose `subject` names that person (yours: no `subject`, an
empty one or `me`). Refused with exit 1 and nothing written, in this order: `--json` without `--list`, `pinax: --json
goes with --list: pinax evidence [<person>] --list --json`; while `contexts.meetings = off`, ContextOff; no text,
`pinax: evidence needs some text: pinax evidence [<person>] "<what happened, impact>"` (MissingArgument); a text holding
a line break or `[[`, `pinax: the text is one line without [[links]] (point at a page with --page, a person with
--from)`; `pinax: --date '<d>' is not YYYY-MM-DD`; a `--page` no page resolves to, the resolver's refusal (`pinax: no
page matching '<ref>'`), or one without frontmatter, `pinax: --page '<ref>' is not a page with frontmatter`; `pinax:
--from '<ref>' is not a person page`; no evidence page, `pinax: no evidence page for you: create one — pinax new
resource <slug> --evidence` or `pinax: no evidence page for <person stem>: create one — pinax new resource --evidence
--subject <person stem>`; two, `pinax: two evidence pages for the same subject: <paths, sorted>` (BadValue but where
named). An evidence line has the form `- YYYY-MM-DD — <what happened, impact>[ — [[page]]][ (from [[person]])]`: a real
date, a text that starts with no space and holds no `[[`, then the optional link and source, the line's trailing
whitespace aside.
`pinax evidence [<person>] --list` (a page reader; `--json`, a contract read: pinax.evidence/1) writes nothing:
`<date>  <text>` for each line of the evidence form under the subject's evidence page's `## Evidence` (the first such
page by path), as stored, newest first, or `(no evidence)`; exit 0. A person that names no person page is refused,
`pinax: '<ref>' is not a person page` (exit 1); `--list` with `--page`, `--from`, `--date` or a text after the person,
`pinax: --list reads one subject's evidence: pinax evidence [<person>] --list [--json]` (BadValue, exit 1).
pinax.evidence/1 is the head, `subject` (the person's PageRef, null for you), `page` (the evidence page's PageRef, or
null) and `lines`, each `{date, text, page, from}`, `page` and `from` the PageRefs their links name (null when none, or
when a link names no single page); a store the document cannot read gives the head, nulls and `[]`.

`pinax perf <review page> [--write] [--json]` (a page reader; `--write` a writer) gathers what a perf review's Evidence
region is made of and prints the region without its two marker lines (`Evidence:` and its lines or `- none in the
window`, then `Meetings held:`, `Pages that started or finished:`, `Log entries:` and `Kept:`, `Late:`, `They owe:`, `I
owe:` when they have lines; when the tasks cannot be read, `tasks <state> (<why>) on <date>: promises not collected`, read back as well with the program's name that the old reference holds in place of `tasks`, and no
lists). The review is a page tagged `perf-review` with a valid `due`; its window runs from the latest earlier review of
the same subject (exclusive), else from the creation of the subject's evidence page, else of the review itself, to its
`due`, both days in. For yours (no `subject`, or `me`) it gathers the work pages under the review's parent that started
or finished in the window (with their milestones ticked and all) and the log entries in the window (`log.md`, then
`log-archive/`, newest year first) that link to one of them; for a person's, the meetings of the series with them held
in the window, and the open tasks tagged for them (`task_tag`, else their stem) that are owed (`I owe:`) or waiting
(`They owe:`), a person's review having no `Late:` lines; a review of yours has no `I owe:` or `They owe:` lines, only
`Late:` (all your open owed tasks past their alert: the least `owed_alert_days` of the people they name, else
`tasks.owed_alert_days`) and `Kept:`. The promises kept: tasks, tagged for them (yours: any), resolved in the window
that were tagged `tasks.owed_tag` (the finished ones, read as the open ones are). `--write` keeps the
region, from `<!-- BEGIN generated: pinax perf — from|after <date> to <date>, collected <today> -->` to `<!-- END
generated -->`, once in the page: the one there is replaced, else it is put under `## Evidence` after the section's
opening comment (the heading is added before `## Outcome`, or at the end, when there is none), the page's `updated`
becomes today, and the page's path is printed; with `--json` nothing is written. Refused with exit 1, nothing written,
in this order: `--list` with a page, `--new` or `--write`, `pinax: --list reads every subject's reviews: pinax perf
--list [--json]`; while `contexts.meetings = off`, ContextOff; `--new` with `--write` or `--json`, `pinax: --new creates
a page: it takes no --write or --json`; no page, `pinax: pinax perf <review page> [--write] [--json] | --new
[<person>]`; a page that is no review, `pinax: <ref> is not a perf-review page (tag perf-review)`; `--write` on a done
or archived review, `pinax: <path> is <status>: a finished review is frozen`; a review without a valid `due`, `pinax:
<path> has no due date — pinax set <slug> due YYYY-MM-DD`. pinax.perf/2 (`--json`) is `schema`, `review` (the path),
`subject` (`me`, or the person's stem), `window` (`{from, from_exclusive, to}`), `evidence` (`{date, text, page,
from}`), `pages` (`{path, title, kind, status, started, finished, milestones: [ticked, all]}`), `log` (`{date, path,
text}`), `meetings` (`{date, path, series}`) and `tasks` (`{state, detail, owed, waiting, kept, late}`, each task
`{id, summary, since, resolved}`); it has no head.
`pinax perf --new [<person>]` (a writer) creates the review page the subject's declared cycle calls for, as `new
resource --perf-review --due <the cycle's date> --title "Performance review — <date>"` (yours at
`resources/review-<date>.md`, a person's under a neutral id) and prints its path. Refused with exit 1, nothing written:
a name that is no person page, `pinax: '<x>' is not a person page`; no cycle, `pinax: no review cycle declared for you
(reviews.cycle and reviews.anchor in pinax.toml)` or `pinax: no review cycle declared for <slug> (review_cycle and
review_anchor on their page)`; a cycle a review covers, `pinax: the review due <date> already has a page`. It creates
the page whatever the lead.
`pinax perf --list` (a page reader; `--json`, a contract read: pinax.reviews/2) writes nothing: for each subject (you,
then the people with a cycle, a review or evidence, by title) `<title>: next review <due> (<n> evidence in its window)`
for its first open review, or `<title>: no open review`; or `(no reviews)`; exit 0. A review cycle is declared for you
by `reviews.cycle` (`Nd`, `Nw`, `Nm`) and `reviews.anchor` in pinax.toml, for a person by `review_cycle` and
`review_anchor` on their page (an invalid one is a `check` error, `<path>: review_cycle …`, never a loop); its next date
is the first `anchor + k·cycle` (counted from the anchor, a month clamped to its end) on or after today; a review covers
it when its `due` is within half a cycle of that date, whatever its status and for that subject only; it is missing when
it is no further than `reviews.lead_days` (default 14) and covered by none. pinax.reviews/2 is the head and `subjects`:
`{subject (the person's PageRef, null for you), title (`Me`, or the person's title), evidence ({page, count, latest:
{date, text}} or null), reviews (each review's PageRef with `due`, `days_until`, `status`; by due), next (the first
review not done or archived, with `window` and `in_window`, or null), cycle ({next_date, missing} or null)}`; a store the document cannot read gives the head and `[]`.

### Configuration
`pinax.toml` is TOML, a table for each part of a key's name before its last dot (`limits.focus.max` is `max` in
`[limits.focus]`). Its keys, their defaults and what each sets are the registry's, which `pinax config --defaults` prints
as the `pinax.toml` a new store gets, every line commented out: `# [<table>]`, then for each key `# <what it sets>
(<the values it takes>)` and `# <name> = <default>`; those that are local.toml's alone (`tasks.enabled`, `web.agent`, `web.labels`) are not among them. A key left
out keeps its default.

`pinax config [--json]` lists the settings in force. First, on stderr, a `warning:` line for each cleared name (its entry
above says the text) and for anything else a file holds that is ignored, then `error: <problem> (that file is ignored)` for each problem of a file: one with a problem
sets nothing. Text: a line for each key in the registry's order, `<key>  <value>  <source>`, the first two padded to
their longest, the source `default`, `pinax.toml` or `local.toml`, a text without its quotes unless empty and a date not
set as `(unset)`. `--json` (uncontracted): `{keys: [{key, value, source, default, overridable_by, doc}], builtin,
errors}`, `overridable_by` what a page or this machine may set in its place (empty for none), `builtin` always `[]`,
`errors` the problems' lines; a date not set is null. Exit 1 with any problem, else 0. `--check` prints `config ok`, or
each `error: <problem>` and `pinax config: <n> error(s)` on stderr, exit 1. A file that cannot be read is `error:
<why>`, exit 1.

`--check` refuses a `schema.extra_fields` item that names a field of the registry: `error: pinax.toml:
schema.extra_fields: "<item>" is already a built-in field`, a value error like the registry's own (checked after the
item's pattern, so the first item at fault is the one reported).

`pinax config --page P [--json]` (a page reader, after the configuration's warnings and errors as `config` gives them)
shows one page's per-page settings: `quiet_days` and `lead_days` on a goal, initiative, project or area, `lead_days` on
another page with a `due`, `owed_alert_days`, `review_cycle` and `review_anchor` on a page tagged person, `grace_days`
on one tagged series. Each setting's layers, lowest first: its configuration key (`quiet.blocked` on a blocked page,
else `quiet.<focus|tracking>` by attention or `quiet.ordinary`; `due.lead_days`, `tasks.owed_alert_days`,
`reviews.cycle`, `reviews.anchor`, `meetings.grace_days`), named `<default|pinax.toml|local.toml> <key>`; then, for
`lead_days` and for `quiet_days` on a page with no attention and not blocked, each ancestor through `parent` that sets
the field, farthest first, `ancestor <path>`; then `page`, where the field is allowed on the page and the page is not
blocked (for `quiet_days`); a value the field does not take sets nothing, and the last layer applies. Text: `<name
padded to 16> <value>` rows for `page`, then `kind`, `status`, `attention` and the dates `created`, `updated`,
`verified`, `due` the page sets; `activity` `<date or none, padded to 12> <evidence or no date>`, then ` (clock
degraded: <why>)` when the clock is; each setting `<name> <value, or never for a 0, padded to 12> <layer>`, then each
layer `    <layer> = <value>`, the applying one followed by `   ← applies`; and on a person or series `task_tag <its
own, else its file's stem> <page|filename stem>`. `--json` (uncontracted): `{page, kind, status,
attention, dates, activity: {date, evidence, clock: ok|degraded, detail}, settings: {<name>: {value, source, chain:
[{layer, value, applies}]}}}`. Exit 0; a page without frontmatter is refused, `pinax: <path> is not a page with
frontmatter` (NoFrontmatter, exit 1).

### Reindex
`pinax reindex` (a writer) rewrites index.md's generated region from the pages' frontmatter: seven sections, in order
`Goals (this quarter)` (live goals reaching a quarter: `horizon` unset, `quarter` or none of the horizons), `Horizon
(beyond the quarter)` (live goals reaching a half or a year, and every live goal below one), `Areas (ongoing)`,
`Projects (end-stated)` (live), `Maps of Content`, `Resources` (each but the finished: done and archived), `Archive`
(done or archived pages of every bucket, and every page under `archive/`), live being idea, planned, active or blocked.
Each is `## <title>`, a blank line, then one line per page, `- [[<ref>]] — `<status>`[ · `<attention>`] — <summary, else
title, else slug>`, a page two spaces further in under its parent (its `parent`'s last path part, in any form, naming a
page of the same section), or `_(none)_`. A page without frontmatter, and a person, org, event, digest or series page
(that tag an item of its `tags` list), is never listed. `<ref>` is the stem of a page directly under its bucket and its
path without `.md` deeper, or when another markdown file of the store shares its stem. The region is `<!-- BEGIN
generated: run `pinax reindex` — hand edits here are overwritten -->`, a blank line, the sections a blank line apart, a
blank line, `<!-- END generated -->`; it replaces the text from the first opening marker to the first `<!-- END
generated -->` after it, with one blank line on either side, everything else kept; a text without a whole region gets
the region at its end, and a store without index.md starts from `# Index — Pinax Store\n\nMaster catalog. One line per
page.\n\n**▶ Current focus:** [[now]]\n`. Then the "Where they appear" column of mocs/people.md (rows linking a `person`
page) and mocs/orgs.md (an `org` page), in every table whose header has a cell matching `where\s+they\s+appear` (any
case): a row whose first cell's first wikilink names one such page (a bare link by a stem only one of them has, a path
link by its path) gets ` <links> ` there, each page that links it (by its stem or its path; not the page itself, the
directories or mocs/meetings.md) as `[[<ref>]]`, sorted, `, `-joined, or `—`; a pipe inside a wikilink or escaped (`\|`)
splits no cell. A directory that is missing, unreadable or without the column is left alone. While meetings are on,
mocs/meetings.md too (the Meetings context's, through the GeneratedFile provider point): the text before its first `<!--
BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->` and after the first `<!-- END generated -->`
after it kept, the region holding, a blank line apart from either marker, one line per series (a page tagged `series`),
by title (any case) then path: `- [[<ref>|<title, else its stem, `|`, `[` and `]` made spaces, trimmed>]] — with <the
people of its `with` that resolve, each `[[<ref>]]`, `, `-joined, else —> · <cadence, else `no cadence`> · last <the
latest held meeting's date, else —> · next <the next meeting's date, else —>`, then ` · <status>` when it is not active;
`_(no series)_` without one. It depends on the pages alone, never on the date; a file without the whole region is left
alone. Output: `reindexed index.md` (always), then `refreshed 'Where they appear' in <path>` for each directory whose
text changed, then `refreshed mocs/meetings.md` when its text changed, on stdout; then `note: <n> page(s) have no
'summary' (used title as fallback): <slugs, sorted, once each>` on stderr, `<n>` counting a page once per section that
lists it. Exit 0. A page or index.md that cannot be read stops it before any write: `pinax: <path> is still ciphertext —
run `pinax encrypt --unlock`` or `pinax: <path>: cannot be read (<why>)`, exit 1. `pinax reindex
--check` (a page reader) writes nothing: `index.md is up to date` on stdout, exit 0, or `pinax reindex --check: <stale
files, index.md first, then the directories and mocs/meetings.md, `, `-joined> stale (run `pinax reindex`)` on stderr,
exit 1. A missing index.md is stale. `pinax reindex --staged` (a writer; every commit of Pinax's does it) regenerates index.md and
the directories' "Where they appear" column as `pinax reindex` does, but from the staged tree: the pages and generated
files the index holds, decrypted, so a page no one staged is in no commit's catalog. Each generated file whose text
changes is staged through the clean filter and its working copy written only when it was the staged one (a copy with edits of its own stays). Nothing is printed;
exit 0. An index git cannot read is `pinax: <git's reason>`, exit 1. `pinax commit [-m MSG] [--log E] [paths]
[--paths-from-stdin] [--checked|--same-facts]` (a writer) commits exactly the paths given (both sides of a move; a directory covers its files)
and the session's log entry. Under the fixed clock it is refused first (FixedClockCommit, as the test seam says). Then,
each refused with exit 1 and HEAD, the index and the working tree as they were: `pinax: <store> is not a git repository`
(NotARepository); paths given both ways, `pinax: pass the paths as arguments OR on stdin (--paths-from-stdin), not both`
(BadValue); a store whose hooks check fails (the hook protocol's), `pinax: commit gate not installed: run `pinax hooks
--install`` then each problem on its own line, indented two spaces (GateFailed: the commit would skip its gate); a store
newer than the CLI (the highest stamp of HEAD, the index and the working tree), `pinax: store v<N> is newer than this
CLI (v24): rebuild before committing` (VersionSkew); `--paths-from-stdin` with nothing on stdin, `pinax: no paths on
stdin` (MissingArgument). Each path is store-relative when bare, whatever the working directory, read from the working
directory when it is `.`, `..` or starts `./` or `../`, absolute as given, its links followed: `pinax: <path> is outside
<store, resolved>`, `pinax: <path> is the whole store — name the files to commit` (BadValue). Then, in order: `pinax:
pass log.md OR --log, not both` (BadValue); each path in neither the working tree, the index nor HEAD, `pinax: <path>:
no such path in the working tree, the index or HEAD`, one line each, before anything is staged (BadValue); a staged path
the commit does not own (none of its paths, not under a directory path, and not a generated file: index.md,
mocs/people.md, mocs/orgs.md), `pinax: other changes are already staged — most likely another session's, so they are not
yours to commit:\n  <path>…\nLeave them alone; tell the user, and commit once that session has committed (or with their
go-ahead).` (ForeignStaged, the paths left staged); the log entry `- <today> — E` put into the index's log.md and the
working one as `pinax log` puts it (so another session's uncommitted entries stay out of the commit); git's own lock taken,
`Another program is using git in this store: it holds `.git/index.lock`. Let it finish, then try again. If none is
running, remove that file.`, nothing written; `git add -A` of the paths (`pinax: staging failed:\n<git's reason>`, BadValue); nothing staged, judged on the blobs (`diff
--cached --quiet --no-textconv`), `pinax: nothing to commit — none of the given paths changed` (NothingToCommit); and, without `--checked` or
`--same-facts` (both: usage error, exit 2), a change of where a live page stands (RelatedUnchecked, D-083): for each path
that is a page of work (goal, initiative, project, area) with a live status in HEAD and still there under that path, a change of its `status`,
`summary`, `next` or the text under its `Current state` (whatever subtitle the heading has), whitespace, what a link points to and generated blocks left out:
`pinax: another page may still say what this commit changes of where a live page stands:`, then by path `  <path>` and
under it each that changed, `    <field>, was: <old text>` (`    <field>, was empty`) or `    Current state`, then `Run `pinax find --changed <page> "<the new
fact, and what it replaces>"`, and mend what still says the old thing in the pages it lists. Then run the commit again with `--checked`, or with `--same-facts` when no fact changed that another page could repeat.` Either flag
changes nothing else, and nothing when it would not be asked; a page whose staged text cannot be read is the gate's to
refuse, and no change in the app and no `pinax sync` is asked. The
message is `-m`'s, a mechanical subject without a trailer (`pinax rotate-log: <n> entries`, `pinax sync: stamp v<n>`,
`pinax sync: mechanical refresh (v<a> → v<b>)`, `pinax sync: the person pages' task tag (v<a> → v<b>)`, or one an adopted history holds) gaining `\n\nPinax-Mechanical: true`;
without `-m`, the generated message: one `<bucket>: <n> file` / `<n> files` part per bucket the staged paths are in
(goals, projects, areas, resources, mocs, archive, raw, log-archive, in that order, then `store` for every other path,
`modules/` among them; a `modules` part in history is still generated), `; `-joined, then `, log` when the commit adds a
log entry or log.md (`log` alone when that is all), the archives it writes counted in `log-archive`, the generated files counted only when nothing else is staged. The
commit is judged once, by Pinax, as `pinax check --staged` judges it (its findings on stderr, its warnings too), with
the generated files as `pinax reindex --staged` gives them and each milestone of its pages with its code, which the pages in the store are given too (Milestone), and its message by G6; refused, it adds `pinax: commit
failed (pre-commit gate?) — fix and rerun `pinax commit`` (GateFailed), exit 1, no file written, the index and HEAD as
they were. No commit looks at whether what is stored is encrypted, nor at what sets the encryption up: the push does (P1,
under Gate), and `pinax encrypt --status` and `--deep` tell of it. git's own output follows on stdout and stderr, exit 0,
then what follows a commit (Hook protocol). A change in the app is committed so too, git's lock held from before it is judged until the index holds
it, and what another session staged stays staged, in no commit of the app's; `pinax sync` stages its files, judges them
once by the same rules, and puts them back when they are refused.

### Query
`pinax q [--status S] [--kind K] [--tag T] [--attention A] [--overdue] [--due-before YYYY-MM-DD] [--due-within DAYS]
[--unverified [DAYS]] [--stale DAYS [--all]] [--under P] [--json]` (a page reader) lists the store's pages with
frontmatter that pass every filter given: `--status`, `--kind`, `--attention` (each one of the schema's names, else a
usage error, exit 2) equal to the page's; `--tag` an item of its `tags` list, or a part of its `tags` written as text;
`--overdue` a `due` date before today, `--due-before` one whose text sorts before the text given (compared as text:
`2027` is before `2027-01-01`), each leaving out a done or archived page; `--due-within DAYS` (a whole number, 0 or
more, else a usage error) a `due` date or an unticked dated milestone of a work page (goal, initiative, project, area)
from today through DAYS days on, the soonest of them the row's date, a done or archived page left out; `--unverified
[DAYS]` (0 when bare) live work (a work page that is active or blocked) whose `verified` is no date or more than DAYS
days ago; `--under P` the pages whose `parent` chain reaches P (resolved as `links --to` resolves it: `pinax: no page
matching 'P'`, exit 1). An empty `--tag`, `--due-before` or `--under` filters nothing. Rows come by their date (the one
`--due-within` found, else `due` as written, else after every date), then by slug. Text: one line per row, `<status,
padded to 8> <"due <date>", or nothing, padded to 14> <ref> — <summary, else title>` (`<ref>` as a link names the page:
its stem directly under a bucket, its path without `.md` deeper), or `(no matches)`; exit 0. `--json` (uncontracted): a
list of `{"ref", "slug", "title", "kind", "status", "attention", "progress", "next", "due", "updated", "verified",
"summary"}`, each field as the page writes it (a string, or a list for a list) or null, `summary` falling back to
`title` when it is empty or missing. A page that cannot be read stops it: `pinax: <path> is still ciphertext — run
`pinax encrypt --unlock`` or `pinax: <path>: cannot be read (<why>)`, exit 1. `--stale DAYS` (a
whole number, 0 or more, else a usage error) keeps the pages the activity clock finds quiet for more than DAYS, the flag
standing in for every threshold (a page's `quiet_days`, a blocked page's included): live work by its activity (an area
by the newest of its own and every descendant's), a live goal when it and every live child (live work whose `parent`
names it) have been quiet longer than DAYS or have no date; with `--all`, every other page too, by its activity (`--all`
alone narrows nothing). A degraded clock adds `activity clock degraded (<why>): quiet is judged on `created` only — run
`pinax activity --warm` (a shallow clone: git fetch --unshallow)` on stderr.

### Activity
`pinax activity [--warm] [--json]` (a page reader) dates every page (with frontmatter or without; one that cannot be
read is passed over) by its last substantive activity, the newest of: a commit that changed a body line outside the
generated regions, or its `status:` line (`commit <7 hex>`; folded: wikilinks blanked and whitespace dropped, so a link
rewrite or a reflow is none, and a change confined to other frontmatter is none); a log line naming the page (`[[x]]`,
`[[x|label]]`, `[[x#heading]]`, `[[dir/x]]`; a bare stem naming one page) that a commit added to log.md or
log-archive/*.md, not when the same commit changed only that page's frontmatter, and not a line it moved between log
files (`log entry in commit <7 hex>`, a later date than a commit's only); the same change uncommitted against HEAD
(`uncommitted change`, dated today; the index never written); its `created` date (`created`, beaten by a history date on
the same day). Dates are author dates; merge commits are skipped (the merged commits are read), and so are mechanical
ones (a subject starting `pinax sync:`, a mechanical subject of the message language, a `Pinax-Mechanical` trailer whose
value is `true`, case aside, or an adopted history's like of any). git's history is read without its
rename detection, and the clock pairs a commit's deleted and added pages itself, encrypted ones by their plaintext:
equal blob ids first, then by the ratio of their lines (at least 0.5), greedily from the highest, ties by path; a page
moved keeps its date, and the move dates it only when it changed its substance. Each read keeps what it folded in
`.git/pinax/activity-v2.json`, under the store's git directory as `git rev-parse --absolute-git-dir` names it, never
committed: `{"algo":2,"dates":{<path>:[<date>,"commit"|"log",<commit id>]},"head":<commit id>,"pages":{<path>:<blob
id>},"paths":[<the buckets>,"log.md","log-archive"]}` (compact JSON, keys sorted; paths, dates and ids only, never page
text). The next read reuses it at the same HEAD, extends it from its head when that is an ancestor of HEAD, and
recomputes it otherwise, or when its algo or its paths differ or any value does not parse; a read that fails before the
history is folded writes none; one that cannot be written is gone without. `--warm` builds it in full: `activity: <N>
page(s) dated`, exit 0, or, the clock degraded, `pinax activity: clock degraded: <why>` on stderr, exit 1. `activity`,
`--warm` and `q --stale` read with no time budget; a reader given one (the machine key activity.budget_seconds, for the
briefings) is degraded once the read runs past it, measured on the clock's time elapsed (the fixed clock's runs too).
Text: `<date>  <path>  (<evidence>)` per dated page, by path; a degraded clock adds `clock degraded: <why>` on stderr.
`--json` (uncontracted): `{"clock": {"state": "ok"|"degraded", "kind": "activity", "detail": null|<why>},
"pages": {<path>: {"date", "evidence"}}}`. Exit 0. The clock is degraded, every page dated by `created` alone, when the
store is no git repository (`not a git repository`), a shallow clone (`shallow clone: the history is incomplete`), when
git cannot say (`git failed: <why>`), or a read fails (`git log: <why>`, `git diff-index: <why>`, `git cat-file: <why>`,
`<path>: does not decrypt (<why>)`) or runs past its time budget (`time budget exceeded (<seconds> s)`); a repository
with no commit is ok, dated by `created`.

### Day
`pinax day [--json] [--full] [--no-tasks]` (no command class: it reads whatever the state: a locked store and no store
have documents of their own, under Health) never writes and never fetches. It reads the configuration (its defaults when
pinax.toml or local.toml is invalid or cannot be read: `config.ok` false, `config.errors` each problem's line), the
pages with frontmatter and their milestones (a page that cannot be read is passed over), the activity clock within this
machine's `activity.budget_seconds` (0: no limit; a read past it is the degraded clock, `time budget exceeded (<seconds>
s)`, every page dated by its `created`), the open tasks (`--no-tasks`: skipped, not read), git and the
crypt state. The token table, in its order, key: class, remedy: version_drift: store, run `pinax sync` · manual_behind: store,
run `pinax sync` · pinax_behind: store, bring this machine up to date · news: store, run `pinax sync` · overdue:
workload, re-date it or finish it: pinax day · quiet: workload, touch it or park it: pinax set <page> status planned ·
goals: workload, give the goal live work or re-plan it: pinax review · unverified: store, check its claims, then pinax
set <page> verified <today> · inbox: store, process it: /pinax · log_quiet: store, log what moved: pinax log · log_size:
store, run `pinax rotate-log` · undigested: store, digest it: pinax new resource <slug> --digest-of <file> ·
digest_drift: store, run `pinax check` · unreadable: store, fix or move the file: pinax check · links: store, run `pinax
links` · now_rot: store, rewrite mocs/now.md · behind: store, pull --rebase in the store before writing · ahead: store,
push the store · config: store, run `pinax config --check` · owed: workload, answer or renegotiate it: pinax day ·
due_soon: workload, plan it: pinax day · meetings: workload, hold or re-plan it: pinax meet <person> · review_missing:
workload, create the page: pinax perf --new [<person>] · limit: workload, park one: pinax set <page> status planned ·
tasks: store, the command that puts the file back (`pinax task list` when there is none) · tasks_unmatched: store,
pinax task set <id> --untag <old> --tag <new> · clock: store, run `pinax activity --warm` (a shallow clone: git fetch --unshallow) · hooks: store, run `pinax
hooks --install` · locked: store, pinax encrypt --unlock<note> (Encryption state) · encryption: store, pinax encrypt
--status. The day raises the workload tokens overdue (`<n> overdue`), quiet (`<n> gone quiet`), goals (`<n> goal(s)
stalled`, `, <n> orphaned`), due_soon (`<n> due soon`, the items inside their lead) and limit (`<group> <n>><max>`,
joined by `, `); tasks raise owed (`<n> owed, oldest <age>d`, its line `<n> owed past <threshold>d`); meetings raise
meetings (`<n> meeting overdue`, `<n> meetings overdue`: the overdue meeting items; the Meetings context's, through
Attention's TokenSource); review_missing (`<n> review to schedule`, `<n> reviews to schedule`: the review cycles that
are missing; the Meetings context's, through Attention's TokenSource); the store tokens are as Health says. Tasks: those
I owe (tagged `tasks.owed_tag`) and those owed to me (`tasks.waiting_tag`), only open ones, each in the owed and the waiting sections oldest first (a task with both tags in both); a task's people
are the person pages whose `task_tag` (else their file's stem) it carries and the people a series it carries the tag
of is `with`; a task's dates are the calendar dates its file holds, each in its own offset, its age the
days from its creation to today; an owed task alerts past the smallest non-zero `owed_alert_days` among its people (a
person without one takes `tasks.owed_alert_days`), else the store's, 0 never (the flag `owed_alert`, the pick's
`owed_alert` reason, else `owed`, both oldest first; the balance line's ` · <n> owed past <threshold>d`); every open
task with a due date joins the dated items at `due.lead_days`. Meeting items (while meetings are on, through
Attention's DatedSource): each active series with a next meeting, by path, is overdue (its next meeting plus its
`grace_days`, else `meetings.grace_days`, before today, or a planned meeting page dated before today: flags `overdue`,
then `planned_past` when a planned page is past; the Overdue section, with the dated items by date then id) or, 0 to
`meetings.lead_days` days ahead, upcoming (`due_today` at 0, else `in_lead`; the Meetings section, by date then id; the
pick's `meeting_today` at 0, `summary.meetings_today` counting them; a series overdue by an earlier planned page that has
one planned today is both, its today's item under today's date); the item is the planned page of that date, else
the series page, as a page item, `type` meeting, `id` `<series path>@<date>`, `stem` the planned page's or null,
`series` the series' PageRef, `title` the series' title, `next` null, `date` the next meeting, `days_until`, `people`
the stems of its `with` that resolve, sorted, the quiet fields null. A series' next meeting is its earliest planned
meeting (a page whose `parent` is it, its file name starting with its date, neither done nor archived), else its latest
held meeting (done), or its `created`, plus its `cadence` (`<n>d`, `<n>w` or `<n>m`, a month's day clamped to its end),
else none. Every item of a sensitive page (the Meetings context's set) has `sensitive` true and the flag `sensitive`;
`summary.sensitive` counts them; a token and `--notify` name no one.

pinax.day/3: `schema`, `date`, `generated_at`, `store` (`{path, version, cli_version}`, the path as the run names the
store, not the StoreHead), `config`, `sources` (tasks, git, clock with `kind` activity, encryption, remote: `{state,
detail}`, the remote with `fetched_at`, `behind` and `ahead`, as Health says), `limits` (the groups with a maximum:
`{key, count, max, over, items}`), `summary` (the counts, `over_limits`, `first_pick`, `more` by every reason,
`balance`, `line`: `nothing pending` when it has nothing to say), `pick` (`{rank, reason, item}`, the reasons in this
order, each then by rank and id: `overdue`, `owed_alert`, `meeting_today`, `due_lead`, `focus`, `owed`, `due_soon`,
`quiet`), `sections` (overdue,
owed, due_soon, meetings, prepare, in_flight, quiet, waiting, blocked, horizon, unscheduled) and `tokens` (`{key, class,
count, detail, remedy}`). Every item has every key; `series` null but on a meeting item, `sensitive` true only for a
page of the Meetings context's sensitive set (while meetings are on). The `prepare` section (while meetings are on;
Meetings' DatedSource) holds, by date then id, each review page not done or archived whose `due` is from today to
`reviews.lead_days` ahead (`type` `review`, its `date` the due, `days_until`, `sensitive` as its page; an overdue one is
the overdue section's, type `review` too) and, for each missing review cycle, an item of no page: `id` `review:<me | the
person's path>@<date>`, `type` `review`, `title` `Performance review to schedule` or `Review of <title> to schedule`,
`date`, `days_until`, `path` and `stem` null, and for a person's `people` their stem and `sensitive` true. The day's
text names it `<title> · due <date> (in Nd)` under `To prepare`. A task item is `type` task, its `id` `task:<its whole id>`,
its `title` the summary, its `status` `pending`, `active` (started) or `paused` (stopped), `path` and `stem` null, with `task` (`{id, tags, project,
priority}`, `id` its whole permanent id, `priority` the field of that name, else empty) and `context` (`{project, sources, created}`:
`project` the PageRef of the one page its `project` names, else null; `sources` each page that mentions it as
`task:<id or a prefix of 8 hex digits or more>` (or the old reference) in its body outside generated regions or in its `links`, one entry
per page, `{page, date, line}`, `date` the page's `date` field or its dated file name's, `line` the first mentioning
line's words (no list marker, checkbox or reference, whitespace collapsed, at most 200 characters, null when none or
from `links`), dated ones newest first, then by path; `created` its creation date; each of its PageRefs `sensitive` true
for a page of the Meetings context's sensitive set); `task` and `context` are null on every other item. A milestone's id
is `<path>#m-<date>-<the first 8 hex of the SHA-1 of its text>`.

The text: `pinax day — <Mon…Sun> <date> · store v<N> (unstamped, locked) · tasks <state>` (then ` · fetched HH:MM` once
the remote has fetched), the limits (`<group> <n>/<max>`, ` ⚠` when over, joined by ` · `), the balance line (`deep on
<stems> (active today|<n>d ago)`, then ` · <n> other counted page(s) quiet` and ` · <n> owed past <threshold>d` when
there are), a blank line, `Pick`, each pick `  <rank>. <reason, _ as space, padded to 11> <item line>` or `  nothing to
pick`; then the counts line (`+ <n> more <reason>` for each reason but due_lead and due_soon, `<n> due within <reach>d`,
`<n> waiting (<oldest>d)`, `<n> blocked`, `<n> unscheduled`, joined by ` · `); with `--full` each section with items as
`<Title> (<n>)` and its item lines indented two spaces (Overdue, Owed, Due soon, Meetings, To prepare, In flight, Gone
quiet, Waiting on others, Blocked, Unscheduled, Horizon), then `Tokens` and `  <key> [<class>] <detail> — <remedy>`;
then the sources that are neither ok nor off without a detail (`<name> <state> (<detail>)`, joined by ` · `); and
without `--full`, `pinax day --full for everything`. An item line: its title (a milestone's `<text> (milestone of
<path>)`, a task's its summary), a task's people joined by `, `, `due <date> (today|in <n>d|<n>d ago)`, an undated
task's `<age>d old`, `quiet <n>d > <threshold>d` when over it, stalled, orphaned, over limit, owed alert, the next
milestone `next milestone <date> — <text>`, joined by ` · `, then ` → <next>`.

### Web
`pinax web [--port N]` (no command class: like the day, it answers whatever the state) serves the store's day, and any
page of it, to a browser of this machine. In the store's files it writes only what the person changes there: a change of a page (Changing the plan, below) is
a commit, pushed as any commit is (Hook protocol), so is a capture made, filed or taken off (Capturing, and the Inbox, below), a topic added, one ticked, a decision, notes and a meeting closed (A meeting, below), the first making the meeting's page when it has none and the last the next one's. A task added, finished, opened again, dated or put under a page (Settling a promise, and The tasks, below) is one commit of that task's files alone. Beside them it writes what is noted of the pages seen (What changed since you last looked, below), as it starts and as a page is left. It otherwise never fetches; a session it starts (Sessions, below) works in the store as the person does. It listens on 127.0.0.1 alone, at `--port` (1 to 65535; anything else, 0
included, is a usage error), else at a free port the system gives, a new one each run, which `--port`'s help advises on a
computer other people use too (D-043). It prints one line, the address to open,
`http://127.0.0.1:<port>/#<key>`, and serves until it is interrupted (SIGINT or SIGTERM), then exits 0 at once, a load
under way or not, but waits for a change under way to be made or refused. The address works once: opened again, in any tab or browser, the page says so and to stop `pinax web`
and run it again (Screens with no page, below). Reloading an open page keeps it open until the run ends.

After an update (Pinax on this computer, below) the run becomes the newer Pinax, under the same process number: the same terminal, variables, store and port (D-108). In place of an address it prints one line, `Pinax is updated to <version>. It goes on in the page that updated it.`, since only that page is let in, by a key told to it alone. Pinax starts itself so with `--goes-on`, which no help lists
and which takes the key on stdin; without one it is refused, exit 1 (BadValue). What is private stays hidden when it was: it starts itself with `--hidden` too, which no help lists either, and by which a run begins with it hidden. When the newer one does not start: `pinax: the newer Pinax is in place, and did not start (<why>): run `pinax web` again`, exit 1.

The page says the day of `pinax day --json` in words of its own, which the server writes; its groups, order, dates and
words are the server's, the browser only laying them out. Its heading is the date (`Thursday 24 December`; any other
date shown is `5 January`, with its year when it is not the day's, but on `Coming up`'s tiles).

Under it, one sentence counting in words (up to ten) what is under `Late` and `Soon`, shown or not: `<n> thing(s) is/are
late`, `<n> has/have been owed too long`, `<n> is/are due within a week` (`due soon` when one of them is due later than that; the first part alone saying
`thing`) and `you meet <first names> today` (the people of each meeting of today, each once, two of one first name by their full
names, a meeting with none by its title; past three, `<n> people`), joined by `, ` and `and`; else `Nothing is late, owed or due soon.`.

One sheet holds what needs the person, in groups, each under its name with its count, a group with nothing left out:
`Late` (overdue, owed_alert), `Soon` (meeting_today, due_lead, and any other due_soon of the next seven days, today
included, whatever picked it, quiet excepted), `In focus` (focus), `If there is time` (owed, quiet, any other due_soon). An owed task or
a focus under `Soon` says when it is due. Each shows its picks in the pick's order; what is late, soon, in focus or owed and no pick shows (a focus with no next step among it) stands behind `Show <n>
more`, in the pick's order; a group with no pick shows its first item. With no pick the sheet says `Nothing needs you today`, above any group, and, when a list below holds something, `What is
waiting and what is open is below, if you want to get ahead.`.

Under the sheet, two lists hold every other open item of the day's sections but meetings and reviews, each once, with its
count and four rows, then `Show <n> more`: `Waiting and blocked` (blocked, by id, then owed to the person, oldest first)
and `Also open` (the rest: quiet first, longest first, then by due date, then title).

A row is its title, which opens its item's page, a task's its screen (The tasks, below), and whose link covers the whole row (a review's still to schedule has no page and opens nothing; a review of the person is `Your review`,
another's `Review of <name>`); `Blocked`, `Stalled`, `No live work
serves it` when they hold; one line: a task's `To <people>` (owed) or `From <people>` (owed to the person), then `, for
<page>` when the task names one, else `, from <page>` (the dated page that mentioned it last; a meeting's of a series `with` one person, `your 1:1 on
<date>`, and never of one with more, whether each has a page or not), either alone with a capital; a meeting's `<n> topic(s)[, <m> carried over from last time]` or `Nothing to talk
about yet`; a milestone's `A milestone of <page>`; a review's `Covers <date> to <date>`, the first day being the one after the review before it was due, when there is one; else a page's `Next: <next>`;
a task's button (Settling a promise); and one time at the right: `<n> day(s) late`, `Owed for <n> day(s)`, `For <n> day(s)` (owed to the person), `Today`,
`Due tomorrow`, `Due in <n> days` up to seven, `Due <date>` past that, `Quiet for <n> day(s)`; none when the item has
none, or 0 days owed or quiet. What is late is red and what is soon amber, each beside its words.

Beside the sheet, under it in a narrow window: `Coming up`, what has a date from today on and is not in the sheet, by
date, each date written once on a tile (weekday and month in three letters, the day, no year), six dates then `Show <n> more`
(entries); an entry's title opens its page: a meeting's planned page, else its series'; a review's, else the person's
whose review has no page yet; a task's its screen; the person's own review to schedule opens nothing. It holds meetings (the next of each
active series and each planned page; `Every week`, the cadence in words, else `Meeting`), reviews (`Performance review`, and `, no page yet` for every review cycle with no page; yours is `Your review`, another's
`Review of <name>`), and work due (`Due`, a goal's `Goal`, an undone milestone's `Milestone`, a task's `Task`), which may be in
`Also open` too; while meetings are off it holds no meeting and no review. `How much you carry`: each limit `In focus`,
`Active` or `Tracking`, `<count> of <max>`, past it `<n> over` in amber, with a bar. `About your store`, only when the
day raises a token about a source, about the store's manual or about what is new, and no other: `tasks`, `tasks_unmatched`, `hooks`, `behind`,
`ahead`, `encryption`, `clock`, `manual_behind`, `pinax_behind` and `news`, each `<detail> — <remedy>`, the remedy left out when the detail ends with it. One that asks for a sync is a link to `Pinax on this computer` (below).

While a newer Pinax is out (Pinax on this computer, below) and its message was not closed, the day begins with it: `Pinax <version> is out`, its first three new things, and `And <n> more.` when there are more, or how much else changed when nothing is new, `What is new`, which opens `Pinax on this computer`, and a cross that closes it for that version, in every window and every later run.

While there are reports about Pinax that were not put away (D-110), wanted still or not, the day begins, under that message, with `<n> reports about Pinax`, or `1 report about Pinax`, `The newest: <its text>` and `Read them`, which opens their page. Closed, it stays away on this computer, in every browser and every run, until there is a report written later than the newest one was (newest.json, `reports`).

The page says no balance line, no `Over your limit` on a row and no next milestone on a row; `pinax day` does.

A page's address is its store path (`http://127.0.0.1:<port>/projects/x.md`), of any markdown file of the store (what a
wikilink can name; see Links). Its heading is the title (the frontmatter's, else the stem), as is the tab's, but the
tab's is the neutral id when the path holds one, and `Pinax` for a page of the sensitive set whose path holds none,
whatever `contexts.meetings` says.

*The body* is read as markdown (CommonMark, with tables, task lists and strikethrough), a first line that is `# <title>`
left out; HTML in it is text, a comment included, and a task's box is told as `Done` or `Not done`. In the body, a field
and a log line, a wikilink opens its file, never at a heading; one that names none is followed by `(no such page)`, or
`(more than one page)`, and opens nothing. A markdown link opens an `http`, `https` or `mailto` address; any other is its
text, then `(<target>)`. An image is a link of its text, never loaded.

*A page kept under a series that is neither a meeting, a review nor evidence* shows its heading, then the fields the registry
gives its kind and shapes, but the title, that hold a value, in the registry's order, then those `schema.extra_fields`
adds, a list's values joined by `, `; then its body, a wikilink by its label, else what it names. Beside it, each list
left out when empty: `Above`, the pages up the `parent` chain, the nearest first; `Linked from`, the pages `pinax links
--to P --json` gives, in its order, each with the names of the fields that hold the link, in the page's order, then the
lines of its body that do, as written; `Log`, the lines `pinax log --for P` prints. On such a page neither list, nor
what is sent for it, holds a review or evidence page, or a line that links to one. `Day` goes back to the day.

*Any other markdown file* is a sheet (D-052). A file that is no page (`log.md`, one in raw/) has its heading and its body
alone. In all of it a wikilink reads by its label, else as the title of the page it opens; one that opens a review or an
evidence page reads by what it names, such a page above by its stem, and the title of neither is
sent with another page's sheet.

- Above the heading, the pages up the `parent` chain, the furthest first. Beside it an icon named for its kind:
  `Project`, `Initiative`, `Goal`, `Area`, `Reference`, `Map`, `Organisation`, `Event` or `File`.
- Under it, of a project, an initiative and a goal: `Active`, `Blocked`, `Not started` (`planned`, `idea`), `Done` or
  `Set aside` (`archived`); when it is open, with a `due` `<n> days late`, else `Due <date>`, and `In focus`; and `Worked
  on today|yesterday|<n> days ago` by the activity clock. Of any other page, `Reference` for a reference and `Changed
  today|yesterday|<n> days ago`; an area's counts the pages under it.
- A bar of the page's sections, from two on, goes to each and marks the one being read, in view far down the page until the yellow line below stands; a
  name past 60 letters is cut short there, told whole to a pointer and a screen reader, and stands in full over its section.
- `Next step` and the `next` of a page that has one; `No next step is set` on an open project, initiative or goal that
  has none. Then the `summary`, unless the body's first paragraph opens with the same words.
- The body. A section is a heading of the first or second level and what follows it; one that holds nothing, no section of a
  lower level either, is not shown.
  A page with nothing under its band, the tinted part its sheet opens with, has the band alone.
  A comment that a template of this version put in a page, in the same words, white space aside, is not shown, nor the
  item, list, quote or section it leaves with nothing; any other is shown as text. A list shows twelve items, then `Show <n> more`.
- A milestone's code is not shown, nor a mark of its form at the end of any other box.
- Under `## Milestones`, `<n> of <n> reached` counts its milestones as `pinax q` and the list of goals do, and a bulleted
  list with a box in it is a line of steps: each milestone's text, then its date, the box ticked told as `Reached`, the
  one that is, or holds, the earliest unticked dated one marked as the next. With no milestone it is text as any other.
  An item that is no milestone keeps its place and its words.
- Under `Milestones` too, on an open goal, initiative or project, and on an open area that has some, but on none of the pages that are no plan (reviews, evidence, what is kept with a meeting): each milestone that is a row has at its
  end `Reached`, or `Reopen` once it is, and its date is a button until then, `No day` for one with none; `Add a milestone` stands last (Changing the plan, below). One set in under another is in that one's row, with nothing to press. An open goal, initiative or
  project with no milestone says there `None yet. A milestone is something you can say was reached or not, by a day.`, under the heading it has, else in a section where `pinax milestone add` would make it.
- Under `## Decisions`, a decision is a heading of the third level that ends in ` — YYYY-MM-DD`, and what follows it: its
  title, its date, its reason. The latest is first; one whose whole title is struck through, its date inside or not,
  stays struck and stands after the others, by date. Five show, then `Show <n> more`. Any other heading of the third
  level there stays as written, always shown, with as many blocks before it as it had.
- Beside `Current state`, when the page has that section and a `verified`, `Checked <date>`.
- `History`: the lines `pinax log --for P` prints, the date in words, a link to the page itself that opens one and is
  followed by `:` or `—` left out, five, then `Show <n> more`.
- A goal has `The work under it`, after its milestones, and when it has none before its first section, that of its milestones among them; an area has `Open work`, before its
  first section, each with the count of all the open goals, initiatives and projects anywhere under the page, the `<n> open` of the list `Areas` (below). Its rows are the open goals, initiatives and projects anywhere under the page that no
  other open goal or initiative under it holds, late first, then by due date, then by title, each as in its list (below),
  a blocked one saying `Blocked` before its line, and none that it is `Under` this page. Eight, then `Show <n> more`; then, when a row's page holds some that are counted and so are no rows, `1 more is under the work above.` or `<n> more are under the work above.`; an area then has `Show <n> finished`, the
  `done` and `archived` ones anywhere under it, the last finished first, each `Done <date>`, `Done` or `Set aside`.
- An open project, initiative, goal or area has `Tasks`, with its count, after the work under it, where that would stand when there is none: the open
  tasks tied to that very page, the oldest first, all of them, each as on the list of tasks (The tasks, below) without the page's name. With none, or when they cannot be read or are off, it is not there.
- Beside the sheet, or under it when the window is narrow or a session is open, each left out when empty, six of each,
  then `Show <n> more`, the note of sessions being off last (Sessions). `Details`: the fields that hold a value and are not said above, a kind, a status and a `due` that
  cannot be read among them, in the order the plain page has them, by their names in words (`Quiet days`; `horizon` is `Time frame` and `verified` is `Last checked`), a date in
  words; a finished page shows its `due` nowhere, and `updated`, `created` where there is a `started`, and an `owner` that is `me` are left out. `People`: the person pages that a field or the body links to, by title, with their summaries. `Mentioned in`: the pages `pinax links --to P --json` gives, but reviews and
  evidence, and those that `The work under it`, `Open work` or the finished under an area list on this page, each with `Sits under this page` when its `parent` is this one, else the first sentence of its body that holds
  the link, else its title alone.

*A page of a person or of a series* is a sheet too (D-054), its icon `Person` or `Meeting`, with these differences.

- Under the heading, no status while it is `active`. A series says its `cadence` in words (`Every two weeks`) and `Next
  <date>` or `Next today`, a meeting still planned from today on; then both say `Changed …`. There is no `Details`.
- The band is the meeting page still planned that comes first: of a person, over every open series that is `with` them. It says
  `Next meeting, in <n> days`, or `Next meeting` with `Today` or `<n> days late`; its date, which opens it; its first four open topics, then `<n> more`. Under it, on a person's page, `Add a topic` (A meeting, below) while the series is active.
  Of a series' page, when it was held, is active and has neither a next date nor a meeting planned, the band says `Last met <date>, <n> days ago` (`today`, `1 day ago`), then `No next date`.
  When the series has a next date and no meeting planned, the band says `You meet on <date>`, or `You meet today` when that is today or has passed, with the same box. On a person's page the first of
  either kind is the band, by its date. The title of its series is said on a person's page when others are in it, or when two open series are `with` them alone.
- After the summary and the text before the first section, `Between you`, of a person: `You owe <first name>` and `<first
  name> owes you`, the day's `owed` and `waiting` tasks that name them, but one that links to a review or evidence, the oldest first, each a link to its screen with its button (Settling a promise) and `<n> days` or `Today`, and `<n> days, too long`
  when the day flags it `owed_alert`. A side whose tag is set empty is not there; one with no task says `Nothing`; with no
  task on either, or when the tasks cannot be read or are off, there is no block.
- Then `1:1s`, of a person: the last three meetings held (`done`) of the series that are `with` them alone, ended ones
  too, the latest first: its date, which opens it, each item under its `## Decisions` with all it holds but comments, then its topics but those
  struck, or `No topics or decisions here`. With one such series it says its
  cadence, unless it has ended, and `All <n> held`, or `None held yet`, opens it; with more, each is named before its own. An ended series nothing was held of is left out.
  `Also in` names the open series that are `with` them and others, by title, each a link.
- Of a series that is active, before `Held`, `Since you last met` and `Between you`, as on a meeting's page (below).
- Of a series, `Held` with a count: every meeting held in the same rows, twelve, then `Show <n> more`.
- `People` is on a series' page alone, without those above its heading. `Mentioned in` leaves out a page that stands on this
  one already, a series or a meeting, when only its fields link here.
- Beside a person's sheet, before `Mentioned in`, `Performance` (D-056), of dates and counts alone. `Next review`: the open
  review due first, or the person's review cycle when no review covers it and it comes before that one; its date, which opens
  the review, then `in <n> days`, `Today` or `<n> days late`, and `, no page yet` for a cycle, however far off. `Earlier reviews`: the
  dates of the finished ones, the latest first, each opening it. `Evidence`: `<n> since <date>` or `None since <date>`, the lines dated
  after the last finished review's due date, or `<n> saved`, every line, when there is none; `last on <date>`, the latest of
  all; and `Show evidence`, then `Hide evidence`. Each is left out when there is none, and the block when there is nothing.
- `Show evidence` asks for the lines counted, and no more, and shows them in place, the newest first: the date, the words, the page named,
  `From <person>`; then `All that was ever saved`, which opens the evidence page; or `The evidence cannot be read now.` They
  follow the store while open. They are closed again by `Hide evidence`, and whenever the page is left, reloaded, come back to
  or locked, and the browser keeps no word of them.
- Nothing else of a review or evidence is on them, nor sent: no field, no line of `History`, no page under `Mentioned in`, and no
  sentence, summary of a person, task, topic or decision that links to one, which no count tells either; `Changed …` does
  not take its date from such a line. The page's own text is whole, such a link in it read by what it names. A meeting's page has none of it either (below), and a page kept with it
  has no such page under `Linked from`, nor such a line there or in its log. The line at the foot of the window about a
  changed page is no part of them: it names a review or evidence as it does any page, by its neutral path.
- Both show the same with `contexts.meetings = off`: the switch is for what the day and the briefing say unasked.

*A page of a meeting of a series* is a sheet too (D-064), its icon `Meeting`, with these differences. Its heading is its title without the ` — <date>` it ends in, the date being its own. Above it are the pages above the regular meeting, then the regular meeting as `All meetings`.

- Under it, `To come`, `Today` or `<n> days late` until it is `Held` (`done`) or `Set aside` (`archived`); its date; its series' `cadence` in words. There is no `Details`.
- Its parts are, before its day, `To talk about` (the section `Topics`), `Since you last met`, `Between you`, `What you decided` (`Decisions`), `Notes`, and the same without `Since you last met` when set aside; from its day until it is held, `To talk about`, `Since you last met`, `Between you`, `Notes`, `What you
  decided`; once held, `What you decided`, `What you talked about` (`Topics`), `Notes`, `Between you`. The sections any other heading makes follow, in the page's order; text before the first section stays first. A part with nothing
  is not there, but `What you decided`, which says `Nothing decided yet.`, `To talk about` while it takes a topic, `Since you last met` once a meeting was held, and `Notes` from its day until it is held. What `pinax meet` keeps between its marks is not shown. A part that only moved, or changed its name with the
  meeting, is not marked as changed.
- The band is, from its day until it is held, `Decided last time, <date>` and the first decision of the last one held before it, which opens that one, when it has any not struck; once held, while the series is active, `You meet again`: `Today` or a date, which opens
  the first meeting planned after it, else the first planned, `<n> days late` before it, or, with none planned, the series' next date.
- `To talk about` counts its open topics, `What you talked about` all but those struck. The topics are in the page's order, those struck last and struck through; one carried says `Carried over from <date>`, and no
  id is shown. What is written further in under a topic stands under it, and what else the section holds after them. From its day until it is held each is a box to tick; before it and after, one ticked is told as `Talked about`.
- `Between you` is as on a person's page, of the tasks `pinax meet` lists for the series, read now; one tagged as both is on both sides. With one person the sides are named as there, with more `You owe them` and `They owe you`.
  Of a series with more than one it has the promises of the meeting alone (`pinax meet --prep`), `From this meeting and its work` beside its heading, and `Show <n> more with <first names>`, which shows the others in place, each at the end of its side; each says first which of them it is with, `<first names>: `.
- `Since you last met` (D-088) has at its right the date of the last meeting held and `Prepare with an agent` (Sessions, below), and what `pinax meet --prep` tells of it: each page its icon, its title, which opens it, its status in words at the right edge, and its news, a line each: `New`, `Was <status>`, its status that day in words (but `Now planned` for one that went from `idea` to `planned`, and `Now an idea` for one that went from `planned` to `idea`, since both are `Not started`), `Reached: <milestone>`, `Decided <date>: <decision>`,
  `Next: <next>`; six pages, then `Show <n> more`. Then `Done between you`, each task `You: <text>`, or `<first name>: <text>` for one waited for (`They` when it is with nobody or with several), and its date. With nothing to tell it says `Nothing new on the work of this meeting.`; with no meeting held it is not there. It follows the pages it tells of, and what changed there while it is open is marked.
- `What you decided` has the items of `Decisions`, each what was decided, then, after the first ` — `, why; an item that opens with no line of text stays as it is written.
- Beside it, `Earlier meetings`: those held (`done`) before its date, the latest first, each its date, which opens it, then `<n> decisions, <n> topics`, or `No topics or decisions here`, those struck and those that link to a review or
  evidence not counted; six, then `Show <n> more`.
- Nothing of a review or evidence is on it but in its own text, as on a person's page.

*A page of a review or of evidence* is a sheet too (D-056), its icon `Review`, with these differences. Above its heading are the
pages above the person it is about, then the person; above one about you, its own `parent` chain. It has no `Details`, no
`History`, no `Mentioned in`, and shows the same with `contexts.meetings = off`.

- A review's heading is `Review of <person>`, by title, or `Your review`; by the name its `subject` has when that is no page of the store, never by its page's own title. Under it `Open` or
  `Finished` (`done`, `archived`), a finished one's due date with `It no longer changes`, and `Covers <date> to <date>`.
- The band of an open one says `Due <date>, in <n> days`, `, today` or `, <n> days late`, then `Your assessment is still to be
  written.`; or, once it has text, `Your assessment has begun. The outcome comes after the talk.`, `Only the outcome is missing.`
  from the due date on, and `The assessment and the outcome are written.` With no due date it says that sentence alone. A finished one has no band.
- Its parts are, open, `What is judged`, `Evidence`, `Your assessment` (the section `Assessment`) and `Outcome`, `Your
  assessment` standing before `Evidence` once it has text; finished, `Outcome`, `Your assessment`, `What is judged`, `Evidence`. The
  sections any other heading makes follow, in the page's order; text before the first section stays first. A part with
  nothing says, of an open one, `Not written yet.`, `Nothing gathered yet.` (`Nothing is gathered without a due date.`) or
  `It comes after the talk.`, and is not there on a finished one. A part that moved is not marked as changed.
- `Evidence` of an open one is what `pinax perf <review> --json` gathers then, in groups, each with its count and left out when
  empty, the newest first: `What you saved`; of a person, `1:1s held` (`meetings`, by date, each opening its page), `Promises you kept`,
  `<first name> owes you`, `You owe <first name>`; of yours, `Work started or finished` (`Finished <date>`, else `Started <date>`, in the time it covers), `From the
  history of that work`, `Promises you kept`, `Promises that are late`. Five rows, eight of `What you saved` and fifteen dates, then `Show
  <n> more`. A row has its words, the page it names, `From <person>`, or `To <people>` on a promise of your own review, and its
  date, or how long a promise is owed. When the tasks cannot be read, `Promises could not be read: <why>`, why being perf's `detail`, or `tasks are turned off in local.toml`. What the page holds
  under `Evidence` outside the region `pinax perf --write` keeps follows.
- `Evidence` of a finished one is that region, read back into the same groups and gathered never again: a promise still
  owed says `Since <date>`, and a line that cannot be read stays as written, after the groups.
- Beside a review, `Other reviews`: those of the same subject, the latest first, by due date, each `Finished` or `To come`; one with no due date says `No date yet` for it, here and
  under `Performance`, and is last.
- An evidence page has its own title, `About <person>. The newest first`, or `About you. The newest first`, then every line of its
  section `Evidence`, the newest first, in the same rows, then what else it holds, as written.
- A review's date (its due date, and what it covers) has its year when it is more than 183 days from the day, before or after, here, on a
  person's page and in the list of reviews. The dates of evidence, and of what is gathered, have it when it is not the day's, as any other date.

`Pinax` goes back to the day, as `Today` of the side bar does. An address that names no markdown file of the store is
`There is no page here`, the page's request for it answered 404. One that neither ends in `.md` nor starts `/lists/` is
answered 404 itself, `nothing here` in plain text (any other is answered with the app whatever it names, so nothing
tells a request without the token which pages there are). Back returns to a screen as it was left, where it was, its
marks gone, read again only when the store changed meanwhile.

**The side bar.** Every screen of a served store has it, beside the screen from 1280 px; under that, and beside an open
session, it is tucked away. A top bar holds the button `Side bar`, which hides or shows it, or opens it over the page,
`Pinax`, which goes to the day, `Find a page`, the sessions, when there is one (Sessions), while a newer Pinax than this one is out, `Update to <version>` where Pinax can bring it itself, and else `Pinax <version> is out`, which opens `Pinax on this computer` (below), `Capture`, the eye (Hiding what is private, below) and a gear, last, the link `Pinax on this computer` (below). Its entries are `Today` (the day, `/`), `What changed` (`/lists/changed`, What changed since you last looked, below) with the number of pages that have news and nothing beside it at none, `Inbox` (`/lists/inbox`, Capturing, and the Inbox, below) with how many captures wait and nothing beside it at none, then `Goals`, `Projects`, `Tasks`, `Areas`, `People`,
`Meetings`, `Reviews` and `Other pages` (`/lists/goals`, `/lists/projects`, `/lists/tasks`, `/lists/areas`, `/lists/people`, `/lists/meetings`,
`/lists/reviews`, `/lists/other`, the lists), each with how many rows its list holds, `Meetings` and `Reviews` with those coming alone, `Tasks` with the open ones and no count while they cannot be read or are off, then `Your work`. A markdown file of the store
under a folder `lists/` keeps its path; any other address that starts `/lists/` is `There is no page here`.
The entry of the open screen is marked; a page whose kind has a list and is not in the tree marks that list, a meeting's page `Meetings`, held or not, a review's or an evidence page `Reviews`, and a task's screen `Tasks`. `Your work`
holds the open (not `done` or `archived`) goals, initiatives and projects, but a review's, each under the nearest open one of them its
`parent` chain names, a chain that loops cut at its first path; goals with none stand at the top, by horizon, and the
rest with none under `Under no goal`; under one parent, late first, then by due date, then by title. A title cut short in it is
shown whole beside it while the pointer is on its row or the keyboard's focus is, until Escape; a screen reader hears it once, whole. A branch that holds
something in focus is unfolded at first, and so is the way to the open page. Whether the side bar is shown, and what was
unfolded, is kept by the browser between visits and runs, in the cookie `pinax.side`, each branch by a digest of its path
(D-048). A locked store and no store
keep the entries with no count, and no tree.

**What changed since you last looked.** The app notes, for each page, what was last seen of it on this computer (D-067). A page is seen
when, after it was open, another screen is opened in the same window, Back included: the version last shown is then the
one seen. A reload, another address typed, closing the window, and a store locked or lost leave it unseen, and so does a
screen that no longer follows the store. On the first run every page counts as seen as it is. A page is no news until its text, or the lines of the log that name it, change again, whether
what was read was committed or not, and whatever locks, unlocks or writes its file anew with the same text. When they do, what is new is what differs between the version git had of the
page when it was seen and the page as it is now, committed or not, whoever wrote it, so what was read before it was committed too; and the app does not say who.

- `What changed` says `Open a page to see what is new on it. Once you leave it, it counts as seen.`, then `Not seen yet` with its count, or, alone, `Nothing is new since you last looked.`. Twenty rows, then `Show <n> more`, here and in `Already seen`. A row has
  the page's icon and title, its first three words of news, `and <n> more`, and when: `not committed yet`, when any of its
  news is not, those first; else the author date of the latest commit that changed the page's file or added one of its new
  lines of history, the latest first: `today, 07:55`, `yesterday, 18:20`, or a date.
- The words, in this order: `A new page`, and nothing else, for one never seen; `Now blocked`, by the words of the status's menu; `The
  date moved to 29 January`, `Due 29 January` when it had none, `The date was taken away`; `The next step changed`; `Put in focus`, `Taken out of focus`; `The introduction changed`, the text above
  the first section; then, in the page's order, `<section> was added`, `<section> changed`, `<section> was removed`; `History has a new line: <the
  line>`, or `History has <n> new lines`, of those `pinax log --for` gives; `<its name in Details> changed` for any other field.
- Never news: a milestone's code, `updated`, `created`, `started`, `finished`, `verified`, an `owner` that is `me` now, or was and is gone, whitespace, a generated region, a line of the log
  moved to its archive, and a link whose old target is no page any more while the new one is. A page moved with no
  other edit but its `updated` and its milestones' codes keeps what was seen of it, followed through each commit that moved it; one moved and otherwise edited in one commit is a new page, and one removed is not listed. A change made in the app, its entry in the log and its
  `Undo` are no news on a page that had none; on a page that had news they show beside the rest, until the page is left.
- Of the lines of the log that name a page, those past as many as it was seen with are news, the newest first.
- A review's or an evidence page's row, and that of a page that was one in either version, says `A review`, `Evidence` or `Your review`, and `A new page` or `It changed`, nothing more; a page whose text cannot be read is `A page that
  cannot be read`, and says as little. On a person's row a new line of the history is told without its words, `History has a new line`. `review_cycle`, `review_anchor`, `owed_alert_days`, and a line of the log that links to a review or an evidence page, to one that was either when it was last seen, or to a page never seen that cannot be read, are no news anywhere.
- `Already seen`, folded, with its count and `The last two weeks, your own changes too`: the pages last worked on in the last fourteen days that have no
  news, by the activity clock, the latest first, each with its date; reviews and evidence are not in it.
- `Mark all as seen` makes the versions the list was drawn from the ones seen: what lands between the two stays new. It is not there when nothing is new.
- A version that can no longer be read makes its page's row say `It cannot be compared with what you saw`, and so does the line at the foot of the page, with
  no mark in it. When none can be read, or there is no record, it is the first run again.
- They are noted in `.git/pinax/seen-v1.json`, one file of the repository's own folder that holds no word of a page: `{"pages": {<path>: {"digest", "lines", "version"}}}`, `digest` the SHA-256 (64 hex) of the page's text as Pinax writes one, without its `updated` and its milestones' codes (of the
  file's bytes when it is no page), `lines` how many lines of the log named it, `version` the id of the blob HEAD had of it, or null. It is replaced whole. One that is missing or cannot be understood is the first run again. `pinax web` alone writes it, and nothing sends it.
- Where they cannot be kept (no repository, no space, a folder that cannot be written), `What changed` is not there, its address is `There is no page here`, and the rest works; and when they cannot be kept in a repository standard error
  says once `pinax: what changed since you last looked is not told: what you saw cannot be kept (<why>)`. While the store is locked the entry has no count.

**The lists.** Titles of a kind, grouped, a group with nothing left out, each with its count, twenty rows of a group
and then `Show <n> more`. `Projects` holds open projects and initiatives under `In focus`, `Active`, `Blocked`, `Not
started` (`planned`, `idea`), each once in the first that fits; a row has the title, then `Next: <next>`, else `Under
<the page above>`, and at the right `<n> days late`, else `Due <date>`, else `Quiet for <n> days` when `pinax day` calls
it quiet. `Goals` holds open goals under `This quarter`, `This half` and `This year` by horizon; a row has the title, then
`<n> of <n> milestones reached`, with `. Next: <text>` of the earliest unticked dated one, else the summary, and at the
right how late, else when due. Both order late first, then by due date, then by title. `Areas` holds open areas by title
under `All areas`: the summary, and at the right `<n> open`, the open goals, initiatives and projects anywhere under it.
`People` holds the open person pages under `You meet regularly`, those an open series is `with`, then `Everyone else`, by
name: the summary, and at the right `Next <date>`, or `Next today`, of the first meeting page with them still planned,
today or later. `Meetings` holds under `Coming` every meeting page still `planned`, its series ended or not, by date: its
series' title, then `<n> topics`, with `, <n> carried over from last time`, of the open ones, or `Nothing to talk about yet`,
and at the right `<n> days late`, `Today` or its date; then under `Regular meetings` every open series by title, with
its cadence in words (`Every week`, `Every two weeks`, `Every 14 days`: a number up to ten is a word). `Reviews` holds under `Coming`, by date, every
review neither `done` nor `archived` and every cycle `pinax perf --list` calls missing: `Your review`, else `Review of <person>`, then the time it
covers, or `No page yet`, and at the right `<n> days late`, `Today`, `Due tomorrow`, `Due in <n> days` up to seven, `Due <date>`; one with no due date comes last, with
neither; one with no page opens the person's page, and yours nothing; then under `Past` the finished ones, the latest first, each with its date. `Other pages`
holds the open pages no other list does, by title, under `Organisations` (tagged `org`), then `Reference`, each with its
summary. An evidence page is in no list and no count, a review in that of `Reviews` alone, by whose it is and never by its title,
whatever `contexts.meetings` says, and neither is named as the page above another; a file with no frontmatter is in none either. A
box, `Narrow down`, keeps the rows whose title holds every word typed, letter case and accents aside, in their order, and
says `No title here holds those words.` when none does. A change of the store shows in the side bar and the open list
within a moment; on a list nothing is marked and no line is said.

**The tasks.** `Tasks` (`/lists/tasks`) is the list of every task, and each has a screen, `/tasks/<its permanent id>` (D-073). An address there that names no task, a reference or the start of an id among them, is
`There is no page here`; a markdown file of a folder `tasks/` keeps its path. No screen of a task is marked with what changed; the list, a screen and a page's `Tasks` follow a change made anywhere as an open screen does.

- *The list* has a box, `Narrow down`, as the others, and beside it a switch, `Open` and `Finished`, each with how many there are, whatever is typed. The open ones are each once in the first group that takes it, none
  left out or behind a button: `Late` (its date has passed, or it is owed for longer than the day allows: by date, then those with no date, the oldest first), `With a date` (by date), `You owe`, `You wait for` and `Everything else` (the oldest first in each;
  one tagged both is owed, and one with a person and neither tag is under `Everything else`). The finished ones are by the month they were finished in, `December 2026` (`No day` for one that does not say), the latest first, two of one day by the hour, twenty of a month, then `Show <n> more`.
- A row is its text, which opens its screen; `To <people>`, `From <people>` or `With <people>`, then `, for <page>`, the page it is tied to, else `, from <page>`, the one that mentioned it last, as on the day; at the right `<n> day(s) late`, else, when it
  is owed too long, `Owed for <n> day(s)`, else `Due <date>`, else `Owed for`, `For` (waited for) or `Open for <n> day(s)`, or `Added today`; then the tick a task has on the day. The first two are red. A finished one has the day it was finished and no tick.
- With no task at all it says `No tasks here yet`; `No task is open.` or `No task is finished yet.` on a side with none; and why, as the day says it under `About your store`, when they are off or cannot be read, with neither box, switch nor `New task`.
- *A task's screen* has its text as its title, its icon `Task`. Above it stand the page it is for and those above that one, else the first person it is with and what is above them. At the right is the main button that finishes it (`Sent`, `Got it` or `Done`, as below) and `Start a session` (Sessions). Under the title:
  `You owe it to <people>`, `You wait for it from <people>` or `With <people>`, each a link; `Owed for`, `Waiting for` or `Open for <n> day(s)`, or `Added today`, in red with `, too long` when the day flags it `owed_alert`; and its date, `Due <date>`, or `Give it a date`, a button. One that is with nobody and tied to no page has `Put it under a page` too.
- Its sheet is `Notes`, read as a page's text is, or `Nothing is noted yet.`. Beside it `Details`: `Added`, the day; `From`, the page that mentioned it last, when it is not the one it is for; `For`, the page it is tied to. Then `Also between you and <first names>`, the
  other open tasks with any of its people, or, when it is with nobody, `Also for <page>`, those tied to the same page: the oldest first, each a link, with `Owed for`, `Waiting for` or `Open for <n> day(s)`.
- A finished one says `Done <date>` where how long it is open stands, its date as text, and `Open it again` as its one button, which opens it as `pinax task reopen` does. When the tasks are off or cannot be read the screen is `This task cannot be read`, and why.
- *Changing it.* Each change does what `pinax task set` or `pinax task add` does, one commit of that task's files, with a green line and its `Undo`. Its date opens the box a project's date has (Changing the plan, below): `Moved to <date>`, `Due on <date>`, `It has no date any more`. `Put it under a page` asks `Under`, a menu of the open projects,
  initiatives, goals and areas, with `Save` faded while none is picked: `“<text>” is now under “<page>”`. `Open it again`: `“<text>” is open again`. The green line of a finishing is that of a promise (below), and the screen stays, showing it finished.
- `New task`, at the right of the list's title, opens `A new task`: `What is to be done?`, one line; `Under`, `Nothing` or a page as above; `Due`, a day, `Leave it empty if there is no hurry.`; `Cancel` and `Add`, faded while the first is empty. The green line, `Task added: <text>`, opens the new task's screen. What stops it is said in the box, `The task was not added`, which keeps what was written.
- `Undo` puts back what the task was, or takes a new one away: `Undone: “<text>” is due on <date>|is without a date|is under no page|is done|is open|is taken away again`. When the task was changed since it takes nothing back and says `task:<id> changed since it was finished|changed|added|opened again`.
- Refused, under `Nothing was changed: <text>`: `“<text>” is due on <date>|is without a date now.` when its date is not the one the screen showed; `“<text>” is with a person or under a page now.`; ``A task cannot be put under `<path>`: it is no open project, initiative, goal or area.``; a finished one as `pinax task set` says; and what stops any change of a task (Settling a promise, below).
- *A review or an evidence page* is never named here nor offered under `Under`. A task tied to one, or that one mentions, has no page in its row and on its screen, and is not among the other open tasks of a person. A link to such a page in its notes, whatever words the link has, is `a private page`, which opens nothing.

**Finding a page.** `Find a page` in the top bar, `/`, Ctrl+K or Cmd+K opens a box over the screen, `Title or name`; while a field
or a session has the focus the key is its own. It finds the pages whose title or file name (its stem, without `.md`)
hold every word typed between them, letter case and accents aside; a review and an evidence page by the name of the person
it is about too. Open pages come first, then those whose title starts with what is typed, then by title; twenty at most,
then `And <n> more`; none is `No page has these words in its title or name.`, with `Capture these words`. With nothing typed, `Worked on lately`: the
six pages whose own activity date is the latest, finished ones too, but no review and no evidence page. A row has the
title, then the title of the page above it, else its summary; a meeting of a series has its date in words in place of the ` — <date>`
its title ends in, `Harbour weekly, 9 December`, with the year when it is not this one, and no second line when its title already holds the words of the one above; a review's and an evidence page's `About <person>`, or
`About you`, whatever `contexts.meetings` says. The arrow keys choose, Enter opens, Escape closes. What is typed goes to
Pinax's server alone, in a request's body, and is kept by neither side (D-049). Of a store that cannot be read it says
`Nothing is found: the store cannot be read now.`, and once the run ended the title of the screen that says so
(`Pinax has stopped.`, `This page is from an earlier run.`).

**Settling a promise.** A task on the day, on the list of tasks and under a page's `Tasks`, and one under `Between you`, has a button at its row's end, always shown (D-055): `Sent`
for what the person owes, one tagged as both among them, `Got it` for what they are owed, `Done` for any other. It is a tick everywhere but under `Between you`, where it is a button with its word. To a screen reader it
is `<Sent|Got it|Done>: <text>`. It finishes the task as `pinax task done` does, writes no page, and its commit is of that task's files alone (Task). The screen
is then read again, whatever came of it. A row that moves up, or that comes back, has no mark. The second press of a double click, and a key held
down, press nothing. The focus goes to the next row, to the one before it from the last, to the list's heading when none is left, and to the page's when
that heading left too.

The green line is `Sent|Got it|Done: <text>`, with `Undo`, which makes the task what it was, open, and says `Undone: “<text>” is open again`.
It takes back the finishing this run made and no later one: a task reopened and finished again since is `task:<id> changed since it was finished`. One that somebody else finished meanwhile leaves with no line. The line leaves as
that of a change of a page does (below), Ctrl+Z is its `Undo` too, and `Saving…` is said as there.
When a change of a task cannot be saved, the red line says `Your tasks could not be saved.` and what to do: `Put right what git says below, then try again.`,
`Another program is using git: let it finish, then try again.`, or `They cannot be read: put right what is said below, then try again.`; under it, smaller, stands what git or the program said, the lock's file, or the file that cannot
be read and what puts it back. What else stops it, it says as `pinax task` does (Task), a store that cannot be read as below. Its title is `Nothing was changed: <text>`. Over the screen of a store that cannot be read the
title has no text. It has `Undo` again when the undoing could not be committed or the tasks or the store could not be read, none when the task is open already, is gone or changed since.

**Changing the plan.** An open project, initiative or goal that reads as a sheet (above), but a review or evidence, is changed there and on its rows (D-055). Under its title the
status is a menu of `Active`, `Blocked`, `Not started`, `Done` and `Set aside`, the date a button (`Give it a date` with none), and, but on a
goal, `Put in focus` or `In focus` another. Its row on the day and in the lists has a menu, `Change <title>` to a screen reader, shown
when the pointer or the focus is on the row: `Step done, what next…`, or `Set the next step…` with none, `Move the date…` or `Give it a date…`, `Put in focus` or `Take out of
focus` (none on a goal), `It is blocked` or `Not blocked any more`, `All of it is done` and, on active work that is quiet, `Set aside`. A finished
page and one set aside have the status alone, a menu of `Active`, `Blocked` and `Not started`, and no menu on a row. `Active` and `Not blocked any more` write `active`,
`Not started` `planned` (an `idea` is `Not started` already), focus `attention: focus` or none. The date's box, `Move
the date` or `Give it a date`, offers `A week later`, `Two weeks later` and `End of <month>`, the month after, from the date it
has, or `In a week`, `In two weeks` and `End of <month>` from today when that is today, has passed or there is none, each with its day
(`Fri 29 January`); then `Another day`, under it `It is due <date>, in <n> days|<n> days ago|yesterday.` or `It is due today, <date>.`, then
`Empty takes the date away.`, or `It has no date.`, with `Cancel` and `Save`, faded while the day is the one it has; a day not written whole is `Write the day, the month and the year.`

The band of the next step has `Step done`, or `Set the next step` with none. It and the row's menu open one box, `Step done` or `Set the next
step`: the step that was done, struck through, then `What comes next?`, one line, under it, after a step done, `The step you did goes to the history. Leave
this empty if you do not know yet.`, with `That was all of it: finish`, or `All of it is done` with no step, and `Save`, faded while there was no step and none is written. Saved, `next` is that line, or none. A
line of the page's text that starts `**Next:**` and says what the field said (nothing, or one comment alone, when there was none) says what it says now, and nothing with none; any other stays.

`Done`, `All of it is done` and `That was all of it: finish` make of the page what `pinax done` does; the last takes the next
step away too, and keeps nothing of what is written in the box. `Set aside` writes `archived`. A finished page or one set aside given an open status loses `finished`.

These go into log.md as `pinax commit --log` puts them, in the commit of the page: `- <today> — [[<page>]]: done: <the step>`, `finished` from a menu or from the box with no step,
`finished, the last step: <the step>` from the box, `set aside`. A first step and work opened again leave no entry.

A change writes the fields `pinax set` or `pinax unset` writes for it and commits them at once, through the gate, under
the message `pinax commit` generates, pushed as any commit is. The commit holds that change, its log entry, the archives that entry makes log.md move to (Capture) and the generated files alone: edits of the
page nobody committed stay in its file, in no commit, and what is staged stays staged. The fact changed is the same in both. A
change to what the page says already writes nothing and says nothing, but for a step that was done: it has its entry, whatever comes next.

A green line at the foot of the window says it: `Moved to <date>`, `Due on <date>` when it had none, `It has no date any
more`, `“<title>” is now active|blocked|not started|in focus`, `“<title>” is no longer in focus`, `Step done, the next one is set`, `Step done`, `The next step is set`, `“<title>” is done|set
aside|open again`; after an `Undo`, `Undone: “<title>” <what it holds> again`. It leaves by its cross, at the next change, when the second page after it
is opened, or when the store is locked. When git's index could not follow the commit it adds `Git's index does not hold it yet
(<why>): run git reset -q -- <the commit's paths>.` `Undo`, or Ctrl+Z but while a field or a session has the focus, is a second commit, by the same rules, that puts back the fields the change
replaced, in the commit what was committed and in the file what the file had, `updated` too unless it was changed since, a `**Next:**` line while it says what the change wrote, and that takes the change's entry out of log.md, leaving none of its own. It takes back a change this run made, once.
One not answered within 300 ms says `Saving…`, and no other is made meanwhile.

A red line, `Nothing was changed`, says why nothing was written and what to do; HEAD, the index and the files are then as they were, a change the gate refuses having been written nowhere, but for
what the last lines of it name:

- `“<title>” <what it holds> now.`, when the fact is not what the screen showed: `is active|blocked|not started|done|set aside`,
  `is due on <date>`, `is without a date`, `is in focus`, `is not in focus`, `has “<step>” as its next step`, `has no next step`.
- `“<title>” is staged: a session is about to save this page, and its commit would take the change back. Try again once it
  has.` Of a change that has an entry, the same of `log.md`: `log.md is staged: a session is about to save it, and its commit would take the change back. Try again once it has.`
- `“<title>” was never saved. Run pinax commit <path> first, then try again.`
- `Another program is using git in this store: it holds .git/index.lock. Let it finish, then try again. If none is running,
  remove that file.`
- `A merge|A cherry-pick|A revert|A rebase is not finished in this store. Finish it, or drop it with git <it> --abort, then try
  again.`
- `Another program wrote “<title>”|log.md|log-archive/<YYYY>.md just now. Try again.`
- After any of what stopped the commit itself, `<path>: written by another program meanwhile, so it keeps the change` when one wrote the
  page while the commit was tried (from a log.md so written the change's entry alone is taken out, or put back, and the entries it moved to an archive go back under those that
  stayed; from an archive so written those entries alone are taken out; the line names either only when that fails), and `<path>: cannot be put back (<why>)`. When git ended badly and cannot say more:
  `Git does not say whether it saved the change (<why>), so the page keeps it: run git reset -q -- <the commit's paths>,
  then see git status.`
- `<path> is gone, or is no work any more. If it was moved or renamed, open it from where it is now.`
- The title and the words of the screen a store that cannot be read has (Screens with no page).
- What `pinax set` or `pinax commit` says for the page not valid or with no frontmatter, the hooks missing, a newer pinax or the gate's
  refusal, then `Put that right, then try again.`; of the committed page, after `Of this page as it was last saved: `.
- For an `Undo`: `What this would put back was changed since, so nothing is undone.`, its entry in log.md included; `This change was undone already, or another run of pinax web made it.`
  One stopped by anything else keeps its `Undo`.
- `Pinax did not answer. Run pinax web again, open the address it prints, and see there what the page says.` Of a task its title is `This may not have been done: <text>`.

The screen, its groups and the side bar show the change with the line, not marked as what others change is (below); another window marks it. On a page with something marked it is marked beside the rest, until the page is left. When another program changed the store in the same moment, both are marked, on any screen.

**A page's milestones.** What is pressed under `Milestones` makes one commit of the page alone, by the rules above, with no entry in log.md, and `updated` is today's.

- `Reached` and `Reopen` do what `pinax milestone done` and `reopen` do: `<text>: reached.`, `<text>: not reached any more.`
- `Add a milestone` opens a box, `What is reached` and `By which day`, with `Cancel` and `Add it`, and adds what `pinax milestone add` adds, in the same place: `<text>: added.` With no text it says `Say what is reached.` under that field, with no day `Say by which day.` under the
  other, and nothing is written. The day of one that is not reached opens a box titled with its text, `By which day`, with `Cancel` and `Save`. The new day is written in its line, which keeps its code, its words and its place: `<text>: moved to <date>.`
- The milestone is the one that reads as the screen showed it, by its text, its day and whether it is reached; of several that do, the one in the same place among the page's. In the last commit it is the one with the same code, or with no code in one of the two. One with no code yet gets one, the same in the file
  and in the commit, which gives the page's others theirs (Milestone); a milestone nobody committed stays in the file as it is.
- Stopped, the box stays open with what was written, and says why: `“<text>” was changed or taken away since this page was read. The page shows what it is now.`, or, when its line is not in the last commit or reads otherwise there,
  `The line of “<text>” is not committed yet. Run pinax commit <path> first, then try again.`
- `Undo` says `Undone: “<text>” is not reached|is reached|is due on <date>|is without a date|is taken away again`. It puts back the tick or the day, whatever else the line says by now, or takes the line out, and the heading with it when the change made it and it holds nothing else; it is refused
  when what it put there was changed since, or something was written under the milestone it added.

**A meeting.** A meeting's page, and the band of a person and of a series whose next one has no page, are written on (D-064), each change one commit by the rules above, with its `Undo`.

- `Add a topic`, until the meeting is held or set aside and while its series is active, with `Add`, faded while nothing is written, adds what `pinax meet <series> --date <its date> --topic` adds, `updated` too: `Topic added for <date>`. When the
  meeting has no page the page is made, as `pinax meet` makes it. What stops it is said under the box, which keeps its words. Its `Undo` takes the line out, and `updated` back unless it was changed since; it is refused once the topic was ticked, struck or reworded. It removes the page the topic made while nothing
  else was written on it, and is refused when anything links to that page by now.
- A tick writes `[x]` or `[ ]` on the topic's line and nothing else: `Talked about: <topic>`, `Still to talk about: <topic>`. The line is found by its words, of two with the same the first that stands otherwise.
- `Add a decision`, on any meeting, opens a box, `What was decided?`, one line, and `Why?`, under it `In half a year this is the part you will look for.`, with `Cancel` and `Add`, faded with nothing decided. It writes `- <what>`, or `- <what> — <why>`, each run of whitespace one space, after the last line
  of the section `Decisions`, which it makes at the page's end when there is none: `Decision added`. What stops it is said in the box.
- From its day until it is held, `Notes` is a box (D-070) with what the section `Notes` holds, as markdown, the blank lines around it left out; `Write as you talk` while empty, under it `Kept as soon as you leave the box.` while that is so. Left with other words in it, or by Ctrl and Enter, it writes them there and nothing else, in a
  section it makes at the page's end when there is none. `Saved` and its `Undo` stand beside the box, until more is typed, and on another page the line at the foot says `Notes saved`. What stops it is said under the box, titled `Your notes are not saved`, or `Your notes may not be saved` when Pinax did not answer: once the box is back, when the page had none as the answer came (its file empty, as one being written is), and at the foot of another screen opened before that, or as soon as no box is to come: the page is gone, cannot be read or holds no meeting any more, or Pinax has stopped; the box keeps the words, on whatever screen the person goes to and back, until they are saved or the store is locked; the
  browser asks before the window closes on them. When what is under `Notes` changed since the box was opened, nothing is written: it is shown above the box, as markdown, as `What is there now`, `Nothing` when it is empty, and followed while it changes further, the line at the foot naming no `Notes` meanwhile, and `Replace what is there with my words`, or Ctrl and Enter, or leaving the box once more was typed, writes the words over it. While the meeting is no longer to be held, words not saved stay in a box under `Your notes, not saved`.
- `Close the meeting`, from its day until it is held, opens `Close this meeting`: `You talked about <n> of <n> topics.`, or `There were no topics.`, those struck not counted; when they meet again; and the topics left open, this meeting's and those of the ones held before the next, but those ticked or struck on the next one's page. With a meeting planned after this one: `You meet again on <date>`,
  `You meet again today` or `The next one is <n> days late: <date>`, `, and these come along:`. With none, `You meet again on`, a date, where the cursor is, any after today or none, filled in with the first the `cadence` gives after today, counted from the last one held, this one among them, that has no meeting's page; under it `Every week makes it <weekday> <date>. Choose another day, or leave it empty if you do not know yet.`, the cadence in words, or `Leave it empty if you do not know yet.` with no such day; then `These come along:`, or, with none, `With no date no page is made for the next meeting yet, and these stay open:`. Of a series not active: `These meetings have ended, so no page is made`.
  `Close it` saves the notes, writes what `pinax done <meeting>` writes and, with a date, what `pinax meet <series> --date <date>` writes, in one commit: `Meeting closed`. A date not after today, or not written whole, is refused in the box: `Choose a day after today.`, `Write the day, the month and the year.` Notes changed since close the box and are told as above, titled `The meeting is not closed`; anything else that stops it is said in it. `Cancel` saves the notes by themselves.
  Its `Undo`, one commit too, takes back `status`, `finished` and `updated`, and the page it made, or, of one that was there, the topics it carried there and `updated`; the notes stay, and so do the tasks `pinax meet` listed there, when that page was changed since. It is refused when the first two, a page it made or a topic it carried changed since, when the page it carried them to is gone, and when anything links to a page it made.

After an `Undo` the line says `Undone`. Beside what stops any change, `Nothing was changed` says:

- `“<topic>” is no longer a topic of this meeting.`, or, when no commit holds it, `“<topic>” was never saved. Run pinax commit <path> first, then try again.`
- What `pinax meet` says of a topic, or `a decision cannot contain an HTML comment marker`, with a full stop; of the committed page, after `Of this page as it was last saved: ` and before `Put that right, then try again.`
- `<path> is gone, or is no meeting that takes this any more. Open it from where it is now.`
- `The notes were changed since you opened them.`, then `Your words are still here: you can put them in place of what is there now.`, or, of a meeting closed with nothing typed, `Read what is there now, then close the meeting again.`
- `“<line>” would end the notes and start another part of the page. Begin it with ### instead.`, of a heading of the first or second level, or `“<line>” is never closed, so it would take in the rest of the page. Close it, then save again.`, of a code block or a comment.
- `The next meeting is planned already, for <date>. Open this one again to close it.`; `The next meeting has to be on a day after today.`; `<date> already has a meeting's page. Choose another day.`; `This regular meeting is not active any more, so no other is made. Open this one again to close it.`

**Capturing, and the Inbox.** `Capture` in the top bar, or `n` but while something is typed, in a menu or a box, or while a session has the keys, opens a box over any screen (D-063):
`What is it?`, under it `Ctrl and Enter captures it. You can say where it belongs later, in the Inbox.`, then `About`, any page but a review or an evidence page, the open page
filled in, else `Nothing in particular`, with `Cancel` and `Capture`, faded while nothing is written. It writes what `pinax capture --about` writes (Capture) and commits that file; the
green line says `Captured`, with `Show the Inbox` but on it. `Capture these words` opens it with the words sought. It stays open, its words kept, when the store is locked meanwhile; then it is about nothing.

`Inbox` says `What you captured, waiting for a place.`, then each markdown file directly in raw/inbox/, the latest first, those that do not say when last, or `Nothing is waiting` alone. A row has the
capture's text, its line breaks kept, `Captured today, <HH:MM>`, `Captured yesterday, <HH:MM>` or `Captured <n> days ago`, and the title of the page it is about. One about a review or an evidence page, or about no
single page, shows `Where does it belong?` in its place. A file whose keys or values are no capture's (Capture) shows its whole text, about nothing, and when its name says, else `It does not say when`. One that cannot be read shows its path and `It cannot be read (<why>)`, and nothing can be
done with it. A meeting is named here, in the box, on the button and in what is said of filing, as `Find a page` names it. The page is a button that opens a box of the pages found as `Find a page` finds them, but reviews and evidence: `Which page?`, or `What is it about?` of a new capture; with nothing typed, those worked on last, or `No page can be picked.` when there is none. The button is read out as `It belongs to <title>`.

- `Add to its history`, faded with no page, puts `- <today> — [[<page>]]: <the text, each run of whitespace one space>`, then ` (<item>)` when it has one, into log.md and removes the capture:
  `Added to the history of “<title>”`.
- `Something else`, `Start a project from it`, opens `A new project`: `What is it called?`, the first line that holds a letter or a digit filled in, without the colons, commas, semicolons, dashes and spaces it ends in, `Under`, a goal, an initiative, an area or `Nothing`, found the same way (`What is it under?`) and all of them, twenty at
  most, with nothing typed, and `First step`, with `Cancel` and `Start it`, faded with no name. It makes the page `pinax new project <name> --title … --status active [--parent …] [--next …]` makes, puts
  `- <today> — [[<page>]]: started from: <the text, the same way>` into log.md, removes the capture and opens the page: `“<title>” is started`. The name is the title in lower case, its Latin letters without accents (`ø` is `o`, `ß` is `ss`), every run of other characters one `-`, none at the ends,
  cut at the last whole word within 60 characters; `project` when nothing is left; then `-2`, `-3`… while `pinax new` would refuse it as taken.
- `Something else`, `Take it off`, removes it: `Taken off the Inbox`.

Each is one commit, by the rules above, of these files, the entry, the archives it makes log.md move to and the generated files alone. A capture nobody committed is committed first, by itself, and stays so even if the gate then refuses the change; whatever else stops
it is found before, and leaves the capture in no commit. `Undo` is one commit too: it puts the capture back byte for byte, committed, takes the entry out and removes the page it made, going back to the Inbox from it (`Undone: it waits in the Inbox again`), or removes the new
capture (`Undone: it is no longer captured`). What was changed since, the capture, the entry or the page, refuses it as above. What stops the box's change is said in the box, which keeps its words. Beside what stops any change, `Nothing was changed`, or `It was not captured` in the capture box, says:

- `raw/inbox/<name> was changed since it was shown. Read it again, then try again.`, or `raw/inbox/<name> is no longer in the Inbox.`
- `raw/inbox/<name> was changed after it was saved, so its words now are in no commit. Capture them anew, take the change back with git restore <path>, then try again.`
- `This note is staged: a session is about to save it, and its commit would take the change back. Try again once it has.`
- `<path> is gone, or takes no note. Pick another page.`, or, of `Under`, `<path> is gone, or is no goal, initiative or area. Pick another page.`
- `<path> is in the way: it was made just now, or the last commit holds it and the file is gone. Put that right, then try again.`
- For an `Undo` of a started project: `“<title>” is linked to by now. Take the links to it out first, then undo again.`, when a page, another entry of the log or a capture names it.
- What `pinax capture` or `pinax new` says, and what the gate says of a capture nobody committed that is malformed, which it never lets in.

**Sessions.** At the right of its title the day has `Start a session`, and so has a page, but a finished review, and the screen of an open task. It runs `web.agent` (local.toml only; one program's
name, letters, digits, `_ . + -`, first none of `. + -`; `claude` by default; read at each start) in hc (herdr-core,
protocol generation 1), in the store's folder, with no argument and three variables: `PINAX_PAGE`, the page's store path, empty from the day and from a task,
`PINAX_TASK`, the task's permanent id, whole and with no `task:` before it, empty from the day and from a page, and `PINAX_DIR`, the store. What else is in its environment is hc's. A name that is one of hc's templates starts the
template. The session carries the labels of `web.labels` (local.toml only; a list, empty by default, of texts
`<name>=<value>`, split at the first `=`, the name neither empty nor starting `pinax.`; another is refused: `web.labels:
item "<text>" does not match <name>=<value>, the name none that starts pinax.`), `pinax.store=<store, links
resolved>` and `pinax.page=<the page's store path>`, the page it is on now, which a later run knows it by (D-057), or `pinax.task=<the task's permanent id>`, the task it is on now (D-073); one on the day has neither, and one that was moved has the label of what it left with no value. hc is told nothing else of a task. The hc terminals of this machine whose `pinax.store` is this store are its sessions, and the app lists and
reaches, ends, tells and takes away no other: a request that names another is answered 404, as one to start from, or move to, a path that is no markdown file of
the store, or a task there is not, is.

A session is in herdr's window by its label `herdr.space`, a space's id. When `web.labels` sets none, Pinax gives it that of the space of this computer
named `Brain`, which it asks herdr's program for (`herdr-app`, see "Tools") and has it make, in the store's folder and without showing it, when there is
none (D-071). Whatever herdr answers the session starts. In its space, or with no such program, nothing is said. When herdr's window was closed the session's foot says, until `pinax web` ends, `Not in herdr's window: it was closed when this session
started.`, or, when the answer is no list of spaces, comes in no three seconds, or no space was made, `Not in herdr's window: herdr did not make its space.`

A session whose program ended with exit 0 is no longer listed, and is removed from hc: at once while `pinax web` runs, or, when that run of it started the session, once its screen was opened, so what it
printed is shown even when it ends as it starts; else when it next starts. One that ended otherwise, or was lost, is listed as `Ended` until it is closed.

On every screen, when there is one, the top bar has a menu of them, kept up to date: `Sessions`, or in amber `1 session waits for you` or `<n>
sessions wait for you`. Those that wait come first, then the one started last first. Each has two lines (D-085). The first is the title its program set, as Claude Code's `/rename` does, else the program's name (`Claude Code` for `claude`), and
follows it while the menu is open. The second, smaller, is what it is on: the title of its page, the text of its task, or that task's reference when it cannot be read, `Your day` with neither recorded, or `A page that cannot be read` for one that is gone, was moved or cannot be read, as in a locked store.
A session on a review, an evidence page or a page whose path holds a neutral id has one line, and the title its program set is not there, since a program may title itself by the person the page is about: a review and an evidence page have their file's name, a neutral id for one about a person, and any other page whose path holds a neutral id has its title, or that id when it cannot be read.
A review or an evidence page whose path holds no such id is known by its text alone, so once it cannot be read it is as any page that cannot be. Until the titles of the pages are answered, and when `pinax web` does not answer, a session on any page has one line, the title its page had, else its path; one started since is left out while they are awaited. Beside it is one of `Running` (it never said what it does), `Working`, `Waiting for
you` (any other status it reports) or `Ended`.

The day, a page or a task with a session of its own not ended has `Show the session` in place of `Start a session`: it opens the one that waits, else the
one started last. The menu beside it, `More sessions of this page`, has the others not ended, by their program's title, and
`Start another`; a finished review and a finished task have the others alone. A session whose task is finished goes on. Neither button is there while such a session is the one open.

An open session is at the right of the page, from the top bar to the window's foot, 600 px wide until its edge is dragged or moved with
the arrow keys (no less than 320 px for either side; the width is forgotten when the page is loaded again), and stays while the page scrolls and while other pages are
opened; what stood beside the page's text is then under it, and the lines about a change are at the foot of the page's own part, over no
row of the session's. Its bar has the title its program set, cut with an ellipsis when it is long and whole in a tooltip, or the program's name when it set none, on one of the pages just named, and while the titles of the pages are awaited or did not come (`Starting…` until hc lists it, `Session` when hc can no longer be asked, or for one that ended with exit 0 before it was ever listed, whose bar has `Ended` and its cross and does not say what it works on), its state, `End the session` while it has not
ended, `Open it large` (below), and a cross, `Hide the session`, or `Close the session` for one that ended, which takes it away from hc and the menu (or only hides it when hc cannot, or `pinax web` does not answer). Under them it says what the session works on: `Working on <title>`, its page's or its task's text, a link to it;
`Working on your day`; or `Working on a page that cannot be read`, for one that is gone or cannot be. Under the bar is its screen (an ended one's last
screen, as text), which takes keys and passes every byte both ways as it is, but for a paste and the keys named below; at the foot, `Same session in a
terminal: <hc> attach <address>` and `Ctrl+Shift+L leaves its screen`. One that ended with exit 0 while open keeps its last screen until it is hidden or another is opened. Under 768 px one of the page and the session shows at a time, under
a switch, `Page` and `Session`, or `Session, waiting for you`: a session opened shows, and so does a page opened after it. Hiding a session, closing the browser or `pinax web` ends none.

`Open it large` shows the session in a dialog over the page, which is dimmed around it, 40 px from the window's top and foot and 80 px from its sides, with the same bar, screen and foot. The button is then `Put it back beside the page`. It,
a click outside the dialog, and Escape while the focus is in the dialog but not on the screen, put the session back at the width it had. Either way the program goes on, told its new size, what is on the screen and half typed stays, and the focus is on the screen. The link of what it works on puts it back too, and opens that page;
the cross hides or closes it as beside the page, and hiding what is private takes the dialog away. Under 768 px there is no such button, and a window made that narrow puts a large session back. A session opened later, or after a reload, is beside the page.

While its screen has the focus the browser acts on no key it lets a page keep, as F5 or Ctrl+Shift with a letter, and the program is sent what a terminal sends for it, which for some is nothing. Left to the browser are what pastes (Ctrl+Shift+V, Shift+Insert), Ctrl+Insert, Ctrl with plus, minus or 0, every key with Cmd, and
Ctrl+W, Ctrl+T and Ctrl+N, which a browser gives no page and the Pinax app does (App, below). The app takes five, never sent as they are: Shift+Enter sends the program what Alt+Enter does (`ESC`, then a carriage return), once for each press, which the agents read as a new line; Ctrl+Shift+C copies what is selected on the screen, and does nothing when nothing is; Ctrl+Shift+L goes to the cross; and
Ctrl+Shift+H hides what is private; and Ctrl+Shift+N, which a browser keeps and the Pinax app does not, sends the program what Ctrl+N does. Escape is the program's there, in the dialog too. Once the focus leaves the screen every key is the browser's again.

`End the session` asks first, `End this session?`: `<program> stops, and what it was doing is left as it is. What it wrote in the store stays.`, with `End the session` and
`Keep it running`, which has the focus. Once agreed the program is stopped, and the session is removed from hc however it ended. Beside a page or a task that is not its own, but a finished review or a finished task, a session that has not ended has
`Work on this page`, and under 768 px, where that page is out of view, `This page is <title>` before it. It sends the program one message, one of the two that are ever typed into a session (the other is `Prepare with an agent`'s, below): `I am now on <the page's store path>: "this page" means that one from here on.`, or, of a task, `I am now on task:<its first eight>: "this task" means that one from here on. pinax task show task:<its first eight> reads it.` hc sends it once
a line half typed is sent or left alone. Then the session is on that page, or that task, alone. What was not done is said in red under the bar, until another is asked for or the page beside it is left: `The session was not ended: `, `The session was not closed: ` or `The session was
not told: `, then `hc ` and one of the four reasons below, or, but for a closing, `pinax web does not answer.`; `The session was not told: it is waiting for your answer. Answer it first.` when the program asks something; `The session was not told: it has ended, or the page
is gone.`; and `The session was told, but what it is on was not changed: hc `, with the reason. The cross of an ended one that could not be closed then hides it.

`Prepare with an agent` (D-088) is at the right of `Since you last met`, after its date, on the page of a regular meeting and of a meeting not held yet, unless sessions are off, what is private is hidden or the page is shown alone. It opens the
session of this page that `Show the session` would, or starts one as `Start a session` does, and sends it the other message, once: `Prepare me for this meeting: run pinax meet <the regular meeting's id> --prep and follow "Prepare a meeting" in .agents/rules/meetings-and-reviews.md.` It names nobody and holds nothing of the page. While it is
under way another press sends nothing. A session this run started, and that has said nothing of what it does yet, is sent it once the program says that it waits for a line, and never when it asks something, ends or has not said so in 30 seconds; any other is sent it at once, as is one that
did not say so in time and is asked again. What was not done is said in red under the bar as above, and `The session was not told: it did not say in time that it is ready. Look at it, then ask again.` for one that never said so.

Text pasted into a session's screen is sent with each line break in it (a carriage return and a line feed, or either
alone) as one carriage return, and without its other control characters (Unicode's category Cc: Escape, and U+0080 to
U+009F, among them) but the tab. When the program asked for pastes to be marked (bracketed paste, `ESC[?2004h`), it is
sent between `ESC[200~` and `ESC[201~`, so nothing in it can end the paste. A program that did not ask gets the same
text with no marks, each line break then being Enter, as in any terminal. A paste made before the screen is drawn is sent
once it is, what is typed after it following it. What is typed is sent as it is.

Without hc there is no button. The day, and every page but a finished review, has a note, last of what stands beside it, `Agent sessions are off`: `They run in a program called hc, which `,
one of these, and `Everything else works without it.`:

- `is not on this computer.`, or `is not at <program>.`, and the remedy: `Put hc on PATH, or set PINAX_HC to a hc that runs.`, or
  `Set PINAX_HC to a hc that runs, or unset it for the hc on PATH.`
- `speaks another protocol generation than 1. Set PINAX_HC to an hc of generation 1.`
- `does not answer (<why>). Try hc ls in a terminal.`
- `refused (<its reason>).`

A session that cannot start says so under its button, until another is asked for or the page is left, and the session open
before stays: `No session was started: <agent> cannot be run. Put it on PATH, or name another program as web.agent in local.toml.`; `No session was started: hc `, then one of the four above; `No session
was started: <problem>` when a configuration file cannot be read, or local.toml holds a problem anywhere but inside the
table of another store, never the default program in the place of the one named; and `No session was started: `pinax
web` does not answer, or the page is gone.` A session whose screen cannot be opened says so in its place: `This session cannot be shown: hc `, then one of the
four. When the list alone can no longer be followed, `The sessions are no longer
followed: reload the page.`, and when a live session's screen cannot, `This screen is no longer followed: open the
session again.`, or `Pinax has stopped: run pinax web again and open the address it prints.` once the run ended. `pinax web` asks hc for its list as it starts, which starts hc's server when none runs.

An open screen follows the store: a change to a file's bytes, whoever makes it and committed or not, and a commit or a change of a task, shows within a
moment, with no reload; what changes no byte of the store and is no commit (the hour) shows with the next one or
on a load. What is sent first names the pages that changed or went, none while the store is locked or being unlocked, and holds no text. On a page a block (a paragraph, a
heading, a list item, a table row, a field, the title, a milestone, a decision, the next step, what stands under or
above the title, the band, a promise, a meeting held, a row of evidence, a row of the work under the page, an entry beside the body) that differs says `Changed`, and `What it said
before` opens to the whole block as it was; a new one says `Just added`, and a new line of `History` says `New`. It is marked so against the version last seen (above), and again when it changes while the page is open; what the
screen takes from other pages and from tasks is marked only when it changes while the page is open. A page never seen has no mark, nor has one whose version cannot be read. The dates that are never news are not marked. When a page was last worked on, how many
milestones are reached and which is next, how long something is owed, how many meetings were held, in how many days the next one or a review is, and all of `Performance` are never marked, nor
is a meeting held that leaves the last three, or comes back into them, as another does, nor a promise under `Evidence` that
could not be read before, or cannot now. In the body, the fields and what stands around the title the
sentences that differ are highlighted (in a code block, the lines). A list cut short shows whole when what is marked in
it would be out of sight. One removed leaves `Removed`, and `What it said before` opens to it. The marks stay until the page is left. In a markdown file that is no page, whose version is not kept, what is new or differs says `Changed just now` and opens to what it was, and what was removed `Removed just now`. On the day a row of the sheet or of a list that was not on the screen says `New`, one that reads differently `Changed
just now`, in whichever group it now stands, and opens to nothing; one that only moved is not marked, one gone leaves no
line, there or at the foot, and `Coming up` and what is beside it are not marked. A group or a list opens past its first rows when one of the hidden is marked. On the day and in a file that is no page a mark is against the screen as it was opened or
last marked as read, and stays until `Mark as read`, which takes every mark and line of the screen, or until the screen
is left. What is out of view moves nothing in view. For it, and for a changed page the screen does not show, a line at
the foot of the window says `<path> changed.`, by the page's path (a task's title on the day), with `Show it`, which
goes to the mark or opens the page; a page gone is `<path> was removed.`. On a page such a line is of other pages alone, each with a cross, `Hide it: <path>`; of its own marks a line in the accent's colour says `Changed since you last looked: <sections>`, in the
order of the page, `its details` standing for what is around the title and beside the text of the page's own, `its introduction` for the text above the first section and `its evidence` for evidence with no heading, with `Show me`, which goes to the first mark, and a cross,
`Hide this line`, which hides the line alone until it would say something else. A change of the open page that alters nothing
shown says nothing, nor does one of a file that is no page. A store locked, or gone, replaces every screen, those Back
returns to included, with the page that says so, and an unlock shows the open one again. When the run ends, a
yellow line stays in view over the screen, which stays as it was: `Pinax has stopped`, `This is the page as it was at
<hh:mm>. It no longer updates, and nothing you change here is kept. Run pinax web again and open the address it prints.`
When the system cannot watch the store, or another program made the store after the run began, the line is `Pinax cannot follow your
store`, `This is the page as it was at <hh:mm>. It changes only when you reload it. Stop pinax web, run it again, and
open the new address it prints.`; for the first, standard error says too `pinax: the store cannot be watched (<why>): a
change shows when the page is loaded again`. The time is the browser's clock's: when the run was last heard of, or, for
a screen that changed since it was read, one read later and a store never followed, when it was read. A store not
followed gets the first line once the run ends. A load that follows the store again has no line.
What a link in the store leads to is not watched.

Each load reads the store again, as `pinax day` does at that moment. While an unlock a command would wait for is under
way (Encryption state), the screen is the locked store's, and says `Another command is unlocking it. This page opens by
itself once it is unlocked.`, with no command; the app itself is served meanwhile. It waits as a command
does, the note on standard error, and is read again, with no reload, when the unlock ends; past the bound the
locked store's screen says `Another command has not finished unlocking it. Let it finish. Then reload this page.`

**Hiding what is private.** For a shared screen, or someone beside the person (D-076). The eye in the top bar, before the gear, is the button `Privacy`, whose menu has `Hide what is private`, `People, meetings, reviews, tasks, the Inbox and sessions`; Ctrl+Shift+H does it
from anywhere, a box, a field or a session's screen too, and does it back. While it is on the eye is crossed out, the button is `Privacy, on` for a screen reader, and its menu has `Show everything`. Nothing else says that it is on. When Pinax does not hear that it is to hide, the screen is `Pinax has stopped` and the eye is open. It holds for every window at once, and until it is turned off or `pinax web` ends; after an update it stays as it was, in the run that goes on (D-108).

- Private are the pages of people, of regular meetings and their meetings, of reviews and evidence, any page under one of these at any depth, `mocs/people.md` and `mocs/meetings.md`, `log.md` and what is told from it, everything in `raw/`, any file that is no page, a page whose
  frontmatter cannot be read or whose `parent` names no one page, every task, the Inbox and the sessions.
- No answer the server gives the browser then holds a word of it. Counts count what is shown; a group, a section or an entry of the side bar with nothing left is not there, `What changed` with no news among them. No page has `History`, and what changed on it quotes no line of the log; a page seen then is seen, but its lines of the log not seen before are news again once it is off.
- A link to a private page is plain text, `someone` for a person, `a private page` for any other. The title of a person's page, and its first word alone, are `someone` wherever they stand as whole words in the same capitals, in a title, a step or a text, `Someone` where they begin a sentence; the title and the
  path of another private page are `a private page`, but a title that a shown page has too or that is a heading Pinax writes, as `Notes`. A person whose page is half written, its frontmatter not to be read, is `someone` still. A first name that is a word too, as Will, hides that word where it has a capital.
- Words in which a name was so hidden are read alone: a step has no `Step done` and no box, a topic no tick, `Notes` no box. A change of them asked for all the same is refused with `This cannot be changed now.`. What a change the gate refuses is told is `The store cannot take this as it stands. Run pinax check to read why.`, since the gate names other pages.
- No page's milestones have anything to press, and a page with none has no such section. A change of one asked for all the same is refused as one of a page that is not there.
- Turned on over a private screen, the app goes to the day. A private page opened by its address, and one that is missing, then both say `There is no page here` and `It may have been renamed or removed.`, with no path. A change asked for of a private page, a task or a capture is refused as one of a page that is not there.
- `Capture` keeps what is typed and says `Captured` alone, with no `Undo` and no way to the Inbox. Notes and the words of a capture that were not kept yet are not drawn, and are back when it is turned off; what was typed in any other box is lost. An open session is hidden and goes on; none is started or shown until it is off.
- On a meeting's page the menu has `Show only this page` too, and while it is on, over the address of a meeting, `Show this page`. The meeting is then alone in that window: no side bar, no search, no `Capture`, nothing above it, no meeting before or after it and no `Close the meeting`. Those it is with are named, there alone. `Since you last met` and `Between you` (before its day and on it) and
  `Notes` have a button, `Show`, and what they hold is asked for when it is pressed; the focus is then on the heading of that part, and stays there once it is drawn; once shown, the first two are read alone, a name in them hidden as anywhere, and `Between you` says `Nothing is open between you.` when it holds nothing. The tab says `Pinax`. Another page opened, or a reload, ends it.
- It cannot hide a name of someone with no page, a last name alone, what a person wrote about someone without naming them, a name in the path of a page that is shown, the browser's own history and suggestions, which hold the titles of pages opened before, and the address bar, which holds the path of a private page the person opens while it is on.

**Screens with no page.** A screen not there within 300 ms shows its shape, grey boxes where its title, rows and text
will be, until it is; at every width a page's icon, title and sheet are where they then come, lower only by what the shape cannot know of: the pages above it, the bar of its sections, and a title or facts that take a second line. One that cannot show its page is a title, what is so and what to do, a command only when it must
be typed:

- `There is no page here`: `Nothing in your store is at <path>. It may have been renamed or removed.`, the second sentence
  alone while what is private is hidden, and the button `Find a page`.
- `Your brain is locked`, or `What is the password of your brain?` for one just brought here: a locked store that something here opens (A locked store, below).
- `Your store is locked`, for one that nothing here opens: `Run <command> in a terminal. This page opens by itself once it is unlocked.`, the command
  the remedy's (`pinax encrypt --unlock` or `--repoint`), after `pinax hooks --install, then ` when the hooks come first.
  A page still ciphertext in an unlocked store says the same as `This page is still locked`.
- `Pinax cannot tell whether your store is locked`: `<why>. To put it right: <remedy>. Then reload this page.`, when git
  does not run or cannot say where the repository is.
- `This page cannot be read`: `<path> is not saved as UTF‑8 text. Open it in an editor and save it with
  the encoding UTF‑8. Then reload this page.`, or `This computer does not let Pinax open <path> (<why>). Check the file. Then reload
  this page.`
- An address or a tab that does not open the app, each ending `Stop pinax web, run it again, and open the new address
  it prints.`: `This address was already used`, `Each address opens Pinax once, so nobody else can reuse it.`; `This
  address does not open Pinax`, `Its key is missing.`; `This page is from an earlier run`, `The run that opened it has
  ended.` These have no top bar when nothing of the store was served.
- `Pinax has stopped`, for a page asked for once the run ended: `It does not answer. Run pinax web again and open the
  address it prints.`

`This page opens by itself` is left out when the store is not followed, but where another command unlocks it, and
`Then reload this page` once the run ended. The yellow line stands over none of the last two kinds, nor, until the
run ends, over the first start or a store another command unlocks.

**Pinax on this computer.** The gear at the right end of the top bar opens it, at `/computer`, from every page but a meeting shown alone (D-105). It is there while what is private is hidden too, and names no page of the store then. It has three boxes.

- `Pinax <version>`: the Pinax that serves the page, installed on this computer, and what is known of the newest one (D-106). Before any answer it says `Not looked yet.`, with `Look for a newer one`; with no newer one `The newest`, `Looked <today, yesterday or on a date> at <HH:MM>.` and `Look again`. A newer one gives the box its name, `Pinax <version> is out`, with `You have <version>.`, how it is had, what is new in it, how much
  else changed, under `What is new`, `All that changed`, a link to its notes on GitHub, and, in small at the end, when it looked and `Look again`. It is had, when Nix built this one (`Installed by Nix`), by a rebuild or by the command of `nix profile`, both told; when the install script put this one there, by the install line; otherwise by the site's guide, which each of them names for what is left to do. Where the install script put this one there and `sha256sum` is on the PATH, it is had by `Update` instead, and the box has neither when it looked nor `Look again` (below). Under it the switch `Look for a newer Pinax once a day, while Pinax is open` writes
  `look_for_updates`; where that file cannot be written it cannot be moved, and the file is named. A look that is asked for and gets no answer says `GitHub gave no answer. Try again later.`; the daily one says nothing. No other command and no reminder asks. While the store is locked, or there is none, neither the message nor the button is there.
- `Your agent's manual`: `Up to date`, with `Synced with Pinax <version>.`, the one `.pinax-synced` names, while `pinax health` asks for no sync. When it asks for one (`version_drift` below this Pinax's format, `manual_behind`, `news`, or a git file that is not as Pinax writes it) the box says why and has `Sync…`. For a store of a newer Pinax it says
  `Your brain was synced by a newer Pinax than the one on this computer. Bring this one up to date.`, and has no button.
- `Connected`: which agents and reminders are connected, as `Claude Code, and reminders`, by what stands as this Pinax writes it or Home Manager wrote it, the reminders of `pinax setup` only while their timer runs, or `Nothing yet.`; and what is left, by the rule of the first start (below, What connects it). `Connect…` is there while one is left to offer, and opens `Connect it to this computer`, a box with what is left, `Claude Code` and `Reminders`, both ticked. `Connect` does what is ticked, as the last screen of the first start does, and `Not now` writes nothing. What Home Manager wrote is said to be its, and is changed in its configuration; when all that is connected is, and nothing is left to offer, the box has the label `By Home Manager` in place of what is connected. What somebody else wrote, or reminders whose systemd or launchd does not answer, are
  said to be left as they are, with `pinax setup` to say why.

Where it is offered (D-108) the button of the bar is `Update to <version>`, the message of the day has `Update` beside `What is new`, and the box has `Update`, with `You have <version>. Your brain stays as it is, and Pinax starts again when it has ended.`; each does the same, and shows this page. On this page the bar has no button, since the box has it, and on no page while an update is on its way or in place. The message begins `New: `, before the new things. While it is on its way the box is `Pinax <version> is on its way`, `Leave Pinax open. It starts again by itself, and shows you this page.` It runs the
install script of that release into the folder this one is in, then has the newer one bring along what `pinax setup` wrote (`pinax setup --updated-from`), and starts Pinax again: `pinax web`, or the app. It writes nothing in the store. Then a message stands over the boxes: `You have Pinax <version> now`, with `The app, Claude Code's part and the reminders are of <version> too.`, those that were there.

- When the newer one is not put in place, all is as it was: `Pinax was not updated`, one of `GitHub gave no answer.`, `The download did not arrive whole.`, `The newer one does not start here: <why>.` and `The install script stopped: <its line>.`, then `You still have <version>, and it works as before.`, with `Try again`.
- When a part was left: `You have Pinax <version> now, but the reminders are still of <the older>`, with why, in the words of `pinax setup`, and which are of the newer one. `Try again` does the parts that were left, and no other; a timer that did not start is started. In the box `Connected` such a part counts as connected still, since the message says what is wrong with it, but for reminders whose timer is known not to run: they are offered there, with `Connect…`.
- When it is in place and Pinax was not started again: `Pinax <version> is in place. This page is still of <the older>, until Pinax starts again.`, with `Start again`.
- When Pinax is ended before it is in place, all is as it was. When it is ended while the rest is brought along, each part it had not told of counts as left.

Every other tab, and the address the ended run printed, open nothing any more (Screens with no page, above).

`Sync…` opens `Sync your brain with Pinax <version>`: each kind of change `pinax sync --dry-run` has, with its count, that the fields of a page may be put in order, and that Pinax is to be brought up to date on the other computers of the store first. It writes nothing, and `Not now` leaves all as it was. `Sync` does what `pinax sync` does: the same files, the same one
commit, sent as any change of the app is, and the tasks of before moved, when they wait on their branch. `Your brain is synced with Pinax <version>` then has what is new since the last sync, each with how to get or try it; the files to check against the new manual, with the sentence that has the agent do it; and what else the command says on stderr, or leaves to do by hand. What the command
refuses is refused, and nothing is changed: `Nothing was synced`, with why, the files when they hold changes that are not committed, and `Try again`. When what a sync had begun could not be put back it is `The sync stopped half way`. While what is private is hidden files are counted and not named, and of any other reason it says only that there is one, to be told once all is shown again. The box stays while a sync runs.

Where the settings have no mistake and nobody has said yet whether reports are wanted, a sync that was done, one with nothing to do among them, is `Your brain is synced`, and over all of that asks `One question`: `Should your agents write down what goes wrong with Pinax?`, with `A fault, a wish, or a time they went around a feature. The reports stay in this brain, and nothing is sent. You can change it later behind the gear.` `Yes, write them down` and `No` are kept as `pinax report --on` and `--off` keep them, and close the box; one that cannot be kept is `Your answer was not kept`, with why, and the box stays. Closed with neither, nothing is kept and the next sync asks again.

Under its boxes stands `What your agents write down when Pinax goes wrong, and the switch that turns it on or off, are in Reports about Pinax.`, a link to the page below.

**Reports about Pinax.** At `/reports`, the reports of the store (D-110, D-111), the newest first, as `pinax report` orders them. Of each: `Fault`, `Wish` or `Went around it`; when it was written, in the hour it was there, `Today, <HH:MM>`, `Yesterday, <HH:MM>`, `<weekday>, <HH:MM>` within the last six days, and else its date; the title the page it was about has now, left out when there is no such page any more; its text; and
`Used: <feature>.` and `Did instead: <what>.`, for what it has. `Copy` puts it on the clipboard and says `Copied`: `<kind>, <YYYY-MM-DD> <HH:MM>`, its text, `Used: <feature>` and `Did instead: <what>`, each on a line and as they were written, and never the page. `Done` takes it away in the commit `pinax report done` makes, says `The report is put away`, and has `Undo`, which writes the same file again: `Undone: it is listed again`. One that is
gone meanwhile is `This report is no longer there.` A file there that is no report is left out of the page and of the day's message, which have the others, and `Not every report can be read` says on the page which file and why, in the command's words, and `Mend such a file or delete it. No other report is touched.`

Under them the switch `Ask agents to report what went wrong with Pinax` does what `pinax report --on` and `--off` do, and has no `Undo`; what the command refuses is said under it. With no reports it stands alone. While what is private is hidden the day has no message of reports, the page has the switch alone, and nothing is put away or brought back.

**A locked store** is opened on its page, whatever the address, with nothing typed in a terminal, and is called a brain there. The page says where it is and what opens it, and offers each way there is (D-103):

- `Password`, and `Open my brain`, when the store has a password. A wrong one is said under the field: `This password does not open your brain. Nothing was changed.` It stays there, and is tried again as often as the person likes.
- `Use the key file…`, the exported git-crypt key, chosen in the browser's own window. A store that was made with a password has none, whatever opens it since. A file that is another is said to be: `This file is not the key of your brain. Nothing was changed.`
- `Use your GPG key`, when the key of one of the store's GPG recipients is here, with its name and address. gpg may ask for its password.

The first of password, GPG key and key file that the store has is the main button, and the others stand under it, as `Use the key file instead…` and `Use your GPG key instead`. The unlock is that of `pinax encrypt --unlock` (Encryption state), its lock taken, the hooks installed first. When it is refused with nothing changed, or stops midway, `Your brain could not be opened` says which, with the unlock's own words, but
no page's name while what is private is hidden: of what git says, the system's reason alone or that its filter failed, or else that `pinax encrypt --unlock` goes on from there and says it. `Your GPG key did not open it.` is said only when it was the key: that gpg opens nothing of the store with it, or what it opened is the key of another store. A prompt that was closed, or a gpg that does not run, is told as that. One asked for while another command holds the lock is refused at once: `Another command on this computer is opening it, or waits for what opens it. Let that one end, or stop it.` Once it is open the page that was asked for is there, and every other page of the run follows by itself. What was typed or chosen is in no address, no answer, no file and nothing Pinax prints.
A store with GPG recipients alone, none of whose keys is here, is one that nothing here opens, as is one whose key is there and whose filter or git is not in order. There is no top bar on this page, unless the store has sessions.

**The first start.** While there is no store, every address shows the first start: a store is made there, or one that is kept online is brought, with nothing typed in a terminal, and is called a brain, as people call it. Each screen is a title, what is asked, `Back` and one main button.
What was typed or chosen stays when a person goes back. Nothing is made before `Make my brain`. Three screens make a store, 1, 3 and 5, with 2 and 4 between them only when they cannot be left out (D-107).

1. `Welcome to Pinax`, with `Make a new brain`, and `Open a brain you have` (below).
2. `Two programs are missing on this computer`, or `One program is missing on this computer`, only when git or git-crypt is not there: which one, what it is for, and the line that installs it here, by the installer that is there (`sudo apt install`, `sudo dnf install`, `sudo pacman -S`,
   `sudo zypper install`, `sudo apk add`; on a Mac `brew install`, with how to get Homebrew when it is not there). Where none of these is there it says so. `Look again` looks for them again.
3. What opens the store, and where it is kept, on one screen whose main button is `Make my brain`:
   - `Choose the password of your brain`, where no GPG key is offered: six words from Pinax (Passwords), which `Copy` copies and `Other words` changes. `Use one of my own` has one typed twice in their place, and `Use six words from Pinax` brings the same words back. Two that differ are said to, and nothing is made. One that is easy to guess is warned of there first, and taken when `Make my brain` is pressed after.
   - `What should open your brain?`, where one is: `Your GPG key`, chosen beforehand, beside `A password`, which is as above. `Found here` has the name and address of the key; of several, each of which can be chosen, the first is. It says that a copy of the key has to be kept off this computer, or a password taken. A key is offered when it is one of GnuPG's that is neither expired, revoked nor disabled and whose part that decrypts is here, or on a card. Of several such parts it is the newest that counts, of those neither expired, revoked nor dated later than now: GnuPG locks the store to that one. A key that is not offered is refused, and nothing is made.
   - `Advanced`, shut at first, with a line that says what it holds. `Folder` has the place the run names (Terms, store), filled in; or another, from `/` or `~/`. A place that holds a file is refused and left as it is. One that is not the place filled in is written in local.toml as `store` once the store is made, and is refused before anything is made when that file cannot be written. When `--store` or PINAX_DIR names the store, no other place is taken. A place that is refused opens `Advanced`, with why beside the field. In the Pinax app the folder can be chosen in the system's own window.
     `Open it with a key file instead` puts what a key file is in the place of the words, the typed password or the GPG key, and gives them back as they were when it is not ticked any more.
4. With a key file, once the store is made, `Save a copy of your key`: the file is written where the person says (`~/pinax.key` when they say nothing else; `pinax.key` in a folder), readable by them alone, and read back. A file that is there is left as it is, but in the app, whose window asks first. A place inside the store is refused. `The copy is good` when it is the
   same and on a stick (under `/media`, `/run/media` or `/Volumes`), `The copy is good, but it is still on this computer` elsewhere, `The copy could not be saved` with why, and `The copy is not good` when what is read back is another. `Go on without a copy` asks for none.
5. `Your brain is ready`: where the store is, that its pages are on this computer alone, with the site's guide on a second machine, and, for a key file no copy was saved of, that its key is too. It has what else can be done here, each a box that is ticked (below), and `Go to your day`, which does what is ticked and opens the day, which the same run now serves at the same address.

**What connects it** is a box for the agents, `Let Claude Code use your brain`, or `Let Claude Code and Antigravity use your brain` where `~/.gemini` is there, and one for the reminders, `Remind me when something is due`. What is ticked is done as `pinax setup` does it when it is answered `y` (Session protocol): the same files and the same timer. What is not ticked is
left as it is. A box holds what `pinax setup` would ask for, a timer that was written and does not run among it: not what is as this Pinax writes it and runs, nor what Home Manager or somebody else wrote, nor reminders whose systemd or launchd does not answer. With nothing left of one of the two its box is not there, and with neither the screen says nothing of them. When `--store` or PINAX_DIR names a store that is not the one the reminders are of (Session protocol), the box names that one, and says there are none for this one. When a part fails the screen stays, told once for each box: `Claude Code could not be connected`, or
`The reminders could not be started`, with what was done, what to do, and under it the why of `pinax setup`'s `left out: <why>`, that part alone to tick, `Try again`, and `Go on without it` (`them`). What was done stays done. What the boxes ask is refused while there is no store or it is locked, and nothing is written.

**Who the commits are by** is asked of nobody. When git has no name or no address for a store that is made or brought here, what is missing is written in the store's own git settings (`git config --local`), before its first commit or its hooks: as `user.name` the name of the person's account, or its login where it has none, and as `user.email` the login at `localhost` (`Robin Vale`, `robin@localhost`). The last screen then says once which name and address the history
carries, and that whoever can reach a copy online can read them. What git has is never changed, and nothing is said of it. Where this computer has no login for who runs Pinax, nothing is made or brought, and it says how git is given a name. `pinax init` and `pinax clone` write neither (D-107).

What is made is what `pinax init` makes (Init), with `--password`, `--gpg-key` or `--no-gpg`, and with its first commit made. A step that fails is told on the screen, and what was made is removed. The words are in the one answer to who asked for them. Neither they nor a password is in an address, in what Pinax prints, in a file or in
another answer.

`Open a brain you have` brings a store as `pinax clone` does (Init), after the same look for the programs that are missing:

1. `What is the address of your brain?`: `Address`, git's as `pinax clone` takes it, and `Keep it in`, a place as `Folder` above. `Bring it here` fetches it.
2. `Your brain is on its way to <place>. It can take some minutes.`, with `Stop`. A page loaded again finds it on its way. git and ssh ask nobody a question (GIT_TERMINAL_PROMPT=0 and an empty GIT_ASKPASS, beside GIT_SSH_COMMAND, `ssh -oBatchMode=yes` unless set); a credential helper of the person's own may. `Stop`, or the end of the run, ends the fetch with every program it started, by force after five seconds, and nothing of it is left, nor the folders made for it.
3. `Your brain could not be brought here`, over the address, with git's own words, what may be wrong and the site's guide on signing in to a private address. Nothing is left on this computer, local.toml is as it was, and what was typed stays. `Try again` fetches it once more.
4. Once it is here its hooks are installed, a place that is not the one filled in is written in local.toml, and the store is served at the same address: locked, as above. What opens it is asked for at once.
5. `Your brain is open`, once it is: where it is, and what connects it, as on the last screen above. `Go to your day` does what is ticked and opens the day.

None is made while one is on its way. A store another program makes or brings meanwhile is shown once the page is loaded again. A change of a page asked for while there is no store is refused with `There is no store here. Pinax looked for it at <store>. Run pinax init to make one, or pinax clone <url> to bring one here.`

Each of these is exit 1: `pinax: port <n> is taken: give another with --port, or none for a free one` (PortTaken);
`pinax: port <n> cannot be served at (<why>)`; `pinax: no port can be served at (<why>)`; `pinax: the system gives no
random value: <why>`; `pinax: serving stopped (<why>)`. What the server's addresses answer is not published: both sides
are the one binary (D-043).

### App
The Pinax app is a window around `pinax web`, optional (D-089). It starts the Pinax it was installed with: `pinax setup` puts it in a home (Session protocol), and the Home Manager module in its own (below). Which store that opens is what a bare `pinax` says of it (Terms, store). An app that a menu starts has not a terminal's variables, `PATH` among
them, so at each start it asks the person's shell for them, started as a terminal starts it (`$SHELL -l -i -c`), and gives Pinax those; a shell that has not said them within ten seconds, or ends without, is passed over, and Pinax gets the app's own. The address is never shown. Started while it is open, it brings its window to the front and starts nothing. Closing the window interrupts `pinax web` as Ctrl+C
does, and the app ends when that has ended; sessions go on. Started again meanwhile, it opens a window with `Pinax is starting`, and then the store. Closed while the shell is still asked, it ends that at once. When the page holds words not saved, closing or reloading asks first: `Not kept yet`, `What you wrote is not kept yet.`, `Keep the page open` or `Leave it`. When Pinax
stopped under such a page it asks the same, saying `Pinax has stopped, and what you wrote is not kept yet. Keep the page open to copy it, then load the page again to start Pinax.`

The window is never empty and never closes by itself. Until `pinax web` says its address it has `Pinax is starting`. When it cannot show the store it has one of these, and the button `Start it again`:

- `Pinax was not found`, `The app looked for it at <path>. Install Pinax again, then start it here.`
- `Pinax did not start`, when it ended before it said its address.
- `Pinax has stopped`, when it ended while the window was open.

Under the last two stands `This is what it said:` with what Pinax wrote on stderr, its last 4,000 characters, or `It did not say why.`

On the first start (Web, above) the page may ask for two windows of the system: `Choose a folder for your brain`, and `Save a copy of your key`. It is given the path the person chose there, or nothing. On a locked store's page `Use the key file…` opens the window for a file that any browser has, and the page is given what the file holds, never its path (D-103). It reaches nothing else of the computer (D-102), but that after an update the page asks the app to start again: it ends as when its window is closed, words not saved asked about first, and starts itself with `--updated`, by which it opens `Pinax on this computer`, and with `--hidden` when what is private is hidden, by which it starts `pinax web` so (D-108).
On a Mac `pinax web` is started with `/opt/homebrew/bin` and `/usr/local/bin` first on its `PATH`, unless they are on it.

It shows the pages of that address and no other. A link to another place opens in the person's browser or mail program when it is `http`, `https` or `mailto`, and nothing else opens. A page
is in the engine's sandbox, and every permission it asks for is refused but the clipboard's; nothing is downloaded, and the engine asks no other computer for anything. Where the system lets it make no sandbox, no
window opens. After it is closed it has one file, `window.json` in the folder `pinax-app` of the person's settings (`$XDG_CONFIG_HOME`, else `~/.config`; `~/Library/Application Support` on a Mac), with the size and the
place of the window.

Its keys: Ctrl+W closes the window, Ctrl+R loads the page again, and Ctrl with plus, minus and 0 make it larger, smaller and as it was. While a session's screen has the focus these but the last three are the program's, with Ctrl+T and Ctrl+N
(Web, above). On a Mac Cmd does all this in place of Ctrl, a session having the focus or not, and undoes, cuts, copies, pastes, selects all and quits as in any app.

### Health
`pinax health [--stale DAYS] [--no-fetch] [--json] [--class store|workload] [--hook | --notify]` (no command class, as
day) computes the briefing day computes, from the same reads, after a fetch from `origin` (`git fetch --quiet origin
<branch>`, the branch HEAD is on, bounded by PINAX_FETCH_TIMEOUT seconds, a whole number, or, when unset, local.toml's `fetch_timeout`; 4 with neither, or when the variable is not one; its
git sees GIT_SSH_COMMAND, `ssh -oBatchMode=yes` unless set) unless `--no-fetch`; a fetch that fails or runs out of time
leaves the state the last fetch left. Day never fetches. `--stale DAYS` (a whole number) stands in for every page's
quiet threshold (source `flag`), the quiet token's detail then `<n> gone quiet ><DAYS>d`. `--class` keeps the tokens of
that class alone (another name: usage error, exit 2); `--hook` and `--notify` go alone (exit 2). The activity clock is
read within `activity.budget_seconds`, except under `--notify`. Exit 1 when a token is raised (of the class asked), else
0; 2 on a usage or an internal error. The store tokens, in the token table's order, beside the workload's: encryption (a
plain store: `store is not encrypted (plain)`; an unlocked one's findings joined by `; `, each remedy once, joined by `;
`: an attribute source G5 refuses, its G5 message, remedy `remove the source (pinax check names it)`; `<file> is not the
fixed bytes pinax writes` for .gitattributes and .gitignore, `run `pinax sync``; `<n> working file(s) still ciphertext:
<first 3, joined by `, `>`, `run `pinax encrypt --unlock``) · version_drift `store unstamped|v<N> < cli v24 — run pinax
sync` (never for a plain store) · manual_behind `the store's manual is not this Pinax's — run pinax sync` (a file of the manual
differs from this Pinax's or is missing, or one under `.agents/rules/` is not of it) or, in its place, pinax_behind `the store was
synced by a newer Pinax — bring this machine up to date` (see Sync; neither for a plain store, nor beside version_drift) · news `<n> new in Pinax — run pinax sync`, `<n>` the notes a sync would tell (never for a
plain store, nor beside version_drift, manual_behind or pinax_behind) · hooks `commit gate not installed — run pinax hooks --install` (a repository whose
hooks git would not run) · config `pinax.toml|local.toml invalid (<n> error(s)) — run pinax config --check` (pinax.toml
when it has any), or `<why> — run pinax check` when a file cannot be read at all · unverified `<n> never verified` (live
work with no `verified`, `verify.grace_days` old or of no `created`) · inbox `inbox <n> pending (oldest <n>d|age
unknown)` (once the oldest capture, dated by its name `<date>-<HHMM>-e-<8 hex>.md`, is 3 days old, or none has such a
name) · log_quiet `last log entry <n>d ago` (past 7 days, the newest `- <date> ` line of log.md) · log_size `log.md <n>
lines — run pinax rotate-log` (when rotate-log has work) · undigested `<n> heavy raw file(s) undigested (see pinax
review)` (raw files of 16 KiB or more no digest compiles, past 7 days by the date their name opens with, or undated) ·
digest_drift `<n> digest source(s) changed — run pinax check` · unreadable `<n> unreadable page(s): <first 3>` · links
`<n> broken link(s) — run pinax links` · now_rot `now.md needs trimming (see pinax review)` (more than 60 lines said,
HTML comments and blank lines aside), `now.md is <n>d behind the log (see pinax review)` (its `updated` more than 14
days before the newest log entry), or `now.md needs trimming and is <n>d stale (see pinax review)` · behind `<n>
commit(s) behind remote — git -C <store> pull --rebase before writing`, its remedy the fix · ahead `<n> unpushed
commit(s)`, remedy `push: git -C <store> push` (`<store>` the store's path, links resolved, quoted for a shell; both
counted against `origin/<branch>` in one `git rev-list --left-right --count`), a task's among them · tasks `tasks unavailable: <file>:
<why>` (unless both task tags are set empty) · tasks_unmatched `<n> open task(s) carry no person tag: <first 3 summaries>` · clock
`activity clock degraded (<why>)`. The remote source: off with no repository or no `origin`, no branch or no
`origin/<branch>` (`fetched_at`, `behind`, `ahead` null); else `behind` and `ahead`, and `fetched_at` the fetch head's
modification time as local ISO seconds with its offset, the fetch head found through git (`git rev-parse --git-path
FETCH_HEAD`, right in a store that is a linked worktree too), state ok when it has one, else stale. Text: each store
token's line (its detail, then ` — <remedy>` unless the detail has ` — `), then one `Workload: <each workload token's
line, joined by ` · `> — run pinax day`; nothing when there is no token. `--hook` (the session hook): `store: <the
store, links resolved>` first unless it is the default store, then that text, then `Pinax owner's instructions: <store
as named>/PERSONAL.md — read before writing to the store` when PERSONAL.md says something its template does not: neither
blank, nor the template untouched, nor the one an adopted store keeps (not with `--class`, nor in a locked store).
`--notify`: each token's detail, the workload's first, one per line, as `notify.repeat` sends them (a locked store's as
`change`): `always` every token each run; `change` only when the set of tokens (their ids) differs from the one the
ledger remembers, each token not in it marked `new:`, exit 0 and nothing printed otherwise; either way the set is
remembered, under `always` at best (a ledger it cannot use is passed over), under `change` a ledger it cannot use is
`pinax health: internal error: <the ledger's error>`, exit 2, nothing printed. `--json`, pinax.health/2: `{schema, date,
ok, tokens, issues, sources, hook}`, `ok` true with no token, `tokens` as day's, `issues` each `{key, detail}`,
`sources` day's, `hook` the hook's text without the store line. A locked store reads nothing from the store: `store`
`{path, version: null, cli_version: 24}`, `config` `{ok: null, errors: []}`, tasks skipped (`store locked`), the clock
off (`store locked`, `kind` null), encryption locked (`<detail> — <remedy>`), the remote off; the tokens hooks (when
missing) and locked (`store is locked (git-crypt): pages are ciphertext here — run <the crypt message's command>`, or, when the program the store's filter names is gone, `git-crypt is not at <its path>, where the store looks for it — run <the same>`); the
summary's line `store locked — pinax encrypt --unlock` (or `--repoint` when that is the remedy, or how to get a git that runs when none does). No store (the directory
missing or empty): day's `store` null, `config` `{ok: true, errors: []}`, every source off (`no store`), nothing else,
its line and text `no pinax store`; health prints nothing and exits 0, its `--json` `{schema, date, ok: true, tokens:
[], issues: [], sources, hook: ""}`. `pinax notify --claim|--status|--show` (one, alone: usage error, exit 2; no command class)
reads the store's schedule from the configuration in force (`notify.enabled`, `notify.days`, `notify.at`,
`notify.repeat`; the built-in values where a file is invalid or cannot be read) and the notify ledger, keyed by the
store's real path. A slot is each day in `notify.days` at `notify.at`, in local wall-clock time; `--claim` is due when
the latest slot not after now is later than the one last claimed (on a store's first claim, when it is today's), so a
missed slot fires once and a slot a DST change skips fires at the first reading after it; it claims a due slot
(`claimed_slot`, `claimed_at`), and records the latest slot on a store's first claim even when it is not due. Exit 0 due
and claimed, 3 not due or notifications disabled, 1 an error (`pinax notify: <the ledger's error>`, on stderr).
`--status` prints `store:         <store>`, `notifications: enabled|disabled`, `schedule:      <days, space-separated>
at <HH:MM> (local time), repeat <always|change>`, `config:        <the first problem> — see `pinax config --check``
(when there is one), `last claimed:  <slot|never>[ (claimed <claimed_at>)]`, then when enabled `due now:       yes|no`
and `next slot:     <slot>`, then `state file:    <the ledger's path>`; exit 0, or 1 on the ledger's error.
`--show [-- COMMAND…]` is what the reminders' timer runs: it claims the slot as `--claim` does and, when one was due, shows
one message: the lines `pinax health --notify` prints then; `pinax health failed — run: pinax health` when that is an internal error (said on
stderr too); or `pinax notify failed — run: pinax notify --status` when the claim, or what comes before it (the clock, the store or an unlock), failed, the error on stderr;
or, when git is looked for on PATH and is not there, and the store is a repository, `the reminders do not find git — in a terminal that finds it, run: pinax setup` alone, at each slot whatever `notify.repeat` says. Of the other programs none is looked for on PATH: git-crypt is run where the store's filter names it, and gpg never.
It is a notification of the desktop of the application `pinax`, titled `pinax`; with a command after `--` (usage error, exit 2, but with `--show`),
that command is run in its place with the message as its last argument. Exit 0 when the message was shown, no slot was due or there was nothing to say; 1
when it could not be shown: `pinax notify: <why>` on stderr, the desktop's being `the desktop shows no notification (<why>)`.

### Review
`pinax review [--stale N] [--log N] [--json]` (a page reader) computes the briefing day and health compute, the activity
clock read with no time budget, and never writes or fetches. A pinax.toml or local.toml that cannot be read stops it
(`pinax: <why>`, exit 1); each problem of an invalid one is `warning: <problem> — that file is ignored (see `pinax
config --check`)` on stderr, and the defaults apply. Text: `pinax — <date>`; `▶ Focus  <pointer>` (index.md's `**▶
Current focus:**` line); `Goals (<n>)` (live quarter goals: `<ref> <status>`, then ` · `<attention>``, ` · ↑ <parent>`,
` · due <d>`, ` · quiet <n>d`, ` · milestones <done>/<total>`, `  ⚠ ORPHANED`, `  ⚠ STALLED`, its `→ <next>`, then each
live child `<ref> <status> quiet <n>d`); `Horizon (<n>)` (`<ref> <status> · <horizon> · due <d> (<n>d) · milestones
<done>/<total> · next milestone <date> — <text>`); `Focus`, `Working`, `Tracking` (live work by attention; each `<ref>
<status> quiet <n>d · due <d> · <progress>`, then `    → <next>`); `Blocked` and `Overdue` (`(none)` when empty; an
overdue task or milestone as day's item line); the degraded clock's notice (`activity clock degraded (<why>): quiet is
judged on `created` only — <remedy>`); `Gone quiet[ > <N>d] (<n>)`; `Never verified (<n>)` (the first 8, `, … <n>
more`); `Oversized > <N> characters (<n>)` (`<ref> <n> characters`, the longest first: the
pages past the setting `pages.max_characters`, 1 to 1000000, 12000 by default, by the characters under the frontmatter less the generated blocks and the
HTML comments, one shown in a fenced block of code being text; left out are a page with `kept_long: true` and what `pinax find` lists among `Records`, but a history);
`History not linked (<n>)` (`<ref> ↑ <parent>`: each history (below) its parent does not link to, in its body or a field, as `links` reads links); `Unreadable`; `Undigested raw ≥ 16 KiB (<n>) — pinax new resource <slug> --digest-of
<file> --parent <page>` (`<path> (<kib> KiB)`); `Digest source changed (<n>) — raw/ is immutable; see pinax check`; the
`now` page's block (`now.md — <n> lines of content[, <n>d behind the newest log entry]`, then `   ⚠ likely holds content
`pinax review` now generates; …` and `   ⚠ the work moved on without it — …`); `Log (last <n>)` (log.md's first `--log`
entries, default 5); `tasks <state>[: <detail>]` unless ok or off; `tasks (<n> open)` (`task:<id>  +<tags> <summary>`, oldest first, the
first 10, `… <n> more`); `Inbox: <n> pending — process with /pinax`. The page column is the longest reference, at
most 34. `--json` (uncontracted, in this order): `date`, `focus_pointer`, `goals` (page JSON with
`quiet_days`, `milestones` `{done, total}` or null, `orphaned`, `stalled`, `children` each with `quiet_days`), `horizon`
(with `horizon`, `days_until`, `milestones`, `next_milestone` `{date, text}`), `focus`, `working`, `tracking`,
`blocked`, `unverified`, `overdue` (the page's keys, null for a task, then `type`, `id`, `date`, `days_until`, a
milestone's or task's own `title` and `summary`, a task's `task`), `quiet` (with `quiet_days`), `clock` `{state,
detail}`, `oversized` (with `characters`), `history_not_linked` (with `parent`, its reference), `unreadable`, `undigested` `[{path, kib, age_days}]`, `digest_drift`,
`tasks_open`, `tasks` `{state, detail}`, `inbox_pending`.
A **history** is the page that holds what is over of another, its parent: its file is named `<parent>-history`, or
`<parent>-history-<year>` (four digits), and its `parent` names that page (D-084). A page so named with another parent, or none, is none.

`pinax review --since N` (N 0 to 36500 days) is the weekly cut from today less N: `Window <start> → <today>`, `Started
(<n>)    <refs>`, `Finished (<n>)   <refs>`, `Touched (<n>)    <refs>` (the pages whose `started`, `finished` or
`updated` is on or after the start; `(none)`), `Log entries  <n>`, then `Live but untouched in window (<n>)` and each
such page. `--json`: `{window_start, window_end, started, finished, touched, untouched_live, log_entries}`.

### Capture
`pinax capture TEXT [--text T] [--title SLUG] [--about P] [--item ITEM]` (a writer) writes one file under
raw/, the text given once, as the argument or as `--text` (`-` reads it from stdin). An inbox capture is
`raw/inbox/<YYYY-MM-DD>-<HHMM>-<id>.md`: `---`, `captured: YYYY-MM-DD HH:MM` (the clock's minute), `about: "[[<P>]]"`
(the page `--about` names, by its stem, or by its path without `.md` when another markdown file shares the stem; with no
`--about`, the page of the project of the task an `--item` of `task:<id, or a prefix of 8 hex digits or more>` names, when the task read finds
that open task, its `project` is set and exactly one page with frontmatter carries that name, by its stem or its path;
else no `about`), `item: <ITEM>` (quoted as frontmatter quotes a value), `---`, then the text
with its line breaks made `\n` and the whitespace around it dropped, and a newline; the id is `e-` and the first eight
hex digits of the SHA-1 of the file's whole content. It prints `<path> ← entry <id> (<n> pending)`, n counting the `.md`
files directly in raw/inbox/. With `--title SLUG` it writes `raw/<today>-<SLUG>.md` instead: the text as given, ending
with a newline, behind `---\nabout: "[[<P>]]"\n---\n` when `--about` is given, and prints `wrote <path> (<n> bytes)`.
Nothing is overwritten (raw/ is immutable). An empty `--about` is none, as is an empty argument beside `--text` and an
empty `--item` beside `--title` (an empty `--item` on an inbox capture is refused as any other value outside its
grammar). Refused, in this order, as `pinax: <message>` on stderr, exit 1, nothing written: `give the
text once: as the argument or as --text` (BadValue), `nothing to capture: give the text (or '-' to read stdin)` and
`nothing to capture (empty input)` (MissingArgument), `--title needs a file name` (MissingArgument), `--item goes
with an inbox capture, not a named raw file`, `'<SLUG>' is not a file name: letters, digits, dots, dashes and
underscores` (a slug is `[A-Za-z0-9][A-Za-z0-9._-]*`), `--item '<ITEM>' is not a valid value` (one line of 1 to 300
characters, not starting or ending with whitespace) (BadValue each), `--about`'s page refusals (`no page matching '<P>'`, NotFound; `ambiguous ref …`, Ambiguous), and
`<path> already exists: the same capture in the same minute (raw captures are immutable)` or `<path> already exists (raw
captures are immutable)` (PageExists).

`pinax report` (D-110) keeps what agents write down of Pinax (The reports of a store). `pinax report fault|wish|around TEXT [--used FEATURE] [--instead WHAT] [--page P]` (a writer) writes one, commits it alone and sends it as any commit of Pinax's is, and prints `reported <id>: <text>`; TEXT, FEATURE and WHAT may begin with a dash. Refused, exit 1, nothing written:
`reports are off: a person turns them on with pinax report --on` (ContextOff) unless `reports.wanted` is true, `pinax.toml: <problem>` (BadValue) when that file has one, which sets nothing, `a report's text is one line, and not empty`, `--used is one line, and not empty`, `--instead is one line, and not empty` (BadValue each), and `--page`'s page refusals. `pinax report done ID` (a writer) takes one away in a commit of the same message and prints
`done <id>`, wanted or not; `no report <id>` (NotFound), exit 1. `pinax report` (a page reader) lists them, wanted or not, the newest first by the moment and then by id: `<id>  <date> <HH:MM>  <kind>  <text>`, the hour the one it was where it was written, and under it, for what it has, `  used: <feature>`, `  instead: <what>` and `  page: [[<page>]]`; `no reports`
when there is none. A file there that is no report is `pinax: reports/<id>.toml: <why>` (BadValue), exit 1, and `done` takes it away. `--json` is pinax.reports/1: the head, `wanted` (`reports.wanted`, null when nobody set it or `pinax.toml` has a mistake) and `reports`, each `{id, at, kind, text, used, instead, page}`, `at` with its offset, `page` as the file has it, each of the last three null when it was not given.
`pinax report --on` and `--off` (writers; one of them, and with nothing else) set `reports.wanted` in `pinax.toml`, every other byte as it was, in a commit of that file alone, `store: 1 file`, checked as any commit is, what else is changed or staged left as it was, and print `reports are on` or `reports are off`; `reports are on already` or `reports are off already`, with
nothing written, when the file says so. A file with no such table gets one at its end, and a store with no `pinax.toml` one that holds it alone. One with a problem is `pinax: pinax.toml: <problem>`, its first (BadValue), exit 1, nothing written.

`pinax log MSG` (a writer) puts the entry `- <today> — MSG` (the clock's date) into log.md above its first line starting
with `- `, newest first; a log.md with no such line gets it after its text less the trailing blank lines and one blank
line, and a store with no log.md gets `# Log\n\nAppend-only activity log. Newest first.\n\n<entry>\n`. It prints the
entry. With no message, or an empty one: `pinax: log needs a message (or --for <page> to read a page's entries)`
(MissingArgument), exit 1. `pinax log --for P` (a page reader; an empty `--for` is none) prints, newest first (the lines
sorted in reverse), each once, the lines starting with `- ` of log.md that hold `[[<P's stem>]]` or `[[<P's path without
.md>]]` and those of the yearly archives (the `.md` files directly in log-archive/ that no
rule ignores) that hold either; `(no log entries for <stem>)` when there is none; P is resolved as a page reference
(`no page matching 'P'`, NotFound; `ambiguous ref …`, Ambiguous); a log file that cannot be read adds nothing. `pinax
rotate-log [--threshold LINES] [--keep N] [--force]` (a writer; 400, 150) prints `no log.md` when there is none, and
`log.md is <n> lines (<= <threshold>) — nothing to rotate` when it is within the threshold and not forced. Otherwise
log.md is read as its head (before the first line `- YYYY-MM-DD…`), its entries (that line and the blank or indented
lines after it) and its tail (from the first other line, kept in log.md); the newest N entries stay, fewer while they
run past the threshold, never fewer than 20 (or all, when there are fewer); `log.md has only <n> entries — nothing to
rotate` when all stay. The rest move, verbatim, to `log-archive/<YYYY>.md` by their year, above the archive's entries
and below its head (a new archive: `# Log archive <YYYY>\n\nRotated out of log.md by `pinax rotate-log`. Newest
first.\n\n`), each file written ending in one newline, the archives then log.md. It prints `rotated <n> entries →
<archives, by year, comma-separated>; log.md now <lines> lines (<kept> entries)` and `commit with: pinax commit -m
'pinax rotate-log: <n> entries' log.md <archives>`, and commits nothing. A log file that is still ciphertext or cannot
be read stops it before any write: `pinax: <path> is still ciphertext — run `pinax encrypt --unlock`` (StoreLocked) or `pinax: <path>: cannot be read (<why>)` (BadValue), exit 1; `log MSG` refuses a log.md that
cannot be read the same way.

Nobody has to run `rotate-log`: a commit that adds an entry (`pinax commit --log`, or a change in the web app) and leaves log.md past
400 lines moves the older entries in that same commit, by the same rules (400, 150), and prints nothing of it. It moves none, and is
made all the same, while log.md or an archive it would write holds what is not committed, or such an archive cannot be read: the
next such commit that finds nothing of the kind does. A commit of log.md by its path moves none, nor does an `Undo` or the commit of
`pinax sync`, and they leave the archives as they are (D-097).

### Check
`pinax check [paths] [--strict]` (no command class: it judges the store's state itself) on the working tree. G1 first: a
locked or plain store gives `error: <its refusal message>` and `pinax check: 1 error(s)`, exit 1, and nothing else is
read; an unlocked store, or a directory that is no git repository, is judged. Then, in order: the configuration's
findings (pinax.toml's problems as errors; local.toml's and the cleared names as warnings; a file that cannot be read,
an error), and, in an unlocked store, `pinax.toml: untracked|ignored by .gitignore — commit it (pinax commit
pinax.toml), or other machines keep the defaults` (a warning) for a pinax.toml not in the index; then each page: the
paths named (from the working directory; one missing, outside the store or outside a bucket passed over), or every page
of the store. A page directly in a required bucket must have frontmatter (`<path>: missing YAML frontmatter block`); one
in `resources/` or nested deeper is judged only when it has some. A page's findings: a registry field off its shape
(`'<field>' is allowed only on <shapes or kinds> pages`) or with a bad value (`<field> <why>`), `series without 'with' —
…`, `perf-review without 'due' — …`, a near-miss key (an error: `key '<k>' looks like the field '<f>' — did you mean
'<f>'? …`; its hyphen form, or a registry name whose likeness, twice the matched characters over both lengths, is at
least 0.8), an unknown key (a warning naming `[schema] extra_fields in pinax.toml`), a frontmatter line nothing could
read (a warning, `<path>:<line>: frontmatter line not understood: <the line, quoted> (…)`), `missing required field
'<f>'` (title, kind, status, created, updated), `kind|status|attention '<v>' not in [<names>]`, `<date field> '<v>' is
not an ISO YYYY-MM-DD date`, `<tags|links|repos> must be a list`, `'progress' on a tracker-linked page — …`, and the
warnings `status done but no 'finished' date`, `status active but no 'started' date` (goals, initiatives, projects),
`live goal with no 'due' — …`, `live goal with no 'parent' — …`, a digest's pin (`digest without 'source' — …`, `digest
source <s> is not a raw/ markdown file`, `digest without a valid 'sha256' of its source` as errors; `<raw> changed since
it was digested — …` a warning), `<digest|event> with no 'parent' — …`, `summary is <n> chars (>200) — …`, `updated <u>
precedes created <c>`. After a page's own findings (and its deferred ones, below), its state readings, each a warning on
its line: `<path>:<line>: state reading [<rule>] — <why>: <evidence, quoted>. The tracker holds the standings; this page
holds the design. Cite the id without the status, move it under `## Tracker`, or mark a genuine citation with <!--
state-ok -->`, the rules in this order: `key-near-status` (an issue key `[A-Z]{2,5}-<n>` within 60 characters of a
capitalised tracker status, either order), `pr-ledger` (` #<n>` within 40 of a PR state), `issue-tally`, `ratio`,
`project-status`; the body alone is read, with its verbatim spans and generated regions blanked, and not the sections
`## Decisions`, `Drift`, `Tracker`, `Execution log` and `Wins` (a heading's name before ` — `, ` – `, ` - ` or `(`, any
case), nor a line holding `~~` or `<!-- state-ok -->`. Then, on a goal, initiative, project or area page with
frontmatter, a checkbox line under `## Milestones` (to the next `#` or `##` heading) that starts like a date but is not
`- [ ] YYYY-MM-DD — <text>`: `<path>:<line>: milestone line not understood: <line without its code, quoted> — a dated milestone reads `-
[ ] YYYY-MM-DD — <text>`: a real date, an em dash, then the text (or drop the date)` (a warning). A page that cannot be
read is an error: `<path>: still ciphertext — run `pinax encrypt --unlock`` or `<path>: cannot be read (<why>)`. With no
path named, the store's pass follows: G7, `<path>: unresolved conflict markers` (an error) for each markdown file of the
store (git's files, hidden directories and `tmp/` out) with a line, anywhere, starting `<<<<<<< ` or `>>>>>>> ` (lines
split on `\n` alone), and, in an unlocked store, G5's errors (below); then the link lint's errors and warnings (as
`pinax links` words them), each loop of `parent` once, from its member with the smallest path, in path order (`<path>:
parent cycle: <a> → <b> → <a> — break it with `pinax unset <page> parent``, each page as a link names it), each live
goal under a goal that does not reach further (`<path>: horizon nesting — goal [[<child>]] (<horizon>) sits under goal
[[<parent>]] (<horizon>), and a parent goal must reach further than its child: `pinax set <parent> horizon <next longer
than the child's>` or re-parent the child`, or `re-parent the child` alone under a year goal), errors both, `<path>:
'<with|subject>' names [[<target>]], which is not a person page (tag person)`, and PERSONAL.md (`missing — …` and `<n>
bytes (> 8192) — …` warnings; `has YAML frontmatter — …` and `cannot be read: <why>` errors), then the inbox: each `.md`
file directly in raw/inbox/, by path, that is not a well-formed capture, each finding a warning `<path>: <why>`, in this
order: `not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md` or `the id in its name is not the hash of its content (<id>)`, `no
frontmatter: a capture opens with `---` and `captured: …``, `unknown key `<k>` (a capture holds captured, about, item)`,
`` `<key>` must be one non-empty value``, `` `captured` is missing or not `YYYY-MM-DD HH:MM` `` (a real date, then the
time's four digits) or `its name's date and time are not its `captured` stamp`, `no text`, then `` `about` <value> names
no single page`` (resolved as a reference field is); a file that cannot be read as text is passed over. Then, while
meetings are on (`contexts.meetings` not `off`), N1 on every sensitive page away from its neutral path (its whole path,
never its stem alone: a series or a report directly under its bucket by a neutral stem, a meeting page at
`resources/<id>/<date>-<id>.md`), by path: `<path>: a sensitive page needs a neutral ID — `pinax mv <stem> --neutral``,
for a meeting page of a series with a neutral id `<path>: a sensitive page needs a neutral ID — a meeting page of
[[<id>]] sits at resources/<id>/<YYYY-MM-DD>-<id>.md: `pinax mv <stem> --neutral` moves it there`, of a readable series
`<path>: a sensitive page needs a neutral ID — `pinax mv <series stem> --neutral` renames its series and every meeting
page`. The carry rule (while meetings are on): a meeting page that lacks a topic still open after its series' meetings
held before it (the carried line, ticked or struck, counts), `<path>: missing open topic(s) from earlier meetings of
[[<series stem>]]: ↩ <id> — <text>; … — `pinax meet <series stem> --date <date>` restores them; strike a topic
(~~text~~) to drop it on purpose`, a warning in `check`; in the gate an error for a staged page dated after the latest
other held meeting of its series, a warning for an older one. Evidence (while meetings are on), after N1: `two evidence
pages for the same subject: <paths, sorted> — keep one and move the lines of the other into it` (no subject and `me`
being the same one), then each line under an evidence page's `## Evidence` (as the lints read it: none in a comment, a
code span or a generated region) not of the evidence form, `<path>:<line>: evidence line is not `- YYYY-MM-DD — <what
happened, impact>[ — [[page]]][ (from [[person]])]`: <line stripped, quoted>`, errors both. While the store's stamp is
not the CLI's format, a `kind` or tracked-`progress` error is a warning, `<finding>  [deferred until the store is
synced]`, after its page's warnings. Output, on stderr: each warning as `warning: …`, then each error as `error: …`,
then one note at most: when the store's stamp is not the CLI's format, `note: store is <vN|unstamped>, CLI expects v24 —
<remedy>`, the remedy `rebuild this machine` for a store newer than the CLI and ``run `pinax sync` `` otherwise; else, when
health's manual_behind or pinax_behind holds, `note: <its detail>` (never
an error, never counted by `--strict`, absent when a locked or plain store stops the check), then `pinax check: <n>
error(s)` when it fails; nothing when it passes. `--strict` counts the warnings as errors. Exit 0 or 1 (the Gate's
verdict).

`pinax check --staged [--strict]`, the commit gate, judges what the commit records: the index git commits (in a
hook of another program on the store, the one its GIT_INDEX_FILE names, wherever it is, kept when the directory pinax
runs in is in the store's repository; another repository's is never the store's). `pinax commit`, the app and `pinax
sync` judge by the same rules what they are about to commit, once. G1 first, as above; then, under the fixed clock, `pinax: test clock set: refusing to
commit (PINAX_NOW set; unset it — only a test store opts in, with `git config pinax.fixedClockCommits true`)`
(FixedClockCommit, exit 1) unless the store opts in. Then, in an unlocked store, what cannot be stored, every
finding an error, each entry in path order: G2, `<path>: not a regular file (symlinks and submodules are not stored)`;
G3, for each encrypted entry whose blob is not HEAD's, `<path>: does not decrypt (tampered, or written by a locked
checkout)`, `<path>: encrypted twice — run `pinax encrypt --unlock`, then add it again`, `<path>: empty — an encrypted
empty file looks changed to git forever (and breaks `git merge`): give it a line (`pinax normalize` fills an empty
`.gitkeep`)`, which an unencrypted file of up to 22 bytes put in the index by hand gets too, since git-crypt writes it out empty; a read they need that fails is an error of its own (`cannot read the index: …`, `cannot read HEAD: …`).
Whether an entry is encrypted is not looked at here (P1, before a push), nor are the fixed files, nor G5, which `pinax
check`, `pinax encrypt --status` and `--deep` give, every finding an error: `<path>: an attribute file besides the root
.gitattributes (in the index|in the working tree) — it can switch encryption off; remove it` (a `.gitattributes`
compared case-folded, other than the root's and git-crypt's; the working tree's are found by a walk of it,
ignored ones included, another repository inside it left out), `<info/attributes, absolute>: info/attributes holds an attribute line — it can switch encryption
off; empty it (comments only)`, `attr.tree is set (<value>) — it makes git read attributes from another tree; unset it
(git config --unset attr.tree)`, `GIT_ATTR_SOURCE is set — it makes git read attributes from another tree; unset it`
(the variable, set and not empty), and `cannot list the index|the working tree to look for attribute sources: …`,
`cannot locate info/attributes: …`, `cannot tell whether attr.tree is set: …`. When G2 or G3 finds any, those
errors and `pinax check: <n> error(s)` are all that is said (exit 1): the rules below would read ciphertext. Then, in
order: the configuration's findings from the pinax.toml the index holds (none it does not hold, and no tracking
warning); `store v<N> is newer than this CLI (v24): rebuild before committing` when the highest stamp of HEAD, the index
and the working tree is newer than the CLI; `.pinax-version: the commit would drop the store's stamp (HEAD has v<N>):
restore it (git -C <store> restore --staged --worktree .pinax-version)` when HEAD has a stamp and the index none it can
read; then each page the commit adds, copies or modifies (a page it moves whole, which git pairs as a rename whatever
`diff.renames` says, is none of these and is not judged; one it renames and edits is judged at its new path, every line
added), read from the index and decrypted: its findings as above, but an unknown key and a frontmatter line nothing
could read are errors on a line the commit adds (warnings elsewhere), its state readings are errors on the lines it adds
(and not read elsewhere), and a near-miss milestone is an error on a line it adds and a warning elsewhere, a line that only got a milestone's code being none it adds; then G7,
`<path>: unresolved conflict markers` for each markdown file the commit writes with a marker on a line it adds; then
`<path>: raw/ is immutable — captured inputs are never edited. Restore it (git -C <store> restore --staged --worktree
<path>) and record the correction on the page that compiles it` for each raw/ file it modifies, but a `.gitkeep` HEAD
holds empty that the commit fills with the `.gitkeep` text (it keeps a folder and holds nothing captured, and sync fills
it); then, when no path is named, the store's pass over the index (links resolving against the files it holds, parent
cycles, horizon nesting, `with`/`subject`, PERSONAL.md), ending with the inbox findings on each capture the commit adds,
read from the index: a malformed capture is an error there (`<path>: <why>`, as the working tree words its warning), but one
whose path the last commit that touched it removed, with that same content: it comes back as the history held it (D-063), and `<path>: what the history held of it last cannot be read (<why>)` is an error beside
the others when git does not say; an
`about` naming no single page a warning. The added lines are those the index's text of a page inserts or replaces
against HEAD's, both decrypted, line by line (every line of a page HEAD lacks): no diff runs, so a textconv that fails
changes no verdict, while a `diff.git-crypt.textconv` that is not an absolute, executable program given the verb `diff`
(a missing program among them) still makes the store Locked, which G1 refuses before any read. A read of the staged tree
that fails is one error, `cannot read the staged tree: <why>` (`<path>: does not decrypt (…)`), never an empty answer.
The note is the index's: its stamp's, its manual's and its `.pinax-synced`'s. `<store>` is the store's path, quoted for a POSIX shell. While meetings are on,
the store's pass ends with N1 on each page the commit touches (each path the index holds as HEAD does not: a new path, a
file moved whole, another object or another type), worded as on the working tree, then, when there is a HEAD (an empty
one too; none before the first commit), N2: `<sensitive paths> and <person paths> are staged in one commit — commit them
separately: together they tie the neutral ID to the person (after a `pinax mv`, commit in the order it printed)`, one
error, each list sorted and `, `-joined, pairing each sensitive page the commit touches with each person page it changes
(deletions included) that the page names in `with` or `subject` (a meeting page, the people its series names). Then
evidence: two evidence pages for one subject when the commit touches either, worded as on the working tree; when there
is a HEAD, prepend-only, judged from it: each evidence page HEAD holds with lines at a path the commit modifies or
removes has a successor, the page at the same path, else the one evidence page the commit adds for the same subject (a
page renamed is one; a page renamed with its `subject` changed in the same commit is refused as deleted: committed
evidence never moves to another subject), whose last lines must be those lines, unchanged; when the subject's other
pages already existed (two merged), each committed line must be in one of them, `<path>: evidence is prepend-only — <n>
committed line(s) are in none of <paths>: move every line, unchanged`; none, `<path>: an evidence page with committed
lines is deleted (or is no longer a page) — evidence is prepend-only: restore it (`git restore --staged --worktree
<path>`), or move its lines into the subject's other evidence page`; a successor without the `evidence` tag, `<path>:
the `evidence` tag is dropped from a page with committed evidence lines — evidence is prepend-only: put the tag back`;
on each evidence page the commit touches, its committed lines not its last ones, `<path>: evidence is prepend-only — an
existing line[ (from <HEAD path>)] was edited, removed or moved; new lines go on top (`pinax evidence "…"`)`, and each
line it adds not of the evidence form, worded as on the working tree (a committed one is never judged again); a HEAD
that cannot give those pages, `<paths>: cannot read the committed version, so evidence cannot be checked as
prepend-only: <why>`. All errors. The carry rule on the staged meeting pages, as `check` gives it, an error for one
dated after the latest other held meeting of its series.

`pinax check --commit-msg F`, G6 alone, before anything else and in every state: the message in F (from the working
directory, read as UTF-8 with bad bytes replaced), its trailing blank lines dropped and nothing else (comment lines
kept), must be a generated message (the message language, an adopted history's forms included); otherwise `error: commit
messages are generated: run `pinax commit` without -m; the narrative goes in --log`, exit 1, and nothing else (`error:
cannot read the commit message (<why>)` for a file that cannot be read). Silent and exit 0 when it is.

`pinax check --pre-push REMOTE URL`, P1, before anything else: git's pre-push lines on stdin (`<local ref> <local id>
<remote ref> <remote id>`, read whole), each refusal a line on stderr starting `pinax-gate:`, exit 1 when there is one,
silent and exit 0 otherwise. A locked store gives `pinax-gate: store is locked (git-crypt): nothing is pushed from a
locked checkout`, a plain one or one that is no repository `pinax-gate: this store is not encrypted: nothing is pushed
from it`, and no line is judged. A line of other than four words is passed over; a deletion (local id all zeros) sends
nothing; a remote ref outside `refs/heads/` gives `pinax-gate: <remote ref>: only branches are pushed`. Otherwise the
range is `<local id> --not [<remote id>, when not zeros and the repository holds it] --remotes=<REMOTE>`: each blob it
brings must be a released form of a fixed file, an OpenPGP key file under
`.git-crypt/keys/default/0/`, for `.git-crypt/password.age` a whole age file locked with a passphrase and nothing after it (Passwords), or ciphertext that decrypts to text, else `pinax-gate: <commit> <path>: not a released
form of this fixed file|not ciphertext|not a key locked with a password|does not decrypt|encrypted twice|empty`, the commit the oldest of the range to
add the blob (one `git log --reverse --raw` over the range; the local id when git cannot say); then each commit whose
message is not generated, `pinax-gate: <commit>: commit message is not generated`. A range that cannot be read is
`pinax-gate: <remote ref>: cannot check what would be pushed: <why>`. URL is not read.

### Workspaces
A folder's workspace is its identity, the same on every machine and in every worktree: a git repository's remote,
normalised (origin first, then the others by name, the first that is no local path: `git@host:x/y.git`,
`https://host/x/y`, `ssh://user@host:22/x/y.git` are `host/x/y`, the host in lower case), else `git:<the first 12 hex
digits of its smallest root commit>`, else the folder's path from the home (`~`, `~/<path>`; outside the home, the
absolute path), every path with its links resolved. A bare repository whose worktrees are inside it is known by its git
directory. A claim is a page's `repos:` entry (a trailing `/` dropped); `<identity>//<subfolder>` claims a subfolder of
a repository, and the most specific claim wins. A page done, archived or under `archive/` claims nothing. workspaces.md
keeps the two other answers in its sections `## Ignored` (`` - `<identity>` — <date> ``) and `## Snoozed` (`` -
`<identity>` — until <date> ``), each sorted, `_(none)_` when empty, kept last; the CLI rewrites them in place and keeps
the rest of the file; a store without the file reads as its scaffold. Every one of `where`, `track`, `ignore` and
`snooze` but `where --hook` (its store lines alone, exit 0) is refused with ContextOff, exit 1, when workspaces are
switched off: `pinax: workspaces are switched off (contexts.workspaces = off): set it to on to use where, track, ignore
and snooze`, or `(contexts.workspaces = auto, and the store has no workspaces.md)` in its place.

`pinax where [--dir D] [--json] [--all]` (a page reader) on the folder D names (from the working directory, `~`
expanded; the working directory when none): nothing and exit 0 with no store, or a folder that is not there. The store
itself or a folder inside it: `inside the pinax store itself (<store, links resolved>)`, `--json` `{"state": "store",
"dir"}`. Otherwise `workspace  <identity>[  (subfolder <sub>)]`, then `tracked    by <page> (<status>) via '<claim>'`
(the first live page, in the store's order, claiming the most specific candidate), `ignored    via '<claim>'
(workspaces.md)`, `snoozed    until <date> via '<claim>'` (a valid date not before today), or `undecided  — pinax track
<page> | pinax ignore | pinax snooze` and `likely     <pages, joined by , >` when there are any. The likely pages (at
most 5, best first, then by link): the repository's name (a root-commit identity's folder name), 3 characters or more,
as a word in any case in a page's slug or title counts 10, in a `links` entry (or the identity in one) 5, each in its
body 1 (at most 4), 2 to count; a finished page, a MOC and a person, org, event, digest or series are never suggested.
`--json`: `dir`, `workspace`, `sub`, `kind` (`git` or `path`), `root`, `state`, then `claim`, `page`, `status`, `next`,
`others` (tracked), `claim` (ignored), `claim`, `until` (snoozed), or `candidates`, `areas` (undecided: the live areas).
`--all`: `tracked   <claim>  → <pages>` for every claim, then `ignored   <identity>[  (since <date>)]`, then
`snoozed   <identity>  until <date>`.

`pinax where --hook [--session S]` (no command class: it never unlocks) prints, one per line: `store: <store, links
resolved>` unless it is the default store; `this session was started in the web app from <page, quoted> — "this page"
means that one` when the page is a store path with no control character, line or paragraph separator (U+2028,
U+2029) or character of Unicode's format category (Cf) but the joiner U+200D (anything else in it is passed over in
silence): the page is the one the session is on now, `pinax.page` of the hc terminal `HC_TERMINAL_ID` names, none on the day, which hc is asked for only when `PINAX_PAGE` or `PINAX_TASK` is set, empty or not; for a session on a task, by `pinax.task`, the line is
`this session was started in the web app from the task task:<its first eight> <its text, quoted> — "this task" means that one: `pinax task show task:<its first eight>` reads it whole`, without the text when the task cannot be read, and nothing when what is named is no permanent id; what
`PINAX_TASK`, else `PINAX_PAGE`, holds when hc does not say within five seconds, or has no such session of this store; `this folder is the pinax store <other>, but pinax works in <store>: start
with PINAX_DIR=<other, quoted for a POSIX shell>` when D is inside another store (the nearest folder at or above it
holding `.pinax-version`); in a locked store, the hooks line when they are missing
and the locked line (as health's), and nothing else; in a plain store, `store is not encrypted (plain) — pinax encrypt --status`; then for a tracked
workspace `pinax: this workspace (<claim>) is tracked by [[<page>]] (<status>[; next: <next>]). At natural checkpoints —
…`, for an undecided one `pinax: this workspace (<identity>) is not tracked yet. Once, at the first natural pause …
(likely pages: <[[page]], …, or none found>; areas: <[[area]], …, or none>; or a new project) … (asks again in 30 days)
…`, both ending with the filing sentence naming `<store>/.agents/rules/file-a-session.md`; for a tracked one, when a
live initiative or project is below that page through `parent`, at any depth, `Live projects here:` and a line for each, the
latest `updated` first, then by path: `- [[<page>]] <title> — next: <next>`, else ` — <summary>`, else the title alone,
cut with `…` to at most 240 characters; past thirty, `… and <n> more: `pinax q --under <page>``; and, with S, `\nSession
reference, for filing this session later: <S>`; nothing for the store itself or an ignored or snoozed workspace. Exit 0,
a read that fails included (the lines before it stand).

`pinax track P [--dir D] [--subdir]` (a writer) adds D's identity (with `--subdir`, `<identity>//<sub>`, refused outside
a repository's subfolder: `pinax: --subdir needs to be run from a subfolder of a git repo`, BadValue) to P's `repos:`
and stamps `updated`: `<path>: repos += <claim>`, or `<path>: already claims <claim>` (nothing written). Refused: `not a
directory: <D as given>` (BadValue), `<path> has no frontmatter` (NoFrontmatter), `<path> is <status> — a finished page
claims nothing` (BadValue), `'<claim>' is already claimed by <page> — one page per workspace; claim a subfolder with
--subdir, or move the claim` (BadValue), and `refusing to write invalid page:` with each error (InvalidPage), a claim
that is no identity among them. A claim written drops the identity from workspaces.md. `pinax ignore [--dir D]
[--subdir]` records `ignored` since today (`workspaces.md: ignoring <claim>`), refused for a tracked identity
(`'<claim>' is tracked by <page> — remove it from that page's `repos:` first`, BadValue); `pinax snooze [--dir D]
[--subdir] [--days N]` records `snoozed` until today + N (30 by default; `workspaces.md: <claim> snoozed until <date>`;
N below 1: `--days must be at least 1`, BadValue). Each answer replaces the other.

In `check`, while workspaces are on: each judged page's `repos:` entry that is no identity, `<path>: repos entry
'<entry>' is an absolute path, which only means something on one machine — use ~/…` or `<path>: repos entry '<entry>' is
not a workspace identity — use host/owner/repo, git:<root-commit>, or ~/path (`pinax track` writes the right form)` (an
identity: `~` or `~/<path>`, `git:<7–40 hex>[//<sub>]`, or `<host with a dot>/<path>`), after the Gate's own findings;
and on the store's pass, after the inbox, `repos: '<claim>' is claimed by <pages> — one live page per workspace (an area
can claim a repo several projects share; a project can claim a subfolder with //path)`, errors both. Under `--staged`,
the pages the commit writes and, on the store's pass, the claims the index holds.

### Tools
Each program Pinax runs is found as: its variable (PINAX_GIT, PINAX_GITCRYPT, PINAX_GPG, PINAX_HC, PINAX_HERDR for `herdr-app`, PINAX_SYSTEMCTL, PINAX_LAUNCHCTL, PINAX_CURL, which `pinax setup` runs, to fetch the app's Electron, and `pinax web`, to ask which Pinax is the newest and to fetch its install script, which `sh` runs, both from PATH like the `sha256sum` it checks with; empty
means unset) > the path the build baked in (`PINAX_BAKED_GIT`, `PINAX_BAKED_GITCRYPT`,
`PINAX_BAKED_GPG`, `PINAX_BAKED_CURL`, read at compile time, as `PINAX_SOURCE_DATE` is, when the source was last changed, `<YYYY-MM-DD>T<HH:MM:SS>Z`, which
the Nix package and a release are given, and which `scripts/dev` sets to `2026-01-01T00:00:00Z`, so every build of its own has that one; none in any other build; the Nix package compiles in its git,
git-crypt, gpg and curl, each as nixpkgs has it; never hc nor herdr's, which must be the person's own, that their terminals and their window reach, nor systemd's or launchd's, which are the system's) > PATH. git, git-crypt or gpg looked for on PATH and not there is missing, and what
needs it is refused, exit 1, by `pinax: <program> is not on this machine: install the package <package>`, the package being
`git`, `git-crypt` or `gnupg`, as the system's package manager names it; `check` gives it as its error. One a variable names or
the build baked in keeps the words of the command that ran it. git runs on the store as `git --literal-pathspecs --no-replace-objects -C <store>` (the
objects as the repository holds them, as a push sends them: a replace ref can hide a plaintext commit or blob from the
gate), without the variables `git rev-parse --local-env-vars` lists (GIT_DIR, GIT_WORK_TREE, GIT_INDEX_FILE…), so a
caller's repository never moves the store; the index a hook on the store is given (GIT_INDEX_FILE) is kept for the gate's staged reads when the directory pinax runs in is in the
store's own repository. GIT_ATTR_SOURCE is read only to refuse it (G5).
The store's files are listed by Pinax itself, with no program: every file under the store that is not ignored, by its
`.gitignore` files, the repository's `info/exclude` and the person's global ones, `.git`, a repository inside it and every
link, wherever it leads, left out (D-082). A page git tracks though a rule names it is not listed. A folder with no `.git` is
walked whole. git is asked what changed, and to store: what it answered is kept while its own files, its settings and
the store's files stand as they stood (D-067).

The task read opens the files of the open tasks, and `pinax perf` and an ID those of the finished ones too (The tasks of a store). Its state: off when this machine's local.toml sets `tasks.enabled = false` (none is read); unavailable
when a file cannot be read, its detail `<file>: <why> — <the command that puts it back>`, never "no tasks"; skipped when a command is told not to read it (`day --no-tasks`); ok otherwise, a store that never had a task among them.

### Contracts
pinax.day/3, pinax.health/2, pinax.links/1, pinax.series/2, pinax.prep/4, pinax.meetings/1, pinax.evidence/1,
pinax.perf/2, pinax.reviews/2, pinax.tasks/1, pinax.task/1, pinax.reports/1, pinax.find/2, pinax.milestones/2. A contract's shape is its JSON schema, which `pinax-schemas` prints from the types, and
what its keys hold is said with the command that prints it. The other --json outputs (q, links lint, review, where,
encrypt --status, config, activity) are uncontracted: their command's entry says their shape. Every --json output is
indented by two spaces, a space after each colon, and every character past ASCII is escaped as `\uXXXX`, a surrogate
pair past U+FFFF.
Each document starts with its head: `schema` (`pinax.<view>/<major>`), `date` (today), `generated_at` (local time to the
second with its UTC offset, `YYYY-MM-DDTHH:MM:SS±HH:MM`), `store` (the StoreHead: `path`, absolute with its links
resolved; `version`, the stamp's number or null; `cli_version` 24; `state` unlocked, locked, plain or off; `interrupted`
false; `remedy`). A store that is not there (no directory, or an empty one) is `off`, remedy “no pinax store at <path>:
`pinax init` or `pinax clone <url>`”; a locked one has version null and its state's remedy; a plain one its refusal
message (`this store is not encrypted: …`); an unlocked one, or a directory that is no git repository yet, remedy null.
Every key is always present; a store that cannot be read (off, locked) gives the document with nothing in it.
pinax.series/2: the head, then `series`: each series' entry (its PageRef, then `status`, `with` (the PageRefs of the
people it is with), `one_to_one` (its `with` names one, a page there or not), `cadence`, `cadence_label` (`every <cadence>`), `last`, `next`, `days_until`,
`next_label` (`today`, `in <n>d`, `<n>d ago`), `overdue`, `planned` (the PageRef of its planned meeting on its next
date, or null), `open_topics` (a count), `owe` and `owed` (the open tasks of its task tags carrying `tasks.owed_tag`,
and `tasks.waiting_tag` but not the owed tag; 0 unless the tasks were read), `tasks_state` (ok, unavailable, off or
skipped)), sorted: archived last, then by next meeting (none last), then path; [] when the store cannot be
read. pinax.prep/4: the head, then `series` (the entry, its `owe` and `owed` counting the promises below alone, not a task that is left out of a preparation), `since` (null when no meeting was held, else `{date, pages, done}`: `pages` of `{path, stem, title, kind, status, news}`, each of `news` `{is: new}`,
`{is: now, status}`, `{is: reached, milestone}`, `{is: decided, date, decision}` or `{is: next, next}`; `done` of `{id, by: me|them, summary, people, date}`), `topics` (`{id, origin, text, carried}` each still open),
`promises` (`{state, detail, owe, owed}`, each task `{id, summary, tags, project, priority, since, due, people, of_this_meeting}`,
`since` and `due` dates, `people` sorted stems, `of_this_meeting` false for those the text only counts), `last_decisions` (`{date, path, lines}` of the latest held meeting,
else null), `notes`; a store it cannot read has `series`, `since` and `last_decisions` null, every list empty, and
promises `off`. pinax.meetings/1: the head, then `series` (a PageRef, else null) and `meetings` (`{date, status:
held|planned, path, stem}`, newest first; [] when the store cannot be read).
pinax.links/1: the head, then `to` (a PageRef: `path`, `stem`, `title` (the frontmatter's, else the stem), `sensitive`
(whether it is a sensitive page, the neutral id's entry above)) and `from` (the PageRefs of the pages linking to it,
sorted by path); `to` null and `from` [] when the store cannot be read.
pinax.milestones/2: the head, then `page` (the PageRef of the page asked for, null when none was) and `milestones` (in the text's order, `{page, code, date, text, reached}`: `page` the PageRef of its own page, `code` with its `^`, null when it has none, `date` null when it has none, `reached` whether it is ticked); `page` null and
`milestones` [] when the store cannot be read.
pinax.find/2: the head, then `words` (what was asked, its words joined by a space), `changed` (the PageRef of the page `--changed` names, else
null), `current` and `records` (each a list, in the text's order, of `{page, status, updated, why: found|linked|parent, passages, next, check}`: `page` a PageRef,
`status`, `updated` and `next` as the page writes them or null, `passages` of `{line, text}`, `check` a list of texts, `next` null and `check` [] unless the page is active
or blocked; `records` [] with `--changed`), `sources` (a list of `{path, passages}`; [] with `--changed`) and `left_out` (a count). A store that cannot be read has `changed` null, the three lists [] and `left_out` 0.
Each contract's JSON schema is derived from its type (Views' `contract`) and printed by the `pinax-schemas` binary as
one object keyed by contract id; `scripts/dev` writes it to `target/pinax-schemas.json` and names it in PINAX_SCHEMAS,
which the black-box tests validate every document against. The goldens are under tests/fixtures/golden/. The Nix
package installs them as files (`share/pinax/schemas/<id>.v<N>.json`) and not the `pinax-schemas` binary.

### Hook protocol
Two hooks in the store's hooks directory (`.git/hooks`, or in a linked worktree the common git directory's). pre-commit:
`#!/bin/sh\n# pinax-hook pre-commit v2\nprintf '%s\\n' '<words>' >&2\nexit 1\n`, the words `pinax: a commit is made with
`pinax commit <paths>`, never with `git commit``: it refuses a commit made by hand and starts no `pinax`. pre-push:
`#!/bin/sh\n# pinax-hook pre-push v2\nexec {pinax} hook pre-push "$@"\n`, `{pinax}` this binary's path (current_exe)
quoted for a POSIX shell. `pinax hooks --install` writes each whose file differs (another program's included), mode 0755,
removes a `commit-msg` and a `post-commit` an older Pinax wrote (a `# pinax-hook ` line in the first three; another
program's stays), pins the store's own `core.hooksPath` to the directory (`pinax: could not pin
core.hooksPath:\n<git's reason>`), prints `installed pre-commit, pre-push in <directory>`, then checks. `pinax hooks
[--check]` repairs nothing (`--install --check` installs, then checks): `hooks: installed`, exit 0; or `pinax hooks:
commit gate not installed — `pinax hooks --install`:` then each problem indented two spaces, on stderr, exit 1: `<name>:
missing`, `<name>: not executable`, `<name>: unreadable`, `<name>: no `# pinax-hook <name> v2` marker` (in its first
three lines), `pre-commit: not the hook pinax writes`, `pre-push: no `exec … hook pre-push` line`, `pre-push: <word> does
not exist` (each word the exec line runs before `hook`), `<name>: an older pinax wrote it, and no such hook is run any
more`, `git cannot say where it runs hooks from: <why>`, `git runs hooks from <dir>, not <hooks dir> — core.hooksPath is
set elsewhere (`pinax hooks --install` pins it for this store)` (both with their links resolved). A directory that is no
repository: `pinax: <store> is not a git repository`, exit 1. The hooks check is the crypt state's (a locked store's
remedy) and `pinax commit`'s. `pinax hook pre-push [args]` runs on the repository it runs in: its store is the working
directory when that holds `.git`, else the top level `git rev-parse --show-toplevel` names from it, whatever --store or
PINAX_DIR say (the store they name when git finds none; no variable is set); another name, `pinax: unknown hook '<name>'
(hooks: pre-push)`, exit 1. It is P1 over the pushed range for the remote named (`origin` when none), the one look at
whether what is stored is encrypted, whoever pushes. A page or a key in the clear among it (P1's `not ciphertext` and `not a key locked with a password`) adds
`pinax-gate: nothing was sent: from <commit> on, this computer alone keeps it, readable` and `pinax-gate: put the
encryption right (`pinax encrypt --status` says what is wrong), take the commits back with `git -C <store> reset
<commit>~1`, then make them again with `pinax commit <paths>`` (`update-ref -d HEAD` for `reset …` when `<commit>`, the
first that holds one, is the store's first), and, when a key in the clear is among it, `pinax-gate: .git-crypt/password.age is no locked key: once they are taken back, lock it with `pinax encrypt --password`, or delete that file, before you make them again`. What is sent of another branch than the one checked out, whatever name it is sent to, names no command that would move this one: ``pinax-gate: these commits of <local ref> were for <remote ref>, and the branch checked out here is `<branch>`: send that one alone, with `git -C <store> push origin <branch>` ``, or `no branch is checked out here`; `pinax check --pre-push` gives P1's lines alone.
What follows a commit of Pinax's (`pinax commit`, a change of a task, a change in the app, `pinax sync`), by Pinax itself and never in a hook,
never fails the commit and never forces. Unless PINAX_HOOK_PUSH=defer, it pushes the branch HEAD is on (none detached, nor
without `origin`) with `git push --quiet origin <branch>`; its git runs see GIT_SSH_COMMAND (`ssh -oBatchMode=yes` unless
set). On stderr (`pinax web`'s own for a change in the app, never on a screen): a push the pre-push gate refuses, its `pinax-gate:` lines then `pinax: not
pushed — the pre-push check refused it (above); fix what it names, then push` (never rebased); another rejection with
uncommitted changes, `pinax: not pushed — the remote moved, and the store has other uncommitted changes (another
session?). The next commit made with a clean tree pushes it; `pinax health` shows it as unpushed meanwhile.`; with a clean
tree, `git pull --rebase --quiet origin <branch>`, then `pinax: remote had moved — rebased local commit(s) on top and
pushed.`, or `pinax: rebased on the remote, but the push failed — push again later (never force).`; a rebase that stops,
`git rebase --abort`, then `pinax: not pushed — <conflicted paths, `, `-joined> changed here and on the remote, and git
cannot merge encrypted files.\nThe rebase was taken back (`git rebase --abort`), and your commit is kept here: say which
pages, and leave it to a person.`, or with none conflicted `pinax: not pushed — could not rebase on the remote
(unreachable?); the commit is kept, and the next commit pushes it (never force).`; each of these but the conflict followed
by what git said, each line indented two spaces. A change of the tasks (`pinax task`, `pinax mv`, one in the app and its `Undo`) is
sent in the same way. It needs no gate installed to be made, and is not sent while there is none: `pinax: not pushed — commit gate not installed: run `pinax hooks --install``. A command that changed no task sends nothing. A commit, but one of tasks alone, then warms the activity cache per `hooks.warm`:
`detach` (the default) starts `pinax --store <store> activity --warm` in a process group of its own and returns,
`inline` warms it before returning, `off` does nothing.
Session protocol. An agent is connected by one folder in the person's home (D-078), its files named here from it:
`~/.claude/skills/pinax/` for Claude Code (`.claude-plugin/plugin.json`, `hooks/hooks.json` with a SessionStart entry of
matcher `startup|resume|clear`, never `compact`, `SKILL.md` and `templates/`) and `~/.gemini/config/plugins/pinax/` for
Antigravity (`plugin.json`, `hooks.json` with `pinax-health`'s SessionStart, timeout 15, `skills/pinax/SKILL.md` and
`skills/pinax/templates/`). The manifest, `plugin.json`, has the name `pinax`, Pinax's version, `installedBy`, the mark
of who wrote the folder (`pinax setup` or `Home Manager`), and `files`, the other files `pinax setup` wrote, by their paths in the
folder (`[]` from Home Manager, which keeps its own list). The hook runs `<pinax> session-start <agent>`, `<pinax>` the
full path of the Pinax that wrote it, quoted for a POSIX shell.
`pinax setup [--remove] [--yes] [--app] [--no-reminders] [--updated-from <version>]` (no command class; it reads no store) writes Claude Code's folder, and Antigravity's where
`~/.gemini` is there, or with `--remove` takes away each file it wrote there and the folders that leaves empty. A file the manifest lists and this Pinax no longer has
goes too, when the folder is brought up to date or taken away; one it does not list is never touched. Each
line names an agent and its folder, `<agent>: <folder> — <what>`. First what needs nothing: `nothing to change` for a folder that
holds what this Pinax writes, and on stderr, after `pinax: `, `left as it is: <why>` for one it did not write (anything
there but an empty folder, with no manifest of its mark: `Home Manager wrote it`, `pinax setup did not write it`, or why the
manifest cannot be read), which it never changes; without `--remove`, and but for Home Manager's, `. To have pinax setup write it, take it
away first` follows. With nothing left to do it ends there, asking nothing (`--remove` says
`nothing of pinax setup's is there`, once, when that holds for the reminders and the app too, which it does not when a file of `setup`'s is there and kept, since systemd or launchd does not answer or the one beside it is another's). Else it says each folder it would write, bring up to date (its own, of other
files than this Pinax's) or take away, asks `Write this? [y/N] ` or `Take this away? [y/N] `, and takes `y` or `yes` in any case alone
for a yes: anything else is `nothing was written` (`nothing was taken away`), exit 0, or 1 when a folder was left as it is. With no terminal on stdin it says that on stderr, naming
what would do it, `--yes` with the other options given, exit 2. `--yes` does not ask. Then `written`, `brought up to date`, `taken away`, or `taken away, but for what
pinax setup did not write` when a file of another's keeps the folder; on stderr `left out: <why>` for one that could
not be. Exit 0 when all that was agreed to is in place, 1 when anything was left as it is or left out.
`--updated-from <version>`, with none of the other options (exit 2), brings what `setup` wrote up to date after an update from that version, and nothing else (D-108): `nothing to change` or `brought up to date` for each agent, the reminders and the app that are `setup`'s, in the lines below; it asks nothing, adds nothing, starts no timer that did not run, and passes over what is another's without a word. With nothing of `setup`'s
there it says `nothing of pinax setup's is there`. Exit 0, or 1 when something was `left out`. The page of `pinax web` runs it, and tells what it did.
The web app offers the agents and the reminders as well, on the first start and from `Pinax on this computer`, and writes the same (Web).
The reminders are the second thing `pinax setup` offers, with a question of their own, asked once the first is answered and done (`Start the reminders? [y/N] ` or `Take the reminders away? [y/N] `; a no is
`the reminders were not started`, `the reminders were not taken away`); `--yes` takes both, and with no terminal both are said and neither done. `--no-reminders` is the no to it given beforehand: nothing is asked, written, started or taken away, whoever wrote what is there, and stdout says ``reminders: left as they are: `--no-reminders` ``. Their lines
are `reminders: <each file, joined by ` and `> — <what>`. On Linux the files are `~/.config/systemd/user/pinax-health.timer` (`OnCalendar=*:0/15`, `Persistent=true`, wanted by `timers.target`)
and `pinax-health.service`, which runs `<pinax> notify --show`; on a Mac `~/Library/LaunchAgents/pinax-health.plist`, of that label, at minutes 0, 15, 30 and 45. The name, the description and the
minutes are `skills/reminders.json`'s, which Home Manager reads too. Who wrote each is `X-InstalledBy` in a unit's `[Unit]` and `InstalledBy` in the list, with the manifest's two marks. `setup` writes them and starts
the timer (`systemctl --user`, or `launchctl` in the person's `gui` domain): `written, and the timer started`, `brought up to date, and the timer started again`, or `the timer started` when its files are right and it does not
run, each followed by `: every 15 minutes it looks whether a reminder of the store in <store> is due`, `<store>` being `~/pinax` or the one local.toml names: it runs with no `--store` and none of a shell's PINAX_DIR, so a store that only these name has no reminders of it; `--remove` stops it, then takes the files away: `taken away, and the timer stopped`. A timer has not a terminal's PATH either (D-095), so its files hold where git, git-crypt and gpg are, when the terminal `setup` runs in finds one of them on PATH, or by its variable when that names a program of its own name, in a folder
the system's timer does not look in (Linux: `/usr/local/sbin`, `/usr/local/bin`, `/usr/sbin`, `/usr/bin`, `/sbin`, `/bin`; a Mac: `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`): a PATH of those folders, a variable's first and then in the terminal's order, and the system's after them, as `Environment=` of the service or `EnvironmentVariables` of the list.
When all are where it looks, or the build has them, there is none. Run from a terminal that finds them elsewhere, `setup` brings the timer up to date. Nothing is asked when it runs as this Pinax writes it (`nothing to change`). A file
of that name with no mark of `setup`'s is named and `left as it is`, as a folder is, and then none of them is written, stopped or taken away. When
systemd or launchd does not answer, nothing is written nor taken away: `left out: your systemd does not answer (<why>)` (`your launchd …`); one that answers and does not do it is `left out: the timer did not start (<why>)` (`did not stop`).
The Pinax app (App, above) is the third, on Linux (x86-64, ARM64) and on a Mac with Apple silicon, asked last (D-094): `Add the Pinax app to your menu? It downloads about <n> MB. [y/N] `, where a no is `the app was not added` and is asked again the next time. Where Nix installed this Pinax, or a folder or a timer above is Home Manager's, `setup` neither offers it nor
looks at it; `--remove` and `pinax uninstall` take away one that `setup` wrote there all the same. With `--yes`, or no terminal, it is not added, asks for no `--yes` and makes no exit 2, and one line on stdout says how it is: ``app: not added. `--app` adds the Pinax app to your menu, and `pinax setup`, in a terminal, asks whether to: it downloads about <n> MB``. `--app` is the yes to its question given beforehand, with `--yes` or at a terminal, to add it or to bring it up to date (with neither, it does it when nothing else is to be asked; else what all of it would write is said and nothing is done, exit 2); where Nix or Home Manager has the app in hand it adds nothing, and stderr says ``app: not added: with Nix, Home Manager adds it, by `programs.pinax.app.enable = true` in its configuration. `pinax web` shows the same screens in a browser``, and on a system with no app `app: not added: there is no Pinax app for this system`, exit 1 with the rest done. `--app` or `--no-reminders` with `--remove` is a usage error. One that is there is brought up to date like the rest, by `--yes` too:
`Bring the Pinax app up to date? [y/N] `, followed by the size when it fetches (`the app was not brought up to date`). `--remove` asks `Take the app away? [y/N] ` (`the app was not taken away`). Its lines are `app: <each path, joined by ` and `> — <what>`, with the words of the folders above.
On Linux it is `pinax-app/` in `$XDG_DATA_HOME`, else `~/.local/share`, which is Electron as its makers release it, and `applications/pinax.desktop` beside it, whose `X-InstalledBy` is `setup`'s mark; on a Mac `~/Applications/Pinax.app`. In its resources (`resources/`, on a Mac `Contents/Resources/`) are the app's files, in `app/`, and `installed.json`, with `installedBy`, the mark, and
`electron`, the version of the Electron it is made of. One with no such mark is another's: named, and `left as it is`. Electron is fetched by curl, by this command alone, from `https://github.com/electron/electron/releases`, at the version and with the SHA-256 this Pinax was built with; it is put together beside its place, as `pinax-app.part` (`Pinax.app.part`), which goes whatever came of it, and takes its
place when it is whole. Before it fetches it says `app: fetching Electron from its makers' release, about <n> MB. It can take some minutes`. So a fetch that fails leaves what was there: `left out: Electron could not be fetched (<why>)`, or `left out: what <address> gave is not the Electron this Pinax was built with: its SHA-256 is <sum>, not <sum>. Nothing of it was kept`. It is fetched again only when `installed.json` says another version or the program is gone. `--remove` takes away all of it, with the folder `pinax-app` of the person's settings (App).
Where the system lets no program start a sandbox without its administrator's leave (`/proc/sys/kernel/apparmor_restrict_unprivileged_userns` is there and not 0) and `/etc/apparmor.d/pinax-app` does not name this app's program, a second `app: ` line before the question says that no window opens until leave is given, and after `written` or `nothing to change` one says to run the command on the line under it, which writes that
file, an AppArmor profile for the program at that path, and loads it with sudo. Pinax never runs it, nor the app without its sandbox. When the app is taken away with leave given, a line says that the file stays, with the command that takes it back.
`pinax uninstall [--yes]` (no command class; it changes no store) takes Pinax off, when its install script put it there (D-080): what `pinax setup --remove` takes away; Pinax's record of the reminders shown, `notify.json` and `notify.lock`; that of the newest Pinax it saw, `newest.json` and `newest.lock`; and what the
script wrote, the program last. The script keeps its notes in `$XDG_CONFIG_HOME/pinax-cli/` (`~/.config/pinax-cli/`): `env.sh`, `env.fish` and `pinax-cli-receipt.json`, whose `install_prefix` is the folder it put `pinax` in, `~/.local/bin`
unless the person chose another. When the Pinax that runs is not that file, or that file is a link to another Pinax, or there is no receipt: `pinax: <program>: Pinax's installer did not put this one there, so nothing was taken away: whatever installed it takes it off`, exit 1, and
nothing changes. Its line, `. "<folder>/env.sh"` (or `source`, and `env.fish` for fish), `$HOME` for the home, is looked for in `.profile`, `.bashrc`, `.bash_profile`, `.bash_login`, `.zshrc` and `.zshenv` of the home, the last two in `$ZDOTDIR` too, and in
`~/.config/fish/conf.d/pinax-cli.env.fish`. It is taken out where it stands alone on a line, with the empty line the script put before it, and a file it leaves with nothing in it is taken away. Each folder that is Pinax's, and fish's two, goes when that leaves it empty; `~/.local/bin` stays.
First, on stderr, the lines of `pinax setup --remove` for what is left as it is. A folder or a timer of another's holds nothing back and leaves the exit 0. When systemd or launchd does not answer for a timer of `setup`'s, it ends there with `pinax: nothing was taken away. Pinax itself was not taken off: run
`pinax uninstall` again once that is mended`, exit 1. Then a line for each thing it would take away, `<agent>: `, `reminders: `, `app: ` (as `setup --remove`), `reminders shown: <folder>`, `the newest Pinax that was seen: <file>`, `shell: <file>`, `installer: <folder>` and `program: <file>` (and one more for a copy of the program that an update cut off left beside it, `.pinax-before`, D-108), each followed by ` — would be taken away`, or for a shell's file that holds more, ` — the installer's line
would be taken out`. Then what stays: `settings: <local.toml> — stays: it holds your settings`, and for a store at `~/pinax`, and the one the run names when it is another, `store: <store> — stays, with its key in it` (no key: `— stays`), followed, when Pinax's hooks are in it, by `. git commits and pushes there again once Pinax is
installed again, or once you delete its hooks: <file> and <file>`. Then it asks, once, `Take all this away? [y/N] `, and takes a yes as `setup` does: anything else is `nothing was taken away`, exit 0. With no terminal on stdin nothing is asked or changed, and stderr names `--yes`, exit 2. `--yes` asks nothing, and says what stays and what it did. Then `taken away`, `the installer's line taken out`,
`taken away, but for what the installer did not write`, or, on stderr, `left out: <why>`: what is left out of `setup`'s or of the record leaves all of the script's as it was, and one of the script's leaves what comes after it, and the receipt, put back if it had gone. Then stderr ends with `pinax: Pinax itself was not taken off: run …`, as above, exit 1. When all of it went, `Pinax is taken off`, exit 0.
`pinax session-start claude-code|antigravity` (no command class; another agent: usage error, exit 2) is given the hook's input on stdin and
reads the directory and the session from it (Claude Code: `cwd`, `session_id`; Antigravity, which does not document its
own: the first of `cwd`, `workspaceRoot`, `workspace_root`, `workspacePath` and of `sessionId`, `session_id`, `conversationId`,
`conversation_id` that is a text and not empty), or takes the directory it runs in. It says what `pinax health --hook` does, once, to the agent, and its tokens, that
text without the store line and the owner's pointer, to the person as `pinax health: <text>`; and to the agent what
`pinax where --hook --dir <directory> --session <agent>:<id>` does. A run that is refused before either (the clock, the
store or an unlock) says `pinax health failed — run: pinax health` to both and `pinax where failed — run: pinax where --hook` to
the agent. Between the two, where `reports.wanted` is true, the agent is told (D-110): ``This store wants reports of Pinax: when one of its features fails, is missing something or is gone around, write one down with `pinax report fault|wish|around "<text>"`, once for each cause, with nothing of what the store holds. How each feature is meant to be used, and what makes a good report: <store>/.agents/rules/features.md``.
It always exits 0. Claude Code gets `{systemMessage?, hookSpecificOutput: {hookEventName: "SessionStart",
additionalContext}}` (nothing when there is nothing to say), Antigravity `{injectSteps: [{systemMessage: {systemMessage}}…]}`
(else `{}`). SKIP_PINAX_HOOK in the environment, any value, silences it.
The timer runs `pinax notify --show`. The flake's Home Manager module (`homeManagerModules.default`,
options under `programs.pinax`: `enable`, `package`, `app.enable` (off by default), `notify.enable`, `notify.sender`, `claudeCode.enable`,
`antigravity.enable`; and, deprecated, `claudeCode.sessionStart`) installs the package
(its schemas under `share/pinax/schemas`, `<id>.v<N>.json` for each contract `<id>/<N>`) and the git-crypt it bakes in; on every switch, for the store local.toml names, or `~/pinax` when it names none, whatever PINAX_DIR says, `pinax hooks --install` and `pinax encrypt --repoint` (when the hooks are not installed, on stderr, why, and `pinax: no commit hooks were
installed: with no store yet, run `pinax init`, or `pinax clone <url>`; with one, `pinax hooks --install``; the switch goes on); at the end of every switch, health's manual_behind line for that store when it is raised, and nothing else of it; the reminders' timer `pinax-health`, as `pinax setup` starts
it but for its mark, its own Pinax and, when `notify.sender` (a list, empty by default) is not empty, `--` and that command after `notify --show`; and for each agent the folder `pinax setup` writes, the same files but for its own mark, and its own Pinax
in the hook. With `app.enable` it installs the Pinax app too (App, above), which starts the module's own Pinax: on Linux the command `pinax-app` and an entry named `Pinax` in the menu, on a Mac `Pinax.app`; without it, nothing of the app or of Electron.
An option of the module, or a file it links, is deprecated before it goes: it still works, and warns who reads it. `claudeCode.sessionStart` (since D-078) gives the SessionStart entry for `~/.claude/settings.json`
it always gave (none with `claudeCode.enable` off), whose script, `~/.local/bin/claude-pinax-health.sh`, is linked, prints nothing and exits 0: the hook of the folder does its work.

### Test seam
PINAX_NOW=YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]] picks the FixedClock (date alone means 12:00 local; a date and time without
an offset is local time as given, even in a daylight saving gap or overlap; an offset or `Z` is converted to local time
in the zone TZ and TZDIR name, as the C library reads them; any other value is refused, naming the grammar: `pinax:
PINAX_NOW='…' is not an ISO date-time (YYYY-MM-DD[THH:MM[:SS][±HH:MM|Z]])`, exit 1); an empty value is no override.
stderr announces `pinax: clock overridden (PINAX_NOW, today = YYYY-MM-DD)`, once. When it is in force, a store at the
default path, or at the one local.toml names (however it is named: --store, PINAX_DIR or neither), is refused for every command before it reads anything
(RealStoreGuard, exit 1: `pinax: refusing `VERB` on the default store PATH: …`, naming --store as the remedy), and
commit verbs (`check --staged`, `commit`, and every git verb that records a commit, which the git adapter refuses before
git starts: commit, commit-tree, merge, cherry-pick, revert, rebase, pull, am) are refused, FixedClockCommit, `pinax:
test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts in, with `git config
pinax.fixedClockCommits true`)`, unless the store's own git config (`--local`, never a global one) has
`pinax.fixedClockCommits=true`. Nothing else is test-only.
