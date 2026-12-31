---
status: accepted
date: 2026-12-31
---

# D-108: Pinax is updated from its page, by the release's own install script

## Context

A person who installed Pinax with the install line had to run that line again, and then `pinax setup`. That a press of `Update` does both, on the day, in the bar and on the page, in the app and in a browser alike, was agreed on 2026-12-31. It replaces the program that runs with one from the network, and it hands a page's access to the store from one run to the next, so how it does each is set down here.

## Decision

1. **The install script of the release does the work.** cargo-dist makes one for each release (D-077). It fetches the archive, holds it to the SHA-256 written in the script, moves the program into its folder and notes that down. Pinax fetches that script by https from the release it saw (D-106), not from the latest, with curl, and gives it to `sh` with the folder of the receipt and the word that no shell's file is to be touched, since the first install did that.
2. **Only where the sum is taken.** The script goes on without a sum where the computer has no `sha256sum`. So `Update` is offered only when the script put this Pinax there and `sha256sum` is on the PATH. Elsewhere the page says how the newer one is had, as before.
3. **What was there comes back.** The folder is the one it was found to be installed in, as the run knows it (D-106). The program is kept beside its place, under a hidden name, until the newer one is there, the receipt names its version and it answers `--version`. When any of these fails, the program and the receipt are put back as they were, and the page says why. A run that is ended meanwhile, by Ctrl+C or by the window of the app being closed, stops the script and puts them back first.
4. **The newer Pinax brings the rest along**, by `pinax setup --updated-from <version>`, since it alone knows what it writes. It brings up to date what `pinax setup` had written, and starts, adds and asks nothing: a timer that was stopped stays stopped, and what Home Manager or somebody else wrote is left. What it did is kept in `newest.json`, for the run that goes on to tell once. Before it is asked, what of `pinax setup`'s is there is noted as left behind, so that a newer one that fails or is stopped is never told as a whole update. `Try again` does only the parts that were left, in that run, and starts the reminders whose timer did not start.
5. **`pinax web` becomes the newer one**: it lets the answers under way out, for five seconds at most, and is replaced by it under the same process number (`exec`). So it has the same terminal, the same variables, the same store and the same port, Ctrl+C ends it as before, and nothing has to watch over a second process.
6. **The page goes on by a key of its own.** The run that ends draws it, tells it once, in the answer to the page that asked, and hands it to the next run through a pipe on its standard input. It is in no file, no argument, no variable and nothing that is printed. The page exchanges it as any key, for a token of the new run. The other tabs hold the ended run's token, which opens nothing.
7. **In the app it is the app that starts again**, since its own files were brought up to date too: it ends, which ends `pinax web`, and starts itself with a word that says to open the page that asked. The address then is the new run's own, and no key is handed over. After a `Try again` that brings the app along, its new files hold from its next start.

**What this amends of D-043.** Its point 4 has a page's access end with the run. It still does, for every token and for the key the run printed. One page, the one that asked for an update, is given a key to the run that comes next. All else of that point stands: loopback alone, a key that works once, no cookie, no key in an argument, no browser started. The port is kept, as `--port` would.

**What this amends of D-076.** It rejects hiding what is private over a restart, for who comes back the next day. Here the same page goes on within seconds, perhaps on a screen that is shared, so what is hidden stays hidden: the run that ends starts the next one with `--hidden`, and so does the app. Any other start shows all, as before.

**What this amends of D-102.** Its point 3 gives the page of the app two functions, each for a path. There is a third, by which the page asks the app to start again and says whether what is private is hidden. It gives back only that the app stayed as it is.

**The page asks until it is done.** An update can take longer than a browser waits for an answer (D-042). It is done on a thread of its own, and a request for it is answered within a minute, with nothing yet when it goes on. The page then asks again how it stands, which starts nothing.

What of the map changes: Store lifecycle owns how a newer Pinax takes the place of this one, by the surface `updates` and the port `Updater`. The Electron adapter, which is curl's, implements it, and uses `sh`, the script and the Pinax it put in place. The process toolkit can replace the program that runs. Web owns the key made for the next run, and that hiding what is private goes on in it. The app owns its own start again, which the web app may ask for.

## Rejected

- **`axoupdater`, of the makers of the script.** It runs the same script with the same folder. What it does before that is to ask GitHub which release is the newest, which Pinax has asked already (D-106), by an https library and an asynchronous runtime of its own: a second way to ask one thing. It refuses nothing where no sum is taken, and says nothing of what `pinax setup` wrote. What is left of it to write is one request with curl and two variables.
- **To fetch the archive and unpack it here.** It would be a second installer, with its own list of systems and sums.
- **To keep the token, or write it down for the next run.** A token in a file, or one that outlives its run, is what D-043 keeps from being.
- **To start the newer one as a process of its own and end.** The terminal would show its prompt again with Pinax still printing, and Ctrl+C would not reach it.
- **To hand the listening socket over** so that the port is never free. The key and the socket would both need a way in, and the time it closes is short.

## Costs

- For the moment between the two runs the port is free. On a computer other people use too, one of them could take it then: the newer Pinax cannot start, says so in the terminal and ends, and the tab stands before what the other serves. The key it would send there opens nothing, since no run has it. This is what `--port` risks at each start (D-043), here once an update.
- The script is trusted as the install line trusts it: by https and the account that publishes it. The sum in it holds the archive to the script, and not the script to anybody.
- When the terminal itself is closed during an update, Pinax ends at once and the script goes on without it. The newer one may then be there with the rest not brought along, which nobody is told; `pinax setup` does it, and the copy beside the program goes with the next update or with `pinax uninstall`.
- When the page asks to go on and gets no answer within a minute it says that Pinax has stopped. The newer one is in place then, and `pinax web` starts it.

## Reversal

If releases were signed, the signature would be checked before the script runs. If a maintained updater took an answer that is there already and refused where no sum can be taken, it would take the place of the adapter.
