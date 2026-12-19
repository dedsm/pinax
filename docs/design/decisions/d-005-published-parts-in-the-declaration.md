---
status: accepted
date: 2026-12-15
---

# D-005: Each context of the declaration names the parts of the published language it owns

## Context

AGENTS.md rule 7 pins the published language: a change to a command, flag, exit or refusal code, store file,
contract or hook protocol updates the glossary. The build loop's brief enforced it before a line was written (until E65, D-010): an epic
whose Files changed the published language and left out `docs/design/architecture/glossary.md` got a gap (S16 AC2,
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
`published` key: a list of `{ part, paths }`, the part one of a closed set (archcheck's `Part` enum, which also gives
each part's words and the list of them all that the loop's table carries; see "Amended" below), the paths globs within
the context's own `paths`. `[project]` names the glossary (`glossary`).
archcheck holds the published paths to their context under A1: a glob, read with each wildcard a plain name, and every
file it matches, must belong to that context alone. So a part is owned where its code is, and a row naming a path no
context declares, or a path across contexts, cannot be written.

archcheck derives the loop's table from the declaration: `.claude/skills/pinax/loop/declaration.json`, the glossary
and each context's id, name, paths and published parts, written by `archcheck --write` beside the clippy.toml files
and checked under A5 as they are (missing or different fails `scripts/dev check`). The loop's brief read that table
for the contexts an epic's Files reach and for the glossary gap until E65 (below); `config.json` loses its `published` table and its
`declaration` key, and the loop loses its TOML reader. The table sits in the loop's folder so it is read as the
loop that runs has it (`origin/main`'s), like `config.json`: a branch never changes what judges it.

Amended by D-010 (E65): epics no longer list Files. The table also gives each context's crate and its ports (those its
`ports` key lists and those a `[[port]]` entry defines in it, each with the context that defines it); the story reader
holds an epic's Contexts line to its names, the brief reports the contexts an epic declares (not those its Files
reach) and computes from the table what the builder reads first, and the glossary gap is found on the diff, by the
gate and the general reviewer's brief, as a fact rather than a gap in a list of paths.

## Amended (E54)

The review of this change with the architecture lens, run after it landed, found the declaration short of what the
glossary pins and archcheck too lenient to keep it so. E54 amends the decision:

- **The parts express everything the glossary pins.** Besides `commands`, `exit-statuses`, `refusal-codes`, `files`,
  `contracts`, `hook-protocol` and `test-seam`, a context may publish `output` (text and `--json` output pinned
  outside the contracts: the version line, the encryption state, the `--json` shapes of q, where, activity…),
  `messages` (the commit message language: mechanical subjects and trailer, the gate's mark `pinax-gate:`) and
  `environment` (the `PINAX_*` variables). archcheck's table lists every part with its words (`parts`), so neither the
  loop's README nor the tests keep a copy, and the checkout's test holds that each part has a context publishing it.
  AGENTS.md rule 7 names the same parts.
- **A part may be split between contexts, and an adapter may publish.** A part is a kind of fact, not one owner's:
  the exit statuses are the kernel's codes, the cli's mapping, the gate's verdict and attention's health and notify
  rules; a file's format may be a core context's while its place is an adapter's (the activity cache: activity and
  the git adapter; the notify ledger: attention and the fs adapter; the unlock lock: the git-crypt adapter). Each
  context publishes the paths of its own that hold its share.
- **A published glob names files.** A glob that matches no file of the tree would let a rename or another module
  layout silence the glossary gap. As D-004 treats a read, it is a note while what it names is not written yet, the
  context's crate or a module its `surface` declares (the kernel's `message`, the fs adapter's `ledger`, the git
  adapter's `activity_cache`), and an A1 crossing once that is written, or at once for a context with no crate. A
  module renamed while its old name stays in the surface would read as not written yet; the imports of its new name
  then cross A3 until the surface is changed, which is a change to the declaration. A context whose crate is not
  written yet publishes paths in modules its surface declares, so the slice that first writes the crate is not held
  to every module at once.
- **The declaration refuses what it would otherwise drop.** A context's keys are all known to archcheck (those it
  judges, and `owns`, `implements`, `ports`, `switch`, kept for their readers): any other key is refused, as an
  unknown part is, so a misspelt `published` is never read as none; a `reads` row is held the same way. The glossary `[project]` names must be a file of
  the tree (A1).

## Amended (E64)

Builders rejected findings that asked them to name a published output file in its context's part, reading AGENTS.md rule
1 as if every edit of the declaration were a change to the map; so the declaration drifted, and the glossary gap, which
sees only the files a part names, could not see the rest (`crates/pinax-pages/src/py.rs`, behind the frontmatter's bytes
and a finding's text, is in no part still: naming it is the epic's whose finding asks for it). David drew the line in
accepting the second retro's P31:

- **The map** is all the declaration says, the one exception below aside: the contexts, their paths, `owns`, `reads` and
  `uses`; their `surface`, `kind`, `pattern` and `crate`, which archcheck enforces (A3's imports, A4 and A5's adapters
  and their bans); and their `ports`, `implements` and `switch`, which archcheck keeps for their readers and which
  declare the hexagon's ports and switches to them. Changing it still takes a decision record, in the same change, and a
  second reviewer (AGENTS.md rule 1).
- **Naming a file in a context's published part is rule 7's bookkeeping**, not a change to the map: the file is the
  context's already, and the part only says which of its files hold the published language. A row the context adds for a
  part the glossary already lists, to name such a file, is the same bookkeeping (py.rs needs none: it joins the pages
  context's `files` and `output` rows, beside `frontmatter.rs` and `field_findings.rs`). It is fixed in the epic whose
  finding asks for it, beside the glossary, with no decision record.
- So that such a finding is asked for, the general reviewer's brief lists each file the change leaves in a context with
  published parts that no part of it names (the loop's table, `declaration.json`), and the reviewer judges whether it
  holds published language.

## Rejected

- **Keep the table in the loop's config, and check it against the declaration.** A check comparing two copies is
  what rule 4 says to replace by deriving one from the other.
- **Derive the parts from `owns` text.** `owns` is prose for readers; matching words in it would be a parser of
  English, and it names no paths.
- **Have the loop parse the TOML itself (E49's reader, grown to the new key).** The loop runs with no packages, so
  it would be a second TOML parser, partial, beside archcheck's real one.
- **A `published` key per part at the top of the declaration, each naming contexts.** The fact is which paths of a
  context are published; keeping it on the context keeps the paths beside the `paths` they must lie within.
- **A published glob that names no file always a crossing (E54).** Most contexts' crates are not written yet, and the
  kernel's surface declares modules to come: the declaration could not say who will own those parts until their code
  exists, and an epic creating them would get no glossary gap.
- **Every part published by some context as an archcheck rule (E54).** It would make every planted declaration under
  `tests/fixtures/archcheck/` publish every part with files to match; the checkout's black-box test holds it of the
  real declaration, from the table's own list of parts.

## Costs

E54: archcheck prints a note per published glob whose crate or module is still to come (as many as the contexts not
yet built), and the declaration's contexts must list `owns`, `implements`, `ports` and `switch` as archcheck knows them;
a new key is a change to archcheck. The workspace gains `strum` for the list of parts.

The declaration gains a key and archcheck a module (the table) and an A1 check; every planted declaration under
`tests/fixtures/archcheck/` names its glossary. A change to the declaration's contexts or published parts now also
regenerates a JSON file, as it already regenerated the clippy.toml files. The containment check judges a glob by one
sample path and the tree's files, not by comparing glob languages: a glob broader than its context in a way neither
shows (a character class, an alternation) would pass, and none is used.

## Reversal

If the loop moves to a runtime with a TOML library, or archcheck stops being built in `scripts/dev check`, the
loop could read the declaration directly and the derived table would go; the `published` key would stay.
