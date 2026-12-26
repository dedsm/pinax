---
title: Look after the store
description: See what your store needs, change its settings, choose when it reminds you, and lock it.
---

A store asks for little. Once in a while, look at what it needs, and set it to how you work. You need
[a store](/pinax/tutorials/your-first-store/).

## See what it needs

```console
$ pinax health
```

It prints nothing when all is well. Otherwise each line says what is wrong and which command mends it: a hook that is
gone, commits that were not sent, a page nobody checked. A line that begins with `Workload` is about your work and not
about the store. `pinax day` has more of it. If you connected an agent, it hears the same lines when it starts.

`pinax check` looks at every page and link:

```console
$ pinax check
```

## After you install a newer Pinax

If you installed Pinax with the line that begins with `curl`, the same line brings the newer one, and the store finds it where
the old one was:

```sh unrun="it installs programs from the network"
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh
```

If Home Manager installs it, that also points the store at the new one. If you installed it with `nix profile`, bring the newer one:

```sh unrun="it installs programs from the network"
nix --extra-experimental-features "nix-command flakes" profile upgrade --all
```

That upgrades everything you installed this way. Then point the store at it:

```console
$ pinax hooks --install && pinax encrypt --repoint && pinax hooks --check
...
hooks: installed
```

If you connected your agents with `pinax setup`, they keep the skill of the older one, and with Nix their hook and your reminders go on running the older Pinax itself, until you do it again:

```sh unrun="it asks before it writes"
pinax setup
```

Whichever way, a newer Pinax may bring a newer manual for your agent. This writes it into the store and commits it. Commit your own changes first:

```console
$ pinax sync --dry-run
pinax sync (dry run, v23 → v23):
...
$ pinax sync
mechanical phase: nothing to do
store already stamped v23
```

It changes no page you wrote, other than to put its fields in order.

## Change a setting

This shows each setting, what it is now, and where that was said:

```console
$ pinax config
...
quiet.ordinary              21                                 default
...
```

They are in `pinax.toml`, in the store, each with a line that says what it does, commented out while it has its default.
[All the settings](/pinax/reference/settings/) are in the reference. To have work called quiet after ten days
and not after 21, for example:

```console
$ printf '\n[quiet]\nordinary = 10\n' >> ~/pinax/pinax.toml
$ pinax config --check
config ok
```

This adds a table at the end of the file. When the table is there already and not commented out, change its line instead.
A file with a mistake in it changes nothing: Pinax goes on with the defaults, and says so.

One page can have its own: `pinax set`, the page, `quiet_days` and a number. When you wonder why a page is called quiet,
`pinax config --page` and its name say which setting decided.

## When it reminds you

Pinax can show a notification on your desktop when something is late, owed or quiet, or the store in `~/pinax` needs you. This starts it:

```sh unrun="it asks before it writes"
pinax setup
```

It asks about your agents first, and then about the reminders: answer `y` to that one. From then on your computer looks every 15 minutes whether it
is time. If you use [Pinax's module for Home Manager](/pinax/guides/connect-an-agent/#with-home-manager), that is done already. Run it again after you
install a newer Pinax.

When it is time, is yours to say. At first it is Monday at 10:00:

```console
$ printf '\n[notify]\ndays = ["mon", "thu"]\nat = "08:30"\nrepeat = "change"\n' >> ~/pinax/pinax.toml
$ pinax config --check
config ok
$ pinax notify --status
...
schedule:      mon thu at 08:30 (local time), repeat change
...
```

With `repeat = "change"` it comes only when something is new. If the computer was asleep at that time, it comes when it wakes. It counts your
meetings and reviews, and names none.

These settings, and the few others that [the reference](/pinax/reference/settings/) marks `local.toml`, can be set for one computer alone, in
`~/.config/pinax/local.toml`, which is not in the store. Any other one there is an error, and then nothing you set there for the store counts. This turns the notifications off
there, with the full path of your store in place of this one:

```toml
[stores."/home/ana/pinax".notify]
enabled = false
```

To stop them for good, take the timer away. This asks about your agents first, where you answer `n` to keep them connected:

```sh unrun="it asks before it takes anything away"
pinax setup --remove
```

With Home Manager, set `programs.pinax.notify.enable = false` in place of that. To have a program of your own show the reminder, give its command as
`programs.pinax.notify.sender`: it gets the message as its last word.

Commit what you changed in the store:

```console
$ pinax commit pinax.toml
...
 1 file changed, 0 insertions(+), 0 deletions(-)
```

## Lock it, and open it again

While the store is unlocked, its files can be read by whoever can open them. If you lend the computer, or stop using
the store on it, lock it. That makes every file unreadable and takes the key away from this computer, so first be sure that you have what opens it: the
key file you put away, or your GPG key.

```console
$ pinax encrypt --status
state: unlocked
$ git -C ~/pinax crypt export-key ~/pinax.key
$ pinax encrypt --lock
locked: the working tree is ciphertext and the key is gone from this checkout
$ pinax encrypt --unlock --key-file ~/pinax.key
...
unlocked
```

With a GPG key, leave out `--key-file`. The second line writes a copy of the key: do not leave it on a computer you lock.

## Have your agent do it

Tell your agent:

> See what my store needs, and mend it. Ask me before you change a page I wrote.

And for a setting:

> Remind me on Mondays and Thursdays at half past eight, and only when something changed.

It uses the same commands. It cannot unlock a store without your key.
