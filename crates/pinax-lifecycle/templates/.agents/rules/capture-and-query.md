---
trigger: model_decision
description: "Workflows for capturing or ingesting information, answering questions about the store (including time-range questions and filing an expensive synthesis back), and updating a page's status. Read before any capture, query or status update."
---

# Workflows — capture, query, update

### 1. CAPTURE / INGEST — "track this", "remember", an info dump

0. **Process the inbox first if it has entries.** `raw/inbox/` holds one file per capture, made
   outside a session with **`pinax capture`** (the file names sort them oldest first). Each
   says what it is about in its frontmatter (`about`, `item`): route it there (update an
   existing page, create one, add a task, reference an external issue, save it as reference
   knowledge in `resources/`, or drop it), then **`git rm` the file and commit both together**
   through `pinax commit` — the file count is the backlog, so nothing else needs tracking. A
   capture file is never edited. The user captures and empties the inbox in `pinax web` too
   (into log.md, a new project's page, or off it): a file may come or go while you work, and one
   nobody committed, yours included, is committed before it goes.
1. If the input is substantial source material, save it verbatim to `raw/YYYY-MM-DD-slug.md`
   (**`pinax capture - --title <slug>`** does this from stdin) — skip for trivial one-liners.
2. Create or update the page: **`pinax new <kind> <slug> --summary "…" [--status …]`** for a new
   page, or **`pinax set <page> <field> <value>`** to update fields on an existing one. Edit the
   page **body** by hand. The writers set `created`/`updated`/`started`/`finished` for you.
   A fact that changed: see **When a fact changes**, below.
3. Wire cross-references: add `[[links]]` in the body, and add the page to every relevant MOC.
4. If the input implies a personal next-action → add a task (`pinax task add`) and link it. If it is an
   issue that belongs in a team tracker → reference it there (per the active workspace's rules);
   do not duplicate. If it is **durable reference knowledge** — a how-to, a learned fact, a
   worked-out explanation with no other system of record — give it a `resources/` page
   (`pinax new resource <slug>`; tag it something queryable like `howto`), or an APPEND section on
   the single page that owns it when it's small. The systems-of-record rule already admits
   anything neither a task nor a tracker captures; don't drop it just because it isn't status.
   A **goal idea** ("this should be a quarterly goal") → `pinax new goal <slug> --status idea` —
   it queues for the quarterly pass, findable via `pinax q --kind goal --status idea`.
5. **`pinax check`**, then commit and record it in one step — only the files you wrote (see
   **Committing** in `AGENTS.md`): `pinax commit --log "<what changed> — [[page]]" <paths…>` (no `-m`: the message is generated,
   and the narrative is the `--log` entry). The entry is dated from the clock (don't hand-type
   the date); `pinax commit` reindexes and re-checks, so a clean `check` means it passes.

### 2. QUERY — "what's the state of X", "what am I tracking"

For "what's going on" as a whole, run **`pinax review`** — that's the question it answers.

**Anything about a subject starts with `pinax find`**, before you answer, advise or write:

1. **Search it in two or three wordings**, each a few words: the subject, the words its people use, and what is being done
   about it (`pinax find "CI runners queue"`, `pinax find "merge train capacity"`). One wording misses pages.
   Several subjects are a search each, with `--limit 5`.
2. **Put the pages of all your searches together, then open whole each that could matter, once**: an excerpt does not show
   what else the page holds. Pages are short, and one command prints several. A file of `Sources` (the log, `raw/`) is not
   one to open whole: read around the lines shown. Open too what a page links to for a fact you need, and search again when
   something new comes up. `grep` is for a line inside a page you found, and for each place of a phrase that is about to
   change.
3. **Tell each fact that would change what the person does**, what is missing among them: no owner, no decision, no answer.
   When you tell how something stands, tell what is being done about it, and the date. Where pages disagree, give both.
4. **Say how old it is** (`verified`, the dates in the text); when it may have moved, look first at the source the page's
   `## Tracker` names, or say you could not. **Name the pages you passed over that may matter.**

`index.md` is the full catalog. Use **`pinax q …`** for structured cuts
(`--status`, `--kind`, `--tag`, `--overdue`, `--due-before`, `--due-within DAYS`, `--stale DAYS`) and
**`pinax find`** for free text: the pages that stand now (`Current`), the `Records` (events, digests, what is over), then the `Sources`. Pull open tasks (`pinax task list`) and referenced external issues when relevant. Answer with
current status. Never invent — if a field is stale, say so and offer to refresh.

**Time-range queries** ("what did I work on in the past 3 months", "what shipped in Q1", "what's
overdue") — start with `pinax q --overdue` / `--stale`, then the dated `log.md` (+ `log-archive/`)
and the `created`/`started`/`finished`/`due` frontmatter filtered to the window, with
`git -C <store> log --since=…` as a backstop.

**File the answer back when it earned it.** If producing an answer required synthesizing across
3+ pages or external systems (code, trackers) and the result is durable knowledge recorded
on no single page, **offer** to file it — ask first, never as a side effect of a read:
`pinax new resource <slug> --summary "…"`, the body carrying the synthesis plus an "Informed by"
list of `[[page]]` links and external references; then `pinax set <slug> verified today` (earned —
the claims were just checked to produce the answer), `pinax log`, commit. An expensive cross-page
synthesis that vanishes into chat history is compounding lost. Trivia doesn't qualify.

### 3. UPDATE STATUS

**`pinax set <page> status <value>`** (or `pinax done <page>`) — it bumps `updated` and stamps
`started`/`finished` as the status crosses `active`/`done`. Edit the body for narrative, record it
with **`pinax log "…"`**, `pinax check`, commit.

### When a fact changes

1. **Replace the old statement; never add a newer one under it.** A page that says both says neither.
2. **Look for the old statement in the other pages** and mend it in the same commit: read the pages that
   `pinax find --changed <page> "<the new fact, and what it replaces>"` lists. It says of each why: the words are in it
   (`found`), it is `linked`, or it is the `parent`. A last line counts the reviews and evidence about a person it left out.
3. **Leave dated records as they are**: `log.md`, `raw/`, events, past meetings, `## Decisions`, `## Execution log`. They
   say what was so then.

`pinax commit` stops once when a live page's `status`, `summary`, `next` or `## Current state` changes, and gives each
field's old text; what the section said is in `git -C <store> diff HEAD -- <page>`. Do step 2, then commit again with **`--checked`**, the pages you mended among its paths; or with
**`--same-facts`** when no fact changed that another page could repeat (better wording, a next step nobody else names).

## When the user shares their screen

In `pinax web`, the eye at the top right has **Hide what is private**, and `Ctrl+Shift+H` does the same from anywhere,
then does it back. People, their meetings, reviews, tasks, `log.md`, `raw/`, the inbox and the sessions, yours included, are
gone from every window until it is turned off or `pinax web` ends; your session goes on unseen. A person's
name reads `someone`. A meeting's page can be shown alone, to who it is with. The files are as they were: say what you
read in them, never `someone`.

It knows a person by their page, so it cannot hide everything. It leaves a name of someone with no page, a last name alone,
what was written about someone without naming them, a name in the path of a page that is shown, the browser's own history and
suggestions (the titles of pages opened before), and the address bar, when a private page is opened while it is on.
So give a person who is written about a page (`pinax new resource <slug> --person`), and keep names out of a project's slug.
