---
title: Why plain files
description: What you gain from a store of markdown files in git, what it costs, and what still works without Pinax.
---

A store is a folder of markdown files in a git repository. There is no database, no account and no server. This page
says why, and what it costs you.

## What you gain

**You can read it with anything.** A page is text with a few fields at the top and `[[links]]` to other pages. Any editor
opens it, and Obsidian can use the folder as a vault.

**Your agent is good at it.** Coding agents read and write files and use git all day. They need nothing special to
keep a store, and you can see each change they made and take it back.

**Its history is yours.** Every change is a commit. What a project looked like in March is one git command away.

**It works offline, and nobody can close it.** A git remote is optional. If you have one, it is a copy and not the
original.

**What leaves your computer is encrypted.** [git-crypt](https://github.com/AGWA/git-crypt) encrypts your pages in every
commit, so a remote holds only text it cannot read.

## What Pinax adds

Plain files let anyone write anything, and an agent that writes a hundred pages gets some wrong. So `pinax` checks them.

- On every commit, `pinax commit` looks at the pages as `pinax check` does. A broken link or a field that is not valid stops it,
  and a git hook refuses a commit made with `git commit`.
- On every push, a git hook reads what would be sent, whoever pushes. A page in the clear stops it. If the encryption is
  broken, such a page is committed readable on your computer until then.

It also works out what no single file says: your day, what has gone quiet, who is owed what. Other programs can read
those too: the commands that show them take `--json`, and those documents have versions.

## What it costs

**The files on your computer are not encrypted.** While the store is unlocked, anyone who can open your files can read
your pages. Encrypt your disk.

**File names stay readable.** Encryption covers what is in a file, not what it is called. Pinax keeps people's names out of
the paths of meetings, reviews and what you wrote about someone, and refuses a commit that ties the two together. The
rest of your file names can be read by whoever holds the remote.

**A very short file can be shown empty.** git-crypt writes out an unencrypted file of up to 22 bytes as if it held
nothing. In a store no text is lost by it: Pinax encrypts what it keeps, and the push refuses what is not encrypted. You
can meet it in two places. If a history once had such a file unencrypted, its old version is shown empty. And `git diff`
and `git show` print no lines for a file that short, though the file itself is whole.

**You keep a key.** Lose it, and every copy but the unlocked one is lost with it.

**It is for one person.** Two people cannot share a store, and it has no phone app.

**It asks for some git.** Pinax does the daily part. If two computers change the same file before one has the other's
change, you [put the two together by
hand](/pinax/guides/use-a-second-machine/#when-both-wrote-at-once), since git cannot merge what is encrypted.

## What still works without Pinax

If you stopped using Pinax tomorrow, you would keep everything:

- the pages, readable in any editor, with their fields and links;
- the history, with git;
- the encryption, with git-crypt and your key: in a clone, `git-crypt unlock ~/pinax.key` opens it with the key
  file, and `git-crypt unlock` alone with your GPG key. With a password, [age](https://age-encryption.org) asks for it
  and hands the key straight to git-crypt, so no file is written for it:
  `age --decrypt .git-crypt/password.age | git-crypt unlock -`.

You would lose the checks, the day and the other views, and the web app. The pages they are made from stay.
