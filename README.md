# Pinax

A local-first second brain that coding agents keep. Your goals, projects, people, meetings and notes live in a git
repository of plain markdown pages, encrypted before they leave your machine. You talk to your agent; it does most of
the writing. A command-line tool, `pinax`, owns the format, works out every view and refuses any change that breaks the
rules.

The name is Greek πίναξ, a tablet, and the *Pinakes* of Callimachus, the first library catalogue.

## What it does

- **Remembers.** "Track this", "note that", "log this": the agent files it on the right page and commits it.
- **Answers.** What is the state of a project, what is blocked, what moved in the last 30 days.
- **Says what to do now.** `pinax day` lists what to pick up and what is due, overdue or gone quiet; `pinax review` is
  the longer look, across goals and projects.
- **Prepares people work.** One-to-ones and group meetings with their open topics carried over, promises both ways,
  evidence as it happens, and performance reviews gathered from it.
- **Knows where you are.** A repository can be tied to a page, so an agent that starts there knows which work it is.

It links to your issue tracker instead of copying it, and keeps your personal tasks beside
its pages, encrypted as they are. Tasks kept in [dstask](https://github.com/naggie/dstask) can be brought in once.

## How it keeps your data

- **Plain files.** Markdown pages with typed frontmatter and `[[links]]`. Any editor opens them, and Obsidian can use the
  folder as a vault.
- **A gate on every commit.** `pinax commit` runs the same checks as `pinax check`: a broken link or an invalid field
  stops the commit, and a git hook refuses one made with `git commit`.
- **A gate on every push.** A git hook reads what a push would send, whoever pushes: a page in the clear stops it. With
  the encryption broken, such a page is committed readable on your computer until then.
- **Encrypted in git.** [git-crypt](https://github.com/AGWA/git-crypt) encrypts pages in every commit, so a remote holds
  only their ciphertext. File names stay readable, so the gate keeps people's names out of the paths of sensitive
  pages. The files in your unlocked working copy are plain text.
- **No service.** It needs no account and no server. A git remote is optional.

## Status

Pre-release (0.1.0), with no tagged version yet. The commands below work today; the format and the commands may still
change. It builds for Linux (x86-64 and ARM) and for macOS on Apple silicon. CI tests Linux alone for now.

## Install

Pinax is a Nix flake with a [Home Manager](https://github.com/nix-community/home-manager) module:

```nix
{
  inputs.pinax.url = "github:dedsm/pinax";

  # in your Home Manager configuration:
  imports = [ inputs.pinax.homeManagerModules.default ];
  programs.pinax.enable = true;
}
```

The module installs the CLI with the git-crypt it uses, a health notifier (every 15 minutes, only when your
schedule says so), and the skill and session hook for Claude Code and Antigravity. Claude Code's hook also has to be
added to `~/.claude/settings.json`: the entries are in `programs.pinax.claudeCode.sessionStart`. The options are in
[`nix/module.nix`](nix/module.nix).

To try the CLI alone: `nix run github:dedsm/pinax -- --help`.

## Start a store

```sh
pinax init ~/pinax                # a new store, its key encrypted to your GPG key
pinax clone <url> ~/pinax         # or a store you already have, on another machine
```

`pinax init --no-gpg` makes a store with no GPG key: export its key yourself with `git-crypt export-key`, and unlock a
clone with `pinax clone --key-file`. Keep the GPG key or that file somewhere safe: without it a clone cannot be read. A store lives at `~/pinax` unless `PINAX_DIR` or `--store` names another folder.

From then on, talk to your agent. The commands it uses are yours too:

| Command | What it does |
|---|---|
| `pinax day` | What to pick up today |
| `pinax web` | The same day in your browser, and every page, served to this machine alone; a date, a status, what is in focus and the next step are changed there, and work is finished, a thought is captured from any screen, the inbox is emptied into a page's history or a new project, and a meeting gets its topics, ticks, notes and decisions and is closed with the next one ready, each change a commit you can undo; a promise is settled there, and that can be undone too; with [hc](https://github.com/herdrdev/herdr-core) installed, an agent session beside the day or a page |
| `pinax review` | The wider briefing: goals, focus, blocked, overdue, quiet |
| `pinax q` | Find pages by their fields |
| `pinax capture` | Put something in the inbox |
| `pinax new`, `set`, `done`, `mv` | Create, change, finish and move pages |
| `pinax meet`, `evidence`, `perf` | Meetings, evidence and performance reviews |
| `pinax check` | Validate the store |
| `pinax commit` | Commit the paths you name |
| `pinax health` | Whether anything needs attention |

`pinax --help` lists them all. The views take `--json`, with versioned documents other programs can read.

## Develop

`scripts/dev test <path>` runs tests and `scripts/dev check` runs every check, both in a sandbox that never sees your
own store. [AGENTS.md](AGENTS.md) holds the rules and the map of the repository, for people and agents alike. The
design is in [`docs/design`](docs/design): the [architecture](docs/design/architecture/architecture.toml), the
[glossary](docs/design/architecture/glossary.md) of everything other programs may rely on, the
[decisions](docs/design/decisions) and the [stories](docs/design/epics/index.md).

Pinax is built by coding agents, through a loop that writes the tests first, reviews every change and watches its own
cost: [how it works](.claude/skills/pinax/README.md).

## Licence

MIT. See [LICENSE](LICENSE).
