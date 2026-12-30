---
status: accepted, amended by D-098 (point 2)
date: 2026-12-26
---

# D-073: Tasks have a list and a screen, the app adds and changes them, and a session can be on one

## Context

Tasks are kept in the store (D-060), and the app showed them where the day or a person has them, with one thing to do: finish it. A
task's notes were read with `pinax task show` alone, a task with nobody and no date was on no screen but behind `Show more`, and a
session could start from a page or from the day, never from the task it was about. D-055 (point 11) ruled that the browser can neither
add nor change a task, because another program held them then. The approved pictures of 2026-12-26 show the list, the screen and the box
for a new one.

## Decision

1. **A task has an address, `/tasks/<its permanent id>`.** The whole id and nothing shorter, so an address means one task for ever and is never ambiguous. A
   markdown file of a folder `tasks/` keeps its path: it ends in `.md`, which no id does.
2. **The app finishes a task, opens it again, dates it, puts it under a page and adds one**, each what `pinax task` does for the same words, through the same
   `Keeper` of Tasks, in one commit of the tasks' branch. It changes no text, no notes, no person and no tag: those are said to an agent. This replaces the end of point 11 of D-055.
3. **`Undo` puts back the file the change replaced**, or takes the added one away, and only while the last commit that touched the task's file is
   the one the change made and the file says what the change left it saying, since words can come into it with no commit of its own: written by hand, or merged by git where it takes the move to `done/` for a renaming. So one rule serves all five, and a note written meanwhile is never lost. Tasks holds what is put back (`Undoing`); Web keeps it as it keeps any other.
4. **A date is refused when the task has another than the screen showed**, as a page's is. A page is refused when the task has one, or a person, by then: the button is only there without either.
5. **A session is on a page, a task or the day.** Web owns the label `pinax.task` beside `pinax.page`, and holds which of the three it is as one value, so a session is
   never on two. A label of hc can be set and not removed, so what a session left is set empty, after the new one is set; empty is read as not there. The program has `PINAX_TASK` beside
   `PINAX_PAGE`, both always set, one of them at most with a value. This amends D-057 (point 1) and D-071 (points 6 and 7).
6. **hc is told the id alone.** Its labels are printed by `hc ls` and outlive a lock, and a task's text is encrypted in the store. The menu asks Pinax for the text, as it asks for a page's title. The message typed
   into the program has the reference and not the text, for the same reason; the hook, which reads the store itself, has both.
7. **A review or an evidence page is named on no screen of a task.** A task tied to one, or mentioned by one, shows no page at all, rather than another in its place, since what is missing would say
   what was there. In its notes a link whose target is such a page, by its path or by its file's name, is `a private page` and its own words are left out too, for whoever wrote them may have named the person.
8. **Views says what the screens show** (`task_text`), from the tasks, the pages and what mentions them, and reads Tasks' `people` for whom a task is with: who a tag names is Tasks' to know, and was read through Attention's
   day alone before. Web lays the notes out as it lays a page's text (`task`).
9. **Whether words name a page that is left out is Views'** (`page`), which owns already which pages those are. Web had it (D-054), and Views asks it too now, of the text of a task beside another.
10. **A permanent id is a type of Tasks**, read once where a request, an address, a label or a variable comes in, so Web reads Tasks for it.

What of the map changes. Views has `task_text` in its surface, reads `people` of Tasks, and owns what the screens show and the question of point 9. Web has `task` in its surface, reads `task_text` of Views and `task` of Tasks, owns `pinax.task`, and owns that question no more. Attention
owns the message that tells a session the task it is on, beside that of the page. Tasks owns taking a change back, and the order of the finished ones, which goes by a moment no other context is given.

## Rejected

- **The short id in the address**: two tasks can come to share it, and an old address would then open neither.
- **The list of tasks made from the day's items**: the day leaves out what is finished, and its groups answer another question.
- **An `Undo` that sets the one field back**: it would keep what was written meanwhile, which is better, but a task is one small file with one writer at a time; what it costs is one refusal, said in words.
- **One label for both, `pinax.on`**: sessions that run now carry `pinax.page`, and a page's path and an id are read by different rules.
- **The text in the label or in the message**: see point 6.
- **`Private page` in the row or among the details**: it says of a task with a person that their review is behind it.
- **A form for text, notes and person**: `pinax task set` and an agent have it, and the approved screen has none.

## Costs

`/lists/tasks`, `/tasks/…`, `PINAX_TASK` and `pinax.task` are published. The list reads every finished task, one small encrypted file each, each time it is opened or followed; when they are many thousands it will need
a month at a time. A link in a task's notes to a page that merely has the file name of a review is hidden too. A session moved to a task by an older Pinax than this does not exist, and one moved off a page keeps an empty label.

## Reversal

If tasks come to have more than one writer at a time, `Undo` compares fields and not commits. If hc learns to remove a label, the empty one goes.
