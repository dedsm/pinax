---
trigger: model_decision
description: "What each feature of Pinax an agent uses is for and how it is meant to be used, and how to write a report with pinax report when one fails, is missing something or is gone around. Read when a feature does not do what you need, and before writing a report."
---

# What each feature is for, and what to report of it

When `pinax config` shows `reports.wanted` as `true`, a person asked to know where Pinax gets in your way. Read here how the
feature is meant to be used. If you used it so and it still failed you, write a report (below) and go on with the work.

## The features

- **Find**, `pinax find "<words>"`: what the store already says of a subject, before you answer, advise or write.
  Give it the few words that name the subject, open what it lists under `Current` first, and leave grep for an exact string.
- **Query**, `pinax q`: which pages have a status, a kind, a tag, a parent or a date. It reads the fields, not the text.
  Ask it when the answer is a list of pages, and `pinax find` when it is what they say.
- **The day and the review**, `pinax day`, `pinax review`: what to pick up now, and how the whole of the work stands.
  They only read. What they show follows the settings, so a page that is missing there may be filtered on purpose.
- **Health**, `pinax health`: what the store needs, one line each with its remedy. A session is told it at its start.
  Offer the remedy once. It is no list of the person's work.
- **Capture**, `pinax capture "<text>"`: a thought or a fact kept in seconds, with no page chosen. It waits in the Inbox.
  Use it when the page is not known, or for a source to keep as it came. What has a page goes in that page.
- **Pages**, `pinax new`, `pinax set`, `pinax unset`, `pinax tag`, `pinax done`: a page made and its fields changed, each value checked.
  Fields go through these and never by hand; the text under them is yours to edit in the file.
- **Moving**, `pinax mv`: a page renamed, moved or archived, with every link to it in the store rewritten.
  Never move a file by hand. Commit what it lists, the old path among it.
- **Milestones**, `pinax milestone`: a dated step of a page, reached or not, told by the code at the end of its line.
  Use the code it prints. It is no task: what one person does next is.
- **Tasks**, `pinax task`: what the person is to do, what they owe and what they wait for, each in a file of its own.
  Only this and the app change them. Tie one to its page with `--page`, and write in its notes what is asked for.
- **Meetings**, `pinax meet`: the page of one meeting of a series, with the topics left over and what each owes the other.
  Run it again to bring the page up to date before the meeting, and use `--prep` to prepare it.
- **Evidence and reviews**, `pinax evidence`, `pinax perf`: what a person did, kept a line at a time, and gathered for a review.
  Write the line when it happens, as a fact. Such a page has a neutral name, which its commands give it.
- **Workspaces**, `pinax where`, `pinax track`, `pinax ignore`, `pinax snooze`: which page the folder you work in belongs to, told as a session starts.
  Track the folder once the person says which page it is, ignore it when they say none, or snooze it for later: it is not asked again.
- **The log**, `pinax log`, `pinax commit --log "<what>"`: what was done, a line an entry, with the pages it was done on.
  Write the entry with the commit. Read a page's own with `pinax log --for <page>`.
- **Commits**, `pinax commit <paths…>`: your own files saved together, checked first and sent after.
  Give it only what you wrote. When it stops, it says what to mend: mend that, and never go past it with git.
- **The check**, `pinax check`: whether the pages, their links and the settings are right, before a commit asks.
  An error is to be mended in the page. When the rule itself is wrong, that is a report.
- **Links**, `pinax links`: links that lead nowhere or to two pages, and with `--to <page>` the pages that lead to one.
  The check says the first too. Ask for the second before you change what a page is about.
- **Repair**, `pinax normalize`: the frontmatter you wrote by hand put in Pinax's form, with nothing of the text changed.
  Run it on the pages you edited, before you commit them. It is no way to change a field.
- **Settings**, `pinax config`: every limit and choice in force, and which file it came from; `--page` says it of one page.
  Look here before you call something wrong. Change one in `pinax.toml` only when the person asks.
- **Encryption**, `pinax encrypt --status`: whether the store is locked, why, and the way to open it.
  Say what it says, and leave a password to the person. `--unlock` and `--lock` are run on their word.
- **Sync**, `pinax sync`: the manual, the folders and the pages' form brought up to this Pinax, after an update.
  Run it on a store with nothing uncommitted, read what it says last, and pass that on to the person.

## A good report

- `pinax report fault "<text>"`: it broke, or did not do what it says. `pinax report wish "<text>"`: it lacks what you needed.
  `pinax report around "<text>"`: you did the work another way, though a feature is there for it.
- One line that says what was wanted and what happened, as the message you were given. `--used "<feature>"` names the feature,
  `--instead "<what>"` says what was done instead, and `--page <page>` the page the work was about.
- **Write nothing of what the store holds**: no name, no title, no words of a page. The person may show the report to others.
- Once for each cause. `pinax report` lists those that are there: look first, and write none for what is there already.
- A mistake of yours is no report. That this page told you something wrong, or nothing, is one.

A report stays in the store, and nothing sends it. What becomes of it is the person's to say; they take one away with
`pinax report done <id>`. They turn reports on and off, `pinax report --on` and `--off`: never do it without their word.
