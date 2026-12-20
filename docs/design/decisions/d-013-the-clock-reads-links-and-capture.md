---
status: accepted, amended by D-033
date: 2026-12-19
---

# D-013: The activity clock reads Links' generated regions and wikilinks, and Capture's log files

## Context

ST19 builds the Activity context's crate: the clock that dates each page by its last substantive change in git
history (brain.py 6993–7168, 7605–7926). The declaration let Activity read Links' `graph` alone, Pages' `page`,
`schema` and `frontmatter`, and the kernel. The clock needs three facts other contexts own:

- **Generated regions.** A page's substance is its status line and its body lines outside the generated regions
  (brain's `_substance` calls `_blank_generated`): a reindex that rewrites a region is no activity. The regions'
  markers are Links' fact (`region::blank`, D-008, D-009).
- **Wikilinks.** A log line dates the pages it names (brain's `_log_targets` reads `WIKILINK_RE`): `[[x]]`,
  `[[x|label]]`, `[[x#heading]]` and `[[dir/x]]` each name x. The pattern is Links' (`wikilink::wikilink_targets`).
- **The log's files.** A log line a commit adds to log.md or to an archive dates the pages it names. Where the log
  and its archives live is Capture's fact (`log::LOG`, `log::ARCHIVE_DIR`).

Live work (`q --stale` judges a goal, initiative, project or area that is active or blocked) is Pages' fact: its
query and its validation each held a copy of the live statuses, and the clock would have made a third. It is now one
predicate in Pages' `schema` (`is_live_work`, `LIVE_STATUSES`, over the registry's `WORK_KINDS`, which Pages already
reads), and the clock reads it there: no new read.

The clock's own link blanking (brain's `_fold`, `\[\[[^\]\n]*\]\]` to `[[]]` before whitespace is dropped) is the
clock's fact, not Links': it judges two lines equal up to a link rewrite, and stays in the Activity crate. So does
which log files a line may move between: brain's clock reads any markdown file under the archives' folder, deeper
than the archives `rotate-log` writes, and the clock keeps brain's rule over Capture's folder.

## Decision

Activity reads Links' `graph`, `region` and `wikilink`, and Capture's `log`. Its crate calls `region::blank` for a
page's substance, `wikilink::wikilink_targets` for the pages a log line names, and `log::LOG` and `log::ARCHIVE_DIR`
for the log files a commit may add lines to.

The git adapter, which implements the clock's History port, reads the kernel's `date` too: a commit's author date is
parsed once, where git's output is parsed, into the kernel's `Date` the port carries. Its published `output` part names
`history.rs`, whose `git <verb>: <why>` details are the clock's degraded reasons (D-005's bookkeeping). Nothing else in
the declaration changes.

## Rejected

- **Copying the patterns and paths into the Activity crate.** A second copy of the region markers, the wikilink
  pattern or the log's paths is what rule 4 forbids: a marker, a link form or a folder changed in its owner would
  leave the clock judging another store.
- **Handing the clock the functions from the composition root.** The root would pass `region::blank` and the link
  reader as arguments to a pure function that has one caller: the dependency would be the same, only hidden from the
  declaration and its check.
- **Having Links compute a page's substance.** Substance (the status line, the folded body lines) is the clock's
  notion of change; Links would own a fact that only the clock reads.

## Costs

Activity depends on two more Links modules and on Capture's crate; a change to either reaches the clock's results, as
it should. The generated `clippy.toml` files are regenerated.

## Reversal

If Links' region or wikilink grammar comes to differ from what the clock must judge (a generated region the clock
should count as authored, a link form a log line uses that the lint does not), the clock gets its own reader and this
read is dropped.
