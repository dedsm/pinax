---
title: Plan the quarter's goals
description: Look back on the last three months, judge each goal, and begin the next three with few of them.
---

A quarter ends, and some goals are reached, some are not, and some no longer matter. Go through all of them once, so that
what is left is what you mean to do. It takes about an hour. You need [a store](/pinax/tutorials/your-first-store/) with
some goals in it.

The goals on this page are invented, and this makes them, so that you see what the rest prints. With goals of your own,
go on to the next part.

```console
$ pinax new area port --title "Port operations" --summary "Ships in and out on time"
areas/port.md
$ pinax new goal delays --title "Cut port delays by a third" --status active --parent port --due 2026-12-31
goals/delays.md
$ pinax new goal paper --title "No more paper at the gate" --status active --parent port --due 2026-12-31
goals/paper.md
$ pinax new goal night-crew --title "A night crew of our own" --status idea --parent port
goals/night-crew.md
$ pinax new project berth-feed --title "Berth data feed" --status active --parent delays --next "ask the port for test credentials"
projects/berth-feed.md
$ pinax commit areas goals projects
...
 create mode 100644 projects/berth-feed.md
```

A goal belongs to an area of your work or your life, and a project to the goal it brings nearer. `--parent` says which.

## Look back

```console
$ pinax review --since 90
Window 2026-10-13 → 2027-01-11

Started (3)    delays, paper, berth-feed
Finished (0)   (none)
...
```

That is what began, ended and moved in 90 days. Then the goals, with the work under each:

```console
$ pinax review
...
Goals (2)
  delays     active   · ↑ port · due 2026-12-31 · quiet 0d
    berth-feed active   quiet 0d
  paper      active   · ↑ port · due 2026-12-31 · quiet 0d  ⚠ ORPHANED
...
```

`ORPHANED` is a goal that no work serves. `STALLED` is one where nothing has moved for two weeks, in the goal or under it.

## Judge each goal

Skip none. There are three answers.

**It goes on.** Give it a new date, and say in its page what would make it true by then:

```console
$ pinax set delays due 2027-03-31
goals/delays.md: due = 2027-03-31
```

**It is reached.** Say so. A page that is finished can go to the archive, where every link to it still works:

```console
$ pinax done paper
goals/paper.md: done (2027-01-11)
$ pinax mv paper archive/paper
moved goals/paper.md → archive/paper.md (no links to rewrite)
...
$ pinax commit goals archive
...
 delete mode 100644 goals/paper.md
```

**It is dropped.** `pinax set` and the status `archived` say so. Write why under `## Decisions` in its page, and move it to the
archive too.

## Choose the new ones

Ideas you had along the way wait with the status `idea`:

```console
$ pinax q --kind goal --status idea
idea                    night-crew — A night crew of our own
```

Begin one, or drop it as above:

```console
$ pinax set night-crew status active
goals/night-crew.md: status = active
$ pinax set night-crew due 2027-03-31
goals/night-crew.md: due = 2027-03-31
```

Say what is reached on the way, and when. These are the goal's milestones:

```console
$ pinax milestone add night-crew 2027-02-26 "Three people have said yes"
added ^mw4cf of [[night-crew]]: 2027-02-26 — Three people have said yes
$ pinax milestone add night-crew 2027-01-29 "The shifts are agreed"
added ^mdc8k of [[night-crew]]: 2027-01-29 — The shifts are agreed
$ pinax milestone list night-crew
^mdc8k  [ ] 2027-01-29 — The shifts are agreed
^mw4cf  [ ] 2027-02-26 — Three people have said yes
```

A milestone is a line under `## Milestones` in the page, and the day tells you when it is due or late. What starts with `^m` is its code. Yours are made from
your own words and dates, and a milestone keeps its code when you change them in the page. Say by the code that one is reached, or that it is not after all:

```console
$ pinax milestone done night-crew ^mdc8k
reached ^mdc8k of [[night-crew]]: 2027-01-29 — The shifts are agreed
$ pinax milestone reopen night-crew ^mdc8k
reopened ^mdc8k of [[night-crew]]: 2027-01-29 — The shifts are agreed
```

You can type the line yourself too, `- [ ] 2027-01-29 — The shifts are agreed`, and the next `pinax commit` of the page gives it a code. `pinax sync` gives
one to each milestone you had before there were codes. A project, an initiative and an area have milestones as a goal has.

A goal that takes longer has a horizon, `half` or `year`. It is never called stalled or orphaned, and the goals of a quarter
can stand under it:

```console
$ pinax new goal leads --title "Two people ready to lead by summer" --status active --parent port --horizon half --due 2027-06-30
goals/leads.md
```

Then give each goal of the quarter at least one project, and put what comes first in focus. In the app, each page has a
button for its date, its status and its focus.

## Keep them few

Say how many you want in focus at once. Pinax does not stop you above that: the day and the reminder say you are over.

```console
$ printf '\n[limits.focus]\nmax = 3\n' >> ~/pinax/pinax.toml
$ pinax config --check
config ok
$ pinax set delays attention focus
goals/delays.md: attention = focus
```

If your `pinax.toml` has a `[limits.focus]` that is not commented out, change its `max` instead.

Commit it all, with a line for the history:

```console
$ pinax commit --log "The quarter is planned: [[delays]] goes on, [[night-crew]] begins" goals pinax.toml
...
 create mode 100644 goals/leads.md
$ pinax day
pinax day — Mon 2027-01-11 · store v23 · tasks ok
focus 1/3
...
```

## Have your agent do it

Tell your agent:

> Let's plan the quarter. Go through my goals one at a time. Say what moved in each since October and what did not, and
> ask me whether it goes on, is reached or is dropped. Then show me the ideas that wait.

It reads the same lists and makes the same changes. You judge.
