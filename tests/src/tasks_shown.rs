use crate::workload::{build_clean_store, page, project};
use crate::{
    Client, Sandbox, Serving, evidence_page, fm, meeting_with, path_of_meeting, review_page, series_page, task,
};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

pub const PAT: &str = "resources/pat-doe.md";

pub const SAM: &str = "resources/sam-roe.md";

pub const DOCK: &str = "goals/dock.md";

pub const BERTH: &str = "projects/berth.md";

pub const YARD: &str = "areas/yard.md";

pub const BELLS: &str = "projects/bells.md";

pub const OLD: &str = "projects/old.md";

pub const SERIES: &str = "n-abc123";

pub const REVIEW: &str = "n-abc202";

pub const EVIDENCE: &str = "n-abc203";

pub const JUDGED: &str = "Pat told in private";

pub const PRAISED: &str = "Praise kept apart";

pub const MINE: [&str; 2] = ["they-wait", "pat-doe"];

pub const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

pub const LEASE: &str = "Renew the lease";

pub const KEYS: &str = "Return the keys";

pub const NOTES: &str = "Send the notes";

pub const PLAN: &str = "Write the plan";

pub const TRAIN: &str = "Book the train";

pub const DRILL: &str = "Lend the drill";

pub const CRANE: &str = "Get the crane";

pub const SAILS: &str = "Ask about sails";

pub const ROPE: &str = "Buy the rope";

pub const GATE: &str = "Oil the gate";

pub const YEAR: &str = "Speak of the year";

pub const CREW: &str = "Tell the crew";

pub fn id(n: u32) -> String {
    format!("{n:08x}-1111-4111-8111-111111111111")
}

pub fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

pub struct Task(pub Value);

pub fn open(n: u32, text: &str, tags: &[&str], created: &str) -> Task {
    let mut task = task(&id(n), n, tags, "");
    task["summary"] = json!(text);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task["priority"] = json!("");
    Task(task)
}

impl Task {
    pub fn with(mut self, key: &str, value: &str) -> Task {
        self.0[key] = json!(value);
        self
    }

    pub fn due(self, day: &str) -> Task {
        self.with("due", &format!("{day}T00:00:00Z"))
    }

    pub fn finished(self, at: &str) -> Task {
        self.with("resolved", at)
    }
}

pub fn all(tasks: impl IntoIterator<Item = Task>) -> Value {
    tasks.into_iter().map(|task| task.0).collect()
}

pub fn build_the_pages(s: &Sandbox) {
    build_clean_store(s);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.write("pinax.toml", TAGS);
    s.write("resources/kestrel.md", &fm("Kestrel Legal", "resource", "active", &["org"], ""));
    s.write(PAT, &fm("Pat Doe", "resource", "active", &["person"], "parent: \"[[kestrel]]\"\n"));
    s.write(SAM, &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write(YARD, &page("The yard", "area", "active", "2026-12-01", &[]));
    s.write(DOCK, &page("A dock that lasts", "goal", "active", "2026-12-01", &[("parent", "[[yard]]")]));
    s.write(BERTH, &project("Berth data feed", &[("parent", "[[dock]]")]));
    s.write(BELLS, &page("The bells", "initiative", "active", "2026-12-01", &[]));
    s.write(OLD, &page("The old quay", "project", "done", "2026-12-01", &[("parent", "[[dock]]")]));
    s.write(&format!("resources/{SERIES}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    let said = format!("Send the notes ({})", short(&id(3)));
    s.write(&path_of_meeting(SERIES, "2026-12-02"), &meeting_with(SERIES, "2026-12-02", "done", &[], &[&said]));
    let review = review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", "");
    s.write(&format!("resources/{REVIEW}.md"), &review.replace("title: Review", &format!("title: {JUDGED}")));
    let line = format!("- 2026-12-05 — told the crew ({})", short(&id(14)));
    let evidence = evidence_page(Some("pat-doe"), &[&line]);
    let evidence = evidence.replace("title: Evidence", &format!("title: {PRAISED}\ndate: 2026-12-05"));
    s.write(&format!("resources/{EVIDENCE}.md"), &evidence);
    s.commit_on("2026-12-02", "the pages");
}

pub fn pages() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("pages of tasks", build_the_pages);
    s
}

pub fn some_of_each() -> Vec<Task> {
    let judged =
        format!("Said in [[{REVIEW}|the talk]] and in [the praise](/resources/{EVIDENCE}.md), after [[berth]].");
    vec![
        open(1, LEASE, &[], "2026-12-01").due("2026-12-05"),
        open(2, KEYS, &THEIRS, "2026-12-06").due("2026-12-07"),
        open(3, NOTES, &MINE, "2026-12-02"),
        open(4, PLAN, &MINE, "2026-11-20").due("2027-01-05"),
        open(5, TRAIN, &[], "2026-12-01").due("2026-12-20"),
        open(6, "Pay the pilot", &MINE, "2026-12-07").due("2026-12-09"),
        open(7, DRILL, &["they-wait", "sam-roe"], "2026-12-07").with("project", "berth"),
        open(8, "Both ways", &["they-wait", "i-wait", "pat-doe"], "2026-12-08"),
        open(9, CRANE, &THEIRS, "2026-11-01"),
        open(10, SAILS, &["pat-doe"], "2026-12-01"),
        open(11, ROPE, &[], "2026-12-03"),
        open(12, GATE, &[], "2026-12-09").with("project", "dock"),
        open(13, YEAR, &["pat-doe"], "2026-12-04").with("project", REVIEW).with("notes", &judged),
        open(14, CREW, &["pat-doe"], "2026-12-05"),
        open(15, "Thank them", &["they-wait"], "2026-12-08"),
    ]
}

pub fn stocked() -> Sandbox {
    let s = pages();
    s.tasks(&all(some_of_each()));
    s
}

pub fn text(of: &Value) -> Option<String> {
    of.as_str().map(str::to_owned)
}

#[track_caller]
pub fn at(client: &mut Client, web: &Serving<'_>, path: &str, title: &str) {
    client.goto(&format!("{}{path}", web.origin()));
    client.offers("heading", title);
}
