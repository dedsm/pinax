---
status: accepted
date: 2026-12-24
---

# D-050: The day's components of our own, and Blankslate

## Context

The day's approved pictures (`docs/design/web-app/day-*.png`, 2026-12-24) show rows that hold an icon, a title, a second
line and a time at the right, dates on calendar tiles, and an empty sheet that says nothing needs the person. D-043 asks
for a record for a component of our own and for an experimental one of Primer's. The guide names all three.

## Decision

1. **`Row`** is ours: Primer has no row with a second line and a time whose whole surface opens a page while only its
   title is the link's name. It is a list item laid out from Primer's tokens, the link stretched over it.
2. **The calendar tile** is ours: a weekday, a day and a month in a bordered box, of Primer's tokens alone.
3. **`Blankslate`**, experimental in Primer, says the sheet is empty. It is imported in `web/src/ui/` alone.

## Rejected

- **The list screen's row** for the day's: there the link wraps the row, so its name is all the row says; on the day the
  link is the title alone, stretched over the row, so that a mark, a flag and a time are not part of its name. The two
  share the time at the right.
- **`ActionList`** for the rows: its item is a control, its trailing slot takes no icon and colour beside the words, and
  a marked label beside the title would be part of the control's name.
- **`DataTable`**: experimental as well, and a table of columns where the day is a list.
- **A plain `Text` for the empty sheet**: the guide asks for the component a person knows from GitHub.

## Costs

Two components of our own to hold against Primer's look, and an experimental one that may move between releases.

## Reversal

A Primer release with a row or a date component that does this, or `Blankslate` changing under us.
