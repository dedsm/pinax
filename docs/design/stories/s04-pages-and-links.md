# S4: Pages and links

## When it is done

Pages are read and written byte for byte as brain writes them, `pinax normalize` rewrites frontmatter canonically, `pinax links` reports the link lint and a page's backlinks, and `pinax links --to P --json` gives them as pinax.links/1.

## Acceptance criteria

- **AC1** `test`: (E41) `pinax normalize [paths]` rewrites frontmatter byte for byte as brain does (see notes §1.1), by the schema enums and the field registry: synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text. It finds the pages git sees (cached+others+exclude-standard, a walk when git cannot say; hidden dirs and tmp/ out), and is refused when the store is locked or plain.
- **AC2** `test`: (E41) `pinax config --check` refuses a `schema.extra_fields` item that is already a built-in field, beside the registry's own errors.
- **AC3** `test`: (E08) `pinax links [--strict] [--json]` (broken/ambiguous links, exempt files and dirs, verbatim spans). `pinax links --to P`: the pages that link to P, P resolved by slug or path (NotFound/Ambiguous).
- **AC4** `test`: (E42) `pinax links --to P --json` (pinax.links/1) with its StoreHead. Each contract's JSON schema is derived from its one definition and shipped with the binary; every --json document validates against it, and the published output matches its golden.

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E41: normalize, with the page codec, the schema and page discovery it runs on

Two outcomes, bundled for the field registry they share; the reviewers judge each, and a revert takes both:

- `pinax normalize [paths]` rewrites each page's frontmatter canonically (synonyms, sorted tags, owner, bare parent/with/subject wrapped, scaffold dates, gitkeep text), byte for byte as brain writes it, and is refused when the store is locked or plain. With no paths it reads every page git sees (cached+others+exclude-standard, a walk when git cannot say; hidden dirs and tmp/ out).
- `pinax config --check` refuses a `schema.extra_fields` item that is already a built-in field, which E04 left out because Configuration does not read the field registry: brain's `"<item>" is already a built-in field` (brain.py 905–906, test_fast_config's `extra_fields` cases with `title` and `quiet_days`), reported beside the registry's own errors.

What normalize runs on arrives with it: the frontmatter codec, byte-exact with brain (notes §1.1), the schema enums, the field registry, page refs, and page discovery through the git adapter. The codec's whole grammar cannot be shown through the binary: proptest round trips and brain's quirk cases cover it in the pages crate's own tests, written with the code, and the black-box tests show it through normalize. The frontmatter codec stays our own (brain's byte quirks; serde_yaml would change the bytes), with a comment saying why (D-003). The walk fallback uses `walkdir` or `ignore` (D-003).

Page resolution (slug or path; NotFound/Ambiguous) arrives with the first command that names a page (E08), the Slug newtype with the first that takes a new slug (E12), and the kernel's date arithmetic on jiff::civil with the first that adds to a date (E43, `q --due-within`).

Ports (brain.py lines): 122–389, 1436–1561, 1562–1699, 1722–1738, 4680–4751.

Brain tests to cover: test_fast_fields (codec, normalize), test_fast_dates (parsing), normalize cases of test_fast_encryption and test_slow_encryption, test_fast_config (`extra_fields` cases).

- **Size**: M
- **Status**: open
- **Depends on**: E05, E40
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/normalize.rs && scripts/dev test tests/tests/config_check.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — workspace deps proptest, regex, walkdir or ignore
    - `crates/pinax-pages/Cargo.toml`
    - `crates/pinax-pages/clippy.toml`
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/schema.rs`
    - `crates/pinax-pages/src/fields.rs`
    - `crates/pinax-pages/src/frontmatter.rs`
    - `crates/pinax-pages/src/page.rs`
    - `crates/pinax-pages/src/ports.rs`
    - `crates/pinax-pages/src/discover.rs`
    - `crates/pinax-pages/src/normalize.rs`
    - `crates/pinax-pages/tests/frontmatter.rs` — the codec's grammar: proptest round trips and brain's quirk cases
    - `crates/pinax-pages/tests/fields.rs` — the field registry
    - `crates/pinax-git/Cargo.toml` — pinax-pages, walkdir
    - `crates/pinax-git/src/lib.rs`
    - `crates/pinax-git/src/universe.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-pages
    - `crates/pinax-cli/src/args.rs` — `normalize [paths]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/normalize.rs`
    - `crates/pinax-cli/src/cmd/config.rs` — the built-in field refusal of `schema.extra_fields`
    - `tests/tests/normalize.rs`
    - `tests/tests/config_check.rs`

### E08: links: the link lint and a page's backlinks

`pinax links [--strict] [--json]`: broken and ambiguous internal links, exempt files and dirs, links inside verbatim spans left alone; it fails on errors, and on warnings with --strict. `pinax links --to P`: the pages that link to P, one per line, or the line that says none do.

P is resolved by slug or path, as every later command that names a page resolves it: NotFound and Ambiguous are refusals with brain's messages. Resolution arrives here, with the first command that names a page.

Wikilinks use `regex`. Consider `pulldown-cmark` for verbatim spans only if it matches brain; indented code blocks differ, so the spans are probably our own, with a comment saying why (D-003).

The reference graph arrives with the parent cycles and horizon rules of `check` (E10), field inheritance with `config --page` (E51), a capability of its own whose output carries the activity clock.

Ports (brain.py lines): 1700–1721 (resolution), 1739–1945, 2241–2265 (the link lint), 2266–2291 (links and its --to text), 10621–10636 (backlinks).

Brain tests to cover: test_fast_fields (link targets), links cases of test_fast_gate.

- **Size**: M
- **Status**: open
- **Depends on**: E41
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/links.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `crates/pinax-links/Cargo.toml`
    - `crates/pinax-links/clippy.toml`
    - `crates/pinax-links/src/lib.rs`
    - `crates/pinax-links/src/verbatim.rs`
    - `crates/pinax-links/src/wikilink.rs`
    - `crates/pinax-links/src/lint.rs` — the link lint; backlinks
    - `crates/pinax-pages/src/lib.rs`
    - `crates/pinax-pages/src/resolve.rs` — a page by slug or path; NotFound/Ambiguous
    - `crates/pinax-cli/Cargo.toml` — pinax-links
    - `crates/pinax-cli/src/args.rs` — `links [--to P] [--strict] [--json]`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/links.rs`
    - `tests/tests/links.rs`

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
    - `crates/pinax-cli/src/args.rs` — `links --to P --json`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/links.rs`
    - `tests/Cargo.toml` — jsonschema, insta
    - `tests/src/lib.rs`
    - `tests/src/contract.rs`
    - `tests/tests/links_to.rs`
