---
status: accepted
date: 2026-12-26
---

# D-072: dstask's import and the field's old name are gone

Amends D-042 (its section on dstask), D-045 (the old name of `task_tag`), D-060 (points 5, 6, 7 and 9: the import) and D-068 (points 2 and 3).

## Context

D-060 kept one reader of dstask's files, to bring its tasks into a store once. D-068 kept one table of a field's old name, `dstask_tag`, read as `task_tag` until
`pinax sync` renamed it. Each served one move, made once in each store. On 2026-12-26 it was said that every machine has run `pinax sync` and then `pinax task import`.
Pinax has no users yet, so nothing it landed is owed a migration (AGENTS.md, "What defines Pinax").

## Decision

1. **`pinax task import` is gone**, and with it the dstask adapter, its context in the declaration, the port `TasksElsewhere` and `serde-saphyr`, which read YAML for it alone.
   The tasks' context no longer owns importing one. The fields an import brought stay in the tasks' files, and `pinax task show` prints them.
2. **`dstask_tag` is no field.** Pages owns no old name of a field, no reader knows one, and the sync renames nothing and makes one commit. The check and the gate
   say of the key what they say of any near miss.
3. **What cannot be rewritten is still read, for good**: the message of the person pages' commit in a store's history; the reference `dstask:<id>`, in history and in
   what people wrote; and dstask's name in the lines Pinax generated in a meeting and a review, which must be told from a person's own.

## Rejected

- **Keeping both for a store that has not made the move.** None is left, and each change of the sync, the check, the gate and the tasks would go on carrying them.
- **A table of old field names, left empty for the next rename.** It would serve nothing now, and the next rename may need something else.

## Costs

A store restored from before the move has its `dstask_tag` refused by the gate until someone renames it by hand. Tasks still in dstask are added by hand, or brought in by a Pinax
of before this change.

## Reversal

A store found that has not made the move, with more in it than a person would rename or add by hand.
