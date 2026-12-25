---
status: superseded by D-060, but for the tasks of a move (point 7)
date: 2026-12-25
---

# D-059: How the tasks are exchanged with their remote, and carried over by a move

## Context

`pinax task sync` exchanges the tasks with their repository's remote. dstask's own `sync` is `git pull` then `git push`. Tried on
2026-12-25 (dstask 1.1.0, git 2.56), it refuses a remote set as dstask itself says to set one, since no branch is followed; a conflict
leaves git's marks in the task files, which dstask then cannot read and leaves out of its lists; a pull whose git is killed as it writes the tasks leaves
files that the next one refuses to overwrite; and nothing bounds it.
D-045 said the adapter would ask dstask's git only whether a remote is set and whether a merge is unfinished, and D-046 named what else it asks.

A task is one file, `<status>/<id>.yml`, and a change of status moves it. Git pairs a file gone with one like it, so it can put the change of a removed task
into a new one of the same words. With no pairing, a task started here and finished there merges with no conflict into two files.

`pinax mv` said its lines through a hook of Links that runs before anything is written.

## Decision

This amends D-045 and D-046 where they say what the adapter takes from dstask's git.

1. **The adapter makes the exchange step by step through `dstask git`**, never running git itself: fetch, merge, push, and again when the remote moved
   meanwhile. Rule 3 holds: the git adapter stays the only one that runs git, on the store.
2. **The merge is made beside the working tree** (`git merge-tree`, `commit-tree`) and only then taken, as a fast-forward. A conflict changes nothing here, and the
   tasks stay readable. It is held to two rules git does not know: a task stands in one file, and a task that one side alone holds is that side's to the
   byte. A merge that pairs wrongly is tried again without pairing. Git also takes an emptied status folder for a renamed one and would put a new task
   among the finished, so that is off (`merge.directoryRenames`), in the command a refusal gives the person too.
3. **What is uncommitted is committed first**, as dstask does at its next change, once a file that is gone with its task nowhere else is put back. So a sync
   that died between two files leaves nothing the next one refuses, and no half-written state is taken for a removal.
4. **A merge the person began is never undone.** It is refused until each task stands in one file without git's marks, then finished.
5. **One limit for the whole, two minutes, which `PINAX_TASK_SYNC_TIMEOUT` changes**, as `PINAX_FETCH_TIMEOUT` does for the store's fetch. The process toolkit gains a run ended with all it
   started: dstask passes no signal on, so ending it alone would leave its git, and the lock git holds, behind. The run leads a process group, asked to end (SIGTERM,
   on which git takes its lock away), then killed after five seconds. What outlives its leader ends at the limit too. An interruption ends the group first when a run is on, and Pinax at once between two: the listener is set
   once and stays, since taking one away leaves the signal ignored. The toolkit's `uses` grows by signals, with the crates `rustix` and `signal-hook`: std has neither, and
   the workspace forbids unsafe code. Their ways to signal and to listen are banned outside the adapters, as a process is.
6. **Nothing is asked at the terminal**, which a process group in the background could not read: git's own prompt is off and ssh asks through its askpass program or
   not at all. The person's ssh command stands, where `ssh -oBatchMode=yes` would replace the one their configuration names.
7. **A renamed page's tasks are changed once the move is written**, by the command line calling Promises, which owns what is done and said. Links' hook keeps the refusals
   and N2's order. It comes last, after the index. A failed change does not stop the others; two in a row do,
   or tasks that can no longer be read, so a program that hangs is not waited for once per task.
8. **The port says that a sync was refused and why, in one text the adapter words.** Remotes, merges and files are how this program keeps tasks (D-046), so
   what to do about them is its adapter's to say. Promises keeps the limit, and what is common to any program.

## Rejected

- **dstask's `sync`**: see the context.
- **The merge of each field of a task.** Two changes to neighbouring lines of one task are a conflict; git's merge is enough until that is met often.
- **Leaving the conflict in the working tree.** Every task command fails until it is settled.
- **Joining tasks that began apart without asking.** The remote may be another repository altogether, and what is sent cannot be taken back.
- **Taking away a lock git left.** Only a git killed outright leaves one, and nothing says whether its owner lives. Git's message names the file.

## Costs

The merge needs git 2.38 or later on the path dstask runs with. A sync is some twenty short processes. A key with a passphrase needs an agent or an askpass program.

## Reversal

A task program that exchanges tasks one by one retires all but the limit and the tasks of a move.
