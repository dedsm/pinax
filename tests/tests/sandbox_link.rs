//! The sandbox reached through a link (EP16's AC101): every run names the store, its home and its GnuPG home under a
//! symbolic link, as macOS names every temporary directory through `/var` → `/private/var`, so code that resolves
//! links names another path on Linux too. The real-store guard compares stores as they resolve (brain's
//! `_store_key`): a store named by the directory the link leads to is the store named through the link, the default
//! store among them, which the fixed clock still refuses.

use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::Sandbox;

/// The value of `key` in the environment a run of `s` sees, from `env`'s output.
fn seen(s: &Sandbox, key: &str) -> Option<PathBuf> {
    let run = s.tool_in(Path::new("env"), s.root(), &[]).ok();
    run.stdout.lines().find_map(|l| l.strip_prefix(&format!("{key}=")).map(PathBuf::from))
}

#[test]
fn every_run_names_the_sandbox_through_a_link_and_the_directory_it_names_elsewhere() {
    let s = Sandbox::new();
    let meta = fs::symlink_metadata(s.root()).expect("the sandbox's root");
    assert!(meta.file_type().is_symlink(), "{} is a link", s.root().display());
    assert_ne!(s.root(), s.real());
    let resolved = fs::canonicalize(s.root()).expect("the link resolves");
    assert_eq!(resolved, fs::canonicalize(s.real()).expect("the directory resolves"));
    // Both inside the temporary directory: a path resolved through the link stays in the sandbox. The real directory is
    // canonical (P53), so the link's parent is compared as it resolves (macOS names the temporary directory through
    // `/var` → `/private/var`).
    let parent = s.root().parent().expect("the link's parent");
    assert_eq!(Some(fs::canonicalize(parent).expect("the parent resolves").as_path()), s.real().parent());

    assert_eq!(seen(&s, "HOME"), Some(s.home()));
    assert_eq!(seen(&s, "GNUPGHOME"), Some(s.root().join("gnupg")));
    assert_eq!(seen(&s, "PINAX_DIR"), Some(s.store()));
    assert_eq!(seen(&s, "TMPDIR"), Some(s.real().to_path_buf()));
    assert!(s.home().starts_with(s.root()) && s.store().starts_with(s.root()));
    assert!(fs::canonicalize(s.home()).expect("the home resolves").starts_with(&resolved));
}

#[test]
fn the_default_store_named_by_the_directory_the_link_leads_to_is_refused() {
    let s = Sandbox::new();
    let resolved = s.real().join("home/pinax");
    assert_ne!(resolved, s.default_store());
    let s = s.with_env("PINAX_DIR", &resolved.display().to_string());
    let run = s.pinax(&["today"]).code(1);
    assert_eq!(run.stdout, "", "a refused run printed a date");
    assert!(run.stderr.contains("pinax: refusing `today` on the default store"), "stderr:\n{}", run.stderr);
    assert!(!s.default_store().exists(), "the refused run made the default store");

    // And the other way round: HOME by the directory, the store named through the link.
    let s = Sandbox::new();
    let home = s.real().join("home").display().to_string();
    let default = s.default_store().display().to_string();
    let s = s.with_env("HOME", &home).with_env("PINAX_DIR", &default);
    let run = s.pinax(&["today"]).code(1);
    assert!(run.stderr.contains("pinax: refusing `today` on the default store"), "stderr:\n{}", run.stderr);
}

#[test]
fn a_store_named_by_the_directory_the_link_leads_to_is_the_store_named_through_it() {
    let s = Sandbox::new();
    let resolved = s.real().join("store").display().to_string();
    let run = s.pinax(&["--store", &resolved, "today"]).ok();
    assert!(!run.stderr.contains("warning"), "one store, two names: no warning\nstderr:\n{}", run.stderr);
    assert!(!run.stderr.contains("refusing"), "stderr:\n{}", run.stderr);
}
