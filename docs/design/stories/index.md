# Stories

Each story is one file here, `s<n>-<slug>.md`, written from `_template.md`. `scripts/dev story` reads them.

## Format

- `# <id>: <title>`: the story's id and title.
- `## When it is done`: the outcome. Required.
- `## Acceptance criteria`: one bullet per criterion, `- **AC<n>** `<tag>`: <text>`. The tag says what proves it:
  `test` (a black-box test), `check` (`scripts/dev check`), `doc` (a document), `person` (only the owner can check
  it). Required.
- `## Epics`: one `### <epic id>: <title>` per epic, built in order, each with these fields:
  - **Size**: XS (up to 3 files), S (up to 10 files, about 400 lines), M (up to 25 files, about 1,200 lines). Docs and
    fixtures count toward neither. Anything bigger is split before it is built.
  - **Status**: `open` until `/pinax:feat` builds it, then `done`.
  - **Depends on**: epic ids, from any story, that must be done first, or `nothing`.
  - **Open decisions**: `none`, or what must be decided first (the epic is not ready until then).
  - **Done when**: the commands that prove the epic, run on the branch after the build: `scripts/dev test <path>…`
    or `scripts/dev check`.
  - **Files**: every file the epic adds or changes, one per line, `path` — what changes.

Epic ids are unique across all stories.

## Stories

| Story | Title | Epics |
|---|---|---|
