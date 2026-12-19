---
trigger: model_decision
description: "The store's settings: the pinax.toml tables and what each controls, the machine-only local.toml, the page fields that override a setting for one page (quiet_days, lead_days, ...), precedence with a worked table, and how to see what is in force. Read before changing a limit, threshold or notification schedule, or when a page is quiet, due or over a limit for a reason you did not expect."
---

# Settings: `pinax.toml`, `local.toml`, `pinax config`

Every threshold the CLI applies is a key in `pinax.toml` (store root, tracked and encrypted like
every file), with a built-in default. **Never write a number a key owns into a page, a rule or a
reply** ("at most N goals"): say "the configured limits" and run `pinax config`.

- `pinax config` lists every key with its value and **where the value came from** (`default`,
  `pinax.toml`, `local.toml`), then the built-in rules that are not configurable. `--json` is the
  same as data, `--check` validates both files (exit 1 on any error), `--defaults` prints the
  scaffold the shipped `pinax.toml` is made from (every line commented out, so a store with
  no file behaves like one with the defaults), `--page <ref>` prints one page's chain (below).
- To change a setting: uncomment its line in `pinax.toml`, edit, `pinax config --check`, then
  `pinax commit pinax.toml`. An invalid file contributes nothing (the built-in values apply)
  and raises the `config` token; `pinax check` names the line.

## The keys

Each `[limits.<group>]` (`focus`, `active`, `tracking`) selects pages by `kinds`, `statuses`,
`attentions` (`none` = no `attention`) and `owner`; a page counts in every group that selects it,
and above `max` the `limit` token fires.

<!-- pinax:table config -->

A zero usually means "off" or "never": read the line `pinax config` prints for the key.

## `local.toml`: this machine only

`$XDG_CONFIG_HOME/pinax/local.toml` (`~/.config/pinax/` by default) holds one
`[stores."<absolute store path>"]` table per store with **only** `tasks.enabled`, the
`notify.*` keys (a machine may be quiet, or have no dstask, while the store's schedule stays) and
`session.agent`, in a `[stores."<path>".session]` table: the agent command a session on the
store runs, a list of words (default `["claude"]`). `session.agent` is `local.toml`'s
alone (`pinax.toml` refuses it), because the agent is a property of the machine. It is not in
the store. Any other key is an error; a bad value is a warning in `pinax check` and an error in
`pinax config --check`.

## Page fields that override a setting

| Field | On | Overrides |
|---|---|---|
| `quiet_days` | project, initiative, area | `quiet.<attention>`; inherited by descendants **without** an `attention` only, so an area's long threshold cannot loosen focus work. 0 = never quiet |
| `lead_days` | a page with `due` or dated milestones, or an ancestor | `due.lead_days` |
| `owed_alert_days` | person | `tasks.owed_alert_days` |
| `dstask_tag` | person, series | the page's stem as its tag |
| `grace_days` | series | `meetings.grace_days` |
| `review_cycle`, `review_anchor` | person | `reviews.cycle`, `reviews.anchor` |
| `horizon` | goal | (quarter, half or year; not a threshold) |

Set them with `pinax set <page> <field> <value>`; `pinax unset` removes one.

**Precedence**, lowest to highest: built-in default, `pinax.toml`, `local.toml` (machine keys),
the nearest ancestor's page field, the page's own field, a command-line flag for that run
(`--stale N`). Worked example: `quiet.focus` 5, `quiet.ordinary` 10 in `pinax.toml`, and an
area with `quiet_days: 30`:

| Page under that area | Its own field | Threshold | Set by |
|---|---|---|---|
| project, `attention: focus` | none | 5 | `pinax.toml` (the area's 30 does not apply: the page has an `attention`) |
| project, no `attention` | none | 30 | the area |
| project, no `attention` | `quiet_days: 0` | never quiet | the page |
| project, `attention: focus` | `quiet_days: 2` | 2 | the page |
| any page, `pinax health --stale 7` | any | 7 | the flag |

When something is quiet, due or over a limit and you do not know why, run
`pinax config --page <ref>`: it prints the page's dates and every layer that could set each
setting, the winner marked, and the page's last activity with its evidence. What counts as
activity is in `review-and-lint.md`.
