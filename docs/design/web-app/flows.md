# What a person does with Pinax, and how

These flows make the app usable. How each screen looks is in `guide.md`. "Exists" means a `pinax` command or view does it today. Every change is one commit and answers with a message that has **Undo**.

| # | Flow and path | Why it is a must | Needs |
|---|---|---|---|
| 1 | **Find your way.** Side bar: a kind, or your work as a tree; or `/`, two letters, Enter. The current page is marked. | A person who cannot tell where they are, or what else is there, leaves. | New read: every page's title, kind, status, parent, date. The lists exist as `pinax q`. |
| 2 | **Start the day.** Open, read one sentence, take the first row, click it. Further down, `Also open` begins with active work gone quiet, longest first: its row menu has `Step done, what next` (`Set the next step` where there is none) and `Set aside`. | It is why the app is opened. | Exists (`pinax day`), regrouped. |
| 3 | **Finish something.** Row menu or page: `Step done`, write what comes next, Enter; or `That was all of it: finish`, and the row leaves the day. Undo brings it back. | A list you cannot tick is a poster. | `pinax done`, `set next`, `log` exist. New: next step and log line in one commit. |
| 4 | **Change the plan.** Click the fact itself: the date, the status, `In focus`. Choose. | Plans move daily, and a late date nobody can move turns the day red for good. | `pinax set` exists for all three. |
| 5 | **Undo.** The message's `Undo`, or Ctrl+Z. | Nobody dares click without it. | New: a second commit that puts back what the change replaced and nothing else, refused when that was changed since (D-055). |
| 6 | **See what changed.** Side bar `What changed`, `Not seen yet`, the page: new text is marked, with `What it said before`. Leave the page and it is under `Already seen` (two weeks, folded), and the side bar's number drops. Opening the page from anywhere counts. What you change in the app is never new. `Mark all as seen` for the rest. | Agents write here. Unseen writing is not trusted. | New: changes since you last saw each page, from git, worded by section. Who made them is not told: nothing records it. |
| 7 | **Work with an agent.** The day or a page, `Start a session`, answer it at the right, watch the page change at the left, hide it. A waiting session is amber in the top bar; one click goes back. Go on to another page and `Work on this page` takes the session there. It ends when its program does, or with `End the session`. | The app's reason to be more than a viewer. | The sessions beside a page. |
| 8 | **Capture something.** `Capture`, or `n` anywhere, type, Ctrl+Enter. You are where you were, and the message leads to the Inbox. | A thought lost once, and the second brain is not one. | `pinax capture --about` exists. |
| 9 | **Hold a 1:1.** Day, the meeting. Before: add topics. During: tick, write notes, add decisions. After: `Close the meeting` says what comes along and when you meet again. | It has a time of day, and it is where an agent cannot type for you. | `pinax meet`, `--topic`, `--prep` and `done` exist. New: tick a topic, write notes, append a decision, and close and make the next page in one commit. |
| 10 | **Empty the Inbox.** Side bar `Inbox`: each note, with the page it was captured about filled in. `Add to its history`; or start a project from it; or take it off. | It is `pinax capture`'s other half. A pile you cannot see only grows. | `pinax log` and `new` exist. New: take a capture off the inbox, in the same commit. |
| 11 | **Settle a promise.** Today, `Tasks`, the task's own screen, a person or a 1:1: `Sent`, `Got it`. | Owed things turn red, and red you cannot clear is only a reproach. | New: Pinax finishing a task, and reopening it for Undo. |
| 12 | **Know a person.** People, the person: the next topics, what you owe each other, the last 1:1s and what they decided, when the next review is. `All n held` for the rest. | It is what you open before you talk to someone. Four pages to put together in your head is no overview. | The dates exist (`pinax meet --list`), and the last meeting's decisions (`--prep`). New: topics and decisions of every meeting held. |
| 13 | **See which reviews are coming.** Side bar `Reviews`, or Today's row. One without a page: the person, `Make its page`. | A review forgotten until its week is written from memory. | `pinax perf --list` and `--new` exist. |
| 14 | **Prepare a review.** Its page: what is judged, the evidence. `Start a session`, answer it, read the draft as it lands above the evidence. | It is what the evidence is saved for. | `pinax perf <review>` gathers it. The sessions beside a page. |
| 15 | **Look at the evidence.** A person, `Show evidence`; `All that was ever saved` for the older lines. | You want it when you are alone, and never when you are not. | `pinax evidence --list` exists. New: how much since the last review when the next one has no page. |
| 16 | **See everything you have to do.** Side bar `Tasks`: late first, then what has a date, what you owe, what you wait for, the rest. `Finished` for what is behind you. | The day shows what presses, and a task nobody presses is forgotten. | `pinax task list` exists. New: the finished ones, and the groups. |
| 17 | **Read a task.** Click it, anywhere it stands: whom it is with, how long, its date, its notes, what else is open there. | Its notes could be read in a terminal alone. | `pinax task show` exists. |
| 18 | **Add a task, or give it a place.** `New task`, write it, Enter; on its screen `Give it a date`, `Put it under a page`. Undo takes it back. | A thing to do is thought of while looking at the others. | `pinax task add` and `set` exist. |
| 19 | **Have an agent do it.** The task, `Start a session`: the agent is told which one, and reads its notes. | The notes are what it needs to begin. | The sessions beside a page. |
| 20 | **Share your screen.** Ctrl+Shift+H, or the eye at the top right, `Hide what is private`: people, meetings, reviews, tasks, the Inbox and sessions are gone from every window, and names read `someone`. The same key brings them back. In a 1:1, `Show only this page` shows that meeting to who it is with, `Since you last met`, `Between you` and `Notes` closed until `Show`. | Someone looks at the screen, and a note about a person is one click away. | New: what is private is left out before Pinax answers (D-076). |

## What is left out, to keep it calm

- **Day**: no count of changes, captures or goals (the side bar has them), no menu on a row until the pointer or the keyboard is there (a promise's tick always shows), no box to capture in.
- **Weekly review**: no screen of its own. Quiet work comes first under `Also open`, with its answers in its menu.
- **Side bar**: no finished work, no single people or meetings, no pinned or recent pages (the empty find box shows recent ones).
- **Page**: no toolbar. The facts under the title are the controls. No empty section and no empty `Decisions`, but for a meeting's `What you decided`, its `To talk about` while a topic can be added there, and a review's parts still to be written.
- **Lists**: the box to narrow down, and nothing beside it, but for the switch of `Tasks`.
- **Task**: no field for its text, its notes or its person, no priority, no tags, no start and stop.
- **What changed**: no text comparison in the list; that is on the page.
- **Meeting**: nothing asks for a duration, a mood or a summary, and nothing mentions a review or evidence.
- **Person**: no score, no level, no chart, not a word of an assessment.
- **Review**: no editing, no reminder but its date, and not what they promised you and kept, for Pinax does not gather that.
- **Hidden for a shared screen**: no bar, no colour and no word that says so, only the crossed eye.
- **Nowhere**: a chat box, a settings screen, charts, badges to earn.
