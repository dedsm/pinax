---
status: accepted, amended by D-067 (a commit's gate reads no attribute source)
date: 2026-12-19
---

# D-014: The encryption gate's inputs

## Context

ST18 ports brain's encryption and push rules (brain.py 2725–3106): G2–G5 on the index a commit records, G6 on a
commit message file, G7 on conflict markers, and P1 on what a push sends. Each reads something outside the values the
Gate held until now:

- P1 takes git's pre-push lines on stdin (`brain check --pre-push REMOTE URL`, `sys.stdin.read()`, brain.py 3113).
- G6 takes a file git names, `.git/COMMIT_EDITMSG` or a path anywhere (`brain check --commit-msg F`, read from the
  working directory, brain.py 2943).
- G5 reads the environment (`GIT_ATTR_SOURCE`, brain.py 2852), the repository's `info/attributes` (2831–2845) and
  every `.gitattributes` in the working tree, found by brain with an `os.walk` of the store (2823–2830).
- G2–G4 and P1 read raw blobs, decrypt them, list the objects a range brings and the commit that brought each.

The declaration lists the Gate's ports (StagedTree, PushRange, History) but not what the composition root and the
git adapter read for them, and the `uses` of each names only what earlier stories needed (D-006, D-009, D-011).

## Decision

- **The root reads the pre-push lines from stdin**, whole, once (D-011, amended); **the git adapter parses them**
  (`pinax_git::objects::push_lines`) into what each asks, a deletion, a branch's ids sent or a local id that is no
  object id, and the Gate judges those values (`PushLine`): nothing but the git adapter reads git's text (rule 3).
- **The root reads the commit message file** through the fs adapter's `read_named` (`pinax_fs::store`), from the
  working directory, once, and hands the Gate its text: input a verb is given by name, read as stdin is read. No
  port: the Gate judges text it receives, and a port with one caller and one adapter would test nothing more (D-011's
  reasoning). The fs adapter's `uses` (the file system) already covers it.
- **The root reads `GIT_ATTR_SOURCE`** with the rest of the environment (its `uses` names the environment) and hands
  the Gate whether it is set.
- **The git adapter reads `info/attributes`** from the store's git directory (`rev-parse --path-format=absolute
  --git-path info/attributes`), named in its `uses`. The working tree's attribute files are the untracked files `git
  ls-files --others` lists (ignored ones included), beside the index's paths: git's own listing stands in for brain's
  walk, and the git adapter walks nothing more. What git lists differs from a walk only in a nested repository, which
  git lists as one directory.
- **StagedTree grows the encryption rules' reads** (the index's entries with their modes, HEAD's ids, raw blob bytes,
  the decrypting read judged, the attribute sources) and **PushRange is defined** (whether an object is here, the
  blobs a range brings, their bytes and decrypting reads, the commit that brought a blob, the messages). An object id
  is a type of the Gate's (`ObjectId`), parsed at the port, and so is a blob's path (`RelPath`). The commit that
  brought each blob is read once per range, from `log --reverse --raw`, as brain reads it.

## Rejected

- **A port for the message file or the pre-push lines.** One read, made once by the root, whose value the Gate
  receives: nothing a port would let a test show that a black-box run does not.
- **Walking the store in the git adapter for G5.** It would add a walk of every file to the adapter's file system use
  for one rule, where git already lists the files it does not track.
- **Leaving `uses` as it was.** The declaration says every outside system a context reaches (AGENTS.md rule 1).

## Costs

The root's and the git adapter's `uses` grow by one entry each; StagedTree has five more methods, and a fake of it in
a test implements them. The root calls an fs adapter function directly for one input file, as it calls `store_key`.

## Reversal

A second verb reading a named input file, or a domain that must read one itself: then a reader port in the kernel,
implemented by the fs adapter, supersedes the direct call.
