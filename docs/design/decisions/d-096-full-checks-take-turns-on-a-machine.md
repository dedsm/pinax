---
status: accepted
date: 2026-12-30
---

# D-096: Full checks take turns on a machine, by files any project can lock

## Context

Several builds run on one machine, of this project and of another, and each gate runs a full check. In the ten builds before the retro of 2026-12-30, 2 of 29 full checks ran with a load under the machine's cores, and by an estimate each build lost about four minutes to it
(P117). One check, measured that day on a crowded machine, kept about 12 of its 24 cores busy.

It was agreed on 2026-12-30 that the checks take turns, that the turns are shared with the other project on the machine, and that two run at once on this one (ST253).

## Decision

1. **A machine has a turn for every 12 cores, at least one**: a file for each, `1`, `2` and so on, in `$XDG_STATE_HOME/check-turns/` (`~/.local/state/check-turns/` where that is not set). Who locks one with `flock` has it.
2. **The gate takes one for a check that builds or tests**, and waits five minutes at most. It keeps the file open itself, and nothing it starts inherits it: the system gives the turn back when the gate ends, however it ends, and no program the check leaves behind keeps it.
3. **Build and verification uses `flock` on those files**, outside the clone, and the declaration says so beside the lock on `main`'s compile.

4. **Each gate keeps a note in the same folder, `<pid>.json`,** of who it is and which turn it has or that it waits, locked while the gate runs, from which `drive/pulse` names who has a turn. A lock says that a turn is held, not by whom. Another project needs to write none, and is then
   said to be a program of another project; a note that nobody holds is a killed gate's, and says nothing.

As of 2026-12-30 the other project takes no turn: its checks are seen in the machine's load alone. A program that does take one still counts, as above.

`flock` is the tool: it was in use, on Linux and macOS. What is our own is `loop/turns.mjs`, about 90 lines with its comments: the choice among several files and the wait, some 20 of them, and the rest the notes, what `drive/pulse` prints of them, and the locking of one file.

## Rejected

- **GNU parallel's `sem`**, which counts holders and waits for as long as it is told. It keeps its count in files of its own, so a program that holds a turn with plain `flock` would not count, and the other project would have to take up GNU parallel, as would the dev shell and CI.
- **A lock in the clone's own folder**, as `main`'s compile has: another project's checks would not count.
- **One check at a time**, which would let each check's speed be judged as well: two fit on the machine, and a wait costs time too.

## Costs

A check beside another may still be noisy, and then its speed is judged by nothing. When a gate is killed and its check runs on, that check holds no turn until it ends. Who waits is given no place in a line: the first to look when a turn is free has it.

## Reversal

The time builds wait for a turn is in their reports and in the tally. If it outgrows what the crowded checks lost, the turns are more, or go.
