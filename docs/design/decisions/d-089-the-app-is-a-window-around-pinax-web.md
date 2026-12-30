---
status: accepted, amended by D-092 (point 5: on an Ubuntu the leave is by the name of Electron's folder)
date: 2026-12-30
---

# D-089: The app is a window around `pinax web`, and optional

## Context

`pinax web` prints an address to be copied into a browser, once. That asks for a terminal, and a browser keeps keys for
itself that a session's screen needs. An app to launch was asked for on 2026-12-29, also for who has no habit of a terminal.

Tried that day on one Linux machine, over a throwaway store:

- **Electron 45.8.2**: 24 lines start `pinax web`, read its address and show it. The page was up in 0.3 s; Ctrl with T, N,
  L, R and W reached it; `pinax web` ended with the app. Its makers' archive for Linux is 124 MB.
- **WebKitGTK 2.54.3**, the engine Tauri uses on Linux: the day looked right, in 0.4 s, and the same keys reached it. A
  session was not tried in it.
- **A window of an installed Chromium** (`--app`): the same keys reached the page.

## Decision

1. **The app is Electron around `pinax web`**, and holds nothing of Pinax: it starts the program, shows what it serves and
   stops it. It is a part of its own in the declaration, that reads no context.
2. **It is optional**, and what is installed without it is what was before. The Home Manager module has an option for it,
   off; `pinax setup` asks, and says its size first. `--yes`, which is given where nobody can answer, does not add it unless `--app` is there too (2026-12-30), and
   keeps one that is there up to date.
3. **It uses the programs that are installed**: `pinax`, git and git-crypt are not brought along.
4. **Nothing of the store is kept on the disk by it.** A browser's cache would hold pages of an encrypted store in the clear.
5. **It is never run without its sandbox.** Where the system asks the administrator's leave for one, the person gives it to
   this program alone, or goes on without the app. That holds for all that Pinax installs. The tests alone give Electron its
   own argument to start without: they run inside the check's sandbox, which lets nothing in it start another. No line of
   the app knows of it.
6. **Electron comes from nixpkgs, or from its makers' release checked against the sum Pinax was built with.**

What of the map changes. The app is a context of its own, `App`, an interface, in `app/**`: it uses Electron and starts
`pinax`, and reads no context. Store lifecycle alone reads it, by its surface `files`: the app's own few files are in the
`pinax` binary, as the web app's are, so that only Electron is fetched. Build and verification packs it for the Home Manager
module, and Acceptance tests start it: both gain Electron among what they use. Store lifecycle
owns what `setup` puts in the home for it, brings up to date and takes away, as it does for the agents' folders (D-078), and
asks for Electron by a port of its own, whose adapter is new and runs curl, which the install script needs already: one
address, one sum, both of the build, and nothing replaces either. `PINAX_CURL` names the program, as `PINAX_GIT` does git's.
The tests have the makers' own archive from the flake, and a stand-in for curl that hands it over, or a spoilt one. The file system adapter gains the menu's entry and the Mac's
`Applications` of the home. The declaration follows in the stories that build it.

## Rejected

- **Tauri**: Rust and a few megabytes, but it shows the page in the system's engine, another on Linux and on a Mac, where
  every test of the web app is made in Chromium. Two engines more would have to be kept right, and none of our tests is made in
  them. Its makers' own documentation names slow terminals on Linux. The case was weighed on 2026-12-29 with both
  measured, that a session had been tried in neither, that Tauri is all Rust and smaller, and the offer of both windows to
  type in first; decided the same day: Electron.
- **A window of the person's own browser**, weighed that day before the other two: nothing to fetch, but only with a browser of Chromium's kind, so that the app
  would be there for some and not for others, or be two things.
- **One download with git, git-crypt and hc in it**: the store's settings and the agent need these outside the app too, so
  that it would have to install them, and each fault of theirs would be a release of Pinax's.

## Costs

A second language's program to keep, small; 124 MB for who takes it; a newer Electron is to be taken often, since it is a
browser. Without Nix that comes with a release of Pinax.

## Reversal

If the web app came to be tested in the systems' own engines, Tauri would do the same for less.
