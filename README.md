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

Pinax is a Nix flake. To install the command alone, follow
[Your first store](https://dedsm.github.io/pinax/tutorials/your-first-store/); to try it, run
`nix run github:dedsm/pinax -- --help`. With [Home Manager](https://github.com/nix-community/home-manager):

```nix
{
  inputs.pinax.url = "github:dedsm/pinax";

  # in your Home Manager configuration:
  imports = [ inputs.pinax.homeManagerModules.default ];
  programs.pinax.enable = true;
}
```

The module installs the command with the git-crypt it uses, a notifier (it looks every 15 minutes, and speaks only when
your schedule says so), and the skill and session hook for Claude Code and Antigravity. Claude Code's hook also has to
be added to `~/.claude/settings.json`: the entries are in `programs.pinax.claudeCode.sessionStart`. The options are in
[`nix/module.nix`](nix/module.nix).

Pinax is at 0.1.0, before its first release: its format and its commands may still change. It builds for Linux (x86-64 and
ARM) and for macOS on Apple silicon. CI tests Linux alone for now.

## Develop

[AGENTS.md](AGENTS.md) has the rules, the commands and the map of the repository, for people and agents alike. Pinax is
built by coding agents, through [a loop](.claude/skills/pinax/README.md) that writes the tests first and reviews every
change.

## Licence

MIT. See [LICENSE](LICENSE).
