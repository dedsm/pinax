---
status: accepted
date: 2026-12-20
---

# D-032: Sync reaches its repository through a lifecycle port, and its info/exclude line is the git adapter's

## Context

`pinax sync` makes `.gitignore` hold the CLI's bytes and nothing else. A line the store's `.gitignore` holds that the
template's lacks is moved to the repository's `info/exclude`, so the owner's rule still holds on this clone and
nothing of it is pushed (brain.py 13804–13820 `_gitignore_extra` and `_info_exclude`, and 14047–14057, the `exclude`
action). The file is found with `git rev-parse --git-path info/exclude`, so a linked worktree finds the common one. It
is not a store file: the fs adapter's StoreWriter reaches the working tree by store paths, and `info/exclude` sits in
the git directory, wherever git says that is. The git adapter's `uses` names the file system for `.git/pinax`, the
files a page universe lists, the working copies the staged reads compare, `info/attributes`, the fetch head's time and
init's new directory, not `info/exclude`.

## Decision

The git adapter's `uses` gains `the repository's info/exclude, which sync adds a line of the store's .gitignore to,
D-032`. The git adapter's `exclude` asks git where the file is, and appends the line, on a line of its own, unless a line of
the file is that line already.

Lifecycle declares a port, `SyncRepo`, for the store's repository as a sync reads and changes it: whether it has a
commit, git's status (typed in the port as each path's change on each side), whether HEAD holds a template's bytes,
the info/exclude line, the paths the index holds, the untracking of the newly ignored files, staging, the commit, and
what putting the store back asks of the index. The git adapter implements it, as it implements `RepoSetup`, and the
composition root hands the adapter to `sync_apply`. The steps other contexts own (the commit gate's check, the pages'
normalize, the staged reindex, the activity cache's build) stay closures the composition root wires, as init's are.

The declaration gains the port (lifecycle's `ports`, the git adapter's `implements`, the port table) and the `uses`
line above; nothing else in it changes.

## Rejected

- **The line written through the fs adapter's StoreWriter.** It writes the working tree by store paths; the git
  directory is no store path, and in a linked worktree it is outside the store altogether. Only git can say where it
  is, so the write would be split from the question across two adapters.
- **The repository steps as closures the composition root wires, each a method of the adapter's `Repo`.** The first
  build did this: the steps were inherent methods of the adapter called from the composition root, with the types
  they return declared in lifecycle's ports and no port using them, so nothing in the map said which adapter
  lifecycle reached or what it asked of it (rule 2: an outside program reached through a port). A port of one step,
  `exclude`, alone would leave the rest so.
- **Leaving the extra line in `.gitignore`.** The fixed file's bytes are the CLI's, which the gate holds; an extra line
  would be refused by it or lost.

## Costs

One more reach of the file system in the git adapter, declared: an append to one file git names, never a rewrite. One
more port, most of its methods a line over the Commits context's `Index`, which the adapter implements too.

## Reversal

If git gains a command that adds an exclude rule, the adapter runs it and its own write goes.
