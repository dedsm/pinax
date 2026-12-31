---
status: accepted
date: 2026-12-31
---

# D-110: What agents report of Pinax is Capture's, a file of its own

## Context

Where Pinax gets in an agent's way was found out by reading what a session did. On 2026-12-31 two of twenty-four agents said by themselves that something was missing.
What goes wrong cannot be listed beforehand, so an agent is told how each feature is meant to be used, judges for itself, and writes down what it met. A person has
to have asked for it, since it is the person's store that is written in.

## Decision

1. **A report is Capture's.** It is kept as it came in, as an inbox capture is, and nothing changes one afterwards: it is there, or it was taken away. Capture owns what
   its file says, its id, the order of those there are, and that none is written where no person asked for them.
2. **It lives in `reports/<id>.toml`**, one file each, encrypted as the rest of the store is. Neither the name nor the commit's message is encrypted, so neither says a
   word of it: the id comes from the moment and the ids there are, and the message is `reports: 1 file`.
3. **It is no page.** `reports` is no bucket, so what lists, indexes, searches and checks pages meets none, as with a task (D-098). It is about Pinax and not about what
   the person keeps, and would only be in the way of finding that.
4. **A change of one is one commit of that file alone**, made by Commits as a task's is, at once, with nothing checked of the pages and what others wrote or staged left as it was.
5. **Whether they are wanted is a setting, `reports.wanted`**, off until a person turns it on, and known apart from never having been said: a sync asks where nobody said. Configuration
   owns it and how it is written into `pinax.toml` with every other byte kept. `toml_edit` writes the lines of
   that table, by the function that writes `local.toml`, and they are found as a sync finds those it takes out of the file. The rest is not given to it: written whole, it ends every line alike, drops a byte
   order mark and gathers the dotted keys of a table that stood apart, where the story keeps every other byte. A `pinax.toml` with a mistake sets nothing, so it is named, and nothing is written or reported until it is put right.
6. **It is sent nowhere.** Whether one becomes an issue is a person's to do.

The declaration changes with it: Capture owns the report, publishes its module and reads the Kernel's derived ids; Views reads Capture for the list and for the contract `pinax.reports/1`;
Commits' files that are no page are a report's too; Configuration owns the setting and its writing; Encryption refuses a lock that would leave a report readable; the file system adapter lists every file of `reports/` for that lock, those git
ignores too, as it does of `tasks/`, since an ignored one would stay readable as well (an exception to D-067); Attention owns what a session is told of it; and the command line reads the answer to a sync's question.

## Rejected

- **A capture in `raw/inbox/`.** It would wait to be filed by an agent among what the person noted, and be found by every search.
- **A page of a kind of its own.** It would need a title, a status and dates it has no use for, and show in every list.
- **A task.** It is nobody's to do until a person says so.
- **A context of its own.** It would hold one kind of file and no rule another context needs.
- **One file for them all.** Two sessions, or two computers, that write at a time would change the same lines.
- **On by default, or asked in each session.** The first writes in a store what nobody asked for; the second asks again and again.

## Costs

One more kind of file in a store, one more setting, and a question at the end of a sync, once. A report's page is named as it was then: a page that moves leaves it as it is, since a report says what
happened. A lock is refused while a report is not committed, as it is for a
task (D-098), since one whose commit was cut off would stay readable: Encryption's rule is of both folders.

## Reversal

Reports that nobody reads, or so many of one cause that they must be joined or edited, which would make them more than what came in.
