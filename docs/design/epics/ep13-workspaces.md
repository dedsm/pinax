# EP13: Workspaces

## When it is done

`pinax where`, `track`, `ignore` and `snooze` tie repositories to pages, as brain's workspaces do.

## Acceptance criteria

- **AC1** `test`: (ST30) `pinax where [--dir --json --hook --session --all]`, `track P [--dir --subdir]`, `ignore`, `snooze [--days]`. Identity, claims, workspaces.md, suggestions, the where --hook text (with store lines). Claim field rule and claim-uniqueness finding. Off-switch refusals (ContextOff).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST30: Workspaces: where, track, ignore, snooze and where --hook

One capability, a family of commands over one store file: a session learns which page its folder belongs to, and the answer is recorded.

- `pinax where [--dir --json --hook --session --all]`: a folder's workspace (its identity: the normalised remote, `git:<root[:12]>`, or `~/path`, with a `//sub` claim for a subfolder) and its state: tracked by the page that claims it, ignored, snoozed, or undecided with the likely pages and the areas. `--all` lists every claim and every ignored and snoozed workspace.
- `pinax where --hook`: the text a session start is told: the store lines (the store when it is not the default one, a folder inside another store, a plain store's encryption line), then the advice for a tracked or an undecided workspace, none for the store itself or an ignored or snoozed one.
- `pinax track P [--dir --subdir]` adds the workspace to P's `repos:` claims; `pinax ignore` and `pinax snooze [--days]` record the other two answers in workspaces.md.
- In `check`: a claim's field rule and the finding for a workspace two pages claim. Every command is refused with ContextOff when workspaces are switched off, `auto` resolved by workspaces.md.

The Workspaces context's crate begins here. Remote normalisation is our own (identities persist in workspaces.md), with a comment saying why (D-003).

Brain's behaviour (brain.py lines): 13359–13762 (identity, claims, workspaces.md, where, suggestions, track, ignore, snooze, the hook text), 9613–9639 (the store lines).

Brain tests to cover: track cases of test_slow_encryption (on a locked store), test_slow_hooks (where --hook), test_slow_encryption (where on locked), test_fast_remedies; otherwise new (brain has no direct test of identity and claims).

- **Size**: M
- **Risk**: medium: track writes claims into pages and workspaces.md, and where --hook is the text every session start is told; its git adapter file (`probe.rs`, under a high trigger) only probes a workspace's repository, read-only.
- **Status**: open
- **Depends on**: ST27, ST09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/workspaces.rs && scripts/dev test tests/tests/where.rs && scripts/dev check`
- **Contexts**: Workspaces; git adapter; Command line (composition root)
- **Commands**: `pinax where`, `pinax track`, `pinax ignore`, `pinax snooze`, `pinax check`
