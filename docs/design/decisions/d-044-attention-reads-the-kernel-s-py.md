---
status: accepted
date: 2026-12-24
---

# D-044: Attention reads the kernel's `py`

## Context

The line `pinax where --hook` gives for the page a session was started from goes to an agent that acts as the person, and a
file's name can be a stranger's. So the path is quoted, as the glossary defines quoted. The one copy of that
quoting is `repr`, in the kernel's `py` (D-022). Attention words the line (D-043) and reads the kernel's `date`, `clock`,
`relpath`, `finding` and `manual_table`, not `py`, so archcheck's A3 refuses the import.

## Decision

Attention reads the kernel's `py` beside its other kernel modules. Nothing else in the declaration changes.

## Rejected

- **A copy of `repr` in Attention.** The drift D-022 removed, back in another place (rule 4).
- **The composition root quoting the path.** The line is Attention's, and the root would then hold half of how it reads,
  the half that keeps a name from speaking for the person.
- **Rust's own `{:?}`.** It always takes double quotes and escapes otherwise, so the line would not be quoted as every other
  message quotes.

## Costs

One more context reads the kernel's quoting; a change to it reaches the hook's line as well, as it should.

## Reversal

If the line stops naming the page by its path, the read is dropped.
