---
status: accepted
date: 2026-12-19
---

# D-019: The git adapter reads the fetch head's time

## Context

ST27's remote source says when the store last fetched from `origin` (`fetched_at` in pinax.day/1 and pinax.health/1):
brain takes the modification time of `.git/FETCH_HEAD` (brain.py 8494–8501, `_fetched_at`), and its state is ok when there is one,
stale when there is none. Git keeps no other record of a fetch's time: no command prints it. Brain builds the path
itself, so in a store that is a linked git worktree (where `.git` is a file) it finds nothing and reports the remote
as never fetched; David decided (2026-12-19) that Pinax finds the fetch head through git instead, so the time is right
there too. The git adapter's `uses` names the file system for the files earlier stories needed (D-006, D-009, D-014),
not this one.

## Decision

The git adapter asks git where the fetch head is (`git rev-parse --git-path FETCH_HEAD`, relative to the store's top
level) and reads that file's modification time, in seconds since the epoch, through `std::fs::metadata`: one stat,
never its contents. The Remote port returns the seconds (`fetched`), and the Commits context turns them into the local
date-time through the clock port (`Clock::local_of`), so the clock's zone, fixed or the system's, is the one that
writes it. The adapter's `uses` names the read.

## Rejected

- **`.git/FETCH_HEAD` as brain builds it.** Wrong in a linked worktree, which is the bug David's decision removes.
- **The reflog of `origin/<branch>`** (`git reflog -1 --format=%ct`). It moves only when the fetch changed the ref,
  so a fetch that brought nothing would leave the store looking stale; and a repository with the reflog off has none.
- **The fs adapter.** The path comes from git, which only the git adapter runs (rule 3); handing it to another
  adapter to stat would split one read across two.

## Costs

The git adapter's file system use grows by one stat of one file git names. The kernel's Clock port grows one method
with a default in UTC (a domain test's clock has no zone), which the clock adapters override with their zone's.

## Reversal

A git command that reports the last fetch's time, or a store layout in which git keeps the fetch head nowhere
`rev-parse --git-path` names.
