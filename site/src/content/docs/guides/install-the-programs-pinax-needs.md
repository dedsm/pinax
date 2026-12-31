---
title: Install the programs Pinax needs
description: Put git and git-crypt on your computer, on Linux or a Mac, and know what they are for.
---

Pinax needs two free programs. When one is not there, Pinax says so before it makes a store or brings one here, and shows the line that installs it. This page is for when that line is not enough, or when someone else looks after your computer.

- **git** keeps every version of your pages, so that nothing you write is lost and each change can be undone.
- **git-crypt** encrypts what leaves your computer, so that only you can open it.

If you installed Pinax with Nix, both came with it.

## Which of them is there

Open the program `Terminal`, copy this into it and press Enter. It prints where each one is, and nothing for one that is missing:

```sh unrun="it looks at the programs of your own computer"
command -v git
command -v git-crypt
```

On a Mac, `git` can be named here though it is not installed: the first time it runs, macOS offers to install Apple's tools. The line for a Mac below brings a git of its own.

## Install what is missing

Copy the line of your system into `Terminal` and press Enter. It installs what is missing and leaves what is there. On Linux it asks for the password of your computer, and shows nothing while you type it.

### Ubuntu, Debian or Linux Mint

```sh unrun="it installs programs from the network"
sudo apt install git git-crypt
```

If it says that it cannot find `git-crypt`, bring the list of programs up to date first, then run the line again:

```sh unrun="it brings the list of programs up to date over the network"
sudo apt update
```

On Ubuntu, `git-crypt` is in the part of the list called `universe`. A computer that was set up without it needs `sudo add-apt-repository universe` once.

### Fedora

```sh unrun="it installs programs from the network"
sudo dnf install git git-crypt
```

### Arch

```sh unrun="it installs programs from the network"
sudo pacman -S git git-crypt
```

### openSUSE

```sh unrun="it installs programs from the network"
sudo zypper install git git-crypt
```

### Alpine

```sh unrun="it installs programs from the network"
sudo apk add git git-crypt
```

### A Mac

Homebrew brings free programs to a Mac. If you do not have it, get its installer from [its website](https://brew.sh/): the file that ends in `.pkg`. Open it, and it asks for the password of your Mac. Then open a new `Terminal`:

```sh unrun="it installs programs from the network"
brew install git git-crypt
```

If the terminal says that it does not know `brew`, write the whole path once: `/opt/homebrew/bin/brew` in place of `brew`.

### Another system

Look for `git` and `git-crypt` in the program that installs others on your computer: nearly every Linux has both. When yours has no `git-crypt`, [Nix](https://nixos.org/download/) brings it on any of them:

```sh unrun="it installs programs from the network"
nix --extra-experimental-features "nix-command flakes" profile install nixpkgs#git nixpkgs#git-crypt
```

## Go on in Pinax

Go back to Pinax and press `Look again`. When both are there, it goes on with making your store, or bringing it here.

If it still says that one is missing, look at the last lines in `Terminal`: they say what went wrong. If the terminal finds the program and Pinax does not, close Pinax and open it again.

## When someone else looks after your computer

A computer from work may not let you install programs. Send who looks after it this:

> Please install `git` and `git-crypt` on my computer. Both are free programs, and nearly every Linux has them among its own. On a Mac, Homebrew has them. They run only when I use them: nothing of theirs stays running, and neither opens a connection of its own accord.

## Have your agent do it

Tell your agent:

> Pinax needs git and git-crypt. See which of them is missing here, tell me the line that installs it and what comes with it, and run it once I say yes.
