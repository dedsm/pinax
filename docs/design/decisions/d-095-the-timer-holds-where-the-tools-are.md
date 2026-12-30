---
status: accepted
date: 2026-12-30
---

# D-095: The timer `pinax setup` starts holds where the tools are

## Context

systemd and launchd start a program with a `PATH` of their own, not the one a person's shell files set. Tried on 2026-12-30 in a clean Ubuntu 24.04 with no Nix, its own systemd running the timer that `pinax setup` wrote, with one tool at a time
moved to a folder that only `~/.profile` puts on `PATH`:

- With git moved, the day's reminder was lost: it said that git is not on this machine and that the commit gate is not installed, and nothing of the inbox that waited, which `pinax health` in a terminal said.
- With git-crypt or gpg moved, the reminder came whole. A reminder runs git, which runs git-crypt by the full path in the store's filter, and it never runs gpg.

Tried again there with what is decided here: with git moved, and with all three, the reminder came whole. A timer from before, with git moved, said that it does not find git and to run `pinax setup`; once that was run, the reminder came whole.

launchd looks in `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin` alone, so on a Mac what Homebrew installs is out of its reach. That is read in its manual, and was not tried.

## Decision

1. **`pinax setup` writes in the timer's own files the folders in which its terminal finds git, git-crypt and gpg**, then the system's, as the `PATH` of what the timer runs. It does so only when one of the tools is in none of the folders the system's timer looks in. So most timers on Linux stay as they were, and so does
   one of a Pinax that Nix built, which has its tools.
2. **Those folders alone, not the terminal's whole `PATH`.** Two terminals seldom have the same one, and `setup` would find its timer out of date in each.
3. **A reminder that finds no git says so in place of the rest**, with what puts it right: `pinax setup`, in a terminal that finds it. So does who has a timer from before learn of it. It says so at each slot, whatever `notify.repeat` is, as when it fails.
4. **A git-crypt that is gone from where the store's filter names it is named**, in the line that said until now that the store is locked, wherever that line is shown.

The timer's files are no configuration of Pinax's: `setup` writes them, and writes them again. So D-093 stands, and no path of a program is in `pinax.toml` or `local.toml`.

## Rejected

- **Asking the person's shell at each run**, as the app does at its start (D-092): a whole shell started every 15 minutes, or a second way to do it in Rust, for folders that change once in years. It would find a tool that moved with no `setup` run again; the reminder says it instead.
- **A list of the folders where Homebrew and others install**, built into Pinax: it would be wrong for who installs elsewhere, and is not what the terminal finds.
- **The tools' variables (`PINAX_GIT` and the like) in the timer's files**: the folder of the program a variable names does it, but for a program of another name, which nobody is known to have. The reminder then says that it finds no git.

## Costs

What git itself starts, such as a helper that keeps a password, is found when it is in one of those folders or the system's, and not elsewhere. After a tool moves, `pinax setup` is run again.

## Reversal

If reminders came to need programs that live in many places, the shell would be asked, by the way the app has.
