---
status: accepted
date: 2026-12-28
---

# D-083: The commit itself reads what a live page says of where it stands

## Context

D-081 decided that `pinax commit` refuses a change of where a live page stands until it is told `--checked` or
`--same-facts`. To ask, something has to set the page of HEAD against the staged one: its status, its fields, its section `Current state`,
and its links with their targets left out. The Commits context read only the frontmatter of Pages, and of Links the
generated files. So the map changes, whichever context asks.

## Decision

1. **Commits owns the question**: which pages it is asked for, what counts as a change, and what it says. It is a rule of `pinax commit`
   alone, and that context holds HEAD and the staged tree in one place, before anything is written.
2. **Commits reads more of two contexts it already reads.** Of Pages: `page`, `schema` (which work is live), `discover` (which paths are
   pages), `new` (the section's name) and `statelint` (a heading's name without its subtitle, by which `Current state (June)` is `Current state`). Of Links:
   `headings`, `region` (a text without its generated blocks) and `wikilink` (a text without its links' targets). No new context is read, and nothing is read the other way.
3. **A body's headings are read in one place, Links**, by pulldown-cmark. The web app had that reader to itself; it moves there, with what is under each
   heading, and Web and Views read it from there. So a commit and the app take the same lines for a heading: an underlined one, one closed with `##`, and none in
   code or a comment. Markdown links are found by the same parser; wikilinks are the store's own form, and stay with its pattern (D-031).
4. **The port to the index gives HEAD's texts**, as the gate's already does; the git adapter answers both by one function.
5. **A page whose staged text cannot be read is left to the gate**, which reads the same text next and refuses it with its remedy.

## Rejected

- **A rule of the gate**: it judges the app's changes, `pinax sync` and the push too, none of which is asked, and `pinax check --staged` would refuse
  what is no fault of the pages.
- **The question put together in the command line's crate**: it is a rule and not wiring, and it has to be asked while the commit's own index is held.
- **The status lint's own reading of `##` lines, in Pages**: it knows no heading but one that begins a line with `##` and is not closed, so a change under
  another would never be asked about, and it would have been a second reader beside the app's.
- **The comparison in Pages**: which changes make a commit ask is no fact of a page.
- **What Activity takes for no change of a page's substance**: it leaves out a link's words with its target, and new words for a link can be a new statement. Commits does not read Activity.

## Costs

Commits depends on more of Pages and Links, and Views and Web on one more part of Links, so a change of those parts rebuilds and can break it. Each commit reads the pages it names once more, in HEAD and staged.

## Reversal

If the question goes, as D-081 says it may, these reads go with it.
