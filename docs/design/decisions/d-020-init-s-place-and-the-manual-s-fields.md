---
status: accepted
date: 2026-12-19
---

# D-020: Init's place is the git adapter's, and lifecycle reads the field registry

## Context

ST24 builds `pinax init` and the manual it ships (brain.py 12808–12880 `cmd_init`). Two of its steps reach past
what the declaration said.

- Init makes the new store's directory, and when a later step fails it removes what it made: the directory whole,
  or what it holds when it was there, empty, before (brain's `dest.mkdir`, `shutil.rmtree`). It first asks whether
  the place is free or an empty directory. The declaration gives lifecycle one port for this, RepoSetup, whose
  adapter is git's, and the git adapter's `uses` names the file system only for `.git/pinax`, the files a page
  universe lists, the working copies the staged reads compare and `info/attributes`.
- The epic has lifecycle build the manual's fields table "from pages' schema". The field registry (`FIELDS`: each
  field's kinds, shape tags, bounds, choices and meaning) is the Pages context's `fields` module, not `schema`, and
  lifecycle's reads of Pages name `normalize` and `schema` alone.

## Decision

- The git adapter's `uses` gains `file system (the new store's directory: whether it is free or empty, made, and what
  init made in it removed when a later step fails, D-020)`. RepoSetup (`place`, `create`, `signing_key`, `remove`) is
  implemented in `pinax-git`'s `setup` module, beside the `git init -b main` it runs in that directory.
- Lifecycle's reads of Pages gain `fields`: lifecycle builds the `statuses` table (each choice field's values) and the
  `fields` table (the fields beyond the frontmatter block) from the registry.

Nothing else in the declaration changes.

## Rejected

- **A second lifecycle port, implemented by the fs adapter, for the directory.** The place, the repository made in it
  and its removal are one step of init's; split across two adapters, the root would sequence a directory port and a
  repository port for one outcome, and the map would gain a port no other procedure uses.
- **The directory made and removed by the composition root.** The root reaches no file system (its clippy.toml bans
  it), and should not.
- **The fields table contributed by Pages (a ManualTable of its own).** Pages does not read `manual_table`, so that is
  a change to the map as well, and the epic gives the field and status tables to lifecycle.
- **A copy of the field list in the manual's templates.** A second copy of the registry, which rule 4 forbids.

## Costs

One more reach of the file system in the git adapter, declared where a reader of the map sees it: a recursive
removal, bounded to the directory init made, or the entries init made in an empty directory it was given. One more
module of Pages that lifecycle depends on.

## Reversal

If init comes to make the store through a program that makes and removes its own directory (a `git init` that could
undo itself), the adapter's reach is dropped. If the field registry moves into `schema`, lifecycle's extra read goes.
