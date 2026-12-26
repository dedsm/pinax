---
status: accepted, amended by D-046, D-059, D-060 and D-072
date: 2026-12-24
---

# D-045: Tasks are Pinax's own, and the program that keeps them is the task domain's choice

## Context

Pinax reads tasks from dstask and never writes one. Agents are told to run dstask themselves, and its name is in a page
field, two flags, the references pages hold, the day's contract, messages, settings' help and the manual, so another task
program would change the published language and every store's instructions. On 2026-12-24 it was decided that agents talk
to Pinax alone about tasks, that dstask can be replaced with the interface kept, and that using it is a decision of the task
domain.

A trial of dstask 1.0.1 the same day, in a repository of its own, showed what the domain has to hide: a finished task's
number is given to the next task added; a permanent id is refused where a number is taken; a context set
in dstask adds its tags to a task unless the call says otherwise; and each change is one git commit, so one task's finish can be
reverted with later changes kept, while dstask's own undo drops the latest change, whoever made it.

## Decision

- The context that owns promises is named Tasks and owns every fact of a task: reading, adding, changing, finishing and
  reopening one, its reference, who it is with, and whether it is owed or waited on. A promise is a task that is
  owed or waited on.
- Which program keeps the tasks is known to that context's adapter, to the composition root that wires it, and to what installs
  and finds the program (the package, its variable). No other context, page field, flag, contract, setting or
  instruction names it, with two exceptions: a message may, when it reports that program's own failure; and Pages holds
  `dstask_tag` as the old name of the field `task_tag`, which Gate's check reports and Store lifecycle's sync renames from that one place.
- A task is named by its permanent id everywhere, never by a number the program may give again.
- A reference is written `task:<id>`. `dstask:<id>` is read as the same reference for good, since raw files, evidence and
  history hold it and do not change; so no page is rewritten for it. The tasks' own context alone parses either, as it does today
  for a page's mentions and a capture's item.
- Reopening a task reverts the one commit that finished it. The dstask adapter does so with dstask's own `git` command, which runs git in
  dstask's repository, and takes from it a commit's id and whether the revert worked. For `pinax task sync` it asks the same way whether a
  remote is set and whether a merge is unfinished. It takes nothing else from git and never runs git itself, so
  its `uses` do not grow and the git adapter stays the only one that runs git, on the store (AGENTS.md rule 3).
- `pinax task list --json` is the contract `pinax.tasks/1`, held by Views with the others, so Views reads the tasks' own
  context for the list it renders: one read added to the declaration, of the task and of the people it is with.
- The context keeps the name Promises until a story of its own renames it, after the commands and the published language.

## Rejected

- **Finishing a task and nothing else.** Two writers of one fact, Pinax and each agent, with the number's reuse left to agents.
- **Keeping tasks in the store.** A task would be encrypted and travel with the store, but it is a task program of our own,
  which no need shown so far asks for. This decision leaves it open: it would be another adapter.
- **A setting that names the program.** There is one adapter; a choice of one is no choice.

## Costs

Pinax follows what dstask's commands do, not only what it prints. A store's pages change a field's name once.
A task's text cannot be changed after it is added, since dstask changes it only in an editor.

## Reversal

A task program whose tasks have no permanent id, or a need of a person that only the program's own interface meets.
