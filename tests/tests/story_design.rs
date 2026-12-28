use pinax_spec::{Run, Sandbox, checkout};
use serde_json::{Value, json};

const EPIC: &str = "docs/design/epics/ep9-planted.md";

const PICTURES: &str = "docs/design/web-app";

const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

const APPROVED: &str = "- **Design**: day-light-wide.png, day-dark-narrow.png, approved 2026-12-24\n";

fn epic(status: &str, contexts: &str, design: &str) -> String {
    format!(
        "# EP9: A planted epic\n\n## When it is done\n\nThe reader reads it.\n\n## Acceptance criteria\n\n\
         - **AC1** `check`: (ST1) One line.\n\n## Stories\n\n### ST1: The planted story\n\nWhat it does.\n\n\
         - **Size**: XS\n- **Status**: {status}\n- **Depends on**: nothing\n- **Open decisions**: none\n- **Agreed**: 2026-12-28, D-081\n\
         - **Done when**: `scripts/dev check`\n- **Contexts**: {contexts}\n{design}"
    )
}

fn planted(text: &str) -> Sandbox {
    let s = Sandbox::new();
    s.write(TABLE, &std::fs::read_to_string(checkout().join(TABLE)).expect("the declaration's table"));
    for picture in ["day-light-wide.png", "day-dark-narrow.png"] {
        s.write(&format!("{PICTURES}/{picture}"), "a picture");
    }
    s.write(&format!("{PICTURES}/guide.md"), "# The guide\n");
    s.write(EPIC, text);
    s
}

fn reader(s: &Sandbox, args: &[&str]) -> Run {
    s.tool_in(&pinax_spec::xtask(), &s.store(), &[&["epic"][..], args].concat())
}

#[track_caller]
fn problems(s: &Sandbox, extra: &[&str]) -> Vec<String> {
    let said = reader(s, &[&["problems"][..], extra].concat()).ok().json();
    let all = said["problems"].as_array().expect("the problems").clone();
    all.iter().map(|problem| problem["problem"].as_str().expect("its words").to_owned()).collect()
}

#[track_caller]
fn design(status: &str, contexts: &str, field: &str) -> Value {
    let s = planted(&epic(status, contexts, field));
    assert_eq!(problems(&s, &[]), Vec::<String>::new(), "{field}");
    let run = reader(&s, &["EP9", "--story", "ST1"]).code(i32::from(status == "done"));
    run.json()["story"]["design"].clone()
}

#[test]
fn ac127a_a_story_gives_its_approved_pictures_or_why_it_has_none() {
    let pictures = ["day-light-wide.png", "day-dark-narrow.png"].map(|picture| format!("{PICTURES}/{picture}"));
    let approved = json!({"pictures": pictures, "approved": "2026-12-24", "none": null});
    for (contexts, field) in [
        ("Web", APPROVED),
        ("Pages; Web", "- **Design**: `day-light-wide.png`,\n  `day-dark-narrow.png`, approved 2026-12-24.\n"),
        ("Pages", APPROVED),
    ] {
        assert_eq!(design("open", contexts, field), approved, "{contexts}: {field}");
    }
    let none = json!({"pictures": [], "approved": null, "none": "only what the server logs changes: no eye sees it"});
    let field = "- **Design**: none: only what the server logs changes: no eye sees it\n";
    assert_eq!(design("open", "Web", field), none);
}

#[test]
fn ac127a_only_an_open_story_of_the_web_needs_the_field() {
    assert_eq!(design("open", "Pages", ""), Value::Null);
    assert_eq!(design("done", "Web", ""), Value::Null);
    let gone = "- **Design**: harbour-light-wide.png, approved 2026-12-24\n";
    assert_eq!(problems(&planted(&epic("done", "Web", gone)), &[]), Vec::<String>::new(), "a done story's is history");
    let s = planted(&epic("open", "Pages; Web", ""));
    let said = problems(&s, &[]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(["ST1", "Design", "Web"].iter().all(|word| said[0].contains(word)), "{said:?}");
    let screens = problems(&planted(&epic("open", "Web app (the browser's side)", "")), &[]);
    assert!(screens.len() == 1 && screens[0].contains("Design"), "the browser's side alone: {screens:?}");
    let blocked = reader(&s, &["EP9", "--story", "ST1"]).code(1).json();
    assert!(blocked["not_ready"][0].as_str().is_some_and(|why| why.contains("Design")), "{blocked:#}");
}

#[test]
fn ac127a_a_design_that_shows_no_approved_picture_is_a_problem_of_its_epic() {
    for (field, names) in [
        ("day-light-wide.png, harbour-light-wide.png, approved 2026-12-24", "harbour-light-wide.png"),
        ("guide.md, approved 2026-12-24", "guide.md"),
        ("../web-app/day-light-wide.png, approved 2026-12-24", "../web-app/day-light-wide.png"),
        ("day-light-wide.png", "approved"),
        ("day-light-wide.png, approved", "approved"),
        ("day-light-wide.png, approved 2026-02-30", "2026-02-30"),
        ("day-light-wide.png, approved yesterday", "yesterday"),
        ("approved 2026-12-24", "picture"),
        ("none", "reason"),
        ("none:", "reason"),
        ("none: .", "reason"),
        ("", "Design"),
    ] {
        for contexts in ["Web", "Pages"] {
            let s = planted(&epic("open", contexts, &format!("- **Design**: {field}\n")));
            let said = problems(&s, &[]);
            assert_eq!(said.len(), 1, "{contexts}: {field:?}: {said:?}");
            assert!(said[0].contains("ST1") && said[0].contains(names), "{contexts}: {field:?}: {said:?}");
        }
    }
}

#[test]
fn ac127a_at_a_revision_a_picture_is_looked_for_as_that_commit_holds_it() {
    let s = planted(&epic("open", "Web", APPROVED));
    let picture = s.store().join(PICTURES).join("day-dark-narrow.png");
    s.git(&["init", "-q", "-b", "main"]).set_up();
    s.git(&["add", "."]).set_up();
    s.git(&["commit", "-q", "-m", "with its pictures"]).set_up();
    std::fs::remove_file(&picture).expect("a picture removed");
    let missing = problems(&s, &[]);
    assert!(missing.len() == 1 && missing[0].contains("day-dark-narrow.png"), "{missing:?}");
    assert_eq!(problems(&s, &["--at", "HEAD"]), Vec::<String>::new());
    s.git(&["commit", "-q", "-a", "-m", "without one"]).set_up();
    std::fs::write(&picture, "a picture").expect("a picture put back");
    assert_eq!(problems(&s, &[]), Vec::<String>::new());
    assert_eq!(problems(&s, &["--at", "HEAD"]), missing);
}
