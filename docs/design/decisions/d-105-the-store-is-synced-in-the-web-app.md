---
status: accepted
date: 2026-12-31
---

# D-105: The web app syncs the store and connects what is left, from a page that is always there

Amends point 1 of D-104, under which the agents and the reminders are connected only in the run the store came in.

## Context

After the first start two things still needed a terminal: `pinax sync`, which the day asks for each time Pinax is brought up to date, and `pinax setup`, for who pressed `Not now`. D-104 named a page for the settings of this computer, reached at any time, as what would reverse it.

## Decision

1. **How the agents and the reminders stand, and what connects them, is answered in every run of `pinax web` whose store is open.** A page asks as it does for every other change, with the token of the run and from the app's own address. It still says which of the two it wants alone: no path, no command, no time.
2. **The page syncs by the plan and the commit of `pinax sync`** (Store lifecycle), called and not started as a program. What it tells is made of the same plan: each kind of change with its count, what is new, and the files to check. Whether a sync is asked for is the rule of `pinax health`.
3. **A sync takes the turn of a change of the app.** It holds what keeps two changes apart, and its commit is sent beside the answer, as D-055 has it. Where tasks of before wait on a branch of their own, what moves them sends and looks at `origin` between its steps. That sync takes the turn of the sends first, and is answered once it is sent.
4. **While what is private is hidden the page is there, and names no page of the store.** The files not committed, and those to check, are counted. Of any other reason a sync is refused for, and of what the command says besides, it is told only that there is one: what git, the gate or Pinax says there may name a page.

5. **Web reads how Views lists names in a sentence** (`words`), which it needs for the files a sync names, so that there is one way of it.

## Rejected

- **`pinax sync` started as a program, its lines read.** Its text would be parsed for what the plan says as values.
- **A page that is not there while what is private is hidden.** It holds nothing private of its own, and the gear would come and go.
- **The answer awaiting every send.** An `origin` that is slow would hold the box, and every other change, for up to a minute.

## Costs

While a sync runs, no other change of the app is made. The move of the tasks of before, once in a store's life, holds it for as long as `origin` takes. Whatever has the token of the run can have the agents' folders and the timer written, as it can already change every page.

## Reversal

A sync that takes long enough for the box to seem dead, which would need it done beside the answer and followed.
