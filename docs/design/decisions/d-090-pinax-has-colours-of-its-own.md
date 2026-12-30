---
status: accepted
date: 2026-12-30
---

# D-090: Pinax has colours of its own, made from Primer's by one rule

Amends D-043 (the design system's colours are Pinax's) and D-074 (the site's too).

## Context

In Primer's own colours Pinax looks like GitHub. Its name is Greek for a tablet to write on, and its icon, approved on
2026-12-30, is a pair of them in wood and wax. The palette was drawn and approved with it, the main colours of text
measured on each ground: the least contrast was 4.6, where 4.5 is asked for.

## Decision

1. **The components, spaces, type and names of colours stay Primer's.** Only the colours those names stand for change.
2. **They change by a rule, not one by one**, in OKLCH, each keeping its lightness, so that what contrasted still does:
   greys take the hue of paper and wood; blue, and the green of the main button, become wood brown in light and terracotta
   in dark. Red, amber, purple and the green of a status stay: they mean something.
3. **A library makes the conversion**, and what the rule gives is generated and checked for freshness. The rule
   is Build and verification's, which writes the colours for the web app and for the site, a file for each: the site goes on
   importing nothing of the web app (D-074, decision 2).
4. **The accent stays apart from amber and red in both schemes**: a link is never taken for a date that is near.
5. **The site has the same colours, written by the same rule.** What a session's program colours itself stays as it sent it.

## Rejected

- **The accent alone**: brown on cold greys, two palettes on one screen.
- **Each colour chosen by hand**: about 370 in each scheme, and one more with each new version of Primer.
- **Another design system**: the components are not what was asked to change.

## Costs

A new version of Primer may bring a colour the rule serves badly, which the pictures of the screens show.

## Reversal

If Primer came to offer themes of one's own, its way would replace the rule.
