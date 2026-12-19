# brain.py → Pinax code map

Line ranges are brain.py (15,656 lines). The mapping is by behaviour, not structure.

| brain.py section | lines | context | Rust module(s) |
|---|---|---|---|
| header, TEMPLATE_VERSION, contract list | 1–121 | Lifecycle, Views | pinax-lifecycle/src/version.rs, pinax-views/src/contract.rs |
| Schema (kinds, statuses, shapes, NEUTRAL_RE, consts) | 122–215 | Pages | pinax-pages/src/schema.rs |
| Page fields (FIELDS, KIND_BUCKET, synonyms) | 216–324 | Pages | pinax-pages/src/fields.rs |
| Tracker links; GEN markers; ACTIVITY_ALGO/BUDGET | 325–357 | Pages / Links / Activity | pages/schema.rs, links/region.rs, activity/clock.rs |
| Helpers (store dir, dates, die) | 358–389 | Kernel, cli | kernel/date.rs, kernel/refusal.rs, cli/src/root.rs |
| clock / random / test env | 390–512 | Kernel, clock adapter | kernel/clock.rs, pinax-clock/src/{system,fixed}.rs; random dropped |
| subprocess (_run, _tool, git helpers) | 513–661 | exec toolkit, git | pinax-exec/src/{run,tool}.rs, pinax-git/src/cmd.rs |
| Store config | 662–1160 | Configuration | pinax-config/src/{registry,value,validate,toml_error,layer,local}.rs, pinax-fs/src/machine.rs |
| staged reads (_snapshot 1196, _staged_texts 1287) | 1161–1357 | Gate (port), git | pinax-gate/src/{ports,staged}.rs, pinax-git/src/{snapshot,staged}.rs |
| scaffold (_scaffold_text 1392) | 1358–1435 | Configuration | pinax-config/src/scaffold.rs |
| Frontmatter (parse_page 1456, serialize 1532) | 1436–1561 | Pages | pinax-pages/src/{frontmatter,page}.rs |
| Page discovery, resolve, page_ref | 1562–1738 | Pages, git | pinax-pages/src/{discover,resolve,slug}.rs, pinax-git/src/universe.rs |
| Links (regexes, verbatim, targets, lint sources 1885) | 1739–1945 | Links | pinax-links/src/{wikilink,verbatim,lint}.rs |
| state lint rules | 1946–2162 | Pages | pinax-pages/src/statelint.rs |
| added lines, _git_unquote 2163 | 2163–2267 | git | pinax-git/src/diff.rs, pinax-git/src/cmd.rs |
| cmd_links | 2268–2297 | Links, Views, cli | links/lint.rs, views/links.rs, cli/src/cmd/links.rs |
| References (_RefIndex, cycles 2340, _resolve_field 2411) | 2298–2486 | Links | pinax-links/src/{graph,inherit}.rs |
| _near_miss 2487, _field_findings 2496, _ref_findings 2547 | 2487–2580 | Pages | pinax-pages/src/field_findings.rs |
| validate_page 2583, _personal_findings 2682 | 2581–2724 | Pages | pinax-pages/src/{validate,personal}.rs |
| encryption rules G2–G7, P1, deep | 2725–3106 | Gate | pinax-gate/src/{crypt_rules,message_rules,push,deep}.rs |
| cmd_check | 3109–3342 | Gate, cli | pinax-gate/src/{verdict,sources,worktree,staged}.rs, cli/src/cmd/check.rs |
| versions, skew, stamp drop, cmd_version | 3345–3436 | Lifecycle | pinax-lifecycle/src/{version,skew,stamp}.rs |
| _staged_raw_modifications | 3437–3454 | Gate | pinax-gate/src/raw_rule.rs |
| reindex (SECTIONS, _index_line 3501, _reindex_render 3518, cmd 3598) | 3455–3633 | Links (+Commits for --staged) | pinax-links/src/{index,region,generated}.rs, pinax-commits/src/reindex_staged.rs |
| people/orgs (_directory_render 3661) | 3634–3731 | Links | pinax-links/src/directory.rs |
| _meetings_render | 3732–3770 | Meetings | pinax-meetings/src/generated.rs |
| query (page_json 3773, cmd_query 3824) | 3771–3904 | Pages | pinax-pages/src/query.rs |
| Body skeletons | 3905–4203 | Pages | pinax-pages/src/skeleton.rs |
| cmd_new | 4206–4367 | Pages (+Meetings shapes) | pinax-pages/src/{new,shapes}.rs, pinax-meetings/src/series.rs |
| _coerce_field 4368, Plan, apply 4451, emit 4460 | 4368–4467 | Pages | pinax-pages/src/{coerce,plan}.rs |
| _plan_set 4468, cmd_set/tag/unset/done | 4468–4737 | Pages | pinax-pages/src/{set,tag,done}.rs |
| normalize, GITKEEP, gitkeeps | 4680–4751 | Pages | pinax-pages/src/normalize.rs |
| mv (_adopt_event 4759, rewrite, cmd_mv 5051) | 4752–5192 | Links (+Pages event, +Meetings neutral) | pinax-links/src/{relocate,rewrite}.rs, pinax-pages/src/event.rs, pinax-meetings/src/relocate.rs |
| _rewrite_modules | 4895–4945 | dropped | — |
| _retag_hints | 5193–5212 | Promises | pinax-promises/src/retag.rs |
| neutral ids 5236, sensitive 5268 | 5213–5331 | Meetings | pinax-meetings/src/{neutral,sensitive}.rs |
| topics 5332, series state 5414, meetings, meet 5611 | 5332–5814 | Meetings | pinax-meetings/src/{topics,state,meet}.rs |
| cmd_tick | 5815–5829 | dropped (UI scope) | — |
| evidence lines, successors 5924 | 5830–6042 | Meetings | pinax-meetings/src/{evidence,successors}.rs |
| _v20_findings 6043, N1/N2 | 6043–6133 | Meetings | pinax-meetings/src/rules.rs |
| cycles (_next_cycle_date 6134) | 6134–6212 | Meetings | pinax-meetings/src/cycles.rs |
| cmd_evidence | 6213–6306 | Meetings | pinax-meetings/src/evidence.rs, cli/src/cmd/evidence.rs |
| perf (window, collect 6324, region, new, cmd 6515) | 6307–6552 | Meetings | pinax-meetings/src/perf.rs |
| review support: _read_focus 6566, logs 6576/6585 | 6553–6619 | Attention, Capture | attention/hygiene.rs, capture/log.rs |
| DstaskRead, _dstask_read 6620, _task_date 6650 | 6600–6684 | Promises, dstask | pinax-promises/src/{read,task}.rs, pinax-dstask/src/parse.rs |
| inbox consts, _inbox_count 6685 | 6685–6734 | Capture | pinax-capture/src/inbox.rs |
| milestones (_milestone_scan 6735) | 6735–6805 | Pages | pinax-pages/src/milestones.rs |
| horizon 6806, _goal_rollup 6859 | 6806–6892 | Pages | pinax-pages/src/horizon.rs |
| _undigested_raw 6893, _collect 6929 | 6893–6992 | Attention | pinax-attention/src/hygiene.rs |
| activity clock part 1 (_fold 7057, _substance 7071, _log_diff 7098, _log_net 7114, _pair_renames 7169) | 6993–7347 | Activity | pinax-activity/src/{fold,substance,renames}.rs |
| Encryption (GITATTRIBUTES, FIXED, RELEASED, _read_store 7433, _crypt_state 7544, _require_writable 7597) | 7348–7604 | Encryption, fs | pinax-encryption/src/{fixed,state}.rs, pinax-fs/src/store.rs (ciphertext detection) |
| activity clock part 2 (_parse_raw 7613, _clock_log 7627, _clock_apply 7661, history 7796, uncommitted 7825, _activity 7861, effective 7902) | 7605–7926 | Activity, git | pinax-activity/src/{clock,effective,cache,budget}.rs, pinax-git/src/{history,activity_cache}.rs |
| _quiet | 7927–7957 | Attention | pinax-attention/src/quiet.rs |
| TOKEN_TABLE, FLAG_ORDER, REASONS | 7958–8003 | Attention | pinax-attention/src/token.rs |
| actions/handoffs (UI) | 8004–8154 | dropped (actions: []) | — |
| items (_page_item 8189, _date_items 8256), _meeting_items 8298, _prepare_items 8333 | 8155–8359 | Attention, Meetings | attention/item.rs, meetings/{items,prepare}.rs |
| limits 8360, person tags 8384, owed 8398, task age 8414 | 8360–8418 | Attention, Promises | attention/limits.rs, promises/people.rs |
| balance 8419, pick 8447 | 8419–8484 | Attention | pinax-attention/src/{limits,pick}.rs |
| _git_source 8485, _fetched_at 8495 | 8485–8513 | Commits (remote), git | pinax-commits/src/remote.rs, pinax-git/src/remote.rs |
| tokens, encryption findings, locked/empty state | 8514–8616 | Attention | pinax-attention/src/{token,store_tokens,briefing}.rs |
| _state | 8617–8921 | Attention | pinax-attention/src/briefing.rs |
| review formatting helpers | 8922–9145 | Views | pinax-views/src/review.rs |
| cmd_review, _review_window | 9146–9312 | Attention, Views | attention/review.rs, views/review.rs |
| cmd_capture | 9313–9360 | Capture | pinax-capture/src/capture.rs |
| cmd_today | 9361–9366 | cli | cli/src/cmd/today.rs |
| log (_log_insert, append, cmd_log) | 9367–9418 | Capture | pinax-capture/src/log.rs |
| rotate-log | 9419–9511 | Capture | pinax-capture/src/rotate.rs |
| health (_remote_state 9534, _state_config 9573, _public_token 9583, _enclosing_store 9613, _store_hook_lines 9626, _hook_text 9640, cmd 9656) | 9512–9711 | Attention, Views | attention/health.rs, views/health.rs |
| notify | 9712–9959 | Attention, fs | attention/notify.rs, pinax-fs/src/ledger.rs |
| day (_day_doc 9965, text, cmd 10097) | 9960–10115 | Views | pinax-views/src/{day,day_text}.rs |
| ui (HANDOFFS 10143, _detected_views 10189, _store_head 10293, _ui_store 10299) | 10116–10374 | Views (head), Config (auto switches) | views/head.rs, config/switches.rs; rest dropped |
| read models: _ReadCtx 10430 (dropped), _links_doc 10637, series/prep/meetings 10734–10794, evidence 10795–10867, reviews 10868–10960 | 10375–10960 | Views, Meetings | views/{links,meet,evidence,perf}.rs |
| _inbox_findings | 10961–11000 | Capture | pinax-capture/src/findings.rs |
| pages/page/inbox read models | 11001–11267 | dropped | — |
| store modules (_module_findings 11595, cmd_module 11868) | 11268–11907 | dropped | — |
| cmd_config, cmd_activity 11990, _warm 11985 | 11908–12068 | cli, Activity | cli/src/cmd/{config,activity}.rs |
| commit (_generated_files 12085, _stageable 12138, _stage_text 12168) | 12069–12183 | Commits, git | commits/{writeset,commit}.rs, pinax-git/src/index.rs |
| commit messages | 12184–12300 | Kernel | pinax-kernel/src/message.rs |
| cmd_commit 12301, _reindex_staged 12375 | 12301–12416 | Commits | commits/{commit,reindex_staged}.rs |
| hooks (_hooks_problems 12483, cmd_hooks 12541, cmd_hook 12722) | 12417–12731 | Commits, git | commits/{hooks,post_commit}.rs, pinax-git/src/{hooks_dir,remote}.rs |
| init (_set_filter, _gc_run, cmd_init 12808; _resolve_gpg_key is not ported: git-crypt checks the key, ST23) | 12732–12898 | Lifecycle, Encryption, gitcrypt | lifecycle/init.rs, encryption/{filters,keys}.rs, pinax-gitcrypt/src/cli.rs |
| clone | 12899–12917 | Lifecycle | lifecycle/clone.rs |
| _resmudge 12918, key sample, recipient, unlock lock, _encrypt_unlock 13171, deep/lock/verify/repoint, cmd_encrypt 13339 | 12918–13358 | Encryption | encryption/{unlock,lock,repoint,keys}.rs, gitcrypt/cli.rs |
| workspaces | 13359–13762 | Workspaces, git | pinax-workspaces/src/*, pinax-git/src/probe.rs |
| sync (consts, migrations, plan, apply, put back 14112, stamp 14134) | 13763–14156 | Lifecycle | lifecycle/{sync_plan,sync_apply,migrations,manual}.rs |
| CLI helpers (_WRITERS, _is_writer 14181, auto unlock 14262, _state_refusal 14297) | 14157–14343 | cli, Encryption | cli/src/classes.rs, encryption/{refusal,auto_unlock}.rs |
| brain do | 14344–14751 | dropped | — |
| capture helpers (_task_mentions 14774, _task_context 14800, _task_project_page 14829, inbox render, title file) | 14752–14993 | Capture, Promises | capture/{capture,inbox}.rs, promises/context.rs |
| editor, cmd_edit | 14994–15084 | dropped | — |
| _apply_store_flag 15094, _real_store_guard 15109 | 15085–15156 | cli | cli/src/root.rs |
| parser | 15157–15638 | cli | cli/src/args.rs (clap derive) |
| main | 15639–15656 | cli | cli/src/main.rs |

## Tangles in brain.py and how the Rust design undoes them
1. `_state` (8617) reads crypt state, versions, hooks, config, activity, dstask, meetings, capture and the remote in one function. → The composition root builds snapshots from the adapters. Attention computes a typed Briefing from the surfaces it reads. Meetings plugs in through Attention's DatedSource/TokenSource traits, so Attention never depends on Meetings.
2. `cmd_check` (3109) calls `_module_findings`, `_inbox_findings`, `_v20_findings`, `_personal_findings`, workspace claims and horizon directly. → Gate takes `&[&dyn FindingSource]`. The composition root registers one source per context, by context switch. Gate knows none of them.
3. `validate_page` reaches into Workspaces (`_claim_problem` 13465). → Pages exposes a FieldRule hook; Workspaces registers the claim rule.
4. `mv` calls `_rewrite_modules` (dropped) and `_retag_hints` (dstask, 5193). → Links exposes RelocationHook; Promises (retag hints) and Meetings (neutral rename, N2 split) implement it.
5. reindex renders meetings.md (3732). → Links exposes a GeneratedFile provider point; Meetings contributes meetings.md.
6. `_read_store` and StoreLocked live in the encryption section, but every reader uses them. → StoreFiles returns a typed Locked error, in the kernel port.
7. The activity clock mixes git plumbing (7613–7860) with pure folding (7057–7300). → git adapter `history.rs` yields typed commits and changes once. Activity folds them purely.
8. Commit message formats (12184) and their recognisers are used by the gate (G6/P1), activity (mechanical) and sync. → One message enum in the kernel, used for both formatting and parsing.
9. Read models (`_ReadCtx` 10430) recompute things through UI helpers (`_ui_store`, `_actions_enabled`). → Views read context surfaces. StoreHead comes from Encryption and Lifecycle. Actions are dropped.
10. `_crypt_state(hooks=True)` folds hook installation into crypt state. → Two facts with two owners: CryptState (Encryption) and hook problems (Commits). They are combined only where they are rendered.
11. capture calls `_module_capture_text` (dropped) and `_task_project_page` (Promises). → Capture takes an optional item context from the Promises surface, injected by the root.
12. `_state_refusal` (14297) mixes command classification, waiting for unlock, auto-unlock and printing hook lines. → cli classifies the command, Encryption decides the refusal, the gitcrypt adapter waits on the lock, and Workspaces/Attention render the locked hook line.
13. Global `brain_dir()` and environment reads everywhere (365). → The store root is a value held by the adapters and built once at the root. The domain never sees a path outside RelPath.
