---
status: accepted, amended by D-040, D-062 (the reviewer of the fixes) , D-066 (who makes a worktree), D-069 (the tests are read while the code is written) and D-077 (the type of a title, and the title of a merge)
date: 2026-12-20
---

# D-028: No how-to in the loop or the stories

Supersedes D-024's pointers and scout (the brief pointed the builder at brain's cited lines and the glossary's entries
"when you write the tests", and the builder could start `pinax-scout`); D-024's finding that the builder chooses its
own reading stands. Supersedes the tests reviewer at high risk alone (EP16, D-007's "at high, a reviewer of the tests
before the code"). Supersedes D-026's squashed commit and pull request titled by the story's first code commit.

## Context

The loop told the builder how to build, in four places: the feat skill (where to look, which seams, how to write and
port tests, tools first, formatting, regenerating), the brief (a tools-first line, a glossary pointer, "read them when
you write the tests"), a scout agent, and the stories themselves (named crates, libraries and their calls, seams an
earlier story opened, git invocations, "Brain tests to cover", "Also: fixtures"). It was decided on 2026-12-20 that it
goes: quality comes from the architecture's deterministic checks, the acceptance criteria, the red tests, and the
reviews of the tests and of the code. A read-only audit on Fable, the same day, weighed it and wrote the plan this record follows, with four reservations kept: the brain reference, the Contexts line
and a story's departures from brain are behaviour, not how-to, and stay.

The audit found three guarantees the how-to carried that nothing else did: brain's edge cases reaching the tests (the
skill's "port brain's cases"; the tests reviewer never mentioned brain and ran at high risk only), the reuse of a
mechanism the host context already has (named seams in the stories; archcheck checks boundaries, never duplication),
and no second crate for a job one in the workspace does (named crates). The tests reviewer was already the loop's most
productive: 31 findings, 4 of them high, in 7 high-risk builds, at $1.33 a build on average (ST21, ST22, ST23, ST24,
ST55, ST83, ST84), the high ones all of the kind "a wrong implementation passes these tests". The spec reviewer was
already told to refuse internals, and ST32's body held them anyway.

The push titled the squashed commit and the pull request with the first code commit's subject and listed the commits
without saying what changed (ST32's pull request #5 reads "fix(meetings): N1 judges…" for a story that built `pinax
meet`), the merge commit `git log --first-parent main` shows carried that title and the trailers alone, and the
squashed commit was made with `git commit-tree`, which ignores `commit.gpgsign`, so GitHub showed every story's commit
"Unverified" (01fbc78, 7c8c89a).

## Decision

1. **The tests reviewer reads every story with a red**, before any code, on Opus, whatever its risk. Its focus: each
   `test` criterion proven by a test named for it that failed at red for the right reason, clause by clause; a wrong
   implementation that would pass these tests named for each criterion; the published language asserted and nothing
   behind it; brain's cases (its tests and goldens beside brain.py, grepped for the story's commands) that the criteria
   reach and no test covers; the asserted text against brain's cited lines and the glossary. Its brief names each
   criterion's failing tests and the tests already passing, by name. `next` names `build` only once every one of its
   findings is answered: a fix is a tests-only commit that red proves again, and a rejected critical or high finding
   stops for the owner. Code committed before it skips nothing.
2. **Red refuses a `test` criterion with no failing test named for it** (`ac<n>_…`, the label a word of the test's own
   name): the floor under the reviewer, so Opus is not paid to count. A criterion whose named tests all pass already
   (one an earlier story made true) is no refusal, since nothing is left to fail: red names it, and the tests reviewer
   judges whether it was true or its tests assert nothing new. A refactor's criteria are kept, never proven red, as
   before.
3. **The general reviewer** judges a second mechanism beside one the context already has (AGENTS.md rule 4) and each
   dependency the change adds, which **the gate lists** from the lock file (its packages from outside the workspace
   whose name the base holds none of). Its clause-by-clause map of the criteria shrinks to the tests changed since red
   when a tests reviewer read them; a refactor with no red keeps the map.
4. **Nothing tells the builder how to build.** The feat skill keeps the steps alone (what each does in full is the
   README's); the brief prints brain's cited lines as a reference with no imperative and no glossary pointer or
   tools-first line; the scout agent is deleted; AGENTS.md's rules stay, as the architecture they are, and gain two
   facts: Pinax has no users owed compatibility, and no session creates or removes a worktree by hand (the loop's scripts do: D-066). The feat skill says
   not to run a retro: the session that started the build runs it.
5. **A story says what, never how.** It holds its outcome, its criteria at the published language (under the story,
   each `AC<n>`, held once), its departures from brain with who decided, the brain reference and the fields. The epic
   reader refuses an open story whose prose or criteria hold `crates/`, `src/`, `Brain tests to cover` or `Also:
   fixtures`, a problem of its epic; the spec reviewer judges what a pattern cannot.
6. **Push and land say what the story did, signed.** The pull request and the squashed commit are titled with the
   story's own title as a Conventional Commit (`feat`, or `fix`, `refactor`, `docs` or `test` by what the story is; the
   scope what most of it changes, never the type again), and their body gives the outcome and the criteria, what changed by area, the
   reviews' findings and answers, the size and the risk, and the commits last, each with its body. The merge commit is titled
   `Merge #<n>: <the story's title without its type and scope>` (D-077) and carries a short description (the outcome and what changed) and the trailers. The squashed commit is signed as `git
   commit` would sign it (`-S`, with the key `user.signingkey` names, when `commit.gpgsign` is true); a signature that
   fails ends the push, never an unsigned commit in its place. GitHub cannot sign the commit its rebase of a branch
   behind `main` makes, so `land` signs that one again, its tree, parent, message and dates kept, and sends it in its
   place with a lease. A change to the specs alone is titled by its first commit, which its author writes to say what
   the change does: no story title exists to take, and nothing but a person summarises several subjects.
7. **A story whose criteria no black-box test can show** tags them `check`: ST36's, the Nix module's, which `nix flake
   check` proves, were `test`, which red's floor could never meet; with no red, no tests reviewer reads it, and the
   general and security reviewers judge the module against its criteria.

## Rejected

- Deleting the brain reference, the Contexts line and the departures with the rest: the reference is the only source
  of a new command's exact text, Contexts is a boundary, and a departure is behaviour.
- The tests reviewer on Sonnet: about $0.50 a build saved, against the adversarial judgement the high findings came
  from, now that the tests are the specification. Sonnet at low and medium risk alone: two configurations to judge for a
  small saving. A retro may trial it once there are builds to compare.
- The tests reviewer by risk, as before: the 13 low and medium builds on record had none, so a weak test there was
  found, if at all, after the code.
- Coverage left to the reviewer alone, with no floor in red.
- The spec reviewer alone against how-to in a story: today's state, which ST32's body shows does not hold.

## Costs

An Opus tests review on every story with a red, $0.26 to $2.54 a build measured, offset in part by the general
reviewer's shorter map. A builder that guesses a seam or a crate the story used to name pays in a finding and a fix.
Each signed push asks the signing key's agent once. A critical or high finding of the tests review that is fixed
calls the reviewer of the fixes at every risk now, as it did at high risk: red proves the fix fails, never that it
answers the finding, and the fix reviewer reads the change from the tests review on (the tests fix and the code).

## Reversal

The `reading` measure and the judge, after five builds on this loop against those before: if builds cost more in
reading, findings on reuse or duplicate crates rise, or the tests reviewer's findings stop coming, the named seams or a
reading pointer come back as a criterion of a review, never as an instruction.
