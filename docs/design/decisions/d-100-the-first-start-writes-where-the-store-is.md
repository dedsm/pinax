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

Pinax writes `store` in `local.toml` when a person chooses another place than the one it says, on the first start's screens. The rest of the file stays as it is, comments included, which
the library that edits TOML in place gives. Configuration owns the file and the key: its port `MachineConfig`, which reads, gains that one write, and the file system adapter implements it.
`pinax uninstall` leaves the file, and says that it holds settings, no longer that the person wrote it.

## A setting a screen has a control for, decided 2026-12-31

The page `Pinax on this computer` has a switch for the daily look for a newer Pinax. So Pinax writes a key of `local.toml` in one more case: when a person sets that setting on a screen, and then that key
alone, by the same write of the same port. Where the file cannot be written, as one that Home Manager made, the screen shows the setting and says where it is changed. No command writes one unasked. A key that is written so is declared as any other, with its default, and a person may
still write it by hand.

## Rejected

- **`~/pinax` alone, with no choice.** Simpler, and it was approved that the place can be chosen.
- **A file of Pinax's own beside it.** Two places would say where the store is.

## Costs

A file a person writes by hand is now also written by a program, when they choose something on a screen.

## Reversal

A screen that has many settings: then what writes them, and whether they stand in this file, is settled as a whole.
