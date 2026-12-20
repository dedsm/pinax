---
status: accepted
date: 2026-12-20
---

# D-023: Workspaces reads the page schema, and only what it uses

## Context

ST30 builds the Workspaces context (brain.py 13359–13762). The declaration gives it Pages' `page`, `rules` and
`resolve`: the page as a value, and the store's pages read with their frontmatter. Every answer it gives also turns on
what the page schema says of a page: a page claims nothing when its status is `done` or `archived` or it lies under
`archive/` (`_claims`, `cmd_track`); `where`'s suggestions pass over those, a MOC and the shapes catalogued elsewhere
(person, org, event, digest, series: `_ws_suggest`'s `is_catalogued_elsewhere`); and its areas are the pages of kind
`area` in a live status (`LIVE_STATUSES`). Each of these is declared once, in Pages' `schema` (`Status`, `Kind`,
`Bucket`, `ShapeTag::catalogued_elsewhere`, `LIVE_STATUSES`), which the declared reads do not reach.

The declaration also gives it what the built context never reads: the kernel's `clock` (the CLI hands it today's date),
Pages' `rules` (its two rules are its own) and Config's `resolved` (it is handed the switch in force, `switches`).

## Decision

Workspaces reads Pages' `schema` beside `page` and `resolve`. Its claims, suggestions and areas name the statuses,
kinds, bucket and shapes through the schema's own values. The reads it does not use are dropped: the kernel's `clock`,
Pages' `rules` and Config's `resolved`, so the declaration says what the crate reads and a later need for one of them
is a decision of its own. Nothing else in the declaration changes.

## Rejected

- **Workspaces' own names for them** (`"done"`, `"archived"`, `"archive/"`, `"area"`, the five shape tags). A second
  copy of the schema's names, which rule 4 forbids and which would drift from the schema's when it changes.
- **The composition root judging each page first** (live, finished, catalogued elsewhere) and handing Workspaces the
  verdicts. What a claim is and which page may make one would be split between the root and the context that owns
  claims, and every caller (where, track, ignore, check) would repeat the judging.

## Costs

Workspaces depends on one more Pages module; a change to the schema's statuses, kinds or shapes reaches the claims, as
it should.

## Reversal

If Pages comes to publish the verdicts themselves (a page's liveness, whether it is catalogued elsewhere) on `page`,
Workspaces reads those and this read is dropped.
