//! The build loop's story reader (xtask, E61, S16 AC29): `scripts/dev story`, whose command is
//! `cargo run -p xtask -- story <story> [--epic <id>]`, reads the stories under `docs/design/stories/` of the tree it
//! runs in and prints the epic to build, with its story's criteria, as JSON.
//!
//! A criterion or a field that wraps onto lines indented under it (the stories wrap them by two spaces) is read whole,
//! its lines joined by single spaces; a Files entry that wraps onto lines indented deeper than its dash (by six
//! spaces, under a dash at four) is one entry, its path still its code span; and a list item nested under a criterion
//! or a field is never joined to it.
//!
//! Each test plants a story in a sandbox (at its store path) and runs the reader's own command there, with the
//! checkout's manifest. It builds in a target directory of its own, shared by these tests and never the one of the
//! cargo that runs them, so no binary has to be built beforehand.

use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, checkout};

/// Where the reader looks for stories, from the tree it runs in.
const STORIES: &str = "docs/design/stories";

/// A story's head: its title, its done section and the start of its criteria.
const HEAD: &str = "# S9: A planted story\n\n## When it is done\n\nThe reader reads it.\n\n## Acceptance criteria\n\n";

/// `cargo run -p xtask -- story <args>`, from the sandbox's tree, which holds `story` (a story's Markdown) as its
/// only story.
fn story(story: &str, args: &[&str]) -> Run {
    let s = Sandbox::new();
    s.write(&format!("{STORIES}/s9-planted.md"), story);
    let manifest = checkout().join("Cargo.toml");
    let target = checkout().join("target").join("story-reader");
    let (manifest, target) = (text(&manifest), text(&target));
    let mut all = vec!["run", "-q", "--offline", "--manifest-path", &manifest, "--target-dir", &target];
    all.extend_from_slice(&["-p", "xtask", "--", "story"]);
    all.extend_from_slice(args);
    s.tool_in(&PathBuf::from("cargo"), &s.store(), &all)
}

fn text(path: &Path) -> String {
    path.to_str().expect("a UTF-8 path").to_string()
}

/// The epic E1 of `story`, as the reader prints it.
#[track_caller]
fn read(story_text: &str) -> serde_json::Value {
    story(story_text, &["S9", "--epic", "E1"]).ok().json()
}

/// One epic, E1, whose fields are `fields` (each a whole Markdown line or lines), under the criteria `criteria`.
fn planted(criteria: &str, fields: &str) -> String {
    format!("{HEAD}{criteria}\n## Epics\n\n### E1: The planted epic\n\nWhat it does.\n\n{fields}")
}

/// The fields an epic needs to be ready, before its Files.
const READY: &str = "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                     - **Done when**: `scripts/dev check`\n";

/// One Files entry, on one line.
const ONE_FILE: &str = "- **Files**:\n    - `xtask/src/main.rs` — what changes\n";

#[track_caller]
fn criterion<'a>(read: &'a serde_json::Value, label: &str) -> &'a str {
    let all = read["criteria"].as_array().expect("criteria");
    let c = all.iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("no criterion {label} in {all:?}"));
    c["text"].as_str().expect("a criterion's text")
}

fn files(read: &serde_json::Value) -> Vec<&str> {
    read["epic"]["files"].as_array().expect("files").iter().map(|f| f.as_str().expect("a path")).collect()
}

#[test]
fn a_criterion_that_wraps_by_two_spaces_is_read_whole() {
    let criteria = "- **AC1** `check`: (E1) The reader reads a criterion whole when it wraps\n  onto a line indented \
                    under it,\n  and onto a third.\n- **AC2** `doc`: (E1) One line.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_FILE}")));
    assert_eq!(
        criterion(&read, "AC1"),
        "(E1) The reader reads a criterion whole when it wraps onto a line indented under it, and onto a third."
    );
    assert_eq!(criterion(&read, "AC2"), "(E1) One line.");
}

#[test]
fn a_criterion_that_wraps_by_four_spaces_is_still_read_whole() {
    let criteria = "- **AC1** `check`: (E1) The first line\n    and the second.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_FILE}")));
    assert_eq!(criterion(&read, "AC1"), "(E1) The first line and the second.");
}

#[test]
fn a_field_that_wraps_by_two_spaces_is_read_whole() {
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev test tests/tests/story.rs` and then\n  `scripts/dev check`\n{ONE_FILE}"
    );
    let read = read(&planted("- **AC1** `check`: (E1) One line.\n", &fields));
    assert_eq!(read["epic"]["done_when"], "`scripts/dev test tests/tests/story.rs` and then `scripts/dev check`");
}

#[test]
fn a_files_entry_that_wraps_deeper_than_its_dash_is_one_entry() {
    let fields = format!(
        "{READY}- **Files**:\n    - `xtask/src/main.rs` — continuation lines for criteria, fields and Files\n      \
         entries, read whole\n    - `tests/tests/story.rs` — the reader run on planted stories\n    - \
         `docs/design/stories/index.md` — the format\n"
    );
    let read = read(&planted("- **AC1** `check`: (E1) One line.\n", &fields));
    assert_eq!(files(&read), ["xtask/src/main.rs", "tests/tests/story.rs", "docs/design/stories/index.md"]);
}

#[test]
fn a_nested_list_item_is_never_joined_to_a_criterion_or_a_field() {
    let criteria = "- **AC1** `check`: (E1) The criterion's own line\n  and its wrap.\n  - a nested item, not the \
                    criterion's\n- **AC2** `doc`: (E1) The next one.\n";
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev check`, which\n  runs everything:\n  - a nested item, not the field's\n\
         {ONE_FILE}"
    );
    let read = read(&planted(criteria, &fields));
    assert_eq!(criterion(&read, "AC1"), "(E1) The criterion's own line and its wrap.");
    assert_eq!(criterion(&read, "AC2"), "(E1) The next one.");
    assert_eq!(read["epic"]["done_when"], "`scripts/dev check`, which runs everything:");
    assert_eq!(files(&read), ["xtask/src/main.rs"]);
}

#[test]
fn a_nested_item_of_any_list_marker_is_never_joined_to_a_criterion() {
    let criteria = "- **AC1** `check`: (E1) Starred\n  * a nested item\n- **AC2** `check`: (E1) Plussed\n  + a nested \
                    item\n- **AC3** `check`: (E1) Numbered\n  1. a nested item\n- **AC4** `check`: (E1) Closed\n  2) a \
                    nested item\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_FILE}")));
    for (label, text) in [("AC1", "Starred"), ("AC2", "Plussed"), ("AC3", "Numbered"), ("AC4", "Closed")] {
        assert_eq!(criterion(&read, label), format!("(E1) {text}"));
    }
}

#[test]
fn a_size_with_its_reason_is_the_size_before_the_colon_and_the_reason_after_it() {
    let fields = "- **Size**: M: one command and its contract, which a split would leave unseen\n  through pinax\n\
                  - **Risk**: medium: it changes a command\n- **Status**: open\n- **Depends on**: nothing\n\
                  - **Open decisions**: none\n- **Done when**: `scripts/dev check`\n";
    let sized = read(&planted("- **AC1** `check`: (E1) One line.\n", &format!("{fields}{ONE_FILE}")));
    assert_eq!(sized["epic"]["size"], "M");
    assert_eq!(
        sized["epic"]["size_reason"],
        "one command and its contract, which a split would leave unseen through pinax"
    );
    let bare = read(&planted("- **AC1** `check`: (E1) One line.\n", &format!("{READY}{ONE_FILE}")));
    assert_eq!(bare["epic"]["size"], "XS");
    assert_eq!(bare["epic"]["size_reason"], serde_json::Value::Null, "a size with no reason has none");
}
