use std::path::{Path, PathBuf};

use pinax_spec::typed::{ASKED, LOCKED_KEY, NOT_IT, PASSWORD};
use pinax_spec::{CRYPT_HEADER, Does, First, PAGE, Part, Sandbox, Stands, fm, task};
use serde_json::json;

const Q: &str = "projects/q.md";

const LOCKED_REFUSAL: &str =
    "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)";

const UNLOCKED: &str = "decrypted .pinax-version\ndecrypted projects/p.md\ndecrypted projects/q.md\nunlocked\n";

fn q_page() -> String {
    fm("Q", "project", "active", &[], "")
}

fn locked(s: &Sandbox) -> PathBuf {
    let origin = origin(s);
    s.crypt_store_at(&origin);
    std::fs::write(origin.join(Q), q_page()).expect("setting up the test: the page");
    s.commit_all_at(&origin, "store: 1 file");
    cloned(s)
}

fn cloned(s: &Sandbox) -> PathBuf {
    let origin = origin(s);
    let (from, to) = (origin.to_str().expect("UTF-8"), s.store());
    s.git_in(s.root(), &["clone", "-q", from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    s.origin_key()
}

fn origin(s: &Sandbox) -> PathBuf {
    s.root().join("origin")
}

fn on(s: &Sandbox, dir: &Path, args: &[&str]) -> pinax_spec::Run {
    s.pinax_env(&[("PINAX_DIR", dir.to_str().expect("UTF-8"))], args)
}

fn state(s: &Sandbox, dir: &Path) -> String {
    on(s, dir, &["encrypt", "--status", "--json"]).ok().json()["state"].as_str().unwrap_or_default().to_owned()
}

fn porcelain(s: &Sandbox, dir: &Path) -> String {
    s.git_in(dir, &["status", "--porcelain"]).ok().stdout
}

fn is_ciphertext(path: &Path) -> bool {
    std::fs::read(path).expect("a file read").starts_with(CRYPT_HEADER)
}

fn key_flag(key: &Path) -> String {
    key.to_str().expect("UTF-8").to_owned()
}

#[test]
fn a_locked_clone_unlocks_with_a_key_file() {
    let s = Sandbox::new();
    let key = locked(&s);
    let want = on(&s, &origin(&s), &["q"]).ok().stdout;
    assert!(is_ciphertext(&s.store().join(Q)));
    let mode = |rel: &str| {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(s.store().join(rel)).expect("a file").permissions().mode() & 0o7777
    };
    let before = mode(Q);
    let run = s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&key)]).ok();
    assert_eq!(mode(Q), before, "a decrypted file keeps its mode");
    assert_eq!(run.stdout, UNLOCKED);
    assert_eq!((s.read(PAGE), s.read(Q)), ("# p\n".to_owned(), q_page()));
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(porcelain(&s, &s.store()), "", "git sees the decrypted files unchanged: the index was refreshed");
    assert_eq!(s.pinax(&["q"]).ok().stdout, want);
    let installed = s.installed_key(&s.store());
    assert_eq!(std::fs::read(&installed).expect("the key installed"), std::fs::read(&key).expect("the key"));
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&installed).expect("the key").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the key is the owner's alone");
    }
    assert_eq!(s.pinax(&["encrypt", "--unlock"]).ok().stdout, "unlocked\n", "again: the key here, nothing to decrypt");
}

#[test]
fn a_callers_repository_never_moves_the_unlock() {
    let s = Sandbox::new();
    let key = locked(&s);
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    let elsewhere = s.root().join("elsewhere");
    s.git_init_at(&elsewhere);
    let git_dir = elsewhere.join(".git");
    let (git_dir, work_tree) = (git_dir.to_str().expect("UTF-8"), elsewhere.to_str().expect("UTF-8"));
    let run = s.pinax_env(
        &[("GIT_DIR", git_dir), ("GIT_WORK_TREE", work_tree), ("GIT_INDEX_FILE", "/nonexistent/index")],
        &["encrypt", "--unlock"],
    );
    assert_eq!(run.ok().stdout, UNLOCKED);
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(s.read(Q), q_page());
}

#[test]
fn an_unlock_installs_the_hooks() {
    let s = Sandbox::new();
    s.locked_clone();
    let key = s.origin_key();
    assert_eq!(s.pinax(&["hooks"]).code, 1, "a fresh clone has no hooks");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&key)]).ok();
    assert_eq!(s.pinax(&["hooks"]).ok().stdout, "hooks: installed\n");
}

#[test]
fn a_working_file_whose_ciphertext_is_not_heads_keeps_its_content() {
    let s = Sandbox::new();
    let key = locked(&s);
    let older = s.root().join("older.md");
    std::fs::write(&older, fm("first version", "project", "active", &[], "")).expect("setting up the test: older");
    let oid = s.git_in(&origin(&s), &["hash-object", "-w", "--path", Q, older.to_str().expect("UTF-8")]).set_up();
    let bytes = s.git_bytes_in(&origin(&s), &["cat-file", "blob", oid.stdout.trim()]);
    assert!(bytes.starts_with(CRYPT_HEADER), "setting up the test: the older blob is ciphertext");
    s.write_bytes(Q, &bytes);
    s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&key)]).ok();
    assert!(s.read(Q).contains("title: first version"), "decrypted from its own bytes, not HEAD's");
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(porcelain(&s, &s.store()), format!(" M {Q}\n"), "a change it was, a change it stays");
}

#[test]
fn an_unlock_stopped_by_a_file_that_will_not_decrypt_heals_on_the_next_one() {
    let s = Sandbox::new();
    let key = locked(&s);
    let p = s.store().join(PAGE);
    let mut tampered = std::fs::read(&p).expect("the page");
    tampered.extend_from_slice(b"an edit made while locked\n");
    std::fs::write(&p, tampered).expect("setting up the test: the tampered page");
    let run = s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&key)]).code(1);
    assert_eq!(run.stdout, "decrypted .pinax-version\n", "the files before it were decrypted");
    assert!(run.stderr.contains(&format!("pinax: {PAGE}: could not be decrypted (")), "{}", run.stderr);
    assert!(
        run.stderr.contains(&format!(
            "— nothing else was changed after the files already listed; restore it (`git -C {} checkout -- {PAGE}` \
             drops its change) and run `pinax encrypt --unlock` again",
            s.store().display()
        )),
        "{}",
        run.stderr
    );
    let listed = porcelain(&s, &s.store());
    let listed: Vec<&str> = listed.lines().map(|l| &l[3..]).collect();
    assert!(listed.contains(&PAGE), "{listed:?}");
    assert!(!is_ciphertext(&s.store().join(".pinax-version")));
    for path in listed.iter().filter(|p| **p != PAGE) {
        assert!(is_ciphertext(&s.store().join(path)), "{path} is listed, and decrypted");
    }
    s.git(&["checkout", "--", PAGE]).set_up();
    s.pinax(&["encrypt", "--unlock"]).ok();
    assert_eq!(porcelain(&s, &s.store()), "");
    assert_eq!((s.read(PAGE), s.read(Q)), ("# p\n".to_owned(), q_page()));
}

#[test]
fn files_an_interrupted_unlock_decrypted_without_the_index_heal_on_the_next_one() {
    let s = Sandbox::new();
    let key = locked(&s);
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    s.filter_at(&s.store());
    s.write(PAGE, "# p\n");
    assert!(porcelain(&s, &s.store()).contains(&format!(" M {PAGE}\n")), "setting up the test: git sees a change");
    let run = s.pinax(&["encrypt", "--unlock"]).ok();
    assert_eq!(run.stdout, "decrypted .pinax-version\ndecrypted projects/q.md\nunlocked\n");
    assert_eq!(porcelain(&s, &s.store()), "", "the page decrypted before is unchanged to git again");
}

#[test]
fn a_wrong_or_foreign_key_is_never_installed() {
    let s = Sandbox::new();
    let key = locked(&s);
    let installed = s.installed_key(&s.store());
    let before = s.tree();
    let other = s.other_key();
    let run = s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&other)]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: that key does not decrypt this store (it belongs to another store, or the file is damaged) — \
          nothing was installed; the checkout stays locked"]
    );
    assert!(!installed.exists());
    assert_eq!(state(&s, &s.store()), "locked");
    assert_eq!(s.tree(), before, "no working file touched");

    let bogus = s.root().join("bogus.key");
    std::fs::write(&bogus, "not a key").expect("setting up the test: a file");
    let run = s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&bogus)]).code(1);
    assert_eq!(run.said(), ["pinax: that is not a git-crypt key file"]);
    assert!(!installed.exists());

    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&other, &installed).expect("setting up the test: a wrong key installed");
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    let shown = installed.display();
    assert_eq!(
        run.said(),
        [format!(
            "pinax: {shown} holds a key that does not decrypt this store — remove it (`rm {shown}`) and run `pinax \
             encrypt --unlock` again"
        )]
    );
    assert_eq!(s.tree(), before);
    let run = s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&key)]).ok();
    assert!(run.said().contains(&format!("replacing {shown}: it does not decrypt this store").as_str()), "{run:?}");
    assert_eq!(std::fs::read(&installed).expect("the key"), std::fs::read(&key).expect("the key"));
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn a_linked_worktree_takes_the_main_checkouts_key() {
    let s = Sandbox::new();
    s.crypt_store();
    let wt = s.linked_worktree();
    assert_eq!(state(&s, &wt), "locked");
    let run = on(&s, &wt, &["encrypt", "--unlock"]).ok();
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(
        lines.first().is_some_and(|l| l.starts_with("using the key of /") && l.ends_with("/store")),
        "{}",
        run.stdout
    );
    assert_eq!(lines.last(), Some(&"unlocked"));
    assert_eq!(state(&s, &wt), "unlocked");
    assert_eq!(std::fs::read_to_string(wt.join(PAGE)).expect("the page"), "# p\n", "checked out, decrypted");
    assert_eq!(porcelain(&s, &wt), "");
    let main = s.installed_key(&s.store());
    assert_eq!(std::fs::read(s.installed_key(&wt)).expect("its key"), std::fs::read(main).expect("the main key"));
}

#[test]
fn each_mode_alone_and_key_file_with_unlock() {
    let s = Sandbox::new();
    s.crypt_store();
    for args in [&["encrypt"][..], &["encrypt", "--status", "--unlock"]] {
        s.pinax(args).code(2);
    }
    let run = s.pinax(&["encrypt", "--status", "--key-file", "k"]).code(1);
    assert_eq!(run.said(), ["pinax: --key-file goes with --unlock"]);
}

#[test]
fn what_there_is_nothing_to_unlock_in_says_so() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(run.said(), [format!("pinax: {} is not a git repository", s.store().display())]);
    s.git_init();
    s.write("projects/p.md", "# p\n");
    s.commit_all("store: 1 file");
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(run.said(), ["pinax: this store is not encrypted: nothing to unlock"]);
}

#[test]
fn a_store_with_no_key_to_be_had_says_to_use_a_key_file() {
    let s = Sandbox::new();
    locked(&s);
    let before = s.tree();
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: no GPG recipient in this store (.git-crypt/keys/default/0/ is empty): unlock with --key-file"]
    );
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!(s.tree(), before);
}

#[test]
fn a_git_crypt_that_is_not_there_is_named() {
    let s = Sandbox::new();
    let key = locked(&s);
    let nowhere = s.root().join("nowhere").join("git-crypt");
    let run = s.pinax_env(
        &[("PINAX_GITCRYPT", nowhere.to_str().expect("UTF-8"))],
        &["encrypt", "--unlock", "--key-file", &key_flag(&key)],
    );
    let run = run.code(1);
    assert!(run.stderr.contains("pinax: git-crypt not found"), "{}", run.stderr);
    assert!(run.stderr.contains("PINAX_GITCRYPT"), "{}", run.stderr);
    assert!(!s.installed_key(&s.store()).exists());
}

#[test]
fn the_git_crypt_pinax_gitcrypt_names_is_the_one_the_filter_names() {
    let s = Sandbox::new();
    let key = locked(&s);
    let elsewhere = s.root().join("bin").join("git-crypt");
    std::fs::create_dir_all(elsewhere.parent().expect("a parent")).expect("setting up the test: a directory");
    std::fs::copy(pinax_spec::git_crypt(), &elsewhere).expect("setting up the test: git-crypt copied");
    let named = elsewhere.to_str().expect("UTF-8");
    s.pinax_env(&[("PINAX_GITCRYPT", named)], &["encrypt", "--unlock", "--key-file", &key_flag(&key)]).ok();
    let smudge = || s.git(&["config", "--local", "filter.git-crypt.smudge"]).ok().stdout;
    assert_eq!(smudge(), format!("{named} smudge\n"));
    assert_eq!(s.git(&["config", "--local", "filter.git-crypt.required"]).ok().stdout, "true\n");
    s.pinax_env(&[("PINAX_GITCRYPT", "")], &["encrypt", "--unlock"]).ok();
    let on_path = pinax_spec::git_crypt();
    assert_eq!(smudge(), format!("{} smudge\n", on_path.display()), "an empty PINAX_GITCRYPT is unset: PATH's");
}

#[test]
fn an_unlock_waits_for_another_commands_unlock() {
    let s = Sandbox::new();
    let key = locked(&s);
    let lock = s.hold_unlock_lock(&s.store());
    let mut run = s.start(&[], &["encrypt", "--unlock", "--key-file", &key_flag(&key)]);
    run.until("pinax: another command is unlocking the store: waiting for it");
    drop(lock);
    let run = run.finish().ok();
    assert_eq!(run.stdout, UNLOCKED);
    assert!(!run.stderr.contains("to finish"), "a store locked for want of its key is no unlock to wait out");
}

#[test]
fn a_command_that_waited_reads_what_the_unlock_configured_meanwhile() {
    let s = Sandbox::new();
    let key = locked(&s);
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    let lock = s.hold_unlock_lock(&s.store());
    let mut run = s.start(&[], &["q"]);
    run.until("pinax: another command is unlocking the store: waiting for it to finish");
    s.filter_at(&s.store());
    for (rel, text) in [(".pinax-version", "24\n".to_owned()), (PAGE, "# p\n".to_owned()), (Q, q_page())] {
        s.write(rel, &text);
    }
    drop(lock);
    run.finish().ok();
}

#[test]
fn a_command_waits_while_an_unlock_is_still_decrypting() {
    let s = Sandbox::new();
    let key = locked(&s);
    let want = on(&s, &origin(&s), &["q"]).ok().stdout;
    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    s.filter_at(&s.store());
    assert_eq!(state(&s, &s.store()), "unlocked");
    let lock = s.hold_unlock_lock(&s.store());

    let run = s.pinax_env(&[("GIT_EXEC_PATH", "/x")], &["q"]).code(1);
    assert!(!run.stderr.contains("waiting"), "nothing git runs waits on the unlock: {}", run.stderr);
    assert!(run.stderr.contains("is still ciphertext"), "it read the store at once: {}", run.stderr);

    let mut run = s.start(&[], &["q"]);
    run.until("pinax: another command is unlocking the store: waiting for it to finish");
    for (rel, text) in [(".pinax-version", "24\n".to_owned()), (PAGE, "# p\n".to_owned()), (Q, q_page())] {
        s.write(rel, &text);
    }
    drop(lock);
    let run = run.finish().ok();
    assert_eq!(run.stdout, want);
}

#[test]
fn a_command_never_waits_on_an_unlock_still_asking_for_the_key() {
    let s = Sandbox::new();
    locked(&s);
    let _lock = s.hold_unlock_lock(&s.store());
    let run = s.pinax(&["q"]).code(1);
    assert_eq!(run.said(), [LOCKED_REFUSAL]);
    assert_eq!(
        s.pinax(&["encrypt", "--status"]).ok().stdout.lines().next(),
        Some("state: locked (no key on this checkout)")
    );
}

#[test]
fn a_locked_clone_of_a_store_encrypted_to_a_gpg_key_unlocks_with_gpg() {
    let s = Sandbox::new();
    s.gpg_locked_clone();
    s.install_hooks();
    assert!(is_ciphertext(&s.store().join(PAGE)));
    let run = s.pinax(&["encrypt", "--unlock"]).ok();
    assert_eq!(run.stdout, "decrypted .pinax-version\ndecrypted projects/p.md\nunlocked\n");
    assert_eq!(s.read(PAGE), "# p\n");
    assert!(s.installed_key(&s.store()).is_file());
    assert_eq!(porcelain(&s, &s.store()), "");
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn a_store_key_gpg_cannot_decrypt_is_never_installed() {
    let s = Sandbox::new();
    let fpr = s.gpg_locked_clone();
    s.install_hooks();
    s.write_bytes(&format!("{}/{fpr}.gpg", pinax_spec::RECIPIENTS), b"not an OpenPGP message\n");
    let before = s.tree();
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(run.stdout, "");
    let said = run.said();
    let (head, tail) = (
        format!("pinax: gpg could not decrypt the store key with any key here ({fpr}.gpg: "),
        ") — is your GPG key available?",
    );
    assert!(said.len() == 1 && said[0].starts_with(&head) && said[0].ends_with(tail), "{said:?}");
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!(s.tree(), before);
}

#[test]
fn each_recipient_is_tried_in_turn_until_gpg_opens_one() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let main = s.gpg_store_at(&origin);
    let second = s.gpg_key("second");
    s.add_recipient_at(&origin, &second);
    let (to, from) = (s.store(), origin.to_str().expect("UTF-8").to_owned());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let first = if main < second { &main } else { &second };
    s.write_bytes(&format!("{}/{first}.gpg", pinax_spec::RECIPIENTS), b"not an OpenPGP message\n");
    let run = s.pinax(&["encrypt", "--unlock"]).ok();
    assert!(run.stdout.ends_with("unlocked\n"), "{}", run.stdout);
    assert_eq!(s.read(PAGE), "# p\n");
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn a_key_gpg_gives_that_decrypts_nothing_here_is_never_installed() {
    let s = Sandbox::new();
    let fpr = s.gpg_locked_clone();
    s.install_hooks();
    s.write_bytes(&format!("{}/{fpr}.gpg", pinax_spec::RECIPIENTS), &s.foreign_recipient(&fpr));
    let before = s.tree();
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.said(),
        ["pinax: that key does not decrypt this store (it belongs to another store, or the file is damaged) — \
             nothing was installed; the checkout stays locked"]
    );
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!(s.tree(), before);
}

#[test]
fn ac156g_a_task_reader_and_a_task_writer_unlock_the_store_first() {
    for args in [&["task", "list"][..], &["task", "add", "a"]] {
        let s = Sandbox::new().without("SSH_CONNECTION").with_env("DISPLAY", ":0");
        s.crypt_store();
        s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
        s.tasks(&json!([task("aaaaaaaa-0000-4000-8000-000000000001", 1, &[], "")]));
        let wt = s.linked_worktree();
        let run = on(&s, &wt, args).ok();
        assert!(run.stderr.contains("unlocking it first") && run.stderr.contains("carrying on"), "{}", run.stderr);
        let listed = on(&s, &wt, &["task", "list"]).ok().stdout;
        assert!(listed.contains("task:aaaaaaaa  a task\n"), "the worktree works on the one store's tasks: {listed}");
    }
}

#[test]
fn ac261h_a_task_is_read_whenever_in_an_unlock_it_was_asked_for_by_the_day_and_by_the_open_app() {
    const RING: &str = "tasks/open/aaaaaaaa-0000-4000-8000-000000000001.toml";
    let s = Sandbox::new();
    s.crypt_store_at(&origin(&s));
    let mut ring = task("aaaaaaaa-0000-4000-8000-000000000001", 1, &[], "");
    ring["summary"] = json!("Ring the notary");
    ring["due"] = json!("2026-01-14T00:00:00Z");
    s.tasks_at(&origin(&s), &json!([ring]));
    let key = cloned(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert!(!app.get("/api/day").to_string().contains("notary"), "the store is locked");

    let installed = s.installed_key(&s.store());
    std::fs::create_dir_all(installed.parent().expect("a parent")).expect("setting up the test: the key directory");
    std::fs::copy(&key, &installed).expect("setting up the test: the key installed");
    let lock = s.hold_unlock_lock(&s.store());
    s.filter_at(&s.store());
    let mut day = s.start(&[], &["day"]);
    day.until("pinax: another command is unlocking the store: waiting for it to finish");
    for rel in [".pinax-version", PAGE, RING] {
        let said = app.get("/api/day").to_string();
        assert!(!said.contains("tasks unavailable"), "before {rel}: {said}");
        s.write(rel, &std::fs::read_to_string(origin(&s).join(rel)).expect("the file, decrypted"));
    }
    drop(lock);
    let run = day.finish().ok();
    assert!(run.stdout.contains("Ring the notary"), "{}", run.stdout);
    let said = app.get("/api/day").to_string();
    assert!(said.contains("Ring the notary"), "{said}");
}

const NO_TERMINAL: &str = "a password is typed by a person, at a terminal, and there is none here: run `pinax encrypt \
                           --unlock` in one";

#[test]
fn ac262c_the_password_opens_a_clone_and_is_not_asked_for_again_until_a_lock() {
    let s = Sandbox::new();
    s.password_clone();
    let opened = s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD)]).ok();
    let said = opened.run.stdout;
    assert!(said.starts_with("decrypted ") && said.ends_with("\nunlocked\n"), "{said}");
    assert_eq!(porcelain(&s, &s.store()), "");
    let kept = std::fs::read(s.installed_key(&s.store())).expect("the key installed");
    assert!(kept == std::fs::read(s.installed_key(&origin(&s))).expect("the origin's key"), "the store's own key");
    assert_eq!(s.pinax(&["encrypt", "--unlock"]).ok().stdout, "unlocked\n");
    s.pinax(&["q"]).ok();
    s.pinax(&["encrypt", "--lock"]).ok();
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    assert_eq!(run.said(), [format!("pinax: {NO_TERMINAL}")]);
    s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD)]).ok();
}

#[test]
fn ac262c_a_wrong_password_is_asked_for_again_three_times_in_all_and_changes_nothing() {
    let s = Sandbox::new();
    s.password_clone();
    let config = || std::fs::read_to_string(s.store().join(".git/config")).expect("the repository's settings");
    let (tree, settings) = (s.tree(), config());
    let wrong = [(ASKED, "nine herons"), (ASKED, ""), (ASKED, "nine herons stole the plum jar")];
    let run = s.typing(&["encrypt", "--unlock"], &wrong).code(1);
    let refused = "pinax: the password typed is not this store's, three times over: nothing was changed";
    assert_eq!((run.run.stdout.as_str(), run.run.said()), ("", vec![NOT_IT, NOT_IT, NOT_IT, refused]));
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!((s.tree(), config()), (tree, settings));
    let third = [(ASKED, "ten herons"), (ASKED, "six herons"), (ASKED, PASSWORD)];
    let run = s.typing(&["encrypt", "--unlock"], &third).ok();
    assert_eq!(run.run.stderr.matches(NOT_IT).count(), 2, "{}", run.run.stderr);
    assert_eq!(state(&s, &s.store()), "unlocked");
}

fn with_both(s: &Sandbox) -> String {
    s.password_store();
    let fpr = s.gpg_key("main");
    let recipient = s.add_recipient_at(&s.store(), &fpr);
    s.pinax(&["encrypt", "--lock"]).ok();
    recipient
}

#[test]
fn ac262c_a_gpg_key_here_opens_the_store_first_and_the_password_is_asked_for_when_none_does() {
    let s = Sandbox::new();
    let recipient = with_both(&s);
    let opened = s.typing(&["encrypt", "--unlock"], &[]).ok();
    assert_eq!(opened.shown, "", "nothing is asked");
    s.pinax(&["encrypt", "--lock"]).ok();

    s.write_bytes(&recipient, b"not an OpenPGP message\n");
    let run = s.pinax(&["encrypt", "--unlock"]).code(1);
    let said = run.said().join("\n");
    let opens = "Its password opens this store too: run `pinax encrypt --unlock` in a terminal";
    assert!(said.contains("gpg could not decrypt the store key with any key here") && said.ends_with(opens), "{said}");
    let opened = s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD)]).ok().run;
    let why = "gpg could not decrypt the store key with any key here";
    assert_eq!(opened.stderr.matches(why).count(), 1, "why the password is asked for: {}", opened.stderr);
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn ac262c_a_computer_without_gpg_opens_the_store_by_its_password() {
    let s = Sandbox::new();
    with_both(&s);
    let s = s.with_env("PINAX_GPG", "/nonexistent/gpg");
    let opened = s.typing(&["encrypt", "--unlock"], &[(ASKED, PASSWORD)]).ok().run;
    assert!(opened.stderr.contains("/nonexistent/gpg"), "gpg is told missing: {}", opened.stderr);
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn ac262c_a_key_file_still_opens_a_store_with_a_password() {
    let s = Sandbox::new();
    s.password_clone();
    s.pinax(&["encrypt", "--unlock", "--key-file", &key_flag(&s.origin_key())]).ok();
    assert_eq!(state(&s, &s.store()), "unlocked");
}

#[test]
fn ac262c_a_file_that_is_no_key_locked_with_a_password_is_named_and_nothing_is_asked() {
    let s = Sandbox::new();
    s.password_clone();
    s.write(LOCKED_KEY, "nine herons\n");
    let run = s.typing(&["encrypt", "--unlock"], &[]).code(1);
    assert_eq!(run.shown, "");
    assert_eq!(
        run.run.said(),
        [format!("pinax: {LOCKED_KEY} is not a key locked with a password: nothing was changed")]
    );
}

#[test]
fn ac262e_a_password_is_never_taken_from_a_pipe_an_argument_or_a_variable() {
    let s = Sandbox::new();
    s.password_clone();
    let before = s.tree();
    let bin = pinax_spec::bin();
    let bin = bin.to_str().expect("UTF-8");
    let piped = ["sh", "-c", "printf '%s\\n' \"$1\" | \"$2\" encrypt --unlock", "sh", PASSWORD, bin];
    let at_a_terminal = s.at_the_keyboard(&s.store(), &piped, &[]);
    assert_eq!(at_a_terminal.shown, "", "nothing is asked");
    let unlock = &["encrypt", "--unlock"];
    for run in [
        at_a_terminal.run,
        s.pinax(unlock),
        s.pinax_with_input(unlock, &format!("{PASSWORD}\n")),
        s.pinax_with_env(unlock, "PINAX_PASSWORD", PASSWORD),
    ] {
        assert_eq!(run.code(1).said(), [format!("pinax: {NO_TERMINAL}")]);
    }
    s.pinax(&["encrypt", "--unlock", PASSWORD]).code(2);
    assert_eq!(s.tree(), before);
    assert_eq!(state(&s, &s.store()), "locked");
}

#[test]
fn ac274a_a_locked_store_is_offered_the_key_it_is_locked_to_though_a_newer_part_of_it_is_elsewhere() {
    let s = Sandbox::new();
    let origin = origin(&s);
    s.crypt_store_at(&origin);
    let key = s.gpg_key_of(
        "main",
        First::Signs,
        &[Part { does: Does::Encrypts, made: "20200102", stands: Stands::Usable, is_here: true }],
    );
    s.add_recipient_at(&origin, &key);
    s.is_given_a_part(&key, Part { does: Does::Encrypts, made: "20200103", stands: Stands::Usable, is_here: false });
    let from = origin.to_str().expect("UTF-8");
    s.git_in(s.root(), &["clone", "-q", from, s.store().to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let locked = app.get("/api/day")["locked"].clone();
    assert_eq!(locked["opens"]["gpg"], "main, main@example.invalid", "{locked}");
    let opened = app.post("/api/start/open", &json!("gpg"));
    assert_eq!(state(&s, &s.store()), "unlocked", "{opened}");
}
