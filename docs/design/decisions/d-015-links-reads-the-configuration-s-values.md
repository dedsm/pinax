---
status: accepted
date: 2026-12-19
---

# D-015: Links reads the configuration's values

## Context

ST51 builds field inheritance in Links, as the declaration has it own ("field inheritance (resolve_field
incl. quiet_days rule)", `inherit` in its surface, its reads of Configuration `resolved` alone). A per-page setting's
lowest layer is a configuration key: `quiet.<attention>`, `quiet.blocked`, `due.lead_days`, `tasks.owed_alert_days`,
`meetings.grace_days`, `reviews.cycle`, `reviews.anchor` (brain.py 2374–2444). Its value is the configuration's
`Value`, which `Resolved::value` returns; the layers above it (an ancestor's or the page's own) are values of the same
kinds, a count, a cadence or a date, and `config --page` shows and serialises each layer's value as `config` shows its keys
(brain's `_fmt_value` and `_config_json_value`, one rule each in Configuration's `value` and the command line's
`config`).

The review of ST51 found two ways around the read, both worse: a re-export of `Value` under `resolved`, which named
the type outside the declared reads where archcheck could not see it; then a Links-owned copy of the type, its
rendering and its JSON, built through `Value`'s accessors, which kept the read (the accessors are `value`'s) and made
a second source of how a value is shown.

## Decision

Links reads Configuration's `value` beside `resolved`. A setting's chain holds the configuration's `Value`, the
page's and the ancestors' own values typed into it (an int field as `Value::Int`, a date field as `Value::Date`, the others as `Value::Str`), and
`config --page` shows and serialises it with the configuration's rules. Nothing else in the declaration changes.

## Rejected

- **Re-exporting `Value` from `resolved`.** The use is the same; only its name moves out of the check's sight.
- **A Links-owned value type.** A second `_fmt_value` and `_config_json_value` that rule 4 forbids, and the read stays
  through the accessors.
- **`Resolved` returning what a setting needs (shown text, a JSON value).** Configuration would grow a rendering per
  caller, and the JSON would cross into a crate that has no JSON of its own.

## Costs

Links depends on one more Configuration module; a change to how a value is held reaches inheritance, as it should.

## Reversal

If inheritance comes to need values the configuration does not hold (a setting with no configuration key), the chain
gets its own type and this read is dropped.
