---
trigger: model_decision
description: "A round over a subject, or over the whole store: each fact gets one home, what is over moves to the histories, contradictions are settled, long pages are shortened or split, and another agent looks for what went missing. Read before putting pages in order, splitting one, or settling what pages disagree on."
---

# Workflows — a round over a subject

`/pinax --consolidate [<subject>]`, or a person who asks for the same in their own words. It is the one way pages are put
in order: what a page may hold is in `page-bodies.md`, and this is how pages are brought to it.

**Asking for a round is the approval.** In a round you move, split and settle without asking, and ask nothing in the
middle: what you could not settle is shown at the end. With no round asked for, as when a review led you here, propose
the split or how to settle the contradiction first, or propose a round.

## The round, one subject at a time

1. **Take one subject**, from a tree with nothing uncommitted (`git -C <store> status --short` prints nothing) to a commit
   of its own, checked before it is made. What is uncommitted and not yours belongs to another session: leave it, and say
   that the round waits for it. For the whole store, list the subjects first (each area with what is below it, then what
   is left) and take them one after another. You may stop after any, and go on another day: `log.md` says which are done.
2. **Read every page that speaks of it.** `pinax find "<words>" --limit 30` in several wordings, until a search brings
   nothing new; open each page whole, the `Records` too, and what they link to for a fact of the subject.
3. **Choose for each fact the page that owns it**: the live project for work under way, the area or goal for what lasts,
   the reference page for how a thing is, the person's page for a person (but how they do at their work stays on the evidence,
   review or meeting page it is on: `meetings-and-reviews.md`). Make sure the fact stands there whole,
   with its date, how sure it is and its source, **before** any copy goes.
4. **The newest dated source wins.** Rewrite the statement that is out of date; never add a newer one under it. Where no
   source settles it, write on the owning page that the sources disagree, with both and their dates.
5. **Put a bare link in a copy's place**: `see [[page]]`, with no status, no figure and no summary of what is behind it.
6. **Bring each page's opening and length to what `page-bodies.md` says**, by the steps below, until `pinax review` names
   none of the subject's pages under `Oversized` or `History not linked`.
7. **Bring `summary` and `next` up to date** where they say an old thing: `pinax set <page> <field> "…"`.
8. **Leave as they are** the dated records (events, past meetings, evidence, digests, the entries of `## Decisions` and
   `## Execution log`, which may move to a history but are never reworded), `raw/`, `log.md`, and what Pinax generates.

### A page that is too long

Past `pages.max_characters` (`pinax config`), cheapest step first. One that is long on purpose, as a how-to or a
directory, stays: `pinax set <page> kept_long true`.

1. **Delete what a tool now generates**: status prose, lists of next actions and of links, which `next`, `links` and
   `pinax review` hold.
2. **Delete what duplicates a system of record**: a section that restates a document, a tracker's issue or a repo's docs
   becomes its link, the identifiers under `## Tracker` (`tracker-standings.md`). `pinax check` finds a status word beside
   an issue key; prose that restates a tracker with neither is yours to find.
3. **Collapse accumulated status**: two "where it stands" sections become one rewritten `## Current state`.
4. **Move what is over to the page's history**, verbatim, and link it from the last line: superseded decisions and
   analysis, past events, a finished execution log.
5. **Split into a hub + children**, only if it is still too long: then it holds several kinds of content, not too much
   of one.

### Splitting a page into a hub and its children

The hub says what is true now, in one screen; the reference material is behind it.

1. **Sort the sections by nature, not by date**: what is live (status, open, decisions) stays on the hub, reference (the
   worked-out design, invariants, runbooks) goes to a child, what happened goes to the history.
2. **Move verbatim, by line range** (`sed -n 'A,Bp'`), and never reword a section in the step that moves it: that is how
   content goes missing unnoticed.
3. **A child has `parent: "[[hub]]"`, and its kind follows its life.** One that can close while the hub stays open is a
   `project`, which `pinax review` follows by itself; reference material is a `resource`, listed in the hub's
   `## Sub-pages`. Never pick a kind to game the index. `pinax q --under <hub>` lists them all.
4. **Compare the headings**: those of `git -C <store> show HEAD:<page>` against those of the hub, its children and its
   history. Only a heading you meant to drop may be missing.

**Leave a merge that stops making sense.** Two sections with like titles may serve different readers. When merging them
would cost content for looks, leave both, and say so at the end.

## Check it, then commit

1. Run `pinax check` and `pinax links`, and mend what they say.
2. **When more than five pages changed** (made, moved and removed ones count), start an agent that did not make the
   change. Give it this file, the subject, the pages that changed, and the lines taken out: those that begin with `-` in
   `git -C <store> diff HEAD -- <the subject's pages, both sides of a move>`. It:
   - looks for each fact in those lines where it should stand now, and puts back what is missing;
   - mends a sentence that says more or less than its source;
   - opens each link that took a fact's place, to see that the page behind it says the fact.

   It commits nothing, and tells you what it changed. Then run `pinax check` and `pinax links` again.
3. `pinax commit --checked --log "Put in order: <subject> — [[page]]" <paths…>`, with every page of the subject you both
   wrote. A commit that changes where a live page stands asks about the related pages: the round has read them, so
   `--checked` is true. When a person's page changed with a series, a meeting, a review or evidence that names them, the
   person's page goes first, in a commit of its own: the gate refuses the two together (`meetings-and-reviews.md`, N2).

A subject is taken back by "Undoing a commit" in `encryption.md`, which has the steps to take back an older one.

## Show what it did

When the subject is done, or when you stop, tell the person:

- **What moved where**, in a few lines.
- **Each disagreement no source settles**, with both sides and where it is written.
- **The tasks and questions that follow**, with who could answer each. Look at `pinax task list` first, so that you
  propose none that is there. When they agree, add them (`pinax task add`): never a judgment, nor a sensitive page's name.
