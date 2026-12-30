# EP23: Pinax is an app a person launches

Pinax's screens are opened by a command that prints an address, to be copied into a browser, once. A person without a terminal at hand, or without the habit of one, does not get that far. This epic gives them an app: picked from a menu, with a window and an icon of its own, for whoever wants it.

## When it is done

A person picks Pinax from the menu of their computer and sees their day. Who does not want the app has everything as before, and downloads nothing for it.

## Acceptance criteria

- **AC1** `check`: the app holds none of Pinax's logic: it starts `pinax web`, shows what that serves, and stops it.

## Reference

D-089 (what the app is made of, and why it is optional). The glossary's `pinax web` and `pinax setup`; D-043 (who may ask the server), D-078 (what `setup` and the module write), D-080 (what is taken off).

## Stories

### ST224: The Pinax app opens the store in a window of its own, and Home Manager installs it

With `programs.pinax.app.enable`, a person has Pinax in their menu: one window with every screen of `pinax web`, no address to copy, and the keys a browser keeps for itself reach the session.

- **AC224a** `test`: started, the app runs the installed `pinax web` and shows the store's day in its window, with no key or address to be seen. The store is the one a bare `pinax` reaches.
- **AC224b** `test`: started while it is open, it brings its window to the front and starts nothing.
- **AC224c** `test`: its window closed, `pinax web` is interrupted as by Ctrl+C, so a change under way is made or refused first, and nothing of the app runs on. Sessions go on.
- **AC224d** `test`: when `pinax` is not found, or ends before it says its address or while the window is open, the window says so in words, with what `pinax` said and a button, `Start it again`. It is never blank and never closes by itself once it is open.
- **AC224e** `test`: it shows no page but those of that address. A link to another opens in the person's browser, when it is `http`, `https` or `mailto`, and nothing else does. A page of it has no way to the computer but what a browser gives: no access to files or programs, the engine's sandbox asked for, and every permission asked for refused but the clipboard's, which a session's copy and paste need.
- **AC224f** `test`: it writes no word of the store on the disk: no cache, history, cookie or stored page is there after it was closed, and what it keeps is the size and the place of its window.
- **AC224g** `test`: while a session's screen has the focus, Ctrl with T, N, W, L and R, and with Shift and N, reach the program. Elsewhere Ctrl+W closes the window, Ctrl+R loads the page again, Ctrl with plus, minus and 0 change its size. On a Mac Cmd does this, and copies, pastes, undoes and quits as in any app.
- **AC224h** `check`: `programs.pinax.app.enable` of the Home Manager module, off unless set, puts the app and its entry in the menu, named `Pinax`, with its icon; off, nothing of it or of Electron is in the generation. The app starts the `pinax` of the module.
- **AC224j** `check`: nothing that Pinax installs starts the app with its engine's sandbox off, whatever the system.
- **AC224k** `doc`: the site says what the app is and how the module gives it, and what to do on an Ubuntu, where no window opens until leave is given to its sandbox; the text an agent installs from has it too; the glossary has the option, what the app says and its keys.
- **AC224m** `test`: `store` in this machine's `local.toml` says where the store is, for every command and the app; `PINAX_DIR`, when set, overrides it, and `--store` both. A file that cannot say it is refused, never passed over for `~/pinax`. `fetch_timeout` stands there too.
- **AC224l** `person`: used on Linux and on a Mac for a day, with a session in it; on Linux its engine says that its sandbox is on.

- **Size**: M: one small program with one job, and the option that installs it; what keeps the store's words off the disk and other pages out is most of it.
- **Risk**: high: it is a second program that shows the store in the clear, and a new language and tool of the build.
- **Agreed**: 2026-12-30, D-089
- **Status**: done
- **Depends on**: ST222, ST223
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/app.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Web app (the browser's side); Build and verification; Site
- **Design**: app-icon.png, approved 2026-12-30
- **Owed**: AC224l

### ST225: `pinax setup` offers the app to who installed Pinax without Nix

`pinax setup` asks whether to add the app, says how large it is, and on a yes fetches it and puts it in the menu, on Linux and on a Mac.

- **AC225a** `test`: after its two questions, `pinax setup` asks a third: `Add the Pinax app to your menu? It downloads about <n> MB.` A no changes nothing and is asked again the next time. `--yes` does not add the app, and says in a line how it is added; it brings one that is there up to date. The help of `--yes` says both. Where Home Manager installed Pinax it is not asked.
- **AC225b** `test`: it fetches Electron from its makers' release, of the version and with the sum this Pinax was built with, and refuses anything else, leaving nothing behind. No other command of Pinax fetches it. It is fetched by curl, which `PINAX_CURL` names as `PINAX_GIT` names git; the sum is the build's whatever that is. With no network it says so, and the rest of `setup` stands.
- **AC225c** `test`: the app is in the person's home and needs no password, with an entry in the menu on Linux and in `Applications` of the home on a Mac, and starts the `pinax` that wrote it.
- **AC225d** `test`: `pinax setup` run again after an update brings the app to what this Pinax wants, fetching only when Electron's version changed. `pinax setup --remove` and `pinax uninstall` take it away, all of it, and say so.
- **AC225e** `person`: on a Linux that lets no program start a sandbox without the administrator's leave, as Ubuntu since 23.10, the app is not run without its sandbox, and no window opens: `setup` says so before it asks, and prints after it the one command, for the person to run, that gives leave to this program alone.
- **AC225f** `test`: what a trial of a release does has the app added by its question, found in its place with its entry in the menu, and taken off with nothing left. It is not started there: those machines have no screen.
- **AC225g** `doc`: the README, the first tutorial and the text an agent installs from have the app as a choice, with its size and what it asks of an Ubuntu; an agent runs `setup` with `--yes`, and who wants the app runs `pinax setup` in a terminal and answers it, which the text says.
- **AC225h** `person`: installed from a release on a Mac, it opens with no warning; and on an Ubuntu with a desktop.

- **Size**: M: one more thing `setup` writes, brings up to date and takes away, on two systems.
- **Risk**: high: it fetches and runs a large program of others', and the sum is all that says it is theirs.
- **Agreed**: 2026-12-30, D-089
- **Status**: done
- **Depends on**: ST222, ST224
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/install.rs tests/tests/asks_site.rs tests/tests/site.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Store lifecycle (manual and versions); File system adapter; Command line (composition root); Build and verification; Site
- **Commands**: `pinax setup`, `pinax uninstall`
- **Build**: 2026-12-30

### ST238: The app's first start makes a store with no terminal

Who installs the app and has no store yet is led through making one or opening theirs, in the app.

- **AC238a** `test`: the app opened with no store offers to make one or to open one that is there, and each goes to its end with nothing typed in a terminal.
- **AC238b** `test`: a new store is made with a GPG key the person has or with a key of its own, as `pinax init` makes it. With a key of its own, the app writes the copy of it where the person says, checks that the copy is whole, and says that without it nobody opens the store on another computer; until that is done or refused in so many words, the store is not shown as ready.
- **AC238c** `test`: a store that is there is opened from its address, as `pinax clone` does, with the person's GPG key or with the key file, which the app asks for; a key that does not open it is said to be the wrong one, and another can be given.
- **AC238d** `doc`: a remote for a new store is not asked for: the app says that the pages are on this computer alone until one is added, and names the guide that says how.

- **Agreed**: 2026-12-30: an app a person without expertise can use; its screens are still to be drawn and approved
- **Design**: none: not drawn yet, which its open decision holds it for
- **Size**: M: what `pinax init` and `pinax clone` take, on screens of their own.
- **Risk**: high: it makes the only key of a store.
- **Status**: open
- **Depends on**: ST225
- **Open decisions**: the screens, drawn and approved; their pictures then take the place of `none` in the Design field, before this decision is closed
- **Done when**: `scripts/dev test tests/tests/app.rs tests/tests/init.rs tests/tests/clone.rs` passes, then `scripts/dev check`
- **Contexts**: App; Store lifecycle (manual and versions); Web; Web app (the browser's side); Command line (composition root)
