use crate::changing::{UNDO, done};
use crate::sheets::{Sheet, words};
use crate::waiting::{self, Part, Reading, leaves};
use crate::work_changed::PAT;
use crate::{Asking, Client, Sandbox, Serving, dated, evidence_page, fm, path_of_meeting, series_page, task};
use serde_json::{Value, json};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const THE_DAY: &str = "Wednesday 9 December";

pub const ONE: &str = "n-abc123";

pub const GROUP: &str = "n-abc124";

pub const SAM: &str = "resources/sam-roe.md";

pub const SERIES: &str = "resources/n-abc123.md";

pub const HARBOUR: &str = "resources/n-abc124.md";

pub const TITLE: &str = "1:1 with Pat";

pub const LAST: &str = "2026-12-02";

pub const TODAY: &str = "2026-12-09";

pub const AHEAD: &str = "2026-12-16";

pub const TOPICS: &str = "To talk about";

pub const TALKED: &str = "What you talked about";

pub const DECIDED: &str = "What you decided";

pub const NOTES: &str = "Notes";

pub const ADD: &str = "Add";

pub const DIALOG: &str = "document.querySelector('[role=dialog]')";

pub const NOTES_BOX: &str = "[...document.querySelectorAll('main textarea')].find((at) => at.checkVisibility())";

pub const CLOSE: &str = "Close the meeting";

pub const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

pub const EMPTY: &str = "\n## Topics\n\n## Notes\n\n## Decisions\n";

pub fn person(name: &str) -> String {
    fm(name, "resource", "active", &["person"], "")
}

pub fn meeting(date: &str, status: &str, body: &str) -> String {
    of_series(ONE, date, status, body)
}

pub fn of_series(sid: &str, date: &str, status: &str, body: &str) -> String {
    let parent = format!("parent: \"[[{sid}]]\"\n");
    dated(&format!("{TITLE} — {date}"), status, date, &["event"], &parent) + body
}

pub fn with(topics: &[&str], decisions: &[&str]) -> String {
    let topics: String = topics.iter().map(|topic| format!("- [ ] {topic}\n")).collect();
    let decisions: String = decisions.iter().map(|decision| format!("- {decision}\n")).collect();
    format!("\n## Topics\n{topics}\n## Notes\n\n## Decisions\n{decisions}")
}

pub fn write(s: &Sandbox, date: &str, status: &str, body: &str) -> String {
    let path = path_of_meeting(ONE, date);
    s.write(&path, &meeting(date, status, body));
    path
}

pub fn weekly() -> String {
    series_page("Pat and me", &["pat-doe"], "")
}

pub fn of_the_harbour(every: &str) -> String {
    series_page("Harbour weekly", &["pat-doe", "sam-roe"], "").replace("cadence: 1w", &format!("cadence: {every}"))
}

pub fn read_alone() -> Sandbox {
    alone_at(NOW)
}

pub fn alone_at(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now);
    s.clean_store();
    s.write(PAT, &person("Pat Doe"));
    s.write(SAM, &person("Sam Roe"));
    s.write(SERIES, &weekly());
    s
}

pub fn saved_with(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-12-01 — begun\n");
    s.write(PAT, &person("Pat Doe"));
    s.write(SAM, &person("Sam Roe"));
    s.write(SERIES, &weekly());
    for (path, text) in pages {
        s.write(path, text);
    }
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(status(&s), "", "all is saved");
    s
}

pub fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

pub fn sends_the_notes(s: &Sandbox) {
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
}

pub fn differences(s: &Sandbox) -> Vec<String> {
    let text = s.git(&["diff", "--textconv", "-U0"]).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

pub fn status(s: &Sandbox) -> String {
    s.git(&["status", "--porcelain"]).ok().stdout
}

pub fn is_saved(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-tree", "--name-only", "HEAD", "--", path]).ok().stdout.is_empty()
}

pub fn back_to(s: &Sandbox, start: &str) {
    s.git(&["reset", "-q", "--hard", start]).ok();
}

pub fn joined(said: &[&Value]) -> String {
    said.iter().filter_map(|said| said.as_str()).collect::<Vec<_>>().join(" ")
}

pub fn coming(sheet: &Sheet) -> String {
    let (next, none) = (&sheet.0["to_come"], &sheet.0["unplanned"]);
    let mut said = vec![joined(&[
        &next["label"],
        &next["at"]["said"],
        &next["day"]["said"],
        &next["of"],
        &none["label"],
        &none["of"]["title"],
    ])];
    said.extend(next["topics"].as_array().into_iter().flatten().map(words));
    said.extend((next["adds"].is_object() || none["adds"].is_object()).then(|| ADD.to_owned()));
    said.join(" ")
}

pub fn earlier(sheet: &Sheet) -> Vec<String> {
    let rows = sheet.0["meeting"]["earlier"].as_array().expect("those before it");
    rows.iter().map(|row| joined(&[&row["day"], &row["said"]])).collect()
}

pub fn between(sheet: &Sheet) -> Vec<(String, Vec<String>)> {
    let who = |of: &Value| of["who"].as_str().map_or(Value::Null, |who| json!(format!("{who}:")));
    let promise = |of: &Value| joined(&[&who(of), &of["said"], &of["since"]["said"], &of["settles"]["name"]]);
    let promises = |side: &Value| side["promises"].as_array().expect("promises").iter().map(promise).collect();
    let sides = sheet.0["talking"]["between"].as_array().into_iter().flatten();
    sides.map(|side| (side["name"].as_str().expect("a name").to_owned(), promises(side))).collect()
}

pub fn topics(sheet: &Sheet) -> Vec<Value> {
    let body = sheet.0["body"].as_array().expect("a body");
    let list = body.iter().find(|piece| piece["is"] == "topics");
    list.and_then(|list| list["holds"].as_array()).cloned().unwrap_or_default()
}

pub fn asks_to(path: &str, change: &Value) -> Value {
    json!({"path": path, "change": change})
}

#[track_caller]
pub fn makes(app: &mut Asking, path: &str, change: &Value, says: &str) -> Value {
    let answer = app.post("/api/meeting", &asks_to(path, change));
    assert_eq!(answer["made"]["said"], says, "{change}: {answer}");
    answer["made"]["undo"].clone()
}

#[track_caller]
pub fn takes_back(app: &mut Asking, undo: &Value) {
    let answer = app.post("/api/undo", &json!({ "undo": undo }));
    assert_eq!(answer["made"]["said"], "Undone", "{answer}");
}

pub type Since = fn(&Sandbox, &str);

pub fn judged(met: &str) -> [(&'static str, String); 2] {
    let review =
        fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
    let met = met.trim_end_matches(".md");
    let line = format!("- 2026-12-02 — secret words, [[{met}]]");
    [
        ("resources/n-abc130.md", review + &format!("\nSecret words of [[{met}]].\n")),
        ("resources/n-abc131.md", evidence_page(Some("pat-doe"), &[&line])),
    ]
}

pub fn first(count: usize, of: Reading<Vec<String>>) -> Reading<Vec<String>> {
    of.map(move |found| found.into_iter().take(count).collect())
}

pub fn band(from: &str, to: &str) -> Reading<String> {
    let said = format!("the band from {from:?} to {to:?}");
    let (from, to) = (from.to_owned(), to.to_owned());
    let between = move |leaves: Vec<String>| {
        let from = leaves.iter().position(|leaf| leaf.starts_with(&from))?;
        let to = leaves[from..].iter().position(|leaf| *leaf == to)?;
        Some(leaves[from..from + to].join(" "))
    };
    leaves().map(move |leaves| between(leaves).unwrap_or_default()).called(said)
}

pub fn the_dialog() -> Part {
    waiting::at("[role=dialog]")
}

#[track_caller]
pub fn no_dialog(client: &mut Client) {
    client.until(&format!("{DIALOG} === null"));
}

#[track_caller]
pub fn is_at(client: &mut Client, path: &str) {
    client.until(&format!("location.pathname === '/{path}'"));
}

#[track_caller]
pub fn undone(client: &mut Client) {
    client.choose("button", UNDO);
    done(client, "Undone");
}

pub const MARKS: [&str; 3] = ["Changed", "Just added", "Removed"];

#[track_caller]
pub fn marks_nothing(client: &mut Client) {
    #[expect(clippy::disallowed_methods, reason = "the page shows what was saved, and a mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str())), "{leaves:?}");
}

#[track_caller]
pub fn opens(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(THE_DAY);
}

pub fn noted(body: &str, words: &str) -> String {
    body.replace("## Notes\n", &format!("## Notes\n\n{words}\n"))
}

#[track_caller]
pub fn the_notes_hold(client: &mut Client, words: &str) {
    client.until(&format!("{NOTES_BOX}?.value === {words:?}"));
}

pub const COUNTS_ANSWERS: &str = "void (() => {
    globalThis.answered = 0;
    const real = globalThis.fetch;
    globalThis.fetch = async (at, given) => {
        const answer = await real(at, given);
        if (String(at).includes('/api/meeting')) globalThis.answered += 1;
        return answer;
    };
})()";

pub const BETWEEN: &str = "Between you";

pub const NOTHING_YET: &str = "Nothing decided yet.";

pub const TYPED: &str = "  Who asks   the [[pat-doe|port]]? ";

pub const PRIVATE: [&str; 3] = ["in private", "ecret words", "Finish"];

pub fn finishes_the_review(s: &Sandbox) {
    s.tasks(&json!([
        owed(1, "Finish [[n-abc130]]", &["they-wait", "pat-doe"], "2026-12-01"),
        owed(2, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
    ]));
}

pub const CLOSED: &str = "Meeting closed";

pub const CHANGED_SINCE: &str = "The notes were changed since you opened them. Your words are still here: you can put them in place of what is there now.";
