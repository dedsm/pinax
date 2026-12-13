# S4: Pages and links

## When it is done

Pages are read and written byte for byte as brain writes them, `pinax normalize` rewrites frontmatter canonically, and `pinax links` reports the link graph.

## Acceptance criteria

- **AC1** `test`: (E07, E41) byte-exact parse/serialise (see notes §1.1). Schema enums and the field registry. Discovery (git ls-files cached+others+exclude-standard, walk fallback; hidden dirs and tmp/ out). Resolution (slug/path; NotFound/Ambiguous). Page refs. Slug newtype. `pinax normalize [paths]` (synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text), refused when the store is locked or plain.
- **AC2** `test`: (E08, E42) `pinax links [--strict] [--json]` (broken/ambiguous links, exempt files and dirs, verbatim spans). `pinax links --to P --json` (pinax.links/1). StoreHead. `config --page P` (inheritance through ancestors). Contract schemas generated from the Views types, printed by the cli crate's `pinax-schemas` bin; the support library validates every --json document against them and compares goldens.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E07: Pages I: schema, field registry, frontmatter codec, slugs

Byte-exact parse and serialise (notes §1.1) as grammar tests: proptest round trips plus brain's quirk cases. Schema enums, the field registry, the Slug newtype, page refs. Kernel date arithmetic moves onto jiff::civil (no clock). The seam is pinax-pages' API; tests live under crates/pinax-pages/tests/.

The frontmatter codec stays our own (brain's byte quirks; serde_yaml would change the bytes), with a comment saying why (D-003).

E07 also refuses a `schema.extra_fields` item that is already a built-in field, which E04 left out because Configuration does not read the field registry: brain's `"<item>" is already a built-in field` (brain.py 905–906, test_fast_config's `extra_fields` cases with `title` and `quiet_days`), reported by `pinax config --check` beside the registry's own errors.

Ports (brain.py lines): 122–389, 1436–1561.

Brain tests to cover: test_fast_fields (codec), test_fast_dates (parsing).

- **Size**: M
- **Status**: open
- **Depends on**: E05
- **Open decisions**: none
- **Done when**: `scripts/dev test crates/pinax-pages/tests/frontmatter.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — workspace deps proptest, regex
    - `crates/pinax-kernel/Cargo.toml` — jiff
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/date.rs`
    - `crates/pinax-pages/Cargo.toml`
    - `crates/pinax-pages/clippy.toml`
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/schema.rs`
    - `crates/pinax-pages/src/fields.rs`
    - `crates/pinax-pages/src/frontmatter.rs`
    - `crates/pinax-pages/src/page.rs`
    - `crates/pinax-pages/src/slug.rs`
    - `crates/pinax-pages/tests/frontmatter.rs`
    - `crates/pinax-pages/tests/fields.rs`
    - `crates/pinax-cli/src/cmd/config.rs` — the built-in field refusal of `schema.extra_fields`
    - `tests/tests/config_check.rs`

### E41: Pages II: discovery, resolution, normalize

Discovery through the git adapter's PageUniverse (ls-files cached+others+exclude-standard, walk fallback; hidden dirs and tmp/ out). Resolution (slug or path; NotFound/Ambiguous). `pinax normalize [paths]` (synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text), refused when the store is locked or plain.

The walk fallback uses `walkdir` or `ignore` (D-003).

Ports (brain.py lines): 1562–1738, 4680–4751.

Brain tests to cover: test_fast_fields (normalize), normalize cases of test_fast_encryption and test_slow_encryption.

- **Size**: M
- **Status**: open
- **Depends on**: E07, E40
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/normalize.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — walkdir or ignore
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/ports.rs`
    - `crates/pinax-pages/src/discover.rs`
    - `crates/pinax-pages/src/resolve.rs`
    - `crates/pinax-pages/src/normalize.rs`
    - `crates/pinax-git/Cargo.toml` — pinax-pages, walkdir
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/universe.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-pages
    - `crates/pinax-cli/src/args.rs` — `normalize [paths]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/normalize.rs`
    - `tests/tests/normalize.rs`

### E08: Links I: wikilinks, verbatim spans, link lint, reference graph, links, config --page

`pinax links [--strict] [--json]` (broken/ambiguous links, exempt files and dirs, verbatim spans). `config --page P` (inheritance through ancestors).

Wikilinks use `regex`. Consider `pulldown-cmark` for verbatim spans only if it matches brain; indented code blocks differ, so the spans are probably our own, with a comment saying why (D-003).

Ports (brain.py lines): 1739–1945, 2268–2486, cmd_config --page branch.

Brain tests to cover: test_fast_fields (link targets), links cases of test_fast_gate, config --page cases of test_fast_config.

Fallback split: move graph.rs, inherit.rs, cmd/config.rs and config_page.rs into a "Links II" epic (edge, about 1,390 lines).

- **Size**: M
- **Status**: open
- **Depends on**: E41
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/links.rs && scripts/dev test tests/tests/config_page.rs && scripts/dev check`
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
    - `crates/pinax-cli/Cargo.toml` — pinax-links
    - `crates/pinax-cli/src/args.rs` — `links [--strict] [--json]`, `config --page P`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/links.rs`
    - `crates/pinax-cli/src/cmd/config.rs`
    - `tests/tests/links.rs`
    - `tests/tests/config_page.rs`

### E42: Views I: StoreHead, links --to P --json (pinax.links/1), contract schemas, the contract harness

StoreHead; `links --to P --json` (pinax.links/1). views::contract lists every contract type once. A `pinax-schemas` bin target in crates/pinax-cli (the composition root, which reads every context and owns stdout) prints all their schemas (schemars, derived in views) as one JSON object on stdout, so views stays pure and the map does not change. D-001 §11: the schemas are not committed. scripts/dev runs the bin before the tests and exports PINAX_SCHEMAS. The harness's contract helper validates every --json document against it (jsonschema) and compares goldens with insta, with snapshots under tests/fixtures/golden/. Every --json output goes through one serde_json Formatter in views that matches Python's json.dumps(indent=2, ensure_ascii) (notes §1.12).

Established libraries (D-003): `schemars`, `jsonschema`, `insta`; one `serde_json::ser::Formatter` for Python-compatible output, never a hand-written JSON writer.

Ports (brain.py lines): 10293–10311, 10400–10406, 10637–10733.

Brain tests to cover: test_fast_contracts (links), test_fast_readmodels (links --to).

Also: fixtures: tests/fixtures/golden/**

- **Size**: M
- **Status**: open
- **Depends on**: E08
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/links_to.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — schemars, jsonschema, insta
    - `scripts/dev` — runs the pinax-schemas bin; exports PINAX_SCHEMAS
    - `crates/pinax-views/Cargo.toml`
    - `crates/pinax-views/clippy.toml`
    - `crates/pinax-views/src/lib.rs`
    - `crates/pinax-views/src/contract.rs`
    - `crates/pinax-views/src/head.rs`
    - `crates/pinax-views/src/links.rs`
    - `crates/pinax-cli/src/bin/pinax-schemas.rs` — prints every contract schema
    - `crates/pinax-cli/Cargo.toml` — pinax-views
    - `crates/pinax-cli/src/args.rs` — `links --to P`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/links.rs`
    - `tests/Cargo.toml` — jsonschema, insta
    - `tests/src/lib.rs`
    - `tests/src/contract.rs`
    - `tests/tests/links_to.rs`
