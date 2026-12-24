---
status: accepted, amended by D-040
date: 2026-12-12
---

# D-004: A2 checks that a crate's dependencies are among its reads until every context's crate exists

## Context

The declaration's rule A2 says a crate's Cargo dependencies on Pinax crates equal the crates of the contexts in its
`reads`, "nothing more, nothing less". The contexts arrive one epic at a time, and several declare reads of
contexts whose crates come later. Lifecycle (built in E03) reads config, pages, links, encryption, commits and
capture. Fs (E03) reads config and attention. Views reads attention and meetings. Git (E06) reads six later contexts. Under "nothing less", none of these crates could be built when its epic comes up. Each epic would have
to cut the declaration down and grow it back later, and every such cut is itself a map change. The story audit of
2026-12-12 found this before E02, which builds the check.

The two halves of A2 protect different things. "Nothing more" is the boundary rule: no crate reaches a context it
does not declare. "Nothing less" keeps the declaration honest: no read is declared that the code does not make.
Only the first guards the architecture while it is being built. The second matters once the code is complete.

## Decision

Until every context that declares a `crate` has its crate directory, A2 checks that a crate's dependencies on Pinax crates are
among the crates of its `reads` (plus the toolkit for adapters that list `processes`), and nothing more. A
declared read the crate does not use yet is allowed, and archcheck lists such reads as notes, not failures. A
crate's Cargo.toml gains a dependency in the epic that starts using that read.

When the last declared crate exists (at parity, before the switch in S15), archcheck returns to "nothing more,
nothing less" by itself: the relaxation applies only while a context that declares a `crate` has no crate directory. Contexts with no `crate` key (tooling, acceptance, docs) never count. So no
later decision is needed, and the honest-declaration half comes back without anyone remembering to restore it.

archcheck (E02) reads "has its crate directory" from the Cargo workspace: a context's crate exists when the workspace
has a package at its `crate` directory. "Nothing more" is judged on every dependency kind (normal, dev, build), and
the crates of contexts with no `crate` key (the tests crate, xtask, tools/*) are held to it too: they declare no
reads, so they depend on no Pinax crate. The fixtures `unused-read-while-building` (a declared crate missing: a note)
and `unused-read-at-parity` (every declared crate present: a failure) prove both modes.

Amended by D-025 (2026-12-20): parity is `[project] parity` in the declaration, no longer the last crate's arrival,
which came with ST31 long before parity.

## Rejected

- **Keep equality and grow `reads` epic by epic.** Every epic that adds a read would be a map change, with a
  decision record and a second reviewer each time: dozens of them, all saying the same thing.
- **Declare only the contexts that exist and add the rest later.** That makes the declaration describe the
  current code instead of the target, so it stops being the single source of truth for boundaries.
- **Drop "nothing less" for good.** Stale reads would then accumulate after parity, with nothing to catch them.

## Costs

Until parity, the declaration can claim a read the code never makes, and only archcheck's notes show it. The
check carries one condition, whether every context has its crate, and a fixture for each mode.

## Reversal

If a crate that exists keeps an unused read for long (say, through two stories), or a note is ignored when its
read should have been dropped, then "nothing less" applies to crates that exist and the relaxation narrows to
contexts without a crate.
