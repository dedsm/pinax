---
status: accepted, amended by D-067 (point 9)
date: 2026-12-25
---

# D-063: How the web app captures and empties the Inbox

## Context

The app writes `pinax capture`'s file, puts a capture into the history of a page, starts a project from one and takes one off. D-055 says how it
changes a page that exists: each side of the page apart. These changes add a file whole and take one away whole, and three things stand in the way: a capture is often in no commit yet, since
`pinax capture` commits nothing; the gate refuses a malformed capture, which one written by hand or by another tool may be, and `Undo` has to put it back as it was; and a project needs a file name, which the person is not asked for.

## Decision

1. **Commits makes a second kind of change apart, of whole files** (`commit_whole`, beside `commit_apart`): each file is added or removed with the text that was read, the log entry goes as D-055 has it, and the
   same hold of the index, gate, put back and owed push serve both. A file that is on disk or in HEAD anything else than it was given refuses the change. The index port learns to take a path out.
2. **What is taken from the Inbox is in the history first.** A capture nobody committed is committed by itself, then the change is made, so its words are always in a commit and `Undo` has where to take them from. All that can be known to stop the
   change is asked before that first commit. When the gate then refuses the second, the first stays: it holds the person's words, alone, and nothing is lost by it.
3. **A committed capture whose file was edited since is refused**, with what to do: its words now are in no commit, and raw files are not edited.
4. **The gate lets a malformed capture come back as the history held it last**: at the same path, with the same content, when the last commit that touched the path removed it. The gate's port of the staged tree says what text that commit removed, git's adapter reads it, and Capture compares, since what is well-formed is its own to say. Anything else malformed stays an error, and so does one git cannot say this of. The rule holds for every commit, whoever
   makes it: a `git revert` of a removal passes too. Without it an `Undo` would be refused for a file the store had held all along.
5. **What makes a capture's content well-formed says what the Inbox shows**: its keys and their values alone. Then its text, its page and its stamp are read; else the whole file is its text, it is about nothing, and only its name can say when. The name and the id in it, which the
   gate also asks for, change nothing of what the person wrote. The page of a capture about a review or evidence is not sent to the browser.
6. **A request names the capture by its path and by the digest of the file that was shown** (its whole SHA-1), and one that is another by now is refused. The server reads the words from the file, never from the browser.
7. **Pages names a page after its title** (`named_after`), by the letters `deunicode` gives for the Latin ones, in lower case, cut at a whole word within 60 characters. Letters of other scripts count as the characters between words: a
   transliteration of Japanese or Greek by table reads as nothing to who writes it. `project` stands for what leaves no letter. It then asks `new` itself for a free name, `-2` and on, so what is taken is told in one place. `deunicode` is taken with its default features.
   `unicode-normalization`, which Views has for finding, drops accents but keeps `ø`, `ł` and `ß`; the `slug` crate is the same table with no cut, and transliterates every script.
8. **`Undo` of a started project is refused when anything names the page by now**: a page's link, another entry of the log, or a capture about it. It would leave a link to nothing. One refused so keeps its `Undo`, since the link can go.
9. **What the app wrote is no news** (D-067): its page is noted again with the entry, and a page it made is seen as it was made, and forgotten with the `Undo`.
10. **Who owns what**: Capture reads a capture into what it says and words its entry (`inbox`), Pages names and makes the page, Commits commits, Views words the screen and says which pages take a note and which hold projects (`inbox`, `find`), Web who may ask (`change`).

## Rejected

- **Filing an uncommitted capture in one commit**: its words would be in the log only collapsed, or in no commit at all when it is taken off, and `Undo` would have to keep them in memory.
- **Both commits or neither**, by resetting the first: a branch moved back under a store other sessions commit in.
- **`git rm` and `git add` in the real index**: what a session staged would go into the commit (D-055).
- **Letting any malformed capture in**, or `--no-verify` for an undo: the gate would hold for some writers alone.
- **Asking the person for the file name**, or refusing a title that gives none: the name is Pinax's concern, and `pinax mv` changes it.
- **Matching the capture by its path alone**: a file edited between the look and the click would be filed unread.

## Costs

A capture that was in no commit costs two commits, and the gate runs twice, a second or two. The gate asks git for the last change of a path, only for a malformed capture that a commit adds. One dependency more, a table of letters of about 400 KiB in the binary, most of which is of
scripts not used.

## Reversal

`pinax capture` committing what it writes would end point 2. A store kept in another script than the Latin one would ask point 7 again.
