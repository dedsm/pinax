---
status: accepted, amended by D-081 (the search's database holds words of the pages), and by D-082 (the dates of activity take a page's working copy from the run's one reading), and by D-088 (its comparison is made with a past day too)
date: 2026-12-25
---

# D-067: The store works as it does, and git only stores it

Replaces D-061. Amends D-006 (who lists the store's files), D-014 (what a commit's gate reads), D-042 (what git's answers are
kept for), D-043 (when an open screen is told, and what is kept of a page shown), D-055 (how a change of the app is made) and
D-063 (what the app wrote is no news).

## Context

An unlocked store holds its pages as plain text in a folder, and git holds every version that was committed. Pinax asked git
for what the folder says: which files there are, what each page said before, whether anything differs. It kept an encrypted copy of
every page as it was last seen, in git. And git started Pinax three times to check a commit Pinax had just made. One change
in the app started 284 programs on a store in use (2026-12-25), an agent's session looked twice at the store's health, and most of
the time a person waited was programs starting.

A store is one person's, written on one machine, by two or three sessions at most.

## Decision

### What git is asked for, and when

1. **The files are listed by Pinax, with no program.** The file system adapter walks the store with the `ignore` crate, which
   reads the rules git reads: the store's `.gitignore` files, `info/exclude` and the person's global ones. The declaration
   moves the port PageUniverse from the git adapter to it, with a read of Pages. A page git tracks though a rule names it is
   no longer listed. The attribute files G5 asks for are found by the git adapter's own walk, since an ignored one counts too:
   both walks leave out `.git` and another repository inside the store, as git does.
2. **A page's text is its file's.** git is asked for a text only where the folder does not hold it: an older version, or a page
   somebody changed.
3. **What git answered is kept while nothing it hangs on moved**: its own small files (HEAD, the refs, the index, the
   configuration, the attributes, the setup of git-crypt) and, for what is compared with the folder, each file's size and times. Pinax
   looks at those before it asks again. HEAD, the branch and its commit are read from those files, and git is asked when
   they do not say. Of the files that set git up, git-crypt's key among them, a digest is kept and never what they hold. In the app the answers last from one request to the next, and all are dropped when the store is locked.
4. **git compares and stores**: `diff-files` and `diff-index` for what differs, `cat-file` for older versions (all of a
   question in one run), `log` for when a change landed, `hash-object`, `write-tree` and `commit` for a commit, and the push.

### How a commit is made

5. **`pinax commit` and a change in the app make a commit in one way.** git's lock is
   taken first, as D-055 takes it. The commit is drafted in memory, beside the index, with its generated files. It is judged once, there, on the text of its pages, before a file is written: Commits hands the draft to be
   judged as the Gate's port StagedTree, which its own HeldIndex and `Judge` name, so it reads the Gate's `ports`; the composition root joins the two. Then the
   files are written, git stores them in one run (one that another session wrote on meanwhile is stored as it was judged) and makes the commit, and the index follows for the commit's own paths. A
   refused change was written nowhere, so there is nothing to put back. A taken lock refuses the change, in words that say
   to try again. `pinax sync`, which rewrites a whole store by itself, stages first, is judged once, and puts everything back when refused, as before.
6. **A file Pinax stages is dated a second back**, two when a file was staged in that second already: git reads again, through git-crypt, each file as young as its index.
7. **Two hooks are left, and one of them runs Pinax.** `pre-commit` refuses a commit made by hand, in words that name `pinax
   commit`, and starts nothing; Pinax's own commits run no hook. `pre-push` is the look below. What a hook did after a
   commit, Pinax does: it sends the commit, brings in a remote that moved, and warms the activity cache by `hooks.warm`. The
   app sends in a thread, and takes its own lock only while it brings in a remote that moved. What stops it is said on
   `pinax web`'s stderr, the pages in the clear and the way back among it; the day's page and `pinax health` tell of an encryption
   that is set wrong and of commits that were not sent, as before.
8. **A page changed on two machines is left to a person.** The rebase is taken back and Pinax says which pages.

### What is checked when

9. **At a commit**: the pages, the links, the generated files, the message, and that each blob can be stored at all (a
   regular file, neither empty nor encrypted twice nor undecryptable). Not whether it is encrypted, nor what sets the
   encryption up.
10. **Before a push, whoever pushes**: that everything it would send is encrypted. A page in the clear stops it; Pinax says
    which and in which commit, how to take the commits back and how to make them again. This is the one look: no other
    command stands between a page and a remote.
11. **When asked**: `pinax encrypt --status` and `--deep` look at the setup and at the whole history, as before.

### What is noted of a page seen

12. **For each page, three things**: the version git had of it, a digest of its text, and how many lines of the log named
    it. They stand in `.git/pinax/seen-v1.json`, which holds no word of a page, is replaced whole, and is sent nowhere. It is read and
    replaced under a lock on its folder, so two runs that note at once lose nothing of each other. Commits owns it (`seen`, the
    port SeenNote), and what the digest is of, for which it reads Pages' `frontmatter`.
13. **The digest is of the page as Pinax writes it, without its `updated`.** `pinax mv` dates a page anew and puts its fields
    in order, and a page moved so has no other edit.
14. **A page is news when its digest, or the number of its lines, changed.** What it said before is then the version noted, read from
    git, so what was read before it was committed shows as news too. The text of each such version is read once while the app
    runs. That is the only thing whose cost grows with how many pages have news.
15. **A move is followed through the commits that made it**, by blob id, or by text but for `updated`. A page moved and edited
    in one commit is a new page. Activity owns it (`renames`), as D-061 had it.
16. **A change made in the app to a page with no news is seen as it is made**, by noting the page again. On a page that had
    news it shows beside the rest: no copy of a page is kept from which to tell the two apart.
17. **The app does not say who wrote a change**, as D-061 had it: no commit says it, and a guess would be wrong exactly where
    trust is asked for. What Views, Activity, Capture and Web own of `What changed` stays as D-061 gave it.

### What is given up

- A commit made by hand with `git commit`.
- The look at the encryption at each commit. With it broken, a page is stored readable on this computer until a push is
  tried.
- The way through a page changed on two machines.
- In `What changed`: marks on what was read before it was committed, on a page that changes again; a page moved and
  edited in one commit; one's own change told apart from the news of the same page.
- A line of the log replaced by another: the lines are counted.
- Since 2026-12-26, tests of what one person's store does not meet, the app doing in each as this record says: that the file of point 12 is
  replaced whole, that one lost or torn is the first run again, and that where it cannot be kept the rest works; a page moved more than once, or
  made just like one removed (point 15); and as many processes on every screen with forty pages new as with none, where
  what each page adds is counted still (point 14).

### The programs started

git's and git-crypt's own included, by the tests' count, on a store of 10 pages with one page changed.

| What | Before | After |
|---|---|---|
| A change in the app (a step done, its undoing, a status, a date, a capture), with its push | 162 to 202 | 22 to 26 |
| A page opened after another program wrote one; after a commit | 23 to 26 | 1; 3 |
| A list opened after the same | 15 to 27 | 1 to 2; 3 to 4 |
| A page and the lists opened again, nothing changed | 55 | 0 |
| `pinax commit` of one page, with its push | 98 | 27 |
| `pinax q` | 3 | 2 |
| `pinax day`, its activity cache cold | 52 | 22 |
| An agent session's start | 29 | 14 |
| `pinax web`, until it prints its address | 27 | 4 |

A store of 200 pages gives the same counts for the app and for `pinax commit`. `pinax day` with a cold cache is the
exception: it reads each page's older version and starts about one program for each; with the cache warm it starts 7.

### What went

The versions kept under `refs/pinax/seen` with their encryption and its trial, the merge of one's own change into a version
seen, the plaintext check of a stage, the encryption rules at a commit, the hooks `commit-msg` and `post-commit`, and the walk
of the working tree through `ls-files`. About 2,870 lines of code went and 2,920 came, the tests inside the crates counted: the code is no smaller. Of the
black-box tests, those of the kept versions, of a plaintext commit refused, and of the three hooks went; 1,703 became 1,723.

## Rejected

- **A library in place of git** (`gix`): a commit still needs git-crypt's filter as a program, and the counts are met without
  a second reader of the repository.
- **A program that stays open to answer** (`cat-file --batch` kept running): it holds the store's packs open and must be
  ended when the store is locked, for the one or two starts it would save.
- **The version seen kept in memory, or in a file of its own**: a page's text outside git-crypt.
- **A look at the encryption at each commit, by Pinax itself**: one git-crypt run for each page of a commit, to learn
  a moment sooner what the push says anyway.
- **A digest of the file's bytes**: `pinax mv` would make news of every page it moves.
- **Trusting the answers for a time**: another session's edit would be missed for as long.

## Costs

The app holds, decrypted and until the store is locked, the versions the pages with news are compared with. The rules of
`.gitignore` are read by a library and not by git, so an odd pattern may be read otherwise. What git's answers hang on
is a list kept in the git adapter (`stands`): a file left out of it would leave an old answer standing. Two writes of one
size, dated alike, are one to Pinax as they are to git. `pinax web` stopped while it sends a commit, or before its turn, does not wait for it:
the commit stays, `pinax health` says it is not sent, and the next one sends it.

## Reversal

A page found readable on a remote, or commits taken back often because the encryption was broken: the look comes back to
each commit. A store written on two machines: the way through a conflict comes back.
