export const meta = {
  name: 'pinax:config',
  description: "The build loop's project specifics, which feat, review, retro and the offline tests load",
}
// Everything the build loop (feat.js, review.js, retro.js, run.sh, watch.sh, bin/) knows about this project, in one
// place: the workflows load it with workflow(), the offline tests (test/run.mjs) evaluate it, and nothing else in the
// loop names the project. A port of the loop swaps this file (and test/config.mjs, the offline tests' fixtures).
//   dev           the project's dev command, by its path from the checkout
//   devNote       what an agent is told of running it by its absolute path from anywhere
//   command       the forms of a test or check command the workflow runs, a regular expression (JavaScript)
//   check         the full check, as the build and its fixes must pass it
//   testAlone     a test path one command can run alone (a file or a directory), a regular expression
//   testCommand   the command that runs one test alone ({id}: its path, or path::name)
//   doneKinds     the kinds of run an epic's done check names, which the triage's commands must cover: each match's
//                 first group is one whole form, compared exactly (plain check never stands in for check --nix)
//   red           the red rule, extended regular expressions run.sh applies to a red run's whole output, for every
//                 test runner the project has: red, a line saying a test failed on an assertion; notRed, a line
//                 saying the run never reached one. Here cargo test's summary (FAILED, M failed, M at least 1) and the
//                 loop's own offline tests' (N of M scenarios passed, which they print last and exit non-zero on only
//                 when N < M: run.sh counts a run red only when it failed); a compile error, a missing test file or a
//                 path in no crate is never red. No back-references: not every grep takes them.
//   triggers      the risk triggers the triage reports, a fixed list
//   sizeRule      the epic sizes, word for word as the stories index gives them (sizeWhere), and what a change crosses
//                 (sizeParts)
//   seam          the test author's brief on where to test and what to stand in for
//   forms         the forms of a test command, as the test author is told them; doneForms, as the triage is told
//                 them for the done check; testsWhere, where the tests go
//   rules         the project's rules for every agent, before the loop's own
//   scratch       where an agent's scratch files go, from the checkout
//   base, unbase  the commands that make and remove a copy of the code before the build ({loop}: the loop's copy,
//                 {dir}: the copy's directory, {paths}: the test paths it must hold)
//   measure       the command that prints the change's size (`code files N lines N tests files N lines N`, last line);
//                 the workflow adds --tests, --skip (measureRules) and --ignore (each ignored path)
//   measureRules  which changed paths count as tests (tests) and which in neither code nor tests (skip: fixtures,
//                 docs, lock files), extended regular expressions on the path from the checkout
//   ignore        the paths the loop's own files live under (scratch, run directories, the harness's checkouts),
//                 which the tree's hash, the measure and the retro's state leave out; reports and scratch are under
//                 one of them
//   cpu           the command watch.sh reads a run's CPU time from (the run's session id as $1, its command line as
//                 $2, a number on its last line), from the checkout; empty: the CPU time of the run's whole process
//                 tree, by parent pid. Here bin/cpu.sh: that tree, and for a nix build (a command with --nix) the
//                 nix-daemon and its builders (users nixbld*), which do the build outside the run's tree
//   onStop        a command run after a hung or timed-out run is stopped, from the checkout, with the run's directory
//                 as $1 (a project's teardown: containers, say); empty: none
//   focus         what each review lens looks for
//   reports       where the feat runs' directories (and their result.json) are, from the checkout
//   decisions     where the retro writes its proposed guardrails (decision records, with _template.md)
//   storyTemplate the story template, which a spec-gap guardrail points at
return {
  "dev": "scripts/dev",
  "devNote": "which changes to its own root and works from anywhere",
  "command": "^scripts/dev (?:test( [A-Za-z0-9_./][A-Za-z0-9_./:-]*)+|check( --nix)?)$",
  "check": "scripts/dev check",
  "testAlone": "\\.rs$|(^|/)[^/.]+$",
  "testCommand": "scripts/dev test {id}",
  "doneKinds": "\\bdev (test|check(?: --nix)?)(?![\\w-])",
  "red": {
    "red": "(^test result: FAILED\\. [0-9]+ passed; [1-9][0-9]* failed|^[0-9]+ of [0-9]+ scenarios passed$)",
    "notRed": "(error(\\[E[0-9]+\\])?: could not compile|^error\\[E[0-9]+\\]|^scripts/dev: no test file|^scripts/dev: .* is in no crate)"
  },
  "triggers": [
    "secrets or keys (gpg, git-crypt)",
    "writes outside the repository (a real store, the home directory, the forge)",
    "git config or history",
    "deletions or anything irreversible",
    "encryption, the commit gate or the hooks",
    "the build workflows themselves",
    "the Nix package or module",
    "code no test covers"
  ],
  "sizeRule": "XS: one behaviour, up to 3 files, in one context's crates. S: up to 10 files, about 400 changed lines of code and tests, in one context's crates. M: up to 25 files, about 1,200 lines, and at most two contexts' crates. Bigger than M otherwise. The kernel types they add, the adapters implementing their ports, the composition root's wiring of their verbs (crates/pinax-cli) and the harness do not count as more.",
  "sizeWhere": "docs/design/stories/index.md#epic-sizes",
  "sizeParts": "crates/<name>, nix/, the skills",
  "seam": "Test at the seam the story names, what a user of the code can observe: the pinax binary run as a program (the binary named by PINAX_BIN, its output, exit code and the files it writes in a store), or a crate's public API. Use the real tools wherever they run locally (git, gnupg, git-crypt), not a mock of them, through the harness (pinax_spec::Sandbox in tests/src/lib.rs). A test of an internal function, a call order or a private file settles the design before anyone has built it: write one only for an edge no outside test reaches, and say which edge. For each outside system the tests touch, choose a stand-in (an emulator, the real service in a container, or a fake we keep) by weighing what it costs to build, run and keep current against the proof it adds; where a cheaper route proves the same behaviour (a plan that cannot apply, a read-back, a probe against the real system), take that route. Report each outside system with the stand-in or the route you chose and why.",
  "forms": "one per run and each in one of these forms, alone and never joined (`scripts/dev test <paths>` for test files, crates, or one test as path::name; never through run.sh or watch.sh, which the workflow adds itself)",
  "doneForms": "`scripts/dev test <paths>`, `scripts/dev check` (the full check) or `scripts/dev check --nix` (the full check and the Nix package's build)",
  "testsWhere": "black-box tests in tests/tests/<name>.rs, a crate's own tests for an edge no command reaches",
  "rules": "Read AGENTS.md there first and follow it.",
  "scratch": "tmp/scratch",
  "base": "{loop}/bin/base.sh {dir} {paths}",
  "unbase": "{loop}/bin/unbase.sh {dir}",
  "measure": "{loop}/bin/measure.sh",
  "measureRules": {
    "tests": "^tests/",
    "skip": "^docs/|(^|/)fixtures/|^Cargo\\.lock$"
  },
  "ignore": [
    "tmp"
  ],
  "cpu": "{loop}/bin/cpu.sh \"$1\" \"$2\" '(^| )--nix( |$)' '^nixbld[0-9]*:|:nix-daemon$'",
  "onStop": "",
  "focus": {
    "correctness": "Does the change do what the story and its epic say, and nothing else? Wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion, and a done check that would not hold.",
    "security": "Secrets printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the worktree; file system, process, clock or network calls outside an adapter crate; plaintext that could reach the git history of a store, or a commit gate, hook or check made weaker; anything that would let a PR change what judges it. Look hardest where the risk triggers point.",
    "docs": "Docs in the same change: every behaviour, command or file the change adds or alters is described in docs/ or the README, and nothing documented is now false.",
    "architecture": "The change against AGENTS.md, docs/design/architecture/architecture.toml and the patterns: each context reads another only through its public surface and only as the declaration allows, the domain is free of I/O and reaches outside systems through ports with one adapter each, one purpose per change, ready-made crates before our own code, a failing fixture for every conformance check. Also whether a test forced a design the story did not ask for: a test that pins down an internal function, a call order or a private file where the story names only a command or the public API of a crate, and the code bent to fit it."
  },
  "reports": "tmp/pinax",
  "decisions": "docs/design/decisions",
  "storyTemplate": "docs/design/stories/_template.md"
}
