# S8: Capture and the log

## When it is done

`pinax capture`, `log` and `rotate-log` work as brain's, one file per inbox capture.

## Acceptance criteria

- **AC1** `test`: (E15) `pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title. Inbox findings in check. (`--item` arrives in E25.)
- **AC2** `test`: (E56) `pinax log MSG`, `log --for P` (incl. archives). `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives; prints the `pinax commit -m` line).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E15: Capture: capture and the inbox findings

`pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title, and `check` reports the inbox findings. (`--item` arrives in E25.)

The log is E56: capture and the log are two capabilities a person uses apart, so each ships, and is reverted, alone. The Capture context's crate begins here. Inbox ids use the `sha1` crate (D-003).

Ports (brain.py lines): 9313–9360, 6673–6684 (inbox ids), 6685–6688 (the inbox count), 10961–11000, 14752–14773, 14830–14993 (render/title parts).

Brain tests to cover: test_fast_capture_line, test_slow_capture (plain capture and refusals only).

- **Size**: M
- **Risk**: low: a new writer that only adds files under raw/, and inbox findings in check.
- **Status**: open
- **Depends on**: E09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/capture.rs && scripts/dev check`
- **Contexts**: Capture; Command line (composition root)
- **Commands**: `pinax capture`, `pinax check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — workspace dep sha1
    - `crates/pinax-capture/Cargo.toml`
    - `crates/pinax-capture/clippy.toml`
    - `crates/pinax-capture/src/lib.rs`
    - `crates/pinax-capture/src/inbox.rs`
    - `crates/pinax-capture/src/capture.rs`
    - `crates/pinax-capture/src/findings.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-capture
    - `crates/pinax-cli/src/args.rs` — `capture`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — inbox findings source
    - `crates/pinax-cli/src/cmd/capture.rs`
    - `tests/tests/capture.rs`

### E56: The log: log, log --for, rotate-log

`pinax log MSG` adds an entry to log.md. `pinax log --for P` lists the entries that name P, the yearly archives included, P resolved as E08 resolves a page. `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives) moves the older entries into the archives and prints the `pinax commit -m` line that commits them.

It is apart from capture (E15): the two are capabilities a person uses apart, so each ships, and is reverted, alone.

rotate-log prints a mechanical subject, so the kernel's message enum begins here with the rotate-log subject (E17 completes it).

Ports (brain.py lines): 9367–9511 (log, rotate-log), 6576–6603 (the recent and archived log, its dates).

Brain tests to cover: test_fast_commit_msg (rotate line), rotate cases of test_slow_activity, the log cases of test_fast_encryption and test_slow_encryption (refused on a locked store).

- **Size**: S
- **Risk**: low: new verbs over log.md alone; rotate-log moves old entries into the yearly archives, with git keeping the text, and commits nothing itself.
- **Status**: open
- **Depends on**: E15, E08
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/log.rs && scripts/dev check`
- **Contexts**: Kernel; Capture; Command line (composition root)
- **Commands**: `pinax log`, `pinax rotate-log`
- **Files**:
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/message.rs` — the message enum begins: the rotate-log subject
    - `crates/pinax-capture/src/lib.rs`
    - `crates/pinax-capture/src/log.rs`
    - `crates/pinax-capture/src/rotate.rs`
    - `crates/pinax-cli/src/args.rs` — `log`, `rotate-log`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/log.rs`
    - `crates/pinax-cli/src/cmd/rotate_log.rs`
    - `tests/tests/log.rs`
