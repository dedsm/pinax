---
status: accepted
date: 2026-12-20
---

# D-022: The kernel holds Python's `repr`, which Pages, Encryption and the clock adapter read

## Context

ST83 (EP17) leaves one copy of code three crates each kept. Python's `repr` of a string, which brain's messages and
store bytes quote a value with, was written three times: Pages' `py.rs` (`repr`, under `repr_list`, which writes
store bytes), Encryption's `state.rs` (`py_repr`, a filter value in the crypt state's detail) and the clock adapter's
`fixed.rs` (`py_repr`, the value of a bad `PINAX_NOW`). The copies had drifted: Pages' escaped what Python does not
print from U+007F to U+00A0 and the Unicode spaces, the other two only the control characters. No crate writes
Python's `repr` (D-003), so one copy stays, and the three readers must reach it. The only context all three read is the
kernel; a module there that none of them names is past its surface, which archcheck's A3 refuses.

## Decision

The kernel gains a module `py`: Python's `str.isspace` (which `repr` escapes by, and Pages' `strip` reads) and `repr`,
moved from Pages, whose copy is the one that matches Python more closely and writes store bytes. The kernel's
`surface` and `owns` name it, and Pages, Encryption and the clock adapter each read it beside their other kernel
modules. Pages keeps `strip`, `lstrip`, `rstrip` and `repr_list` over it. Nothing else in the declaration changes.

## Rejected

- **Pages publishing its `repr`, the others reading Pages.** Encryption and the clock adapter do not read Pages, and
  a quoting rule is no fact of the pages; two new reads of a core context to dodge one module of the shared kernel.
- **Each crate keeping its copy.** The three copies the story deletes, already drifted apart (rule 4).
- **A crate of its own for Python's string rules.** A crate for twenty lines, and still a read for each of the three.

## Costs

One more kernel module that three contexts read, so a change to how Pinax quotes a value reaches the crypt state's
detail and the clock's refusal as well as the pages, as it should. A filter value or a `PINAX_NOW` holding a character
from U+007F to U+00A0 or a Unicode space other than U+0020 is now quoted as Python quotes it, escaped.

## Reversal

If one reader comes to need a quoting brain's other readers do not share, it keeps its own and drops the read.
