---
status: accepted
date: 2026-12-20
---

# D-029: Meetings reads the kernel's `py`

## Context

ST33 (EP14) builds evidence: `pinax evidence`, its list, and the rules `check` and the gate hold its lines to (brain.py
5822–6105, 6196–6306). Two of them rest on Python's `str` where the Meetings context reads a page:

- **`repr`.** A line under `## Evidence` not of the evidence form is reported as brain words it, quoting the line
  with Python's `repr` (`evidence line is not `…`: '- yesterday — not a date'`, brain.py 6104). The one copy of
  `repr` is the kernel's `py` (D-022).
- **`str.isspace`.** A line's form is judged on the line less its trailing whitespace (`line.rstrip()`), and the
  section's opening comment is found past leading whitespace, both Python's; the kernel's `py::is_space` is that
  test, the one Pages' `strip` reads.

Meetings reads the kernel's `date`, `clock`, `relpath`, `store`, `finding` and `refusal`, not `py`, so archcheck's A3
refuses both imports.

## Decision

Meetings reads the kernel's `py` beside its other kernel modules. Nothing else in the declaration changes.

## Rejected

- **A copy of `repr` in Meetings.** The drift D-022 removed, back in a fourth place (rule 4).
- **The composition root quoting the line.** The finding's message is the Meetings rule's, as N1's and the carry
  rule's are; the root would then word a rule it does not own.
- **Wording the finding without `repr`.** The finding's text is brain's at the published language, and its quoting
  tells a line with a trailing space or a tab from one without.

## Costs

One more context reads the kernel's quoting; a change to it reaches the evidence findings as well, as it should.

## Reversal

If evidence's findings stop quoting the line, the read is dropped.
