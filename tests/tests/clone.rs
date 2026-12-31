use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::{CRYPT_HEADER, PAGE, Sandbox, fm, review_page, series_page, task};
use serde_json::json;

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

fn origin(s: &Sandbox) -> PathBuf {
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    origin
}

fn on(s: &Sandbox, dir: &Path, args: &[&str]) -> pinax_spec::Run {
    s.pinax_env(&[("PINAX_DIR", path(dir))], args)
}

fn state(s: &Sandbox, dir: &Path) -> String {
    on(s, dir, &["encrypt", "--status", "--json"]).ok().json()["state"].as_str().unwrap_or_default().to_owned()
}

fn porcelain(s: &Sandbox, dir: &Path) -> String {
    s.git_in(dir, &["status", "--porcelain"]).ok().stdout
}

fn cloned(dest: &Path, pinax: &str, opens: &str) -> String {
    format!("cloned {} (hooks installed; locked). Next: run `{pinax} encrypt --unlock`{opens}\n", dest.display())
}

const A_KEY_FILE: &str = " (needs its key file: --key-file <file>)";

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| entries.map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn a_clone_with_a_key_file_is_unlocked_with_its_hooks_installed() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let key = s.export_key_at(&origin, "origin");
    let run = s.pinax(&["clone", path(&origin), "--key-file", path(&key)]).ok();
    assert_eq!(run.stdout, "decrypted .pinax-version\ndecrypted projects/p.md\nunlocked\n");
    assert_eq!(s.read(PAGE), "# p\n");
    assert_eq!(state(&s, &s.store()), "unlocked");
    assert_eq!(s.pinax(&["hooks", "--check"]).ok().stdout, "hooks: installed\n");
    assert_eq!(porcelain(&s, &s.store()), "", "git sees the decrypted files unchanged");
    assert_eq!(fs::read(s.installed_key(&s.store())).expect("the key installed"), fs::read(&key).expect("the key"));
}

#[test]
fn a_key_that_does_not_decrypt_the_store_is_never_installed_and_the_clone_stays_locked() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let other = s.other_key();
    let run = s.pinax(&["clone", path(&origin), "--key-file", path(&other)]).code(1);
    assert!(run.said().iter().any(|l| l.starts_with("pinax: that key does not decrypt this store")), "{}", run.stderr);
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!(state(&s, &s.store()), "locked");
    assert_eq!(s.pinax(&["hooks", "--check"]).ok().stdout, "hooks: installed\n", "the hooks came first");
}

#[test]
fn without_a_key_file_the_clone_is_locked_and_its_next_step_names_it() {
    let s = Sandbox::new();
    let origin = s.root().join("origin");
    s.gpg_store_at(&origin);
    let dest = s.root().join("clone");
    let run = s.pinax(&["clone", path(&origin), path(&dest)]).ok();
    assert_eq!(run.stdout, cloned(&dest, &format!("PINAX_DIR={} pinax", dest.display()), " (needs your GPG key)"));
    assert!(fs::read(dest.join(PAGE)).expect("the page").starts_with(CRYPT_HEADER), "still ciphertext");
    assert_eq!(state(&s, &dest), "locked");
    assert_eq!(on(&s, &dest, &["hooks", "--check"]).ok().stdout, "hooks: installed\n");
    assert!(!s.store().exists(), "the store PINAX_DIR names is untouched");
    on(&s, &dest, &["encrypt", "--unlock"]).ok();
    assert_eq!(fs::read_to_string(dest.join(PAGE)).expect("the page"), "# p\n");
    assert_eq!(porcelain(&s, &dest), "", "the index was refreshed");
}

#[test]
fn a_clone_a_bare_pinax_reaches_needs_no_prefix() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let run = s.pinax(&["clone", path(&origin)]).ok();
    assert_eq!(run.stdout, cloned(&s.store(), "pinax", A_KEY_FILE));
    assert_eq!(state(&s, &s.store()), "locked");
}

#[test]
fn a_relative_url_and_directory_are_read_from_the_working_directory() {
    let s = Sandbox::new();
    origin(&s);
    let dest = fs::canonicalize(s.root()).expect("the root resolved").join("my clone");
    let run = s.pinax(&["clone", "origin", "my clone"]).ok();
    assert_eq!(run.stdout, cloned(&dest, &format!("PINAX_DIR='{}' pinax", dest.display()), A_KEY_FILE));
    assert!(dest.join(PAGE).is_file());
}

#[test]
fn an_empty_directory_is_a_place_for_a_clone() {
    let s = Sandbox::new();
    let origin = origin(&s);
    fs::create_dir(s.store()).expect("an empty directory");
    s.pinax(&["clone", path(&origin)]).ok();
    assert!(s.store().join(PAGE).is_file());
}

#[test]
fn a_place_that_is_taken_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    let origin = origin(&s);
    s.write("notes.md", "mine\n");
    let before = s.tree();
    let run = s.pinax(&["clone", path(&origin)]).code(1);
    assert_eq!(run.said(), [format!("pinax: {} exists and is not empty", s.store().display())]);
    assert_eq!(s.tree(), before);
    let file = s.root().join("a-file");
    fs::write(&file, "x").expect("a file");
    let run = s.pinax(&["clone", path(&origin), path(&file)]).code(1);
    assert_eq!(run.said(), [format!("pinax: {} exists and is not empty", file.display())]);
    assert_eq!(fs::read_to_string(&file).expect("the file"), "x");
}

#[test]
fn a_clone_git_refuses_says_what_git_said_and_leaves_nothing() {
    let s = Sandbox::new();
    let nowhere = s.root().join("nowhere.git");
    let run = s.pinax(&["clone", path(&nowhere)]).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("pinax: git clone failed: "), "{said:?}");
    assert!(said[0].contains(path(&nowhere)), "git's own words name the repository: {said:?}");
    assert!(!s.store().exists(), "nothing made");
    fs::create_dir(s.store()).expect("an empty directory");
    s.pinax(&["clone", path(&nowhere)]).code(1);
    assert_eq!(listing(&s.store()), Vec::<String>::new());
}

#[test]
fn ac261a_a_new_clone_has_the_tasks_once_it_is_unlocked() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let mut due = task("aaaaaaaa-0000-4000-8000-000000000001", 1, &["owed", "pat-doe"], "harbour");
    due["due"] = json!("2026-01-14T00:00:00Z");
    s.tasks_at(&origin, &json!([due]));
    let key = s.export_key_at(&origin, "origin");
    let bare = s.root().join("bare.git");
    s.git_in(s.root(), &["clone", "-q", "--bare", path(&origin), path(&bare)]).ok();
    let origin = bare;
    s.pinax(&["clone", path(&origin)]).ok();
    assert!(s.pinax(&["task", "list"]).code(1).stderr.contains("store is locked"));
    s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"owed\"\n");
    s.write("resources/sync-pat.md", &series_page("Sync Pat", &["pat-doe"], ""));
    s.write(
        "resources/review-pat.md",
        &review_page("2026-12-30", "planned", Some("pat-doe"), "2026-12-03", "\n## Notes\n"),
    );
    let is_read_by = |reader: &str, said: &str, words: &str| assert!(said.contains(words), "{reader}: {said}");
    is_read_by("the day", &s.pinax(&["day"]).ok().stdout, "a task");
    is_read_by("the review", &s.pinax(&["review"]).ok().stdout, "task:aaaaaaaa");
    is_read_by("health", &s.pinax(&["health", "--no-fetch"]).stdout, "carry no person tag: a task");
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    is_read_by("a meeting", &s.pinax(&["meet", "sync-pat", "--prep"]).ok().stdout, "a task");
    is_read_by("a review page", &s.pinax(&["perf", "review-pat", "--json"]).ok().stdout, "a task");
    s.write("projects/harbour.md", &fm("Harbour", "project", "active", &[], ""));
    let item = "dstask:aaaaaaaa-0000-4000-8000-000000000001";
    let captured = s.pinax(&["capture", "--item", item, "words"]).ok().stdout;
    let (file, _) = captured.split_once(" ← ").expect("the capture's file");
    is_read_by("a capture", &s.read(file), "[[harbour]]");
    let web = s.serve(&[]);
    is_read_by("the app", &web.asked_by(&s).get("/api/day").to_string(), "a task");
    drop(web);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    is_read_by(
        "a move",
        &s.pinax(&["mv", "pat-doe", "resources/pat-roe"]).ok().stdout,
        "1 task(s) now tagged +pat-roe",
    );
    let theirs = s.pinax(&["task", "list", "--with", "pat-roe"]).ok().stdout;
    assert!(theirs.starts_with("task:aaaaaaaa  a task"), "their tasks moved too: {theirs}");
    assert_eq!(
        s.pinax(&["task", "list"]).ok().stdout,
        "task:aaaaaaaa  a task · owed to Pat Doe · due 2026-01-14 · Harbour\n"
    );
    s.pinax(&["task", "done", "aaaaaaaa"]).ok();
    let files = s.git_in(&origin, &["ls-tree", "-r", "--name-only", "HEAD"]).ok().stdout;
    assert!(files.contains("tasks/done/aaaaaaaa-0000-4000-8000-000000000001.toml"), "sent back: {files}");
}

#[test]
fn ac262d_a_clone_of_a_store_with_a_password_says_that_its_password_opens_it() {
    let s = Sandbox::new();
    s.password_clone();
    let (origin, dest) = (s.root().join("origin"), s.root().join("dest"));
    let run = s.pinax(&["clone", path(&origin), path(&dest)]).ok();
    let pinax = format!("PINAX_DIR={} pinax", dest.display());
    assert_eq!(run.stdout, cloned(&dest, &pinax, " in a terminal (needs its password)"));

    let fpr = s.gpg_key("main");
    s.add_recipient_at(&origin, &fpr);
    let both = s.root().join("both");
    let run = s.pinax(&["clone", path(&origin), path(&both)]).ok();
    let pinax = format!("PINAX_DIR={} pinax", both.display());
    assert_eq!(run.stdout, cloned(&both, &pinax, " in a terminal (needs your GPG key or its password)"));
}
