---
trigger: model_decision
description: "Governance: the CLI, schema and hooks are shipped by the pinax CLI, never edited here; the duty to report CLI bugs; how conventions change and reach each machine (template versions, pinax sync). Read before proposing any change to rules, schema or hooks, or when the CLI misbehaves."
---

# ⚠️ Governance — the CLI, schema, and hook are shipped by the CLI (do not edit here)

The `pinax` CLI, the schema it enforces, and the pre-commit hook are **canonical artifacts shipped
from the pinax repository**. The copies on this machine are installed builds of it.

**If a check, the schema, or a hook needs to change** — a new `status`/`kind` value, a new field,
a relaxed rule, a different hook — **STOP and ask the owner to change it in the pinax repository**, then
rebuild and run `/pinax --sync`. Never:

- hand-edit the deployed `pinax` binary or the `pre-commit` hook,
- work around a failing `pinax check` by loosening/deleting the rule locally, or
- `git commit --no-verify` to bypass the gate to force a malformed page in.

A failing gate means either the page is wrong (fix the page) or the schema should change (a
pinax change the owner makes) — never a local workaround.

The CLI has a test suite in its repository, but real usage is still the test, and you are the
harness. The duty to notice: if the CLI itself ever misbehaves — mangled frontmatter after a
write, a wrong date, a corrupted index or log, an exit code that contradicts what actually
happened — **treat it as a bug, not as something to work around**. Stop, tell the owner exactly what
you observed (command, input, expected vs actual), and propose the fix as a change to
the pinax repository. Never silently hand-repair what a writer got wrong without flagging it.

# Maintaining the conventions (keep machines in sync)

This manual, the `pinax` CLI, and the store scaffold are the **canonical pinax template**,
version-controlled in the pinax repository:

- **Template (canonical):** this manual (`AGENTS.md`, plus the `CLAUDE.md` stub that imports it
  for Claude Code) + the empty scaffold, built into the CLI; its tables of fields, values,
  settings and commands are generated from the CLI's own declarations.
- **CLI + schema (mechanism):** the `pinax` binary on `PATH`. The four git hooks (pre-commit gate,
  commit-msg, pre-push, post-commit auto-push) are shims that `pinax hooks --install` writes and
  the CLI runs; `pinax init`, `pinax clone` and `pinax encrypt --unlock` install them, so there
  is no other copy to drift.
- **Skill (mechanism):** the `/pinax` skill.

The store's **content** (pages, `index.md`, `log.md`) is never templated — only the
scaffold/manual/CLI.

**To change the conventions** — buckets, page schema/frontmatter, the `pinax` CLI or its checks,
the hook, workflows, guardrails, or the skill's behavior:

1. Change the template, the CLI or the skill in the pinax repository; the store format version
   (the `pinax-template` comment at the top of this file) is the CLI's own.
2. Rebuild each machine — the new build carries the updated template + CLI.
3. On each machine, run **`pinax sync`** — the CLI refreshes the store mechanically (this manual,
   missing buckets/scaffold, `pinax.toml` cleared of the settings Pinax no longer has, normalize, reindex, untrack) and stamps, **unless** the version gap
   crosses a registered judgment migration, in which case it stops before stamping and
   **`/pinax --sync`** finishes the job (diff-and-ask frontmatter backfill, then stamp last).
   (The rebuild in step 2 — not sync — refreshes the hooks.) A store that was never encrypted
   (`plain`) is not synced. Sync runs in place: never copy, move or back up the store around it
   (git history and the auto-push are the backup, a revert the rollback).

`pinax check` prints a note whenever the store's `.pinax-version` is behind the CLI, so a machine
that has rebuilt but not synced says so on every commit. The stamp is written **last**, after the
migration succeeds — an interrupted sync therefore leaves the store visibly behind rather than
silently claiming to be current (which would make the next sync skip it).

Nothing creates a missing store for you: `pinax init <dir>` makes an encrypted one and
`pinax clone <url> <dir>` copies one. Neither updates an existing store's content — `pinax sync`
(plus `/pinax --sync` when a judgment backfill is pending) is how existing stores catch up.
Pure content edits (adding/updating pages) need none of this.
