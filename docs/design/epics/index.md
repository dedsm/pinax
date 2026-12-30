# Epics

Each epic is one file here, `ep<n>-<slug>.md`, written from `_template.md`. `scripts/dev epic` reads them, and
`scripts/dev epic problems` lists what keeps it from reading any of them, which a change to the specs alone may not add
to.

## Format

- `# <id>: <title>`: the epic's id and title.
- `## When it is done`: the outcome. Required.
- `## Acceptance criteria`: one bullet per criterion, `- **AC<n>** `<tag>`: <text>`. The tag says what proves it:
  `test` (a black-box test), `check` (`scripts/dev check`), `doc` (a document), `person` (one no test can show, checked by
  hand once its story landed: by the driver where that needs nothing of the owner's, as a clean container or a store made
  for it, with no key or name of theirs; else by the owner). Required. A criterion, like a story's field, may wrap onto lines indented under it (by two spaces), which the
  epic reader joins; a nested list item under it is never part of it.
- `## Stories`: one `### <story id>: <title>` per story, built in order. A story says what to build, never how
  (D-028). Under its title: its outcome, one sentence through `pinax` (one per outcome when it bundles several); its
  criteria, each `- **AC<n>** `<tag>`: <text>` as in the epic's list, at the published language (the command, what it
  prints, writes and refuses, its exit and refusal code, and one example where a result could be computed two ways),
  a criterion under a story being that story's alone, with no `(<story id>)` before its text, and held once, in the
  story or in the epic's list. What Pinax does already is the glossary's, the black-box tests' and the decision records'
  (AGENTS.md, "What defines Pinax"): a story says what changes, and decides what they are silent on. An open story
  never holds a crate, module, type, trait, port or function name, a library or a tool invocation, an earlier story as
  the place a mechanism came from, which fixtures to create or helpers to write: the epic reader refuses an open story
  whose prose holds `crates/`, `src/` or `Also: fixtures` as a problem of its epic, and the spec reviewer judges what
  a pattern cannot. The architecture's checks, red, the tests reviewer, who reads the tests while
  the code is written, and the reviewers judge how it is built. Then
  these fields:
  - **Size**: XS, S or M, a judgement of what the story risks and holds, never its line count. The size picks the
    build's baseline in the loop's health and, with the risk, the builder's effort; the guidelines below inform the call and set no limit.
    XS: one behaviour in one context, nothing published changing beyond a message. S: one behaviour or a small family
    of them, mostly in one context. M: one capability a person or an agent uses (a command or a family of commands, a
    contract, a hook). Riders weigh little: the kernel types a story adds, the adapters implementing its ports, the
    composition root's wiring, the harness, and a contributor another context registers through a port it already
    has. Signs one reviewer may not hold a story, weighed rather than counted: two capabilities a person could use apart;
    the logic of more than one of the contexts whose invariants AGENTS.md rule 8 protects (Gate, Encryption,
    Commits) changing at once; more than one new outside program; so many contexts' rules changing at once. A part that could not be
    seen through `pinax` alone is no story of its own. An M story carries its reason on its
    line, after a colon, `M: <why, in a sentence>`, weighed against the signs above (an XS or S may, and must when it
    shows a sign and stays whole); the brief names an M with no reason as a gap, and the spec reviewer judges the call
    and its reason. The contexts its
    Contexts line declares are what the guidelines above count; the gate reports the lines a story adds (code and
    tests) and the brief the contexts it declares; neither count refuses or splits a story.
  - **Risk**: low, medium or high, a colon, then its reason in a sentence, judged by the agent that writes the story.
    The loop's risk table (`.claude/skills/pinax/loop/config.json`, `risk`) lists known factors it weighs, and the
    logic of Gate, Encryption or Commits (AGENTS.md rule 8) is high. Low is for a story that changes nothing a person
    relies on beyond its own new command. A story whose diff will raise its own floor declares that floor at least:
    one whose Contexts name a context whose crate a high row of the risk table holds whole (Gate, Commits,
    Encryption and the git, git-crypt and gpg adapters) declares high, the crate held by the base or not, and the brief
    refuses it declared lower, naming the context and the row; one whose Contexts name a context whose crate the base
    does not hold creates the crate and its generated `clippy.toml` (the brief refuses it declared below the level the
    risk table gives that file); and one that adds to the declaration (its generated table), changes how the file
    system adapter writes or changes the store's selection (the real-store guard and the file the store's selection
    lives in, which the risk table holds as medium rows of single files, so no Contexts line sets that floor and the
    story declares it itself), medium at least. It is declared once the story's work starts, in a change to the specs that
    lands before the build, and the spec reviewer judges the call and its reason. `/pinax:feat`'s brief reads the
    size and the risk as `origin/main` has them, never as the build's checkout changes them, and refuses a story with
    no risk or a risk with no reason (D-007, which says why). The builder's model and effort follow the declared risk and size (Opus at medium effort at low and medium risk, and at
    high risk medium for an XS or S story and high for an M one); every reviewer runs at high effort whatever the builder's,
    and every story with a red has a reviewer of its tests, who reads them while the code is written, whatever its risk
    (D-028, D-069). The risk is never below what the diff's paths already trigger or a done
    check's own `Risk: high.` sentence; before the code no list of paths predicts a trigger or calls a reviewer: the
    diff's paths do, once there is one (D-010).
    Once the code is in, the general reviewer re-rates the size and the risk, each with a reason, lower or higher;
    the highest re-rating, never below those floors, sets the security reviewer (which starts beside the general one
    when the risk is high before any re-rating), and
    each build's report sets the declared calls beside the re-rated ones; a risk the story declares above them is a
    floor too: a raise declared so a reviewer reads the change holds against a lower re-rating, and the re-rating
    never calls fewer reviewers than it.
  - **Agreed**: what the story was settled by, before it was written, in one of three forms:
    `- **Agreed**: <YYYY-MM-DD>, <what was agreed, or the decision record that says it>`, the day a person agreed to it, with no name and no words of theirs quoted;
    `follow-up: <what it mends>`, for a fault of a landed story; or `proposal: <id>`, for an accepted one. The epic
    reader names an open story without it, or with a day that is none, as a problem of its epic. A done story needs none.
  - **Build** (optional): `- **Build**: <YYYY-MM-DD>`, the day a person said to build the story, which
    `drive/build <story>…` writes. No build of an open story starts without it on `origin/main`. A day that is none is a
    problem of its epic.
  - **Checked** (optional, one line a criterion): `- **Checked**: <AC>, <YYYY-MM-DD>: <what came of it>`, the day a
    `person` criterion of the landed story was looked at, which `drive/checked` writes. Until then a landed story that has a
    Build line owes it, and `drive/next` lists it.
  - **Owed** (optional): `- **Owed**: <AC>, <AC>…`, the `person` criteria still to be looked at of a story that landed
    with no Build line, which owes nothing else; `drive/checked --owed` writes it. A line of either that names no `person`
    criterion of the story is a problem of its epic.
  - **Status**: `open` until `/pinax:feat` builds it, then `done`.
  - **Depends on**: story ids, from any epic, that must be done first, or `nothing`.
  - **Open decisions**: `none`, or what must be decided first (the story is not ready until then).
  - **Done when**: the commands that prove the story, run on the branch after the build: the black-box tests that
    show what it delivers (`scripts/dev test tests/tests/<name>.rs`…), then `scripts/dev check`
    (`scripts/dev check --nix` adds the Nix module checks). The build's gate runs those tests by name, and the whole check
    is proven by CI's run on the exact head that lands, with what of `--nix` CI does not run run here (D-069). Never a
    crate's own tests (see "Slicing").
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
    keeps its Files list, its Read line and its "Brain's behaviour" line as history, and the reader ignores them. In an
    open story it refuses each as a problem of its epic (an open story names no files to read: D-024), and, in any epic,
    a Reference that cites `brain.py`.
  - **Design**: the pictures the story's screens were approved by, and the day:
    `- **Design**: day-light-wide.png, day-dark-wide.png, approved 2026-12-24`, each the file name of a picture under
    `docs/design/web-app/`; or `none: <reason>` for a change no eye would notice, or for one that
    changes a screen's words and leaves its look as it is. A story whose Contexts name `Web` or `Web app (the browser's
    side)` needs it: while it is open, the epic reader names as a problem of its epic a field left out, a picture that is not
    there, no approval, a date that is none, or a `none` with no reason. Any other story may have it and needs none. The brief
    gives the builder the pictures and the guide (`docs/design/web-app/guide.md`) to look at before any code, and the
    design reviewer judges the screens against them (D-047).
  - **Commands** (optional): the commands the story adds or extends, `` `pinax <verb>`, `pinax <verb>` ``, each a verb
    the glossary's Command-line surface lists or one the story adds; left out when the story touches no command. A
    command a criterion or the prose only mentions (another story's, or one the story runs) is not on it. The
    reviewers' briefs name the commands on this line, and the tests reviewer reads the glossary's entry of each.
  - **Refactor** (optional): for a story that changes no behaviour a person or an agent can see through `pinax` (see
    "Slicing"), what it keeps and what it deletes, in a sentence: a swap for a tool or a crate, or a structural change
    alone (findings that change no output, a type, a module or a seam reshaped), each with no red of its own. Its done check is the black-box tests that already
    show what it keeps, then `scripts/dev check`. A test it adds pins what must not change and passes on the code as
    it is, so a refactor whose tests commit holds no failing test has no red; the gate refuses its change when it edits
    or deletes a black-box test or a golden it did not add (on the net change from the base: a test file it only adds
    lines to, a test of the fix the swap makes, is named for the reviewer, never refused; a golden stays byte for
    byte), and the general reviewer checks the deletion it names against the diff.

Story ids are unique across all epics.

## Slicing

What makes a story one or two is said in the loop's README (`.claude/skills/pinax/README.md`, "What makes a story one
or two"). The text names each outcome, its criteria name each, and the reviewers judge each. A fix, a feature and a refactor may share a story, each named; a fix of an earlier
story's code is in commits of its own, with `Fixes-story:`.

A story that is only a refactor (code gone or reshaped, a tool or a maintained crate in place of our own, every behaviour kept: AGENTS.md rule 10) declares it by its Refactor field, and is the one product story whose done check need add no test: the black-box tests already there show what it keeps. A refactor
that rides with a feature is named in the text with what must not change.

A story or a decision record that turns down a tool, a library or a feature of either for a rare case stands only with a
person's answer, dated and naming the case, in the decision record (AGENTS.md rule 10). The answer is known by where it stands and by its
date, a story's `Agreed` line or an accepted record, and quotes nobody (AGENTS.md rule 12): what the agent that wrote either chose is not that
answer, and the spec reviewer makes one without it a high finding. What a story asks for only for a case the use does not meet
(AGENTS.md, "Who it is for") is a finding too.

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
so a story of it carries the proposals accepted from a retro together (by the driver where one only mends a plain fault, by the owner else), each a behaviour of the loop.

## Epics

| Epic | Title |
|---|---|
| [EP1](ep01-foundation.md) | The binary, the clock, enforced boundaries and the store files |
| [EP2](ep02-configuration.md) | The store configuration |
| [EP3](ep03-git-and-crypt-state.md) | Git and the encryption state |
| [EP4](ep04-pages-and-links.md) | Pages and links |
| [EP5](ep05-check.md) | Checking a store |
| [EP6](ep06-writers.md) | Writing pages |
| [EP7](ep07-mv.md) | Moving pages |
| [EP8](ep08-capture.md) | Capture and the log |
| [EP9](ep09-commit-gate.md) | The commit gate, commits and hooks |
| [EP10](ep10-activity.md) | The activity clock |
| [EP11](ep11-encryption-and-lifecycle.md) | Encryption verbs and starting a store |
| [EP12](ep12-day-and-review.md) | What now: promises, day, health, review and notify |
| [EP13](ep13-workspaces.md) | Workspaces |
| [EP14](ep14-meetings-and-reviews.md) | Meetings, evidence and performance reviews |
| [EP15](ep15-sync-adoption-and-nix.md) | Sync and the Nix module |
| [EP16](ep16-build-loop.md) | The build loop |
| [EP17](ep17-tools-before-our-own-code.md) | Tools before our own code: the landed code's swaps |
| [EP18](ep18-web-app.md) | The store in the browser, beside an agent session |
| [EP19](ep19-tasks.md) | Tasks are Pinax's own |
| [EP20](ep20-site.md) | A site that shows what Pinax does and how to use it |
| [EP21](ep21-releases.md) | Releases, which a person without Nix installs |
| [EP22](ep22-related-pages.md) | What a store knows is found, and kept in step |
| [EP23](ep23-app.md) | Pinax is an app a person launches |
