---
title: Keep the store's key
description: What opens your store, a password, a GPG key or a key file, what each of them risks, and how to keep it.
---

A store is encrypted with one key. Keep a copy of it before you write much in the store: once this computer is lost, it is too late.

## What it opens, and when you need it

The key opens everything in the store, and all that was ever sent to its remote. On this computer it is in the store already, and you never have to give it. You need the copy:

- to open the store on another computer;
- when this computer is lost, stolen or broken;
- when you [locked the store](/pinax/guides/look-after-the-store/#lock-it-and-open-it-again) here, and want to open it again.

A password can stand in for the copy: the store then carries its key with it, locked, and [the password opens it](#with-a-password).

Without either nobody can open the store there, you included, and there is nobody to ask. Whoever else gets it can read your store, once they reach the remote.

## Which way is yours

| What you have | How you keep the key |
|---|---|
| Somewhere to keep a password: a password manager of any kind, or paper | [A password locks it](#with-a-password), and there is no file |
| A GPG key that you use already, with a copy of it elsewhere | [The store's key is encrypted to it](#with-a-gpg-key), and there is no file |
| A password manager with a command for the terminal | [You store the file with the command](#a-password-manager-with-a-command) |
| A password manager with a window alone, or in a browser | [You attach the file by hand](#a-password-manager-with-a-window-alone) |
| No wish for a password, and none of these | [A USB stick or a disk](#a-usb-stick-or-a-disk), kept somewhere else |

If you are not sure about GPG, take one of the others. A store can have more than one of them, and `pinax encrypt --status` says which it has.

Each of them risks something else:

- **A password** can be guessed. Who gets a copy of the store can try passwords for as long as they like, so take the six words Pinax offers. And nobody can set it again for you if you forget it.
- **A GPG key** can be lost. Whoever loses it loses the store, unless there is a copy of it.
- **A key file** opens the store for whoever has it, with nothing to type. And without a copy of it off this computer, the store is lost with the computer.

A copy is one that is still there when this computer is not. A keychain that stays on this computer is no copy, and neither is a file in another folder of the same disk.

## What only an encrypted disk protects

The key, the password and the lock all protect your store somewhere else: at its remote, in a copy, on a computer where it is locked. While it is open on this computer, its pages are plain files on the disk, and the key is there too. Whoever takes the computer can read them from
the disk, without the password of your account. Only an encrypted disk stops that. See whether yours is:

- On a Mac, open System Settings, then Privacy & Security, then FileVault. It says whether it is on, and turns it on.
- On Linux, open the program Disks and pick the disk of your computer. When its largest part says `LUKS`, it is encrypted. Most systems offer that only as they are installed.

An encrypted disk protects a computer that is turned off. Where yours is not encrypted, [lock the store](/pinax/guides/look-after-the-store/#lock-it-and-open-it-again) before you leave the computer where others can take it.

## With a password

You choose this as you make the store, on [the screens of the first start](/pinax/tutorials/your-first-store/#make-the-store) or in a terminal:

```sh unrun="it asks for a password at a terminal"
pinax init --password
```

In a terminal it shows six words chosen at random. Press Enter to take them, or type a password of your own, twice. Nothing shows as you type. If yours is easy to guess, it says so, and takes it all the same.

A store that you have already gets a password so, while it is unlocked. It asks the same, and a GPG key that opened the store still does:

```sh unrun="it asks for a password at a terminal"
pinax encrypt --password
pinax commit .git-crypt/password.age
```

The file you commit is the store's key, locked with the password. It goes with the store to its remote, so on another computer you need the store's address and the password, and no file.

Write the words into your password manager at once, as the password of an item named `Pinax store`, or on paper that you keep somewhere else than the computer. Then see that you wrote them well: lock the store, and open it with what you wrote.
If they do not open it, you need another way in, so do this before you write much in the store:

```sh unrun="it asks for the password at a terminal"
pinax encrypt --lock
pinax encrypt --unlock
```

Where a GPG key opens the store too and is on this computer, it is tried first, and no password is asked for: that shows nothing of what you wrote. There, give the store the password once more, in the same way as above: type what you wrote, twice, and commit the file again. Then what you wrote is the password.

To change the password, give the store another in the same way. A copy of the store from before still opens with the old one, and so does what its history holds. If someone may know the old one and have a copy, a new store with a new key is what helps.

## With a GPG key

You choose this as you make the store: `pinax init --gpg-key` and the ID of your key, in place of `--no-gpg`. The store then holds its own key, encrypted to yours. Whoever loses that GPG key loses the store, so this is
only as good as the copy of it you have.

See that it is on this computer:

```sh unrun="it lists the GPG keys of your own"
gpg --list-secret-keys --keyid-format long
```

Each key begins with a line such as `sec   ed25519/6F35B71C3829459C`. The ID is what stands after the slash. A line with `[E]` under it says that the key can encrypt, which the store needs. A `#` after `sec` or `ssb` says that this part
of the key is not here. When more than one line has `[E]`, the store is locked to the newest of them that has neither expired nor been revoked, so that is the one to have here.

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

For the ways with a file, begin here. Make a folder that only you can open, and write the key into it:

```console
$ mkdir -m 700 ~/pinax-key && git -C ~/pinax crypt export-key ~/pinax-key/pinax.key
```

When the folder is there already, this says so and writes nothing. Look what is in it first: it may be the key of another store.

If you wrote it already with the line that `pinax init` printed, or saved it in your home on the first start, move that file, `pinax.key`, from your home into this folder.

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

With a password there is no file to bring, and Pinax does all of it on its own screens: [open it there](/pinax/guides/use-a-second-machine/#in-pinax). In a terminal, leave out `--key-file`, and open the store after. It asks for the password:

```sh unrun="it asks for the password at a terminal"
pinax clone git@github.com:ana/pinax.git ~/pinax
pinax encrypt --unlock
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

With a password there is nothing for it to do: you alone type it, in Pinax's own window or in a terminal of your own, and never in the chat.

With a file, it can write it, store it with your password manager's command, and compare. You sign in, and you say where the copy is.
