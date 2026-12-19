//! `pinax init [DIR] [--gpg-key K|--no-gpg]`: a new store, made whole or not at all. Its manual and files, a git
//! repository on `main` (whatever init.defaultBranch says), git-crypt's key, encrypted to one GPG recipient (the key
//! given, else git's user.signingkey, passed to git-crypt as given) or kept symmetric (--no-gpg), the filter by
//! absolute path and required, the stamp and the hooks; nothing committed. A refusal leaves nothing behind (brain.py's
//! `cmd_init`, 12808–12880; brain's test_slow_hooks Init and test_slow_encryption InitWithGpg cases, its key
//! resolution's refusals now git-crypt's own, ST23's scope change).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::{GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, RECIPIENTS, Sandbox, git_crypt};

const NOT_EMPTY: &str = "exists and is not empty — init only creates a new store";
const NO_KEY: &str =
    "pinax: no GPG key: pass --gpg-key, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)\n";

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

/// A directory under the sandbox's root that is not the store `PINAX_DIR` names.
fn fresh(s: &Sandbox) -> PathBuf {
    s.root().join("fresh")
}

/// The value of `key` in the repository at `dir`, `None` when it is unset.
fn config(s: &Sandbox, dir: &Path, key: &str) -> Option<String> {
    let run = s.git_in(dir, &["config", "--get", key]);
    (run.code == 0).then(|| run.stdout.trim_end().to_owned())
}

/// Sets `key` in the sandbox's global git configuration.
fn global(s: &Sandbox, key: &str, value: &str) {
    s.git_in(s.root(), &["config", "--global", key, value]).ok();
}

/// What `init` prints on stdout for the store at `dest`, the first commit run with `prefix` before `pinax`.
fn initialised(dest: &Path, prefix: &str) -> String {
    initialised_as(dest, &dest.display().to_string(), prefix)
}

/// What `init` prints on stdout for the store at `dest`, `quoted` as a shell reads it.
fn initialised_as(dest: &Path, quoted: &str, prefix: &str) -> String {
    format!(
        "initialised {d} (branch main, v23, encrypted, hooks installed); nothing is committed yet. First commit:\n  \
         git -C {quoted} ls-files -z --cached --others --exclude-standard | {prefix}pinax commit --paths-from-stdin\n",
        d = dest.display()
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

// ------------------------------------------------------------------ the store it makes

#[test]
fn init_makes_an_unlocked_store_on_main_with_its_hooks_and_nothing_committed() {
    let s = Sandbox::new();
    // init.defaultBranch=master in the global configuration: init still says main.
    global(&s, "init.defaultBranch", "master");
    let dest = fresh(&s);
    let run = s.pinax(&["init", path(&dest), "--no-gpg"]).ok();
    // The store PINAX_DIR names is another: the first commit names this one.
    assert_eq!(run.stdout, initialised(&dest, &format!("PINAX_DIR={} ", dest.display())));
    let git = |args: &[&str]| s.git_in(&dest, args).ok().stdout.trim_end().to_owned();
    assert_eq!(git(&["symbolic-ref", "--short", "HEAD"]), "main");
    assert_eq!(git(&["rev-list", "--all", "--count"]), "0");
    let read = |rel: &str| fs::read_to_string(dest.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    assert_eq!(read(".pinax-version"), "23\n");
    // The scaffold's sentinel dates were restamped (normalize), from the clock.
    for moc in ["mocs/now.md", "mocs/goals.md", "mocs/people.md"] {
        assert!(!read(moc).contains("1970-01-01"), "{moc}: {}", read(moc));
        assert!(read(moc).contains("created: 2026-01-15\n"), "{moc}: {}", read(moc));
    }
    // The fixed files, and pinax.toml is the scaffold `config --defaults` prints.
    assert_eq!(read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(read(".gitignore"), GITIGNORE);
    assert_eq!(read("pinax.toml"), s.pinax(&["config", "--defaults"]).ok().stdout);
    // The manual, never the examples.
    for rel in ["AGENTS.md", "CLAUDE.md", "PERSONAL.md", "README.md", "log.md", "workspaces.md", "mocs/now.md"] {
        assert!(dest.join(rel).is_file(), "{rel}");
    }
    assert!(dest.join(".agents/rules/encryption.md").is_file());
    assert!(!dest.join("examples").exists());
    assert!(!dest.join("brain.toml").exists());
    // git-crypt's key, and the filter naming git-crypt by its absolute path, required.
    assert!(dest.join(".git/git-crypt/keys/default").is_file());
    let gc = git_crypt();
    for (key, verb) in [
        ("filter.git-crypt.clean", "clean"),
        ("filter.git-crypt.smudge", "smudge"),
        ("diff.git-crypt.textconv", "diff"),
    ] {
        assert_eq!(config(&s, &dest, key), Some(format!("{} {verb}", gc.display())), "{key}");
    }
    assert_eq!(config(&s, &dest, "filter.git-crypt.required").as_deref(), Some("true"));
    // Unlocked, its hooks installed and verified.
    let here = [("PINAX_DIR", path(&dest))];
    assert_eq!(s.pinax_env(&here, &["encrypt", "--status"]).ok().stdout, "state: unlocked\n");
    assert_eq!(s.pinax_env(&here, &["hooks", "--check"]).ok().stdout, "hooks: installed\n");
}

#[test]
fn init_with_no_directory_makes_the_store_pinax_names() {
    let s = Sandbox::new();
    let run = s.initialised_store().ok();
    // A bare `pinax` reaches it: the first commit needs no prefix.
    assert_eq!(run.stdout, initialised(&s.store(), ""));
    assert_eq!(s.pinax(&["version"]).ok().stdout, "cli v23, store v23\n");
}

#[test]
fn init_makes_the_store_store_names_and_the_first_commit_names_it() {
    let s = Sandbox::new();
    let dest = fresh(&s);
    let run = s.pinax(&["--store", path(&dest), "init", "--no-gpg"]).ok();
    // A bare `pinax` reaches PINAX_DIR's store, not this one.
    assert_eq!(run.stdout, initialised(&dest, &format!("PINAX_DIR={} ", dest.display())));
    assert!(dest.join(".pinax-version").is_file());
    assert!(!s.store().exists());
}

#[test]
fn a_relative_directory_is_made_from_the_working_directory_and_printed_as_a_shell_reads_it() {
    let s = Sandbox::new();
    // The working directory is the sandbox's root, which the process knows with every link resolved (the link the
    // sandbox's root is, and on macOS /var's to /private/var).
    let dest = fs::canonicalize(s.root()).expect("the root resolved").join("my store");
    let run = s.pinax(&["init", "my store", "--no-gpg"]).ok();
    let quoted = format!("'{}'", dest.display());
    assert_eq!(run.stdout, initialised_as(&dest, &quoted, &format!("PINAX_DIR={quoted} ")));
    assert!(dest.join(".pinax-version").is_file());
}

#[test]
fn an_empty_directory_is_a_place_for_a_store() {
    let s = Sandbox::new();
    let dest = fresh(&s);
    fs::create_dir(&dest).expect("a directory");
    s.pinax(&["init", path(&dest), "--no-gpg"]).ok();
    assert!(dest.join(".git").is_dir());
    assert!(dest.join("AGENTS.md").is_file());
}

// ------------------------------------------------------------------ the key

#[test]
fn init_encrypts_the_key_to_the_gpg_key_given_and_its_first_commit_passes_the_gate() {
    let s = Sandbox::new();
    let fpr = s.gpg_key("main");
    let dest = s.store();
    let run = s.pinax(&["init", "--gpg-key", &fpr]).ok();
    assert!(run.stderr.contains(&format!("encrypting to {fpr}\n")), "{}", run.stderr);
    assert!(dest.join(RECIPIENTS).join(format!("{fpr}.gpg")).is_file());
    // The pinned git-crypt's own file is the one the encryption gate knows.
    assert_eq!(fs::read_to_string(dest.join(".git-crypt/.gitattributes")).expect("read"), GITCRYPT_ATTRIBUTES);
    // The recipient decrypts to the checkout's key.
    s.pinax(&["encrypt", "--verify-key"]).ok();
    // The first commit, as init says to make it, passes the gate, and nothing in history is plaintext.
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.warm("off");
    let files = s.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).ok().stdout;
    s.pinax_with_input(&["commit", "--paths-from-stdin"], &files).ok();
    assert_eq!(s.git(&["rev-list", "--all", "--count"]).ok().stdout, "1\n");
    s.pinax(&["encrypt", "--deep"]).ok();
}

#[test]
fn git_s_signing_key_is_the_key_when_none_is_given() {
    let s = Sandbox::new();
    let fpr = s.gpg_key("main");
    global(&s, "user.signingkey", &fpr);
    let run = s.initialised_store_with(&[]).ok();
    assert!(run.stderr.contains(&format!("encrypting to {fpr}\n")), "{}", run.stderr);
    assert_eq!(listing(&s.store().join(RECIPIENTS)), [format!("{fpr}.gpg")]);
}

#[test]
fn without_a_key_init_refuses_and_makes_nothing() {
    let s = Sandbox::new();
    let run = s.initialised_store_with(&[]).code(1);
    assert!(run.stderr.ends_with(NO_KEY), "{}", run.stderr);
    assert!(!s.store().exists());
    // An empty directory stays as it was.
    fs::create_dir(s.store()).expect("a directory");
    let run = s.initialised_store_with(&[]).code(1);
    assert!(run.stderr.ends_with(NO_KEY), "{}", run.stderr);
    assert_eq!(listing(&s.store()), Vec::<String>::new());
}

#[test]
fn a_key_git_crypt_refuses_is_its_failure_and_the_store_is_rolled_back() {
    let s = Sandbox::new();
    // git-crypt runs the sandbox's gpg: the sandbox stops what it starts.
    s.gpg(&["--list-keys"]);
    let run = s.initialised_store_with(&["--gpg-key", "NOSUCHKEY0000"]).code(1);
    assert!(run.stderr.contains("pinax: git-crypt add-gpg-user failed: "), "{}", run.stderr);
    assert!(!s.store().exists());
    fs::create_dir(s.store()).expect("a directory");
    let run = s.initialised_store_with(&["--gpg-key", "NOSUCHKEY0000"]).code(1);
    assert!(run.stderr.contains("pinax: git-crypt add-gpg-user failed: "), "{}", run.stderr);
    assert_eq!(listing(&s.store()), Vec::<String>::new());
}

#[test]
fn gpg_key_and_no_gpg_together_are_a_usage_error() {
    let s = Sandbox::new();
    let run = s.pinax(&["init", "--gpg-key", "K", "--no-gpg"]).code(2);
    assert!(run.stderr.contains("cannot be used with"), "{}", run.stderr);
    assert!(!s.store().exists());
}

// ------------------------------------------------------------------ refusals

#[test]
fn init_refuses_a_place_that_is_taken() {
    let s = Sandbox::new();
    let dest = fresh(&s);
    fs::create_dir(&dest).expect("a directory");
    fs::write(dest.join("notes.md"), "mine\n").expect("a file");
    let run = s.pinax(&["init", path(&dest), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", dest.display()).as_str()));
    assert_eq!(listing(&dest), ["notes.md"]);
    assert_eq!(fs::read_to_string(dest.join("notes.md")).expect("read"), "mine\n");
    // A file is no place for a store either.
    let file = s.root().join("file");
    fs::write(&file, "a file\n").expect("a file");
    let run = s.pinax(&["init", path(&file), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", file.display()).as_str()));
    assert_eq!(fs::read_to_string(&file).expect("read"), "a file\n");
    // Nor a link to nothing, which stays.
    let link = s.root().join("link");
    std::os::unix::fs::symlink(s.root().join("missing"), &link).expect("a link");
    let run = s.pinax(&["init", path(&link), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", link.display()).as_str()));
    assert!(fs::symlink_metadata(&link).is_ok(), "the link was removed");
    // Nor a link to an empty directory: init would fill the directory it names, and empty it on its way out.
    let target = s.root().join("target");
    fs::create_dir(&target).expect("a directory");
    let linked = s.root().join("linked");
    std::os::unix::fs::symlink(&target, &linked).expect("a link");
    let run = s.pinax(&["init", path(&linked), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", linked.display()).as_str()));
    assert!(listing(&target).is_empty(), "init wrote through the link");
}

#[test]
fn a_failure_after_the_store_is_made_removes_it() {
    let s = Sandbox::new();
    // A git-crypt that runs but fails: git's repository is made before it runs.
    let failing = s.root().join("failing-git-crypt");
    fs::write(&failing, "#!/bin/sh\necho 'simulated failure' >&2\nexit 1\n").expect("a program");
    fs::set_permissions(&failing, fs::Permissions::from_mode(0o755)).expect("its mode");
    let env = [("PINAX_GITCRYPT", path(&failing))];
    let run = s.pinax_env(&env, &["init", "--no-gpg"]).code(1);
    assert!(run.stderr.ends_with("pinax: git-crypt init failed: simulated failure\n"), "{}", run.stderr);
    assert!(!s.store().exists());
    // Run again with a git-crypt that works, it makes the store.
    s.initialised_store().ok();
}

#[test]
fn without_git_crypt_init_refuses_and_makes_nothing() {
    let s = Sandbox::new();
    let missing = s.root().join("no-git-crypt");
    let run = s.pinax_env(&[("PINAX_GITCRYPT", path(&missing))], &["init", "--no-gpg"]).code(1);
    assert!(run.stderr.contains(&format!("pinax: git-crypt not found ({})", missing.display())), "{}", run.stderr);
    assert!(!s.store().exists());
}
