---
status: accepted
date: 2026-12-20
---

# D-033: The log's file names are the kernel's, and the activity clock no longer reads Capture

Amends D-013 (its read of Capture's `log`; its reads of Links stand).

## Context

The activity log's file name (`log.md`) and its archives' folder (`log-archive`) were written in four places: Capture's
`log::LOG` and `log::ARCHIVE_DIR`, which the activity clock read under D-013 and the commit's log path read through
`log::path`; a copy of each in the link lint's exempt files (Links); and the folder again in the kernel's
`MESSAGE_BUCKETS`, the commit message's buckets. Rule 4 asks for one source. The kernel's message language cannot read
Capture, which reads the kernel, so one source that all of them read has to sit in the kernel. The store's files are
already the kernel's published `files` part through `store.rs`.

## Decision

The kernel's `store` module declares `LOG_FILE`, `LOG_ARCHIVE_DIR` and `log_path()`. Capture, the link lint, the
message buckets, the activity clock, the commit and the composition root take the names from there; Capture keeps what
the log holds and how it is written (entries, insert, slices, rotation), and no copy of the names stays outside the
kernel. The text a person reads that names the log (messages, help, the scaffold's manual) is unchanged.

The declaration's reads change for Activity alone: it reads the kernel's `store` and no longer reads Capture, whose
crate it no longer depends on. Commits and Lifecycle still read Capture's `log` for its entry and insert. The kernel's `owns` names
the log's file names; nothing else in the declaration changes.

## Rejected

- **The names in Capture, the kernel's buckets keeping a copy.** The kernel cannot read Capture, so the message
  buckets would keep a second copy of the folder, and the link lint would read Capture for two strings.
- **A kernel module of its own (`log`).** It would add a surface to the map for two constants and a path; the store's
  files are already `store`'s published part.

## Costs

The kernel names one more of the store's files, as it names `CRYPT_HEADER`'s; Activity reads one more kernel module.
No generated file changes: the `clippy.toml` bans come from `uses`, which this leaves as it was.

## Reversal

If the log moves out of the store's root, or the archives' layout becomes Capture's to vary, the names go back to
Capture behind a function every reader calls, and the kernel's buckets take the folder from a reader of their own.
