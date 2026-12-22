---
status: accepted
date: 2026-12-22
---

# D-037: The loop's records are public, on a branch of their own

## Context

What the loop learns from is what its runs recorded: each run's report and each retro's entry. They sat in the clone's
shared git directory (`pinax-loop/`), which git does not track. A second machine started with none, the three builds of
2026-12-21 driven from a new machine (ST112 to ST114) were missing from the first one's tally, and a clone deleted took
its history with it. The owner decided on 2026-12-21 that they travel in this repository.

The repository is public, and what is pushed cannot be taken back. Measured on 2026-12-22 over one clone's 133 reports
(7.4 MB): 71 held an absolute path under a home directory, six a person's name, seven the machine's host name; none an
email address or a key.

## Decision

- **Where.** The records are on `loop-records` (the loop config's `recordsBranch`), a branch of `origin` that shares no
  history with `main`: its first commit has no parent, and it holds only `reports/<story>--<session>.json` and
  `retros/<when>--<agent>.json`, a file each, so two machines' records never meet in one file. A push to it runs no CI
  (the workflow runs on `main` and on pull requests into it), needs no pull request, and leaves `main`'s ruleset as it
  was. It is never force-pushed: a push another machine's came before is made again on that one's tip.
- **Public.** They are public because the repository is: they hold what builds of public code cost and how they went,
  and one place that every clone already reaches needs no service, account or key of its own. That holds only while a
  record does not say whose they are, so it is cleaned when it is written, not when it is pushed. What the measures
  compare machines by is published as measured: the operating system, the processor's model and cores, its clock and
  power settings, the load. Many machines are alike in all of them, and a person who holds theirs to be private is not
  served by this branch.
- **What a record never holds.** A path under a home directory; a person's name (each word of the git identity's name
  and of the machine account's, and the names the prose check refuses, in any case, as whole words); a host name; an
  email address; a key (a private key's block, or a GitHub, Anthropic, AWS or Cachix token). `git@<host>:` and
  `git@<host>/` are a git remote's form, not an address. The first three are taken out as the record is written, a mark
  in their place. Each record is read again before its push, as it is written and with its escapes read (`%41da`), and
  one that still holds any of the five is not pushed: the loop names the record and the field, never the value.
- **What stands for the machine and the checkout.** Two checks are compared only when one machine measured them in one
  checkout, so a record names both by an identity: a keyed hash (HMAC-SHA-256) with a random secret the machine keeps in
  `$XDG_STATE_HOME/pinax-loop/identity` (`~/.local/state` by default) and never publishes. A plain hash of a host name
  or a path is guessed by hashing guesses; this one is not.
- **The loop's own words stay.** A field's name, or a whole value, that is a word of the loop's own code or config (a
  role, a step, a size, a check's name) is left as it is even when this machine, its person or its account has that name
  (a host called `builder`), since the measures read it and it says nothing of them: no reader can tell it from the
  loop's word; the names the prose check refuses are never such a word. A model's id stays anywhere. In a sentence any
  other word is cleaned. A single letter is never taken for a name: an initial names no one, and `M` is a size.
- **The commits name no one.** Their author and committer are `pinax loop`, at an address under `.invalid`, in UTC.
- **A push never fails a step.** With `origin` out of reach or the push refused, the record waits in the clone and goes
  with the next. The tally, `health`, the retro and a story's `brief` fetch first and say when they may be behind; so
  does `start`, saying nothing, since its output is a command line and the session it starts is briefed first. A brief
  counts the builds of a model trial, so another machine's builds can decide which model builds a story, as they should:
  a trial asks for a number of builds, not a number on each machine.
- **Earlier records are carried by a person.** `loop.mjs records carry` writes what it would publish where it can be
  read, and `--push` publishes it. A record that does not say it was cleaned is pushed by nothing else.

## Rejected

- On `main`: it takes no direct push, and each record would run CI and need a pull request.
- A private repository, a gist or a bucket: another place to reach, with its own access on every machine, for records
  that hold nothing private once they are clean.
- git notes on the merge commits: a stopped run and a retro have no commit on `main`, and two machines' notes meet in
  one ref all the same.
- One log appended to (`retros.jsonl`): two machines' appends conflict; a file each never does.
- A secrets scanner (gitleaks, trufflehog) in place of the loop's own patterns (AGENTS.md rule 10): it finds keys alone,
  not a home path or the names of this machine's people, which is most of the work, and would be a program to install on
  each machine that runs the loop, whose steps need only node and git. The keys looked for are five issuers' published
  forms.
- Refusing a record that is not clean instead of cleaning it: 71 of 133 would have been refused.

## Costs

A fetch in each tally, `health`, retro, `brief` and `start`, and a fetch and a push in each report: a few seconds. A
name the machine does not know (a colleague's, quoted in a reason) is published: nothing here can tell it from a word. A
word that is a name here and a word in a sentence is cleaned from the sentence, and from a test's name, which another
machine then knows by another one. Only `/home`, `/Users`, `/root` and the user's own home are known as homes: another
person's elsewhere is not. A home directory shared by two machines shares the secret: they are then told apart by
nothing, and their checks may be set against each other. A measure read from transcripts, which stay on the machine that
ran the session, is not measured for another machine's runs, and the tally names them.

## Reversal

A record found on the branch holding any of the five reverses the publishing until the hole is closed; the history of
the branch, which nothing else leads to, can then be replaced by the owner. The repository made private would make the
cleaning needless, not wrong.
