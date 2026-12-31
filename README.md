# Pinax

A second brain in plain files on your own computer, which your coding agent keeps for you. You talk, it writes, and
`pinax`, a command-line tool, refuses any change that breaks the rules.

<a href="https://dedsm.github.io/pinax/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://dedsm.github.io/pinax/pictures/day-busy-dark-wide.png">
    <img alt="The day in Pinax: what is late, what is soon, what is in focus, and the meetings that come up" src="https://dedsm.github.io/pinax/pictures/day-busy-light-wide.png">
  </picture>
</a>

**[dedsm.github.io/pinax](https://dedsm.github.io/pinax/)** has a first tutorial, guides, every command and setting,
and why Pinax is as it is.

## What it does

- **Remembers.** "Track this", "note that": your agent files it on the right page and commits it.
- **Answers.** What is blocked, what moved this month, how a project stands.
- **Says what to do now.** What to pick up, and what is due, late or gone quiet, in a terminal or in your browser.
- **Gets your meetings ready.** Topics carried over, promises both ways, and evidence for performance reviews.
- **Knows where you are.** A repository can belong to a page, so an agent that starts there knows which work it is.
- **Keeps your tasks.** Beside your pages, and encrypted as they are.
- **Keeps it yours.** Markdown in git, encrypted before it leaves your computer, with no account and no server.

## Install

Your coding agent can do it with you, and open the screen where you make your store. Give it this sentence, and answer what it asks:

```text
Follow https://dedsm.github.io/pinax/install-with-an-agent.md to set up Pinax with me.
```

Or do it yourself. On Linux (x86-64 or ARM, with glibc 2.35 or later, as Ubuntu 22.04 and Debian 12 have), or on a Mac with Apple silicon and macOS 15 or later, with `git`, `git-crypt`
and `curl` there:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh
```

It puts `pinax` in `~/.local/bin`. The same line again brings the newest release.
While the [page of releases](https://github.com/dedsm/pinax/releases) has none, it finds nothing: use Nix, below.
[Your first store](https://dedsm.github.io/pinax/tutorials/your-first-store/) goes on from there, and says how to install
git-crypt. If you download the archive in a browser instead, macOS does not start what is in it until
`xattr -d com.apple.quarantine ~/.local/bin/pinax` takes its mark off.

The other way is [Nix](https://nixos.org/download/), which brings git and git-crypt too, from what `main` holds today:

```sh
nix --extra-experimental-features "nix-command flakes" profile install nixpkgs#git github:dedsm/pinax github:dedsm/pinax#git-crypt
```

Either way, connect your agents then, Claude Code and Antigravity, so that a new session of theirs knows your store in any folder:

```sh
pinax setup
```

It says which folders it would write, and asks. Then it offers reminders, with a question of their own: a timer looks every 15 minutes whether one is due, and shows it on your desktop.
If you installed Pinax without Nix, it last offers [the app](https://dedsm.github.io/pinax/guides/open-pinax-as-an-app/), Pinax in your menu with a window of its own. It is an extra: it downloads about 125 MB, and on an Ubuntu since 23.10 its window opens only once you give it leave, with a command that `pinax setup` prints.
Installed with the line that begins with `curl`, Pinax updates itself from its page, `Pinax on this computer`, and brings this along. Run `pinax setup` again after an update in a terminal. `pinax setup --remove` stops the reminders and takes away what it wrote. Home Manager connects your agents and starts the reminders for you, and adds the app when you ask for it with `programs.pinax.app.enable = true`.

To take Pinax off, when the line that begins with `curl` installed it:

```sh
pinax uninstall
```

It says what it would take away, and asks. If you installed it with Nix, run `pinax setup --remove`, and then:

```sh
nix --extra-experimental-features "nix-command flakes" profile remove pinax
```

With Home Manager, take the module out of your configuration. Whichever way, your store stays, encrypted in git and with its key in it. You go on with it once Pinax is installed again, or with git and
git-crypt alone, once you delete its two hooks, `pre-commit` and `pre-push` in the store's `.git/hooks`, and git finds a git-crypt that stays. [Look after the store](https://dedsm.github.io/pinax/guides/look-after-the-store/#take-pinax-off) has the commands for both.

To try Pinax with Nix, run `nix run github:dedsm/pinax -- --help`. With [Home Manager](https://github.com/nix-community/home-manager):

```nix
{
  inputs.pinax.url = "github:dedsm/pinax";

  # in your Home Manager configuration:
  imports = [ inputs.pinax.homeManagerModules.default ];
  programs.pinax.enable = true;
}
```

The module installs the command with the git-crypt it uses, and what `pinax setup` does: the folders of Claude Code and Antigravity, and the
reminders, which come only when your schedule says so. With `programs.pinax.app.enable = true;` it adds Pinax to your menu,
[an app](https://dedsm.github.io/pinax/guides/open-pinax-as-an-app/) with a window of its own. The options are in
[`nix/module.nix`](nix/module.nix).

Pinax is young: its format and its commands may still change. It builds for Linux (x86-64 and
ARM) and for macOS on Apple silicon. CI tests Linux alone for now.

## Develop

[AGENTS.md](AGENTS.md) has the rules, the commands and the map of the repository, for people and agents alike. Pinax is
built by coding agents, through [a loop](.claude/skills/pinax/README.md) that writes the tests first and reviews every
change.

## Licence

MIT. See [LICENSE](LICENSE). The words Pinax offers as a password are of the [long word list](crates/pinax-age/data/README.md) of the Electronic Frontier
Foundation, under the Creative Commons Attribution licence.
