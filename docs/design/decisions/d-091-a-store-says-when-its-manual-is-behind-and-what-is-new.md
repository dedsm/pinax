---
status: accepted
date: 2026-12-30
---

# D-091: A store says when its manual is behind, and what is new

Amends D-077 (point 2: a release keeps the notes it gathered).

## Context

`pinax sync` is asked for only when the store's format number is behind, 23 for a long time. The manual in the store, which
agents read, changed about a dozen times without it, so that a store goes on with old instructions and nobody is told.
Sync does not touch what the owner wrote either: in a store in use, a line of its own to search with another program kept
agents from `pinax find` after the manual had it. Both were agreed on 2026-12-30,
and that a sync also tells what is new in Pinax, with how to get it.

## Decision

1. **What is behind is told by comparing**: the manual's files in the store with those of the Pinax that runs. No number is
   raised by hand.
2. **Sync records which Pinax it was**, in a file of the store, `.pinax-synced`: the version, and the date of the source it
   was built from, which orders two builds of one version. An older Pinax says that this machine is to be brought up to
   date, and does not put its older manual back.
3. **Pinax only tells.** A sync is a commit in the store that is pushed, and is run by a person or on their word.
4. **After a sync the agent reads what the owner wrote against the new manual**, and proposes. Sync names the files; which
   line disagrees is judged by who reads, since no program can tell.

5. **A sync tells what is new, each thing once**, from the notes each story writes (D-077). A new thing's note says how to get
   or try it, or it is refused. Which were told is kept in `.pinax-synced`, by the notes' own names. So the
   pull request of a release no longer deletes the notes: it moves them, under their names, into a folder of the release
   beside those still to come, and the changelog is written from them as before. Those of the releases before this are gone,
   and are told to nobody.

What of the map changes. Store lifecycle owns `.pinax-synced`, the order of two Pinaxes, whether the store's manual is
behind, and which notes a store was told; its part `version` offers the first three to Attention, which reads it already and
gives the token its place, and how many notes wait with them. A new part, `notes`, offers which those are, the text a sync tells them in and
how one note is read, to the binary alone: its sync, its health and the check of the notes. The sentence and its remedy are Store lifecycle's, since a check and
a refused sync say them too. Documentation goes on owning the notes and the changelog, and offers the notes by a new surface, `notes`; Store lifecycle
reads it, and its crate embeds them, as the web server's does the web app's `dist`. Build and verification gives each build the date of its source,
and its workflow moves the notes. The acceptance tests run towncrier too, through that workflow's own steps and the check of the notes. A release's build has the date while it compiles. With Nix a placeholder is compiled in and
the date is written over it in a last step of its own: the date moves with each commit, and a build given it would compile
Pinax again at each, on every machine, and find nothing in the binary cache.

## Rejected

- **Raising the format number with each change of the manual**: it says what a store's files are, and it was not raised.
- **Syncing at the end of a rebuild**: a commit and a push nobody asked for, refused when anything is not committed.
- **A second line in `.pinax-version`**: an older Pinax would read the store as unstamped.
- **Looking for words such as `rg` or `git commit` in the owner's files**: a rule for one case, with false alarms.

## Costs

A file more in the store; about twenty small files read where health is told. A Pinax older than this one knows nothing of
the record, and can still put its manual back.

## Reversal

If the manual were read from Pinax and not kept in the store, none of this would be needed.
