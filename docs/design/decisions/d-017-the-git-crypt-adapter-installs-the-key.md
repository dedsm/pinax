---
status: accepted
date: 2026-12-19
---

# D-017: The git-crypt adapter reads and installs the key file

## Context

ST22 builds `pinax encrypt --unlock` (brain.py 13071–13248 `_encrypt_unlock`, 12918–13019 `_resmudge`). An unlock
reads the key file `--key-file` names, checks it, and installs it as `git-crypt/keys/default` in the store's git
directory: written to a file beside it, readable by its owner alone, then renamed over it, so a failed unlock never
leaves half a key; and it replaces each working file it decrypts with its plaintext. The declaration gave the
git-crypt adapter `uses = ["git-crypt", "processes", "flock (.git/pinax/unlock.lock)"]`: no reach of the file system,
while the first build read and installed the key there and wrote the working files there too, beside D-006's
StoreWriter, which has no writer reach out of the store through a link. The general review of ST22 found it (R15);
adapters have no clippy.toml, so no check could.

## Decision

- The store's working files an unlock decrypts are written through the kernel's StoreWriter (D-006), which gains
  `replace`: the file replaced whole, its mode kept, never through a link that leads out of the store. The fs
  adapter implements it; the git-crypt adapter writes no working file.
- The git-crypt adapter's `uses` gains `file system (the key file --key-file names, and the key an unlock stages and
  installs as git-crypt/keys/default in a git directory, D-017)`. The key is git-crypt's file, in git-crypt's place,
  beside the runs of git-crypt that read it, as the unlock lock in the same git directory already is. Nothing else
  in the declaration changes.
- The process toolkit's `uses` gains `file system (whether a program named by its path, or on PATH, is an executable
  file, D-017)`: an unlock names git-crypt by its absolute path in the filter, so `Tool::locate` stats each
  candidate. Its `is_executable` is the one test of an executable file; the git adapter's crypt state calls it in
  place of its own copy.
- The command line's stdin entry gains whether stdin is a terminal (D-011's ledger), which the auto-unlock's
  pinentry check reads (ST22's architecture review, R15-R17).

## Rejected

- **The key through the fs adapter.** The fs adapter's files are the store's working tree and the machine's
  configuration; a key under a git directory, with its owner-only mode and its rename, is neither, and the
  StoreWriter would have to learn paths outside the working tree.
- **Handing the key to `git-crypt unlock <file>`.** git-crypt then checks nothing first, and brain's checks (a key
  that decrypts no file of the store is never installed) would be lost.

## Costs

One more reach of the file system in an adapter, declared where a reader of the map sees it; one more method on the
StoreWriter port.

## Reversal

If git-crypt comes to install a key it has checked against the store itself, the adapter hands it the file and the
reach is dropped.
