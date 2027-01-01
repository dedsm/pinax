use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::site::{holding_back, proposals};
use pinax_spec::{Run, Sandbox, checkout};
use serde_json::{Value, json};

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
        &fs::read_to_string(checkout().join(".github/pinact.yaml")).expect("the linter's settings"),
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

fn asked_for() -> Vec<Value> {
    proposals()["updates"].as_array().expect("what updates are asked for").clone()
}

fn asked_of(ecosystem: &str) -> Value {
    let mut asked = asked_for().into_iter().filter(|update| update["package-ecosystem"] == ecosystem);
    let one = asked.next().unwrap_or_else(|| panic!("the updates of {ecosystem} are asked for"));
    assert!(asked.next().is_none(), "{ecosystem} is asked for once, so its updates come in one");
    one
}

fn words(of: &Value) -> BTreeSet<&str> {
    of.as_array().into_iter().flatten().map(|word| word.as_str().expect("a word")).collect()
}

fn files_under(folder: &str) -> Vec<PathBuf> {
    let files = walkdir::WalkDir::new(checkout().join(folder)).into_iter().map(|file| file.expect("a file"));
    files.filter(|file| file.file_type().is_file()).map(walkdir::DirEntry::into_path).collect()
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

const SAID_OF_EACH: [&str; 6] =
    ["commit-message", "cooldown", "directories", "groups", "package-ecosystem", "schedule"];

#[test]
fn ac278a_each_week_the_updates_of_the_four_are_asked_for_together_after_seven_days() {
    let ecosystems: BTreeSet<String> =
        asked_for().iter().map(|update| update["package-ecosystem"].as_str().expect("its name").to_owned()).collect();
    assert_eq!(ecosystems, ["cargo", "github-actions", "nix", "npm"].map(str::to_owned).into());
    for (ecosystem, folders, breaking_apart) in [
        ("nix", vec!["/"], false),
        ("cargo", vec!["/"], true),
        ("npm", vec!["/site", "/web"], true),
        ("github-actions", vec!["/", "/.github/actions/*"], false),
    ] {
        let asked = asked_of(ecosystem);
        let says: BTreeSet<&str> = asked.as_object().expect("its settings").keys().map(String::as_str).collect();
        let more: BTreeSet<&str> = says.difference(&SAID_OF_EACH.into()).copied().collect();
        assert!(more.is_subset(&["exclude-paths", "ignore"].into()), "{ecosystem}: nothing else narrows it: {more:?}");
        assert_eq!(asked["schedule"], json!({"interval": "weekly"}), "{ecosystem}");
        assert_eq!(asked["cooldown"], json!({"default-days": 7}), "{ecosystem}: seven days, with nothing let off");
        assert_eq!(words(&asked["directories"]), folders.into_iter().collect(), "{ecosystem}");
        let groups = asked["groups"].as_object().unwrap_or_else(|| panic!("{ecosystem}: a group"));
        let groups: Vec<&Value> = groups.values().collect();
        let all = json!({"patterns": ["*"]});
        let of = |sizes: Value| json!({"patterns": ["*"], "update-types": sizes});
        let (small, breaking) = (of(json!(["minor", "patch"])), of(json!(["major"])));
        let wanted = if breaking_apart { vec![&small, &breaking] } else { vec![&all] };
        assert_eq!(groups, wanted, "{ecosystem}: all in one, or what may break in another");
    }
}

#[test]
fn ac278a_no_input_of_the_flake_is_moved_to_a_newer_release_which_dependabot_takes_with_no_wait() {
    let ignored = asked_of("nix")["ignore"].clone();
    let every_release_and_no_commit = json!([{"dependency-name": "*", "versions": [">= 1"]}]);
    assert_eq!(ignored, every_release_and_no_commit, "it counts a release as 27.05 and a commit as 0.0.0");
}

const BANS: &str = "`tools/archcheck/src/clippy.rs`";

type With = (&'static str, &'static str);

const BREAKS_IN_ITS_SECOND_NUMBER: [&str; 5] = ["age", "axum", "getrandom", "rand", "rusqlite"];

const MOVES_WITH_SOMETHING_ELSE: [(&str, &[With]); 2] = [
    (
        "cargo",
        &[
            ("age", BANS),
            ("axum", BANS),
            ("getrandom", BANS),
            ("jiff", BANS),
            ("playwright-rs", "the flake's browser"),
            ("rand", BANS),
            ("rusqlite", BANS),
        ],
    ),
    (
        "npm",
        &[
            ("@primer/primitives", "`web/src/ui/colours.css`"),
            ("eslint", "`eslint-plugin-import`"),
            ("playwright-core", "the flake's browser"),
            ("typescript", "`typescript-eslint`"),
        ],
    ),
];

const WRITTEN_FROM_THE_RELEASE_S_SETTINGS: [With; 2] = [
    (".github/workflows/release-rehearsal.yml", "`dist-workspace.toml`"),
    (".github/workflows/release.yml", "`dist-workspace.toml`"),
];

fn written_from_the_release_s_settings() -> BTreeSet<String> {
    let folder = ".github/workflows";
    let files = files_under(folder).into_iter();
    let written = files.filter(|file| {
        let head: Vec<String> = text(file).lines().take(2).map(str::to_lowercase).collect();
        head.iter().any(|line| line.contains("autogenerated by dist") || line.contains("never edited"))
    });
    written.map(|file| format!("{folder}/{}", file.file_name().expect("its name").to_string_lossy())).collect()
}

#[test]
fn ac278f_what_moves_only_with_something_else_is_in_none_of_them_and_the_decision_record_says_with_what() {
    let record = fs::read_dir(checkout().join("docs/design/decisions")).expect("the decision records");
    let record = record.map(|file| file.expect("a record").path());
    let record = record.filter(|file| file.to_string_lossy().contains("proposed-each-week")).map(|file| text(&file));
    let record: String = record.collect();
    let is_listed = |(name, with): &With| {
        let row = record.lines().find(|line| line.starts_with(&format!("| `{name}` |")));
        let row = row.unwrap_or_else(|| panic!("the decision record has a row for {name}"));
        assert!(row.split('|').nth(2).is_some_and(|cell| cell.contains(with)), "{name} moves with {with}: {row}");
    };
    for (ecosystem, names) in MOVES_WITH_SOMETHING_ELSE {
        let asked = asked_of(ecosystem);
        let left_out = asked["ignore"].as_array().into_iter().flatten();
        let named = |one: &Value| {
            let name = one["dependency-name"].as_str().expect("its name");
            let whole = json!({"dependency-name": name});
            let breaking = json!({"dependency-name": name, "update-types": ["version-update:semver-minor"]});
            let major = json!({"dependency-name": name, "update-types": ["version-update:semver-major"]});
            let asked = match name {
                "eslint" | "typescript" => major,
                _ if BREAKS_IN_ITS_SECOND_NUMBER.contains(&name) => breaking,
                _ => whole,
            };
            assert_eq!(*one, asked);
            name.to_owned()
        };
        let left_out: BTreeSet<String> = left_out.map(named).collect();
        assert_eq!(left_out, names.iter().map(|(name, _)| (*name).to_owned()).collect(), "{ecosystem}");
        names.iter().for_each(is_listed);
    }
    let written = written_from_the_release_s_settings();
    assert_eq!(written, WRITTEN_FROM_THE_RELEASE_S_SETTINGS.map(|(file, _)| file.to_owned()).into());
    let kept: BTreeSet<String> =
        words(&asked_of("github-actions")["exclude-paths"]).into_iter().map(str::to_owned).collect();
    assert_eq!(kept, written, "a workflow written from the release's settings is left as it is");
    WRITTEN_FROM_THE_RELEASE_S_SETTINGS.iter().for_each(is_listed);
}

#[test]
fn a_new_major_version_is_left_out_only_while_a_package_in_the_lock_file_does_not_take_it() {
    let asked = asked_of("npm");
    let left_out = asked["ignore"].as_array().into_iter().flatten();
    let majors = left_out.filter(|one| words(&one["update-types"]).contains("version-update:semver-major"));
    for name in majors.map(|one| one["dependency-name"].as_str().expect("its name")) {
        assert!(
            !holding_back(name, &checkout().join("web/package-lock.json")).is_empty(),
            "nothing holds {name}'s next major version back any more: take it out of .github/dependabot.yml, of \
             D-109's table and of this file's, and Dependabot proposes it"
        );
    }
}

#[test]
fn what_takes_the_next_major_version_of_a_package_does_not_hold_it_back() {
    let s = Sandbox::new();
    let held = |takes: &str| {
        let lock = json!({"packages": {
            "node_modules/one": {"version": "9.39.5"},
            "node_modules/any": {"version": "1.0.0", "peerDependencies": {"one": "*"}},
            "node_modules/two/node_modules/three": {"version": "1.0.0", "peerDependencies": {"one": takes}},
        }});
        s.write("lock.json", &lock.to_string());
        holding_back("one", &s.store().join("lock.json"))
    };
    for takes in ["^8 || ^9", "9.39.5", ">=4.8.4 <9.50.0"] {
        assert_eq!(held(takes), ["three"], "{takes}");
    }
    for takes in ["^9 || ^10", ">=9", "^10.2.0", "*"] {
        assert!(held(takes).is_empty(), "{takes}");
    }
}

#[test]
fn ac278c_none_of_them_is_merged_by_a_workflow() {
    assert!(!asked_for().is_empty(), "they are proposed");
    let merges = [
        "gh pr merge",
        "pulls.merge",
        "/merge",
        "mergepullrequest",
        "enablepullrequestautomerge",
        "auto-merge",
        "automerge",
        "merge-dependabot",
        "@dependabot",
        "enqueuepullrequest",
        "git merge ",
        "git push",
    ];
    for file in [".github/workflows", ".github/actions", "scripts"].into_iter().flat_map(files_under) {
        let held = String::from_utf8_lossy(&fs::read(&file).expect("a file")).to_lowercase();
        for way in merges {
            assert!(!held.contains(way), "{} merges a pull request: {way}", file.display());
        }
    }
}
