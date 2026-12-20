---
description: Build the next ready story of an epic, tests first, then review it, open its pull request, watch its CI and merge it
argument-hint: <epic id or path> [story id]
---

Builds one story of an epic in this session, the one that reads this: you write its tests and its code yourself, and a
few scripts brief the story, prove each step and keep the records (`.claude/skills/pinax/loop/loop.mjs`, run with
`node`). There is no plan and no approval step: the design is settled in the epic before this runs, and a story that
is not ready goes back to its epic. The loop's verdicts (ready, red, the gate, a settled review, CI) come from its
scripts, never from your own reading; how you prepare is yours (D-024).

A story is two commits or more on the checkout's `main`, ahead of `origin/main`, each with the `Story: <id>` trailer:
first its tests alone, which the red script proves fail, then the code that makes them pass, and a commit per fix after
review; a story that reshapes the tests alone has no red and no code, its tests then its epic marked done (step 3).
A built story reaches `origin/main` through a pull request, as one commit (D-026): `loop.mjs push` sends only a HEAD the
loop has found ready (its gate passed at that commit and its review is settled), squashed onto `origin/main`'s tip, to
`story/<id>`, and opens the pull request; `loop.mjs land` merges it with a merge commit once its checks passed. `main`
takes no direct push. The story's own commits stay in this clone under `refs/pinax/landed/<id>`, and by sha and subject in
the pull request's text and the report.

The scripts run as `origin/main` has them, so a change that edits the loop never grades itself with its own copy; each
record names the loop's commit and digest. Each step exits 0 when it did its work, 1 on a verdict against the change
(not red, the gate failed, not ready, CI failed), 2 when it refuses (a dirty tree, a wrong argument, out of turn), and
3 when the loop itself failed (a command it could not start): say so, with its output, and never work around it.

A build session starts at the model and the effort its brief sets, since nothing inside a session changes its effort:
`node .claude/skills/pinax/loop/loop.mjs start <epic> <story>` prints its command line (`claude --model <model> --effort
<effort> '/pinax:feat <epic> <story>'`), which David runs.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Branch: !`git branch --show-current`
- Status: !`git status --short`
- Where the change is: !`node .claude/skills/pinax/loop/loop.mjs next 2>&1 | tail -3`

## Input

$ARGUMENTS

## Sequence

At any point, `node .claude/skills/pinax/loop/loop.mjs next` names the one step the change is at, from its commits and
the scripts' records in `tmp/loop/<story>/`: a session that stopped resumes there, and nothing else is needed to pick
the work up. Run every command from the checkout's root, as AGENTS.md says.

1. **Brief**: `node .claude/skills/pinax/loop/loop.mjs brief <epic> [story]`. It refuses a story that is not ready
   (an open decision, a dependency not done, a story already done, a story `origin/main`'s epic does not hold or
   whose risk it does not declare with a reason): stop and say why. Otherwise it prints, and keeps in its record, the
   story, the criteria naming it, its done check's commands, the size and the risk the story declares with their
   reasons, as the epic reader gives them at `origin/main` (D-007), the risk never below
   what its diff already triggers or a spec's own `Risk: high.` (no list of paths predicts a trigger or calls a
   reviewer before the code: the diff's paths do, D-010), the contexts its Contexts line declares (the crates it may
   touch; they choose no files, D-024), and the models:
   yours (Opus, at the risk's effort, or the effort trial's for an XS or S story) and each reviewer's. A size declared
   with no reason is a gap it names.
   A flag (a done check long enough to prescribe its proofs, or one that runs more than the black-box tests and
   `scripts/dev check`: the epics index's "Slicing") never stops the build: your report says so.
   It prints the story's own section of its epic (its path and lines, then its text) and two pointers, never their
   text: the lines of brain.py its `Brain's behaviour (brain.py lines):` line cites (`brain:`), and where the glossary
   has each command its Commands line names (`glossary:`). Read the section; read brain's cited lines and the
   glossary's entries when you write the tests, since the published language must match them exactly. Brain is the
   reference for what the story does, never how (AGENTS.md, "The reference behaviour"): read it read-only. Find the
   rest your own way; if you want a map first, start `pinax-scout` (the Agent tool, `subagent_type: pinax-scout`,
   description `scout`) with a question, such as where you would look to do something, given this story: on Haiku and
   read-only, it answers with paths, line ranges and signatures, and the tools or crates that already do a job. A
   refactor (its `refactor:` line, the story's Refactor field) changes no behaviour: its outcome is our own code
   gone, a tool in its place, with every behaviour kept.
2. **Tests**: write the tests at the seams the criteria name, black-box first (`tests/tests/<name>.rs` through the
   harness, `pinax_spec::Sandbox`); a helper several tests need goes into the harness (`tests/src/lib.rs`). The tests
   commit holds test paths alone (`tests/`, `crates/<crate>/tests/`), and they must build against the code as it is:
   a test that does not compile is not red. A test of a crate's own API that does not exist yet goes with the code, in
   that crate's unit tests. Brain's own tests are where the cases come from: before writing one, find brain's tests
   and goldens for the story's commands (`tests/test_*.py` and `tests/golden/*.json` beside `brain.py`; grep them
   for the command, never read them whole) and port their cases, renamed by the glossary's table; a golden of the
   published language becomes an `insta` snapshot. Invent a case only where brain has none, and leave out a case of
   brain's that the story's criteria do not reach. A refactor's tests, when it adds any, pin what it keeps and pass on
   the code as it is; with none to add, its first commit is its code. Commit them alone, each path added by name:
   `git commit -m "test(<crate without pinax- | build>): <what>" -m "<why, one sentence>" -m "Story: <id>"`.
3. **Red**: `node .claude/skills/pinax/loop/loop.mjs red`. It runs the tests the tests commit holds once, through
   `scripts/dev test --junit`, and reads its JUnit report (nextest's, and node's for the loop's own tests): red when
   at least one test failed (Rust: it built, ran and panicked, an assertion's or an unwrap's; the loop's tests: an
   AssertionError), none errored and none failed while it was set up (its sandbox, git identity, GnuPG home, the
   binary, or the test's world: the harness's own panics the config's `red.setup` names, each named in red's output;
   a helper that builds a test's world fails with `setting up the test: `, and a test's own step of setup says so by
   ending its run with `.set_up()` in place of `.ok()`); tests that do not build are not red. Not red: fix the
   tests in a new tests-only commit, and run it again; red proves the last of the tests-only commits the story opens
   with. Once red, a test fixed in a later commit keeps the proof, and the gate lists it for the reviewer. At high risk
   `next` then asks for a reviewer of the tests commit before the build (step 6, its kind `tests`). A story that
   reshapes the tests alone and changes no behaviour has no red: mark it `done` in its epic, commit, and go to the
   gate. A refactor whose tests all pass on the code as it is has no red either: red says so (exit 0) and the build
   goes on; one whose tests commit holds a failing test (a fix the swap makes) is red as any story, and one with no
   tests commit skips red.
4. **Build**: write the code that makes the tests pass, without weakening a test; a test that is wrong is changed in a
   commit of its own, and the gate lists it. Tools first: before writing a parser, a format, a matcher, a date or path
   routine, a worker pool or a test helper, use the standard library, a crate the workspace has, a maintained crate or
   a feature of git, git-crypt, gpg or dstask; our own code only where none does the job, with the reason in a comment
   where it is written (AGENTS.md rule 10, D-003). Mark the story `done` in its epic (`- **Status**: done`). Format with
   `scripts/dev cargo fmt --all` and run the narrow tests as you go (`scripts/dev test <path>`); after changing the
   declaration, regenerate the files archcheck derives from it, the clippy files and the loop's
   `declaration.json` (`scripts/dev cargo run -q -p archcheck -- --write`). Commit with the
   trailer: `git commit -m "<type>(<crate>): <what>" -m "<why, one sentence>" -m "Story: <id>"`.
5. **Gate**: `node .claude/skills/pinax/loop/loop.mjs gate`, on a clean tree. Once per commit: the formatter must
   change nothing, the full check (`scripts/dev check`) runs once, each command of the done check runs, the size is
   measured (one number: the lines of code and of tests together, the loop's own included; no line count refuses or
   flags a story, whose size is what it risks and holds), the story must be marked done in its epic, no decision
   record it adds may take a number `origin/main` (fetched) already holds in another file, and every test
   path changed since the red commit is listed, a fixture and the harness named as such. A refactor may not edit or
   delete a black-box test (`tests/tests/*.rs`) or a golden it did not add, judged on the net change from the base: the
   gate names each; a test file it only adds lines to (a test of the fix the swap makes) is named for the reviewer. A change that touches
   the loop's paths (the loop config's `loopPaths`) must have its loop tests run by the full check, which runs them
   only then: a check that wrote no `loop.xml` stands only when no loop path changed.
   Failed: it names what failed; fix, commit, gate again. Never run the full check another way to stand in for it.
   When `origin/main` moves under the build, rebase onto it and run `next`: a rebase that leaves the change as it was
   (the same patch-id) keeps its red proof and its reviews, and asks only for the gate again on the new head.
6. **Review**: for each reviewer `next` names (general always, which re-rates the size and the risk from the code, each
   with a reason, and whose review `review record` refuses without it; docs when the change touches the docs; security
   once the general review is in and the risk is high: the highest re-rating, never below what the diff triggers or the
   spec's `Risk: high.`; architecture, on Opus, when the change touches the declaration, its check or a decision record:
   `architecture.toml`, `tools/archcheck/**`, a `clippy.toml`, `docs/design/decisions/**`), `node .claude/skills/pinax/loop/loop.mjs review brief <kind>` writes the reviewer's brief from the story, the
   criteria, the facts and the diff (inlined, each file's diff up to 32 KB and 96 KB in all), never from your notes. Start a fresh reviewer with the Agent tool, as
   `subagent_type: pinax-reader` (it reads and changes nothing), on the model the brief names, its description
   `review: <kind>`, its prompt only `Read <the brief's absolute path> and do what it says.`; start the reviewers
   `next` names in parallel. When each ends, `node .claude/skills/pinax/loop/loop.mjs review record <kind> <agent id>`
   reads its findings from its own transcript and numbers them (R1, R2, …); never retell them. A block that does not
   parse is reported with the parser's message: ask the reviewer again. The general reviewer gives its re-rating flat
   beside its findings.
7. **Fix**: answer every finding, whatever its severity. Fix it in a commit (with the trailer), then
   `node .claude/skills/pinax/loop/loop.mjs review answer <id> --fixed <commit>`; or reject it in writing,
   `node .claude/skills/pinax/loop/loop.mjs review answer <id> --reject "<why>"`. An answer keeps its fix's commit and
   patch-id: after a rebase, `next` and the briefs name each fix by the commit that holds it now, and an answer whose
   commit the branch no longer holds, by hash or by patch, is stale: `next` says `fix`, naming it, and `ready` refuses
   until it is answered again. A critical or high finding you
   reject stops the build: `next` says `stop`, and David decides; say so with the finding and your reason, and go no
   further. After the fixes, gate again (step 5); at high risk (the re-rating's, at its floors), or when a critical or
   high finding was fixed in any record (the tests reviewer's included), `next` asks for a reviewer of the fixes
   (`review brief fix`), and no other review stands in for it, one first due after the fixes included. A fix after the
   architecture review that changes the declaration, its check or a decision record calls the architecture reviewer
   again, on the fixes since its review. A finding that asks you to name a file in its context's published part is
   rule 7's bookkeeping, no map change: fix it here (AGENTS.md rule 1). A fix of code an earlier story had already landed, here or
   while building, names that story in a second trailer beside its own: add `--trailer "Fixes-story: <that story>"` after
   the `-m "Story: <id>"`; the tally counts the defect against the build that landed it.
8. **Ready**: `node .claude/skills/pinax/loop/loop.mjs ready`: the gate's record for HEAD passed and the review is
   settled. It writes the ready record `push` looks for.
9. **Push**: `node .claude/skills/pinax/loop/loop.mjs push`, only with its ready record and only when `origin/main`'s
   tip is under HEAD (else it says so: `git rebase origin/main`, then gate, ready and push). It squashes the story into
   one commit on that tip (HEAD's tree; the code commit's subject; the story's commits one per line; `Story:` and each
   `Fixes-story:` once), pushes it to `story/<id>` and opens the pull request into `main`, its text the story, its size
   and risk, each finding and its answer, and its commits. A later push of the story (a CI fix) squashes it again and
   replaces `story/<id>` with a lease on the head the loop last pushed, never forced past anyone else's.
10. **CI**: `node .claude/skills/pinax/loop/loop.mjs ci`, in the foreground with the Bash tool's timeout at 300000:
    it follows the pull request's checks, every run GitHub made for its head, and returns within 240 s, so no wait outlives a 5-minute cache, and shows
    each run's jobs, queued, running or done. A run still going is reported as still running and `next` names `ci`
    again: run it again, until it says passed or failed. A job that never ran for want of a runner is no failure: `ci`
    reruns its run once and the verdict stays open, and `next` names `ci` again. A red run on the story's pushed head is
    fixed before the next story: `next` says `fix`, and the fix is a commit of its own carrying `Story: <id>` and
    `Fixes-story: <id>` (`-m "Story: <id>" --trailer "Fixes-story: <id>"`), then the gate, the fix reviewer on the
    commits since the red head (`review brief fix`), ready, push and `ci` again on the new head; the story lands once
    its newest head's CI passed, its report keeping each red head. A red run whose failing jobs failed the same way at
    the head it was stacked on, another story's, is that run's: `ci` names it, gives no verdict against this one, and
    `next` names `ci` until the base's CI passes again past the head it was stacked on, then `land`.
11. **Land**: `node .claude/skills/pinax/loop/loop.mjs land`, once `next` names it (the checks passed): it merges the
    pull request with a merge commit carrying the story's trailers and resets the checkout to `origin/main`. A branch
    behind `main` (another story merged first) is rebased by GitHub (`gh pr update-branch --rebase`, no local rebase and
    no new gate): `next` names `ci` on its new head, then `land` again. A rebase GitHub cannot make (a conflict) is
    yours: `git rebase origin/main`, then gate, ready and push. Once the story has landed and the base moved past it,
    `next` says so and points at `scripts/dev epic next`; a change pushed to `main` by hand gets its CI and its report
    too, followed at the newest head the story gated that the base holds.
12. **Report**: `node .claude/skills/pinax/loop/loop.mjs report --status landed` (or `--status stopped` when the build
    stops anywhere: a report is written however the run ends). `landed` is refused (exit 2), naming the step the change
    is at, until its pull request has merged: run that step, or report the run as it stands. The report, like
    `next`, names a builder that ran off the model or the effort its brief set, with its requests by model and effort.
    It reads this session's own records and its reviewers', and prints one line: dollars, tokens, minutes, agents, full
    checks and the loop's own faults. Then
    `node .claude/skills/pinax/loop/loop.mjs health`, which compares the recent runs with the baseline and says when a
    retro is due. When it says due, run `/pinax:retro`, with no one asked: its proposals wait for David. Give both
    lines, the pull request, its merge commit and CI's verdict in your last message.
