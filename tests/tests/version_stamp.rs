use pinax_spec::{Run, Sandbox, fm};

const STAMP: &str = ".pinax-version";

const SYNC: &str = "note: store is v22, CLI expects v24 — run `pinax sync`";

fn store(stamp: Option<&str>) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    match stamp {
        Some(text) => s.write(STAMP, text),
        None => std::fs::remove_file(s.store().join(STAMP)).expect("the stamp deleted"),
    }
    s
}

fn check(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["check"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

#[test]
fn a_store_behind_the_cli_gets_a_note_and_the_check_passes() {
    let run = check(&store(Some("22\n")), &[]).ok();
    assert_eq!(run.said(), [SYNC]);
    assert_eq!(run.stdout, "");
}

#[test]
fn a_store_newer_than_the_cli_is_told_to_rebuild() {
    for (stamp, seen) in [("25\n", "v25"), ("99999999999999999999\n", "v99999999999999999999")] {
        let run = check(&store(Some(stamp)), &[]).ok();
        assert_eq!(run.said(), [format!("note: store is {seen}, CLI expects v24 — rebuild this machine")]);
    }
}

#[test]
fn an_unstamped_store_gets_the_sync_note() {
    for stamp in [None, Some("garbage\n"), Some("")] {
        let run = check(&store(stamp), &[]).ok();
        assert_eq!(run.said(), ["note: store is unstamped, CLI expects v24 — run `pinax sync`"], "{stamp:?}");
    }
}

#[test]
fn a_store_at_the_clis_format_gets_no_note() {
    let run = check(&store(Some("24\n")), &[]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn the_note_follows_the_errors_and_comes_before_their_count() {
    let s = store(Some("22\n"));
    s.write("projects/b.md", &format!("{}see [[nope]]\n", fm("B", "project", "active", &[], "")));
    let run = check(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["error: projects/b.md: broken link [[nope]] — no such page", SYNC, "pinax check: 1 error(s)"]
    );
}

#[test]
fn the_note_is_not_a_warning_and_strict_does_not_count_it() {
    let s = store(Some("22\n"));
    let run = check(&s, &["--strict"]).ok();
    assert_eq!(run.said(), [SYNC]);
    assert_eq!(run.warnings(), Vec::<&str>::new());
}

#[test]
fn naming_paths_does_not_silence_the_note() {
    let s = store(Some("22\n"));
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    let run = check(&s, &["projects/p.md"]).ok();
    assert_eq!(run.said(), [SYNC]);
}

#[test]
fn a_locked_store_stops_the_check_before_any_note() {
    let s = Sandbox::new();
    s.locked_store();
    let run = check(&s, &[]).code(1);
    assert!(!run.stderr.contains("note:"), "{}", run.stderr);
}

#[test]
fn stamp_writes_the_clis_format_and_says_so() {
    let s = store(Some("22\n"));
    let run = s.pinax(&["version", "--stamp"]).ok();
    assert_eq!(run.stdout, "stamped .pinax-version = v24\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(s.read(STAMP), "24\n");
    let run = s.pinax(&["version"]).ok();
    assert_eq!(run.stdout, "cli v24, store v24\n");
}

#[test]
fn stamp_makes_a_missing_stamp_and_replaces_a_newer_or_a_broken_one() {
    for before in [None, Some("99\n"), Some("junk")] {
        let s = store(before);
        s.pinax(&["version", "--stamp"]).ok();
        assert_eq!(s.read(STAMP), "24\n", "{before:?}");
    }
}

#[test]
fn stamp_stamps_a_store_that_check_then_has_no_note_for() {
    let s = store(None);
    assert_eq!(check(&s, &[]).ok().said().len(), 1);
    s.pinax(&["version", "--stamp"]).ok();
    assert_eq!(check(&s, &[]).ok().said(), Vec::<&str>::new());
}

#[test]
fn a_locked_store_refuses_stamp_and_keeps_its_stamp() {
    let s = Sandbox::new();
    s.locked_store();
    let before = std::fs::read(s.store().join(STAMP)).ok();
    let run = s.pinax(&["version", "--stamp"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)"]
    );
    assert_eq!(run.stdout, "");
    assert_eq!(std::fs::read(s.store().join(STAMP)).ok(), before);
}

#[test]
fn a_plain_store_refuses_stamp() {
    let s = Sandbox::new();
    s.git_init();
    s.write(STAMP, "22\n");
    s.commit_all("stamp");
    let run = s.pinax(&["version", "--stamp"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert_eq!(s.read(STAMP), "22\n");
}

#[test]
fn ac261d_a_stamp_by_hand_is_refused_while_tasks_wait_to_be_moved() {
    let s = Sandbox::new();
    s.opted_in_store();
    s.keeps_on_the_branch(&[("open/aaaaaaaa-0000-4000-8000-000000000001.toml", Some("text = \"a\"\n"))]);
    s.is_of_23();
    let run = s.pinax(&["version", "--stamp"]).code(1);
    assert!(run.stderr.contains("wait to be moved") && run.stderr.contains("`pinax sync`"), "{}", run.stderr);
    assert_eq!(s.read(STAMP), "23\n");
}

#[test]
fn version_without_stamp_still_writes_nothing() {
    let s = store(Some("22\n"));
    s.pinax(&["version"]).code(1);
    assert_eq!(s.read(STAMP), "22\n");
}
