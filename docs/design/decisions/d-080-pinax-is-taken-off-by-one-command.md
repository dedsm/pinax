---
status: accepted
date: 2026-12-27
---

# D-080: Pinax is taken off by one command of its own

Follows D-077 (how it is installed) and D-078 (what `pinax setup` writes).

## Context

On 2026-12-27 0.2.0 was installed in clean systems by its install script and taken off by hand. `pinax setup --remove` takes away what `setup` wrote, and nothing takes off the program. The script leaves `pinax` in
`~/.local/bin`, a folder of notes, `~/.config/pinax-cli`, a file of fish's, and a line in each file a shell reads at its start. Once the folder is gone that line prints an error in every new terminal. That one
command takes all of it away was asked for on that day.

## Decision

1. **`pinax uninstall` does it**, with one question for all of it: what `pinax setup --remove` does, Pinax's record of the reminders shown, and what the install script wrote, the program last.
2. **It takes off only what the script put there.** The script's receipt says in which folder it put `pinax`, and the Pinax that runs has to be that file. Any other, as Nix's or one copied there by hand, is told that whatever installed it takes it off.
3. **What the script writes is known in one place**, `crates/pinax-lifecycle/src/uninstall.rs`: the receipt, the two files the shells read, the line and the files it is put in, `ZDOTDIR` and `XDG_CONFIG_HOME` followed as the script follows them. It is
   read from the script cargo-dist 0.34.0 writes, and the tests install with the one the flake's cargo-dist writes, so that another version that writes otherwise fails them.
4. **Setup's own goes first, and whatever of it does not go stops the rest**, so that the same command can be run again. When one of the last steps fails, the receipt is put back, since without it the next run would take Pinax for one the script did not put there. What is another's is left, named, and stops nothing. The exit is then 0, where `pinax setup --remove` has 1: that command was asked
   for those folders, and this one for Pinax.
5. **No store is touched, its hooks included.** They are in the store's repository, and with them it goes on as it was once Pinax is installed again. The command names their files, for who goes on with git alone.
6. **The declaration follows.** Store lifecycle owns what the install script leaves and what is taken away of it, in the new part `uninstall` of its surface. It reads and writes them by the port `PersonHome`, which it has. The record of the reminders
   shown is forgotten by its own port, `NotifyLedger`, in Attention. No context gains a read. The file system adapter gains uses, which the declaration names: the files a shell reads at its start, the script's notes and the program, in the home or where the person keeps them. So does the build: docker, for the trials of a release (D-077). The CLI asks one question more.

## Rejected

- **axoupdater, the library of cargo-dist's makers that reads the receipt**: 0.10.3 is an updater, with what asks for releases and fetches them, for one field of a JSON file. Its check that the receipt is for the program that runs follows every link, so
  a `pinax` in that folder that is a link to Nix's is not told from the script's own, and it reads the environment itself, which here the composition root alone does.
- **An uninstaller of cargo-dist's**: 0.34.0 has none, in its commands or in the script it writes.
- **A second script to fetch and run**: Pinax is on the machine already, and knows what `setup` wrote and in which state it is.
- **Removing the whole folders**: fish's and the one of notes may hold files of another's. Each file is taken away by its name, and a folder only when that leaves it empty.
- **Leaving the empty folder of a program, `~/.local/bin`, out of the home too**: other programs are put there, and an empty one harms nothing. It stays.
- **Taking the hooks out of the store**: a store may be on this machine for another Pinax, and a command that promises to change no store would.

## Costs

A new version of cargo-dist may write other files, which the tests then show and this file has to follow. A person who changes `XDG_CONFIG_HOME` after installing is told that the script did not put Pinax there.

## Reversal

cargo-dist writes an uninstaller: then what is point 3 here is its own, and the command keeps the rest.
