# S6: Writing pages

## When it is done

`pinax new`, `set`, `unset`, `done` and `tag` write schema-perfect frontmatter and body skeletons.

## Acceptance criteria

- **AC1** `test`: (E12) `pinax new KIND SLUG` with --title --status --attention --summary --next --due --horizon --parent --tags --person --org --event --digest-of. Slug whitelist, event date prefix from the clock, store-unique stems, body skeletons, typed WriteSet with plan output, ShapeCreator hook (shape flags arrive in E31/E33/E34).
- **AC2** `test`: (E13) coercion by the registry (settable, bounds, enums, `today`), started/finished stamping, refusal of invalid writes with the "pre-date" message, refusal when removing a tag would break with/subject refs elsewhere, `tag +a -b`.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E12: Pages II: skeletons and new

`pinax new KIND SLUG` with --title --status --attention --summary --next --due --horizon --parent --tags --person --org --event --digest-of. Slug whitelist, event date prefix from the clock, store-unique stems, body skeletons, typed WriteSet with plan output, ShapeCreator hook (shape flags arrive in E31/E33/E34).

The Slug newtype arrives here, with the first command that takes a new slug. Until E31, an omitted slug is refused as
an invalid slug (InvalidSlug), as brain refuses it (brain.py 4261–4262); only the shapes that give a page a neutral id
(E31, E33, E34) take none.

Ports (brain.py lines): 3905–4467 (minus shape branches).

Brain tests to cover: test_fast_fields (new), test_fast_plan (new write sets), test_fast_dates (event prefix), test_fast_horizon (new goal), new cases in test_slow_encryption.

- **Size**: M
- **Risk**: low: a new writer that only creates pages, refusing a stem already taken, and changes no existing page.
- **Status**: open
- **Depends on**: E11
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/new.rs && scripts/dev check`
- **Contexts**: Pages; Command line (composition root)
- **Commands**: `pinax new`
- **Files**:
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/slug.rs`
    - `crates/pinax-pages/src/plan.rs`
    - `crates/pinax-pages/src/coerce.rs`
    - `crates/pinax-pages/src/skeleton.rs`
    - `crates/pinax-pages/src/new.rs`
    - `crates/pinax-pages/src/shapes.rs`
    - `crates/pinax-cli/src/args.rs` — `new KIND [SLUG]` and its flags
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/new.rs`
    - `tests/tests/new.rs`

### E13: Pages III: set, unset, done, tag

`pinax set`, `unset`, `done` and `tag`: coercion by the registry (settable, bounds, enums, `today`), started/finished stamping, refusal of invalid writes with the "pre-date" message, refusal when removing a tag would break with/subject refs elsewhere, `tag +a -b`.

Ports (brain.py lines): 4468–4737.

Brain tests to cover: test_fast_fields (set/unset/tag), test_fast_plan (set/unset/done), test_fast_horizon (set horizon), test_fast_store_flag (set via --store), test_slow_encryption (writer refusals).

- **Size**: M
- **Risk**: medium: it rewrites the frontmatter of pages a person keeps, in place, where a wrong coercion or a lost field corrupts the page.
- **Status**: open
- **Depends on**: E12
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/set.rs && scripts/dev test tests/tests/tag.rs && scripts/dev check`
- **Contexts**: Pages; Command line (composition root)
- **Commands**: `pinax set`, `pinax unset`, `pinax done`, `pinax tag`
- **Files**:
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/set.rs`
    - `crates/pinax-pages/src/done.rs`
    - `crates/pinax-pages/src/tag.rs`
    - `crates/pinax-cli/src/args.rs` — `set`, `unset`, `done`, `tag`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/set.rs`
    - `crates/pinax-cli/src/cmd/unset.rs`
    - `crates/pinax-cli/src/cmd/done.rs`
    - `crates/pinax-cli/src/cmd/tag.rs`
    - `tests/tests/set.rs`
    - `tests/tests/tag.rs`
