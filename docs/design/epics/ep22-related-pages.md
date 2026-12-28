# EP22: What a store knows is found, and kept in step

## When it is done

An agent that is about to advise sees what the store holds on the subject, the live projects first, though no page links to it and the words differ. An agent that files a changed fact finds the pages that still say the old thing, and mends them in the same commit.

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
- **Done when**: `scripts/dev test tests/tests/commit.rs tests/tests/where.rs tests/tests/session_hooks.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/mv.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Kernel; Commits; Store lifecycle (manual and versions); Workspaces; Command line (composition root); Site
- **Commands**: `pinax commit`, `pinax where`, `pinax session-start`

### ST207: `pinax find` says which pages speak of something, the live ones first

An agent or a person gives a sentence and gets the pages that speak of it, each with the lines that do; an agent that changed a fact gets the pages that may still say the old one, and a small reader to go through them.

What is searched is every page of the store, its title, summary and body: not `raw/`, the log, the manual, nor the generated files. The search is a context of its own, Search (D-081). The words are kept in one database in the repository's own folder, `.git/pinax/find-v1.db`, on this computer alone: never committed, never sent. Each search reads the pages, sets them against what the database last saw of each, and brings in the ones that differ, so an old copy never answers. A word is found in its other forms (`removed` finds `removing`), whatever its case and accents, and a page need not hold every word given. This order is the command's own; the web app's box keeps its order (D-049).

- **AC207a** `test`: `pinax find <words>…` prints two groups, each of at most ten pages, `--limit N` another number for both, and each left out when empty. `Records` are the meetings and other events, the digests, and every page that is finished, dropped or in `archive/`; `Current` is every other page, whatever its kind and status, and comes first. In each group the page that speaks most of the words comes first; a goal, initiative, project or area that is active or blocked comes before a page of another kind or status that speaks of them as much. So of three pages that hold the words alike, an active project, a planned one and a meeting, the first two are `Current` in that order, and the meeting is in `Records`. A page is `[[<page>]] <title> · <status> · updated <date>`, then up to three lines `  <line number>: <text>`, the passages nearest to the words, each cut at 240 characters; one that is active or blocked then has `  next: <next>`, and `  check: <links>` with what its `Tracker` names. Nothing found is `nothing found`, exit 0; no words is a usage error, exit 2.
- **AC207b** `test`: `pinax find --changed <page> <words>…` prints, for a fact just changed on `<page>`, the pages to look at: the first twenty of that search without `<page>` and without `Records`, then each page not among them, no more of `Records`, that `<page>` links to or that links to it, and its parent. Each says why it is there: `found`, `linked` or `parent`. `--limit` changes the twenty alone. A `<page>` that is none is refused as `pinax links --to` refuses it.
- **AC207c** `test`: an evidence page and a review page about a person are in neither list; when one would be, a last line says how many were left out, with no name.
- **AC207d** `test`: `--json` prints the same view as a contract of its own, `pinax.find/1`, with each passage's line number. The same store and clock give the same bytes.
- **AC207e** `test`: the refusal of AC206a names `pinax find --changed <page> "<the new fact, and what it replaces>"` in place of the search by hand, and so does the manual.
- **AC207f** `test`: `pinax setup` and the Home Manager module put a reader in Claude Code's folder, an agent on the smallest model whose only tool is reading files. The skill says to give it at most twelve pages at a time, that the agent who asked decides what to mend, and that an agent with no such reader reads the pages itself. `--remove` and `pinax uninstall` take it away as they do the folder's other files.
- **AC207h** `person`: on a store in use, the reader is given a changed fact, what it replaces and the list: it names the pages, the lines and the exact words that are no longer so, marks what it is not sure of, and changes nothing.
- **AC207k** `doc`: the workspaces manual names `pinax where --hook`, the form that lists the live projects, where it tells an agent with no hook what to run. The steps of the manual and of the skill that replay a commit or recover from a plain `git revert` say that the commit may ask, and with which flag it is made.
- **AC207l** `person`: the trial D-081 tells of is made again with this story. Of the 26 places known to be out of date the agents mend more than the 13 they did with the question alone; if they do not, the list or the reader is changed before ST208 is built. The places, the pages mended beside them, the dollars and the seconds go into D-081.
- **AC207g** `check`: the command has its page of the site.
- **AC207i** `test`: a page changed by hand, added, moved or taken away since the last search is found as it is now. A database that is missing, or of another version of Pinax's, is made anew.
- **AC207j** `test`: `pinax encrypt --lock` takes the database away before it locks, and a locked store has none. `git status` never shows it, and no commit or push holds it.

- **Size**: M: one command with two questions, and the reader its second answer is for; without the reader the list is long for the agent that asked, and without the list the reader has nothing to read. The lock and the commit change by a step each, a file taken away and a sentence of a refusal, and no rule of either does.
- **Risk**: high: it changes what a refused commit says, and adds to the declaration and to the folder an agent is connected by; and it keeps the pages' words in a file that locking must take away.
- **Agreed**: 2026-12-28, D-081; the two repairs of AC207k are a follow-up of ST206
- **Status**: open
- **Depends on**: ST206
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/commit.rs tests/tests/encrypt.rs tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/skill.rs tests/tests/manual.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Encryption; Commits; Store lifecycle (manual and versions); Views; Command line (composition root); Build and verification; Site
- **Commands**: `pinax find`, `pinax commit`, `pinax encrypt`, `pinax setup`, `pinax uninstall`

### ST208: `pinax find` finds a page that says it in other words

A person or an agent who asks in words the page does not use gets the page all the same, with nothing sent anywhere.

A small model on the computer turns each passage of a page into numbers that stand for what it means (D-081). They are kept in the store, one file a page under `.vectors/`, encrypted as every file is, with the model's name and, for each passage, the digest of the text its numbers were made from. The file is generated, as `index.md` is: no person or agent writes it, and a commit's message does not count it. The database of ST207 holds what a search needs of them. The store's format stays 23.

- **AC208a** `test`: `pinax find` and `pinax find --changed` put together what the words find and what the meaning finds. In an invented store, a question that shares no word with a live project's page has that page among its first three, where the words alone do not find it; a page that holds the exact words asked for stays among the first three.
- **AC208b** `test`: `pinax commit`, and a change made in the web app or taken back there, write the file of each page they commit in the same commit, whose message does not count it, making anew the numbers of the passages whose text has changed and of no other. A page moved or gone takes its file along. Numbers whose digest is no passage of their page as it stands, or that are of another model, are not used.
- **AC208c** `test`: `pinax sync` makes the numbers that are missing, in its one commit, and changes no page for it: its `--dry-run` says for how many pages, and a second run makes none. In a clone of the store a search uses the numbers that came with it and makes none of those again.
- **AC208j** `test`: a search makes itself whatever numbers are missing, of a page changed and not yet committed or of a store never synced, keeps them in the database and writes no file of the store: the next search makes none. When they are of more than twenty passages it says on stderr how many pages it reads for the first time.
- **AC208d** `test`: the manual names `.vectors/` among what Pinax generates and nobody edits.
- **AC208e** `check`: the model comes with Pinax, in the package Nix builds and in each release's archive, and an installed Pinax always has it: nothing asks for it, fetches it or turns it off, and no command reaches the network for it. Its file is pinned by its SHA-256 and the build fails on another. The trial of a release, which runs before it is published, finds a page that says it in other words.
- **AC208f** `test`: the same store, model and clock give the same bytes on one computer, in the files and in what `find` prints, whichever command made the numbers.
- **AC208g** `person`: on a store in use, a search, a commit of one changed passage and the first sync are timed, and the search and the commit against the version before; the figures go into D-081.
- **AC208k** `check`: the CPU of the black-box tests that ask nothing of meaning stays within the loop's `checkTime` threshold of what it was. What is asked of meaning is asked of the real model.
- **AC208l** `test`: `PINAX_MODEL` names another model's file, read by the same code in place of the one Pinax carries, and is said on stderr when in force. It counts only with `PINAX_NOW`, whose refusals of the default store and of a commit no store opted in to so hold for both: without it, or with a file that is missing or is no model, every command is refused (BadValue), exit 1. The glossary's test seam and AGENTS.md's rule 6 name both.

- **Design**: none: a change made in the app is kept as before, and no screen changes
- **Size**: M: a search by meaning with its numbers on one computer alone would be seen apart, but it would build a place to keep them that the next story takes away. No rule of Commits, Store lifecycle or Web changes: each writes one more generated file, which Search makes, as they write the others.
- **Risk**: high: it changes what a commit holds and what a sync writes, and what every installation carries.
- **Agreed**: 2026-12-28, D-081
- **Status**: open
- **Depends on**: ST207
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/commit.rs tests/tests/sync.rs tests/tests/mv.rs tests/tests/web_change.rs tests/tests/manual.rs tests/tests/install.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Commits; Store lifecycle (manual and versions); Views; Web; Command line (composition root); Build and verification; Site
- **Commands**: `pinax find`, `pinax commit`, `pinax mv`, `pinax sync`
