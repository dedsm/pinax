---
status: accepted, amended by D-103 (the first start brings a store too, and a page is given the bytes of a file), D-104 (it connects the agents and the reminders once there is a store), D-107 (one screen asks it all, and nobody is asked for a name) and D-108 (its page may ask the app to start again after an update)
date: 2026-12-31
---

# D-102: The first start is the web app's, and the app lends it two windows

Amends D-092, under which a page of the app reaches nothing of the computer, D-018, under which no listing of gpg's is parsed, and point 8 of D-056.

## Context

A store is made on the web app's screens, in the Pinax app or in a browser, with nothing typed in a terminal. Those screens ask for a folder and for a place to save a file. A page of a browser
is never told a path: its own pickers (`<input type="file">`, `showDirectoryPicker`) hand over what a file holds, not where it is, and Pinax's server needs the path. In the app, Electron has the
system's own windows, and a page there reached nothing of the computer (D-092). A store that comes into being while `pinax web` runs is also new: until now a run had one store from its start to its end, or none.

## Decision

1. **One set of screens**, a feature of the web app as the others are (D-075, D-079). What they ask is answered only while there is no store; the copy of a key only in the run that made a store with a key file. The
   door, the key and the token of the run stay as they are, and the page goes on in the store that was just made.
2. **`pinax web` reads its store again once one is made.** It ends what it served without one and serves the store at the same address, with the same token. Each half has one store or none, so nothing
   else in the web app has to ask whether a store came while it ran.
3. **The app lends its page two windows of the system**: one for a folder, one for where to save a file. A preload script gives the page two functions, and each gives back a path or nothing. The second is told the file's name, which Pinax declares once, and takes no folder with it. The app
   answers them for the page of its own `pinax web` in the window's own frame alone. What the windows are called and where they open is the app's. In a browser the functions are not there, and
   the place is typed.
4. **The line that installs a missing program is chosen by the installer that is there** (apt, dnf, pacman, zypper, apk; Homebrew on a Mac), not by the name of the system: a system made from another has its
   installer. Where none of them is, the screen says so and leads to the site's guide.
5. **On a Mac the app puts the two folders Homebrew uses first on the `PATH` it starts `pinax web` with**, unless they are on it, as Homebrew does in a shell: behind `/usr/bin`, Apple's stand-in for git would be met before the git it brought. The variables were asked for as the app started (D-092), before what the screen waits for was installed.
6. **gpg's listing of the secret keys is parsed**, by its adapter, in a second method of the Keyring port (`keys_here`). The first start offers a GPG key only when there is one, and names it, which no command of git-crypt's does. A key is offered when the part of it that GnuPG would encrypt to has its secret half here, or on a card. That is the newest of its parts that
   encrypt and are neither expired, revoked nor dated later than now, whatever the others have (D-042). So the gpg adapter uses the system clock, which the declaration names: gpg judges by that clock, and not by the one a run is given. With that half
   elsewhere git-crypt would lock the store's key to it all the same, and nothing here would open the store. A store that is locked already is asked about otherwise (D-103): the key it is locked to is offered when any part of it that encrypts and may be used is here, since it may have been locked before the newest was made. gpg's `--with-colons` is its format for programs; the crates that read it (`gpgme`) bring the C library GPGME, which who installs Pinax may not have. `--gpg-key` still goes to git-crypt as given (D-018).
7. **Pinax writes the copy of the key itself**, in the git-crypt adapter, and does not run `git-crypt export-key`. The screens approved on 2026-12-30 say why a copy could not be saved, as that no room is left on the stick. git-crypt 0.8.0 says of a full disk `unable to write key file` and no more, and writes over a file that is there without a word. The
   copy is the same bytes. It is refused inside the store itself, where `.git-crypt/` would commit it in the clear. That git-crypt's own command is not used, because of these two cases (a disk that is full, and a file that is there already), was agreed on 2026-12-31.
8. **What makes the store to its end is Store lifecycle's** (`first_start`): which place is fit, that the name comes before the first commit and the settings after it, and that a step that fails takes away what was made. The command line hands it the steps, as it does for `init`.
9. **The bundle's warning is at 1600 kB**, up from 1400 (D-056): the app is about 1480 kB with these screens.

## Rejected

- **A page of the app's own for the first start.** `pinax web` in a browser would have none, and an agent that installs Pinax opens that.
- **A path given back by a browser's own pickers.** There is none to give.
- **Asking the page to say a window's title or its first folder.** Whatever ran in the page could then word a window of the system's.
- **The system known by `/etc/os-release`.** It needs a list of names, and each system made from another is missing from it.
- **`git-crypt export-key`, and the free room asked of the system when it fails.** Two programs' answers would be put together to guess at what one write says.
- **A new start of `pinax web` once the store is made.** The page would lose its address and its token, and the app would have to know why it ended.

## Costs

The app's page now reaches two functions more than a browser's. One that ran another's code could open these windows, and would learn a path only when the person chose one. On Linux, in the window for a folder, Enter after a
typed path shuts it with nothing chosen, as Electron 45.8.2 has it: its button `Open` takes the path. The Mac's part is run by nobody here, as in D-092.

## Reversal

A browser that gives a page the path of a folder a person chose. Then the app's two functions go.
