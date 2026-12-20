---
status: accepted
date: 2026-12-20
---

# D-027: Meetings reads what `meet` writes and what a series' state turns on

## Context

ST32 builds `pinax meet`, `mocs/meetings.md` and the day's meeting items in the Meetings context (brain.py
5332–5814, 8298–8332). Four of the facts they need belong to other contexts, in modules the declared reads do not
reach:

- **Pages' `frontmatter`.** `meet` creates a meeting page (its frontmatter as brain writes it, then the body) and,
  refreshing one, sets its `updated` and writes it back (`_plan_meet`: `Page(…)`, `plan.put_page`). The codec is
  Pages' (`serialize`); the declared `page` holds the value, never its text.
- **Promises' `task`.** The Promises region and the `promises` of `pinax.prep/1` list the open tasks tagged for the
  series' people (`_promises_region`, `_series_task_tags`): the `Task` and the `TaskRead` (ok, unavailable, off…) that
  Promises' `read`, already declared, returns, are both in `task`.
- **Links' `blanking`.** A topic or a decision is read on the page's text with its generated regions and verbatim
  spans blanked, each line kept (`_lintable(_blank_generated(text))`), as the state lint and the milestones read it:
  Links builds that value in one place (`texts`, D-009).
- **Links' `inherit`.** A series is overdue when its next meeting plus its grace days is past; the grace days are the
  series' own `grace_days`, else `meetings.grace_days` (`_series_state`), resolved as `config --page` resolves them
  (Links' `resolve`, which Promises already reads for `owed_alert_days`, D-015).

## Decision

Meetings reads Pages' `frontmatter`, Promises' `task`, and Links' `blanking` and `inherit`, beside what it read.
Nothing else in the declaration changes.

## Rejected

- **The composition root handing each in as a closure** (a lintable-text function, a grace function, the tasks as
  text), as `relocate` takes Links' claims. A closure hides the dependency from archcheck while the crate still
  depends on what it computes, and four of them would put the meaning of `meet` in the root's wiring.
- **Meetings' own frontmatter writer or blanking.** A second copy of a codec and of a blanking that must stay
  byte-identical with the owners', which rule 4 forbids.
- **The root writing the page from a body Meetings returns.** The root would then decide a meeting page's fields,
  which are Meetings' to decide.

## Costs

Meetings depends on four more modules of three contexts; a change to the frontmatter codec, the task type, the
blanking or the inheritance reaches `meet`, as it should.

## Reversal

If Pages comes to publish a writer that sets a page's body and fields as one call on `plan`, the `frontmatter` read is
dropped for it.
