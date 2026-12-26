---
title: Why an agent does the writing
description: What you gain when you talk and your agent keeps the store, what stops it from breaking it, and what it still gets wrong.
---

Most second brains end the same way. The first weeks are fine. Then a busy month comes, nobody updates the pages, and
what they say is no longer true. After that you stop looking.

It is not the thinking that fails. It is the upkeep: finding the page, changing the date, writing the same thing in three places,
moving what is done. Pinax gives that part to your coding agent.

## What you gain

**You say it once, in your words.** "Halmsund said yes, two weeks in January." The agent finds the project, sets the next step, and
writes a line in its history.

**It happens where you are.** The agent you work with all day is the one that writes. You do not open another program to say that something is done.

**It can read all of it.** You ask what is blocked, or what you decided about the berths in autumn, and it reads twenty
pages to answer.

You can write too. The pages are files, and the app changes them with a button. The agent has no way in that you do not have.

## What stops it from breaking the store

An agent is quick and sure of itself, and now and then wrong. In a folder of plain files, nobody would notice for weeks. So it does
not keep the rules by being careful. Pinax keeps them.

**The fields are not text to it.** To change a date or a status it uses `pinax set`, which refuses a day that is not a day and a status
that does not exist.

**A commit is checked.** `pinax commit` is the only way to commit, and it looks at the pages first. A broken link, a field that is misspelt or a page with no
title stops it, and it says what to mend. An agent reads that and mends it, as a rule before you see it.

**Some things can only be added to.** A line of evidence about a person is never changed or taken out. A document you received stays as it came.

**It commits only what it wrote.** Two agents, or an agent and you, can work at the same time. Each names its own files, and what the other has not finished
stays out.

**It has a manual.** Each store has one, in `AGENTS.md`: what goes where, when to ask, and what it must not do on its own.

**You can see all it did, and take it back.** Every change is a commit. The app marks what is new on a page since you last looked.

## What it does not stop

Pinax knows whether a page is well formed. It does not know whether it is true. If you say Thursday and the agent writes
Friday, the date is valid and wrong. It may put a thought on the wrong page, or make too much of something you said in passing.

The manual is asked for, not enforced: a rule in it, such as "ask before you write", is as good as the agent that
reads it. What is enforced is what `pinax` refuses.

So look at what changed now and then. It takes a minute, and it is the part that stays yours.

## What it costs

You need a coding agent, and most of them cost money. What it reads goes to the company that runs its model:
[how the encryption works](/pinax/explanation/how-the-encryption-works/) says where the line is. Without an agent, Pinax still works, by hand. It is then a good set of tools for
someone who likes upkeep, and most of us do not.
