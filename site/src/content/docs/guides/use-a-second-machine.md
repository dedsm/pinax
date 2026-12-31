---
title: Use Pinax on a second machine
description: Send your store to a private git remote, open it on another computer, and go from one to the other.
---

You have [a store](/pinax/tutorials/your-first-store/) on one computer, and want the same pages and tasks on another. A git
remote stands between the two. It holds only encrypted text, but it does show the names of your files, so keep it
private. [How the encryption works](/pinax/explanation/how-the-encryption-works/) says what else it shows.

## On the first machine

Look whether the store is as it should be:

```console
$ pinax encrypt --status
state: unlocked
opens with: a key file alone
```

Make an empty private repository where you keep others, with no README in it. Give the store its address, which is another than this one:

```console
$ git -C ~/pinax remote add origin git@github.com:ana/pinax.git
```

Then send it:

```sh unrun="it sends the store over the network"
git -C ~/pinax push -u origin main
```

Before it is sent, a hook looks at each file, and stops if one is not encrypted. From now on `pinax commit` sends what it commits, and a task is sent as
you add or change it.

`opens with` says what the other computer needs. When it names a password or a GPG key, you carry no file: go on with the second machine. [A password](/pinax/guides/keep-the-stores-key/#with-a-password) is the simplest.

With a key file alone, the other computer needs the store's key. If you put a copy away when you made the store, use that one. If not, write one:

```sh unrun="it writes the key of the store beside it"
git -C ~/pinax crypt export-key ~/pinax.key
```

Carry `pinax.key` to the other computer by a way you trust: a USB stick, or a password manager. Never by the remote. [Keep the store's key](/pinax/guides/keep-the-stores-key/) has
the ways, and how to know that the copy is good.

## On the second machine

Install Pinax, as on the first one. With git, git-crypt and curl there, that is:

```sh unrun="it installs programs from the network"
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh
```

[Your first store](/pinax/tutorials/your-first-store/#install-pinax) says how to get what is missing, and how to do it with Nix.

Give git your name and your address, as for any repository. Then bring the store, in Pinax or in a terminal. Either way this computer has to reach the remote: [Sign in to a private address](/pinax/guides/sign-in-to-a-private-address/) says how.

### In Pinax

This is for a store with a password, and it does as well with a key file or a GPG key. Open Pinax, [in your browser](/pinax/tutorials/your-first-store/#make-the-store) or [as an app](/pinax/guides/open-pinax-as-an-app/), and it greets you, as there is no store here yet.

1. Press **Open a brain you have**. A store is called a brain there.
2. Put the address of your store in **Address**. **Keep it in** has the folder it goes to: leave it as it is, or type another.
3. Press **Bring it here**. It can take some minutes. **Stop** ends it, and leaves nothing on this computer.
4. Type the password in **Password**, and press **Open my brain**. If it is wrong it says so, nothing is changed, and you can try again as often as you like.
5. It offers to [connect your agent](/pinax/guides/connect-an-agent/) and to start [the reminders](/pinax/guides/look-after-the-store/#when-it-reminds-you) on this computer, when there is something left to do. Untick what you do not want, and press **Connect**, or **Not now**.
6. Press **Go to your day**.

If the store has no password, step 4 has another button in its place: `Use the key file…`, which asks for the file you carried, or `Use your GPG key`, when that key is on this computer. If it has a password and another way in too, that one is under it: `Use the key file instead…` or `Use your GPG key instead`.

When it says `Your brain could not be brought here`, git's own words are under it. Nothing was left on this computer, and what you typed is still there.

### In a terminal

Bring the store with the key you carried:

```sh unrun="it brings the store over the network"
pinax clone git@github.com:ana/pinax.git ~/pinax --key-file ~/pinax.key
pinax day
```

Use `pinax clone` and not `git clone`, which leaves out the hooks and the encryption. When it is done, [keep the key
somewhere safe](/pinax/guides/keep-the-stores-key/) and delete the file from both computers. That holds for a file you opened it with in Pinax too.

If the store has a password, or is encrypted to your GPG key, there is no key file. Leave out `--key-file`, and unlock the store after. It asks for the password, or it needs that GPG key on this machine:

```sh unrun="it asks for a password or a GPG key"
pinax encrypt --unlock
```

What is of one machine stays there: its settings in `~/.config/pinax/local.toml`, and what you have seen in the app.

## When you change machines

Pinax sends, and does not fetch by itself. Before you write on a computer you come back to, bring what the other sent:

```sh unrun="it needs a remote"
git -C ~/pinax pull --rebase
```

`pinax health` says when there is something to bring, and so does the hook that starts an agent's session. Commit before
you leave a computer: what is not committed is not sent.

## When both wrote at once

If you forget, `pinax commit` says `not pushed`, and names the files that changed on both. Your commit is safe on this
computer, and nowhere else. Git cannot merge encrypted files, so you begin from what the other computer sent, and put what you
wrote here on top of it, page by page. It is for you to do and not for your agent: only you know which words to keep.

Commit anything that is still open first: the second line throws away what is not committed. The first keeps all your
commits under the name `mine`:

```sh unrun="it needs two computers that wrote at once"
git -C ~/pinax branch mine
git -C ~/pinax reset --hard origin/main
git -C ~/pinax diff --name-only origin/main...mine
```

The last line lists every file you changed here, which can be more than `pinax commit` named. Bring back each one, or it is
lost with `mine`. Only `index.md` needs nothing: Pinax makes it again. Here the list has two pages, `projects/berth-feed.md` and
`projects/cranes.md`. See how yours are different from what is there now, then take them:

```sh unrun="it needs two computers that wrote at once"
git -C ~/pinax diff origin/main mine -- projects/berth-feed.md projects/cranes.md
git -C ~/pinax checkout mine -- projects/berth-feed.md projects/cranes.md
```

In what the first of these prints, a line with `-` is the other computer's and a line with `+` is yours. The second puts your page in place of theirs. If
both changed it, open it now and write in what you want to keep of theirs.

Three things are done in another way. When a file of `tasks` is on the list, take it like a page only when it is a task you added here. What you did here to
a task that was there before, do again with `pinax task`: `pinax task done <id>` for one you finished, `<id>` being the first eight characters of the file's name. When `log.md` is on the list, do not take yours, which lacks the other's lines: add your
lines to the file that is there. When a file of `log-archive` is on the list, leave it as the other computer sent it: it holds
older lines alone, which Pinax moved out of `log.md`. When you moved a page or took one away, do that again.

Then commit all of it, and look whether something of yours is still missing. Your pages may say another status or next step than the other computer's did, and a
third page often still says the old thing: `--checked` tells `pinax commit` that you looked for it, and without it such a commit is refused.

```sh unrun="it needs two computers that wrote at once"
pinax commit --checked projects/berth-feed.md projects/cranes.md
git -C ~/pinax diff --stat HEAD mine
```

What it lists now is what the other computer wrote, `index.md` and the files of `log-archive`. When nothing of yours is among it, let go of the name:

```sh unrun="it needs two computers that wrote at once"
git -C ~/pinax branch -D mine
```
