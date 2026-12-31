use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::store::{SOURCE, SYNCED, VERSION};
use pinax_spec::typed::{AGAIN, APART, ASKED, LOCKED_KEY, OFFERED, OWN, PASSWORD, TAKEN};
use pinax_spec::{GITATTRIBUTES, GITCRYPT_ATTRIBUTES, GITIGNORE, RECIPIENTS, Sandbox, git_crypt, not_here, on_path};
use serde_json::{Value, json};

const NOT_EMPTY: &str = "exists and is not empty — init only creates a new store";
const NO_KEY: &str = "pinax: no GPG key: pass --gpg-key, --password to open the store with a password, or --no-gpg for a symmetric key you export yourself (git-crypt export-key)\n";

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
    let key = format!(
        "The key is in this store alone: without a copy of it, nobody can open the store on another computer. \
         Write it to a file:\n  git -C {quoted} crypt export-key ~/pinax.key\n\
         Put that file where you keep your secrets, off this computer, then delete it here.\n"
    );
    made_as(dest, quoted, prefix) + &key
}

fn made_as(dest: &Path, quoted: &str, prefix: &str) -> String {
    format!(
        "initialised {d} (branch main, v24, encrypted, hooks installed); nothing is committed yet. First commit:\n  \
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
    assert_eq!(read(".pinax-version"), "24\n");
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
    assert_eq!(
        s.pinax_env(&here, &["encrypt", "--status"]).ok().stdout,
        "state: unlocked\nopens with: a key file alone\n"
    );
    assert_eq!(s.pinax_env(&here, &["hooks", "--check"]).ok().stdout, "hooks: installed\n");
}

#[test]
fn ac227b_a_new_store_is_as_one_this_pinax_synced() {
    let s = Sandbox::new();
    s.committed_store();
    let kept = s.read(SYNCED);
    let source = SOURCE.map(|date| format!("source = {date}\n")).unwrap_or_default();
    assert!(kept.starts_with(&format!("version = \"{VERSION}\"\n{source}")), "{kept}");
    assert!(s.pinax(&["sync"]).ok().stdout.starts_with("mechanical phase: nothing to do\n"));
    assert_eq!(s.read(SYNCED), kept);
}

#[test]
fn init_with_no_directory_makes_the_store_pinax_names() {
    let s = Sandbox::new();
    let run = s.initialised_store().ok();
    assert_eq!(run.stdout, initialised(&s.store(), ""));
    assert_eq!(s.pinax(&["version"]).ok().stdout, "cli v24, store v24\n");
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
fn ac222a_the_line_init_prints_writes_the_key_that_opens_the_store_and_nobody_else_can_read_the_file() {
    let s = Sandbox::new();
    let dest = s.root().join("my store");
    let run = s.pinax(&["init", path(&dest), "--no-gpg"]).ok();
    let said = run.stdout.lines().find(|line| line.contains("export-key")).expect("the command that writes the key");
    s.runner("bash").run(&["-c", said]).ok();
    let file = s.home().join("pinax.key");
    let is_the_key = fs::read(&file).expect("the file") == fs::read(s.installed_key(&dest)).expect("the store's key");
    assert!(is_the_key, "the file holds the store's key");
    assert_eq!(fs::metadata(&file).expect("the file").permissions().mode() & 0o777, 0o600);
}

#[test]
fn ac222a_init_names_the_key_that_opens_the_store_whichever_git_signs_with() {
    let s = Sandbox::new();
    let (signing, given) = (s.gpg_key("signing"), s.gpg_key("given"));
    global(&s, "user.signingkey", &signing);
    for (dest, args, key) in [("one", &["--gpg-key", given.as_str()][..], &given), ("two", &[], &signing)] {
        let dest = s.root().join(dest);
        let run = s.pinax(&[&["init", path(&dest)], args].concat()).ok();
        let first = made_as(&dest, path(&dest), &format!("PINAX_DIR={} ", dest.display()));
        let opens = format!("The GPG key {key} opens this store: if you lose that key, you lose the store.\n");
        assert_eq!(run.stdout, first + &opens, "{args:?}");
    }
    assert_eq!(s.initialised_store().ok().stdout, initialised(&s.store(), ""), "no GPG key opens this one");
}

#[test]
fn ac222b_git_s_signing_key_is_a_gpg_key_only_when_git_signs_with_openpgp() {
    let s = Sandbox::new();
    let fpr = s.gpg_key("main");
    for key in ["~/.ssh/id_ed25519.pub", &fpr] {
        global(&s, "user.signingkey", key);
        for format in ["ssh", "x509"] {
            global(&s, "gpg.format", format);
            let run = s.initialised_store_with(&[]).code(1);
            assert_eq!((run.stdout.as_str(), run.said()), ("", vec![NO_KEY.trim_end()]), "{format}, {key}");
            assert!(!s.store().exists(), "{format}, {key}");
        }
    }
    for (dest, option) in [("given", &["--gpg-key", fpr.as_str()][..]), ("none", &["--no-gpg"])] {
        s.pinax(&[&["init", path(&s.root().join(dest))], option].concat()).ok();
    }
    global(&s, "gpg.format", "openpgp");
    s.initialised_store_with(&[]).ok();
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
        [format!("pinax: gpg could not decrypt the store key with any key here ({why}) — is your GPG key available?")]
    );
}

const LAST_LINES: &str = "The password opens this store on any computer.\nNobody can set it again for who forgets it: \
                          keep it in a password manager, or on paper.\n";

fn first_commit(s: &Sandbox) {
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.warm("off");
    let files = s.git(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).ok().stdout;
    s.pinax_with_input(&["commit", "--paths-from-stdin"], &files).ok();
}

fn opens_elsewhere(s: &Sandbox, password: &str) {
    let there = s.root().join("there");
    s.pinax(&["clone", path(&s.store()), path(&there)]).ok();
    s.typing_in(&there, &["encrypt", "--unlock"], &[(ASKED, password)]).ok();
    assert!(fs::read_to_string(there.join("AGENTS.md")).expect("the manual").contains("pinax"));
}

#[test]
fn ac262a_six_words_chosen_at_random_open_the_store_on_another_computer() {
    let s = Sandbox::new();
    let made = s.typing(&["init", "--password"], &TAKEN).ok();
    assert_eq!(made.run.stdout, made_as(&s.store(), path(&s.store()), "") + LAST_LINES);
    let words = made.six_words();
    assert_eq!(words.split(' ').count(), 6, "{words}");
    let locked = s.read(LOCKED_KEY);
    assert!(locked.starts_with("-----BEGIN AGE ENCRYPTED FILE-----\n"), "as other programs read it: {locked}");
    assert!(!s.store().join(RECIPIENTS).exists(), "no GPG key");
    first_commit(&s);
    let files = s.git(&["ls-tree", "-r", "--name-only", "HEAD"]).ok().stdout;
    assert!(files.lines().any(|file| file == LOCKED_KEY), "in the first commit: {files}");
    opens_elsewhere(&s, &words);

    fs::remove_dir_all(s.store()).expect("taken away");
    let anew = s.typing(&["init", "--password"], &TAKEN).ok().six_words();
    assert_ne!(anew, words, "chosen anew in the same place at the same time");
    let list = pinax_spec::checkout().join("crates/pinax-age/data/eff-long.txt");
    let list = fs::read_to_string(list).expect("the long list of the EFF");
    let listed: BTreeSet<&str> = list.lines().collect();
    assert_eq!(listed.len(), 7776);
    assert!(format!("{words} {anew}").split(' ').all(|word| listed.contains(word)), "{words}, {anew}");
}

#[test]
fn ac262a_a_store_with_a_password_has_no_gpg_key_though_git_signs_with_one() {
    let s = Sandbox::new();
    let fpr = s.gpg_key("main");
    global(&s, "user.signingkey", &fpr);
    let made = s.typing(&["init", "--password"], &OWN).ok().run;
    assert!(!made.stderr.contains("encrypting to"), "{}", made.stderr);
    assert!(!s.store().join(RECIPIENTS).exists());
    let status = s.pinax(&["encrypt", "--status"]).ok().stdout;
    assert_eq!(status, "state: unlocked\nopens with: a password\n");
}

#[test]
fn ac262a_where_no_store_can_be_made_no_password_is_asked_for() {
    let s = Sandbox::new();
    let taken = s.root().join("taken");
    fs::create_dir(&taken).expect("a directory");
    fs::write(taken.join("notes.md"), "mine\n").expect("a file");
    let run = s.typing(&["init", path(&taken), "--password"], &[]).code(1);
    assert!(run.shown.is_empty() && run.run.stderr.contains(NOT_EMPTY), "{}{}", run.shown, run.run.stderr);
    let s = s.with_env("PINAX_GITCRYPT", "/nonexistent/git-crypt");
    let run = s.typing(&["init", "--password"], &[]).code(1);
    assert!(run.shown.is_empty() && run.run.stderr.contains("git-crypt not found"), "{}{}", run.shown, run.run.stderr);
    assert!(!s.store().exists());
}

#[test]
fn ac262a_a_password_of_the_person_s_own_is_typed_twice_alike_and_never_shown() {
    let s = Sandbox::new();
    let typed =
        [(OFFERED, PASSWORD), (AGAIN, "nine herons stole the plum jar"), (OFFERED, PASSWORD), (AGAIN, PASSWORD)];
    let made = s.typing(&["init", "--password"], &typed).ok();
    assert_eq!(made.run.stderr.matches(APART).count(), 1, "{}", made.run.stderr);
    assert!(made.run.stdout.ends_with(LAST_LINES), "{}", made.run.stdout);
    first_commit(&s);
    opens_elsewhere(&s, PASSWORD);

    let never = s.root().join("never");
    let apart = [(OFFERED, PASSWORD), (AGAIN, "ten herons")];
    let run = s.typing(&["init", path(&never), "--password"], &[apart, apart, apart].concat()).code(1).run;
    assert_eq!((run.stdout.as_str(), never.exists()), ("", false), "nothing is made: {}", run.stderr);
}

#[test]
fn ac262a_a_password_with_a_gpg_key_or_with_no_gpg_is_a_usage_error() {
    let s = Sandbox::new();
    for other in [&["--gpg-key", "K"][..], &["--no-gpg"]] {
        let run = s.pinax(&[&["init", "--password"], other].concat()).code(2);
        assert!(run.stderr.contains("cannot be used with"), "{}", run.stderr);
        assert!(!s.store().exists());
    }
}

#[test]
fn ac262e_init_takes_a_password_at_a_terminal_alone_and_makes_nothing_without_one() {
    let s = Sandbox::new();
    let refused = "pinax: a password is typed by a person, at a terminal, and there is none here: run `pinax init \
                   --password` in one";
    let typed = format!("{PASSWORD}\n{PASSWORD}\n");
    for run in [
        s.pinax(&["init", "--password"]),
        s.pinax_with_input(&["init", "--password"], &typed),
        s.pinax_with_env(&["init", "--password"], "PINAX_PASSWORD", PASSWORD),
    ] {
        let run = run.code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![refused]));
        assert!(!s.store().exists());
    }
    s.pinax(&["init", &format!("--password={PASSWORD}")]).code(2);
    let made = s.typing(&["init", "--password"], &TAKEN).ok();
    let (words, run) = (made.six_words(), made.run);
    assert!(!run.stdout.contains(&words) && !run.stderr.contains(&words), "the terminal alone has them: {run:?}");
}

#[test]
fn ac262f_a_password_that_is_easy_to_guess_is_told_so_once_and_taken() {
    let risk = "who gets a copy of the store can try passwords for as long as they like";
    let s = Sandbox::new();
    let easy = ["sunshine1", "passwordpassword", "aaaaaaaaaaaaaaaaaaaa", "qwertyuiop1234567890"];
    for password in easy {
        let _ = fs::remove_dir_all(s.store());
        let made = s.typing(&["init", "--password"], &[(OFFERED, password), (AGAIN, password)]).ok().run;
        let told: Vec<&str> = made.stderr.lines().filter(|line| line.contains(risk)).collect();
        assert!(told.len() == 1 && told[0].contains("easy to guess"), "{password}: {}", made.stderr);
    }
    let given = s.typing(&["encrypt", "--password"], &[(OFFERED, easy[0]), (AGAIN, easy[0])]).ok().run;
    assert_eq!(given.stderr.matches(risk).count(), 1, "{}", given.stderr);
    first_commit(&s);
    opens_elsewhere(&s, easy[0]);
    let strong = s.root().join("strong");
    for typed in [&OWN[..], &TAKEN, &[(OFFERED, "vK9#tq!Lw2zR"), (AGAIN, "vK9#tq!Lw2zR")]] {
        let made = s.typing(&["init", path(&strong), "--password"], typed).ok().run;
        assert!(!made.stderr.contains("easy to guess"), "{}", made.stderr);
        fs::remove_dir_all(&strong).expect("taken away");
    }
}

fn asked_for(place: &Path, opens: &Value) -> Value {
    json!({"place": place, "who": null, "opens": opens})
}

#[test]
fn ac238b_ac238e_ac238h_the_words_go_to_who_asked_for_them_alone_and_no_key_is_copied_but_of_the_store_just_made() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let mut asks = web.asked_by(&s);
    let all = ["/api/start/words", "/api/start/weigh", "/api/start/place", "/api/start/make", "/api/start/copy"];
    for at in all {
        assert_eq!(asks.answer_sent_with(("authorization", "Bearer no"), at, "{}").status, 403, "{at}");
        assert_eq!(asks.answer("GET", at, "").status, 405, "{at}");
    }
    let words = asks.post(all[0], &Value::Null)["words"].clone();
    let words = words.as_str().expect("the words");
    assert_eq!(words.split(' ').count(), 6, "{words}");
    assert_ne!(asks.post(all[0], &Value::Null)["words"], words, "others each time");
    for other in ["/api/start", "/api/day", "/api/side"] {
        assert!(!asks.answer("GET", other, "").body.contains(words), "{other}");
    }
    let copy = json!({"to": s.home().join("pinax.key"), "replaces": false}).to_string();
    assert_eq!(asks.answer("POST", all[4], &copy).status, 404, "there is no key yet");

    let another = asks.post(all[2], &json!({"place": s.root().join("another")}));
    let why = another["refused"].as_str().unwrap_or_else(|| panic!("PINAX_DIR goes before the settings: {another}"));
    assert!(why.contains("PINAX_DIR") && why.contains(path(&s.store())), "{why}");

    let made = asks.post(all[3], &asked_for(&s.store(), &json!({"password": words})));
    assert!(made["made"].is_object(), "{made}");
    assert!(!made.to_string().contains(words), "{made}");
    for at in all {
        assert_eq!(asks.answer("POST", at, &copy).status, 404, "{at}: the store is there, and no file opens it");
    }
    assert!(!s.home().join("pinax.key").exists(), "its key is copied nowhere");
    assert!(!asks.answer("GET", "/api/day", "").body.contains(words));
}

#[test]
fn ac238a_ac238b_what_cannot_be_made_to_its_end_leaves_nothing_behind() {
    let s = Sandbox::new();
    let web = s.serve(&[]);
    let mut asks = web.asked_by(&s);
    let made = asks.post("/api/start/make", &asked_for(&s.store(), &json!("file")));
    let why = made["refused"].as_str().unwrap_or_else(|| panic!("a commit by a fixed clock is refused: {made}"));
    assert!(why.contains("test clock set"), "{why}");
    assert!(!s.store().exists(), "and what was made for it is gone");

    fs::create_dir(s.store()).expect("a folder");
    fs::write(s.store().join("lisbon.jpg"), "a tram").expect("a photo");
    let made = asks.answer("POST", "/api/start/make", &asked_for(&s.store(), &json!("file")).to_string());
    assert_eq!(made.status, 404, "{}", made.body);
    assert_eq!(listing(&s.store()), ["lisbon.jpg"], "what is there is left as it is");
}

#[test]
fn ac238a_ac238b_with_no_settings_yet_another_place_is_written_there_and_the_usual_one_is_not() {
    for (place, noted) in [("~/pinax", None), ("~/brain", Some("store = \"~/brain\"\n"))] {
        let s = Sandbox::new().without("PINAX_DIR").without("PINAX_NOW");
        assert!(!s.local_toml().exists(), "there are no settings");
        let web = s.serve(&[]);
        let mut asks = web.asked_by(&s);
        let asked = asks.post("/api/start/place", &json!({"place": place}));
        assert!(asked["refused"].is_null(), "{asked}");
        assert!(!s.local_toml().exists(), "nothing is written before the store is made");
        let made = asks.post("/api/start/make", &asked_for(Path::new(place), &json!({"password": PASSWORD})));
        assert!(made["made"].is_object(), "{made}");
        assert_eq!(fs::read_to_string(s.local_toml()).ok().as_deref(), noted, "{place}");
        s.pinax(&["hooks", "--check"]).ok();
        assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.starts_with("state: unlocked\n"));
    }
}

#[test]
fn ac238b_ac238f_the_place_is_the_usual_one_and_each_system_s_own_line_installs_what_is_missing() {
    let s = Sandbox::new().without("PINAX_DIR").without("PINAX_NOW");
    let programs = PathBuf::from(s.path_without("git-crypt"));
    let begins = |s: &Sandbox| s.serve_with(&[("PATH", path(&programs))]).asked_by(s).get("/api/start");
    let first = begins(&s);
    assert_eq!(first["place"], "~/pinax");
    assert_eq!(first["is_named"], true, "git has a name and an address");
    if cfg!(target_os = "macos") {
        assert_eq!(first["install"]["line"], "brew install git-crypt");
    } else {
        assert_eq!(first["install"], Value::Null, "no line is made up for a system Pinax does not know: {first}");
        for (program, line) in [
            ("apt", "sudo apt install git-crypt"),
            ("dnf", "sudo dnf install git-crypt"),
            ("pacman", "sudo pacman -S git-crypt"),
            ("zypper", "sudo zypper install git-crypt"),
            ("apk", "sudo apk add git-crypt"),
        ] {
            let at = programs.join(program);
            std::os::unix::fs::symlink(on_path("true"), &at).expect("a system's own");
            assert_eq!(begins(&s)["install"]["line"], line);
            fs::remove_file(&at).expect("taken away");
        }
    }
    let here = |program: &Value| (program["name"].clone(), program["is_here"].clone());
    let programs: Vec<_> = first["programs"].as_array().into_iter().flatten().map(here).collect();
    assert_eq!(programs, [(json!("git"), json!(true)), (json!("git-crypt"), json!(false))]);
}
