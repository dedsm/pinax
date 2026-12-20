---
status: accepted
date: 2026-12-20
---

# D-025: Parity is declared in the declaration, not read from which crates exist

## Context

D-004 let A2 check only "nothing more" until parity, then "nothing more, nothing less". It took the last declared
crate's arrival as the sign of parity ("When the last declared crate exists (at parity, before the switch in S15)").
That held only while the last crate would come last. ST31 (EP14, 2026-12-20) created `crates/pinax-meetings`, the
last context with a `crate` key and no crate directory, far from parity. The full check then failed A2 on seven
reads no code makes yet, all of them reads the target architecture means: commits → encryption; lifecycle →
capture, commits, links; meetings → attention, promises (ST32's meeting items and ST33's evidence); views → meetings
(the meet, evidence and perf views). Nothing about the code's honesty changed, only the trigger.

## Decision

`[project] parity` in `architecture.toml`, false by default, says whether the code has reached parity. A2 is
equality ("nothing less" too) only when it is true and every context that declares a `crate` has its crate
directory; before that, an unused declared read is a note, as D-004 has it. The story that reaches parity sets it
to true, in its own change, beside the switch D-004 names (S15). archcheck's fixture `unused-read-at-parity`
declares parity, and a test proves that the same tree without it passes with a note.

## Rejected

- **Drop the unused reads from the declaration now and add them back story by story.** It is the cut-and-grow
  D-004 rejected: the declaration would describe today's code instead of the target, and each re-added read is a
  map change of its own.
- **Add the seven Cargo dependencies with no code using them.** It satisfies the check and says something false:
  the dependency claims a use that does not exist, which is what "nothing less" is there to catch.
- **Keep the relaxation for crates that exist (D-004's Reversal).** It narrows the wrong way: every crate exists
  now, so nothing would be relaxed and the same seven failures would stand.

## Costs

One key in `[project]` and one condition in archcheck. Until someone sets it, an unused read stays a note; the
honest-declaration half comes back only when parity is declared, no longer by itself.

## Reversal

If parity is reached and the key is left false (S15 lands with notes still listed), or a note goes unanswered for
two epics after its read's story lands, A2 returns to deriving parity from something archcheck can see, such as
the epics' stories all done.
