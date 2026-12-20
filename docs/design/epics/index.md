# Epics

Each epic is one file here, `ep<n>-<slug>.md`, written from `_template.md`. `scripts/dev epic` reads them.

## Format

- `# <id>: <title>`: the epic's id and title.
- `## When it is done`: the outcome. Required.
- `## Acceptance criteria`: one bullet per criterion, `- **AC<n>** `<tag>`: <text>`. The tag says what proves it:
  `test` (a black-box test), `check` (`scripts/dev check`), `doc` (a document), `person` (only the owner can check
  it). Required. A criterion, like a story's field, may wrap onto lines indented under it (by two spaces), which the
  epic reader joins; a nested list item under it is never part of it.
- `## Stories`: one `### <story id>: <title>` per story, built in order. A story says what to build, never how
  (D-028). Under its title: its outcome, one sentence through `pinax` (one per outcome when it bundles several); its
  criteria, each `- **AC<n>** `<tag>`: <text>` as in the epic's list, at the published language (the command, what it
  prints, writes and refuses, its exit and refusal code, and one example where a result could be computed two ways),
  a criterion under a story being that story's alone, with no `(<story id>)` before its text, and held once, in the
  story or in the epic's list; its departures from brain, what Pinax does differently on purpose, with who decided;
  and, for a story that matches something brain does, a line of its own, `Brain's behaviour (brain.py lines):` then the ranges it
  cites (`Brain's behaviour (brain.py lines): 390–512, 9361–9366.`), the brain.py lines whose behaviour it matches: what a command prints, refuses, writes and exits with, matched at the
  published language (the glossary), never code to translate; brain's loops, parsers and Python types carry over only
  where the published result depends on them (AGENTS.md, "The reference behaviour" and rule 10). The brief finds the
  line by the loop config's `reference.cited` and prints the lines it cites as a reference, never their text (D-024)
  and never an instruction (D-028); `— (new)` cites none. An open story never holds a crate, module, type, trait, port
  or function name, a library or a tool invocation, an earlier story as the place a mechanism came from, which tests to
  port, fixtures to create or helpers to write, nor a count of brain's lines: the epic reader refuses an open story
  whose prose holds `crates/`, `src/`, `Brain tests to cover` or `Also: fixtures` as a problem of its epic, and the spec
  reviewer judges what a pattern cannot. The architecture's checks, red, the tests reviewer and the reviewers judge how
  it is built. Then these fields:
  - **Size**: XS, S or M, a judgement of what the story risks and holds, never its line count. The size picks the
    build's baseline in the loop's health and its effort trial; the guidelines below inform the call and set no limit.
    XS: one behaviour in one context, nothing published changing beyond a message. S: one behaviour or a small family
    of them, mostly in one context. M: one capability a person or an agent uses (a command or a family of commands, a
    contract, a hook). Riders weigh little: the kernel types a story adds, the adapters implementing its ports, the
    composition root's wiring, the harness, and a contributor another context registers through a port it already
    has. Signs a story may hold too much, weighed rather than counted: two capabilities a person could use apart;
    the logic of more than one of the contexts whose invariants AGENTS.md rule 8 protects (Gate, Encryption,
    Commits) changing at once; more than one new outside program; so many contexts' rules changing that one reviewer
    cannot hold them all. Signs against a split: the part split off could not be seen through `pinax` alone, would
    be reverted with the rest, or would pay a build's fixed cost for little. An M story carries its reason on its
    line, after a colon, `M: <why, in a sentence>`, weighed against the signs above (an XS or S may, and must when it
    shows a sign and stays whole); the brief names an M with no reason as a gap, and the spec reviewer judges the call
    and its reason. The contexts its
    Contexts line declares are what the guidelines above count; the gate reports the lines a story adds (code and
    tests) and the brief the contexts it declares; neither count refuses or splits a story.
  - **Risk**: low, medium or high, a colon, then its reason in a sentence, judged by the agent that writes the story.
    The loop's risk table (`.claude/skills/pinax/loop/config.json`, `risk`) lists known factors it weighs, and the
    logic of Gate, Encryption or Commits (AGENTS.md rule 8) is high. Low is for a story that changes nothing a person
    relies on beyond its own new command. A story whose diff will raise its own floor declares that floor at least:
    one whose Contexts name a context whose crate the base does not hold creates the crate and its generated
    `clippy.toml` (the brief refuses it declared below the level the risk table gives that file), and one that adds to
    the declaration (its generated table) or changes how the file system adapter writes, medium at least. It is declared once the story's work starts, in a change to the specs that
    lands before the build, and the spec reviewer judges the call and its reason. `/pinax:feat`'s brief reads the
    size and the risk as `origin/main` has them, never as the build's checkout changes them, and refuses a story with
    no risk or a risk with no reason (D-007, which says why). The declared risk sets the builder's effort (every story with a red has a reviewer of its tests before the code,
    whatever its risk, D-028), never below what the diff's paths already trigger or a done
    check's own `Risk: high.` sentence; before the code no list of paths predicts a trigger or calls a reviewer: the
    diff's paths do, once there is one (D-010).
    Once the code is in, the general reviewer re-rates the size and the risk, each with a reason, lower or higher;
    the highest re-rating, never below those floors, sets the security reviewer and the reviewer of the fixes, and
    each build's report sets the declared calls beside the re-rated ones; a risk the story declares above them is a
    floor too: a raise declared so a reviewer reads the change holds against a lower re-rating, and the re-rating
    never calls fewer reviewers than it.
  - **Status**: `open` until `/pinax:feat` builds it, then `done`.
  - **Depends on**: story ids, from any epic, that must be done first, or `nothing`.
  - **Open decisions**: `none`, or what must be decided first (the story is not ready until then).
  - **Done when**: the commands that prove the story, run on the branch after the build: the black-box tests that
    show what it delivers (`scripts/dev test tests/tests/<name>.rs`…), then `scripts/dev check`
    (`scripts/dev check --nix` adds the Nix module checks, from ST36). Never a crate's own tests (see "Slicing").
  - **Contexts**: the runtime contexts of the architecture declaration the story works in (each with a crate), by their
    declared names, separated by semicolons (a name may hold a comma), in the declaration's order:
    `- **Contexts**: Pages; Command line (composition root)`. Acceptance tests and Documentation are every story's and
    are not named; Build and verification is named when the story changes the loop, the epic reader, archcheck, the
    dev commands, Nix or CI, never for a dependency alone. The epic reader holds the names to the declaration's: an open story
    with no Contexts, with a name the declaration does not hold, or with a Files list is a problem of its epic. The
    Contexts say which crates the story may touch and brief the architecture reviewer; they never choose the files the
    builder reads, which is the builder's to find (D-024). A story that changes the published language (a command,
    flag, exit or refusal code, store file, contract, output, message or the hook protocol) says so in the glossary,
    in the same change (AGENTS.md rule 7): the gate and the general reviewer's brief name each published file the
    change touches while it leaves the glossary unchanged, a fact for the reviewer, never a refusal. A done story
    keeps its Files list and its Read line as history, and the reader ignores both (an open story names no files to
    read: D-024).
  - **Commands** (optional): the commands the story adds or extends, `` `pinax <verb>`, `pinax <verb>` ``, each a verb
    the glossary's Command-line surface lists or one the story adds; left out when the story touches no command. A
    command a criterion or the prose only mentions (another story's, or one the story runs) is not on it. The
    reviewers' briefs name the commands on this line, and the tests reviewer greps brain's tests for them (D-028).
  - **Refactor** (optional): for a story that changes no behaviour a person or an agent can see through `pinax` (see
    "Slicing"), what it keeps and what it deletes, in a sentence: a swap for a tool or a crate, or a structural change
    alone (findings that change no output, a type, a module or a seam reshaped), each with no red of its own. Its done check is the black-box tests that already
    show what it keeps, then `scripts/dev check`. A test it adds pins what must not change and passes on the code as
    it is, so a refactor whose tests commit holds no failing test has no red; the gate refuses its change when it edits
    or deletes a black-box test or a golden it did not add (on the net change from the base: a test file it only adds
    lines to, a test of the fix the swap makes, is named for the reviewer, never refused; a golden stays byte for
    byte), and the general reviewer checks the deletion it names against the diff. The loop reads the field from ST78 on.

Story ids are unique across all epics.

## Slicing

One story is one outcome (Proofhouse's `sdlc.one-purpose`): one acceptance criterion, or criteria that only make sense
together. The test: if a part could ship and be useful alone, or be reverted alone, it is another outcome and another
story. Small outcomes cheaper to build and review together than apart (the same files, the modes of one command, one
outside read they all need) may share a story as a declared bundle: its text names each outcome and says what bundles
them, its criteria name each, the reviewers judge each, and a revert takes the bundle whole. A fix, a feature and a
refactor never share a story, except a refactor the feature needs, which its text declares with what must not change,
and a small fix of an earlier story's code in the same context, which the next story there may carry when David
chooses it (a few lines, in commits of their own naming `Fixes-story:`, its criterion and its outcome named in the
story's text), rather than pay a build's fixed cost alone.
Every split pays a build's fixed cost again (a brief, the tests, the reviews, the full checks, CI): an outcome is
split only when its size calls for it, into thinner outcomes, never by layer.

A refactor no feature needs, a tool, the standard library or a maintained crate in place of our own code (AGENTS.md
rule 10), is a story of its own, declared by its Refactor field: its outcome is code gone with every behaviour kept,
which the black-box tests already there show, so it is the one product story whose done check need add no test.
Swaps of one risk in the same contexts, cheaper to review together than apart, may share one as a declared bundle, each
named with what it deletes. The one fix that may ride with a refactor is the one the swap itself makes (the tool's
answer right where ours was wrong), its test red as any. A change to the published language never rides with one,
save the glossary's lines on what the swap makes impossible (a refusal that can no longer occur), which go with it.

Every story is a vertical slice: it ends with something a person or an agent can run through `pinax` and see (a
command, its output, its exit code, a store file, a contract, a hook), and its done check runs the black-box tests
that show it. No story builds plumbing alone: a process runner, an adapter, a port, a codec or a kernel type arrives
with the first command that needs it, inside that command's story.

The tests a story is built from specify behaviour, never structure. They drive the binary through the harness
(AGENTS.md rule 9), so the build loop's red step proves a behaviour is missing, not that a module is. Which crates,
ports and adapters the code uses comes from the architecture declaration (`architecture.toml`), checked by
archcheck; a story's Contexts say where it works, never where its code lands, which is the declaration's and the
builder's to say (D-010), and no test names a crate's internals.

A crate's own tests (unit tests in its `src/`, a `tests/` of its own) cover what the binary cannot show: a
timeout, a codec's grammar with proptest, a refusal an earlier one always pre-empts. They are written with the code,
the reviewers read them, and they are never a story's done check. The build loop's own stories (EP16) are the one
exception: their black box is the loop's scripts, driven by `.claude/skills/pinax/test/`. The loop is one capability,
so a story of it carries the proposals a retro has David accept together, each a behaviour of the loop, and is split
only by what it risks: a change to the declaration goes apart, with its decision record (ST50).

## Epics

| Epic | Title | Stories |
|---|---|---|
| [EP1](ep01-foundation.md) | The binary, the clock, enforced boundaries and the store files | ST01, ST38, ST02, ST03 |
| [EP2](ep02-configuration.md) | The store configuration | ST04, ST05 |
| [EP3](ep03-git-and-crypt-state.md) | Git and the encryption state | ST40 |
| [EP4](ep04-pages-and-links.md) | Pages and links | ST41, ST08 |
| [EP5](ep05-check.md) | Checking a store | ST09, ST10, ST53, ST11, ST43 |
| [EP6](ep06-writers.md) | Writing pages | ST12, ST13 |
| [EP7](ep07-mv.md) | Moving pages | ST14 |
| [EP8](ep08-capture.md) | Capture and the log | ST15, ST56, ST87 |
| [EP9](ep09-commit-gate.md) | The commit gate, commits and hooks | ST16, ST17, ST18, ST21 |
| [EP10](ep10-activity.md) | The activity clock | ST19, ST20, ST51 |
| [EP11](ep11-encryption-and-lifecycle.md) | Encryption verbs and starting a store | ST22, ST23, ST55, ST24, ST44 |
| [EP12](ep12-day-and-review.md) | What now: promises, day, health, review and notify | ST25, ST45, ST52, ST27, ST28, ST29 |
| [EP13](ep13-workspaces.md) | Workspaces | ST30 |
| [EP14](ep14-meetings-and-reviews.md) | Meetings, evidence and performance reviews | ST31, ST32, ST33, ST34 |
| [EP15](ep15-sync-adoption-and-nix.md) | Sync, adopting a brain store, and the Nix module | ST35, ST37, ST36 |
| [EP16](ep16-build-loop.md) | The build loop | ST48, ST49, ST50, ST57, ST54, ST60, ST61, ST58, ST59, ST62, ST63, ST64, ST65, ST66, ST67, ST68, ST69, ST70, ST71, ST72, ST73, ST74, ST76, ST78, ST79, ST80, ST86 |
| [EP17](ep17-tools-before-our-own-code.md) | Tools before our own code: the landed code's swaps | ST81, ST82, ST83, ST84, ST85 |
