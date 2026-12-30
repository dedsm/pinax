use pinax_spec::{Run, Sandbox};

const EPICS: &str = "docs/design/epics";

const HEAD: &str = "# EP9: A planted epic\n\n## When it is done\n\nThe reader reads it.\n\n## Acceptance criteria\n\n";

const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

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

fn epic(epic: &str, args: &[&str]) -> Run {
    epics(&[("ep9-planted.md", epic)], args)
}

fn epics(files: &[(&str, &str)], args: &[&str]) -> Run {
    let s = Sandbox::new();
    for (name, text) in files {
        s.write(&format!("{EPICS}/{name}"), text);
    }
    s.write(TABLE, PLANTED_TABLE);
    xtask(&s, &[&["epic"][..], args].concat())
}

fn xtask(s: &Sandbox, args: &[&str]) -> Run {
    s.tool_in(&pinax_spec::xtask(), &s.store(), args)
}

#[track_caller]
fn read(epic_text: &str) -> serde_json::Value {
    epic(epic_text, &["EP9", "--story", "ST1"]).ok().json()
}

fn planted(criteria: &str, fields: &str) -> String {
    format!("{HEAD}{criteria}\n## Stories\n\n### ST1: The planted story\n\nWhat it does.\n\n{fields}")
}

const READY: &str = "- **Size**: XS\n- **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                     - **Agreed**: 2026-12-28, D-081\n- **Done when**: `scripts/dev check`\n";

const AGREED: &str = "- **Agreed**: 2026-12-28, D-081\n";

const ONE_CONTEXT: &str = "- **Contexts**: Pages\n";

const ONE_FILE: &str = "- **Files**:\n    - `xtask/src/main.rs` — what changes\n";

#[track_caller]
fn criterion<'a>(read: &'a serde_json::Value, label: &str) -> &'a str {
    let all = read["criteria"].as_array().expect("criteria");
    let c = all.iter().find(|c| c["label"] == label).unwrap_or_else(|| panic!("no criterion {label} in {all:?}"));
    c["text"].as_str().expect("a criterion's text")
}

#[track_caller]
fn strings<'a>(read: &'a serde_json::Value, key: &str) -> Vec<&'a str> {
    let all =
        read["story"][key].as_array().unwrap_or_else(|| panic!("expected the story's {key}: {:#}", read["story"]));
    all.iter().map(|v| v.as_str().unwrap_or_else(|| panic!("a string in {key}: {v}"))).collect()
}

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
         - **Done when**: `scripts/dev test tests/tests/epic.rs` and then\n  `scripts/dev check`\n{AGREED}{ONE_CONTEXT}"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(read["story"]["done_when"], "`scripts/dev test tests/tests/epic.rs` and then `scripts/dev check`");
}

#[test]
fn a_story_gives_its_contexts_and_its_commands_in_place_of_files() {
    let fields = format!(
        "{READY}- **Contexts**: Pages; Attention (day, health, review); Command line (composition root)\n\
         - **Commands**: `pinax q`, `pinax links --to`\n"
    );
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", &fields));
    assert_eq!(
        strings(&read, "contexts"),
        ["Pages", "Attention (day, health, review)", "Command line (composition root)"],
        "the names its Contexts line gives, a comma inside one"
    );
    assert_eq!(strings(&read, "commands"), ["q", "links"], "the verbs its Commands line names");
    assert_eq!(read["not_ready"], serde_json::Value::Null, "no problem: {read:#}");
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
         {AGREED}{ONE_CONTEXT}"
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
    let sized = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{fields}{AGREED}{ONE_CONTEXT}")));
    assert_eq!(sized["story"]["size"], "M");
    assert_eq!(
        sized["story"]["size_reason"],
        "one command and its contract, which a split would leave unseen through pinax"
    );
    let bare = read(&planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}")));
    assert_eq!(bare["story"]["size"], "XS");
    assert_eq!(bare["story"]["size_reason"], serde_json::Value::Null, "a size with no reason has none");
}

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

#[test]
fn a_story_gives_its_risk_with_its_reason_its_done_commands_and_its_status() {
    let fields = "- **Size**: M: one command and its contract\n\
                  - **Risk**: medium: it changes a command people\n  rely on: the store's selection\n\
                  - **Status**: open\n- **Depends on**: nothing\n- **Open decisions**: none\n\
                  - **Done when**: `scripts/dev test tests/tests/a.rs && scripts/dev check`, then\n  \
                  `scripts/dev check --nix`; the prose between them, `` is no command\n- **Contexts**: Pages\n\
                  - **Agreed**: 2026-12-28, D-081\n";
    let read = read(&planted("- **AC1** `check`: (ST1) One line.\n", fields));
    assert_eq!(read["story"]["size"], "M");
    assert_eq!(read["story"]["size_reason"], "one command and its contract");
    assert_eq!(read["story"]["risk"], "medium", "the risk's level, before the colon");
    assert_eq!(
        read["story"]["risk_reason"], "it changes a command people rely on: the store's selection",
        "the reason after the first colon, its wrapped line joined"
    );
    assert_eq!(read["story"]["status"], "open");
    assert_eq!(read["story"]["section"], serde_json::json!({ "start": 13, "end": 26 }), "{read:#}");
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
         - **AC2a** `test`: `pinax q` prints the page,\n  and exits 0.\n- **AC2b** `person`: the owner reads it.\n\n\
         {READY}{ONE_CONTEXT}"
    );
    let read = read(&text);
    assert_eq!(criterion(&read, "AC1"), "(ST1) The epic's own.");
    assert_eq!(criterion(&read, "AC2a"), "(ST1) `pinax q` prints the page, and exits 0.");
    assert_eq!(criterion(&read, "AC2b"), "(ST1) the owner reads it.");
    assert_eq!(read["story"]["size"], "XS", "a criterion is no field");
}

#[test]
fn an_open_story_that_says_how_to_build_it_is_a_problem_of_its_epic_and_a_done_one_is_not() {
    for (how, word) in [
        ("Neutral ids live in crates/pinax-meetings.", "`crates/`"),
        ("The parser goes in src/parse.rs.", "`src/`"),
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

#[test]
fn ac124f_epic_problems_lists_the_problems_of_every_epic_in_the_tree_or_at_a_revision() {
    let one = "- **AC1** `check`: (ST1) One line.\n";
    let sound = planted(one, &format!("{READY}{ONE_CONTEXT}"));
    let how_to = sound
        .replace("# EP9:", "# EP8:")
        .replace("### ST1:", "### ST2:")
        .replace("What it does.", "What it does, in `crates/pinax-pages`.");
    let twice = sound.replace("# EP9:", "# EP10:");
    let s = Sandbox::new();
    s.write(TABLE, PLANTED_TABLE);
    s.git(&["init", "-q"]).set_up();
    s.write(&format!("{EPICS}/ep9-planted.md"), &sound);
    s.git(&["add", "-A"]).set_up();
    s.git(&["commit", "-q", "-m", "a sound epic"]).set_up();
    let problems = |args: &[&str]| xtask(&s, &[&["epic", "problems"][..], args].concat()).ok().json();
    assert_eq!(problems(&[]), serde_json::json!({ "problems": [] }), "a sound epic has none, its story ready");

    s.write(&format!("{EPICS}/ep8-planted.md"), &how_to);
    s.write(&format!("{EPICS}/ep10-planted.md"), &twice);
    let read = problems(&[]);
    let all: Vec<[&str; 3]> = read["problems"]
        .as_array()
        .expect("a list of problems")
        .iter()
        .map(|p| ["path", "epic", "problem"].map(|k| p[k].as_str().unwrap_or_else(|| panic!("a problem's {k}: {p}"))))
        .collect();
    assert_eq!(all.len(), 3, "one problem in each epic: {all:?}");
    for (path, epic, problem) in [
        ("ep8-planted.md", "EP8", "story ST2 says how to build it: its section holds `crates/`"),
        ("ep9-planted.md", "EP9", "story ST1 is also held by EP10"),
        ("ep10-planted.md", "EP10", "story ST1 is also held by EP9"),
    ] {
        assert!(
            all.iter().any(|[p, e, said]| *p == format!("{EPICS}/{path}") && *e == epic && said.starts_with(problem)),
            "expected {epic}'s {problem:?}: {all:?}"
        );
    }
    let none = serde_json::json!({ "problems": [] });
    assert_eq!(problems(&["--at", "HEAD"]), none, "the epics as the commit holds them");

    s.git(&["add", "-A"]).set_up();
    s.git(&["commit", "-q", "-m", "the epics broken"]).set_up();
    s.write(&format!("{EPICS}/ep8-planted.md"), &how_to.replace(", in `crates/pinax-pages`", ""));
    s.write(&format!("{EPICS}/ep10-planted.md"), &twice.replace("### ST1:", "### ST3:"));
    assert_eq!(problems(&[]), none, "the tree repaired");
    assert_eq!(problems(&["--at", "HEAD"]), read, "the commit's problems, as the tree had them");
    assert_eq!(problems(&["--at", "HEAD~1"]), none, "and those of the commit before it");
}

#[test]
fn ac150a_epic_stories_gives_every_epic_s_stories_by_their_sections_and_its_criteria_in_the_tree_or_at_a_revision() {
    let one = "- **AC1** `check`: (ST1) One line.\n";
    let ninth = planted(one, &format!("{READY}{ONE_CONTEXT}"));
    let eighth = ninth
        .replace("# EP9:", "# EP8:")
        .replace("(ST1)", "(ST2)")
        .replace("### ST1:", "### ST2:")
        .replace("**Status**: open", "**Status**: done");
    let s = Sandbox::new();
    s.write(TABLE, PLANTED_TABLE);
    s.git(&["init", "-q"]).set_up();
    s.write(&format!("{EPICS}/ep9-planted.md"), &ninth);
    s.git(&["add", "-A"]).set_up();
    s.git(&["commit", "-q", "-m", "an epic"]).set_up();
    let read = |args: &[&str]| xtask(&s, &[&["epic", "stories"][..], args].concat()).ok().json();
    let of = |text: &str, epic: &str, id: &str, status: &str| {
        let start = 1 + text.lines().position(|l| l.starts_with(&format!("### {id}:"))).expect("its heading");
        serde_json::json!({
            "path": format!("{EPICS}/{}-planted.md", epic.to_lowercase()),
            "epic": epic,
            "stories": [{
                "id": id, "title": "The planted story", "status": status, "build": null, "waits": [], "by_hand": [], "owed": [],
                "section": { "start": start, "end": text.trim_end().lines().count() },
            }],
            "criteria": [{ "label": "AC1", "tag": "check", "text": format!("({id}) One line.") }],
        })
    };
    let committed = serde_json::json!({ "epics": [of(&ninth, "EP9", "ST1", "open")] });
    assert_eq!(read(&[]), committed);
    s.write(&format!("{EPICS}/ep8-planted.md"), &eighth);
    assert_eq!(
        read(&[]),
        serde_json::json!({ "epics": [of(&eighth, "EP8", "ST2", "done"), of(&ninth, "EP9", "ST1", "open")] })
    );
    assert_eq!(read(&["--at", "HEAD"]), committed, "the epics as the commit holds them");
    xtask(&s, &["epic", "stories", "--story", "ST1"]).code(2);
}

#[test]
fn ac124f_a_problem_s_key_stays_while_its_words_list_what_changes_elsewhere() {
    let fields = format!("{READY}- **Contexts**: Gardening\n");
    let how = |said: &str| planted("- **AC1** `check`: (ST1) One line.\n", &format!("{said}\n\n{fields}"));
    let s = Sandbox::new();
    let keys = |text: &str, table: &str| -> Vec<String> {
        s.write(TABLE, table);
        s.write(&format!("{EPICS}/ep9-planted.md"), text);
        let read = xtask(&s, &["epic", "problems"]).ok().json();
        let listed = read["problems"].as_array().expect("a list of problems");
        listed.iter().map(|p| p["key"].as_str().unwrap_or_else(|| panic!("a problem's key: {p}")).to_owned()).collect()
    };
    let more = keys(&how("In `crates/pinax-pages`, with `src/lib.rs`."), PLANTED_TABLE);
    let fewer =
        keys(&how("In `crates/pinax-pages`."), &PLANTED_TABLE.replace("Attention (day, health, review)", "Attention"));
    assert_eq!(more.len(), 3, "each word that says how to build it, and the context: {more:?}");
    assert_eq!(fewer.len(), 2, "one word fewer: {fewer:?}");
    assert!(fewer.iter().all(|k| more.contains(k)), "those that stay keep their keys: {more:?} {fewer:?}");
}

#[test]
fn ac178e_epic_problems_refuses_an_open_story_s_old_lines_and_brain_py_in_a_reference() {
    let sound = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{READY}{ONE_CONTEXT}"));
    let read_line = "- **Read**: `docs/design/epics/index.md` — the format, wrapped\n  onto a line under it\n";
    let brain_line = "Brain's behaviour (brain.py lines): 2–4, 7.\n";
    let reference = "\n## Reference\n\nThe old program, brain.py, lines 2 to 4.\n";
    let problems = |text: &str| -> Vec<String> {
        let read = epic(text, &["problems"]).ok().json();
        let all = read["problems"].as_array().expect("a list of problems");
        all.iter().map(|p| p["problem"].as_str().expect("its words").to_string()).collect()
    };
    let with_read = format!("{sound}{read_line}");
    let with_brain = sound.replace("What it does.\n", &format!("What it does.\n\n{brain_line}"));
    for (text, names) in [(&with_read, ["story ST1", "Read"]), (&with_brain, ["story ST1", "Brain's behaviour"])] {
        let said = problems(text);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(names.iter().all(|n| said[0].contains(n)), "{names:?}: {said:?}");
        let done = text.replace("- **Status**: open", "- **Status**: done");
        assert_eq!(problems(&done), Vec::<String>::new(), "a done story's lines are history");
        let blocked = text.replace("- **Status**: open", "- **Status**: blocked");
        assert_eq!(problems(&blocked).len(), 1, "a story not done yet is refused as an open one is");
    }
    let done = sound.replace("- **Status**: open", "- **Status**: done");
    for text in [&sound, &done] {
        let said = problems(&format!("{text}{reference}"));
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("Reference") && said[0].contains("brain.py"), "{said:?}");
    }
    let named = sound.replace("What it does.", "What a `Read` line or a \"Brain's behaviour\" line is, and brain.py.");
    assert_eq!(problems(&named), Vec::<String>::new(), "words about those lines are none of them");
    let before = |lines: &str| sound.replace("## Stories\n", &format!("## Reference\n\n{lines}\n\n## Stories\n"));
    assert_eq!(
        problems(&before("The old program, brain.py.")).len(),
        1,
        "a Reference before the stories, as epics have it"
    );
    let wrapped = before("- **Source**: the old program,\n  brain.py, lines 2 to 4");
    assert_eq!(problems(&wrapped).len(), 1, "on a line an item of the Reference wraps onto");
    let in_a_story = before("The old program.").replace("What it does.", "What brain.py did.");
    assert_eq!(problems(&in_a_story), Vec::<String>::new(), "brain.py in a story, past the end of the Reference");
    let elsewhere = format!("{sound}{}", reference.replace("brain.py, lines 2 to 4", "in Python"));
    assert_eq!(problems(&elsewhere), Vec::<String>::new(), "a Reference that names no brain.py");
}

#[track_caller]
fn agreed_problems(status: &str, field: &str) -> Vec<String> {
    let fields = READY.replace(AGREED, field).replace("**Status**: open", &format!("**Status**: {status}"));
    let text = planted("- **AC1** `check`: (ST1) One line.\n", &format!("{fields}{ONE_CONTEXT}"));
    let read = epic(&text, &["problems"]).ok().json();
    let all = read["problems"].as_array().expect("a list of problems");
    all.iter().map(|p| p["problem"].as_str().expect("its words").to_owned()).collect()
}

#[test]
fn ac210a_a_story_says_the_day_and_what_was_agreed_or_what_it_follows() {
    for said in [
        "2026-12-28, D-081",
        "2026-12-28, D-081; the two repairs are a follow-up of ST206",
        "2026-12-28: a check that a story says\n  what was agreed",
        "follow-up: the count ST206 left wrong",
        "proposal: P107",
    ] {
        assert_eq!(agreed_problems("open", &format!("- **Agreed**: {said}\n")), Vec::<String>::new(), "{said}");
    }
}

#[test]
fn ac210a_an_open_story_with_no_agreement_or_a_day_that_is_none_is_a_problem_of_its_epic_and_a_done_one_is_not() {
    for (field, names) in [
        ("", "Agreed"),
        ("- **Agreed**:\n", "Agreed"),
        ("- **Agreed**: D-081\n", "D-081"),
        ("- **Agreed**: yesterday, D-081\n", "yesterday"),
        ("- **Agreed**: 2026-02-30, D-081\n", "2026-02-30"),
        ("- **Agreed**: 2026-12-281, D-081\n", "2026-12-281"),
        ("- **Agreed**: 2026-12-28\n", "2026-12-28"),
        ("- **Agreed**: 2026-12-28, .\n", "2026-12-28"),
        ("- **Agreed**: follow-up\n", "follow-up"),
        ("- **Agreed**: follow-up:\n", "follow-up"),
        ("- **Agreed**: proposal:\n", "proposal"),
        ("- **Agreed**: proposal: the third one\n", "the third one"),
    ] {
        for status in ["open", "blocked"] {
            let said = agreed_problems(status, field);
            assert_eq!(said.len(), 1, "{status}: {field:?}: {said:?}");
            assert!(["ST1", "Agreed", names].iter().all(|word| said[0].contains(word)), "{field:?}: {said:?}");
        }
        assert_eq!(agreed_problems("done", field), Vec::<String>::new(), "a done story needs none: {field:?}");
    }
    let fields = format!("{}{ONE_CONTEXT}", READY.replace(AGREED, ""));
    let why = not_ready(&planted("- **AC1** `check`: (ST1) One line.\n", &fields), &["EP9", "--story", "ST1"]);
    assert!(why.iter().any(|w| w.contains("ST1") && w.contains("Agreed")), "it is not ready either: {why:?}");
}

#[track_caller]
fn said_of(files: &[(&str, &str)], id: &str) -> serde_json::Value {
    let read = epics(files, &["stories"]).ok().json();
    let all =
        read["epics"].as_array().expect("the epics").iter().flat_map(|e| e["stories"].as_array().expect("stories"));
    all.into_iter().find(|s| s["id"] == id).unwrap_or_else(|| panic!("no {id} in {read:#}")).clone()
}

#[track_caller]
fn problems_of(criteria: &str, status: &str, more: &str) -> Vec<String> {
    let fields = format!("{}{ONE_CONTEXT}{more}", READY.replace("**Status**: open", &format!("**Status**: {status}")));
    let read = epic(&planted(criteria, &fields), &["problems"]).ok().json();
    let all = read["problems"].as_array().expect("a list of problems");
    all.iter().map(|p| p["problem"].as_str().expect("its words").to_owned()).collect()
}

const ONE: &str = "- **AC1** `check`: (ST1) One line.\n";

#[test]
fn ac235k_a_story_gives_the_day_a_person_said_to_build_it() {
    let fields = format!("{READY}{ONE_CONTEXT}");
    let said = format!("{fields}- **Build**: 2026-12-30\n");
    assert_eq!(read(&planted(ONE, &said))["story"]["build"], "2026-12-30");
    assert_eq!(said_of(&[("ep9-planted.md", &planted(ONE, &said))], "ST1")["build"], "2026-12-30");
    assert_eq!(read(&planted(ONE, &fields))["story"]["build"], serde_json::Value::Null, "none said so");
    assert_eq!(problems_of(ONE, "open", ""), Vec::<String>::new(), "a story needs none");
}

#[test]
fn ac235k_a_day_to_build_that_is_none_is_a_problem_of_its_epic() {
    for day in ["soon", "2026-02-30", "2026-12-301", "2026-12-30, the batch", ""] {
        for status in ["open", "done"] {
            let said = problems_of(ONE, status, &format!("- **Build**: {day}\n"));
            assert_eq!(said.len(), 1, "{status} {day:?}: {said:?}");
            assert!(["ST1", "Build", day].iter().all(|word| said[0].contains(word)), "{day:?}: {said:?}");
        }
    }
    assert_eq!(problems_of(ONE, "open", "- **Build**: 2026-12-30\n"), Vec::<String>::new());
}

#[test]
fn ac235l_epic_stories_says_what_each_open_story_waits_for() {
    let first = planted(ONE, &format!("{READY}{ONE_CONTEXT}"));
    let second = |fields: &str| format!("{first}\n### ST2: The second\n\nWhat it does.\n\n{fields}");
    let waits = |fields: &str| {
        let story = said_of(&[("ep9-planted.md", &second(fields))], "ST2");
        story["waits"].as_array().expect("what it waits for").iter().map(|w| w.as_str().unwrap().to_owned()).collect()
    };
    let ready = format!("{READY}{ONE_CONTEXT}");
    assert_eq!(waits(&ready), Vec::<String>::new());
    let one: Vec<String> = waits(&ready.replace("nothing", "ST1"));
    assert_eq!(one.len(), 1, "{one:?}");
    assert!(one[0].contains("ST1"), "{one:?}");
    let two: Vec<String> =
        waits(&ready.replace("nothing", "ST1").replace("decisions**: none", "decisions**: its name"));
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two[1].contains("its name"), "{two:?}");
    let landed = second(&ready.replace("nothing", "ST1")).replacen("**Status**: open", "**Status**: done", 1);
    assert_eq!(said_of(&[("ep9-planted.md", &landed)], "ST2")["waits"], serde_json::json!([]), "what it needs landed");
    let elsewhere = planted(ONE, &ready.replace("nothing", "ST1")).replace("# EP9:", "# EP10:").replace("ST1:", "ST3:");
    let done = first.replace("**Status**: open", "**Status**: done");
    let files = [("ep9-planted.md", done.as_str()), ("ep10-planted.md", &elsewhere)];
    assert_eq!(said_of(&files, "ST3")["waits"], serde_json::json!([]), "what it needs landed in another epic");
    let broken: Vec<String> = waits(READY);
    assert!(broken.iter().any(|w| w.contains("ST2") && w.contains("Contexts")), "its epic's problems: {broken:?}");
    let done: Vec<String> = waits(&ready.replace("nothing", "ST1").replace("**Status**: open", "**Status**: done"));
    assert_eq!(done, Vec::<String>::new(), "a done story waits for nothing");
}

const BY_HAND: &str = "- **AC1** `test`: (ST1) One line.\n- **AC2** `person`: (ST1) Seen on a\n  Mac.\n\
                       - **AC3** `person`: (ST1) Used for a day.\n- **AC4** `person`: (ST7) Another's.\n";

#[track_caller]
fn owed(status: &str, more: &str) -> Vec<(String, String)> {
    let fields = format!("{}{ONE_CONTEXT}{more}", READY.replace("**Status**: open", &format!("**Status**: {status}")));
    let story = said_of(&[("ep9-planted.md", &planted(BY_HAND, &fields))], "ST1");
    let word = |c: &serde_json::Value, key: &str| c[key].as_str().expect("a word").to_owned();
    story["owed"].as_array().expect("the owed").iter().map(|c| (word(c, "label"), word(c, "text"))).collect()
}

fn labels(owed: &[(String, String)]) -> Vec<&str> {
    owed.iter().map(|(label, _)| label.as_str()).collect()
}

#[test]
fn ac235n_a_person_criterion_is_owed_once_its_story_landed_until_it_is_said_to_be_looked_at() {
    const SAID: &str = "- **Build**: 2026-12-30\n";
    assert_eq!(labels(&owed("open", SAID)), Vec::<&str>::new(), "not before it landed");
    let landed = owed("done", SAID);
    assert_eq!(labels(&landed), ["AC2", "AC3"], "those of the story a person checks");
    assert_eq!(landed[0].1, "Seen on a Mac.", "its words, without the story's id");
    let all = said_of(&[("ep9-planted.md", &planted(BY_HAND, &format!("{READY}{ONE_CONTEXT}")))], "ST1");
    assert_eq!(all["by_hand"], serde_json::json!(["AC2", "AC3"]), "each of them, landed or not");
    let one = format!("{SAID}- **Checked**: AC2, 2026-12-31: it opened, with a\n  warning\n");
    assert_eq!(labels(&owed("done", &one)), ["AC3"]);
    let both = format!("{one}- **Checked**: AC3, 2027-01-02: nothing to say\n");
    assert_eq!(labels(&owed("done", &both)), Vec::<&str>::new());
}

#[test]
fn ac235n_a_story_landed_before_any_was_said_to_be_built_owes_only_what_is_named() {
    assert_eq!(labels(&owed("done", "")), Vec::<&str>::new());
    assert_eq!(labels(&owed("done", "- **Owed**: AC3\n")), ["AC3"]);
    assert_eq!(labels(&owed("done", "- **Owed**: AC2, AC3\n")), ["AC2", "AC3"]);
    assert_eq!(labels(&owed("done", "- **Owed**: AC2\n- **Owed**: AC3\n")), ["AC2", "AC3"], "named one by one");
    assert_eq!(labels(&owed("done", "- **Owed**: AC2, AC3\n- **Checked**: AC3, 2026-12-31: seen\n")), ["AC2"]);
}

#[test]
fn ac235n_a_look_that_names_no_criterion_of_the_story_or_no_day_or_no_outcome_is_a_problem_of_its_epic() {
    for (line, names) in [
        ("- **Checked**: AC2, soon: it opened\n", "soon"),
        ("- **Checked**: AC2, 2026-12-31\n", "AC2"),
        ("- **Checked**: AC1, 2026-12-31: it opened\n", "AC1"),
        ("- **Checked**: AC4, 2026-12-31: it opened\n", "AC4"),
        ("- **Checked**: it opened\n", "it opened"),
        ("- **Owed**: AC9\n", "AC9"),
    ] {
        let said = problems_of(BY_HAND, "done", line);
        assert_eq!(said.len(), 1, "{line:?}: {said:?}");
        assert!(["ST1", names].iter().all(|word| said[0].contains(word)), "{line:?}: {said:?}");
    }
    let good = "- **Owed**: AC3\n- **Checked**: AC2, 2026-12-31: it opened: with a warning\n";
    assert_eq!(problems_of(BY_HAND, "done", good), Vec::<String>::new());
}
