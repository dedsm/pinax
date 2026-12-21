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
<epic> <story>` prints its command line (`SKIP_BRAIN_HOOK=1 claude --model … --effort … '/pinax:feat …'`), which the owner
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
tests, the full check, `ci`) in the foreground with the Bash tool's timeout at its longest, 600000: every command the
loop runs ends within ten minutes. The background is for work whose result the next step does not need, and you never
`sleep` to wait or to poll a command, nor read its output file in rounds; when a command is moved to the background,
end the turn and wait for its notification. Every command, in the foreground or the background, prints what the next
step needs: a loop step its summary, a test or a check its result and its failures; send a longer log to a file under
`tmp/` and read the lines you need of it (its end, a failure), never the whole.

1. **Brief**: `loop.mjs brief <epic> <story>`. Not ready: stop and say why. It prints the story: its criteria, its
   departures from brain, the brain lines that define its behaviour, its done check, its risk and the models.
2. **Tests**: black-box tests in `tests/tests/` that prove each criterion, each named for it (`ac<n>_...`). Commit
   test paths alone: `git commit -m "test(<crate>): <what>" -m "<why>" -m "Story: <id>"`.
3. **Red**: `loop.mjs red`. Not red: fix in a new tests-only commit and run it again.
4. **Tests review**: `loop.mjs review brief tests`; start the reviewer it names; `loop.mjs review record` (or `review
   record tests <agent id>`). Answer each finding: a tests-only commit and `review answer <id> --fixed <commit>`, then red again; or
   `--reject "<why>"`.
5. **Build**: the code that makes the tests pass. Never weaken a test; a wrong test is changed in a commit of its own.
   Mark the story done in its epic (`- **Status**: done`). Commit with the `Story:` trailer.
6. **Gate**: `loop.mjs gate`, in the foreground. Failed: fix, commit, gate again.
7. **Review**: a passing gate has written the brief of each reviewer then due and printed the line that starts it; start
   them all in one message (the Agent tool, `subagent_type: pinax-reader`, on the model its line names, its description
   `review: <kind>`, its prompt only `Read <brief> and do what it says.`), then `loop.mjs review record` with no agent id
   records every finished one (`review record <kind> <agent id>` records one). A reviewer `next` names later, the audit
   or a reviewer of fixes, is briefed by `review brief <kind>`, the reviewers a step names started in one message. A
   reviewer whose transcript ends without its findings block is asked once more with SendMessage, in the
   words `review record` prints, then recorded again; a second miss starts another reviewer. Last before ready, `next`
   names the audit: a reviewer on Sonnet that reads your own trail (what you said, ran and wrote) against the records;
   its findings are answered as any review's.
8. **Fix**: answer every finding, `--fixed <commit>` or `--reject "<why>"`. A rejected critical or high finding stops
   the build for the owner: say so with the finding and your reason, and go no further. After the fixes, gate again;
   `next` calls the reviewer of the fixes on any fixed finding, and the architecture reviewer again on a fix that
   touches the declaration, its check or a decision record.
9. **Ready, push, CI, land**: `loop.mjs ready`, `push`, `ci` (the Bash tool's timeout at 600000; again while it says
   running), `land`. `push` squashes the story into one commit with `git commit` (signed, its hooks run): HEAD is then
   that commit, and the story's own commits stay under `refs/pinax/landed/<id>`. A CI fix is a new commit on it. When
   `origin/main` moves after `push`, `land` has GitHub rebase the pull request and follows its new head: no rebase
   here. When it moves before `push`, or `land` names the local path, `git rebase origin/main`, then `next`.
10. **Report**: `loop.mjs report --status landed` (or `stopped`, however the run ends), then `loop.mjs health`. Do not
    run a retro, even when health says one is due: the session that started this build runs it.

A fix of code an earlier story landed names that story in a second trailer beside its own: `-m "Story: <id>" --trailer
"Fixes-story: <that story>"`. A finding that asks you to name a file in its context's published part is rule 7's
bookkeeping, fixed in this story; any other change to the architecture's map is a decision record (AGENTS.md rule 1).

End with one message: landed or stopped, the pull request and its merge commit, the report's and health's lines, each
finding and how it was answered, any choice you made beyond what the story says, and anything the loop got wrong.
