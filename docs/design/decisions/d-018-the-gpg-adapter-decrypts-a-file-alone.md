---
status: accepted, amended by D-102 (the first start lists the secret keys that are here)
date: 2026-12-19
---

# D-018: The gpg adapter decrypts a recipient file alone

## Context

The declaration gave the gpg adapter the surface `colons`: a parser of gpg's `--with-colons` key listings, for
brain's `_resolve_gpg_key` (brain.py 12775–12807), which `brain init --gpg-key K` runs to pick the primary key's
fingerprint and to check that K can encrypt before `git-crypt add-gpg-user`. ST23 was to build it. Before ST23's red
step, the story was narrowed (2026-12-19): the gpg adapter runs `gpg --decrypt` on a recipient file, for the unlock
with a GPG key and for `pinax encrypt --verify-key`, and nothing else. git-crypt resolves and checks the key it
encrypts to itself, so a second resolver in Pinax would only repeat it (AGENTS.md rule 10).

## Decision

- The gpg adapter's surface is `cli` (`crates/pinax-gpg/src/cli.rs`, `GpgCli`), as the git-crypt adapter's is: gpg
  found as PINAX_GPG > the path the build baked in > PATH, run as `gpg --quiet [--batch] --decrypt` with a recipient
  file's bytes on its stdin. The Keyring port it implements has the one method, `decrypt`.
- No colon listing is parsed anywhere. ST24's `--gpg-key K` (or git's `user.signingkey`) goes to `git-crypt
  add-gpg-user` as given, and git-crypt's own failure is reported.
- Encryption's published output gains `lock.rs`, `repoint.rs`, `keys.rs` and `filters.rs`, which hold the text
  `--lock`, `--repoint`, `--verify-key`, the unlock's GPG refusals and the filter's refusal print (rule 7's
  bookkeeping, D-005).

## Rejected

- **Keeping `colons` as the module's name.** The module would hold no listing, and the name would mislead every
  reader of the map.
- **Porting `_resolve_gpg_key`.** Its checks are git-crypt's: `add-gpg-user` refuses an unknown key, an ambiguous
  one and one that cannot encrypt. Brain's wording of those refusals is lost; nothing parses it.

## Costs

`pinax init --gpg-key` words a bad key as git-crypt does, not as brain did, and a signing subkey given with `!` is
git-crypt's to read. One map change.

## Reversal

If git-crypt's refusals prove unclear to the people who meet them, or Pinax needs a key's fingerprint before
git-crypt runs, a listing parser returns as a module of this adapter, by a decision of its own.
