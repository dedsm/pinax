---
status: accepted
date: 2026-12-30
---

# D-094: How `pinax setup` puts the app in a home

## Context

D-089 has `pinax setup` add the app for who installed Pinax without Nix, from Electron's makers' release and against a sum of the build. What was found on 2026-12-30, in the three
archives of Electron 45.8.2 that Pinax has a release for:

- The makers' `SHASUMS256.txt` has the sums that were worked out here of what was downloaded: 124, 125 and 121 MB, about 290 MB unpacked.
- Each is a zip of deflated files. Linux's has them at its root; a Mac's is `Electron.app`, with links in it that a copy must keep.
- `Electron.app` holds no seal of its files (`_CodeSignature`), so a change of its name, or files beside its own, breaks none. curl puts no mark of quarantine on what it fetches.
- Electron opens what is in `resources/app` when its own program is started, so the app needs no command of its own to start it.
- Ubuntu's rule on sandboxes is in one file that anyone can read, `/proc/sys/kernel/apparmor_restrict_unprivileged_userns`, and a profile is given to a program by its path.

## Decision

1. **The app in a home is Electron itself, with the app's few files in its resources**: `pinax-app` in `~/.local/share` and an entry in the menu on Linux, `Pinax.app` in `~/Applications` on a Mac. The entry names Electron's program and no argument, so none
   takes its sandbox away.
2. **What is the app's own is declared once, in `app/setup/`**, which `pinax setup` and the Home Manager module both read: Electron's version with each archive's sum and length, the entry, the names a Mac shows, and the icon, for a Mac as an `.icns` that a flake's check draws
   again and compares. The flake's Electron has to be of that version, so the tests start the one that is fetched.
3. **It is put together beside its place and then takes it**, in one rename, once the sum was right and all of it was written. What fails leaves what was there, and nothing of its own. The sum is worked out from the file before any of it is unpacked.
4. **`installed.json`, in Electron's resources, has the mark of who wrote it and Electron's version**, as an agent's manifest has its own (D-078). It says whether an update has to fetch. The app's files are compared with what this Pinax writes, and need no fetch.
5. **Adding the app is an offer, and the rest of `setup` is not**: `--yes` and a run with no terminal pass it over, say how it is added, and end as they did before there was one. `--app` is a yes to it given beforehand (2026-12-30): an agent asks in the chat, and runs the command with the answer.
6. **It is not offered where Nix built this Pinax, nor where a folder or a timer bears Home Manager's mark.** The first is a fact the binary has (`PINAX_BAKED_GIT`, by which `pinax sync` already tells who installed with Nix, D-091): the makers' Electron does not start on NixOS, and the module has the app.
   The second is a home whose module does that work, with another Pinax beside it.
7. **On an Ubuntu the leave is given by the path of the app's program in the home**, which stays the same through updates, so point 5 of D-089 holds as it was written, and not as D-092 had to amend it for Nix. `pinax setup` prints the command and never runs it. An agent that installs Pinax with a person runs it once they agreed, and the system's own window asks for the password (2026-12-30). The leave goes to that path, and the person can write there: a program that already runs as them can put
   another in its place, which may then start a sandbox as the app does, a thing Ubuntu otherwise keeps from it. A program elsewhere gets nothing. The guide and the agent's text say so beside the command, as the Home Manager's profile says its own limit (D-092). A place only the administrator can write would need a password to add the app and at each update.
8. **A new port, `Electron`, and its adapter, `crates/pinax-electron`**, as D-089 said: it runs curl, by https alone and giving up on a download that stalls for a minute, works out the sum and unpacks. The archive is read by the crate `zip`, which the tests' browser library has in the lock file already. It has `deflate` alone of its default features: the others read archives pressed or locked in ways that Electron's are not.
   The port for a home, `PersonHome`, gains three things: to take a folder away whole, to rename one, and to say where a path really is, for the profile.

What of the map changes: Store lifecycle gains the surface `app`, the port `Electron` and, to read, App by its surface `files`, as D-089 said; App owns what `app/setup/` declares, and publishes the files of it that are written in a home or say what is fetched; the adapter is a context;
the file system adapter uses the app's places in a home and, to read, the system's two files on sandboxes; and Build and verification uses the makers' release, for the dev shell.

## Rejected

- **Electron in one folder and the app in another, with a command that starts one on the other**: a third file, and an argument on Electron's command line, where the one that takes its sandbox away would go too.
- **A folder named by Electron's version**: the leave an Ubuntu was given would end with each update.
- **`unzip`, `ditto` or `bsdtar`**: programs that a computer may not have. What was put to a person was curl alone.
- **To fetch the makers' `SHASUMS256.txt` and compare**: it comes from where the archive does, so it says nothing that https did not.
- **The crates that read desktop entries**: they parse and find them; ours is one short file, filled in at two places. Its two escapes are the ones the Desktop Entry Specification gives for `Exec`.

## Costs

A release of Pinax carries about 40 KB more, and has to be made for a newer Electron. The dev shell of every CI job on Linux fetches the makers' archive too, 124 MB more in each: the step that enters the shell took 30 to 56 seconds in the six shares with it, where it took 25 to 52 in those of the change before. The tests that add the app unpack it each time, two to three seconds of a processor each.

**No check runs what is fetched.** The tests start the app's files as `setup` wrote them on the flake's Electron of the same version, since the makers' own is made for a system with its libraries in the usual places. Nor does any run on a Mac while CI has none: what is written there is tested on Linux, on a home in memory.

## Reversal

If Electron's makers gave a package that a home can take, or if the leave could be given to a program by who made it, the parts of this that stand in for either go.
