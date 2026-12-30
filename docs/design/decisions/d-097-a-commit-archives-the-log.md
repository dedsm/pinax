---
status: accepted
date: 2026-12-30
---

# D-097: A commit that adds an entry to the log archives what is past its limit

## Context

`log.md` past 400 lines was told by `pinax health`, and somebody ran `pinax rotate-log` and committed what it moved. ST255 asks
that who keeps a store never has to think of it: Pinax moves the older entries when it commits. Commits read only Capture's `log`,
and what stays, what moves and how an archive is written is Capture's `rotate`.

## Decision

Commits reads Capture's `rotate` beside `log`: `reads` gains that surface, and `owns` names when a commit archives. The rule of
what moves stays Capture's, one for the command and the commit. The step sits in the one place where `pinax commit --log` and the
web app put an entry into the log (`Change::enters`).

- It archives when the commit adds an entry, the log is then past the limit, and the log that was committed and the file are the
  same. Each archive it would write is as it was committed too, and not staged. Otherwise the commit is made as before, says
  nothing, and the next one that finds none of that archives.
- An archive that cannot be read is no reason to refuse a commit: it is made, and `pinax health` still tells of the log.
- The files are written as any other the commit writes: the archives, then the log, each looked at again just before. When git then
  refuses the commit they are put back. If another program wrote to the log in that moment, its text stays and the entries that had
  moved go back under those that had stayed; from an archive it wrote to, those entries alone are taken out.
- An undo adds no entry, so it archives nothing and leaves the archives as they are, and so do the manual's steps that take back
  an older commit: an archive put back without its log would lose what had moved. `pinax sync` writes its entry by itself and is
  as it was.

## Rejected

- **`pinax commit` runs the command after the commit, in a second one.** The log would be past its limit in between, and a store
  would have a mechanical commit more for nothing.
- **A function in Capture's `log` that calls `rotate`.** It would keep `reads` as it was, and hide what Commits now depends on.
- **The composition root rotates before it commits.** The command and the web app would each do it, outside the index held.

## Costs

Commits reads one more module of Capture's. In a store whose log was archived before, a page that an archived line links by its path
has more lines in its history than when it was last seen, so `What changed` lists it once, until it is opened. A commit that archives rewrites the archive of each year it moves entries to, whole.

## Reversal

If entries are ever kept one file a year from the start, nothing is left to move, and this goes with `rotate-log`.
