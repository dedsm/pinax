---
status: accepted
date: 2026-12-30
---

# D-098: Tasks are files of the store

Supersedes D-060 where it says where tasks are and what keeps them there (its points 1, 2, 4 and 6, what point 7 gives the lock, and what it says of D-055's point 11). One file a task, its name and its format stand.
Amends D-055 (point 11) and D-073 (point 2), where a task's change is a commit of the tasks' branch: it is one of the store. D-042's section on the tasks' folder goes with the folder.

## Context

D-060 put the tasks on a branch of their own, to keep a task's change apart from what is being written in the store. It cost a second checkout with its own copy of the
key, which Pinax makes, locks, unlocks and sends by itself. A run of CI of 2026-12-30 (52738651329) showed tasks that could not be read after an unlock, by what looks like
the moment between the two checkouts' keys. Since D-060, a change made in the app is committed at once and alone, with what else is half written left as it was. That is
what the branch was for.

## Decision

1. **A task is a file under `tasks/open/` or `tasks/done/` of the store**, in the format of D-060. `tasks` is no bucket, so what lists, indexes and searches pages meets none.
   Tasks owns the two folders' names, what a file says and what a change makes of it.
2. **A change is one commit of the task's files alone**, made at once by Commits, which owns a change committed apart from what others wrote or staged. Tasks says which files change and
   records nothing itself: its port loses that, and keeps the reading.
3. **The store's format is 24.** A Pinax of before it would write tasks where nobody reads them, and a newer format is what it already refuses to commit in.
4. **The move is one step, one commit, made by `pinax sync` alone.** Store lifecycle owns it, as it owns what a sync does and the stamp. The git adapter gives it what the branch holds. Nothing else reads the branch, so there is one place tasks are read from,
   and until the move a command that reads or changes tasks names the sync.
5. **The branch goes**: here once the move is committed, on `origin` once the move is there. What a branch holds that the move did not have keeps it, and is told.
6. **What moves an old store goes in a later release**, as D-078 has it for what is replaced.

The declaration changes in the build's own change: Encryption loses the port `CheckoutsBeside` and what the lock takes away through it, Tasks owns its folders in place of a branch and its port no longer writes, and Store lifecycle owns the move and reads the names of Tasks' files. Tasks' changes are committed through Commits by the command line, which joins the two today for pages.

## Rejected

- **The first change of a task makes the move too.** Every command and screen that changes a task could then rewrite all of them, join a remote branch and stamp a format, with each way that can fail. One `pinax sync` after an update is asked for already.
- **The branch kept, and the order of the unlock mended.** It mends one fault of a second checkout and keeps the checkout.
- **The old branch kept as a copy.** It would hold tasks that are no longer true, on the remote, for good. The move is in the store's own history.
- **Reading both places until the move.** Two ways to read a task, and a task finished in one could be open in the other.
- **A task in a page, or a page for each task.** A task would gain a title, dates and rules it has no use for, and show in every list of pages.

## Costs

A task's commit waits to be sent when the remote moved and something else in the store is uncommitted, as a page's does. The store's history has a commit for each change of
a task. The history of the branch, which said when a file changed and never which task it was, is gone.

## Reversal

Tasks written so often that their commits hide the pages' in the history, or a second program that must write them.

## Amended on 2026-12-30: what the build added

The build chose what follows, where the decision above was silent, and the declaration says it.

1. **A lock is refused while a task's file is not committed.** git-crypt turns back into ciphertext only what git has, so such a file would stay readable in a store that says it is
   locked. While tasks were on a branch, the lock refused a change no command had made there, and this keeps that. Encryption owns the refusal, as it owns what a lock leaves readable.
2. **The folder `tasks` is walked whole, with what git ignores.** A sync must not write over a file that is there, and a lock must not leave one readable, whether git ignores it or not. What else the
   adapter of the file system lists of the store keeps to what git would take, so the declaration names this walk apart.
3. **The commit of the move names the tips it moved**, in the trailer `Pinax-Tasks-Moved`. A clone tells by it what its own copy of the branch holds beyond the move. How the line is written, known and taken
   apart is the Kernel's, with every other line of a commit's message; when it is written and what it means is Store lifecycle's. The git adapter finds the commits that have it.
4. **The tasks of a store never stamped are moved too**, when it has the branch and its history has no move. Such a store is refreshed by a sync and left without a stamp, so the format alone would leave its
   tasks where nothing reads them. It stays without a stamp, and a stamp by hand is refused until the tasks are moved.
5. **A task's files are committed with no log entry, no generated file and no check of the pages**, since a task is no page and none of these says anything of one. A change is refused when one of its files is staged,
   so what a person staged is never committed for them.
