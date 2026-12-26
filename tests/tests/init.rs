use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::{GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, RECIPIENTS, Sandbox, git_crypt, not_here, on_path};

const NOT_EMPTY: &str = "exists and is not empty — init only creates a new store";
const NO_KEY: &str =
    "pinax: no GPG key: pass --gpg-key, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)\n";

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

fn fresh(s: &Sandbox) -> PathBuf {
    s.root().join("fresh")
}

fn config(s: &Sandbox, dir: &Path, key: &str) -> Option<String> {
    let run = s.git_in(dir, &["config", "--get", key]);
    (run.code == 0).then(|| run.stdout.trim_end().to_owned())
}

fn global(s: &Sandbox, key: &str, value: &str) {
    s.git_in(s.root(), &["config", "--global", key, value]).ok();
}

fn initialised(dest: &Path, prefix: &str) -> String {
    initialised_as(dest, &dest.display().to_string(), prefix)
}

fn initialised_as(dest: &Path, quoted: &str, prefix: &str) -> String {
    format!(
        "initialised {d} (branch main, v23, encrypted, hooks installed); nothing is committed yet. First commit:\n  \
         git -C {quoted} ls-files -z --cached --others --exclude-standard | {prefix}pinax commit --paths-from-stdin\n",
        d = dest.display()
    )
}

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| entries.map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn init_makes_an_unlocked_store_on_main_with_its_hooks_and_nothing_committed() {
    let s = Sandbox::new();
    global(&s, "init.defaultBranch", "master");
    let dest = fresh(&s);
    let run = s.pinax(&["init", path(&dest), "--no-gpg"]).ok();
    assert_eq!(run.stdout, initialised(&dest, &format!("PINAX_DIR={} ", dest.display())));
    let git = |args: &[&str]| s.git_in(&dest, args).ok().stdout.trim_end().to_owned();
    assert_eq!(git(&["symbolic-ref", "--short", "HEAD"]), "main");
    assert_eq!(git(&["rev-list", "--all", "--count"]), "0");
    let read = |rel: &str| fs::read_to_string(dest.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    assert_eq!(read(".pinax-version"), "23\n");
    for moc in ["mocs/now.md", "mocs/goals.md", "mocs/people.md"] {
        assert!(!read(moc).contains("1970-01-01"), "{moc}: {}", read(moc));
        assert!(read(moc).contains("created: 2026-01-15\n"), "{moc}: {}", read(moc));
    }
    assert_eq!(read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(read(".gitignore"), GITIGNORE);
    assert_eq!(read("pinax.toml"), s.pinax(&["config", "--defaults"]).ok().stdout);
    for rel in ["AGENTS.md", "CLAUDE.md", "PERSONAL.md", "README.md", "log.md", "workspaces.md", "mocs/now.md"] {
        assert!(dest.join(rel).is_file(), "{rel}");
    }
    assert!(dest.join(".agents/rules/encryption.md").is_file());
    assert!(!dest.join("examples").exists());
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
    let here = [("PINAX_DIR", path(&dest))];
    assert_eq!(s.pinax_env(&here, &["encrypt", "--status"]).ok().stdout, "state: unlocked\n");
    assert_eq!(s.pinax_env(&here, &["hooks", "--check"]).ok().stdout, "hooks: installed\n");
}

#[test]
fn init_with_no_directory_makes_the_store_pinax_names() {
    let s = Sandbox::new();
    let run = s.initialised_store().ok();
    assert_eq!(run.stdout, initialised(&s.store(), ""));
    assert_eq!(s.pinax(&["version"]).ok().stdout, "cli v23, store v23\n");
}

#[test]
fn init_makes_the_store_store_names_and_the_first_commit_names_it() {
    let s = Sandbox::new();
    let dest = fresh(&s);
    let run = s.pinax(&["--store", path(&dest), "init", "--no-gpg"]).ok();
    assert_eq!(run.stdout, initialised(&dest, &format!("PINAX_DIR={} ", dest.display())));
    assert!(dest.join(".pinax-version").is_file());
    assert!(!s.store().exists());
}

#[test]
fn a_relative_directory_is_made_from_the_working_directory_and_printed_as_a_shell_reads_it() {
    let s = Sandbox::new();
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

#[test]
fn init_encrypts_the_key_to_the_gpg_key_given_and_its_first_commit_passes_the_gate() {
    let s = Sandbox::new();
    let fpr = s.gpg_key("main");
    let dest = s.store();
    let run = s.pinax(&["init", "--gpg-key", &fpr]).ok();
    assert!(run.stderr.contains(&format!("encrypting to {fpr}\n")), "{}", run.stderr);
    assert!(dest.join(RECIPIENTS).join(format!("{fpr}.gpg")).is_file());
    assert_eq!(fs::read_to_string(dest.join(".git-crypt/.gitattributes")).expect("read"), GITCRYPT_ATTRIBUTES);
    s.pinax(&["encrypt", "--verify-key"]).ok();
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
    fs::create_dir(s.store()).expect("a directory");
    let run = s.initialised_store_with(&[]).code(1);
    assert!(run.stderr.ends_with(NO_KEY), "{}", run.stderr);
    assert_eq!(listing(&s.store()), Vec::<String>::new());
}

#[test]
fn a_key_git_crypt_refuses_is_its_failure_and_the_store_is_rolled_back() {
    let s = Sandbox::new();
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
    let file = s.root().join("file");
    fs::write(&file, "a file\n").expect("a file");
    let run = s.pinax(&["init", path(&file), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", file.display()).as_str()));
    assert_eq!(fs::read_to_string(&file).expect("read"), "a file\n");
    let link = s.root().join("link");
    std::os::unix::fs::symlink(s.root().join("missing"), &link).expect("a link");
    let run = s.pinax(&["init", path(&link), "--no-gpg"]).code(1);
    assert_eq!(run.stderr.lines().last(), Some(format!("pinax: {} {NOT_EMPTY}", link.display()).as_str()));
    assert!(fs::symlink_metadata(&link).is_ok(), "the link was removed");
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
    let failing = s.root().join("failing-git-crypt");
    fs::write(&failing, "#!/bin/sh\necho 'simulated failure' >&2\nexit 1\n").expect("a program");
    fs::set_permissions(&failing, fs::Permissions::from_mode(0o755)).expect("its mode");
    let env = [("PINAX_GITCRYPT", path(&failing))];
    let run = s.pinax_env(&env, &["init", "--no-gpg"]).code(1);
    assert!(run.stderr.ends_with("pinax: git-crypt init failed: simulated failure\n"), "{}", run.stderr);
    assert!(!s.store().exists());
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

#[test]
fn ac193a_init_and_clone_name_the_package_of_the_program_that_is_missing_and_make_nothing() {
    let s = Sandbox::new();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    let fpr = s.gpg_key("main");
    let encrypting = format!("encrypting to {fpr}");
    for (program, package, args, before) in [
        ("git", "git", &["init", "--no-gpg"][..], None),
        ("git", "git", &["clone", path(&origin)], None),
        ("git-crypt", "git-crypt", &["init", "--no-gpg"], None),
        ("gpg", "gnupg", &["init", "--gpg-key", &fpr], Some(encrypting.as_str())),
    ] {
        let run = s.pinax_env(&[("PATH", &s.path_without(program))], args).code(1);
        let refusal = not_here(program, package);
        let want: Vec<&str> = before.into_iter().chain([refusal.as_str()]).collect();
        assert_eq!((run.stdout.as_str(), run.said()), ("", want), "{args:?}");
        assert!(!s.store().exists(), "{args:?} without {program}");
    }
    let gpg = on_path("gpg");
    let named = [("PATH", s.path_without("gpg")), ("PINAX_GPG", path(&gpg).to_owned())];
    let named = named.each_ref().map(|(key, value)| (*key, value.as_str()));
    let run = s.pinax_env(&named, &["init", "--gpg-key", &fpr]).code(1);
    let said = "pinax: git-crypt add-gpg-user failed: gpg: No such file or directory";
    assert_eq!(run.said()[..2], [encrypting.as_str(), said], "a gpg is on this machine, where git-crypt does not look");
    let run = s.pinax_env(&[("PATH", &s.path_without("nothing"))], &["init", "--gpg-key", &fpr]).ok();
    assert!(run.stdout.starts_with("initialised "), "{}", run.stdout);
    let elsewhere = s.root().join("elsewhere");
    let run = s.pinax_env(&[("PATH", &s.path_without("gpg"))], &["init", path(&elsewhere), "--no-gpg"]).ok();
    assert!(run.stdout.starts_with("initialised "), "a store with no GPG key needs no gpg: {}", run.stdout);
}

#[test]
fn ac193a_a_clone_whose_unlock_finds_no_git_crypt_stays_with_its_hooks() {
    let s = Sandbox::new();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    let key = s.origin_key();
    let without = s.path_without("git-crypt");
    let run = s.pinax_env(&[("PATH", &without)], &["clone", path(&origin), "--key-file", path(&key)]).code(1);
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![not_here("git-crypt", "git-crypt").as_str()]));
    assert!(!s.installed_key(&s.store()).exists());
    assert_eq!(s.pinax(&["hooks", "--check"]).ok().stdout, "hooks: installed\n");
}

#[test]
fn ac193a_a_git_or_a_gpg_named_by_a_variable_keeps_its_words() {
    let s = Sandbox::new();
    let run = s.pinax_env(&[("PINAX_GIT", "/nonexistent/git")], &["init", "--no-gpg"]).code(1);
    assert_eq!(run.said(), ["pinax: git init failed: /nonexistent/git: not found"]);
    let fpr = s.gpg_locked_clone();
    let dest = s.root().join("elsewhere");
    let origin = s.root().join("origin");
    let run = s.pinax_env(&[("PINAX_GIT", "/nonexistent/git")], &["clone", path(&origin), path(&dest)]).code(1);
    assert_eq!(run.said(), ["pinax: git clone failed: /nonexistent/git: not found"]);
    let run = s.pinax_env(&[("PINAX_GPG", "/nonexistent/gpg")], &["encrypt", "--unlock"]).code(1);
    let why = format!("{fpr}.gpg: /nonexistent/gpg: not found");
    assert_eq!(
        run.said(),
        [format!(
            "pinax: gpg could not decrypt the store key with any key here ({why}) — is your GPG key available?"
        )]
    );
}
