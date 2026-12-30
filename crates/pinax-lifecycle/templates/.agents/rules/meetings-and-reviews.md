---
trigger: model_decision
description: "1:1 and group meeting series and their meeting pages, topics carried forward, promises kept as tasks, performance reviews and evidence, review cycles, and the neutral IDs (n-xxxxxx) that keep a person out of file names. Read before creating or editing a series, a meeting, an evidence or review page, or renaming a page that is about a person."
---

# 1:1s, meetings, reviews and evidence

Four page shapes, all `kind: resource`, each marked by a tag. None records what is current: the
last and next meeting and whether a series is overdue are computed from its meeting pages.

| Shape | Tag | Fields |
|---|---|---|
| a **series**: a recurring 1:1 or group meeting | `series` | `with` (person pages, required), `cadence` (`1w`, `2w`, `1m`), `grace_days`, `task_tag` |
| a **meeting page** of a series | `event` | `parent` is the series |
| a **perf review**: one occasion, one `due` date | `perf-review` | `subject` (a person; absent = yours), `due` (required) |
| **evidence**: one page per subject | `evidence` | `subject` |

Create them with `pinax new resource --series --with pat-doe [--cadence 1w] [--title T]
[--parent P]`, `--perf-review [--subject pat-doe] --due D` and `--evidence [--subject pat-doe]`.
The person pages must exist first (`--person`). Series and meeting pages come out of
`pinax reindex` into `mocs/meetings.md`; never edit it.

## Neutral IDs: a person never appears in a file name

git never encrypts a path, and every commit lists the paths it touched. So a **sensitive** page
(a series and its meetings, and a perf review or evidence page about another person) has a
neutral stem, `n-` and six characters derived from the page's shape and creation time
(`resources/n-7wq2mf.md`, its meetings at `resources/n-7wq2mf/<YYYY-MM-DD>-n-7wq2mf.md`), given by
`pinax new` (or `pinax mv --neutral`), which refuses a slug for these shapes. Two gate rules enforce it:

- **N1**: every sensitive page has a neutral stem, and a meeting page sits at its series' path.
- **N2**: a commit with a sensitive page does not also stage a person page it names (`with`,
  `subject`), because together they tie the ID to the person. Commit the people first
  (`pinax commit areas/example-area.md resources/pat-doe.md`), the sensitive pages after. A root commit is exempt.

**A neutral ID never changes**: change what a page says with `pinax set <page> title …`. The one
rename is `pinax mv <stem> --neutral`, for a sensitive page that still has a readable stem (a
store moved from an older version): it gives the series and every meeting a fresh ID, rewrites
the links, prints `renamed <old> → <new>` per file, and puts the new stem's tag in place of the
old one on each open task. When it prints "N2: … commit them in this order", run those
`pinax commit` lines as printed. Your own review and evidence page keep readable stems.

## Meetings

`pinax meet <person-or-id> [--date YYYY-MM-DD|today]` creates the meeting page (or refreshes the
one that exists, never a `done` one); `--prep` is read only (last and next, what moved since the last one, open topics,
promises, the last decisions); `--list` shows the meetings. A page has `## Topics`,
`## Promises`, `## Notes` and `## Decisions`.

- **Topics** are checkboxes. One keeps its identity (`↩ <origin date>#<hash>`) when carried to
  the next page, however it is reworded. `meet` carries every open topic; strike one through
  (`- [ ] ~~text~~`) to drop it on purpose. The gate refuses a new meeting page that misses an
  open topic.
- **Promises** are a generated region: the open tasks for the series' people. Never
  type into it.
- **Notes and decisions** are yours: what was said and decided, as facts. Mark the meeting held
  with `pinax done <page>`.
- **The user writes here too**, in `pinax web`: a topic (which makes the page when there is none),
  a tick on the day, a decision, each a commit. From its day until it is held they can also rewrite all that is
  under `## Notes`, and close the meeting: that marks it held and makes the next one's page, or carries the open
  topics to it, in one commit. Read the page again before you edit it.

## Prepare a meeting

When the user asks for it, with or without a page for the next one; write nothing until they agree.

1. Run `pinax meet <ref> --prep`. `Since you last met` has the news of the pages the meeting is about: those its
   pages link to, or that link to it. Of a group, `Promises` has those of this meeting and its work, and counts the others.
2. Open whole each page it names, and what `pinax find` gives for what the open topics speak of.
3. Propose at most five topics, each with why now and the page it comes from, and say which open topic is
   settled already.
4. Add with `pinax meet <ref> --topic "<topic>"` those they agree to. With no next date and none planned it asks for
   `--date`. Make no page for the next meeting unless they say when it is.

- **A meeting the store does not know**: search with `pinax find` by its title and each person who comes, and say
  that this is where it comes from.
- **Nothing of a review, of evidence or of a 1:1 is said for a group's meeting**, whatever page you met it on.
- A store with its own way to read a calendar or a chat (`PERSONAL.md`) starts from this and adds what it finds.

## Promises are tasks

What you owe someone and what you wait on is a task, so it has an age and an owner:
`pinax task add "<what, in plain words>" --owed --with <person>`, or `--waiting` (the tags they put are `tasks.owed_tag`
and `tasks.waiting_tag` in `pinax config`; the person tag is their `task_tag`, else their
stem). Tasks are encrypted and travel with the store. **Write what, never a judgment**:
the day, a notification and the app show the text ("send the draft"). The rest goes in the task's
notes (`--note`), which `pinax task show <id>` and its screen in the app alone show. A judgment of
a person belongs in evidence, and a review or evidence page is named neither in its text nor in its notes. An owed task alerts when it is older than its threshold (`owed_alert_days`).

**The pages say where a task came from.** When you add one, write a line
on the page where it arose (the meeting's notes, the project page) that says what was asked and
names the task: `- Pat asked for the options audit by Friday (task:<id>)`, `<id>` the eight
characters `pinax task list` prints after `task:`. Tie the task to the page it belongs to with
`--page <page>`. `pinax day` shows both on the task (its `context`): the pages
that mention it, with their dates and that line, and its project page. A meeting's generated
Promises list does not count as a mention.

## Evidence and reviews

- **`pinax evidence [<person>] "<what happened, and its impact>" [--page REF] [--from PERSON]
  [--date D]`** prepends a dated line to the subject's evidence page (found by `subject`, not by
  name). The page is **prepend-only**: the gate refuses an edited, removed or reordered line.
  Add a line when the thing happens, not at review time.
- **A review page** has `## What is judged`, `## Assessment`, `## Evidence`, `## Outcome`. It never
  counts toward a limit or goes quiet; its `due` gives overdue and the lead.
  **`pinax perf <review> [--write] [--json]`** assembles the evidence since the previous review of
  that subject (for you: the work finished, the log entries and the owed tasks resolved or late;
  for a person: held meetings, tagged tasks and evidence lines); `--write` fills the generated
  region under `## Evidence`; the assessment is your judgment, written by hand and approved.
- **Cycles:** `reviews.cycle` and `reviews.anchor` (yours) or a person's `review_cycle` and
  `review_anchor` make `review_missing` fire when a date is near with no page;
  `pinax perf --new [<person>]` creates it.
- Nothing about a person's performance goes anywhere but these pages: not a commit message, a
  task's text, a file name, a log kept elsewhere or a reply to anyone else.
