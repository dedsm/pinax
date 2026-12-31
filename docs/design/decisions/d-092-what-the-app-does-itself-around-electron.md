---
status: accepted, amended by D-102 (the two windows its page may ask for) and D-108 (its start again after an update)
date: 2026-12-30
---

# D-092: What the app does itself around Electron, and how it is tested

## Context

D-089 has the app be Electron around `pinax web`, with nothing of the store kept on the disk. Built on 2026-12-30 with
Electron 45.8.2 on Linux, over throwaway stores, it met these:

- **A program started from a menu has not a terminal's variables.** `PINAX_DIR` and `PATH` are set in the files a shell
  reads, so the app would open another store than `pinax` does in a terminal, or find no agent.
- **Electron writes in the app's folder whatever the page's own storage is.** With the page held in memory it still wrote
  some twenty files (caches, cookies, preferences, the network's state), a few of them after the app's last line of code,
  by processes that end later than it.
- **Electron asks other computers for things**: a spelling dictionary, at the first start.
- **A window opens a few pixels larger than it was asked for** on Linux, with a window manager and without. One whose
  size is kept as it is drawn grows at each start.
- **A window that starts hidden is now and then never said to be ready**: about once in 170 starts, with a debugger attached.

## Decision

1. **The person's shell is asked once, at each start, for the variables a terminal has**, and `pinax web` is started directly with them. The shell is started as a terminal starts it (`$SHELL -l -i -c`): zsh reads `.zshrc`, and most a
   `.bashrc`, only then. As soon as it has said them it is hung up on, with what its files left running, as when a terminal closes. One that says nothing in ten seconds is passed over. Decided on 2026-12-30, after four rounds of review had each found a way in
   which a shell between the app and Pinax held one of them: what other apps do is done here too. Zed does this, and says so in its documentation (https://zed.dev/docs/environment). A `PINAX_DIR` those files set still names the store, over `local.toml`'s (D-093).
2. **The app's folder is emptied but for the window's file** as the app starts and as it ends. At the end every other process of
   the app is killed first, so that none writes after, and the app leaves at once.
3. **The engine resolves no name and uses no proxy**: `127.0.0.1` alone is reached.
4. **The app keeps the window's size and place itself**, as the size asked for and what a person changed since.
5. **The window shows a page of its own at once**, `Pinax is starting`, and is shown when that is ready or has loaded, whichever is said first.
6. **The tests start the app on a virtual screen** (Xvfb), with a window manager (openbox) and real keys (xdotool), and read its page through the
   debugger Electron offers, as they read any page (D-058). They run on Linux alone; what a Mac's menu has is asked of the menu, made as on a Mac.
7. **On an Ubuntu the leave to make a sandbox is given by the name of Electron's folder in Nix's store**, of any version, since the whole path changes with each update and the app would then not open. This amends point 5 of D-089,
   "to this program alone": whoever may build with Nix on that computer can give another program that name. The site and the agent's text say so.

## Rejected

- **A library for the window's size** (npm's `electron-window-state`): its last version is of 2018-11-25, with two packages under it, and it
  keeps the size as drawn, so the window would grow. The newer ones on the npm
  registry (`@electron-boot/window-state` 3.0.20, `@elarcis/electron-window-state` 5.1.1) are the same code: they keep what `getBounds()` says, the size as drawn, and give it back as the size asked for. That is
  read in their code on 2026-12-30, and the window's growth from it follows from what was measured above; it was not measured with them.
- **An option of Electron for it**: 45.8.2 has none.
- **Electron without a screen** (its `headless` platform): it has no menu and no keys, which is what half of the tests are of.
- **Playwright's own way to start Electron**: the Rust library the tests use (D-058) names it and does not have it.
- **A library for the shell's variables** (npm's `shell-env` 4.0.3, by whose way this is done): it waits until all that the shell started has let go of its output, with no limit, so a program left running by the person's files
  holds the app for as long as it runs, and does not open, which a test here refuses. That is read in its code, and in that of execa, which it runs the shell with; it was not tried. Decided on 2026-12-30, with what each choice gives up at hand: our own code is kept for this case.
- **Programs' paths written in Pinax's settings by `pinax setup`**: turned down that day. Each rebuild would change them.
- **Reading `PINAX_DIR` from a file of the app's**: a second place that says where the store is.

## Costs

A slow shell is waited for, ten seconds at most. Pinax may then find no agent, and a store that only a `PINAX_DIR` of the shell's files names is not the one opened, which the window does not say: a store named by `store` in `local.toml` is found then too. When the shell does say a `PINAX_DIR`, that overrides the file, as everywhere (D-093). A person's proxy is not used, which nothing on `127.0.0.1` needs. CI's Linux jobs fetch Electron, Xvfb, openbox and xdotool
with the dev shell: that step took 48 s on average in this change's first run, about 8 s more than in the eight runs before, in each of six jobs that run at once. **No check
builds the Mac's app**, and none runs it: its steps were run once, on Linux, on 2026-12-30. It is built for the first time on the Mac of whoever turns it on.

## Reversal

If Electron came to keep a window's place itself, or to run with no folder, the app's own code for that goes.
