---
status: accepted
date: 2026-12-26
---

# D-078: An agent is connected by one folder, and Pinax itself says and shows what the scripts did

Amends D-077, on what is installed without Nix, and D-001 (item 8), on what sends a reminder.

## Context

Home Manager gives Claude Code the skill as a loose folder and a script in `~/.local/bin`, and the person adds the script to `~/.claude/settings.json`. The script needs `jq`. Another script shows the reminders, started by a
timer. Without Nix none of it is there, and neither `jq` nor the entry can be asked of a person who follows one page.

Claude Code loads a folder under `~/.claude/skills/` that holds `.claude-plugin/plugin.json` as a plugin, its hooks included, with nothing in the settings. Tried on 2026-12-26 with 2.1.358, the folder holding a `SKILL.md` at its
root and `hooks/hooks.json`: copied, linked whole, and with each file linked as Home Manager does. In all three the plugin loaded, its SessionStart hook ran and the skill was still `/pinax`.

## Decision

1. **One folder for each agent**, with the skill and its hook together: `~/.claude/skills/pinax/` for Claude Code and `~/.gemini/config/plugins/pinax/` for Antigravity. Removing the folder undoes it. No settings file of the
   person's is written.
2. **`pinax setup` writes it, and Home Manager installs the same files**, made from one source. Two things differ: the path of Pinax in the hook, and the writer's mark in the manifest, by which `setup` knows its own. The files and
   the two marks are Store lifecycle's, and Home Manager reads them from there.
3. **`pinax session-start <agent>` is the hook**, in place of the script. It needs no program but Pinax's own.
4. **`pinax notify --show` shows a reminder**, in place of the other script, by the crate `notify-rust`, which does it on Linux and on a Mac from a program with no bundle of its own. So no program has to be installed for it. This
   takes back item 8 of D-001, by which the binary did not send them. The port `Notifier` is then defined in Attention.
5. **The declaration follows.** `skills/**` goes from Build and verification to Store lifecycle, whose crate embeds it beside the templates; the files stay where they are. Store lifecycle owns what an agent's folder holds, what the reminders'
   timer holds and when it runs, in one file that Home Manager reads too, and the ports that write and start them. The file system adapter writes both. Attention owns the frame of what a session is told at its start and each
   agent's form of it; the text of the workspace stays that of Workspaces, handed over by the composition root.
6. **Two adapters are new.** One shows a message by the crate, or by the command the person gave in its place, which it starts through the process toolkit: both are `Notifier`. The other starts and stops a timer, by systemd or by launchd: AGENTS.md's rule 3 asks for one adapter for each outside program, and here a machine has one of the two and never both, for one port.
   They are the crates `pinax-notifier` and `pinax-timer`. The timer's one file is `skills/reminders.json`: its name, its description and every how many minutes it runs. From it each side makes `OnCalendar` for systemd and the minutes
   for launchd, and the units have the same name whoever writes them, so that `setup` finds Home Manager's and leaves it.
   Whichever starts it, it looks after the store that `local.toml` names, else `~/pinax` (D-093), since a timer sees no `PINAX_DIR` of a shell, and `setup` says so. Nor does it see a shell's `PATH` (D-095).
   `uses` of Acceptance tests gains D-Bus: a test's desktop is a bus of its own, served by the crate `zbus` that `notify-rust` brings, so that what the desktop is sent is read with no message shown.

7. **The mark is the manifest's `installedBy`**, a field of Pinax's own. `claude plugin validate` (2.1.358) says of such a field that it is ignored at load. A folder with no such mark, or with Home Manager's, is never written to nor
   taken away by `setup`. Beside it, `files` lists what `setup` wrote, so that a later Pinax, which may have dropped or renamed one, takes away that and never a
   file of the person's. In the timer's files the mark is `X-InstalledBy` (systemd reads no key that begins with `X-`) and `InstalledBy` (launchd passes over a key it does not know).
8. **What a hook is given is read leniently.** Antigravity does not document its hook's input: the likely fields are read, and the folder the hook runs in stands in for a missing one.

## What was not taken

- **An entry in `~/.claude/settings.json`**: a file the person has made their own, or that Nix writes.
- **A marketplace for the plugin**: it asks a person for two more commands, and has a version of its own to keep in step with Pinax's.
- **The crate `service-manager`** for the timer: it writes services, for systemd and launchd among others, and no timer. So the unit's few lines are our own.
- **`notify-send` and `osascript`**: the first is one more program to install, under another name on each system, and the crate does what both do.
- **The timer's property list written by hand**: the crate `plist` escapes what a path may hold. A unit of systemd has no such crate for a timer, and is a few lines.
- **Asking for `jq`**: a fourth program to install, for what Pinax can print itself.

## Consequences

- A person who had put the entry in their settings by hand may take it out: until the script goes it says nothing.
- The module's option `claudeCode.sessionStart` and the script it names are deprecated, not removed: the option gives its entry and warns who reads it, the script says nothing, and both go in a later release. Decided on 2026-12-26: Pinax is
  in use, installed with Nix so that an update asks for no step by hand, and what a configuration may name is deprecated before it goes, as NixOS does. This ends what AGENTS.md said until then, that nothing landed is owed compatibility.
- After an update without Nix, `pinax setup` is run again for the new skill.
