---
status: accepted, amended by D-064 (point 7), and by D-088 (one part more, what moved since the last meeting, and point 2 for a group's promises)
date: 2026-12-25
---

# D-054: What a person's page and a regular meeting's page gather, and what they leave out

## Context

A person's page and a regular meeting's page become sheets (D-052): the meeting to come in the band, what each owes the
other, the meetings held with what they decided. Each is a fact another context owns. The pages are also the ones most
likely to be open while the person they are about sits beside the reader, so what they must not say matters as much.

## Decision

1. **Views gathers and words it** (`page/talks.rs`, behind its surface `page`): which meetings count as a person's 1:1s
   and which as a group's, which meeting comes first, the last ones held, how often and how long, in words. Its `owns`
   says so. It asks Meetings for the facts: whom a series is with (`SeriesState::is_with_only`, the rule `pinax meet
   <person>` already had), what is still to be talked about, and what a meeting talked about and decided (`Meeting`).
2. **What is owed is the day's own answer.** The page takes the sections `owed` and `waiting` of the store's briefing,
   and the flag that a promise is owed too long, so the two screens cannot disagree. No context reads anything new.
3. **Web reads a decision and a topic as markdown** (`known.rs`), as it reads a body: Meetings gives the section as
   written, and Web finds its items, each whole, and leaves the comments out. The band and the rows are marked like any other block
   (`talks.rs`); a meeting to come that was held, with them alone or with a group, is not said to be removed, and the day going
   by marks nothing; a meeting that leaves the last three because a newer one was held, or comes back into them, did not
   change, and is not marked.
4. **Nothing of a review or of evidence is told there, not that there is any**, but the dates and counts of `Performance`
   on a person's page (D-056). Views says which pages those are, and on
   which pages they are left out (`unsaid`); Views has too the one rule of whether words name one (`names_one_of`, moved from Web by D-073), which Web asks of the pieces it sends (`names`, in `body.rs`), code
   included. On these two pages, and beside a meeting's own, a line of the log, a page that links here, a topic, a
   decision, a task, a person's summary or a sentence that names one is left out before anything is sent, and so is every
   field. When the activity clock's date comes from the log and a line was left out, Views has `Changed …` say (`Dates::changed`) the latest date of
   the lines told and of `updated` instead. The page's own text
   stays whole: it was written there on purpose, and such a link reads by its neutral name, as everywhere (D-052).
   The line at the foot of the window (`resources/n-… changed.`) is the same on every screen and is left as it is: it
   tells a neutral path, not what the page is nor whom it is about, and a line held back on these pages alone would be a
   change the reader is never told of.
5. A page that stands on the screen already (a regular meeting, a meeting held, the one to come) is not `Mentioned in`
   too when only a field of it links here.
6. The pages read the same with `contexts.meetings = off`, as the lists do: the switch is for what is said unasked, and
   whoever opens a person's page asked.
7. A meeting of a series keeps the plain page until its own story.

## Rejected

- **Reading the tasks again for the page**: a second rule of what is owed, and of when it is too long, beside the day's.
- **A new contract or command for it**: `pinax meet` and `pinax day` give an agent the same facts.
- **Leaving a link to a review out of a page's own text**: a sentence with a hole in it says more than the neutral name,
  and the page would no longer show what the file holds.
- **Saying how many lines were left out**: that there are any is what must not show.

## Costs

A person's page reads the task program, as the day does, so it takes as long as the day to open.

## Reversal

D-056 gave a person's performance its place on the page, and narrowed 4 to what that place does not show unasked.
