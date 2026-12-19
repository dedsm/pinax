---
status: accepted
date: 2026-12-20
---

# D-021: Configuration reads the kernel's date, Links the pages' slug

## Context

ST81 (EP17) swaps code each context kept of its own for one copy. Two of its swaps reach a module the reader's
declared reads do not name, which archcheck's A3 refuses:

- The configuration held its dates as `toml::value::Date`, the pages and every other context as the kernel's `Date`
  (jiff's civil date, 0001-01-01 to 9999-12-31), and Links converted each page date into toml's to lay it in a
  setting's chain (`inherit.rs`'s `own`). Two date types, and a date the configuration accepted that no other context
  could hold: year 0, which TOML reads and brain refuses (Python's `date` cannot hold it, so its TOML reader fails).
  One type means Configuration's `value` and `validate` name the kernel's `date`.
- `pinax mv`'s destination (Links' `relocate.rs`, `destination`) restated `Slug::parse`'s rule (Pages' `slug.rs`):
  the same reading as a path, the same part whitelist. One reader means Links names Pages' `slug`.

## Decision

Configuration reads the kernel's `date` beside `relpath`, `store`, `finding`, `difflib` and `manual_table`: a date
key's value is the kernel's `Date`, converted once where the value is checked. A TOML date the calendar has no day
for (year 0) refuses the file as brain's reader does: one syntax error at the value's line and column, in brain's
words (`Invalid date or datetime`).

Links reads Pages' `slug` beside its other Pages reads: `destination` parses the destination with `Slug::parse`, then
checks it has two parts or more and that the first is a bucket. Nothing else in the declaration changes.

## Rejected

- **Configuration keeps toml's date.** Two date types for one fact, a conversion in each reader, and the year-0 date
  the rest of Pinax cannot hold stays accepted (rule 4).
- **The kernel converting from toml's date.** The kernel would depend on toml, which none of its other readers need.
- **Pages exposing a destination reader in a module Links already reads (`discover`, `page`).** A move's destination
  is Links' rule; putting it in Pages to dodge the read only hides the same dependency from the check.
- **Links keeping its own slug reader.** The second copy of the whitelist rule the story deletes.

## Costs

Configuration depends on one more kernel module, as every other content context already does; Links on one more Pages
module, so a change to the slug's rule reaches `mv`'s destination, as it should.

## Reversal

If the configuration comes to need a date the kernel cannot hold, or a move's destination a rule the slug's does not
give, the read is dropped with its swap.
