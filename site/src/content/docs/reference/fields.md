---
title: Page fields
description: Every field a page's frontmatter can have, where it is allowed and what it takes.
---

<!-- Made by scripts/dev conform site-reference --write from what Pinax declares; checked by scripts/dev check. Never edit. -->

A page begins with these, between two lines of `---`. `pinax set` writes one, and refuses a value it does not take. It does not write these, which Pinax keeps, another command writes, or you write in the page itself: `kind`, `created`, `updated`, `source`, `sha256`, `repos`, `tags`, `links`.

| Field | On | Value | What it means |
|---|---|---|---|
| `title` | any page | text | the page's name, as people read it |
| `kind` | any page | `goal`, `initiative`, `project`, `area`, `resource`, `moc` | what sort of page it is |
| `status` | any page | `idea`, `planned`, `active`, `blocked`, `done`, `archived` | where it stands |
| `attention` | any page | `focus`, `tracking` | whether it is in focus now, or only watched |
| `progress` | any page | text | how far it has come, in a few words |
| `next` | any page | text | the single next concrete step |
| `owner` | any page | text | who answers for it; `me` is you |
| `created` | any page | YYYY-MM-DD | the day the page was made |
| `updated` | any page | YYYY-MM-DD | the day the page was last changed |
| `verified` | any page | YYYY-MM-DD | the day what it says was last checked against the world |
| `started` | any page | YYYY-MM-DD | the day work on it began |
| `finished` | any page | YYYY-MM-DD | the day it was done |
| `due` | any page | YYYY-MM-DD | the day it is due |
| `lead_days` | any page | 0–180 | days before `due` (or a dated milestone) that the page counts as due soon |
| `horizon` | goal | `quarter`, `half`, `year` | how far ahead a goal reaches |
| `quiet_days` | project, initiative, area | 0–365 | days without activity before the page counts as quiet; 0 = never quiet |
| `owed_alert_days` | person | 0–90 | days an open task owed to this person may age before it alerts; 0 = never |
| `with` | series | person pages | the people a series is with (person pages, at least one) |
| `cadence` | series | `[1-9]\d*[dwm]` | how often a series meets: Nd, Nw or Nm (N at least 1); absent = ad hoc |
| `grace_days` | series | 0–30 | days a series may run past its next meeting before it is overdue |
| `subject` | perf-review, evidence | a person page | who a review or its evidence is about: `me` or a person page |
| `task_tag` | person, series | `[A-Za-z0-9_.-]+` | the tag whose tasks belong to this page |
| `review_cycle` | person | `[1-9]\d*[dwm]` | how often this person is reviewed: Nd, Nw or Nm (N at least 1) |
| `review_anchor` | person | YYYY-MM-DD | the date a review cycle counts from |
| `kept_long` | any page | `true` | the page is long on purpose: `pinax review` never lists it |
| `summary` | any page | text | what the page is about, in a line |
| `parent` | any page | a page | the page it serves: a project's goal, a goal's area |
| `source` | any page | text | where what it says came from; for a digest, the file of `raw/` it reads |
| `sha256` | any page | text | the digest's source as it was read, by its SHA-256 |
| `repos` | any page | a list | the repositories and folders whose work belongs to it (`pinax track`) |
| `tags` | any page | a list | the words it is found by (`pinax tag`) |
| `links` | any page | a list | its pages elsewhere, in an issue tracker for one |
