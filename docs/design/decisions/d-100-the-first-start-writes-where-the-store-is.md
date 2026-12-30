---
status: accepted
date: 2026-12-30
---

# D-100: The first start writes where the store is

Amends D-093, under which no command wrote `local.toml`.

## Context

The app's first start lets a person keep their store in a folder of their choice. Every command, the app and the reminders find a store that is not in `~/pinax` by the key
`store` of `local.toml` (D-093). Who opens no terminal cannot write that file, and a store that only the app's window knows would be lost at its next start.

## Decision

Pinax writes `store` in `local.toml` when, and only when, a person chooses another place than the one it says, on the first start's screens. The rest of the file stays as it is, comments included, which
the library that edits TOML in place gives. Configuration owns the file and the key: its port `MachineConfig`, which reads, gains that one write, and the file system adapter implements it.
`pinax uninstall` leaves the file, and says that it holds settings, no longer that the person wrote it.

## Rejected

- **`~/pinax` alone, with no choice.** Simpler, and it was approved that the place can be chosen.
- **A file of Pinax's own beside it.** Two places would say where the store is.

## Costs

A file a person writes by hand is now also written by a program, once.

## Reversal

A second key a screen has to write: then what writes settings is settled as a whole.
