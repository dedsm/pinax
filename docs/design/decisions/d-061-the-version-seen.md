---
status: superseded by D-067
date: 2026-12-25
---

# D-061: The version of a page last seen is kept in git, encrypted, under a ref that is no branch

## Context

Agents write in the store while nobody looks. `Mark as read` told only of what changed while a page was open, and the
store's history tells of commits, not of what a person has read: several commits may lie between two readings, and what
an agent wrote may be in none. To say what is new on a page, and what it said before, the app needs the page's text as it
was last shown. That text is the store's, which is encrypted because it is private.

## Decision

1. **Commits owns the version seen** (`seen`, over the port SeenVersions, which the git adapter implements). It already
   owns what gets text into git encrypted or refuses it, and the version goes through the same filter and the same check
   as a commit's: one that comes out unencrypted in an encrypted store is refused. Views says what differs between two
   versions and in which words (`changed`), Activity when a change landed (`landed`, over Landings and OneByOne) and how
   moves are paired (`renames`), Capture which lines of the log name a page, and Web where a page's text begins after its title and where its sections do (D-052),
   which the composition root hands to Views, so that the list and the page name one section alike. The composition root reads
   the store and puts them together; it decides none of it.
   Three contexts read more for it. Views reads the kernel's `difflib` and Links' `region` and `resolved`: a generated
   region and a link that followed its page are no news, and whether two links name one page is Links' to say. Web reads Views'
   `changed`: what the list says is Views', as every list's words are, and so is which field is never marked. The git adapter
   reads Commits' `ports` alone, as every adapter does: the ref's name and the names in its tree are the adapter's own.
2. **Each version is a blob of the store's own repository, in one tree under `refs/pinax/seen`.** A page's path, `/` and `%`
   written `%2F` and `%25`, is its name there, so the tree is one level and one read lists it. `.pinax-seen.json` beside them, encrypted as they are, holds what the
   text does not say: a digest of the text shown, the lines of the log the page was seen with, each as digests, and whether
   it was a review or evidence, or could not be read as a page. The filter is tried on a line that says nothing before a page's
   text goes through it: git stores what a filter gives before anything can look at it, and a filter that does not encrypt
   would leave the page in `.git/objects` to be read, with nobody having asked for a commit. The ref names a tree and not a commit: there is no history of what was read, and nothing to check out or push.
3. **The ref moves from the tree that was read to the next, or not at all** (`git update-ref` with the old value), read again and tried again, at most
   20 times, when another window or run moved it first. A crash before it leaves loose blobs nothing names and the old versions.
4. **The two versions are compared, and no commit is walked for it.** History is asked only when a change was
   written: one `git log` over the pages with news and the log, then one `git cat-file --batch` told of one version of the log at a time, which it
   bisects for a new line. Both run whether or not there is anything to ask, so a screen runs as many processes with
   forty pages new as with none. A page's versions are read by one `git cat-file --batch --filters`, which decrypts them.
   What a page edited and not committed costs is the activity clock's, as before: in an encrypted store, a screen that asks
   the clock (not a meeting's, a review's or an evidence page, nor the side bar) starts one process for each page that has a
   committed version, news or not, within the clock's time budget.
   When a page seen is gone, one more `git log` and one `git cat-file --batch` follow it from the commit that
   removed it, move by move, as the activity clock pairs them, and by its text alone where no commit names it; a text git cannot read is like no other. What they find is kept, so they are asked again only
   while its removal is not committed, however many pages are new. One removed in a commit that added none like it is forgotten, and so is one no
   commit names once nothing new is like it: a page like it made later is new.
   An open screen is told of a commit as well as of a changed file, by one more `git rev-parse` each time the store changed: a row would go on saying
   `not committed yet` of what an agent commits a moment after it wrote it. It is told when the versions seen moved too, so a page
   read in one window leaves the list of another. Both amend what D-043 calls a change (13).
   A version that is missing or does not decrypt stops that program, so it is started again past that one.
5. **A change the app makes is made to the version seen as well**: the same edit of the same field, and the same line of
   the log. It is made as well to each version a window may still show and report as seen, or a page left while its own
   change was being written would put the version before it back. An `Undo` puts back the version there was before when nothing moved it since, and otherwise edits it back.
6. **The app does not say who wrote a change.** No commit says it: a session of an agent commits with the person's name,
   and what is not committed has no author at all. A guess would be wrong exactly where trust is asked for.

What git does to it:

- `git gc` keeps the versions, since a ref names them, and packs them with the rest. Those replaced are
  dropped as any unreachable object is, two weeks later by default. A version whose object is lost makes `git gc` fail
  (`unable to read`) as any lost object that a ref names does; the page's next reading replaces it, and then it succeeds.
- `git push` sends branches: neither what Pinax runs nor a plain `git push` sends `refs/pinax/`. `git push --mirror` sends every ref, this one too, encrypted. A clone starts with
  none, so another computer has its own first run.
- After a changed key, the older versions no longer decrypt. When none can be read it is the first run again, and
  every page counts as seen as it is.

## Rejected

- **A date for each page**: says that something changed since and not what, and `What it said before` needs the text.
- **A digest for each page or section**: says which section, and never what was new in it.
- **The commit last seen**: a page is read as its file is, committed or not, and what was not committed is in no commit.
- **A file beside the machine's others, or in `.git/pinax`**: readable while the store is locked, unless Pinax encrypted it
  by itself, a second way to keep a secret beside the one that is there.
- **The browser's storage**: readable as well, one for each browser, and cleared by it.
- **A branch, or a commit under the ref**: a branch is pushed and listed, and a history of what was read when is a record of the person.
- **`git notes`**: hangs on commits, and is text that no filter encrypts.
- **`git stash`**: one list for every worktree, which others push to and pop from.

## Costs

A second program is run for each text kept, to try the filter. Each page of the store has one more blob, small once
packed. Every screen compares every page's version with its file, a few git processes more. The server keeps in memory,
decrypted, the last eight versions shown of each page, until the run ends or the store is locked, which the run hears of
as of any change, whether or not a tab still shows them (a run that cannot follow the store hears of it with the next
request), which D-043 rejected for whole screens: what is seen is the version a window last showed and not the one there
now, and a window that sent the text back could have any text kept as seen. The store is open meanwhile, and its files
hold the same words. The app's first run on a computer writes them all, once, before it prints its address. Checkouts of
one repository (`git worktree`) share the ref, so they share what was seen.
Its tests drive a browser, and are the dearest of the suite: two of them read many screens or start the app many times,
since no smaller test shows that no screen runs more processes, nor that an interruption at any moment is safe. The
activity clock's processes (4) make the test of forty pages the dearest. Both went on 2026-12-26, with others: D-067, which this record gave way to, says which.
A store with no repository, or whose objects cannot be written, has none of it.

## Reversal

If agents' commits came to say which session wrote them, 6 would be asked again. If the reading of every version grew
slow, the digests in `.pinax-seen.json` already say which pages need none.
