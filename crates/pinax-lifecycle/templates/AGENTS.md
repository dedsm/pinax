# Pinax — Personal Tracking Store

<!-- pinax-template v{{cli_version}} — bump when conventions change, then update Pinax + run `/pinax --sync` per machine -->

Operating manual for this store. **Read this before any operation here**, then `PERSONAL.md`:
the owner's own standing instructions for any agent in this store (it may tighten this manual
and never relax its guardrails). The files are the source of truth; this manual tells an agent
how to maintain them.

## What this is

A local, git-tracked markdown "second brain" that your coding agents (Claude Code, Antigravity)
maintain through the `pinax` skill. It tracks the **status
and narrative** of your goals, projects, initiatives, and other ongoing work — across
every session, from any repo or none. Plain markdown: durable, diffable, hand-editable, and
openable directly in Obsidian with zero changes.

Pattern: raw inputs → compiled pages → a **generated** `index.md`, plus an append-only `log.md`
and a periodic reorganization (`lint`) pass. The `pinax` CLI owns the schema, so
frontmatter is deterministic — see **Tooling** and `.agents/rules/tooling.md`.

**The store** is the folder this manual lives in (`<store>` below): `PINAX_DIR` or `pinax
--store PATH`, else `~/pinax`. Commands and `git -C <store>` always name that one.

## Systems of record (do not duplicate)

- **External / team trackers** — actionable issues that belong in a project's tracker stay there.
  Which tracker, and how to reference it, follows the **active workspace's own rules** (e.g. a
  repo's `.claude/` rules) — not this file. Link to those issues here; never copy them in.
- **Tasks** — **personal** next-actions, in this store, encrypted, on a branch of their own, sent
  with it; only `pinax task` and the app change them. A task's text says what, never a judgment, nor a
  sensitive page's name, which goes neither in its text nor in its notes. The rest goes in its
  notes (`pinax task show`, its screen in the app). Link tasks to pages here.
- **This store** — the narrative and overall status neither of the above captures: why an
  initiative exists, its rollout state, decisions, and cross-cutting maps.

## Structure (PARA + Maps of Content)

- `goals/` — the quarter's outcome goals (as many as the configured limits allow, `pinax config`):
  the pages that explain why everything below them exists, catalogued first in `index.md`; a goal
  may reach beyond the quarter (`horizon`). See `.agents/rules/goals.md`.
- `projects/` — initiatives with an end state and a finish line.
- `areas/` — ongoing responsibilities with no end (a job, a career, a homelab, admin/finance,
  standards to maintain). **The durable layer:** every live goal names its area in `parent`, and
  every live project names the goal it serves — or its area when no goal covers it — so
  `pinax q --under <area>` returns a responsibility's whole tree (leaving a job is one query,
  not a hunt). An area nobody would ever open isn't worth creating.
- `resources/` — reference material, not actionable. Tagged shapes live here too, each
  with its own skeleton and **out of `index.md`**: people and organisations (cataloged by
  `mocs/people.md` / `mocs/orgs.md`, see `.agents/rules/people-and-orgs.md`), 1:1 and meeting
  **series**, their meetings, **perf reviews** and **evidence** (`mocs/meetings.md`, neutral
  `n-` file names, see `.agents/rules/meetings-and-reviews.md`), and **events** and
  **digests** (reached from their `parent`):
  - an **event** is a dated note you wrote for yourself about one occasion — a call script,
    meeting notes, prep for a conversation. `pinax new resource <slug> --event --parent <page>` (the filename
    gets the date; `status: done`, or `--status planned` for prep). Point-in-time, so it is
    frozen once the occasion is over; its decisions move to the parent's `## Decisions`.
  - a **digest** is the compiled reading of one heavy `raw/` file: key facts with locators
    (§, clause, page), and what they mean for the parent. `pinax new resource <slug>
    --digest-of raw/<file> --parent <page>` pins `source` + `sha256`, so `check` notices if
    the source ever changed. Read the digest, and open the source only to verify a claim.
- `archive/` — completed or dormant items moved out of the buckets above.
- `pinax.toml` — this store's settings (limits, thresholds, schedule): `pinax config` shows them
  and `.agents/rules/config.md` explains them. `PERSONAL.md` — the owner's standing instructions.
- `mocs/` — Maps of Content: index notes linking a topic's pages. Use for **cross-cutting**
  themes that span many pages (one page may belong to several MOCs — folders cannot express this).
- `raw/` — immutable records of what was **exchanged**: what you received (documents,
  transcripts, exports, research output, pasted text) and what you sent, frozen as sent. Never
  edit — **the commit gate refuses an in-place edit**; compile from here into pages. A note you
  wrote **for yourself** — prep, a call script, meeting notes — is not raw: it is an event page;
  one mis-filed here leaves only via **`pinax mv raw/<file> resources/<slug> --event --parent
  <page>`**. A PDF is kept beside its `-fulltext.md` extraction, which is what links and digests
  point at. A raw markdown file of 16 KiB or more without a digest is listed by `pinax review`.
  `raw/inbox/` is the one exception: one file per capture, written by **`pinax capture`** and
  *deleted* (never edited) when filed.
- `mocs/now.md` — the **judgment** behind the current ordering. The generated view (what's live,
  blocked, overdue, gone quiet, open tasks) is **`pinax review`** — never hand-maintain that here.
  This page holds only why this order, and what you're deliberately not doing.
- `mocs/goals.md` — the same split at quarter scale: why this quarter's ordering, the NOT-doing
  list with reasons, what's deferred. The generated rollup (children, milestones, what's orphaned
  or stalled) is `pinax review`'s Goals section — never hand-maintain it here either.
- `index.md` — master catalog. The section list is **generated** between the
  `<!-- BEGIN generated -->` / `<!-- END generated -->` markers — never hand-edit inside them.
  `pinax commit` regenerates it on **every commit** (`pinax reindex` previews it).
  Everything outside the markers (preamble, the `▶ Current focus` pointer, hand-listed
  reference files) is preserved.
- `log.md` — append-only activity log, newest first. **Every entry is dated** — `- YYYY-MM-DD — <what changed> — [[page]]` — making it the canonical "what happened when" timeline. When it grows
  past ~400 lines, run **`pinax rotate-log`** — it moves the older tail verbatim into
  `log-archive/YYYY.md` and keeps the recent window hot (`health` flags this; the rotation is
  mechanical, so just run it and commit); `git log` remains the ultimate backstop timeline.
  The other sanctioned mechanical touch: **`pinax mv` retargets `[[links]]`** inside entries when
  a page moves; the entry's text never changes.
- `tmp/` — scratch for agents and scripts (drafts, intermediate output). Git-ignored and never
  knowledge: anything worth keeping is filed as a page.

## Page schema (YAML frontmatter)

This schema is **enforced** by `pinax check` — its machine-readable definition lives in the
`pinax` CLI; the block below is the human mirror. Every
page begins with:

```yaml
---
title: Human title
kind: project
status: active
attention: focus             # optional — omit for ordinary active work
progress: "optional — and ONLY on a page with no tracker: see .agents/rules/tracker-standings.md"
next: "optional — the single next concrete move"
owner: me
created: YYYY-MM-DD          # ISO date — set once on creation, never changed
updated: YYYY-MM-DD          # ISO date — refresh on every edit
verified: YYYY-MM-DD         # optional — when this page's claims were last checked
started: YYYY-MM-DD          # optional — set when status → active
finished: YYYY-MM-DD         # optional — set when status → done
due: YYYY-MM-DD              # optional — target date, if any
summary: "one-line catalog description — what index.md shows for this page"
parent: "[[parent-page]]"    # optional — nests this page under another in index.md; a goal's
                             #   names its area, a project's its goal (or area)
source: "[[raw/2026-11-03-x]]"  # digests only — the raw/ file compiled (written by --digest-of)
sha256: <64 hex>             # digests only — the source's hash when it was digested
repos:                       # optional — the workspaces this page owns (written by `pinax track`)
  - github.com/owner/repo    #   see .agents/rules/workspaces.md: a remote, git:<root-commit>, ~/path, or repo//subfolder
tags: [example, tag]
links:                       # cross-references
  - "[[other-page]]"
  - "ISSUE-123 https://your-tracker.example/ISSUE-123"   # external issue, per workspace rules
  - "task:4f2a9c1e"
---
```

- **Required** (enforced, commit-blocking if missing/invalid): `title`, `kind`, `status`,
  `created`, `updated`. A choice field takes one of the values below; date fields must be ISO
  `YYYY-MM-DD`. Everything else is optional.

<!-- pinax:table statuses -->

Field-by-field meanings, the link model, and page-vs-section: `.agents/rules/schema.md`.

## Tooling — the `pinax` CLI (prefer it over hand-editing frontmatter)

`pinax` is a command on `PATH` and is the **deterministic gate** for this store: it
owns the schema, so a malformed heading can't slip in. Use it for every frontmatter write and
query; only drop to hand-editing page **bodies** (prose below the frontmatter).

```bash
pinax new <kind> <slug> [--title T --status S --attention A --summary "…" --next "…"
                         --due D --parent P --tags a,b
                         --person | --org | --event | --digest-of raw/<file>]
                              # create a schema-perfect page, with a body skeleton for its kind;
                              # <slug> may carry subdirectories (new resource scripts/deploy);
                              # the four shape flags are `new resource` only
pinax set <page> <field> <value>   # set one field, validated; stamps updated (+ started/finished)
                                   # date fields accept `today` so you never hand-type one
pinax unset <page> <field>         # remove one optional field (never a required one); stamps updated
pinax done <page>                  # status=done + finished=today + updated=today
pinax reindex                      # regenerate index.md's generated region from frontmatter,
                                   # + people.md's generated "Where they appear" column
pinax links [--strict] [--json]    # lint internal links (the gate runs this); --to <page>: backlinks
pinax mv <page> <bucket>/<slug>    # move/rename a page, rewriting [[references]] store-wide
                                   # (the archive lifecycle: pinax mv <page> archive/<slug>)
pinax mv raw/<file> resources/<slug> --event [--parent P]   # adopt a mis-filed raw/ note
pinax mv <page> --neutral          # give a sensitive page a neutral n- ID (a series: its meetings)
pinax tag <page> +tag -tag         # add or remove tags (the shape tags pick the page's shape)
pinax meet <person|id> [--date D | --prep | --list]   # a 1:1 or group meeting page, topics carried
pinax evidence [<person>] "<text>" # prepend a dated line to an evidence page (prepend-only)
pinax perf <review> [--write] | --new [<person>]      # assemble a review's evidence / create it
pinax config [--page P | --check]  # every setting and where it came from
pinax day [--full] [--json]        # READ-ONLY: what to pick up now, owed, due, over a limit
pinax task add|list|set|done       # your tasks (start, stop, reopen too)
pinax web [--port N]               # the day and every page in the user's browser, a session beside each, until interrupted; Ctrl+Shift+H hides what is private
                                   # the user changes dates, status, focus, next steps, raw/inbox/ and meetings there,
                                   # each a commit: your other uncommitted work stays yours; rerun git if it hits .git/index.lock
pinax review [--since DAYS] [--stale DAYS] [--log N] [--json]   # READ-ONLY briefing
pinax q [--status S | --kind K | --tag T | --attention A | --overdue | --due-before D
         | --due-within DAYS | --stale DAYS [--all] | --unverified [DAYS] | --under PAGE] [--json]
                                   # --under: everything whose parent chain reaches PAGE
pinax check [--staged] [--strict]  # validate frontmatter + links + state readings (the gate);
                                   # --staged: only lines a commit ADDS; --strict: whole store
pinax normalize [paths…]           # repair-on-drift: lowercase status/kind, map synonyms, sort tags
pinax capture "<text>" | - [--title SLUG] [--about P] [--item ID]
                                   # one file in raw/inbox/ (what it is about is in its frontmatter),
                                   # or with --title a raw file
pinax log "<what changed> — [[page]]"  # prepend a dated log.md entry (date from the clock)
pinax log --for <page>             # read that page's log entries (don't re-narrate them in the body)
pinax rotate-log [--keep N]        # move log.md's older tail into log-archive/, verbatim
pinax health [--json] [--no-fetch] # one-line vitals; SILENT + exit 0 when clean
pinax sync [--dry-run]             # mechanical template refresh, committed
pinax version [--stamp]            # CLI vs store template version; --stamp writes .pinax-version
pinax today                        # today's date from the system clock — never infer it
pinax commit [--log "<entry>"] <paths…>
                                   # commit ONLY these paths (+ your log entry): no -m, see Committing
pinax init [dir] [--gpg-key K | --no-gpg]   # a new encrypted store (never commits; Committing)
pinax clone <url> [dir]            # copy a store and install its hooks (never plain git clone)
pinax encrypt --status | --unlock | --lock   # the store's state; unlock needs your GPG key
pinax hooks [--install | --check]  # the two git hooks (after an update: `maintaining.md`)
pinax where [--dir D] [--json | --all]   # which page this directory's project belongs to
pinax track <page> [--dir D] [--subdir]  # claim this repo (or its subfolder) for <page>
pinax ignore [--dir D] | pinax snooze [--dir D] [--days N]
                                   # never ask about this workspace / ask again in N days (30)
```

Tokens (`pinax health`, the `Workload:` line) have a class: a *store* token names a command to
run, a *workload* token is the user's decision (`pinax day`). What each command guarantees, the
gate, auto-push and `pinax health`: `.agents/rules/tooling.md`; the daily view: `daily.md`.

## Committing — other sessions may be writing too

Another agent session, of any harness, may be editing this store. So:

- **Commit only the files you wrote, with `pinax commit`, never `git commit`** (it is refused). Keep a list: every writer
  prints the path it wrote (`pinax new`, `set`, `done`, `track`, `ignore`/`snooze` →
  `workspaces.md`), `pinax mv` the destination and every file whose links it rewrote, and pages
  you hand-edit are yours. For a move, pass both sides — the old path stages the
  deletion. Then: `pinax commit --log "<what changed> — [[page]]" <paths…>`. **No `-m`**: the
  message is generated from the staged paths (`projects: 2 files, log`), because a commit message
  is plaintext on the remote forever; the narrative goes in `--log`, which is encrypted. A new
  store's first commit is `git -C <store> ls-files -z --cached --others --exclude-standard |
  pinax commit --paths-from-stdin` (one commit).
- **It stops once when where a live page stands changes**: mend the other pages that still say the old
  thing, then `--checked`; `--same-facts` when no fact changed (`capture-and-query.md`).
- **Never `git add -A` or `git add .`** — they stage other sessions' half-done work.
- **Your log entry goes through `--log`, not `pinax log` + commit.** `log.md` is shared, and
  `--log` commits your entry without other sessions' uncommitted ones. Wherever this manual says
  "`pinax log` …, then commit", do it as one `pinax commit --log`. (Pass `log.md` as a path only
  after `pinax rotate-log`.)
- **If `pinax commit` says other changes are already staged**, they are not yours: don't commit,
  unstage or "clean up" them. Tell the user, and commit once that session has.
- **`pinax sync` refuses a dirty tree**, on purpose: wait, or ask.

## Topic rules — read the matching one before acting

This file is the always-loaded core; the rest of the manual is topic files in `.agents/rules/`
(each has a `trigger` and a `description`, and Antigravity loads its body when the task matches).
**Whatever the harness: before doing one of the things below, read that file** —
`<store>/.agents/rules/<file>`.

| Before you… | Read |
|---|---|
| capture or ingest information, answer a question about the store, update a status | `capture-and-query.md` |
| run a review, trim `now.md`, archive, or reorganise / split pages | `review-and-lint.md` |
| put a session in the store ("save this session") | `file-a-session.md` |
| create a page, change a field, add links, or decide page vs. section | `schema.md` |
| write a page body | `page-bodies.md` |
| write anything citing issues, PRs or tracker projects | `tracker-standings.md` |
| create, review or change goals | `goals.md` |
| add or edit a person or a company | `people-and-orgs.md` |
| act on a session-start workspace message, or run `pinax track`/`ignore`/`snooze` | `workspaces.md` |
| run `pinax day`, or explain a token, a limit or a Workload line | `daily.md` |
| change or explain a threshold, limit, schedule or a page's quiet or due date | `config.md` |
| create or edit a 1:1 series, a meeting, evidence or a review; rename a page about a person | `meetings-and-reviews.md` |
| a command says the store is locked or not encrypted; a push or commit is refused; a commit is to be undone; `pinax commit` says "not pushed" | `encryption.md` |
| need to know why a command, the gate or a health flag behaves as it does | `tooling.md` |
| want a rule, the schema or a hook changed — or the CLI misbehaves | `maintaining.md` |

**The one rule you need before reading any of them:** outside `## Tracker`, `## Decisions`,
`## Drift`, `## Execution log` and `## Wins`, do not put a status word next to an issue key — the
tracker holds the standings, this store holds the design (`tracker-standings.md`; the commit gate
enforces it on the lines you add).

**Governance, in one line:** the CLI, schema and hooks are shipped by the `pinax` CLI — if a
check or rule should change, stop and ask the owner; never edit the deployed copies, loosen a check
locally or `--no-verify` past the gate. If the CLI itself misbehaves, report it as a bug
(`maintaining.md`).

## Guardrails

- Files are the source of truth; **`pinax reindex`** keeps `index.md` and people.md's generated
  column consistent with the pages — don't hand-maintain either.
- **Never write a `[[link]]` to a page that doesn't exist** (the gate rejects it), and **move or
  rename pages only with `pinax mv`** — a hand `mv` breaks every path-qualified reference.
  **Write frontmatter through the `pinax` CLI**, not by hand.
- **Don't restate the tracker.** Cite the identifier, never the status — see `tracker-standings.md` (**Pages hold the
  design; the tracker holds the standings**). `<!-- state-ok -->` silences the check for one line;
  it is not a way to keep a ledger, and every use is greppable for the LINT pass.
- **Run `pinax check` before committing**; never bypass the gate or loosen a rule locally
  (Governance above; `maintaining.md`).
- **The store is encrypted** (git-crypt, every file but `.gitattributes`, `.gitignore` and
  `.git-crypt/`, which hold fixed bytes: never edit them). Commit with `pinax commit` and no
  `-m` (only generated messages are accepted; the narrative goes in `--log`); never
  `--no-verify`; never name a page outside the store; a locked
  store is read-only until `pinax encrypt --unlock` (writes and page reads run it); a
  new machine gets the store with `pinax clone`, never plain `git clone` (no hooks,
  no filter); when `pinax commit` says a page changed here and on the remote, say which
  and leave it to a person (`.agents/rules/encryption.md`); one not encrypted is refused (make one with
  `pinax init`, if the owner agrees). Never copy, move or back up the store before or after
  a sync or upgrade: git history and the auto-push are the backup. Paths are not hidden: a file name says nothing confidential.
- **`pinax commit` pushes** to the store's remote when one exists, auto-reconciling a
  moved remote (`pull --rebase` + retry, never force). Never force-push, never disable the hooks.
- **Stamps are not work**: `verified` records a re-check and does not reset quiet (activity does,
  `review-and-lint.md`).
- **Dates come from the system clock, never inferred from the corpus.** Let the writers and
  `pinax log` stamp dates; use `pinax today` for any date you must supply. A date in
  `log.md` or a page is a recorded fact.
- **`pinax review` writes nothing, and no command rewrites a page body.** Trimming `now.md`,
  splitting an oversized page, or resolving a contradiction is an edit you propose and
  the user approves, never a side effect of a read.
- Never fabricate status. Mark gaps with `<!-- TODO: fill -->`.
- Never store secrets, credentials or PII you don't need.
