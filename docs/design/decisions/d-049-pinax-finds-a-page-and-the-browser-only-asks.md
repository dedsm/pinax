---
status: accepted
date: 2026-12-24
---

# D-049: Pinax finds a page, and the browser only asks

## Context

The web app gains a box that finds any page by its title or file name. D-048 has the browser narrow a list itself, over
rows it already holds. The box reaches every page of the store, the reviews and the evidence about a person among them,
so the browser would have to hold every title, and whom each such page is about, before anyone asked. What is typed may
itself be a person's name.

## Decision

1. **The server finds.** What is typed goes in the body of `POST /api/find`, with the token, never in an address, so no
   history, log or referrer holds it; the answer is `no-store`, and neither side keeps the words. A key typed while a
   request is under way ends it, so an answer for older words is never shown.
2. **Views** gains `find`: which pages the words find, which were worked on last, their order and a row's words. It reads
   nothing Views did not. Web reads `find`. The composition root hands it the pages, and each page's own date from
   Activity's clock, read within the day's time budget.
3. **Views' lists are of each kind of page**, no longer of work alone (D-048): people, meetings and the other pages have their
   groups, order and words where work has them, from what Meetings and reviews says of a series, a meeting and its topics, so
   the browser words nothing and a page's list is decided once.
4. **A review or evidence page is told only when asked for**: an evidence page is in no list and no count, a review in
   those of `Reviews` alone, by whose it is (D-056), and neither is among the pages worked on last. Whether a page is one is decided once, by `about` in Meetings and reviews.
5. **Accents are set aside with `unicode-normalization`**: canonical decomposition, its combining marks dropped, the
   Unicode marks (`\p{M}`) the browser drops to narrow a list, so both boxes hold the same words equal.

## Rejected

- **Every title sent to the browser, to find there**: quicker by a request over the loopback, but it puts who is
  reviewed in the page's memory on every screen.
- **A ranked or fuzzy matcher** (`nucleo`, `fuzzy-matcher`): the order wanted is open, then the start of the title, then
  the title, which a person can predict; a score is not.
- **Primer's `SelectPanel` and `Autocomplete`** for the box: the first chooses values for a field and filters what it was
  given, and the second closes its rows as a menu under a field; the box is Primer's `Dialog`, `TextInput` and `ActionList`.

## Costs

Every key reads the store's pages again. An empty box also reads the clock of activity, as the day does.

## Reversal

A store so large that a key's answer is felt asks for an index the server holds between requests.
