# EP6: Writing pages

## When it is done

`pinax new`, `set`, `unset`, `done` and `tag` write schema-perfect frontmatter and body skeletons.

## Acceptance criteria

- **AC1** `test`: (ST12) `pinax new KIND SLUG` with --title --status --attention --summary --next --due --horizon --parent --tags --person --org --event --digest-of. Slug whitelist, event date prefix from the clock, store-unique stems, body skeletons, typed WriteSet with plan output, ShapeCreator hook (shape flags arrive in ST31/ST33/ST34).
- **AC2** `test`: (ST13) coercion by the registry (settable, bounds, enums, `today`), started/finished stamping, refusal of invalid writes with the "pre-date" message, refusal when removing a tag would break with/subject refs elsewhere, `tag +a -b`.

## Reference

What Pinax does is defined by the glossary (`docs/design/architecture/glossary.md`, the published language), the black-box tests (`tests/tests/`) and the decision records (`docs/design/decisions/`): AGENTS.md, "What defines Pinax". The finished stories below keep the words they were built from. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports); the hard parts `docs/design/architecture/notes.md`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST12: Pages II: skeletons and new

`pinax new KIND SLUG` with --title --status --attention --summary --next --due --horizon --parent --tags --person --org --event --digest-of. Slug whitelist, event date prefix from the clock, store-unique stems, body skeletons, typed WriteSet with plan output, ShapeCreator hook (shape flags arrive in ST31/ST33/ST34).

The Slug newtype arrives here, with the first command that takes a new slug. Until ST31, an omitted slug is refused as
an invalid slug (InvalidSlug), as brain refuses it (brain.py 4261–4262); only the shapes that give a page a neutral id
(ST31, ST33, ST34) take none.

Brain's behaviour (brain.py lines): 3905–4467 (minus shape branches).

Brain tests to cover: test_fast_fields (new), test_fast_plan (new write sets), test_fast_dates (event prefix), test_fast_horizon (new goal), new cases in test_slow_encryption.

- **Size**: M: one verb whose slug, stem, shape and validation rules all decide the one page it writes, so its tests and its code stay one slice.
- **Risk**: low: a new writer that only creates pages, refusing a stem already taken, and changes no existing page.
- **Status**: done
- **Depends on**: ST11
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/new.rs && scripts/dev check`
- **Contexts**: Pages; Command line (composition root)
- **Commands**: `pinax new`

### ST13: Pages III: set, unset, done, tag

`pinax set`, `unset`, `done` and `tag`: coercion by the registry (settable, bounds, enums, `today`), started/finished stamping, refusal of invalid writes with the "pre-date" message, refusal when removing a tag would break with/subject refs elsewhere, `tag +a -b`.

Brain's behaviour (brain.py lines): 4468–4737.

Brain tests to cover: test_fast_fields (set/unset/tag), test_fast_plan (set/unset/done), test_fast_horizon (set horizon), test_fast_store_flag (set via --store), test_slow_encryption (writer refusals).

- **Size**: M: four verbs that share one read, coerce, validate and write path over one page, so their tests and their code stay one slice.
- **Risk**: medium: it rewrites the frontmatter of pages a person keeps, in place, where a wrong coercion or a lost field corrupts the page.
- **Status**: done
- **Depends on**: ST12
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/set.rs && scripts/dev test tests/tests/tag.rs && scripts/dev check`
- **Contexts**: Pages; Command line (composition root)
- **Commands**: `pinax set`, `pinax unset`, `pinax done`, `pinax tag`

### ST264: Milestones have a code and commands of their own

Who keeps milestones, by hand or through an agent, adds, reaches and reopens one by a command, and each is the same milestone whatever becomes of its words and its date.

Today a milestone is a line under `## Milestones` that is typed and ticked by hand, on a goal, an initiative, a project or an area. Nothing but its words and its date tells one from another, so what a meeting is told of those reached can take one for another when words repeat. It stays such a line, with a code at its end: `- [ ] 2027-01-31 — Report sent ^m7k2f`. The code is `^m` and four letters or digits, made from the words and the date the milestone has when it gets one, and made again while another on the page has it. So the code of a milestone that was taken away comes back only for one with the same words and the same date, which counts as the same one. An editor that knows such marks links to them.

- **AC264a** `test`: `pinax milestone add PAGE DATE TEXT` writes the line under the page's `## Milestones`, made when the page has none, in the order of the dates, and prints `added ^m7k2f of [[<page>]]: <date> — <text>`. Refused with nothing written, exit 1 (BadValue): a page of a kind that has no milestones, a date that is none, an empty text or one of several lines.
- **AC264b** `test`: `pinax milestone done PAGE CODE` ticks it and prints `reached ^m7k2f of [[<page>]]: <date> — <text>`; `reopen` unticks it and prints `reopened …` so. One already so is said to be, `^m7k2f is reached already` or `is not reached`, exit 0. A code the page does not have is refused, `no milestone ^m7k2f in [[<page>]]: it has <codes>`, exit 1 (NotFound). The code is taken with its `^` or without. `add`, `done` and `reopen` set the page's `updated` to today when they change it, as `pinax set` does.
- **AC264c** `test`: `pinax milestone list PAGE [--json]` gives them in the page's order, a line each: `^m7k2f  [ ] <date> — <text>`, `[x]` when it is reached, and `(no code yet: a commit gives it one)` in the code's place when it has none; `no milestones` when there is none. `--json` is `pinax.milestones/1`: the head, the page, and `milestones`, each with `code` (null when it has none), `date` (null when it has none), `text` and `reached`.
- **AC264d** `test`: a commit gives a code to each milestone of the pages it commits that has none, and another to a copied one. The one that keeps the code is the one that reads as it was committed, or the first when neither or both do. The page in the store has the same text as the committed one, and what else is being written in it stays as it is. The commands write what a commit would, so none is changed twice.
- **AC264e** `test`: `pinax sync` gives the milestones there are their codes, once, in the commit of its mechanical refresh. Its plan, `--dry-run` among it, has a line for each such page, `  codes    <path> (<n> milestones)`. The page's `updated` and its activity stay as they were. A code that is given, by a sync or by a commit, is never news: a page that was read stays read, and is not in `What changed` for it.
- **AC264f** `test`: what moved since the last meeting tells a milestone by its code: one whose words or date were changed is the same one, and a new one with the words of another is new. A page's text of before it had codes is matched as today.
- **AC264g** `test`: the code is not in the day, the review, a meeting, an item's title or a page in the app. `pinax find`, which quotes a page's lines as they are written, shows it.
- **AC264h** `doc`: the manual says to use the commands, what the code is, and that a line typed by hand is given one; a page of the site shows the commands.

- **Agreed**: 2026-12-30: a code on each milestone and commands to add, reach, reopen and list them (its date and its words are changed in the page); the app's part is a story of its own, its screens to be approved first
- **Design**: none: the app shows what it shows today
- **Size**: M: one capability, a milestone that can be named. The commands need the codes, and the codes need the commit that gives them.
- **Risk**: high: a commit writes in the body of a page.
- **Status**: done
- **Build**: 2026-12-30
- **Depends on**: ST234
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/milestones.rs tests/tests/milestone.rs tests/tests/commit.rs tests/tests/sync.rs tests/tests/meet.rs tests/tests/day.rs tests/tests/review.rs tests/tests/asks_page.rs tests/tests/asks_changed.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Commits; Store lifecycle (manual and versions); Views; Web; Command line (composition root); Site
- **Commands**: `pinax milestone`, `pinax commit`, `pinax sync`, `pinax meet`

### ST273: Every milestone that is not reached, in one list

Who asks which milestones are reached and not ticked, or what comes next, gets them all from one command.

Today `pinax milestone list` takes a page. Eight agents asked that question on 2026-12-31 each began by looking for the lines through the whole store with `grep`, and two said that such a list was missing.

- **AC273a** `test`: `pinax milestone list` with no page prints each milestone that is not reached of every page that has some and is not over (done, dropped or archived), a line each, `<date>  ^m7k2f  [[<page>]] — <text>`, by date and then by page, those with no date last with `no date` in its place. One with no code has `(no code yet: a commit gives it one)` in the code's place. `no open milestones` when there is none. With a page it prints what it prints today.
- **AC273b** `test`: `--json` is `pinax.milestones/2`: `page` is null when none was asked for, and each milestone has its own `page`, with a page and without.
- **AC273c** `doc`: the manual and the skill say to start there when asked which milestones are reached, late or next, and the page of the site on milestones shows it.

- **Agreed**: 2026-12-31, one list of every open milestone of the store, from the command there is
- **Design**: none: no screen changes
- **Size**: S
- **Risk**: medium: `pinax milestone list PAGE --json`, which is there today, moves to `pinax.milestones/2`; nothing is written.
- **Status**: open
- **Build**: 2026-12-31
- **Depends on**: ST264
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/milestone.rs tests/tests/manual.rs tests/tests/one_reading.rs` passes, then `scripts/dev check`
- **Contexts**: Pages; Store lifecycle (manual and versions); Views; Command line (composition root); Site
- **Commands**: `pinax milestone`
