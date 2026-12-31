# EP18: The store in the browser, beside an agent session

Reading a store today means opening files, or asking an agent to. The web app shows the day and any page, keeps itself
current while agents and terminals write, marks what changed, and holds the agent's session beside the page it works
on. It is a second face on what Pinax does and adds no rule of its own (D-043). It is made for a computer's screen, on
the machine that holds the store.

How it looks and what a person does with it was approved on 2026-12-24 and is in `docs/design/web-app/`: the guide, the flows
and a picture of each screen. The stories build it in this order: finding one's way, the day in its groups, every kind of page
with a person's whole page and the reviews, changing things with undo, promises settled, what changed and what was seen, capture and
the inbox, and holding a meeting. The parts a store adds for itself come after them.

## When it is done

`pinax web` prints an address that opens the store in the browser. The day and every page read well there, a change made anywhere appears
within a moment, marked with what it replaced, and a Claude Code session started from a page runs beside it, stays
alive when the browser is closed, and opens from a terminal too. Nothing but the person's own browser on that machine
can reach it.

## Acceptance criteria

- **AC1** `check`: The types the app reads are generated from Pinax's own, and a stale one fails the check.
- **AC2** `person`: Over a working day, the day and the pages are read in the browser rather than in files.
- **AC3** `person`: A request typed in a session beside a page changes that page before the person's eyes, marked.

## Reference

The glossary, the black-box tests and the decision records (AGENTS.md, "What defines Pinax"), and D-043, which holds
the app's architecture, its security and its design system. How each screen looks, what it says and what a person does with it is in
`docs/design/web-app/`: the guide, the flows and the pictures, approved 2026-12-24, which a story that changes a screen starts from. A Contexts line names only contexts the declaration holds: the
ones a story adds, D-043 says; its `web/` side has no crate, and every story here works in it.

## Stories

### ST120: The day in the browser

`pinax web` serves the store's day to the browser of the person who ran it, and to nothing else.

- **AC120a** `test`: `pinax web` prints one line, the address to open, and serves until it is interrupted, then exits 0. `--port <n>` picks the port, a free one otherwise; a port
  taken is refused with exit 1 and the new code PortTaken, `pinax: port <n> is taken: give another with --port, or none for
  a free one`.
- **AC120b** `test`: the day it serves is the one `pinax day --json` gives at the same clock: the same picks in the same
  order with the same reasons, flags and counts, nothing ranked or worded by the page.
- **AC120c** `test`: it listens on the loopback address alone. The printed address holds a key that works once,
  exchanged for a token that ends with the run; no answer sets a cookie, and the token is never one (the side bar's memory is the browser's own: AC134g, D-048). A request for anything of the store without the
  token is refused with 403 and none of its text, as is one whose `Host` is
  not the served address, and one another site sent (`Origin`). Every answer carries a policy that lets the page load
  nothing from another host.
- **AC120d** `test`: a store that is locked, or no store at all, serves a page that says which and gives the remedy the
  command line gives, and no store text. The page follows an unlock when it is loaded again.
- **AC120e** `test`: in a browser, the day shows its picks, each with its reason, in light and dark, is reached by
  keyboard alone, and has no accessibility violation of the WCAG 2 A and AA rules.
- **AC120f** `check`: a planted break of each is refused, naming the file and the line: a plain control, an inline style, a value
  outside the design system's tokens, a deprecated component, an experimental one with no record, the design system imported outside the place D-043 gives
  it, the clock, storage or network used outside theirs, and a comment.
- **AC120h** `test`: reloading the page keeps it open. An address already used answers with a page that says so and how to get
  back in (stop `pinax web` and run it again), and holds no store text.
- **AC120g** `check`: the package holds the app: `pinax web` from the Nix package serves it with no file beside the
  program and nothing fetched.

- **Size**: M: one command with one screen, but it brings the app's toolchain, its checks and its packaging, which no
  screen can do without and none of which can be seen alone.
- **Risk**: high: it opens a port onto a decrypted store, and it adds contexts to the declaration.
- **Status**: done
- **Depends on**: ST119
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/asks_web.rs tests/tests/web_day.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Kernel; Views; Command line (composition root); Build and verification
- **Commands**: `pinax web`

### ST125: The day reads like a page, not like a terminal

The web app's day says in plain words what `pinax day` says in short ones: the same picks in the same order, each read at a
glance. Tried in the browser on 2026-12-24, the first version repeated the terminal's text, so a row said `overdue` twice
and `due 2026-12-22 (2d ago)`. This replaces what AC120b and the glossary's Web entry say of the words, flags and sections the
page shows, and the tests that hold them; that nothing is ranked or worded in the browser stays.

- **AC125a** `test`: the heading is the day's date in words, `Thursday 24 December`; any date shown names its year when it is not
  the day's (`5 January 2027`). Under it one line counts, from the day's `summary`, what is not none: `overdue`, `owed_alert`,
  `due_lead` and `meetings_today`, as `1 overdue, 1 owed too long, 2 due soon, 1 meeting today.`, or `Nothing is late or due soon.`
  Then each limit passed (`5 active, your limit is 4.`) and the balance line when there is one.
- **AC125b** `test`: a pick's first column says why it is there, by its reason: `Overdue` / `2 days late`; `Owed too long` / `7 days`;
  `Due today`, `Due tomorrow` or `Due in 4 days` (due_lead, due_soon); `Meeting` / `today`; `Focus`; `Owed` / `2 days`;
  `Quiet` / `24 days`. A number the item has not leaves its line out. Overdue is told apart by its word as well as by colour.
- **AC125c** `test`: the second column is the title, a milestone's followed by its page (`Port sign-off, of Route planner rewrite`),
  then one line of what the first column has not said, in this order and only what is there: `Blocked.`; `Stalled.`; `No live
  work serves it.` (orphaned); `Over your limit.`; a task's people (`With Ines.`); its date (`Due 5 January 2027.`); its
  next milestone (`Then 14 January: port sign-off.`); `Next: <next>`. No other flag is shown and nothing is said twice.
  Example: a blocked focus project with no date reads `Focus`, its title, `Blocked. Next: Send the revised offer`.
- **AC125d** `test`: under the list, `Not in the list:` counts the items of the day's sections that no pick shows, each once, in the
  first of these groups whose section holds it: `overdue`, `owed`, `due later` (due_soon), `meetings`, `to prepare`, `blocked`,
  `waiting on others`, `gone quiet`, `under way` (in_flight), `with no date` (unscheduled), `further ahead` (horizon). A group opens in
  place, by mouse or keyboard, to its items in the section's order, as rows like a pick's whose first column is the group's
  name with a capital, and the days late, owed, quiet or left when the item has them. Example: a blocked project under way and
  due in 11 days that no pick shows is counted once, as `1 due later`. With no such item the line is not there.
- **AC125e** `test`: a source (the task store, git, the remote, encryption, the clock) is mentioned only when the day raises a token for it,
  by that token's detail and remedy, at the foot. Example: no task store and no task tag set says nothing; a tag set and no
  `dstask` found says so with its remedy.
- **AC125f** `test`: the picks and their order are those of `pinax day --json` at the same clock, and `pinax day`'s own text is
  unchanged. In a browser the day, a group open and closed, has no accessibility violation of the WCAG 2 A and AA rules,
  light and dark, and no sideways scrolling at 700 pixels wide.
- **AC125g** `person`: over a morning's use, nothing on the day needs explaining.

- **Size**: S: one screen's words and layout, over data it already receives.
- **Risk**: low: it changes how one new screen reads, no rule, no write and nothing of what is refused.
- **Status**: done
- **Depends on**: ST120
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_day.rs` passes, then `scripts/dev check`
- **Contexts**: Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST121: Any page in the browser

Every page of the store is read in the browser, with what links to it and how it came to be, each a click from the next.

- **AC121a** `test`: a page's address is its store path; it shows the title, the fields the page's kind has, and the body
  as rendered markdown. A wikilink goes to its page, one that names a file of the store that is no page
  (`[[log]]`, `[[raw/x]]`) goes to that file, its body rendered and nothing beside it, an unresolved one is shown as such and goes nowhere, and HTML in
  a body is shown as text, never run.
- **AC121b** `test`: beside the body it lists the pages that link to it, those `pinax links --to P --json` gives in its order,
  each with the line of its body that holds the link, or the name of the field when the frontmatter holds it. Each linking
  page is shown once, with every such field first and then every such line, in the page's order. Example: a page whose
  `parent` is P and whose text names P twice shows `parent` and the two lines. Beside them, the pages
  above it by `parent`; and its dated log lines, those `pinax log --for P` gives, newest first.
- **AC121c** `test`: a sensitive page shows its title and text like any other, since the person reads their own store, but
  what the browser keeps in its history, the address and the tab's title, holds its neutral id alone.
- **AC121d** `test`: a path that leaves the store, names no markdown file of it, or names one git ignores answers 404 with no text of it.
- **AC121e** `test`: in a browser, a pick on the day opens its page and Back returns to the day where it was.

- **Size**: M: one screen, the first to show a page whole; Links says where a link stands, and no rule of another
  context changes.
- **Risk**: high: it renders text agents wrote, inside a page that later stories let act.
- **Status**: done
- **Depends on**: ST125
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_page.rs` passes, then `scripts/dev check`
- **Contexts**: Links; Views; Web; Web server adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST122: What changed shows itself, marked

A change to the store, whoever makes it, appears on the open screen within a moment, marked where it stands. Two small corrections of the
day, met in the browser on 2026-12-24, ride with it, since it changes that screen: its count and its heading.

- **AC122a** `test`: a page changed by another `pinax`, an editor or git, committed or not, reaches an open browser with no
  reload and nothing done in it. The message to the browser names what changed and holds none of its text. A write that
  changes no byte sends nothing.
- **AC122b** `test`: on an open page the mark is on the block (a paragraph, a heading, a list item, a table row): it says "Changed
  just now" and shows on request the whole block as it was. Inside it the sentences that differ are highlighted. An added
  block is marked with nothing before it; a removed one leaves a line that shows it. Example: one sentence of a
  paragraph's three rewritten marks the paragraph and highlights that sentence alone.
- **AC122c** `test`: on the day, a pick that is new or reads differently is marked "Changed just now", with no earlier text, and
  one gone leaves without a line. A mark stays until it is marked as read or the screen is left.
- **AC122d** `test`: a change to nothing the open screen shows, or to a part of it scrolled out of view, moves nothing: a line names the
  page and offers to show it.
- **AC122f** `person`: a change made in a terminal beside the browser is seen as it is made, with no wait worth noticing.
- **AC122g** `test`: the day's count leaves out no row that says it is due: `due soon` counts each item inside its lead, picked or
  not, as AC125a has it, and each other pick whose first column says it is due today, tomorrow or in some days, once.
  Examples: with a lead of 3, picks overdue and `Due in 4 days` read `1 overdue, 1 due soon.`; with one pick at most, an
  item overdue and one due tomorrow that the list has no room for read the same. The list has no visible heading; it
  keeps its name for a screen reader.
- **AC122e** `test`: a store locked while the browser is open replaces every screen with the locked page.

- **Size**: M: one behaviour across every screen, its rules in one place.
- **Risk**: medium: it adds a port to the declaration and a read to the file system adapter, though it writes nothing.
- **Status**: done
- **Depends on**: ST121
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_live.rs tests/tests/web_day.rs` passes, then `scripts/dev check`
- **Contexts**: Views; Web; File system adapter; Web server adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST123: An agent session beside the page

A Claude Code session started from a page runs beside it, and outlives the browser.

- **AC123a** `test`: "Start a session here" runs the configured agent (`web.agent`, one program's name, `claude` by
  default, `local.toml` only) in hc, in the store, with the open page's path in `PINAX_PAGE`
  (`projects/x.md`), which `pinax where --hook` adds to what it tells the agent, as one line
  naming the page, beside its store lines and with `contexts.workspaces` off too; its screen shows beside the page and takes what is typed.
- **AC123b** `test`: bytes pass both ways unchanged, colours, resizing and keys such as Escape and Ctrl+C included.
- **AC123c** `test`: closing the browser or `pinax web` leaves the session running; the next `pinax web` lists it, with
  whether it works, waits for the person or has ended, and shows it again as it stands. The screen gives the `hc attach` line that
  opens the same session in a terminal.
- **AC123d** `test`: only sessions the app started for this store are listed or reached; any other hc terminal is answered 404.
- **AC123g** `test`: each session carries the label `pinax.store=<the store's absolute path>`, by which AC123d knows it, and those of `web.labels` (a list of
  `<name>=<value>` texts, empty by default, `local.toml` only), so a terminal app that groups by label shows it where the
  person chose. Example: `web.labels = ["herdr.space=sp1"]` in the store's table labels its sessions `herdr.space=sp1`. An
  entry with no `=`, no name or a name that starts `pinax.` is refused as a config value of the wrong form is, and either key in `pinax.toml` as
  `tasks.enabled` is there.
- **AC123e** `test`: with no hc (`PINAX_HC`, then the PATH), or one of another protocol generation than 1, the app works and says in the
  session's place what is missing. With `SKIP_PINAX_HOOK` unset, the session gets the store's own start hook, as any.
- **AC123f** `person`: a session is worked in beside a page as in a terminal, and a request typed in it changes the page's file.

- **Size**: M: one capability over one new outside program.
- **Risk**: high: the browser can type into a program that acts as the person.
- **Status**: done
- **Depends on**: ST121
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session.rs tests/tests/asks_session.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Configuration; Web; Web server adapter; Command line (composition root)
- **Commands**: `pinax web`, `pinax where`

### ST128: A paste, a file's name or a taken port cannot act for the person

A bundle of the three gaps a security read of the sessions found on 2026-12-24, each too small for a build of its own, and
bound by one thing: each let a stranger's text or page act with the person's rights. A marked paste reaches a session's
program whole, as a paste; a page's name reaches the agent as a name; and who fixes the port is told what that gives up.

- **AC128a** `test`: when the program asked for pastes to be marked, text pasted into a session's screen cannot end its own paste: every
  control character in it but a tab and a line break is dropped before it is sent. A line break, however the text writes it,
  is sent as a carriage return inside the paste. Example: a paste of `one`, `ESC[201~`, `two` and a line break reaches the program as
  the start of a paste, `one[201~two`, a carriage return and the end of the paste, nothing after it. A program that did not
  ask gets the same text with no marks, its line breaks as Enter, as in any terminal; the glossary says so. What the
  person types stays as it is, Escape included.
- **AC128b** `test`: the line `pinax where --hook` gives for `PINAX_PAGE` holds the path quoted, as the glossary defines quoted: `this session was
  started in the web app from 'projects/x.md' — "this page" means that one`, and for `raw/it's.md` the path reads `"raw/it's.md"`.
  A path that holds a control character, a line or paragraph separator (U+2028, U+2029) or a character of Unicode's format
  category (Cf, which holds the marks that change direction and the zero-width space) but the joiner U+200D gives no line, as one that
  is no store path does now. Examples: a name with U+202E gives none; one with a no-break space, or an emoji joined by U+200D, gives its line.
- **AC128c** `doc`: the help of `--port` and the decision record of the web app say what a fixed port gives up: on a computer other people use too, one
  of them can serve the same port first and leave a page in the browser that takes the next run's key. The default, a free port each
  run, is what the help advises there.

- **Size**: S: a declared bundle of two small rules, in two places, and a warning; three builds would cost more than the changes.
- **Risk**: high: it is what stands between a stranger's text and a program that acts as the person.
- **Status**: done
- **Depends on**: ST123
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_session.rs tests/tests/where.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Web; Command line (composition root)
- **Commands**: `pinax web`, `pinax where`

### ST133: The app opens while the store is being unlocked

A page of the app opens, and says what it waits for, while a request waits on another command that is unlocking the store. Found on
2026-12-24 by a test that timed out: requests are answered one at a time, so a screen that waits for the unlock held back the app's
own files, and a reload stayed blank until the unlock ended.

- **AC133a** `test`: while an unlock is held and an open screen waits for it, the app's files, its address and the key's exchange are answered
  at once, in that browser and in another. Example: the store's lock is held, a change makes the open screen ask again, and a reload then loads the app, not a blank page.
- **AC133b** `test`: while another command is unlocking the store, the screen is today's locked one, `Locked store`, whose text says `Another command is
  unlocking the store. This page opens when it is done.` and gives no command. When the unlock ends with the store readable, the page
  shows with no reload. When it ends with the store still locked, or the wait passes the bound the glossary gives a load, the screen is
  what it is now in that case: the locked store with its message and its command. How the screen looks is not changed here.
- **AC133c** `test`: with one browser waiting and then closed, another browser's page opens as soon as the unlock ends. An interrupt
  while a request waits ends the run at once, as now. No answer shows a store half unlocked.

- **Design**: none: only what the locked screen says changes; how it looks is not changed here
- **Size**: S: one behaviour of the server, and one more text of a screen the app has.
- **Risk**: high: it changes when the store is read beside an unlock, and what a request without the token is answered meanwhile.
- **Status**: done
- **Depends on**: ST128
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web app (the browser's side); Encryption; git-crypt adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST134: The side bar, and the lists of what you work on

From any screen, what else is there is one click away: today, a list of each kind of work, and the work itself as a tree.

- **AC134a** `test`: every screen has a side bar: `Today`; `Goals`, `Projects` and `Areas`, each with how many rows its list holds; then `Your work`. The
  screen that is open is marked in it. A kind whose list does not exist yet has no entry: the entries of the design come with their screens.
- **AC134b** `test`: `Your work` holds the open goals, initiatives and projects, each under the nearest open one of them its `parent` chain names, a goal under a
  goal included; a goal with none stands at the top, and any other work with none under `Under no goal`. Finished pages (`done`, `archived`) are not in it. A chain that loops shows
  each page once. Example: a project under a finished initiative under an open goal stands right under the goal. Unfolded at first: what
  holds something in focus, and the way to the open page.
- **AC134c** `test`: `Projects` lists open projects and initiatives under `In focus`, `Active`, `Blocked`, `Not started` (`planned`, `idea`), each once, in the first that
  fits. Its rows have the title, then `Next: <next>`, else `Under <the page above>`, else nothing; at the right how late it is, else its due date, else how long it has been quiet when Pinax
  calls it quiet. `Goals` lists open goals under `This quarter`, `This half`, `This year`, by horizon (one with none is a quarter's, as Pinax reads it): the title, then `<n> of <n>
  milestones reached. Next: <the next one>`, else the summary; at the right how late, else the due date. Both are ordered late first, then by due date, then by title.
  `Areas` lists open areas by title under `All areas`: the summary, and at the right `<n> open`, the open goals, initiatives and projects anywhere under it. A group with nothing is not
  shown. Twenty rows in a group, then `Show <n> more`, which shows the rest.
- **AC134d** `test`: a box narrows the list to the rows whose title holds the words typed, letter case and accents aside, in the order they had, and says so when none does.
- **AC134e** `test`: each list has an address that opens it, reloads and goes back to as it was left. A page's address stays its store path.
- **AC134f** `test`: a page made, finished, renamed or moved shows in the side bar and in an open list within a moment, with no reload. A locked store shows neither titles nor counts.
- **AC134g** `test`: under 1280 px, and beside an open session, the side bar is tucked away and a button opens it over the page. Whether it is shown, and what is
  unfolded, is remembered between visits by neutral id: what the app itself stores in the browser holds no title and no path.
- **AC134h** `test`: groups, order, dates and words come from the server; keyboard alone reaches every row, the tree moved in with the arrow keys; no WCAG 2 A or AA violation, light and dark.
- **AC134i** `doc`: D-043's part on a router is weighed again, now that there is a third kind of address, and says what was chosen and why. The glossary's Web entry holds the side bar, the lists and their addresses.

- **Design**: projects-light-wide.png, goals-light-wide.png, areas-light-wide.png, approved 2026-12-24
- **Size**: M: a declared bundle of two ways to the same pages, the tree and the lists, bound by one frame and one new read of every page; two builds would each pay for both.
- **Risk**: medium: it reads every page's title for each screen and adds addresses, though it writes nothing.
- **Status**: done
- **Depends on**: ST127, ST133
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_lists.rs tests/tests/asks_lists.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Activity; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST135: Everyone and everything else is listed, and any page is found

The side bar gains `People`, `Meetings` and `Other pages`, each with a list that says who and what comes next. Any page is a few letters away, from
anywhere in the app.

- **AC135a** `test`: `People` lists the open person pages under `You meet regularly`, those an open series is with, then `Everyone else`, each by name. A row has the name, the
  page's summary, and at the right `Next <date>` or `Next today` when a meeting with them is planned.
- **AC135b** `test`: `Meetings` lists `Coming`, every meeting page still planned, by date, one whose date has passed first, saying how late it is; its second line counts the open topics and
  those carried over, or says `Nothing to talk about yet`. Then `Regular meetings`, every open series by title with how often it is held. One that was held is in neither, on its own
  day too: it is reached from its series or its person. The side bar counts those coming. Example: of a meeting planned for yesterday, one planned for today and one held
  today, `Coming` shows the first, `1 day late`, then the second.
- **AC135c** `test`: `Other pages` lists the open pages no other list holds, by title: `Organisations`, then `Reference`, everything else, a page's summary under its title when it has one. Reviews and evidence are
  left out of it and of every count, since each is about a person, and their own list comes with the pages of reviews; neither has an entry in the side bar yet.
- **AC135d** `test`: the three have what the lists of work have: the box to narrow down, twenty rows and `Show n more`, an address, the entry marked, changes shown
  within a moment, keyboard alone, and no WCAG 2 A or AA violation in light and dark.
- **AC135e** `test`: `Find a page` in the top bar, `/` or Ctrl+K opens a box over the screen, its field focused; Escape closes it and gives the focus back. Neither key
  opens it while something is typed in a field or in a session, which gets the key.
- **AC135f** `test`: it finds by title and by the page's file name, letter case and accents aside, every word typed being somewhere in either; a review and an evidence page are found by
  the name of the person they are about too. Open pages come before finished ones, then those whose title starts with the words, then by title. Arrow keys choose, Enter opens. At most
  twenty are shown, with how many more there are.
- **AC135g** `test`: with nothing typed it shows the six pages worked on last, by Pinax's own clock of activity, the latest first, reviews and evidence left out: the box opens before anyone
  asked for them, and the person they are about may be beside the screen. Here the approved picture, which has an evidence page among them, is not followed. With nothing found it says `No page has these words in its title or name.`
- **AC135h** `test`: a row has the title and the page above it, else its summary; a review's or an evidence page's has the title and `About <person>`, `About you` for your own, and nothing else of it. Nothing of a page's text is searched or shown.
- **AC135i** `test`: Pinax does the finding: what is typed goes to its own server in the request's body, with the token every request needs, never in an address, and nowhere else, and neither side keeps
  it. Closed and opened again the field is empty, and the browser's storage and history hold none of it. Of a locked store nothing is found.

- **Design**: people-light-wide.png, meetings-light-wide.png, other-light-wide.png, find-light-wide.png, approved 2026-12-24
- **Size**: M: a declared bundle of three lists and the box that finds a page, which a person could use apart. They are small, over a read
  that is there already, and hold one rule about reviews and evidence between them, so one build and one review of that rule cost less than two.
- **Risk**: medium: a wrong rule here shows on a screen, beside a person, that a review about them exists.
- **Status**: done
- **Depends on**: ST134
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_lists.rs tests/tests/asks_lists.rs tests/tests/web_find.rs tests/tests/asks_find.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Activity; Meetings and reviews; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST137: Today, in groups that say what to act on

The day says what is late, what comes soon, what is in focus and what there is time for, and everything else open has its place on the
same screen. It replaces what AC125a to AC125e, AC122c, AC122g and the glossary's Web entry say of the day's words, columns and `Not in the list`, and
the tests that hold them.

- **AC137a** `test`: the picks stand in one sheet, in Pinax's order within each group, under `Late` (overdue, owed_alert), `Soon` (meeting_today, due_lead, and a due_soon of the next seven days, today
  included), `In focus` (focus) and `If there is time` (owed, quiet, and any other due_soon), each with its count and shown only when it has something. What is late, soon, in focus or
  owed and no pick shows, since the picks are limited, stands in its group too, behind `Show <n> more`, and is in the group's count. Example: with no setting of its own for dates, a store shows a
  project due tomorrow under `Soon`.
- **AC137b** `test`: a meeting of today is picked before everything that is not late, what is due today included, in `pinax day` too: its text, its `--json` and the page give one order. Example: a 1:1 today,
  then a project due today, then one due in three days. The glossary and the manual a store holds say so.
- **AC137c** `test`: a row has its title, one second line and, at the right, one time: `5 days late`, `Owed for 14 days` (`For 5 days` when it is owed to you), `Today`, `Due tomorrow`, `Due in 4
  days` up to seven, `Due 29 January` past them, or `Quiet for 24 days`. The second line is, for a task, `To <person>` when you owe it or `From <person>` when they do, then `, for <page>` when it
  names one, else `, from <page>`, the dated page that mentions it last (a 1:1's is `your 1:1 on 10 December`); for a meeting, its open topics and how many were carried over; for a
  milestone, `A milestone of <page>`; for a review, the time it covers, or that it has no page yet; else `Next: <next>`. Before it stand, when they hold, `Blocked`, `Stalled` and `No live work serves
  it`. Late is red and soon amber, each beside a word.
- **AC137d** `test`: every open item of the day's sections that the sheet does not hold is once in one of two lists under it: `Waiting and blocked`, what is blocked or owed to you; `Also open`,
  the rest but meetings and reviews, quiet work first, the longest quiet leading, then by due date, then by title. Four rows each, then `Show <n> more`.
- **AC137e** `test`: beside the sheet, `Coming up` has what has a date from today on and is not in the sheet, by date, each date written once: meetings, reviews (one still to be scheduled included, on its
  day too, with `no page yet`), and work that is due; work may stand under `Also open` as well. Six dates, then `Show <n> more`.
- **AC137f** `test`: under the date one sentence counts, in words, what `Late` and `Soon` hold: what is late, owed too long, due within a week, and whom you meet today; or `Nothing is late, owed or due soon.`
  With no pick the sheet says `Nothing needs you today`.
- **AC137g** `test`: `How much you carry` has each limit with its count and maximum, and past it `<n> over` in amber. `About your store` is there only when the day raises a token for a
  source, with what to type.
- **AC137h** `test`: a row that is new or reads differently is marked `New` or `Changed just now` in the group it is in now, with no earlier text to open; the row opens its page as any other. How long a
  mark stays, and that a row gone leaves no line, is as it was.
- **AC137i** `test`: groups, order, dates and words come from the server. Light and dark, no WCAG 2 A or AA violation; at 760 px what is beside the sheet falls below it, with no
  sideways scrolling.

The page no longer says the balance line, `Over your limit` on a row, which `How much you carry` says once, or a row's next milestone, which its page has; `pinax day` keeps all three. The
tick on a promise and a row's menu, in the pictures, come with the stories that change things.

- **Design**: day-light-wide.png, day-quiet-light-wide.png, day-small-light-wide.png, day-dark-wide.png, day-light-narrow.png, approved 2026-12-24
- **Size**: M: one screen, whole, since its groups and what falls outside them are one rule.
- **Risk**: medium: it changes the order `pinax day` gives, which agents read.
- **Status**: done
- **Depends on**: ST134
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_day.rs tests/tests/asks_day.rs tests/tests/web_live.rs tests/tests/day.rs tests/tests/meet_day.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); Meetings and reviews; Views; Web; Command line (composition root)
- **Commands**: `pinax web`, `pinax day`

### ST138: Work and reference pages read as designed

A project, an initiative, a goal, an area or a page of reference says first what to know, then its text, and beside it who and what touches it. It replaces, with the tests that hold them and the
glossary's Web entry: what AC121a says of the fields, of a wikilink with no words of its own and of a template's comment, and what AC121b says of the pages above, the backlinks and the log. Which pages, links and
log lines there are stays, but that a review or an evidence page is no longer among the backlinks shown. People, meetings, reviews and evidence keep today's page until their own stories.

- **AC138a** `test`: above the title, the pages above it, the furthest first, each a link; then the title with the icon of its kind. Under it, for a project, an initiative and a goal, its status in words (`Active`,
  `Blocked`, `Not started`, `Done`, `Set aside`), its due date or how late it is, and `In focus`; for every kind, when it was last worked on, by Pinax's clock of activity. A finished page shows no due date.
- **AC138b** `test`: a bar of the page's sections goes to each and marks the one being read; it is there from two sections on.
- **AC138c** `test`: a sheet holds a band with the next step (`No next step is set` on open work that has none), the summary, left out when the text opens with the same words, then the sections in the page's order. An empty
  section is not shown.
- **AC138d** `test`: milestones are a line of steps with `<n> of <n> reached`, the next one marked, each date in words at the right. A decision, a heading under `Decisions` that ends in ` — <date>`, has its title, its reason and its date, newest first; one struck
  through stays struck and stands after the others, by its date, whether the date is inside the strike or not: `### ~~Patch the old solver~~ — 2026-11-11` and `### ~~Patch the old solver — 2026-11-11~~` read the same. Five decisions show, and twelve items of any other list, then
  `Show <n> more`. The date the page was last verified stands beside `Current state` when it has that section. Anything Pinax cannot read as a milestone or a decision is shown as written, in its place, and nothing of a page is lost.
- **AC138e** `test`: `History` has the page's log lines, newest first, the date in words: five, then `Show <n> more`.
- **AC138f** `test`: a goal has, after its milestones, `The work under it`; an area has the same rows first, under `Open work`. They are the open goals, initiatives and projects under it that no other open goal or initiative under it holds, in one list, late first, then by due
  date, then by title, each as in the lists with `Blocked` before its next step. Eight show, then `Show <n> more`; an area then has `Show <n> finished`. Example: a project under an initiative under the goal is not in the goal's list, and the initiative is.
- **AC138g** `test`: beside the sheet, `Details` (the other fields that hold a value, named in words, dates in words), `People` (the person pages it links to, with their summaries), `Mentioned in` (each page that links here with the sentence
  that does, or `Sits under this page` for a parent), six of each, then `Show <n> more`. A block with nothing is not there. A review or an evidence page is not in `Mentioned in`, nor counted there.
- **AC138h** `test`: a wikilink with no words of its own reads as the title of the page it opens; one to a review or an evidence page reads as it does now, by the name it holds, never by its title. A comment a template of Pinax's put in the page, in this version's words, is not shown,
  and a section that holds nothing else counts as empty; any other comment is shown, as text, so nothing an agent reads is hidden from the person.
- **AC138i** `test`: marks of a change, `Mark as read`, Back, a session beside the page and a locked store work as they did. Light and dark, no WCAG 2 A or AA violation; at 760 px what is beside falls below; a line of text is at most 80
  characters; no sideways scrolling, a title of 90 characters included.

Where the pictures differ, this holds: the order of the rows under a goal and an area, and no `Replaced on` under a struck decision, which no page says. The buttons that change something come with their own stories; until then a fact is text.

- **Design**: project-light-wide.png, project-dark-wide.png, project-light-narrow.png, project-long-light-wide.png, goal-light-wide.png, area-light-wide.png, plain-light-wide.png, approved 2026-12-24
- **Size**: M: one frame and what each of these kinds puts in it; a page half in the new look would be worse than either.
- **Risk**: high: it shows text agents wrote in new places and rewrites how links in it read, on a screen that can type into a session.
- **Status**: done
- **Depends on**: ST134
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_page.rs tests/tests/asks_page.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Links; Activity; Meetings and reviews; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST139: All you need before talking to a person, on their page

A person's page says when you meet next and about what, what each owes the other, and the last talks with what they decided. A regular meeting's page lists every one held.
What is known of their performance comes with the stories of reviews.

- **AC139a** `test`: the band has the meeting planned with them that comes first, a group's included and named, in how many days, `Today`, or `1 day late` when its date passed, with its first four open topics, then `<n> more`. With none
  planned there is no band.
- **AC139b** `test`: `Between you` has what you owe them and what they owe you, side by side, the open tasks the day reads for them, each with how long; what you owe says `too long`, in words and red, when the day would. What they owe you
  has no such limit. Without the task program, or its tags set, the block is not there.
- **AC139c** `test`: `1:1s` has the last three held with them alone, newest first, over every regular 1:1 they have: the date, which opens that meeting, its decisions, then its topics. With one regular 1:1 it says how often it is, and `All <n> held` opens its
  page; with two, each is named with its own `All <n> held`. `Also in` names the regular meetings of a group they are part of, each a link. With none of these, neither is there.
- **AC139d** `test`: a regular meeting's page has how often it is under its title, the next one in its band, every one held under it in the same rows, twelve, then `Show <n> more`, and then its own sections (`Purpose`, `Agreements` and any other).
- **AC139e** `test`: the rest is as on the pages of work: the pages above, the icon, when last worked on, the bar of sections, the summary, the sections, `History` and `Mentioned in`. Neither page shows a status while it is active, nor `Details`: a
  person's fields say how often they are reviewed.
- **AC139f** `test`: nothing of reviews or evidence, not that there are any, is on either page, in what the server sends for them, or on a meeting's page. Example: a person whose page has a review cycle, a review and evidence reads as
  one without.
- **AC139g** `test`: marks of a change, Back, a session beside the page and a locked store work as on the pages of work, as do widths, light and dark, and the WCAG 2 A and AA rules.

`Performance`, `Make its page`, `Sent` and `Got it`, in the pictures, come with their own stories.

- **Design**: person-light-wide.png, person-dark-wide.png, person-light-narrow.png, series-light-wide.png, approved 2026-12-24
- **Size**: M: a declared bundle of a person's page and a regular meeting's, bound by the one new read of what past meetings decided, which both show in the same rows.
- **Risk**: high: it gathers on one screen what is known about a person who may be beside it.
- **Status**: done
- **Depends on**: ST138
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_person.rs tests/tests/asks_person.rs tests/tests/web_page.rs` passes, then `scripts/dev check`
- **Contexts**: Promises; Meetings and reviews; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST140: Reviews: which are coming, what they rest on, and nothing of them unasked

A review is found before its week, and its page holds what is judged, all that was gathered and what you wrote. What is known of a person's performance is on their page as dates and
counts, and its words show only when asked for. This changes what ST139 left out of a person's page.

- **AC140a** `test`: the side bar has `Reviews`, counting those coming. Its list has `Coming`, by date: every open review and every cycle Pinax calls missing, `Your review` or `Review of <person>`, the time it covers or `No page yet`, and when it is due or how late it is;
  one with no page opens the person's page, and yours opens nothing. Then `Past`, finished ones, the latest first. No row says anything of what was judged. Box, rows, address and live changes are as in the other lists.
- **AC140b** `test`: an open review says `Open` and the time it covers under its title; its band has the due date, in how many days or how late, and whether the assessment is still to be written, has begun, or only the outcome is missing. Then `What is
  judged`, `Evidence`, `Your assessment`, `Outcome`; once something is written in it, `Your assessment` stands above `Evidence`, and the bar of sections follows. An empty part says what is still to be written. Any other section of the page follows them.
- **AC140c** `test`: `Evidence` is what `pinax perf <review> --json` gathers at that moment, in groups with their counts, the newest first: `What you saved`; for a person `1:1s held` (dates, each opening its meeting), `Promises you kept`, `<person> owes you`, `You owe <person>`; for yours
  `Work started or finished`, `From the history of that work`, `Promises you kept`, `Promises that are late`. Five rows (eight of what you saved, fifteen dates), then `Show <n> more`. What the page itself holds under `Evidence` outside the region
  `pinax perf --write` keeps follows the groups, as written. A group with nothing is not shown; when the task program cannot say, one line says that promises could not be read, and why.
- **AC140d** `test`: a finished review has `Outcome` first, then the assessment, what was judged and the evidence as the page kept it, never gathered again. It says that it no longer changes, and has no band and no `Start a session`.
- **AC140e** `test`: beside a review, the other reviews of the same person by date, each `Finished` or `To come`. An evidence page has every line, the newest first, with the page and the person each names, and whom it is about.
- **AC140f** `test`: a person's page has `Performance` beside the sheet: the next review's date and in how many days, `Today` or how late, followed by `no page yet` when it is a cycle no review covers, however far off; the dates of the finished ones; how many lines of evidence were saved since the last finished review's due date (every line, when there is none) and the
  date of the latest. Example: a cycle due in 12 days with no page reads `5 January`, `in 12 days, no page yet`; one due in 100 days the same way, though it is not yet in the list of reviews. With no review, no cycle and no evidence the block is not there. What the server sends for the page holds those dates and counts and no word of an assessment or of evidence.
- **AC140g** `test`: `Show evidence` there asks for the lines counted and shows them in place, the newest first, then `All that was ever saved`, which opens the evidence page. Leaving the page, reloading it, Back and a lock leave them closed, and nothing the browser keeps holds a word of them.
- **AC140h** `test`: nowhere else: a meeting's page, `Mentioned in`, the find box with nothing typed, the line about a change and the browser's tab, address, history and storage hold no title and no text of a review or of evidence about a person, but its neutral id. A review or evidence page named by a word
  is given its neutral id by `pinax mv --neutral`, as now.

`Make its page` and every change to a review come later; a review is written with an agent, in a session beside it.

- **Design**: reviews-light-wide.png, review-light-wide.png, review-begun-light-wide.png, review-yours-light-wide.png, review-finished-light-wide.png, review-dark-wide.png, review-light-narrow.png, review-session-light-wide.png, evidence-light-wide.png, person-light-wide.png, person-evidence-light-wide.png, person-review-missing-light-wide.png, approved 2026-12-24
- **Size**: M: one subject, reviews, in the three places it shows, bound by the one rule of what is never shown unasked, which is proved over all of them at once.
- **Risk**: high: it shows the most sensitive text a store holds, on a screen the person it is about may see.
- **Status**: done
- **Depends on**: ST135, ST139
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_reviews.rs tests/tests/asks_reviews.rs tests/tests/web_person.rs tests/tests/asks_person.rs tests/tests/web_page.rs` passes, then `scripts/dev check`
- **Contexts**: Meetings and reviews; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST141: Sessions are at hand on every screen

An agent's session is one click away wherever it was started, and what waits for the person is seen from any screen. It replaces the look and the words of the glossary's `Sessions` list and of its notes, and adds
one fact to a session: the page it was started from. What reaches a session and what ends it stay.

- **AC141a** `test`: a session started from a page carries the label `pinax.page=<the page's store path>`, beside `pinax.store`, so a later run knows it. The glossary says so, and `web.labels` cannot set it, as it can set no `pinax.` label.
- **AC141b** `test`: with a session of this store there is, the top bar has them in a menu, those that wait first, each with the title of its page and its state: `Working`, `Waiting for you`, `Running`, `Ended`; with one waiting the bar says so, in amber, on every screen. A review's or an evidence page's session has the page's
  neutral id for a title. One with no page recorded, or whose page is gone or was moved, has the title its program set, else the program's name, and opens all the same. With no session the menu is not there.
- **AC141c** `test`: `Start a session` stands at the right of a page's title; with a session of this page's not ended it is `Show the session`, which opens the one that waits, else the one started last, and the menu has the others, and `Start another`. An open session is at the right, as high as the window, 600 px wide until
  dragged, and stays while the page scrolls or another page is opened; what stood beside the sheet moves below it. Its bar names the program and its state, and its cross hides it without ending it.
- **AC141d** `test`: at 760 px one of the page and the session shows at a time, a switch between them saying when the session waits.
- **AC141e** `test`: without hc there is no button, and a note beside the page, last, says why sessions are off, with the remedy, and that everything else works. A session that cannot start says why where the button was pressed.
- **AC141f** `test`: light and dark, no WCAG 2 A or AA violation, but inside the session's own screen; keyboard alone goes into a session and out of it.

- **Design**: session-light-wide.png, session-dark-wide.png, session-light-narrow.png, no-sessions-light-wide.png, approved 2026-12-24
- **Size**: M: one capability, the place of a session in the app, and the one fact it lacks.
- **Risk**: high: it moves the controls of a program that acts as the person.
- **Status**: done
- **Depends on**: ST138
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Views; Web; hc adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST142: A screen that cannot show its page says why

A page that is slow, gone, locked or no longer followed is told apart from an empty one, each in the look of the rest. It replaces the look and the words of the glossary's closed screens and of its line about a screen no longer followed.

- **AC142a** `test`: a screen not there within 300 ms shows its shape until it is; no sooner, so a quick one never flickers.
- **AC142b** `test`: when the run ends or the store cannot be followed, a yellow line over the screen says since when and what to type; what was on the screen stays readable. Followed again after a reload, the line is gone.
- **AC142c** `test`: no such page, a locked store, one another command is unlocking, no store and an address already used are each one screen with what is so and what to do, a command only when it must be typed.
- **AC142d** `test`: what each gives away stays what it was: a locked one nothing of the store, and a request with no token not which pages there are.
- **AC142e** `test`: light and dark, wide and at 760 px, no WCAG 2 A or AA violation.

- **Design**: loading-light-wide.png, stopped-light-wide.png, missing-light-wide.png, locked-light-wide.png, address-used-light-wide.png, approved 2026-12-24
- **Size**: S: the words and look of screens the app has, and one new one, the shape while it waits.
- **Risk**: medium: a request without the token is answered by some of these screens.
- **Status**: done
- **Depends on**: ST134
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/asks_web.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Command line (composition root)
- **Commands**: `pinax web`

### ST143: The plan changes where it is read, and every change can be undone

A date, a status and what is in focus are changed by clicking them, on a page or in a row's menu. It is the first time the app writes: each change is one commit of that change alone, whatever else is being written, and `Undo` takes back
that change alone. It adds no rule of its own: what may be written, and what the page becomes, is what `pinax set` and `pinax unset` say.

- **AC143a** `test`: on an open project, initiative or goal the status under the title is a menu of `Active`, `Blocked` and `Not started`, and the date a button (`Give it a date` with none); on a project or an initiative, focus is one too, `Put in focus` or `In focus`. A row of these on Today and in the lists has a menu, shown on hover or focus, its place always
  kept: `Move the date…` or `Give it a date…`, `Put in focus` or `Take out of focus` (none on a goal), `It is blocked` or `Not blocked any more`. The date's dialog offers a week later, two weeks later and the end of
  the next month (from the date it has, or today when that has passed or there is none), and any other day; an empty one takes the date away. `Not started` writes `planned`, `Not blocked any more` and `Active` write `active`. Example: an `idea` reads as `Not started` already, so choosing that writes nothing.
- **AC143b** `test`: a change writes the fields `pinax set` or `pinax unset` writes for it, `updated` and `started` among them, and commits them at once under the message `pinax commit` generates, through the gate, whose refusals hold. A change to what the page says already writes nothing and says nothing.
- **AC143c** `test`: the commit holds that change and the generated files alone. When the page holds edits nobody committed, they are not in the commit and stay in the file as they were, and so do every other file's; what another session has staged is not in it either, and stays staged. Example: an agent has rewritten a page's `Current state` and not committed; the date is moved in the app; the commit's
  differences in that page are `due` and `updated`, and `git diff` still shows the agent's text and nothing else. The fact that is changed is the one exception: with `due` 1 January committed, 15 January written by an agent and not committed, and so on the screen, moving it to 29 January leaves 29 January in both. When another session has staged that very page, nothing is written, since its commit would take the
  change back: the app says that a session is about to save this page. A page never committed is not changed either: the app says so, and the command that saves it.
- **AC143d** `test`: a change is made against what the screen shows. When that fact holds something else by then, nothing is written and the app says what it holds now; a change of anything else on the page refuses nothing.
- **AC143e** `test`: each change answers at the foot of the window with a green line that names it (`Moved to 29 January`, `“Route planner” is now blocked`) and has `Undo`; Ctrl+Z is the same, but while something is typed or a session has the keys. The line leaves by its cross, the next change, or the second page opened after it, and says what it says to a screen reader.
- **AC143f** `test`: `Undo` is a second commit, by the same rules, that puts back what the change replaced and nothing else: in the commit what was committed, in the file what the file had (in the example of AC143c, 1 January and 15 January), `updated` too. What anyone wrote since, on that page or elsewhere, stays. When one of those fields was changed since, it writes nothing and says so; `updated` alone never refuses it, and stays
  when it was changed since. It takes back only a change this run of `pinax web` made, once. The approved flow refuses when anything on the page changed since; this holds instead, since an agent writing on the page would otherwise take the person's `Undo` away.
- **AC143g** `test`: when nothing can be written (the gate refuses, the gate is not installed, another program holds git's index, the store was locked meanwhile, the page is gone or not valid), HEAD, the index and every file are as they were, and the app says in a red line what stopped it and what to do, in the words of the command line where it has them. One not answered
  within 300 ms shows that it is on its way, no sooner, and a second click makes no second change.
- **AC143h** `test`: a change needs the token and the app's own origin as every request does, and names one of these changes and a page: no request writes any other field, any other kind of page, a file that is no page, or a path outside the store. A sensitive page is none of these.
- **AC143i** `test`: the screen shows the change at once, its groups and the side bar included, and does not mark it `Changed just now`; another window of the app does.
- **AC143j** `doc`: a decision record says how the app writes, which D-043 does not: why a change is applied to the committed page and to the file apart, why undoing is a new commit and not git's revert, and which context owns it. The glossary's Web entry has the changes, their refusals and `Undo`.
- **AC143k** `test`: keyboard alone, light and dark, no WCAG 2 A or AA violation, the menus and the dialog open included.

`Done`, `Set aside` and the next step come with ST144. There is no question before a change. No picture shows the red line: it stands where the green one does, in the same shape.

- **Design**: day-menu-light-wide.png, date-dialog-light-wide.png, day-step-done-light-wide.png, project-light-wide.png, project-dark-wide.png, project-light-narrow.png, approved 2026-12-24
- **Size**: M: one mechanism, a change with its undo, proved with the three facts that need nothing but `pinax set`.
- **Risk**: high: it writes and commits in a store other programs are writing in, on a request from a browser.
- **Status**: done
- **Depends on**: ST137, ST138
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_change.rs tests/tests/asks_change.rs tests/tests/web_live.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Commits; git adapter; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST144: A step is finished, and what comes next is written

What was done leaves the day in one gesture that also says what comes next, and goes into the page's history. Three outcomes are built together: finishing a step, finishing or setting aside the whole of it, and opening
it again; each is one choice in the same menus, writes one status or one step with one line of the log, and would pay alone for that line and its undo. It works by ST143's rules: one commit of the change alone, refused when the fact it changes is no longer what the screen shows, and undone whole.

- **AC144a** `test`: the band of an open project, initiative or goal has `Step done`, or `Set the next step` when it has none, and a row's menu `Step done, what next…` or `Set the next step…`. Either opens one dialog: the step that was done, struck through, and one line for what comes next; Enter saves. Left empty after a step that was done, the page has no next step; empty with none before, it cannot be saved.
- **AC144b** `test`: a step that was done and what comes next are one commit: `next` as `pinax set` or `pinax unset` writes it, and the entry `- <today> — [[<page>]]: done: <the step>` in log.md, as `pinax commit --log` puts it, so entries nobody committed stay out of it. The page's `History` has it. Setting a first step writes no entry. A line of the page's text that starts `**Next:**` and says what the field said, as
  the template asks, changes with it, and is left with nothing after it when there is no next step; one that says something else stays as it is. When another session has staged log.md, nothing is written, as for the page in AC143c.
- **AC144c** `test`: the dialog has `That was all of it: finish`, the row's menu `All of it is done`, and the status menu `Done`: the page becomes what `pinax done` makes it and leaves Today and the side bar's tree. From the menus the entry is `- <today> — [[<page>]]: finished` and the next step stays as it is; from the dialog the step was done, so it is one entry, `- <today> — [[<page>]]: finished, the last step: <the step>`,
  and the page has no next step. What is written in the dialog's field is not kept then.
- **AC144d** `test`: the status menu has `Set aside`, and so has the row's menu on active work Pinax calls quiet: status `archived`, with the entry `- <today> — [[<page>]]: set aside`; the file stays where it is. On a finished page and on one set aside, the status menu has the three open states, written as in AC143a, and choosing one opens it again, with `finished` taken away and
  no entry.
- **AC144e** `test`: `Undo` takes back the fields and the log entry of one change together, and is refused, nothing written, when the entry is no longer in log.md as it was written. Undoing leaves no entry of its own.
- **AC144f** `test`: the green line says `Step done, the next one is set`, `Step done`, `The next step is set`, `“<title>” is done`, `“<title>” is set aside` or `“<title>” is open again`. Keyboard alone, light and dark, no WCAG 2 A or AA violation, the dialog open included.

- **Design**: day-menu-light-wide.png, step-dialog-light-wide.png, day-step-done-light-wide.png, project-light-wide.png, goal-light-wide.png, approved 2026-12-24
- **Size**: M: a declared bundle of three outcomes through ST143's one way of writing, bound by the one new thing they share, a log entry written and taken back with the change.
- **Risk**: high: it writes the log every session writes to, and closes work.
- **Status**: done
- **Depends on**: ST143
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_change.rs tests/tests/asks_change.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Capture; Commits; git adapter; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST145: A promise is settled where it is read

What the person owes, and what others owe them, turns red and stays so until someone types a command. One click now settles it, by what `pinax task done` does, and `Undo` brings it back by what `pinax task reopen` does.

- **AC145a** `test`: on Today and in a person's `Between you`, each task has a button at its row's end, always shown: `Sent` for what the person owes, `Got it` for what they are owed, `Done` for one that is neither (one tagged as both is owed); on Today it is a tick with that name and the task's text for a screen reader. It finishes the task, the row leaves, and the counts and the sentence above follow at once. A row that moves up for it, or that `Undo` puts
  back, is not marked as new.
- **AC145b** `test`: the green line of ST143 says `Sent: <text>`, `Got it: <text>` or `Done: <text>`, with `Undo`, which makes the task what it was, every other change to it kept, and puts the row back. It undoes only a finishing this run of `pinax web` did, once: one reopened elsewhere and finished again there is not reopened, and the app says so. Nothing is written in the store and no commit is made there. Every screen the
  window can go back to follows: a task settled on a person's page is not on Today when Back returns to it. Another window follows with its next load or the next change of the store, as now.
- **AC145c** `test`: when the task program is off, absent or too slow, when the task was changed elsewhere meanwhile, or when an `Undo` can no longer be done, the red line says why, in the words `pinax task` has. The tasks are then read again and the rows show what they say, whatever the failure was: a program stopped for its time may have finished the task. One finished elsewhere already leaves with no red line. A second click makes no second change.
- **AC145d** `test`: a request names one task by its permanent id and finishes it, or undoes that; it needs the token and the app's origin, and no request adds, changes or starts a task, or sends the tasks anywhere.
- **AC145e** `test`: keyboard alone, focus going to the next row when one leaves, to the one before it when it was the last, and to the list's heading when none is left; light and dark, no WCAG 2 A or AA violation.

A meeting's page has the same buttons when it can be held in the app, in a later story.

- **Design**: day-light-wide.png, day-dark-wide.png, day-step-done-light-wide.png, person-light-wide.png, approved 2026-12-24
- **Size**: S: one gesture over what `pinax task` does, in the two places that show tasks.
- **Risk**: medium: it changes the person's tasks, outside the store, on a request from a browser, each change one that is undone.
- **Status**: done
- **Depends on**: ST139, ST143
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_change.rs tests/tests/web_person.rs` passes, then `scripts/dev check`
- **Contexts**: Promises; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST146: What changed since you last looked

Agents write in the store while nobody looks, and writing nobody has seen is not trusted. The app keeps, for each page, the version last seen on this computer, lists the pages that differ from it, and marks on the page what is new. It replaces, on a page, `Mark as read` and the
words `Changed just now` and `Removed just now` of the glossary's Web entry; on Today and on a markdown file that is no page they stay.

What is new is what differs between two versions, the one seen and the one there now, however many commits lie between and whoever made them. No commit is walked for it.

- **AC146a** `test`: a page is seen when, after it was open, another screen is opened in the same window, Back included: the version last shown is then the one seen. A reload, another address typed, closing the window and a store locked or lost leave it unseen, and so does a screen that no longer follows the store. Opening it from anywhere counts. On the first run every page counts as seen as it is.
- **AC146b** `test`: these are news, in this order, with these words, the first three shown, then `and <n> more`: a page never seen, `A new page` and nothing else; `status`, `Now blocked`, by the words of ST143's and ST144's menu; `due`, `The date moved to 29 January`, `Due 29 January` when it had none, `The date was taken away`; `next`, `The next step changed`; `attention`, `Put in focus` or `Taken out of focus`; the text above
  the first section, `The introduction changed`; a section, in the page's order, `<section> was added`, `<section> changed` or `<section> was removed`; a line that `pinax log --for` gives for the page, `History has a new line: <the line>` or `History has <n> new lines`; any other field but those of AC146c, `<its name in Details> changed`.
- **AC146c** `test`: these are not: `updated`, `created`, `started`, `finished`, `verified`, whitespace, a generated region, a line of the log moved to its archive, and a link whose old target is no page any more while the new one is (a move). A link that names another page is news. A page moved keeps what was seen of it, paired as the activity clock pairs moves; one removed is not listed. Committing what was already read is no news. Example: an agent rewrites `Current state` and does not commit, the page is
  read and left; the agent rewrites it again: `Current state changed`, and what it said before is the first rewriting.
- **AC146d** `test`: the side bar has `What changed` under `Today`, with the number of pages that have news, and nothing beside it at none. Its screen has `Not seen yet`: each page's icon and title, its words, and when: `not committed yet`, those first, when any of its news is not, else the author date
  of the latest commit that changed the page's file or added one of its new lines of history, the latest first, as `today, 07:55`, `yesterday, 18:20` or a date. Example: a page last edited in October, with a line of history committed yesterday, reads `yesterday, 18:20`.
- **AC146e** `test`: a review's or an evidence page's row says `A review` or `Evidence`, `Your review` for one's own, and as words `A new page` or `It changed`, nothing more. A page that was one in either version, or that cannot be read, is told so, never by its title. On a person's row a line of the history is told without its words. No row, mark or count comes from a person's review or alert settings, nor
  from a line of the log that links to a review or an evidence page. Nobody can recognise a line that speaks of a review in plain words, so one on another page's row is shown as written.
- **AC146f** `test`: `Already seen`, folded, has the pages last worked on in the last fourteen days that have no news, by the activity clock, the latest first, each with its date; reviews and evidence are not in it. `Mark all as seen` makes the versions the list was drawn from the ones seen: what lands between the two stays new.
- **AC146g** `test`: an open page marks what is new in its text, its facts and its history against the version seen, and what changes while it is open: `Changed`, `Just added` or `Removed`, the new sentences on a coloured ground, `What it said before` opening in place; a line of the history says `New`. What the screen takes from other pages and from tasks is marked only when it changes while it is open. The marks stay until the page is left. A line in the accent's colour at the foot says
  `Changed since you last looked: <sections>`, `its details` standing for the facts, with `Show me`, which goes to the first, and a cross, which hides the line alone.
- **AC146h** `test`: a change made in the app, its entry in the log and its `Undo` are never news, for any page: the version seen is given the same change. Example: an agent rewrote `Risks`, and the date is moved from Today's menu: the page's row says `Risks changed` and nothing of the date. What an agent writes in a session beside the page is news.
- **AC146i** `test`: the versions seen are kept in the store's own repository, under a ref of Pinax's that is no branch, each through the filter a commit goes through, and refused as a commit is when it did not encrypt: no word of a page is anywhere else on the machine, readable while the store is locked, or in what `git push` sends. Two windows and two runs lose no page's version to each other, and an interruption leaves the old or the new. A
  version that can no longer be read makes its page news, its row and the line at the foot saying `It cannot be compared with what you saw`, with no mark in it; when none can be read, as after a changed key, or there is no record, it is the first run again. Where it cannot be kept (no repository, no space), `What changed` is not there and the rest works. Nothing but `pinax web` writes it.
- **AC146j** `test`: drawing any screen runs as many git processes with forty pages new as with none.
- **AC146k** `doc`: a decision record says which context owns the version seen, why it is kept in git and encrypted and not as dates or digests, what `git gc` and a changed key do to it, and why the app does not say who wrote a change; the declaration and the glossary (the ref, the words, the marks) follow.
- **AC146l** `test`: keyboard alone, light and dark, wide and at 760 px, no WCAG 2 A or AA violation.

Where the pictures and the guide differ, this holds: no row says who made a change (`By an agent session`), since no commit says it; a section is `changed`, not rewritten or added to by a count; a review's row says that it changed and not what; `Already seen` says when and not what; and the cross hides the line and marks nothing as read.

- **Design**: changed-light-wide.png, project-changed-light-wide.png, project-changed-dark-wide.png, project-changed-light-narrow.png, approved 2026-12-24
- **Size**: M: one fact, the version seen, with the list and the marks that read it; neither says anything without it.
- **Risk**: high: it gathers what is new from every page, the sensitive ones too, and keeps text of its own in the store's repository.
- **Status**: done
- **Depends on**: ST138, ST140, ST144
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_changed.rs tests/tests/asks_changed.rs tests/tests/web_live.rs tests/tests/web_page.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Activity; Capture; Commits; Meetings and reviews; Views; Web; git adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST147: A thought is captured anywhere, and the Inbox is emptied

`Capture` is a box away from every screen, and what was captured waits in the Inbox until it has a place. Two outcomes are built together, capturing from the app and emptying the Inbox: the first is one dialog over `pinax capture`, whose message leads to the second, and a build of its own would cost more than it. Every change here follows ST143: one commit of the change alone, refused or undone whole.

- **AC147a** `test`: the top bar has `Capture`, and `n` opens it, but while something is typed or a session has the keys. Its dialog asks `What is it?` and `About`, any page but a review or evidence, the open page filled in, else `Nothing in particular`. Ctrl+Enter or `Capture` writes what `pinax capture --about` writes and commits that file; the person is where they were, and the green line says `Captured`, with `Show the Inbox` and `Undo`.
  When it cannot be written the dialog stays with its words. `Find a page` offers to capture the words when it finds nothing.
- **AC147b** `test`: the side bar has `Inbox`, the last of the entries above the kinds, with how many wait, and nothing beside it at none. Its screen has each capture directly in `raw/inbox/`, the latest first: its text, line breaks kept, when it was captured, and the page it is about filled in. One about a review or an evidence page shows none, as if it were about nothing. One that is not a well-formed capture is there too, its text as it is. With none it
  says `Nothing is waiting`.
- **AC147c** `test`: `Add to its history` puts the entry `- <today> — [[<page>]]: <the text, its whitespace collapsed>`, with ` (<item>)` when the capture has one, into log.md, and removes the capture, in one commit. The page it goes to is picked there, any but a review or evidence, and the button waits for one.
- **AC147d** `test`: `Something else` has `Start a project from it` and `Take it off`. The first asks what it is called, the capture's first line filled in, what it is under (a goal, an initiative or an area, or nothing) and the first step, makes the page `pinax new project` makes of them, `active`, with the entry `- <today> — [[<page>]]: started from: <the text>`, and removes the capture, all in one commit, then opens the page; the second removes the capture.
  The page's title is what was typed. Its slug is that in lower case, accents dropped, every run of other characters one `-`, none at the ends, cut at the last whole word within 60 characters; with nothing left it is `project`; when `pinax new` would refuse it as taken, `-2`, `-3` and so on follow. Example: `Kaj für Østrand, zwei Wochen?` is `kaj-fur-ostrand-zwei-wochen`.
- **AC147e** `test`: `Undo` puts the capture back byte for byte, takes the entry out and removes the page it made, in one commit, and is refused, nothing written, when the entry or that page has changed since, or the page is linked to by now.
- **AC147f** `test`: a capture nobody committed is committed first, by itself, whatever is then done with it, so its words are in the history before the file goes; `Undo` puts it back committed.
- **AC147g** `test`: keyboard alone, focus going to the next note when one leaves; light and dark, wide and at 760 px, no WCAG 2 A or AA violation, the dialogs open included.

- **Design**: capture-light-wide.png, project-dialog-light-wide.png, inbox-light-wide.png, inbox-dark-wide.png, inbox-light-narrow.png, approved 2026-12-24
- **Size**: M: a declared bundle of the box and the Inbox, bound by the message, the page picker and the undo of a capture, which both use.
- **Risk**: high: it removes files the person wrote, writes the log and makes pages.
- **Status**: done
- **Depends on**: ST135, ST144
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_inbox.rs tests/tests/web_find.rs` passes, then `scripts/dev check`
- **Contexts**: Capture; Pages; Commits; git adapter; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST148: A meeting's page says what to talk about, and takes topics

A meeting's page is read before it, during it and after it, and says something else each time. Topics are added and ticked there, by what `pinax meet` says of them, and decisions added; notes and closing it come with ST149. It replaces what AC139a says of a person whose next meeting has a date and no page. Changes follow ST143.

- **AC148a** `test`: under the title the meeting's page says `To come`, `Today`, `Held`, or how late it is when its date passed and it was not held, then its date and how often it is. Beside the sheet, `Earlier meetings`: six, the latest first, each with its date and how many decisions and topics, then `Show <n> more`.
- **AC148b** `test`: before it, `To talk about` with the count of open topics, then `Between you`, then `What you decided`. On its day and after, until it is held, the band has the first decision of the last one held (`Decided last time, 10 December`), and `Notes` stands before `What you decided`. Once held, the band says when they meet next, and `What you decided`, `What you talked about`, `Notes` and `Between you` follow. A part with
  nothing is not there, but `What you decided`, which says `Nothing decided yet.` Any other section of the page comes last, as written.
- **AC148c** `test`: a carried topic says since when (`Carried over from 10 December`) and shows no id; a struck one is struck and last. `Between you` has the tasks `pinax meet` lists for the series, read now, as on a person's page, with ST145's buttons; what the page keeps of them between its marks is not shown.
- **AC148d** `test`: `Add a topic`, on a meeting not held yet, adds what `pinax meet --topic` adds on that date, as one commit; its refusals are said beside the box, the words kept. A regular meeting's page whose next one has a date and no page has a band, `You meet on 5 January`, with the same box, and the meeting's page is made with the topic, as `pinax meet` makes it. A person's page has that band too, for the first of their regular meetings to come, a page or not, named when it is a
  group's or there are two; the topic goes to that one.
- **AC148e** `test`: on the meeting's day and after, until it is held, a topic is a box to tick: it writes `[x]` or `[ ]` on that line and nothing else, as one commit; the line is found by its text, and one no longer there, or not committed yet, changes nothing and says so. Before the day a topic is no box.
- **AC148f** `test`: `Add a decision`, beside `What you decided` on any meeting, held or not, asks what was decided and why, and appends `- <what>`, or `- <what> — <why>`, to `## Decisions`, as one commit. Each change has its `Undo`; that of a topic that made the page removes the page when nothing else was written on it.
- **AC148g** `test`: nothing of reviews or evidence is on it. Marks of a change, Back, a session beside it and a locked store work as on other pages. Keyboard alone, light and dark, wide and at 760 px, no WCAG 2 A or AA violation.

- **Design**: meeting-ahead-light-wide.png, decision-dialog-light-wide.png, meeting-light-wide.png, meeting-dark-wide.png, meeting-light-narrow.png, meeting-held-light-wide.png, approved 2026-12-24
- **Size**: M: one page in its three states, with three changes of one line each: a topic added, one ticked, a decision added.
- **Risk**: high: it writes in pages about people, and shows them on a screen the person may see.
- **Status**: done
- **Depends on**: ST139, ST145
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_meeting.rs tests/tests/asks_meeting.rs tests/tests/web_person.rs` passes, then `scripts/dev check`
- **Contexts**: Meetings and reviews; Promises; Commits; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST149: A meeting is held in the app, and the next one is ready

Notes are written while talking, where an agent cannot type for the person, and closing the meeting takes what is left to the next one. Two outcomes are built together, writing the notes and closing: closing must save what is in the box, in the same commit. Changes follow ST143.

- **AC149a** `test`: on the meeting's day and after, until it is held, `Notes` is a box with what the page holds under `## Notes`, as markdown. It is saved, as one commit, when the box is left, and by Ctrl+Enter; the page says `Saved` beside it. Nothing typed is lost but by a lock: when it cannot be saved the words stay in the box and the red line says why, and the browser asks before the window closes on words not saved. A store locked meanwhile takes the box off the screen, as it takes everything, and what was not saved with it.
- **AC149b** `test`: when what is under `## Notes` changed since the box was opened, saving writes nothing and says so: what is there now is shown above the box, the person's words stay in it, and saving again writes them in its place. A line that would end the section (a heading of the first or second level) is refused, naming it.
- **AC149c** `test`: `Close the meeting`, the one main button, opens a dialog that says how many of the topics were talked about, which ones come along, and when they meet again. With a later meeting planned already, that is its date, and closing puts the open topics on its page. With none, it is the first date the series' cadence gives after today, which can be changed to any day after today, or taken away. Closing saves the notes, makes the page what `pinax done` makes it and the next meeting's page what `pinax meet` makes it on that date, the open topics carried, all in one commit. With no date no page is
  made, and the dialog says so before. Example: a weekly meeting of 1 December closed on 24 December offers 29 December.
- **AC149d** `test`: the page then reads as held, and the next one's opens from its band. `Undo` of closing opens the meeting again and removes the next page, or what closing put in it, in one commit, refused with nothing written when either was changed since; the notes stay.
- **AC149e** `test`: a person's page, Today and the meetings' list follow at once. Keyboard alone, light and dark, wide and at 760 px, no WCAG 2 A or AA violation, the dialogs open included.

- **Design**: meeting-light-wide.png, close-dialog-light-wide.png, meeting-dark-wide.png, meeting-light-narrow.png, meeting-held-light-wide.png, approved 2026-12-24
- **Size**: M: a declared bundle of the notes and the closing, bound by the one commit that saves both.
- **Risk**: high: it replaces text the person wrote and commits two pages at once.
- **Status**: done
- **Depends on**: ST148, ST159
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_meeting.rs` passes, then `scripts/dev check`
- **Contexts**: Meetings and reviews; Pages; Commits; Views; Web; Command line (composition root)
- **Commands**: `pinax web`

### ST162: The store works as it does, and git only stores it

An unlocked store holds its pages as plain text, and git holds every version that was committed. Pinax asks git for what the folder says, keeps an encrypted copy of every page as it was last seen, and has git start Pinax three times to check a commit it has just made. One change in the app started 284 programs on 2026-12-25, and a session's first look at the store's health is taken twice. Now Pinax reads the pages from their files, git compares and stores, and each check is made once.

What a person does and reads stays as it is, but faster, except for what is given up on purpose (decided 2026-12-25): a commit made by hand, the check of the encryption at each commit, the way through a page changed on two machines, and a few marks of `What changed` (AC162d). Every other black-box test there is passes as it is written; the pull request lists those that change, each with its criterion.

- **AC162a** `test`: programs started, git's and git-crypt's own included: a change made in the app, at most 40, where it was 284; `pinax commit` of one page, at most 30; a page opened after something changed, at most 6, and a list, at most 4; either opened again with nothing changed, none. As many in a store of 200 pages as in one of 10. The counts are with one page changed: each other page that has news adds at most 4, once while the app runs, for the older version it is compared with, and no git process of its own.
- **AC162b** `test`: a page written, renamed or removed by another program, or a store locked by another command, shows in the next answer; once it is locked nothing of it is kept or shown.
- **AC162c** `test`: listing the store's files starts no program, in the app and in every command that reads pages. What git ignores there is not listed: by the store's own rules, its repository's `info/exclude` and the person's global ones. A page git tracks though a rule names it is no longer listed.
- **AC162d** `test`: what is noted of a page last seen is the version git had of it, a digest of its text and how many lines of the log named it, in one small file of the repository's own folder that holds no word of a page. A page read and left, or marked as seen, is no news until its text changes again, whether what was read was committed or not, and whatever locks, unlocks or writes its file anew with the same text; nor is a line of the log it was seen with. When its text changes again, all that differs from the version noted is news, what was read before it was committed too. A page moved with no other edit keeps what was seen of it; moved and edited in one commit, it reads as a new page. A change made in the app to a page with no news is no news, its entry in the log included; on a page that had news it shows beside the rest until the page is left.
- **AC162e** `test`: a commit is checked once, by Pinax, on the text of its pages, with the refusals and words of today but those of the encryption. A `git commit` made by hand is refused in words that name `pinax commit`, with no `pinax` started. A plain `git revert` is refused at the push by its message, as today, and a `git cherry-pick` by the manual alone. No hook runs after a commit: Pinax itself sends it, brings in a remote that moved, and warms the activity cache by `hooks.warm`, with the words of today. A commit of Pinax's starts no other `pinax` but the push's one look (AC162f) and, where `hooks.warm` is `detach`, the warming nobody waits for, which AC162a does not count.
- **AC162f** `test`: whether what is stored is encrypted is looked at once, before a push, whoever pushes: a page in the clear among what would be sent stops it, says which and in which commit, and how to take that commit back and make it again, and nothing is sent. No commit looks at it, nor at what sets the encryption up, and nothing else tells of the latter at a commit; `pinax encrypt --status` and `--deep` say what they say today. Given up: with the encryption broken, a page is stored readable on this computer until a push is tried.
- **AC162g** `test`: another session's edits, staged or not, stay out of a commit and as they were. When git's lock is taken the change is refused, in words that say to try again, and nothing is written.
- **AC162h** `test`: the manual and the skill have an agent make every commit with `pinax commit` and leave the rest to git, `git revert --no-commit` before a `pinax commit` to undo one included. The steps for a page changed on two machines are gone, since each store is written on one: the agent takes the rebase back with `git rebase --abort`, says which pages, and leaves it to a person, and what Pinax says when it could not send says the same.
- **AC162i** `test`: the hook that opens an agent session runs `pinax health` once and says what it says today.
- **AC162j** `doc`: one decision record says what git is asked for and when, what is noted of a page seen, what is checked when, and what is given up, with the programs a change, a page opened, a list opened, `pinax commit`, `pinax q`, `pinax day` and a session's start each start, before and after, and the lines and tests that went. It replaces D-061 and amends D-006, D-014, D-042 and D-055. The glossary and the declaration follow.

- **Design**: none: no screen looks different; which pages `What changed` lists changes by AC162d alone
- **Size**: M: one rule, that git only stores, in the places that ask it more. They are the same code: apart, each part would be built on what the next one takes away, and pay a build's fixed cost for it. Gate, Encryption and Commits lose checks made twice and gain none, the tests there are say what must hold, and most of the change is deletion. The session's hook is one line of the same waste, not worth a build of its own.
- **Risk**: high: it is the gate of every commit, the one look left before a page is sent, and what is kept in memory of an encrypted store.
- **Status**: done
- **Depends on**: ST148
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_changed.rs tests/tests/asks_changed.rs tests/tests/web_change.rs tests/tests/web_live.rs tests/tests/web_page.rs tests/tests/asks_page.rs tests/tests/web_lists.rs tests/tests/encrypt_status.rs tests/tests/commit.rs tests/tests/check_staged.rs tests/tests/encryption_rules.rs tests/tests/push_rules.rs tests/tests/hooks.rs tests/tests/hook_post_commit.rs tests/tests/session_hooks.rs tests/tests/sync.rs tests/tests/health.rs tests/tests/query.rs tests/tests/day.rs tests/tests/unlock.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/procedures.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Pages; Gate; Encryption; Commits; Activity; Attention (day, health, review); Store lifecycle (manual and versions); Views; Web; Web app (the browser's side); git adapter; File system adapter; Build and verification; Command line (composition root)
- **Commands**: `pinax web`, `pinax commit`, `pinax check`, `pinax hooks`, `pinax hook`, `pinax health`, `pinax q`, `pinax day`

### ST161: A change is drawn once, and a click asks for its page first

After one change made in the app, recorded on 2026-12-25 before ST162, the window drew the change, then heard of it as if another had made it, and asked for the page four times and for the side bar twice, on 7 of 7 changes. Each burst of writes while it saved also set off one more reading of the whole store. A click on another page waited for the page left to be
recorded as seen and for the side bar. Each is now asked for once, and the page clicked first.

- **AC161a** `test`: after one change made in the app, its window sends one request for the page and one for the side bar, and no more until the store changes again. The same holds for `Undo`, a finished step, a promise settled, a capture and a topic added.
- **AC161b** `test`: what another program writes while the app saves, in the page changed or in another, is still shown and marked as news, in that window and in every other one open.
- **AC161c** `test`: however many files are written while the store is being read, one more reading follows, not one for each. What is written during that last one is told as well.
- **AC161d** `test`: a click on a link asks for that page before anything else it sends. The page left is still recorded as seen, and the side bar and the list of what changed say so without another click.
- **AC161e** `doc`: the pull request gives, before and after, the requests a window sends and the readings of the store for one change and for one click, and how long the page clicked takes to show.

- **Design**: none: what each screen shows stays as it is
- **Size**: M: a window's own change heard as another's, and the readings queued behind it, are one path from the write to the screen; mending one end leaves the other asking.
- **Risk**: medium: a change wrongly taken for the window's own would leave another's edit unseen.
- **Status**: done
- **Depends on**: ST162
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_live.rs tests/tests/web_change.rs tests/tests/web_changed.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web app (the browser's side); Web server adapter; Command line (composition root)
- **Commands**: `pinax web`

### ST180: The screens say each thing once, and in words

Small faults of the screens, seen by the design reviewers of four stories, each already there before the change they read. The approved pictures have none of them: the app is brought to its pictures.

- **AC180a** `test`: in `Find a page`, in the box that picks a page, on the button that names the page picked and in the Inbox, a meeting of a series is told with its date in words in place of the ` — <date>` its title ends in: `Harbour weekly, 9 December`, with the year when it is not this one. The line under it stays the title of the page above it, left out when the meeting's title already says it. Words typed still find it by the date in its title or file name.
- **AC180b** `test`: `Details` leaves out `Updated`, since the line under the title says when the page was worked on or changed; `Created`, where there is a `Started`; and `Owner` when it is `me`. Every other field stays as today. With none left there is no `Details`. A change of a field left out is no news of the page's details.
- **AC180c** `test`: `Mentioned in` leaves out each page that `The work under it`, or an area's lists of its work, shows on the same page.
- **AC180d** `test`: a page with nothing in its sheet but its band has the band alone, with no empty strip under it.
- **AC180e** `test`: the name offered for a new project does not end in a colon, a comma, a semicolon or a dash, nor in the space before it. The person's own typing is left as it is.
- **AC180f** `test`: at 760 px the grey shape shown while a page loads has its icon, title and sheet where the page then has them, as at 1440 px.
- **AC180g** `doc`: the glossary says each of these where it describes the screen.

- **Design**: project-light-wide.png, project-light-narrow.png, goal-light-wide.png, find-light-wide.png, loading-light-wide.png, approved 2026-12-24
- **Size**: S
- **Risk**: low: what is shown changes, and nothing is written.
- **Status**: done
- **Depends on**: ST144
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_page.rs tests/tests/asks_find.rs tests/tests/web_walk_inbox.rs tests/tests/web_live.rs tests/tests/asks_changed.rs` passes, then `scripts/dev check`
- **Contexts**: Capture; Views; Web; Web app (the browser's side)
- **Commands**: `pinax web`

### ST183: A session starts from the day too, opens in herdr's space Brain, moves to another page and can be ended

A session can be started only from a page, so what is asked of the whole store, what to do first or where a thing is filed, has no place to start. And a session started in the app is not in herdr's window: herdr shows only what is in one of its spaces, and the space is named by hand in each machine's `local.toml`. And a session can only be hidden: one whose program was exited stays in the menu as `Ended` for good. Nor can it be told that the person has gone on to another page: `this page` stays the one it was started from, which its bar does not say while that page is the one open. All of it was asked for on 2026-12-26, and Pinax makes the space itself.

The pictures it names were approved before these were asked for, and hold none of this. From them come the day, the title with its button at the right (project), and the session's bar (session). What is new is not drawn: the day's button is the one a page's title has, in the same place at both widths; `End the session` is a plain button of the bar, left of its cross; and `Not in herdr's window` is a line of quiet text at the session's foot, beside the terminal's line. The line that says what a session works on stands under the program's name and state, cut with an ellipsis where the pane is narrow, and `Work on this page` is a plain button at that line's end, under it where both do not fit. The question before a session is ended is the app's own dialog, as `Give it a date` is; what hc answers when it cannot stop one is red text under the bar; and the cross of one that ended looks as today, its name alone being another.

- **AC183a** `test`: the day has `Start a session` at the right of its title. It starts `web.agent` in the store's folder as a page's does, with `PINAX_DIR` and an empty `PINAX_PAGE`, and the labels of any session but `pinax.page`. It opens at the right of the day, and `pinax where --hook` in it names no page.
- **AC183b** `test`: such a session is `Your day` in the menu of sessions where one of a page has the page's title: it is any session of the store with no `pinax.page`, so a later run of `pinax web` knows it too. While one has not ended the day has `Show the session` in its button's place, with the menu beside it, as a page has. Without hc the day has the note a page has.
- **AC183c** `test`: with herdr's window open, a session started in the app, from the day or a page, is in the space named `Brain`. When there is none, Pinax asks herdr to make it, in the store's folder, and what the window shows does not change. The next session goes to the same space, also after `pinax web` was started again, and no second one is made. Example: two sessions started one after the other are both in the one `Brain`.
- **AC183d** `test`: a space named in `web.labels` (`herdr.space=<id>`) is used as it is, and Pinax then asks herdr nothing.
- **AC183e** `test`: a session starts whatever herdr answers. With no herdr on the machine it has no space and nothing is said. With herdr's window closed it has no space, and its foot says `Not in herdr's window: it was closed when this session started.`; with an answer that is no list of spaces, or no space made, `Not in herdr's window: herdr did not make its space.` A later run of `pinax web` says neither.
- **AC183j** `test`: herdr's program is found as every program Pinax runs is: its variable, `PINAX_HERDR`, then the PATH, and never one the build baked in, as hc is not.
- **AC183f** `test`: a session whose program ended well (exit 0) leaves the menu and its page's buttons at once, and hc no longer holds it; when it is the one open, its last screen stays until it is hidden or another is opened. One that ended well while no `pinax web` ran is taken away when the next one starts, and is not listed: AC123c's `has ended`, and the step of its test that expects such a one, now hold for one that ended badly. One that ended badly, or was lost, stays as `Ended`, and its cross, `Close the session`, takes it away.
- **AC183g** `test`: the bar of an open session that has not ended has `End the session` beside its cross. It asks first: `End this session?`, `<program> stops, and what it was doing is left as it is. What it wrote in the store stays.`, with `End the session` and `Keep it running`, the second taking the focus. Once agreed the program is stopped, however it ends, and the session is gone as in AC183f. When hc cannot stop it the session stays, and under the bar is `The session was not ended: hc `, then one of the four reasons the glossary gives for hc.
- **AC183h** `test`: only a session of this store is ended, told or taken away: any other hc terminal is answered 404, and stays.
- **AC183k** `test`: the bar of an open session always says what `this page` is to it: `Working on <the page's title>`, a link to the page, also while that page is the one beside it; `Working on your day`; and for a page that is gone or cannot be read, `Working on a page that cannot be read`, with no link.
- **AC183l** `test`: beside a page that is not the session's, the bar of one that has not ended has `Work on this page`; beside the day, a list or a finished review it has none. It sends the program one message, `I am now on <the page's store path>: "this page" means that one from here on.`, by hc, which waits for what the person has half typed. Once it is sent the session is that page's, in the bar, the menu and the page's own buttons, and to a later run. When hc does not send it, as while the program asks something, the session stays the page's it was, and under the bar is `The session was not told: hc `, then hc's reason as in AC183g, and for a program that asks something the whole line is `The session was not told: it is waiting for your answer. Answer it first.` Nothing else is ever typed into a session. Example: started from a project, moved to a person's page: that page has `Show the session` once it is hidden, and the project `Start a session`.
- **AC183m** `test`: `pinax where --hook` in a session of the app, which runs again when the agent's context is cleared or taken up again, names the page the session is on then, in the words it has today, and none for one on the day. It asks hc only where `PINAX_PAGE` is set, empty or not, and says what `PINAX_PAGE` holds when hc does not answer. Example: started from a project, moved to a person's page, then cleared: it names the person's page.
- **AC183i** `doc`: a decision record says why Pinax speaks to herdr's own program beside hc, and only to find or make this space, and amends D-043's point 7, which says it knows hc alone, and D-057's points 1 and 8, by which a session keeps its first page and names it only beside another; the declaration names that program among what is used, and the glossary, the guide and the flows say what the day and the session have, how one moves and how one ends.

- **Design**: day-light-wide.png, day-dark-wide.png, day-light-narrow.png, project-light-wide.png, session-light-wide.png, session-dark-wide.png, session-light-narrow.png, approved 2026-12-24
- **Size**: M: one part of the app, the sessions, in small changes that would each touch the same files.
- **Risk**: medium: it runs a second outside program, which changes the person's window, it stops a program, and it types one message into another: a fault in the first must not keep a session from starting, nor one in the others reach a terminal that is not the store's.
- **Status**: done
- **Depends on**: ST141
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session.rs tests/tests/web_day.rs tests/tests/where.rs tests/tests/session_hooks.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Workspaces; Web; Web app (the browser's side); Web server adapter; hc adapter; Command line (composition root)
- **Commands**: `pinax web`, `pinax where`

### ST184: Tasks have a list and a screen of their own, and are added, dated, worked on and finished there

A task in the app is a line with a tick: it cannot be opened, so its notes are not seen, it takes no date, and no session can be started to work on it. One with no date and no person is on no screen a menu leads to, and a project does not say which tasks are its own. A list, a screen, a new task and a session on one were asked for on 2026-12-26. Many tasks are with nobody and belong to a project, a goal or an area, or to nothing: the screens are drawn for those as for promises.

Agents are told today that a task's notes are printed by `pinax task show` alone. From this story on its screen shows them too, and nothing else does: the manual and the skill say so, and that a judgment of a person belongs in evidence and the name of a review or evidence page nowhere in a task, neither in its text nor in its notes.

What is not drawn: a finished task's screen is that of an open one with `Done <date>` in grey where how long it is open stands, and one plain button; `Put it under a page` is a small dialog, as `Give it a date` is, with the one menu `Under` that the new task's has; and a session's bar on a task is that of one on a page.

The side bar gets one thing more while `Tasks` is added to it, asked for the same day: a long title there is cut, and nothing shows the rest (AC184q). The tooltip is Primer's own, as it looks on the buttons with an icon alone.

Two fixes ride with it, each in a commit of its own, since the story draws both places again: AC184l (`Fixes-story: ST137`), a group of the day that holds a button and no row, and AC184m (`Fixes-story: ST145`), a program's raw error as the message of a task that could not be finished.

- **AC184a** `test`: the side bar has `Tasks` after `Projects` (`/lists/tasks`), with how many are open. The list has the open tasks in groups, one with none left out, each task once, in the first that takes it: `Late` (its date has passed, or it is owed for longer than the day allows: by date, then those with none that are owed, the oldest first), `With a date` (by date), `You owe`, `You wait for`, `Everything else` (each the oldest first). One tagged as both owed and waiting is owed, here and on its screen; one with a person and neither tag is under `Everything else`. A row has the task's text, whom it is to, from or, with neither tag, `With <name>`, and the page it is for or came from, then its date, or how long it is owed, waited for or open, and the button a task has on the day. Example: a task with no person, no date and no page is under `Everything else`, saying `Open for 6 days`.
- **AC184b** `test`: the list narrows by the words typed, and has a switch beside the box, `Open` and `Finished`, each with its whole count (tasks-finished). It is the one list with such a switch: a finished page is still found by its title, a finished task is not. Finished tasks stand under the month they were finished in, `December 2026`, the latest first in and among them, twenty in a month, then `Show <n> more`; each has the day it was finished and no button. With no task it says `No tasks here yet`, and when the tasks are off or cannot be read, why, in the words the day has.
- **AC184c** `test`: a task opens on a screen of its own (`/tasks/<its permanent id>`) from every row that shows one: the list, the day, a person's and a meeting's `Between you`, and a page's `Tasks`. The page it came from is a link there. An id no task has is `There is no page here`.
- **AC184d** `test`: the task's screen has its text as the title; above it the page it is for and those above that one, else the person; under it `You owe it to <name>` or `You wait for it from <name>` with how long, red and `too long` when it is, or `With <name>` and `Open for <n> days` when it is neither, or that alone with nobody; its date; then `Notes`, as a page's text is shown, or `Nothing is noted yet.`; and beside them when it was added, the page it is for, the meeting or page it came from, and the other open tasks with that person, or for that page when it is with nobody, the oldest first. A finished one says `Done <date>` and has `Open it again` alone, which does what `pinax task reopen` does. The screen follows a change made elsewhere, as a page does.
- **AC184e** `test`: the main button is `Sent`, `Got it` or `Done`, as ST145 names them, and finishes the task as there, its `Undo` too. The screen stays, and shows the task finished.
- **AC184f** `test`: its date, or `Give it a date`, opens the box a project's date has, and changes the task alone. A task with neither a person nor a page has `Put it under a page`, which offers the open projects, initiatives, goals and areas. Each is what `pinax task set` does, one commit on the tasks' branch, with a green line and `Undo`, refused when the task was changed since.
- **AC184g** `test`: `New task`, at the right of the list's title, asks `What is to be done?`, `Under` (`Nothing`, or a page as in AC184f) and `Due`; `Add` is faded while the first is empty. It adds what `pinax task add` adds, by its rules. The green line, `Task added: <text>`, opens the task, and its `Undo` takes the task away, refused when it was changed since. What stops it is said in the box, which keeps its words.
- **AC184h** `test`: an open project, initiative, goal or area shows `Tasks`, with their count, after the work under it: the open tasks tied to that page, not to those under it, the oldest first, each a row as on the list without the page's name, and an entry in the bar of its sections. With none there is no such part.
- **AC184i** `test`: a task's screen has `Start a session`. The session works on the task: it has the task's whole permanent id in the variable `PINAX_TASK` and in the label `pinax.task`, `task:` before it in neither, with an empty `PINAX_PAGE`, and `pinax where --hook` in it names the task by id and text and says `pinax task show <id>` reads it whole, `<id>` here and in the message being `task:` and the first eight, as every command prints it (`task:1b4e28ba`). The menu of sessions and the bar name it by its text, `Working on <text>` leading to its screen. hc is told the id alone, never a word of the task. `Show the session`, and `Work on this page` of a session moved to a task, do as on a page: the message is `I am now on <id>: "this task" means that one from here on. pinax task show <id> reads it.`, and one moved from a task to a page is that page's alone. A session whose task is finished goes on.
- **AC184j** `test`: a review or evidence page a task is tied to or came from is never named on these screens, nor offered under `Under`, as the day does not name it: such a task's row and screen have no page, and it is not among the other open tasks of a person, as `Between you` leaves it out. A link to such a page in a task's notes reads `a private page` and opens nothing.
- **AC184k** `test`: a request that changes a task names it by its permanent id, needs the token and the app's origin, and changes nothing but what is said here; the text and the notes are read alone.
- **AC184l** `test`: a group of the day never holds only `Show <n> more`: with no pick in it, its first item is shown.
- **AC184m** `test`: when a change of a task cannot be saved, the red line says `Your tasks could not be saved.` and what to do, and what git or the program it ran said stands under it as the detail, no longer as the message.
- **AC184q** `test`: a title of `Your work` in the side bar that is cut short is shown whole in the design system's tooltip, while the pointer is on its row or the keyboard's focus is; one that fits has none. A screen reader hears the title once.
- **AC184o** `test`: all of it is done with the keyboard alone: in a list the focus goes on as ST145 says when a row leaves, and from a dialog back to what opened it. The list, the screen, the dialogs and a page's part have no WCAG 2 A or AA violation, light at 1440 px and dark at 760, and nothing scrolls sideways.
- **AC184p** `doc`: a decision record says that the app adds and changes tasks, which D-055's point 11 rules out, and that a session is on a page, a task or the day, which amends D-057 and D-071's points 6 and 7, with what of the map changes for it.
- **AC184n** `doc`: the manual and the skill say where a task's notes are shown; the glossary, the guide and the flows say what the list, the screen, the part of a page and a session on a task have, and the glossary names `PINAX_TASK`, `pinax.task` and the two addresses.

Changing a task's text, its notes or whom it is with is left to an agent or `pinax task set`.

- **Design**: tasks-light-wide.png, tasks-finished-light-wide.png, tasks-dark-wide.png, tasks-light-narrow.png, task-light-wide.png, task-dark-wide.png, task-light-narrow.png, task-for-light-wide.png, task-page-light-wide.png, task-page-dark-wide.png, task-page-light-narrow.png, task-plain-light-wide.png, goal-tasks-light-wide.png, new-task-dialog-light-wide.png, approved 2026-12-26
- **Size**: M: one part of the app, the tasks, read by one new view that its list, its screen and a page share, with changes `pinax task` makes already but one, taking a task away again. A session on a task stays in, though it could be used apart: it is what the screen was asked for, its button is on that screen, and it is ST183's session with another name for what it works on.
- **Risk**: high: it shows notes that may speak of a person, where agents were told no screen would; it changes the person's tasks on a request from a browser, each change one that is undone, and a task's words must reach neither hc nor a commit's message.
- **Status**: done
- **Depends on**: ST183, ST182
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_tasks.rs tests/tests/asks_tasks.rs tests/tests/web_lists.rs tests/tests/asks_day.rs tests/tests/web_change.rs tests/tests/web_person.rs tests/tests/web_meeting.rs tests/tests/web_page.rs tests/tests/web_session.rs tests/tests/where.rs tests/tests/session_hooks.rs tests/tests/skill.rs tests/tests/manual.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Tasks; Store lifecycle (manual and versions); Workspaces; Views; Web; Web app (the browser's side); Web server adapter; hc adapter; Command line (composition root)
- **Commands**: `pinax web`, `pinax where`

### ST189: The web app's code is in a folder for each thing a person does

A story that gives the app something new adds a folder and changes little else, so it is built faster and beside another.

The app's files are grouped by what they are, not by what they are for. One holds every kind of change, with the state of every box; one opens every kind of screen; one lists every request; and the app's root knows each screen's
kind. Between 2026-12-20 and 2026-12-26 sixteen landed stories changed the one that opens a screen and sixteen the one with the requests. ST184 had changed 18 files of the app that were there before it. Reorganising it before the next feature was asked for on 2026-12-26.

Nothing a person sees or does changes, and no request, answer or address. It has no Refactor field, since the tests of the pictures read the folder the screens are in and change with it. The design system's one place, and the one place each for the network, the storage, the clock and the page's address, stay.

- **AC189a** `doc`: each thing a person does has a folder with its screens, its boxes, its changes and what it asks of the server, as the decision record lists them, and what several use is in one shared place. AGENTS.md says where a new one goes. No file holds every feature's part of one thing any more; the general reviewer judges it against the diff, since no check can.
- **AC189b** `test`: `scripts/dev check` fails, naming the files, when a feature uses one its row does not let it, or reaches into another's files past what it offers, when the shared place uses a feature, and when files import each other in a circle outside the drawing of a page's text. A tree with one break of each kind is refused for each, and the app's own passes.
- **AC189c** `test`: every test of the web app passes as it is, but those of the pictures: they and `scripts/dev draw` find the screens in the features' folders, each still drawn in every state it declares, and a screen that declares none still fails, named.
- **AC189d** `check`: one file alone reaches the page's address and its history, as one does the network, the storage and the clock; a second fails the lint, named.
- **AC189e** `doc`: the declaration follows the files: its published rows, and the file it names for the page's address.

- **Design**: none: files move, and no screen changes
- **Size**: M: one change of one context, wide but of one kind. Splitting it by feature would leave two layouts side by side, and the rule could not hold until the last.
- **Risk**: medium: it moves what saves and undoes a person's changes and what keeps unsaved notes, where a slip loses one, and it adds a rule to the checks. The tests of all of it are there.
- **Status**: done
- **Depends on**: ST184
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web.rs tests/tests/web_change.rs tests/tests/web_changed.rs tests/tests/web_day.rs tests/tests/web_design.rs tests/tests/design_checks.rs tests/tests/web_find.rs tests/tests/web_lists.rs tests/tests/web_live.rs tests/tests/web_meeting.rs tests/tests/web_page.rs tests/tests/web_person.rs tests/tests/pictures.rs tests/tests/web_reviews.rs tests/tests/web_session.rs tests/tests/web_tasks.rs tests/tests/web_walk_inbox.rs` passes, then `scripts/dev check`
- **Contexts**: Web app (the browser's side); Build and verification

### ST190: What is private is hidden with one key, while a screen is shared

A person shares their screen, or sits beside someone, and nothing about people is on it, with nothing on it that says so but a small icon.

What is private is what speaks of people, or may: the pages of people, of regular meetings and their meetings, of reviews and evidence, any page kept under one of these, `log.md` and what is told from it, everything in `raw/`, any file that is no page, every task, the Inbox and sessions. It was asked for on 2026-12-26 for one's own 1:1s too:
a meeting can be shown alone, to who it is with. It is a guard against a glance, not against someone at the keyboard.

What is private is left out by Pinax before it answers, never hidden by the page: the browser holds none of it, but the notes the person is writing and has not kept yet, which are nowhere else and are not drawn. Every kind of page, and every part of the app, has to say whether it may be shown.

- **AC190a** `test`: an icon at the top right, an eye, opens a menu with `Hide what is private`; Ctrl+Shift+H does the same from anywhere, and does it back. While it is on, the eye is crossed out, for a screen reader `Privacy, on`, and its menu has `Show everything`. Nothing else says that it is on: no colour, no bar and no words.
- **AC190b** `test`: while it is on, no answer Pinax gives the browser holds a private page's title, text or path, a task, a capture or a session: not on the day, in the side bar, a list, a page, what changed, Find a page, the line at the foot of the window or an update that comes by itself. Counts count what is shown. A group, a section or an entry of the menu with nothing left is not there. A page that is shown has no `History`, and what changed on it quotes no line of the log. An open session is hidden, as its cross hides it, and goes on; none is started or shown until it is turned off, and the buttons for it are not there.
- **AC190c** `test`: a link to a private page reads as plain text, `someone` for a person and `a private page` for any other. The title of a person's page, and its first word alone, read `someone` wherever they stand as whole words written with the same capitals, in a title, a next step or a text: `Next: ask Noor to read the draft` is `Next: ask someone to read the draft`, and `Noor will read it.` is `Someone will read it.`, since it begins the sentence. A first name that is a word too, as Will, hides that word where it has a capital: too much is hidden rather than too little. A person with no page is not known, and stays.
- **AC190d** `test`: turned on over a private page, the app goes to the day, and the page's address leaves the address bar. A private page opened by its address says `There is no page here` and `It may have been renamed or removed.`, and so does a page that is really missing while it is on, so that the two cannot be told apart: neither says the path. On a meeting's page the eye's menu has `Show only this page` when nothing is hidden, and `Show this page` when it is; on any other private page it has neither.
- **AC190e** `test`: a meeting shown so is alone: no side bar, no search, no `Capture`, nothing above it, and no link to another private page. It has its own topics and decisions, and nothing of an earlier meeting or the next. It has no `Close the meeting`, which reads the one and writes the other. The people it is with are named, there alone, and anyone else is `someone`: `1:1 with Ines Carvalho` keeps its title, and a topic about Noor does not name Noor. `Between you` and `Notes` have a button, `Show`, and what they hold is asked for only when it is pressed. The browser's tab says `Pinax`. It is alone in the window it was asked in: another window is told nothing of it. Going to any other page ends it, and so does a reload, which says `There is no page here`; the rest stays hidden.
- **AC190f** `test`: the hiding holds for every window of the app at once, and after a reload, until it is turned off or `pinax web` ends. When it is turned on, each open window shows no private word from then on, with no reload, and going back in the browser brings none.
- **AC190g** `test`: a change asked for of a private page, a task or a capture while it is hidden is refused as one of a page that is not there. `Capture` still keeps what is typed, and answers `Captured` alone, with no `Undo` and no way to the Inbox. Unsaved notes are kept, and are there when it is turned off.
- **AC190k** `test`: words in which a name reads `someone` are read only until it is turned off: a next step has no `Step done` and no box, a topic no tick, and `Notes` are text and no box. A change of them asked for all the same is refused with `This cannot be changed now.`, which names no one, and the file is as it was. So `someone` is never written into the store. `Between you`, once shown, is read only too. The rest of a page that is shown is changed as ever.
- **AC190h** `test`: all of it is done with the keyboard alone, the menu and the page shown alone have no WCAG 2 A or AA violation in the two shapes, and nothing scrolls sideways.
- **AC190i** `check`: a kind of page that does not say whether it may be shown does not compile, and an answer Pinax gives the browser that does not say it does not either.
- **AC190j** `doc`: a decision record says what is private and where it is left out. The glossary, the guide and the manual say what the mode hides and what it cannot: a name of someone with no page, a last name alone, what a person wrote about someone without naming them, a name in the path of a page that is shown, the browser's own history and suggestions, which hold the titles of pages opened before, and the address bar, which holds the path of a private page the person opens while it is on.

- **Design**: share-day-light-wide.png, share-day-dark-wide.png, share-day-light-narrow.png, share-menu-light-wide.png, share-on-light-wide.png, share-meeting-light-wide.png, share-meeting-dark-wide.png, share-meeting-light-narrow.png, share-hidden-light-wide.png, approved 2026-12-26
- **Size**: M: one behaviour, what is left out, asked of every answer the app has. Showing a meeting alone stays in: it is the same rule with one page let through, and without it a 1:1 cannot be shared.
- **Risk**: high: a miss shows a note about a person to that person or to others, while the screen says nothing is amiss.
- **Status**: done
- **Depends on**: ST189
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_privacy.rs tests/tests/asks_privacy.rs tests/tests/web_day.rs tests/tests/web_lists.rs tests/tests/web_page.rs tests/tests/web_changed.rs tests/tests/web_find.rs tests/tests/web_live.rs tests/tests/web_session.rs tests/tests/web_tasks.rs tests/tests/web_meeting.rs tests/tests/manual.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Views; Web; Web app (the browser's side); Command line (composition root)
- **Commands**: `pinax web`

### ST197: Small faults of the web app, and a promise can be written down in a new store

Five things a person meets are put right, and a test that fails now and then stops doing so. The test's cause, found on 2026-12-26: Find a page counted itself answered before the row it had chosen was drawn, so an Enter pressed between the two was dropped. CI's failure shows it, the box open with its answer and no page opened. ST189 had put it right minutes after that run (4c59fc35), drawing the two at once, so nothing of the app changes for it here: a new test has Enter come as the answer does, which fails with ST189's change undone and passes with it. The other failure, in a build of ST184 before that change, kept no message, so that its cause was the same is inferred. The walk is as it was, and 50 runs of it one after another passed.

- **AC197a** `test`: a page's section links that fit in their bar all stand in it, with no `More`, also after the window went from 1440 to 760 px wide. Where they do not fit, the rest are in `More`, as today.
- **AC197b** `test`: under `Details`, a goal's `horizon` reads `Time frame`, and a page's `verified` reads `Last checked`: `Time frame  Year`, `Last checked  1 December`. The fields, the commands and what the commands print keep their names.
- **AC197c** `test`: in a store whose `pinax.toml` names no tag for them, `pinax task add "send the draft" --owed --with <person>` works and puts `owed`, and `--waiting` puts `waiting`: `tasks.owed_tag` and `tasks.waiting_tag` have these values unless the store sets others. An empty value still turns one off.
- **AC197f** `test`: what reads the two tags does so in such a store as in one that sets them. `pinax meet` writes `I owe:` and `They owe:` into the meeting's page, `pinax task list --owed` answers, a person's page has its two sides, and `pinax health` says when the tasks cannot be read. With both set empty each says what it says today with no tag.
- **AC197d** `test`: with a session open beside a page, Enter pressed in Find a page right after the last letter opens the first page found, however late the answer comes. The walk in `web_session.rs` that does this failed in two builds on 2026-12-26, and its cause is not known: it is found first, and put right where it is, in the app or in the walk, which is not made looser. 50 runs of it one after another pass, and the pull request says what the cause was.
- **AC197g** `test`: Cmd+K opens Find a page wherever Ctrl+K does, so that on a Mac the key a person expects works.
- **AC197h** `test`: `Close this meeting`, where it asks for the date of the next one, opens with the cursor in that date, as the page's other boxes open in their first field.
- **AC197e** `doc`: the glossary has the two values, what each command says with them, and the two names that `Details` gives in other words than the field's. The site's guide on tasks no longer has a person set the tags first, and Cmd+K is beside Ctrl+K in the glossary, the site's list of shortcuts and its guide on finding a page.

- **Design**: none: two words change, and the bar is as its approved pictures show it
- **Size**: S: six small changes that share no code, each too small to be built alone.
- **Risk**: medium: the default of two settings that the day, health, meetings, reviews, tasks and the web app read, and what a meeting's page is given in a store that sets neither.
- **Status**: done
- **Depends on**: ST187, ST190, ST186
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_find.rs tests/tests/web_meeting.rs tests/tests/web_page.rs tests/tests/asks_person.rs tests/tests/web_session.rs tests/tests/task.rs tests/tests/config.rs tests/tests/day_tasks.rs tests/tests/health.rs tests/tests/meet.rs tests/tests/perf.rs tests/tests/site_shortcuts.rs` passes, then `scripts/dev check`
- **Contexts**: Configuration; Tasks; Attention (day, health, review); Meetings and reviews; Views; Web app (the browser's side); Site
- **Commands**: `pinax task add`, `pinax task list`, `pinax meet`, `pinax health`, `pinax config`, `pinax web`

### ST198: The web app's server is in a folder for each thing a person does

A story that gives the web app something new changes the files of that thing and few others, on the server as in the browser since ST189, so it is built faster and beside another.

The server has one file that says which request does what, and one that puts every screen together. They grow with each story: on 2026-12-26 alone the first went from 1,002 lines to 1,204, and the second from 509 to 620. The reorganisation was asked for on 2026-12-26, with the domains staying as they are. D-079 has the layout.

- **AC198a** `doc`: what the server does for each thing a person does, its requests, its answers and how its screens are put together, is in a folder named as the browser's is. What several use is in one shared place that uses no feature, one file alone names them all, and where a feature uses another it is one way: no two use each other, straight or through a third. AGENTS.md says where a new one goes. The general reviewer judges it against the diff, since no check can.
- **AC198b** `check`: a folder offers the others what its root names and keeps the rest private, so that reaching past it does not compile.
- **AC198c** `check`: every black-box test passes as it is, with no test and no golden changed: the requests, the answers and the generated types of the browser are the same.
- **AC198d** `check`: the declaration follows the files: the web server's surface, the names of its parts in the `reads` of who uses them, and the published rows. No context gains or loses a read, a use or a port.
- **AC198e** `doc`: the build loop's list of the paths that call the design reviewer follows the files, so that a change to how any screen is put together still calls it, and one to the door alone does not. The loop's tests that name those paths follow too.

- **Design**: none: files move, and no screen changes
- **Size**: M: a move over the web app's server and what puts its screens together, and one untangling in it: today a page, a meeting, a review, a person's talks and privacy use each other in a circle, and what they share goes to the shared place. By feature it would leave two layouts side by side until the last.
- **Risk**: medium: it moves what decides which request may change the store and what is hidden while a screen is shared. The tests of all of it are there and stay as they are.
- **Refactor**: it keeps every request, answer and screen. It deletes the one file of every request and the one that puts every screen together, their content moved to the features.
- **Status**: done
- **Depends on**: ST197
- **Open decisions**: none
- **Done when**: `scripts/dev test tests` passes, then `scripts/dev check`
- **Contexts**: Web; Command line (composition root); Build and verification

### ST199: Each command's options are declared beside what the command does

A story that changes one command changes that command's file, not the one that every other story changes too.

Of 154 stories landed from 2026-12-12 to 2026-12-26, 59 changed the one file that holds the options of every command, 1,128 lines by then. It keeps the list of the commands and the options that all of them take, and nothing of one command. D-079 says so.

- **AC199a** `doc`: the options of each command are in the file of that command, and AGENTS.md says that a new one's go there. The general reviewer judges it against the diff.
- **AC199b** `check`: every black-box test passes as it is, with no test and no golden changed: the commands, their options, their help, their refusals and the site's page of them are the same.
- **AC199c** `check`: the declaration's published rows name the files that now hold what they name.

- **Design**: none: nothing a person sees changes
- **Size**: S: declarations move, a command at a time, and none is changed.
- **Risk**: medium: it changes the declaration's published rows and AGENTS.md. The help, the refusals and the page of the commands are compared byte for byte by tests that are there.
- **Refactor**: it keeps every command and option, with its help. It deletes from the one file what is of one command alone.
- **Status**: done
- **Depends on**: ST196
- **Open decisions**: none
- **Done when**: `scripts/dev test tests` passes, then `scripts/dev check`
- **Contexts**: Command line (composition root)

### ST202: The app says the same count of open work in both places, and names what a button does

A person who opens an area finds the count the list gave it, and a person whose notes were changed elsewhere is told something the screen lets them do.

The list of areas counts all the open work anywhere under an area, and the area's page only what no other open goal or initiative under it holds: 11 in one and 10 in the other, for one area. And when a meeting's notes were changed since they were opened, the app says `Save again`, beside a button that reads `Replace what is there with my words`. Both were found by the design's review on 2026-12-26.

- **AC202a** `test`: beside `Open work` of an area, and beside `The work under it` of a goal, stands the count of all the open goals, initiatives and projects anywhere under the page, the one the list of areas gives. The rows stay as they are. When some are held by a row's page, and so are not listed, the part ends with how many: `1 more is under the work above.`, `3 more are under the work above.` It stands after the open rows and `Show <n> more`, whose rows it does not count, and before an area's `Show <n> finished`. With none it says nothing.
- **AC202b** `test`: when the notes were changed since they were opened, and there are words to keep, the app says `The notes were changed since you opened them. Your words are still here: you can put them in place of what is there now.`, on saving them and on closing the meeting. The button stays, and does what it does today.
- **AC202c** `doc`: the glossary has the count, the line and the words.

- **Design**: none: a number, a line of text and a sentence change
- **Size**: S: two small faults of the web app, each too small to be built alone.
- **Risk**: low: what the page says changes, and nothing it writes.
- **Status**: done
- **Depends on**: ST198
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_page.rs tests/tests/web_lists.rs tests/tests/web_meeting.rs tests/tests/web_tasks.rs` passes, then `scripts/dev check`
- **Contexts**: Views; Web; Web app (the browser's side)
- **Commands**: `pinax web`

### ST213: A session goes by its own name, opens large, and takes the keys typed in it

A person tells their sessions apart by the names they gave them, reads a long answer in a large view without losing the page, and types to an agent as in a terminal.

D-085 has the choices.

- **AC213a** `test`: in the menu of the top bar each session has, on its first line, the title its program set, else the program's name as today, and on a second, smaller, what it is on: the title of its page, the text of its task (or the task's reference when it cannot be read), `Your day`, or `A page that cannot be read`. A title the program changes while the menu is open changes there. Their order, their states and the button's own words stay as they are.
- **AC213b** `test`: a session on a review, on an evidence page, or on a page whose path holds a neutral id is in that menu as today, on one line, and the title its program set is not there: `n-abc202` for a review, `Crew talk` for the regular meeting `resources/n-abc201.md`, and the neutral id for either with the store locked or the page gone. Until the pages' titles are answered, and when `pinax web` does not answer, a session on any page is listed or left out as today, by the page's title it had, else its path, never by its program's title.
- **AC213c** `test`: the bar of an open session has the title its program set where it said `Claude Code`, cut with an ellipsis when it is long, with the whole of it in a tooltip. On a page of AC213b it has the program's name, as today. `End this session?` still names the program.
- **AC213d** `test`: beside `End the session` the bar has a button, `Open it large`. It opens the session in a dialog over the page, 40 px from the window's top and foot and 80 px from its sides, with the page dimmed around it, the same bar, screen and foot, and the button now `Put it back beside the page`. That button, a click outside the dialog, and Escape while the focus is in the dialog but not on the session's screen each put it back at the right of the page, at the width it had. Either way the program goes on: nothing is started again, what the screen shows and what was half typed stay, the program is told its new size, and the focus is on the screen.
- **AC213e** `test`: in the dialog the cross hides the session, or closes one that ended, as it does beside the page, and the link of `Working on` puts the session back and opens that page. `End the session` asks over the dialog. Hiding what is private takes the dialog away with the sessions. Under 768 px, where the session has the window to itself already, there is no such button, and a window made that narrow shows a large session as it shows any. A session opened later, or after the page is loaded again, is beside the page.
- **AC213f** `test`: Shift+Enter on a session's screen sends the program what Alt+Enter does, `ESC` then a carriage return, once for each press. Enter, Alt+Enter, and Enter while a word is being composed are as today.
- **AC213g** `test`: while a session's screen has the focus, the browser acts on no key it lets a page keep (Ctrl+Shift with a letter and F5 are two), and the program is sent what it is sent for it today, which for some is nothing. Left to the browser: what pastes today, Ctrl+Insert, Ctrl with plus, minus or 0, and every key with Cmd. Ctrl+Shift+C copies what is selected on the screen, and with nothing selected does nothing. Ctrl+Shift+L and Ctrl+Shift+H do what they do today. Once the focus leaves the screen every key is the browser's again.
- **AC213h** `doc`: the glossary has the names, the dialog and the keys, and that Ctrl+W, Ctrl+T and Ctrl+N stay the browser's. The site's guide on working with an agent says how to name a session, open it large and type a second line, and its page of shortcuts lists Shift+Enter and Ctrl+Shift+C.

- **Design**: session-light-wide.png, session-dark-wide.png, session-light-narrow.png, session-menu-light-wide.png, session-large-light-wide.png, session-large-dark-wide.png, approved 2026-12-28
- **Size**: M: a name, a dialog and two keys of one panel, each small and all in the same few files, which apart would each change that panel's walk and its pictures again.
- **Risk**: medium: a session's title can name a person, so which pages keep the neutral name matters, and the screen's keys are how a person answers an agent.
- **Agreed**: 2026-12-28, D-085
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session.rs tests/tests/web_privacy.rs tests/tests/web_reviews.rs tests/tests/web_design.rs tests/tests/site_shortcuts.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web app (the browser's side); Command line (composition root); Site
- **Commands**: `pinax web`

### ST221: A meeting is prepared with an agent from its page

`Prepare with an agent`, beside `Since you last met`, opens a session on the page and asks it to prepare the meeting, as it would be asked in a terminal: the manual says how, once for both (D-088).

- **AC221a** `test`: the button is at the right of the heading `Since you last met`, on the page of a regular meeting and on that of a meeting not held yet, also when the part says that nothing is new. It is not there when no meeting was held yet, while what is private is hidden, or with `Show only this page`.
- **AC221b** `test`: pressed with no session of this page open, it starts one as `Start a session` does and shows it; once the program can take a line it is sent one message: `Prepare me for this meeting: run pinax meet <the regular meeting's id> --prep and follow "Prepare a meeting" in .agents/rules/meetings-and-reviews.md.` It is sent once, names no person and holds nothing of the page.
- **AC221c** `test`: with a session of this page not ended, it opens that one, the one `Show the session` would, and sends it the message. When that one waits for an answer nothing is sent, and the session's foot says so in the words it has for a session that cannot be told of a page.
- **AC221d** `test`: when the program ends or never takes a line, nothing is typed later: the same red line says that the session was not told. Two presses send one message while the first is under way.
- **AC221e** `test`: with the keyboard, in the two shapes a screen is looked at in, no WCAG 2 A or AA violation.
- **AC221f** `doc`: the glossary says that a session is sent one of two messages and nothing else; the site's guide on holding a 1:1 has the button as a step.
- **AC221g** `person`: pressed on a store in use, it ends in topics proposed, and nothing written before they are agreed to.

- **Design**: meeting-prepared-light-wide.png, meeting-prepared-dark-narrow.png, series-no-date-light-wide.png, series-no-date-dark-wide.png, approved 2026-12-29
- **Size**: S: one button that starts or opens a session as two others do, and one message sent the way another is.
- **Risk**: medium: it types into a program of the person's that acts on their store, so that it is sent once, and never into a question the program asks, is what matters.
- **Agreed**: 2026-12-29, D-088
- **Status**: done
- **Depends on**: ST220
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session.rs tests/tests/web_meeting.rs tests/tests/web_privacy.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Web; Web app (the browser's side); hc adapter; Command line (composition root); Site
- **Commands**: `pinax web`

### ST223: Pinax has colours and an icon of its own

Every screen of the web app and every page of the site is in the colours of wood, wax and paper, light and dark, with the icon of two hinged tablets (D-090).

- **AC223a** `test`: in both schemes the grounds are warm, links, bars, the main button, the mark of where one is and the ring of the focus are wood brown in light and terracotta in dark; red, amber, purple and the green of a status are as before. No screen shows Primer's blue, but in what a session's program coloured itself.
- **AC223b** `test`: each screen that is looked at for contrast has no WCAG 2 A or AA violation, in the shapes it is looked at in today; so has a page of the site, in both schemes.
- **AC223c** `test`: the tab of the web app and that of the site have the icon (drawn in docs/design/web-app/app-icon.svg); the small form, app-icon-small.svg, has two lines on each tablet where the large one has three, and is the one a tab shows.
- **AC223d** `check`: the colours are made by the rule of D-090 from the version of Primer in use, and one out of step is refused; the app and the site each have a file of them, written by the one rule; a colour written by hand elsewhere is refused as today.
- **AC223e** `test`: a session's screen has the scheme's warm ground, and the colours its program sends are the ones it had.
- **AC223f** `doc`: the guide of the web app says what each colour means now, where it says blue; the README's pictures and the site's are drawn anew.
- **AC223g** `person`: used for a day in each scheme; the icon is clear in a tab.

The pictures hold but for two things: in a session, `>` and the chosen `1. Yes` keep the colour the program sends; and the line under the tab one is on is wood brown or terracotta, not coral.

- **Design**: warm-day-light-wide.png, warm-day-dark-wide.png, warm-series-light-wide.png, warm-series-dark-wide.png, warm-dialog-light-wide.png, warm-dialog-dark-wide.png, warm-session-light-wide.png, warm-session-dark-wide.png, app-icon.png, approved 2026-12-30
- **Size**: S: one rule over the names of the design system's colours, in one place, and an icon.
- **Risk**: medium: every screen changes at once, and one colour that is missed or too faint is seen everywhere.
- **Agreed**: 2026-12-30, D-090
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_design.rs tests/tests/web_session.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web app (the browser's side); Build and verification; Site
- **Commands**: `pinax web`

### ST237: Why a meeting's notes were not saved is said beside them

Who leaves the box of a meeting's notes and is refused, because the notes were changed meanwhile, reads why where their words are.

A run of CI of 2026-12-28 has it: the refusal was told at the foot of the page, and the box had no word of it. The app tells it beside the box only when it finds the box shown at the instant the answer comes, and at the foot otherwise. That the box was gone for that instant because the page was being drawn again is supposed, not shown. The test of AC149a, repeated 200 times on 2026-12-30, never failed; the story was to end there, and goes on because this run of CI, found since, shows a fault. The words themselves are kept as typed, by the code as it reads.

- **AC237a** `test`: notes refused while their part of the page is being drawn again are told of beside their box once it is there, with the words typed still in it, and nothing is said at the foot. The fault is shown first by holding the answer until the box is away.
- **AC237b** `test`: when the box does not come back, because another screen was opened, it is told at the foot, as today.
- **AC237c** `doc`: the change's description says what takes the box away. When nothing a person or the server does can be made to, the build stops and says so.

- **Agreed**: follow-up: a refusal ST149 can tell in the wrong place
- **Design**: none: nothing looks different
- **Size**: S: one fault to find, in one place.
- **Risk**: medium: it is what a person typed.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_meeting_notes.rs` passes, then `scripts/dev check`
- **Contexts**: Web app (the browser's side)
- **Build**: 2026-12-30

### ST249: A session's last words are on the page when it has ended

Who watches an agent's session reads all it said, its last line too, once it has ended.

A run of CI of 2026-12-30 has it (52744918156, the test of AC183f): the program printed `bye now` and ended, and the page said `Ended` with that line missing until the test gave up. What a program says last is often why it stopped. A test of AC213e failed once the same day after a session was to end; whether for the same cause is not known. That the end is told before the last of the screen is read is supposed, not shown.

- **AC249a** `test`: when a session's program prints and ends at once, the page shows what it printed last, whether it ended well or badly, beside the page or large. The fault is shown first, by having the last of the screen come after the end.
- **AC249b** `doc`: the change's description says what lost the line, and whether AC213e's failure had the same cause.

- **Agreed**: follow-up: a fault of the sessions' screen seen once in CI
- **Design**: none: nothing looks different
- **Size**: S: one fault to find, in one place.
- **Risk**: medium: a line that says why a session stopped can be lost.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_session_moves.rs tests/tests/web_session_large.rs` passes, then `scripts/dev check`
- **Contexts**: Web; Web app (the browser's side)
- **Build**: 2026-12-30

### ST256: A refusal of a meeting's notes is told when its page goes

Who writes a meeting's notes and is refused reads why, also when the meeting's page goes away before the box of the notes is back.

Since ST237 a refusal that comes while the page is drawn without the box waits for the box. When the box never returns, because the file was removed or cannot be read, it is told only on leaving the screen; before, it was told at the foot at once. The words typed are kept in both. Read in the code, not run.

- **AC256a** `test`: a refusal that waits for the box is told at the foot as soon as the page shows that there is no box to wait for: the meeting is gone, or its file cannot be read. The words typed are still there to copy or to save, as today.
- **AC256b** `test`: when Pinax gives no answer at all while the box is away, that is told beside the box once it is back, and at the foot when it does not come back.
- **AC256c** `test`: while the box is only away for a moment, the refusal waits for it and is told beside it, as today. An empty file counts as such a moment for as long as it is empty, as today: it is how a file being written looks.

- **Agreed**: follow-up: what ST237 left (P123)
- **Design**: none: what is told today, told sooner
- **Size**: S: one more way the box can go.
- **Risk**: medium: a person could think that notes are saved.
- **Status**: done
- **Depends on**: ST237
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_meeting_notes.rs` passes, then `scripts/dev check`
- **Contexts**: Web app (the browser's side)
- **Build**: 2026-12-30

### ST265: Milestones are reached, added and dated in the app

Who looks at a goal, an initiative or a project in the app says there that a milestone is reached, adds one, and gives one another day.

The app draws milestones and changes none (ST264 gave the commands). The screens are the approved ones, but for the green line: `milestones-reached-light-wide.png` draws it in the card, and it stands at the foot of the window, as that of every change does (AC143e). The day of a milestone that has one is changed in the page today, by hand.

Each of the four changes (reach, reopen, add, another day) follows the rules every change of the plan has: a commit of its own with nothing else that is not committed (AC143c), a green line at the foot (AC143e) and an `Undo` that is a second commit (AC143f). The lines are `<text>: reached.`, `<text>: not reached any more.`, `<text>: added.` and `<text>: moved to <date>.`

It also mends one sentence ST257 left in the skill and the manual, which is no part of milestones: small, and in no story of its own.

- **AC265a** `test`: a milestone that is not reached has `Reached` at its row's end. It ticks it as `pinax milestone done` does, and the page then shows it as reached, with the count and the bar. One that is reached has `Reopen` there, which does as `pinax milestone reopen` does. Each has its commit, its line and its `Undo`.
- **AC265b** `test`: `Add a milestone` stands under the list and opens a dialog with what is reached and by which day; what it adds is what `pinax milestone add` adds, in the same place, with its commit, its line and its `Undo`. An empty text or no day is said beside its field and nothing is written.
- **AC265c** `test`: the day of a milestone that is not reached is a button, which opens a dialog with the day alone. The new day is written in its line, which keeps its code, its words and its place in the page: nothing is moved. Example: of two milestones on 15 and 29 January, the first is given 5 February; it stays first, with 5 February. A milestone with no day has `No day` for that button, and is given one by the same dialog. The change has its commit, its line and its `Undo`.
- **AC265d** `test`: an open goal, initiative or project with no milestones shows the section with `None yet. A milestone is something you can say was reached or not, by a day.` and `Add a milestone`. An area has the section only when it has milestones. A closed page shows its milestones with nothing to press.
- **AC265e** `test`: a committed milestone that has no code yet is changed all the same, and the commit gives it one, as any commit of the page does. A milestone whose line nobody committed, or that reads otherwise in the last commit, is not changed: nothing is written, and it is said that its line is not committed yet. One that was changed or taken away since the page was read is not changed either: that is said, and the page shows what it is now.
- **AC265f** `test`: while what is private is hidden, nothing of this is offered, as for any other change there.
- **AC265g** `doc`: the site's page on goals and projects shows how a milestone is added and reached in the app. The skill and the manual say of `pinax setup --yes` that it connects the agents and starts the reminders, in place of `the first two` (left by ST257).

- **Agreed**: 2026-12-31: the five screens; a milestone's words are changed, and one is taken away, in the page
- **Design**: milestones-list-light-wide.png, milestones-list-dark-wide.png, milestones-reached-light-wide.png, milestones-add-light-wide.png, milestones-day-light-wide.png, milestones-none-light-wide.png, approved 2026-12-31
- **Size**: M: one place of a page, with four small changes that share how they are saved and undone, and a sentence mended.
- **Risk**: medium: it writes in the body of a person's page, each change with its undo.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST264
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/web_milestones.rs tests/tests/asks_milestones.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Store lifecycle (manual and versions); Views; Web; Web app (the browser's side); Command line (composition root); Site

### ST276: The reports about Pinax are read, copied and cleared in the app

Who asked for reports sees on the day that there are new ones, and reads them on a page.

- **AC276a** `test`: while there are reports not yet put away, the day begins with how many there are and what the newest says, with `Read them`. Closed, it stays away on this computer, whatever the browser and after a new start, until there is a newer report: which one was the newest is kept where the closed message of a newer Pinax is.
- **AC276b** `test`: `Reports about Pinax`, a page with an address of its own that the page behind the gear leads to, lists the newest first: what kind it is, when, the title of the page the work was about, where it has one, the text, what was used and what was done instead. `Copy` puts it on the clipboard as text, without that page; `Done` takes it away as `pinax report done` does.
- **AC276c** `test`: a switch there turns the setting on and off, as `pinax report --on` and `--off` do.
- **AC276d** `test`: after a sync made in the app, where nobody has answered yet, the box asks whether agents should write down what goes wrong, with `No` and `Yes, write them down`; either is kept, and it is not asked again.
- **AC276e** `test`: while what is private is hidden, the day shows no report and the page none of their text.
- **AC276f** `doc`: the site says where the reports are read.

- **Agreed**: 2026-12-31: a message on the day, a page of reports, a switch that starts off, and the question after the first sync
- **Design**: reports-told-light-wide.png, reports-list-light-wide.png, reports-list-dark-wide.png, reports-off-light-wide.png, reports-asked-light-wide.png, approved 2026-12-31
- **Size**: M: one page over the commands of ST275, and the two places that lead to it.
- **Risk**: medium: text an agent wrote is shown, and kept away while what is private is hidden.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST275
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_reports.rs tests/tests/web_reports.rs tests/tests/asks_day.rs tests/tests/asks_computer.rs tests/tests/web_computer.rs` passes, then `scripts/dev check`
- **Contexts**: Capture; Views; Web; Web app (the browser's side); Command line (composition root); Site
