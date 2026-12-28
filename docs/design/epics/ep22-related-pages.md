# EP22: What a store knows is found, and kept in step

## When it is done

An agent that is about to advise sees what the store holds on the subject, the live projects first, though no page links to it and the words differ. An agent that files a changed fact finds the pages that still say the old thing, and mends them in the same commit.

## Acceptance criteria

- **AC1** `person`: on a store in use, an agent asked to run checks on a CI service that has a live project names that project, its plan and how old its information is, before it advises.
- **AC2** `person`: a changed fact filed there leaves no live page that states the old one as current.

## Stories

### ST209: A command reads the store's pages once

`pinax q`, `links`, `check`, `day`, `health` and `review` print what they print today, and none of them reads a page's file twice in one run.

Today each part of `check` and of the briefing reads the pages for itself, and each page's path is resolved from the root of the disk anew. On a store of 217 pages (2026-12-28) `day` opened 1,067 files where 434 differ, `check` 1,072 where 402 do, and `day` asked 12,092 times where a path leads, of 485 paths; they took 43 and 51 ms, and `q`, which opens each page once and resolves each path anew, 16. The repeated work grows with the store, and every session starts with `health`. It was asked for on 2026-12-28: a command loads the pages into memory once and works from that. A page that is a link to a file outside the store is left out as it is now.

- **AC209a** `check`: the black-box tests that hold what these commands print and refuse pass unchanged.
- **AC209b** `person`: on a store in use, traced as above, each of the six opens no page's file twice and resolves no folder more than once, and `q`, `day` and `check` each take less time than before on the same machine; the times go into D-081.

- **Refactor**: keeps every output, exit status and refusal of these commands; deletes the second and later readings of a page within a run and the resolving of each page's whole path
- **Size**: M: one reading handed to every part that reads pages for itself; the parts are in many contexts, but none of their rules changes, and half of them handed it would leave two ways to read a page.
- **Risk**: high: the rules of the gate and the look at what is still encrypted are given their pages by it.
- **Status**: open
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/query.rs tests/tests/links.rs tests/tests/links_to.rs tests/tests/check.rs tests/tests/encryption_rules.rs tests/tests/evidence.rs tests/tests/capture.rs tests/tests/state_lint.rs tests/tests/day.rs tests/tests/health.rs tests/tests/review.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Links; Gate; Encryption; Attention (day, health, review); Capture; Meetings and reviews; File system adapter; Command line (composition root)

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
- **Status**: open
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/commit.rs tests/tests/where.rs tests/tests/session_hooks.rs tests/tests/manual.rs tests/tests/skill.rs tests/tests/mv.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Kernel; Commits; Store lifecycle (manual and versions); Workspaces; Command line (composition root); Site
- **Commands**: `pinax commit`, `pinax where`, `pinax session-start`

### ST207: `pinax find` says which pages speak of something, the live ones first

An agent or a person gives a sentence and gets the pages that speak of it, each with the lines that do; an agent that changed a fact gets the pages that may still say the old one, and a small reader to go through them.

What is searched is every page of the store, its title, summary and body: not `raw/`, the log, the manual, nor the generated files. The words are kept in one database in the repository's own folder, `.git/pinax/find-v1.db`, on this computer alone: never committed, never sent. Each search reads the pages, sets them against what the database last saw of each, and brings in the ones that differ, so an old copy never answers. A word is found in its other forms (`removed` finds `removing`), whatever its case and accents, and a page need not hold every word given. This order is the command's own; the web app's box keeps its order (D-049).

- **AC207a** `test`: `pinax find <words>…` prints two groups, each of at most ten pages, `--limit N` another number for both, and each left out when empty. `Records` are the meetings and other events, the digests, and every page that is finished, dropped or in `archive/`; `Current` is every other page, whatever its kind and status, and comes first. In each group the page that speaks most of the words comes first; a goal, initiative, project or area that is active or blocked comes before a page of another kind or status that speaks of them as much. So of three pages that hold the words alike, an active project, a planned one and a meeting, the first two are `Current` in that order, and the meeting is in `Records`. A page is `[[<page>]] <title> · <status> · updated <date>`, then up to three lines `  <line number>: <text>`, the passages nearest to the words, each cut at 240 characters; one that is active or blocked then has `  next: <next>`, and `  check: <links>` with what its `Tracker` names. Nothing found is `nothing found`, exit 0; no words is a usage error, exit 2.
- **AC207b** `test`: `pinax find --changed <page> <words>…` prints, for a fact just changed on `<page>`, the pages to look at: the first twenty of that search without `<page>` and without `Records`, then each page not among them, no more of `Records`, that `<page>` links to or that links to it, and its parent. Each says why it is there: `found`, `linked` or `parent`. `--limit` changes the twenty alone. A `<page>` that is none is refused as `pinax links --to` refuses it.
- **AC207c** `test`: an evidence page and a review page about a person are in neither list; when one would be, a last line says how many were left out, with no name.
- **AC207d** `test`: `--json` prints the same view as a contract of its own, `pinax.find/1`, with each passage's line number. The same store and clock give the same bytes.
- **AC207e** `test`: the refusal of AC206a names `pinax find --changed <page> "<the new fact, and what it replaces>"` in place of the search by hand, and so does the manual.
- **AC207f** `test`: `pinax setup` and the Home Manager module put a reader in Claude Code's folder, an agent on the smallest model whose only tool is reading files. The skill says to give it at most twelve pages at a time, that the agent who asked decides what to mend, and that an agent with no such reader reads the pages itself. `--remove` and `pinax uninstall` take it away as they do the folder's other files.
- **AC207h** `person`: on a store in use, the reader is given a changed fact, what it replaces and the list: it names the pages, the lines and the exact words that are no longer so, marks what it is not sure of, and changes nothing.
- **AC207g** `check`: the command has its page of the site.
- **AC207i** `test`: a page changed by hand, added, moved or taken away since the last search is found as it is now. A database that is missing, or of another version of Pinax's, is made anew.
- **AC207j** `test`: `pinax encrypt --lock` takes the database away before it locks, and a locked store has none. `git status` never shows it, and no commit or push holds it.

- **Size**: M: one command with two questions, and the reader its second answer is for; without the reader the list is long for the agent that asked, and without the list the reader has nothing to read. The lock and the commit change by a step each, a file taken away and a sentence of a refusal, and no rule of either does.
- **Risk**: high: it changes what a refused commit says, and adds to the declaration and to the folder an agent is connected by; and it keeps the pages' words in a file that locking must take away.
- **Status**: open
- **Depends on**: ST206
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/commit.rs tests/tests/encrypt.rs tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/skill.rs tests/tests/manual.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Encryption; Commits; Store lifecycle (manual and versions); Views; Command line (composition root); Build and verification; Site
- **Commands**: `pinax find`, `pinax commit`, `pinax encrypt`, `pinax setup`, `pinax uninstall`

### ST208: `pinax find` finds a page that says it in other words

A person or an agent who asks in words the page does not use gets the page all the same, with nothing sent anywhere.

A small model on the computer turns each passage of a page into numbers that stand for what it means (D-081). They are kept in the database of ST207, with the page's words, and go with it when the store is locked. Nothing a commit or a sync writes changes.

- **AC208a** `test`: with the model there, `pinax find` and `pinax find --changed` put together what the words find and what the meaning finds. In an invented store, a question that shares no word with a live project's page has that page among its first three, where the words alone do not find it; a page that holds the exact words asked for stays among the first three.
- **AC208b** `test`: what follows a commit of Pinax's, a sync's too, makes the numbers of the pages that have none for their text, as `hooks.warm` says it does for the activity cache: `detach` in a process of its own, `inline` before it returns, `off` never. `pinax find --warm`, with no words, makes them all and says how many pages it did; run again it says none, exit 0. One that starts while another makes them says that another run is making them and leaves it to that one, exit 0. Without the model it says so and how to get it, exit 1.
- **AC208c** `test`: a search makes the missing numbers itself when they are of at most twenty passages. Past that, the pages without them are found by their words, and one line on stderr says how many they are and names `pinax find --warm`.
- **AC208d** `test`: without the model no commit, sync or search is refused, and `pinax find` answers from the words, with one line on stderr that says so and how to get the model.
- **AC208e** `test`: the package Nix builds brings the model. Elsewhere `pinax setup` offers it with a question of its own, saying its size and where it comes from; a no is `the model was not taken`, exit 0. `--yes` does not take it, and, as with no terminal, says that it is not there and names `pinax setup --model`, which takes it without asking; the exit is what it is without this line. `pinax setup --model-file FILE` takes it from a file on the computer and reaches no network. A download that fails is `left out: <why>`, exit 1. A file whose SHA-256 is not the one Pinax was built with is refused (BadValue), exit 1, and not kept. A model that is in place is not asked for again. `pinax setup --remove` and `pinax uninstall` take it away. No other command reaches the network for it, and no word of a store leaves the computer.
- **AC208i** `test`: what `hooks.warm` is said to do, in `pinax config`, the manual and the site's reference, names the numbers too.
- **AC208f** `test`: the same store, model and clock give the same bytes in what `find` prints, whether the numbers were made by the search, after a commit or by `--warm`.
- **AC208g** `person`: on a store in use, a search is timed with the model and without, and the first `--warm` is timed; the figures go into D-081.
- **AC208h** `person`: on a machine without Nix, `pinax setup` downloads the model once, and a search there finds a page that says it in other words.

- **Size**: M: the numbers are of no use until a search reads them, and neither can be shown without the model that makes them.
- **Risk**: high: it adds to what follows a commit, and it adds a download.
- **Status**: open
- **Depends on**: ST207
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/find.rs tests/tests/config.rs tests/tests/hook_post_commit.rs tests/tests/sync.rs tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/install.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Commits; Configuration; Store lifecycle (manual and versions); Views; Command line (composition root); Build and verification; Site
- **Commands**: `pinax find`, `pinax commit`, `pinax sync`, `pinax setup`, `pinax uninstall`
