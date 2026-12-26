---
title: How the day chooses what it shows
description: Which of your pages and tasks are on the day, in what order, and why something you care about may be missing.
---

You may have forty projects and a hundred tasks. The day has seven places. This page says how they are given out, so that you can trust
what is there, and know why something is not.

## It is worked out, not kept

Nobody writes the day. Each time you open it, Pinax reads the dates, the next steps, the tasks and the history, and
works it out again. So it cannot be out of date, and you cannot put something on it by hand. You change what is true of the
page, its date or whether it is in focus, and the day follows.

## The order

Each thing is on the day once, for the first of these that holds:

1. **It is late.** Its date has passed.
2. **You have owed it too long.** You promised it to someone more than three days ago.
3. **You meet today.**
4. **Its date is near enough to act on.** This is off until you say how many days ahead you want to know.
5. **It is in focus,** and has a next step.
6. **You owe it,** not yet for long.
7. **It is due** within two weeks.
8. **It has gone quiet.** Nothing has happened to it for three weeks.

Among things of one kind, the earliest date is first, and among the quiet ones the one that is quiet the longest.

The app puts the same things under four names: **Late**, **Soon**, **In focus** and **If there is time**. What you have
owed too long is under **Late** there, and what is due within a week under **Soon**, also when it is in focus.

## Why focus has places of its own

Late things come first. After a bad month there would be nothing else, and the work you chose would be gone from sight just when you need it. So
two of the seven places are kept for what is in focus. When nothing is, the others take them.

## Why something is missing

**It has no date and is not in focus.** Then nothing says it is for today. After three weeks of silence it comes back as quiet, and asks
what you want of it.

**It is in focus and has no next step.** The day is a list of things to do, and "the berth project" is not one. "Ask the port
for credentials" is.

**It is planned, not begun.** Work that waits to begin does not go quiet. It is on the day only for its date.

**It is blocked.** A blocked page does not go quiet either, since you may not be the one who can move it. If it has a date or is in
focus, that still counts.

**You wait for it.** What someone owes you is not yours to do, so it is not on the day unless you gave it a date. Then it is there
as anything with a date is, so that you can ask.

**There was no room.** Seven things came before it.

None of these is hidden. In the app, what found no room is still in its group, folded away. Only what is quiet, or due later than
in a week, is in the lists under the day instead, with all else that is open: **Waiting and blocked** and **Also open**. In a terminal, `pinax day --full` prints every list.

## What counts as something happening

A page is not quiet while its text changes, its status changes, or a line of the history names it. A new date is not
something happening, and neither is a new next step: moving a date each week is how work looks alive when it is not. For
an area, what happens in the work under it counts.

## What you can change

How many places there are, how many are for focus, how many days until something is quiet, and how far ahead a date counts are
all [settings](/pinax/reference/settings/), and one page can have its own. The order is not a setting. Two people with
the same store would see the same day, and so would you tomorrow, if nothing changed but the date.

It cannot know what matters. It knows dates, promises and silence. Which of the seven you do first is still yours to say.
