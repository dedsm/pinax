---
status: accepted, amended by D-060 (point 11), D-067 (points 3, 7 and 9), D-073 (point 11) and D-098 (point 11)
date: 2026-12-25
---

# D-055: How the web app writes: each side of a page apart, and undone by a commit

## Context

The app changes a date, a status, what is in focus and the next step, and closes work and opens it again (D-043 has it read alone). Agents write in the same store at the
same moment: a page may hold edits nobody committed, and the index what a session is about to commit. `pinax set` then
`pinax commit` would take a page's unfinished edits into the person's commit, and a person who clicks a date has not
read them. The approved flow asks for an `Undo` that works.

## Decision

1. **A change is applied to the committed page and to the page's file apart**, by the rules of `pinax set`, `pinax
   unset` and `pinax done`, each side read, edited and checked as if it were the page. The commit holds the committed page with the
   change; the file keeps every other edit it had. The changed fact is the same in both afterwards.
   Work opened again loses `finished`, which `pinax set` leaves: it is true of finished work alone.
   A line of the page's text that starts `**Next:**` repeats the field `next`, as the page's template asks, so it is part of that fact: it follows the field while it says what the
   field said, on each side by what that side says, and stays when it says something else, which someone wrote on purpose.
   A comment alone, as the template leaves there, says nothing.
2. **A step done, work finished and work set aside leave an entry in log.md, in the commit of the page**, for the page's history to tell
   what its fields no longer do. It goes where `pinax commit --log` puts it, into the committed log and into the file apart, so entries nobody committed stay out of the
   commit. A log.md somebody staged refuses the change, as the page does, and only a change that has an entry. A first step and work opened again leave none: the page says it.
3. **The commit is made in a copy of the index that holds HEAD alone, while `.git/index.lock` is held**, taken as git
   takes it. The lock is a file made as git makes it, exclusively, in the guard of `tempfile`, which removes it when it is
   let go and renames it into place as the index, after which it is nobody's: another git may hold its own at once.
   `gix-lock` would be one more crate for the one line this leaves us. Nothing staged gets into the commit, no other git command stages or commits meanwhile, and the gate and the
   generated files run as in any commit. The real index then follows for the paths of the commit alone.
4. **A page the index holds otherwise than HEAD is refused**: the commit of whoever staged it would take the change back.
   So is one HEAD does not hold, for which the change would commit a page nobody chose to save; and any while a merge,
   a rebase, a cherry-pick or a revert is not finished, whose next commit the change would become.
5. **A change names what the screen showed.** When the fact holds another value, nothing is written, even when that is
   the value asked for: the person decided on what they saw. A step that was done is named whole, and so is the last one when work is finished with it, since the log keeps its words. Nothing else on the page is compared.
6. **Undoing is a new commit by the same rules**, which puts back, on each side, the fields the change replaced there. It
   refuses when one of them, `updated` apart, was changed since, and when the change's entry is no longer in log.md, on either side, as it was written; else both go
   in the one commit, which leaves no entry: what did not happen has no history. A `**Next:**` line changed since stays as it is and refuses nothing, since the field holds the fact. What can be undone lives in the memory of the run that
   made it, under an unguessable id, and is spent once used.
7. **What stops a change leaves HEAD, the index and the files as they were.** The page's file and log.md are each replaced whole or not at
   all, and put back only while it holds what the change wrote: what another program wrote over it is never lost, and the
   red line says so. Of log.md, which every session adds to, the entry alone is then taken out, or put back. A commit HEAD already holds when git ends badly (an interrupt reaches git and its hooks too) was made:
   the index follows it, and nothing is put back; nor is it when git cannot say, for the line to say so. When the index cannot follow, the line gives the `git reset` of the
   commit's paths, never `git add`, which would stage what others left in the page's file.
8. **Commits owns it** (`apart`, over the ports HoldIndex and HeldIndex, which the git adapter implements). Pages says what a change of a
   fact is and what puts it back (`change`), Capture how an entry goes into the log and out of it (`log`), Views which facts of which page the app changes, against what, and in which
   words, the entry's included (`change`), Web who may ask and what can still be undone (`change`).
9. **The push waits until the index follows**, since a rejected one rebases, which needs the index and the files. Commits says
   so to the commit's hook (`PINAX_HOOK_PUSH=defer`, passed through HeldIndex, the adapter reading nothing of it) and
   returns the push as owed, which the command line starts as the hook a commit runs. The warming of the activity clock
   does not wait: the hook starts it as in any commit.
10. **Every request that writes needs the token, the Host and the Origin of D-043**, and is refused when the browser says
   it comes from another site (`Sec-Fetch-Site`).
11. **A promise is finished in the task program, beside all this**: no page changes and nothing is committed in the store, so 1 to 9 do not hold of it. The request
   names one task by its whole permanent id and says `done`, and there is no other: the browser cannot add, change or start a task. Promises finishes it and takes it back
   (`change`), Views names the button and the line (`change`), Web keeps the `Undo` as it keeps any other. `Undo` holds the finishing this run made, as the
   adapter names it (D-046), and refuses any later one. After a failure the tasks are read again and the line does not say that nothing was changed: a program stopped for its time may have
   finished the task. One that somebody else finished meanwhile is no failure: the row leaves and nothing is said.

## Rejected

- **`pinax set`, then `pinax commit` of the page**: commits what an agent has half written there.
- **Applying the committed difference to the file as a patch**: conflicts where the frontmatter differs, which is where an
  agent writes; the rules of a field do not.
- **`git stash` around the change**: moves other programs' files while they are open, and loses edits when it fails.
- **An `Undo` that reopens whatever finished the task last**: it would take back what another person or session finished on purpose.
- **`git commit --only`**: commits the file as it is, edits included.
- **`git revert` for `Undo`**: reverts the generated files too, conflicts with any later line beside the fact, needs a
  tree with no change in the page, and cannot put back what the file held and nobody had committed.
- **Refusing `Undo` when anything on the page changed since**, as the approved flow has it: an agent writing on the page
  would take the person's `Undo` away.
- **The entry in a commit of its own**: between the two the history says what the page does not, and one of them may be refused.
- **An entry for an undo, or striking the first out**: the log would keep what never happened, for every slip of a click.
- **Keeping what can be undone in the store or in git**: another run cannot know what the person saw, and history already
  holds the commit.

## Costs

While a change is made, a second or two with the gate, another git command that writes the index in that store fails on
the lock, as beside any other. A page's file is read and written by programs that take no lock: one that writes in the instant
between the last look and the write loses to the change, as with `pinax set`. A run that is killed (not interrupted) in a
change leaves `.git/index.lock`, as git does, and the red line says how to go on. What was made cannot be undone from
the app once the run ends. An interrupt waits for a change under way.

## Reversal

Git worktrees or an index of their own for each agent, which would leave no edits or staged pages of others beside the
person's.
