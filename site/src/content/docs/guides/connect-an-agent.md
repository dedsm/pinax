---
title: Connect an agent
description: Have your coding agent know your store wherever it starts, and say which folder is whose work.
---

In the folder of [your store](/pinax/tutorials/your-first-store/), an agent that reads `AGENTS.md` knows what to do: the store
brings its own manual. Connect it once, and it knows in every other folder too. You can say "note that" while you work
on something else, and it knows which of your projects a folder belongs to.

## Connect it

When you make your store in [the app or your browser](/pinax/tutorials/your-first-store/#make-the-store), or [bring one there](/pinax/guides/use-a-second-machine/#in-pinax), the last screen has a box for this, `Let Claude Code use your brain`. If you left it ticked, it is done.

At any other time, in the app or your browser:

1. Press the gear at the top right of any page. **Pinax on this computer** opens, and its box `Connected` says what is connected.
2. Press **Connect…**. It is there while something is left to connect.
3. Untick what you do not want, and press **Connect**.

In a terminal it is `pinax setup`. This is for Claude Code and Antigravity, however you installed Pinax, unless Home Manager did:

```sh unrun="it asks before it writes"
pinax setup
```

It says which folders it would write, one for each agent, and asks `Write this?`. Answer `y`. Each folder has a skill, which says how your store is
used, and a hook, which tells the agent two things as a session starts: what the store needs, and which page the folder belongs to, with the live projects under that page. Where you
[asked for reports of Pinax](/pinax/guides/look-after-the-store/#know-what-gets-in-your-agents-way), it tells the agent a third, to write them. Your
own settings stay as they are. Then it asks `Start the reminders?`. The [reminders](/pinax/guides/look-after-the-store/#when-it-reminds-you) are apart: a no to them leaves your agents connected. `pinax setup --yes` does both, and asks nothing. `pinax setup --no-reminders` leaves the reminders as they are, and does not ask about them.

If you installed Pinax without Nix, it last asks `Add the Pinax app to your menu?`, and says how large the download is. That is [Pinax as an app](/pinax/guides/open-pinax-as-an-app/), an extra: everything works without it, and `n` leaves it out. It asks again the next time. `--yes` does not add it: `pinax setup --yes --app` does.

A folder that is there already and that `pinax setup` did not write is left alone, and named. If you once put the skill there by hand,
move that folder away and begin again.

Run it again after you install a newer Pinax in a terminal: it brings what it wrote up to date. [An update from the page of Pinax](/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax) does that itself. This takes it away, and asks about the reminders and the app apart:

```sh unrun="it asks before it takes anything away"
pinax setup --remove
```

## With Home Manager

If you keep your programs with [Home Manager](https://github.com/nix-community/home-manager), Pinax's module does the same, and you do not need `pinax setup`:

```nix
{
  inputs.pinax.url = "github:dedsm/pinax";

  # in your Home Manager configuration:
  imports = [ inputs.pinax.homeManagerModules.default ];
  programs.pinax.enable = true;
}
```

It installs Pinax, connects both agents, and sends you [reminders](/pinax/guides/look-after-the-store/#when-it-reminds-you).
It looks after the store in `~/pinax`, or the one that [`local.toml`](/pinax/guides/look-after-the-store/#when-it-reminds-you) names. To leave a part out, turn it off:

```nix
programs.pinax.claudeCode.enable = false;    # nothing for Claude Code
programs.pinax.antigravity.enable = false;   # nothing for Antigravity
programs.pinax.notify.enable = false;        # no reminders
```

One part comes only when you ask for it, [Pinax as an app](/pinax/guides/open-pinax-as-an-app/) in your menu:

```nix
programs.pinax.app.enable = true;
```

## See that it is

Start the agent in any folder and ask it something only your store knows, such as "What should I pick up today?". If it
answers from your pages, it is connected.

## Say which folders it tracks

The first time an agent starts in a folder Pinax does not know, it does what you asked, and then asks you once which page
the folder belongs to. Tell it:

> Track this under the berth data feed.

or

> Never ask about this folder again.

or

> Ask me again in two weeks.

From then on, an agent that starts in a tracked folder knows the page, its next step, and the live projects under it with theirs. After a commit or a decision it
offers to write a line there, and writes it when you say yes. A repository is known by its remote, so another copy of
it, or the same one on another computer, belongs to the same page. A folder with no git is known by where it is.

You can say the same yourself. These are a repository and two folders, made up for this page:

```console
$ git init -q ~/code/berth-feed
$ git -C ~/code/berth-feed remote add origin git@github.com:ana/berth-feed.git
$ mkdir -p ~/code/trial ~/notes/taxes
$ pinax new project berth-feed --title "Berth data feed" --status active --next "ask the port for test credentials"
projects/berth-feed.md
```

`--dir` names the folder. Without it, it is the one you are in:

```console
$ pinax where --dir ~/code/berth-feed
workspace  github.com/ana/berth-feed
undecided  — pinax track <page> | pinax ignore | pinax snooze
likely     berth-feed
$ pinax track berth-feed --dir ~/code/berth-feed
projects/berth-feed.md: repos += github.com/ana/berth-feed
$ pinax ignore --dir ~/code/trial
workspaces.md: ignoring ~/code/trial
$ pinax snooze --dir ~/notes/taxes --days 14
workspaces.md: ~/notes/taxes snoozed until 2027-01-25
$ pinax commit projects workspaces.md
...
 create mode 100644 projects/berth-feed.md
```

This lists what you said of each:

```console
$ pinax where --all
tracked   github.com/ana/berth-feed  → berth-feed
ignored   ~/code/trial  (since 2027-01-11)
snoozed   ~/notes/taxes  until 2027-01-25
```

A page that is finished or in the archive lets go of its folders, and the agent asks again.
