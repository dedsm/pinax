# EP8: Capture and the log

## When it is done

`pinax capture`, `log` and `rotate-log` work as brain's, one file per inbox capture.

## Acceptance criteria

- **AC1** `test`: (ST15) `pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title. Inbox findings in check. (`--item` arrives in ST25.)
- **AC2** `test`: (ST56) `pinax log MSG`, `log --for P` (incl. archives). `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives; prints the `pinax commit -m` line).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each story cites, on its `Brain's behaviour (brain.py lines):` line, the brain.py lines whose behaviour it matches at the published language (never code to translate), and names the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Stories plug into the hooks and traits their host context already has; none needs a stand-in.

## Stories

### ST15: Capture: capture and the inbox findings

`pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title, and `check` reports the inbox findings. (`--item` arrives in ST25.)

The log is ST56: capture and the log are two capabilities a person uses apart, so each ships, and is reverted, alone. The Capture context's crate begins here. Inbox ids use the `sha1` crate (D-003).

Brain's behaviour (brain.py lines): 9313–9360, 6673–6684 (inbox ids), 6685–6688 (the inbox count), 10961–11000, 14752–14773, 14830–14993 (render/title parts).

Brain tests to cover: test_fast_capture_line, test_slow_capture (plain capture and refusals only).

- **Size**: M
- **Risk**: low: a new writer that only adds files under raw/, and inbox findings in check.
- **Status**: done
- **Depends on**: ST09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/capture.rs && scripts/dev check`
- **Contexts**: Capture; Command line (composition root)
- **Commands**: `pinax capture`, `pinax check`

### ST56: The log: log, log --for, rotate-log

`pinax log MSG` adds an entry to log.md. `pinax log --for P` lists the entries that name P, the yearly archives included, P resolved as ST08 resolves a page. `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives) moves the older entries into the archives and prints the `pinax commit -m` line that commits them.

It is apart from capture (ST15): the two are capabilities a person uses apart, so each ships, and is reverted, alone.

rotate-log prints a mechanical subject, so the kernel's message enum begins here with the rotate-log subject (ST17 completes it).

Brain's behaviour (brain.py lines): 9367–9511 (log, rotate-log), 6576–6603 (the recent and archived log, its dates).

Brain tests to cover: test_fast_commit_msg (rotate line), rotate cases of test_slow_activity, the log cases of test_fast_encryption and test_slow_encryption (refused on a locked store).

- **Size**: S: two verbs over one file and its archives, in the Capture crate and the composition root
- **Risk**: low: new verbs over log.md alone; rotate-log moves old entries into the yearly archives, with git keeping the text, and commits nothing itself.
- **Status**: done
- **Depends on**: ST15, ST08
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs && scripts/dev check`
- **Contexts**: Kernel; Capture; Command line (composition root)
- **Commands**: `pinax log`, `pinax rotate-log`

### ST87: Capture V: the log's file names have one source

The activity log's file name and its archive folder's name are declared once, in Kernel, which every context reads:
the code that reads or matches the log's paths (Capture, the link lint, the commit message's buckets, activity's
history read, the commit's log path) takes them from there instead of a copy of its own. The published text that names
the log (messages, help, the scaffold's manual) stays as it is; nothing a person sees changes.

- **AC1** `check`: every black-box test passes unchanged, and `scripts/dev check` passes with the declaration's reads
  as the change leaves them (a decision record where a context's reads change).

Brain's behaviour (brain.py lines): — (no behaviour changes)

- **Size**: S: one fact read from its owner instead of its copies, across the contexts that name it; no behaviour.
- **Risk**: high: the commit's log path changes where it reads its name, under the risk table's path floor for Commits;
  Kernel, which every context reads, gains a published fact, and the declaration's reads may change.
- **Status**: done
- **Depends on**: nothing
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs tests/tests/links.rs tests/tests/commit_messages.rs tests/tests/activity.rs tests/tests/commit.rs tests/tests/perf.rs && scripts/dev check`
- **Contexts**: Kernel; Links; Commits; Activity; Capture
- **Refactor**: every command's output, exit and files stay, their black-box tests unchanged; it deletes the copies of
  the log's names outside Kernel. It answers ST56's rejected R1, with `Fixes-story: ST56`.
