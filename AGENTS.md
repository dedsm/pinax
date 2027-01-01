# Pinax: rules for agents

Pinax is a local-first second brain that coding agents keep: plain markdown in git, encrypted with git-crypt, with a
CLI (`pinax`, Rust) that owns the schema and refuses invalid changes. Read this file before any work here.

## Where things are

| Path | What |
|---|---|
| `docs/design/architecture/architecture.toml` | The architecture declaration: every context, its paths, the facts it owns, what it reads and the outside systems it uses. The single source of truth for boundaries |
| `docs/design/architecture/glossary.md` | The published language: every term that crosses a boundary or reaches a user (commands, flags, exit and refusal codes, store files, contracts) |
| `docs/design/epics/` | The epics and their stories (`index.md` says the format); `scripts/dev epic` reads them |
| `docs/design/decisions/` | Decision records (`_template.md`) |
| `crates/` | One crate per context (domain core, ports), adapter crates, and `crates/pinax-cli` (the `pinax` binary: the composition root, nothing else) |
| `tests/` | `pinax-spec`: the black-box specification. `tests/src/lib.rs` is the harness, `tests/tests/<name>.rs` the tests (one test binary, `tests/spec.rs`, each file a module of it), each starting store the harness offers built once a run and copied into each test (`tests/src/starting.rs`), `tests/src/browser.rs` the headless browser the web app's tests drive through the harness (`pinax_spec::Client`), one or several for the whole run and a private window in one of them for each test (see "The browsers of a run"), reached by `playwright-rs` (D-058), which downloads nothing: `scripts/dev` points it at the browser the flake pins (PINAX_BROWSERS) and, through `tests/driver/`, at the driver `web/package-lock.json` pins (`playwright-core`), which is given only the variables it reads, and no home; `tests/src/hearing.rs` holds what the page asked and was answered, `tests/src/request.rs` the requests a test makes with no browser, `tests/pictures/` the states of the web app's screens and the invented stores `scripts/dev draw` draws them over, `tests/src/opened.rs` which files of the store a run opens, as strace tells (Linux alone, D-082), `tests/src/filmed.rs` the walks the site's videos show and the invented store they go through (D-074), `tests/src/hc.rs` the hc the sessions run in (the dev shell's, PINAX_SPEC_HC, never the person's) and the agents they start, `tests/src/herdr.rs` the program that stands in for herdr's (D-071), `tests/src/timers.rs` the one that stands in for systemd's or launchd's and `tests/src/desktop.rs` the desktop's notifications (D-078), so no test starts a timer or shows a message of the person's, `tests/src/app.rs` the virtual screen the Pinax app is started on, with a window manager and the hands that press its keys (on Linux alone, D-092), `tests/src/electron.rs` the program that stands in for curl, which hands `pinax setup` the makers' archive the dev shell has (PINAX_ELECTRON_ARCHIVE, D-094), `tests/fixtures/` the trees they plant (`archcheck/`: one planted crossing each) |
| `xtask/` | The epic reader, and the reader of the Home Manager module's switches, which the site's check asks |
| `web/` | The web app's browser side (D-043): TypeScript and React on Primer, xterm.js for a session's screen, built by vite into `web/dist`, which `pinax-web-server` builds into the binary. `web/src/ui/` alone imports the design system, `web/src/network.ts`, `web/src/storage.ts`, `web/src/clock.ts`, `web/src/history.ts` (the page's address and its history) and `web/src/desktop.ts` (the two windows the app lends its page, D-102) and `web/src/file.ts` (the browser's own window for a file, D-103) alone reach theirs, `web/src/shared/shortcuts.ts` alone reads which key is pressed and declares each shortcut, and `web/src/generated.ts` is Pinax's own types. Each thing a person does has a folder, `web/src/features/<name>/`, and what several use is in `web/src/shared/` (D-075; see "A new screen, change or box of the web app") |
| `app/` | The Pinax app (D-089, D-092): the few files Electron runs, a window around `pinax web`, with no packages of their own. `says.html` is the one page that is the app's, shown when Pinax's is not; `nix/app.nix` packs it for the Home Manager module, and `pinax setup`, which has these files in it, puts them beside an Electron it fetches. `setup/` declares what both say of the app (Electron's version and sums, its entry in the menu, its names and icon: D-094); a newer Electron is a change of `setup/electron.json` with the flake's |
| `site/` | Pinax's site, https://dedsm.github.io/pinax (D-074): Starlight in Pinax's colours (D-090), with packages and a lock file of its own, importing nothing of the web app. `site/src/content/docs/` has the front page and the four parts (`tutorials`, `guides`, `reference`, `explanation`); `reference/` is generated and never edited; `site/unnamed.yaml` lists the commands and screens no page names yet, and the choices of the install its guides or the agent's text leaves out, with why; `site/public/install-with-an-agent.md` is the text an agent follows to install Pinax with a person, served as it is. Its pictures are drawn when it is built, its videos recorded when it is published, and neither is ever committed. A block of commands is `console`, each line that is typed after `$ ` and what it prints under it, which `tests/tests/site.rs` runs in the page's order, or `sh unrun="<reason>"`. `.github/workflows/site.yml` publishes it after a merge, and nothing waits for it |
| `changelog.d/`, `CHANGELOG.md` | The notes of the changes who uses Pinax meets, one file a change (its `README.md` says how one is written), the folders of those each release gathered (`changelog.d/<version>/`), which `pinax sync` still tells (D-091), and the changelog the next release's pull request gathers them into (D-077; see "Commits") |
| `.github/` | CI's workflows: `ci.yml`, `mac-package.yml` and `site.yml`; `title.yml`, which reads a pull request's title, and `release-pull-request.yml`, which keeps the next release's pull request open after each merge (D-077); the settings of the four tools these two and the checks run: `committed.toml`, `pinact.yaml`, `towncrier.toml` and release-please's two files; and `release.yml`, which builds and publishes a release once that pull request's merge has made its tag, written by `nix develop -c dist generate` from `dist-workspace.toml` and `build-setup.yml` and never edited, with its jobs `release-notes.yml`, which gives the release its text, and `release-trial.yml`, which installs and takes off what was built on each system before it is published, and `release-again.yml` (`scripts/release-again.mjs`), which asks a release's run again for the jobs no machine took; `release-rehearsal.yml`, what a release would build, built and tried with nothing published, written from `release.yml` by `scripts/check.d/rehearsal` and never edited, and `release-rehearsal-nightly.yml`, which starts it each night when what a release holds or is made by changed (D-077); and `dependabot.yml`, what Pinax is built with, whose updates Dependabot proposes each week (D-109; see "The updates of each week") |
| `tools/archcheck/` | The declaration's check (see "Checks") and the generator of every non-adapter crate's `clippy.toml`, of the root's, which holds the longest a function may be and no ban and which clippy reads for the adapters and the tools (D-086), and of the loop's table of the declaration (`.claude/skills/pinax/loop/declaration.json`, D-005) |
| `scripts/dev` | Every command the build loop runs: `epic`, `test`, `compile`, `draw`, `check` (whose conformance checks `scripts/conformance` runs) |
| `scripts/check.d/` | The conformance checks `scripts/dev check` runs after the Rust phases (see "Checks"); a check whose header holds `# check.d: beside the build` needs nothing the check builds and starts with them, its output printed in its turn, and a failure anywhere ends every part still running |
| `nix/`, `flake.nix` | The package, the app's (`nix/app.nix`), the dev shell, the sums of what CI downloads in place of Nix (`nix/ci-downloads.nix`), and the Home Manager module (`nix/module.nix`) with the flake's checks of it (`nix/checks.nix`) |
| `skills/` | What connects an agent, embedded in the CLI for `pinax setup` and read by the module (D-078): the skill (`pinax/SKILL.md`), beside the store manual the CLI embeds; each agent's manifest and hook; `agents.json`, where each goes and the marks of who wrote it; and `reminders.json`, what the reminders' timer is called and when it runs |
| `scripts/with-browser`, `scripts/run-browser.mjs` | What `scripts/dev` runs the tests beside: the browsers they share (see "The browsers of a run") |
| `scripts/sandbox-grant` | What lets the sandbox start on CI's Linux machines, granted to its program alone, and the proof of both |
| `scripts/release-trial` | What each trial of a release does in the home it runs in, a clean system's: installs it, uses it, takes it off and looks for what is left (D-077); the tests run it too, and never run it in a person's home |
| `scripts/gather-notes` | What the next release's pull request does with the notes: the changelog written from them, and each moved into the release's folder (D-077, D-091) |
| `scripts/site` | The site, built with the pictures its pages show and, with `--videos`, their videos recorded first; `scripts/dev site` runs it in the sandbox |
| `scripts/doc-examples` | Whether a crate may hold a doc example, which `scripts/dev check` asks before the doctests |
| `scripts/shares.mjs`, `scripts/test-times`, `scripts/test-times.json` | The check's shares of the workspace's tests, balanced by their measured time: the planner `scripts/dev check --tests-share` runs, the script that refreshes the times from CI's and the full check's reports (`scripts/test-times --ci <dir>… --local <dir>…`), and the times |
| `scripts/nextest.toml` | cargo-nextest's config: the JUnit profile `scripts/dev test --junit` and `scripts/dev check` use |
| `.claude/skills/pinax/` | How a page of the site and its video are written (`/pinax:site`), how an idea becomes a design a person agreed to and its stories (`/pinax:idea`), and the build loop: `/pinax:feat`, `/pinax:review`, `/pinax:retro`, and `/pinax:drive` (the session that starts the builds a person said to build (`drive/next` lists them) and lands the specs, its scripts in `drive/`), driven by `loop/loop.mjs`, each step in a file of its own beside it, which `loop/map.md` lists (its Pinax specifics in `loop/config.json`, its records in `tmp/loop/`, its reports and retros shared on `origin`'s `loop-records` branch, which holds no home path, person's name, host name, processor model, power state, clock, email address, key, session id or time a run began or ended and is never pushed by hand: D-037); `README.md` says how it works. A build starts with the brief, which prints the story's section, writes its code while its tests are read, and once a quick gate has passed sends the change as a draft that CI and its reviewers read at once, landed by the command that waited (D-069); nothing in the loop or the story says how to build, which the architecture's checks, red, the tests reviewer and the reviewers judge (D-024, D-028) |
| `.claude/agents/pinax-reader.md` | The read-only agent the loop's reviewers and retro proposer run as |

## What defines Pinax

Three things say what Pinax does: the glossary (`docs/design/architecture/glossary.md`, the published language: commands,
flags, exit and refusal codes, text and `--json` output, store files and their format, contracts, the hook protocol),
the black-box tests (`tests/tests/`), and the decision records (`docs/design/decisions/`). A story says what changes.
Where the three are silent on a behaviour, the story decides it, and the glossary records it in the same change (D-040).
None of them says how Pinax is built, which the rules below, the declaration and the reviewers judge.

What other programs and agents read stays exact: the published language. Behind it, a different implementation that does
the same job is fine, and is preferred when an established library gives it (rule 10): an algorithm whose results differ
in edge cases that change no outcome a user relies on, or a message worded differently when nothing parses it. Pinax is in
use, installed by its Home Manager module, where an update is a rebuild and asks for no step by hand. So an option, a file or
a command that a configuration may name is never removed or given another type at once: it is deprecated first, still
working, with a warning that names what replaces it, by what nixpkgs has for that (`lib.warn`, `lib.mkRenamedOptionModule`
and the like), and it goes in a later release (D-078). What a store's history holds stays readable for good, since history
cannot be rewritten (the glossary's "What an adopted history holds").

**Who it is for.** A store is one person's, written on one machine. Nearly always one write happens at a time; at most
two or three sessions have it open and write now and then. What that use meets is built for and tested: another
session's edit is never lost, no page's text reaches a remote in the clear, a locked store stays shut. What it does
not meet is not built for: git's own lock is enough between two writes, and a command that finds it taken says so and
is run again; no retries, probes, recovery steps or tests for many writers, hostile local programs or a stop at every
instant. The text of a page is edited by hand by people and agents, and that is noticed. The repository is Pinax's to
handle: commits are to be made with `pinax commit` alone, and git's settings, the encryption and Pinax's own files are
taken as Pinax left them. When a tool or library in use does the job but for a rare case, that case is asked about,
with what it costs, and is never by itself a reason to build our own.

How well a person protects what is theirs is their choice (2026-12-30). Pinax recommends the strong way and says what a weaker one
risks, once, in plain words, where the choice is made; it does not refuse the weaker one, ask twice or keep reminding.
What Pinax itself promises stands whatever they choose: no page's text in the clear on a remote, a locked store shut.

Never read or write a real store.

## Rules

The simplest thing that does what was asked, and nothing more.

1. **Contexts own facts.** Each crate under `crates/` belongs to one context of the declaration. Only the owning
   context writes a fact; another reads it through the owner's public API (`pub` items of its crate root), never its
   internals. A dependency between context crates must be declared in `reads`, and a module `reads` names that no file of
   the crate imports is refused, so it is taken out in the change that stops using it (D-086). Never weaken the declaration, a
   `pub(crate)`, a lint or a check to make a change pass: changing the map (all the declaration says: the contexts,
   their paths, `owns`, `reads` and `uses`, their surfaces, kinds and ports, all but which files a published part
   names) is a decision record, in the same change, and a second reviewer. Naming a file in its context's published
   part, in a row for a part the glossary lists, is no map change but rule 7's bookkeeping, fixed in the story whose
   finding asks for it (D-005).
2. **The domain is pure.** Domain code takes values and returns values. The clock, randomness, the file system,
   environment variables, processes (git, git-crypt, gpg, hc, herdr-app, systemctl, launchctl, curl) and the terminal are reached only through ports
   (traits in the domain crate) implemented in adapter crates. Domain tests use in-memory adapters: no temp
   directories, no processes, no real time. Clippy's bans (`clippy.toml`) hold it outside adapter crates; they are
   generated from the declaration, never edited.
3. **One adapter per outside program.** Its output is parsed into a type in the adapter, once; nothing else parses
   git's or gpg's text.
4. **Every fact has one source.** Status and kind values, page fields, config keys, refusal codes and contract shapes
   are each declared once (a Rust type or table) and everything else is derived from it: validation, help text,
   JSON schemas (generated from the types), the manual's tables. A generated file is checked for freshness by
   `scripts/check.d/`, never kept by hand. If you find yourself writing a check that compares two copies, derive one
   from the other instead. The same holds of a run: what it has read or worked out is handed on, never read or worked
   out again. Before writing a reader, a walk or a cache, look for the one that is there, and use it or widen it: a
   second way to do what the program already does is a high finding (D-082), and an option, a fallback or a mode is such
   a way too. One exception stands: a person's answer that asks for it, dated, in the story's `Agreed` line or an accepted decision
   record (rule 12).
   Every setting of Pinax's has its place in a configuration file, `pinax.toml` or `local.toml`, and a variable only overrides
   it for a run: what no terminal starts sees no variable of a shell. No path of a program Pinax runs is written there (D-093).
   `tests/tests/one_reading.rs` fails when a command that only reads opens a file of the store twice, but where D-082 excepts it.
5. **Invalid states cannot be written.** Newtypes and enums for page references, slugs, dates, statuses, store
   states and refusal codes; parse at the edge, never re-validate inside. Outcomes are typed results; a refusal is a
   code from one enum with its remedy, never a string matched later.
6. **Deterministic output.** The same store and clock give the same bytes, in text and in `--json`. Text and JSON
   render one computed view. An id that must not duplicate is derived. The clock comes from the clock port; the
   binary's composition root picks the fixed clock when `PINAX_NOW` is set (the one test seam, part of the published
   language). No `if testing` branch anywhere else.
7. **The published language is pinned.** A change to a command or flag, an exit status, a refusal code, a store or
   machine file, a contract, text or `--json` output pinned outside the contracts, a commit message or mark, an
   environment variable, the hook protocol or the test seam updates `docs/design/architecture/glossary.md` and, for a
   contract, bumps its version. The declaration's `published` key names which context's paths hold each (D-005).
8. **Tactical patterns only where invariants need protecting**: the commit gate, the encryption state and the write
   set of a commit. Elsewhere, plain functions over plain types. A function of the product, the adapters or the tools is at
   most 150 lines, by clippy's `too_many_lines`, and none is let off: only a test's own build is, by the line at the
   root of each crate that holds unit tests (`#![cfg_attr(test, allow(clippy::too_many_lines))]`) and of each file of a crate's own `tests/`. How long a file is no check asks: one
   that has grown long is a question of the retro's, which has it split or says why it stands whole (D-086).
9. **Tests are black-box first.** Behaviour is specified by `tests/tests/*.rs`, driving the binary through the harness
   (`pinax_spec::Sandbox`: its own home, GnuPG home, git identity, store path and fixed clock). A story is a vertical
   slice whose done check is black-box tests: they specify behaviour, never structure, which comes from the
   declaration (`docs/design/epics/index.md`, "Slicing"). Unit tests inside a crate cover its domain with
   in-memory adapters, and what the binary cannot show. No test sleeps, reads the real clock, or touches anything outside
   its sandbox. A helper several tests need goes into the harness once. A test opens a browser only for what the
   page's own code or the browser decides (what a click sends, focus, the keyboard, layout, live updates); what the
   server decides is asked of the server, with no browser. So what a new screen needs of the browser is a walk, or a
   step of one: a test that goes through the screen in named steps (`pinax_spec::walking::step`, which looks at the page
   after each), at most about twelve, from a store and a window of its own. What the server decides is a row of a table
   (`tests/tests/asks_inbox.rs`).
   A file whose name says it is the browser's (the loop config's `browserFiles`: `web*`, `site*` and `browser*`) holds only tests that open one, since the gate leaves those files to CI. A test there that
   passes and never asked for a browser fails, in any run: `scripts/nextest-timed`, which nextest runs every test through, refuses it and says to move it to a file of another name, or, when it stays on purpose (it alone
   takes more than ten seconds of CPU, or it is about how a browser is given to a test), to say why in the test itself, `stays_though_it_opens_no_browser("<why>")` (D-069).
   A test of the page waits for what it checks, never looks once: `has` and `waits_for` of what is read (`pinax_spec::waiting`), `shows`, `gone`,
   `lists`, `is_at`, `has_value` and the like look again until it is so, or fail saying what was wanted and what the page had last. A key and typed text name
   the part of the page they are for (`press_on`, `type_on`) and are sent once it has the focus. The generated bans refuse the harness's other reads of the page and its keys that name nothing. What was
   heard of the browser is no part of the page and is not banned: `traffic`, `cookies` and `complaints` tell what came so far, so they are asked after a
   sign, or by `hears`, which waits for a request. One instant is for what did not happen or did not move, looked for after a sign that it would have by
   then (`has_by_then` and `never_says` take the sign, wait for it and look once, since a wait would hide a fault that puts itself right); for what is so at
   once; and for what a wait has no part in: a walk of the keyboard, whose key goes from wherever the focus is, and a file read through the page. Where
   those two do not serve, the one statement is allowed, `#[expect(clippy::disallowed_methods, reason = "<the sign, or why at once>")]`, never a function, a file or a module.
10. **Established libraries and tools before our own code.** Before writing a parser, a format, a matcher, a scanner,
   a check or a test helper, look for a maintained crate or a feature of the tools already in use (clippy lints and
   `disallowed-methods`, cargo, rustfmt, the Nix checks) and use it; follow the ecosystem's usual practice. Tests use
   `insta` for golden output (the published language) and `proptest` for grammars and
   codecs, beside the harness. Write our own only when no library does the job (behind the published language a
   library's slightly different results are fine; see "What defines
   Pinax") or the one there is would cross a
   boundary rule, and say why in a decision record, its number cited
   on a line of its own (D-003, D-031).
   A tool, a library or a feature of either is not turned down for a rare case on the builder's word: such an exception
   stands only with a person's answer, dated and naming the case, in the decision record (rule 12). A record written with
   the change is not that answer, and without one the exception is a high finding.
   A crate is taken with its default features. Turning them off, or leaving out a feature a crate offers, is a choice
   with its reason in a comment beside the dependency: what the project gives up and why it does not need it. A
   crate's performance features (`perf` and the like) are never dropped for binary size or build time alone, and a
   feature turned off is measured on a real store's commands before it lands.
11. **Rust code holds no comments** but two kinds: a `///` a program prints or writes (a command's or a flag's help, a
   description in a contract's JSON schema), and a line that is only a decision record's number (`// D-031`). A reason
   the code cannot show lives in a name, in a test that fails when it is ignored, or in a decision record: why code is
   our own in D-031, what an outside program makes the code do in D-042. `scripts/check.d/prose` holds it (D-041).
   Elsewhere (the loop's scripts, shell, Nix, TOML) a comment gives a reason the file cannot show, or is one a program
   reads. What the code does, and how it came to be, is for the names and for the epics, the decision records and the
   proposals list.
12. **No text names a person.** No text of the repository holds a person's name, email address or home path: the epics, the
   decision records, the proposals and the change's own description among them. A decision is itself, its date and its reason,
   with no one it is by and no words of a person's quoted; `the owner` is written only where the text is about who acts.
   Where a rule asks for a person's answer, it is known by where it stands and by its date: a story's `Agreed` line or an
   accepted decision record, which names the case and quotes nobody. What a builder chose is said as the builder's choice, in the
   change's description, and never written as such an answer. The licence, the authors of commits and git's history stay as
   they are, and so do the names a test, or the check `prose`, needs to refuse one or take it out; what is invented for an
   example names nobody.

## Commands

Run from the checkout root; `scripts/dev` enters the flake's dev shell itself:

- `scripts/dev test [--junit <file>] [--repeat <n>] <path>…`: tests at a black-box test file (`tests/tests/<name>.rs`), one test
  (`tests/tests/<name>.rs::<test>`), or a crate (any path inside it), in one cargo-nextest run (doctests run in
  `check`); `--junit` writes its JUnit report (nextest's, node's for the loop's own tests, or both in one), which the loop's
  red step reads; `--repeat` runs each test n times, whatever fails, says of each that failed how often it did, and fails when one did: how
  a test that fails now and then is found, and how one put right is shown to be; `send` runs so, 20 times, each test of the browser a story adds or changes.
- `scripts/dev compile`: what the full check compiles (the web app, clippy's part, the binaries, the tests), and the
  black-box tests as `test` compiles them alone, nothing run: what `drive/compile-main` keeps `main` compiled with.
- `scripts/dev sandbox`: whether the sandbox starts on this machine, or why not.
- `scripts/dev check [--junit <dir>] [--without <check>]… [--tests-share <i>/<n>] [--since <rev>] [--no-run] [--for-cache] [--no-browser] [--nix]`: formatting, clippy with
  warnings denied, every test (the workspace through cargo-nextest, then its doctests when a crate holds a doc example: with none it
  leaves them out and says why, since rustdoc would build every library to run no test), and `scripts/check.d/*` (the loop's tests beside the
  Rust phases, only when the change touches the loop's paths, the loop config's `loopPaths`, more of them than the loop's epic, which none of its tests reads (`loopText`), against `origin/main`
  with the working tree's changes: otherwise it says it skipped them and why); `--junit` writes the JUnit reports of the tests it runs into `<dir>` (nextest's as `cargo.xml`, the
  loop's tests' as `loop.xml`, whole or not at all), which the loop's gate reads; `--without <check>` leaves that
  conformance check out and says so (CI's check jobs leave out `loop`, which its two loop jobs run; the gate never does);
  `--tests-share <i>/<n>` runs the i-th of n shares of the workspace's tests, balanced by their measured time
  (`scripts/shares.mjs` over `scripts/test-times.json`, which `scripts/test-times` refreshes; a test with no measure
  placed by count), the build in each,
  formatting, clippy, the conformance checks and the crates' unit tests in the first, every other building the black-box tests alone, the doctests, when a crate holds a doc example, in the last (CI's check, in six on Linux and two on
  macOS). A change of documents alone (the loop config's `documents`: the specs' epics but the loop's, the decision
  records the loop does not read, the architecture notes, the web app's pictures and guide, never the README, which black-box tests read; against `origin/main` with the working tree's
  changes, or the range since `<rev>` with `--since`, as CI asks) runs only the conformance checks that read them
  (prose, archcheck, commits and icon, whose header says `# check.d: reads documents`, archcheck built alone) and says what it left out
  and why; the gate takes that as the change's check. A change of the loop's own files alone (the loop config's
  `loopOwn`: `.claude/`, AGENTS.md, the epics' index, the loop's epic, the proposals list and the decision records the
  loop reads, none of which a Rust phase reads) runs no Rust phase either: only the checks whose header says
  `# check.d: reads the loop's own files` (prose, archcheck, commits, rehearsal, the loop's tests, which run only when a loop path but its epic changed),
  saying what it left out and why, and the gate takes that as its check too. A change of both kinds and no other file runs the
  checks of either header and no Rust phase, the loop's tests by the same rule, and the gate takes that as its check as well; a change of any of the
  three takes no turn of the machine at the gate. Any other change runs every check. `--no-run` builds what the tests need and runs none (CI's run of a merge whose
  compile cache's key is new), the black-box tests alone among it, as every share but the first builds them, which
  `--for-cache` has share 1 build first beside its own (CI's push to `main`, whose share 1 alone saves the compile cache).
  `--no-browser` runs everything but the tests that open a browser, those of the black-box files named `web*`,
  `browser*` and `site*` (and, of the loop's, its map's freshness and the size of its test files alone), and a test among those it runs that asks for a browser fails:
  what a story's gate runs, whose whole suites are CI's (D-069).
  `--nix` then runs `nix flake check` (as CI does; stage new files first, the flake sees only tracked files) and
  `scripts/mac-paths` (CI does not: a tree that differs by an epic alone gives the Mac package, before its date is written in, the same store path, one
  that differs by a crate's source or `flake.lock` another).
- `scripts/dev mac-paths`: `scripts/mac-paths` alone, what of a done check's `--nix` CI does not run, which `send` runs beside
  the reviewers.
- `scripts/dev epic <epic | next> [--story <id>] [--at <rev>]`: the next ready story, as JSON (`--at`: the epics as that
  commit holds them); `scripts/dev epic stories [--at <rev>]`: every epic's stories, by their title, their status, the day a person said to build them, what an open one
  waits for, the `person` criteria a landed one still owes and the lines of their sections, and its criteria; `scripts/dev epic problems [--at <rev>]`: every epic's problems, which the gate asks of a change
  to the specs alone; it fetches the crates first, as `test` does, so it runs on a cargo home that never fetched them.
- `node .claude/skills/pinax/loop/loop.mjs start <epic> <story>`: the command line that starts a story's build
  session, `claude` at the model and the effort the story's brief sets the builder (Opus at the builder's effort
  its declared risk and size set: medium at low and medium risk, and at high risk medium for an XS or S story and high for an M one) with `/pinax:feat <epic> <story>` as
  its first message and `SKIP_PINAX_HOOK=1`, which silences the installed session hook in the build. A build
  session is started by it: nothing inside a session changes its effort, so the brief's effort holds only when the
  session starts at it. Every reviewer the loop starts runs at high effort whatever the session's, as the agent it
  runs as (`.claude/agents/pinax-reader.md`) sets it.
- `scripts/dev site [--videos] <dir>`: the site built with its pictures into a folder of the checkout; look at it when you change a page or its look.
  Its videos have their first screen alone unless `--videos` records them, which takes about a minute for each and which the publishing workflow alone does in CI.
  A page's video, `<Video of="<walk>">`, is a walk of `tests/src/filmed.rs` that presses what the page's numbered steps name in bold, in their order, so a
  step and the walk change together; watch it when you change either.
- `scripts/dev draw [--screens <dir>] (--list | <dir>) [<screen>[-<state>]…]`: the web app's screens drawn from the built binary over
  invented stores, in the sandbox, into a folder of the checkout: a picture for each state a screen declares
  (`tests/pictures/`), light and dark, 1440 and 760 px wide, listed on stdout. Look at them when you change a screen, beside
  the guide and its pictures (`docs/design/web-app/`). A new screen declares its states there, under a file name no other screen has, or the command fails naming
  it. The full check draws one screen, to prove the command; the design reviewer's run draws them all, at the change
  and at its base (D-047).
- `scripts/dev cargo <args>…`: any cargo command (build, test, clippy, fmt, add…), in the sandbox, `web/dist` built
  first when the web app changed, as `test` and `check` do (`web/node_modules` is installed, before the sandbox, from
  `web/package-lock.json`, no package's scripts run). Never run a bare
  `cargo`: it runs outside the sandbox. An agent's shell may have the dev shell's tools on its PATH (a
  checkout can pin direnv's PATH in its ignored `.claude/settings.local.json`) or none; `scripts/dev` enters the dev
  shell and the sandbox either way.

CI and check time are measures every change answers to, as its dollars and minutes are. The gate records its
check's wall and own CPU per phase (from `phases.tsv`, which the check writes beside its JUnit reports: each phase's
user and system time from bash's `time`, so another build's work never counts, and the dependencies and the workspace's
crates that clippy, the build and a share's build of its tests compiled) and flags a phase by its own CPU, grown past the loop config's `checkTime`
threshold against the base's last gated build measured alike (on the same machine in the same power state, whichever worktree made it, warm, compiling the workspace's
crates or none of them as this check did), a check measured cold, or noisy, set against nothing; the `ci` step records each run's
and each job's wall and what each check job's compile cache restored, read from its cache (a step after rust-cache's
restore names it warm, partial or cold), never predicted (`tmp/loop/<story>/ci.json`, kept in the report); health
flags a run past its CI baseline by the threshold, a warm job past its own median (its last `last` warm runs, those in which it ran none of the tests it is there for, or kept no record of one, left out and set against none) by the
threshold, and a loop share longer than every other job (`health.ci`), printing the ceiling as a target with the longest
job's gap to it, and a run with a cold job named and left out of the baseline; and the closing reviewer
asks, by CI's first run of it, as far as that run had come when the fixes were pushed (a job that had not ended is health's to judge once the story lands), whether a change adds time, and the general one whether it adds a dependency, a job or a step, added time being a finding like any other (`.claude/skills/pinax/README.md`, "CI and check time").
The test suites' speed is a measure every change answers to too, and every retro asks for it: the check records
the CPU (its processes' included) and wall of each test and loop test file it ran, at a build's gate those that open no
browser, the machine it ran on with its power state, and the load at each phase's start and end; CI's jobs record each test's wall
with their runner's kind. Locally it is judged by CPU as measured, divided by nothing, by counts and by shares, never by
wall; on CI by each test's wall: seconds are set only against the same machine's in the same power state, one whose state is not known against none (CI's against the same runner
kind's), a run whose load was past the cores as it began or as its tests ended is recorded as noisy and judged by nothing, and counts and shares are
compared across machines.

`test`, `check`, `compile`, `draw`, `site`, `cargo` and `conform` run in a bubblewrap sandbox: the checkout and the cargo home's crates writable, a
fresh empty home, no network, no agents, no display, none of the caller's variables but those the check reads, and of the
machine's own settings the short list `scripts/dev` holds (`MACHINE_FILES`). It is the same on every Linux machine, CI's
included, and where it cannot start they fail and run nothing (D-065). Only cargo's commands that resolve or edit manifests and run no
project code (`scripts/dev cargo add`, `remove`, `update`, `generate-lockfile`, `fetch`, `tree`, `metadata`) run outside it, for the registry. The same here and in CI: the sandbox, the tools and the fonts
(the flake's), and the check. Not the same: the machine's speed; macOS, which has no such sandbox and draws with its own fonts; and what CI
runs without Nix, in no sandbox: the loop's own tests and, for a change of the loop's own files alone, prose. On CI's machines Ubuntu forbids a sandbox's start to every program: a step of
each Linux check job grants it to bubblewrap alone and proves it (`scripts/sandbox-grant`). The crates and the npm packages of the web app and the site
are fetched before the sandbox starts, no package's script run. Never run a tool of `web/node_modules` or `site/node_modules`, `npm` or `npx` bare, for the reason `cargo` is not:
`scripts/dev conform <check>` runs one conformance check in the sandbox. A test that needs the network is wrong.

Run every command directly, never through `bash -c`/`sh -c` and never after `cd … &&`: those ask the person at the
desk for approval, and the build runs unattended. Put anything longer in a script under `tmp/scratch/` and run it.
Scratch files go in the checkout's `tmp/` (ignored), never `/tmp`.

### A new command, or an option of one

A command's options, with their help and what depends on them (whether it writes, whether it may ask), are declared in the
file of the command, `crates/pinax-cli/src/cmd/<name>.rs`, above what it does (D-079). `crates/pinax-cli/src/args.rs` keeps the
list of the commands, each with its line of help and its class, the options all of them take, and what the options of several
use. So a new option goes in its command's file alone, but for the first of a command by which it writes, never asks or
commits: `class`, `never_asks` or `commits` in `args.rs` then asks that command's own. A new command is a file, its `pub mod` and its line of `run` in
`crates/pinax-cli/src/cmd/mod.rs`, and its place in the list.

### A new screen, change or box of the web app

It goes in the folder of the thing a person does with it, `web/src/features/<name>/`, with what it asks of the server: a
screen in a file of its own name, a change in `changes.ts`. A new thing a person does is a new folder, a row for it in
`web/dependency-cruiser.config.js`, which says what each feature may use, and its line in `web/src/app.tsx`, the root, which
alone imports every feature. The feature's `index.ts` is all another may use of it: the screens it opens (`kinds`), the
addresses it answers for (`place`), its boxes (`boxes`), what it does when the store is read, shut or left, and when what is private is hidden or shown again (`follower`, whose `hides` drops every private word the
feature holds or draws, putting aside what was typed and is kept nowhere else, and whose `shows` brings that back: D-076), and the
pieces a feature in a row above draws. A piece that is one feature's stays there and is offered so, as the picker of a page is by
`find`; what is no one feature's, or is needed by two the rows keep apart, goes to `web/src/shared/`, which imports no feature: `shortcuts.ts` (every key the app takes, with what it does and where, which the site's page of them is made from: a new key is a row there, asked for with `isPressed`), `opening/`
(following a screen), `saving/` (a change, its undo, the box asked), `frame/`, `list/`, `part/` (a titled box of a screen, and a setting's switch), `sheet/` and `text/`. Moving a feature
to another row is a decision record (D-075).

What the server does for that thing is in folders of the same name (D-079). `crates/pinax-web/src/<name>/` has its requests and
what they are answered with: its `Asks` says what it needs read or written, and `offers` which requests are its own, each a read,
a screen that is followed or a change, and `.private()` when it is refused while what is private is hidden.
`crates/pinax-cli/src/cmd/web/<name>.rs`, a folder when it is several files, reads the store and puts its screens together, and its `asks` fills
those `Asks`. A new thing is a folder in each and its line where they are all named: `crates/pinax-web/src/lib.rs` (its `pub mod`) and
`app.rs` beside it, and `crates/pinax-cli/src/cmd/web/mod.rs`. An answer says in its own folder of `pinax-web`, beside its type, whether it
may be shown while what is private is hidden (`shareable!`). A folder offers what its root names and keeps the rest private; one feature may use another one way, never in a circle,
straight or through a third; what several use goes to `shared/` in either crate, which uses no feature.

### A page of the site

A change of what a person sees or runs changes its page in the same story: the steps that name it, the video that shows it, the
command and what it prints. The checks find a name, a command or a link that is gone, not a sentence that is no longer true, so
read the pages that name what you change, and the agent's text (`site/public/install-with-an-agent.md`).
A story that changes how Pinax is installed changes both the install guides (`tutorials/your-first-store.mdx` and `guides/connect-an-agent.md`) and that text:
a switch of the Home Manager module, or an option or a question of `pinax setup`, that either does not name fails the check `site`, unless `site/unnamed.yaml` says why. `/pinax:site` (`.claude/skills/pinax/skills/site/SKILL.md`) says how a page of each part and a video are
written, and what to do when a check fails.

### The shapes a screen is looked at in

A test that looks at a screen's contrast and its fit in both schemes and at both widths does it in two shapes, light at 1440 px wide
and dark at 760 px, which `pinax_spec::reading::SHAPES` names once, and never in all four pairs: a fault that only light at 760 px or dark at 1440 px shows is met
by who sees it, a person or the design reviewer, whose pictures are drawn in all four. A test that looks at
fewer, or at another width, keeps its own (most lists, Find a page), so such a screen is not seen in both shapes. The keyboard is walked in one shape.

### The browsers of a run

A run of `test`, of `draw`, of a share of `check` or of `cargo` has headless browsers its tests share: one for every 24 cores of
the machine, at least one, so one on a desk of 24 as on CI's 4, and two on a machine of 48 (`cores` in `tests/driver/browser.json`, the one place that
says it, chosen by the measures D-058 holds). Each starts inside the sandbox when a test is first given to it, a run that
needs none starts none, and all end with the run, passed, failed, interrupted or killed. `s.client()` gives a test a private
window in one of them, the one with the fewest tests in it (cookies, storage, clock, held answers), closed when the test ends. A test that uses what a browser has only once, the clipboard, or that ends its browser, asks for
`s.client_with_a_browser_of_its_own()`; the harness refuses either in a shared one. A test in a shared browser starts no program to reach it; one with its own
starts Playwright's driver and the browser. When a shared browser is
gone each test in it fails, saying so and why, those in another go on, and none is run again. The CPU of them all is in the check's tests phase and on
one line of its own in `tests.tsv` (`browser`), never in a test's: a test whose CPU did not grow may still have made the browser's grow.

## Checks

Each runs inside `scripts/dev check`; run one alone with the command given, and fix it with the one beside it where
there is one. The checks are the source of their own rules: read the script, not a copy here.

| Check | Refuses | Run alone | Fix |
|---|---|---|---|
| formatting | Rust that rustfmt would change, the black-box tests' files (`tests/tests/*.rs`), which cargo knows of none of, among it | `scripts/dev cargo fmt --all --check` | `scripts/dev cargo fmt --all` |
| clippy | any warning, a function over 150 lines outside the tests (`too_many_lines`), and the bans of every generated `clippy.toml` | `scripts/dev cargo clippy --workspace --all-targets -- -D warnings` | the code; after a declaration change, the `archcheck` fix |
| tests | a failing test | `scripts/dev test <path>…` | the code |
| `archcheck` | a break of the declaration, a module a context's `reads` names and nothing of its crate imports among it, a generated file stale or missing, a decision-record number taken twice | `scripts/dev cargo run -q -p archcheck` | `scripts/dev cargo run -q -p archcheck -- --write` |
| `prose` | a comment in Rust code but the two kinds rule 11 allows; story, criterion and proposal ids and a person's name in what those hold and in the living documents | `scripts/check.d/prose`, once archcheck is built (`scripts/dev cargo build -p archcheck`); `--documents` reads the living documents alone, with nothing built | remove them (rule 11) |
| `actions` | an action a workflow or an action of ours uses, but one of this repository, named by anything but the full SHA of a commit | `scripts/dev conform actions` | name it by the SHA its version or branch names, that name in a comment beside it |
| `commits` | a commit since `origin/main`, or the `--since` given, that is no Conventional Commit of a type this repository uses; a merge commit is let through | `scripts/dev conform commits` | its message |
| `notes` | a change of what a release holds (`crates/`, `web/`, `app/`, `skills/`, `nix/`) with no note of it committed since `origin/main`, but one of nothing but versions in a manifest or in npm's lock file (D-109), a note of no kind or not named by a story, a `new` one with no line on how to get or try it, and one whose line names a command, an option or a setting Pinax does not have (an option of the Home Manager module is `nix flake check`'s) | `scripts/dev conform notes`, once `scripts/dev cargo build -p pinax-cli` ran | write `changelog.d/<story>.<kind>.md` (`changelog.d/README.md`) |
| `tools` | `.github/tools.env` out of step with the flake's pins | `nix develop -c scripts/check.d/tools` | `nix develop -c scripts/check.d/tools --write` |
| `web` | in `web/`: what Primer's lint of components and of styles refuses, a plain control, an inline style, a value outside the design system's tokens, a deprecated component, an experimental one not under the number of a decision record that names it, the design system imported outside `web/src/ui/`, the clock, storage, the network, the page's address or the key a person presses (tinykeys, which matches it, too) outside its one file, a shortcut told in words of its own (`aria-keyshortcuts`), a comment but a decision record's number; a feature that uses one its row does not let it, or another's file past its `index.ts`, the shared place using a feature, files that import each other in a circle outside `web/src/shared/text/` (`web/dependency-cruiser.config.js`); a hook of React's called under a condition, an effect that leaves out something it uses, a promise nobody waits for (one let go on purpose is said so, `void`); a type error; TypeScript prettier would change; and, in `app/`, a file prettier would change | `scripts/dev conform web` | the code; its formatting with `scripts/dev conform web --write` |
| `colours` | the colours of the web app (`web/src/ui/colours.css`) or of the site (`site/src/styles/colours.css`, and `code.json` for its code), or of the Pinax app's own page (`app/colours.css`), out of step with what the rule of D-090 makes of the Primer each has | `scripts/dev conform colours` | `scripts/dev conform colours --write` |
| `rehearsal` | the rehearsal of a release (`.github/workflows/release-rehearsal.yml`) out of step with the release's own workflow, which cargo-dist writes, or with the files whose change asks for one (`release.made` in the loop's config), and a job of the release's it does not know | `scripts/dev conform rehearsal` | `scripts/dev conform rehearsal --write` |
| `icon` | the icon of the web app's tab or of the site's that is not `docs/design/web-app/app-icon-small.svg`, and the Pinax app's that is not `app-icon.svg` beside it | `scripts/dev conform icon` | `scripts/dev conform icon --write` |
| `web-types` | `web/src/generated.ts` out of step with Pinax's own types | `scripts/dev conform web-types`, once `scripts/dev cargo build -p pinax-web` ran | `scripts/dev conform web-types --write` |
| `site` | in `site/`: a page in none of the four parts, a link to a page or a part that is not there, a command shown with neither a run nor a reason, a command or a screen no page names and `site/unnamed.yaml` does not list, or one it lists that has a page, a choice of the install that the install guides or the agent's text does not name and that list does not, or one it lists that both name. It judges no workflow: that `main` alone publishes the site is held by the `github-pages` environment | `scripts/dev conform site`, once `scripts/dev draw --list` and `scripts/dev cargo build -p xtask` ran | the page or the list |
| `site-reference` | a page of the site's reference out of step with the commands, fields and settings Pinax declares, or with the web app's shortcuts (`web/src/shared/shortcuts.ts`) | `scripts/dev conform site-reference`, once `scripts/dev cargo build -p pinax-cli` ran | `scripts/dev conform site-reference --write` |
| `loop` | a stale loop map (`loop/map.md`); a file of the loop's tests past the config's `testSteps.file`; a failing test of the build loop, run only when the change touches the loop's paths, more of them than its epic | `scripts/check.d/loop` (`--since <rev>`, `--shard <i>/<n>`) | the code |

## On macOS

Developing Pinax on macOS is supported, its loop included. The loop is tested on Linux alone (D-038), so on macOS it may
fail where Linux does not. An agent that meets such a failure fixes the loop rather than working around it, in a way
that works on both platforms, not in a branch for macOS alone, the loop's tests still passing on Linux.

## Commits

Conventional Commits: `<type>(<crate without its pinax- prefix | build | nix>): <what>`, a body that says why, and
`Story: <id>` as a trailer when the change builds a story. A fix of code an earlier story landed names that story in a
second trailer beside its own, `Fixes-story: <that story>` (`-m "Story: <id>" --trailer "Fixes-story: <that story>"`): the
loop's tally counts it as a defect against the build that landed the code. No attribution lines. `git add` named
paths, never `-A`. Never `--no-verify`, never force-push (GitHub refuses it on `main`; the loop's one forced push is
`push` replacing a story's own `story/<id>` branch with a lease).

A commit's type is one of `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `style` and `test`
(`.github/committed.toml`), which the next release's version follows from. A commit whose change breaks a command, a file
or a contract carries `!` before the colon (`fix(gate)!: <what>`), and `send` titles its story so.

A story that changes what a release holds (`crates/`, `web/`, `app/`, `skills/`, `nix/`) writes its note in the same change:
`changelog.d/<story>.<kind>.md`, one line in the words of who uses Pinax, its kind `new`, `changed`, `fixed` or `removed`,
or `internal` when nobody who uses Pinax meets the change. A `new` one has a second line on how to get or try it, which `pinax sync` tells with it. A story that changes only the root's manifest, lock file or flake
writes one when who uses Pinax meets it, as a fault mended by a newer library. Never edit `CHANGELOG.md`: the pull request
of the next release gathers the notes into it, and a person merges that one, never the loop (D-077). One case alone is edited by hand: the
part of a version that was tagged and never published is taken out, and its notes wait again for the next release (D-077).

A story lands on `main` as one commit through its pull request, merged with a merge commit (D-026): `loop.mjs send`
squashes the story onto `origin/main`'s tip as one signed commit (titled with the story's own title as a Conventional
Commit, `build` where it would be `feat` or `fix` and it changed nothing a release holds, a change of the root's manifest, lock file or flake counting only with a note for who uses Pinax, or when its notes are all `internal`,
its body what the story did and its commits last, each with its own body, its `Story:` and `Fixes-story:` trailers: D-028), pushes it
to `story/<id>`, opens the pull request as a draft with the same title and body, and merges it once its reviewers have
nothing open and its checks passed on its exact head (D-069). One that changes how a release is made waits for its rehearsal on that head too, which no check of `main`'s requires (D-077). A red run of a draft is ordinary news, fixed with what the
reviewers found. `main` takes no direct push: a ruleset on it asks for a pull request and every CI check to
pass on a branch up to date with `main`. The ruleset names the jobs it requires (`check (linux, nix)`, the job that
passes when all six Linux shares did, `check (macos, 1/2)`, `check (macos, 2/2)`, both package jobs and `loop tests (linux,
1/1)`, the job that passes when both jobs of the loop's tests did): a job renamed or split keeps a job of the name the ruleset requires, or no pull request can merge. For now every macOS job is off (2026-12-21: GitHub's macOS runners took no job for hours): CI runs the Linux jobs alone, the macOS jobs' lines in the workflow are commented out, and the ruleset requires the Linux jobs alone; turning macOS back on restores both. `git log --first-parent main` lists the stories, each merge titled
`Merge #<n>: <the story's title without its type and scope>`, with a short description and its trailers; a story's own commits are in its pull request. Every pull request into `main` and every push to
`main` (a merge) runs CI on
Linux and macOS (`.github/workflows/ci.yml`: `scripts/dev check --without loop` in six jobs on Linux and two on macOS, each a
share of the workspace's tests (`--tests-share`), a pull request of documents alone running only their checks in the
first and skipping the rest of each job, as one of documents and the loop's own files together does, a pull request of the loop's own files alone skipping every step of every share but
prose on Linux, ending in seconds while the loop jobs run its tests (none for the loop's epic alone), and a merge whose tree is its pull request head's running no tests, compiling
in the first share only when its compile cache's key is new, so the cache it saves holds what pull requests restore;
and the loop's tests in two jobs of their own on Linux alone (D-038), `loop tests (linux, 1/2)` and `(linux, 2/2)`, which run them only when the pull request or the push touches the loop's paths (`loopPaths`), more of them than the loop's epic (`loopText`), and is no merge whose tree is its pull request head's, and otherwise end in seconds, saying so, and the flake's checks in a package job per
platform); a red run is fixed before the story merges. CI's Nix jobs read the binary cache `dedsm-pinax.cachix.org`,
which holds what the package jobs built on `main` (git-crypt, the crates' dependencies, the package) and
which a machine that installs Pinax may read too. Nix trusts only the public key the workflow pins; only a run on `main`
writes it, after a merge or at the hour, never a pull request's run (the package jobs and the Mac's job, naming the
environment `cachix`, which only `main` may deploy to), and a cache that is down or cold costs a build, never a failed
job. macOS's package is built by `.github/workflows/mac-package.yml`, which nothing waits for: after each merge and once
an hour a Linux job asks Nix for its store path at `main`'s tip (`scripts/mac-wanted.mjs`), the path it has before the date of its source is written into it (D-091, `nix/package.nix`), and a Mac is asked for only
when the cache does not hold that path or gives no clear answer.
The jobs that build a release download node's release archive from nodejs.org, as CI's jobs without Nix do (which download shfmt's program from its GitHub release too), and these, on macOS, hc's from releases.herdr.dev and
GNU bash's release and its patches from ftp.gnu.org (built once, then kept in GitHub's cache), each checked against the
SHA-256 `.github/tools.env` pins (the flake's, from `nix/ci-downloads.nix`) and refused on a mismatch, never against a
sum fetched beside the file.

### The updates of each week

Dependabot opens a pull request a week for each of the flake's inputs, the crates, the npm packages and the actions, and one more each for the crates and the
packages with all their new versions that may break something, a crate's second number below 1.0 among them (`.github/dependabot.yml`, D-109). They wait for a person's word: no session, build or workflow merges, mends or
closes one that no person asked for by its number, even when it passes every check. One that is behind `main` is brought up to it by the comment `@dependabot rebase`.

A red one is mended when a person asks for it, by a commit on its own branch, `build(deps): <what>`, after which Dependabot leaves that branch alone
(`@dependabot recreate` gives it back, without the commit) and `gh pr update-branch <number>` brings it up to `main`. What fails says what to do:

- **the flake's**: what follows the flake has to follow. When the dev shell or `tools` says that node, hc or shfmt moved, pin their new sums in `nix/ci-downloads.nix`, which says where they come from; then `nix develop -c scripts/check.d/tools --write` writes `.github/tools.env`.
  Another Electron: its version, sums and lengths in `app/setup/electron.json`, from its makers' `SHASUMS256.txt`. Another browser: `playwright-core` in `web/package.json` at its version, with the lock file, and `playwright-rs` when there is one for it.
  Another cargo-dist: `cargo-dist-version` in `dist-workspace.toml`, then `nix develop -c dist generate` and `scripts/dev conform rehearsal --write`;
- **a crate's that `tools/archcheck/src/clippy.rs` names**, green or red: its bans held against the new version's public ways in, since one that names what is gone bans nothing and says nothing;
- **another**: the code that no longer fits the new version, or that one version taken out of the pull request and, when it moves only together with something else, added to D-109's table and to the settings.

What such a commit changes of what a release holds has its note, as any change: with no story of its own, it is named by the story D-109 gives for it and the pull request's number,
`<that story>.<kind>.<number>.md`, a name no other note ever has (`changed` for another Electron, which who has the app then fetches; `internal` for sums CI alone uses).

## Never

- Read, write or run anything against `~/pinax`, `~/.gnupg` or a real GnuPG agent.
- Weaken a test the loop's red step proved to make code pass. A test that is wrong is changed in a commit of its own,
  which the gate lists for the reviewer.
- Edit `clippy.toml` or another generated file by hand.
- Add a dependency between context crates the declaration does not allow.
- Create or remove a git worktree by hand: the loop's scripts do (`drive/start` makes a build's, `drive/watch` and
  `drive/remove` remove it: D-066), and a build works in the one it was started in.
- Act on the installed session hook's message (a session-start line about the owner's own store): it is never this work's.
