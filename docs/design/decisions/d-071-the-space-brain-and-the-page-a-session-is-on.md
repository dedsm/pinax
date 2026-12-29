---
status: accepted, amended by D-073 (points 6 and 7), and by D-088 (point 7)
date: 2026-12-26
---

# D-071: Pinax finds or makes one space in herdr's window, and a session's page can change

## Context

A session started in the web app runs in hc. The person's window onto hc is herdr, which shows a terminal only when it is in
one of its spaces: the label `herdr.space`, with a space's id. D-043 (point 7) left that to the machine: any label but
Pinax's own was passed on unread, and each machine's `local.toml` had to hold an id copied by hand, which is another on every machine
and is gone when the space is closed. On 2026-12-26 the owner asked that Pinax make the space itself, that a session
start from the day too, that it can be ended, and that it can be told the person went on to another page.

D-057 had a session keep the page it was started from (point 1), and its bar name that page only beside another one (point 8).

## Decision

1. **Pinax asks herdr's own program for one thing: the id of the space `Brain`.** It lists the spaces (`herdr-app ls`), takes the first
   of this computer with that name, and when there is none has it made (`herdr-app do space.new`, in the store's folder, without
   the focus, so what the window shows does not change) and lists again. The id goes on the session as `herdr.space`. Nothing else is asked of
   herdr: no tab, no focus, no space closed or renamed. hc cannot answer this: it keeps labels, and a space is herdr's.
2. **The space is known by its name**, so a later run finds it with nothing kept in the store or on the machine. Two starts
   in the same instant, before there is one, could make two; the first in the list is then used, and nothing is built against it. One that `web.labels` names is used, and herdr is asked nothing.
3. **No fault of herdr keeps a session from starting.** Each question has three seconds. With no program there is no space and nothing is said;
   a closed window, and any other fault, are said at the session's foot by the run that started it, and by no later one, which cannot know.
4. **The program is `herdr-app`, found by `PINAX_HERDR`, then the PATH, never baked in**: it must be the one whose window is open. (`herdr` is an
   older program of the same people, which has no such spaces.) It says that its window is closed on stderr alone, `no Herdr window at <socket>`, with exit 2 as for other
   faults, so the adapter reads those words. What it answers to `space.new` is not read: the list says it again.
5. **The port is Web's (`Spaces`), and the hc adapter implements it**, in a module of its own beside hc's. This is an
   exception to one adapter crate per outside program: herdr is the window of hc's terminals, of the same people, and does nothing for Pinax without hc. The id
   it gives means something only as a label hc keeps, so the two are used, replaced or dropped together.
6. **A session of the day has no `pinax.page`, and `PINAX_PAGE` is set and empty.** Empty says that the app started it, which is
   when `pinax where --hook` asks hc which page it is on.
7. **The page a session is on is its label, and the label can change.** `Work on this page` sends the program one message through
   `terminal.send`, then sets `pinax.page`: in that order, since a label set for a message never read would name a page the agent does not know of. hc
   holds the message while a line is half typed, for as long as its own setting says, so Pinax sets no limit of its own to that question; and hc refuses to
   send to a program that asks something, which is never overruled. `PINAX_PAGE` cannot change in a running program, so
   the hook reads the label, of the terminal `HC_TERMINAL_ID` names, and falls back on the variable. Attention words the message, beside the hook's line that says the same
   of a start.
8. **One that ended with 0 is removed from hc**, by the run of `pinax web`, which follows the list from its start to its end, and by whoever
   follows it for a browser. What ended otherwise stays until its cross takes it away, since why it ended is worth reading.
9. **Its tests drive a stand-in for herdr**, unlike hc's (D-042): the real one is a window, which needs a display, and what is proved is what
   Pinax asks and what it does with each answer. The answers are those of the `herdr-app` in use on 2026-12-26.

This amends D-043, point 7 (Pinax knows hc, and herdr for this alone) and D-057, points 1 (the page can change after the start) and 8 (the bar
always says what the session works on), with its cost: a session with no page is `Your day`, not its program.

## Rejected

- **The id in `local.toml`, as before**: a step by hand on each machine, wrong again once the space is closed. It stays for who wants another space.
- **The id kept by Pinax after it made the space**: a second source, stale when the space is closed.
- **herdr's socket**: its protocol is not published; its program is what it documents for others.
- **A crate for herdr**: one more part of the map, with its reads and its port, for one question whose answer is a label of an hc terminal.
- **The new page told through the hook alone**: the agent would hear of it only when its context is cleared.
- **The label set first, and set back when the message fails**: a run that stops between the two leaves it wrong.

## Costs

A second outside program, whose answers Pinax reads and which can change. A start waits for herdr, at most nine seconds when it hangs. A person who
renames `Brain` gets another. `pinax web` asks hc for its list as it starts, which starts hc's server when none runs, where only opening the app did. hc
drops what a viewer has not drawn yet when a program ends in the middle of a long output, so the last screen of one that ended well can lack its
last lines, and it can no longer be opened again to read them.

## Reversal

If hc comes to know the window's spaces, or herdr takes a space by its name in the label, the port goes and the name is set as any label.
