use crate::workload::{page, project};
use crate::{Sandbox, fm, meeting_with, task};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const TODAY: &str = "Wednesday 9 December";

pub const LATE: &str = "Late";

pub const SOON: &str = "Soon";

pub const FOCUS: &str = "In focus";

pub const TIME: &str = "If there is time";

pub const WAITING: &str = "Waiting and blocked";

pub const ALSO: &str = "Also open";

pub const COMING: &str = "Coming up";

pub const NOTHING: &str = "Nothing needs you today";

pub const OWED: &str = "[tasks]\nowed_tag = \"they-wait\"\n";

pub fn quiet() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

pub fn owed(uuid: u32, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), uuid, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

pub fn with_milestone(page: String, date: &str, text: &str) -> String {
    format!("{page}\n## Milestones\n\n- [ ] {date} — {text}\n")
}

pub fn person(s: &Sandbox, slug: &str, name: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(name, "resource", "active", &["person"], ""));
}

pub fn meets(s: &Sandbox, sid: &str, title: &str, with: &[&str], date: &str, topics: &[&str]) {
    s.series(sid, title, with);
    s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, "planned", topics, &[]));
}

pub fn grouped(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 2\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nowed_alert_days = 3\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06")]));
    s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-16")]));
    s.write("projects/s2.md", &project("Fix the roof", &[("due", "2026-12-17")]));
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "the outline")]));
    s.write("projects/f2.md", &project("Tune the piano", &[("attention", "focus")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-02"),
        owed(2, "Lend the drill", &["they-wait", "ines"], "2026-12-07"),
    ]));
}

pub fn outside(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 1\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("due", "2026-12-20")]));
    for (slug, title) in [("b2", "Sweep the yard"), ("b3", "Mend the gate"), ("b4", "Oil the door")] {
        s.write(&format!("projects/{slug}.md"), &page(title, "project", "blocked", "2026-12-01", &[]));
    }
    s.tasks(&json!([
        owed(1, "Get the keys back", &["i-wait", "ines"], "2026-12-07"),
        owed(2, "Swap the drills", &["they-wait", "i-wait", "ines"], "2026-12-08"),
    ]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    s.write("projects/q2.md", &page("Learn to row", "project", "active", "2026-11-01", &[]));
    s.write("projects/p1.md", &page("Build a shed", "project", "planned", "2026-12-01", &[]));
    s.write("projects/p2.md", &page("Archive the maps", "project", "planned", "2026-12-01", &[]));
    s.write(
        "goals/g1.md",
        &page("Cross the Alps", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-03-01")]),
    );
    s.write("projects/u1.md", &project("Sort the photos", &[("due", "2027-02-01")]));
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-19\n"));
    meets(s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-10", &[]);
}

pub fn coming(s: &Sandbox) {
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    person(s, "ines", "Ines Carvalho");
    s.write(
        "resources/noor.md",
        &fm("Noor Haddad", "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2027-01-05\n"),
    );
    person(s, "ravi", "Ravi Menon");
    meets(s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    meets(s, "n-abc124", "Port managers", &["ines", "ravi"], "2026-12-16", &[]);
    s.series("n-abc125", "Platform leads", &["ines", "ravi"]);
    s.meeting("n-abc125", "2026-12-08");
    s.write(
        "resources/n-abc126.md",
        &fm(
            "Review of Ravi Menon",
            "resource",
            "planned",
            &["perf-review"],
            "due: 2026-12-23\nsubject: \"[[ravi]]\"\n",
        ),
    );
    s.write("projects/a.md", &project("Agree the number", &[("due", "2026-12-30")]));
    s.write("projects/m.md", &with_milestone(project("Route planner", &[]), "2027-01-12", "Port sign-off"));
    s.write(
        "goals/g.md",
        &page("Cut delays", "goal", "active", "2026-12-01", &[("horizon", "half"), ("due", "2027-01-29")]),
    );
    let mut booked = owed(1, "Book a room", &[], "2026-12-07");
    booked["due"] = json!("2027-01-20T10:00:00Z");
    s.tasks(&json!([booked]));
}

pub fn text(value: &Value) -> Option<&str> {
    value.as_str()
}

pub fn worded(row: &Value) -> String {
    let flags = list(&row["flags"]).iter().map(|flag| &flag["said"]);
    let words = [&row["title"]].into_iter().chain(flags).chain([&row["line"], &row["at"]["said"]]);
    words.filter_map(text).collect::<Vec<_>>().join(" | ")
}

pub fn dated(date: &Value) -> String {
    let entries = list(&date["entries"]).iter().flat_map(|entry| [&entry["title"], &entry["line"]]);
    let words = [&date["weekday"], &date["day"], &date["month"]].into_iter().chain(entries);
    words.filter_map(text).collect::<Vec<_>>().join(" | ")
}

pub fn all_groups(day: &Value) -> impl Iterator<Item = &Value> {
    list(&day["groups"]).iter().chain(list(&day["lists"]))
}

pub fn with_due(s: &Sandbox, pages: &[(&str, &str)]) {
    for (title, due) in pages {
        s.write(&format!("projects/{}.md", title.to_lowercase().replace(' ', "-")), &project(title, &[("due", due)]));
    }
}

pub fn no_pick(s: &Sandbox) {
    s.write("projects/a.md", &page("Alpha", "project", "active", "2026-12-08", &[("attention", "focus")]));
}

pub fn token(doc: &Value, key: &str) -> [String; 2] {
    let token = list(&doc["tokens"]).iter().find(|token| token["key"] == key);
    let token = token.unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"]));
    ["detail", "remedy"].map(|part| token[part].as_str().expect("a text").replace('`', ""))
}
