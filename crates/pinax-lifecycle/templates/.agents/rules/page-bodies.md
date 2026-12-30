---
trigger: model_decision
description: "What a page may hold, where what is over goes (its history), and the shape of page bodies: which sections are rewritten in place and which are appended to, and what each recurring section is for. Read before writing or restructuring a page body."
---

# Page bodies

## A page is short, and a fact has one home

- **A fact is written in full on one page.** Another page that needs it links there, and repeats neither the fact nor its
  status: a copy goes out of date, and then two pages disagree.
- **The opening says where the page's subject stands, with the date**, what is wrong or missing, and what comes next. It
  keeps a doubt a doubt: "they say so, not checked" never becomes "it is so".
- **A page holds what is true now**, in at most `pages.max_characters` characters under its frontmatter (`pinax config`
  has the number), so that it is read whole. One that is long on purpose, as a how-to or a directory, says so:
  `pinax set <page> kept_long true`.
- **What is over moves to the page's history**, `<page>-history`, an ordinary page beside it: `pinax new resource
  <page>-history --status done --parent <page>` (a `resource` whatever the page is, so that no performance review lists it as work
  you finished; `pinax review --since` does list it once, as it does an event). It has
  a section for each kind, the newest first: decisions, events, analysis. When it is too long itself, its older part goes to
  `<page>-history-<year>`, which has the page as its `parent` too.
- **The page's last line links each of its histories**: `History: [[<page>-history]]`. Each history has the page as its
  `parent`. `pinax review` lists one that its page does not link to.

## Rewrite vs. append

`pinax new` writes a skeleton for the page's kind. The section comments are not decoration: each
says whether it is **rewritten in place** or **appended to**, and that distinction is the whole
point. Without it, "current state" sections accumulate — a page ends up carrying both
`## Where it stands (June)` and `## Where it stands (July)`, and grows without bound.

The recurring shape, across kinds:

- **The opening** under the H1 — what this is, what "done" looks like, and where it stands (above).
  Rewritten. Priority does **not** belong here as bold prose; that's what `attention` is for.
- **Why this exists / Context / The line I hold** — the rationale, written once **so it isn't
  re-litigated**. This is the highest-value thing a page does. Touch it only if the premise changes.
- **Current state** — *rewritten in place*, with a stamp of what you actually checked and when
  (mirrored into `verified`).
- **Decisions** — *appended*, dated, each with its reasoning and consequences. Superseded entries
  stay, struck through, pointing at what replaced them, until the page is too long: then they move to its history.
- **Open** — questions, risks, blockers. This section should **shrink**; delete lines as they close.
- **Tracker** (optional) — the external issues this page follows and the channel it is driven in: **links and
  stable identifiers only, never status**. See the stanza shape in `tracker-standings.md`. One of the five
  sections where naming a status is permitted, because quoting the tracker is the section's job.
- **Drift** (projects tracking an external doc) — where the doc, the tracker and the code disagree.
  Exempt from the state-reading rule for the same reason: the disagreement cannot be recorded
  without quoting both sides.
- **Execution log** (optional) — *appended*, dated: a record of operations **actually performed**
  ("2026-09-17 — steps 2 and 4 done; nothing else touched"). A past action, not a present reading,
  which is why it is exempt from the state-reading rule and why it is never rewritten. Keep it for
  a page driving a multi-step change through another system; move it to the history when the change is over.
- **Milestones** (a goal, initiative, project or area) — *appended and checked off*, with
  `pinax milestone` (read `goals.md` first, for its codes too): `- [ ]` lines that `review` counts at read time and never writes back.
- **Wins** (optional, on an area page — a career area, typically) — *appended*, dated, each with
  its evidence link: what you delivered, written while it's fresh, for the review or negotiation
  where you'll need it. Exempt from the state-reading rule: "merged PR #812" is the record itself.

Delete the sections a page doesn't need. An unfilled section is worse than an absent one.
