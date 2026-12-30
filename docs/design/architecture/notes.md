# Pinax: hard parts and standing choices

What a change here is likely to break, and why it is as it is. What a command prints, writes and refuses is the
glossary's; what git, git-crypt, gpg and the libraries make the code do is D-042; why code is our own is D-031.

## 1. Hard parts

### 1.1 The frontmatter codec
The glossary's store format says the grammar. What surprises:

- The end of the frontmatter is the first `\n---`, so a line `----` ends it too.
- An inline list splits at every comma, quoted or not, and a quoted value is not escaped, so a value holding both a comma
  and quotes does not survive an inline list.
- A line that is no `key: value` is reported with its line in the file, not in the frontmatter.
- A line ends at a line feed: a form feed, a lone carriage return or a U+2028 in a text is part of its line.
- A value that is a list where text belongs is read as Python prints one, since stores hold such text (D-022).

### 1.2 Similarity
Two texts are alike by twice their matched characters over both lengths, computed by `similar`, behind the kernel's
`difflib` (D-003). A deleted and an added page pair as a rename at 0.5, an unknown configuration key is guessed at 0.6
and an unknown field at 0.8.

### 1.3 Time
- Dates and slots are local time. `generated_at` and the last fetch carry their offset, and a task's date keeps the day
  its own offset gives.
- A notifier's slot holds across a daylight saving change (D-042).
- The tests run with TZ=Europe/Amsterdam and need TZDIR.

### 1.4 Staged reads fail closed
The gate decrypts each staged blob through git's smudge filter (`cat-file --filters`); one that cannot be decrypted
fails the verdict, never passes unread. The added lines come from HEAD's decrypted text set against the index's, so no
textconv runs and no diff is parsed. The staged tree is a value built once a command.

### 1.5 git-crypt
- git-crypt 0.8.0 writes an unencrypted file of up to 22 bytes out empty, in `smudge` and in `diff`; an encrypted one it
  writes whole. So the commit gate finds such a file empty, and an old version of one is shown empty (D-077).
- Git hands the textconv a file already decrypted, so `git diff` and `git show` print nothing of an encrypted file that
  short either, though what is stored and checked out is whole. Pinax runs no textconv.
- Unlocks take one lock and wait 120 seconds for it, and every command first waits for an unlock under way.
- The filters name git-crypt by an absolute Nix store path, which changes with a new package, so they are pointed again
  at each Home Manager switch (`pinax encrypt --repoint`).

### 1.6 Fixed files and released blobs
The gate takes a fixed file's current bytes and any blob a CLI ever released, an adopted history's among them (the
glossary's "What an adopted history holds"). New text for a fixed file adds its blob to the released ones and drops none:
otherwise the push check and `--deep` fail on the history before it.

### 1.7 The activity clock
- History is read once, and a page's last change of substance is kept in a cache that holds paths, dates and ids only:
  the store is encrypted and the cache is not. A change to what counts as substance changes the cache's version.
- A change confined to frontmatter that says nothing, and a reflow, is no substance; a mechanical commit is none of its
  own whatever program made it. Uncommitted changes count for today, and an area takes the newest of its descendants.
- A log entry beside a commit that changed only a page's frontmatter dates nothing: a review stamp with a "reviewed"
  entry is no work.
- `day` and `health` read it within a time budget; `review`, `health --notify`, `q --stale`, `activity` and `config
  --page` have none. Past the budget every page is dated by its `created`, and the `clock` token says so.
- A shallow clone's history is incomplete, so it is not read, and the remedy says how to fetch the rest.

### 1.8 The briefing
One computation feeds `day`, `health` and `review`: the order of the tokens, the flags and the reasons is output. The
hook's text and the notifier's come from the same tokens. `health` exits 1 when there are tokens and 2 on an error of its
own.

### 1.9 What a locked or plain store refuses
A command's class (a writer, a page reader, a contract read) decides it, and a contract read gives its own locked
document. A command unlocks the store by itself only when a pinentry can ask: a terminal, on stdin or named by GPG_TTY,
or, but over SSH, a display or any macOS session.

### 1.10 Hooks
- What follows a commit never fails it. A rejected push rebases once; a conflict aborts the rebase and says what to do.
- The cache is warmed by a process of its own, which the commit does not wait for. One that cannot start is no failure: the
  next reader builds the cache.
- The staged reindex leaves a working copy it cannot read as it is, since it cannot know that nobody edited it.

### 1.11 What is said and not refused, or refused and not repaired
- A stamp that is not the CLI's format is a note in `check`, never an error, and the errors a store migration is about
  are warnings until the store is stamped: a rebuild brings the new CLI before anyone runs `pinax sync`, and the gate
  must not block the commits in between, the migration's own among them.
- A notify ledger that cannot be used is never written afresh. `notify` and a notification under `repeat = change` stop
  with its error, since one that stops arriving must say why; under `always` the notification needs no memory of the
  last, so it is sent all the same.
- A locked store's configuration is ciphertext, so its repeat policy is unknown: it notifies as under `change`, once and
  not at every slot. A machine with no store is told nothing and fails nothing.
- A capture whose `about` names no page is a warning even in the commit that adds it: the page may have moved since the
  capture was made. A malformed capture is an error there, since nothing can fix one once committed, but one
  that comes back as the history held it last, as an `Undo` in the web app puts it back (D-063).
- An evidence line already committed cannot be fixed in place, so the gate judges the form of the added ones alone.
- A file with no date in its name cannot age, so `health` does not wait for it to: captures none of which is dated are
  flagged at once, as is a heavy raw file. An undated capture beside dated ones waits for the oldest of them.
- A store never stamped is left so by sync: nobody knows what made it, so sync cannot vouch for it.
- Links in `raw/`, `log.md` and `log-archive/` are not linted: the first is immutable and the others are history, so a
  link may outlive its target. `mv` leaves `raw/` as it is too, and the root's AGENTS.md, CLAUDE.md and README.md, whose
  links are examples.
- A page's appearances leave out the files under `mocs/` that reindex writes, or one projection would count another.
- `index.md` leaves out people, organisations and series, which files under `mocs/` list, and events and digests, which
  their parents reach, so it stays short however many there are.

### 1.12 What two sources must agree on
- `rotate-log` keeps at least 20 entries however long they are, and `health` asks for a rotation only past that number:
  otherwise long entries would leave a flag its own remedy cannot clear.
- `config --defaults` and a new store's `pinax.toml` are one rendering of the registry.
- A TOML syntax error is said in the library's words, on one line, at a line and a column Pinax works out: a new version
  of the library may change the words.

## 2. Tactical patterns

Used only where an invariant needs protecting (AGENTS.md rule 8), and plain functions over types elsewhere:

- Gate: a verdict over a staged tree.
- Encryption: the store's state as a state machine.
- Commits: the write set (own paths only, the log on both sides).
- Pages: the write set as a value.

## 3. Determinism

- The same input gives the same bytes: ordered maps and structs, never the order of a hash map.
- Sorting is by code point, never by locale, and a contract's keys come in its struct's order.
- The time in a document comes from the clock port.
- Ids are derived, never random: a capture's `e-` and the first 8 hex digits of its text's SHA-1; a topic's date, `#` and
  the first 6 of a SHA-1; a notifier token's first 16 of a SHA-256; a neutral id `n-` and 6 characters of the base32 of
  a SHA-256 over its shape, its creation time and the smallest number not taken.

## 4. Standing choices

1. **No actions in the documents.** `day`, series, prep and reviews say what is, never a command line to run (D-039).
2. **Flags are given whole.** No abbreviation of one is accepted.
3. **One clock override.** PINAX_NOW, a date alone meaning 12:00 local.
4. **Contexts.** `auto` has meetings and reviews on, and workspaces on when the store holds `workspaces.md`; `off` hides
   their commands (ContextOff), tokens, findings and generated files.
5. **No editor.** The package carries none, and `ui` settings are removed by sync (D-039). The one interface beside the
   command line is the web app `pinax web` serves, which shows what the commands compute, starts an
   agent beside the day, a page or a task (D-043, D-071, D-073), and changes a page's date, status, focus and next step, captures, empties
   the inbox into log.md or a new project's page, and writes a meeting's topics, ticks and decisions, each change a commit, and adds, finishes, opens again and dates tasks
   and puts them under a page, each a commit of that task's files (D-055, D-063, D-064, D-073, D-098).
6. **Notifications are Pinax's own** (D-078). A timer, which `pinax setup` or the Home Manager module starts, runs `pinax notify --show`.
7. **Commits under a fixed clock** need the store's own git configuration to allow them
   (`pinax.fixedClockCommits`), which only a test store sets.
8. **The contracts' schemas** are derived from the types and installed under `share/pinax/schemas`, not committed.
