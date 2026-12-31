---
title: How the encryption works
description: What is encrypted and when, what still shows, and what happens when you lose the key.
---

Your pages leave your computer only encrypted. This page says how that is done, and where it ends.

## What happens to a page

On your computer a page is a plain file, so that you, your editor and your agent can read it. When it is committed,
[git-crypt](https://github.com/AGWA/git-crypt) encrypts it, and git keeps the encrypted text alone. A push sends what git keeps.
When you bring the store to another computer and unlock it, git-crypt turns the text back into pages.

Your tasks are kept the same way, in the folder `tasks`.

The key is one file, made with the store. It lives inside the store's git folder, which git never sends. A store can also
hold that key encrypted to your GPG key, or locked with a password. Then the store carries its key with it, and whoever has your GPG key, or knows the password, can open it, and nobody else.

The key is locked with the password in [age's format](https://age-encryption.org), which other programs read. Trying a password is slow by design, but nothing stops who has a copy of the store from trying for years. Six words chosen at random are too many to try. A name and a year are not.

## What makes sure of it

git-crypt is a filter that git is told to use. A computer where that is not set up would commit pages as they are, and
nothing would say so. So Pinax does not trust that it is set up:

- `pinax clone` sets up the filter and the hooks before anything else. That is why it is there beside `git clone`.
- Before a push, a hook reads all that would be sent, whoever pushes. One file in the clear stops it, and nothing is sent. Pinax
  prints which page it was, and how to put it right.
- A locked store takes no changes. What is written into it then would be plain text among encrypted files.

## What it does not hide

**The names of files and folders.** Whoever can read the remote reads `projects/berth-data-feed.md`. They do not read a word of what is in
it, but the name says something. Give a page a name that you would not mind a stranger seeing.

Meetings, evidence and reviews of other people get a name made of letters and numbers, such as `n-2cb487`. Pinax refuses to commit
such a page together with the page of the person it is about, because the two in one commit would say whose it is.

**When, and how much.** The remote sees when you commit, which files changed, and how large they are. It sees the name and the
address git writes on each commit.

**That two versions are the same.** The same text gives the same encrypted text, so a remote can tell that a file went back to what it was.

**Three files.** git and git-crypt read `.gitattributes`, `.gitignore` and `.git-crypt` before anything can be opened. They
are the same in every store, but for the keys of those who may open it, and Pinax keeps your words out of them.

**The message of a commit.** Nothing encrypts it, so Pinax writes it: "projects: 2 files, log". A message of your own is refused.
What you want to say goes in the history, which is encrypted.

**What is on your computer.** While the store is unlocked, any program you start can read it, and so can someone who takes
the computer. Encrypt your disk. To search your store, Pinax keeps the words of your pages, of the history and of
what you kept as it came (`raw/`) in one more file, inside the store's git folder, which git never sends. Locking the store makes the files unreadable, and takes that file and the key away from it.

**What your agent reads.** An agent sends what it reads to the company that runs its model. The encryption has no say
in that. What that company keeps is in its terms, not in Pinax.

## If you lose the key

Then the remote is of no use to anyone, you included, and the same goes for a password you forgot. There is no way in but those the store has, and nobody to ask. Whoever has an
unlocked copy can still write the key out of it. That is why the first tutorial has you put a copy away before
anything else. [Keep the store's key](/pinax/guides/keep-the-stores-key/) has the ways to do it.

If someone else gets the key, they can read all that was ever sent, should they reach the remote. Pinax cannot change
the key of a store. A new store with a new key, and the pages copied into it, is what is left. So keep the remote private too: the
encryption is for the day that is not enough.

## Why not more

A tool that hides the names as well would have to hide the folders, and then git, your editor and your agent would
see nothing they know. Pinax takes git as it is, so that what you keep is still files in a repository. The price is the list above.
