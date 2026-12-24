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
