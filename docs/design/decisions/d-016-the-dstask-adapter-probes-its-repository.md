---
status: accepted, until nothing runs dstask (D-060)
date: 2026-12-19
---

# D-016: The dstask adapter probes dstask's repository

## Context

ST25 builds the task read (brain.py 6616–6647 `_dstask_repo`, `_dstask_read`). Without BRAIN_DSTASK, brain asks
whether dstask's repository (`DSTASK_GIT_REPO`, else `~/.dstask`) is a directory before it runs dstask, and calls
the source `absent` when it is not: a machine with no repository has no tasks to read, which is not a failure
to report, and dstask is not run there at all. The declaration gives the dstask adapter `uses = ["dstask", "processes",
"DSTASK_GIT_REPO"]`: the repository's variable, but no reach of the file system, so the probe
(`Path::is_dir` on that path, in `pinax-dstask`'s `parse`) made the declaration untrue of the crate. The
architecture review of ST25 found it (R2); adapters have no clippy.toml, so no check could.

## Decision

The dstask adapter's `uses` gains `file system (whether dstask's repository is a directory, before dstask runs
without PINAX_DSTASK, D-016)`. The probe stays in the adapter, beside the run it guards, as brain has it inside
`_dstask_read`. Nothing else in the declaration changes.

## Rejected

- **The probe at the composition root, through the fs adapter.** The root would probe on every command, read dstask
  or not, or hand the adapter a callback for it; and the rule that decides `absent` would be split between the root
  and the adapter that owns the rest of the read.
- **Running dstask and reading its failure.** A machine with no repository would see `unavailable` where brain says
  `absent`, and dstask would be run (and could set up its repository) on a machine that never used it.

## Costs

One more reach of the file system in an adapter, declared where a reader of the map sees it.

## Reversal

If dstask comes to say on its own, without side effects, that it has no repository, the probe is dropped and so is
this reach.
