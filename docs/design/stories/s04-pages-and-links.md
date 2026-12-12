# S4: Pages and links

## When it is done

Pages are read and written byte for byte as brain writes them, `pinax normalize` rewrites frontmatter canonically, and `pinax links` reports the link graph.

## Acceptance criteria

- **AC1** `test`: (E07) byte-exact parse/serialise (see notes §1.1). Schema enums and the field registry. Discovery (git ls-files cached+others+exclude-standard, walk fallback; hidden dirs and tmp/ out). Resolution (slug/path; NotFound/Ambiguous). Page refs. Slug newtype. `pinax normalize [paths]` (synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text), refused when the store is locked or plain.
- **AC2** `test`: (E08) `pinax links [--strict] [--json]` (broken/ambiguous links, exempt files and dirs, verbatim spans). `pinax links --to P --json` (pinax.links/1). StoreHead. `config --page P` (inheritance through ancestors). Contract schemas generated from the Views types by tools/schemas; the support library validates every --json document against them and compares goldens.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E07: Pages I: schema, field registry, frontmatter codec, discovery, normalize

byte-exact parse/serialise (see notes §1.1). Schema enums and the field registry. Discovery (git ls-files cached+others+exclude-standard, walk fallback; hidden dirs and tmp/ out). Resolution (slug/path; NotFound/Ambiguous). Page refs. Slug newtype. `pinax normalize [paths]` (synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text), refused when the store is locked or plain.

Ports (brain.py lines): 122–357, 358–389, 1436–1738, 4680–4751.

Brain tests to cover: test_fast_fields (codec, normalize), test_fast_dates (parsing), normalize cases in test_fast_encryption / test_slow_encryption.

- **Size**: M
- **Status**: open
- **Depends on**: E06
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/frontmatter.rs && scripts/dev test tests/tests/normalize.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/date.rs`
    - `crates/pinax-pages/Cargo.toml`
    - `crates/pinax-pages/clippy.toml`
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/ports.rs`
    - `crates/pinax-pages/src/schema.rs`
    - `crates/pinax-pages/src/fields.rs`
    - `crates/pinax-pages/src/frontmatter.rs`
    - `crates/pinax-pages/src/page.rs`
    - `crates/pinax-pages/src/slug.rs`
    - `crates/pinax-pages/src/discover.rs`
    - `crates/pinax-pages/src/resolve.rs`
    - `crates/pinax-pages/src/normalize.rs`
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/universe.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/normalize.rs`
    - `tests/tests/frontmatter.rs`
    - `tests/tests/normalize.rs`

### E08: Links I: wikilinks, reference graph, links, config --page; Views

`pinax links [--strict] [--json]` (broken/ambiguous links, exempt files and dirs, verbatim spans). `pinax links --to P --json` (pinax.links/1). StoreHead. `config --page P` (inheritance through ancestors). Contract schemas generated from the Views types by tools/schemas; the support library validates every --json document against them and compares goldens.

Ports (brain.py lines): 1739–1945, 2268–2486, 10293–10311, 10400–10406, 10637–10733, cmd_config --page branch.

Brain tests to cover: test_fast_contracts (links), test_fast_readmodels (links --to), test_fast_fields (link targets).

Also: fixtures: tests/fixtures/golden/links.json

- **Size**: M
- **Status**: open
- **Depends on**: E07, E05
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/links.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-links/Cargo.toml`
    - `crates/pinax-links/clippy.toml`
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/verbatim.rs`
    - `crates/pinax-links/src/wikilink.rs`
    - `crates/pinax-links/src/lint.rs`
    - `crates/pinax-links/src/graph.rs`
    - `crates/pinax-links/src/inherit.rs`
    - `crates/pinax-views/Cargo.toml`
    - `crates/pinax-views/clippy.toml`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs`
    - `crates/pinax-views/src/head.rs`
    - `crates/pinax-views/src/links.rs`
    - `tools/schemas/Cargo.toml`
    - `tools/schemas/src/main.rs`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/links.rs`
    - `crates/pinax-cli/src/cmd/config.rs`
    - `tests/src/lib.rs`
    - `tests/src/contract.rs`
    - `tests/tests/links.rs`

