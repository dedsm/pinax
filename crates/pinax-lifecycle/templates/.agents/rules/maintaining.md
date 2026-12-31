---
trigger: model_decision
description: "Governance: the CLI, schema and hooks are shipped by the pinax CLI, never edited here; the duty to report CLI bugs; how conventions change and reach each machine (template versions, pinax sync). Read before proposing any change to rules, schema or hooks, or when the CLI misbehaves."
---

# ⚠️ Governance — the CLI, schema, and hook are shipped by the CLI (do not edit here)

The `pinax` CLI, the schema it enforces, and the git hooks are **canonical artifacts shipped
from the pinax repository**. The copies on this machine are installed builds of it.

**If a check, the schema, or a hook needs to change** — a new `status`/`kind` value, a new field,
a relaxed rule, a different hook — **STOP and ask the owner to change it in the pinax repository**, then
bring Pinax up to date (below) and run `/pinax --sync`. Never:

- hand-edit the deployed `pinax` binary or the git hooks,
- work around a failing `pinax check` by loosening/deleting the rule locally, or
- commit with git and `--no-verify` to bypass the gate and force a malformed page in.

A failing gate means either the page is wrong (fix the page) or the schema should change (a
pinax change the owner makes) — never a local workaround.

The CLI has a test suite in its repository, but real usage is still the test, and you are the
harness. The duty to notice: if the CLI itself ever misbehaves — mangled frontmatter after a
write, a wrong date, a corrupted index or log, an exit code that contradicts what actually
happened — **treat it as a bug, not as something to work around**. Stop, tell the owner exactly what
you observed (command, input, expected vs actual), and propose the fix as a change to
the pinax repository. Never silently hand-repair what a writer got wrong without flagging it. Where the person asked for reports
(`reports.wanted`), write one too: `features.md`.

# Maintaining the conventions (keep machines in sync)

This manual, the `pinax` CLI, and the store scaffold are the **canonical pinax template**,
version-controlled in the pinax repository:

- **Template (canonical):** this manual (`AGENTS.md`, plus the `CLAUDE.md` stub that imports it
  for Claude Code) + the empty scaffold, built into the CLI; its tables of fields, values,
  settings and commands are generated from the CLI's own declarations.
- **CLI + schema (mechanism):** the `pinax` binary on `PATH`. The two git hooks (pre-commit,
  which refuses a commit made by hand, and pre-push, the look at what is sent) are written by
  `pinax hooks --install`; `pinax init`, `pinax clone` and `pinax encrypt --unlock` install them, so there
  is no other copy to drift.
- **Skill (mechanism):** the `/pinax` skill and the hook that tells a session of the store, written by
  `pinax setup`, or by Home Manager.

The store's **content** (pages, `index.md`, `log.md`) is never templated — only the
scaffold/manual/CLI.

**To change the conventions** — buckets, page schema/frontmatter, the `pinax` CLI or its checks,
the hook, workflows, guardrails, or the skill's behavior:

1. Change the template, the CLI or the skill in the pinax repository; the store format version
   (the `pinax-template` comment at the top of this file) is the CLI's own.
2. Bring Pinax up to date on each machine (below) — the new build carries the updated template + CLI.
3. On each machine, run **`pinax sync`** — the CLI refreshes the store mechanically (this
   manual, missing buckets/scaffold, `pinax.toml` cleared of the settings Pinax no longer has,
   normalize, a code to each milestone that has none, reindex, untrack) in one commit. It never writes the stamp: a store that has none
   is checked with `pinax check`, then stamped with `pinax version --stamp`. (Step 2 — not sync —
   refreshes the hooks.) A store that was never encrypted (`plain`) is not
   synced. Sync runs in place: never copy, move or back up the store around it (git history and
   the auto-push are the backup, a revert the rollback).

**How Pinax is brought up to date** depends on how it was installed, which `command -v pinax` shows (a path that leads into
`/nix/store` is Nix's):

- **With Nix:** the owner's rebuild (Home Manager), which also refreshes the hooks and what connects the agents. After
  `nix profile upgrade`, which does neither, run the two commands below, then `pinax encrypt --repoint`.
- **Without:** the install line again, `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh`,
  then `pinax setup` (the skill and the session hook, and apart from them the reminders' timer and the Pinax app. You
  run it with the owner's answers, which you ask in the chat: `--yes` connects the agents, starts the reminders and brings an app that is there up to
  date, `--no-reminders` beside it leaves the reminders as they are, for who wants none, and `--app` adds the app, or brings it up to date. The app can download about 125 MB) and
  `pinax hooks --install` (the store's git hooks).

Either way, **`pinax sync`** then brings the store's manual up to date. When that changed the manual, sync ends with
`check against the new manual:` and the files the owner wrote for agents. Read each against the manual as it is now: a line
conflicts when following it has an agent skip, replace or go around what the manual says; one that asks for more, or is
about what the manual leaves open, is the owner's. Tell the owner each conflict with its file and line, what the manual
says and the words you propose, and change nothing before the owner agrees. When something in Pinax is new to the store, sync
ends with `New in Pinax since the last sync:`, said once: tell the owner each thing in your report, offer to set up what needs it, and do so only on
their word (a line of their Nix configuration you show, and leave to them). Until somebody answered it, sync ends with
`ask the person: should agents write down what goes wrong with Pinax?`: ask them so, run the command of the two that they choose, and never answer it yourself.

`pinax check` prints a note, and `pinax health` a line, whenever the store's `.pinax-version` or its manual is not the
CLI's (and `pinax health` when something new was not told yet), so a machine that has rebuilt but not synced says so on every commit. When a newer Pinax synced the store, they ask
for this machine to be brought up to date, and sync refuses until it is. A sync that is interrupted or refused puts the store back as it was.

Nothing creates a missing store for you: `pinax init <dir>` makes an encrypted one and
`pinax clone <url> <dir>` copies one. Neither updates an existing store's content — `pinax sync`
is how existing stores catch up.
Pure content edits (adding/updating pages) need none of this.
