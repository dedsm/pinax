---
status: accepted, amended by D-105 (it is done in every run whose store is open, from a page of its own) and D-107 (it is two boxes on the last screen, and no step)
date: 2026-12-31
---

# D-104: The first start connects the agents and starts the reminders, in the run the store came in

Amends point 1 of D-102, under which what the first start asks is answered only while there is no store, but for the copy of a key.

## Context

Who makes or opens a store in the web app needed a terminal for `pinax setup`, which writes the agents' folders and starts the reminders' timer. The step that offers both comes once the store is there and open, so what it asks is answered when D-102 says nothing is. It writes in the person's home, outside the store.

## Decision

1. **How the agents and the reminders stand, and what connects them, is answered only in the run that made the store, or that brought it, and then once it is open.** In any other run, and for a store another program made meanwhile, both are refused and nothing is written.
2. **It is done by the plans of `pinax setup`** (Store lifecycle), which say what is offered as well: the screen and the command cannot differ. The page says which of the two it wants, and no path, command or time.
3. **The app is not offered there**: who sees the step in the app has it, and it is a download of its own.

## Rejected

- **Answered in every run.** Any page of the web app could then write in the home at any time, before a screen that needs it is there.
- **`pinax setup` started as a program, its lines read.** Its text would be parsed for what the plans say as values.

## Costs

A page that reloads after the run has ended has no step: `pinax setup` does it then.

## Reversal

A screen for the settings of this computer, reached at any time, which would need the same answers in every run.
