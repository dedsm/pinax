---
status: accepted
date: 2026-12-29
---

# D-088: A meeting is prepared from what moved since the last one

Amends D-054 (a regular meeting's page has one part more, `Since you last met`; and point 2: a group's shows the promises
of its meeting and its work, where the day shows all of them),
D-064 (a meeting's page has one part more, and its promises are narrowed alike, point 2), D-067 (what is news between two
versions of a page is also told of the version of a past day) and D-071 (point 7: a session is sent a second message).

## Context

`pinax meet --prep` gives the topics still open, the promises and the last decisions. It does not say what became of the
work since, which is what one looks up by hand before talking to somebody.

The design was tried by hand on 2026-12-29 over a store in use, with 18 regular meetings and 34 pages of work:

- **Three of the 18 had a next date.** What prepares a meeting cannot wait for the page of the next one.
- **Links between the work and the meeting find the work it is about**: from none to 8 pages for each, and none for one
  of the 18. Links to the people it is with find up to 26 of the 34, which says nothing.
- **That a page changed says nothing either.** Nearly every page had, since putting pages in order changes them too.
- **A group's promises are too many**: more than thirty for one meeting, everything open with anyone who comes.

## Decision

1. **Preparing is of the regular meeting**, with a next date or without, and writes nothing.
2. **The work a meeting is about is told by links**: the goals, initiatives, projects and areas that the regular
   meeting's page, its last held meeting or its planned ones link to, and those that link to the regular meeting or to
   any of its meetings. No link through a person counts, and no search is made: what a command prints unasked is what
   somebody wrote down, and a search needs the subject's words, which an agent has and the command does not.
3. **What is news is four things**: where the page stands, a milestone reached, a decision, the next step. The first,
   the second and the last are told by setting the page as it is now against the page as it was committed last by the end
   of the day of the last held meeting; a decision is told by its own date. It is the comparison `What changed` makes
   (D-067), widened by the milestones and the decisions, and not another. The commits since that day are asked for once, for
   the pages that moved; no version in between is read but those a move is told by (D-067, point 15). Nothing is kept: the version of that day is in the store's history
   already. What was written later that same day, as the meeting's own notes, is
   not news to those who were there.
4. **A group's promises are those of the meeting and its work**: named on one of its meetings, or put under one of its
   pages or of that work. The others are a count, and are shown when asked for. Those of a 1:1 are all shown, as before.
5. **Nothing of a review or evidence is in it, and nothing of one regular meeting is told in another**: a promise is a regular meeting's
   when one of its meetings names it or when it is put under it or under one of its meetings. One that is another's and not
   this one's is neither shown nor counted for a group, though it is with the same people or put under the same work. One
   that is both's stays: those present made it.
6. **An agent prepares by following one text**, the manual's, whether it is asked in a terminal or by the button, which
   starts a session and sends it one message. The message goes the way that of a session moved to another page goes, so
   it works with whatever program `web.agent` names. An argument on the program's command line would work for one program.
7. **Pinax knows no calendar and no chat.** A store that has a way to read them adds it to its own instructions, and
   starts from what Pinax gives.

What of the map changes. Meetings and reviews owns which work a meeting is about and which promises are the meeting's.
Views owns what a regular meeting's page gathers, which has the new part too. It owns already what is news between two versions of a page, its words and their order, and owns it here too, with a
milestone reached and a decision dated since. Activity owns already where a page was moved, by the commits that moved it,
and comes to own which version of a page was the last of a day, which the same commits tell; the git adapter reads those
versions, all in one run. Attention words the second message to a session, as it does the first (D-071, point 7).
Web's Sessions port comes to tell when a session just started takes a line, which hc knows by what the program reports (D-042). A
program that reports nothing is sent the message when the button is pressed again, since nothing else tells it from one that asks something. The
declaration's reads follow in the stories that build it.

## Rejected

- **Work found through the people**: see the trial.
- **`updated`, or the activity clock, as the sign of news**: both say that a page changed, not that anything happened.
- **A note of what was told at each meeting**: a second source of what the history holds.
- **A summary written by a model inside the command**: it would cost each time a page is opened, and could be wrong where
  the pages are not. The agent that prepares is asked for, and is read before anything is written.
- **A page made ahead for each meeting in a calendar**: most meetings leave nothing worth a page.
- **A comparison of its own for a meeting**: the pages would then be told as changed in two ways that drift apart.

## Costs

pinax.prep changes version. Opening a meeting reads the pages of one past day from git, in a fixed number of runs. A
milestone is told with no date, since a tick has none. A work page nobody linked to the meeting is not found.

## Reversal

If the part is mostly empty in use, because meetings are not linked to their work, linking them is what to change first.
