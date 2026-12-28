---
status: accepted, amended by D-067 (the file system adapter lists the store's files), and by D-082 (every link is left out, wherever it leads)
date: 2026-12-15
---

# D-006: Write sets reach the store through the kernel's StoreWriter; the git adapter lists and walks the store's files

## Context

E41 builds the first writer, `pinax normalize`. Pages computes what to write as a value (`normalize::WriteSet`,
the "write-set" of the glossary), and something must apply it to the working tree. The declaration gave the kernel
one store port for reading (StoreFiles) and none for writing, and every non-adapter crate's `clippy.toml` bans
`std::fs` ("the file system is reached through a port, implemented by the fs adapter"), so the composition root
cannot write a file itself.

The same epic implements pages' PageUniverse in the git adapter, as the declaration's `[[port]]` table assigns it
("git (ls-files cached+others+exclude-standard, walk fallback)"). That makes the git adapter stat the store's files
and walk the store when git cannot say, more of the file system than its `uses` named (`.git/pinax`). The review of
E41 (architecture, R8 and R9) found both missing from the declaration.

## Decision

- The kernel owns a second store port, `StoreWriter` (`write(path, bytes)`), beside StoreFiles: the one way a write
  set reaches the working tree. The fs adapter implements it on disk and the kernel keeps an in-memory version in
  `MemoryStore`, as for StoreFiles. A context computes its write set as a value and never writes; the composition
  root (and later Commits) applies it through the port.
- The git adapter's `uses` names the store's files PageUniverse lists and its walk. The walk lists every file; which
  of them are pages, and that hidden directories and `tmp/` hold none, stays `pages::discover`'s alone.
- A file whose link leads out of the store is no file of PageUniverse's, so no writer reaches out of the store
  through a link (a departure from brain, recorded in the glossary's Normalize section).

No context, read, surface or published part changes; the declaration's `owns`, `implements`, `uses` and `[[port]]`
entries are brought up to what the code does.

## Rejected

- **A write method on StoreFiles.** It would make every reader a writer by type, and StoreFiles' rule (ciphertext is
  never handed over) is about reads.
- **A Pages port implemented by the fs adapter.** The fs adapter would read pages' ports, a new read in the
  declaration for what every writer context needs alike; the kernel is where shared ports live.
- **The composition root calling the fs adapter's own method.** It works, but it is the file system reached without
  a port, which the generated lint text says never happens.
- **Pruning hidden directories and `tmp/` in the walk.** Faster without git, but it keeps the rule in two places;
  the walk runs only when the store has no `.git` or git fails.

## Costs

One more trait in the kernel and its in-memory version. A store walked without git also reads its hidden
directories' entries (they are dropped by `discover`).

## Reversal

A writer that must apply a write set atomically (several files or none, as Commits' write set will) may want the
port to take the whole set rather than one file; that changes the port, not where it lives.
