---
status: accepted
date: 2026-12-24
---

# D-051: The day's page groups what Attention ordered

## Context

The day's page stands in groups, two lists and a calendar that no `pinax.day` document holds. A first build worked out
again, in Views, why an item needs the person, and its answer differed from the pick's.

## Decision

1. **Attention owns why and in what order.** `briefing` hands over, beside the picks, every item no pick shows with its
   reason, in the pick's order, a focus with no next step included.
2. **Views owns the day's page**: which group a reason and a due date put a row in, the seven days of `Soon`, the two
   lists and their order, and what of the pages, tasks and review cycles is `Coming up`. It words each, and the browser
   only lays it out.
3. **The ids of items are their owners'**, exposed where Views asks whether an entry already stands in the sheet.

## Rejected

- **The groups in `pinax.day/2`**: nothing that reads the document asks for them, and a key is owed to every reader.
- **Reasons read off the sections in Views**: the copy this record replaces.

## Costs

The briefing carries the items it did not pick.

## Reversal

A second reader of the groups, which would move them into the document.
