//! `pinax version` (E03): the CLI's store format and the store's stamp, `.pinax-version` (brain.py's `cmd_version`,
//! `store_version` and `_stamp_is_ciphertext`; the version cases of test_slow_encryption).
//!
//! It prints one line, `cli v23, store <shown>`, where `<shown>` is `vN` for a stamp that reads as a whole number
//! (surrounding whitespace dropped), `unknown (locked)` when the stamp is still git-crypt's ciphertext (it starts with
//! `\0GITCRYPT\0`: a locked checkout), and `unstamped` otherwise: no stamp, a stamp that is not a number or not text,
//! or no store at all. It exits 0 only when the store's version is the CLI's, and 1 otherwise. It reads the store
//! and writes nothing (`--stamp`, the writer, is E53's: tests/tests/version_stamp.rs).

use pinax_spec::{Run, Sandbox};

/// The stamp's path in the store.
const STAMP: &str = ".pinax-version";

/// git-crypt's header: the first ten bytes of every file it encrypted.
const CRYPT_HEADER: &[u8] = b"\0GITCRYPT\0";

/// `pinax version` in a store holding `stamp` (bytes) at `.pinax-version`.
fn version_with_stamp(stamp: &[u8]) -> Run {
    let s = Sandbox::new();
    s.write_bytes(STAMP, stamp);
    s.pinax(&["version"])
}

/// The run printed exactly `line` on stdout, and nothing on stderr but the fixed clock's note.
#[track_caller]
fn printed(run: &Run, line: &str) {
    assert_eq!(run.stdout, format!("{line}\n"), "stderr:\n{}", run.stderr);
    let notes: Vec<&str> = run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect();
    assert!(notes.is_empty(), "expected nothing else on stderr:\n{}", run.stderr);
}

#[test]
fn a_store_at_the_clis_version_exits_0() {
    let run = version_with_stamp(b"23\n").ok();
    printed(&run, "cli v23, store v23");
}

#[test]
fn whitespace_around_the_stamp_is_dropped() {
    for stamp in [&b"23"[..], b" 23 \n\n", b"\t23\r\n"] {
        let run = version_with_stamp(stamp).ok();
        printed(&run, "cli v23, store v23");
    }
}

#[test]
fn an_older_store_exits_1() {
    let run = version_with_stamp(b"22\n").code(1);
    printed(&run, "cli v23, store v22");
}

#[test]
fn a_newer_store_exits_1() {
    let run = version_with_stamp(b"24\n").code(1);
    printed(&run, "cli v23, store v24");
}

#[test]
fn a_store_without_a_stamp_is_unstamped() {
    let s = Sandbox::new();
    s.write("index.md", "# Index\n");
    let run = s.pinax(&["version"]).code(1);
    printed(&run, "cli v23, store unstamped");
}

#[test]
fn no_store_at_all_is_unstamped_and_nothing_is_made() {
    let s = Sandbox::new();
    let run = s.pinax(&["version"]).code(1);
    printed(&run, "cli v23, store unstamped");
    assert!(!s.store().exists(), "version made the store");
}

#[test]
fn a_stamp_that_is_not_a_number_is_unstamped() {
    for stamp in [&b""[..], b"\n", b"v23\n", b"23.0\n", b"twenty-three\n", b"23 24\n"] {
        let run = version_with_stamp(stamp).code(1);
        printed(&run, "cli v23, store unstamped");
    }
}

#[test]
fn a_stamp_that_is_not_text_is_unstamped() {
    let run = version_with_stamp(b"\xff\xfe23\n").code(1);
    printed(&run, "cli v23, store unstamped");
}

#[test]
fn a_stamp_that_cannot_be_read_is_unstamped() {
    // A directory where the stamp should be: brain's read fails (OSError) and the header test fails too.
    let s = Sandbox::new();
    s.write(&format!("{STAMP}/inside"), "23\n");
    let run = s.pinax(&["version"]).code(1);
    printed(&run, "cli v23, store unstamped");
}

#[test]
fn a_ciphertext_stamp_is_unknown_and_exits_1() {
    let mut stamp = CRYPT_HEADER.to_vec();
    stamp.extend_from_slice(b"\x8a\x01\xc3\x7f\x00\x10 encrypted bytes, never parsed");
    let run = version_with_stamp(&stamp).code(1);
    printed(&run, "cli v23, store unknown (locked)");
}

#[test]
fn the_header_alone_is_ciphertext() {
    let run = version_with_stamp(CRYPT_HEADER).code(1);
    printed(&run, "cli v23, store unknown (locked)");
}

#[test]
fn part_of_the_header_is_not_ciphertext() {
    let run = version_with_stamp(&CRYPT_HEADER[..9]).code(1);
    printed(&run, "cli v23, store unstamped");
}

#[test]
fn the_store_flag_names_the_store_read() {
    let s = Sandbox::new();
    s.write(STAMP, "22\n");
    let other = s.root().join("other");
    std::fs::create_dir_all(&other).expect("the other store");
    std::fs::write(other.join(STAMP), "23\n").expect("its stamp");
    let flag = other.display().to_string();
    let run = s.pinax(&["--store", &flag, "version"]).ok();
    assert_eq!(run.stdout, "cli v23, store v23\n");
}

#[test]
fn the_real_store_guard_refuses_version_on_the_default_store() {
    let s = Sandbox::new().without("PINAX_DIR");
    let run = s.pinax(&["version"]).code(1);
    assert_eq!(run.stdout, "", "a refused run printed a version");
    let said = format!("pinax: refusing `version` on the default store {}", s.default_store().display());
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
}
