---
status: accepted
date: 2026-12-19
---

# D-011: The composition root reads stdin

## Context

`pinax capture -` reads the text to capture from stdin, as brain's `cmd_capture` does (`sys.stdin.read()`, brain.py
9328), and its test seam is a black-box run with input piped in. E15 built it in `crates/pinax-cli/src/cmd/capture.rs`
with `std::io::stdin().read_to_string`, the first read of stdin in `crates/`. The Command line context's `uses` named
argv, the environment, stdout/stderr, the exit status and current_exe, not stdin, so the declaration no longer said
every outside system the binary reaches (E15's architecture review, R2).

## Decision

The Command line context (the composition root) uses stdin: a verb whose text may be given as `-` reads it there,
once, whole, before anything else of the run reads it, and hands it to its context as a value (capture's `Text`).
So does a verb that takes its arguments from stdin, as `pinax commit --paths-from-stdin` takes its paths (ST17,
amending this record: NUL-separated, read once, whole, and handed to the Commits context as store paths). No
context's domain reads stdin, and none gets a port for it. stdin, like stdout/stderr, gives no clippy reach: the generated
`clippy.toml` names it and bans nothing more or less.

## Rejected

- **A terminal port with an adapter.** A port for one read that only the root makes, whose value the domain receives
  already read: the port would have one caller and one implementation, and the domain would gain nothing it can test.
- **Leaving `uses` as it was.** The declaration is the single source of what each context reaches (AGENTS.md rule
  1); a use it does not name is one a reviewer cannot hold the code to.

## Costs

One more entry in the root's `uses`. A verb reading stdin takes it from the process directly rather than through the
`Context` the root hands it, as stdout and stderr are; a test of such a verb is black-box, with input piped in
(`Sandbox::pinax_with_input`).

## Amended

2026-12-19, ST17: `pinax commit --paths-from-stdin` (brain's `cmd_commit`, `sys.stdin.read().split("\0")`) reads its
paths from stdin, in the root, under the same rule; the root's `uses` entry names it beside the text given as `-`
(ST17's architecture review, R12).

2026-12-19, ST18: `pinax check --pre-push REMOTE URL` (brain's `cmd_check`, `sys.stdin.read().splitlines()`) reads git's
pre-push lines from stdin, in the root, under the same rule: read whole, once, parsed by the git adapter and handed to the Gate's P1;
the root's `uses` entry names it (D-014).

2026-12-19, ST22: the root asks whether stdin is a terminal (brain's `_pinentry_can_ask`, `sys.stdin.isatty()`), never
reading it, so the auto-unlock knows whether gpg's pinentry could ask there; the answer is a value of the
Environment handed to Encryption's policy, and the root's `uses` entry names it (D-017).

## Reversal

A verb that reads stdin interactively (prompts, line by line) or a domain that must read input itself: then stdin
becomes a reader the root hands through the `Context`, or a port, and this record is superseded.
