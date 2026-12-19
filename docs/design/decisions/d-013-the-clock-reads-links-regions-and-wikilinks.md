---
status: accepted
date: 2026-12-19
---

# D-013: The activity clock reads Links' generated regions and wikilinks, and the registry's work kinds

## Context

ST19 builds the Activity context's crate: the clock that dates each page by its last substantive change in git
history (brain.py 6993–7168, 7605–7926). The declaration let Activity read Links' `graph` alone, Pages' `page`,
`schema` and `frontmatter`, and the kernel. The clock needs three facts other contexts own:

- **Generated regions.** A page's substance is its status line and its body lines outside the generated regions
  (brain's `_substance` calls `_blank_generated`): a reindex that rewrites a region is no activity. The regions'
  markers are Links' fact (`region::blank`, D-008, D-009).
- **Wikilinks.** A log line dates the pages it names (brain's `_log_targets` reads `WIKILINK_RE`): `[[x]]`,
  `[[x|label]]`, `[[x#heading]]` and `[[dir/x]]` each name x. The pattern is Links' (`wikilink::wikilink_targets`).
- **Work kinds.** `q --stale` judges live work (brain's `is_live_work`: a goal, initiative, project or area that is
  active or blocked), and the kinds that carry work are the Configuration registry's `WORK_KINDS`, which Pages'
  query and milestones already read.

The clock's own link blanking (brain's `_fold`, `\[\[[^\]\n]*\]\]` to `[[]]` before whitespace is dropped) is the
clock's fact, not Links': it judges two lines equal up to a link rewrite, and stays in the Activity crate.

## Decision

Activity reads Links' `graph`, `region` and `wikilink`, and the Configuration context's `registry`. Its crate calls
`region::blank` for a page's substance, `wikilink::wikilink_targets` for the pages a log line names, and
`registry::WORK_KINDS` for live work. Nothing else in the declaration changes.

## Rejected

- **Copying the patterns into the Activity crate.** A second copy of the region markers or the wikilink pattern is
  what rule 4 forbids: a marker or a link form changed in Links would leave the clock judging another language.
- **Handing the clock the functions from the composition root.** The root would pass `region::blank` and the link
  reader as arguments to a pure function that has one caller: the dependency would be the same, only hidden from the
  declaration and its check.
- **Having Links compute a page's substance.** Substance (the status line, the folded body lines) is the clock's
  notion of change; Links would own a fact that only the clock reads.

## Costs

Activity depends on two more Links modules and on the Configuration crate's registry; a change to either reaches the
clock's results, as it should. The generated `clippy.toml` files and the loop's `declaration.json` are regenerated.

## Reversal

If Links' region or wikilink grammar comes to differ from what the clock must judge (a generated region the clock
should count as authored, a link form a log line uses that the lint does not), the clock gets its own reader and this
read is dropped.
