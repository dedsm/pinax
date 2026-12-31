use std::path::{Path, PathBuf};

use pinax_spec::typed::{ASKED, NOT_IT, PASSWORD};
use pinax_spec::{PAGE, Run, Sandbox, fm, not_here};

const Q: &str = "projects/q.md";

const UNLOCKING: &str = "pinax: store is locked: unlocking it first (`pinax encrypt --unlock`)";

const ASKING_GPG: &str = "pinax: store is locked: unlocking it first (`pinax encrypt --unlock`; gpg asks for your PIN)";

const LOCKED: &str = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)";

fn at_the_desk() -> Sandbox {
    Sandbox::new().without("SSH_CONNECTION").with_env("DISPLAY", ":0")
}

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
            "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)",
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
    assert_eq!(run.said(), [ASKING_GPG, "pinax: unlocked (2 files decrypted); carrying on"]);
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(s.read(PAGE), "# p\n");
}

#[test]
fn ac193a_an_unlock_a_reader_starts_names_the_package_of_the_program_that_is_missing() {
    let s = at_the_desk();
    s.gpg_locked_clone();
    s.install_hooks();
    for (program, package) in [("gpg", "gnupg"), ("git-crypt", "git-crypt")] {
        let run = s.pinax_env(&[("PATH", &s.path_without(program))], &["q"]).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![ASKING_GPG, &not_here(program, package), LOCKED]));
    }
}

#[test]
fn ac262c_a_command_that_unlocks_by_itself_asks_for_the_password_and_carries_on() {
    let s = Sandbox::new();
    s.password_clone();
    let run = s.typing(&["q"], &[(ASKED, "nine herons"), (ASKED, PASSWORD)]).ok();
    assert_eq!(run.run.stdout, s.pinax(&["q"]).ok().stdout, "the command's own output alone");
    let said = run.run.said();
    assert_eq!(said[..2], [UNLOCKING, NOT_IT], "{said:?}");
    assert!(said.last().is_some_and(|line| line.ends_with("decrypted); carrying on")), "{said:?}");
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn ac262c_a_command_that_unlocks_by_itself_asks_three_times_in_all_and_is_then_refused() {
    let s = Sandbox::new();
    s.password_clone();
    let before = s.tree();
    let run = s.typing(&["q"], &[(ASKED, "ten herons"), (ASKED, "six herons"), (ASKED, "two herons")]).code(1).run;
    let given_up = "pinax: the password typed is not this store's, three times over: nothing was changed";
    let refused = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` in a terminal (needs its password)";
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![UNLOCKING, NOT_IT, NOT_IT, NOT_IT, given_up, refused]));
    assert_eq!((s.tree(), state(&s, &s.store())), (before, "locked".to_owned()));
}

#[test]
fn ac262e_a_command_with_no_terminal_to_ask_at_is_refused_and_says_to_unlock_in_one() {
    let refused = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` in a terminal (needs its password)";
    let s = Sandbox::new();
    s.password_clone();
    assert_eq!(s.pinax(&["q"]).code(1).said(), [refused]);
    let s = at_the_desk();
    s.password_clone();
    let before = s.tree();
    for run in [s.pinax(&["q"]), s.pinax_with_input(&["log", "an entry"], &format!("{PASSWORD}\n"))] {
        let run = run.code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![refused]), "no unlock is said that cannot be");
    }
    assert_eq!(s.tree(), before);
}
