# Stories

Each story is one file here, `s<n>-<slug>.md`, written from `_template.md`. `scripts/dev story` reads them.

## Format

- `# <id>: <title>`: the story's id and title.
- `## When it is done`: the outcome. Required.
- `## Acceptance criteria`: one bullet per criterion, `- **AC<n>** `<tag>`: <text>`. The tag says what proves it:
  `test` (a black-box test), `check` (`scripts/dev check`), `doc` (a document), `person` (only the owner can check
  it). Required.
- `## Epics`: one `### <epic id>: <title>` per epic, built in order, each with these fields:
  - **Size**: XS: up to 3 files and one context's crate. S: up to 10 files, about 400 lines, and one context's crate.
    M: up to 25 files, about 1,200 lines, and at most two contexts' crates; the kernel types they add, the adapters
    implementing their ports, the composition root's wiring of their verbs (crates/pinax-cli), the harness, and a
    contributor a third context's crate registers through a port it already has (a ManualTable, a FindingSource, a
    port method the epic needs: a file or two, no logic of that context's own) do not count as more. The same holds
    for XS and S. Docs, fixtures and `Cargo.lock` (cargo writes it) count toward
    neither. Anything bigger is split before it is built.
  - **Status**: `open` until `/pinax:feat` builds it, then `done`.
  - **Depends on**: epic ids, from any story, that must be done first, or `nothing`.
  - **Open decisions**: `none`, or what must be decided first (the epic is not ready until then).
  - **Done when**: the commands that prove the epic, run on the branch after the build: `scripts/dev test <path>…`
    or `scripts/dev check` (`scripts/dev check --nix` adds the Nix module checks, from E36).
  - **Files**: every file the epic adds or changes, one per line, `path` — what changes. An epic that changes a
    `Cargo.toml` (a new crate, a dependency) lists `Cargo.lock` too. An epic that changes the published language (a
    command, flag, exit or refusal code, store file, contract or hook protocol) lists
    `docs/design/architecture/glossary.md` too; the brief reports a gap when it does not.

Epic ids are unique across all stories.

## Stories

| Story | Title | Epics |
|---|---|---|
| [S1](s01-foundation.md) | The binary, the clock, enforced boundaries and the store files | E01, E38, E02, E03 |
| [S2](s02-configuration.md) | The store configuration | E04, E05 |
| [S3](s03-git-and-crypt-state.md) | Git and the encryption state | E06, E40 |
| [S4](s04-pages-and-links.md) | Pages and links | E07, E41, E08, E42 |
| [S5](s05-check.md) | Checking a store | E09, E10, E11, E43 |
| [S6](s06-writers.md) | Writing pages | E12, E13 |
| [S7](s07-mv.md) | Moving pages | E14 |
| [S8](s08-capture.md) | Capture and the log | E15 |
| [S9](s09-commit-gate.md) | The commit gate, commits and hooks | E16, E17, E18, E21 |
| [S10](s10-activity.md) | The activity clock | E19, E20 |
| [S11](s11-encryption-and-lifecycle.md) | Encryption verbs and starting a store | E22, E23, E24, E44 |
| [S12](s12-day-and-review.md) | What now: promises, day, health, review and notify | E25, E26, E45, E27, E28, E29 |
| [S13](s13-workspaces.md) | Workspaces | E30, E46 |
| [S14](s14-meetings-and-reviews.md) | Meetings, evidence and performance reviews | E31, E32, E47, E33, E34 |
| [S15](s15-sync-adoption-and-nix.md) | Sync, adopting a brain store, and the Nix module | E35, E37, E36 |
| [S16](s16-build-loop.md) | The build loop | E48 |
