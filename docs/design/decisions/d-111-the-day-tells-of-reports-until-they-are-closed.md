---
status: accepted
date: 2026-12-31
---

# D-111: That the day's message of the reports was closed is kept by how new the newest one was

## Context

The day tells of the reports about Pinax that are not put away (D-110), until its message is closed. It then stays away on this computer, in whatever browser and after a new start, until there is a newer
report. Which one was the newest is kept where the closed message of a newer Pinax is (D-106), in `newest.json`, which is Store lifecycle's.

## Decision

1. **What is kept is the moment the newest report was written, in UTC**, in a key of its own of `newest.json`, `reports`. The message is shown while the newest report there is was written later than that.
   The one that was the newest can be put away, and an older one can come from another computer, and neither brings the message back.
2. **It never goes back.** A window that still shows an older message, and closes it, changes nothing.
3. **Nothing of a report's text or name is kept there**, since that file is outside the store and not encrypted.
4. **Capture owns what a moment of a report is and which is later; Store lifecycle owns that the message was closed**, beside the other one, and reads the moment from Capture. Views owns the words of the message and of the page, and what a
   copy holds. Web offers the page and what is pressed on it, as a surface of its own, `reports`, and reads those words from Views. The file has one reader and one writer still, and a Pinax from before this decision reads the file as it did, though it drops the key when it writes it.

## Rejected

- **The report's id.** Once that report is put away nothing says whether those left are older.
- **How many there were.** One put away and another written would look like no news.
- **The browser's own storage.** Another browser, and the app beside it, would tell it again.
- **A file of its own.** One more file of the machine with its lock, for one value, where the story says which file it is.
- **In the store.** It is of this computer, and would be a commit for a message that was closed.

## Costs

A context of the store's life reads one type of Capture's, and Web one more part of Views. A report written by a clock that is ahead hides the news of those written after it until their clocks pass it. When an older Pinax on the same computer writes the file the message comes back once.

## Reversal

A second message that is closed so, which would ask for one record of closed messages rather than a key for each.
