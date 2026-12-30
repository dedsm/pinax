---
status: accepted, amended by D-068 (points 6 and 7), D-072 (points 5, 6, 7 and 9) and D-098 (points 1, 2, 4, 6 and 7)
date: 2026-12-25
---

# D-060: Tasks have a branch of the store

## Context

D-045 made tasks Pinax's own and left dstask to keep them, saying that a store of our own was a task program "which no need shown so far
asks for". Building `pinax task` (D-046) and the exchange with a remote (D-059) showed what dstask costs: it names a task by a number it gives again,
clears a date only through its editor, cannot change a task's text without one, reopens nothing, and its sync can leave files it then cannot read. The adapter that hides this
is some 900 lines, beside a stand-in for the tests. Tasks also stay outside what protects the store: they are not encrypted, and travel by a remote of their own.
On 2026-12-25 it was decided that nobody uses dstask but through Pinax, so its own interface is no loss.

## Decision

1. **The tasks are in the store's repository, on a branch of their own**, `pinax-tasks`, which shares no commit with the store's. The tasks' context owns the format; Pinax alone writes it.
2. **The branch is checked out in a folder inside the repository's own directory**, a linked worktree that Pinax makes when it needs one. So git and its git-crypt filter do the reading, the encrypting and the joining, Pinax sends it as it sends the store's commits, and nothing
   that lists the store's files meets it. It needs the store's key in its own part of the repository, as every linked worktree does. Tried on 2026-12-25 with a key made for the trial, on two clones: tasks changed on each were joined by `git pull --rebase` with
   no conflict, the store's uncommitted edits untouched.
3. **One file a task, named by its permanent id, the open ones in one folder and the finished in another.** What reads the open tasks opens no finished one. The name and
   the commit's message, which git-crypt does not encrypt, say nothing of the task.
4. **A lock takes the folder and its key away.** In the trial `git-crypt lock`, run in the store, left the tasks readable there: it knows its own checkout alone. So Pinax's lock removes the folder.
5. **dstask goes**: running it and `pinax task sync` first, then the variables, the package and its name. Pinax reads a dstask repository's files once, to bring its tasks in, without running it.
6. **Who does what.** Promises owns the format, the branch's name, what a change does to a task and what an imported one may hold; the git adapter keeps the branch, its folder and its commits, as the only one that runs git, and implements the port
   of tasks; Commits sends it, after the look before a push (D-067), and nothing reindexes or checks pages there. Encryption's `.gitattributes` is on the branch in plain text, as in a store, handed by the command line to the git adapter, which writes it when it makes the branch. Encryption's lock takes away every checkout it is told of beside the store's, and the command line tells it of this one. Encryption puts the store's
   key in the folder, by the git-crypt adapter, whenever the folder is made. The dstask adapter stays as what reads dstask's files for the import: it parses them into Promises' own type of an imported task, and no longer runs anything.

7. **What the declaration gains.** Promises has the surface `file` (a task's format) and a second port, `TasksElsewhere`, what another program kept, and reads Kernel's `message`, the one source of a commit's words. `Tasks` is implemented by the git adapter, which so reads Promises' ports and `task` and
   uses the folder of the tasks. Encryption has the port `CheckoutsBeside`, the checkouts a lock takes away, which the git adapter implements. The dstask adapter implements `TasksElsewhere`, reads Promises' `ports`, `task` and `file`, and uses the files of the repository a person names, and no longer the process toolkit, which loses the signals that only the exchange of D-059 needed.
8. **A task's id is derived** from the time and the ids there are (a UUID of version 5), and made again while it is taken. Never from its text: a name is in the clear, and a digest of a short text can be guessed.
9. **The files another program wrote are read with `serde-saphyr`.** They are YAML, which no library here read; `serde_yaml` is no longer maintained, and this one has the same interface over serde. The format of our own is TOML, which Pinax reads and writes already.

What this changes in earlier records:

- **D-045**: tasks stay Pinax's own; no other program keeps them, and keeping them in the store is no longer rejected. A task's text can be changed. `pinax task import` and what the manual says of it may name dstask, and the context takes the name Tasks with the published language, not in a story of its own.
- **D-046**: superseded where it says how dstask is driven. These stand: the port names a task by its permanent id; Promises owns what a change asked for has reached; `finish` is a question of its own that gives back the finishing `Undo` is held to, here how many commits changed the finished file, which a rebase on another machine's leaves as it is; and the
  surface it gave Promises, which Views reads.
- **D-055, point 11**: finishing a promise from the app is a commit on the tasks' branch, no longer nothing. Its points 1 to 9 still do not hold of it: no page and no log entry changes, and the folder has an index of its own, so what is staged or half written in the store never meets it.
- **D-059**: superseded, but for the tasks of a move (its point 7).
- **D-016**: superseded once nothing runs dstask.
- **D-042**: its section on dstask goes with the last run of it.

## Rejected

- **Task files among the pages.** Each change would commit beside what a person or an agent is editing, wait to be sent while anything there is uncommitted, and need rules to keep it out of activity, the log and what changed.
- **The branch with no checkout.** Nothing plain would lie in a folder, but Pinax would join encrypted files itself, and each file read costs a run of the filter: 100 files took 2.9 s.
- **A repository of its own.** A second remote and a second key to set up on each machine.
- **Another task program** (AGENTS.md rule 10). Each keeps its files or database outside the store, unencrypted, so the exchange and the workarounds come back with it.
- **Keeping dstask beside it, by a setting.** A second way to do one thing, for nobody.

## Costs

Pinax keeps a format of its own. What sends the store's commits meets a checkout that is no store and must know it. A task changed on two machines before either was sent is left to git and a person.

## Reversal

A need of tasks from another program or a phone, which files of an encrypted store cannot meet.
