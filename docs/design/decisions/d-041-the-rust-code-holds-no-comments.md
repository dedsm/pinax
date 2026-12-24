---
status: accepted
date: 2026-12-24
---

# D-041: The Rust code holds no comments

## Context

Rule 11 let a comment stay when it gave a reason the code cannot show, and a `///` when something read it, a context's
public API among them. On 2026-12-24 the crates held some 2,800 lines of `///`, 490 of `//!` and 600 of `//`, a tenth of
the code. No program reads the API's: no documentation is generated from it. Many say again what the name says. The
rule needs a judgement at every comment, agents write them by habit, and every later reader pays for them.

## Decision

1. The Rust code (`crates/`, `tests/`, `tools/`, `xtask/`) holds no comments but two kinds: a `///` a program prints or
   writes (help, a contract's JSON schema), and a line that only cites a decision record.
2. A reason lives in a name, in a test that fails when it is ignored, or in a decision record.
3. A check holds it, since it needs no judgement: this is not a word that would never come back, but a habit.
4. The loop's scripts are outside it: their map is made from their comments (D-034). So are shell, Nix and TOML files,
   whose comments programs read or whose settings have no name to carry a reason.

This amends D-031, which let a reason of one line stay in a comment citing D-003, and D-003's "a comment there says
why": the comment is the citation alone, and it cites a record that holds the reason. Where one cites D-003 for a reason
D-003 does not hold, the reason goes to D-031, as a section of its own, and the comment cites that.

## Rejected

- **Comments for a reason, judged by the reviewers.** That was the rule, and it is how the lines above came to be.
- **A `///` on each context's public API.** Nothing reads it; the glossary holds the terms and the declaration the
  surfaces.
- **No comments at all, citations included.** Code of our own in place of a library is explained in a record (D-031),
  which the reader of the code has to be able to find.

## Costs

A quirk of an outside program is no longer explained where it is met: a reader who finds an odd line has its test, its
name or its record. Some deleted comments held a reason worth keeping, and each has to be found and moved first.

## Reversal

Two fixes in later stories that undo an odd line whose reason was only in a deleted comment.
