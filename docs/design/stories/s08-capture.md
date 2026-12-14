# S8: Capture and the log

## When it is done

`pinax capture`, `log` and `rotate-log` work as brain's, one file per inbox capture.

## Acceptance criteria

- **AC1** `test`: (E15) `pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title. Inbox findings in check. (`--item` arrives in E25.)
- **AC2** `test`: (E15) `pinax log MSG`, `log --for P` (incl. archives). `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives; prints the `pinax commit -m` line).

## Reference

Brain is the reference for behaviour (AGENTS.md, "The reference behaviour"): each epic names the brain.py lines it ports and the brain tests whose cases it must cover. The architecture is `docs/design/architecture/architecture.toml` (its contexts, surfaces and ports), the published language `docs/design/architecture/glossary.md`, the hard parts and the brain practices not carried over `docs/design/architecture/notes.md`, the decisions `docs/design/decisions/`. Epics plug into the hooks and traits their host context already has; none needs a stand-in.

## Epics

### E15: Capture and the log: capture, log, rotate-log, inbox findings

Two outcomes of the Capture context, bundled for its crate and the root wiring they share; the reviewers judge each, and a revert takes both:

- Capture: `pinax capture TEXT [--text --title --about --from]` writes raw/inbox/<date>-<HHMM>-e-<8 hex>.md, or raw/<date>-<title>.md with --title, and `check` reports the inbox findings. (`--item` arrives in E25.)
- The log: `pinax log MSG`, `log --for P` (incl. archives). `pinax rotate-log [--threshold --keep --force]` (400 lines / keep 150 / floor 20 / yearly archives; prints the `pinax commit -m` line).

rotate-log prints a mechanical subject, so the kernel's message enum begins here with the rotate-log subject (E17 completes it). Hashes use the `sha1` crate (D-003).

Ports (brain.py lines): 9313–9360, 9367–9511, 6576–6619, 6673–6684 (inbox ids), 6685–6734, 10961–11000, 14752–14773, 14830–14993 (render/title parts).

Brain tests to cover: test_fast_capture_line, test_slow_capture (plain capture and refusals only), test_fast_commit_msg (rotate line), rotate cases of test_slow_activity.

- **Size**: M
- **Status**: open
- **Depends on**: E09
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/capture.rs && scripts/dev test tests/tests/log.rs && scripts/dev check`
- **Files**:
    - `Cargo.lock`
    - `Cargo.toml` — workspace dep sha1
    - `crates/pinax-kernel/src/lib.rs`
    - `crates/pinax-kernel/src/message.rs` — the message enum begins: the rotate-log subject
    - `crates/pinax-capture/Cargo.toml`
    - `crates/pinax-capture/clippy.toml`
    - `crates/pinax-capture/src/lib.rs`
    - `crates/pinax-capture/src/inbox.rs`
    - `crates/pinax-capture/src/capture.rs`
    - `crates/pinax-capture/src/log.rs`
    - `crates/pinax-capture/src/rotate.rs`
    - `crates/pinax-capture/src/findings.rs`
    - `crates/pinax-cli/Cargo.toml` — pinax-capture
    - `crates/pinax-cli/src/args.rs` — `capture`, `log`, `rotate-log`
    - `crates/pinax-cli/src/root.rs`
    - `crates/pinax-cli/src/cmd/mod.rs`
    - `crates/pinax-cli/src/cmd/check.rs` — inbox findings source
    - `crates/pinax-cli/src/cmd/capture.rs`
    - `crates/pinax-cli/src/cmd/log.rs`
    - `crates/pinax-cli/src/cmd/rotate_log.rs`
    - `tests/tests/capture.rs`
    - `tests/tests/log.rs`
