use crate::workload::{clean_store, page, project};
use crate::{Sandbox, evidence_page, fm, meeting_with, review_page, series_page, task};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const PAT: &str = "resources/pat-doe.md";

pub const FIRST: &str = "resources/n-abc201.md";

pub const LAST: &str = "resources/n-abc202.md";

pub const NEXT: &str = "resources/n-abc203.md";

pub const SAVED: &str = "resources/n-abc210.md";

pub const ONE: &str = "n-abc123";

pub const JUDGED: &str = "What is judged";

pub const EVIDENCE: &str = "Evidence";

pub const ASSESSMENT: &str = "Your assessment";

pub const OUTCOME: &str = "Outcome";

pub const YOU_SAVED: &str = "What you saved";

pub const TALKS: &str = "1:1s held";

pub const KEPT: &str = "Promises you kept";

pub const WORK: &str = "Work started or finished";

pub const PAST_WORK: &str = "From the history of that work";

pub const LATE: &str = "Promises that are late";

pub const TO_WRITE: &str = "Your assessment is still to be written.";

pub const BEGUN: &str = "Your assessment has begun. The outcome comes after the talk.";

pub const BLANK: &str = "\n## What is judged\n\n## Assessment\n\n## Evidence\n\n## Outcome\n";

pub const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

pub fn person(name: &str, extra: &str) -> String {
    fm(name, "resource", "active", &["person"], extra)
}

pub fn store() -> Sandbox {
    let s = clean_store(NOW);
    s.write("pinax.toml", TAGS);
    s.write("areas/crew.md", &page("The crew", "area", "active", "2026-12-01", &[]));
    s.write(PAT, &person("Pat Doe", "parent: \"[[crew]]\"\n"));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
    s
}

pub fn saved(lines: &[&str]) -> String {
    evidence_page(Some("pat-doe"), lines).replace("created: 2026-12-01", "created: 2025-07-01")
}

pub fn of_pat(due: &str, status: &str, body: &str) -> String {
    review_page(due, status, Some("pat-doe"), "2026-06-01", body).replace("Review", "Pat judged")
}

pub fn reviewed(s: &Sandbox) {
    s.write(SAVED, &saved(&["- 2026-12-02 — shipped the memo"]));
    s.write(FIRST, &of_pat("2026-01-20", "done", "\n## Outcome\n\nStays a mate.\n"));
    s.write(LAST, &of_pat("2026-07-20", "done", "\n## Outcome\n\nMade a captain.\n"));
    s.write(NEXT, &of_pat("2026-12-22", "planned", BLANK));
}

pub fn text(of: &Value) -> String {
    of.as_str().expect("a text").to_owned()
}

pub fn list(of: &Value) -> &Vec<Value> {
    of.as_array().unwrap_or_else(|| panic!("no list: {of}"))
}

#[track_caller]
pub fn tells_none(told: &str, untold: &[&str]) {
    for words in untold {
        assert!(!told.contains(words), "{words:?} is told: {told}");
    }
}

pub fn of_mine(due: &str) -> String {
    review_page(due, "planned", None, "2026-08-01", BLANK).replace("example-area", "crew")
}

pub fn many() -> Sandbox {
    let s = store();
    reviewed(&s);
    s.write("pinax.toml", &format!("{TAGS}[reviews]\ncycle = \"6m\"\nanchor = 2026-12-15\n"));
    let sam = review_page("2026-12-05", "planned", Some("sam-roe"), "2026-11-01", "\nSecretly judged.\n");
    s.write("resources/n-abc204.md", &sam);
    let cycle = |anchor: &str| format!("review_cycle: 6m\nreview_anchor: {anchor}\n");
    s.write("resources/ada-lind.md", &person("Ada Lind", &cycle("2026-12-23")));
    s.write("resources/kim-berg.md", &person("Kim Berg", &cycle("2026-12-24")));
    s.write("resources/my-spring.md", &review_page("2026-04-10", "archived", None, "2026-03-01", ""));
    s
}

pub fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

pub fn kept(uuid: u8, summary: &str, tags: &[&str], resolved: &str) -> Value {
    let mut task = owed(uuid, summary, tags, "2026-07-01");
    task["status"] = json!("resolved");
    task["resolved"] = json!(format!("{resolved}T10:00:00Z"));
    task
}

pub fn gathered() -> Sandbox {
    let s = store();
    reviewed(&s);
    s.write("projects/route.md", &project("The route", &[]));
    let mut lines = vec![
        "- 2026-12-02 — shipped the memo — [[route]]".to_owned(),
        "- 2026-12-05 — sat with **Sam** until it held (from [[sam-roe]])".to_owned(),
    ];
    lines.extend((1..=8).rev().map(|n| format!("- 2026-11-{n:02} — line {n}")));
    lines.push("- 2026-07-20 — before it".to_owned());
    s.write(SAVED, &saved(&lines.iter().map(String::as_str).collect::<Vec<_>>()));
    s.write(&format!("resources/{ONE}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    for n in 1..=16 {
        let date = format!("2026-10-{:02}", n + 10);
        let met = meeting_with(ONE, &date, "done", &["What was said"], &[]);
        s.write(&format!("resources/{ONE}/{date}-{ONE}.md"), &met);
    }
    let theirs = ["they-wait", "pat-doe"];
    s.tasks(&json!([
        owed(1, "Ask for a room", &theirs, "2026-12-07"),
        owed(2, "Two names", &["i-wait", "pat-doe"], "2026-12-04"),
        owed(3, "Of someone else", &["they-wait", "sam-roe"], "2026-12-04"),
        owed(4, "Read the chart", &theirs, "2026-12-01"),
        owed(5, "The keys back", &["i-wait", "pat-doe"], "2026-12-08"),
    ]));
    let mut done: Vec<Value> =
        (1..=8).map(|n| kept(10 + n, &format!("Promise {n}"), &theirs, &format!("2026-09-{:02}", n + 10))).collect();
    done.push(kept(30, "Too long ago", &theirs, "2026-07-19"));
    s.resolved(&json!(done));
    s
}
