---
status: accepted, amended by D-078, and by D-091 (point 2: a release keeps its notes)
date: 2026-12-26
---

# D-077: A release is a pull request that release-please opens and towncrier words

## Context

Pinax is installed with Nix from `main`. Releases, a changelog, a version that follows from Conventional Commits with a check of them in CI, and an installation without Nix were asked for on 2026-12-26, by a construction that has been used before: release-please
for the version and the pull request, towncrier for the text.

## Decision

1. **release-please works out the version and keeps one pull request open**, renewed at each merge into `main`. Its own changelog is off. Under 1.0.0 a breaking change raises the second number. A release holds `crates/`, `web/`, `skills/` and all of `nix/`. The program is built from the root's manifest, lock file and flake too, but these change for the tests' and the site's tools as well: a change of them alone counts when its story wrote a note for who uses Pinax, and one that
   should have and did not is told of in no release until the next. A story that changes none of the four and wrote no such note is titled `build` by the
   loop where it would be `feat` or `fix`, which raises nothing; so is one that changes any of the four with notes that are all `internal`, since nobody who uses Pinax meets it; and one with a commit marked `!` keeps the mark: this amends D-028's types of a title. release-please's `exclude-paths` cannot say it, since they name folders and never a file at the root, as AGENTS.md, which
   17 of the 18 such stories among the last 120 merges changed (tried on 2026-12-26; https://github.com/googleapis/release-please/issues/2266). The version and the pull request's list of changes are made of every commit of `main` that is a Conventional Commit. `main` takes merge commits, so a story is there twice, by its commit and by its merge. Decided on 2026-12-30: the pull request lists each change once, so the merge is titled
   `Merge #<n>: <the story's title without its type and scope>`, which is none, and the story's own commit and its pull request keep the title the version follows from. A change of the specs alone is merged the same way. The merges made before keep their titles.
2. **towncrier words the changelog**, from one file a change, named by its story, gathered onto that pull request. Two stories never change the same line, and a missing note is refused by towncrier's own check.
3. **Merging it is the release.** It is merged by a person, never by the loop. The merge makes the tag, and the tag starts the run that builds and publishes. No one types a version or pushes a tag.
4. **It acts as a GitHub App of this repository's own**, with leave to write contents and pull requests here and nothing else, since GitHub starts no check on a pull request its default token opens, and `main` requires them. Its key is a secret only the workflow on `main` reads.
5. **cargo-dist builds and publishes**: the binaries, their sums and attestations, and the install script. Its tag's run publishes all of it to GitHub's releases of this repository, or nothing.
6. **Without Nix, git, gpg and git-crypt are the machine's own.** Decided on 2026-12-26, git-crypt among them. A release holds none of them. Pinax says which is missing and how it is installed. That git-crypt loses short unencrypted files is
   told on the site and warned of nowhere (decided on 2026-12-26: the problem is documented, and nothing more): the push already refuses any file that is not encrypted, but the fixed ones. With Nix it is the released git-crypt too, and our patch goes: whether it is needed too was to be looked at (2026-12-26), and the tests that
   open no browser passed without it, but one that puts such a file in the index by hand.
7. **Each tool is pinned**: those the flake has by the flake, an action by its commit. An action's version or branch can be moved by whoever holds it, the full SHA of a commit cannot. `scripts/dev check` holds every workflow and action of ours to that with pinact, of the flake too, asked for this rule alone (`.github/pinact.yaml`), and GitHub refuses to run an action named otherwise (step 8 below).
8. **The declaration follows**: `uses` of the git-crypt adapter is git-crypt, no more a patched one; `uses` of Build and verification gains release-please, towncrier, the commits' linter, the actions' (pinact), cargo-dist and GitHub's releases, the tools' settings in its paths; `CHANGELOG.md` and the folder of the notes are
   Documentation's.
   Acceptance tests use cargo-dist too, and with it cargo, curl and zsh: what they install is a release's files, made by it, fetched and found as a person's shell does.
9. If release-please, towncrier or cargo-dist cannot do its part, the build stops and asks; none is replaced by our own.

## How it is set up

The settings are in `.github/`: `committed.toml`, `towncrier.toml`, `release-please-config.json` and `release-please-manifest.json`, whose version is the last release's. It says 0.1.0, which was never released. The first release is 0.2.0, counted from the commits since 4c5c0aef12d4: one of them, the change that set this up, was titled `feat` by the loop as it was before it, and counts as a feature. It opens no pull request by that: none is opened while `changelog.d/` holds no note for who uses Pinax. release-please writes the version into `Cargo.toml`, `Cargo.lock` and the site's first tutorial, which shows it; the workflow `release-pull-request.yml` then runs `scripts/gather-notes`, which deletes the notes marked `internal`, has towncrier write `CHANGELOG.md` and moves the notes into the release's folder (D-091), and commits that to the same branch. Both commits of the pull request are made by GitHub's API with the App's token, release-please's by itself and the changelog's by the mutation `createCommitOnBranch`, and none by git: GitHub signs what an App commits so, and shows it as `Verified` and the App's. No key that signs is made or stored. When it is merged, release-please makes the version's tag, `v0.2.0`, and a release that is a draft, which only who may write here sees.

The tag starts `release.yml`, which cargo-dist writes from `dist-workspace.toml` and no one edits. It builds Pinax on a machine of each system, with the rustc, the node and the web app's packages the flake and the lock files pin (`.github/build-setup.yml`). Then it writes the install script and the sums, puts the changelog's part for the version in the draft (`release-notes.yml`), tries the release (`release-trial.yml`, below), attests every file, adds them to the draft and publishes it, in this order. A job that fails leaves the draft unseen. One that ended because no machine of GitHub's took it is asked for again by itself: the workflow `release-again.yml` starts when the release's run ends, its first attempt or one a person started, tells such a job by what GitHub says of it, asks for it five times at most, and the release is published as soon as all of it passed. After the fifth the draft stays, and that workflow's run ends red with the command that starts the release again. A job that ran and failed is not asked for again: look at why, then run the failed jobs again. If it was the last, `host`, first delete the files it had added to the draft, since it adds none twice. To give the release up, delete the draft and its tag, with the ruleset of tags (step 7 below) turned off for that moment. The text is given by a job of ours because cargo-dist writes it only into a release it creates, and release-please makes the tag only with a release, which is then there already. The tests make a release's files with the same tool and settings, the compiler alone left out, and install them; a workflow out of step with its settings fails them.

**The release is tried before it is published.** On 2026-12-27 it was asked that a release that does not install, or leaves something behind, is not published. A job for each program, and one more for a second Linux, installs what was just built with the install script itself: in a container of Ubuntu 22.04 and one of Fedora with an x86-64 processor,
in one of Ubuntu 22.04 with an ARM one, and on a Mac without Nix, in an empty home. Each makes a store, commits a page, finds it encrypted in git, runs `pinax setup` and `pinax uninstall` (D-080), and compares the home with what it was (`scripts/release-trial`, which the tests run too). The job that publishes
needs them all, so one that fails leaves the draft unseen, and one no machine took is asked for again, as above. cargo-dist starts such jobs once the programs are built and not after its install script, so the first of them writes that script again, from the same programs by the same command. The one that is published is written beside it. A container has no systemd, so what `pinax setup` does of the reminders is
tried on the Mac alone, and by the tests. The questions of `pinax setup` are answered by `expect`, at a terminal of its own, each once it is asked: macOS has it, the containers and the dev shell install it, and the declaration names it, for the tests that run the trial too.
`script`, with the answers piped to it, did that until 0.6.0, which it stopped: on macOS, when that pipe ends at once, it types the end of input before what the pipe held, and the first question took that for a no; with the pipe held open both answers come through (seen on one of CI's Macs on 2026-12-30). The containers are those their makers publish that day, held to no digest: they stand for the systems people have, they get no secret and no leave to write here, and nothing of them is published.

What is as cargo-dist does it:

- The files are named by the package, `pinax-cli`, and so is the folder the install script keeps its notes in, `~/.config/pinax-cli`.
- The Linux programs are built on Ubuntu 22.04 and need its C library, glibc 2.35, or a newer one. The script says so to a system that has an older one, or another.
- The script puts the folder on the `PATH` of the shells whose settings are there, and else in `.profile` and `.zshrc`. A terminal of bash in a home with no `.bashrc` finds `pinax` after the next login: the systems people use give each home one.
- The script looks at a file's sum with `sha256sum`, and goes on without looking where there is none. Every Linux has it, and macOS from version 15, so the site asks for that version. On an older Mac the file still comes over HTTPS from the page the script came from. No person has decided on this case yet.
- Its workflow fetches cargo-dist itself by its version, over HTTPS, and holds no sum of the script that installs it. It is a looser pin than point 7 asks: whoever could replace that file at its address could change what is published. cargo-dist writes that step itself and takes no sum for it; the other way is a workflow of our own. No person has decided on this either.
- Each machine that builds has one job, whose token may write here. The web app's packages are built in it: the steps that run them are not given the token, but a package that means harm could still change what a later step of that job runs, which is. The lock file's sums are what keeps such a package out. This is not closed.

Until the App's key is stored the workflow says that it waits for it, and passes. A person stores it once:

1. On GitHub, under the account's Settings, Developer settings, GitHub Apps: **New GitHub App**. Name it (`pinax-release`), give this repository's address as its homepage, and turn its webhook off.
2. Under **Repository permissions**, set **Contents** and **Pull requests** to *Read and write*, and leave all else. Let it be installed **only on this account**. Create it.
3. On its page, copy its **Client ID**, and under **Private keys** press **Generate a private key**: a `.pem` file is downloaded.
4. Under **Install App**, install it on the account for **only select repositories**: this one.
5. In this repository's Settings, **Environments**: open `release`, or make it when no run has yet. Under **Deployment branches and tags** choose *Selected branches and tags* and add `main`, so that no other branch reads the key.
6. In that environment add the variable `RELEASE_APP_CLIENT_ID`, the client ID, and the secret `RELEASE_APP_KEY`, the whole text of the `.pem` file. From a terminal: `gh variable set RELEASE_APP_CLIENT_ID --env release --body <client ID>` and `gh secret set RELEASE_APP_KEY --env release < <the .pem file>`. Then delete the file.
7. In this repository's Settings, **Rules**, **Rulesets**: a new tag ruleset, active, for **All tags**, that restricts creations, updates and deletions, with the App alone on its bypass list. Any tag that looks like a version starts the run that publishes, with the workflow as the tagged commit has it, so without this whoever may push here could publish what no one reviewed.
8. In this repository's Settings, **Actions**, **General**, under **Actions permissions**: tick **Require actions to be pinned to a full-length commit SHA**, and save. GitHub then starts no job that uses an action named otherwise, by a workflow or by an action it uses. Do it once `main` names each by its commit. From a terminal: `gh api -X PUT repos/dedsm/pinax/actions/permissions -F enabled=true -f allowed_actions=all -F sha_pinning_required=true`.
9. The next merge opens the pull request, once `changelog.d/` holds a note for who uses Pinax. To see it at once, run the last run of `release pull request` again from the repository's Actions.

## Rejected

- **git-cliff** for the version: release-please does it already, and the pull request too.
- **release-please's own changelog**: it lists the titles of commits, which are written for who builds Pinax.
- **Keeping our patched git-crypt**, and publishing it. It would be compiled for each system and published with its source, as its licence asks, and renewed by hand. What it mends is rare here: 0.8.0 loses an unencrypted file of up to 22 bytes, and a store encrypts every file but `.gitattributes`,
  `.gitignore` and git-crypt's own keys, of which Pinax writes the first two longer than that. Tried on 2026-12-26 with 0.8.0 as released: files of 0 to 40 bytes came through encryption whole, and those of 1 to 22 bytes that were unencrypted came out empty.
- **The fork `narrowin/git-crypt`**, which gathers fixes upstream has not taken. The commit of its release of 2026-12-08 does not hold them: its script merges open pull requests as they stand on the day it runs, so there is no commit to pin.
- **zizmor** for the actions' pins: it passes over a job that is off (`if: false`), as the check on macOS is, which held five of the ten uses found on 2026-12-27, and it has no way to ask for one rule but to turn each other one off by name. pinact reads a file by its lines: it does not see a `uses` written inside braces or on a line after its key, nor one of a container's image (`docker://`). No file here has any of these, and GitHub's setting refuses an action not pinned however it is written.
- **PlanetScale's `ghcommit-action`** for the changelog's commit: it calls the same mutation, from a container's image of a third party that would be given the App's token, which may write here. `gh`, GitHub's own program, is on the runner already, and what is left to us is the list of one file written and the notes deleted.
- **A key of the App's or of a person's for git to sign with**: one more secret to keep, for what GitHub does by itself.
- **Windows and Macs with Intel's processor**: nobody asked for them.
- **Signing for Apple**, which needs a paid account. A file fetched by `curl` is not quarantined; one downloaded in a browser is, and the site says so.

- **Something ready made to ask a release again for a machine**: GitHub runs no job again by itself, and cargo-dist has no setting for it. The actions there are that run again (`Wandalen/wretry.action`, `nick-fields/retry`) repeat a step on a machine that was given, and `gh run rerun` does the asking, which is all this needs of a tool; what is ours is which job to ask for, and how often. The loop's own rule for CI (a job that never ran, asked for once) is not shared: it lets a job that GitHub's own steps failed count too, and one a person cancelled before it began, which is right for a check and wrong for a release that a person gives up. This one goes by the words GitHub leaves on the job.

## Costs

A person makes the App and stores its key, once. Every story that a person meets writes a line. A release waits for one of GitHub's Macs, and asks for it again by itself, five times at most. A machine's git-crypt may be older or newer than the one the tests run with. A short unencrypted file in an old history is shown empty. While a pull request of a release stands open, each merge into `main` runs the whole of CI on it once more, beside a run that its second commit ends within a minute, and it compiles more than a story does, since its lock file is new.

## Reversal

A store is met where the machine's git-crypt lost something: the patch comes back, and is published. release-please is abandoned, or needs more than point 4 gives it.
