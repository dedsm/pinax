---
status: accepted, amended by D-030, D-038, D-062 (decision 2), D-069 (sent as a draft beside its reviewers, and landed by the command that waited) and D-077 (the title of a merge)
date: 2026-12-20
---

# D-026: A story lands through its pull request, as one commit

Supersedes the push to `main` that AGENTS.md's "Commits" and `.claude/skills/pinax/README.md` described: `loop.mjs push`
sent a ready HEAD straight to `main`, and CI ran there after it.

## Context

Since the loop's port (EP16), a story's commits went to `main` by a push as soon as the gate passed and the review
settled, and CI on Linux and macOS ran on `main` afterwards. In this round three builds landed on `main` and then went
red there on macOS (ST24, ST27, ST29): each time `main` held a tree CI had not passed, every lane after it built on
that tree, and the fix landed as further commits on `main` (`Fixes-story:`). The gate runs the full check on Linux
only; macOS is seen first by CI, so the gate alone cannot keep `main` green.

## Decision

Decided on 2026-12-20: `main` only receives a tree CI has passed, as one commit per story, through a pull
request merged with a merge commit.

1. **push** (after ready), only when `origin/main`'s tip is under HEAD (else the build rebases and gates first, its red
   proof and reviews carried by patch-id): the story squashed into one commit, `git commit-tree HEAD^{tree} -p
   origin/main`, its subject the story's code commit's (with none, its first commit's), its body each of its commits
   on a line (`<sha7> <subject>`), its trailers `Story: <id>` and each `Fixes-story:` its commits carry, once. It goes
   to `story/<id>` (a change to the specs alone: `story/<its record id>`, with no `Story:`), and the pull request into
   `main` is opened, its text the story, its size and risk, each finding and its answer, and the commits it squashes.
   A later push of the same story (a CI fix, squashed again) replaces `story/<id>` with `--force-with-lease` on the
   head the loop last knew: the one forced push the loop makes, never to `main`.
2. **ci** follows the pull request's checks, the runs of the head it holds now, with the job and timing records as
   before. Red: a fix in a new commit, gate, the fix reviewer, ready, push again.
3. **land**: once the checks passed, `gh pr merge --merge`, the merge commit's subject `Merge #<n>: ` and the squashed
   commit's without its type and scope, its body the story's trailers, so `git log --first-parent main` lists the stories by their
   trailers. A branch GitHub refuses as behind `main` is rebased by GitHub (`gh pr update-branch --rebase`: no local
   rebase and no new gate, CI's full check on both platforms is the proof, Linux alone
   while the macOS jobs are off; the loop's tests run on Linux alone, D-038; for a change to the specs alone the epic
   reader's problems too, asked of the rebased head against `main` before the merge, and a new one refuses it, since no
   check of CI's asks it), its checks followed again, then merged; a
   rebase GitHub cannot make (a conflict) sends the build to rebase locally, gate and push again. After the merge the
   checkout's branch is reset to `origin/main`.
4. **report** records the pull request (number, URL, branch), the squashed commit, the merge and the story's own
   commits, read from the land record, never from `main`; the tally reads reports from before as it did.

CI runs on each pull request into `main` and each push to `main`, one run per ref at a time (a pull request's older run
cancelled). Cachix is written only by a run on `main`, after a merge or at the hour, never by a pull request's (the
package jobs naming the `cachix` environment, whose branch policy admits `main` alone; `mac-package.yml`, at both, asks
for a Mac only when the cache does not hold the Mac package's store path at `main`'s tip, or gives no clear answer). A ruleset on `main` (no bypass actors) asks for a pull request, every CI check passing on
a branch up to date with `main` (strict), no force-push and no deletion. This change itself landed the old way, by a
direct push (its CI run 50591997302 passed), before the ruleset existed. The ruleset is
`main: stories land through pull requests (D-026)` (id 30027602, created 2026-12-20), its required checks the jobs as
they report on a pull request: `check (linux, nix)`, `package (linux, nix)` and `loop tests (linux, 1/1)`, and, while
the macOS jobs are on, `check (macos, 1/2)`, `check (macos, 2/2)` and `package (macos, nix)` (the loop's tests run on
Linux alone, D-038); a job renamed or added updates it. The branch protection from before (no force-push, no
deletion, enforced for admins) stays beside it, covered by the ruleset and harmless.

## Rejected

- **A branch per attempt (`ci/<story>-<sha7>`), fast-forwarded onto `main` by the loop once green** (the first form of
  this decision, the same day): `main` would still take direct pushes, so no ruleset could refuse a push that skipped
  CI, and a branch left behind per attempt clutters the remote; the pull request gives GitHub's own refusal and one
  place for a story's history.
- **Squash merge by GitHub**: the merge commit's message would be GitHub's, and the squash would happen after CI on a
  tree CI never saw as a commit; squashing first means the commit CI checked is the one `main` takes.
- **Keeping the push to `main` and gating macOS locally**: the gate has no macOS machine.

## Costs

Each story waits for CI before it lands (a run, about 3 minutes warm), and a second wait when another story merged
first and its branch is rebased. A story's individual commits are no longer on `main` or any remote: they stay in the
building clone under `refs/pinax/landed/<id>`, and by sha and subject (with their paths) in the pull request's text,
the land record and the report. Every Cachix write now waits for a merge.

## Reversal

CI that is red on `main` itself after a merge (a tree the pull request's checks passed failing there), or the wait for
checks costing more per story than the red runs on `main` cost before, in the tally's CI and health measures.

## Amended (D-028)

The squashed commit and the pull request are titled with the story's own title as a Conventional Commit, their body
says what the story did, the merge commit carries a short description and the trailers, and the squashed
commit is signed as `git commit` would sign it. The merge commit is titled `Merge #<n>: <the story's title without its type
and scope>` (D-077, 2026-12-30).
