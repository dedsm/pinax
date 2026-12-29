use crate::{Sandbox, evidence_page, fm, meeting_with, path_of_meeting, review_page, series_page, task};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const PAT: &str = "resources/pat-doe.md";

pub const ONE: &str = "n-abc123";

pub const GROUP: &str = "n-abc124";

pub const SUMMARY: &str = "Runs the crane crew.";

pub const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

pub const SAM: &str = "resources/sam-roe.md";

pub const ROUTE: &str = "projects/route.md";

pub const MINE: [&str; 2] = ["they-wait", "pat-doe"];

pub const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

pub fn person(name: &str, extra: &str) -> String {
    fm(name, "resource", "active", &["person"], &format!("summary: {SUMMARY}\n{extra}"))
}

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    build_store(&s);
    s
}

pub fn build_store(s: &Sandbox) {
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
}

pub fn meets(s: &Sandbox, sid: &str, title: &str, with: &[&str]) {
    s.write(&format!("resources/{sid}.md"), &series_page(title, with, ""));
}

pub fn meeting(s: &Sandbox, sid: &str, date: &str, status: &str, topics: &[&str], decisions: &[&str]) {
    s.write(&path_of_meeting(sid, date), &meeting_with(sid, date, status, topics, decisions));
}

pub fn held(s: &Sandbox, sid: &str, date: &str, topics: &[&str], decisions: &[&str]) {
    meeting(s, sid, date, "done", topics, decisions);
}

pub fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

pub const OF_THE_GROUP: &str =
    "Next meeting, in 2 days 11 December Harbour weekly The rota The fuel dock Winter hours The buoys 2 more Add";

pub fn of_the_group(s: &Sandbox) -> String {
    let topics =
        ["The rota", "↩ 2026-12-02#abc123 — The fuel dock", "Winter hours", "The buoys", "The ferry", "The bell"];
    meeting(s, GROUP, "2026-12-11", "planned", &topics, &[]);
    let path = path_of_meeting(GROUP, "2026-12-11");
    s.write(&path, &s.read(&path).replace("- [ ] The rota", "- [ ] ~~Dropped~~\n- [x] Talked through\n- [ ] The rota"));
    path
}

pub const NESTED: [&str; 2] = [
    "Two ships a week <!-- ask\n  Sam --> at most\n  - only from January\n\n  ```\n  ring twice\n  ```\n\n  So said the port.",
    "Go by `sea <!-- x -->`",
];

pub fn talked(s: &Sandbox) {
    let topics = ["Tides", "Time off", "Who learns the crane"];
    let decisions = ["Ostrand waits for [[route]],\n  and so does the crew", "Pat is away until 4 January"];
    held(s, ONE, "2026-12-02", &topics, &decisions);
    let path = path_of_meeting(ONE, "2026-12-02");
    s.write(&path, &s.read(&path).replace("- [ ] Tides", "- [ ] ~~Dropped~~\n- [x] Tides"));
}

pub fn known(is_reviewed: bool) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    let mut tasks = vec![owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")];
    if is_reviewed {
        s.built_once("one with a review", |s| build_known(s, true));
        tasks.push(owed(2, "Finish [[n-abc127]] for Pat", &["they-wait", "pat-doe"], "2026-11-01"));
    } else {
        build_known(&s, false);
    }
    s.write("pinax.toml", TAGS);
    s.tasks(&json!(tasks));
    s
}

pub fn build_known(s: &Sandbox, is_reviewed: bool) {
    build_store(s);
    let cycle = if is_reviewed { "review_cycle: 6m\nreview_anchor: 2026-12-20\n" } else { "" };
    s.write(PAT, &(person("Pat Doe", cycle) + "\n## Context\n\nLikes tea.\n"));
    meets(s, ONE, "Pat and me", &["pat-doe"]);
    held(s, ONE, "2026-12-02", &["Tides"], &["Go by sea"]);
    let day = path_of_meeting(ONE, "2026-12-09");
    meeting(s, ONE, "2026-12-09", "planned", &["The rota"], &[]);
    let meeting = day.trim_end_matches(".md");
    let mut log = format!("# Log\n\n- 2026-12-05 — met [[pat-doe]], [[{ONE}]] and [[{meeting}]]\n");
    s.write("log.md", &log);
    s.git_init();
    s.commit_on("2026-12-05", "all but the review");
    if is_reviewed {
        let links = format!("\nSecret words of [[pat-doe]], [[{ONE}]] and [[{meeting}]].\n");
        let review =
            fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
        s.write("resources/n-abc127.md", &(review + &links));
        let line = format!("- 2026-12-02 — secret words, [[{meeting}]] and [[{ONE}]]");
        s.write("resources/n-abc128.md", &evidence_page(Some("pat-doe"), &[&line]));
        log += &format!("- 2026-12-07 — [[n-abc127]] of [[pat-doe]] begun after [[{meeting}]] of [[{ONE}]]\n");
        log += &format!(
            "- 2026-12-06 — [[pat-doe]], [[{ONE}]] and [[{meeting}]]: a line in [[resources/n-abc128|the notes]]\n"
        );
    }
    s.write("log.md", &log);
    s.commit_on("2026-12-07", "the review");
}

pub fn names_it(s: &Sandbox) {
    s.write(PAT, &s.read(PAT).replace("Likes tea.", "Likes tea, says [[n-abc127]]."));
    held(s, ONE, "2026-12-02", &["Go over [[n-abc127]]", "Tides"], &["As [[resources/n-abc128|noted]]", "Go by sea"]);
    meeting(s, ONE, "2026-12-09", "planned", &["The rota", "What [[n-abc127]] says"], &[]);
}

pub const REVIEW: &str = "resources/n-abc130.md";

pub fn review(due: &str, status: &str) -> String {
    let body = "\n## Assessment\n\nLeads in secret.\n\n## Outcome\n\nA secret raise.\n";
    review_page(due, status, Some("pat-doe"), "2026-01-02", body).replace("Review", "Pat in private")
}
