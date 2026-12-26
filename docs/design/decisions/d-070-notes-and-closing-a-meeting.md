---
status: accepted
date: 2026-12-26
---

# D-070: A meeting's notes are a box, and closing it is one commit of two pages

## Context

On a meeting's day its notes are typed in the web app while an agent may be writing in the same page, and closing the meeting changes that page and the next one's. D-055 commits one page, each side of it (the committed text and the file) edited apart; D-063 commits whole files. Neither does
both at once. Notes are the first thing written there that replaces what was, rather than adding a line, and the first that can be typed for an hour before it is saved.

## Decision

1. **Commits takes several pages edited apart, and whole files with them, in one commit** (`commit_together`). A change of one page is that with one page, so there is one set of rules: every page and file is checked before one is written, and what stops one leaves them all. Each page's new text is written beside its old one, so none can be left out, and a page named twice is refused.
2. **Meetings says where the notes are**: what stands between `## Notes` and the next section, the blank lines at its ends left out. Saving replaces that and keeps those lines. It is compared with what the box was opened with on the file's side, which is what the page shows; both sides are then written, since the words replace what the person was
   shown.
3. **What would end the section is refused**: a heading `pinax meet` would read as the next section, one CommonMark reads as of the first or second level (pulldown-cmark finds it, an underlined one too), and a code block or a comment never closed, which would take in the decisions. Notes that already hold one, and are not changed, stop nothing.
4. **When the notes changed since, the person is shown both and decides.** Merging two texts written of the same hour would put sentences side by side that nobody wrote. The refusal carries what the page holds now, so the browser compares nothing itself, and shows it as markdown, as the box does. After such a refusal leaving the box does not save by itself until more is typed: a click to read what is above would write over it.
5. **What is typed is the browser's until it is saved**, by page, in memory alone: nothing of a store is kept in the browser's storage (D-043). A lock forgets it.
6. **Closing is what `pinax done` and `pinax meet` write**, by the functions they use, on each side of each page. The next page is computed as if the first were saved, so its topics are carried.
7. **The day offered** is counted from the last meeting held, the one being closed among them, by whole cadences, so a month of 30 days does not move the ones after it, and a day whose page exists, set aside, is passed over. Meetings alone judges a day, the one offered and the one asked for, and that nothing was planned meanwhile; Views says why not in words.
8. **`Undo` takes back what closing wrote and nothing else.** It is refused when `status` or `finished`, a page made, or a topic carried changed since. Other words written on either page since stay, as D-055 and D-064 have it. The tasks listed on a page that was there and was changed since stay as `pinax meet` last wrote them: they are read anew each time (D-064, 2). The notes
   stay: they were typed, not decided by the button.
9. **`Saved` stands beside the box and not at the foot**: it is said each time the box is left, and a line over the page for that would be in the way of the next words. It has the `Undo` every change has.

## Rejected

- **Two commits, one for each page**: a stop between them leaves a meeting held with its topics nowhere.
- **Saving as words are typed**: a commit every few seconds, and an agent's edit met in the middle of a sentence.
- **A lock on the notes while the box is open**: agents write files, and ask nobody.
- **Making a heading `###` for the person**: the words saved would not be the words typed.

## Costs

pinax-meetings reads markdown with pulldown-cmark, which the binary holds already. Words not saved are lost with the browser's process.

## Reversal

If meetings are often written by two at once, 4 would need a merge. If a store's pages come to be written by more than the app and agents on one machine, 5 would need a copy that outlives the tab.
