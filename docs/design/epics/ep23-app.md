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

Who installs the app and has no store yet makes one in the app, and knows at the end what opens it and where it is.

The screens are the approved ones, words included, but for the first one's row `Open a brain you have`, which comes with ST263; a store is called a brain there, as people call it. They are the web app's, so `pinax web` with no store shows them in a browser too. That is where a person chooses their password when an agent installs Pinax for them.

- **AC238a** `test`: the app, or `pinax web`, opened with no store shows the first start, and from there a store is made to its end with nothing typed in a terminal. What it makes is what `pinax init` makes, with its first commit made. Then the day opens.
- **AC238b** `test`: where it is kept is asked with the place the settings name, or `~/pinax`, filled in. A folder with files in it is said to be so and left as it is. When another place is chosen it is written to this computer's settings, so every command finds the store, and what else is in them stays as it was, comments included. Settings that cannot be written are told before the store is made. `pinax uninstall` leaves that file as today, and no longer says that the person wrote it. In the app a folder can be chosen in the system's own window; in a browser it is typed.
- **AC238c** `test`: what opens it is asked after that: a password, chosen beforehand; the GPG key that is here, named, offered only when there is one; or a key file. Each says what it asks for on another computer.
- **AC238d** `test`: the password is six words from Pinax, which can be copied and changed for others, or one of the person's own, typed twice. Two that differ are said to, and nothing is made until they are the same. A weak one is warned of once, in the words approved, and taken.
- **AC238e** `test`: with a key file, a copy of the key is saved where the person says and read back. A copy that is whole, one that is still on this computer, one that could not be written and one that is not the same are each told, and the person may go on without one.
- **AC238f** `test`: when git or git-crypt is missing, that is told before anything is made: which one, what it is for, and how this system installs it. `Look again` goes on once it is there. When git has no name and address for the commits, they are asked for before the place, and kept in the store's own git settings.
- **AC238g** `test`: the last screen says where the store is, what opens it, that its pages are on this computer alone, with the guide that says how to keep a copy online, and that only an encrypted disk protects a computer that is taken while the store is open.
- **AC238h** `test`: neither the words nor a password is in an address, in what Pinax prints, in a file, or in what the server answers to another page than the one that asked.
- **AC238i** `test`: the text an agent follows leaves the making of a store to this screen: it opens Pinax for the person, says that the password is chosen there, and goes on once the store is there. It never asks for the password nor reads it.
- **AC238j** `doc`: the site has a guide on installing the programs Pinax needs, and its first tutorial makes the store in the app, with the terminal's way beside it.

- **Agreed**: 2026-12-30: the first start with a password, and the programs that are missing installed by the person as they are told
- **Design**: start-first-light-wide.png, start-first-dark-wide.png, start-name-light-wide.png, start-new-where-light-wide.png, start-folder-there-light-wide.png, start-program-missing-light-wide.png, start-program-missing-mac-light-wide.png, start-new-opens-light-wide.png, start-password-six-light-wide.png, start-password-six-dark-wide.png, start-password-own-light-wide.png, start-password-differ-light-wide.png, start-password-weak-light-wide.png, start-key-save-light-wide.png, start-key-good-light-wide.png, start-key-still-here-light-wide.png, start-copy-not-written-light-wide.png, start-copy-not-whole-light-wide.png, start-ready-light-wide.png, start-ready-gpg-light-wide.png, start-ready-file-light-wide.png, approved 2026-12-30
- **Size**: M: one way through, from no store to a day. Its screens serve nobody apart.
- **Risk**: high: it makes the only key of a store.
- **Status**: done
- **Build**: 2026-12-30
- **Depends on**: ST225, ST257, ST262
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/app.rs tests/tests/init.rs tests/tests/uninstall.rs tests/tests/asks_site.rs tests/tests/web_first_start.rs` passes, then `scripts/dev check`
- **Contexts**: Encryption; Configuration; Store lifecycle (manual and versions); Web; Web app (the browser's side); App; File system adapter; git adapter; gpg adapter; Command line (composition root); Site

### ST263: A store that is locked or on another computer is opened in the app

Who has a store opens it in the app: the one that is here and locked, and the one that is kept online.

Today a locked store's page names a command to run in a terminal, and a store is brought to a new computer by `pinax clone`. The screens are the approved ones, words included.

- **AC263a** `test`: the first start offers, beside making a store, to open one there is. Its address and a place are asked for, it is brought there as `pinax clone` does, and what opens it is asked next. While it is on its way that is shown, and it can be stopped, with nothing left behind.
- **AC263b** `test`: an address that cannot be fetched says so with git's own words, leaves nothing on this computer, keeps what was typed, and names the guide on signing in to a private address.
- **AC263c** `test`: a locked store, just brought or here before, opens with its password. A wrong one is said to be wrong, nothing is changed, and it can be tried again. A store with other ways, a GPG key or a key file, offers those too, and one with no password offers those alone.
- **AC263d** `test`: once it is open, the page that was asked for is shown, or the day after the first start, and other pages that are open follow by themselves, as after an unlock in a terminal.
- **AC263e** `test`: a password typed here is in no address, in nothing Pinax prints and in no file.
- **AC263f** `doc`: the site has a guide on signing in to a private address, and the one on a second machine opens a store with a password in the app.

What it changes of what landed: the page of a locked store, which named the command alone. For a store that nothing here can open it still names it.

- **Agreed**: 2026-12-30: opening a store in the app, with its password first
- **Design**: start-open-address-light-wide.png, start-open-bringing-light-wide.png, start-not-fetched-light-wide.png, start-open-password-light-wide.png, start-password-wrong-light-wide.png, start-open-other-ways-light-wide.png, start-locked-here-light-wide.png, start-open-done-light-wide.png, approved 2026-12-30
- **Size**: M: one capability, opening a store there is. Bringing it here ends in the same question a locked one starts with.
- **Risk**: high: it unlocks a store from a page.
- **Status**: done
- **Build**: 2026-12-30
- **Depends on**: ST238
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/app.rs tests/tests/clone.rs tests/tests/unlock.rs tests/tests/web_live.rs tests/tests/web_first_start.rs` passes, then `scripts/dev check`
- **Contexts**: Encryption; Store lifecycle (manual and versions); Web; Web app (the browser's side); App; Command line (composition root); Site

### ST267: The app connects the agents and starts the reminders

Who makes or opens a store in the app has their agent and the reminders connected there, with no terminal.

Today the first start ends with the store alone, and `pinax setup`, in a terminal, is what connects an agent and starts the reminders. The screens are the approved ones, words included.

- **AC267a** `test`: after a store is made in the app, and after one is opened there on its first start, a step before the last screen offers the agents and the reminders, both ticked. `Connect` does for what is ticked what `pinax setup` does when it is answered `y`: the same files and the same timer. What is not ticked is left as it is.
- **AC267b** `test`: the agents are one box, as `pinax setup` asks one question for them: Claude Code always, and Antigravity beside it where its folder is. With both, and with one of the two boxes left, the words are those of `start-setup-both-light-wide.png` and `start-setup-one-light-wide.png`.
- **AC267c** `test`: what is as this Pinax writes it already, what Home Manager wrote and what somebody else wrote there is not offered. When neither is left to offer the step is not shown.
- **AC267d** `test`: when a part fails, the step stays, says which with the words `pinax setup` has for why, in place of the ones in the picture, and offers that part again or to go on without it. What was done stays done.
- **AC267e** `test`: `Not now` writes nothing. The last screen has a line `Connected`, on `Your brain is ready` under what opens it, and on `Your brain is open` as `start-setup-opened-light-wide.png` has it. It names what is connected, the agents, the reminders or both, or says `Nothing yet` and how to do it later. What this Pinax or Home Manager wrote before counts. What somebody else wrote there does not, since Pinax cannot know what it does.
- **AC267f** `test`: it is answered only in the run that made or opened the store on its first start. At any other time the request is refused and nothing is written.
- **AC267g** `doc`: the site's guides on the first store, on connecting an agent and on the reminders say that the app offers it.
- **AC267h** `test`: the text an agent follows says, where the person follows the screens, that one of them connects the agents and starts the reminders, and that they choose there. After it the agent does not ask about either again: it looks at what `pinax setup` says is left, asks about the app alone, and runs nothing that starts reminders the person left out.

The pictures named in AC267b and AC267e were drawn after the others were approved, for the cases those left out, in the same words.

The app itself is not offered: who sees this step has it, or chose a browser.

- **Agreed**: 2026-12-31: the step, both ticked, for a store that is made and one that is opened; later it is `pinax setup` alone
- **Design**: start-setup-light-wide.png, start-setup-dark-wide.png, start-setup-failed-light-wide.png, start-setup-done-light-wide.png, start-setup-none-light-wide.png, approved 2026-12-31
- **Size**: S: one step over what `pinax setup` does already.
- **Risk**: medium: a page has files written in the person's home and a timer started, by the code that does it today.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST263
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_first_start.rs tests/tests/web_first_start.rs tests/tests/setup.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Web; Web app (the browser's side); Command line (composition root); Site

### ST268: A page of the app says what Pinax is on this computer, syncs the store and connects what is left

What needed a terminal after the first start, the sync and `pinax setup`, is done from a page that is always there.

Today the day says `run pinax sync` under `About your store`, only when the manual is behind, and nothing in the app runs it. Who pressed `Not now` in ST267's step has `pinax setup` alone.

- **AC268a** `test`: a gear in the bar of every page, the last at the right, opens `Pinax on this computer`, a page with an address of its own, with three boxes: the version of this Pinax, the agent's manual, and what is connected. It is there while what is private is hidden too, and names no page of the store then.
- **AC268b** `test`: the manual's box says `Up to date`, with the version of the Pinax the store was last synced with, when `pinax health` asks for no sync. When it does, the box says why and offers `Sync…`. In a store synced by a newer Pinax it says so, and offers none.
- **AC268c** `test`: `Sync…` opens a box that says what `pinax sync --dry-run` would change, each kind it has with its count, that the fields of a page may be put in order, and that the other computers of the same store are to have the newer Pinax first. It writes nothing. `Not now` leaves all as it was.
- **AC268d** `test`: `Sync` there does what the command does: the same files, the same one commit, sent as the command sends it. After it the box lists what is new in Pinax since the last sync, and, where the command names files to check against the new manual, those files with the sentence to give the agent.
- **AC268e** `test`: a sync the command refuses is refused here, with nothing changed: the box says why, with the files when it is for changes not committed, and offers to try again.
- **AC268f** `test`: the box of what is connected says which of the agents and the reminders are, by ST267's rule. `Connect…` is there while one is left to offer, and opens ST267's step in a box, with what is left. What Home Manager wrote is said to be so, with no button.
- **AC268g** `test`: `Nothing yet` on the last screen of the first start names the gear in place of `pinax setup`, and a line under `About your store` that asks for a sync opens the page.
- **AC268h** `doc`: the site's guides on looking after the store and on connecting an agent say how each is done from the page, beside the command.

What the pictures show of a newer Pinax is ST269's. `computer-synced-light-wide.png` and `computer-refused-light-wide.png` were drawn after the others were approved, for AC268d and AC268e, and two lines of `computer-sync-light-wide.png` were corrected to what a sync does.

What it changes of what landed: ST267's request, answered only in the run of the first start (AC267f), is answered from this page too.

- **Agreed**: 2026-12-31: a page behind a gear, with the sync and what `pinax setup` connects
- **Design**: computer-fine-light-wide.png, computer-newer-light-wide.png, computer-after-light-wide.png, computer-nix-light-wide.png, computer-sync-light-wide.png, approved 2026-12-31
- **Size**: M: one page over two commands there are.
- **Risk**: high: a page runs the sync, which commits.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST267
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_computer.rs tests/tests/web_computer.rs tests/tests/sync.rs tests/tests/asks_first_start.rs tests/tests/asks_day.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Views; Web; Web app (the browser's side); Command line (composition root); Site

### ST269: Pinax says when a newer one is out, in the app and in a browser

Who has Pinax open, in the app or in a browser, hears of a newer one, with what is new in it and how to have it.

Today nothing looks for one: a person hears of it elsewhere. Those who installed Pinax with Nix are told too, and have it by a rebuild.

- **AC269a** `test`: while `pinax web` runs, for the app or for a browser, it asks once a day which release is the newest, the first time as it starts when a day has passed since the last. What it sends holds nothing of the store or the person. Every other command and the reminders ask nothing by themselves.
- **AC269b** `test`: a setting of this machine turns the daily look off, on when it is not written. The page's switch writes it (D-100), saying below what is asked of whom. Where that file cannot be written, as one that Home Manager made, the switch cannot be moved and the page says where the setting is. `Look again` asks at once, whatever the setting.
- **AC269c** `test`: when the newest release is newer than this Pinax, the day has a message with its version and what its notes have as new, and the bar of every page has a button, `Pinax <version> is out`. The message is closed once for each version. The button stays until this Pinax is that version. Neither is on the screens of a first start or of a locked store.
- **AC269d** `test`: the page has, for a newer release, its version, what is new in it, a link to its notes, and how it is had here: with Nix by a rebuild, or by the command of `nix profile`, both told; by the install line where the install script's note names the program that runs; and otherwise by the site's guide. Where more is to be done after it, as `pinax setup` for the agents, the reminders and the app, it links to the part of the guide that has every step. The button and the message's `What is new` open it, and neither offers more. With no newer one it says `The newest` and when it looked. Before any answer it says `Not looked yet`, with the button to look, and never that this is the newest.
- **AC269e** `test`: a daily look that gets no answer says nothing. `Look again` says that it got none.
- **AC269f** `doc`: a decision record says what is asked of GitHub and when, with which library, and what of the declaration changes with it. The site's guide on looking after the store says that an open Pinax, in the app or in a browser, asks once a day for a newer one and tells of it, and how that is turned off.

How this Pinax was installed is answered in one place, which rides along: with Nix, by what the program was built with; by the install script, by the look at its note that `pinax uninstall` has; or neither. The page, `pinax setup`, `pinax uninstall` and the notes a sync tells read that one answer, and what the last three say and do stays as it is, Home Manager's marks too (D-094).

The pictures with `Update` and `Update to 0.8.0` are of ST270, for who installed with the install line. `computer-tells-light-wide.png` has this story's button and message in their place, and `computer-never-light-wide.png` the page before any answer: both were drawn after the others were approved. What `computer-nix-light-wide.png` says of having the newer one is the rebuild alone: AC269d's two ways stand in its place. The switch's words were put right in all of them on 2026-12-31: `while Pinax is open`.

- **Agreed**: 2026-12-31: a look once a day, only while `pinax web` runs, in the app and in a browser alike, a setting to turn it off, a message on the day and a button on every page
- **Design**: computer-told-light-wide.png, computer-later-light-wide.png, computer-fine-light-wide.png, computer-newer-light-wide.png, computer-newer-dark-wide.png, computer-nix-light-wide.png, approved 2026-12-31
- **Size**: M: one capability, hearing of a newer Pinax. The setting and the ways to have it are parts of it, of no use alone.
- **Risk**: medium: the first request Pinax makes by itself to a server that is not the store's.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST268
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/updates.rs tests/tests/asks_computer.rs tests/tests/web_computer.rs tests/tests/app.rs tests/tests/config.rs tests/tests/setup.rs tests/tests/uninstall.rs tests/tests/sync.rs` passes, then `scripts/dev check --nix`
- **Contexts**: Configuration; Store lifecycle (manual and versions); Views; Web; Web app (the browser's side); App; File system adapter; Command line (composition root); Build and verification; Site

### ST270: Pinax is updated with one press, in the app or in a browser

Who installed Pinax with the install line has the newer one from the page, with nothing typed.

Today they run that line again, then `pinax setup`. An update is the same line's work: the release's own install script, into the folder it installed to before, which it noted down. Nothing of an updater is written here where a maintained one does it.

- **AC270a** `test`: where the install script put this Pinax and the computer can check the download's sum (`sha256sum`, which every system Pinax asks for has), the button of the bar is `Update to <version>`, and the message and the page have `Update`. Elsewhere all is as ST269 has it.
- **AC270b** `test`: `Update` puts the release where this one is. Then the new Pinax writes again what `pinax setup` had written, the agents, the reminders and the app, and adds none that was not there. It writes nothing in the store.
- **AC270c** `test`: after it `pinax web` starts again by itself, in the same terminal where it had one, and the tab that asked for the update shows the page. In the app, the app itself starts again, so that what runs is the new one, and opens the page. It says which version it is now and what was brought up to date with it.
- **AC270h** `test`: that tab goes on by an address the ending run made for the next one: it works once, is told to that tab alone, and stands in no file, no command line and nothing Pinax prints. Every other tab and the ended run's own key open nothing after the update.
- **AC270d** `test`: when the release cannot be put in place, for want of an answer or because the download is not what the release says it is, this Pinax is as it was and works, and the page says why, with `Try again`.
- **AC270e** `test`: when the release is in place and the agents, the reminders or the app could not be brought up to date, the page says that Pinax is updated and which part was not, with the words `pinax setup` has for why. `Try again` does that part alone.
- **AC270f** `doc`: a decision record says why this updater, what of the declaration changes with it, and what it amends of D-043, by which a page's access ends with the run. The site's guide on looking after the store and the text an agent follows say that Pinax is updated from its page.
- **AC270g** `person`: on a Mac and on a Linux without Nix, one published release updates itself to the next, from the app, and once from a browser.

The install script goes on unchecked where nothing can take a sum (D-077). The update does not: such a computer is told how the newer one is had, as ST269 has it.

`computer-failed-light-wide.png` and `computer-part-light-wide.png` were drawn after the other pictures were approved, for AC270d and AC270e.

- **Agreed**: 2026-12-31: `Update` on the day, in the bar and on the page, in the app and in a browser alike
- **Design**: computer-told-light-wide.png, computer-later-light-wide.png, computer-newer-light-wide.png, computer-busy-light-wide.png, computer-after-light-wide.png, approved 2026-12-31
- **Size**: M: one capability, updating, whose steps are of no use apart.
- **Risk**: high: it replaces the program that is running, with one from the network, and hands a page's access to the store over to the next run.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST269
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/updates.rs tests/tests/asks_computer.rs tests/tests/web_computer.rs tests/tests/app.rs tests/tests/setup.rs tests/tests/asks_site.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Web; Web app (the browser's side); App; Command line (composition root); Site

### ST271: The first start is three screens

Who makes a store in the app is through in three screens, and who opens one they have is no longer at it than its address, what opens it and the last screen.

Today it is six screens, and one more each where git-crypt or a name for git is missing (ST238, ST267). What each of them asks, but the name, is still there to be chosen: less of it is asked.

And whoever's store does not open is told why. The closing read of ST263 left two messages that say something else than what happened (AC271g, AC271h). They are mended here since the first is on the screens this story writes anew, and both come from the one answer an unlock gives.

- **AC271a** `test`: `Make a new brain` leads to one screen, and `Make my brain` there makes the store and leads to the last one. Between them comes only what cannot be left out: a program that is missing, before; and with a key file, the copy of the key, after.
- **AC271b** `test`: where GnuPG has a key here that the screen could offer today, that screen starts with the GPG key chosen and `A password` beside it, says whose key it is, and that a copy has to be kept off this computer, or a password taken. With several, the first is chosen and another can be, in the same place. Where there is none it is the password alone, with nothing said of GPG.
- **AC271c** `test`: with a password, the six words are there to copy, and `Use one of my own` changes to a typed one, with what is told of it today, two that differ and one easy to guess.
- **AC271d** `test`: `Advanced`, shut at first, says in a line what it holds: a key file, and another folder than the one the run names. Open, it has the folder, and one box, `Open it with a key file instead`, which is not ticked. While it is ticked, the words, the typed password or the GPG key above, and the switch between them, give way to what a key file is; unticked, they are back as they were. It is the same with a GPG key here and without. A folder that is refused, the filled-in one too, opens `Advanced`, with today's words beside the field, and nothing was made.
- **AC271e** `test`: nobody is asked for a name. When git has no name or no address for the commits of a store made or brought here, the store's own git settings get what is missing: the name of the person's account on this computer, or its login where it has none, and the login at `localhost`, as `Robin Vale` and `robin@localhost`. The last screen then says once which name and address the history of the brain carries, and that whoever can reach a copy online can read them. What git has is never changed, and nothing is said of it.
- **AC271f** `test`: the last screen, `Your brain is ready` or `Your brain is open`, has the boxes of ST267's step, by the same rule for which are there, ticked. `Go to your day` does what is ticked and opens the day. When a part fails, the screen stays and says it as that step does, with `Try again` and to go on without it. With nothing to offer there are no boxes, and no words on them. Beside the boxes the screen says where the store is. For a store made here it says too that its pages are on this computer alone, and where the guide is for a second copy; and for a key file no copy was saved of, that its key is on this computer alone and what that means, as today. What opens the store, and what is connected, are no longer listed there. The step of its own is gone from the first start; the page behind the gear keeps it.
- **AC271g** `test`: opening with a GPG key that fails for another reason than the key, as git-crypt missing or a hook that cannot be installed, says that reason. `Your GPG key did not open it` is said only when it was the key.
- **AC271h** `test`: an unlock that stops halfway while what is private is hidden says why there and then, without naming a page.
- **AC271i** `doc`: the tutorial of the first store, its video, the guides that name these screens and the text an agent follows go by the three. The guide on keeping the key has that only an encrypted disk protects a computer taken while the store is open, and how to see whether it is, which the last screen no longer says; and the guide on the second machine how the name on the commits is changed, and that commits already made keep theirs. The web app's guide (`docs/design/web-app/guide.md`) has the first start as it is here: what most people take on one screen, the rest under `Advanced`, no grey line of what comes next, and boxes on the last screen, whose way to say no is to untick them.
- **AC271j** `doc`: a decision record has why no one is asked, that the name of the account is the one git itself takes when it has none set, and where the login is read, which git does not fall back to: it refuses a commit where the account has no name. The declaration has the login with it.

What it changes of what landed: the screens of ST238 for the place, for what opens the store and for the name, which go as screens; ST267's step at the first start; and what the last screens list (AC238g, AC267e, AC268g). `pinax init` and `pinax setup` stay as they are.

After the approval five pictures were drawn again and two added. The password screens no longer name GPG under `Advanced`, which has one box in place of a second choice (`start-short-file-light-wide.png` has it ticked); the screen of a failed part has the place and the warning too; and `start-short-named-light-wide.png` has the line on the name, which comes only when Pinax gave one.

- **Agreed**: 2026-12-31: three screens, the GPG key first where there is one, `Advanced` for the rest, no name asked, and the boxes on the last screen; and follow-up: what the closing read of ST263 left
- **Design**: start-short-light-wide.png, start-short-dark-wide.png, start-short-own-light-wide.png, start-short-change-light-wide.png, start-short-file-light-wide.png, start-found-light-wide.png, start-found-pass-light-wide.png, start-short-ready-light-wide.png, start-short-named-light-wide.png, start-short-failed-light-wide.png, start-short-opened-light-wide.png, approved 2026-12-31
- **Size**: M: one capability, the first start, whose screens are of use only together; the two messages are small, and one of them is on those screens.
- **Risk**: high: the screens where a store's key is chosen, and the code that unlocks one says which of its failures it was.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST268
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_first_start.rs tests/tests/web_first_start.rs tests/tests/web_live.rs tests/tests/asks_web.rs tests/tests/app.rs tests/tests/asks_site.rs tests/tests/site_videos.rs` passes, then `scripts/dev check`
- **Contexts**: Encryption; Store lifecycle (manual and versions); Web; Web app (the browser's side); git adapter; Command line (composition root); Site

### ST274: A GPG key that could not open the store again is not offered, and a fetch can always be stopped

A store made with a GPG key opens again on the computer it was made on, and `Stop` ends a store's fetch whatever git left running.

Two faults that the closing reads of ST238 and ST263 noted. A GPG key may have several parts that encrypt, and GnuPG encrypts to the newest one that may be used. Pinax offers a key when the secret of any of them is here. Where the newest one's secret is on another computer, the store is locked to that one, and this computer cannot open it once it is locked. And after git has ended, the wait for what a program it left behind still writes begins again at each piece, so one that goes on writing holds the fetch for ever, against D-103.

- **AC274a** `test`: a GPG key whose newest usable part that encrypts has no secret here is not offered at the first start, though an older part of it has; with no other key the screen is the password's. One whose newest usable part has its secret here is offered, whatever its older, expired or revoked parts have. A store that is locked already is asked about as today: the key it is locked to is offered when its secret is here, whether or not that key has a newer part elsewhere.
- **AC274b** `test`: when git, bringing a store, ends and leaves a program that goes on writing, the fetch ends by itself within the time D-103 gives, and `Stop`, or the end of Pinax, ends it too.

Two gaps in the tests that ST268's closing read noted ride along: no test would notice if a sync that could not put back all it had written were told as one that changed nothing, and the harness's look at a page's links leaves out more than the one link of the top bar.

- **Agreed**: follow-up: what the closing reads of ST238, ST263 and ST268 left
- **Design**: none: no screen changes
- **Size**: S: two small repairs of one path, a store made or brought on this computer that opens and can be stopped; each alone would pay for a build of its own.
- **Risk**: high: which key a store is locked to.
- **Status**: done
- **Build**: 2026-12-31
- **Depends on**: ST271
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/asks_first_start.rs tests/tests/unlock.rs` passes, then `scripts/dev check`
- **Contexts**: Encryption; Store lifecycle (manual and versions); gpg adapter; process toolkit

### ST280: An update that is interrupted leaves nothing running, and the page says one thing of the reminders

Who updates Pinax from its page can close the terminal it runs in, and is never told two things at once.

Three things that the closing read of ST270 noted. The terminal closed during an update ends Pinax and leaves the install going by itself, which D-108 took as a cost and is no longer to be one. And where the reminders could not be brought up to date, the page's part on this computer and the message over it can say opposite things.

- **AC280a** `test`: when the terminal of `pinax web` is closed during an update, it ends as when Pinax is interrupted there, and nothing of the install goes on. Before the newer one is in place, the Pinax of before is there and works, with no copy left beside it. After that the newer one stays, and what was not brought up to date with it counts as left.
- **AC280b** `test`: when the reminders are left of the older version and their timer still runs, the page's part on this computer shows them as connected, and does not offer to connect them.
- **AC280c** `test`: when they were left and are then connected from that part, the message no longer says that they were left, and its `Try again` is there only for what else was left.
- **AC280d** `doc`: D-108 no longer has that cost, and it and the glossary name the closed terminal among what ends `pinax web` and an update.

- **Agreed**: 2026-12-31: closing the terminal during an update stops it cleanly, and the page says one thing of the reminders
- **Design**: none: each state and its words are there already
- **Size**: S: three small repairs of one thing, an update that ends badly and what is said of it.
- **Risk**: high: it changes how the install of a new Pinax is ended.
- **Status**: open
- **Depends on**: ST270
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/updates.rs tests/tests/asks_computer.rs` passes, then `scripts/dev check`
- **Contexts**: Store lifecycle (manual and versions); Web; Web server adapter; Command line (composition root)
