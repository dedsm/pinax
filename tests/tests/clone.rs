//! `pinax clone URL [DIR] [--key-file F]` (ST44; brain.py 12899–12917, `cmd_clone`; the clone cases of brain's
//! test_slow_encryption, renamed): a store brought to a new machine. `git clone -q` into DIR (else the store the run
//! names), which must be free or an empty directory; the hooks installed; then, with `--key-file`, the unlock as
//! `pinax encrypt --unlock --key-file` runs it, or else the next step printed, which names the clone unless a bare
//! `pinax` reaches it already.

use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::{CRYPT_HEADER, PAGE, Sandbox};

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

/// An unlocked store at `origin` under the sandbox's root, committed: what a clone is made from; its path.
fn origin(s: &Sandbox) -> PathBuf {
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    origin
}

/// `pinax <args>` on the store at `dir`.
fn on(s: &Sandbox, dir: &Path, args: &[&str]) -> pinax_spec::Run {
    s.pinax_env(&[("PINAX_DIR", path(dir))], args)
}

/// The crypt state's name of the store at `dir`.
fn state(s: &Sandbox, dir: &Path) -> String {
    on(s, dir, &["encrypt", "--status", "--json"]).ok().json()["state"].as_str().unwrap_or_default().to_owned()
}

/// `git status --porcelain` in `dir`.
fn porcelain(s: &Sandbox, dir: &Path) -> String {
    s.git_in(dir, &["status", "--porcelain"]).ok().stdout
}

/// What a clone without a key prints, its next step run as `pinax` (with its prefix).
fn cloned(dest: &Path, pinax: &str) -> String {
    format!(
        "cloned {} (hooks installed; locked). Next: run `{pinax} encrypt --unlock` (needs your GPG key)\n",
        dest.display()
    )
}

/// The names in `dir`, sorted; none when it is not there.
fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| entries.map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

// ------------------------------------------------------------------ with a key file

#[test]
fn a_clone_with_a_key_file_is_unlocked_with_its_hooks_installed() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let key = s.export_key_at(&origin, "origin");
    // No DIR: the store the run names (PINAX_DIR).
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

// ------------------------------------------------------------------ without one

#[test]
fn without_a_key_file_the_clone_is_locked_and_its_next_step_names_it() {
    let s = Sandbox::new();
    let origin = s.root().join("origin");
    s.gpg_store_at(&origin);
    let dest = s.root().join("clone");
    // PINAX_DIR names another store: the next step names the clone.
    let run = s.pinax(&["clone", path(&origin), path(&dest)]).ok();
    assert_eq!(run.stdout, cloned(&dest, &format!("PINAX_DIR={} pinax", dest.display())));
    assert!(fs::read(dest.join(PAGE)).expect("the page").starts_with(CRYPT_HEADER), "still ciphertext");
    assert_eq!(state(&s, &dest), "locked");
    assert_eq!(on(&s, &dest, &["hooks", "--check"]).ok().stdout, "hooks: installed\n");
    assert!(!s.store().exists(), "the store PINAX_DIR names is untouched");
    // The next step, run as printed: gpg opens the store's key.
    on(&s, &dest, &["encrypt", "--unlock"]).ok();
    assert_eq!(fs::read_to_string(dest.join(PAGE)).expect("the page"), "# p\n");
    assert_eq!(porcelain(&s, &dest), "", "the index was refreshed");
}

#[test]
fn a_clone_a_bare_pinax_reaches_needs_no_prefix() {
    let s = Sandbox::new();
    let origin = origin(&s);
    let run = s.pinax(&["clone", path(&origin)]).ok();
    assert_eq!(run.stdout, cloned(&s.store(), "pinax"));
    assert_eq!(state(&s, &s.store()), "locked");
}

#[test]
fn a_relative_url_and_directory_are_read_from_the_working_directory() {
    let s = Sandbox::new();
    origin(&s);
    // The working directory is the sandbox's root, which the process knows with every link resolved.
    let dest = fs::canonicalize(s.root()).expect("the root resolved").join("my clone");
    let run = s.pinax(&["clone", "origin", "my clone"]).ok();
    assert_eq!(run.stdout, cloned(&dest, &format!("PINAX_DIR='{}' pinax", dest.display())));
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

// ------------------------------------------------------------------ refused

#[test]
fn a_place_that_is_taken_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    let origin = origin(&s);
    s.write("notes.md", "mine\n");
    let before = s.tree();
    let run = s.pinax(&["clone", path(&origin)]).code(1);
    assert_eq!(run.said(), [format!("pinax: {} exists and is not empty", s.store().display())]);
    assert_eq!(s.tree(), before);
    // A file is no place either.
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
    // An empty directory stays as it was.
    fs::create_dir(s.store()).expect("an empty directory");
    s.pinax(&["clone", path(&nowhere)]).code(1);
    assert_eq!(listing(&s.store()), Vec::<String>::new());
}
