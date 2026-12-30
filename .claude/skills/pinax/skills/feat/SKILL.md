---
description: Build the next ready story of an epic, tests first, then review it, open its pull request, watch its CI and merge it
argument-hint: <epic id or path> [story id]
---

Builds one story of an epic in this session, the one that reads this: you write its tests and its code yourself, and a
few scripts brief the story, prove each step and keep the records (`.claude/skills/pinax/loop/loop.mjs`, run with
`node`). There is no plan and no approval step: the design is settled in the epic before this runs, and a story that
is not ready goes back to its epic. The loop's verdicts (ready, red, the gate, a settled review, CI) come from its
scripts, never from your own reading. The story says what to build; how is yours, judged by the architecture's checks,
the red tests and the reviewers (D-028). What each step does in full is in the loop's README (`.claude/skills/pinax/README.md`,
"Each step").

A build session starts at the model and the effort its brief sets: `node .claude/skills/pinax/loop/loop.mjs start
<epic> <story>` prints its command line (`SKIP_PINAX_HOOK=1 claude --model … --effort … '/pinax:feat …'`), which the owner
runs.

## Current state

- Checkout: !`git rev-parse --show-toplevel`
- Branch: !`git branch --show-current`
- Status: !`git status --short`
- Where the change is: !`node .claude/skills/pinax/loop/loop.mjs next 2>&1 | tail -3`

## Input

$ARGUMENTS

## Sequence

`node .claude/skills/pinax/loop/loop.mjs next` names the step the change is at, why, and the command to run, from the
branch's commits and the records in `tmp/loop/<story>/`. Every step ends with what `next` would print after it, in
its words: do what that says, and run `next` alone only to resume a session that stopped. A step exits 0 done, 1 a
verdict against the change, 2 refused, 3 the loop failed: on 3, stop and say so with its output, and never work around
it. Run every command from the checkout's root.

How you wait and what you read cost a request at your whole context each. Run every command a step runs (the gate, the
tests) in the foreground with the Bash tool's timeout at its longest, 600000: every command the
loop runs but `review run`, `send` and a `ci` run alone ends within ten minutes. The background is for those, and for work whose
result the next step does not need, and you never `sleep` to wait or to poll a command, nor read its output file in rounds; when a command is moved to the background,
end the turn and wait for its notification. Every command, in the foreground or the background, prints what the next
step needs: a loop step its summary, a test or a check its result and its failures; send a longer log to a file under
`tmp/` and read the lines you need of it (its end, a failure), never the whole.

1. **Brief**: `loop.mjs brief <epic> <story>`. Not ready: stop and say why. It prints the story: its criteria, its
   done check, its risk and the models. When it names approved pictures, look at each and read the guide before any code,
   and look at what you built with `scripts/dev draw` before the gate.
2. **Tests**: black-box tests in `tests/tests/` that prove each criterion, each named for it (`ac<n>_...`). Commit
   test paths alone: `git commit -m "test(<crate>): <what>" -m "<why>" -m "Story: <id>"`.
3. **Red**: `loop.mjs red`. Not red: fix in a new tests-only commit and run it again. A test corrected before the first
   code commit is proved red again, whatever was committed over it: `next` names it and the gate refuses until it is.
4. **Tests review**: `loop.mjs review run`, in the background (the Bash tool's `run_in_background`; end the turn only with nothing left to write),
   which briefs the tests reviewer, starts it and records its findings. Go on to the code at once: it reads while you write. Answer each finding
   once it has: a tests-only commit and `review answer <id> --fixed <commit>`, or `--reject "<why>"`. A test changed for a
   critical or high finding is proved red again, `loop.mjs red`, on a tree that holds none of your code; `next` names it.
5. **Build**: the code that makes the tests pass. Run the tests of your own story, while you write and after your fixes,
   and no other story's: the gate and CI run those. Never weaken a test. One found wrong once the code has begun is
   corrected in a commit of its own, made after the first commit of code: it keeps the proof there is and is listed for the
   reviewer, where one made before that commit is proved red again. A new test, for a criterion not yet proved, is still seen
   failing before its code.
   A change of what a person sees or runs changes its page of the site in this story: `/pinax:site` says how a page and its
   video are written, and what to do when a check of the site fails.
   A change of what a release holds writes its note, `changelog.d/<story>.<kind>.md` (AGENTS.md, "Commits"; the check `notes`
   refuses the change without it), and a commit that breaks a command, a file or a contract is marked `!`: `fix(gate)!: <what>`.
   Mark the story done in its epic (`- **Status**: done`). Commit with the `Story:` trailer.
6. **Gate**: `loop.mjs gate`, in the foreground. When `main` moved past a change still to be sent it runs nothing, names
   the rebase and exits 1: rebase, and gate again. Else the quick check, every test that opens no browser in it, your story's
   tests and those that failed last. The whole suites run in CI alone. Failed: fix, commit, gate again. While other checks
   have every turn of the machine's it waits; where none was free in five minutes it says so and exits 2, nothing failed: gate again.
7. **Send**: `loop.mjs send`, in the background, and end the turn until it finishes: one command that opens the pull
   request as a draft, starts every reviewer the change calls (each as the pinax-reader agent through Claude Code's
   non-interactive mode, D-035) beside CI, says each result as it comes, calls the closing reviewer once nothing the rest
   found is open, runs 20 times each test of the browser the change adds or changes, and merges the change once nothing is owed. Leave the checkout as it is until it ends: those runs read it. Never `sleep`, poll or read its output file in rounds, and never
   relay a reviewer's messages. It ends 0 with the change merged, or, at 50 minutes, naming what has not
   answered: run it again, which takes the round up where it is. It ends 1 with one list of what came back: once every
   reviewer has answered when a finding is open, while CI still runs, so mend at once; else once CI has answered too.
8. **Fix**: answer that whole list in one go, but for what it says is noted, a low finding of the closing reviewer's, which asks for no answer and which you may fix in this round: each finding `--fixed <commit>` or `--reject "<why>"`, each failed job, and each
   test that failed one of its 20 runs, by a commit with the `Story:` trailer. A CI job that never ran, twice, is GitHub's: say so, or ask for it again as the line says, and send. A rejected critical or high finding stops the build for the owner: say so with the
   finding and your reason, and go no further. Then gate and send again. `send` first says any job that
   failed since in the older head's run and that your gate has not run again, and pushes nothing (it ends 1): answer it as the rest, in
   the same round, or send again as it is. A run still going is ended by the push. CI and the closing reviewer, on Sonnet, which reads
   the fixes and your own trail (what you said, ran and wrote) against the records, run at once on that commit; a fix that changes `architecture.toml` is read by the architecture reviewer first. A later commit that touches the declaration, its check or a decision record and that the closing
   reviewer is not given calls the architecture reviewer again. Each time
   you send is a round, and costs a CI run: never send with an answer still to give.
9. **A base that moved**: rebase here when `next` or `send` asks for it, `git rebase origin/main`: before a change is first
   sent, before the fixes of a sent one are sent, and where GitHub could not rebase it. Settle the conflicts, gate and send. Your tests and
   answers stand through it (D-069). While a change that has passed waits to land, no rebase is made here: `send` has
   GitHub bring it up to date and follows its new head. `send` squashes the story into one commit
   with `git commit` (signed, its hooks run): HEAD is then that commit, and the story's own commits stay under
   `refs/pinax/landed/<id>`. A fix is a new commit on it.
10. **Report**: `send` writes it once it has merged, and prints its line. Its minutes end at the merge, a stretch longer than an hour in
    which nothing ran left out. A build that stops writes its own, `loop.mjs report --status stopped`, as does one whose report `next` still names. Then `loop.mjs health`. Do not
    run a retro, even when health says one is due: the session that started this build runs it.

A fix of code an earlier story landed names that story in a second trailer beside its own: `-m "Story: <id>" --trailer
"Fixes-story: <that story>"`. A finding that asks you to name a file in its context's published part is rule 7's
bookkeeping, fixed in this story; any other change to the architecture's map is a decision record (AGENTS.md rule 1).

End with one message: landed or stopped, the pull request and its merge commit, the report's and health's lines, each
finding and how it was answered, any choice you made beyond what the story says, and anything the loop got wrong.

## On macOS

Developing Pinax on macOS is supported, its loop and this skill included. The loop is tested on Linux alone, so on macOS
a script may fail where Linux does not. An agent that meets such a failure fixes the loop rather than working around
it, in a way that works on both platforms, not in a branch for macOS alone, the loop's tests still passing on Linux
(D-038).
