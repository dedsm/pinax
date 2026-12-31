# EP22: What a store knows is found, and kept in step

## When it is done

An agent that is about to advise sees what the store holds on the subject, the live projects first, though no page links to it. An agent that files a changed fact finds the pages that still say the old thing, and mends them in the same commit. Pages stay short enough to be read whole, and each fact is written in full on one of them.

## Acceptance criteria

- **AC1** `person`: on a store in use, an agent asked to run checks on a CI service that has a live project names that project, its plan and how old its information is, before it advises.
- **AC2** `person`: a changed fact filed there leaves no live page that states the old one as current.

## Stories

### ST209: A command reads the store's pages once

`pinax q`, `links`, `check`, `day`, `health` and `review` print what they print today, none of them reads a file of the store twice in one run, and a test keeps it so for every command that comes later.

Today each part of `check` and of the briefing reads the pages for itself, and each page's path is resolved from the root of the disk anew. On a store of 217 pages (2026-12-28) `day` opened 1,067 files where 434 differ, `check` 1,072 where 402 do, and `day` asked 12,092 times where a path leads, of 485 paths; they took 43 and 51 ms, and `q`, which opens each page once and resolves each path anew, 16. The repeated work grows with the store, and every session starts with `health`. A command loads the pages into memory once and works from that (D-082). A page that is a link to a file outside the store is left out as it is now, and so is a link to a page inside it, which was listed as a page of its own: no commit takes one, and the person accepted it on 2026-12-28 (D-082).

- **AC209a** `check`: the black-box tests that hold what these commands print and refuse pass unchanged.
- **AC209c** `test`: every command that only reads the store, taken from Pinax's own list of commands so that a new one is among them, runs over an unlocked store with a page of each kind, one of them changed and not committed, while the test watches from outside which files of the store are opened: none is opened twice in a run but by what D-082 excepts. A command that opens one twice fails, named with the file and the count. `pinax web` is not among them, since it answers for as long as it is open.
- **AC209e** `test`: what a command asks of a page after it has written it, in the same run, is what it wrote, for each command that writes a page and then reads the store; and after git has written the store's files in a run, as when a push takes in what the remote had, what is read is what git wrote.
- **AC209d** `doc`: AGENTS.md says it as a rule, in rule 4: what a run has read or worked out is handed on, never read or worked out again; before writing a reader, a walk or a cache, the one that is there is used or widened; a second way to do what the program already does is a high finding.
- **AC209b** `person`: on a store in use, traced as above, each of the six resolves no folder more than once, and `q`, `day` and `check` each less time than before on the same machine; the times go into D-082.

- **Refactor**: keeps every output, exit status and refusal of these commands, but that a link to a page inside the store is no page of its own; deletes the second and later readings of a file within a run and the resolving of each page's whole path
- **Size**: M: one place that remembers, the parts that go round it brought to it, and the test that keeps it so. Many contexts are named, but none of their rules changes: they ask as they do now and are answered from memory. The test cannot pass while one part is left out, so the parts and the test are not told apart.
- **Risk**: high: the rules of the gate and the look at what is still encrypted are given their pages by it.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/one_reading.rs tests/tests/where.rs tests/tests/query.rs tests/tests/links.rs tests/tests/links_to.rs tests/tests/check.rs tests/tests/encryption_rules.rs tests/tests/evidence.rs tests/tests/capture.rs tests/tests/state_lint.rs tests/tests/set.rs tests/tests/new.rs tests/tests/mv.rs tests/tests/archcheck.rs tests/tests/activity.rs tests/tests/activity_cache.rs tests/tests/hook_post_commit.rs tests/tests/sync.rs tests/tests/day.rs tests/tests/health.rs tests/tests/review.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Links; Gate; Encryption; Attention (day, health, review); Activity; Capture; Meetings and reviews; Workspaces; File system adapter; git adapter; Command line (composition root); Build and verification

### ST206: A commit that changes where a live page stands asks whether other pages say the old thing

An agent that changes the state of a live page is stopped once, until it says that it looked at the other pages or that no fact changed; and a session begins with the live projects of the folder it is in.

The question is put by `pinax commit` alone. It is asked for each path of the commit that is a page of kind goal, initiative, project or area, whose status in HEAD is a live one, when the commit changes its `status`, its `summary`, its `next`, or the text under its `Current state`. A change of whitespace alone is none, nor is one of what a link points to alone, as `pinax mv` makes in the pages that link to the one it moves. Nothing else asks: a new page, a page moved in this commit, another field, another section, a page of another kind, a change made in the web app, `pinax sync`.

- **AC206a** `test`: such a commit with neither `--checked` nor `--same-facts` is refused, exit 1, with a refusal code of its own, `RelatedUnchecked`; HEAD, the index and the working tree stay as they were, the log entry included. It names each such page and what changed, `status`, `summary`, `next` or `Current state`, with the old text of each field, and says what to do: look for the old words in the other pages, `pinax links --to <page>` and the page's parent, mend what still says them, then run the commit again with `--checked`; or with `--same-facts` when no fact changed that another page could repeat.
- **AC206b** `test`: with either flag the same commit is made as today, its message and its log entry unchanged by the flag. A flag given when nothing would be asked changes nothing. Both flags together are a usage error, exit 2.
- **AC206c** `test`: each change the text above leaves out is committed without the question.
- **AC206d** `test`: for a tracked folder, `pinax where --hook` adds, after the line that says which page tracks it, `Live projects here:` and one line for each live initiative or project below that page through `parent`, at any depth: `- [[<page>]] <title> — next: <next>`, or its summary when it has no `next`, the text cut with `…` so that the line is at most 240 characters. They are ordered by `updated`, the newest first, then by path; past thirty, a last line says how many more and names `pinax q --under <page>`. With none, nothing is added. `pinax session-start` gives the agent the same lines.
- **AC206e** `doc`: the store's manual says, where an agent reads how to capture, to answer and to update: before advising on a subject, search the store for it and open the live project it belongs to; say how old what the page says is, and look first at the source its `Tracker` names when it may have moved; replace an old statement and never add a newer one under it; look for the old statement in the other pages, mend it in the same commit, and leave dated records as they are. It says that `Tracker` holds the channel a project is driven in as well as its issues. The skill's step for a commit names the two flags.
- **AC206f** `test`: the site's guides whose commands commit such a change show the flag that fits, with a sentence that says why it is asked, and their commands run as they are shown.

- **Size**: M: the question and the list are both what an agent is told when it matters and rest on one text of the manual, read whole by one reviewer; the question is a rule of the commit alone, and the list only reads.
- **Risk**: high: it changes when a commit is refused.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/commit.rs tests/tests/where.rs tests/tests/session_hooks.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/mv.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Kernel; Commits; Store lifecycle (manual and versions); Workspaces; Command line (composition root); Site
- **Commands**: `pinax commit`, `pinax where`, `pinax session-start`

### ST207: `pinax find` says which pages speak of something, the live ones first

An agent or a person gives a sentence and gets the pages that speak of it, each with the lines that do; an agent that changed a fact gets the pages that may still say the old one, to read itself.

What is searched is every page of the store, its title, summary and body: not `raw/`, the log, the manual, nor the generated files. The search is a context of its own, Search (D-081). The words are kept in one database in the repository's own folder, `.git/pinax/find-v1.db`, on this computer alone: never committed, never sent. Each search reads the pages, sets them against what the database last saw of each, and brings in the ones that differ, so an old copy never answers. A word is found in its other forms (`removed` finds `removing`), whatever its case and accents, and a page need not hold every word given. This order is the command's own; the web app's box keeps its order (D-049).

- **AC207a** `test`: `pinax find <words>…` prints two groups, each of at most ten pages, `--limit N` another number for both, and each left out when empty. `Records` are the meetings and other events, the digests, and every page that is finished, dropped or in `archive/`; `Current` is every other page, whatever its kind and status, and comes first. In each group the page that speaks most of the words comes first; a goal, initiative, project or area that is active or blocked comes before a page of another kind or status that speaks of them as much. So of three pages that hold the words alike, an active project, a planned one and a meeting, the first two are `Current` in that order, and the meeting is in `Records`. A page is `[[<page>]] <title> · <status> · updated <date>`, then up to three lines `  <line number>: <text>`, the passages nearest to the words, each cut at 240 characters; one that is active or blocked then has `  next: <next>`, and `  check: <links>` with what its `Tracker` names. Nothing found is `nothing found`, exit 0; no words is a usage error, exit 2.
- **AC207b** `test`: `pinax find --changed <page> <words>…` prints, for a fact just changed on `<page>`, the pages to look at: the first twenty of that search without `<page>` and without `Records`, then each page not among them, no more of `Records`, that `<page>` links to or that links to it, and its parent. Each says why it is there: `found`, `linked` or `parent`. `--limit` changes the twenty alone. A `<page>` that is none is refused as `pinax links --to` refuses it.
- **AC207c** `test`: an evidence page and a review page about a person are in neither list; when one would be, a last line says how many were left out, with no name.
- **AC207d** `test`: `--json` prints the same view as a contract of its own, `pinax.find/1`, with each passage's line number. The same store and clock give the same bytes.
- **AC207e** `test`: the refusal of AC206a names `pinax find --changed <page> "<the new fact, and what it replaces>"` in place of the search by hand, and so does the manual.
- **AC207k** `doc`: the workspaces manual names `pinax where --hook`, the form that lists the live projects, where it tells an agent with no hook what to run. The steps of the manual and of the skill that replay a commit or recover from a plain `git revert` say that the commit may ask, and with which flag it is made.
- **AC207l** `person`: the trial D-081 tells of was made again with this story, on 2026-12-28: with the question alone, with this search, and with this search and a small model that read the pages first. Its figures are in D-081.
- **AC207g** `check`: the command has its page of the site.
- **AC207i** `test`: a page changed by hand, added, moved or taken away since the last search is found as it is now. A database that is missing, or of another version of Pinax's, is made anew.
- **AC207j** `test`: `pinax encrypt --lock` takes the database away before it locks, and a locked store has none. `git status` never shows it, and no commit or push holds it.

- **Size**: M: one command with two questions. The lock and the commit change by a step each, a file taken away and a sentence of a refusal, and no rule of either does.
- **Risk**: high: it changes what a refused commit says, and adds to the declaration; and it keeps the pages' words in a file that locking must take away.
- **Agreed**: 2026-12-28, D-081, and the same day, after the trial, that it has no small reader; the two repairs of AC207k are a follow-up of ST206
- **Status**: done
- **Depends on**: ST206
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/commit.rs tests/tests/encrypt.rs tests/tests/skill.rs tests/tests/manual.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Search; SQLite adapter; Pages; Links; Encryption; Commits; Store lifecycle (manual and versions); Views; Command line (composition root); Build and verification; Site
- **Commands**: `pinax find`, `pinax commit`, `pinax encrypt`

### ST211: Pages stay short, and `pinax find` is used and read as it should be

An agent that works on a subject in the store searches it in several wordings and reads whole what the search puts first; and a person sees which pages have grown past what is read whole, and which history nobody can reach from its page.

A page holds what is true now, in at most so many characters under its frontmatter; what is over is on a page of its own beside it, its history (D-084). A history is a page whose file is named after its parent, `<parent>-history`, or `<parent>-history-<year>` for the older part of one that is itself too long.

- **AC211a** `test`: the `Oversized` section of `pinax review` counts characters in place of lines: `Oversized > <N> characters`, then `<page> <n> characters` for each page past the limit, the longest first. What is counted is the text under the frontmatter, less what Pinax generates in it and its HTML comments, so a page with long lines is listed and one with a long frontmatter is not. A page that `pinax find` lists among `Records` is left out, unless it is a history. In `--json` each has `characters` where it had `lines`.
- **AC211b** `test`: the limit is the setting `pages.max_characters`, a number from 1, 12,000 when the store sets none. A page with the field `kept_long: true` is long on purpose and never listed as oversized; the field takes no other value, and `pinax unset` takes it off.
- **AC211c** `test`: `pinax review` has a section `History not linked`, left out when empty: each history that its parent does not link to, with the parent. A page whose name ends in `-history` and does not begin with its parent's is none. `--json` has the same.
- **AC211d** `test`: when it lists a page, `pinax find <words>…` prints before the groups one line that says that what follows are excerpts, to open whole the first ten pages of `Current` and the first five of `Records` before answering, and to search again in other words. `--changed`, `--json` and `nothing found` are as they were.
- **AC211e** `doc`: the manual and the skill say the same of a search: anything about a subject starts with `pinax find`, in two or three wordings; the first ten pages of `Current` and the first five of `Records`, of all the searches together, are opened whole whatever their excerpts say; each fact that would change what the person does is told, with what is missing (no owner, no decision, no answer); how something stands is told with what is being done about it and the date; where pages disagree, both are given; a page that may matter and was not opened is named.
- **AC211f** `doc`: the manual says of a page: a fact is written in full on one page, and another that needs it links there and repeats neither the fact nor its status; the opening says where the page's subject stands with the date, what is wrong or missing and what comes next, and keeps a doubt a doubt; what is over moves to the history, a section for each kind, the newest first; the page's last line links each of its histories, and each history has the page as its parent. The steps for an oversized page name the history before a split into a hub and children, and the limit by its setting, never its number.
- **AC211g** `person`: on a store in use, an agent sent to the store with a question about a subject that several pages hold runs `pinax find` in more than one wording and opens whole most of the first ten pages of `Current`.

- **Size**: M: what a page may hold and how pages are read are one text of the manual, and the review's two sections are the only way to see that it is kept; the section of long pages changes what it counts, and the other reads links already read.
- **Risk**: medium: it adds a page field and a setting, and moves what a record is to where two contexts read it (D-084); no refusal and no rule of a commit changes.
- **Agreed**: 2026-12-28, D-084
- **Status**: done
- **Depends on**: ST207
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/review.rs tests/tests/find.rs tests/tests/config.rs tests/tests/fields.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/one_reading.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Attention (day, health, review); Configuration; Store lifecycle (manual and versions); Search; Views; Command line (composition root); Site
- **Commands**: `pinax review`, `pinax find`, `pinax config`

### ST212: A subject of the store is put in order by an agent, the same way each time

A person asks for a round over a subject, or over the whole store, and an agent gives each fact one home, moves what is over to the histories, has another agent look for what went missing, and shows what it did.

`/pinax --consolidate [<subject>]` is a step of the skill, and what it does is a rule file of the manual, which any agent may follow (D-084). It takes the place of what the manual's lint pass says of the text of pages (copies, old status, long pages, a split into a hub and children, contradictions), so there is one way to put pages in order; the lint pass keeps what is mechanical: `pinax check --strict`, `pinax links`, orphans, archiving, the log, `reindex`. No command is added: the round searches with `pinax find`, and what a removed sentence said is an agent's to look for.

- **AC212a** `test`: the manual has a rule file for a round, and the core's table of topics sends there who puts pages in order, splits one or settles what pages disagree on, and to `review-and-lint.md` who reviews, archives or lints; a store made or synced has both. What the round takes over stands in its file alone, and `review-and-lint.md`, where a signal of the review calls for it, names that file.
- **AC212b** `doc`: it says, in this order: take one subject at a time, from a tree with nothing uncommitted to its own commit, checked before it is made, so that a round over the whole store may stop after any subject and go on another day; read every page that speaks of the subject, found with `pinax find` in several wordings until nothing new comes; choose for each fact the page that owns it (the live project for work under way, the area or goal for what lasts, the reference page for how a thing is, the person's page for a person) and make sure the fact is there whole, with its date, how sure it is and its source, before any copy goes; let the newest dated source win, and where none settles it write that the sources disagree, with both; put in a copy's place a bare link that repeats no status, no figure and no summary of what is behind it; bring the opening and the length to what the manual says of a page; bring `summary` and `next` up to date with `pinax set` where they say an old thing; leave dated records, `raw/`, `log.md` and what Pinax generates as they are.
- **AC212c** `doc`: it says how each subject is checked, before its commit: `pinax check` and `pinax links`; and, when more than five pages changed, an agent that did not make the change is given the lines taken out, as git shows them against HEAD for the pages of that subject, looks for each fact in them where it should stand now, puts back what is missing, mends a sentence that says more or less than its source, and opens each link that took a fact's place to see that the page behind it says it. The commit asks about related pages when where a live page stands changed: the round has read them, so it is made with `--checked`.
- **AC212d** `doc`: it says what the person is shown at the end: what moved where, in a few lines; each disagreement no source settles; and the tasks and questions that follow, added when they agree, after a look at the tasks that are there. Nothing is asked in the middle of a round: asking for one is the approval, and the manual's core and the skill say so where they say that a split or a settled contradiction is proposed first, which stands for everything done outside a round.
- **AC212e** `test`: the skill names `--consolidate`, with a subject and without, beside `--sync`, and names the rule file; a page of the site says how to ask for a round and what to expect of it, and passes the site's checks.
- **AC212f** `person`: a round over a subject that more than five pages of a store in use speak of leaves none of them among the `Oversized` of `pinax review`, and its second agent finds nothing lost that it did not put back.

- **Size**: S: one text of the manual, which takes over part of another, and the skill and the page that lead to it.
- **Risk**: medium: an agent may split pages and settle contradictions unasked in a round a person asked for, and commits before the person sees it; no command changes, no page is touched by a sync, and git keeps each subject's pages as they were.
- **Agreed**: 2026-12-28, D-084
- **Status**: done
- **Depends on**: ST211
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/manual.rs tests/tests/skill.rs tests/tests/sync.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Site

### ST216: A search that runs beside a lock leaves no words behind

`pinax find` reads the pages first and opens its database after. A lock that falls between the two takes the database away, and the search then makes it again and fills it with the words it had read: the store says it is locked, and its words are in clear on this computer. Two more faults of the same file are mended with it. Nothing changes in what a search finds, or in how the lock works: it already takes the database away before it encrypts the pages and once more after.

- **AC216a** `test`: a search opens its database before it reads any page, a first search as any other.
- **AC216b** `test`: when the database is taken away after a search has opened it, no `find-v*` file that holds a page's words is there once the search has ended, whether it answers or stops with the message the glossary has for its database. A search that finds the pages encrypted is refused as a locked store is today, and leaves no words either.
- **AC216c** `test`: two first searches at once both answer, whether the database is missing or is of another version: one makes it, and the other waits for it and uses it.
- **AC216d** `test`: a database that cannot be taken away to be made again stops the search with the glossary's message, `pinax: the search's database, .git/pinax/find-v1.db: <why>`, exit 1.

- **Agreed**: 2026-12-29: open the database before any page is read, one of two first searches makes it, and the documented message where it cannot be deleted
- **Design**: none: nothing on a screen
- **Size**: S: the order of two steps of one command, and how one file is made.
- **Risk**: high: it is about page text left in clear in a locked store.
- **Status**: done
- **Depends on**: ST207
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/encrypt.rs tests/tests/one_reading.rs` passes, then `scripts/dev check`
- **Contexts**: SQLite adapter; Command line (composition root)
- **Commands**: `pinax find`

### ST272: A search is short, says where each page is, and looks in the log and what was kept as it came

An agent that looks for a subject sees in a few lines which pages to open and where they are, and what only the log or a file of `raw/` holds is found as well.

Today a search lists up to twenty pages with up to three excerpts each, and names a page without its path. Agents that ran several at once had their output cut, and one that saw the start alone turned to `grep`. It looks in the pages alone, so `log.md` and `raw/` are searched by hand. On 2026-12-31 twenty-four agents were asked five questions of a store in use, half with today's search and half with a shorter one that gives each page's path (D-084). They told as much, 136 and 139 facts of 152; the output was cut for 6 of 12 and 2 of 12, and a question cost $0.90 and $0.78. Both halves used `grep` as often, much of it on the log, on `raw/` and inside pages found already.

- **AC272a** `test`: for each page `pinax find <words>…` prints `<path> · <title>`, with ` · <status>` and ` · updated <date>` where it has them, and under it one excerpt, the first of those it has today, cut at a word at 160 characters. `--limit` is of each group as today; without it `Current` has ten at most and `Records` five. `next` and `check` are no longer printed: they are in the page.
- **AC272b** `test`: a third group, `Sources`, five at most, lists in the same way the files of the log (`log.md`, `log-archive/`) and the Markdown files of `raw/` that speak of the words, by the same order. Each has its path, and up to three excerpts with their lines, since such a file is not one to open whole. A capture that waits in `raw/inbox/` is among them.
- **AC272c** `test`: what is about a person's review stays out of `Sources`: an entry of the log that names a review or evidence page about a person is not shown, and a file of `raw/` that such a page names is left out and counted with those pages.
- **AC272d** `test`: when it lists something, its first line says to open whole each page that could matter, once, before answering, and to name those passed over that may matter too. No number of pages is asked for.
- **AC272e** `test`: `--json` is `pinax.find/2`: it has `sources` beside `current` and `records`, each file with its path and its excerpts, and all else as `pinax.find/1` had it; `--changed` lists what it lists today, each page by its path; and the search of the app is as it was.
- **AC272f** `doc`: the manual and the skill say the same: search in two or three wordings, put the pages of all the searches together, then open each that could matter once; several subjects are a search each, with `--limit 5`; `grep` is for a line inside a page that was found and for each place of a phrase that is about to change. D-081 and D-084 have the trial and what it changed.

- **Agreed**: 2026-12-31: one excerpt and the path, the agent chooses what to open, no option for several wordings, and the log and `raw/` searched too
- **Design**: none: no screen changes
- **Size**: M: one search. The list gets shorter so that the third group has room, and the manual's text is of use only with both.
- **Risk**: medium: what is about a person's review must stay out of a group that reads two more places; nothing is written but the search's own database.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST211
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/asks_find.rs tests/tests/one_reading.rs tests/tests/manual.rs tests/tests/skill.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Search; Store lifecycle (manual and versions); Views; Command line (composition root); Site
- **Commands**: `pinax find`
