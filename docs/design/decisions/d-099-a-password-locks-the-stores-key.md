---
status: accepted, amended by D-103 (a password is typed on the page of a locked store too)
date: 2026-12-30
---

# D-099: A password locks a store's key, and the locked key is in the store

## Context

git-crypt opens a store with a GPG key or with the store's key itself, in a file. Who has neither GPG nor a habit of keeping such files has a store that one lost file closes
for good, and one stray file opens. A password is what people know how to keep: in a password manager, a browser's or the system's, or on paper.

## Decision

1. **The store's key, locked with a password, is a file under `.git-crypt/`**, which every store leaves in the clear already for the keys GPG locks. It travels with the store, so
   another computer needs the store's address and the password. git-crypt knows nothing of it: Pinax unlocks the key and installs it as it installs one from a key file.
2. **The format is age's, with a passphrase**, by the crate `age` (0.13.0 of 2026-12-01). The format is published and other programs read it, so a store can be opened
   without Pinax. The crate's own words are that every version before 1.0 is a beta, for testing purposes. It is taken all the same: it is a maintained
   implementation in Rust, what is relied on is the format and one call each way, and each key it locks is opened again with the password before it is kept.
3. **The strength of a password is told by `zxcvbn`** (3.1.2 of 2026-11-29). A weak one is warned of once and taken: how well a person protects what is theirs is their choice (AGENTS.md).
4. **The six words come from the long list of the Electronic Frontier Foundation**, 7,776 words, about 77 bits. The list is a file of data of ours, under its licence (Creative
   Commons Attribution), and each word is picked by the system's randomness. The crates that hold it do not serve: `eff-wordlist` is AGPL, which Pinax, MIT, cannot take in, and
   `chbs` had no release since July 2022. What `age` itself makes, behind its feature `cli-common`, is ten words of a list of 2,048, joined by hyphens: longer to write down and to type than the
   six approved, for strength the format's slowness makes needless. That feature is left out, since its question also starts a `pinentry` when it finds one, a second way of asking; `rpassword` asks at the terminal.
5. **The password is typed by a person**, at a terminal or in the app. Never in an argument, a variable or a pipe, where an agent, a history or a log would have it.
6. **The look before a push knows the file**, as it knows the keys GPG locked: under its name nothing is sent but a key locked so. A commit is not judged on it, as D-067 has it.
7. **Where each part stands.** Encryption owns the file, its name, when a password is asked for and from which strength on one is weak. It gains a port for what is not pure: locking a key with a
   password, opening one, choosing the words and telling how strong a password is, which need randomness or the clock (`zxcvbn` weighs a year in a password against this one). An adapter of its own, `crates/pinax-age`, implements it and holds `age`, `zxcvbn`, the list and the source of randomness.
   The question at the terminal is the command line's. A lock compares the copy of the key in the home, `~/pinax.key`, with the store's, and the git-crypt adapter reads it, as it reads every file with such a key. The declaration gains the port and the adapter in the build's own change.

## Rejected

- **A password in place of the store's key.** Every password change would encrypt every page again, and git-crypt has no such thing.
- **The system's keyring.** One for each system, and it opens the store on this computer alone. It may come later beside this.
- **A key file alone, better explained.** It is what there is, and stays for who wants it.
- **Refusing a weak password.** It is the person's to choose.

## Costs

Who has a copy of the store can try passwords for as long as they like, slowed by the format alone: the words suggested are what makes that hopeless. A password changed does not
close the copies made before, the store's own history among them. One that is forgotten cannot be set again without another way in.

`age` brings about ninety crates, most for ways of locking that are not used here (keys of its own, of a curve or of hardware, and its messages' translations), and no feature of it leaves them out. A build with none of them compiled yet takes some fifty seconds more on 24 cores,
and each cold cache in CI pays it once; a warm one pays nothing. Writing the format ourselves, with what little of it is used, would save that and make the code that shuts a store ours to get right, so it is paid.

## Reversal

A fault in the format or in the crate with no release that mends it; or git-crypt taking passwords itself.
