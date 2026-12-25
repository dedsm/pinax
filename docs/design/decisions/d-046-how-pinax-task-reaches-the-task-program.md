---
status: accepted, superseded by D-060 where it says how dstask is driven
date: 2026-12-24
---

# D-046: How `pinax task` reaches the task program

## Context

D-045 gives the tasks' context every fact of a task and says the adapter hides how the program keeps them: it reuses a
finished task's number, addresses a task only by that number, and makes one commit per change. Its account of the adapter
took from the program's git a commit's id and whether a revert worked, and said the adapter's `uses` do not grow. Building
`pinax task` showed (dstask 1.1.0, 2026-12-24) that a due date can be cleared only through the program's editor, that
reverting the finishing commit conflicts when git reads an emptied status folder as renamed, and that the commit holds
whatever else was uncommitted in the repository, so reverting it whole can undo another task's edit.

## Decision

This amends D-045 where it says reopening reverts the finishing commit, what the adapter takes from the program's git and
that its `uses` do not grow.

- The port names a task by its permanent id alone. Numbers, commits, the check that the right task changed and putting a
  wrong one back are the adapter's.
- A commit is undone by restoring that task's own files from before it and committing them alone, never by reverting the
  whole commit. The adapter asks the program's git for commit ids, for whether the task's file stands as committed, and
  for whether the restore and its commit worked.
- The dstask adapter's `uses` grows by `cp`, which the program runs as its editor to lay an empty due date over a task,
  from a file the adapter writes in the temporary directory.
- Promises owns what a change asked for has reached, the adapter the check that it was. The black-box tests run the
  real dstask beside the stub.
- Promises gains the modules `change` (finding, adding, changing, finishing, reopening), `edit` (what the flags of a task
  make of it) and `list` in its surface. Views reads it, as D-045 said.
- The port finishes a task by a question of its own (`finish`) beside the other changes, which gives back the finishing: a text only the adapter reads, here its commit's id, by which reopening can be held to that one and
  refuse a later one. It is none when the adapter cannot tell, and the port says apart that somebody else finished the task first, for which the program finds no
  open task of that number, and that the program failed or ran out of time and the task is finished all the same, which `pinax task` treats as done and the web app does not (D-055).
  `change` still takes a finishing, for `pinax task done`, which asks only that the task be finished: what the program said on the way is dropped there, in the adapter.

## Rejected

- **Numbers and commits on the port.** The domain would then hold what only this program needs, and another adapter could
  not give it.
- **`git revert` of the finishing commit.** It conflicts after an emptied folder and takes other files' changes with it.
- **No way to clear a due date.** The story asks for it, and the program offers no other.
- **Pinax's own binary as the editor.** A hidden command in the published language, to do what `cp` does.

## Costs

`cp` must be found on the path the program runs with. The adapter commits in the task repository under its own message.

## Reversal

A program that clears a date and reopens a task by its own command retires both.
