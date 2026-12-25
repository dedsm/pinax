---
status: accepted, amended by D-067; its section on dstask until nothing runs dstask (D-060)
date: 2026-12-24
---

# D-042: What the outside programs make the code do

## Context

The Rust code holds no comments (D-041), and many of those it held explained a line that reads oddly only because of
how git, git-crypt, gpg, the file system, the clock or a library behaves. Most of these have a test that fails when the
line is undone. A reader who finds the line still needs the reason, and some have no test that could show it.

## Decision

The reasons are kept here, by program. A line whose reason is not plain from its name and its tests cites this record.
A new quirk goes here in the change that meets it.

### The system's file events and the browser: how a change is followed

- The watcher tells of a file opened or read as of one written. Pinax reads the store to answer, so events of access are
  left out, or each reading would start the next.
- A program that writes a file in place empties it first, and one that saves many takes a while. A change is told once
  nothing was touched for 40 ms, or after half a second of touches without a pause.
- Firefox gives up on a request not answered in five minutes. One held for a change is answered after a minute with
  nothing, and asked again.

### git: how it is asked

- A read that could refresh the index passes `--no-optional-locks`, and the working tree is read with the plumbing
  `diff-index` and `diff-files`: the `diff` porcelain refreshes a stat-dirty index under `index.lock`, and a concurrent
  `git add` would fail on it. A stat-dirty file then counts as different, which only costs a read.
- Every read passes `--no-replace-objects`: a push sends the objects as they are, and a replace ref would hide a
  plaintext commit or blob from the checks.
- The caller's `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and the like win over `-C`, so they are removed. The list
  is git's own (`rev-parse --local-env-vars`). It is asked with the store's layout in one run; when none of them is
  set, that layout is the one a run without them gets.
- The index is the hook's own when a hook was given one (`GIT_INDEX_FILE`), since that is the one committed; only
  when the directory the hook runs in belongs to the store, so another repository's never stands in for it.
- Git sets `GIT_EXEC_PATH` for all it runs. A run under git never waits for an unlock and never asks for a PIN.
- The names of the files an unlock decrypts and a sync untracks, which may be the whole store, go in on stdin, past any
  argument limit, and as paths, not pathspecs: `rm` matches thousands of pathspecs each against every entry. `git add
  -A` of no path stages the whole tree, so it is never run with none. `--stdin-paths` takes a path a line, so a path
  holding a line break cannot be named to it.
- Output is read with `-z`. A record of `config -z --get-regexp` is `<key>\n<value>`, or the key alone when it has no
  value, and later scopes win. A boolean's spelling (`yes`, `on`, `1`, no value) is git's to read.
- `rev-parse` answers a line each, not words: a path may hold a space. `HEAD` is asked last, since with none git says
  the rest and exits 1. A path git gives is relative to where it ran unless absolute; an absolute one would name the
  store past its links (macOS's `/var` is `/private/var`).
- `ls-files` with `--others`, `--ignored` or `--modified` reads the working tree; its other options read the index.
- The filter's keys and `attr.tree` are one read of the configuration. When it fails, the filter's keys are asked for
  alone, so the failure is reported as the attribute sources' and never read as a store with no filter.
- `core.hooksPath` is pinned in the store's own configuration: a global one would send git elsewhere and drop the gate
  in silence.
- `init` passes `-b main` whatever `init.defaultBranch` says, since the manual speaks of `main`. A URL to clone comes
  after `--`, so it is no option, and is local by git's own rule: no `:`, or a `/` before the first.

### git: what its answers are kept for

An answer is kept while what it hangs on stands as it stood, and forgotten by what Pinax does that can change it: one on the setup or
the refs survives staging, one on the index does not, one on the working tree hangs on each file's size and times, and git-crypt or another
command's unlock forgets them all (D-067). git itself reads again a file as young as its index, since a second write in one tick of the clock would
look like the first, so Pinax dates the files it stages a second back.

The answer of a run cut short is not kept. The staged read takes a page's text from its working file when HEAD holds the
same blob and git sees no change in the file, which saves a decryption. A read of a blob, as HEAD's is, takes over that
text only when the blob is encrypted: git converts line endings alike on checkout and in `cat-file --filters`, while a
blob stored in plaintext is read as it is stored, which its file may not be. A blob's bytes are its id's and are kept
whole. The kept texts are decrypted pages, so a debug print shows how many there are and never what they say.

### git: what it does with a store

- `git merge` runs `stash create`, which fails while a zero-byte working file's blob is not the empty blob, as an
  encrypted one's is not. This is why the gate refuses an empty file and `.gitkeep` holds a line.
- Git cannot merge ciphertext: a rebase over a file both machines changed stops, and is aborted. The push after a commit runs ssh in batch mode, so no prompt holds it. It rebases on a clean tree only and never stashes: uncommitted changes there are usually
  another session's work.
- A laptop is often offline, so the briefings' fetch is killed at its bound, and one that fails is no error: they say
  what the last fetch left.
- The `pre-push` shim holds no rule, only the binary's name, so a fix ships with the binary. `pre-commit` holds the words it refuses with, since it starts no program.
- "Nothing to commit" is a question about blobs: a textconv compares decrypted text, and one that drops part of a file
  hides a change.
- Renames are found whatever the person's `diff.renames` says, and only within the paths git is asked about, so what a
  commit writes or adds is asked of the whole store at once. History is read without them: a move is a page deleted and
  one added.
- With `diff.cachetextconv` git keeps each decrypted diff under a ref, which git-crypt never locks, so `--lock`
  refuses.
- A linked worktree's fetch head is its common directory's, so it is found through git and never at
  `.git/FETCH_HEAD`. A bare repository with its worktrees inside has no top level and is known by its git directory. A
  worktree made with `--no-checkout` has an empty index, and is checked out once it can decrypt.
- `rev-list` lists only blobs with `object:type=blob` and `--filter-provided-objects`, from git 2.32 on. A blob a ref
  names is among them.

### git-crypt and gpg

- `git-crypt unlock` refuses a tree with changes and replaces a working file whose ciphertext is not HEAD's, so the
  unlock decrypts each file from its own bytes and git then checks out the unchanged ones. `--refresh` would not do: git
  takes a change of size as a change without reading the file. The refresh runs even when a file fails, and takes what
  an unlock that stopped midway decrypted, so running it again heals the checkout.
- A key is tried on one of the store's blobs before it is installed: git-crypt installs a wrong one and calls the store
  unlocked.
- git-crypt runs git, so it gets git's directory first on `PATH` and none of the variables that name a repository. It
  changes what git answers, so the kept answers go.
- git-crypt encrypts what a file holds, never its name or its folders'. A page about a person is therefore judged by its
  whole path, not by its stem alone.
- The same text at the same path gives the same ciphertext, so whether HEAD holds a given text there is asked by blob id,
  with nothing decrypted.
- Over SSH the display is not the person's, so a pinentry there asks only on a terminal.
- The filter names git-crypt by its absolute path, since a hook started elsewhere may not find the name, and is
  `required`, or git stores plaintext when it fails.
- Whoever held the unlock lock may have unlocked the store, so its state is read again once the lock is had.
- A recipient file is a few hundred bytes. Only a regular file within a bound reaches gpg, never a device or a FIFO a
  link leads to.

### hc

- `hc connect` speaks the protocol on its own stdin and stdout, starting hc's server when none runs, answers what it was
  asked before its input ends, and ends with it. In plain mode a message is a line; an attached screen needs frames, which begin right after
  the answer to `hello`.
- A terminal's address (`t7`) is its own for good, and one with a `/` is another machine's, whose store of the same path is
  another store: it is no session of this one.
- An ended terminal cannot be attached to; its last screen is read as text.
- After `events.subscribe` a plain connection carries only notices, so the list is asked for again, whole, at each notice
  that can change it, rather than each notice applied to a copy; notices that came together ask once, since a program may
  change its title many times a second.
- Since 0.1.23 a server that hc starts by itself has the login environment and not its caller's, so a session is given
  every variable Pinax means it to have.
- An attached terminal's stream begins with its screen and history, cut into frames of 16384 bytes, and the modes the
  program set (whether it asked for pastes to be marked) are at its end. The protocol does not say where that end is, so
  the first frame shorter than a full one is it, or a full one that holds the mode hc writes last (`ESC[?9001l`, or
  `h` when the program set it; the program's next output may follow it in the same frame), and the port tells Web that the opening is whole, which
  tells the browser (D-043, 14).

### xterm.js: a paste

- xterm.js puts the marks of a bracketed paste around the clipboard's text and leaves the text as it is, so an
  end mark in it ends the paste and the rest is typed. The screen takes the paste event before xterm.js does, drops the
  control characters and hands the text to xterm.js's own `paste`, which knows whether the program asked for marks.
- It turns a line feed, alone or after a carriage return, into a carriage return. The screen does it first, since a line
  feed is a control character too.
- A screen just opened has not yet heard whether the program asked for marks, so a paste made before its opening is
  drawn whole waits for it, and what is typed after that paste waits behind it.

### Files and processes

- A writer reaches only its store's files (D-006): no link, of a folder on the way or of the file, carries a write or a
  removal out, and a dangling one is not written through. Opening a FIFO blocks and a device never ends, so only regular
  files are read.
- A replaced file cannot carry its own lock, so the ledger's lock is a file beside it.
- A program's stdin, stdout and stderr each have a thread, so no pipe fills while another waits. After a kill the
  readers are left, not joined: a program it started may still hold the pipes.
- With no working directory a relative path is read from the file system's root, where it reaches no store by accident.
- `create_dir`, not `create_dir_all`, makes a new store's folder: one that appeared since the place was looked at is
  another's, neither filled nor removed.

### Time and libraries

- A slot is a naive local time: a daylight saving change that skips it leaves it due at the first reading after. A time
  made twice takes the earlier offset (jiff's `compatible`), and a zone that cannot be read is UTC, as `tzset` has it.
- jiff's system zone and zone database read the environment and the disk, and Cargo gives every crate the features the
  clock adapter turns on. So the bans name each public way into them in the one pinned version, `Zoned` whole among
  them, since it is also parsed through `FromStr`.
- A path under `std::os::` exists on its own platform only, and a crate without a date library cannot resolve one of
  its paths: both bans are `allow-invalid`.
- The lines a commit adds come from `similar`'s diff. In a run of identical lines git may call another one the added one,
  so a line number can differ from `git diff`'s; the lines' text is the same.
- cargo-nextest runs each test in a process of its own, so the starting stores the tests copy are shared on disk, built
  under a lock, and not in memory.
- A struct serde derives also reads from an array, field by field, so each element of dstask's list is first seen to be
  an object.
- `toml_edit` gives a dotted key inside an inline table no span of its own, so what is found there is placed by its
  parts.
- insta passes or rewrites a mismatched golden when a variable or a config file says so, and the gate lists neither, so
  the harness refuses to judge while one is set.
- schemars leaves an `Option` out of `required`, and every key of a contract is always present, so all are made
  required.
- `toml` reads the year 0, which no calendar date holds, so it is refused after parsing; its table does not say how it
  was written, so what depends on that is read from `toml_edit`'s document.
- syn keeps a macro's body as tokens, so archcheck reads the paths in one from them.

### The test harness

- Every sandbox is reached through a symbolic link, as macOS reaches its temporary directories, so code that resolves
  links meets another path on Linux too. Its names are short: gpg's sockets live in `GNUPGHOME`, and a socket's path may
  hold about 104 bytes.
- It looks like a session over SSH, so no pinentry can ask, on macOS either.
- Git starts its maintenance after a commit, which costs processes a small repository never needs, so the setup's commits
  turn it off.
- The epic reader has no fallback to `target/debug`: one found there may be older than the source.
- jiff takes a zone only from the process's environment, and changing one's own is `unsafe`, which the workspace forbids,
  so the clock adapter's zone test runs itself as a child.
- The sessions' tests run the real hc, not a stub: what they prove (bytes, sizes, a life past the app's) is its work, and a
  stub would prove itself. It is the one the flake pins (`PINAX_SPEC_HC`), in a home, a runtime directory and an hc session of the
  sandbox's own, stopped with it; every other sandbox names an hc that is not there. Its login profile gives the
  sandbox's PATH, since an hc that takes the login environment would find the person's own `claude` first.

### dstask

- dstask reads the words of a new task as syntax: a text starting with `+`, `-`, `project:`, `due:`, `due.` or
  `template:`, or being a priority, `--` or `/`, would become a tag, a date or a note. Such a text is added with one space
  before it, which dstask keeps and the adapter takes off again wherever it reads a task. A `--` before the text makes
  dstask ignore the context set in it.
- dstask cannot clear a due date but in its editor, so the adapter names `cp` of a file holding an empty `due:` as the
  editor: dstask reads it over the task, keeping every other field (D-046).
- dstask gives a finished task's number to the next one added, so a number looked up may name another task when the
  change runs: the adapter reads the tasks again, and undoes a change its own commit made to another.
- `dstask git` runs git in the task repository, so it runs without the variables `git rev-parse --local-env-vars` lists,
  as Pinax's own git does: a caller's repository would otherwise take the commit.
- A finishing commit holds whatever else was uncommitted, and git takes a status folder it emptied for a renamed one, so
  only the task's own files are restored from before it, never the commit reverted.
- `done` of a number no open task has is refused as `no open task with ID <n> exists`. The task being finished afterwards, another program finished it; after any other failure
  the finishing may be this one's.

### Order that matters

- A commit is drafted and judged before it stages a path or writes `log.md`, so a refusal leaves HEAD, the
  index and the working tree as they were. `mv` likewise computes the move and every link it rewrites before it writes one.
- The activity cache is written once the history is read and before the working tree is: a failure there leaves a cache
  that is still right.
- A sync untracks the newly ignored files before it normalizes, so none is rewritten or staged, and rebuilds the index
  from the staged tree, since the working tree's would list untracked drafts.
- The gate judges raw bytes (G2 to G5) before any rule that would read ciphertext as text.
- The newest of the three stamps judges a commit, so deleting or garbling one in the same commit hides nothing.
- Every table of `local.toml` is validated and only this store's own problem discards its table: a typo under another
  store's path must not switch this one's settings off.
- The auto-unlock leaves out a `--json` read, which tools poll, and what a hook starts: a prompt for each is a storm.

## Rejected

- **A test for each.** Some hold only under a race or on another platform.
- **Sections in D-031.** It says why code is our own; these are lines any code would need.

## Costs

The reason is a file away from the line, and a line that moves leaves its section behind.

## Reversal

A program that stops behaving as its section says retires it, with the line it explains.
