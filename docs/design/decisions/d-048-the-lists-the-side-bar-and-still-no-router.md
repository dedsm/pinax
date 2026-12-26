---
status: accepted
date: 2026-12-24
---

# D-048: The lists, the side bar, and still no router

## Context

The web app gains a side bar and a list of each kind of work, so it has a third kind of address (`/lists/<kind>`), which
D-043 named as the time to weigh a router again. The lists and the tree also need words and order that no contract holds.

## Decision

1. **Still no router.** The third kind of address takes one name from a fixed set and no other parameter. It needs what
   the other two need: a screen left stays mounted in React's `Activity`, is read again only when the store changed, and
   restores scroll and focus. A router would add a table of three addresses, each read today by the
   feature that opens it (its `place`, D-075) and by one branch in the server, and would take over `web/src/history.ts`, while
   `web/src/shared/opening/opening.ts` would still have to hold the screens. Weigh it again when an address takes parameters or a screen has addresses of its own.
2. **Views** gains `work`: the lists of each kind of work and the side bar's tree, their groups, order and words, from
   the store's pages, the days Pinax calls them quiet and today. It reads Pages' `schema`, `resolve` and, in its tests, `frontmatter`
   besides what it read, and Web reads `work`. The composition root hands Views the quiet pages of the day's briefing,
   and the name a browser may keep a branch by.
3. **What the side bar remembers is a cookie**, `pinax.side`, a year long, `SameSite=Strict`: whether it is shown and the
   150 branches last folded or unfolded. Each run of `pinax web` has another port, so another origin, whose
   `localStorage` is empty; a cookie is the only store of the browser's that a host has whatever the port. That is why
   D-043 refuses one for the token, and the same property is what is wanted here, for what is no secret. AC120c said no
   cookie is set; it now says so of the token, and of every answer of the server: the browser's side alone writes this one.
4. **A branch is kept by a digest of its path** (`kept_id` in Web): the browser stores which branches are unfolded, and
   a digest holds no title and no path. A page renamed or moved is folded as Pinax says again.
5. The browser narrows a list to the titles that hold the words typed, letter case and accents aside, since nothing else
   of the row is searched and each key would otherwise be a request.
6. **The bundle's warning is at 1200 kB** (1400 since D-056), up from 1000: Primer's tree, navigation list and dialog take the one bundle to
   about 1090 kB. It is read from the binary over the loopback, so splitting it would save nothing.

## Rejected

- **React Router, TanStack Router, Wouter** for the reasons of D-043, which the third address does not change.
- **A page's neutral id** (`n-…`) for what the browser keeps: only meeting and review pages have one.

## Costs

A browser sends the cookie to every server on 127.0.0.1, so another program listening there learns that Pinax is used,
whether the side bar is shown and how many branches were folded, with their digests. A digest of a path can be guessed
by someone who knows or guesses the store's paths.

## Reversal

An address with parameters, or a screen with sub-addresses, asks the router question again.
