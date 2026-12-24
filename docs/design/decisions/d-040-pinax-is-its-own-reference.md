---
status: accepted
date: 2026-12-24
---

# D-040: Pinax is its own reference

## Context

Pinax was built to do what brain did, so AGENTS.md made brain the answer whenever a story was silent, stories cited
brain.py's lines, and the loop's briefs and reviewers read them (D-024, D-028). That work is over: parity was reached,
both machines run Pinax, every store has moved, and brain was removed from nixos-config on 2026-12-21. The path the
rules and the loop's config give holds nothing now. Brain's name is in some 700 lines of the crates, about 570 of them
comments, 315 of the tests and 132 of the glossary, whose store format is defined as brain's with changes.

## Decision

1. What Pinax does is defined by the glossary, the black-box tests and the decision records. A story says what changes.
2. The glossary is made whole, and everything that leaned on brain goes with it in one story: the rules and the loop,
   the adoption, and the comments, names and help.
3. What a store's history holds stays recognised for good: brain's commit messages and trailer, the fixed files it
   released, and its untouched `PERSONAL.md`. History cannot be rewritten, and without them the activity clock would
   count brain's mechanical commits as work and the checks over history would refuse a store's past.
4. The declaration changes with the build. `[project]` loses `adopts` and `parity`: A2 is equality, always, which the
   declaration already meets (tried 2026-12-24). Store lifecycle loses the module `adopt` from its surface, its owned
   adoption, the published path that names it, its reads of Links and Commits, which only the adoption used, and the
   `migrations` it lists and never had; the modules it named and never read (Pages' `normalize`, Encryption's `filters`
   and `keys`, Capture's `inbox`) go from its reads; it owns the recognition of brain's untouched `PERSONAL.md`. The
   `owns` of Kernel, Pages, Links, Encryption, Activity and Meetings say what each owns in Pinax's terms; the brain
   forms that Kernel and Encryption recognise stay theirs, and Links' brain marker goes, every adopted store's pages
   having been rewritten.
5. Finished stories, the decision records and the proposals list keep it: they are the record of why.

This replaces what D-024 and D-028 say of brain's cited lines, D-003's "Brain is the reference for the function" and
its settling of a library's difference by parity (the glossary settles it), D-004's relaxation before parity, D-001's
item 10 (the moves an adoption reports), the adoption in D-039's item 2, and the variable D-030's item 9 has a build
session start with, now `SKIP_PINAX_HOOK`. The rest of each stands. D-025 is superseded whole.

## Rejected

- **Restore brain.py somewhere as a reference.** It would answer questions about Pinax with another program's
  behaviour, which already differs on purpose in many places.
- **Drop the recognition of brain's forms too.** It is a few lines, and without them every adopted store's history
  reads wrong.
- **A check that refuses the word.** Once nothing speaks of brain there is nothing to copy it from, and the check would
  itself be the last thing naming it.
- **Clean each file when a story next touches it.** Some would never be, and each story would carry an edit that is not
  its own.

## Costs

An edge case the glossary and the tests do not cover has no answer to look up: it is decided and written down when it
is met. Brain's source stays in the history of nixos-config, for a question about an old store. A brain store found
later cannot be adopted by a new Pinax; an older build of it can.

Sync takes a store at the CLI's own format, or one never stamped, which it leaves so. No step of it writes the stamp:
the one it had could not be reached once the adoption was gone. The change that raises the store format brings that step back with its
migration. Until then `check` and `health` tell a store stamped below the format to run `pinax sync`, and sync refuses
it and says why.

## Reversal

A store found still on brain brings nothing back: Pinax as it was before the removal adopts it.
