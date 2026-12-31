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

If you connected your agents with `pinax setup`, they keep the skill of the older one, and with Nix their hook and your reminders go on running the older Pinax itself, until you do it again. So does the Pinax app, if `pinax setup` added it: this alone brings it up to date, and with it the browser it is made of, whose security fixes you want:

```sh unrun="it asks before it writes"
pinax setup
```

Whichever way, a newer Pinax may bring a newer manual for your agent. `pinax health` says so, and the app does under `About your store`:
`the store's manual is not this Pinax's — run pinax sync`. This writes it into the store and commits it. Commit your own changes first:

```console
$ pinax sync --dry-run
pinax sync (dry run, v24 → v24):
...
$ pinax sync
mechanical phase: nothing to do
store already stamped v24
```

In the pages you wrote it puts the fields in order, and gives [each milestone](/pinax/guides/plan-the-quarter/#choose-the-new-ones) that has no code yet its code. It changes nothing else in them.

A store made before Pinax kept tasks among its files has them on a branch of its own, `pinax-tasks`. Until you sync, the day says that they
`wait to be moved into the store`, and nothing changes them. The sync moves them all to the folder `tasks`, in one commit, and then takes the branch away.
When the branch holds a change that the move did not have, from another computer for instance, the sync says so with the command that shows it, and leaves the branch.
On each of your computers, install the newer Pinax before you sync there.

When the manual changed, the last lines are `check against the new manual:` and the files where you wrote something for your agent, such as `PERSONAL.md`.
What you wrote there may now go against the manual. Read them, or have your agent do it:

> /pinax --sync I ran the sync already: read what I wrote for you against the new manual

It tells you each line that goes against the manual, and what it would write in its place. It changes nothing before you agree.

Last of all, `pinax sync` says what is new in Pinax since you last ran it, under `New in Pinax since the last sync:`, each thing once, with how to get or
try it. Until then `pinax health` and the app say how much waits: `2 new in Pinax — run pinax sync`. While the store's manual is behind they say only that,
since the same sync settles both. If your agent runs the sync, with `/pinax --sync`, it tells you what
is new and offers to set up what needs it.

If you use the store on two computers, the one with the older Pinax says `the store was synced by a newer Pinax — bring this machine up to date`.
Install the newer Pinax there too. Until then it leaves the manual as it is. A Pinax from before `.pinax-synced`, 0.5.0 or older, says nothing and puts its older manual
back when it syncs, so bring that computer up to date before you sync there.

## Keep pages short

A page that is read whole is one that you and your agent can trust. `pinax review` lists the ones that have grown too long, the longest first, under
`Oversized`, when there are any. What is over can move to a page beside it, its history, named after it:

```console
$ pinax new project berth-feed --title "Berth data feed" --status active
projects/berth-feed.md
$ pinax new resource berth-feed-history --title "Berth data feed: what is over" --status done --parent berth-feed
resources/berth-feed-history.md
$ pinax review
...
History not linked (1)
  berth-feed-history ↑ berth-feed
...
```

`History not linked` names a history that its page does not lead to. Write `History: [[berth-feed-history]]` as the last line of the page, and it is gone from there.

A page can be long on purpose, such as a list you look things up in. Say so, and it is not listed again:

```console
$ pinax set berth-feed kept_long true
projects/berth-feed.md: kept_long = true
$ pinax commit projects resources
...
 create mode 100644 resources/berth-feed-history.md
```

How long is too long is a setting, `pages.max_characters`.

## Have your agent put a subject in order

After some months the same fact stands on several pages, and they no longer agree. Your agent can go through all that the store says of a subject and
put it in order. Commit your own changes first, then name the subject:

> /pinax --consolidate the berths at Halmsund

Or have it go through everything, one subject after another. It may stop after any of them and go on another day:

> /pinax --consolidate

An agent that takes no such command does the same when you ask in your own words:

> Put what my store says of the berths at Halmsund in order, by the rules for a round.

What to expect:

- **Each fact is on one page**, with its date and its source. The other pages link to it. What is over moves to a page's history, and a page that is
  still too long is split.
- **It asks you nothing on the way.** Asking for it is your yes. Where pages disagree, the newest source with a date wins. Where none settles it, the page says
  so, with both.
- **It is checked.** When more than five pages changed, a second agent looks for each thing that was taken out, and puts back what is missing.
- **Each subject is one commit**, or two when it is a person. What your pages said before stays in git, and your agent can put one subject back as it
  was: it can be taken back without the others, as long as nothing changed the same pages since.

At the end it tells you what moved where, what no source settles, and which tasks and questions follow. It adds those tasks when you agree.
Read what it wrote: it can take a while over a large subject, and it is your store.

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

Pinax can show a notification on your desktop when something is late, owed or quiet, or your store needs you: the one in `~/pinax`, or the one that `local.toml` names (below). When you make your store in the app or your browser, or bring one there, it offers to start the reminders before its last screen. At any other time, this starts them:

```sh unrun="it asks before it writes"
pinax setup
```

It asks about your agents first, and then about the reminders: answer `y` to that one. From then on your computer looks every 15 minutes whether it
is time. If you use [Pinax's module for Home Manager](/pinax/guides/connect-an-agent/#with-home-manager), that is done already. Run it again after you
install a newer Pinax.

When a reminder says that it does not find git, run it again too, in a terminal where git works: a reminder looks for git where it was when you last did.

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
`~/.config/pinax/local.toml`, which is not in the store. Any other one there is an error, and then nothing you set there for the store counts. At its top, before any table, it may say where your store is (`store = "~/notes"`) and how many seconds a fetch may take (`fetch_timeout = 9`). This turns the notifications off
there, with the full path of your store in place of this one:

```toml
[stores."/home/ana/pinax".notify]
enabled = false
```

To stop them for good, take the timer away. This asks about your agents first, where you answer `n` to keep them connected, and about [the app](/pinax/guides/open-pinax-as-an-app/) last, when you have it:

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
the store on it, lock it. That makes every file unreadable and takes the key away from this computer, so first be sure that you have what opens it, which `pinax encrypt --status` names: the
password, the key file you put away, or your GPG key.

```console
$ pinax encrypt --status
state: unlocked
opens with: a key file alone
$ git -C ~/pinax crypt export-key ~/pinax.key
$ pinax encrypt --lock
locked: the working tree is ciphertext and the key is gone from this checkout
~/pinax.key is this store's key, and whoever has it opens the store: put it where you keep your secrets, off this computer, then delete it here
$ pinax encrypt --unlock --key-file ~/pinax.key
...
unlocked
```

The line with `export-key` writes a copy of the key: do not leave it on a computer you lock, as the lock itself says here.

With a password or a GPG key, leave that line out, and `--key-file` too. Then `pinax encrypt --unlock` asks for the password, in your terminal, or gpg asks for the PIN of your key.

You can open it in Pinax too. While the store is locked, each page there says `Your brain is locked` and asks for what opens it: the password, `Use the key file…`, or `Use your GPG key` when that key is on this computer. When none of them is there, it says what to type in a terminal. Once it is open, the page you were on is there, and so is every other window of Pinax that is open.

## Take Pinax off

If you installed Pinax with the line that begins with `curl`, this takes it off:

```sh unrun="it asks before it takes anything away"
pinax uninstall
```

It says what it would take away, and asks once: what `pinax setup` wrote, the app with it, the line that lets your terminal find Pinax, and Pinax itself. What is yours stays: your store, and your settings on this computer, `~/.config/pinax/local.toml`, if there are any.

If you installed it with Nix, take away what `pinax setup` wrote, and then the program:

```sh unrun="it asks before it takes anything away"
pinax setup --remove
nix --extra-experimental-features "nix-command flakes" profile remove pinax
```

With Home Manager, take Pinax's module out of your configuration, and switch.

The store is a folder of files with git, and it stays with its key in it. Its two hooks stay too: one refuses each commit that Pinax does not make, and the other runs Pinax before anything is sent. So do one of two things.

To go on with git alone, delete the two hooks. If your store is in another folder than `~/pinax`, put that folder in its place, here and below:

```sh unrun="it takes the hooks out of a store that Pinax is still used with"
rm ~/pinax/.git/hooks/pre-commit ~/pinax/.git/hooks/pre-push
```

Git still runs git-crypt to encrypt each file, so keep it on the computer. If Pinax came with Nix or Home Manager, the store uses the git-crypt that came with it, which goes too. Install git-crypt by itself, and have the store use that one:

```sh unrun="it is for a store that Pinax is no longer used with"
git -C ~/pinax config filter.git-crypt.smudge "git-crypt smudge"
git -C ~/pinax config filter.git-crypt.clean "git-crypt clean"
git -C ~/pinax config diff.git-crypt.textconv "git-crypt diff"
```

Nothing checks your pages from then on, and nothing stops a file that is not encrypted from being sent.

To go on with Pinax, install it again, the same way or another. Then point the store at it:

```console
$ pinax hooks --install && pinax encrypt --repoint && pinax hooks --check
...
hooks: installed
```

## Have your agent do it

Tell your agent:

> See what my store needs, and mend it. Ask me before you change a page I wrote.

And for a setting:

> Remind me on Mondays and Thursdays at half past eight, and only when something changed.

It uses the same commands. It cannot unlock a store without your key.
