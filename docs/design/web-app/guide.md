# How the web app looks and speaks

Hold a screen against this. The pictures beside this file show each screen: `<screen>-<light|dark>-<wide|narrow>.png`, wide being 1440 px and narrow 760. Every person, place and project in them is invented. Most are drawn as tall as the page; `session`, `find`, `capture` and `day-step-done` as tall as a window.

`Blankslate`, below, is experimental in Primer: the first story that uses it writes the decision record D-043 asks for, and so for a component named as ours (`Row`, `Lead`, the calendar tile).

## Principles

1. **Answer first.** The first thing read is what to do: the day's list, a page's next step, a meeting's topics.
2. **Group, then list.** A person scans four headings, not eleven rows. Every group has a name that means something to act on.
3. **Say it once.** The heading says why a row is there, the right edge says when, the second line says what next. Nothing twice.
4. **Nothing hidden behind a sentence.** What is left out of the main list has its own place on the screen.
5. **Colour is urgency or news.** Everything else is black, grey and white, but for a status and what is done.
6. **One surface.** White sheets on a grey ground, never a box inside a box. Ground is `--page-header-bgColor`; sheet, bar and side bar `--card-bgColor`. In the dark that is Primer's softer pair.
7. **Pinax decides.** Groups, order, dates and words come from the server. The browser only lays them out.

## The frame

- **Top bar**, 48 px, sticks: a button that shows or hides the side bar, `Pinax`, `Find a page`, the sessions, `Capture`. With no session their menu is absent; a waiting one is amber.
- **Side bar**, 272 px, scrolls by itself: Today, What changed, Inbox; the six kinds with a count; then **Your work**.
- Kinds are a `NavList`. Your work is a `TreeView` of goals, initiatives and projects, open work only, so it stays short in a store of 300 pages. Goals that hold something in focus, and the way to the current page, are unfolded. Current page: marked in the tree. A person, a meeting or another page marks its kind.
- From 1280 px the side bar stands beside the page. Under that, and beside an open session at any width, it is tucked away and opens over the page (`Dialog`, left).
- **Find** (`find`): titles and names only. Empty, it shows what was worked on lately. Open pages before finished ones. Nothing found: it says what it looked at, and offers to capture the words. Under 768 px the pane falls below the main column. There is never sideways scrolling.
- Text sizes: page title 32 (24 past 60 characters), section 20, row title and body 16, secondary 14, captions 12. Prose stops at 80 characters.

## Lists of a kind

`projects`, `goals`, `areas`, `people`, `meetings`, `other`: title, one box to narrow down, at most 384 px wide. Rows as on the day, grouped: projects In focus, Active, Blocked, Not started; goals by quarter, half, year; people You meet regularly, Everyone else; meetings Coming, Regular. Twenty rows in a group, then `Show n more`.

## Changing something

- A fact is its own control: click the date to move it. A project's or a goal's row has a menu with the same actions, shown on hover or focus, its place always kept free (`day-menu`). That menu says `Step done, what next`, or `Set the next step` where there is none, never both. On active work Pinax calls quiet it adds `Set aside`.
- A promise is settled where it stands: `Sent` for yours, `Got it` for theirs. On Today it is a tick at the row's end, always shown.
- One field to fill opens a `Dialog`. A choice needs no dialog. A meeting's notes are written in place.
- Every change answers at the bottom: a green `Banner` that names it, with `Undo` (`day-step-done`). It leaves by the cross, the next change, or the second page after it. Nothing asks "are you sure".
- One green button at most on a screen: `Close the meeting`, or a dialog's own.

## The day (`day`, `day-quiet`, `day-small`)

| Where | What | With |
|---|---|---|
| Header | The date, then one sentence on what presses | `PageHeader` |
| Main sheet | The picks, in Pinax's order, under **Late**, **Soon** (today first), **In focus**, **If there is time** | `Heading`, `CounterLabel`, our `Row` |
| Under it, two sheets side by side | **Waiting and blocked**, **Also open** | the same `Row`, four shown, then `Show n more`. Quiet work leads **Also open**, longest first, saying for how long. Only active work counts as quiet; ideas are not on Today |
| Pane | **Coming up**: what has a date, by date, each on a calendar tile | a list |
| Pane | **How much you carry**: each limit as a bar; over it in amber, with how much over | `ProgressBar` |
| Pane, last | **About your store**: only when something is wrong, with its command | `InfoIcon` and text |

A row: the icon says what kind of thing it is, bold title, grey second line, date at the right edge. The whole row is the link. A row with no page has no hover and no pointer. A quiet day keeps the lists below and says `Nothing needs you today` in a `Blankslate`.

## A page

| Where | What | With |
|---|---|---|
| Above the title | The pages above it, the furthest first | `Breadcrumbs` |
| Title | Icon of its kind, title, `Start a session` at the right | `PageHeader` |
| Under the title | Status, date and focus, each a button that changes it; when it was worked on | `ActionMenu`, `Button` |
| Under that | The page's sections, to jump to; the one being read is underlined | `UnderlineNav` |
| Top of the sheet | One blue band: the thing to know first | our `Lead` |
| Sheet | The summary in 20 px, then the sections as written; an empty one is not shown, but for a meeting's `What you decided`, which says `Nothing decided yet.` beside its button | `Heading`, text |
| Decisions | Newest first, reason under each, date at the right edge; a replaced one struck through and dated | `Timeline` |
| History | The log's lines, five, then `Show n more` | `Timeline`, condensed |
| Pane | **Details**, **People**, **Mentioned in** with the sentence that names it | list, `ActionList` |

- **Project** (`project`, `project-long`): the band is the next step, with `Step done`. With none it says so and offers to set one.
- **Goal** (`goal`): milestones on a `Timeline` with a bar, then the work under it as rows. **Area** (`area`): open work first, then the line held.
- **Person** (`person`): the band is the next meeting. **Between you** comes first: what you owe and what they owe you, side by side.
- **Meeting today** (`meeting`): the band is what was last decided. Topics are boxes to tick, a carried-over one saying since when; notes are an open field; `Add a decision`; `Close the meeting` is the one green button. **Still to come** (`meeting-ahead`): the topics and a box to add one, then what you owe each other and what you decided; no notes and no green button yet.
- **Meeting held** (`meeting-held`): the band is when you meet again. Then what was decided, what was talked about, the notes.
- **Any other page** (`plain`) is plain text on the same sheet. That must look good too.

## The Inbox (`inbox`, `capture`)

`Capture` asks for the words, and what they are about if you know. In the Inbox each note stands with when it was captured, the page it was about already filled in, `Add to its history`, and `Something else`: start a project from it, or take it off.

## An agent session (`session`, `no-sessions`)

- It opens at the right of the page, 600 px, dragged wider or narrower, full height, and stays while the page scrolls. The pane's parts move below the text. Its bar: `Claude Code`, its state, a cross that hides it while it keeps running. At the foot, the line that opens it in a terminal.
- States: none (`Start a session` on the title), working (`Spinner`), waiting for you (amber, reply icon), finished (purple, tick), hidden (`Show the session` on the title).
- Under 768 px a `SegmentedControl` switches Page and Session, and says when the session waits. No `hc`: no button. A quiet note last in the pane says sessions are off and that all else works.

## Something changed (`changed`, `project-changed`)

- **What changed**: `Not seen yet`, then `Already seen`, folded, two weeks. Opening a page counts as seeing it: it stays marked while open and is seen once left. Your own edits are never new.
- On the page the block gets a blue bar at its left, `Changed` or `Just added`, the new sentences on a blue ground, and `What it said before`, which opens in place. A day's row gets the same bar, and `New` or `Changed just now` beside its title.
- A `Banner` floats at the bottom and names the places, with `Show me` and a cross that marks it read. Nothing scrolls by itself.

## States

- **Loading** (`loading`): `SkeletonBox` in the shape of the screen, only after 300 ms. Never a lone spinner.
- **Pinax stopped** (`stopped`): a yellow `Banner` over the screen as it was, with the time and what to run. The text stays readable.
- **No page, locked, address used** (`missing`, `locked`, `address-used`): one `Blankslate`: an icon, what is so, what to do. A button only when it helps.

## Words

Short, plain, said as to a colleague. It says task or promise, never the name of the program that holds them. No program words (picks, tokens, frontmatter), no field names, no scolding. A date is `29 January`. A command appears only when the person must type it. Say `Waiting and blocked`, not `Not in the list`; `Active: 5, 1 over your limit of 4`, not `5 active, your limit is 4`; `Mentioned in`, not `Linked from`.

## Colour and icons

- **Red** late or blocked. **Amber** soon, over a limit, or waiting for you. **Blue** a link, new, or the one thing to know first; also a limit's bar and the mark of where you are. **Green** active, or the one main button. **Purple** done or held. A word always stands beside the colour.
- Icons, 16 px, one meaning each: project board, goal target, person, organisation, meeting speech bubbles, task checklist, milestone signpost, review scroll, initiative rocket, area loop, page sheet. Then warning (late), calendar (a date), stop sign (blocked), arrow (next step), tick (decided), terminal (session).

## Checklist for a screenshot

1. Can I say in three seconds what to do first?
2. Does every group have a heading, and does its name help me act?
3. Is anything said twice on the screen?
4. Is every coloured thing late, soon, new, waiting, a link, a status, a bar of progress, the mark of where I am or the one main button, with a word beside it?
5. Is there a box inside a box, or more than one label on a row?
6. Is any word a field's or a program's, or a command nobody has to type?
7. Do dates line up at the right edge?
8. Is the place I am in marked, and are the side bar or its button, `Find a page` and `Capture` there?
9. Is anything cut off or overlapping at this width, or any grey text hard to read in this mode?
10. If the screen has no items, very many, a title of 90 characters or only plain text: does it still look meant?
11. Beside its picture here: is anything missing, added, or less cared for?

## Not visible in a picture

- Tab order is the reading order; the focused row is outlined whole; the tree is one tab stop, moved in with the arrow keys.
- `/` or Ctrl+K finds, `n` captures, Ctrl+Z undoes. None works while typing; all go to the terminal when it has the focus.
- A dialog opens with its field focused. Enter saves; in `Capture`, Ctrl+Enter. Every change has an `Undo` that works. A session keeps running when hidden.
- Remembered between visits: the side bar shown or hidden, and what is unfolded, by neutral id. Never a title.
