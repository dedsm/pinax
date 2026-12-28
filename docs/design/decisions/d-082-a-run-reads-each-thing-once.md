---
status: accepted, amended on 2026-12-28 (decision 4: an option is a second way, and what lets one stand)
date: 2026-12-28
---

# D-082: A run reads each thing once

## Context

On a store of 217 pages (2026-12-28) `check` opened 1,072 files where 402 differ, and `day`, `health` and `review` read 393 files twice or more, up to four times. Nearly all of it went through one implementation, and the generated bans keep the domain from reading the disk: they say who may read, not how often. The git adapter reads the working copies of pages by itself too, for the dates of activity (D-009, D-067), and no ban covers an adapter. Each part asked for the pages itself, and nobody had written a rule against it. git, whose programs D-067 counts, was started once for each question in the same runs.

## Decision

1. **The store's files are read from the disk in one place, which remembers for the run what it read.** Every part asks there. What the run itself writes goes through the same place, so what is asked after a write is what was written; and when git writes the store's files in the middle of a run (a pull, an unlock), the run forgets what it had read. For the dates of activity the git adapter is handed the pages' working copies from there (the kernel's port `WorkingCopies`, since the git adapter may not read the file system's, and both may read the kernel), which amends D-009 and D-067 in that; such a copy counts as the text of what git holds only while the file's size and times, taken when it was read, are those git's own list stands on, and still are once git has said the page is clean, as today, and how a file stands is told in one place for both, the toolkit the adapters share (`exec`, which the file system's adapter now reads for it); another is read from git. What git's own files say of the commit HEAD stands on is kept with git's answers (D-067), and forgotten with them.

   **Where a path leads is asked of none.** The walk that lists the store knows each entry's kind and follows no linked folder, so an entry that is a link is left out by its kind, wherever it leads, and no path is resolved. This changes one thing in what is listed: a link to a page inside the store was listed as a page of its own, and no longer is. No commit takes such a link (G2). Asked why the path was looked at, the person said on 2026-12-28 that nothing they do needs it, and accepted that change. The path a person gives a command, and every write, is still resolved, so a name leads to no page outside the store and nothing is written there through a link.

   Of a file that is not markdown, what asks only whether it is ciphertext reads its first bytes, never the whole: `raw/` may hold large ones. No part of a run needs such a file whole: a digest's source is markdown.
2. **Memory lasts a run, and never longer on trust.** Another session or a person may edit between two runs. What is kept on the disk to save work (the dates of activity, the search's database) is set against the pages, or the commit it was made at, before it answers.
3. **These go to the disk or to git by themselves, and no others:** a file that a commit, a change of the web app, `sync`, an unlock, `pinax set`, `done`, `unset`, `tag` or `log` is about to write over, the page `track` claims among them, read again just before, so that what another program wrote to it since is refused or kept, as before (D-055), and again when a commit failed and is taken back (`mv`, `reindex`, `normalize`, `rotate-log`, `ignore`, `snooze`, `track` in `workspaces.md`, `evidence`, `meet` and `perf --write` write from the run's one reading, which is as old as the few milliseconds they take); what is staged or in history, which is not what the working tree holds; the git adapter where it makes a commit, which must take the bytes that are there at that moment, for the staged reads that judge it, which read a clean page between two looks at what differs (D-009), and for the attribute files, which it finds by a walk of its own (D-067); git's own reading of a file whose date has changed; the ignore files, which the library that lists the store opens by itself; files outside the store (the machine's settings, Pinax's own notes in the repository's folder), each read once by its adapter; and `pinax web`, which lives on, and forgets at each thing it is asked or told has changed, in one place, and reads once in each.
4. **It is a rule for all the program does, not for pages alone**, which ST209 adds to AGENTS.md, in rule 4: what a run has read or worked out is handed on. A second way to do what the program already does is a high finding, and an option, a fallback or a mode is such a way too. One exception stands: a person's answer that asks for it, dated, in the story or the decision record.
5. **A test holds the part a machine can see.** It takes the commands from Pinax's own list, watches from outside, with strace, which files of the store the program itself opens, and fails on a second time. Watching the files alone would not do: it does not say which program opened one, and git opens some of them by right (point 3). A program started twice for one question, work done twice in memory alone, or the same code written twice, it cannot see: that is the reviewers'.

## Rejected

- **A rule in words alone**: the bans had the words "through a port", which was kept while the reading was repeated.
- **Each command handing one reading to its parts by hand**: right today, and undone by the next part that asks for itself.
- **A cache of the pages kept between runs**: reading them all takes 2 ms, and a kept copy would have to be checked against them.
- **Remembering where each folder leads**, so that a page's path is resolved once a folder: nothing needs the answer.

## What it gave

Measured on 2026-12-28 on the same machine and the same store of 217 pages, before and after ST209, in milliseconds: `q` 15.0 and 13.6, `links` 13.3 and 12.0, `day` 49.8 and 45.3, `check` 62.3 and 60.3, `health` 48.1 and 44.1, `review` 48.2 and 44.0, `activity` 5.5 and 4.1. Files opened: `day` 602 and 389, `check` 1,041 and 393, `review` 603 and 389; paths resolved, 5,974 and 22 (`day`), 11,937 and 33 (`check`). What is left of `day` and `check` is mostly not the reading.

## Costs

The pages stay in memory while a command runs, 1.4 MB for that store. The test needs strace, which is Linux's, so it runs there alone, and the dev shell has one program more there.

## Reversal

If a store grows until reading it all is felt, about 35,000 pages by the measures of 2026-12-28 (an estimate), a run reads only what changed since the last: point 2 changes, the rest stays.
