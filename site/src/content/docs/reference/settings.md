---
title: Settings
description: Every setting of a store, with its default.
---

<!-- Made by scripts/dev conform site-reference --write from what Pinax declares; checked by scripts/dev check. Never edit. -->

They are in `pinax.toml`, in the store. One marked `local.toml` can be, or is only, in `~/.config/pinax/local.toml`, which is this machine's alone. `pinax config` shows the ones in force.

At the top of `local.toml`, before any table, three more may stand, which are of no one store: `store`, where your store is (`store = "~/notes"`; `~/pinax` when it is not there), `fetch_timeout`, how many seconds a fetch from the remote may take (4 when it is not there), and `look_for_updates`, whether a Pinax that is open asks once a day for a newer one (`true` when it is not there). A variable that is set overrides the first two: `PINAX_DIR` and `PINAX_FETCH_TIMEOUT`.

| Key | Default | What it sets |
|---|---|---|
| `limits.focus.max` | `0` | most pages this group may hold at once; 0 = no limit |
| `limits.focus.kinds` | `["goal", "initiative", "project"]` | which kinds of page count toward it |
| `limits.focus.statuses` | `["active", "blocked"]` | which statuses count |
| `limits.focus.attentions` | `["focus"]` | which `attention` values count (`none` = no attention set) |
| `limits.focus.owner` | `"any"` | whose pages count: any, me, or other |
| `limits.active.max` | `0` | most pages this group may hold at once; 0 = no limit |
| `limits.active.kinds` | `["initiative", "project"]` | which kinds of page count toward it |
| `limits.active.statuses` | `["active"]` | which statuses count |
| `limits.active.attentions` | `["focus", "none"]` | which `attention` values count (`none` = no attention set) |
| `limits.active.owner` | `"any"` | whose pages count: any, me, or other |
| `limits.tracking.max` | `0` | most pages this group may hold at once; 0 = no limit |
| `limits.tracking.kinds` | `["goal", "initiative", "project"]` | which kinds of page count toward it |
| `limits.tracking.statuses` | `["active", "blocked"]` | which statuses count |
| `limits.tracking.attentions` | `["tracking"]` | which `attention` values count (`none` = no attention set) |
| `limits.tracking.owner` | `"any"` | whose pages count: any, me, or other |
| `quiet.focus` | `21` | days without activity before `focus` work is quiet; 0 = never |
| `quiet.ordinary` | `21` | the same for work with no `attention`; 0 = never |
| `quiet.tracking` | `21` | the same for `tracking` work; 0 = never |
| `quiet.blocked` | `0` | the same for blocked pages; 0 = blocked pages are never quiet |
| `quiet.goal_stall` | `14` | days a goal and all its live children may sit still before the goal is stalled |
| `due.window_days` | `14` | how far ahead the dated-items window looks |
| `due.lead_days` | `0` | days before a due date that a page counts as due soon; 0 = off |
| `tasks.owed_tag` | `"owed"` | the tag of a task you owe someone; empty = off |
| `tasks.owed_alert_days` | `3` | days an owed task may age before it alerts; 0 = never alert |
| `tasks.waiting_tag` | `"waiting"` | the tag of a task you wait on; empty = off |
| `verify.grace_days` | `0` | days after `created` before live work never verified is flagged; 0 = at once |
| `pages.max_characters` | `12000` | most characters a page may hold under its frontmatter before `pinax review` lists it, unless it has `kept_long: true` |
| `reports.wanted` | `false` | agents write down what goes wrong with Pinax, for `pinax report` to list (`--on` and `--off` set it) |
| `notify.enabled` | `true` | send the periodic desktop notification (also local.toml) |
| `notify.days` | `["mon"]` | weekdays the notification may fire (also local.toml) |
| `notify.at` | `"10:00"` | time of day it fires (HH:MM, local time) (also local.toml) |
| `notify.repeat` | `"always"` | `always` sends every slot with something to say; `change` only when it changed (also local.toml) |
| `meetings.grace_days` | `0` | days a series may run past its next meeting before it is overdue |
| `meetings.lead_days` | `1` | days before a planned meeting that it shows as upcoming |
| `reviews.lead_days` | `14` | days before a review that preparing it is flagged |
| `reviews.cycle` | `""` | how often your own review comes round (Nd, Nw, Nm); empty = off |
| `reviews.anchor` | `(unset)` | the date your own review cycle counts from (set with `cycle`) |
| `schema.extra_fields` | `[]` | frontmatter keys this store adds to the built-in fields |
| `day.pick_max` | `7` | most items in the day view's pick list |
| `day.focus_reserve` | `2` | pick-list places kept for `focus` work (at most `pick_max`) |
| `contexts.meetings` | `"auto"` | the meetings and reviews commands: auto = on; off = hidden |
| `contexts.workspaces` | `"auto"` | the workspace commands (where, track, ignore, snooze): auto = on when the store has workspaces.md; off = hidden |
| `activity.budget_seconds` | `2` | seconds the activity clock may spend on one read before it dates every page by its created date; 0 = no limit (also local.toml) |
| `hooks.warm` | `"detach"` | how a commit of Pinax's warms the activity cache: detach (in the background), inline (before it returns) or off (also local.toml) |
| `tasks.enabled` | `true` | read the tasks on this machine (false = they are off here) (local.toml only) |
| `web.agent` | `"claude"` | the program a session started in the web app runs, by its name (local.toml only) |
| `web.labels` | `[]` | labels hc gives each session started in the web app, `<name>=<value>` each, beside Pinax's own (local.toml only) |
