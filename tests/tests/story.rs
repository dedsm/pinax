//! The build loop's epic reader (xtask, ST61, EP16 AC29): `scripts/dev epic`, whose command is
//! `cargo run -p xtask -- epic <epic> [--story <id>]`, reads the epics under `docs/design/epics/` of the tree it
//! runs in and prints the story to build, with its epic's criteria, as JSON.
//!
//! A criterion or a field that wraps onto lines indented under it (the epics wrap them by two spaces) is read whole,
//! its lines joined by single spaces; and a list item nested under a criterion or a field is never joined to it.
//!
//! A story declares the contexts it works in (ST65, EP16 AC41, D-010): the reader returns its `contexts` (the names its
//! Contexts line gives, held to the declaration's names in the loop's table of it) and its `commands` (the verbs its
//! optional Commands line names), and no `files` and no `read`: a Read line is history, which the reader reads past
//! (D-024). An open story with no Contexts, with a name the declaration does not hold, or still listing Files, is a
//! problem of its epic; a done story's Files are history, neither read nor required.
//!
//! Each test plants an epic in a sandbox (at its store path), with a table of the declaration beside it, and runs the
//! reader's own command there, with the checkout's manifest. It builds in a target directory of its own, shared by these tests and never the one of the
//! cargo that runs them, so no binary has to be built beforehand.

use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, checkout};

/// Where the reader looks for epics, from the tree it runs in.
const EPICS: &str = "docs/design/epics";

/// An epic's head: its title, its done section and the start of its criteria.
const HEAD: &str = "# EP9: A planted epic\n\n## When it is done\n\nThe reader reads it.\n\n## Acceptance criteria\n\n";

/// Where the reader takes the declaration's context names from: the loop's table of the declaration, which archcheck
/// derives.
const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

/// A table of the declaration, as archcheck derives it, with the contexts a planted story may name: one whose name holds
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

/// `cargo run -p xtask -- epic <args>`, from the sandbox's tree, which holds `epic` (an epic's Markdown) as its
/// only epic, and the planted table of the declaration.
fn epic(epic: &str, args: &[&str]) -> Run {
    epics(&[("ep9-planted.md", epic)], args)
}

/// `cargo run -p xtask -- epic <args>` over several planted epics, each a file name and its Markdown.
fn epics(files: &[(&str, &str)], args: &[&str]) -> Run {
    let s = Sandbox::new();
    for (name, text) in files {
        s.write(&format!("{EPICS}/{name}"), text);
    }
    s.write(TABLE, PLANTED_TABLE);
    xtask(&s, &[&["epic"][..], args].concat())
}

/// `cargo run -p xtask -- <args>` in a prepared sandbox, built once into its own target directory.
fn xtask(s: &Sandbox, args: &[&str]) -> Run {
    let manifest = text(&checkout().join("Cargo.toml"));
    let target = text(&checkout().join("target").join("epic-reader"));
    let mut all =
        vec!["run", "-q", "--offline", "--manifest-path", &manifest, "--target-dir", &target, "-p", "xtask", "--"];
    all.extend_from_slice(args);
    s.tool_in(&PathBuf::from("cargo"), &s.store(), &all)
}

fn text(path: &Path) -> String {
    path.to_str().expect("a UTF-8 path").to_string()
}

/// The story ST1 of `epic`, as the reader prints it.
#[track_caller]
fn read(epic_text: &str) -> serde_json::Value {
    epic(epic_text, &["EP9", "--story", "ST1"]).ok().json()
}

/// One story, ST1, whose fields are `fields` (each a whole Markdown line or lines), under the criteria `criteria`.
fn planted(criteria: &str, fields: &str) -> String {
    format!("{HEAD}{criteria}\n## Stories\n\n### ST1: The planted story\n\nWhat it does.\n\n{fields}")
}

/// The fields a story needs to be ready, before its Contexts.
const READY: &str = "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                     - **Done when**: `scripts/dev check`\n";

/// One context, on one line.
const ONE_CONTEXT: &str = "- **Contexts**: Pages\n";

/// One Files entry, on one line: what a story listed before it declared its contexts.
const ONE_FILE: &str = "- **Files**:\n    - `xtask/src/main.rs` — what changes\n";

#[track_caller]
fn criterion<'a>(read: &'a serde_json::Value, label: &str) -> &'a str {
    let all = read["criteria"].as_array().expect("criteria");
    let c = all.iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("no criterion {label} in {all:?}"));
    c["text"].as_str().expect("a criterion's text")
}

/// The strings of a list the reader returns for the story.
#[track_caller]
fn strings<'a>(read: &'a serde_json::Value, key: &str) -> Vec<&'a str> {
    let all =
        read["story"][key].as_array().unwrap_or_else(|| panic!("expected the story's {key}: {:#}", read["story"]));
    all.iter().map(|v| v.as_str().unwrap_or_else(|| panic!("a string in {key}: {v}"))).collect()
}

/// Why nothing is ready, as the reader prints it with exit status 1.
#[track_caller]
fn not_ready(epic_text: &str, args: &[&str]) -> Vec<String> {
    let run = epic(epic_text, args).code(1);
    let all = run.json()["not_ready"].as_array().cloned().unwrap_or_default();
    all.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

#[test]
fn a_criterion_that_wraps_by_two_spaces_is_read_whole() {
    let criteria = "- **AC1** `check`: (ST1) The reader reads a criterion whole when it wraps\n  onto a line indented \
                    under it,\n  and onto a third.\n- **AC2** `doc`: (ST1) One line.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(
        criterion(&read, "AC1"),
        "(ST1) The reader reads a criterion whole when it wraps onto a line indented under it, and onto a third."
    );
    assert_eq!(criterion(&read, "AC2"), "(ST1) One line.");
}

#[test]
fn a_criterion_that_wraps_by_four_spaces_is_still_read_whole() {
    let criteria = "- **AC1** `check`: (ST1) The first line\n    and the second.\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(criterion(&read, "AC1"), "(ST1) The first line and the second.");
}

#[test]
fn a_field_that_wraps_by_two_spaces_is_read_whole() {
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev test tests/tests/epic.rs` and then\n  `scripts/dev check`\n{ONE_CONTEXT}"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(read["story"]["done_when"], "`scripts/dev test tests/tests/epic.rs` and then `scripts/dev check`");
}

#[test]
fn a_story_gives_its_contexts_and_its_commands_in_place_of_files_and_reads_past_a_read_line() {
    let fields = format!(
        "{READY}- **Contexts**: Pages; Attention (day, health, review); Command line (composition root)\n\
         - **Commands**: `pinax q`, `pinax links --to`\n\
         - **Read**: `xtask/src/main.rs` — the reader's fields and its problems; `docs/design/epics/index.md` — the\n  \
         format, wrapped onto a line under it\n"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(
        strings(&read, "contexts"),
        ["Pages", "Attention (day, health, review)", "Command line (composition root)"],
        "the names its Contexts line gives, a comma inside one"
    );
    assert_eq!(strings(&read, "commands"), ["q", "links"], "the verbs its Commands line names");
    assert_eq!(read["story"]["read"], serde_json::Value::Null, "a Read line is history, never given (D-024)");
    assert_eq!(read["not_ready"], serde_json::Value::Null, "and never a problem: {read:#}");
    assert_eq!(read["story"]["files"], serde_json::Value::Null, "no Files any more");
}

#[test]
fn a_story_with_no_commands_line_has_none() {
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(strings(&read, "contexts"), ["Pages"]);
    assert!(strings(&read, "commands").is_empty(), "no Commands line, no commands");
    assert_eq!(read["story"]["refactor"], serde_json::Value::Null, "no Refactor line: not a refactor");
}

#[test]
fn a_refactor_gives_what_it_keeps_and_deletes_from_its_refactor_line() {
    let fields = format!(
        "{READY}{ONE_CONTEXT}- **Refactor**: keeps every page the store reads; deletes our own YAML parser for\n  \
         serde_yaml's\n"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(
        read["story"]["refactor"], "keeps every page the store reads; deletes our own YAML parser for serde_yaml's",
        "its Refactor line, wrapped onto a line under it, read whole"
    );
}

#[test]
fn an_open_story_with_no_contexts_is_a_problem_of_its_epic() {
    let why = not_ready(&planted("- **AC1** `check`: (ST1) One line.\n", READY), &["EP9", "--story", "ST1"]);
    assert!(
        why.iter().any(|w| w.contains("ST1") && w.contains("Contexts")),
        "expected ST1's missing Contexts: {why:?}"
    );
}

#[test]
fn an_open_story_naming_a_context_the_declaration_does_not_hold_is_a_problem_naming_those_it_holds() {
    let fields = format!("{READY}- **Contexts**: Pages; Gardening\n");
    let why = not_ready(&planted("- **AC1** `check`: (ST1) One line.\n", &fields), &["EP9", "--story", "ST1"]);
    let said =
        why.iter().find(|w| w.contains("Gardening")).unwrap_or_else(|| panic!("expected Gardening named: {why:?}"));
    for held in
        ["Pages", "Attention (day, health, review)", "Command line (composition root)", "Build and verification"]
    {
        assert!(said.contains(held), "expected the names the declaration holds beside it ({held}): {said}");
    }
}

#[test]
fn an_open_story_still_listing_files_is_a_problem_of_its_epic() {
    let fields = format!("{READY}{ONE_CONTEXT}{ONE_FILE}");
    let why = not_ready(&planted("- **AC1** `check`: (ST1) One line.\n", &fields), &["EP9", "--story", "ST1"]);
    assert!(why.iter().any(|w| w.contains("ST1") && w.contains("Files")), "expected ST1's Files named: {why:?}");
}

#[test]
fn a_done_storys_files_are_history_neither_read_nor_required() {
    let done = "- **Size**: XS\n- **Status**: done\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                - **Done when**: `scripts/dev check`\n- **Files**:\n    - `xtask/src/main.rs` — what changed\n";
    let epic = format!(
        "{}\n### ST2: The next story\n\nWhat it does next.\n\n{}",
        planted("- **AC1** `check`: (ST1, ST2) One line.\n", done),
        READY.replace("nothing", "ST1") + ONE_CONTEXT
    );
    let ready = epic_ready(&epic, "ST2");
    assert_eq!(ready["story"]["id"], "ST2");
    assert_eq!(strings(&ready, "contexts"), ["Pages"]);
}

/// The story `id` of `epic_text`, ready, as the reader prints it.
#[track_caller]
fn epic_ready(epic_text: &str, id: &str) -> serde_json::Value {
    epic(epic_text, &["EP9", "--story", id]).ok().json()
}

#[test]
fn a_nested_list_item_is_never_joined_to_a_criterion_or_a_field() {
    let criteria = "- **AC1** `check`: (ST1) The criterion's own line\n  and its wrap.\n  - a nested item, not the \
                    criterion's\n- **AC2** `doc`: (ST1) The next one.\n";
    let fields = format!(
        "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
         - **Done when**: `scripts/dev check`, which\n  runs everything:\n  - a nested item, not the field's\n\
         {ONE_CONTEXT}"
    );
    let read = read(&planted(criteria, &fields));
    assert_eq!(criterion(&read, "AC1"), "(ST1) The criterion's own line and its wrap.");
    assert_eq!(criterion(&read, "AC2"), "(ST1) The next one.");
    assert_eq!(read["story"]["done_when"], "`scripts/dev check`, which runs everything:");
    assert_eq!(strings(&read, "contexts"), ["Pages"]);
}

#[test]
fn a_nested_item_of_any_list_marker_is_never_joined_to_a_criterion() {
    let criteria = "- **AC1** `check`: (ST1) Starred\n  * a nested item\n- **AC2** `check`: (ST1) Plussed\n  + a nested \
                    item\n- **AC3** `check`: (ST1) Numbered\n  1. a nested item\n- **AC4** `check`: (ST1) Closed\n  1) a \
                    nested item\n";
    let read = read(&planted(criteria, &format!("{READY}{ONE_CONTEXT}")));
    for (label, text) in [("AC1", "Starred"), ("AC2", "Plussed"), ("AC3", "Numbered"), ("AC4", "Closed")] {
        assert_eq!(criterion(&read, label), format!("(ST1) {text}"));
    }
}

#[test]
fn a_size_with_its_reason_is_the_size_before_the_colon_and_the_reason_after_it() {
    let fields = "- **Size**: M: one command and its contract, which a split would leave unseen\n  through pinax\n\
                  - **Risk**: medium: it changes a command\n- **Status**: open\n- **Depends on**: nothing\n\
                  - **Open decisions**: none\n- **Done when**: `scripts/dev check`\n";
    let sized = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{fields}{ONE_CONTEXT}")));
    assert_eq!(sized["story"]["size"], "M");
    assert_eq!(
        sized["story"]["size_reason"],
        "one command and its contract, which a split would leave unseen through pinax"
    );
    let bare = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(bare["story"]["size"], "XS");
    assert_eq!(bare["story"]["size_reason"], serde_json::Value::Null, "a size with no reason has none");
}

// D-012 (ST67, EP16 AC59): the large unit is an epic (`# EPn: <title>`, one file `epNN-<name>.md` under
// `docs/design/epics/`) holding its stories (`## Stories`, each `### STnn: <title>`), and the reader is
// `scripts/dev epic <epic id | path | next> [--story <id>]`, its JSON naming the epic and the story in those words. This
// file keeps the name ST67's done check gives it.

#[test]
fn the_reader_names_the_epic_and_the_story_to_build_in_the_new_words() {
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(read["epic"], "EP9", "the epic, by its id: {read:#}");
    assert_eq!(read["title"], "A planted epic");
    assert_eq!(read["story"]["id"], "ST1", "the story to build: {read:#}");
    assert_eq!(read["story"]["title"], "The planted story");
    let path = read["path"].as_str().expect("the epic's path");
    assert!(path.ends_with("docs/design/epics/ep9-planted.md"), "the epic's file under docs/design/epics: {path}");
}

#[test]
fn an_epic_is_found_by_its_path_and_its_next_ready_story_by_next() {
    let epic_text = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    let by_path = epic(&epic_text, &["docs/design/epics/ep9-planted.md"]).ok().json();
    assert_eq!(by_path["story"]["id"], "ST1");
    let next = epic(&epic_text, &["next"]).ok().json();
    assert_eq!(next["epic"], "EP9");
    assert_eq!(next["story"]["id"], "ST1");
}

#[test]
fn a_story_the_epic_does_not_hold_is_named_as_a_story_of_the_epic() {
    let epic_text = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    let why = not_ready(&epic_text, &["EP9", "--story", "ST7"]);
    assert!(why.iter().any(|w| w == "EP9: no story ST7"), "expected the missing story named: {why:?}");
    let none = not_ready(&epic_text, &["EP4"]);
    assert!(none.iter().any(|w| w == "no epic EP4 in docs/design/epics"), "expected the missing epic named: {none:?}");
}

#[test]
fn a_story_id_two_epics_hold_is_a_problem_of_each() {
    let nine = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    let ten = nine.replace("# EP9: A planted epic", "# EP10: Another planted epic");
    let run = epics(&[("ep9-planted.md", &nine), ("ep10-another.md", &ten)], &["EP9", "--story", "ST1"]).code(1);
    let why: Vec<String> = run.json()["not_ready"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    assert!(why.iter().any(|w| w == "EP9: story ST1 is also held by EP10"), "expected the shared id named: {why:?}");
}

#[test]
fn a_story_with_no_size_is_a_problem_of_its_epic_in_the_new_words() {
    let fields = "- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                  - **Done when**: `scripts/dev check`\n- **Contexts**: Pages\n";
    let why = not_ready(&planted("- **AC1** `check`: (ST1) One line.\n", fields), &["EP9", "--story", "ST1"]);
    assert!(why.iter().any(|w| w == "EP9: story ST1 has no Size"), "expected the story's missing size: {why:?}");
}

#[test]
fn the_old_story_command_is_gone_and_the_usage_names_the_epic_command() {
    let epic_text = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    for args in [&["story", "EP9"][..], &[][..]] {
        let s = Sandbox::new();
        s.write(&format!("{EPICS}/ep9-planted.md"), &epic_text);
        s.write(TABLE, PLANTED_TABLE);
        let run = xtask(&s, args).code(2);
        assert!(
            run.stderr.contains("usage: xtask epic <epic id | path | next> [--story <id>]"),
            "the usage, for {args:?}: {}",
            run.stderr
        );
    }
}

// ST79 (EP16 AC112): the epics have one reader. For a story it gives its size and its risk each with its reason, its
// done check's commands (each code span, split at `&&`), its status and its Refactor field; with `--at <rev>` it reads
// the epics as that commit holds them; and a story named by `--story` that is not ready is still given, beside why.

#[test]
fn a_story_gives_its_risk_with_its_reason_its_done_commands_and_its_status() {
    let fields = "- **Size**: M: one command and its contract\n\
                  - **Risk**: medium: it changes a command people\n  rely on: the store's selection\n\
                  - **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                  - **Done when**: `scripts/dev test tests/tests/a.rs && scripts/dev check`, then\n  \
                  `scripts/dev check --nix`; the prose between them, `` is no command\n- **Contexts**: Pages\n";
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", fields));
    assert_eq!(read["story"]["size"], "M");
    assert_eq!(read["story"]["size_reason"], "one command and its contract");
    assert_eq!(read["story"]["risk"], "medium", "the risk's level, before the colon");
    assert_eq!(
        read["story"]["risk_reason"], "it changes a command people rely on: the store's selection",
        "the reason after the first colon, its wrapped line joined"
    );
    assert_eq!(read["story"]["status"], "open");
    // The story's section of its epic, by its lines: from its heading (the planted epic's 13th line) to its last.
    assert_eq!(read["story"]["section"], serde_json::json!({ "start": 13, "end": 25 }), "{read:#}");
    assert_eq!(
        strings(&read, "done_commands"),
        ["scripts/dev test tests/tests/a.rs", "scripts/dev check", "scripts/dev check --nix"],
        "each code span of the done check, split at &&"
    );
}

#[test]
fn a_storys_section_is_counted_from_the_files_first_line_past_any_front_matter() {
    let epic_text = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    let plain = read(&epic_text);
    let start = plain["story"]["section"]["start"].as_u64().expect("a section");
    let fronted = read(&format!("---\nkind: epic\n---\n{epic_text}"));
    assert_eq!(
        fronted["story"]["section"]["start"].as_u64(),
        Some(start + 3),
        "the front matter's three lines: {fronted:#}"
    );
    assert_eq!(
        fronted["story"]["section"]["end"].as_u64().unwrap(),
        plain["story"]["section"]["end"].as_u64().unwrap() + 3
    );
}

#[test]
fn a_story_with_no_risk_or_a_risk_with_no_reason_gives_none() {
    let bare = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(bare["story"]["risk"], serde_json::Value::Null, "no Risk line, no risk");
    assert_eq!(bare["story"]["risk_reason"], serde_json::Value::Null);
    let level =
        read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}- **Risk**: high\n{ONE_CONTEXT}")));
    assert_eq!(level["story"]["risk"], "high");
    assert_eq!(level["story"]["risk_reason"], serde_json::Value::Null, "a level alone has no reason");
}

#[test]
fn a_story_not_ready_by_its_id_is_still_given_beside_why() {
    let fields = READY.replace("**Status**: open", "**Status**: done") + ONE_CONTEXT;
    let run = epic(&planted("- **AC1** `check`: (ST1) One line.\n", &fields), &["EP9", "--story", "ST1"]).code(1);
    let said = run.json();
    let why: Vec<&str> = said["not_ready"].as_array().expect("why").iter().filter_map(|v| v.as_str()).collect();
    assert_eq!(why, ["ST1: status is done, not open"]);
    assert_eq!(said["epic"], "EP9", "its epic beside why: {said:#}");
    assert_eq!(said["story"]["id"], "ST1");
    assert_eq!(said["story"]["status"], "done", "its fields, as the epic has them");
}

#[test]
fn at_a_revision_the_reader_reads_the_epics_as_that_commit_holds_them() {
    let s = Sandbox::new();
    let file = format!("{EPICS}/ep9-planted.md");
    let then = format!("{READY}- **Risk**: low: it adds one function\n{ONE_CONTEXT}");
    s.write(&file, &planted("- **AC1** `check`: (ST1) One line.\n", &then));
    s.write(TABLE, PLANTED_TABLE);
    s.git(&["init", "-q", "-b", "main"]).set_up();
    s.git(&["add", "."]).set_up();
    s.git(&["commit", "-q", "-m", "the epic as it was"]).set_up();
    // The tree moves on: the risk rises, which the commit does not hold.
    let now = then.replace("low: it adds one function", "high: it changes the commit gate");
    s.write(&file, &planted("- **AC1** `check`: (ST1) One line.\n", &now));
    let reader = |extra: &[&str]| xtask(&s, &[&["epic", "EP9", "--story", "ST1"][..], extra].concat());
    let at = reader(&["--at", "HEAD"]).ok().json();
    assert_eq!(at["story"]["risk"], "low", "the risk as the commit holds it: {at:#}");
    assert_eq!(at["story"]["risk_reason"], "it adds one function");
    let tree = reader(&[]).ok().json();
    assert_eq!(tree["story"]["risk"], "high", "the risk as the tree has it: {tree:#}");
    let missing = reader(&["--at", "no-such-rev"]).code(2);
    assert!(missing.stderr.contains("no-such-rev"), "a revision git cannot read is named: {}", missing.stderr);
}

#[test]
fn a_wrapped_line_that_opens_with_a_number_and_a_parenthesis_is_part_of_its_field() {
    // ST78's line wrapped onto `642) and the reviewers' lenses`: a number other than 1 never starts a list that
    // interrupts the lines it wraps (CommonMark), so the field is read whole.
    let fields = format!(
        "{READY}{ONE_CONTEXT}- **Refactor**: keeps the reader (lines 600–\n  642) and the reviewers' \
         lenses; deletes the\n  1. format\n"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(
        read["story"]["refactor"], "keeps the reader (lines 600– 642) and the reviewers' lenses; deletes the",
        "the line opening with 642) joined; one opening with 1. a nested list"
    );
}

#[test]
fn a_done_checks_own_risk_sentence_outside_a_code_span_is_its_spec_risk() {
    let with = |done: &str| {
        let fields = READY.replace("`scripts/dev check`", done) + ONE_CONTEXT;
        read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields))["story"]["spec_risk"].clone()
    };
    assert_eq!(with("`scripts/dev check`. Risk: high."), "high", "a sentence of its own after a code span");
    assert_eq!(with("`scripts/dev check`, which proves the rule `Risk: high.` quoted"), serde_json::Value::Null);
    assert_eq!(with("`scripts/dev check`; Risk: high."), serde_json::Value::Null, "not a sentence of its own");
}

#[test]
fn a_criterion_under_a_story_is_that_storys_given_as_the_epics_are() {
    let text = format!(
        "{HEAD}- **AC1** `test`: (ST1) The epic's own.\n\n## Stories\n\n### ST1: The planted story\n\nWhat it does.\n\n\
         - **AC2a** `test`: `pinax q` prints the page,\n  and exits 0.\n- **AC2b** `person`: David reads it.\n\n\
         {READY}{ONE_CONTEXT}"
    );
    let read = read(&text);
    assert_eq!(criterion(&read, "AC1"), "(ST1) The epic's own.");
    assert_eq!(criterion(&read, "AC2a"), "(ST1) `pinax q` prints the page, and exits 0.");
    assert_eq!(criterion(&read, "AC2b"), "(ST1) David reads it.");
    assert_eq!(read["story"]["size"], "XS", "a criterion is no field");
}

#[test]
fn an_open_story_that_says_how_to_build_it_is_a_problem_of_its_epic_and_a_done_one_is_not() {
    for (how, word) in [
        ("Neutral ids live in crates/pinax-meetings.", "`crates/`"),
        ("The parser goes in src/parse.rs.", "`src/`"),
        ("Brain tests to cover: test_fast_series.", "`Brain tests to cover`"),
        ("Also: fixtures: tests/fixtures/golden/series", "`Also: fixtures`"),
    ] {
        let text = planted("- **AC1** `test`: (ST1) It works.\n", &format!("{how}\n\n{READY}{ONE_CONTEXT}"));
        let why = not_ready(&text, &["EP9", "--story", "ST1"]);
        assert!(
            why.iter().any(|w| w.contains("story ST1 says how to build it") && w.contains(word) && w.contains("D-028")),
            "{how}: {why:?}"
        );
        let done = text.replace("- **Status**: open", "- **Status**: done");
        let read = epic(&done, &["EP9", "--story", "ST1"]).code(1).json();
        let why = read["not_ready"].as_array().cloned().unwrap_or_default();
        assert!(!why.iter().any(|w| w.as_str().unwrap_or("").contains("says how to build it")), "{why:?}");
    }
}
