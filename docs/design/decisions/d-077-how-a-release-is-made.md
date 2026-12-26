---
status: accepted, amended by D-078
date: 2026-12-26
---

# D-077: A release is a pull request that release-please opens and towncrier words

## Context

Pinax is installed with Nix from `main`. Releases, a changelog, a version that follows from Conventional Commits with a check of them in CI, and an installation without Nix were asked for on 2026-12-26, by a construction that has been used before: release-please
for the version and the pull request, towncrier for the text.

## Decision

1. **release-please works out the version and keeps one pull request open**, renewed at each merge into `main`. Its own changelog is off. Under 1.0.0 a breaking change raises the second number. A release holds `crates/`, `web/`, `skills/` and all of `nix/`. The program is built from the root's manifest, lock file and flake too, but these change for the tests' and the site's tools as well: a change of them alone counts when its story wrote a note for who uses Pinax, and one that
   should have and did not is told of in no release until the next. A story that changes none of the four and wrote no such note is titled `build` by the
   loop where it would be `feat` or `fix`, which raises nothing, and one with a commit marked `!` keeps the mark: this amends D-028's types of a title. release-please's `exclude-paths` cannot say it, since they name folders and never a file at the root, as AGENTS.md, which
   17 of the 18 such stories among the last 120 merges changed (tried on 2026-12-26; https://github.com/googleapis/release-please/issues/2266). `main` takes merge commits, so a story's title is there twice, on its commit and on its merge: that changes no version, and the changelog is not made of titles.
2. **towncrier words the changelog**, from one file a change, named by its story, gathered onto that pull request. Two stories never change the same line, and a missing note is refused by towncrier's own check.
3. **Merging it is the release.** It is merged by a person, never by the loop. The merge makes the tag, and the tag starts the run that builds and publishes. No one types a version or pushes a tag.
4. **It acts as a GitHub App of this repository's own**, with leave to write contents and pull requests here and nothing else, since GitHub starts no check on a pull request its default token opens, and `main` requires them. Its key is a secret only the workflow on `main` reads.
5. **cargo-dist builds and publishes**: the binaries, their sums and attestations, and the install script. Its tag's run publishes all of it to GitHub's releases of this repository, or nothing.
6. **Without Nix, git, gpg and git-crypt are the machine's own.** On 2026-12-26: "use the machine's own git-crypt". A release holds none of them. Pinax says which is missing and how it is installed. That git-crypt loses short unencrypted files is
   told on the site ("we just document the problem", 2026-12-26), and warned of nowhere: the push already refuses any file that is not encrypted, but the fixed ones. With Nix it is the released git-crypt too, and our patch goes: on 2026-12-26, "we could even evaluate if we also need that patch"; the tests that
   open no browser passed without it, but one that puts such a file in the index by hand.
7. **Each tool is pinned**: those the flake has by the flake, an action by its commit.
8. **The declaration follows**: `uses` of the git-crypt adapter is git-crypt, no more a patched one; `uses` of Build and verification gains release-please, towncrier, the commits' linter, cargo-dist and GitHub's releases, the tools' settings in its paths; `CHANGELOG.md` and the folder of the notes are
   Documentation's.
   The pull request's part of it is there: release-please, towncrier and committed, the commits' linter. cargo-dist and GitHub's releases come with the run that uses them.
9. If release-please, towncrier or cargo-dist cannot do its part, the build stops and asks; none is replaced by our own.

## How it is set up

The settings are in `.github/`: `committed.toml`, `towncrier.toml`, `release-please-config.json` and `release-please-manifest.json`, whose version is the last release's. It says 0.1.0, which was never released. The first release is 0.2.0, counted from the commits since 4c5c0aef12d4: one of them, the change that set this up, was titled `feat` by the loop as it was before it, and counts as a feature. It opens no pull request by that: none is opened while `changelog.d/` holds no note for who uses Pinax. release-please writes the version into `Cargo.toml`, `Cargo.lock` and the site's first tutorial, which shows it; the workflow `release-pull-request.yml` then deletes the notes marked `internal`, has towncrier write `CHANGELOG.md`, and commits that to the same branch. Until a release can be installed it makes no tag, so the pull request is not merged before: release-please opens no other while a merged one has no tag.

Until the App's key is stored the workflow says that it waits for it, and passes. A person stores it once:

1. On GitHub, under the account's Settings, Developer settings, GitHub Apps: **New GitHub App**. Name it (`pinax-release`), give this repository's address as its homepage, and turn its webhook off.
2. Under **Repository permissions**, set **Contents** and **Pull requests** to *Read and write*, and leave all else. Let it be installed **only on this account**. Create it.
3. On its page, copy its **Client ID**, and under **Private keys** press **Generate a private key**: a `.pem` file is downloaded.
4. Under **Install App**, install it on the account for **only select repositories**: this one.
5. In this repository's Settings, **Environments**: open `release`, or make it when no run has yet. Under **Deployment branches and tags** choose *Selected branches and tags* and add `main`, so that no other branch reads the key.
6. In that environment add the variable `RELEASE_APP_CLIENT_ID`, the client ID, and the secret `RELEASE_APP_KEY`, the whole text of the `.pem` file. From a terminal: `gh variable set RELEASE_APP_CLIENT_ID --env release --body <client ID>` and `gh secret set RELEASE_APP_KEY --env release < <the .pem file>`. Then delete the file.
7. The next merge opens the pull request, once `changelog.d/` holds a note for who uses Pinax. To see it at once, run the last run of `release pull request` again from the repository's Actions.

## Rejected

- **git-cliff** for the version: release-please does it already, and the pull request too.
- **release-please's own changelog**: it lists the titles of commits, which are written for who builds Pinax.
- **Keeping our patched git-crypt**, and publishing it. It would be compiled for each system and published with its source, as its licence asks, and renewed by hand. What it mends is rare here: 0.8.0 loses an unencrypted file of up to 22 bytes, and a store encrypts every file but `.gitattributes`,
  `.gitignore` and git-crypt's own keys, of which Pinax writes the first two longer than that. Tried on 2026-12-26 with 0.8.0 as released: files of 0 to 40 bytes came through encryption whole, and those of 1 to 22 bytes that were unencrypted came out empty.
- **The fork `narrowin/git-crypt`**, which gathers fixes upstream has not taken. The commit of its release of 2026-12-08 does not hold them: its script merges open pull requests as they stand on the day it runs, so there is no commit to pin.
- **Windows and Macs with Intel's processor**: nobody asked for them.
- **Signing for Apple**, which needs a paid account. A file fetched by `curl` is not quarantined; one downloaded in a browser is, and the site says so.

## Costs

A person makes the App and stores its key, once. Every story that a person meets writes a line. A release waits for one of GitHub's Macs. A machine's git-crypt may be older or newer than the one the tests run with. A short unencrypted file in an old history is shown empty. While a pull request of a release stands open, each merge into `main` runs the whole of CI on it once more, beside a run that its second commit ends within a minute, and it compiles more than a story does, since its lock file is new.

## Reversal

A store is met where the machine's git-crypt lost something: the patch comes back, and is published. release-please is abandoned, or needs more than point 4 gives it.
