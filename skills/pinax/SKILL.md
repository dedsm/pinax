---
name: pinax
description: >
  Personal tracking store, the user's "second brain" (they may call it "my brain"), by default at
  ~/pinax — a local, git-backed markdown knowledge base tracking the status and narrative of goals,
  projects, initiatives, and other ongoing work, usable from any session in any repo or none. Use
  whenever the user wants to CAPTURE info ("track this", "remember", "note that", "log this",
  "store this in my brain"), QUERY state ("what's the state of X", "what's in my brain about X",
  "what am I tracking", "status of <project>", "what did I work on this quarter"), say what
  to do NOW ("what should I pick up", "what's overdue or owed", `pinax day`), UPDATE a status,
  REORGANIZE / lint the store, put a subject or the whole store in order (`--consolidate`), or run `--sync` to bring
  the store to the latest conventions.
  Also handles a personal task lifecycle (`pinax task`), a people directory, 1:1 and group meetings ("prepare a meeting", "what
  moved since we last met"), evidence and performance reviews, and a recurring REVIEW pass ("what's the state of things", "what have I
  not touched", "what's blocked") driven by the read-only `pinax review` briefing. For work that belongs in an external issue tracker, link to it rather than duplicating
  (per the active workspace's rules).
---

# pinax — personal tracking store

The store lives at `~/pinax` by default (plain markdown + git); `store` in
`~/.config/pinax/local.toml` names another one, and `PINAX_DIR` or `pinax --store PATH` one for a run. `<store>` below is the resolved store: the folder the CLI works in (the
`store:` line of `pinax health --hook` names it when it is not the default). The skill is global: it works from
**any** session — inside a repo, another repo, or none. Always operate on the absolute store path,
not the current working directory, and never run `git` in `~/pinax` when `<store>` is another.

Store conventions — bucket structure, page schema, workflows — live in `<store>/AGENTS.md`, the
working manual to follow for day-to-day operations: a short always-loaded core
plus topic files in `<store>/.agents/rules/` (Antigravity's rules convention); the core's
**Topic rules** table says which file to read before which kind of work — read it, whatever the
harness. Frontmatter is written and validated by the
**`pinax` CLI** (on `PATH`), which owns the schema; prefer it over hand-editing YAML.
The **canonical** copy of the manual and the store scaffold ship inside the CLI (and, to read,
in `templates/` beside this file); `--sync` reconciles a store toward it. How to
route work to an external/team tracker is defined by the **active workspace's own rules** (e.g. a
repo's `AGENTS.md` / `.claude/` rules), not here. This skill is the generic mechanism.

## Procedure

0. **Is the store usable?** The store is encrypted (git-crypt), and the CLI says when it is not.
   - **Locked** (every file is ciphertext, the manual too, or a command says "store is
     locked"): **`pinax encrypt --unlock`**, which needs what the message names (the user's GPG key, the
     store's password or its key file), comes before anything else. A writer or page read you run (`q`, `review`, `new`, `commit`...) runs it first by
     itself when the question can reach the user (a terminal; for a GPG key, their display too): gpg or
     Pinax asks them, and the command carries on. The user alone types a password, in a terminal of
     their own or on the page of `pinax web`: never ask for it, and never put it in a command. If it still refuses (no prompt could appear, or they cancelled),
     ask the user to run `pinax encrypt --unlock`; do not retry. `day`, `health` and `--json` reads
     never unlock. Do not edit a file or `git add` in a locked store: it would be
     committed in plaintext.
   - **Plain** (never encrypted: reading works, every writer refuses): create an encrypted store
     with `pinax init` and copy the content in, with the user's go-ahead; write nothing into the
     plain one.
   - **A new machine**: bring its Pinax to the current version **first** (Governance, below; an older CLI with an unlocked
     clone stages and pushes plaintext); then
     **`pinax clone <url> <store>`** and `pinax encrypt --unlock`, never plain `git clone` (no
     hooks, no filter).
1. **Read** `<store>/AGENTS.md` (the core of the operating manual: structure, page schema, the
   `pinax` CLI, committing, guardrails, and the index of topic rules — the source of truth), then
   `<store>/PERSONAL.md` (the owner's own standing instructions; they may tighten the manual,
   never relax its guardrails), plus the `<store>/.agents/rules/` file the manual's index names
   for the work at hand. Then **`pinax day`** for "what now" (the pick list: overdue, owed, due,
   focus, quiet), or **`pinax review`** for the long briefing (focus, what's live, blocked,
   overdue, gone quiet, open tasks, pending inbox). Read `index.md`
   when you need the full catalog. (A SessionStart hook already injects **`pinax health`**'s
   one-line vitals into every session — if it flagged something, `review` is the detail behind it;
   if it said the store is behind the remote, `git -C <store> pull --rebase` **before** writing.
   The same hook runs **`pinax where`** for the session's directory and says whether its project
   is tracked by a page, undecided, or to be left alone; a harness without the hook runs
   `pinax where --hook` itself once — see `.agents/rules/workspaces.md`.)
2. **Act** per the matching workflow in `AGENTS.md`, using the `pinax` CLI for all frontmatter:
   - **Capture/ingest** new info → process `raw/inbox/` first if it has files, then
     `pinax new <kind> <slug> --summary "…" [--status …]` (or `pinax set` on an existing page)
     files it in the right bucket with schema-perfect frontmatter **and a body skeleton for its
     kind** (a slug may carry subdirectories: `new resource scripts/deploy`); hand-edit the page
     **body**; add it to relevant MOCs; record it with `pinax log "<what changed> — [[page]]"`.
     `[[Link]]` only pages that exist — the gate rejects broken internal links, so create the
     target first. Relative markdown paths always warn: use a `[[wikilink]]` or a full URL.
     Durable **reference knowledge** (a how-to, a learned fact) with no other system of record
     gets a `resources/` page — it is a first-class routing destination, not a drop. A **goal
     idea** routes to `goals/` as `status: idea` (`pinax new goal <slug> --status idea`) — it
     queues for the quarterly pass via `pinax q --kind goal --status idea`. (`index.md`
     is regenerated by `pinax commit` — no manual reindex needed.) `pinax tag <page> +a -b`
     edits tags.
     **What goes where:** `raw/` holds what was *exchanged* — documents, transcripts,
     exports and research output you received, and what you sent, frozen as sent — and is
     immutable: the gate refuses in-place edits. A note you wrote *for yourself* about one
     occasion (a call script, meeting notes, prep) is an **event page**:
     `pinax new resource <slug> --event --parent <page>` (dated filename, `status: done` unless
     you pass `--status planned` for prep). A received file of 16 KiB or more gets a **digest**
     once it's being relied on: `pinax new resource <slug> --digest-of raw/<file> --parent <page>`
     pins it by hash, and the agent then reads the digest, not the 190 KB source. Every live goal
     names its **area** in `parent`; every live project names a goal, or an area when no goal
     covers it.
   - **What now** → `pinax day` (`.agents/rules/daily.md`): the pick list and why each item is
     on it. **`pinax web`** shows the same day, and any page, in the user's browser: they run it,
     since it serves until interrupted and its address works once. They change dates, statuses,
     focus and next steps there, and finish work, each change a commit made while you work; a
     step done, work finished or set aside has its line in log.md there. They capture there too, and
     empty `raw/inbox/`: a capture goes into log.md, becomes a project's page or is taken off, and
     one nobody committed, yours included, is committed first. On a meeting's page they add topics,
     tick them and add decisions. It leaves your other uncommitted
     edits and what you staged alone, and refuses to change a page you have staged, or to write
     such a line, or take it back, while you have log.md staged. They add, finish, reopen and date tasks there
     too, and put them under a page, which commits that task alone: read a task
     again before you change it. A git command of yours that
     finds `.git/index.lock` meanwhile is run again. A session
     started there is told its page or its task: "this page" or "this task" is that one, until it
     is told another. For a shared screen, Ctrl+Shift+H there hides people, meetings, reviews, tasks,
     the inbox and the sessions (`.agents/rules/capture-and-query.md`, with what it cannot hide). The limits and thresholds are the store's
     **configured limits** (`pinax config`, `.agents/rules/config.md`): never quote a number from
     memory. A `Workload:` line in the session text is information: mention it only if asked.
   - **1:1s, meetings, reviews** (`.agents/rules/meetings-and-reviews.md`) → `pinax meet
     <person>` makes the meeting page (open topics carried), `pinax evidence "<what, impact>"`
     adds a dated line the moment something happens, `pinax perf <review>` assembles a review's
     evidence. **Promises are tasks**
     (`pinax task add "<what>" --owed|--waiting --with <person>`): write what, **never a judgment**,
     nor a sensitive page's name, in its text or its notes (the day, a notification and the app show them). A series, its meetings and a review or evidence
     page about another person have neutral `n-` file names: commit the person page before them,
     and never rename one (`pinax mv <stem> --neutral` only for a readable stem).
     Asked to prepare a meeting, with someone or of a group, follow "Prepare a meeting" of
     `.agents/rules/meetings-and-reviews.md`: it reads and proposes before it writes anything.
   - **Milestones** → asked which are reached, late or next, start with `pinax milestone list`, with no page: each
     one not ticked, of every page that is not over, by date (`.agents/rules/goals.md`). Never look for their lines with `grep`.
   - **Query** → `pinax review` answers "what's going on" as a whole;
     `pinax q [--status|--kind|--tag|--attention|--overdue|--due-before|--due-within|--stale|--unverified]` for
     structured cuts, `pinax q --under <page>` for everything below a page through `parent`
     (an area's goals, their projects, those projects' events and digests). **But anything about a subject starts
     with `pinax find`**, before you answer, advise or write: search it in two or three wordings; several
     subjects are a search each, with `--limit 5`; put the pages of all the searches together, then open whole each that
     could matter, once (of `Sources`, the log and `raw/`, read around the lines shown); `grep` is for a line inside a page
     that was found, and for each place of a phrase that is about to change; tell each fact that would change what the
     person does, what is missing among them (no owner, no decision, no answer); when you tell how something stands, tell
     what is being done about it, and the date; where pages disagree, give both; and name a page you passed over that may
     matter. Pull open tasks (`pinax task list`) and any linked external issues when relevant; flag stale data; never invent. **Time-range** questions → `pinax review --since
     DAYS`, plus the dated `log.md` (+ `log-archive/`) and `created/started/finished/due` filtered
     to the window (git log as a backstop). **If the answer took synthesizing 3+
     pages/systems and lives on no single page, offer to file it back** as a `resources/` page
     with an "Informed by" link list + `verified today` (ask first — never a write as a side
     effect of a read; see `.agents/rules/capture-and-query.md`).
   - **Update status** → `pinax set <page> status <value>` / `pinax done <page>` (it bumps
     `updated` and stamps `started`/`finished`); **`pinax unset <page> <field>`** drops an
     optional field (a closed page sheds its `next`/`attention` this way — `set` refuses an empty
     value, and never hand-delete a line); when you've checked the page's claims against
     reality, `pinax set <page> verified today` (a stamp records a re-check; it does **not**
     reset quiet, which only activity does); reflect narrative in the body;
     `pinax log "…"` (`pinax commit` reindexes).
   - **Review** → the recurring pass: `pinax review`, then re-verify what's gone quiet, propose how to settle
     contradictions, trim `mocs/now.md` down to judgment only, roll the focus pointer. The goals
     layer rides this same pass at two longer cadences (`.agents/rules/goals.md` is the full
     procedure): **weekly**, work `review`'s generated Goals rollup — flip `attention` (within
     the configured limits), triage stalled work as Reschedule / Delegate / Delete, update `next:`
     lines; **quarterly**, judge every goal by the forced trichotomy (rewrite / archive-as-legacy
     with a dated closing decision / surgical edit — skipping is not an option), promote or
     archive each `pinax q --kind goal --status idea` candidate with a reason, then set the new
     goals (within the configured limits) worked backwards from impact and wire `parent` on the projects that serve them; the
     NOT-doing list goes to `mocs/goals.md`, judgment only — the rollup is `review`'s.
   - **Lint** → run the mechanical pass (`pinax check --strict` and `pinax links` for
     schema/link issues; file orphans; `pinax reindex`; a long log archives itself with the
     next `pinax commit --log`). Move `done`/`archived` pages (a history stays while its page does) with
     **`pinax mv <page> archive/<slug>`** — it rewrites every `[[reference]]` (a hand `mv` breaks
     the path-qualified ones). Long pages, copies of a fact, contradictions and splits are a
     round's: propose one (Consolidate, below).
     A raw/ file that is really a note for yourself → `pinax mv raw/<file> resources/<slug> --event
     --parent <page>` (the only way out of raw/; it rewrites links and stamps the frontmatter).
   - **People** → `mocs/people.md` is the directory (table; columns are open, not required).
     Promote someone to a page with `pinax new resource <slug> --person` once they outgrow a row.
     The "Where they appear" cell of any row linking a `[[person-page]]` is **generated by
     `reindex` from the link graph** — never hand-edit it; instead `[[link]]` the person from the
     pages where they appear (a bare name-mention is invisible to the projection). Backlinks on
     demand: `pinax links --to <page>`. Person pages are excluded from `index.md` by design —
     they are not orphans.
   - **File a session** ("put this session in the pinax") → a conversation, not a template
     (`.agents/rules/file-a-session.md`): find where it belongs (`pinax where`, then the pages the
     session actually touched), sort what it produced into the store's homes (decisions, state,
     reference knowledge, new work, tasks, an event page for the occasion, or nothing),
     **propose a filing plan with your open questions**, discuss it, then write only what was
     agreed. The session reference the hook gave (`harness:id`) goes on the anchoring page.
   - **Workspaces** → tracked: offer a one-line update at checkpoints (commit, PR, decision, end
     of task), write only on a yes; undecided: ask once at a natural pause — track (which page),
     ignore, or later — and record it with `pinax track <page>` / `pinax ignore` /
     `pinax snooze`. Identity follows the repo, not the directory, so every worktree and machine
     agrees.
   - **Organisations** → the same shape: `mocs/orgs.md` is the directory, a company that
     recurs across pages gets `pinax new resource <slug> --org`, its "Where they appear" cell is
     generated, and you `[[link]]` it where it appears. Event and digest pages are also out of
     `index.md`; they are reached from their `parent`.
3. **Personal tasks** (`pinax task`): kept in the store under `tasks/`, encrypted;
   only `pinax task` and the app change them, each change a commit made at once.
   - `pinax task add "<what>" [--with <person>] [--page <page>] [--due <date>]` · `list` ·
     `start|stop|done|reopen <id>` · `set <id> [--text …]`.
   - The text says what; the rest goes in the task's notes (`--note`), which
     `pinax task show <id>` and its screen in the app alone show. A judgment of a person belongs in
     evidence (`pinax evidence`), and a review or evidence page's name nowhere in a task: neither in
     its text nor in its notes.
   - Cross-link: put `task:<id>` in the page's `links`; tie the task to its page with `--page`.
   - **Routing rule:** discrete personal next-action → a task. Overall initiative state/narrative →
     a `<store>` page (frontmatter + body). Work that belongs in an external/team tracker → that
     tracker, per the active workspace's own rules (e.g. its `AGENTS.md` / `.claude/` rules); link
     to it, don't duplicate.
4. **Commit** after any change with `pinax commit`, never `git commit` (which is refused) —
   **only the files this session wrote**, because other sessions (any harness) may be editing the
   store at the same time:
   `pinax check`, then `pinax commit --log "<what changed> — [[page]]" <paths…>` — **no `-m`**:
   the message is generated (`projects: 2 files, log`) because a commit message is plaintext on
   the remote forever, and only generated ones are accepted; the narrative is the `--log` entry,
   which is encrypted. Track the paths as you go — every writer prints what it wrote, and
   `pinax mv` lists the destination and each file it rewrote (pass both sides of a move). Never
   `git add -A`. The log entry goes through `--log` because `log.md` is shared:
   it is written into the staged copy too, so other sessions' uncommitted entries stay theirs.
   When the commit changes where a live page stands (`status`, `summary`, `next`, `## Current state`)
   it is refused once and gives each field's old text (what the section said: `git -C <store> diff HEAD
   -- <page>`): run `pinax find --changed <page> "<the new fact, and what it replaces>"`,
   mend what still says the old thing in the pages it lists, and commit again, those pages too, with `--checked`; or with `--same-facts` when no fact changed that another page could
   repeat. Read the pages it lists yourself. Never give a flag without having looked. If
   `pinax commit` reports other changes already staged, they belong to another session — leave
   them, tell the user. `pinax commit` regenerates `index.md` and the directories **from the staged
   tree**, checks what it is about to commit, then pushes, rebasing over a moved remote — unless
   other uncommitted changes are present, in which case it leaves the commit unpushed rather than
   touch them. It never forces. To undo a commit: `git -C <store> revert --no-commit <sha>`, look
   for pages that repeat what you take back, then `pinax commit --checked <the paths it changed>`. When it says a page **changed here and on the remote**,
   tell the user which pages and leave it to a person; a rebase of your own that stops is taken back
   with `git -C <store> rebase --abort` first (`<store>/.agents/rules/encryption.md`). When the push
   is refused over a page in the clear, do what the refusal says. Never `--no-verify`.

## Governance — the CLI, schema, and hooks are shipped, never edited here

The `pinax` CLI, the schema it enforces and the store's git hooks are **canonical artifacts
built from the pinax repository**; the copies on this machine are installed builds of it. **If a check, the schema, or a hook needs to change** — a
new `status`/`kind` value, a new field, a relaxed rule, a different hook — **STOP and ask the
owner to change pinax**, then bring Pinax up to date + `/pinax --sync`. Never hand-edit the deployed CLI/hook,
loosen a failing check locally, or commit past the gate with `--no-verify`. A failing gate
means the page is wrong (fix it) or the schema should change (the owner's change to pinax) —
never a local workaround.

**How Pinax is brought up to date** depends on how it was installed, which `command -v pinax` shows (a path that leads into
`/nix/store` is Nix's):

- **With Nix:** the owner's rebuild (Home Manager), which also refreshes the hooks and what connects the agents. After
  `nix profile upgrade`, which does neither, run the two commands below, then `pinax encrypt --repoint`.
- **Without:** by the owner, with one press: `Update` on `Pinax on this computer`, the page behind the gear of `pinax web` and of the app. It brings along
  the agents, the reminders and the app, those that `pinax setup` had written, and starts again by itself. Where the page has no `Update` (a computer without `sha256sum`), or to do it in a terminal: the install line again, `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh`,
  then `pinax setup` (the skill and the session hook, and apart from them the reminders' timer and the Pinax app. You
  run it with the owner's answers, which you ask in the chat: `--yes` connects the agents, starts the reminders and brings an app that is there up to
  date, `--no-reminders` beside it leaves the reminders as they are, for who wants none, and `--app` adds the app, or brings it up to date. The app can download about 125 MB) and
  `pinax hooks --install` (the store's git hooks).

Either way, **`pinax sync`** then brings the store's manual up to date.

The CLI has a test suite, but real usage is still the test, and you are the harness: if the CLI
itself misbehaves (mangled frontmatter after a write, a wrong date, a corrupted index/log, an exit
code contradicting what happened), **treat it as a bug** — stop, report exactly what you observed
(command, input, expected vs actual), and propose the fix as a change to pinax. Never silently
hand-repair a writer's mistake without flagging it.

## Sync (`/pinax --sync`)

Run when invoked with `--sync` (or `sync`) — brings this machine's existing store up to the
latest conventions after an update brought a new CLI (Governance says how it is brought).

1. **Run the verb.** `pinax sync --dry-run` to show the plan, then **`pinax sync`**. It runs in
   place on the store: never copy, move or back up the store before or after it (git history and
   the auto-push to the remote are the backup, a revert is the rollback). The CLI owns the whole
   change — replace `<store>/AGENTS.md` (and its `CLAUDE.md` import stub) and the topic rules in
   `.agents/rules/` with the canonical manual (deleting rule files the template dropped), create
   missing bucket dirs / scaffold files (**never overwriting an existing one**: `pinax.toml`,
   `PERSONAL.md`, `mocs/meetings.md` among them; `.gitattributes` and `.gitignore` are fixed bytes
   the CLI rewrites, a store's own ignore lines moving to `.git/info/exclude`), `normalize`,
   give each milestone that has none its code (`^m…` at the end of its line), `reindex`, untrack newly-ignored files — as one mechanical commit. A store of v23
   has its tasks moved from the branch `pinax-tasks` to `tasks/` and is stamped v24, in that commit; what the branch
   holds that the move did not have is said, with the command that shows it: tell the person, and leave the branch. It never
   stamps a store with no stamp: that one is told to run `pinax check`, then `pinax version --stamp`. It
   refuses a dirty tree (commit first), a plain store, a store below v23, and one that a newer
   Pinax synced: then this machine's Pinax is brought up to date first.
2. **Read what the owner wrote for agents against the new manual.** When the manual changed, the sync ends with
   `check against the new manual:` and those files. When the owner says that they synced already, this one names none: take
   `PERSONAL.md`, `CLAUDE.local.md`, `GEMINI.md`, and what is under `.claude/` and `.agents/` but `rules/`. Read each against `AGENTS.md` and its topics as they are now.
   A line **conflicts** when following it has an agent skip, replace or go around what the manual says. A line that
   asks for more, or is about what the manual leaves open, is the owner's: leave it. Tell the owner each conflict: its
   file and line, what the manual says, and the words you propose. Change nothing before the owner agrees.
3. **Tell what is new.** When there is something the store was not told, the sync ends with
   `New in Pinax since the last sync:`, each thing with how to get or try it. It is said once, so tell the person all of it, in your own report
   and in their words. For what needs setting up (`Get it:`), offer to set up what they want of it, and do so only on their word. Where the setting is in
   their Nix configuration, show the line and leave it to them. For the rest (`Try it:`), say how to try it.
4. **Ask whether they want reports of Pinax.** When nobody answered it in this store, the sync ends with `ask the person: should agents
   write down what goes wrong with Pinax?` and two commands. Ask them in those words, and say that the reports stay in their store and nothing is sent. Then run
   `pinax report --on` or `pinax report --off`, as they say; never answer it yourself. With no answer, run neither: the next sync asks again.
5. **Check and report.** `pinax hooks --check` (Home Manager's rebuild, `pinax init`, `pinax clone`,
   `pinax encrypt --unlock` and `pinax hooks --install` install them), then report a summary and append it to `log.md`. The
   store auto-pushes, so rollback of a bad step undoes its commit, never a force-push:
   `git -C <store> revert --no-commit <sha>`, then `pinax commit --checked <the paths it changed>`. A plain
   `git revert` checks nothing and the push refuses it; the way out is in
   `.agents/rules/encryption.md` ("Undoing a commit"). Never cherry-pick (nothing checks it and
   nothing catches it): `git cherry-pick --no-commit`, then `pinax commit --checked <the paths it changed>`,
   which says that you looked for pages that repeat what changed; without it the commit may be refused.

This touches only structure, schema, tooling, and the manual — **never the substance of pages**.
Trimming `mocs/now.md` is the REVIEW pass's work, and splitting an oversized page or collapsing
accumulated status sections is a round's (Consolidate, below), not sync's.

## Consolidate (`/pinax --consolidate [<subject>]`)

Run when invoked with `--consolidate <subject>` for one subject, or with `--consolidate` alone (or `consolidate`) for the
whole store, or when the user asks in their own words to put a subject in order. **Read
`<store>/.agents/rules/consolidate.md` and follow it**: each fact gets one home and its copies a link, what is over moves
to the histories, contradictions are settled by the newest dated source, a second agent looks for what went missing when
more than five pages changed, and each subject is one commit (two when the file says so, for a person). A store without that file is synced first (above).

Asking for the round is the approval: ask nothing in the middle, and show at the end what moved, what no source settles,
and the tasks and questions that follow.

## Guardrails

- Files are the source of truth; `pinax reindex` keeps `index.md` consistent with the pages.
- **`pinax review` writes nothing**, and no command rewrites a page body. Trimming `now.md`,
  splitting a page, or resolving a contradiction is a supervised edit you propose and the user
  approves — never a side effect of a read; asking for a round (`--consolidate`) is that approval.
- Write frontmatter through the `pinax` CLI; run `pinax check` before committing; never bypass the
  gate. To change a rule, follow **Governance** above (ask the owner → change pinax → `--sync`).
- `pinax commit` pushes to the remote when one exists, auto-reconciling a moved remote
  (`pull --rebase` + retry). Never force-push, disable the hooks or `--no-verify`.
- **The store is encrypted**: commit with `pinax commit` and no `-m`; never name a sensitive
  page in a task's text or notes, nor any page outside the store; paths are not hidden, so a file name says nothing
  confidential; a locked store is read-only until `pinax encrypt --unlock` (which a writer or
  page read runs first by itself when the user can be asked for the PIN or the password).
- **Dates come from the system clock, never inferred from the corpus.** The writers and
  `pinax log` stamp dates automatically; use `pinax today` (or `date +%F`) for any date you must
  supply by hand. A date seen in `log.md`/a page is a recorded fact, not today.
- Never fabricate status; mark gaps with `<!-- TODO: fill -->`.
- Never store secrets, credentials, or unnecessary PII.
