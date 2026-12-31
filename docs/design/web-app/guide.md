# How the web app looks and speaks

Hold a screen against this. The pictures beside this file show each screen: `<screen>-<light|dark>-<wide|narrow>.png`, wide being 1440 px and narrow 760. The colours are those of the pictures named `warm-` (D-090); the others were drawn before, in Primer's own, and hold for all else. Every person, place and project in them is invented. Most are drawn as tall as the page; `session`, `session-menu`, `session-large`, `review-session`, `find`, `capture` and `day-step-done` as tall as a window.

`Blankslate`, below, is experimental in Primer: the first story that uses it writes the decision record D-043 asks for, and so for a component named as ours (`Row`, `Lead`, the calendar tile).

## Principles

1. **Answer first.** The first thing read is what to do: the day's list, a page's next step, a meeting's topics.
2. **Group, then list.** A person scans four headings, not eleven rows. Every group has a name that means something to act on.
3. **Say it once.** The heading says why a row is there, the right edge says when, the second line says what next. Nothing twice.
4. **Nothing hidden behind a sentence.** What is left out of the main list has its own place on the screen.
5. **Colour is urgency or news.** Everything else is ink, wood and paper, but for a status and what is done.
6. **One surface.** Sheets of pale wax on paper, never a box inside a box. Ground is `--page-header-bgColor`; sheet, bar and side bar `--card-bgColor`. In the dark, dark wood, the sheet the lighter.
7. **Pinax decides.** Groups, order, dates and words come from the server. The browser only lays them out.

## The frame

- **Top bar**, 48 px, sticks: a button that shows or hides the side bar, `Pinax`, `Find a page`, the sessions, a newer Pinax when there is one (below), `Capture`, the eye (A shared screen, below), and a gear, last, which opens Pinax on this computer (below). With no session their menu is absent; a waiting one is amber.
- **Side bar**, 272 px, scrolls by itself: Today, What changed, Inbox; the seven kinds and, after Projects, Tasks, with a count (beside Reviews, those to come; beside Tasks, the open ones); then **Your work**.
- Kinds are a `NavList`. Your work is a `TreeView` of goals, initiatives and projects, open work only, so it stays short in a store of 300 pages. Goals that hold something in focus, and the way to the current page, are unfolded. Current page: marked in the tree. A person, a meeting, a review or another page marks its kind; evidence marks Reviews; a task, Tasks. A title cut short in the tree is shown whole in a `Tooltip` while the pointer or the focus is on its row.
- From 1280 px the side bar stands beside the page. Under that, and beside an open session at any width, it is tucked away and opens over the page (`Dialog`, left).
- **Find** (`find`): titles and names only. Empty, it shows what was worked on lately. Open pages before finished ones. Nothing found: it says what it looked at, and offers to capture the words. Under 768 px the pane falls below the main column. There is never sideways scrolling.
- Text sizes: page title 32 (24 past 60 characters), section 20, row title and body 16, secondary 14, captions 12. Prose stops at 80 characters.

## Lists of a kind

`projects`, `goals`, `areas`, `people`, `meetings`, `reviews`, `other`: title, one box to narrow down, at most 384 px wide. Rows as on the day, grouped: projects In focus, Active, Blocked, Not started; goals by quarter, half, year; people You meet regularly, Everyone else; meetings Coming, Regular. Twenty rows in a group, then `Show n more`.

Reviews: **Coming**, by date, yours among them as `Your review`; one with no page yet says so and leads to the person, where the page is made. Then **Past**, the latest first. A row says whose, the time it covers and the date, never what was judged.

## Tasks (`tasks`, `tasks-finished`, `new-task-dialog`)

- The title has `New task` at its right. Under it the box to narrow down and, at the right edge, a `SegmentedControl`: `Open` and `Finished`, each with how many.
- Open ones are grouped by what they ask of you: **Late**, **With a date**, **You owe**, **You wait for**, **Everything else**. None is left out or behind a button, and each is there once. Finished ones are by month, the latest first, twenty, then `Show n more`.
- A row is the day's: the text, whom it is with and the page it is for, how long or when at the right edge, and the tick. Only what is late is red. A finished one has its day and no tick.
- `New task` is a `Dialog` with three fields: what is to be done, the page it is under, a day. Whom it is with is said to an agent, or with `pinax task`.

## A task (`task`, `task-for`, `task-page`, `task-plain`)

- It looks like a page: above the title the page it is for, else the person; the icon of a task, the text as title, and the main button that finishes it, `Sent`, `Got it` or `Done`, beside `Start a session`.
- Under the title, the facts: whom you owe it to or wait for, a link; how long, in red with `too long` when it is; its date, a button. With nobody and no page, `Put it under a page` too, which opens a small `Dialog` with one menu.
- **Notes** on the sheet, as written, or `Nothing is noted yet.`. In the pane, **Details**, then the other open tasks with the same person, or for the same page.
- Finished, it stays where it is: `Done` and the day in grey, and `Open it again`, a plain button.
- Its text, its notes and its person are changed by an agent, or with `pinax task set`. A review or evidence is never named: a link to one in the notes reads `a private page`.

## Changing something

- A fact is its own control: click the date to move it. A project's or a goal's row has a menu with the same actions, shown on hover or focus, its place always kept free (`day-menu`). That menu says `Step done, what next`, or `Set the next step` where there is none, never both. On active work Pinax calls quiet it adds `Set aside`.
- A promise is settled where it stands: `Sent` for yours, `Got it` for theirs. On Today it is a tick at the row's end, always shown.
- One field to fill opens a `Dialog`. A choice needs no dialog. A meeting's notes are written in place.
- Every change answers at the bottom: a green `Banner` that names it, with `Undo` (`day-step-done`). It leaves by the cross, the next change, or the second page after it. Nothing asks "are you sure" but the end of a session, which no `Undo` brings back.
- One main button at most on a screen, in the accent: `Close the meeting`, the one that finishes a task on its screen, or a dialog's own.

## The day (`day`, `day-quiet`, `day-small`)

| Where | What | With |
|---|---|---|
| Header | The date, `Start a session` at its right as on a page, then one sentence on what presses | `PageHeader` |
| Main sheet | The picks, in Pinax's order, under **Late**, **Soon** (today first), **In focus**, **If there is time** | `Heading`, `CounterLabel`, our `Row` |
| Under it, two sheets side by side | **Waiting and blocked**, **Also open** | the same `Row`, four shown, then `Show n more`. Quiet work leads **Also open**, longest first, saying for how long. Only active work counts as quiet; ideas are not on Today |
| Pane | **Coming up**: what has a date, by date, each on a calendar tile | a list |
| Pane | **How much you carry**: each limit as a bar; over it in amber, with how much over | `ProgressBar` |
| Pane, last | **About your store**: only when something is wrong or something in Pinax is new, with its command | `InfoIcon` and text |

A row: the icon says what kind of thing it is, bold title, grey second line, date at the right edge. The whole row is the link. A row with no page has no hover and no pointer. A review due within seven days is under **Soon**, one past its date under **Late**; one with no page yet is in **Coming up** and says so. A quiet day keeps the lists below and says `Nothing needs you today` in a `Blankslate`.

## A page

| Where | What | With |
|---|---|---|
| Above the title | The pages above it, the furthest first; last above a meeting, `All meetings`, those of its regular one | `Breadcrumbs` |
| Title | Icon of its kind, title, `Start a session` at the right | `PageHeader` |
| Under the title | Status, date and focus, each a button that changes it; when it was worked on | `ActionMenu`, `Button` |
| Under that | The page's sections, to jump to; the one being read is underlined | `UnderlineNav` |
| Top of the sheet | One band in the accent's pale tint: the thing to know first | our `Lead` |
| Sheet | The summary in 20 px, then the sections as written; an empty one is not shown, but for a meeting's `What you decided`, which says `Nothing decided yet.` beside its button, its `To talk about` while a topic can be added there, and a review's parts, which say what is still to be written | `Heading`, text |
| Decisions | Newest first, reason under each, date at the right edge; a replaced one struck through and dated | `Timeline` |
| History | The log's lines, five, then `Show n more` | `Timeline`, condensed |
| Pane | **Details**, **People**, **Mentioned in** with the sentence that names it | list, `ActionList` |

- **Project** (`project`, `project-long`): the band is the next step, with `Step done`. With none it says so and offers to set one.
- **Goal** (`goal`): milestones on a `Timeline` with a bar, then the work under it as rows. While the page is open each milestone has `Reached`, or `Reopen`, at its row's end, all in one line, its day before it a button until it is reached, and `Add a milestone` under them (`milestone-reached`, `milestone-adding`, `milestone-day`); a goal, an initiative or a project with none says what one is (`milestones-none`), and a goal then leads with the work under it, since there is nothing in that section to read first. **Area** (`area`): open work first, then the line held. An open project, goal, initiative or area has its own open **Tasks** after the work under it (`goal-tasks`), rows as on the list, with the tick.
- **Person** (`person`): all of them on one page, below.
- **Regular meeting** (`series`): the band is the next one. Under it every one held: the date, what was decided, the topics; twelve, then `Show n more`.
- **Meeting today** (`meeting`): the band is what was last decided. Topics are boxes to tick, a carried-over one saying since when; notes are an open field, `Saved` and its `Undo` beside it; `Add a decision`; `Close the meeting` is the one main button. **Still to come** (`meeting-ahead`): the topics, each with a circle and no box, and a field to add one, then what you owe each other and what you decided; no notes and no main button yet.
- **Preparing** (`meeting-prepared`, `series-no-date`): `Since you last met` stands after the topics, and first on a regular meeting's page: each page of the work with where it stands at the right edge and its news under it in grey, then what was done between you. `Prepare with an agent` is a quiet button beside the heading. A regular meeting with no next date says so in its band.
- **No page yet**: the band of the person and of the regular meeting says when you meet, with the same field.
- **Meeting held** (`meeting-held`): the band is when you meet again. Then what was decided, what was talked about, the notes.
- **Any other page** (`plain`) is plain text on the same sheet. That must look good too.

## A person (`person`, `person-evidence`, `person-review-missing`)

- **Band**: the next meeting, in how many days, and its first four topics, then how many more.
- **Main column**: the summary; **Between you**, what you owe and what they owe you, side by side; **1:1s**, with how often you meet, the last three held (the date leads there, decisions in bold, topics in grey) and `All n held`; then the sections as written, and the history.
- **Pane**: **Performance**. The next review and in how many days, or `no page yet` with `Make its page`; the earlier reviews; how much evidence was saved since the last one, and when the last line was. Then **Mentioned in**. With no review planned and nothing saved there is no Performance.
- Performance is in the pane because it is looked up, not read each time. On a narrow screen it falls below the page.
- **They may be looking.** Of performance only dates and counts are in view. `Show evidence` opens the lines in place, the newest first, and they are closed again on the next visit. The assessment is on the review's page alone.

## A review (`review`, `review-begun`, `review-yours`, `review-finished`, `review-session`, `evidence`)

- **Open**: `Open` and the time it covers under the title. The band says when it is due and whether the assessment has begun. Then **What is judged**, **Evidence**, **Your assessment**, **Outcome**. Once something is written in it, **Your assessment** stands above **Evidence**. The section bar follows the page.
- **Evidence** comes in Pinax's groups, each with a count, five rows (eight of what you saved, fifteen 1:1 dates), then `Show n more`. For a person: what you saved, 1:1s held, promises you kept, what they owe you, what you owe them. For yourself: what you saved, work started or finished, the history of that work, promises you kept, promises that are late.
- **Finished**: **Outcome** first, then the assessment, what was judged, the evidence. It says that it no longer changes. No band, no session.
- It is read here and written with an agent: `Start a session`. Nothing on it is edited. The pane has the other reviews of the same person.
- **Everything saved about someone** (`evidence`): every line, the newest first. A line is never changed.
- **Nowhere else**: a meeting's page never mentions a review or evidence, held or not. `Mentioned in` leaves both out. `Find a page` shows a review's or evidence's title and whom it is about, once words are typed, and none of its text; what was worked on lately leaves both out. `What changed` says `A review` or `Evidence` and `It changed`, never what. A review or evidence page about another person has a neutral id, so the address, the tab and what the browser keeps show that id and never the name.

## The Inbox (`inbox`, `capture`)

`Capture` asks for the words, and what they are about if you know. In the Inbox each note stands with when it was captured, the page it was about already filled in, `Add to its history`, and `Something else`: start a project from it, or take it off.

## An agent session (`session`, `session-menu`, `session-large`, `no-sessions`)

- It opens at the right of the page, 600 px, dragged wider or narrower, full height, and stays while the page scrolls. The pane's parts move below the text. Its bar: its name, its state, `End the session`, a button that opens it large, a cross that hides it while it keeps running. Under them, always, what it works on: `Working on` and its page, a link, or `Working on your day`. At the foot, the line that opens it in a terminal, and why it is not in herdr's window when it could not be.
- Its name is the one its program gave it (`/rename` in Claude Code), with its page under it in the menu. On a review, an evidence page or a page with a neutral file name the menu has the page's name alone, and the bar the program's (D-085).
- Large, it is a dialog over the page, which is dimmed and still seen around it. The same button, or a click outside, puts it back beside the page.
- It starts from the day too, as `Your day` in the menu. Beside another page than its own it has `Work on this page`, at the end of the line that says what it works on: the agent is told, and the session is that page's from then on. Under 768 px, with the page out of view, the line before the button names it: `This page is Find a crew`.
- It starts from a task as from a page (`Working on` and its text, a link to its screen), and `Work on this page` takes it to a task, or from one. A session goes on when its task is finished.
- `End the session` asks first, in a `Dialog` whose `Keep it running` has the focus. One whose program ended well is gone by itself; one that ended badly stays as `Ended` until its cross closes it. What hc refuses is red text under the bar.
- States: none (`Start a session` on the title), working (`Spinner`), waiting for you (amber, reply icon), ended badly (grey, struck circle), hidden (`Show the session` on the title).
- Under 768 px a `SegmentedControl` switches Page and Session, and says when the session waits. No `hc`: no button. A quiet note last in the pane says sessions are off and that all else works.

## A shared screen (`share-menu`, `share-on`, `share-day`, `share-hidden`, `share-meeting`)

- The eye stands before the gear in the top bar, an `IconButton` with no tooltip, open while nothing is hidden and crossed out while what is private is. Its menu says what it hides, with the keys at the right. Ctrl+Shift+H does it from anywhere.
- It hides the pages of people, their regular meetings, reviews and evidence and every page kept under one of these, `log.md` and each `History`, everything in `raw/` and any file that is no page, every task, the Inbox and the sessions.
- Nothing else says that it is on: no colour, no bar, no words. What is private is not greyed or struck: it is not there, and neither is a group, a section or an entry of the side bar with nothing left. A name reads `someone`, a link to a private page is plain text.
- What cannot be changed because a name in it is hidden has no control at all, rather than one that is faded.
- **A meeting alone** (`share-meeting`): the top bar has `Pinax` and the eye alone. The meeting is one sheet with no band and nothing beside it: `To talk about`, `Since you last met`, `Between you`, `Notes`, `What you decided`. `Since you last met`, `Between you` and `Notes` have a small `Show` until it is pressed, then what they hold.
- It cannot hide a name of someone with no page, a last name alone, what you wrote about someone without naming them, a name in the path of a page that is shown, the browser's own history and suggestions, or the address bar over a private page you open while it is on.

## Something changed (`changed`, `project-changed`)

- **What changed**: `Not seen yet`, then `Already seen`, folded, two weeks. Opening a page counts as seeing it: it stays marked while open and is seen once left. What you change in the app is never new. No row says who made a change, since nothing records it: where a picture says `By an agent session`, it is left out. A section is `changed`, not rewritten or added to by a count. `Already seen` says when and not what.
- On the page the block gets a bar in the accent at its left, `Changed` or `Just added`, the new sentences on its pale tint, and `What it said before`, which opens in place. A day's row gets the same bar, and `New` or `Changed just now` beside its title.
- A `Banner` floats at the bottom and names the places, with `Show me` and a cross that hides the line and marks nothing as read. Nothing scrolls by itself.

## Pinax on this computer (`computer-…`)

The gear opens it. It says what is installed here and what that is connected to, and is where what a newer Pinax asks for is done.

- A title, a grey line, and three boxes, one under the other, 16 px apart: Pinax and its version, `Your agent's manual`, `Connected`.
- A box has its name at the left, how it stands or its one button at the right, and a grey line that says what that means. That line is grey while all is well, and in ink when it asks for something. What is well has a green tick and its word. When Home Manager looks after all that is connected, and nothing is left to connect, there is a `Label` in its place.
- `Sync…` and `Connect…` open a `Dialog`: what is changed first, then the main button. A sync that was refused stays in it, with why in a yellow `Banner` and `Try again`. One that was done says what is new, then what is left for the agent, with the sentence to give it.
- The first box also says what is known of the newest Pinax: `The newest`, with when it looked, or, before any answer, `Not looked yet.` (`computer-never`). A newer one gives the box its name, how it is had, and what is new in it (`computer-nix`). Where Pinax can bring it itself the box has the accent button `Update` instead, and what is new without a heading (`computer-newer`), but under one when it could not be updated, so that it does not read as part of what went wrong. While it does, the box has a spinner, one line and no switch (`computer-busy`). Under a line stands the switch of the daily look, with what is asked of whom in small.
- A newer Pinax has a button in the bar, before `Capture`, and a message at the top of the day until it is closed (`computer-tells`). Both open this page, so on it, and while an update is on its way, the bar has no button that updates. The message begins with `New:`, and when it has one button alone that button has a border. Where Pinax can bring the newer one itself both update it too: the bar's says `Update to` and the version, and the message has `Update` before `What is new` (`computer-told`).
- An update that failed says so in a red `Banner` in the box, over what is new, and the button is `Try again` (`computer-failed`). After one a `Banner` stands over the boxes: green with what was brought along (`computer-after`), or yellow when a part was left, with `Try again` at its right (`computer-part`).

## Reports about Pinax (`reports-…`)

- The day has a blue `Banner` over its date until it is closed: how many there are, what the newest says, and one bordered button (`reports-told`). A newer Pinax's stands over it when both are there.
- The page is as narrow as Pinax on this computer, which leads to it, so the gear is marked on it too, and has a card for each report: an outlined `Label` for its kind, yellow for what was gone around, the accent for a wish, red for a fault; when, and the page, in grey beside it; the text; what was used and done instead in grey; `Copy` and `Done` (`reports-list`). `Copied` stands beside the buttons once it was pressed.
- The last card is the switch, alone when there are no reports: no picture of emptiness and no words for it (`reports-off`).
- The question after a sync is the first part of that box, over what is new, so that `No` and `Yes` never stand without it, with `No` and an accent `Yes, write them down`, and the box has no `Done` (`reports-asked`).

## The first start (`start-…`)

Three screens make a store: the welcome, one that asks what opens it, and the last one. `start-short-…` and `start-found…` show it as it is. Of the older pictures these hold still: the welcome, what is missing, the copy of a key, and a store that is brought or locked. `start-password-wrong` is the locked one's. The others (`start-name`, `start-new-…`, `start-folder-there`, `start-password-six`, `start-password-own`, `start-password-weak`, `start-password-differ`, `start-ready…`, `start-setup…`, `start-open-done`) show screens that are gone. While there is no store, every address shows it, in the app and in a browser. A locked store that something here opens is drawn the same way (`start-locked-here`), at every address. A store is called a brain there, as people call it. The pictures are the app's; in a browser the folder and the copy of the key are typed, so a field stands where the app has a button that opens a window of the system.

- No top bar and no side bar. One sheet, 720 px wide, 72 px from the top: an icon in a tile of 40 px, a title of 24 px, text of 16 px.
- What most people take is on one screen, with its answer there already, so who does not care presses the main button. What was typed or chosen stays when a person goes back.
- The rest is under `Advanced`, shut at first: a link with a chevron, and under it a line that says what it holds. What is wrong in it opens it.
- The foot has `Back` and one main button at the right that says what it does: `Make my brain`, not `Next`. Nothing says what comes next, and there is no count of steps.
- Two ways to the same end that most people choose between are a `SegmentedControl` over what each needs. A choice says what it asks of the person later, on another computer.
- What is wrong is said at its field, in red, once the main button was pressed. A warning (`Banner`, yellow) stands under the field and stops nothing. What failed stands over the text, in red, with what to do.
- What is a fact of the brain is a row: its name in grey at the left, what it is, and in small what that means.
- Another way to the same end is a row under the foot, with its icon, what it needs in small and a chevron.
- What it can do besides is a box each on the last screen, ticked, with what leaves the computer in small (`start-short-ready`). Its way to say no is to untick it: there is no `Not now`. A box is there only for what is not done yet. When one fails, the screen stays, with that box alone, `Try again` and `Go on without it` (`start-short-failed`).
- What takes minutes says so in a line, with a small spinner, and its main button is `Stop`, in no colour.
- The last screen warns of what the person can still lose, each with its icon, a line between them, and leads to the guide that helps. What was done without asking, as a name given to the history, is told there once, in grey.

## States

- **Loading** (`loading`): `SkeletonBox` in the shape of the screen, only after 300 ms. Never a lone spinner.
- **Pinax stopped** (`stopped`): a yellow `Banner` over the screen as it was, with the time and what to run. The text stays readable.
- **No page, locked, address used** (`missing`, `locked`, `address-used`): one `Blankslate`: an icon, what is so, what to do. A button only when it helps. `locked` is for a store that nothing here opens. One that something does has the first start's sheet, and asks for it. A store another command is unlocking has the locked screen, with nothing to type.

## Words

Short, plain, said as to a colleague. It says task or promise, never the name of the program that holds them. No program words (picks, tokens, frontmatter), no field names, no scolding. A date is `29 January`. A command appears only when the person must type it. Say `Waiting and blocked`, not `Not in the list`; `Active: 5, 1 over your limit of 4`, not `5 active, your limit is 4`; `Mentioned in`, not `Linked from`.

## Colour and icons

- **The accent**, wood brown in light and terracotta in dark: a link, new, the one thing to know first, or the one main button; also a limit's bar, the ring of the focus, the line under the tab you are on and the mark of where you are. **Red** late or blocked. **Amber** soon, over a limit, or waiting for you. **Green** active, or a change that was made. **Purple** done or held. A word always stands beside the colour.
- No blue anywhere, and no grey that leans to it, but what a session's program coloured itself.
- They are Primer's names, with colours `scripts/check.d/colours` makes by one rule (D-090). None is written by hand.
- Icons, 16 px, one meaning each: project board, goal target, person, organisation, meeting speech bubbles, task checklist, milestone signpost, review scroll, initiative rocket, area loop, page sheet. Then warning (late), calendar (a date), stop sign (blocked), arrow (next step), tick (decided), terminal (session).

The icon is two hinged tablets (`app-icon.svg`); a tab shows its small form (`app-icon-small.svg`), with two lines on each where the large one has three.

## Checklist for a screenshot

1. Can I say in three seconds what to do first?
2. Does every group have a heading, and does its name help me act?
3. Is anything said twice on the screen?
4. Is every coloured thing late, soon, new, waiting, a link, a status, a bar of progress, the mark of where I am or the one main button, with a word beside it?
5. Is there a box inside a box, or more than one label on a row?
6. Is any word a field's or a program's, or a command nobody has to type?
7. Do dates line up at the right edge?
8. Is the place I am in marked, and are the side bar or its button, `Find a page`, `Capture`, the eye and the gear there? (Of a meeting shown alone, the eye.)
9. Is anything cut off or overlapping at this width, or any grey text hard to read in this mode?
10. If the screen has no items, very many, a title of 90 characters or only plain text: does it still look meant?
11. Beside its picture here: is anything missing, added, or less cared for?
12. If the person this page is about sat beside me now, is there a line I would want to hide?

## Not visible in a picture

- Tab order is the reading order; the focused row is outlined whole; the tree is one tab stop, moved in with the arrow keys.
- `/`, Ctrl+K or Cmd+K finds, `n` captures, Ctrl+Z undoes. None works while typing; all go to the terminal when it has the focus. Ctrl+Shift+H hides what is private from everywhere, the terminal too.
- A dialog opens with its field focused. Enter saves; in `Capture`, Ctrl+Enter. Every change has an `Undo` that works. A session keeps running when hidden.
- Remembered between visits: the side bar shown or hidden, and what is unfolded, by neutral id. Never a title.
