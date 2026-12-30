---
title: Keep the store's key
description: What the key of your store opens, the ways to keep a copy of it, and how to know that the copy is good.
---

A store is encrypted with one key. Keep a copy of it before you write much in the store: once this computer is lost, it is too late.

## What it opens, and when you need it

The key opens everything in the store, and all that was ever sent to its remote. On this computer it is in the store already, and you never have to give it. You need the copy:

- to open the store on another computer;
- when this computer is lost, stolen or broken;
- when you [locked the store](/pinax/guides/look-after-the-store/#lock-it-and-open-it-again) here, and want to open it again.

Without it nobody can open the store there, you included, and there is nobody to ask. Whoever else gets it can read your store, once they reach the remote.

## Which way is yours

| What you have | How you keep the key |
|---|---|
| A GPG key that you use already, with a copy of it elsewhere | [The store's key is encrypted to it](#with-a-gpg-key), and there is no file |
| A password manager with a command for the terminal | [You store the file with the command](#a-password-manager-with-a-command) |
| A password manager with a window alone, or in a browser | [You attach the file by hand](#a-password-manager-with-a-window-alone) |
| None of these | [A USB stick or a disk](#a-usb-stick-or-a-disk), kept somewhere else |

If you are not sure about GPG, take one of the others.

A copy is one that is still there when this computer is not. A keychain that stays on this computer is no copy, and neither is a file in another folder of the same disk.

## With a GPG key

You choose this as you make the store: `pinax init --gpg-key` and the ID of your key, in place of `--no-gpg`. The store then holds its own key, encrypted to yours. Whoever loses that GPG key loses the store, so this is
only as good as the copy of it you have.

See that it is on this computer:

```sh unrun="it lists the GPG keys of your own"
gpg --list-secret-keys --keyid-format long
```

Each key begins with a line such as `sec   ed25519/6F35B71C3829459C`. The ID is what stands after the slash. A line with `[E]` under it says that the key can encrypt, which the store needs. A `#` after `sec` or `ssb` says that this part
of the key is not here.

See that a copy of it exists. On another computer that has it, the same command lists it. In a file you put away once, this shows what is in it, and brings nothing in:

```sh unrun="it reads a copy of your GPG key"
gpg --show-keys --keyid-format long gpg-key.asc
```

It is a copy when its line begins with `sec` and has the same ID. With `pub` in place of `sec` it is the half that opens nothing. If you have none, write one, with the ID of yours. It asks for the key's password:

```sh unrun="it writes a copy of your GPG key"
mkdir -m 700 ~/pinax-key && gpg --armor --export-secret-keys --output ~/pinax-key/gpg-key.asc 6F35B71C3829459C
```

Put that file away [as below](#put-it-away-and-bring-it-back-once), with `gpg-key.asc` in place of `pinax.key`. You need its password too, on the day you use it.

Once the store is made, this says whether your key opens it:

```sh unrun="it asks for a GPG key"
pinax encrypt --verify-key
```

## Write the key to a file

For every other way, begin here. Make a folder that only you can open, and write the key into it:

```console
$ mkdir -m 700 ~/pinax-key && git -C ~/pinax crypt export-key ~/pinax-key/pinax.key
```

When the folder is there already, this says so and writes nothing. Look what is in it first: it may be the key of another store.

If you wrote it already with the line that `pinax init` printed, move that file, `pinax.key`, from your home into this folder.

The file is not text. Do not open it, and do not paste it into a note: attach it, as a file.

## Put it away, and bring it back once

You bring the copy back once, now, to know that you can. It comes back as `back.key`, beside the first.

### A password manager with a command

Sign in as it asks you to. Then store the file in it, and write it back to another. The words for that are in its own help. With 1Password, for example, they are:

```sh unrun="it needs a password manager"
op document create ~/pinax-key/pinax.key --title "Pinax store key"
op document get "Pinax store key" --out-file ~/pinax-key/back.key
```

And with KeePassXC, whose passwords are here in the file `Passwords.kdbx`:

```sh unrun="it needs a password manager"
keepassxc-cli add Passwords.kdbx "Pinax store key"
keepassxc-cli attachment-import Passwords.kdbx "Pinax store key" pinax.key ~/pinax-key/pinax.key
keepassxc-cli attachment-export Passwords.kdbx "Pinax store key" pinax.key ~/pinax-key/back.key
```

KeePassXC keeps its passwords in that file and nowhere else. Only when the file is also kept off this computer is the key.

### A password manager with a window alone

1. Make a new item in it, named `Pinax store key`.
2. Attach the file `pinax.key`, from the folder `pinax-key` in your home, and save. Some managers, such as Bitwarden, keep files only with a paid plan.
3. Download it from the item again, as `back.key` in the same folder. If your browser put it among your downloads, move it.

### A USB stick or a disk

Copy the file to it. Eject it before you take it out: until then the copy may not be whole. Then put it in again, so that you read what is really there, and copy it back. It may be at another path when it is back, so
look where it is before the second line. Your stick has another name than this one, and on a Mac it is under `/Volumes`.
If the first line asks whether to overwrite a file, answer `n`: that one may be the key of another store. Give this one another name there, such as `pinax-2.key`, in both lines.

```sh unrun="it needs a USB stick"
cp -i ~/pinax-key/pinax.key /media/ana/STICK/pinax.key
cp /media/ana/STICK/pinax.key ~/pinax-key/back.key
```

Then keep it somewhere else than the computer: a drawer at work, or with someone you trust. A stick does not last for ever. Look once a year whether it can still be read, or keep two.

## Compare, and delete both files

```sh unrun="it needs the copy you brought back"
cmp ~/pinax-key/pinax.key ~/pinax-key/back.key && echo "the same"
```

If it does not say `the same`, the copy is not good. Put the first file away again.

When it does, and the copy is off this computer, delete both files. If a browser left one among your downloads, delete that too:

```console
$ rm -r ~/pinax-key
```

The store still has its key, and goes on as before. While it is unlocked here, you can write the key out of it again.

## Open the store on another computer

You need Pinax there, the address of the store's remote, and the key. Bring the file out of where you keep it, as `pinax.key` in the home of that computer. Then:

```sh unrun="it brings the store over the network"
pinax clone git@github.com:ana/pinax.git ~/pinax --key-file ~/pinax.key
rm ~/pinax.key
```

With a GPG key, bring that key to the computer first, with `gpg --import` and the file you put away. Then there is no `--key-file`, and you open the store after:

```sh unrun="it asks for a GPG key"
pinax clone git@github.com:ana/pinax.git ~/pinax
pinax encrypt --unlock
```

[Use Pinax on a second machine](/pinax/guides/use-a-second-machine/) has all of it: how the store gets to a remote, and what to do once you write on both.

If this computer is lost and there is no remote, the key opens nothing: the pages were here alone.

## Have your agent do it

Tell your agent:

> Help me keep a copy of my store's key off this computer. Never show the key or read it: give commands the path of the file. Compare the copy with the first before you delete anything, and ask me before you do.

It can write the file, store it with your password manager's command, and compare. You sign in, and you say where the copy is.
