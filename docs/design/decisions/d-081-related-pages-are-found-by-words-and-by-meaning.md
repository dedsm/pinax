---
status: accepted
date: 2026-12-28
---

# D-081: Related pages are found by words and by meaning, on the computer, and a commit asks for them

## Context

An agent advised against a CI service from what it had read, while the store held a live project that had mended that service: it never looked. In the same store ten facts that changed had left 23 places that still said the old thing, 7 of them on pages with no link to the page that changed. The manual had no step to look for them, and a rule that is only written is skipped.

Measured on 2026-12-27 and 28, on scratch copies of stores in use:

| What was asked | Found |
|---|---|
| 44 questions, the right page in the first three: words alone | 18 |
| the same, live projects first | 24 |
| the same, by meaning (`bge-small-en-v1.5`), live projects first | 31 |
| 16 questions in other words than the page's: words, then meaning | 3, then 11 |
| the 23 places: the first twenty by both, the linked pages and the parent | 23 |
| the same places, flagged by a small model that read those pages | 18 |
| 43 questions in English: `bge-small`, then `multilingual-e5-small` | 31, then 19 |

One search over those 217 pages, by the Python script of the trial, its index made anew in memory, took about 0.1 s; the index and the search measured alone, as below, took 34 ms.

## Decision

1. **The commit asks.** `pinax commit` refuses a change of where a live page stands until it is told `--checked` or `--same-facts`. It cannot prove that anyone looked; it makes sure the question was met. (Agreed 2026-12-28.)
2. **Pinax finds, the agent judges.** `pinax find` starts no agent and calls no service. The small reader is the agent's own, given to it by the folder that connects it (D-078).
3. **Words: SQLite's full-text search**, through `rusqlite`.
4. **Meaning: `bge-small-en-v1.5`** (MIT, 384 numbers a passage, 133 MB), run by `candle` at full precision. The two orders are put together by reciprocal rank, a few lines of our own (rule 10: no library is worth taking for them), and live projects are weighed up.
5. **One database on this computer**, `.git/pinax/find-v1.db`, holds both: the words, and the numbers, which are slow to make (about 60 ms a passage). All of it can be made again from the pages, so it is never committed. Each search reads every page (2 ms for 217) and sets it against the digest the database holds, so a stale copy cannot answer; the size and time of a file, as git looks at them, would save less than that and could miss a change.
6. **It holds words of the pages, which the other files of that folder do not** (D-067). This amends D-067 for this file alone. An index in memory at each run was proposed first, and the answer of 2026-12-28 was: "not convinced on the ephemeral sqlite per command run seems wasteful heavy on disk and ever growing". An unlocked store has the same words in the clear beside it, and locking takes the database away.
7. **Views** owns the search and what the database holds, beside the web app's box, whose order stays D-049's. The database and the model are outside things, each reached by an adapter that ST207 and ST208 declare. Any engine gives the same numbers (cosine at least 0.999999 between three), so another can take its place with nothing made again.
8. **Other commands keep reading the pages**, once a run (ST209). They need the pages themselves, not what is slow to make of them.

## Rejected

- **The numbers committed, one encrypted file a page**: a second computer would have them at once, but every commit, move and sync would write and carry them, for what each computer can make by itself in minutes.
- **The database committed**: written whole at each commit, some megabytes, and git cannot merge it. In Git LFS it would be sent in the clear, since a file has one filter and git-crypt's is that one.
- **An index made anew in memory at each search**: 34 ms (making it and one search, nothing else counted) where the kept one takes 3, ten times that on a store ten times larger, and the numbers need a kept file all the same.
- **ONNX Runtime (`ort`)**: the quickest on many passages, but its ready library asks for a newer Linux than the releases are built for, it would ship 28 MB beside the program, and its Rust side is a release candidate.
- **`tract`**: as quick on many passages as ONNX Runtime, but it loads in 0.26 s against 0.07 s at every search, adds about 40 MB, and took 638 s to build against 141 s. One person wrote most of it.
- **A multilingual model now**: it found less in English. It can follow, the numbers made again.
- **Tags or other words written on each page**: they helped less than the model, and are one more thing to keep in step.
- **A service or a server that runs beside Pinax**: the store's text would leave the computer, or a program would have to stay up.
- **A regular check for drift in place of the question**: it found one of the places a search for the changed fact had found at least eight of.

## Costs

133 MB to download once, a database of some megabytes on each computer, made there in minutes the first time, and the engine's build in every clean compile. Each commit of a live page may take a second try. `candle` leaves many of its issues open, and was tried on x86-64 Linux alone.

## Reversal

If agents answer `--checked` without looking, the question is worth nothing and goes.
