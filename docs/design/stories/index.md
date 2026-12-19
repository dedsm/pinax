# Stories

Each story is one file here, `s<n>-<slug>.md`, written from `_template.md`. `scripts/dev story` reads them.

## Format

- `# <id>: <title>`: the story's id and title.
- `## When it is done`: the outcome. Required.
- `## Acceptance criteria`: one bullet per criterion, `- **AC<n>** `<tag>`: <text>`. The tag says what proves it:
  `test` (a black-box test), `check` (`scripts/dev check`), `doc` (a document), `person` (only the owner can check
  it). Required. A criterion, like an epic's field, may wrap onto lines indented under it (by two spaces), which the
  story reader joins; a nested list item under it is never part of it.
- `## Epics`: one `### <epic id>: <title>` per epic, built in order, each with these fields:
  - **Size**: XS, S or M, a judgement of what the epic risks and holds, never its line count. The size picks the
    build's baseline in the loop's health and its effort trial; the guidelines below inform the call and set no limit.
    XS: one behaviour in one context, nothing published changing beyond a message. S: one behaviour or a small family
    of them, mostly in one context. M: one capability a person or an agent uses (a command or a family of commands, a
    contract, a hook). Riders weigh little: the kernel types an epic adds, the adapters implementing its ports, the
    composition root's wiring, the harness, and a contributor another context registers through a port it already
    has. Signs an epic may hold too much, weighed rather than counted: two capabilities a person could use apart;
    the logic of more than one of the contexts whose invariants AGENTS.md rule 8 protects (Gate, Encryption,
    Commits) changing at once; more than one new outside program; so many contexts' rules changing that one reviewer
    cannot hold them all. Signs against a split: the part split off could not be seen through `pinax` alone, would
    be reverted with the rest, or would pay a build's fixed cost for little. The size may carry its reason on its
    line, after a colon, `M: <why, in a sentence>`, and must when the epic shows a sign and stays whole; the brief
    names a size with no reason as a gap, and the spec reviewer judges the call and its reason. The contexts its
    Contexts line declares are what the guidelines above count; the gate reports the lines an epic adds (code and
    tests) and the brief the contexts it declares; neither count refuses or splits an epic.
  - **Risk**: low, medium or high, a colon, then its reason in a sentence, judged by the agent that writes the epic.
    The loop's risk table (`.claude/skills/pinax/loop/config.json`, `risk`) lists known factors it weighs, and the
    logic of Gate, Encryption or Commits (AGENTS.md rule 8) is high. Low is for an epic that changes nothing a person
    relies on beyond its own new command. It is declared once the epic's work starts, in a change to the specs that
    lands before the build, and the spec reviewer judges the call and its reason. `/pinax:feat`'s brief reads the
    size and the risk as `origin/main` has them, never as the build's checkout changes them, and refuses an epic with
    no risk or a risk with no reason (D-007, which says why). The declared risk sets the builder's effort and, at
    high, a reviewer of the tests before the code, never below what the diff's paths already trigger or a done
    check's own `Risk: high.` sentence; before the code no list of paths predicts a trigger or calls a reviewer: the
    diff's paths do, once there is one (D-010).
    Once the code is in, the general reviewer re-rates the size and the risk, each with a reason, lower or higher;
    the highest re-rating, never below those floors, sets the security reviewer and the reviewer of the fixes, and
    each build's report sets the declared calls beside the re-rated ones.
  - **Status**: `open` until `/pinax:feat` builds it, then `done`.
  - **Depends on**: epic ids, from any story, that must be done first, or `nothing`.
  - **Open decisions**: `none`, or what must be decided first (the epic is not ready until then).
  - **Done when**: the commands that prove the epic, run on the branch after the build: the black-box tests that
    show what it delivers (`scripts/dev test tests/tests/<name>.rs`…), then `scripts/dev check`
    (`scripts/dev check --nix` adds the Nix module checks, from E36). Never a crate's own tests (see "Slicing").
  - **Contexts**: the runtime contexts of the architecture declaration the epic works in (each with a crate), by their
    declared names, separated by semicolons (a name may hold a comma), in the declaration's order:
    `- **Contexts**: Pages; Command line (composition root)`. Acceptance tests and Documentation are every epic's and
    are not named; Build and verification is named when the epic changes the loop, the story reader, archcheck, the
    dev commands, Nix or CI, never for a dependency alone. Whatever
    the build needs that a path alone would hint at (a harness helper, a fixture, a new crate, a library, a crate's own
    tests, a Nix input) the epic's prose says. The story reader holds the names to the declaration's: an open epic
    with no Contexts, with a name the declaration does not hold, or with a Files list is a problem of its story. The
    brief computes what the builder reads first from the Contexts, the Commands, the Read line and the cited brain.py
    lines, at `origin/main` (D-010). An epic that changes the published language (a command, flag, exit or refusal
    code, store file, contract, output, message or the hook protocol) says so in the glossary, in the same change
    (AGENTS.md rule 7): the gate and the general reviewer's brief name each published file the change touches while
    it leaves the glossary unchanged, a fact for the reviewer, never a refusal. A done epic keeps its Files list as
    history, and the reader ignores it.
  - **Commands** (optional): the commands the epic adds or extends, `` `pinax <verb>`, `pinax <verb>` ``, each a verb
    the glossary's Command-line surface lists or one the epic adds; left out when the epic touches no command. A
    command a criterion or the prose only mentions (another epic's, or one the epic runs) is not on it. The brief
    takes the commands it gives the builder to read from this line alone, never from the prose (D-010).
  - **Read** (optional): existing files worth reading as context, each with its reason,
    `` `path` — why; `path` — why ``, where the computed list gives too little (the loop's and the tools' epics, whose
    context has no crate, ports or published parts) or a file outside the epic's contexts explains it (a module a
    command shares). It says what to read, never what to change: nothing holds the build to change a file it names or
    to leave one alone, and it never names a file that does not exist yet. The brief prints each with the computed
    list and refuses the epic as not ready when a Read path does not exist at `origin/main`; the spec reviewer judges
    that each entry is worth reading, not a prediction of what changes (D-010).

Epic ids are unique across all stories.

## Slicing

One epic is one outcome (Proofhouse's `sdlc.one-purpose`): one acceptance criterion, or criteria that only make sense
together. The test: if a part could ship and be useful alone, or be reverted alone, it is another outcome and another
epic. Small outcomes cheaper to build and review together than apart (the same files, the modes of one command, one
outside read they all need) may share an epic as a declared bundle: its text names each outcome and says what bundles
them, its criteria name each, the reviewers judge each, and a revert takes the bundle whole. A fix, a feature and a
refactor never share an epic, except a refactor the feature needs, which its text declares with what must not change.
Every split pays a build's fixed cost again (a brief, the tests, the reviews, the full checks, CI): an outcome is
split only when its size calls for it, into thinner outcomes, never by layer.

Every epic is a vertical slice: it ends with something a person or an agent can run through `pinax` and see (a
command, its output, its exit code, a store file, a contract, a hook), and its done check runs the black-box tests
that show it. No epic builds plumbing alone: a process runner, an adapter, a port, a codec or a kernel type arrives
with the first command that needs it, inside that command's epic.

The tests an epic is built from specify behaviour, never structure. They drive the binary through the harness
(AGENTS.md rule 9), so the build loop's red step proves a behaviour is missing, not that a module is. Which crates,
ports and adapters the code uses comes from the architecture declaration (`architecture.toml`), checked by
archcheck; an epic's Contexts say where it works, never where its code lands, which is the declaration's and the
builder's to say (D-010), and no test names a crate's internals.

A crate's own tests (unit tests in its `src/`, a `tests/` of its own) cover what the binary cannot show: a
timeout, a codec's grammar with proptest, a refusal an earlier one always pre-empts. They are written with the code,
the reviewers read them, and they are never an epic's done check. The build loop's own epics (S16) are the one
exception: their black box is the loop's scripts, driven by `.claude/skills/pinax/test/`. The loop is one capability,
so an epic of it carries the proposals a retro has David accept together, each a behaviour of the loop, and is split
only by what it risks: a change to the declaration goes apart, with its decision record (E50).

## Stories

| Story | Title | Epics |
|---|---|---|
| [S1](s01-foundation.md) | The binary, the clock, enforced boundaries and the store files | E01, E38, E02, E03 |
| [S2](s02-configuration.md) | The store configuration | E04, E05 |
| [S3](s03-git-and-crypt-state.md) | Git and the encryption state | E40 |
| [S4](s04-pages-and-links.md) | Pages and links | E41, E08 |
| [S5](s05-check.md) | Checking a store | E09, E10, E53, E11, E43 |
| [S6](s06-writers.md) | Writing pages | E12, E13 |
| [S7](s07-mv.md) | Moving pages | E14 |
| [S8](s08-capture.md) | Capture and the log | E15, E56 |
| [S9](s09-commit-gate.md) | The commit gate, commits and hooks | E16, E17, E18, E21 |
| [S10](s10-activity.md) | The activity clock | E19, E20, E51 |
| [S11](s11-encryption-and-lifecycle.md) | Encryption verbs and starting a store | E22, E23, E55, E24, E44 |
| [S12](s12-day-and-review.md) | What now: promises, day, health, review and notify | E25, E45, E52, E27, E28, E29 |
| [S13](s13-workspaces.md) | Workspaces | E30 |
| [S14](s14-meetings-and-reviews.md) | Meetings, evidence and performance reviews | E31, E32, E33, E34 |
| [S15](s15-sync-adoption-and-nix.md) | Sync, adopting a brain store, and the Nix module | E35, E37, E36 |
| [S16](s16-build-loop.md) | The build loop | E48, E49, E50, E57, E54, E60, E61, E58, E59, E62, E63, E64, E65, E66, E67 |
