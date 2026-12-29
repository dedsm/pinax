---
status: accepted, amended by D-088 (one part more, what moved since the last meeting, and point 2 for a group's promises)
date: 2026-12-25
---

# D-064: A meeting's page, and what is written on it from the web app

## Context

A meeting of a series kept the plain page (D-054, 7). It is read before the meeting, during it and after it, and asks for something else each time: what to
talk about, what was said, what was decided. The person adds a topic, ticks one and writes a decision there, often with an agent writing the notes in the same file.
`pinax meet` has the rules of a topic, and adds one to the file alone, with the tasks of the day written between its marks.

## Decision

1. **A meeting's page is a sheet whose parts follow how it stands**: before its day, from its day until it is held, and once held. Views says which parts, by
   what names and in what order, what leads the page and which meetings were before it (`page/meetings.rs`); Meetings cuts the text into them (`Written`), what `pinax meet`
   keeps between its marks left out, so the headings `pinax meet` knows are read by one rule. Views reads Meetings' `topics` for the lines of `Topics`, which the declaration now names, and gives Web a type of its
   own (`TopicWritten`). Each heading of a part carries which part it opens, so nothing finds one again by its words. A page under a series that is no meeting keeps the plain page.
2. **What the promises are is read now**, by the rule `pinax meet` lists them with (`World::series_tasks`), out of the day's own `owed` and `waiting`. What the page keeps of
   them is as old as the last `pinax meet`, so it is not shown. One tagged as both is on both sides, as `pinax meet` lists it.
3. **A topic, a tick and a decision are changes of the text, made as D-055 has it**: to the committed page and to the page's file apart, one commit, `Undo` another. Meetings
   says what each does to a text and what takes it back (`meet/change.rs`), and `pinax meet --topic` and the web app add a topic by the same function. A topic writes `updated`, as `pinax meet` does; a
   tick and a decision write their own line and nothing else, since the story asks a tick for that, and a decision is the same kind of line.
4. **A topic is found by its words**, not by where it stood: lines move while the page is open. Of two with the same words the first that stands otherwise is ticked. One that is
   not there, or that no commit holds, changes nothing. A topic with other words is another topic, so on the page one goes and one comes.
5. **A meeting that has a date and no page is made by its first topic**, whole, as `pinax meet` makes it, and committed as the Inbox commits a new page (D-063, 1). Its date is
   the series' next one, or today when that has passed: a topic is added for a meeting that can still be held.
6. **`Undo` of such a topic removes the page while it is as it was made.** Once something else was written on it, the topic alone is taken out. When another page or the log links to it, nothing is undone:
   the link would lead nowhere, as in D-063, 8.
7. **The browser names the meeting, the day and the words, and the server decides whether that meeting takes them** when it is asked, by the rule Views shows the box and the ticks by: a topic one still planned on that day, or
   a series whose next one has no page; a tick one planned, from its day on; a decision any meeting. Any other request is answered as an address with nothing at it.
8. **A meeting whose series has ended takes no topic**: `pinax meet` refuses it too.

## Rejected

- **Running `pinax meet` and committing its page**: it writes the tasks of the day too, and would commit what an agent has half written there.
- **Finding a topic by its number, or by its id**: a number is another topic once a line is added above it, and the id of one that is not carried is in no file.
- **The plain page with a box above it**: what was decided stands under what was talked about, in the order the file has.
- **Showing the promises the page keeps beside those read now**: two lists that disagree.
- **Removing a page that was written on since**, or refusing to undo there: the first loses words, the second keeps a topic the person took back.

## Costs

A meeting's page reads the task program, as a person's does (D-054). A topic whose words change is told as one removed and one added.

## Reversal

If agents come to reword topics often, 4 would need a match of words that are close. A meeting made by more than its topics would ask 6 again.
