---
status: accepted, amended by D-072 (points 2 and 3)
date: 2026-12-26
---

# D-068: The context that keeps tasks is named Tasks

Amends D-060 (points 6 and 7 name the context by its old name).

## Context

D-060 made tasks the store's own and said that the context "takes the name Tasks with the published language, not in a story of its own". That language now says task
everywhere: the field `task_tag`, the reference `task:<id>`, the source and the tokens `tasks`. The context was named Promises when a task was only what one person
owes another; it now keeps every task, owed or not.

## Decision

1. **The context Promises is Tasks**: its id `tasks`, its crate `crates/pinax-tasks`. What it owns, its surface, what it reads, who reads it and its ports are what they
   were; only what it owns by the field's name says `task_tag`. Decision records before this one keep the old name.
2. **Pages owns the old name of a field.** One table says which key is now which, and the page's parser applies it, so every reader sees the new name and none
   knows the old. The commands, the check and the sync ask the page which of its keys are old.
3. **What is left of dstask in the declaration** is the adapter that reads its files for `pinax task import`.

## Rejected

- **Each reader accepting both names of the field.** The old name in a dozen places, for a rename that one `pinax sync` ends.
- **Keeping the name Promises.** A promise is one kind of task, the owed one, and the word stays for that: a meeting's `## Promises`.

## Costs

Every path and import of the crate changes once. The old field's row stays in the table for as long as a store may hold it.

## Reversal

A second kind of thing the context keeps that is no task.
