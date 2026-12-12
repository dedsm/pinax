//! The harness itself: the binary under test runs, in a sandbox that holds nothing of the caller's.

use pinax_spec::Sandbox;

#[test]
fn the_binary_reports_its_version() {
    let run = Sandbox::new().pinax(&["--version"]).ok();
    assert!(run.stdout.starts_with("pinax "), "{}", run.stdout);
}

#[test]
fn the_sandbox_hides_the_callers_home() {
    let s = Sandbox::new();
    assert!(s.home().starts_with(s.root()));
    assert!(!s.store().exists());
}
