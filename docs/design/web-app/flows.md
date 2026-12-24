# What a person does with Pinax, and how

These flows make the app usable. How each screen looks is in `guide.md`. "Exists" means a `pinax` command or view does it today. Every change is one commit and answers with a message that has **Undo**.

| # | Flow and path | Why it is a must | Needs |
|---|---|---|---|
| 1 | **Find your way.** Side bar: a kind, or your work as a tree; or `/`, two letters, Enter. The current page is marked. | A person who cannot tell where they are, or what else is there, leaves. | New read: every page's title, kind, status, parent, date. The lists exist as `pinax q`. |
| 2 | **Start the day.** Open, read one sentence, take the first row, click it. Further down, `Also open` begins with active work gone quiet, longest first: its row menu has `Step done, what next` (`Set the next step` where there is none) and `Set aside`. | It is why the app is opened. | Exists (`pinax day`), regrouped. |
| 3 | **Finish something.** Row menu or page: `Step done`, write what comes next, Enter; or `That was all of it: finish`, and the row leaves the day. Undo brings it back. | A list you cannot tick is a poster. | `pinax done`, `set next`, `log` exist. New: next step and log line in one commit. |
| 4 | **Change the plan.** Click the fact itself: the date, the status, `In focus`. Choose. | Plans move daily, and a late date nobody can move turns the day red for good. | `pinax set` exists for all three. |
| 5 | **Undo.** The message's `Undo`, or Ctrl+Z. | Nobody dares click without it. | New: a commit that reverts the last one, refused when the page changed since. |
| 6 | **See what changed.** Side bar `What changed`, `Not seen yet`, the page: new text is marked, with `What it said before`. Leave the page and it is under `Already seen` (two weeks, folded), and the side bar's number drops. Opening the page from anywhere counts. Your own edits are never new. `Mark all as seen` for the rest. | Agents write here. Unseen writing is not trusted. | New: changes since you last saw each page, from git, worded by section, and who made them. |
| 7 | **Work with an agent.** A page, `Start a session`, answer it at the right, watch the page change at the left, hide it. A waiting session is amber in the top bar; one click goes back. | The app's reason to be more than a viewer. | The sessions beside a page. |
| 8 | **Capture something.** `Capture`, or `n` anywhere, type, Ctrl+Enter. You are where you were, and the message leads to the Inbox. | A thought lost once, and the second brain is not one. | `pinax capture --about` exists. |
| 9 | **Hold a 1:1.** Day, the meeting. Before: add topics. During: tick, write notes, add decisions. After: `Close the meeting` says what comes along and when you meet again. | It has a time of day, and it is where an agent cannot type for you. | `pinax meet`, `--topic`, `--prep` and `done` exist. New: tick a topic, write notes, append a decision, and close and make the next page in one commit. |
| 10 | **Empty the Inbox.** Side bar `Inbox`: each note, with the page it was captured about filled in. `Add to its history`; or start a project from it; or take it off. | It is `pinax capture`'s other half. A pile you cannot see only grows. | `pinax log` and `new` exist. New: take a capture off the inbox, in the same commit. |
| 11 | **Settle a promise.** Today, a person or a 1:1: `Sent`, `Got it`. | Owed things turn red, and red you cannot clear is only a reproach. | New: Pinax finishing a task, and reopening it for Undo. |

## What is left out, to keep it calm

- **Day**: no count of changes, captures or goals (the side bar has them), no menu on a row until the pointer or the keyboard is there (a promise's tick always shows), no box to capture in.
- **Weekly review**: no screen of its own. Quiet work comes first under `Also open`, with its answers in its menu.
- **Side bar**: no finished work, no single people or meetings, no pinned or recent pages (the empty find box shows recent ones).
- **Page**: no toolbar. The facts under the title are the controls. No empty section and no empty `Decisions`, but for a meeting's `What you decided`.
- **Lists**: the box to narrow down, and nothing beside it.
- **What changed**: no text comparison in the list; that is on the page.
- **Meeting**: nothing asks for a duration, a mood or a summary.
- **Nowhere**: a chat box, a settings screen, charts, badges to earn.
