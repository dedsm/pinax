# EP7: Moving pages

## When it is done

`pinax mv` moves a page and rewrites every reference to it.

## Acceptance criteria

- **AC1** `test`: (ST14) `pinax mv P DEST [--event] [--parent P]`: store-unique stem, bare and path-qualified link rewrite outside verbatim spans (bodies and ref fields), status/bucket mismatch warning, --event adoption of a raw/ note, RelocationHook (ST25 retag hints, ST31 --neutral).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST14: Links III: mv

`pinax mv P DEST [--event] [--parent P]`: store-unique stem, bare and path-qualified link rewrite outside verbatim spans (bodies and ref fields), status/bucket mismatch warning, --event adoption of a raw/ note, RelocationHook (ST25 retag hints, ST31 --neutral).

Ports (brain.py lines): 4752–4894, 4946–5192 (minus neutral, N2, modules).

Brain tests to cover: test_fast_fields (mv), test_fast_plan (mv), mv cases of test_slow_commit and test_slow_encryption.

- **Size**: M
- **Risk**: medium: it moves pages and rewrites links in other pages' bodies and ref fields across the store, outside verbatim spans.
- **Status**: done
- **Depends on**: ST13
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/mv.rs && scripts/dev check`
- **Contexts**: Pages; Links; Command line (composition root)
- **Commands**: `pinax mv`

