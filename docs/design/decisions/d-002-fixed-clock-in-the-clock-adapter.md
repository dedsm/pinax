---
status: accepted
date: 2026-12-12
---

# D-002: FixedClock lives in the clock adapter; the kernel keeps a StoppedClock

## Context

The declaration contradicted itself. The kernel context said it owns "Clock port + FixedClock (the one test seam's
value type)" and the Clock port listed "kernel FixedClock" as an adapter, while the clock adapter context's surface is
`["system", "fixed"]`, `code-map.md` names `pinax-clock/src/{system,fixed}.rs`, and story S1's E01 asks for "the clock
adapter crate with SystemClock ... and FixedClock, parsed from a PINAX_NOW value". E01 was built as the story says, and
its review (2026-12-12, finding F2) kept the mismatch, adding that the kernel then had no in-memory Clock for domain
tests, which the declaration requires ("shared ports' in-memory versions live in kernel").

Reading PINAX_NOW needs the local time zone (TZ, TZDIR, zone files), which only the adapter may read; so the parser and
the clock it returns belong in the adapter.

## Decision

- `FixedClock`, parsed from a PINAX_NOW value in the local zone, is the clock adapter's (`pinax_clock::fixed`). The
  composition root picks it when PINAX_NOW is set.
- The kernel owns the Clock port and `StoppedClock`, a clock stopped at one `LocalDateTime`: the in-memory Clock every
  context's domain tests hold, so no domain crate needs the adapter.
- `architecture.toml` (the kernel's `owns`, the Clock port's adapters) and the glossary's "fixed clock" entry say so.

## Rejected

- FixedClock in the kernel with the parser in the adapter: E01's frozen test calls `pinax_clock::fixed::FixedClock::parse`,
  and a type alias cannot carry an inherent `parse` across crates; it would also split one value from its only reader.
- Leaving the kernel without an in-memory Clock: every context would write its own stand-in (E01's kernel test already
  had to), against the declaration's rule for shared ports.

## Costs

Two clock types with fixed values: `FixedClock` (adapter, from PINAX_NOW) and `StoppedClock` (kernel, for domain
tests). Their names say which is which.

## Reversal

A need to build a FixedClock from a value inside a domain crate, or a second reader of PINAX_NOW.
