//! The build loop's story reader (xtask, E61, S16 AC29): `scripts/dev story`, whose command is
//! `cargo run -p xtask -- story <story> [--epic <id>]`, reads the stories under `docs/design/stories/` of the tree it
//! runs in and prints the epic to build, with its story's criteria, as JSON.
//!
//! A criterion or a field that wraps onto lines indented under it (the stories wrap them by two spaces) is read whole,
//! its lines joined by single spaces; and a list item nested under a criterion or a field is never joined to it.
//!
//! An epic declares the contexts it works in (E65, S16 AC41, D-010): the reader returns its `contexts` (the names its
//! Contexts line gives, held to the declaration's names in the loop's table of it), its `commands` (the verbs its
//! optional Commands line names) and its `read` (each path its optional Read line names, with its reason), and no
//! `files`. An open epic with no Contexts, with a name the declaration does not hold, or still listing Files, is a
//! problem of its story; a done epic's Files are history, neither read nor required.
//!
//! Each test plants a story in a sandbox (at its store path), with a table of the declaration beside it, and runs the
//! reader's own command there, with the checkout's manifest. It builds in a target directory of its own, shared by these tests and never the one of the
//! cargo that runs them, so no binary has to be built beforehand.

use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, checkout};

/// Where the reader looks for stories, from the tree it runs in.
const STORIES: &str = "docs/design/stories";

/// A story's head: its title, its done section and the start of its criteria.
const HEAD: &str = "# S9: A planted story\n\n## When it is done\n\nThe reader reads it.\n\n## Acceptance criteria\n\n";

/// Where the reader takes the declaration's context names from: the loop's table of the declaration, which archcheck
/// derives.
const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

/// A table of the declaration, as archcheck derives it, with the contexts a planted epic may name: one whose name holds
/// a comma, so names are separated by semicolons.
const PLANTED_TABLE: &str = r#"{
  "about": "A planted table of the declaration.",
  "contexts": [
    { "id": "pages", "name": "Pages", "crate": "crates/pinax-pages", "paths": ["crates/pinax-pages/**"], "ports": [], "published": [] },
    { "id": "attention", "name": "Attention (day, health, review)", "crate": "crates/pinax-attention", "paths": ["crates/pinax-attention/**"], "ports": [], "published": [] },
    { "id": "cli", "name": "Command line (composition root)", "crate": "crates/pinax-cli", "paths": ["crates/pinax-cli/**"], "ports": [], "published": [] },
    { "id": "tooling", "name": "Build and verification", "crate": null, "paths": ["xtask/**"], "ports": [], "published": [] }
  ]
}
"#;

/// `cargo run -p xtask -- story <args>`, from the sandbox's tree, which holds `story` (a story's Markdown) as its
/// only story, and the planted table of the declaration.
fn story(story: &str, args: &[&str]) -> Run {
    let s = Sandbox::new();
    s.write(&format!("{STORIES}/s9-planted.md"), story);
    s.write(TABLE, PLANTED_TABLE);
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

/// The fields an epic needs to be ready, before its Contexts.
const READY: &str = "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                     - **Done when**: `scripts/dev check`\n";

/// One context, on one line.
const ONE_CONTEXT: &str = "- **Contexts**: Pages\n";

/// One Files entry, on one line: what an epic listed before it declared its contexts.
const ONE_FILE: &str = "- **Files**:\n    - `xtask/src/main.rs` — what changes\n";

#[track_caller]
fn criterion<'a>(read: &'a serde_json::Value, label: &str) -> &'a str {
    let all = read["criteria"].as_array().expect("criteria");
    let c = all.iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("no criterion {label} in {all:?}"));
    c["text"].as_str().expect("a criterion's text")
}

/// The strings of a list the reader returns for the epic.
#[track_caller]
fn strings<'a>(read: &'a serde_json::Value, key: &str) -> Vec<&'a str> {
    let all = read["epic"][key].as_array().unwrap_or_else(|| panic!("expected the epic's {key}: {:#}", read["epic"]));
    all.iter().map(|v| v.as_str().unwrap_or_else(|| panic!("a string in {key}: {v}"))).collect()
}

/// Each path of the epic's Read line with its reason, as the reader returns them.
#[track_caller]
fn reads(read: &serde_json::Value) -> Vec<(&str, &str)> {
    let all = read["epic"]["read"].as_array().unwrap_or_else(|| panic!("expected the epic's read: {:#}", read["epic"]));
    all.iter()
        .map(|r| match (r["path"].as_str(), r["why"].as_str()) {
            (Some(p), Some(w)) => (p, w),
            _ => panic!("expected a path and its reason: {r}"),
        })
        .collect()
}

/// Why nothing is ready, as the reader prints it with exit status 1.
#[track_caller]
fn not_ready(story_text: &str, args: &[&str]) -> Vec<String> {
    let run = story(story_text, args).code(1);
    let all = run.json()["not_ready"].as_array().cloned().unwrap_or_default();
    all.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

#[test]
fn a_criterion_that_wraps_by_two_spaces_is_read_whole() {
    let criteria = "- **AC1** `check`: (E1) The reader reads a criterion whole when it wraps\n  onto a line indented \
                    under it,\n  and onto a third.\n- **AC2** `doc`: (E1) One line.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(
        criterion(&read, "AC1"),
        "(E1) The reader reads a criterion whole when it wraps onto a line indented under it, and onto a third."
    );
    assert_eq!(criterion(&read, "AC2"), "(E1) One line.");
}

#[test]
fn a_criterion_that_wraps_by_four_spaces_is_still_read_whole() {
    let criteria = "- **AC1** `check`: (E1) The first line\n    and the second.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(criterion(&read, "AC1"), "(E1) The first line and the second.");
}

#[test]
fn a_field_that_wraps_by_two_spaces_is_read_whole() {
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev test tests/tests/story.rs` and then\n  `scripts/dev check`\n{ONE_CONTEXT}"
    );
    let read = read(&planted("- **AC1** `check`: (E1) One line.\n", &fields));
    assert_eq!(read["epic"]["done_when"], "`scripts/dev test tests/tests/story.rs` and then `scripts/dev check`");
}

#[test]
fn an_epic_gives_its_contexts_its_commands_and_its_read_line_in_place_of_files() {
    let fields = format!(
        "{READY}- **Contexts**: Pages; Attention (day, health, review); Command line (composition root)\n\
         - **Commands**: `pinax q`, `pinax links --to`\n\
         - **Read**: `xtask/src/main.rs` — the reader's fields and its problems; `docs/design/stories/index.md` — the\n  \
         format, wrapped onto a line under it\n"
    );
    let read = read(&planted("- **AC1** `check`: (E1) One line.\n", &fields));
    assert_eq!(
        strings(&read, "contexts"),
        ["Pages", "Attention (day, health, review)", "Command line (composition root)"],
        "the names its Contexts line gives, a comma inside one"
    );
    assert_eq!(strings(&read, "commands"), ["q", "links"], "the verbs its Commands line names");
    assert_eq!(
        reads(&read),
        [
            ("xtask/src/main.rs", "the reader's fields and its problems"),
            ("docs/design/stories/index.md", "the format, wrapped onto a line under it"),
        ],
        "each path its Read line names, with its reason"
    );
    assert_eq!(read["epic"]["files"], serde_json::Value::Null, "no Files any more");
}

#[test]
fn an_epic_with_no_commands_or_read_line_has_none() {
    let read = read(&planted("- **AC1** `check`: (E1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(strings(&read, "contexts"), ["Pages"]);
    assert!(strings(&read, "commands").is_empty(), "no Commands line, no commands");
    assert!(reads(&read).is_empty(), "no Read line, nothing to read");
}

#[test]
fn an_open_epic_with_no_contexts_is_a_problem_of_its_story() {
    let why = not_ready(&planted("- **AC1** `check`: (E1) One line.\n", READY), &["S9", "--epic", "E1"]);
    assert!(why.iter().any(|w| w.contains("E1") && w.contains("Contexts")), "expected E1's missing Contexts: {why:?}");
}

#[test]
fn an_open_epic_naming_a_context_the_declaration_does_not_hold_is_a_problem_naming_those_it_holds() {
    let fields = format!("{READY}- **Contexts**: Pages; Gardening\n");
    let why = not_ready(&planted("- **AC1** `check`: (E1) One line.\n", &fields), &["S9", "--epic", "E1"]);
    let said =
        why.iter().find(|w| w.contains("Gardening")).unwrap_or_else(|| panic!("expected Gardening named: {why:?}"));
    for held in
        ["Pages", "Attention (day, health, review)", "Command line (composition root)", "Build and verification"]
    {
        assert!(said.contains(held), "expected the names the declaration holds beside it ({held}): {said}");
    }
}

#[test]
fn an_open_epic_still_listing_files_is_a_problem_of_its_story() {
    let fields = format!("{READY}{ONE_CONTEXT}{ONE_FILE}");
    let why = not_ready(&planted("- **AC1** `check`: (E1) One line.\n", &fields), &["S9", "--epic", "E1"]);
    assert!(why.iter().any(|w| w.contains("E1") && w.contains("Files")), "expected E1's Files named: {why:?}");
}

#[test]
fn a_done_epics_files_are_history_neither_read_nor_required() {
    let done = "- **Size**: XS\n- **Status**: done\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                - **Done when**: `scripts/dev check`\n- **Files**:\n    - `xtask/src/main.rs` — what changed\n";
    let story = format!(
        "{}\n### E2: The next epic\n\nWhat it does next.\n\n{}",
        planted("- **AC1** `check`: (E1, E2) One line.\n", done),
        READY.replace("nothing", "E1") + ONE_CONTEXT
    );
    let ready = story_ready(&story, "E2");
    assert_eq!(ready["epic"]["id"], "E2");
    assert_eq!(strings(&ready, "contexts"), ["Pages"]);
}

/// The epic `id` of `story_text`, ready, as the reader prints it.
#[track_caller]
fn story_ready(story_text: &str, id: &str) -> serde_json::Value {
    story(story_text, &["S9", "--epic", id]).ok().json()
}

#[test]
fn a_nested_list_item_is_never_joined_to_a_criterion_or_a_field() {
    let criteria = "- **AC1** `check`: (E1) The criterion's own line\n  and its wrap.\n  - a nested item, not the \
                    criterion's\n- **AC2** `doc`: (E1) The next one.\n";
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev check`, which\n  runs everything:\n  - a nested item, not the field's\n\
         {ONE_CONTEXT}"
    );
    let read = read(&planted(criteria, &fields));
    assert_eq!(criterion(&read, "AC1"), "(E1) The criterion's own line and its wrap.");
    assert_eq!(criterion(&read, "AC2"), "(E1) The next one.");
    assert_eq!(read["epic"]["done_when"], "`scripts/dev check`, which runs everything:");
    assert_eq!(strings(&read, "contexts"), ["Pages"]);
}

#[test]
fn a_nested_item_of_any_list_marker_is_never_joined_to_a_criterion() {
    let criteria = "- **AC1** `check`: (E1) Starred\n  * a nested item\n- **AC2** `check`: (E1) Plussed\n  + a nested \
                    item\n- **AC3** `check`: (E1) Numbered\n  1. a nested item\n- **AC4** `check`: (E1) Closed\n  2) a \
                    nested item\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    for (label, text) in [("AC1", "Starred"), ("AC2", "Plussed"), ("AC3", "Numbered"), ("AC4", "Closed")] {
        assert_eq!(criterion(&read, label), format!("(E1) {text}"));
    }
}

#[test]
fn a_size_with_its_reason_is_the_size_before_the_colon_and_the_reason_after_it() {
    let fields = "- **Size**: M: one command and its contract, which a split would leave unseen\n  through pinax\n\
                  - **Risk**: medium: it changes a command\n- **Status**: open\n- **Depends on**: nothing\n\
                  - **Open decisions**: none\n- **Done when**: `scripts/dev check`\n";
    let sized = read(&planted("- **AC1** `check`: (E1) One line.\n", &format!("{fields}{ONE_CONTEXT}")));
    assert_eq!(sized["epic"]["size"], "M");
    assert_eq!(
        sized["epic"]["size_reason"],
        "one command and its contract, which a split would leave unseen through pinax"
    );
    let bare = read(&planted("- **AC1** `check`: (E1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(bare["epic"]["size"], "XS");
    assert_eq!(bare["epic"]["size_reason"], serde_json::Value::Null, "a size with no reason has none");
}
