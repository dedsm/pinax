---
status: accepted, amended on 2026-12-30 while it was built (decision 2: the accent's lightness, a grey seen through and the names left out; as agreed, every colour kept its lightness)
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
2. **They change by a rule, not one by one**, in OKLCH, so that what contrasted still does: greys keep their lightness and
   take the hue of paper and wood; blue, and the green of the main button, become wood brown in light and terracotta
   in dark. Red, amber, purple and the green of a status stay: they mean something. The rule holds the few colours of the
   approved pictures, and every other goes to where its lightness falls between them. The pictures have the accent
   darker than Primer's blue in light, and its links lighter in dark, which keeps it apart from amber (4), so there its lightness follows them.
   Two names have a colour of their own: the line under a tab is the accent, and a box over the page in dark is raised from it.
   A grey that is seen through has more colour than the rule gives (2.5 times in light, 1.8 in dark), since the ground under it takes most of
   it. Names that say which colour they are (`--display-blue-…`, `--data-…`, `--label-…`) keep Primer's: no screen uses one, and
   one that did would show it.
3. **A library makes the conversion** (culori, which only the check uses: nothing Pinax ships holds it), and what the rule gives is generated and checked for freshness. The rule
   is Build and verification's, which writes the colours for the web app and for the site, a file for each: the site goes on
   importing nothing of the web app (D-074, decision 2).
4. **The accent stays apart from amber and red in both schemes**: a link is never taken for a date that is near.
5. **The site has the same colours, written by the same rule**, those of its code among them, whose themes write Primer's with no name. What a session's program colours itself stays as it sent it.

6. **The selected part of a date** is painted by the browser in its own blue, which it lets no page name. Turning the hue of the parts by 170
   degrees while the field has the focus makes it brown. The digits' ink turns too, a shade too small to see on near black or
   near white, and is warm again once the field is left.

## Rejected

- **The accent alone**: brown on cold greys, two palettes on one screen.
- **Each colour chosen by hand**: about 370 in each scheme, and one more with each new version of Primer.
- **Another design system**: the components are not what was asked to change.

## Costs

A new version of Primer may bring a colour the rule serves badly, which the pictures of the screens show.

## Reversal

If Primer came to offer themes of one's own, its way would replace the rule.
