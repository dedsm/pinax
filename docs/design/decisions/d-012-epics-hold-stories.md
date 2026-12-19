---
status: accepted
date: 2026-12-19
---

# D-012: Stories become epics and epics stories

## Context

Pinax's specs name the large unit a **story** (S1 to S16, one file each under `docs/design/stories/`, with its outcome
and acceptance criteria) and the vertical slice one build delivers an **epic** (E01 to E66, built in order inside its
story, each one `/pinax:feat` run). The stories index says so: "Each story is one file here", and "`## Epics`: one
`### <epic id>: <title>` per epic". That is the inverse of the usual agile usage, where an epic is the large unit and
holds the stories that each deliver a slice. Everyone who comes to the specs with that usage reads them backwards: David,
who wrote on 2026-12-19 "every epic should deliver vertical stories, what about doing epics and stories, so renaming
both"; every agent the loop briefs (the builder, the reviewers, the spec reviewer, the retro's proposer), whose
training carries the usual meaning and who must be told the inverse in each brief; and anyone reading a commit's
`Epic: E12` trailer or a report under `tmp/loop/E12/` without the index at hand.

The names reach far. They are in the file and directory names of the specs, the ids every criterion carries (`(E48)`),
every Depends on, the story reader's command (`scripts/dev story <story> [--epic <id>]`) and its JSON, the loop's
command (`/pinax:feat <story> <epic>`), its records (`tmp/loop/<epic>/`, the reports kept in the clone's shared git
directory, S16's AC15), the commit trailers AGENTS.md's Commits require (`Epic: <id>`, `Fixes-epic: <id>`), which the
tally, the judge and the defect count read back from history, and `docs/design/proposals.json`, whose accepted
proposals name the epic that carries them. History written in the old words cannot be rewritten: commit messages are
pushed to `main`, which refuses a force-push, and the accepted decision records and past reports are records of what
was decided and measured.

## Decision

David's decision of 2026-12-19: both words are renamed at once, each to the other's meaning, under new letters.

| Today | Becomes | Ids |
|---|---|---|
| story (S1 to S16) | **epic** | `Sn` → `EPn`, the number kept: S6 is EP6, S16 is EP16 |
| epic (E01 to E66, and on) | **story** | `Enn` → `STnn`, the number kept, two digits as today: E01 is ST01, E12 is ST12 |

- **New letters, never reused ones.** An old `E12` is `ST12` and an old `S6` is `EP6`, wherever they are read, so
  history stays decodable by one mapping. The letters `E` and `S` are never given the other meaning.
- **"Milestone" is left free** for a later grouping above epics, in Pinax or in Proofhouse. The product's own page
  milestones (a work page's dated milestones, `pinax q --due-within`) are unrelated and keep their name.
- **Files.** `docs/design/stories/` becomes `docs/design/epics/`, and `sNN-<name>.md` becomes `epNN-<name>.md`
  (`s16-build-loop.md` is `ep16-build-loop.md`); the index and the template move with them. Inside, `## Epics`
  becomes `## Stories`, each `### STnn: <title>`, and a criterion is tagged by its story, `(ST48)`.
- **Commands.** The reader's command `scripts/dev story <story | next> [--epic <id>]` becomes
  `scripts/dev epic <epic | next> [--story <id>]`, its JSON naming the epic and the story to build in the new words;
  `/pinax:feat <story> <epic>` becomes `/pinax:feat <epic> <story>`, `/pinax:feat EP6 ST12`.
- **Trailers.** `Epic: E12` becomes `Story: ST12`, and `Fixes-epic: E12` becomes `Fixes-story: ST12`. The loop writes
  and asks for the new trailers only, and reads an old one as its ST id, so the tally, the judge and the defects keep
  counting the whole history as one.
- **One mapping, held once.** One module of the loop holds the mapping: `Sn` → `EPn`, `Enn` → `STnn`, `Epic:` →
  `Story:` and `Fixes-epic:` → `Fixes-story:`. Every reader of an id or a trailer (the tally, the judge, the defect
  count, the proposals, the records, the reports, the brief, red) and the rename script `scripts/d012-rename.mjs`
  derive from it and keep no copy of their own (AGENTS.md rule 4).
- **The loop's records.** A new run's records are under its ST id (`tmp/loop/ST67/`), and its records' fields name
  the story it builds and the epic that holds it in the new words. A record written before the rename (a run directory
  named by an E id, a report whose ids carry the old letters) is read through the mapping, never rewritten. A change
  to the specs keeps its `spec-<id>` records.
- **Proposals.** `docs/design/proposals.json` keeps its past text as written; a proposal accepted from the rename on
  names its story by ST id (`retro decide <id> --accept ST67`), and an accepted one naming an E id is read as its ST id.
- **What stays as written.** Commit messages, run records and shared reports, accepted decision records (this one
  among them: it states the mapping in both words) and the proposals' past text. Every living document is renamed:
  the specs, their index and template, the glossary's ids, AGENTS.md, the loop's README and skills, and archcheck's
  comments and table text. Every id in them
  is renamed, every criterion's tag among them, the rename's own story included (its criteria are tagged `(ST67)`, so
  the loop finds them); only that story's prose, which describes the mapping in both words, stays as written.

The rename is S16's E67 (EP16's ST67 once it lands), built through the loop like any epic. Its prose is renamed by a
deterministic script committed with the change as a tool of the build, `scripts/d012-rename.mjs` (Build and
verification's), so its reviewers read it and a rebuild on a new base reruns it in place of resolving conflicts by
hand; its code is the builder's, held by tests.

## Rejected

- **"Milestone" for the large unit**, and "story" kept for the slice (a draft script first prepared renamed
  stories to milestones). It fixes half the inversion only if "epic" goes too, and "milestone" is the name most worth
  keeping free: a grouping above epics (a release, a phase across Pinax and Proofhouse) has no other good name, and
  the product already gives page milestones a meaning of its own.
- **Renaming only one word.** Calling the slice a story while the large unit stays a story, or the large unit an epic
  while the slice stays an epic, leaves two units sharing a name for the life of the rename and a mapping that
  depends on context. Both words move or neither does.
- **Reusing the letters with swapped meanings** (`E12` the large unit, `S12` a slice). Every past `Epic: E12` trailer,
  `tmp/loop/E12/` directory, `(E48)` tag and proposal would read as the wrong unit, and no script could tell an old
  `E12` from a new one. New letters keep every id unambiguous forever.
- **Leaving the names and explaining them in each brief.** The inversion costs a sentence in every brief and a
  misreading whenever one is missed, for every agent and person who reads the specs from now on; the rename costs one
  change.

## Costs

One large change: the specs' files and every id and word in the living documents, the story reader and its test, the
loop's scripts, config, skills, README and tests, and AGENTS.md's commit rules, all in one story, since a reader that
cannot find the files the specs moved to stops every build. It conflicts with every open change to the specs and with
any build in flight when it lands; the prose is renamed by the committed script rerun on the new base, the code by
hand. The script stays in the tree after the rename, a record of how it was carried out, refusing to run again. The
build that renames runs across its own rename: it starts from a brief, records and a tests commit in the old words and
ends in the new ones, so the loop must find a run's records, trailer and section in either form while that build runs.

The mapping is kept forever: one module of the loop, from which the tally, the judge, the defect count, the proposals
and the readers of records and reports read the old letters as the new ones, a little code that cannot go. Product
code and its tests whose comments cite an old id
(`(from E21)` and the like) keep it, read through the mapping as a commit message is, so the rename touches no
product crate; a later story that touches such a comment may update it. Pinax's loop is Proofhouse's port, and
Proofhouse names its units in its own words: each change ported from it now also renames its words, until Proofhouse
decides the same. People and agents who learnt the old words (memory, notes, open briefs) meet the new ones once.

## Reversal

None is foreseen: the usual usage is the reason, and it does not change. If Proofhouse settles on other words for
the units the two loops share and porting between them costs more than a rename, a new record renames both to
Proofhouse's, again under letters never used, through the same mapping.
