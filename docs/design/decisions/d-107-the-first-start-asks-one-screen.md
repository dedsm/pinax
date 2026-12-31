---
status: accepted
date: 2026-12-31
---

# D-107: The first start asks one screen, and nobody for a name

Amends point 8 of D-102, under which the name for the commits was asked for, and D-104, whose step is now a part of the last screen.

## Context

Making a store took six screens, and one more each where a program or a name for git was missing. Most people pressed the main button on each, since what is asked has an answer already. One of them asked for a name and an address, when git had none: git refuses a commit without them, and who starts in an app may never have used git.
Whoever comes to write a diary does not see why a program on their own computer asks for an address, and what they type goes into a history that may be online one day.

## Decision

1. **One screen asks what opens the store**, with what most people take on it, and has the rest under `Advanced`. What connects the agents and starts the reminders is two boxes on the last screen, ticked: unticking one is how to say no. What D-104 says of who may ask for it, and by whose plans it is done, stands.
2. **Nobody is asked for a name.** What git lacks for a store made or brought there is written in that store's own git settings: the name of the person's account, and its login at `localhost` as the address, which reaches nobody. The last screen says once what the history carries, since it can be read wherever a copy is. It is asked in the store itself, so a name git has for its folder alone counts as one it has.
3. **The name of the account is the one git itself takes when it has none set.** Git is asked for it (`git var GIT_AUTHOR_IDENT`), so what it makes of the account's entry is not made again here. A name that a shell (`GIT_AUTHOR_NAME`) or the setting `author.name` gives is not the account's, and is put aside for the question. Who set `user.useConfigOnly` turned that off, and for this one question it is turned on again: the name is then written in the settings, as they want it.
4. **Git does not fall back to the login.** It refuses a commit where the account has no name, as many accounts of Linux have none. So the login is the name there. It is read from the system's list of accounts, by the user's id, through the crate `nix` (its feature `user`), in the git adapter: the variables `USER` and `LOGNAME` say what who started Pinax wrote in them. The
   declaration has the login with that adapter. Where the list has no such user, nothing is made, and it says how git is given a name.
5. **What git has is what its settings have.** An address that stands in the variable `EMAIL` alone is none: what no terminal starts sees no variable of a shell, so a store that counted on it could be written in a terminal and refused in the app.
6. **Why a store stayed shut is told by who knows it.** gpg says for programs why it opened nothing (`--status-fd`): only what it says of the key is told as the key, and a prompt that was closed, or a gpg that did not run, is told as what it was. What git says of a file it could not write can name a page, so its adapter gives the system's reason apart from git's words, and while what is private is hidden that reason alone is
   told, or that the filter failed, or, when it is none of those known, that `pinax encrypt --unlock` goes on from there and says it. A fixed sentence, which was there before, left a person with nothing to do.
7. **`pinax init`, `pinax clone` and `pinax setup` stay as they are**: who types them has a terminal, where git says itself what it lacks.

## Rejected

- **A name asked for on the last screen, or under `Advanced`.** The first commit is made by then, and who does not know why it is asked has no better answer than the account's.
- **One made-up name for everybody**, such as `Pinax`. Who keeps a store on two computers, or shows its history to somebody, sees who wrote, and the account's name is that.
- **The name of the computer in the address**, as git makes one up. It tells which computer it was, in a history that may be online.
- **The account's name read here, from the same list as the login.** What git does with that entry (its first part, `&` for the login) would be written a second time.
- **The program `id`, or `whoami`.** A program started, and its text read, for what a call of the system gives.

## Costs

A history can carry a name that the person did not choose. The guide on a second machine says how it is changed, and that commits already made keep theirs. Who brings a store in the app and then opens it in a terminal, or after `pinax web` was started again, comes to no last screen and is not told: the guide says it there too. One crate more is named, `nix`, which was in the lock file already.

## Reversal

People who are surprised by the name on their commits after they put a copy online.
