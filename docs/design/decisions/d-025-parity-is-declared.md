---
status: superseded by D-040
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

D-004's Reversal had already fired, unnoticed: it narrows the relaxation once a crate that exists keeps an unused
read through two stories, and archcheck printed those reads only as notes, which nothing reads. Lifecycle had kept
its reads of capture, commits and links since its crate arrived (through ST16, ST24, ST30, ST44, ST81 and ST82), and
Commits its read of encryption (through ST17, ST21, ST27 and ST82). Each long-unused read was weighed here against
the stories still open:

- Lifecycle → capture, commits, links: ST35 (`pinax sync`) writes its log entry (capture's `log`), reindexes the
  staged tree and makes the mechanical commit (commits' `reindex_staged` and `commit`) and normalises the index's
  regions (links' `region` and `index`). Kept, for ST35.
- Commits → encryption: no open story names Commits; `pinax commit` refuses plaintext through the gate and git-crypt's
  clean filter, never through encryption's `state`. Dropped from the declaration in this change.
- Meetings → attention, promises: ST32 (meeting items in the day) and ST33 (evidence's people). Kept.
- Views → meetings: ST32-ST34 (the meet, evidence and perf views). Kept.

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
- **Apply D-004's Reversal as written (relax only contexts without a crate).** Every crate exists now, so it is
  equality today: the reads ST32-ST35 are about to use would have to be cut and grown back, the churn D-004 rejected.
  The Reversal's purpose, no read kept unused without a reason, is met here instead: each long-unused read is named
  above with the open story that uses it, and the one with none (Commits → encryption) is dropped.

## Costs

One key in `[project]` and one condition in archcheck. Until someone sets it, an unused read stays a note; the
honest-declaration half comes back only when parity is declared, no longer by itself. Commits' read of encryption
is dropped.

## Reversal

If parity is reached and the key is left false (S15 lands with notes still listed), or a read named above is still
unused once the story named for it has landed, A2 returns to deriving parity from something archcheck can see, such
as the epics' stories all done, and the read is dropped.
