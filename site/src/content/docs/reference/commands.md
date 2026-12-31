---
title: Commands
description: Every pinax command, with its arguments and its flags.
---

<!-- Made by scripts/dev conform site-reference --write from what Pinax declares; checked by scripts/dev check. Never edit. -->

## `pinax`

A local-first second brain that coding agents keep

**Usage:** `pinax [OPTIONS] <COMMAND>`

**Subcommands:**

* `today` — Today's date (YYYY-MM-DD) on the clock this run uses: the authoritative "now", never inferred from the store
* `version` — The CLI's store format and the store's stamp (.pinax-version): exits 0 only when they are equal; with --stamp, writes the stamp
* `sync` — Mechanical template refresh: the fixed files, the manual and the missing scaffold brought up to this CLI's templates, the pages normalized, newly ignored files untracked and the index rebuilt, in one mechanical commit. --dry-run prints the plan
* `config` — The settings in force (pinax.toml, then this machine's local.toml): each value and where it came from
* `encrypt` — The store's encryption: its state (off, plain, locked or unlocked), why, and the remedy
* `normalize` — Repair-on-drift in place: rewrite pages' frontmatter canonically (synonyms, sorted tags, owner, references, scaffold dates) and fill empty .gitkeep files
* `links` — Lint the store's internal links (broken or ambiguous [[wikilinks]] are errors, relative markdown links warnings); with --to, list the pages that link to a page instead
* `check` — Validate the store (the gate): its configuration, every page's frontmatter, its links and PERSONAL.md; a locked or plain store fails
* `reindex` — Rebuild the generated files: index.md's generated region from the pages' frontmatter, and the "Where they appear" column of mocs/people.md and mocs/orgs.md; with --check, say what is stale instead; with --staged, rebuild them from the staged tree and stage them
* `q` — Structured query over frontmatter: the pages passing every filter given, soonest first (--due-within N, then due), as text rows or --json
* `find` — What speaks of some words, log and raw/ too; with --changed, the pages a change of a page may have left out of date
* `capture` — Write one file under raw/inbox/ (or '-' from stdin); with --title, a named raw file instead
* `log` — Prepend a dated entry to log.md (the date from the clock); with --for, list a page's entries instead
* `rotate-log` — Move log.md's older entries into log-archive/&lt;year>.md (mechanical), and print the commit line that commits them
* `new` — Create a schema-perfect page: its kind's body skeleton (or its shape's), its path printed
* `set` — Set one frontmatter field, coerced and validated: a page the write would break is refused
* `unset` — Remove one optional frontmatter field
* `done` — Mark a page done: its status, and its finished date unless it has one
* `milestone` — A page's milestones: add, reach, reopen or list them, each told by the code at the end of its line
* `tag` — Add and remove tags: pinax tag PAGE +a -b
* `mv` — Move or rename a page, rewriting the [[links]] to it store-wide; a note of raw/ leaves it only as an event page (--event)
* `commit` — Commit only the given paths (and the --log entry), with a message that names no page
* `activity` — The activity clock: each page's last substantive activity (a body or status change, a log entry naming it, an uncommitted change, else its created date) and its evidence
* `day` — The daily view: what to pick up, and what is due, quiet or over its limit (read-only; never fetches)
* `web` — Serve the day and its pages to this machine's browser: prints the address to open, which works once, and serves until interrupted. It writes only what you change there: a page's change is a commit, pushed as any commit is, and so is a task added, finished, opened again, dated or put under a page; the day, a page or a task can also start an agent (web.agent) in hc, which works in the store as you do
* `health` — Store vitals and workload tokens; exit 1 when something needs attention (2 on an internal error)
* `notify` — Reminders of what the store needs: --show shows one when it is due, which a timer runs (`pinax setup` starts it); --claim says whether a slot is due (exit 0 and claims it, 3 not due or disabled, 1 error); --status shows the schedule, the last claimed slot and the next one
* `review` — The read-only briefing: goals, horizon, focus, blocked, overdue, quiet and the store's upkeep; with --since, what moved in the last N days
* `hooks` — The commit gate's git hooks: with --install, write them and pin this store's core.hooksPath; otherwise (or with --check) say whether git runs them, repairing nothing
* `hook` — What the pre-push hook's shim runs, on the repository git runs it in
* `init` — Make a new encrypted store: its manual and files, a git repository on main, git-crypt's key (encrypted to a GPG key, locked with a password with --password, or symmetric with --no-gpg), the filter, the stamp and the hooks; nothing is committed
* `clone` — Clone a store, install its hooks, then unlock it (--key-file) or say how
* `setup` — Connect your agents to the store: the skill and the hook that tells a session of it, in one folder for each (Claude Code's, and Antigravity's where it is on this machine). And start the reminders: a timer that looks whether one is due. And add the Pinax app to your menu, on Linux and on a Mac, but for who installed Pinax with Nix: it downloads Electron. Says what it would write and asks, for each of the three; with --remove, takes away what it wrote. Run it again after an update
* `uninstall` — Take Pinax off this machine: what `pinax setup` wrote, its record of the reminders shown and of the newest Pinax it saw, what its installer wrote in your shells' settings and beside them, and the program last. Says what it would take away and asks. It takes off only a Pinax the installer put there; no store is changed, and your local.toml stays
* `session-start` — What an agent's hook runs as a session starts: the store's health, that reports of Pinax are wanted where a person said so, and the page its folder belongs to, in the form that agent reads, from the hook's input on stdin; exit 0 whatever came of it
* `where` — Which page this folder's work belongs to: its workspace (normalised remote, root commit or path from the home) and whether a page tracks it, workspaces.md ignores or snoozes it, or it is undecided; with --hook, what a session starting there is told
* `track` — Claim this repository or folder for a page: its workspace added to the page's repos
* `ignore` — Never ask about this repository or folder again (workspaces.md)
* `snooze` — Ask about this repository or folder again later: in --days N days (30 by default; workspaces.md)
* `meet` — A meeting of a 1:1 or group series: create or refresh its page (open topics carried, promises listed)
* `evidence` — Prepend one evidence line to a person's (or your own) evidence page; --list [--json] reads a subject's evidence (pinax.evidence/1)
* `perf` — Performance reviews: gather a review's evidence, list the reviews, create the next one
* `task` — Your tasks, kept in the store: add, list, show, change, finish or reopen
* `report` — What went wrong with Pinax: what agents wrote down of it in this store, the newest first. They write one (fault, wish or around) where a person turned it on with --on; done takes one away. A report is sent nowhere

**Options:**

* `--store <PATH>` — The store for this run (before the verb), as PINAX_DIR sets it; wins over PINAX_DIR, which wins over `store` in this machine's local.toml.

   Taken as given, an empty value included: an empty one is refused (`--store needs a path`, exit 1).



## `pinax today`

Today's date (YYYY-MM-DD) on the clock this run uses: the authoritative "now", never inferred from the store

**Usage:** `pinax today`



## `pinax version`

The CLI's store format and the store's stamp (.pinax-version): exits 0 only when they are equal; with --stamp, writes the stamp

**Usage:** `pinax version [OPTIONS]`

**Options:**

* `--stamp` — Write the stamp: .pinax-version, at the format this CLI writes



## `pinax sync`

Mechanical template refresh: the fixed files, the manual and the missing scaffold brought up to this CLI's templates, the pages normalized, newly ignored files untracked and the index rebuilt, in one mechanical commit. --dry-run prints the plan

**Usage:** `pinax sync [OPTIONS]`

**Options:**

* `--dry-run` — Print the plan, change nothing



## `pinax config`

The settings in force (pinax.toml, then this machine's local.toml): each value and where it came from

**Usage:** `pinax config [OPTIONS]`

**Options:**

* `--page <PAGE>` — The resolution chain of one page's settings
* `--check` — Validate pinax.toml and local.toml: every error on stderr, exit 1 on any
* `--json` — The settings in force as JSON
* `--defaults` — Print the scaffold: every store key and its default, commented out (a new store's pinax.toml)



## `pinax encrypt`

The store's encryption: its state (off, plain, locked or unlocked), why, and the remedy

**Usage:** `pinax encrypt [OPTIONS] <--status|--unlock|--lock|--password|--verify-key|--repoint|--deep>`

**Options:**

* `--status` — Unlocked, locked or plain, why, and the remedy
* `--unlock` — Install the key (from --key-file, the one here, a linked worktree's main checkout, the store's GPG recipients through gpg, or its password, asked for at the terminal) and decrypt the working files
* `--lock` — Make the working tree ciphertext again and remove the key from this checkout
* `--password` — Give the store a password that opens it, or another in its place, asked for at the terminal; its GPG keys stay
* `--verify-key` — Check that each GPG recipient of the store decrypts to this checkout's key
* `--repoint` — Point the git-crypt filter at git-crypt by its absolute path again, and require it
* `--deep` — The state, then the gate's findings over every ref's history (P1) and the attribute sources (G5)
* `--json` — With --status or --deep: as JSON
* `--key-file <F>` — With --unlock: the git-crypt key file to unlock with



## `pinax normalize`

Repair-on-drift in place: rewrite pages' frontmatter canonically (synonyms, sorted tags, owner, references, scaffold dates) and fill empty .gitkeep files

**Usage:** `pinax normalize [PATHS]...`

**Arguments:**

* `<PATHS>` — The files to normalize, from the working directory; none: every page, and every empty .gitkeep



## `pinax links`

Lint the store's internal links (broken or ambiguous [[wikilinks]] are errors, relative markdown links warnings); with --to, list the pages that link to a page instead

**Usage:** `pinax links [OPTIONS]`

**Options:**

* `--to <PAGE>` — List the pages linking to PAGE (a slug or a path) instead of linting
* `--strict` — Relative markdown links (warnings) fail the lint too
* `--json` — The lint's errors and warnings as JSON; with --to, the pinax.links/1 document



## `pinax check`

Validate the store (the gate): its configuration, every page's frontmatter, its links and PERSONAL.md; a locked or plain store fails

**Usage:** `pinax check [OPTIONS] [PATHS]...`

**Arguments:**

* `<PATHS>` — The pages to check, from the working directory; none: every page, then the store's links and PERSONAL.md

**Options:**

* `--staged` — Judge the staged tree, what the commit records: the commit gate
* `--strict` — Warnings fail the check too
* `--commit-msg <FILE>` — G6 only: the commit message in FILE is a generated one
* `--pre-push <REMOTE>` — P1: what git's pre-push lines on stdin would send to REMOTE (the pre-push hook)



## `pinax reindex`

Rebuild the generated files: index.md's generated region from the pages' frontmatter, and the "Where they appear" column of mocs/people.md and mocs/orgs.md; with --check, say what is stale instead; with --staged, rebuild them from the staged tree and stage them

**Usage:** `pinax reindex [OPTIONS]`

**Options:**

* `--check` — Write nothing: exit 1, naming the stale files, when reindex would change any
* `--staged` — Regenerate from the staged tree and stage the result, as every commit of Pinax's does: other sessions' unsaved pages stay out



## `pinax q`

Structured query over frontmatter: the pages passing every filter given, soonest first (--due-within N, then due), as text rows or --json

**Usage:** `pinax q [OPTIONS]`

**Options:**

* `--status <STATUS>`

  Possible values: `idea`, `planned`, `active`, `blocked`, `done`, `archived`

* `--kind <KIND>`

  Possible values: `goal`, `initiative`, `project`, `area`, `resource`, `moc`

* `--tag <TAG>` — An item of `tags` (a part of `tags` written as text)
* `--overdue` — Due before today and not done
* `--due-before <YYYY-MM-DD>` — Due before DATE and not done (compared as text: `2027` is before `2027-01-01`)
* `--due-within <DAYS>` — Dated today through DAYS from now (a due date or an unticked dated milestone), soonest first; overdue and done are left out
* `--attention <ATTENTION>`

  Possible values: `focus`, `tracking`

* `--unverified <DAYS>` — Live work not verified within DAYS (default: ever)
* `--stale <DAYS>` — Live work with no activity for more than DAYS (the activity clock: body, status and log, not stamps; add --all for every kind)
* `--all` — With --stale, don't restrict to live work
* `--under <PAGE>` — Only pages whose parent chain reaches PAGE (an area's goals, their projects, and those projects' children)
* `--json` — The rows as JSON: a list, one object a page (its reference, its slug and the frontmatter fields a list shows)



## `pinax find`

What speaks of some words, log and raw/ too; with --changed, the pages a change of a page may have left out of date

**Usage:** `pinax find [OPTIONS] <WORDS>...`

**Arguments:**

* `<WORDS>` — What to look for: a word is found in its other forms, and a page need not hold them all

**Options:**

* `--changed <PAGE>` — The pages a change of PAGE (a slug or a path) may have left out of date, each with why: the words find it (20 at most), it links to PAGE or PAGE to it, or it is PAGE's parent. What is over or dated is left out
* `--limit <N>` — How many at most: in each group (when not given, 10 of Current, 5 of Records and 5 of Sources), or with --changed, of the pages the words find (20)
* `--json` — The same as the pinax.find/2 document



## `pinax capture`

Write one file under raw/inbox/ (or '-' from stdin); with --title, a named raw file instead

**Usage:** `pinax capture [OPTIONS] [TEXT]`

**Arguments:**

* `<TEXT>` — The capture, or '-' to read stdin

**Options:**

* `--text <TEXT>` — The capture as an option (for a caller that cannot use stdin)
* `--title <SLUG>` — Write raw/YYYY-MM-DD-SLUG.md instead of an inbox capture (a source file a digest may pin; --about is its only other option)
* `--about <REF>` — The page the capture is about: written as `about: [[<page>]]`
* `--item <ITEM>` — The item it is about (a path, task:&lt;id>, …); a task's page is what it is about when --about is not given



## `pinax log`

Prepend a dated entry to log.md (the date from the clock); with --for, list a page's entries instead

**Usage:** `pinax log [OPTIONS] [MESSAGE]`

**Arguments:**

* `<MESSAGE>` — The entry: `- <today> — MESSAGE`

**Options:**

* `--for <PAGE>` — List the entries of log.md and its archives that link to PAGE (a slug or a path) instead of writing one



## `pinax rotate-log`

Move log.md's older entries into log-archive/&lt;year>.md (mechanical), and print the commit line that commits them

**Usage:** `pinax rotate-log [OPTIONS]`

**Options:**

* `--threshold <LINES>` — Rotate only when log.md is longer than LINES

  Default value: `400`
* `--keep <N>` — The newest entries to keep in log.md

  Default value: `150`
* `--force` — Rotate even within the threshold



## `pinax new`

Create a schema-perfect page: its kind's body skeleton (or its shape's), its path printed

**Usage:** `pinax new [OPTIONS] <KIND> [SLUG]`

**Arguments:**

* `<KIND>`

  Possible values: `goal`, `initiative`, `project`, `area`, `resource`, `moc`

* `<SLUG>` — The page's slug; it may carry directories (scripts/deploy)

**Options:**

* `--title <TITLE>`
* `--status <STATUS>`

  Possible values: `idea`, `planned`, `active`, `blocked`, `done`, `archived`

* `--attention <ATTENTION>`

  Possible values: `focus`, `tracking`

* `--summary <SUMMARY>`
* `--next <NEXT>` — The single next concrete move
* `--due <DUE>`
* `--horizon <HORIZON>` — Goals only: how far ahead the goal reaches (default quarter)

  Possible values: `quarter`, `half`, `year`

* `--parent <PARENT>`
* `--tags <TAGS>` — Comma-separated
* `--person` — A person page (resource + tags:[person], person skeleton)
* `--org` — An organisation page (resource + tags:[org]; mocs/orgs.md)
* `--event` — A dated note you wrote for yourself (resource + tags:[event]; the file name gets today's date; default status done)
* `--digest-of <RAW_FILE>` — The compiled reading of a raw/ file (resource + tags:[digest], source + sha256 pinned)
* `--series` — A recurring 1:1 or group meeting (resource + tags:[series], a neutral ID for its name; needs --with)
* `--with <P>` — With --series: the person, or a comma list of people, it is with
* `--cadence <CADENCE>` — With --series: how often it meets, Nd, Nw or Nm
* `--grace-days <N>` — With --series: days it may run past its next meeting before it is overdue
* `--task-tag <TAG>` — With --series: the tag of the tasks that belong to it
* `--evidence` — The dated lines collected about you, or with --subject a person (resource + tags:[evidence]; a neutral ID for a person's)
* `--subject <P>` — With --evidence or --perf-review: who it is about, a person page or me (the default)
* `--perf-review` — A performance review (resource + tags:[perf-review], one per review date: needs --due; a neutral ID for a person's, with --subject)



## `pinax set`

Set one frontmatter field, coerced and validated: a page the write would break is refused

**Usage:** `pinax set <PAGE> <FIELD> <VALUE>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<FIELD>` — A settable field of the registry
* `<VALUE>` — Its value (it may start with a dash); `today` for a date field



## `pinax unset`

Remove one optional frontmatter field

**Usage:** `pinax unset <PAGE> <FIELD>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<FIELD>` — The field to remove: any but a required one



## `pinax done`

Mark a page done: its status, and its finished date unless it has one

**Usage:** `pinax done <PAGE>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root



## `pinax milestone`

A page's milestones: add, reach, reopen or list them, each told by the code at the end of its line

**Usage:** `pinax milestone <COMMAND>`

**Subcommands:**

* `add` — Add one to a goal, an initiative, a project or an area, in the order of the dates; its code is printed
* `done` — Tick one that is reached
* `reopen` — Untick one that is not reached after all
* `list` — A page's milestones, in the page's order, each with its code; with no page, each that is not reached of every page that is not over, by date



### `pinax milestone add`

Add one to a goal, an initiative, a project or an area, in the order of the dates; its code is printed

**Usage:** `pinax milestone add <PAGE> <YYYY-MM-DD> <TEXT>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<YYYY-MM-DD>` — The day it is due
* `<TEXT>` — What is reached then, on one line



### `pinax milestone done`

Tick one that is reached

**Usage:** `pinax milestone done <PAGE> <CODE>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<CODE>` — The milestone: the code at the end of its line, with its ^ or without



### `pinax milestone reopen`

Untick one that is not reached after all

**Usage:** `pinax milestone reopen <PAGE> <CODE>`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<CODE>` — The milestone: the code at the end of its line, with its ^ or without



### `pinax milestone list`

A page's milestones, in the page's order, each with its code; with no page, each that is not reached of every page that is not over, by date

**Usage:** `pinax milestone list [OPTIONS] [PAGE]`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root. Every page that is not over when not given

**Options:**

* `--json` — The document (pinax.milestones/2)



## `pinax tag`

Add and remove tags: pinax tag PAGE +a -b

**Usage:** `pinax tag <PAGE> [CHANGES]...`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<CHANGES>` — The changes: +tag to add, -tag to remove



## `pinax mv`

Move or rename a page, rewriting the [[links]] to it store-wide; a note of raw/ leaves it only as an event page (--event)

**Usage:** `pinax mv [OPTIONS] <PAGE> [DEST]`

**Arguments:**

* `<PAGE>` — The page: a slug, or a path from the store's root
* `<DEST>` — Where it goes: &lt;bucket>/&lt;slug> (e.g. archive/foo); .md optional

**Options:**

* `--event` — Adopt a note you wrote for yourself, mis-filed in raw/, as an event page
* `--parent <P>` — With --event: the page it serves
* `--neutral` — Give a readable sensitive page (a series, its meetings, a review or evidence about a person) its neutral ID



## `pinax commit`

Commit only the given paths (and the --log entry), with a message that names no page

**Usage:** `pinax commit [OPTIONS] [PATHS]...`

**Arguments:**

* `<PATHS>` — The files this session wrote or moved (both sides of a move)

**Options:**

* `-m`, `--message <MESSAGE>` — The commit message; without it one is generated from the staged paths (`projects: 2 files, log`), naming no page
* `--log <ENTRY>` — This session's log.md entry (dated from the clock), committed without anyone else's uncommitted entries
* `--paths-from-stdin` — Read NUL-separated store paths from stdin and make one commit of them
* `--checked` — You looked for what other pages still say of a change of where a live page stands (its status, summary, next step or current state), and mended it: without this or --same-facts such a commit is refused
* `--same-facts` — No fact changed that another page could repeat, as when the words alone are better: commit it without looking



## `pinax activity`

The activity clock: each page's last substantive activity (a body or status change, a log entry naming it, an uncommitted change, else its created date) and its evidence

**Usage:** `pinax activity [OPTIONS]`

**Options:**

* `--warm` — Build the activity cache in full (no time budget)
* `--json` — The clock's state and each page's date and evidence as JSON



## `pinax day`

The daily view: what to pick up, and what is due, quiet or over its limit (read-only; never fetches)

**Usage:** `pinax day [OPTIONS]`

**Options:**

* `--json` — The pinax.day/3 document
* `--full` — Every section, not just the pick list
* `--no-tasks` — Do not read the tasks



## `pinax web`

Serve the day and its pages to this machine's browser: prints the address to open, which works once, and serves until interrupted. It writes only what you change there: a page's change is a commit, pushed as any commit is, and so is a task added, finished, opened again, dated or put under a page; the day, a page or a task can also start an agent (web.agent) in hc, which works in the store as you do

**Usage:** `pinax web [OPTIONS]`

**Options:**

* `--port <N>` — The port to serve at, from 1 to 65535 (default: a free one each run). On a computer other people use too, keep the default: one of them can serve a fixed port first and leave a page in your browser that takes the next run's key



## `pinax health`

Store vitals and workload tokens; exit 1 when something needs attention (2 on an internal error)

**Usage:** `pinax health [OPTIONS]`

**Options:**

* `--stale <DAYS>` — Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each page's own)
* `--no-fetch` — Skip the remote ahead/behind check's fetch
* `--json` — The pinax.health/2 document
* `--class <CLASS>` — Only tokens of this class

  Possible values: `store`, `workload`

* `--hook` — The SessionStart text: store lines, one Workload line, the PERSONAL.md pointer
* `--notify` — Every token, workload first, for a notification (with notify.repeat = change: only when a token or a count changed, new ones marked `new:`)



## `pinax notify`

Reminders of what the store needs: --show shows one when it is due, which a timer runs (`pinax setup` starts it); --claim says whether a slot is due (exit 0 and claims it, 3 not due or disabled, 1 error); --status shows the schedule, the last claimed slot and the next one

**Usage:** `pinax notify <--claim|--status|--show> [-- <COMMAND>...]`

**Arguments:**

* `<COMMAND>` — With --show: the command that shows the message in the desktop's place, given it as its last argument

**Options:**

* `--claim` — Exit 0 and claim the slot when one is due, 3 when none is
* `--status` — The schedule, the last claimed slot and the next one
* `--show` — Claim the slot when one is due, and show what the store needs as a notification of the desktop



## `pinax review`

The read-only briefing: goals, horizon, focus, blocked, overdue, quiet and the store's upkeep; with --since, what moved in the last N days

**Usage:** `pinax review [OPTIONS]`

**Options:**

* `--since <DAYS>` — Window mode: what moved in the last DAYS (at most a century)
* `--stale <DAYS>` — Gone-quiet threshold for every page, overriding pinax.toml and the pages' own `quiet_days` (default: each page's own)
* `--log <N>` — How many log entries to show

  Default value: `5`
* `--json`



## `pinax hooks`

The commit gate's git hooks: with --install, write them and pin this store's core.hooksPath; otherwise (or with --check) say whether git runs them, repairing nothing

**Usage:** `pinax hooks [OPTIONS]`

**Options:**

* `--install` — Write each hook's shim and pin this store's core.hooksPath to the hooks directory, then check them
* `--check` — Say whether git runs the hooks, naming every problem; repair nothing



## `pinax hook`

What the pre-push hook's shim runs, on the repository git runs it in

**Usage:** `pinax hook <NAME> [REST]...`

**Arguments:**

* `<NAME>` — pre-push
* `<REST>` — git's arguments to the hook: the remote and its URL



## `pinax init`

Make a new encrypted store: its manual and files, a git repository on main, git-crypt's key (encrypted to a GPG key, locked with a password with --password, or symmetric with --no-gpg), the filter, the stamp and the hooks; nothing is committed

**Usage:** `pinax init [OPTIONS] [DIR]`

**Arguments:**

* `<DIR>` — Where to make the store (absent: the store this run names); nothing may be there but an empty directory

**Options:**

* `--gpg-key <K>` — The GPG key git-crypt encrypts the store's key to, passed to `git-crypt add-gpg-user` as given; without it, git's user.signingkey, when git signs with GPG
* `--no-gpg` — No GPG recipient: the store's key stays symmetric, for you to export yourself (git-crypt export-key)
* `--password` — No GPG recipient: a password opens the store, six words chosen at random or your own, asked for at the terminal



## `pinax clone`

Clone a store, install its hooks, then unlock it (--key-file) or say how

**Usage:** `pinax clone [OPTIONS] <URL> [DIR]`

**Arguments:**

* `<URL>` — The store's repository, as git clone takes it (a path is read from the working directory)
* `<DIR>` — Where to clone it (absent: the store this run names); nothing may be there but an empty directory

**Options:**

* `--key-file <F>` — Unlock the clone with this exported git-crypt key; without it, the clone stays locked and the next step is printed



## `pinax setup`

Connect your agents to the store: the skill and the hook that tells a session of it, in one folder for each (Claude Code's, and Antigravity's where it is on this machine). And start the reminders: a timer that looks whether one is due. And add the Pinax app to your menu, on Linux and on a Mac, but for who installed Pinax with Nix: it downloads Electron. Says what it would write and asks, for each of the three; with --remove, takes away what it wrote. Run it again after an update

**Usage:** `pinax setup [OPTIONS]`

**Questions:**

* `Write this?`
* `Start the reminders?`
* `Add the Pinax app to your menu?`
* `Bring the Pinax app up to date?`
* `Take this away?`
* `Take the reminders away?`
* `Take the app away?`

**Options:**

* `--remove` — Take away what `pinax setup` wrote, and nothing else
* `--yes` — Do it without asking. It does not add the Pinax app unless `--app` says so, since that downloads Electron; it brings one that is there up to date
* `--app` — Add the Pinax app to your menu, or bring it up to date, without asking about it. It downloads Electron from its makers. The rest is asked as ever, unless `--yes` is there too
* `--no-reminders` — Leave the reminders as they are, without asking: they are neither started nor taken away
* `--updated-from <VERSION>` — Bring what `pinax setup` wrote up to date after Pinax was updated from this version, and add nothing. It asks nothing. The page of `pinax web` does this when it updates Pinax



## `pinax uninstall`

Take Pinax off this machine: what `pinax setup` wrote, its record of the reminders shown and of the newest Pinax it saw, what its installer wrote in your shells' settings and beside them, and the program last. Says what it would take away and asks. It takes off only a Pinax the installer put there; no store is changed, and your local.toml stays

**Usage:** `pinax uninstall [OPTIONS]`

**Options:**

* `--yes` — Do it without asking



## `pinax session-start`

What an agent's hook runs as a session starts: the store's health, that reports of Pinax are wanted where a person said so, and the page its folder belongs to, in the form that agent reads, from the hook's input on stdin; exit 0 whatever came of it

**Usage:** `pinax session-start <AGENT>`

**Arguments:**

* `<AGENT>` — The agent whose hook this is

  Possible values: `claude-code`, `antigravity`




## `pinax where`

Which page this folder's work belongs to: its workspace (normalised remote, root commit or path from the home) and whether a page tracks it, workspaces.md ignores or snoozes it, or it is undecided; with --hook, what a session starting there is told

**Usage:** `pinax where [OPTIONS]`

**Options:**

* `--dir <D>` — The folder to resolve (default: the working directory)
* `--json` — The workspace and its state as JSON
* `--hook` — What a session here should be told, or nothing (for a harness's session-start wrapper; never fails)
* `--session <HARNESS:ID>` — With --hook: the session's reference, for filing it later
* `--all` — Every tracked, ignored and snoozed workspace



## `pinax track`

Claim this repository or folder for a page: its workspace added to the page's repos

**Usage:** `pinax track [OPTIONS] <PAGE>`

**Arguments:**

* `<PAGE>` — The page that claims the workspace

**Options:**

* `--dir <D>` — The folder (default: the working directory)
* `--subdir` — Only this subfolder of the repository (repo//path)



## `pinax ignore`

Never ask about this repository or folder again (workspaces.md)

**Usage:** `pinax ignore [OPTIONS]`

**Options:**

* `--dir <D>` — The folder (default: the working directory)
* `--subdir` — Only this subfolder of the repository (repo//path)



## `pinax snooze`

Ask about this repository or folder again later: in --days N days (30 by default; workspaces.md)

**Usage:** `pinax snooze [OPTIONS]`

**Options:**

* `--dir <D>` — The folder (default: the working directory)
* `--subdir` — Only this subfolder of the repository (repo//path)
* `--days <N>` — How many days until a session asks again

  Default value: `30`



## `pinax meet`

A meeting of a 1:1 or group series: create or refresh its page (open topics carried, promises listed)

**Usage:** `pinax meet [OPTIONS] [REFERENCE]`

**Arguments:**

* `<REFERENCE>` — A series ID, or the person a 1:1 series is with

**Options:**

* `--date <YYYY-MM-DD|today>` — The meeting's date (default: today; with --topic, the next meeting)
* `--topic <TEXT>` — Add a topic to the series' next meeting (the earliest planned page, else the date its cadence gives; created when it does not exist)
* `--prep` — Read only: last and next, what moved since the last meeting, open topics, promises, last decisions
* `--list` — Read only: the series' meetings, newest first
* `--series` — Read only: every series, with where each stands
* `--json` — With --series, --prep or --list: the document (pinax.series/2, pinax.prep/4, pinax.meetings/1)



## `pinax evidence`

Prepend one evidence line to a person's (or your own) evidence page; --list [--json] reads a subject's evidence (pinax.evidence/1)

**Usage:** `pinax evidence [OPTIONS] [WORDS]...`

**Arguments:**

* `<WORDS>` — [&lt;person>] "&lt;what happened, impact>": a first word naming a person page is the subject, else it is you

**Options:**

* `--page <REF>` — A page the line points at
* `--from <PERSON>` — The person it came from
* `--date <YYYY-MM-DD|today>` — The line's date (default: today)
* `--list` — Read only: the subject's evidence lines, newest first
* `--json` — With --list: the document (pinax.evidence/1)



## `pinax perf`

Performance reviews: gather a review's evidence, list the reviews, create the next one

**Usage:** `pinax perf [OPTIONS] [PAGE]`

**Arguments:**

* `<PAGE>` — The review page to gather for; with --new, the person it is for (none: you)

**Options:**

* `--write` — Keep the generated Evidence region in the review page
* `--json` — The document (pinax.perf/2, or with --list pinax.reviews/2)
* `--list` — Read every subject's reviews
* `--new` — Create the page the declared cycle calls for



## `pinax task`

Your tasks, kept in the store: add, list, show, change, finish or reopen

**Usage:** `pinax task <COMMAND>`

**Subcommands:**

* `add` — Add one task; its text is kept as given
* `list` — The open tasks, oldest first; every filter given must keep a task
* `done` — Finish a task
* `start` — Start a task
* `stop` — Stop a started task
* `reopen` — Make a finished task open again, as it was before it was finished
* `set` — Change a task's text, marks, person, page, due date, tags or notes
* `show` — Print one task whole, open or finished: what list prints for it, its state, when it was made, its other fields and its notes



### `pinax task add`

Add one task; its text is kept as given

**Usage:** `pinax task add [OPTIONS] <TEXT>`

**Arguments:**

* `<TEXT>` — What is to be done, on one line

**Options:**

* `--owed` — You owe it to the person: the tag tasks.owed_tag names
* `--waiting` — The person owes it to you: the tag tasks.waiting_tag names
* `--with <PERSON>` — The person it is with: their tag is put
* `--page <P>` — The page it is tied to
* `--due <YYYY-MM-DD|today>` — When it is due
* `--tag <T>` — A tag to put (repeatable)
* `--note <TEXT>` — Its notes, of any number of lines: `pinax task show` and its screen in the web app alone show them



### `pinax task list`

The open tasks, oldest first; every filter given must keep a task

**Usage:** `pinax task list [OPTIONS]`

**Options:**

* `--owed` — Only the tasks you owe
* `--waiting` — Only the tasks owed to you
* `--with <PERSON>` — Only the tasks with this person
* `--page <P>` — Only the tasks tied to this page
* `--tag <T>` — Only the tasks with this tag
* `--json` — The document (pinax.tasks/1)



### `pinax task done`

Finish a task

**Usage:** `pinax task done <ID>`

**Arguments:**

* `<ID>` — The task: its permanent id or a start of it of eight characters or more, with task: before it or not



### `pinax task start`

Start a task

**Usage:** `pinax task start <ID>`

**Arguments:**

* `<ID>` — The task: its permanent id or a start of it of eight characters or more, with task: before it or not



### `pinax task stop`

Stop a started task

**Usage:** `pinax task stop <ID>`

**Arguments:**

* `<ID>` — The task: its permanent id or a start of it of eight characters or more, with task: before it or not



### `pinax task reopen`

Make a finished task open again, as it was before it was finished

**Usage:** `pinax task reopen <ID>`

**Arguments:**

* `<ID>` — The task: its permanent id or a start of it of eight characters or more, with task: before it or not



### `pinax task set`

Change a task's text, marks, person, page, due date, tags or notes

**Usage:** `pinax task set [OPTIONS] <ID>`

**Arguments:**

* `<ID>` — The task, as `task done` takes it

**Options:**

* `--text <TEXT>` — What it says, on one line, in place of what it said
* `--owed` — You owe it to the person: the tag tasks.owed_tag names
* `--waiting` — The person owes it to you: the tag tasks.waiting_tag names
* `--with <PERSON|none>` — The person it is with, in place of who it was; none: nobody
* `--page <P|none>` — The page it is tied to; none: no page
* `--due <YYYY-MM-DD|today|none>` — When it is due; none: no date
* `--tag <T>` — A tag to put (repeatable)
* `--untag <T>` — A tag to take off (repeatable)
* `--note <TEXT>` — Its notes, of any number of lines, in place of those it had; an empty one takes them away



### `pinax task show`

Print one task whole, open or finished: what list prints for it, its state, when it was made, its other fields and its notes

**Usage:** `pinax task show [OPTIONS] <ID>`

**Arguments:**

* `<ID>` — The task, as `task done` takes it

**Options:**

* `--json` — The document (pinax.task/1)



## `pinax report`

What went wrong with Pinax: what agents wrote down of it in this store, the newest first. They write one (fault, wish or around) where a person turned it on with --on; done takes one away. A report is sent nowhere

**Usage:** `pinax report [OPTIONS]
       report &lt;COMMAND>`

**Subcommands:**

* `fault` — A feature failed: it broke, or did not do what it says
* `wish` — A feature lacks something that was needed
* `around` — A feature was gone around: the work was done another way
* `done` — Take one away that is done with

**Options:**

* `--on` — Have agents write down what goes wrong with Pinax in this store (reports.wanted in pinax.toml)
* `--off` — Have them write nothing; the reports there are stay
* `--json` — The document (pinax.reports/1)



### `pinax report fault`

A feature failed: it broke, or did not do what it says

**Usage:** `pinax report fault [OPTIONS] <TEXT>`

**Arguments:**

* `<TEXT>` — What was wanted and what happened, on one line, with nothing of what the store holds

**Options:**

* `--used <FEATURE>` — The feature it is about, as `pinax mv`
* `--instead <WHAT>` — What was done instead
* `--page <PAGE>` — The page the work was about: a slug, or a path from the store's root



### `pinax report wish`

A feature lacks something that was needed

**Usage:** `pinax report wish [OPTIONS] <TEXT>`

**Arguments:**

* `<TEXT>` — What was wanted and what happened, on one line, with nothing of what the store holds

**Options:**

* `--used <FEATURE>` — The feature it is about, as `pinax mv`
* `--instead <WHAT>` — What was done instead
* `--page <PAGE>` — The page the work was about: a slug, or a path from the store's root



### `pinax report around`

A feature was gone around: the work was done another way

**Usage:** `pinax report around [OPTIONS] <TEXT>`

**Arguments:**

* `<TEXT>` — What was wanted and what happened, on one line, with nothing of what the store holds

**Options:**

* `--used <FEATURE>` — The feature it is about, as `pinax mv`
* `--instead <WHAT>` — What was done instead
* `--page <PAGE>` — The page the work was about: a slug, or a path from the store's root



### `pinax report done`

Take one away that is done with

**Usage:** `pinax report done <ID>`

**Arguments:**

* `<ID>` — The report: the four letters or digits its line starts with
