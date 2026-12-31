---
status: accepted, amended on 2026-12-28 (the search is by words alone: decisions 4 and 9 do not stand, nor what decisions 5 and 7 say of the numbers and the model; the database of decision 5 stands), and on 2026-12-29 (when the database is opened, and who makes it), and on 2026-12-31 (the log and `raw/` are searched too)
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

**What the question and the search do, tried on 2026-12-28.** Four pieces of news were each told to agents, which recorded them in a copy of the store as it was before each. Four groups had two agents for each piece of news, eight in all: one had neither the question of ST206 nor the search of ST207, one the question, one both, and one both and a small model that read the listed pages first. The figures count the pages that at least three of the eight agents of a piece of news mended: 25 over the four pieces, so 50 over a group's two agents each.

| Group | Mended, of 50 | Dollars each | Seconds each |
|---|---|---|---|
| neither the question nor `pinax find` | 19 | 0.98 | 69 |
| the question on commit | 46 | 1.41 | 111 |
| the question and `pinax find` | 46 | 1.26 | 97 |
| the question, `pinax find` and the small model | 49 | 1.56 | 146 |

So the question more than doubles what is mended, and the search finds as much as a search by hand for less. A page that no agent mended is not in this count, and it is a small trial, on one store. A first count, of 26 places listed beforehand, is not kept: most of them, read since, say nothing the news made untrue. Agents asked for advice, not to record, did as well without the question. The requests and scripts are kept beside the loop's records, outside the repository, since they are of a private store.

## Decision

1. **The commit asks.** `pinax commit` refuses a change of where a live page stands until it is told `--checked` or `--same-facts`. It cannot prove that anyone looked; it makes sure the question was met. (Agreed 2026-12-28.)
2. **Pinax finds, the agent judges.** `pinax find` starts no agent and calls no service. The agent that asked reads the pages it lists itself.
3. **Words: SQLite's full-text search**, through `rusqlite`.
4. **Meaning: `bge-small-en-v1.5`** (MIT, 384 numbers a passage, 133 MB), run by `candle` at full precision. The two orders are put together by reciprocal rank, a few lines of our own (rule 10: no library is worth taking for them), and live projects are weighed up.
5. **The numbers are committed, one generated file a page**, `.vectors/<the page's path>`, at full precision, since they are slow to make (about 60 ms a passage) and a store is read on computers that did not write it. (Asked for on 2026-12-28.) Each passage's numbers carry the digest of its text, so a commit makes only those of what changed, and numbers that fit no passage are passed over: no other rule keeps them in step. Commits asks Search for the files of the pages it commits and writes them beside the generated ones; a sync does by what it is already handed to make those, so Store lifecycle gains no read.
   **One database on this computer**, `.git/pinax/find-v1.db`, holds what a search reads: the words, and the numbers. It can be made again from the store, so it is never committed. Each search reads every page (2 ms for 217) and sets it against the digest the database holds, so a stale copy cannot answer; the size and time of a file, as git looks at them, would save less than that and could miss a change.
6. **It holds words of the pages, which the other files of that folder do not** (D-067). This amends D-067 for this file alone. An index in memory at each run was proposed first, and not taken (2026-12-28): a database made anew for each command seemed wasteful, heavy on the disk and ever growing. An unlocked store has the same words in the clear beside it, and locking takes the database away.
7. **Search is a context of its own**, declared by ST207. (Asked for on 2026-12-28.) It owns how a page is cut into passages, which pages a question finds and in what order, what the database holds, and, with ST208, the form and path of the files of numbers and what makes them out of date. It reads Kernel, Pages and Links; Commits and Views read it, and it reads neither. Views owns the contract `pinax.find/1` and the words printed, as of every command. The web app's box and its order stay Views' (D-049). It has two ports, each with an adapter crate of its own: **the database**, by `rusqlite`, and **the model**, by `candle`, which takes text and gives numbers and is to Pinax what git or gpg is: an outside thing. The domain's tests put one in memory in its place; the black-box tests, which run the program itself, have `PINAX_MODEL` name a small model's file, which counts only with `PINAX_NOW` and under its guards, since running the real one at every commit of every test would slow them all. Any engine gives nearly the same numbers (cosine at least 0.999999 between three), so another can take its place with nothing made again.
8. **Other commands keep reading the pages**, once a run (D-082). They need the pages themselves, not what is slow to make of them.
9. **The model comes with every Pinax.** (Decided 2026-12-28: the model is mandatory, so that the code has no two ways to support.) A commit, a sync and a search each have one way to go.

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
- **A small model that reads the listed pages first**, an agent put in Claude Code's folder, on the smallest model, that could only read files. Built with ST207 and taken out before it landed, by the trial above. It named 37 pages, 30 of which were mended and 7 were not, and cleared 111; the agent that asked still opened as many pages as one without it (114 against 111). So it saved no reading, cost 24% more and took half as long again, for three pages more, which is within what two runs of the same group differ by. It was agreed beforehand that it stays only for a clear gain.
- **A service or a server that runs beside Pinax**: the store's text would leave the computer, or a program would have to stay up.
- **A regular check for drift in place of the question**: it found one of the places a search for the changed fact had found at least eight of.

## Costs

133 MB more in each release's archive and in each update, the first sync's minutes, and a database of some megabytes on each computer. The store grows: of one that held 7.2 MB of page versions after 17 days in 25.6 MB, the numbers would have been some 14 MB more (an estimate). Every clean compile builds the engine. Each commit of a live page may take a second try. `candle` leaves many of its issues open, and was tried on x86-64 Linux alone.

## Reversal

If agents answer `--checked` without looking, the question is worth nothing and goes.

## Amended (ST207)

**The lock asks for the words' file to be taken away through a port of Encryption's, `WordsBeside`**, which the SQLite adapter implements beside Search's `Database`. Point 6 has a lock take the database away and does not say who does it. Encryption owns the lock and may not read Search, so it says what it needs (that no word of a page stays readable there) and the adapter, which alone knows the file, does it. It goes before the tasks' folder and the key, and a lock that cannot take it away then changes nothing else and says so. It is looked for once more when the store is locked, for what a search beside it wrote until then; if it cannot go then, the lock says so and the store is locked all the same. The next `--lock` takes away what is left.

**A search opens the database before it reads any page, and one search at a time makes it** (ST216). Opened after, a lock between the two took it away and the search made it again with the words it had read. Opening it never makes it, so one that is gone when it is written stops the search. To make it, or make it again, a search holds a lock (`flock`) on the folder `.git/pinax` itself and looks once more, so of two first searches one makes it and the other uses it; one that finds it as it should be takes no lock. The git adapter locks the same folder for the notes of what was seen, which `pinax web` reads and writes. A first search may wait for that, and that for a first search, for as long as an empty database takes to make; no run takes both. A lock file of its own would part them, for one more file kept in the folder.

**Views reads Pages' `statelint` and Links**, for what `pinax find` says to check: what a page's `## Tracker` section names.

**The words too common to look for** ("the", "with", "for") are passed over, unless the question has no other: with them, every page holds some of the question. The list is NLTK's, by the crate `stop-words`.

**How many of the words a page has comes before how much it speaks of them.** SQLite's `bm25` alone puts a short page with one of the words before a long one that has them all, since it divides by the page's length, and the pages of projects are the long ones. So Search orders by the number of the words, then live work, then `bm25`. The adapter gives those two numbers for a page or a passage, and Search alone orders.

**The database is that one file, and nothing takes its place.** Where it cannot be written, or there is no repository to keep it in, the search says so and stops, and a damaged one is named, to be deleted. One made in memory for such a run was built and taken out before it landed: it would be a second way to search (D-082), and nobody asked for it.

**A page is cut into passages by code of ours** (rule 10), on pulldown-cmark's blocks: a passage is one paragraph, item, row or heading, and says the line it stands on, since that line is printed and is what a reader goes to. `text-splitter` 0.33 (its `MarkdownSplitter`), tried on 2026-12-28, fills each piece up to its limit: a page of a heading, a paragraph, a list, a table and a second heading came back as one piece of 240 characters or fewer, with a limit of 240 and with a range of 1 to 240 alike, so a found word would be shown with all its neighbours and the line of the first of them. That is nearly every page, no rare case. SQLite's `snippet()` gives words around a match, but not their line, and does nothing on a table that keeps no text.

**What SQLite costs to build**: its C source compiled once wherever the compile cache is cold, about 7 s on the desk (2026-12-28, 27 MB of build files), and nothing to install on the computer that runs Pinax.

## Amended on 2026-12-28: words alone

**No model, no numbers.** The search by meaning is not built. It found more in the table above, where one question is asked once. Asked by agents, it added nothing. Six questions about a store in use were each put to an agent that was told to open the pages listed, and a second one, blind, counted which of the facts a complete answer needs were told:

| What the agent had | Facts told, of 56 to 58 |
|---|---|
| words, searched in two or three wordings | 44 |
| the same with a score beside each page | 41 |
| words and meaning, with a score | 38 |
| pages printed whole, one wording | 36 |
| pages printed whole, three wordings | 39 |
| pages printed whole, by meaning | 34 |

Each figure is one run of six questions, and two runs of the same thing differ by up to ten, so the small differences say nothing; none of them is in favour of meaning. An agent that may search again finds the other wording itself. What the model costs is certain: 133 MB in each release, numbers in each commit, and the first sync's minutes.

**What stands.** The one database on this computer, as decision 5 has it, holding the words alone. Of decision 7: Search is still a context of its own, no longer because a commit asks it for the numbers, but because it decides something and keeps something: how a page is cut, which pages answer and in what order, and a database it reaches by a port. Views puts into words what others decided and has no port. It has one port, the database, and one adapter; Views reads it, and Commits does not, having had only the files of numbers to ask it for. Passages are cut by code of ours for the two reasons given above, the line that is printed and the tables, which are enough.

**`pinax find` stays beside `grep`.** Over twelve pairs of answers they told as much, 161 and 160 facts of 220, and the search cost about 15% less.

**What would bring it back**: questions in use whose page is found by no wording an agent tries.

## Amended on 2026-12-31: the log and what was kept as it came

**A search looks in the log and in the Markdown files of `raw/` too**, a third group, and lists less of each page: decided on 2026-12-31 with the trial D-084 has. The contract is `pinax.find/2`. How it is built was chosen with ST272:

- **They are kept in tables of their own in the same database, and weighed among themselves.** `bm25` divides by the mean length of what is searched and counts how many hold a word, so a log of thousands of lines in the pages' tables would change the order of the pages, and what `--changed` lists.
- **What is about a person's review is not shown.** An entry of the log that names such a page is blanked before the log is cut, its lines left empty so that the others keep their numbers; what is blanked depends on the pages, and the digest is of the text without it, so a page that comes to be about a person takes its entries out at the next search. A file of `raw/` that such a page names, or that names one, is left out as the page is, its words in the database and its place in the list taken by the next, and an entry that names that file goes with it: the words of a review are as private in what was received as on the page made of it.
- **Views says what goes with such a page**, as it says already whether words name one (D-054), by the same rule, to which the path written out and a capture's `about` are added; Search is told which files to leave out, as of pages. Capture says which files of the log a search reads (log.md and the archives directly in their folder, as `pinax log --for` does), where an entry begins and ends, and what page a capture is about, and gives the log's text without the entries that tell of one. Search owns how the files are cut, found, ordered and kept. A name a page had before `pinax mv --neutral` is not known: only git's history has it, and reading that at each search was not taken on.
- **A file that is not UTF-8 is passed over.** `raw/` is what was received and is never edited, so one old file would stop every search for good.
