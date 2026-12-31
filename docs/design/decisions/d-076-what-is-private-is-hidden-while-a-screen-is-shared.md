---
status: accepted, amended by D-108 (what is hidden stays hidden in the run that goes on after an update)
date: 2026-12-26
---

# D-076: What is private is hidden while a screen is shared, by Pinax and not by the page

## Context

A person shares their screen, or sits beside someone, with the web app open. Most of a store is about their work, and some
of it is about people: what they think of someone, what was said in a 1:1, a review being written. Hiding it was asked for on
2026-12-26, with one key and with nothing on the screen that says so but a small icon, and the same day for their own 1:1s
too: a meeting can then be shown alone, to the person it is with. It is a guard against a glance and not against someone at the keyboard. A
miss shows a note about a person to that person, while the screen says nothing is amiss, so the design has to fail towards hiding too much.

## Decision

1. **What is private is what speaks of people, or may.** The pages of people, of regular meetings and their meetings, of
   reviews and of evidence; any page kept under one of these, at any depth; `log.md`; everything in `raw/`; any file that is no
   page; every task, the Inbox and the sessions. The lists of people and of regular meetings that Pinax writes, `mocs/people.md`
   and `mocs/meetings.md`, are private too, since they hold nothing else. A page whose frontmatter cannot be read is, and so is one whose `parent` names no
   page or more than one: Pinax cannot tell what it is under.
2. **It is left out where the store is read.** `Veil` in Views stands between the store and every view. It implements the two
   ports a view reads through, the files and the list of them, and a private file is not there. A view cannot give what it never
   read of them, and one made later is safe before anyone thinks of it. Counts, groups, and the tree follow by themselves.
   What does not come from the store's files is held back where the composition root reads it, each at one place that every
   view asks: the tasks (`tasks_unless`, which reads none but for a meeting shown alone) and the texts git holds of a page
   (`as_it_was`, which gives none of a page that was private then). Three more are left out by the view that would tell them: the review cycles,
   which a setting makes and not a page, the received files with no digest, and the counts of tasks and captures in the side bar. A
   new source of that sort has to be put behind one of these, and point 4 is what stands behind it when it was not.
3. **Words are changed there too.** In the text and the fields of a page that is shown, a link to a private page becomes plain
   words, `someone` for a person and `a private page` for any other. The title of a person's page, and its first word alone, become
   `someone` where they stand as whole words in the same capitals, with a capital where they begin a sentence. The
   title of any other private page, and its path, become `a private page`, but a title that a page which is shown has too, or a heading
   Pinax writes (`Notes`, `Decisions`), which would take common words out of every page. A first name that is a word too hides that word.
   A person's page that is half written, so that its frontmatter cannot be read, still gives its name, from the lines that can be.
   Markdown links are found by pulldown-cmark, with the options the app draws a page with (`as_we_read`, one function both use), so what is
   drawn as a link is what is looked at. Where a sentence begins is said by unicode-segmentation (UAX 29, which does not count `…`, so it is read as a full stop). No crate says it of a line of
   markdown, where a list's mark, a box, a heading, a cell or a dated topic of Pinax's comes before the first word, so those marks are ours (`OPENS_A_LINE`).
4. **Every kind says whether it may be shown, or nothing compiles.** The kinds of page, the shapes a tag gives one and the lists say it in a `match` with no
   other arm (a digest may be: it is a page of the person's own words about a file, and private when it is kept under a private one), and an answer of the server is made from a type that says it (`Shareable`), or it is not made. So two
   things have to be wrong at once: a view that reads around the veil, and a type that says it may be shown.
5. **The server holds the state, for every window, until it ends.** It is told to the windows the way changes are. An answer begun before the
   switch and ended after it is not given. Nothing is written down: `pinax web` starts with nothing hidden.
6. **The browser drops what it holds.** On the switch each window empties the screens that Back would return to, the side bar, the lines at the foot, the
   boxes and the sessions, and reads again what it shows; an answer still on its way is not drawn. The notes, and the words of a
   capture, that are typed and not kept are nowhere else, so they stay in memory, are not drawn, and come back when it is turned off.
   What is typed in another box is lost, as when the store is locked.
7. **A meeting is shown alone by asking for it alone.** One request gives that meeting's page without what is around it, reading
   the store through a veil that knows whom it is with. No state is kept for it, so no other window can be told of it, and it is over when the window goes elsewhere.
   `Between you` and `Notes` are asked for apart. `Between you` is offered on the days it is on the whole page, and never on a meeting that was held.
   Text that stands outside the meeting's four parts is not shown.
8. **What was changed in the reading cannot be written.** A step, a topic or notes in which a name was hidden are read alone, and a
   change of them is refused, comparing with the words in the file. The veil answers both, what is drawn and what is refused. So `someone` never enters the store. What the store's own check
   says of a change it refuses is not told, since it quotes other pages; the refusal says to run `pinax check`.
9. **The map changes.** Views reads the store's files and the list of them (`store`, `discover`, `ports`), and of Links the links of a text and
   the two generated lists; it owns what is private. Web reads of Links how a page's markdown is read. Meetings names the sections of a meeting's page, and Pages says which shape a tag written as plain text gives. Web owns whether it is hidden and that each answer says whether it may be shown. The browser's side
   has a feature `privacy`, in the lowest row (D-075).

## What it cannot hide

A name of someone with no page, or whose page is no text; a last name alone; what a person wrote about someone without naming them; a name in the
path of a page that is shown; the browser's own history and suggestions, which hold the titles of pages opened before; and the
address bar, which holds the path of a private page the person opens while it is on. The manual, the guide and the glossary say so.

## Rejected

- **Hiding it in the page**, with a style or a component that draws a grey bar. The words are then in the browser, one fault in the drawing away
  from the screen, and Find in page, a screen reader and a copied text have them.
- **A flag in each view.** Eleven screens and as many lists would each have to remember it, and the one that forgot would say nothing.
- **A list of private words the server searches its answers for.** It finds a name and not a note that has none, and leaves holes where a
  row should be gone.
- **Hiding for one window.** The person who shares a screen has other windows, and a switch that says it is on and is not in one of them is worse than none.
- **Keeping it on over a restart.** The one who comes back the next day would find half of the store gone, with only a small icon to say why.
- **A session shown while it is on.** Its screen is whatever a program prints. Pinax does not know what is in it.

## Costs

A page looked at while it is on counts as seen, but the lines of the log about it, which were not shown, are news once it is off.
With it on, each request reads the pages once more, to know what is private and which names there are. A page may say
`someone` where a word was meant. A new kind of page, and a new answer, each cost a line that says whether it may be shown.

## Reversal

A private word seen on a shared screen that the list above does not name: the veil then stands in the wrong place. Or people turning it off because too much reads `someone`.
