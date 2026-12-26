# EP21: Pinax has releases, which a person without Nix installs

Pinax is installed with Nix alone, from whatever `main` holds that day. It has no version that means anything, no list of what changed, and nothing for a person who does not use Nix. All of it was asked for on 2026-12-26.

## When it is done

A release is made by merging one pull request that Pinax's own commits and notes wrote. It has a version, says what changed for the person who uses Pinax, and a person on Linux or on a Mac installs it with one command, then sets
it up with another.

## Acceptance criteria

- **AC1** `person`: the first release is installed and set up on a Linux machine and on a Mac, neither with Nix, by following the site alone.

## Reference

The glossary (the commands and the environment), D-077, which says how a release is made and what is in it, and `nix/module.nix`, which does today for Nix what `pinax setup` does without it.

## Stories

The command that connects an agent and starts the reminders without Nix, `pinax setup`, is written after ST194, when what is installed is there to build on.

### ST193: Without Nix, Pinax says which program is missing, and everyone's git-crypt is the released one

A person whose machine has git, gpg and git-crypt needs nothing more, and who lacks one is told how to get it. Pinax with Nix has the same git-crypt as they do.

- **AC193a** `test`: with git, gpg or git-crypt looked for on `PATH` and not there, what needs it is refused, naming the program and that it is installed with the system's package manager, by its package's name: `git-crypt is not on this machine: install the package git-crypt`, `gnupg` for gpg and `git` for git. One named by a variable or built in keeps the words it has today.
- **AC193b** `check`: the package, the tests and CI use git-crypt as it was released, with no patch; the patch and what builds with it are gone.
- **AC193d** `test`: a commit is refused where an unencrypted file of 16 bytes was put in the index by hand, in the words an empty file has, since git-crypt gives it so. One of 23 bytes is let through, as today, and the push refuses it.
- **AC193c** `doc`: the glossary has the refusals. The site says what git-crypt does to an unencrypted file of up to 22 bytes, which it writes out empty, and why it does not matter in a store: Pinax encrypts what it keeps, and the push refuses what is not encrypted. An old version of such a file, from a history that had one, is shown empty.

- **Design**: none: words in a terminal
- **Size**: S: the refusal of three programs in one form, where each is found missing, and a patch that goes.
- **Risk**: high: it changes the program that encrypts a store, though to the one everyone else runs. Tried on 2026-12-26, 1,247 of the 1,248 tests that open no browser passed with it; the other puts such a file in the index past the filter and expects it let through.
- **Status**: done
- **Depends on**: none
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/encrypt.rs tests/tests/encryption_rules.rs tests/tests/init.rs tests/tests/push_rules.rs tests/tests/unlock.rs tests/tests/verify_key.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Encryption; git adapter; git-crypt adapter; gpg adapter; process toolkit; Command line (composition root); Build and verification; Site
- **Commands**: `pinax init`, `pinax encrypt`

### ST194: A person without Nix installs Pinax with one command

A person on Linux or on a Mac runs the line the site gives and has `pinax`, and an update is the same line again.

- **AC194a** `person`: when a release's pull request is merged, its tag is made, and one run builds and publishes it: Pinax for Linux on x86-64 and on ARM and for a Mac with Apple's processor, each with its SHA-256 and GitHub's attestation of where it was built, an install script, and the changelog's part for that version. All of it is on the repository's page of releases on GitHub, and nowhere else. If one of them does not build, nothing is published.
- **AC194b** `test`: the install script, given a release's files from a folder, puts `pinax` in `~/.local/bin`, needs no root, and refuses a file whose sum is not the one it holds, leaving what was there as it was. Run again it replaces it, and a store made before goes on working, its hooks too. A new shell then finds `pinax`, also where that folder was not on `PATH` before.
- **AC194c** `person`: on a Mac, the line installs a `pinax` that starts with no warning, makes a store and commits to it.
- **AC194d** `doc`: the site's front page and `Your first store` give the line and what must be there before it, with Nix as the other way; the README too. They say what a Mac asks of a file downloaded by hand.

- **Design**: none: words and a command on pages that are there
- **Size**: S: a tool's configuration, and the pages that give its line.
- **Risk**: high: people run what it publishes.
- **Status**: open
- **Depends on**: ST192, ST193
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/install.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Build and verification; Site
