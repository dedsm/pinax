---
trigger: model_decision
description: "The recurring REVIEW pass and the LINT pass: working review's signals, trimming now.md, and the mechanical upkeep (schema, links, orphans, archiving, the log). Read before reviewing the store, archiving or linting. Putting the text of pages in order is consolidate.md."
---

# Workflows — review and lint

### 4. REVIEW — the recurring pass ("what's the state of things", start of a work session)

Read-only detection, then judgment. Nothing here is automatic: `pinax review` finds, you decide.

1. **`pinax review`** (or `--since 7` for the weekly cut). Then work the signals:
   - **Gone quiet / never verified** → *quiet* means no **activity** for longer than the page's
     threshold (`pinax config --page <ref>` shows both, with the evidence). Activity is a change
     to the body outside generated regions or to `status`, or a log line naming the page. **A
     stamp is none**: `verified`, `updated`, `next`, `due`, `attention`, `summary` and `tags`
     edits, a link rewritten by `pinax mv`, whitespace and mechanical commits do not count, and an
     area counts its descendants'. So `pinax set <page> verified today` records a re-check and
     **does not reset quiet**. For each, ask *is this still true?*, re-check the claims, update the
     body, stamp it; if it is genuinely dormant, say so (change `status`, or `attention:
     tracking`) rather than leaving it looking live.
   - **Blocked** → is it still blocked, and on what? A blocker with no named owner is a task.
   - **Orphaned / stalled goals** → the weekly touch in `goals.md`: wire `parent` on the
     work that serves an orphaned goal (or admit nothing does), and triage a stalled one as
     Reschedule / Delegate / Delete.
   - **Contradictions** → where two pages disagree, or a page disagrees with its own `## Drift`
     section, tell the user, and propose how to settle it or a round over the subject
     (`consolidate.md`).
   - **Oversized pages** → propose a round over their subject (`consolidate.md`), or, for one that is long on
     purpose, `pinax set <page> kept_long true`.
   - **History not linked** → link the history from its page's last line (`page-bodies.md`).
2. **Trim `mocs/now.md` (and `mocs/goals.md` — same rule).** Anything `review` now generates —
   per-page status, tier listings, a copied list of tasks, dates — is dead weight there and
   rots within days. Sort its content into *generated* (delete), *judgment* (keep: why this
   ordering, what you're deliberately not doing), and *obsolete* (delete). Show the proposed deletions and ask before applying.
3. Roll `index.md`'s `▶ Current focus:` pointer if it has moved; re-set `attention` where the
   real answer changed.
4. **`pinax log`** a one-line summary of what the review changed, `pinax check`, commit.

### 5. LINT — the mechanical pass (on request or when the store has grown)

It mends what a command finds, and leaves what pages say to a round (`consolidate.md`). Run and fix:

- **`pinax check --strict`** for schema/consistency issues (warnings become actionable here);
  stale `updated` dates vs `log.md`; over-long `summary` fields that have become changelogs; and
  the whole-store **state-reading** report, which is the half the commit gate deliberately does not
  block: work it down a page at a time, as `tracker-standings.md` says, and run it again.
- Orphan pages (in no MOC and no index line) → file them. **Person and org pages are not
  orphans** (their directory MOC catalogs them), and neither are events or digests that carry a
  `parent` — `check` warns on one that doesn't.
- `raw/` files that are notes you wrote for yourself → `pinax mv … --event` (see **Structure** in `AGENTS.md`). Heavy raw
  files `review` lists as undigested → digest the ones the agent keeps re-reading.
- **`pinax links`** for anything the gate predates (broken/ambiguous wikilinks, relative-path
  warnings); pages whose `status` is `done`/`archived`, but a history, which stays while its page does → **`pinax mv <page> archive/<slug>`**
  (it rewrites every `[[reference]]`, including path-qualified ones, and reindexes).
- `log.md` past ~400 lines archives itself with the next `pinax commit --log`: nothing to run
  (**`pinax rotate-log`** does it at once, mechanical, no approval needed). When it stays long, something in it or
  in `log-archive/` was never committed, or cannot be read: find whose it is, and have it committed, or mend it.
- **`pinax reindex`**; append a summary of changes to `log.md`; commit.

Git is the safety net.
