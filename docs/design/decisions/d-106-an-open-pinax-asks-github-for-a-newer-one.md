---
status: accepted
date: 2026-12-31
---

# D-106: An open Pinax asks GitHub once a day whether there is a newer one

## Context

Nothing told a person that a newer Pinax was out. It is the first request Pinax makes by itself to a server that is not the store's, so what is asked, when and of whom is set down here. That it looks once a day, only while
`pinax web` runs, in the app and in a browser alike, that a setting turns it off, and that the day has a message and every page a button, was agreed on 2026-12-31.

## Decision

1. **One address is asked, and nothing else is sent.** `https://api.github.com/repos/dedsm/pinax/releases/latest`, by https alone and for thirty seconds at the most. GitHub sees what it sees of any request: the address it comes from, and that curl made it. It is not told which Pinax asks. A release that is a draft is not in that answer.
2. **`pinax web` asks, and no other command.** It asks as it starts when a day has passed since it last asked, and again when a day has passed while it runs. While the setting is on it looks at the clock every ten minutes, reads nothing of the store for that, and sees then what another run found or closed, since a computer that slept loses the count of any timer. A day has passed by the clock or by how long the run has been open, whichever says so first; a clock that was set back counts as a day. That it asked is written before it asks, under the lock of the file, so two runs do not both ask, and one that got no answer asks again the day after.
3. **`look_for_updates` in `local.toml` turns the daily look off**, and a switch of the page writes it (D-100). It is on when it is not written. While the file cannot be read, or the setting is no `true` or `false`, nothing is asked: who wrote it may have meant to turn it off. `Look again` asks whatever it says.
4. **Of the answer the version and the notes are kept**, in `newest.json` beside `notify.json`: the lines under `New` but those of how each is had, which are for who has it already, and how many changes, things taken away and mended faults there are. The link to the notes is made of the version and this repository's address, and is not taken from the answer. Versions are compared by `semver`, and the notes are read by `pulldown-cmark`, both in use already.
5. **It is asked by curl**, the program `pinax setup` fetches Electron with (D-094), in the adapter that has it. The adapter is now curl's, for both. The Nix package compiles in the path of its own curl, as it does for git: an app started from a menu may have none on its PATH.
6. **How this Pinax was installed is answered in one place, once a run, and every part reads that answer**: with Nix, by the fact the binary has (`PINAX_BAKED_GIT`); else by the install script, when its receipt names the program that runs, by the check `pinax uninstall` has had (D-080); else by neither (2026-12-31). With Nix, both a rebuild and the command of `nix profile` are told. Home Manager's marks go on saying who wrote a file, and `pinax setup` goes on not offering the app where one stands (D-094).

What of the map changes: Configuration owns that a computer looks for a newer Pinax. Store lifecycle owns which release is the newest that was seen, when it was asked for, and how this Pinax was installed, by the surface `newest` and two ports, `Newest` and `Looks`. The Electron adapter implements the first and uses GitHub's list of Pinax's releases; the file system adapter implements the second.

## Rejected

- **A library that asks by https (`ureq`, `reqwest`)**: a second way to fetch, with its own certificates and its own reading of a proxy, beside a program that is there already.
- **`axoupdater`, of the makers of the install script**: it asks and then replaces the program. It knows only a Pinax the script put there, and brings an https library with it. This story only tells.
- **The page asking GitHub from the browser**: the content policy of every answer keeps the page to its own address, and the setting would have to be trusted to the page.
- **A look by the reminders' timer**: it would ask on a computer where nobody has Pinax open.
- **To tell Home Manager from `nix profile`**: nothing in the program says which, and to work it out from the home would be a second answer to one question.

## Costs

GitHub learns that somebody at an address uses Pinax, once a day. It answers sixty such requests an hour for each address, and one that is refused is a look with no answer. A Pinax that is open wakes every ten minutes while the setting is on. The setting written by hand while it is open is seen when the store next changes, or at its next start.

## Reversal

If the releases were kept elsewhere, the address and the reading of the answer change, in one file each.
