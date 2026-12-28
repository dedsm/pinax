---
trigger: model_decision
description: "What each frontmatter field means (status, attention, summary, progress, next, verified, parent, links, repos), the internal/external link model, where a decision's record lives, and when a topic earns its own page. Read before creating pages, changing fields or adding links."
---

# Page schema — field by field

The YAML block itself is in `AGENTS.md`; this is what each field means and how it is used.

- `status` is the kanban state — the field a GUI (Obsidian Bases/Kanban) or a query reads. Keep
  it accurate.
- `attention` is **not** a priority ladder — deliberately three states. `focus` = hands-on right
  now; `tracking` = watching work that is someone else's; **absent** = ordinary active work. A
  finer ladder rots faster than it informs. `pinax review` groups on this.
- `summary` is what `pinax reindex` prints for the page in `index.md` (falls back to `title` if
  absent). **One crisp line** — `pinax check` warns past 200 characters, because at that point it
  has become a changelog. The next move belongs in `next`, detail in the body — and a tally
  belongs in the tracker, not in `summary` and not in `progress` (see `tracker-standings.md`).
- `progress` is **an error on any page whose `links:` name a tracker** — `pinax check` rejects it,
  and `pinax set` refuses to write it. A tally is a reading of someone else's system, so a copy of
  it here is wrong from the next merge onward. It survives only on a page with no system of record
  for its standings ("first sweep reclaimed 3.5 TB, flat for 27d"). What counts as a tracker link:
  a URL on a tracker host, a forge URL on an `/issues/`, `/pull/` or `/milestone/` path, or a
  `links:` entry in the `ISSUE-123 https://…` form. The CLI holds the list (`TRACKER_HOSTS`).
- `next` is the single next concrete move, in one line, and it's what makes `pinax review`
  actionable rather than a status dump. Distinguish it from its neighbours: `next` = the next move
  ("start STO-496"), a **task** = actions you will personally do. A `next` may well be someone
  else's action or a decision, which is why it isn't a task. `next` is judgment, so it may name an
  issue key — it is the one frontmatter field the state-reading rule (`tracker-standings.md`) does not read.
- `verified` is **when this page's claims were last checked against reality** — code read, tracker
  reconciled, person asked. It is not `updated`, which moves on a typo fix. It tells a reader how
  far to trust the page and drives the `unverified` signal (live work never checked), but it
  does not reset quiet: that is judged on activity (`review-and-lint.md`), so a stamp ritual
  cannot hide neglect. Mirror it in the body where you record what you checked
  ("verified against the code 2026-07-26").
- **Fields beyond the block in `AGENTS.md`** (the table below), each valid on its own shape only
  (a field on the wrong shape is an error in the writers and the gate); those that override a
  setting for one page are `config.md`'s, the series and review ones
  `meetings-and-reviews.md`'s. A key that is
  neither built in nor in `schema.extra_fields` warns, and **a key close to a field's name
  (`quiet-days`, `titel`) is an error**: a misspelt field is otherwise ignored by every query.
  `pinax tag <page> +tag -tag` edits `tags`; the shape tags (`person`, `org`, `event`, `digest`,
  `series`, `perf-review`, `evidence`) pick a page's shape, so add or remove one only knowing that.
- **The link model — internal vs external is the load-bearing distinction:**
  - **Internal** links are `[[wikilinks]]` (Obsidian-native): a bare slug (`[[page]]`, resolved
    store-wide by filename) or a store path for a page in a subdirectory
    (`[[resources/scripts/README]]`, which is what `reindex` emits). This is the **only**
    sanctioned internal form, and therefore checkable: `pinax links` lints them, and a broken or
    ambiguous one is an **error the commit gate rejects**. Move/rename pages with **`pinax mv`**,
    which rewrites references — never by hand, which breaks them. Filename stems are
    **store-unique**: `new` and `mv` both refuse to mint a second page with an existing stem, so
    a bare `[[slug]]` can never silently change meaning.
  - **External** links carry a scheme (`https://…`, `task:<id>`, `mailto:`) — plain full URLs.
    Never checked, never rewritten.
  - A **relative markdown path** (`[text](../repo/doc.md)`) is neither and always **warns**: it
    breaks silently when either side moves. Make it a `[[wikilink]]` (if it's a store page) or an
    explicit external form — a full URL, or an inline-code path like `` `repo/docs/adr.md` ``
    (code spans and code blocks are never treated as links).
- **Dates** are ISO `YYYY-MM-DD`. `created` is set once and never changes; `updated` tracks the
  last edit. `started`/`finished`/`due` apply mainly to `goal`/`project`/`initiative` pages and
  drive time-range queries — set `started` when `status` → `active`, `finished` when `status` → `done`.

### Fields beyond the block

<!-- pinax:table fields -->

### Decisions — where does the record live?

Not here. A decision's record belongs in its **external system of record** — the ADR/RFC doc in
the repo it governs, or the tracker document — and what this store holds is `kind: project`:
tracking the decision's rollout, its gaps, or its drift. Link the document, don't restate it,
and use the project template's optional `## Drift` section for where the doc, the tracker and
the code disagree — copying the decision content in would break "link, don't duplicate" (**Systems of record** in `AGENTS.md`).
A decision with no external home **gets one** (record it in the repo it governs); it does not
become a page here.

### Where knowledge lives — page, or section?

The split ladder (LINT) cures pages that grew too big; this rule prevents the opposite failure,
minting a page per stray thought. A topic earns its **own page** when:

1. **two or more existing pages need to `[[link]]` it**, or
2. **it has an independent lifecycle** — its status can change while its would-be parent's doesn't.

Otherwise it is a **section on the page that owns it**. Two corollaries:

- **Never write a `[[link]]` to a page that doesn't exist** — create the target properly
  (`pinax new`, real frontmatter) or don't link it.
- **Don't force-merge broader material into a narrower page.** If new material outgrows the
  page's slug, create a sibling and cross-link rather than stretching a page past its title.

Durable **reference knowledge** — a how-to, a learned fact, a worked-out explanation that no
other system of record holds — lives as a `resources/` page (see the CAPTURE routing), not
crammed into a project body where the LINT ladder will later move it to the history as superseded analysis.
