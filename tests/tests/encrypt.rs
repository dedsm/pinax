//! `pinax encrypt --lock` and `pinax encrypt --repoint`, and the modes `encrypt` takes one of: a lock leaves the
//! working tree ciphertext and the key gone, never in a store that keeps decrypted diffs git-crypt's lock would leave
//! behind; a re-point names git-crypt in the filter by its absolute path again, and requires it (brain.py's
//! `_encrypt_lock`, `_encrypt_repoint` and `cmd_encrypt`; brain's test_slow_encryption Lock and UnlockedClone cases
//! and test_fast_encryption's EncryptModes).

use std::path::{Path, PathBuf};

use pinax_spec::{CRYPT_HEADER, PAGE, Sandbox, git_crypt};

const LOCKED: &str = "locked: the working tree is ciphertext and the key is gone from this checkout\n";

const CACHES_DIFFS: &str = "pinax: diff.git-crypt.cachetextconv is true: git keeps decrypted diffs under \
                            refs/notes/textconv/git-crypt, which `git-crypt lock` leaves behind — unset it (git config \
                            --unset diff.git-crypt.cachetextconv) and delete that ref (git update-ref -d \
                            refs/notes/textconv/git-crypt) first";

/// The keys the filter is configured by, each with the verb git-crypt runs for it.
const FILTER: [(&str, &str); 3] =
    [("filter.git-crypt.clean", "clean"), ("filter.git-crypt.smudge", "smudge"), ("diff.git-crypt.textconv", "diff")];

fn is_ciphertext(s: &Sandbox, rel: &str) -> bool {
    std::fs::read(s.store().join(rel)).expect("a file read").starts_with(CRYPT_HEADER)
}

/// The value of `key` in the store's repository, `None` when it is unset.
fn config(s: &Sandbox, key: &str) -> Option<String> {
    let run = s.git(&["config", "--get", key]);
    (run.code == 0).then(|| run.stdout.trim_end().to_owned())
}

/// The store's crypt state: its name, detail and remedy.
fn state(s: &Sandbox) -> (String, String, Option<String>) {
    let json = s.pinax(&["encrypt", "--status", "--json"]).ok().json();
    let text = |k: &str| json[k].as_str().map(str::to_owned);
    (text("state").unwrap_or_default(), text("detail").unwrap_or_default(), text("remedy"))
}

fn path(p: &Path) -> &str {
    p.to_str().expect("UTF-8")
}

// ------------------------------------------------------------------ --lock

#[test]
fn a_store_locks_and_unlocks_again_leaving_git_clean() {
    let s = Sandbox::new();
    s.crypt_store();
    s.install_hooks();
    let key = s.export_key_at(&s.store(), "store");
    for n in 1..=2 {
        let run = s.pinax(&["encrypt", "--lock"]).ok();
        assert_eq!(run.stdout, LOCKED, "lock {n}");
        assert_eq!(
            state(&s),
            (
                "locked".to_owned(),
                "no key on this checkout".to_owned(),
                Some("pinax encrypt --unlock (needs your GPG key)".to_owned())
            ),
            "lock {n}"
        );
        assert!(is_ciphertext(&s, PAGE), "lock {n}: the page is ciphertext");
        assert!(!s.installed_key(&s.store()).exists(), "lock {n}: the key is gone");
        s.pinax(&["encrypt", "--unlock", "--key-file", path(&key)]).ok();
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "unlock {n}");
        assert_eq!(s.read(PAGE), "# p\n", "unlock {n}");
    }
}

#[test]
fn a_store_that_keeps_decrypted_diffs_is_not_locked() {
    let s = Sandbox::new();
    s.crypt_store();
    for value in ["true", "yes"] {
        s.git(&["config", "diff.git-crypt.cachetextconv", value]).set_up();
        let run = s.pinax(&["encrypt", "--lock"]).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![CACHES_DIFFS]), "{value}");
        assert_eq!(s.read(PAGE), "# p\n", "{value}: the page stays plaintext");
        assert!(s.installed_key(&s.store()).exists(), "{value}: the key stays");
    }
    s.git(&["config", "diff.git-crypt.cachetextconv", "false"]).set_up();
    assert_eq!(s.pinax(&["encrypt", "--lock"]).ok().stdout, LOCKED);
}

#[test]
fn only_an_unlocked_store_locks() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is off"]);
    s.git_init();
    s.write(PAGE, "# p\n");
    s.commit_all("store: 1 file");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is plain"]);

    let s = Sandbox::new();
    s.locked_store();
    let before = s.tree();
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.said(), ["pinax: nothing to lock: the store is locked"]);
    assert_eq!(s.tree(), before);
}

#[test]
fn a_lock_git_crypt_refuses_says_why_and_leaves_the_store_unlocked() {
    let s = Sandbox::new();
    s.crypt_store();
    // git-crypt locks only a clean working tree: a change would be lost to the ciphertext checkout.
    s.write(PAGE, "# changed\n");
    let run = s.pinax(&["encrypt", "--lock"]).code(1);
    assert_eq!(run.stdout, "");
    let said = run.said();
    assert!(said.first().is_some_and(|l| l.starts_with("pinax: git-crypt lock failed: ")), "{said:?}");
    assert_eq!(s.read(PAGE), "# changed\n");
    assert_eq!(state(&s).0, "unlocked");
}

// ------------------------------------------------------------------ --repoint

/// Points the store's filter at a git-crypt that is gone (a rebuilt machine's old path) and no longer requires it.
fn stale_filter(s: &Sandbox) {
    for (key, verb) in FILTER {
        s.git(&["config", key, &format!("/nonexistent/old/git-crypt {verb}")]).set_up();
    }
    s.git(&["config", "--unset", "filter.git-crypt.required"]).set_up();
}

#[test]
fn repoint_names_git_crypt_by_its_absolute_path_and_requires_it() {
    let s = Sandbox::new();
    s.crypt_store();
    stale_filter(&s);
    let (name, detail, remedy) = state(&s);
    assert_eq!(name, "locked");
    assert!(detail.starts_with("the git-crypt filter cannot run"), "{detail}");
    assert_eq!(remedy.as_deref(), Some("pinax hooks --install first, then pinax encrypt --repoint"));
    let gc = git_crypt();
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!(run.stdout, format!("git-crypt filter → {}\n", gc.display()));
    for (key, verb) in FILTER {
        assert_eq!(config(&s, key), Some(format!("{} {verb}", gc.display())), "{key}");
    }
    assert_eq!(config(&s, "filter.git-crypt.required").as_deref(), Some("true"));
    assert_eq!(state(&s).0, "unlocked");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn repoint_names_the_git_crypt_pinax_gitcrypt_names() {
    let s = Sandbox::new();
    s.crypt_store();
    stale_filter(&s);
    let bin = s.root().join("bin");
    std::fs::create_dir_all(&bin).expect("setting up the test: a directory");
    let named: PathBuf = bin.join("git-crypt");
    std::os::unix::fs::symlink(git_crypt(), &named).expect("setting up the test: a link to git-crypt");
    let run = s.pinax_env(&[("PINAX_GITCRYPT", path(&named))], &["encrypt", "--repoint"]).ok();
    assert_eq!(run.stdout, format!("git-crypt filter → {}\n", named.display()));
    assert_eq!(config(&s, "filter.git-crypt.clean"), Some(format!("{} clean", named.display())));
}

#[test]
fn repoint_does_nothing_where_there_is_no_key_to_decrypt_with() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.store()).expect("setting up the test: a directory");
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "not a repository");

    let s = Sandbox::new();
    s.locked_clone();
    let run = s.pinax(&["encrypt", "--repoint"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "a checkout without the key");
    assert_eq!(config(&s, "filter.git-crypt.clean"), None);
    assert_eq!(config(&s, "filter.git-crypt.required"), None);
}

#[test]
fn repoint_without_a_git_crypt_says_where_it_looked() {
    let s = Sandbox::new();
    s.crypt_store();
    let nowhere = s.root().join("nowhere").join("git-crypt");
    let before = config(&s, "filter.git-crypt.clean");
    let run = s.pinax_env(&[("PINAX_GITCRYPT", path(&nowhere))], &["encrypt", "--repoint"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.said(),
        [format!(
            "pinax: git-crypt not found ({}) — set PINAX_GITCRYPT to a git-crypt that runs, or unset it for the \
             git-crypt on PATH",
            nowhere.display()
        )]
    );
    assert_eq!(config(&s, "filter.git-crypt.clean"), before);
}

// ------------------------------------------------------------------ the modes

#[test]
fn encrypt_takes_one_mode_and_each_modifier_goes_with_its_own() {
    let s = Sandbox::new();
    s.crypt_store();
    for args in [
        &["encrypt", "--status", "--lock"][..],
        &["encrypt", "--unlock", "--repoint"],
        &["encrypt", "--lock", "--verify-key"],
        &["encrypt", "--repoint", "--verify-key"],
        &["encrypt", "--status", "--verify-key"],
    ] {
        s.pinax(args).code(2);
    }
    let run = s.pinax(&["encrypt", "--lock", "--key-file", "k"]).code(1);
    assert_eq!(run.said(), ["pinax: --key-file goes with --unlock"]);
    for mode in ["--lock", "--repoint", "--verify-key"] {
        let run = s.pinax(&["encrypt", mode, "--json"]).code(1);
        assert_eq!(run.said(), ["pinax: --json goes with --status or --deep"], "{mode}");
    }
    assert_eq!(state(&s).0, "unlocked", "no refused mode ran");
}
