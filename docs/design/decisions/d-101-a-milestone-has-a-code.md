---
status: accepted, amended on 2026-12-31 (decision 5, added: how the app changes a milestone; decision 6, added: every open milestone in one list)
date: 2026-12-30
---

# D-101: A milestone has a code, which a commit gives

## Context

A milestone is a line of a page, told from another by its words and its date alone. What moved since the last meeting compares two versions of a page, and takes one
milestone for another when words repeat, as a monthly report's do. No command could name one, so each was typed and ticked by hand.

## Decision

1. **A code at the end of the line**, `^m` and four letters or digits, the form that Obsidian and others use for a line that can be linked to. It is derived from the milestone's words and date when it is given, and again
   while another on the page has it, and it stays when they change. Pages owns the form, what a code is made from and what each command makes of the lines.
   How an id is derived, of what letters, and made again while it is taken, is what neutral ids do already: the two share it, in Kernel's `derived`, which Pages and Meetings read.
2. **A commit gives the codes that are missing**, and another to a copied line, in the one place where it already writes what a page's commit brings with it. A line may be typed by hand,
   and then has a code from its first commit on. Commits reads Pages' `milestones` for it, and Links' `blanking`, which says what of a page is text: its `reads` have both. It gives them to pages alone, as Pages'
   `discover` says what a page is: a capture is kept as it came.
   What each command makes of the lines is Pages' `milestone_edits`, and what `pinax milestone list` says is Views' `milestones`.
   A screen of the app shows a page's text as Views' `page` gives it, without the codes, so Web reads nothing of Pages for it.
3. **`pinax sync` gives the milestones of before their codes, once**, as a mechanical change.
   A code is no news and no change of what a page says: what was read of a page, where it was moved to and which lines a commit adds are told from its text without the codes.
4. **A version of a page without codes is matched by words and dates**, for good: a history cannot be rewritten.
5. **The app changes a milestone's line by rules of its own** (2026-12-31, with the change that needed them), beside those of the commands and by the ways D-055 has for any change. A command names a milestone by its code; a page in the
   browser may be older than the file, and its milestone may have no code yet. So the app names it by what was shown, its words, its day and whether it is reached, and by its place only among those that read the same. Pages' `milestone_edits`
   says which line that is in the file and in the last commit, which code both get, what the line becomes, another day among it, which no command writes, and what an undo puts back or takes out, and when it no longer can.
   Its `milestones` says where the section of a page's first milestone goes, for the line that is written and, through Views' `change`, for the page that shows it before there is one. Views says which pages offer it and in which words. The code is not sent to the browser.
6. **Every milestone that is not reached is one list** (2026-12-31), `pinax milestone list` with no page. Which milestone is open, and which page is over, is Pages' `query`, where the day and a search ask it already; the list and its order are Views' `milestones`.
   Each milestone then names its page, with a page asked for and without, so the contract becomes `pinax.milestones/2`, and what the declaration says Views owns names that version and that list. No context reads another it did not.

## Rejected

- **A number, the next free one on the page.** Shorter to say. Once a milestone is taken away and that is committed, its number is free, and the next one would be taken for it where a page is compared with what it was weeks ago. Keeping the numbers ever used needs a field of the page for it.
- **No codes, a milestone named by the start of its words.** It names two when words repeat, which is the case at hand.
- **A code shown and never written.** It would change when a line is added above, and tick the wrong one.
- **The check refuses a line with no code.** It would make who types a line by hand do what Pinax can do.
- **A file for each milestone, as tasks have.** A milestone is part of what its page says.

## Costs

A commit changes a line a person typed, in a page it was asked to commit, which none did before. The mark is seen by who reads the file, or finds the line by a search. A milestone
with the very words and date of one that was taken away gets its code and counts as the same one, so reaching it again is not told.

## Reversal

Milestones that need what a line cannot hold, as a history or people of their own.
