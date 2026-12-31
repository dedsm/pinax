---
title: Sign in to a private address
description: Let this computer reach the private place your store is kept in, and know what git means when it cannot.
---

A store that is kept online is in a private repository, which lets in only the computers it knows. When this one is not among them yet, Pinax says `Your brain could not be brought here`, with what git said under it. You sign in once for each computer, and it holds for every
repository you have there. It has nothing to do with the password of your store, which is asked for after.

You need the address of your store. The website that keeps it shows it, often under `Clone`, and most show two: one that begins with `git@`, and one that begins with `https://`.

## With an address that begins with git@

This computer shows who it is with a key: a pair of files, one that never leaves this computer and one that you give to the website. This key is of this computer alone, and is another than the key of your store.

Look whether you have one. Open the program `Terminal`, copy this into it and press Enter:

```sh unrun="it looks at the keys of your own computer"
ls ~/.ssh/*.pub
```

When it names a file, such as `/home/you/.ssh/id_ed25519.pub`, you have one. When it says that there is none, make one:

```sh unrun="it asks where to keep a key and for a password"
ssh-keygen -t ed25519
```

It asks where to keep it: press Enter. Then it asks for a passphrase, twice. With one, nobody who takes the file can use it. Without one, press Enter both times.

Show the half that you give away, the file that ends in `.pub`:

```sh unrun="it prints a file of your own computer"
cat ~/.ssh/id_ed25519.pub
```

Copy the whole line. On the website, open the settings of your account and look for `SSH keys`: on GitHub it is `SSH and GPG keys`, then `New SSH key`. Paste the line there and save it.

Now meet the website once from here, with your own address in place of this one:

```sh unrun="it reaches your repository over the network"
git ls-remote git@github.com:ana/pinax.git
```

The first time, it says that it does not know this website and shows its fingerprint. Compare that with the one the website tells of itself in its help, then type `yes`. When a few lines with long numbers follow, this computer is let in.

If you gave the key a passphrase, tell it to this computer once after you start it, since Pinax and git's hooks cannot ask you for it:

```sh unrun="it asks for the passphrase of a key"
ssh-add
```

On a Mac, `ssh-add --apple-use-keychain` keeps it, so that you are not asked again.

## With an address that begins with https://

This one asks for a name and a password, and most websites take no password there but a token, which you make on the website. Git has to keep it, since Pinax does not ask you for it. If you can choose, take the address that begins with `git@`.

For GitHub, its own program `gh` does all of it: [install it](https://cli.github.com), then sign in and let git use it:

```sh unrun="it signs in over the network"
gh auth login
gh auth setup-git
```

For another website, look in its help for `credential helper` or `access token`. Then try your own address:

```sh unrun="it reaches your repository over the network"
git ls-remote https://github.com/ana/pinax.git
```

When it prints a few lines with long numbers and asks nothing, this computer is let in.

## Go on in Pinax

Go back to Pinax and press `Try again`. What you typed is still there. In a terminal, the `pinax clone` that failed left nothing on this computer, so the same line can be given again.

## What git says, and what it means

| Git says | What it means |
|---|---|
| `Permission denied (publickey)` | The website does not know the key of this computer, or the key has a passphrase that nobody told. Give the website the line of the file that ends in `.pub`, or tell this computer the passphrase |
| `Host key verification failed` | This computer has not met the website yet. The line with `git ls-remote` above does it, and asks you once |
| `could not read Username`, or `Authentication failed` | An address that begins with `https://`, and git has no token for it |
| `Repository not found`, or `does not appear to be a git repository` | The address has a letter wrong, or your account may not see it. Many websites say this in place of `private` |
| `Could not resolve host` | This computer is not online, or the name of the website is wrong |

## Have your agent do it

Tell your agent:

> This computer cannot reach the private repository my store is in. Its address is … See with `git ls-remote` what git says, tell me what is missing, and give me the lines for me to run. Do not ask for a password, a passphrase or a token.
