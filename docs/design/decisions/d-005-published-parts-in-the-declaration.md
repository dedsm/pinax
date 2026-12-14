---
status: accepted
date: 2026-12-15
---

# D-005: Each context of the declaration names the parts of the published language it owns

## Context

AGENTS.md rule 7 pins the published language: a change to a command, flag, exit or refusal code, store file,
contract or hook protocol updates the glossary. The build loop's brief enforces it before a line is written: an epic
whose Files change the published language and leave out `docs/design/architecture/glossary.md` gets a gap (S16 AC2,
built in E48). To know which paths are published language, E48 gave the loop's `config.json` a table of its own:
each part with its paths.

That table was a second copy of what the declaration already says when it gives each context its `paths` and
`owns` (rule 4: every fact has one source), and it drifted at once. E48's review (R1) found rows naming paths no
context declares (`crates/pinax-hooks/**`, `schemas/**`, `templates/**`): an epic that changed a contract (Views) or
the hook protocol (Commits) would have got no gap. The table still left out the machine's `local.toml`
(`crates/pinax-config/src/local.rs`, `crates/pinax-fs/src/machine.rs`), which E05's docs review found missing from
the glossary. A glob like `crates/*/src/**/hook*.rs` also matched the links context's relocation hooks, which publish
nothing. E49 then read the declaration's context names and paths for the brief with a TOML reader of its own, written
in the loop because the loop runs on the host's node with no packages: a second parser of a file archcheck already
parses with the `toml` crate. The S2 retro's proposal P8, accepted on 2026-12-14, asks for one source.

## Decision

Each context of `docs/design/architecture/architecture.toml` names the parts of the published language it owns in a
`published` key: a list of `{ part, paths }`, the part one of a closed set (`commands`, `exit-statuses`,
`refusal-codes`, `files`, `contracts`, `hook-protocol`, `test-seam`, archcheck's `Part` enum, which also gives each
part's words), the paths globs within the context's own `paths`. `[project]` names the glossary (`glossary`).
archcheck holds the published paths to their context under A1: a glob, read with each wildcard a plain name, and every
file it matches, must belong to that context alone. So a part is owned where its code is, and a row naming a path no
context declares, or a path across contexts, cannot be written.

archcheck derives the loop's table from the declaration: `.claude/skills/pinax/loop/declaration.json`, the glossary
and each context's id, name, paths and published parts, written by `archcheck --write` beside the clippy.toml files
and checked under A5 as they are (missing or different fails `scripts/dev check`). The loop's brief reads that table
for the contexts an epic's Files reach and for the glossary gap; `config.json` loses its `published` table and its
`declaration` key, and the loop loses its TOML reader. The table sits in the loop's folder so it is read as the
loop that runs has it (`origin/main`'s), like `config.json`: a branch never changes what judges it.

## Rejected

- **Keep the table in the loop's config, and check it against the declaration.** A check comparing two copies is
  what rule 4 says to replace by deriving one from the other.
- **Derive the parts from `owns` text.** `owns` is prose for readers; matching words in it would be a parser of
  English, and it names no paths.
- **Have the loop parse the TOML itself (E49's reader, grown to the new key).** The loop runs with no packages, so
  it would be a second TOML parser, partial, beside archcheck's real one.
- **A `published` key per part at the top of the declaration, each naming contexts.** The fact is which paths of a
  context are published; keeping it on the context keeps the paths beside the `paths` they must lie within.

## Costs

The declaration gains a key and archcheck a module (the table) and an A1 check; every planted declaration under
`tests/fixtures/archcheck/` names its glossary. A change to the declaration's contexts or published parts now also
regenerates a JSON file, as it already regenerated the clippy.toml files. The containment check judges a glob by one
sample path and the tree's files, not by comparing glob languages: a glob broader than its context in a way neither
shows (a character class, an alternation) would pass, and none is used.

## Reversal

If the loop moves to a runtime with a TOML library, or archcheck stops being built in `scripts/dev check`, the
loop could read the declaration directly and the derived table would go; the `published` key would stay.
