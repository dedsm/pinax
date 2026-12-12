//! The store a run reaches (E38): `--store PATH` (before the verb) > `PINAX_DIR` > `~/pinax`, and the real-store
//! guard (brain.py's `brain_dir`, `_apply_store_flag` and `_real_store_guard`; test_fast_store_flag).
//!
//! `--store` sets the store for one run as `PINAX_DIR` does; given with a `PINAX_DIR` that names another store, it
//! wins, with `warning: --store PATH wins over PINAX_DIR=VALUE` on stderr (PATH made absolute, `~` expanded). An
//! empty `--store` is refused with `--store needs a path`. Flags are exact: no abbreviation (decision d-001).
//!
//! The guard: while the fixed clock is in force (PINAX_NOW), a run whose store is the default path is refused
//! (RealStoreGuard, exit 1) before it reads or writes anything, so no test reaches the person's store. Without the
//! fixed clock the default store is the store, and with `--store` or `PINAX_DIR` naming another the guard has
//! nothing to refuse.
//!
//! `pinax today` is the one command so far: it reads no store, so these tests watch what reaches stderr and the exit
//! code, and that nothing is made at either path.

use pinax_spec::{Run, Sandbox};

/// The guard refused `today` on the default store of `s`, and made nothing there.
#[track_caller]
fn refused_on_the_default_store(s: &Sandbox, run: Run) {
    let run = run.code(1);
    assert_eq!(run.stdout, "", "a refused run printed a date");
    let said = format!("pinax: refusing `today` on the default store {}", s.default_store().display());
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
    assert!(run.stderr.contains("--store"), "the refusal names --store as the remedy:\n{}", run.stderr);
    assert!(!s.default_store().exists(), "the refused run made the default store");
}

/// No line on stderr is a warning.
#[track_caller]
fn no_warning(run: &Run) {
    assert!(!run.stderr.contains("warning"), "expected no warning on stderr:\n{}", run.stderr);
}

#[test]
fn the_guard_refuses_the_default_store_under_the_fixed_clock() {
    let s = Sandbox::new().without("PINAX_DIR");
    let run = s.pinax(&["today"]);
    refused_on_the_default_store(&s, run);
}

#[test]
fn an_empty_pinax_dir_is_the_default_store_and_refused() {
    // brain's `os.environ.get("BRAIN_DIR") or default_store()`: an empty value names no store.
    let s = Sandbox::new().with_env("PINAX_DIR", "");
    let run = s.pinax(&["today"]);
    refused_on_the_default_store(&s, run);
}

#[test]
fn naming_the_default_path_is_still_the_default_store() {
    // The guard is about the path, not about how it was named.
    let s = Sandbox::new();
    let default = s.default_store().display().to_string();
    let s = s.with_env("PINAX_DIR", &default);
    let run = s.pinax(&["today"]);
    refused_on_the_default_store(&s, run);

    // `--store` naming this run's own default store, with no PINAX_DIR.
    let s = Sandbox::new().without("PINAX_DIR");
    let default = s.default_store().display().to_string();
    let run = s.pinax(&["--store", &default, "today"]);
    refused_on_the_default_store(&s, run);
}

#[test]
fn without_the_fixed_clock_the_default_store_is_not_refused() {
    let s = Sandbox::new().without("PINAX_DIR").without("PINAX_NOW");
    let run = s.pinax(&["today"]).ok();
    assert_eq!(run.stdout.len(), "YYYY-MM-DD\n".len(), "stdout: {:?}", run.stdout);
    assert!(!run.stderr.contains("refusing"), "stderr:\n{}", run.stderr);
    assert!(!s.default_store().exists(), "today made the default store");
}

#[test]
fn pinax_dir_naming_another_store_passes_the_guard() {
    let s = Sandbox::new();
    let run = s.pinax(&["today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    assert!(!run.stderr.contains("refusing"), "stderr:\n{}", run.stderr);
    no_warning(&run);
}

#[test]
fn the_store_flag_counts_for_the_guard_as_pinax_dir_does() {
    let s = Sandbox::new().without("PINAX_DIR");
    let store = s.store().display().to_string();
    let run = s.pinax(&["--store", &store, "today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    assert!(!run.stderr.contains("refusing"), "stderr:\n{}", run.stderr);
    no_warning(&run);
    assert!(!s.default_store().exists(), "the run made the default store");
    assert!(!s.store().exists(), "today made the store --store names");
}

#[test]
fn the_store_flag_takes_an_equals_sign() {
    let s = Sandbox::new().without("PINAX_DIR");
    let run = s.pinax(&[&format!("--store={}", s.store().display()), "today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
}

#[test]
fn the_store_flag_wins_over_pinax_dir_with_a_warning() {
    let s = Sandbox::new();
    let other = s.root().join("other").display().to_string();
    let store = s.store().display().to_string();
    let s = s.with_env("PINAX_DIR", &other);
    let run = s.pinax(&["--store", &store, "today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    let said = format!("warning: --store {store} wins over PINAX_DIR={other}");
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
    assert_eq!(run.stderr.matches("warning").count(), 1, "stderr:\n{}", run.stderr);
}

#[test]
fn the_store_flag_wins_over_a_pinax_dir_at_the_default_path() {
    // PINAX_DIR names the default store, but --store chooses another: the guard has nothing to refuse.
    let s = Sandbox::new();
    let default = s.default_store().display().to_string();
    let store = s.store().display().to_string();
    let s = s.with_env("PINAX_DIR", &default);
    let run = s.pinax(&["--store", &store, "today"]).ok();
    assert_eq!(run.stdout, "2026-01-15\n");
    let said = format!("warning: --store {store} wins over PINAX_DIR={default}");
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
    assert!(!run.stderr.contains("refusing"), "stderr:\n{}", run.stderr);
}

#[test]
fn no_warning_when_both_name_the_same_store() {
    let s = Sandbox::new();
    let store = s.store().display().to_string();
    let run = s.pinax(&["--store", &store, "today"]).ok();
    no_warning(&run);

    // The same store, spelt with a trailing slash.
    let s = Sandbox::new();
    let store = s.store().display().to_string();
    let s = s.with_env("PINAX_DIR", &format!("{store}/"));
    let run = s.pinax(&["--store", &store, "today"]).ok();
    no_warning(&run);
}

#[test]
fn a_relative_store_flag_is_made_absolute() {
    let s = Sandbox::new();
    let other = s.root().join("other").display().to_string();
    let s = s.with_env("PINAX_DIR", &other);
    let run = s.pinax(&["--store", "relative-store", "today"]).ok();
    let tail = format!("/relative-store wins over PINAX_DIR={other}");
    let line = run.stderr.lines().find(|l| l.starts_with("warning: --store ")).unwrap_or_else(|| {
        panic!("expected a warning on stderr:\n{}", run.stderr);
    });
    assert!(line.starts_with("warning: --store /"), "the path is not absolute: {line}");
    assert!(line.ends_with(&tail), "expected the line to end {tail:?}: {line}");
}

#[test]
fn a_store_flag_under_home_expands_the_tilde() {
    let s = Sandbox::new();
    let other = s.root().join("other").display().to_string();
    let s = s.with_env("PINAX_DIR", &other);
    let run = s.pinax(&["--store", "~/elsewhere", "today"]).ok();
    let said = format!("warning: --store {} wins over PINAX_DIR={other}", s.home().join("elsewhere").display());
    assert!(run.stderr.contains(&said), "expected {said:?} on stderr:\n{}", run.stderr);
}

#[test]
fn an_empty_store_flag_is_refused() {
    for args in [&["--store", "", "today"][..], &["--store=", "today"], &["--store", "  ", "today"]] {
        let run = Sandbox::new().pinax(args).code(1);
        assert_eq!(run.stdout, "", "pinax {args:?}");
        assert!(run.stderr.contains("pinax: --store needs a path"), "pinax {args:?}, stderr:\n{}", run.stderr);
    }
}

#[test]
fn a_store_flag_without_its_value_is_a_usage_error() {
    let run = Sandbox::new().pinax(&["today", "--store"]).code(2);
    assert_eq!(run.stdout, "");
    let run = Sandbox::new().pinax(&["--store"]).code(2);
    assert_eq!(run.stdout, "");
}

#[test]
fn flags_are_exact_never_abbreviated() {
    let s = Sandbox::new();
    let store = s.store().display().to_string();
    for flag in ["--stor", "--sto", "--st"] {
        let run = s.pinax(&[flag, &store, "today"]).code(2);
        assert_eq!(run.stdout, "", "pinax {flag} PATH today");
    }
}

#[test]
fn a_symlink_to_the_default_store_is_the_default_store() {
    // brain's `_store_key` resolves symlinks before it compares, so a link to ~/pinax is ~/pinax and the guard
    // refuses it, under PINAX_DIR as under --store.
    let s = Sandbox::new().without("PINAX_DIR");
    std::fs::create_dir_all(s.default_store()).expect("make the default store");
    let link = s.root().join("link-to-the-default-store");
    std::os::unix::fs::symlink(s.default_store(), &link).expect("link to the default store");
    let link = link.display().to_string();
    let flagged = s.pinax(&["--store", &link, "today"]);
    let s = s.with_env("PINAX_DIR", &link);
    for run in [flagged, s.pinax(&["today"])] {
        let run = run.code(1);
        assert_eq!(run.stdout, "", "a refused run printed a date");
        assert!(run.stderr.contains("pinax: refusing `today` on the default store"), "stderr:\n{}", run.stderr);
    }
}
