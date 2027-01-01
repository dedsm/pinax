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
- **Status**: done
- **Depends on**: ST192, ST193
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/install.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Build and verification; Site

### ST195: `pinax setup` connects an agent to the store

A person runs `pinax setup`, reads what it would write, and says yes: a new session of their agent then knows the store, whether Pinax came with Nix or without. The way it is done, and what was tried first, is D-078.

What a session is told at its start is made today by a script that needs `jq`, and for Claude Code the person puts an entry in their own settings. Both go: `pinax session-start <agent>` says it, and the agent loads it with the skill, from one folder.

- **AC195a** `test`: `pinax setup` prints each folder it would write, then asks. Anything but yes changes nothing and says so. `--yes` does not ask. With no terminal to ask on and no `--yes` it changes nothing, names `--yes` and exits 2. It exits 0 when all that was agreed to is in place, a no included, and 1 when a part was left out, which it names.
- **AC195b** `test`: for Claude Code it writes `~/.claude/skills/pinax/`: the skill, the templates beside it, the plugin's manifest and its hook. For Antigravity it writes `~/.gemini/config/plugins/pinax/`, where `~/.gemini` is there. No other file of the person's is changed, their settings among them.
- **AC195c** `test`: `pinax session-start claude-code` and `pinax session-start antigravity`, given the agent's input, print what the script prints today for each case the glossary's session protocol names, silent under `SKIP_PINAX_HOOK`, and always exit 0. The hook that `setup` writes runs it by its full path, on a machine with neither `jq` nor Pinax on the PATH.
- **AC195d** `person`: on Linux and on a Mac, neither with Nix, a new session of Claude Code is told the store's lines once, and `/pinax` starts the skill.
- **AC195e** `test`: run again it changes nothing, and says so. Where what it wrote is of an older Pinax it writes the new one, and says so. `pinax setup --remove` takes away what `setup` wrote and nothing else: it prints what it would take away and asks, with `--yes`, a missing terminal and the exits as in AC195a. With nothing of its own there it says so and exits 0.
- **AC195f** `test`: a folder at that place which `setup` did not write, Home Manager's among them, is left as it is and named with why, by `setup` and by `--remove`. The rest is still done, and the exit is 1.
- **AC195g** `check`: Home Manager installs the same files for both agents, with its own Pinax in the hook and its own mark in the manifest. The script, its place in `~/.local/bin` and the option `claudeCode.sessionStart` are gone.
- **AC195h** `doc`: the glossary has both commands, the flags, what is written and where, and the session protocol as it is then. The README's Install section, the site's page on connecting an agent and `Your first store` give `pinax setup`, say that it is run again after an update, and ask nobody to edit their settings. This story's note says that who had put the entry in their settings takes it out.
- **AC195i** `doc`: the skill, and the manual every store holds, say how Pinax is brought up to date with Nix and without: a rebuild, or the install line, then `pinax setup` and `pinax hooks --install`. Neither calls managed by Nix what is not.

- **Design**: none: two commands of the terminal
- **Size**: M: one folder of files, written by a new command and by Home Manager, and what its hook runs. The hook cannot come later: the script needs a program the machine may lack, and with two forms of it a person would have the lines twice.
- **Risk**: medium: it writes into the folders of other programs, and changes what every session of an agent is told at its start. What it did not write it leaves, and the tests of the session protocol are there.
- **Status**: done
- **Depends on**: ST194
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/session_hooks.rs tests/tests/asks_site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); File system adapter; Command line (composition root); Build and verification; Site
- **Commands**: `pinax setup`, `pinax session-start`

### ST196: `pinax setup` starts the reminders without Nix

A person who says yes to them is reminded when their store needs them, as one with Home Manager is.

Today a script shows a reminder, and Home Manager starts it. `pinax notify --show` does the script's work with a library, and Home Manager's timer runs it too.

It also mends ST195, which took an option of the module out at once, so that a configuration in use would stop building. What is in use is deprecated first, as NixOS does: decided on 2026-12-26.

- **AC196a** `test`: `pinax notify --show` claims the slot, and shows what the script shows today in each case the glossary names, as a notification of the desktop. A command given after `--` is used in its place, with the message as its last argument. Where no slot is due it shows nothing and exits 0. Where the message cannot be shown it says why on stderr and exits 1.
- **AC196b** `test`: `pinax setup` offers the reminders apart from the agents, each with a yes of its own, and says what it would write and start; `--yes` takes both. Its exits are those of ST195.
- **AC196c** `test`: on Linux it writes a service and a timer of the person's own systemd, every 15 minutes, a slot missed while the machine slept shown on waking, and starts the timer. Run again it changes nothing, and says so. `--remove` says so among what it would take away, stops the timer and takes both away. A unit of that name it did not write is left as it is and named, and the exit is 1. Where the person's systemd does not answer it writes nothing for the reminders, says so, and exits 1.
- **AC196d** `person`: on Linux and on a Mac, neither with Nix, a reminder is shown when it is due, and none after `--remove`. On a Mac launchd starts it.
- **AC196e** `check`: Home Manager's timer, and its agent on a Mac, run `pinax notify --show`, with `notify.sender`, when it is not empty, as what follows `--`; it is an empty list unless the person sets it. The script is gone. When the timer runs is said in one place, which Home Manager and `setup` both read.
- **AC196g** `check`: a configuration written for the module as it was before ST195 updates by a rebuild alone. `programs.pinax.claudeCode.sessionStart` is back as deprecated, with the entry it gave, and the script that entry names is back in its place and says nothing, so that a session is told the store's lines once. Who reads the option is warned that the hook now comes with the folder and that the option and the script go in a later release; who does not is not warned. `notify.sender` stays a list, empty by default, as in AC196e.
- **AC196h** `doc`: AGENTS.md no longer says that Pinax has no users. It says that Pinax is in use, installed by its Home Manager module, where an update is a rebuild and asks for no step by hand: an option, a file or a command a configuration may name is deprecated first, still working, with a warning that names what replaces it, by what nixpkgs has for that, and goes in a later release. The glossary lists the option as deprecated, and ST195's note says so.
- **AC196f** `doc`: the glossary, the README and the site's page on looking after the store say how the reminders are started, shown and stopped.

- **Design**: none: a command of the terminal
- **Size**: M: against it stand two new outside programs, systemd and launchd, and a new library. They stay together since each does one small thing, a machine has one of the two, and a timer with nothing to show, or a reminder that nothing starts, is of no use without Nix. The mending of ST195 is a few lines of the module that this story changes anyway.
- **Risk**: medium: it starts something that runs by itself, and changes what shows the reminders of who has them today.
- **Status**: done
- **Depends on**: ST195
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/notify.rs tests/tests/session_hooks.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); File system adapter; process toolkit; Command line (composition root); Build and verification; Site
- **Commands**: `pinax setup`, `pinax notify`

### ST203: Every action CI runs is pinned to a commit, and every commit of a release is signed

What builds and publishes Pinax is what was read, and whoever looks at a release's pull request sees that each of its commits comes from the App. Both were asked for on 2026-12-27.

On that day ten uses of an action name a version or a branch, which whoever holds that action can move: nine in the main workflow of CI, one in an action of our own. And of the first release's pull request the commit with the version is signed, since the App makes it by GitHub's API, and the one with the changelog is not, since the job makes it with git.

- **AC203a** `check`: each action a workflow or an action of ours uses, but those of this repository, is named by the full SHA of a commit: the one its version or its branch names today, so that no job changes what it runs. That version or branch is in a comment beside it, but in the release's workflow, which is generated and whose versions stand beside the pins in the settings it is made from.
- **AC203b** `test`: `scripts/dev check` fails when one is named otherwise, and names the file and the line, by an established linter of workflows, pinned by the flake. The linter is asked for this rule alone.
- **AC203c** `person`: after a merge every commit of the release's pull request is `Verified` on GitHub, the changelog's among them, and is the App's. No key of anyone is stored for it.
- **AC203d** `doc`: D-077 says how the commits are signed, and has among its steps of setting up the repository's setting that refuses an action that is not pinned. AGENTS.md has the check in its table.
- **AC203e** `person`: once this has landed, that setting is turned on, and the next run of each workflow on `main` starts as before.

- **Design**: none: nothing on a screen
- **Size**: S: pins, one linter that finds a missing one, and one step of a job made another way.
- **Risk**: medium: it changes CI, and the job that writes a release's pull request.
- **Status**: done
- **Depends on**: ST194
- **Open decisions**: none
- **Done when**: `scripts/dev test .claude/skills/pinax/test/dev-check.test.mjs` passes, then `scripts/dev check`
- **Contexts**: Build and verification

### ST204: Pinax is taken off by one command, and a release is installed and taken off before it is published

Who installed Pinax with the one line takes it off as easily, and a release that does not install, or leaves something behind, is not published. Asked for on 2026-12-27.

On that day 0.2.0 was tried in clean systems: it installs, and `pinax setup --remove` takes away all `setup` wrote. Nothing takes off the program. What the installer leaves is `pinax` in `~/.local/bin`, its folder `~/.config/pinax-cli`, `~/.config/fish/conf.d/pinax-cli.env.fish`, and a line in each file a shell reads at its start, which prints an error in every new terminal once the folder is gone.

- **AC204a** `test`: `pinax uninstall` prints what it would take away, then asks. Anything but yes changes nothing and says so. `--yes` does not ask. With no terminal to ask on and no `--yes` it changes nothing, names `--yes` and exits 2. It takes away what `pinax setup --remove` does, Pinax's own record of the reminders shown (`~/.local/state/pinax`) and what the installer wrote, the program last, and exits 0. `~/.config/pinax/local.toml`, which the person writes, stays and is named.
- **AC204b** `test`: of a file a shell reads it takes out the installer's own line and leaves every other byte. A file with nothing else in it is taken away.
- **AC204c** `test`: it changes no store. When there is one at `~/pinax` it says that it stays, with its key in it, and that git commits and pushes there again once Pinax is installed again, or once its hooks are taken out, and names their files.
- **AC204d** `test`: a Pinax the installer did not put there, as Nix's, is not taken off: it changes nothing, says that whatever installed it takes it off, and exits 1. When a part of `setup`'s own could not be taken away, as when systemd does not answer, it is named with why, nothing of the installer's is touched, so that the same command can be run again, and the exit is 1. A folder or a timer that is another's, as Home Manager's, is left as it is and named, and holds nothing back.
- **AC204e** `test`: in the release's workflow the job that publishes needs every job that tries the release, one for each program it holds, and runs only when all of them passed. No pull request runs them.
- **AC204h** `person`: each of those jobs installs what was just built by the installer itself: on a clean Ubuntu 22.04 and Fedora with an x86-64 processor, on Ubuntu 22.04 with an ARM one, and on a Mac without Nix. In each it makes a store, commits a page, finds it encrypted in git, runs `pinax setup` and `pinax uninstall`, and finds nothing left but the store and what the job itself wrote.
- **AC204f** `person`: at the next release those jobs pass and the release is published after them.
- **AC204g** `doc`: the glossary has the command, its flag, its exits and what it takes away. The README's Install section and the site's page on looking after the store say how Pinax is taken off, installed by the line and by Nix, and how a store is gone on with after it, by git alone or with Pinax installed again. D-077 has the new step of a release.

- **Design**: none: a command of the terminal
- **Size**: M: a command and a job of the release, together since the job proves the command on the systems people have, and has nothing to prove of taking off without it.
- **Risk**: medium: it deletes files of a person's home, and stands between a build and its release.
- **Status**: done
- **Depends on**: ST196, ST203
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/install.rs tests/tests/site.rs` passes, then `scripts/dev check`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); File system adapter; Command line (composition root); Build and verification; Site
- **Commands**: `pinax uninstall`

### ST239: What no terminal starts finds the store and its tools

The reminders and the rebuild work for a store and tools that are not where Pinax looks first, and no setting is left that only a terminal sees.

ST224 found that what a person's shell files set is not seen by what no terminal starts, and put the store's place in `local.toml`. Two things were left. The timer `pinax setup` makes gives its command no `PATH`: on macOS it is then likely not to find a git-crypt that Homebrew installed, which was read in the code and never tried. And the Home Manager module's activation looks after `~/pinax` alone, whatever `local.toml` says.

- **AC239a** `test`: the reminders run by the timer find git, git-crypt and gpg where a terminal of the person's finds them, or say in the notification which one they did not find.
- **AC239b** `check`: a rebuild looks after the store that `local.toml` names, and `~/pinax` when it names none.
- **AC239c** `doc`: AGENTS.md says that every setting of Pinax's has its place in a configuration file, a variable only overriding it, and that no path of a program is written there; the reviewers are asked for it.
- **AC239d** `person`: on a Mac without Nix, with git-crypt from Homebrew, the day's reminder comes.
- **AC239e** `doc`: whether the fault is there is seen before it is mended, in a clean Linux with no Nix, a store made for it and its tools where the system's timer does not look; the reminder's command run by the timer is tried there again after. The change's description says what was seen, and who has the timer already is told how it is put right.

- **Agreed**: 2026-12-30: every setting is in a configuration file, a variable only overrides it, and no path of a program is written there; its two faults a follow-up of ST224
- **Design**: none: nothing on a screen
- **Size**: S: the timer's command, the module's activation, and a rule.
- **Risk**: medium: a rebuild acts on another store than today where `local.toml` names one.
- **Status**: done
- **Depends on**: ST224
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/notify.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Attention (day, health, review); Store lifecycle (manual and versions); Timer adapter; Command line (composition root); Build and verification
- **Build**: 2026-12-30

### ST251: The trial on a Mac answers what setup asks

A release that works on a Mac passes its trial there, and one that does not is stopped for that alone.

0.6.0 was built on 2026-12-30 and not published: twice, the trial on macOS typed its yes to the app's question through a terminal of `script`, and the log shows an end of input (`^D`) before the first yes, so the app was not added. No Mac had run that step before. That `script` passes on an end of input when its own input is no terminal is supposed from the log; that a person's yes at a terminal is taken there is not shown either.

- **AC251a** `test`: the trial gives each question of `pinax setup` its answer after it is asked, and the app is added.
- **AC251b** `test`: a trial in which `pinax setup` does not take the yes still fails and says so.
- **AC251c** `doc`: before the change lands the whole trial has passed on a Mac of CI's, with what the run of 0.6.0 built. That run is started by a workflow on a branch of its own, which never lands and is removed after; no tag is pushed for it, and `release-trial.yml` keeps its one caller. The change's description names the run, and says what the end of input came from.
- **AC251d** `person`: the next version, 0.6.1, passes its trials and is published. The tag of 0.6.0 holds the old trial, so 0.6.0 stays unpublished.

- **Agreed**: follow-up: the trial of ST225's app, met by the release of 0.6.0
- **Design**: none: nothing on a screen
- **Size**: S: how one step of a script answers, and its proof on a Mac.
- **Risk**: medium: it is the last thing between a broken release and who installs it.
- **Status**: done
- **Depends on**: ST225
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/install.rs` passes, then `scripts/dev check`
- **Contexts**: Build and verification
- **Build**: 2026-12-30
- **Checked**: AC251d, 2026-12-30: 0.6.1 passed its trial on the Mac and was not published: both Ubuntu trials waited at a package's question (ST259)

### ST252: What 0.6.0 held is told by 0.6.1

Who goes from 0.5.0 to 0.6.1 is told what is new since 0.5.0, on the release's page and by `pinax sync`.

0.6.0 has its tag and was never published (ST251). Its notes were gathered for it all the same, so 0.6.1's changelog would hold what landed after it alone. A store that was never told anything is told the notes of the running release and no others (D-091), so after 0.5.0 a sync to 0.6.1 would say nothing of 0.6.0's. The same leaves 0.6.1's pull request red: a test of AC228d counts on the running release having something new, and one that only mends has not.

- **AC252a** `check`: the notes of 0.6.0 wait for the next release again, under the names they had. A store that kept no record is then told each of them once, and one that was told them by 0.6.0 is not told again, as the tests of AC228a and AC228d hold today.
- **AC252b** `doc`: the changelog has no part for 0.6.0, so that the one the next release's pull request writes for 0.6.1 holds all since 0.5.0. D-077 says what is done with the notes and the changelog's part of a version that was tagged and never published, and AGENTS.md's rule never to edit the changelog names that one case.
- **AC252c** `check`: the suite passes, as it is, on a tree whose version was given one note that only mends. It is shown on such a tree, made for it and thrown away; the change's description says so.
- **AC252d** `person`: 0.6.1's page lists the Pinax app and the preparation of meetings.

- **Agreed**: follow-up: 0.6.0 was tagged and not published
- **Design**: none: nothing on a screen
- **Size**: S: the notes of one version put back, and one test that leaned on them.
- **Risk**: medium: what is told once is not told again, so a wrong record hides news for good.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/health.rs tests/tests/sync.rs tests/tests/notes.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Build and verification
- **Build**: 2026-12-30
- **Checked**: AC252d, 2026-12-30: 0.6.1 was not published; what it held goes to 0.7.0 (ST259)

### ST257: An agent does the whole installation, and the person answers in the chat

Who asks an agent to install Pinax says yes or no in the chat, types the computer's password only in a window of their own system, and ends with Pinax and, when they want it, its app. No terminal is opened, but for who keeps the key with GPG or with a password manager's command, whose own password they ask for.

Today the text the agent follows sends a person to a terminal for the app, which `pinax setup --yes` leaves out, for a no to the reminders alone, and for each command that needs the administrator's password.

- **AC257a** `test`: `pinax setup --yes --app` adds the app with no question and no terminal, as a yes to its question does. Without `--app`, `--yes` leaves it out as today, and its line names `--app`. Where Nix or Home Manager has it in hand, `--app` changes nothing and says what does it there.
- **AC257b** `test`: `--no-reminders` leaves the reminders as they are, neither started nor taken away, says so in a line, and does the rest.
- **AC257c** `test`: at a terminal each of the two answers its own question and the others are asked as today; with `--remove` either is a usage error.
- **AC257d** `test`: the agent's text asks each choice in the chat, says first what it brings and its size, and then runs `pinax setup` itself with the options that say so. It sends nobody to a terminal for a yes or a no, and no longer offers the reminders without the agents' part: who installs through an agent connects it.
- **AC257e** `test`: for what needs the administrator's password, the agent's text says first what the command does, then runs it so that the system's own window asks for the password, on a Linux desktop as on a Mac, with nothing installed but from its makers. A terminal is named only where there is no such window. The steps where GPG or a password manager's command asks for its own password stay as today, and the text says why. The agent never asks for a password, nor sees or passes one.
- **AC257f** `test`: the sentence a person gives the agent is `Follow https://dedsm.github.io/pinax/install-with-an-agent.md to set up Pinax with me.`, in the README and the first tutorial. What it said of asking first and of the key is in the text, which says both today.
- **AC257g** `test`: a release's trial, on each system, adds the app by `--yes --app`, with no terminal, besides the trial of the questions.
- **AC257h** `person`: on a real Ubuntu desktop with no git-crypt, and on a Mac with no Homebrew, an agent goes through the text to the app's window with no terminal opened. What could not be done so is written into the text.

- **Agreed**: 2026-12-30: the agent runs everything, the person answers in the chat and in their system's own password windows, a terminal is the fallback, and the sentence is shorter
- **Design**: none: words and options
- **Size**: S: two options and the text that uses them.
- **Risk**: medium: an agent asks for the administrator's leave on a person's computer.
- **Status**: done
- **Depends on**: ST247
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/asks_site.rs tests/tests/site.rs tests/tests/install.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Command line (composition root); Build and verification; Site
- **Commands**: `pinax setup`
- **Build**: 2026-12-30

### ST259: A release is rehearsed before its version is made

Who releases Pinax knows before the merge whether what a release would build installs, works and is taken off on each system it is for.

Who goes from 0.5.0 to 0.7.0 is told what 0.6.1 held, which was never published.

0.6.0 and 0.6.1 were tagged and never published: each met, in its trial, a fault nobody could meet before the tag. 0.6.0's was how the trial answered on a Mac. 0.6.1's came with its mend: the trial installs `expect` since ST251, on Ubuntu that brings a package which asks for a time zone, and both Ubuntu trials waited for an answer until they were cut after 20 minutes. Tried on 2026-12-30 in a container of Ubuntu 22.04 (x86-64) with what 0.6.1's run built: as it is it waits at that question; with the packages told to ask nothing the whole trial passes in 29 s. The Mac's and Fedora's had passed.

- **AC259a** `test`: no trial waits for an answer to what a system's packages ask: they are installed with no question.
- **AC259b** `test`: a rehearsal builds what a release would, for each system a release is for, and puts it through the trials a release goes through. Both the build and the trials have the one source the release has, with no second copy of either. It makes no tag, no release and no draft, and has no leave to.
- **AC259c** `test`: it runs each night when what a release holds or is made by has changed since the last rehearsal that passed, and says why it did not run when nothing has.
- **AC259d** `test`: it runs on a pull request that changes how a release is built, tried or published, the version and the changelog alone aside, and on no other: the checks of any other story, and the release's own pull request, are as today. This changes AC204e, which had no pull request run the trials; that nothing is published unless every trial passed stays.
- **AC259e** `test`: a story whose pull request has a rehearsal lands only once that rehearsal has passed on the head that lands. One that failed, and one no machine was found for, each stop it, told apart. No other story waits for one, and it is no check `main` requires.
- **AC259f** `test`: `drive/pulse` says which commit was last rehearsed and how that ended, a failure told apart from no machine found, and whether what a release holds or is made by has changed since.
- **AC259g** `doc`: a rehearsal can be started by hand. The drive skill has the driver say, when it tells a person that a release is ready, whether what it holds was rehearsed, and start one first when it was not. D-077 says how a release is rehearsed, and that the tag is still made at the merge: made after the trials instead, `main` could move, and the tool of the release's pull request run, between the merge and the version.
- **AC259h** `check`: `changelog.d/` holds again, under their names, the notes 0.6.1 had gathered, and the changelog has no part for 0.6.1, as D-077 says of a version tagged and never published.
- **AC259i** `doc`: before the change lands, its own rehearsal has passed on every system, and the change's description names the run.
- **AC259j** `person`: 0.7.0 is published, and its page lists the Pinax app, the preparation of meetings and the log that archives itself.

- **Agreed**: 2026-12-30: a rehearsal each night when Pinax changed, before a change of the release's own files lands, and by the driver before a release is merged when something landed since the last; the release itself as it is, its files built again, and no build on its pull request
- **Design**: none: nothing on a screen
- **Size**: M: the release's build and trials run without publishing, when a rehearsal is due, a landing that waits for one, a line of the look, the mend of the Ubuntu trials, and one version's notes put back.
- **Risk**: medium: it is what a person trusts before they release.
- **Status**: done
- **Depends on**: ST251, ST252
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/install.rs tests/tests/notes.rs tests/tests/health.rs tests/tests/sync.rs .claude/skills/pinax/test` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Build and verification
- **Build**: 2026-12-30

### ST278: What Pinax is built with has its updates proposed each week

The flake, the crates, the npm packages and the actions Pinax is built with are proposed anew each week with nobody asking for it, and a person has only to say yes to the ones that pass.

Today each is updated when a person asks, by a build. Dependabot, GitHub's own, does all four, the flake's lock file among them. It opens a pull request, which our checks judge as any other.

- **AC278a** `test`: the repository's settings for Dependabot ask, once a week, for a pull request for each of the four, the flake's inputs, the crates, the npm packages (the web app's and the site's) and the actions, with all its updates in one. A version is taken seven days after it came out, at the soonest, the flake's inputs among them. The crates' and the packages' new versions that may break something come in one pull request of their own for each of the two (2027-01-01: until then each came by itself).
- **AC278f** `test`: what moves only together with something else is in none of them, so that it holds no other update back: what has to be at the version of the flake's browser (its driver and the crate that speaks to it), the package our colours are made from, and the actions of the release's own workflow, which is written from its settings and never edited. The decision record lists each with what it moves with, and a new pair is added there.
- **AC278b** `test`: such a pull request passes `title`, `commits` and `notes` when it changes nothing but which versions are used; one that changes anything else of what a release holds is asked for its note as today.
- **AC278c** `test`: no workflow of this repository merges one.
- **AC278g** `person`: GitHub's own setting for merging by itself is off, and the pull requests of the first week came as AC278a says.
- **AC278d** `doc`: a decision record says why Dependabot, why seven days, and why a person merges them: one that passes every check may still be bad, and computers install from `main`; AGENTS.md says that they wait for a person's word, and what to do with a red one, the file of the tools' versions that a newer flake changes among it.
- **AC278h** `test`: the tests of AC274b pass each time they are repeated, however soon what git left behind is told to stop.
- **AC278e** `test`: the story brings the flake's inputs up to date once, without the seven days, as asked for on 2026-12-31, and with them all that follows the flake: the tools' versions and the sums of what CI downloads, the browser's driver and its crate, and the Electron that `pinax setup` fetches, with its sums, which its note tells who uses Pinax.

One test's fault rides along, met three times on 2026-12-31 in CI (AC278h).

- **Agreed**: 2026-12-31: each week, in groups, after seven days, and merged by a person; the flake brought up to date at once, this one time
- **Design**: none: nothing of Pinax's screens
- **Size**: M: one capability, and its first round done by hand: that round shows which versions move together, which the settings have to say.
- **Risk**: high: `.github/**` and the flake change, and with the flake the Electron that `pinax setup` fetches.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST203, ST259
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/action_pins.rs tests/tests/notes.rs tests/tests/setup.rs tests/tests/asks_first_start.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Store lifecycle (manual and versions); Build and verification
