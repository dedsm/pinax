---
status: accepted, amended by D-040 (item 2: no adoption)
date: 2026-12-24
---

# D-039: Nothing is kept for the discarded interface

## Context

Brain had an interface in herdr, discarded before Pinax. D-001 kept some of what served it, empty or unused, until an
interface of Pinax's own was decided: `actions` as an always empty list (item 1), brain's `ui.*` settings accepted with
a warning (item 5), Neovim in the package for an edit command that was never built (item 7). The rewrite also carried
`capture --from <VIEW>`, the day's `badge`, the `session.agent` setting and a `modules` part in commit messages, which
nothing in Pinax reads. A web interface is now being designed, from the start rather than from the old one.

## Decision

1. All of them are removed. The four contracts that lose a key go up a version (`pinax.day/2`, `pinax.series/2`,
   `pinax.prep/2`, `pinax.reviews/2`).
2. `pinax sync` removes `ui` from a store's `pinax.toml`, on a v23 store and in an adoption. It is the one edit sync
   makes to that file, which is otherwise its owner's.
3. The store format stays v23: a store without the settings is one every v23 CLI already reads, so no machine is made
   to update by another's sync.
4. `local.toml` is outside the store, so sync names what to delete there and never writes it, as D-001's item 10 has it.
5. A part of the published language arrives with the first thing that uses it. What the web interface needs is
   specified with the interface.
6. Until they are cleared the old names do no harm: `ui`, and `session` in `local.toml`, are ignored with a warning
   that says what removes them, and the file's other settings hold. Configuration holds the two names, once, for that
   warning and for sync, which already reads it. They are the migration's, and go with it.
7. The declaration changes with the build, no context, read or surface among it. In Configuration's `owns` the
   registry's `retired` becomes the names a store or machine file is cleared of; Capture's `owns` loses the key `from`;
   Views' names the four contracts at version 2; the port `Editor`, never built, goes.

This replaces items 1, 5 and 7 of D-001; its others stand.

## Rejected

- **Keep them until the web interface is designed.** Its needs are not the old one's; a placeholder is text every
  reader of the output, the settings and the manual has to discount meanwhile.
- **A store format v24.** It would make every other machine refuse the store until rebuilt, for a removal the older
  CLI does not notice.
- **Make the old names errors at once, as any unknown key.** An error in `pinax.toml` puts the whole file at its
  defaults and refuses every commit, while sync refuses a store with uncommitted changes: a store with `[ui]` and one
  edited page would be sent from each command to the other. In `local.toml` it would turn notifications back on.
- **Leave the owner to delete `[ui]`.** It is one more chore for a setting Pinax itself used to accept.

## Costs

A program that reads the four contracts must accept their new version; none is known. Two names Pinax no longer has stay
in Configuration while a store or a machine may still hold them.

## Reversal

The names, their warning and sync's step go together once no store that held the settings is left. A removed part comes
back only with something that uses it, in that story.
