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

**What the question alone does (ST206), tried on 2026-12-28.** Four pieces of news were each told to four agents, which recorded them in a copy of the store as it was before each: two agents with the question, the list of live projects and the manual that came with them, two without. 26 places over the runs were known to be out of date. With the question the agents mended 13 of them and 37 other pages, for $1.41 and 111 s a time; without it 11 and 10, for $0.98 and 69 s. Every agent with the question was refused once, looked, and committed; for one piece of news both then said `--checked` and had mended nothing. Four of the five places of another were missed by all. Agents asked for advice, not to record, did as well without it. It is a small trial. Its requests, places and scripts are kept beside the loop's records, outside the repository, since they are of a private store.

## Decision

1. **The commit asks.** `pinax commit` refuses a change of where a live page stands until it is told `--checked` or `--same-facts`. It cannot prove that anyone looked; it makes sure the question was met. (Agreed 2026-12-28.)
2. **Pinax finds, the agent judges.** `pinax find` starts no agent and calls no service. The small reader is the agent's own, given to it by the folder that connects it (D-078).
3. **Words: SQLite's full-text search**, through `rusqlite`.
4. **Meaning: `bge-small-en-v1.5`** (MIT, 384 numbers a passage, 133 MB), run by `candle` at full precision. The two orders are put together by reciprocal rank, a few lines of our own (rule 10: no library is worth taking for them), and live projects are weighed up.
5. **The numbers are committed, one generated file a page**, `.vectors/<the page's path>`, at full precision, since they are slow to make (about 60 ms a passage) and a store is read on computers that did not write it. (Asked for on 2026-12-28.) Each passage's numbers carry the digest of its text, so a commit makes only those of what changed, and numbers that fit no passage are passed over: no other rule keeps them in step. Commits asks Search for the files of the pages it commits and writes them beside the generated ones; a sync does by what it is already handed to make those, so Store lifecycle gains no read.
   **One database on this computer**, `.git/pinax/find-v1.db`, holds what a search reads: the words, and the numbers. It can be made again from the store, so it is never committed. Each search reads every page (2 ms for 217) and sets it against the digest the database holds, so a stale copy cannot answer; the size and time of a file, as git looks at them, would save less than that and could miss a change.
6. **It holds words of the pages, which the other files of that folder do not** (D-067). This amends D-067 for this file alone. An index in memory at each run was proposed first, and the answer of 2026-12-28 was: "not convinced on the ephemeral sqlite per command run seems wasteful heavy on disk and ever growing". An unlocked store has the same words in the clear beside it, and locking takes the database away.
7. **Search is a context of its own**, declared by ST207. (Asked for on 2026-12-28.) It owns how a page is cut into passages, which pages a question finds and in what order, what the database holds, and, with ST208, the form and path of the files of numbers and what makes them out of date. It reads Kernel, Pages and Links; Commits and Views read it, and it reads neither. Views owns the contract `pinax.find/1` and the words printed, as of every command. The web app's box and its order stay Views' (D-049). It has two ports, each with an adapter crate of its own: **the database**, by `rusqlite`, and **the model**, by `candle`, which takes text and gives numbers and is to Pinax what git or gpg is: an outside thing. The domain's tests put one in memory in its place; the black-box tests, which run the program itself, have `PINAX_MODEL` name a small model's file, which counts only with `PINAX_NOW` and under its guards, since running the real one at every commit of every test would slow them all. Any engine gives nearly the same numbers (cosine at least 0.999999 between three), so another can take its place with nothing made again.
8. **Other commands keep reading the pages**, once a run (D-082). They need the pages themselves, not what is slow to make of them.
9. **The model comes with every Pinax.** (Decided 2026-12-28: "let's make having the model mandatory so we don't have to support two paths on the code".) A commit, a sync and a search each have one way to go.

## Rejected

- **The numbers on each computer alone**: nothing more to commit, but each new clone makes them all before it can search by meaning, minutes for a store in use.
- **The numbers at half precision, or as one byte each**: half the size and a quarter, but over the 1,513 passages of a store half precision keeps the first three nearest for 98.9% and one byte for 90%, and the size saved is not needed (2026-12-28).
- **The database committed**: written whole at each commit, some megabytes, and git cannot merge it. In Git LFS it would be sent in the clear, since a file has one filter and git-crypt's is that one.
- **An index made anew in memory at each search**: 34 ms (making it and one search, nothing else counted) where the kept one takes 3, ten times that on a store ten times larger, and the numbers are read from a kept file all the same.
- **ONNX Runtime (`ort`)**: the quickest on many passages, but its ready library asks for a newer Linux than the releases are built for, it would ship 28 MB beside the program, and its Rust side is a release candidate.
- **`tract`**: as quick on many passages as ONNX Runtime, but it loads in 0.26 s against 0.07 s at every search, adds about 40 MB, and took 638 s to build against 141 s. One person wrote most of it.
- **The search in Views, and the model's port in Links**: no new context, but a commit needs the numbers and may not read Views, so what a search is would be told in two places.
- **The model as a choice, downloaded by `pinax setup`**: a smaller download for who does not want it, but every commit, sync and search would have a second way to go without it, and `setup` a question, two options and a failed download to answer for.
- **A multilingual model now**: it found less in English. It can follow, the numbers made again.
- **Tags or other words written on each page**: they helped less than the model, and are one more thing to keep in step.
- **A service or a server that runs beside Pinax**: the store's text would leave the computer, or a program would have to stay up.
- **A regular check for drift in place of the question**: it found one of the places a search for the changed fact had found at least eight of.

## Costs

133 MB more in each release's archive and in each update, the first sync's minutes, and a database of some megabytes on each computer. The store grows: of one that held 7.2 MB of page versions after 17 days in 25.6 MB, the numbers would have been some 14 MB more (an estimate). Every clean compile builds the engine. Each commit of a live page may take a second try. `candle` leaves many of its issues open, and was tried on x86-64 Linux alone.

## Reversal

If agents answer `--checked` without looking, the question is worth nothing and goes.
