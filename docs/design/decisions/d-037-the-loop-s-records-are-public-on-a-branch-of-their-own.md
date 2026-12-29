---
status: accepted, amended by D-066 (which checks are compared), D-087 (a brief no longer fetches or counts a trial's builds)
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
  history with `main`: its first commit has no parent, and it holds only `reports/<story>--<run>.json` and
  `retros/<when>--<run>.json`, a file each, so two machines' records never meet in one file. A push to it runs no CI
  (the workflow runs on `main` and on pull requests into it), needs no pull request, and leaves `main`'s ruleset as it
  was. The loop never force-pushes it: a push another machine's came before is made again on that one's tip.
- **Public.** They are public because the repository is: they hold what builds of public code cost and how they went,
  and one place that every clone already reaches needs no service, account or key of its own. That holds only while a
  record does not say whose they are, so it is cleaned when it is written, not when it is pushed.
- **No hardware past the core count** (the decision of 2026-12-22, which changes this record's first text: it published
  the processor's model, its clock and its power settings as measured). They say what hardware a person uses, and no
  measure needs them: the machine's identity tells machines apart, its core count and load say whether a run was noisy, and
  the identity of its power state says which runs' seconds compare. A record keeps of a machine its identity, operating system, architecture, core count,
  load and that identity, a list of what stays, so what a check comes to measure later is not published until it is named
  there. A machine's builds are compared by its identity, its cores and its power state, never by its processor, so a record that
  names one is told from one that does not by nothing.
- **The power state by an identity, never by name** (2026-12-26, in place of the speed factor). A processor spends other CPU
  seconds on the same work under another governor or platform profile, so a run is set only against runs of the same
  machine in the same state, and a record has to tell states apart. The speed factor, which a record held until then so that seconds of any
  state could be compared, swung with what else ran at that instant; the records that hold it stand as they are, since it says no hardware.
  The identity (`state`, `power-` and 16 hexadecimal digits) is the keyed hash of the machine's identity,
  the governor and the profile, made with the secret the clone's machine keeps (below). There are only a few states, so a plain hash would be
  found by trying each; without the secret there is nothing to try them with. The machine is part of what is hashed, so one
  state on two machines gives two identities, and a machine whose state anyone can look up, such as a CI runner, gives
  away no other's. What a reader does learn is which of one machine's runs were in the same state, and how often it changed, never which state
  it was. Only the report that a build writes makes one: `records carry` takes a state out of an earlier record and puts no
  identity in its place, since some of those were published with their state named, and an identity beside a name already read
  would name it in every other record. A state the system does not say has no identity, and its run is compared with none.
- **No session and no time of a run** (the owner's decision of 2026-12-22, which changes this record's first text: it
  published both). No decision needs another machine's: they say when a person worked and which of their sessions did what.
  The published copy leaves out every session's and agent's id and every time but the record's own (`at`) and its merge's
  (`landed_at`), which order the runs and say when a retro is due. A run is named by a hash of its story and session, so
  it is one file whichever machine pushes it; the hash needs no secret, since a session's id is random and is not guessed.
  The clone's copy keeps both, since the report and the tally read that machine's transcripts by them.
- **What a record never holds.** A path under a home directory; a person's name (each word of the git identity's name
  and of the machine account's, and the names the prose check refuses, in any case, as whole words); a host name; a
  processor's model, a power state (a governor, a platform profile) or a clock, as a field or in a sentence; an email
  address; a key (a private key's block, or a GitHub, Anthropic, AWS or Cachix token). `git@<host>:` and `git@<host>/`
  are a git remote's form, not an address. All but the last two are taken out as the record is written, a mark in their
  place in a sentence, a field of the machine's left out. Each record is read again before its push, as it is written
  and with its escapes read (`%41da`), and one that still holds any of them is not pushed: the loop names the record and
  the field, never the value.
- **What stands for the machine and the checkout.** Two checks are compared only when one machine measured them in one power state,
  whichever checkout they ran in (D-066), so a record names the machine by an identity, and the checkout by one too, which
  says that two checks shared their compiled files and no more: a keyed hash (HMAC-SHA-256) with a random secret the machine keeps in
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
- **A published record is replaced by a person too**, with the same command: one that holds what cleaning takes out today,
  whichever machine wrote it, is shown with its fields and replaced by its cleaned copy in a new commit on the tip. An
  address or a key in one is never taken out by a script: it is named and left, since a key published is a key to revoke,
  which a quiet replacement would hide.
- **The history was replaced once.** The branch's first commits held session ids, times, and in three reports the
  processors, the power state and the clock of the machine and of CI's runners. On 2026-12-22 the owner had the branch
  replaced by one commit of the same records without them, force-pushed by hand. The loop itself never does this. Who
  fetched the branch before still has the old commits, and GitHub may serve them by their hash until it collects them.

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
machine then knows by another one. A processor is told in a sentence by the names makers give their families, by the
short names no other thing shares (`i7-12700H`, `M3 Pro`) and by the machine's own and the record's; one quoted from
another machine by its number alone (`7950X`), by a short name that could be anything (`M3`), or of a maker not listed,
is published. Only `/home`, `/Users`, `/root` and the user's own home are known as homes: another person's elsewhere is
not. A home directory shared by two machines shares the secret: they are then told apart by nothing, and their checks
may be set against each other. A measure read from transcripts, which stay on the machine that ran the session, is not
measured for another machine's runs, and the tally names them.

## Reversal

A record found on the branch holding a path under a home directory, a name, a host name, an address or a key reverses the publishing until the hole is closed; the history of
the branch, which nothing else leads to, can then be replaced by the owner. The repository made private would make the
cleaning needless, not wrong.
