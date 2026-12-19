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

// A step of a test's world that fails says it failed in the setup (`SETUP`), which the build loop's red step never
// counts as red: a helper that builds the world, and a test's own step of setup ended with `Run::set_up`.
#[test]
#[should_panic(expected = "setting up the test: ")]
fn a_helper_that_builds_the_world_fails_in_the_setup() {
    let s = Sandbox::new();
    s.git_init();
    s.commit_all("nothing to commit");
}

#[test]
#[should_panic(expected = "setting up the test: ")]
fn a_step_of_the_setup_the_test_runs_itself_fails_in_the_setup() {
    let s = Sandbox::new();
    s.git_init();
    s.write("a.md", "a\n");
    s.commit_all("store: 1 file");
    s.git(&["mv", "a.md", "archive/a.md"]).set_up();
}
