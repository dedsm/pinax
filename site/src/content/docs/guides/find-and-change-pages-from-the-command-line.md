---
title: Find and change pages from the command line
description: Ask your store for the pages you want, change their fields, finish them and put them away, in a terminal.
---

You are in a terminal already, and want one answer or one change. Everything the app and the agent do to a page is a
command you can give yourself. You need [a store](/pinax/tutorials/your-first-store/).

This makes three pages, so that you see what the rest prints. With pages of your own, go on to the next part.

```console
$ pinax new project gate --title "A second gate for lorries" --status active --next "ask for a price" --due 2027-01-20
projects/gate.md
$ pinax new project berth-feed --title "Berth data feed" --status active --next "ask the port for test credentials" --due 2027-01-08 --summary "The port tells each crane when a berth is free"
projects/berth-feed.md
$ pinax new project drills --title "Winter safety drills" --status planned
projects/drills.md
$ pinax commit projects
...
 create mode 100644 projects/gate.md
```

## Find

`pinax q` lists the pages that pass every filter you give it, the soonest date first:

```console
$ pinax q --kind project --status active
active   due 2027-01-08 berth-feed — The port tells each crane when a berth is free
active   due 2027-01-20 gate — A second gate for lorries
$ pinax q --overdue
active   due 2027-01-08 berth-feed — The port tells each crane when a berth is free
$ pinax q --due-within 14
active   due 2027-01-20 gate — A second gate for lorries
```

The word after the date is the page's name, which the other commands take. `--tag`, `--under` a goal or an area, and
`--stale`, for what has not moved in some days, are other filters. [All of them](/pinax/reference/commands/#pinax-q) can go together, and `--json` gives the
same to a script.

It looks at the fields of a page and not in its text. `pinax find` looks for words, in the titles, the summaries and the text of all your pages, in the history and in what you kept as it came (`raw/`):

```console
$ pinax find a second gate for the cranes
Excerpts only: open whole each page that could matter, once, before you answer, and name those you passed over that may matter too.

Current
projects/gate.md · A second gate for lorries · active · updated 2027-01-11
projects/berth-feed.md · Berth data feed · active · updated 2027-01-11
  11: The port tells each crane when a berth is free
```

The first line is for your agent, which would otherwise answer from the few lines it sees. A page is found when it has some of the words, in any of their forms: the one that speaks most of them comes first, and
of two that speak of them as much, the one you are working on. `Current` is what stands now. `Records`, when there are any, is under it: what is
finished, and what tells of one day, such as a meeting. `Sources`, last, are the files of the history and of `raw/`. Each page and file is
named by its path. Under a page is the line nearest to the words, with its number, and under a file of `Sources` up to three. You get ten of `Current` at most and five of each other group; `--limit` sets another number for all three.

A review or evidence page about another person is never listed, nor a file of `raw/` that such a page names or that names one: a last line says how many were left out. A line of the history that names one is not shown either.

For everything at once, what is in focus, late, blocked or quiet:

```console
$ pinax review
...
Overdue (1)
  berth-feed active   quiet 0d · due 2027-01-08
...
```

## Change

Name the page, the field and its value. `today` is a date too:

```console
$ pinax set berth-feed due 2027-01-22
projects/berth-feed.md: due = 2027-01-22
$ pinax set berth-feed next "connect to the test feed"
projects/berth-feed.md: next = connect to the test feed
$ pinax set drills status active
projects/drills.md: status = active
$ pinax unset gate due
projects/gate.md: due unset
$ pinax tag berth-feed +halmsund
projects/berth-feed.md: tags = [halmsund]
```

`pinax tag` takes a tag away with `-` in place of `+`. A value that is not valid is refused, and the page stays as it was.
[The fields](/pinax/reference/fields/) are the same in every store.

The words of a page are yours to write, in any editor. Look at them before you commit:

```console
$ pinax check
```

It prints nothing when all is well. Otherwise it names the page and what is wrong with it, such as a link to a page that is not there.

## Say what happened

The history is one file, `log.md`, a line for each thing that happened. A name in double brackets puts the line in that page's history:

```console
$ pinax log "Halmsund called: the feed is up — [[berth-feed]]"
- 2027-01-11 — Halmsund called: the feed is up — [[berth-feed]]
$ pinax log --for berth-feed
- 2027-01-11 — Halmsund called: the feed is up — [[berth-feed]]
```

You never have to look after its length. Once `log.md` is longer than 400 lines, the next change in the app that writes a line of the history, or the next `pinax commit` with `--log`, moves the older ones, word for word, to a file for their year, such as `log-archive/2026.md`. A page's history has them all the same.

Commit what you changed, and name only that. `--log` writes a line of the history with the commit, which is one step less:

```console
$ pinax commit log.md
...
 1 file changed, 0 insertions(+), 0 deletions(-)
$ pinax done gate
projects/gate.md: done (2027-01-11)
$ pinax find --changed gate "the second gate for lorries is there, it waited for a price"
nothing found
$ pinax commit --checked --log "Lorries have a gate of their own — [[gate]]" projects
...
 5 files changed, 0 insertions(+), 0 deletions(-)
```

Here two projects moved on: the gate is done, and the feed has another next step. When the status, the summary, the next
step or the current state of a live page changes, another page often still says the old thing, so `pinax commit` refuses until you say that you looked. `--checked`
says that you looked and mended what still said it. `pinax find --changed` lists where to look: name the page that changed, and say what is so now and what it
replaces. It leaves out that page and all that is finished, and says of each page why it is there: the words are in it (`found`), one of the two links to the other
(`linked`), or it is the page above (`parent`). Here it finds none, so there is nothing to mend. When you only wrote the same thing in better words, give `--same-facts`
in its place.

The message of the commit is made for you, and names no page. A remote can read it.

## Put away what is finished

A finished page can stay where it is. To have it out of the way, move it with `pinax mv`, never by hand: that way every link to it still leads there.

```console
$ pinax mv gate archive/gate
moved projects/gate.md → archive/gate.md (no links to rewrite)
...
$ pinax commit projects archive
...
 1 file changed, 0 insertions(+), 0 deletions(-)
 rename {projects => archive}/gate.md (100%)
```

The same command gives a page another name.

## Have your agent do it

Tell your agent:

> The second gate is open. Finish it, write that lorries have a gate of their own, and put it away.

Or ask it what the filters cannot say:

> Which of my projects have waited for someone else since December?

It uses these same commands, and reads the pages.
