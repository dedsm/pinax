---
status: accepted, amended by D-102 (the bundle's warning)
date: 2026-12-25
---

# D-056: A review's page, and what of a person's performance is told only when asked for

## Context

Reviews and evidence were found by typing a name, and read as the plain page. A person's page said nothing of them, not
even that there were any (D-054). A review has to be found before its week, with all that is gathered for it, and the
person it is about may be looking at the screen.

## Decision

1. **Views gathers and words it** (`page/reviews.rs` and `work/reviews.rs`, behind its surfaces `page` and `work`): the
   parts of a review and their order, the groups of its evidence, whose it is, the time it covers, and a person's
   `Performance`. Its `owns` says so. The facts are Meetings': what `perf` collects, which cycles there are and which is
   missing. No context reads anything new.
2. **A finished review's evidence is read back from the region its page keeps.** Meetings, which writes that region, reads
   it (`kept.rs`), the names of its lists declared once for both. What cannot be read stays as written, since nothing of a
   review may be lost silently. It is never gathered again: a promise closed since would change what was judged.
3. **A person's page is sent dates and counts, and no word.** `Show evidence` is a second request, for the lines counted
   alone, behind the same token as every answer that holds a store's text, and `no-store` as each of them is (all the app
   answers is, but its own built files, the script, the stylesheet and the icon, which hold nothing of a store and are named by
   their bytes: the browser keeps them for good). Hiding words that were already sent would leave them in the
   browser for whoever looks. The lines live in the open block's own state, dropped when the page is hidden, so Back,
   which shows a page as it was left, does not bring them.
4. **A review says whose it is, never its page's title**, in the list and on its own page: a title is free text, and may say
   what was judged. When the subject is no page of the store, it is the name the subject has. An evidence page has its title on
   its own sheet alone, being opened by whoever asks for it. D-049's rule that a review is in
   no list is narrowed so. The tab, the address and what the browser keeps have the neutral id, as before.
5. **A review's date has its year past half a year (183 days).** Reviews come twice a year, so the next one is often in
   another calendar year and still near, and the last one but one in this year and far. Every other date keeps the
   rule of its year not being the day's.
6. **A part that moved is not marked.** The assessment goes above the evidence once it has text; what stood there before is
   put in the new order before the two are compared (`reviews.rs` in Web), so only the words that differ are marked.
7. A finished review has no `Start a session`: it no longer changes, and `pinax perf --write` refuses it.
8. **The bundle's warning is at 1400 kB** (1600 since D-102), up from 1200 (D-048): the app is about 1350 kB with this.

## Rejected

- **The lines sent with the page, hidden until asked for**: they would be in the browser's memory and in its tools.
- **The region of a finished review shown as text**: it holds the paths of pages and the marks of a generated list, which are
  not words for a reader.
- **A command or a contract for the counts**: `pinax perf --json`, `--list` and `pinax evidence --list` hold these facts already.
- **`Make its page` beside `no page yet`**: every change to a review comes with its own story.

## Costs

A person's page also reads the review cycles, and an open review's page reads the tasks and the whole log, as `pinax perf`
does. A change of the region's form has to keep what older pages hold readable, or leave it as written.

## Reversal

If dates and counts prove to tell too much in front of the person, `Performance` closes as a whole, behind the same ask.
