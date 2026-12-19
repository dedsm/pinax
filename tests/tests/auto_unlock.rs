//! A writer or a page reader that finds its store locked for want of the key unlocks it first, when a pinentry can
//! ask for the GPG key's PIN: a terminal (GPG_TTY), or a display (DISPLAY, WAYLAND_DISPLAY) that is not over SSH. It
//! runs `pinax encrypt --unlock` under the unlock lock, says so on stderr (its lines counted, never printed on the
//! command's stdout) and carries on; when the unlock does not work it refuses as before. It never asks for a `--json`
//! read, the activity warm, anything git runs (GIT_EXEC_PATH), a command of no class (`check`, `encrypt`), or a store
//! whose key is here but whose filter cannot run. Two commands at once unlock once: the second waits for the first and
//! carries on from what it left (brain.py's `_auto_unlock`, `_auto_unlock_wanted`, `_pinentry_can_ask` and
//! `_state_refusal`; brain's test_slow_encryption AutoUnlock cases, with a linked worktree's main checkout as the key
//! where brain used a fake gpg, and once with a GPG recipient's key that a GnuPG key of the sandbox's opens).
//!
//! Every run of the harness is over SSH with no terminal and no display (nobody can answer); a test of a run that may
//! ask removes SSH_CONNECTION and sets a display.

use std::path::{Path, PathBuf};

use pinax_spec::{PAGE, Run, Sandbox, fm};

const Q: &str = "projects/q.md";

const UNLOCKING: &str = "pinax: store is locked: unlocking it first (`pinax encrypt --unlock`; gpg asks for your PIN)";

/// A sandbox whose runs can ask: a display, not over SSH.
fn at_the_desk() -> Sandbox {
    Sandbox::new().without("SSH_CONNECTION").with_env("DISPLAY", ":0")
}

/// Makes the store an unlocked one holding `Q`, and a linked worktree of it without a checkout (locked: no key, no
/// file); the worktree's path.
fn worktree(s: &Sandbox) -> PathBuf {
    s.crypt_store();
    s.write(Q, &fm("Q", "project", "active", &[], ""));
    s.commit_all("store: 1 file");
    s.linked_worktree()
}

fn on(s: &Sandbox, dir: &Path, env: &[(&str, &str)], args: &[&str]) -> Run {
    let mut all = vec![("PINAX_DIR", dir.to_str().expect("UTF-8"))];
    all.extend_from_slice(env);
    s.pinax_env(&all, args)
}

fn state(s: &Sandbox, dir: &Path) -> String {
    on(s, dir, &[], &["encrypt", "--status", "--json"]).ok().json()["state"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_page_reader_unlocks_the_store_first_and_carries_on() {
    let s = at_the_desk();
    let wt = worktree(&s);
    let want = s.pinax(&["q"]).ok().stdout;
    let run = on(&s, &wt, &[], &["q"]).ok();
    assert_eq!(run.stdout, want, "the unlock's own lines stay off the reader's output");
    assert_eq!(run.said(), [UNLOCKING, "pinax: unlocked (0 files decrypted); carrying on"]);
    assert_eq!(state(&s, &wt), "unlocked");
    assert_eq!(std::fs::read_to_string(wt.join(PAGE)).expect("the page"), "# p\n");
}

/// Checks out `paths` of HEAD in the worktree `wt` as their ciphertext, the filter passed over: files an unlock
/// decrypts where it re-smudges.
fn ciphertext_in(s: &Sandbox, wt: &Path, paths: &[&str]) {
    s.git_in(wt, &["read-tree", "HEAD"]).ok();
    let mut args = vec!["-c", "filter.git-crypt.smudge=cat", "-c", "filter.git-crypt.required=false"];
    args.extend(["checkout", "-q", "-f", "HEAD", "--"]);
    args.extend(paths);
    s.git_in(wt, &args).ok();
}

#[test]
fn the_unlock_counts_the_files_it_decrypts() {
    let s = at_the_desk();
    let wt = worktree(&s);
    ciphertext_in(&s, &wt, &[Q]);
    let run = on(&s, &wt, &[], &["q"]).ok();
    assert_eq!(run.said(), [UNLOCKING, "pinax: unlocked (1 file decrypted); carrying on"]);
    assert!(std::fs::read_to_string(wt.join(Q)).expect("the page").contains("title: Q"));
    let s = at_the_desk();
    let wt = worktree(&s);
    ciphertext_in(&s, &wt, &["."]);
    let run = on(&s, &wt, &[], &["q"]).ok();
    assert_eq!(run.said(), [UNLOCKING, "pinax: unlocked (3 files decrypted); carrying on"]);
    assert_eq!(std::fs::read_to_string(wt.join(PAGE)).expect("the page"), "# p\n");
}

#[test]
fn a_wayland_display_can_ask_too() {
    let s = Sandbox::new().without("SSH_CONNECTION").with_env("WAYLAND_DISPLAY", "wayland-1");
    let wt = worktree(&s);
    let run = on(&s, &wt, &[], &["q"]).ok();
    assert_eq!(run.said().first(), Some(&UNLOCKING));
    assert_eq!(state(&s, &wt), "unlocked");
}

#[test]
fn a_writer_unlocks_it_too_and_a_terminal_can_ask_over_ssh() {
    let s = Sandbox::new().with_env("GPG_TTY", "/dev/pts/9");
    let wt = worktree(&s);
    let run = on(&s, &wt, &[], &["log", "an entry"]).ok();
    assert_eq!(run.said().first(), Some(&UNLOCKING));
    assert!(std::fs::read_to_string(wt.join("log.md")).expect("the log").contains("an entry"));
}

/// A run that must not ask: why, the variables it runs with, and its arguments.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a [&'a str]);

#[test]
fn it_refuses_as_before_where_it_must_not_ask() {
    let s = Sandbox::new();
    let wt = worktree(&s);
    let cases: [Case; 8] = [
        ("no terminal or display, over SSH", &[], &["q"]),
        ("a display over SSH", &[("DISPLAY", ":0")], &["q"]),
        ("a display over SSH_TTY", &[("DISPLAY", ":0"), ("SSH_CONNECTION", ""), ("SSH_TTY", "/dev/pts/1")], &["q"]),
        (
            "a display over SSH_CLIENT",
            &[("WAYLAND_DISPLAY", "w"), ("SSH_CONNECTION", ""), ("SSH_CLIENT", "a b c")],
            &["q"],
        ),
        ("a --json read", &[("DISPLAY", ":0"), ("SSH_CONNECTION", "")], &["q", "--json"]),
        ("the activity warm", &[("DISPLAY", ":0"), ("SSH_CONNECTION", "")], &["activity", "--warm"]),
        ("run by git", &[("DISPLAY", ":0"), ("SSH_CONNECTION", ""), ("GIT_EXEC_PATH", "/x")], &["q"]),
        ("the commit gate", &[("DISPLAY", ":0"), ("SSH_CONNECTION", "")], &["check"]),
    ];
    for (why, env, args) in cases {
        let run = on(&s, &wt, env, args);
        assert!(!run.stderr.contains("unlocking it first"), "{why}: {}", run.stderr);
        assert_eq!(run.code, 1, "{why}: {run:?}");
    }
    assert!(!s.installed_key(&wt).exists());
    assert!(!wt.join(PAGE).exists(), "nothing checked out");
    assert_eq!(state(&s, &wt), "locked");
}

#[test]
fn an_unlock_that_does_not_work_refuses_as_before() {
    let s = at_the_desk();
    s.locked_store();
    let before = s.tree();
    let run = s.pinax(&["q"]).code(1);
    assert_eq!(
        run.said(),
        [
            UNLOCKING,
            "pinax: no GPG recipient in this store (.git-crypt/keys/default/0/ is empty): unlock with --key-file",
            "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)",
        ]
    );
    assert_eq!(s.tree(), before);
    assert!(!s.installed_key(&s.store()).exists());
}

#[test]
fn a_key_here_whose_filter_cannot_run_is_no_unlock_to_ask_for() {
    let s = at_the_desk();
    s.locked_store();
    let key = s.origin_key();
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    let run = s.pinax(&["q"]).code(1);
    assert!(!run.stderr.contains("unlocking it first"), "{}", run.stderr);
    assert!(run.stderr.contains("run `pinax encrypt --repoint`"), "{}", run.stderr);
}

#[test]
fn a_second_command_waits_for_the_first_and_carries_on_from_its_unlock() {
    let s = at_the_desk();
    let wt = worktree(&s);
    let want = s.pinax(&["q"]).ok().stdout;
    let lock = s.hold_unlock_lock(&wt);
    let mut run = s.start(&[("PINAX_DIR", wt.to_str().expect("UTF-8"))], &["q"]);
    run.until("pinax: another command is unlocking the store: waiting for it");
    // The first command's unlock: the main checkout's key, and the files checked out through the filter.
    let installed = s.installed_key(&wt);
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(s.installed_key(&s.store()), &installed).expect("setting up the test: the key installed");
    s.git_in(&wt, &["checkout", "-q", "-f", "HEAD", "--", "."]).set_up();
    drop(lock);
    let run = run.finish().ok();
    assert_eq!(run.stdout, want);
    assert!(!run.stderr.contains("unlocking it first"), "one unlock for both: {}", run.stderr);
}

#[test]
fn a_second_command_does_not_ask_again_when_the_first_did_not_unlock() {
    let s = at_the_desk();
    let wt = worktree(&s);
    let lock = s.hold_unlock_lock(&wt);
    let mut run = s.start(&[("PINAX_DIR", wt.to_str().expect("UTF-8"))], &["q"]);
    run.until("pinax: another command is unlocking the store: waiting for it");
    drop(lock);
    let run = run.finish().code(1);
    assert!(run.stderr.contains("pinax: the other command's unlock did not finish"), "{}", run.stderr);
    assert!(!run.stderr.contains("unlocking it first"), "asked once: {}", run.stderr);
    assert!(!s.installed_key(&wt).exists());
}

#[test]
fn a_store_encrypted_to_a_gpg_key_unlocks_with_gpg_first() {
    let s = at_the_desk();
    s.gpg_locked_clone();
    s.install_hooks();
    let run = s.pinax(&["q"]).ok();
    assert_eq!(run.said(), [UNLOCKING, "pinax: unlocked (2 files decrypted); carrying on"]);
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(s.read(PAGE), "# p\n");
}
