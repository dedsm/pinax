---
status: accepted
date: 2026-12-24
---

# D-052: What a page is read as, and the band of its sheet

## Context

A project, an initiative, a goal, an area or a page of reference is shown as the design's sheet: what to know first, then
the text, its milestones and decisions laid out as such, and beside it who and what touches it. Three things had to be
settled: who reads a body for what it holds, how its marks of a change still work, and the band at the top, which the
guide names as a component of ours, as D-043 asks a record for.

## Decision

1. **Web reads the body once more.** `known.rs` takes the pieces markdown gives and knows some for what they are:
   sections, milestones, decisions, the comments of Pinax's templates. The result is still one flat list of pieces, so
   what marks a change (`marks.rs`) needs no second way, and a section is only a heading and what follows it.
   How many milestones there are, how many are reached and which is next, and how a day is worded, it is given by Views
   (`Reached`, `Dates`), which asks Pages: what a milestone is, is declared once, and a list and a page count the same.
   Web finds only which item of the page's lists is that one. A line of the log comes read, by Capture (`lines_for`), its
   date as a `Date`: so Web's `reads` gains the kernel's `date`, and hands it to Views for its words.
2. **Views words what a page says of itself** (`page.rs`): its facts, its details, its next step, its kind; and `work.rs`
   the work under it, from the same rows as the lists. Web's `reads` gains Views' `page`, and its surface `sheet`; Views' `reads` gains
   Pages' `milestones`, and `new`, for the names of the sections the skeletons write. Views also holds the rules of who is
   shown as what: the pages that keep the plain screen, the persons beside a page, and what a mention says.
3. **What cannot be read stays as written, where it was.** A box with an impossible date is a step with those words, a
   heading under `Decisions` with no date keeps as many blocks before it. No text of a page is dropped but a template's
   comment, compared by its words with the templates this binary holds: Pages' skeletons and Lifecycle's files.
4. **A title of a review or an evidence page never reaches the browser from a sheet or a list.** Views names pages for
   others (`named`, `titles`, `mentions`, `above`): such a page by its stem, or not at all. The box that finds a page
   shows it, being asked for by its words (D-049), a review's own sheet says whose it is, and an evidence
   page's own sheet has its title (D-056). The plain pages of 6 keep their
   `Above` and `Linked from`, titles included, until their own stories, but a meeting's, which tells nothing of a review
   or of evidence there (D-054).
5. **`Lead` is ours** (`web/src/shared/sheet/lead.tsx`): a band in the accent's pale tint (D-090) with an icon, an arrow unless another is given, and what is
   to be known first: a next step, with a caption, or the meeting to come (D-054). Primer's `Banner`
   is a message that comes and goes, is announced as one, and has a title and a button of its own; a page's next step is
   its first line of text. It is a `div` with Primer's tokens, and holds no behaviour.
6. A series's meetings keep the page they had (`Laid::Plain`) until their own story. A person and a series left it with
   D-054, a review and evidence with D-056.

## Rejected

- **Reading the body in Pages**, as a typed page of sections: only the web app lays a body out, and Pages would need the
  markdown parser and the links' resolution, which it does without.
- **A section, a list of decisions as nested types on the wire**: each needs its own way of being marked, and a change of
  a heading would mark all it holds.
- **Hiding every comment**: an agent reads them, so a person must be able to see what was written there.
- **Leaving the comments of an earlier version's templates out too**: it needs every past wording kept.

- **An HTML parser for the comments**: markdown's parser has already told markup from code and text, so a comment is what
  stands between its two marks in that markup (`comment` in `body.rs`), and a parser would only find the same marks.

## Costs

A page now asks for the store's briefing, for the activity clock and the quiet days, as a list does, so it takes as long
as a list to open. A page made by an earlier version shows that version's comments as text once their wording changed.

The app's script grows to 1183 kB, under the 1200 kB at which the build warns (D-048): the next
component of Primer's to come in may pass it.

## Reversal

When the last of the kinds in 6 has its own story, `Laid::Plain` and what draws it go.
