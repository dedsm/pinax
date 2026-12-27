use pinax_spec::{Run, Sandbox, checkout};

const PINNED: &str = "actions/checkout@11d5960a326750d5838078e36cf38b85af677262";

fn workflow(uses: &str) -> String {
    format!(
        "on: push\njobs:\n  one:\n    if: false\n    runs-on: ubuntu-latest\n    steps:\n      - run: \"true\"\n      - uses: {uses}\n"
    )
}

fn reusable(uses: &str) -> String {
    format!("on: push\njobs:\n  one:\n    uses: {uses}\n")
}

fn action(uses: &str) -> String {
    format!("name: one\nruns:\n  using: composite\n  steps:\n    - uses: {uses}\n")
}

fn checked(files: &[(&str, String)]) -> Run {
    let s = Sandbox::new();
    s.write(
        ".github/pinact.yaml",
        &std::fs::read_to_string(checkout().join(".github/pinact.yaml")).expect("the linter's settings"),
    );
    s.write(".github/workflows/sound.yml", &workflow(&format!("{PINNED} # v4")));
    for (rel, text) in files {
        s.write(rel, text);
    }
    let root = s.store();
    s.tool_in(&checkout().join("scripts/check.d/actions"), &root, &[root.to_str().expect("a UTF-8 path")])
}

#[test]
fn ac203b_actions_named_by_a_full_commit_or_of_this_repository_pass() {
    checked(&[
        (".github/workflows/a-branch.yml", workflow(&format!("{PINNED} # master"))),
        (".github/workflows/generated.yml", workflow(PINNED)),
        (".github/workflows/ours.yml", workflow("./.github/actions/one")),
        (".github/workflows/ours-quoted.yml", workflow("\"./.github/actions/one\"")),
        (".github/workflows/ours-whole.yml", reusable("$/.github/workflows/sound.yml")),
        (".github/actions/one/action.yml", action(&format!("{PINNED} # v4"))),
    ])
    .ok();
}

#[test]
fn ac203b_an_action_named_otherwise_fails_with_its_file_and_line() {
    for (file, text, line) in [
        (".github/workflows/a.yml", workflow("actions/checkout@v4"), 8),
        (".github/workflows/a.yaml", workflow("actions/checkout@v4 # v4"), 8),
        (".github/workflows/a.yml", workflow("dtolnay/rust-toolchain@master"), 8),
        (".github/workflows/a.yml", workflow("actions/checkout@11d5960 # v4"), 8),
        (".github/workflows/a.yml", workflow("\"actions/checkout@v4\""), 8),
        (".github/workflows/a.yml", reusable("one/two/.github/workflows/three.yml@v1"), 4),
        (".github/actions/one/action.yml", action("actions/cache@v4"), 5),
    ] {
        let run = checked(&[(file, text)]);
        let said = format!("{}{}", run.stdout, run.stderr);
        assert_ne!(run.code, 0, "{file}: {said}");
        assert!(said.contains(&format!("{file}:{line}")), "names {file}:{line}: {said}");
        assert!(!said.contains("sound.yml"), "names no other: {said}");
    }
}
