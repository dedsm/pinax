---
status: accepted, amended by D-009
date: 2026-12-16
---

# D-008: The Gate reads the page-state rules it runs: Pages' milestones and horizon, Links' region

## Context

E10 brings brain's page-state rules into `pinax check` (brain.py 3215–3298): per page, after its validation, its
state readings and then its milestone lines not understood; over the store, after the link lint, the parent cycles
and then horizon nesting. Each rule has an owner: the state lint, milestones and horizon nesting are Pages' (its
`owns`: "state lint, milestones, horizon rules"), the parent cycles Links' reference graph. The state lint and the
milestone reader read a page as the author wrote it, its generated regions and verbatim spans blanked, and both
regions are Links' facts.

The declaration let the Gate read Pages' `statelint` and Links' `graph`, not `milestones`, `horizon` or `region`.
E10's first build kept to it by handing the Gate those three functions through a trait of the Gate's (`Owners`),
which the binary's root implemented by calling them. The architecture review (R5) found that this hid the
dependency rather than removing it: the Gate still decides where each finding falls and how much it weighs, while
`reads` no longer said what the Gate depends on, and archcheck's A2 and A3 could not see it.

## Decision

The Gate reads Pages' `milestones` and `horizon` and Links' `region`, declared in its `reads`, and calls them
directly; the trait is gone. The rules stay with their owners, who word their findings (published output in their
own files); the Gate runs them, orders them as brain does, and weighs them (the state lint a warning on the working
tree, and, since the staged gate (ST16), an error on a line a commit adds).

Amended by D-009: the Gate reads Links' `blanking` instead of `region`, and passes the rules one value of a page's
texts (Pages' `texts`); it weighs milestones as it weighs the state lint, from the values Milestones hands back.

Resolving a field's reference to the page it names (`RefIndex`, `parent` included) is Pages' (`resolve`), where
`with`/`subject` validation already used it and horizon nesting needs it; Links' reference graph walks over it. Both
contexts' `owns` say so.

## Rejected

- **A port of the Gate's (`Owners`) wired by the root.** It names, in the Gate, the exact functions of other
  contexts it depends on, so it is a read under another name, which archcheck cannot check; ports are for the
  outside world (files, processes, the clock), not for the domain's own contexts.
- **The rules computed by the root and appended after the Gate's verdict.** The findings would leave brain's order
  (a page's milestones after its state readings, before the next page's findings; cycles and horizon before the
  `with`/`subject` errors), and the root would hold check logic, which E09's review moved out of it.
- **Moving verbatim spans and generated regions into Pages.** They are Links' facts (what is never a link, what the
  CLI writes); the link lint, `mv` and `reindex` own them.

## Costs

The Gate's reads grow by three modules, so a change to their public surface reaches the Gate's build. The Gate now
depends on more of Pages than on anything else it reads.

## Reversal

If the Gate's check came to run the rules of many contexts it otherwise has no business with, a provider point that
each context registers its check rules with (as `GeneratedFile` is for generated files) would be worth its cost;
three modules of two contexts it already reads are not that.
