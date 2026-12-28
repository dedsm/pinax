---
status: accepted, amended by D-071 and D-073 (point 1) and D-085 (points 2 and 8, the name)
date: 2026-12-25
---

# D-057: A session knows its page, and stands beside every screen

## Context

A session said in no list which page it was started from, so with three of them open the person tried each. The list
was in a bar over the page that scrolled away, and a session that waited was seen only by who looked for it. The approved pictures (2026-12-24)
have the sessions in the top bar, named by their pages, and an open one at the right.

## Decision

1. **The page is a label of the session, `pinax.page`, beside `pinax.store`** (the page it is on, which can change after its start: D-071). Web owns both names (its `owns`), and `web.labels` can set
   neither, as no name that starts `pinax.`. It owns what a session is called too, which the hc adapter chose before: with a page's title to weigh, the choice is
   no longer hc's, and the names programs go by to people (`Claude Code` for `claude`) are one table beside it. hc keeps labels as long as the session, so a run of `pinax web` started
   later knows the page with nothing kept in the store or by the browser. `PINAX_PAGE` stays what the agent reads.
2. **The label holds a path, and the title is asked for apart** (`/api/titles`): the list comes from hc and knows no store. The command line reads the
   titles, by the page as it stands: a review's or an evidence page's is its file's name, a neutral id for one about a person (D-054, D-056). A page
   that is gone or cannot be read, or whose store cannot, has no title, but the neutral id its path holds, by the rule Meetings has for what may leave the store (`outward`): the path is the one thing left that says what the page was. The browser asks again when the store
   changed, and with no answer keeps the title it had, else shows the path the label holds. The list waits for the titles of pages it does not know, so no session shows a program's title first and its page's after: an agent may title
   itself by the person a review is about.
3. **Those that wait come first, then the one started last.** One rule serves the menu of the top bar, the one `Show the
   session` opens and the others of a page. Web arranges them, by the moment each was started, which hc says.
4. **One key is kept from the program, Ctrl+Shift+L.** A terminal takes Tab and Escape, so without one the keyboard goes into a
   session and never out (WCAG 2.1.2). It goes to the session's cross, from where Tab and Enter go on. No terminal sends it apart
   from Ctrl+L to a program that asks for nothing, so none is lost, and the session's foot says it.
5. **The session is a resizable pane of Primer's page layout**, whose splitter also moves by the arrow keys. Its width lives as long as the page is loaded:
   Primer would keep it in `localStorage`, by the origin, which has a new port each run (D-048).
6. **While the page's own session is open its title has no button**, as the approved picture draws it. What else could start from there
   is one click on the cross away. A finished review shows the sessions it has and starts none (D-056).
7. A start that fails puts back the session that was open, and says why under its button.
8. **An open session names its page when another is beside it** (always, since D-071). With two that wait, the program's name does not say which one is answered.
9. **A fault of hc is worded once**, by its adapter, for the note, for a start and for a screen, each with its own beginning; that of a start is Web's, which
   says it of a configuration that cannot be read too. What hc says of a program it cannot run is left out: it is an error of the system, and the remedy is the same.

## Rejected

- **The title as the label's value**: it goes stale when the page is renamed, and `hc ls` would print a review's title.
- **The titles in the list's own stream**: a rename or a lock would have to send the list again, which hc has not changed.
- **What session belongs to what page kept in the store or in a file of the machine**: a second source, for a thing that ends with hc's server.
- **Escape, or Tab twice, to leave a session**: an agent uses both.
- **The width in the cookie `pinax.side`**: one more thing kept for a setting that takes a second to make again.

## Costs

`pinax.page` is published: a session started before it has no page, and is listed by its program (as `Your day` since D-071). A page that was moved
loses its sessions' names until they end. Each change of the store asks for the titles again, one small request that reads the pages of the sessions alone.

## Reversal

If agents come to use Ctrl+Shift+L, the key moves. If sessions outlive many renames, the label holds an id of the page once pages have one.
