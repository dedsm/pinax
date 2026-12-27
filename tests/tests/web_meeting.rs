use std::fs;

use pinax_spec::changing::{
    FOCUSED, FROM_ELSEWHERE, LISTS_WHAT_IS_ASKED, SAID, UNDO, answers, commits, committed, done, green_buttons,
    message, press_in, state, stopped, tab_to, tint, touched,
};
use pinax_spec::reading::{SHAPES, at, bar, blocks, headings, in_order, long_lines, reads_well, shows_a_block, under};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::waiting::{
    self, Part, Reading, field, focus_where, items, leaves, named, page_text, script, text_of, texts, the_page,
};
use pinax_spec::walking::{step, step_that_complains};
use pinax_spec::workload::project;
use pinax_spec::{
    Asking, Client, Sandbox, Serving, dated, evidence_page, fm, path_of_meeting, review_page, series_page, task,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const THE_DAY: &str = "Wednesday 9 December";

const ONE: &str = "n-abc123";

const GROUP: &str = "n-abc124";

const PAT: &str = "resources/pat-doe.md";

const SAM: &str = "resources/sam-roe.md";

const ROUTE: &str = "projects/route.md";

const SERIES: &str = "resources/n-abc123.md";

const HARBOUR: &str = "resources/n-abc124.md";

const TITLE: &str = "1:1 with Pat";

const LAST: &str = "2026-12-02";

const TODAY: &str = "2026-12-09";

const AHEAD: &str = "2026-12-16";

const TOPICS: &str = "To talk about";

const TALKED: &str = "What you talked about";

const DECIDED: &str = "What you decided";

const NOTES: &str = "Notes";

const BETWEEN: &str = "Between you";

const EARLIER: &str = "Earlier meetings";

const NOTHING_YET: &str = "Nothing decided yet.";

const ADD_TOPIC: &str = "Add a topic";

const ADD: &str = "Add";

const ADD_DECISION: &str = "Add a decision";

const WHAT: &str = "What was decided?";

const WHY: &str = "Why?";

const DIALOG: &str = "document.querySelector('[role=dialog]')";

const TOPIC_BOX: &str =
    "[...document.querySelectorAll('main input[aria-label=\"Add a topic\"]')].find((at) => at.checkVisibility())";

const NOTES_BOX: &str = "[...document.querySelectorAll('main textarea')].find((at) => at.checkVisibility())";

const CLOSE: &str = "Close the meeting";

const CLOSE_IT: &str = "Close it";

const AGAIN_ON: &str = "You meet again on";

const CLOSED: &str = "Meeting closed";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const EMPTY: &str = "\n## Topics\n\n## Notes\n\n## Decisions\n";

const TYPED: &str = "  Who asks   the [[pat-doe|port]]? ";

fn person(name: &str) -> String {
    fm(name, "resource", "active", &["person"], "")
}

fn meeting(date: &str, status: &str, body: &str) -> String {
    of_series(ONE, date, status, body)
}

fn of_series(sid: &str, date: &str, status: &str, body: &str) -> String {
    let parent = format!("parent: \"[[{sid}]]\"\n");
    dated(&format!("{TITLE} — {date}"), status, date, &["event"], &parent) + body
}

fn with(topics: &[&str], decisions: &[&str]) -> String {
    let topics: String = topics.iter().map(|topic| format!("- [ ] {topic}\n")).collect();
    let decisions: String = decisions.iter().map(|decision| format!("- {decision}\n")).collect();
    format!("\n## Topics\n{topics}\n## Notes\n\n## Decisions\n{decisions}")
}

fn write(s: &Sandbox, date: &str, status: &str, body: &str) -> String {
    let path = path_of_meeting(ONE, date);
    s.write(&path, &meeting(date, status, body));
    path
}

fn weekly() -> String {
    series_page("Pat and me", &["pat-doe"], "")
}

fn of_the_harbour(every: &str) -> String {
    series_page("Harbour weekly", &["pat-doe", "sam-roe"], "").replace("cadence: 1w", &format!("cadence: {every}"))
}

fn read_alone() -> Sandbox {
    alone_at(NOW)
}

fn alone_at(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now);
    s.clean_store();
    s.write(PAT, &person("Pat Doe"));
    s.write(SAM, &person("Sam Roe"));
    s.write(SERIES, &weekly());
    s
}

fn saved_with(pages: &[(&str, String)]) -> Sandbox {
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

fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn sends_the_notes(s: &Sandbox) {
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
}

fn differences(s: &Sandbox) -> Vec<String> {
    let text = s.git(&["diff", "--textconv", "-U0"]).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

fn status(s: &Sandbox) -> String {
    s.git(&["status", "--porcelain"]).ok().stdout
}

fn is_there(s: &Sandbox, path: &str) -> bool {
    s.store().join(path).exists()
}

fn is_saved(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-tree", "--name-only", "HEAD", "--", path]).ok().stdout.is_empty()
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

fn back_to(s: &Sandbox, start: &str) {
    s.git(&["reset", "-q", "--hard", start]).ok();
}

fn joined(said: &[&Value]) -> String {
    said.iter().filter_map(|said| said.as_str()).collect::<Vec<_>>().join(" ")
}

fn lead(sheet: &Sheet) -> String {
    let lead = &sheet.0["meeting"]["lead"];
    joined(&[&lead["label"], &lead["at"]["said"], &lead["said"]])
}

fn coming(sheet: &Sheet) -> String {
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

fn earlier(sheet: &Sheet) -> Vec<String> {
    let rows = sheet.0["meeting"]["earlier"].as_array().expect("those before it");
    rows.iter().map(|row| joined(&[&row["day"], &row["said"]])).collect()
}

fn between(sheet: &Sheet) -> Vec<(String, Vec<String>)> {
    let promise = |of: &Value| joined(&[&of["said"], &of["since"]["said"], &of["settles"]["name"]]);
    let promises = |side: &Value| side["promises"].as_array().expect("promises").iter().map(promise).collect();
    let sides = sheet.0["talking"]["between"].as_array().into_iter().flatten();
    sides.map(|side| (side["name"].as_str().expect("a name").to_owned(), promises(side))).collect()
}

fn topics(sheet: &Sheet) -> Vec<Value> {
    let body = sheet.0["body"].as_array().expect("a body");
    let list = body.iter().find(|piece| piece["is"] == "topics");
    list.and_then(|list| list["holds"].as_array()).cloned().unwrap_or_default()
}

fn how_topics_stand(sheet: &Sheet) -> Vec<(String, bool, bool)> {
    let stands = |topic: &Value| (words(&topic["holds"]), topic["ticked"] == true, topic["struck"] == true);
    topics(sheet).iter().map(stands).collect()
}

fn asks_to(path: &str, change: &Value) -> Value {
    json!({"path": path, "change": change})
}

#[track_caller]
fn makes(app: &mut Asking, path: &str, change: &Value, says: &str) -> Value {
    let answer = app.post("/api/meeting", &asks_to(path, change));
    assert_eq!(answer["made"]["said"], says, "{change}: {answer}");
    answer["made"]["undo"].clone()
}

#[track_caller]
fn takes_back(app: &mut Asking, undo: &Value) {
    let answer = app.post("/api/undo", &json!({ "undo": undo }));
    assert_eq!(answer["made"]["said"], "Undone", "{answer}");
}

#[test]
fn ac148a_ac148e_a_meeting_says_how_it_stands_when_and_how_often_and_its_topics_are_boxes_from_its_day_until_it_is_held()
 {
    let s = read_alone();
    let body = with(&["The rota", "~~Dropped~~"], &[]).replace("- [ ] The rota", "- [ ] The rota\n- [x] The bell");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let said = |topic: &str| topic.to_owned();
    let stand = [(said("The rota"), false, false), (said("The bell"), true, false), (said("Dropped"), false, true)];
    for (date, status, told, ticks) in [
        (AHEAD, "planned", ["To come", "16 December"], false),
        ("2027-01-05", "planned", ["To come", "5 January 2027"], false),
        (TODAY, "planned", ["Today", "9 December"], true),
        ("2026-12-08", "planned", ["1 day late", "8 December"], true),
        ("2026-12-05", "active", ["4 days late", "5 December"], true),
        (LAST, "done", ["Held", "2 December"], false),
        (TODAY, "done", ["Held", "9 December"], false),
        ("2026-12-03", "archived", ["Set aside", "3 December"], false),
        ("2026-12-01", "archived", ["Set aside", "1 December"], false),
    ] {
        let what = format!("{date} {status}");
        let path = write(&s, date, status, &body);
        let page = app.page(&path);
        let sheet = Sheet(app.sheet(&path));
        assert_eq!(sheet.facts(), [&told[..], &["Every week"]].concat(), "{what}");
        assert_eq!(
            (&page["page"]["title"], &page["page"]["tab"]),
            (&json!(TITLE), &json!(ONE)),
            "{what}: no date in it, and a neutral name"
        );
        let lead = lead(&sheet);
        assert!(lead.is_empty() || status == "done" && lead.starts_with("You meet again"), "{what}: {lead}");
        assert_eq!(how_topics_stand(&sheet), stand, "{what}");
        assert_eq!(sheet.0["meeting"]["ticks"], ticks, "{what}");
        let takes_one = ["planned", "active"].contains(&status);
        let adds = if takes_one { json!({"on": date, "path": path}) } else { Value::Null };
        assert_eq!(sheet.0["meeting"]["adds"], adds, "{what}");
    }
    let ahead = path_of_meeting(ONE, AHEAD);
    s.write(SERIES, &weekly().replace("cadence: 1w\n", ""));
    assert_eq!(Sheet(app.sheet(&ahead)).facts(), ["To come", "16 December"]);
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!((sheet.facts()[0].as_str(), how_topics_stand(&sheet)), ("To come", stand.to_vec()));
    assert_eq!(sheet.0["meeting"]["adds"], Value::Null, "a series that ended takes no topic");
}

#[test]
fn ac148a_the_meetings_before_it_are_the_ones_held_of_its_own_series_with_what_stands_there() {
    let s = read_alone();
    let three = ["Tides", "Time off", "Who learns the crane"];
    let body = with(&three, &["Pat is away", "Sam steers"]).replace("- [ ] Tides", "- [ ] ~~Dropped~~\n- [x] Tides");
    write(&s, LAST, "done", &body);
    write(&s, "2026-11-25", "done", &with(&["Tides"], &[]));
    write(&s, "2026-11-18", "done", &with(&[], &["Go by sea"]));
    write(&s, "2026-11-11", "done", EMPTY);
    for date in ["2026-11-04", "2026-10-28", "2026-10-21", "2025-12-30"] {
        write(&s, date, "done", &with(&["How the week went"], &[]));
    }
    write(&s, "2026-11-20", "archived", &with(&["Never held"], &[]));
    write(&s, "2026-11-21", "planned", &with(&["Nor this"], &[]));
    let ahead = write(&s, AHEAD, "planned", EMPTY);
    s.write(HARBOUR, &of_the_harbour("1w"));
    s.write(&path_of_meeting(GROUP, "2026-12-01"), &of_series(GROUP, "2026-12-01", "done", EMPTY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let eight = [
        "2 December 2 decisions, 3 topics",
        "25 November 1 topic",
        "18 November 1 decision",
        "11 November No topics or decisions here",
        "4 November 1 topic",
        "28 October 1 topic",
        "21 October 1 topic",
        "30 December 2025 1 topic",
    ];
    assert_eq!(earlier(&Sheet(app.sheet(&ahead))), eight);
    assert_eq!(earlier(&Sheet(app.sheet(&path_of_meeting(ONE, "2026-11-25")))), eight[2..], "those before it");
    assert_eq!(earlier(&Sheet(app.sheet(&path_of_meeting(ONE, "2025-12-30")))), [""; 0], "none was before the first");

    let decided = ["~~Go by air~~", "Go by sea — It is cheaper\n  - Slower\n  - And wet", "> Pat said go"];
    let last = write(&s, LAST, "done", &with(&["Tides"], &decided));
    let today = write(&s, TODAY, "planned", EMPTY);
    let sheet = Sheet(app.sheet(&today));
    assert_eq!(earlier(&sheet)[0], "2 December 2 decisions, 1 topic", "one counts once, whatever is under it");
    assert_eq!(lead(&sheet), "Decided last time, 2 December Go by sea", "one struck neither counts nor leads");
    let held = Sheet(app.sheet(&last));
    assert_eq!(held.under(DECIDED), ["Go by air", "Go by sea It is cheaper Slower And wet", "Pat said go"]);
    write(&s, LAST, "done", &(with(&["Tides"], &[]) + "\n---\n"));
    let sheet = Sheet(app.sheet(&today));
    assert_eq!(earlier(&sheet)[0], "2 December 1 topic", "a line across decides nothing");
    assert_eq!(lead(&sheet), "");
}

#[test]
fn ac148b_its_parts_stand_in_the_order_of_its_day_and_one_with_nothing_is_not_there_but_what_you_decided() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    sends_the_notes(&s);
    s.write(ROUTE, &project("The route", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let noted = |body: &str, words: &str| body.replace("## Notes\n", &format!("## Notes\n\n{words}\n"));

    let aside = write(&s, LAST, "archived", &noted(EMPTY, "Written early."));
    assert_eq!(Sheet(app.sheet(&aside)).names(), [BETWEEN, DECIDED, NOTES], "set aside, with no topic");

    write(&s, LAST, "done", &with(&[], &["Go by sea"]));
    let ahead = write(&s, AHEAD, "planned", &with(&["The rota"], &["Go by land"]));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!(
        (sheet.names(), sheet.under(DECIDED)),
        ([TOPICS, BETWEEN, DECIDED].map(str::to_owned).to_vec(), vec!["Go by land".to_owned()])
    );
    assert_eq!((lead(&sheet).as_str(), earlier(&sheet).len()), ("", 1), "before its day nothing leads");
    write(&s, AHEAD, "planned", &noted(&with(&["The rota"], &[]), "Written early."));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!(sheet.names(), [TOPICS, BETWEEN, DECIDED, NOTES], "what is written is shown");
    assert_eq!(sheet.under(NOTES), ["Written early."]);
    write(&s, AHEAD, "planned", EMPTY);
    s.tasks(&json!([]));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!(
        (sheet.names(), sheet.under(DECIDED)),
        ([TOPICS, DECIDED].map(str::to_owned).to_vec(), vec![NOTHING_YET.to_owned()])
    );
    assert_eq!(
        (sheet.under(TOPICS).len(), &sheet.0["meeting"]["counted"]),
        (0, &Value::Null),
        "the box alone, and no count of nothing"
    );
    assert!(sheet.0["meeting"]["adds"].is_object());

    sends_the_notes(&s);
    write(&s, "2026-11-25", "done", &with(&[], &["Long over"]));
    let last =
        write(&s, LAST, "done", &with(&["Tides"], &["Ostrand waits for [[route]],\n  and so do we", "Sam steers"]));
    let told = noted(&with(&["The rota"], &["Go by land"]), "Pat is *tired*.\n\n- One\n- Two");
    for date in [TODAY, "2026-12-05"] {
        let sheet = Sheet(app.sheet(&write(&s, date, "planned", &told)));
        assert_eq!(lead(&sheet), "Decided last time, 2 December Ostrand waits for The route, and so do we", "{date}");
        assert_eq!(sheet.0["meeting"]["lead"]["path"], last, "{date}");
        assert_eq!(sheet.names(), [TOPICS, BETWEEN, NOTES, DECIDED], "{date}");
        assert_eq!(sheet.under(NOTES), ["Pat is tired.", "One", "Two"], "{date}");
    }
    fs::remove_file(s.store().join(path_of_meeting(ONE, "2026-12-05"))).expect("a meeting removed");
    write(&s, LAST, "done", &with(&["Tides"], &[]));
    let today = path_of_meeting(ONE, TODAY);
    let sheet = Sheet(app.sheet(&today));
    assert_eq!(
        (lead(&sheet).as_str(), sheet.under(TOPICS)),
        ("", vec!["The rota".to_owned()]),
        "nothing was decided last time"
    );
    assert!(!sheet.0.to_string().contains("Long over"));
    write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    s.tasks(&json!([]));
    let sheet = Sheet(app.sheet(&today));
    assert_eq!(sheet.names(), [TOPICS, NOTES, DECIDED], "notes still to be written have their place");
    assert_eq!(sheet.under(DECIDED), [NOTHING_YET]);
}

#[test]
fn ac148b_once_held_what_was_decided_comes_first_and_the_band_says_when_they_meet_again() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    sends_the_notes(&s);
    s.write(ROUTE, &project("The route", &[]));
    let body = with(&["The rota", "The bell"], &["Go by land", "Pat leads — She asked for it, says [[route]]"])
        .replace("## Notes\n", "## Notes\n\nPat is tired.\n")
        .replace("- [ ] The rota", "- [x] The rota\n- [ ] ~~Dropped~~");
    let path = write(&s, LAST, "done", &(body + "\n## Odds\n\nAnd ends.\n"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(&path));
    let band = |sheet: &Sheet| (lead(sheet), sheet.0["meeting"]["lead"]["path"].clone());
    assert_eq!(band(&sheet), ("You meet again Today".to_owned(), Value::Null), "a week later, with no page");
    assert_eq!(sheet.names(), [DECIDED, TALKED, NOTES, BETWEEN, "Odds"]);
    assert_eq!(sheet.under(DECIDED), ["Go by land", "Pat leads She asked for it, says The route"]);
    assert_eq!(sheet.under(TALKED), ["The rota", "The bell", "Dropped"]);
    assert_eq!(sheet.0["meeting"]["counted"], 2, "all but the one struck");
    assert_eq!(topics(&sheet).iter().filter(|topic| topic["ticked"] == true).count(), 1);

    s.write(SERIES, &weekly().replace("cadence: 1w", "cadence: 2w"));
    assert_eq!(
        band(&Sheet(app.sheet(&path))),
        ("You meet again 16 December".to_owned(), Value::Null),
        "a date with no page"
    );
    s.write(SERIES, &weekly());
    for (date, told) in [
        (AHEAD, "You meet again 16 December"),
        (TODAY, "You meet again Today"),
        ("2026-12-08", "You meet again 1 day late 8 December"),
    ] {
        let next = write(&s, date, "planned", EMPTY);
        assert_eq!(band(&Sheet(app.sheet(&path))), (told.to_owned(), json!(next)));
    }
    for date in [AHEAD, TODAY, "2026-12-08"] {
        fs::remove_file(s.store().join(path_of_meeting(ONE, date))).expect("a meeting removed");
    }
    for (was, now) in [("status: active", "status: archived"), ("cadence: 1w\n", "")] {
        s.write(SERIES, &weekly().replace(was, now));
        let sheet = Sheet(app.sheet(&path));
        assert_eq!(band(&sheet), (String::new(), Value::Null), "{was} to {now:?}");
        assert_eq!(sheet.under(DECIDED)[0], "Go by land");
        assert!(!sheet.0.to_string().contains("You meet"), "{now:?}");
    }
}

#[test]
fn ac148c_a_carried_topic_says_since_when_and_between_you_has_the_tasks_pinax_meet_lists_read_now() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    s.write(ROUTE, &project("The route", &[]));
    let carried = "\n## Topics\n- [ ] ~~Dropped~~\n- [ ] ↩ 2026-12-02#abc123 — The talk in [[route]]\n\
                   - [ ] ↩ 2026-11-25#abc124 — ~~Never mind~~\n- [x] ↩ 2025-12-30#abc125 — How *long*\n- [ ] The rota\n\
                   \u{20} - and who draws it\n\n## Decisions\n";
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (status, part, counted) in [("planned", TOPICS, 2), ("done", TALKED, 3)] {
        let sheet = Sheet(app.sheet(&write(&s, AHEAD, status, carried)));
        let told = [
            "The talk in The route Carried over from 2 December",
            "How long Carried over from 30 December 2025",
            "The rota and who draws it",
            "Dropped",
            "Never mind Carried over from 25 November",
        ];
        assert_eq!(sheet.under(part), told, "{status}");
        assert_eq!(sheet.0["meeting"]["counted"], counted, "{status}");
        let struck: Vec<bool> = topics(&sheet).iter().map(|topic| topic["struck"] == true).collect();
        assert_eq!(struck, [false, false, false, true, true], "{status}");
    }

    s.write(HARBOUR, &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "task_tag: harbour\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-02"),
        owed(2, "Two names", &["i-wait", "Pat-Doe"], "2026-12-08"),
        owed(3, "Of the harbour", &["they-wait", "harbour"], "2026-12-08"),
        owed(4, "Of both", &["they-wait", "i-wait", "pat-doe"], "2026-12-08"),
        owed(5, "Not between them", &["they-wait", "sam-roe"], "2026-11-01"),
        owed(6, "No promise", &["pat-doe"], "2026-11-01"),
    ]));
    let kept = "\n## Topics\n\n## Promises\n<!-- BEGIN generated: pinax meet — open dstask tasks for this series on 2026-12-01 -->\n\
                I owe:\n- An old promise — dstask:00000001\n<!-- END generated -->\n\n## Decisions\n";
    let side = |name: &str, promises: &[&str]| {
        (name.to_owned(), promises.iter().map(|of| (*of).to_owned()).collect::<Vec<_>>())
    };
    let path = write(&s, AHEAD, "planned", kept);
    let sheet = Sheet(app.sheet(&path));
    let mine = side("You owe Pat", &["Send the notes 7 days, too long Sent", "Of both 1 day Sent"]);
    assert_eq!(between(&sheet), [mine, side("Pat owes you", &["Two names 1 day Got it", "Of both 1 day Sent"])]);
    assert_eq!(sheet.names(), [TOPICS, BETWEEN, DECIDED]);
    let text = sheet.0.to_string();
    assert!(!text.contains("An old promise") && !text.contains("Promises") && !text.contains("I owe:"), "{text}");
    write(&s, AHEAD, "planned", &kept.replace("generated -->\n\n## D", "generated -->\n\nAsk about the rest.\n\n## D"));
    let text = Sheet(app.sheet(&path)).0.to_string();
    assert!(text.contains("Ask about the rest.") && !text.contains("An old promise"), "{text}");

    let met = path_of_meeting(GROUP, AHEAD);
    s.write(&met, &of_series(GROUP, AHEAD, "planned", EMPTY));
    let theirs = [side("You owe them", &["Of the harbour 1 day Sent"]), side("They owe you", &[])];
    assert_eq!(between(&Sheet(app.sheet(&met))), theirs, "its own tag, as pinax meet reads it");
    s.write(HARBOUR, &of_the_harbour("1w"));
    s.write(SAM, &fm("Sam Roe", "resource", "active", &["person"], "task_tag: sam\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
        owed(2, "By the tag Sam has", &["they-wait", "sam"], "2026-12-08"),
        owed(3, "By the name of the page", &["they-wait", "sam-roe"], "2026-12-08"),
        owed(4, "Of the harbour", &["they-wait", "harbour"], "2026-12-08"),
    ]));
    let theirs = side("You owe them", &["Send the notes 1 day Sent", "By the tag Sam has 1 day Sent"]);
    assert_eq!(between(&Sheet(app.sheet(&met)))[0], theirs, "each person's own tag, else their page's name");
    s.unreadable_task();
    let sheet = Sheet(app.sheet(&path));
    assert_eq!(sheet.names(), [TOPICS, DECIDED, "Promises"], "what a person wrote there stays");
    assert_eq!(between(&sheet), []);
}

#[test]
fn ac148d_the_page_of_a_series_or_a_person_takes_a_topic_for_the_next_meeting_named_when_which_is_not_plain() {
    let s = saved_with(&[(SERIES, weekly().replace("cadence: 1w", "cadence: 6w"))]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(coming(&Sheet(app.sheet(PAT))), "You meet on 12 January 2027 Add", "the only one is not named");
    let ahead = path_of_meeting(ONE, "2026-12-14");
    s.write(&ahead, &meeting("2026-12-14", "planned", &with(&["The rota"], &[])));
    s.commit_all_past_the_gate("resources: 1 file");
    let sheet = Sheet(app.sheet(PAT));
    assert_eq!(coming(&sheet), "Next meeting, in 5 days 14 December The rota Add");
    let adds = |on: &str, topic: &str| json!({"adds": {"on": on, "topic": topic}});
    assert_eq!(sheet.0["to_come"]["adds"], json!({"on": "2026-12-14", "path": ahead}));
    makes(&mut app, &ahead, &adds("2026-12-14", "The bell"), "Topic added for 14 December");
    assert!(committed(&s, &format!("HEAD:{ahead}")).contains("\n- [ ] The rota\n- [ ] The bell\n"));
    assert_eq!(coming(&Sheet(app.sheet(PAT))), "Next meeting, in 5 days 14 December The rota The bell Add");

    let walks = "resources/n-abc125.md";
    let every =
        |cadence: &str| series_page("Walks", &["pat-doe"], "").replace("cadence: 1w", &format!("cadence: {cadence}"));
    s.write(walks, &every("2w"));
    let told = "Next meeting, in 5 days 14 December Pat and me The rota The bell Add";
    assert_eq!(coming(&Sheet(app.sheet(PAT))), told, "with two, which one it is");
    s.write(walks, &every("1w"));
    assert_eq!(coming(&Sheet(app.sheet(PAT))), "You meet today Walks Add");
    fs::remove_file(s.store().join(walks)).expect("a series removed");

    s.write(HARBOUR, &of_the_harbour("11d"));
    s.commit_all_past_the_gate("resources: 1 file");
    let sheet = Sheet(app.sheet(PAT));
    assert_eq!(coming(&sheet), "You meet on 12 December Harbour weekly Add", "a group's is named");
    let asks = &sheet.0["unplanned"]["adds"];
    assert_eq!(asks, &json!({"on": "2026-12-12", "path": HARBOUR}));
    makes(&mut app, HARBOUR, &adds("2026-12-12", "The ferry"), "Topic added for 12 December");
    let made = path_of_meeting(GROUP, "2026-12-12");
    assert!(committed(&s, &format!("HEAD:{made}")).contains("\n- [ ] The ferry\n"));
    assert_eq!(coming(&Sheet(app.sheet(PAT))), "Next meeting, in 3 days 12 December Harbour weekly The ferry Add");

    for path in [&ahead, &made, HARBOUR] {
        fs::remove_file(s.store().join(path)).expect("a page removed");
    }
    write(&s, "2026-11-25", "done", EMPTY);
    s.write(SERIES, &weekly());
    assert_eq!(coming(&Sheet(app.sheet(SERIES))), "You meet today Add", "a week after the last is over");
    let slow = weekly().replace("cadence: 1w", "cadence: 6w");
    s.write(SERIES, &slow);
    assert_eq!(coming(&Sheet(app.sheet(SERIES))), "You meet on 6 January 2027 Add");
    for (was, now) in [("status: active", "status: archived"), ("cadence: 6w\n", "")] {
        s.write(SERIES, &slow.replace(was, now));
        assert_eq!(coming(&Sheet(app.sheet(SERIES))), "", "{now:?}");
        let sheet = Sheet(app.sheet(PAT));
        assert_eq!(coming(&sheet), "", "{now:?}");
        assert_eq!(sheet.0["talking"]["talks"]["regular"][0]["held"], "All 1 held", "{now:?}");
    }
}

#[test]
fn ac148d_ac148e_ac148f_each_change_is_one_commit_of_its_own_line_as_pinax_meet_writes_it_and_undone_once_byte_for_byte()
 {
    let odd = "\n## Topics\n- [ ] The rota\n  * [X] ↩ 2026-12-02#abc123 —  Who   leads \n- [ ] The bell\n\n## Notes\n\n\
               - [ ] The rota\n\n## Decisions\n<!-- APPEND. -->\n- Go by sea\n\n## Odds\n\nAnd ends.\n";
    let (today, ahead, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD), path_of_meeting(ONE, LAST));
    let (met, meets) = (path_of_meeting(GROUP, LAST), path_of_meeting(GROUP, AHEAD));
    let held = with(&["Tides", "Time off"], &["Go by sea"]).replace("- [ ] Tides", "- [x] Tides");
    let s = saved_with(&[
        (&today, meeting(TODAY, "planned", odd)),
        (&ahead, meeting(AHEAD, "planned", &with(&["The rota"], &[]))),
        (&last, meeting(LAST, "done", "\nOnly words.")),
        (HARBOUR, of_the_harbour("2w")),
        (&met, of_series(GROUP, LAST, "done", &held)),
    ]);
    let (of_today, of_the_last) = (s.read(&today), s.read(&last));
    s.write(&today, &of_today.replace("And ends.", "An agent is writing."));
    s.write(&ahead, &s.read(&ahead).replace("## Notes\n", "## Notes\n\nAn agent is writing.\n"));
    let others = ["-And ends.", "+An agent is writing.", "+An agent is writing.", "+"];
    assert_eq!(differences(&s), others);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = topics(&Sheet(app.sheet(&today)));
    let leads = shown.iter().find(|topic| words(&topic["holds"]) == "Who leads").expect("the topic")["topic"].clone();
    let ticks = |topic: &Value, to: bool| json!({"ticks": {"topic": topic, "to": to}});
    let reasoned =
        json!({"decides": {"what": " Operations   signs off ", "why": "It was missed twice,\n\nand Pat  asked.\n"}});
    let (line, untied) = ("  * [X] ↩ 2026-12-02#abc123 —  Who   leads ", "  * [ ] ↩ 2026-12-02#abc123 —  Who   leads ");
    let decided = |lines: &str| of_today.replace("- Go by sea\n", &format!("- Go by sea\n{lines}\n"));
    let want = [
        Some(of_today.replacen("- [ ] The rota", "- [x] The rota", 1)),
        Some(of_today.replace(line, untied)),
        Some(decided("- Operations signs off — It was missed twice, and Pat asked.")),
        Some(decided("- Pat leads")),
        Some(format!("{of_the_last}\n\n## Decisions\n- Go by sea — It is quick\n")),
        None,
        None,
    ];
    let changes = [
        (&today, &today, ticks(&json!("The rota"), true), "Talked about: The rota"),
        (&today, &today, ticks(&leads, false), "Still to talk about: Who leads"),
        (&today, &today, reasoned, "Decision added"),
        (&today, &today, json!({"decides": {"what": "Pat leads", "why": ""}}), "Decision added"),
        (&last, &last, json!({"decides": {"what": "Go by sea", "why": "It is quick"}}), "Decision added"),
        (&ahead, &ahead, json!({"adds": {"on": AHEAD, "topic": TYPED}}), "Topic added for 16 December"),
        (
            &HARBOUR.to_owned(),
            &meets,
            json!({"adds": {"on": AHEAD, "topic": "The rota"}}),
            "Topic added for 16 December",
        ),
    ];
    let (was, unsaved) = (state(&s), status(&s));
    let mut made = Vec::new();
    for ((asked, path, change, says), want) in changes.iter().zip(want) {
        let count = commits(&s);
        let undo = makes(&mut app, asked, change, says);
        let now = committed(&s, &format!("HEAD:{path}"));
        assert_eq!(
            (touched(&s), message(&s), commits(&s)),
            (vec![(*path).clone()], "resources: 1 file".to_owned(), count + 1),
            "{change}"
        );
        assert_eq!(
            (differences(&s), status(&s)),
            (others.map(str::to_owned).to_vec(), unsaved.clone()),
            "{change}: what others wrote stays theirs"
        );
        match want {
            Some(want) => assert_eq!(now, want, "{change}: its own line and nothing else"),
            None => made.push(now),
        }
        takes_back(&mut app, &undo);
        let back = state(&s);
        assert_eq!((&back.index, &back.files), (&was.index, &was.files), "{change}: every byte is back");
        assert_eq!((touched(&s), commits(&s)), (vec![(*path).clone()], count + 2), "{change}: undone in one commit");
        let again = app.answer("POST", "/api/undo", &json!({ "undo": undo }).to_string());
        assert!(!again.body.contains("\"made\":{"), "{change}: it is undone once: {}", again.body);
        assert_eq!(state(&s), back, "{change}: undone once");
    }
    assert!(!is_there(&s, &meets) && !is_saved(&s, &meets), "a page made with a topic is removed");

    let count = commits(&s);
    makes(&mut app, &today, &ticks(&json!("The rota"), true), "Talked about: The rota");
    makes(&mut app, &today, &ticks(&json!("The rota"), false), "Still to talk about: The rota");
    assert_eq!((committed(&s, &format!("HEAD:{today}")), commits(&s)), (of_today, count + 2));

    s.git(&["checkout", "-q", "HEAD", "--", &ahead]).ok();
    s.pinax(&["meet", ONE, "--date", AHEAD, "--topic", TYPED]).ok();
    s.pinax(&["meet", GROUP, "--date", AHEAD, "--topic", "The rota"]).ok();
    assert_eq!(made, [s.read(&ahead), s.read(&meets)], "the bytes `pinax meet` writes");
}

type Since = fn(&Sandbox, &str);

type Stop<'a> = (&'a str, &'a str, Value, Since, &'a [&'a str], Option<&'a str>);

const LEFT_ALONE: Since = |_, _| {};

const RENAMED: Since = |s, path| s.write(path, &s.read(path).replace("The rota", "The new rota"));

const STAGED: Since = |s, path| s.stage(path, &(s.read(path) + "\nAbout to be saved.\n"));

#[test]
fn ac148d_ac148e_ac148f_what_stops_a_change_is_said_and_nothing_is_changed() {
    let (today, met) = (path_of_meeting(ONE, TODAY), path_of_meeting(GROUP, LAST));
    let s = saved_with(&[
        (&today, meeting(TODAY, "planned", &with(&["The rota", "The bell"], &[]))),
        (HARBOUR, of_the_harbour("2w")),
        (&met, of_series(GROUP, LAST, "done", EMPTY)),
    ]);
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let adds = |on: &str, topic: &str| json!({"adds": {"on": on, "topic": topic}});
    let ticks = |topic: &str, to: bool| json!({"ticks": {"topic": topic, "to": to}});
    let decides = |what: &str, why: &str| json!({"decides": {"what": what, "why": why}});
    let struck = "a topic cannot start with the carry arrow or be struck through.";
    let marker = "cannot contain an HTML comment marker";
    let commit = format!("pinax commit {today}");
    let unsaved = ["“The new rota” was never saved", &commit];
    let cases: [Stop; 9] = [
        (
            "a topic there is",
            &today,
            adds(TODAY, "The  rota"),
            LEFT_ALONE,
            &["'The rota' is already a topic of this meeting."],
            None,
        ),
        (
            "a comment's marker",
            &today,
            adds(TODAY, "The bell <!-- x"),
            LEFT_ALONE,
            &["a topic cannot contain an HTML comment marker."],
            None,
        ),
        ("a topic struck", &today, adds(TODAY, "~~The bell~~"), LEFT_ALONE, &[struck], None),
        ("a topic struck, of a meeting with no page", HARBOUR, adds(AHEAD, "~~x~~"), LEFT_ALONE, &[struck], None),
        ("a marker in a decision", &today, decides("Go <!-- by sea", ""), LEFT_ALONE, &[marker], None),
        ("a marker in its reason", &today, decides("Go by sea", "It is <!-- quick"), LEFT_ALONE, &[marker], None),
        (
            "a page staged",
            &today,
            adds(TODAY, "The ferry"),
            STAGED,
            &["a session is about to save this page"],
            Some("Topic added for 9 December"),
        ),
        (
            "a topic no longer there",
            &today,
            ticks("The rota", true),
            RENAMED,
            &["“The rota” is no longer a topic of this meeting"],
            None,
        ),
        (
            "a topic in no commit",
            &today,
            ticks("The new rota", true),
            RENAMED,
            &unsaved,
            Some("Talked about: The new rota"),
        ),
    ];
    for (what, path, change, since, says, once_saved) in cases {
        since(&s, &today);
        let before = state(&s);
        let answer = app.post("/api/meeting", &asks_to(path, &change));
        let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{what}: it was made: {answer}"));
        for word in says {
            assert!(said.contains(word), "{what}: expected {word:?} in {said:?}");
        }
        assert!(!said.contains("Put that right"), "{what}: there is nothing to put right: {said}");
        assert_eq!(answer["stopped"]["undo"], Value::Null, "{what}: nothing to undo");
        assert_eq!(state(&s), before, "{what}");
        if let Some(says) = once_saved {
            s.pinax(&["commit", &today]).ok();
            makes(&mut app, path, &change, says);
        }
        back_to(&s, &start);
    }
    let before = state(&s);
    assert_eq!(app.post("/api/meeting", &asks_to(&today, &ticks("The bell", false))), "already");
    assert_eq!(state(&s), before, "what the page says already is written by nobody");
}

#[test]
fn ac148d_ac148e_ac148f_an_undo_is_refused_when_what_it_takes_back_changed_and_a_page_written_on_since_stays() {
    let (path, met, meets) = (path_of_meeting(ONE, TODAY), path_of_meeting(GROUP, LAST), path_of_meeting(GROUP, AHEAD));
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &with(&["The rota"], &[]))),
        (HARBOUR, of_the_harbour("2w")),
        (&met, of_series(GROUP, LAST, "done", EMPTY)),
    ]);
    let start = head(&s);
    let adds = json!({"adds": {"on": TODAY, "topic": "The bell"}});
    let ticks = json!({"ticks": {"topic": "The rota", "to": true}});
    let decides = json!({"decides": {"what": "Go by sea", "why": "It is quick"}});
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (change, line, since) in [
        (&adds, "- [ ] The bell", "- [x] The bell"),
        (&adds, "- [ ] The bell", "- [ ] ~~The bell~~"),
        (&adds, "- [ ] The bell", "- [ ] The bells"),
        (&ticks, "- [x] The rota", "- [x] The new rota"),
        (&decides, "It is quick", "It is slow"),
    ] {
        let undo = app.makes("/api/meeting", &asks_to(&path, change));
        let text = s.read(&path);
        assert!(text.contains(line), "{line:?} in {text}");
        s.write(&path, &text.replace(line, since));
        app.is_not_undone(&s, &undo, since, "changed since");
        back_to(&s, &start);
    }

    let makes_a_page = json!({"adds": {"on": AHEAD, "topic": "The rota"}});
    let cases: [(&str, Since); 2] = [
        ("written on, in no commit", |s, path| s.write(path, &(s.read(path) + "\nMore.\n"))),
        ("written on, and saved", |s, path| {
            s.pinax(&["meet", GROUP, "--date", AHEAD, "--topic", "The bell"]).ok();
            s.pinax(&["commit", path]).ok();
        }),
    ];
    for (what, since) in cases {
        let undo = makes(&mut app, HARBOUR, &makes_a_page, "Topic added for 16 December");
        since(&s, &meets);
        let want = s.read(&meets).replace("- [ ] The rota\n", "");
        takes_back(&mut app, &undo);
        assert_eq!(s.read(&meets), want, "{what}: the topic alone is taken back");
        assert!(is_saved(&s, &meets) && !committed(&s, &format!("HEAD:{meets}")).contains("The rota"), "{what}");
        back_to(&s, &start);
    }
    let undo = app.makes("/api/meeting", &asks_to(HARBOUR, &makes_a_page));
    s.write(PAT, &(s.read(PAT) + &format!("\nSee [[{}]].\n", meets.trim_end_matches(".md"))));
    app.is_not_undone(&s, &undo, "a page links to it", "linked to by now");
}

#[test]
fn ac148d_ac148e_ac148f_a_request_names_a_meeting_the_change_takes_and_no_other_page() {
    let (today, ahead, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD), path_of_meeting(ONE, LAST));
    let (judged, kept) = ("resources/n-abc130.md", "resources/n-abc131.md");
    let topics = with(&["The rota", "The bell", "~~Dropped~~"], &["Go by sea"]);
    let s = saved_with(&[
        (ROUTE, project("The route", &[])),
        (&today, meeting(TODAY, "planned", &topics)),
        (&ahead, meeting(AHEAD, "planned", &topics)),
        (&last, meeting(LAST, "done", &topics.replace("- [ ]", "- [x]"))),
        ("areas/example-area.md", fm("Work", "area", "active", &[], "")),
        (judged, review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", &topics)),
        (kept, evidence_page(Some("pat-doe"), &["- 2026-12-02 — steered"]) + &topics),
    ]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let elsewhere = [ROUTE, PAT, judged, kept, "log.md", "index.md", "resources/none.md", "../outside.md", ""];
    let changes: [(Value, &[&str], &str); 3] = [
        (json!({"ticks": {"topic": "The rota", "to": true}}), &[&ahead, &last, SERIES], "Talked about: The rota"),
        (json!({"adds": {"on": TODAY, "topic": "The ferry"}}), &[&last, SERIES], "Topic added for 9 December"),
        (json!({"decides": {"what": "Pat leads", "why": "She asked"}}), &[SERIES], "Decision added"),
    ];
    for (change, more, says) in changes {
        let before = state(&s);
        for other in elsewhere.iter().chain(more) {
            let said = app.answer("POST", "/api/meeting", &asks_to(other, &change).to_string());
            assert!((400..500).contains(&said.status), "{other}, {change}: {} {}", said.status, said.body);
            assert_eq!(state(&s), before, "{other}, {change}");
        }
        for header in FROM_ELSEWHERE {
            let said = app.answer_sent_with(header, "/api/meeting", &asks_to(&today, &change).to_string());
            assert_eq!((said.status, state(&s)), (403, before.clone()), "{header:?}, {change}");
        }
        makes(&mut app, &today, &change, says);
    }
}

const PRIVATE: [&str; 3] = ["in private", "ecret words", "Finish"];

fn judged(met: &str) -> [(&'static str, String); 2] {
    let review =
        fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
    let met = met.trim_end_matches(".md");
    let line = format!("- 2026-12-02 — secret words, [[{met}]]");
    [
        ("resources/n-abc130.md", review + &format!("\nSecret words of [[{met}]].\n")),
        ("resources/n-abc131.md", evidence_page(Some("pat-doe"), &[&line])),
    ]
}

fn finishes_the_review(s: &Sandbox) {
    s.tasks(&json!([
        owed(1, "Finish [[n-abc130]]", &["they-wait", "pat-doe"], "2026-12-01"),
        owed(2, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
    ]));
}

#[test]
fn ac148g_nothing_of_a_review_or_evidence_is_told_beyond_what_the_page_itself_says() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    let last = write(&s, LAST, "done", &with(&["Read [[n-abc131]]", "Tides"], &["As [[n-abc130]] says", "Go by sea"]));
    let today = write(&s, TODAY, "planned", &with(&["The rota", "What [[n-abc130]] says"], &[]));
    for (path, text) in judged(&today) {
        s.write(path, &text);
    }
    finishes_the_review(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(&today));
    assert_eq!(lead(&sheet), "Decided last time, 2 December Go by sea");
    assert_eq!(earlier(&sheet), ["2 December 1 decision, 1 topic"]);
    assert_eq!(between(&sheet)[0], ("You owe Pat".to_owned(), vec!["Send the notes 1 day Sent".to_owned()]));
    assert_eq!(
        sheet.under(TOPICS),
        ["The rota", "What n-abc130 says"],
        "what was written there stays, by its neutral name"
    );
    assert_eq!(sheet.0["mentions"], json!([]));
    for at in [&format!("/api/page?path={today}"), &format!("/api/page?path={last}"), "/api/side", "/api/changes"] {
        let told = app.answer("GET", at, "");
        assert_eq!(told.status, 200, "{at}");
        for word in PRIVATE {
            assert!(!told.body.contains(word), "{word:?} is told by {at}: {}", told.body);
        }
    }
}

fn said(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

fn first(count: usize, of: Reading<Vec<String>>) -> Reading<Vec<String>> {
    of.map(move |found| found.into_iter().take(count).collect())
}

fn band(from: &str, to: &str) -> Reading<String> {
    let said = format!("the band from {from:?} to {to:?}");
    let (from, to) = (from.to_owned(), to.to_owned());
    let between = move |leaves: Vec<String>| {
        let from = leaves.iter().position(|leaf| leaf.starts_with(&from))?;
        let to = leaves[from..].iter().position(|leaf| *leaf == to)?;
        Some(leaves[from..from + to].join(" "))
    };
    leaves().map(move |leaves| between(leaves).unwrap_or_default()).called(said)
}

fn the_dialog() -> Part {
    waiting::at("[role=dialog]")
}

const BOXES: &str = "[...document.querySelectorAll('main input[type=checkbox]')].filter((at) => at.checkVisibility())
    .map((at) => [at.closest('li').innerText.split('\\n')[0].trim(), at.checked])";

#[track_caller]
fn is_ticked(client: &mut Client, topic: &str, to: bool) {
    client.until(&format!("({BOXES}).some(([topic, is_ticked]) => topic === {topic:?} && is_ticked === {to})"));
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until(&format!("{DIALOG} === null"));
}

#[track_caller]
fn adds(client: &mut Client, topic: &str) {
    client.fill(ADD_TOPIC, topic);
    client.choose("button", ADD);
}

#[track_caller]
fn beside_the_box(client: &mut Client, words: &str) {
    client.until(&format!("{TOPIC_BOX}.closest('form').innerText.includes({words:?})"));
    client.until(&format!("{SAID}.includes({words:?})"));
}

#[track_caller]
fn deciding(client: &mut Client) {
    client.choose("button", ADD_DECISION);
    client.until("document.activeElement.matches('[role=dialog] input')");
}

#[track_caller]
fn is_at(client: &mut Client, path: &str) {
    client.until(&format!("location.pathname === '/{path}'"));
}

#[track_caller]
fn undone(client: &mut Client) {
    client.choose("button", UNDO);
    done(client, "Undone");
}

const MARKS: [&str; 3] = ["Changed", "Just added", "Removed"];

#[track_caller]
fn marks_nothing(client: &mut Client) {
    #[expect(clippy::disallowed_methods, reason = "the page shows what was saved, and a mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str())), "{leaves:?}");
}

#[track_caller]
fn opens(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(THE_DAY);
}

#[test]
fn ac148a_ac148b_ac148c_ac148d_ac148g_before_its_day_it_is_read_and_followed_and_a_topic_is_added_where_the_next_is_told()
 {
    let (ahead, meets) = (path_of_meeting(ONE, AHEAD), path_of_meeting(GROUP, "2026-12-13"));
    let body = "\nWords before any section.\n\n## Odds\n\nAnd *ends*.\n\n## Decisions\n<!-- APPEND -->\n\n## Topics\n<!-- Tick -->\n\
                - [ ] ~~Dropped~~\n- [ ] ↩ 2026-12-02#abc123 — The talk in [[route]]\n- [ ] ↩ 2026-11-25#abc124 — ~~Never mind~~\n\
                - [x] ↩ 2025-12-30#abc125 — How *long*\n- [ ] The rota\n  - and who draws it\n\nAsk Sam first.\n\n## Notes\n\n## Empty\n";
    let held = |date: &str, topics: &[&str], decisions: &[&str]| {
        (path_of_meeting(ONE, date), meeting(date, "done", &with(topics, decisions)))
    };
    let before = [
        held(LAST, &["Tides", "Time off"], &["Pat is away"]),
        held("2026-11-25", &["Tides"], &[]),
        held("2026-11-18", &[], &["Go by sea"]),
        held("2026-11-11", &[], &[]),
        held("2026-11-04", &["Tides"], &[]),
        held("2026-10-28", &["Tides"], &[]),
        held("2026-10-21", &["Tides"], &[]),
        held("2025-12-30", &["Tides"], &[]),
    ];
    let (harbour, aside) = (path_of_meeting(GROUP, LAST), path_of_meeting(ONE, "2026-12-01"));
    let mut pages = vec![
        (aside.as_str(), meeting("2026-12-01", "archived", EMPTY)),
        (ROUTE, project("The route", &[])),
        (ahead.as_str(), meeting(AHEAD, "planned", body)),
        (HARBOUR, of_the_harbour("11d")),
        (harbour.as_str(), of_series(GROUP, LAST, "done", &with(&["Time off"], &["Go by sea"]))),
    ];
    pages.extend(judged(&ahead));
    pages.extend(before.iter().map(|(path, text)| (path.as_str(), text.clone())));
    let s = saved_with(&pages);
    s.write("pinax.toml", TAGS);
    finishes_the_review(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "how it stands, and its parts, with what to talk about first", |client| {
        at(client, &web, &ahead, EARLIER);
        client.has(under(TITLE).called("nor is the date in the title too"), ["To come", "16 December", "Every week"]);
        client.has(script("document.title").called("the browser keeps a neutral name"), ONE);
        client.has(headings().called("a part with nothing is not there"), [TOPICS, BETWEEN, DECIDED, "Odds", EARLIER]);
        client.has(bar(), [TOPICS, BETWEEN, DECIDED, "Odds"]);
        client.has(first(1, under(TOPICS)).called("the open ones are counted"), ["2"]);
        in_order(client, &[TOPICS, "Dropped", "Ask Sam first.", DECIDED, NOTHING_YET, "Odds", "ends"]);
        client.has(under(DECIDED), [ADD_DECISION, NOTHING_YET]);
        client.shows("Words before any section.");
        client.has(said("You owe Pat"), ["Send the notes 1 day Sent"]);
        client.has(script(BOXES).called("nothing is ticked before its day"), json!([]));
        client.offers("button", ADD);
    });
    step(
        client,
        "a carried topic says since when, a struck one is struck and last, and no mark of the file is shown",
        |client| {
            let told = [
                "The talk in The route Carried over from 2 December",
                "How long Carried over from 30 December 2025",
                "The rota and who draws it",
                "and who draws it",
                "Dropped",
                "Never mind Carried over from 25 November",
            ];
            client.has(said(TOPICS), told);
            let struck = "[...document.querySelectorAll('main li del')].map((at) => at.textContent.trim())";
            client.has(struck, json!(["Dropped", "Never mind"]));
            let marks = ["#", "abc12", "↩", "~~", "Tick", "APPEND", "Decided last time", "Mentioned in"];
            client.waits_for(page_text(), &format!("with its topics and none of {marks:?}"), |text| {
                text.contains("Never mind") && !marks.iter().any(|mark| text.contains(mark))
            });
        },
    );
    step(client, "the six held before it, and the rest when asked for", |client| {
        let six = [
            "2 December 1 decision, 2 topics",
            "25 November 1 topic",
            "18 November 1 decision",
            "11 November No topics or decisions here",
            "4 November 1 topic",
            "28 October 1 topic",
        ];
        client.has(said(EARLIER), six);
        client.click("Show 2 more");
        client.shows("30 December 2025");
        client.has(said(EARLIER), [&six[..], &["21 October 1 topic", "30 December 2025 1 topic"]].concat());
    });
    step(client, "a page a topic names, and back", |client| {
        client.follow("The route");
        is_at(client, ROUTE);
        client.back();
        is_at(client, &ahead);
        client.shows(EARLIER);
    });
    step(client, "one of them has those before it, and the first of all has none", |client| {
        client.follow("25 November");
        is_at(client, &path_of_meeting(ONE, "2026-11-25"));
        client.shows("Held");
        client.has(first(1, said(EARLIER)).called("those before it"), ["18 November 1 decision"]);
        client.follow("30 December 2025");
        is_at(client, &path_of_meeting(ONE, "2025-12-30"));
        client.gone(EARLIER);
        client.shows("Held");
    });
    step(client, "when they meet again, and all their meetings", |client| {
        client.has(band("You meet again", DECIDED), "You meet again 16 December");
        client.follow("16 December");
        is_at(client, &ahead);
        client.shows("To come");
        client.follow("All meetings");
        is_at(client, SERIES);
        client.shows("Next meeting");
    });
    step(client, "nothing a review or evidence holds was sent", |client| {
        let traffic: Vec<_> = client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")).collect();
        assert!(traffic.iter().any(|heard| heard.body.contains("The rota")), "what is sent is read");
        for heard in traffic {
            for word in PRIVATE {
                assert!(!heard.body.contains(word), "{word:?} is told by {}: {}", heard.url, heard.body);
            }
        }
    });
    step(client, "one set aside with no topic has what is between you first", |client| {
        at(client, &web, &aside, "Set aside");
        client.has(headings(), [BETWEEN, DECIDED, EARLIER]);
        client.has(bar(), [BETWEEN, DECIDED]);
    });
    step(client, "a next meeting with no page takes a topic, or says beside the box why not", |client| {
        at(client, &web, HARBOUR, "You meet on 13 December");
        client.has(band("You meet", "Held"), "You meet on 13 December Add");
        adds(client, "~~x~~");
        beside_the_box(client, "a topic cannot start with the carry arrow or be struck through");
        assert!(!is_there(&s, &meets));
        adds(client, "The rota");
        done(client, "Topic added for 13 December");
        client.shows("Next meeting, in 4 days");
        client.has(band("Next meeting", "Held"), "Next meeting, in 4 days 13 December Time off The rota");
        assert!(is_there(&s, &meets) && is_saved(&s, &meets));
        let news = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed')?.innerText.trim()";
        client.until(&format!("({news}) === 'What changed'"));
    });
    step(client, "undone, the page is gone", |client| {
        undone(client);
        client.shows("You meet on 13 December");
        assert!(!is_there(&s, &meets) && !is_saved(&s, &meets));
    });
    step(client, "a person's page names which meeting it is and takes a topic for it", |client| {
        at(client, &web, PAT, "You meet on 13 December");
        client.has(band("You meet", BETWEEN), "You meet on 13 December Harbour weekly Add");
        adds(client, "The ferry");
        done(client, "Topic added for 13 December");
        client.shows("Next meeting, in 4 days");
        let told = "Next meeting, in 4 days 13 December Harbour weekly Time off The ferry Add";
        client.has(band("Next meeting", BETWEEN), told);
    });
}

#[test]
fn ac148b_ac148c_ac148d_ac148e_ac148f_on_its_day_topics_are_ticked_and_added_and_decisions_made_until_it_is_held() {
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let (spaced, unticked) = ("  * [X]  The   bell ", "  * [ ]  The   bell ");
    let body = with(&["The rota", "The bell", "~~Dropped~~"], &["Go by sea"])
        .replace("## Notes\n", "## Notes\n\nPat is *tired*.\n\n- One\n- Two\n")
        .replace("- [ ] The bell", spaced);
    let s = saved_with(&[
        (ROUTE, project("The route", &[])),
        (&path, meeting(TODAY, "planned", &body)),
        (&last, meeting(LAST, "done", &with(&[], &["Ostrand waits for [[route]],\n  and so do we", "Sam steers"]))),
    ]);
    s.write("pinax.toml", TAGS);
    s.keeps_task("Send the notes", &["they-wait", "pat-doe"], "2026-12-08");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "what was decided last time leads, and its notes come before what is decided", |client| {
        at(client, &web, &path, "Decided last time");
        client.has(first(4, under(TITLE)), [CLOSE, "Today", "9 December", "Every week"]);
        let told = "Decided last time, 2 December Ostrand waits for The route, and so do we";
        client.has(band("Decided last time", TOPICS), told);
        client.has(headings(), [TOPICS, BETWEEN, NOTES, DECIDED, EARLIER]);
        the_notes_hold(client, "Pat is *tired*.\n\n- One\n- Two");
        client.has(script(BOXES).called("one struck is no box"), json!([["The rota", false], ["The bell", true]]));
        client.follow("Ostrand waits for The route, and so do we");
        is_at(client, &last);
        client.shows("Held");
        client.back();
        is_at(client, &path);
        client.shows("Decided last time");
    });
    step(client, "a topic is ticked by its box, and the tick is undone", |client| {
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        is_ticked(client, "The rota", true);
        client.has(first(1, under(TOPICS)).called("none is still open"), ["0"]);
        undone(client);
        is_ticked(client, "The rota", false);
        client.has(first(1, under(TOPICS)).called("one is still open"), ["1"]);
        marks_nothing(client);
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &body));
        client.choose("checkbox", "The bell");
        done(client, "Still to talk about: The bell");
        is_ticked(client, "The bell", false);
        let saved = committed(&s, &format!("HEAD:{path}"));
        assert_eq!(saved, meeting(TODAY, "planned", &body.replace(spaced, unticked)), "its line, as it is written");
        undone(client);
        is_ticked(client, "The bell", true);
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &body));
    });
    step(client, "a topic is added by Enter, the box is ready for the next one, and it is undone", |client| {
        let waits = "[...document.querySelectorAll('main form button')].find((at) => at.checkVisibility() && at.textContent.trim() === 'Add')?.matches(':disabled, [aria-disabled=true]')";
        client.has(script(waits).called("nothing is written yet"), true);
        let was = client.waits_for(said(TOPICS), "the three topics there are", |rows| rows.len() == 3);
        client.fill(ADD_TOPIC, TYPED);
        client.press_on(&field(ADD_TOPIC), "Enter");
        done(client, "Topic added for 9 December");
        client.lists(TOPICS, &[&["The rota"], &["The   bell"], &["Who asks the", "port", "?"], &["Dropped"]]);
        client.until(&format!("{TOPIC_BOX}.value === '' && document.activeElement === {TOPIC_BOX}"));
        marks_nothing(client);
        undone(client);
        client.lists(TOPICS, &[&["The rota"], &["The   bell"], &["Dropped"]]);
        client.has(said(TOPICS), was);
    });
    step(client, "a decision is asked for with its reason, and what stops it is said in the dialog", |client| {
        deciding(client);
        let says = [ADD_DECISION, TITLE, WHAT, WHY, "In half a year this is the part you will look for.", "Cancel"];
        client.waits_for(text_of(&format!("{DIALOG}.innerText")), &format!("with all of {says:?}"), |text| {
            says.iter().all(|words| text.contains(words))
        });
        let waits = format!(
            "[...{DIALOG}.querySelectorAll('button')].find((at) => at.textContent.trim() === 'Add').matches(':disabled, [aria-disabled=true]')"
        );
        client.fill(WHAT, "   ");
        client.has_value(&field(WHAT), "   ");
        client.has(script(&waits).called("a decision says what"), true);
        let (before, count) = (state(&s), commits(&s));
        let marker = format!("{DIALOG}.innerText.includes('cannot contain an HTML comment marker')");
        client.fill(WHAT, "Go <!-- by land");
        client.press_on(&field(WHAT), "Enter");
        client.until(&marker);
        assert_eq!(state(&s), before);
        client.fill(WHAT, " Operations   signs off ");
        client.fill(WHY, "It is <!-- quick");
        press_in(client, "[role=dialog]", ADD);
        client.until(&format!("!{DIALOG}.innerText.includes('Saving') && {marker}"));
        assert_eq!(state(&s), before, "nor in the reason");
        let kept = format!("[...{DIALOG}.querySelectorAll('input, textarea')].map((at) => at.value)");
        client.has(
            script(&kept).called("the dialog keeps its words"),
            json!([" Operations   signs off ", "It is <!-- quick"]),
        );
        client.fill(WHY, "It was missed twice,\n\nand Pat  asked.\n");
        press_in(client, "[role=dialog]", ADD);
        done(client, "Decision added");
        no_dialog(client);
        client.lists(DECIDED, &[&["Go by sea"], &["Operations signs off", "It was missed twice, and Pat asked."]]);
        assert_eq!(commits(&s), count + 1);
    });
    step(client, "a decision with no reason is made by Enter and undone", |client| {
        let was = committed(&s, &format!("HEAD:{path}"));
        let line = "- Operations signs off — It was missed twice, and Pat asked.\n";
        deciding(client);
        client.fill(WHAT, "Pat leads");
        client.press_on(&field(WHAT), "Enter");
        done(client, "Decision added");
        no_dialog(client);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), was.replace(line, &format!("{line}- Pat leads\n")));
        undone(client);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), was);
    });
    step(client, "a promise is settled there and comes back, and a new one appears by itself", |client| {
        let before = s.tree();
        client.choose("button", "Sent: Send the notes");
        done(client, "Sent: Send the notes");
        client.waits_for(headings(), &format!("without {BETWEEN:?}"), |headings| {
            headings.contains(&TOPICS.to_owned()) && !headings.contains(&BETWEEN.to_owned())
        });
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.has(said("You owe Pat"), ["Send the notes 1 day Sent"]);
        assert_eq!(s.tree(), before);
        s.keeps_task("Bring the rope", &["they-wait", "pat-doe"], "2026-12-08");
        client.shows("Bring the rope");
    });
    step(client, "a topic no longer there, or in no commit, is not ticked, and it says so", |client| {
        client.hold_answers("/api/*");
        client.choose("checkbox", "The rota");
        s.write(&path, &s.read(&path).replace("The rota", "The new rota"));
        let before = state(&s);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('no longer a topic')"));
        stopped(client, &["“The rota” is no longer a topic of this meeting"]);
        assert_eq!(state(&s), before);
        client.shows("The new rota");
        client.choose("checkbox", "The new rota");
        client.until(&format!("{SAID}.includes('never saved')"));
        stopped(client, &["“The new rota” was never saved", &format!("pinax commit {path}")]);
        assert_eq!(state(&s), before);
        is_ticked(client, "The new rota", false);
        s.pinax(&["commit", &path]).ok();
        client.choose("checkbox", "The new rota");
        done(client, "Talked about: The new rota");
    });
    step(client, "what another did in the meantime is written by nobody", |client| {
        client.does(COUNTS_ANSWERS);
        client.hold_answers("/api/*");
        client.choose("checkbox", "The bell");
        s.write(&path, &s.read(&path).replace(spaced, unticked));
        s.pinax(&["commit", &path]).ok();
        let before = state(&s);
        client.let_answers_come();
        client.until("globalThis.answered === 1");
        is_ticked(client, "The bell", false);
        assert_eq!(state(&s), before, "what the page says already is written by nobody");
    });
    step(client, "what is refused is said beside the box and the words stay, until it is saved", |client| {
        let before = state(&s);
        for (topic, why) in [
            ("The  bell", "'The bell' is already a topic of this meeting."),
            ("The ferry <!-- x", "a topic cannot contain an HTML comment marker."),
            ("~~The ferry~~", "a topic cannot start with the carry arrow or be struck through."),
        ] {
            adds(client, topic);
            beside_the_box(client, why);
            client.waits_for(page_text(), &format!("with why, and nothing to put right: {topic}"), |text| {
                text.contains(why) && !text.contains("Put that right")
            });
            client.has(&format!("{TOPIC_BOX}.value"), topic);
            assert_eq!(state(&s), before, "{topic}");
        }
        s.stage(&path, &(s.read(&path) + "\nAbout to be saved.\n"));
        let before = state(&s);
        adds(client, "The ferry");
        beside_the_box(client, "a session is about to save this page");
        assert_eq!(state(&s), before);
        s.pinax(&["commit", &path]).ok();
        client.choose("button", ADD);
        done(client, "Topic added for 9 December");
        client.until(&format!("!{TOPIC_BOX}.closest('form').innerText.includes('about to save')"));
    });
    step(client, "once held, what was decided comes first and nothing is ticked or added but a decision", |client| {
        write(
            &s,
            TODAY,
            "done",
            &(body.replace("- [ ] The rota", "- [x] The rota").replace(spaced, unticked) + "\n## Odds\n\nAnd ends.\n"),
        );
        client.shows("You meet again");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        client.shows("You meet again");
        client.has(headings(), [DECIDED, TALKED, NOTES, BETWEEN, "Odds", EARLIER]);
        client.has(bar(), [DECIDED, TALKED, NOTES, BETWEEN, "Odds"]);
        client.has(first(1, under(TALKED)).called("all but the one struck"), ["2"]);
        client.has(said(TALKED), ["The rota", "The   bell", "Dropped"]);
        let talked = "[...document.querySelectorAll('main li [role=img]')].filter((at) => at.checkVisibility()).map((at) => at.getAttribute('aria-label'))";
        client.has(&format!("({talked}).filter((name) => name === 'Talked about').length"), 1);
        client.has(script(BOXES).called("what was talked about is no longer ticked"), json!([]));
        client.offers("button", ADD_DECISION);
        client.waits_for(leaves(), "with a decision to add and no topic, as the meeting is held", |leaves| {
            leaves.contains(&ADD_DECISION.to_owned()) && !leaves.contains(&ADD.to_owned())
        });
        client.has(band("You meet again", DECIDED).called("a date with no page"), "You meet again 16 December");
        let links = "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility()).map((at) => at.innerText.trim())";
        client.waits_for(texts(links), "with the meeting before it and none of 16 December to open", |links| {
            links.contains(&"2 December".to_owned()) && !links.contains(&"16 December".to_owned())
        });
    });
    step(client, "the next one, late, is led to by its page, which has nothing to talk about", |client| {
        let late = write(&s, "2026-12-08", "planned", EMPTY);
        client.shows("1 day late");
        client.has(band("You meet again", DECIDED), "You meet again 1 day late 8 December");
        client.follow("8 December");
        is_at(client, &late);
        client.offers("heading", TOPICS);
        client.has(under(TOPICS).called("the box alone, and no count of nothing"), [ADD]);
    });
}

#[test]
fn ac148g_what_others_change_is_marked_where_it_stands_and_back_finds_the_page_as_it_was_left() {
    let s = read_alone();
    let last = write(&s, LAST, "done", &with(&["Tides"], &["Go by sea"]));
    for n in 10..=17 {
        write(&s, &format!("2026-10-{n}"), "done", &with(&["Tides"], &[]));
    }
    let long = "\n## Odds\n\n".to_owned() + &"And ends.\n\n".repeat(60);
    let path = write(&s, TODAY, "planned", &(with(&["The rota", "The bell", "The mooring"], &[]) + &long));
    let ready = with(&["The rota", "The ferry", "The bell", "The mooring"], &["Pat leads"])
        .replace("- [ ] The bell", "- [x] The bell")
        + &long;
    let removed = ready.replace("- [ ] The mooring\n", "");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "what another ticks, adds and removes is marked where it stands", |client| {
        write(&s, TODAY, "planned", &ready);
        client.shows("Pat leads");
        is_ticked(client, "The bell", true);
        client.has(blocks("Changed").called("ticked by another"), ["The bell"]);
        client.has(blocks("Just added"), ["The ferry", "Pat leads"]);
        write(&s, TODAY, "planned", &removed);
        shows_a_block(client, "Removed");
    });
    step(client, "opened again, nothing is marked", |client| {
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        client.shows("Pat leads");
        client.waits_for(leaves(), "with what was added and no mark of it", |leaves| {
            leaves.contains(&"Pat leads".to_owned()) && !leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str()))
        });
    });
    step(client, "back finds it as far down and as unfolded as it was left", |client| {
        client.click("Show 3 more");
        client.shows("10 October");
        client.does("scrollTo(0, 200)");
        client.has(script("scrollY").called("the page is long enough to be left below its top"), 200);
        client.follow("2 December");
        is_at(client, &last);
        client.shows("Held");
        client.back();
        client.shows("10 October");
        client.until("scrollY === 200");
    });
    step(client, "held by another, its parts move and only what is new is marked", |client| {
        write(&s, TODAY, "done", &removed.replace("- [ ] The ferry\n", "- [ ] The ferry\n- [ ] The mast\n"));
        client.shows("You meet again");
        client.has(first(2, headings()), [DECIDED, TALKED]);
        client.has(blocks("Just added").called("what only moved is not new"), ["The mast"]);
        client.waits_for(leaves(), "with what is new, and what only moved not gone", |leaves| {
            leaves.contains(&"Just added".to_owned()) && !leaves.contains(&"Removed".to_owned())
        });
    });
}

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name).getBoundingClientRect();
    return box('Earlier meetings').top > box('What you decided').bottom ? 'below' : 'beside';
})()";

#[test]
fn ac148g_a_session_beside_it_leaves_it_whole_and_a_locked_store_takes_it_away() {
    let s = Sandbox::new().at(NOW).with_hc();
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let key = s.clone_unlocked(&[
        (PAT, &person("Pat Doe")),
        (SERIES, &weekly()),
        (&last, &meeting(LAST, "done", &with(&["Tides"], &["Go by sea"]))),
        (&path, &meeting(TODAY, "planned", &with(&["The rota"], &[]))),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the earlier meetings stand beside it", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, EARLIER);
        client.shows("The rota");
        client.has(BESIDE, "beside");
    });
    step(client, "and below it beside a session", |client| {
        client.choose("button", "Start a session");
        client.shows("ready");
        client.has(BESIDE, "below");
        client.offers("checkbox", "The rota");
        client.fill(ADD_TOPIC, "The bell");
    });
    step(client, "a lock takes every word of it away", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval("document.body.textContent").to_string();
        for word in ["Pat", "The rota", "Go by sea", "2 December", "Every week"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
    });
    step(client, "unlocked, it is there again", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
    });
}

#[test]
fn ac148g_by_keyboard_alone_a_topic_is_added_and_ticked_and_a_decision_made() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &with(&["The rota"], &[])))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "a topic is ticked by Space, and the focus stays on it", |client| {
        tab_to(client, "document.activeElement.matches('main input[type=checkbox]')");
        client.press_on(&named("checkbox", "The rota"), "Space");
        done(client, "Talked about: The rota");
        client.until("document.activeElement.matches('main input[type=checkbox]') && document.activeElement.checked");
    });
    step(client, "topics are added by Enter, in the box and on its button", |client| {
        tab_to(client, &format!("document.activeElement === {TOPIC_BOX}"));
        client.type_on(&field(ADD_TOPIC), "The bell");
        client.press_on(&field(ADD_TOPIC), "Enter");
        done(client, "Topic added for 9 December");
        client.until(&format!("document.activeElement === {TOPIC_BOX} && {TOPIC_BOX}.value === ''"));
        client.type_on(&field(ADD_TOPIC), "The ferry");
        client.press_on(&field(ADD_TOPIC), "Tab");
        client.press_on(&named("button", ADD), "Enter");
        client.lists(TOPICS, &[&["The rota"], &["The bell"], &["The ferry"]]);
        client.until(&format!("document.activeElement === {TOPIC_BOX}"));
    });
    step(client, "a decision is made by Ctrl and Enter, and the focus is back on its button", |client| {
        tab_to(client, &format!("{FOCUSED} === {ADD_DECISION:?}"));
        client.press_on(&named("button", ADD_DECISION), "Enter");
        client.until("document.activeElement.matches('[role=dialog] input')");
        client.type_on(&field(WHAT), "Pat leads");
        client.press_on(&field(WHAT), "Tab");
        client.type_on(&field(WHY), "She asked");
        client.press_on(&field(WHY), "Control+Enter");
        done(client, "Decision added");
        no_dialog(client);
        client.until(&format!("{FOCUSED} === {ADD_DECISION:?}"));
    });
    step(client, "and undone", |client| {
        let is_undo = format!("{FOCUSED} === {UNDO:?}");
        tab_to(client, &is_undo);
        client.press_on(&focus_where(&is_undo), "Enter");
        done(client, "Undone");
        let text = s.read(&path);
        assert!(
            text.contains("- [x] The rota\n- [ ] The bell\n- [ ] The ferry\n") && !text.contains("Pat leads"),
            "{text}"
        );
    });
}

#[test]
fn ac148g_it_reads_in_light_wide_and_in_dark_narrow_before_during_and_after() {
    let zeros = "0".repeat(300);
    let long = [format!("1{zeros}"), "Unbroken".repeat(20)];
    let [first, second] = long.each_ref().map(String::as_str);
    let topics = with(
        &[first, second, "~~Dropped~~", "↩ 2026-12-02#abc123 — The rota"],
        &[first, &format!("Pat leads — {second}")],
    );
    let of = |date: &str, status: &str, body: &str| (path_of_meeting(ONE, date), meeting(date, status, body));
    let (ahead, today, last) =
        (of(AHEAD, "planned", &topics), of(TODAY, "planned", &topics), of(LAST, "done", &topics));
    let bare = of("2026-10-01", "done", EMPTY);
    let earlier: Vec<_> = (10..18).map(|n| of(&format!("2026-11-{n}"), "done", &topics)).collect();
    let fortnight =
        (HARBOUR.to_owned(), series_page(second, &["pat-doe", "sam-roe"], "").replace("cadence: 1w", "cadence: 2w"));
    let every: Vec<(&str, String)> = [&ahead, &today, &last, &bare, &fortnight]
        .into_iter()
        .chain(&earlier)
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let s = saved_with(&every);
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([
        owed(1, first, &["they-wait", "pat-doe"], "2026-11-01"),
        owed(2, second, &["i-wait", "pat-doe"], "2026-12-08")
    ]));
    let client = &mut s.client();
    for shape in SHAPES {
        let web = s.serve(&[]);
        step(client, "before its day", |client| {
            opens(client, &web, shape);
            at(client, &web, &ahead.0, TOPICS);
            reads_well(client, "before its day", shape);
        });
        step(client, "held", |client| {
            at(client, &web, &last.0, "You meet again");
            reads_well(client, "held", shape);
        });
        step(client, "the series, its next meeting with no page", |client| {
            at(client, &web, HARBOUR, "You meet on 15 December");
            reads_well(client, "the series", shape);
        });
        step(client, "on its day, a topic refused", |client| {
            at(client, &web, &today.0, "Decided last time");
            adds(client, "The rota");
            beside_the_box(client, "is already a topic of this meeting");
            reads_well(client, "the day of the meeting, a topic refused", shape);
            client.waits_for(long_lines(), &format!("some, none past 80 characters, in {}", shape.0), |lines| {
                !lines.is_empty() && lines.iter().all(|(_, characters)| *characters <= 80)
            });
        });
        step(client, "the decision's dialog", |client| {
            at(client, &web, &bare.0, NOTHING_YET);
            deciding(client);
            reads_well(client, "the decision's dialog", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
    }
}

fn noted(body: &str, words: &str) -> String {
    body.replace("## Notes\n", &format!("## Notes\n\n{words}\n"))
}

fn notes(was: &str, to: &str) -> Value {
    json!({"notes": {"was": was, "to": to}})
}

fn closes(notes: &str, next: Option<&str>) -> Value {
    json!({"closes": {"was": notes, "to": notes, "next": next}})
}

#[track_caller]
fn is_stopped(app: &mut Asking, s: &Sandbox, path: &str, change: &Value, says: &[&str]) {
    let before = state(s);
    let answer = app.post("/api/meeting", &asks_to(path, change));
    let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{change}: it was made: {answer}"));
    for words in says {
        assert!(said.contains(words), "{change}: expected {words:?} in {said:?}");
    }
    assert_eq!(answer["stopped"]["undo"], Value::Null, "{change}: nothing to undo");
    assert_eq!(state(s), before, "{change}: {said}");
}

fn closing(sheet: &Sheet) -> (String, Vec<String>, String) {
    let closes = &sheet.0["meeting"]["closes"];
    let along = closes["along"].as_array().unwrap_or_else(|| panic!("no closing: {}", sheet.0["meeting"]));
    let next = &closes["next"];
    let (planned, chosen) = (&next["planned"], &next["chosen"]);
    let when = match (planned.is_object(), chosen.is_object()) {
        (true, false) => joined(&[&planned["said"], &json!(";"), &planned["on"]]),
        (false, true) => {
            format!("{} from {}", chosen["on"].as_str().unwrap_or("none"), chosen["from"].as_str().expect("a day"))
        }
        _ => next.as_str().expect("no next meeting").to_owned(),
    };
    (closes["talked"].as_str().expect("how many").to_owned(), along.iter().map(words).collect(), when)
}

#[test]
fn ac149a_from_its_day_until_it_is_held_the_notes_are_a_box_with_what_the_page_holds_as_markdown() {
    let s = read_alone();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let written = "<!-- Kept. -->\nPat is *tired*.\n\n```\n# in code\n```\n\n- One";
    for (date, status, is_a_box) in [
        (TODAY, "planned", true),
        ("2026-12-05", "active", true),
        (AHEAD, "planned", false),
        (LAST, "done", false),
        ("2026-12-03", "archived", false),
    ] {
        let path = write(&s, date, status, &noted(EMPTY, written));
        let meeting = Sheet(app.sheet(&path)).0["meeting"].clone();
        let text = if is_a_box { json!(written) } else { Value::Null };
        assert_eq!(meeting["notes"]["text"], text, "{date} {status}");
        assert_eq!(meeting["closes"].is_object(), is_a_box, "{date} {status}: it is closed from its day on, once");
    }
    let path = write(&s, TODAY, "planned", "\nOnly words.\n");
    let sheet = Sheet(app.sheet(&path));
    assert_eq!((&sheet.0["meeting"]["notes"]["text"], sheet.under(NOTES).len()), (&json!(""), 0));
}

#[test]
fn ac149a_ac149b_notes_are_saved_as_one_commit_of_what_is_under_their_heading_and_undone_byte_for_byte() {
    let ends = "\n## Odds\n\nAnd ends.\n";
    let first = "## Topics\n- [ ] The rota\n\n## Notes\n\nFirst.\n\n\n## Decisions\n- Go by sea\n";
    let long = "Pat is *tired*.\n\n- One\n- Two\n\n```sh\n# in code\n```\n\n### Fine\n\n#tag, and a # b";
    let of = |text: &str| format!("\n{first}{ends}").replace("First.", text);
    let bare = "\n## Topics\n\n## Notes\n\n## Decisions\n".to_owned() + ends;
    let cases = [
        ("2026-12-09", bare.clone(), "", long, noted(&bare, long)),
        ("2026-12-08", of("First."), "First.", long, of(long)),
        ("2026-12-07", noted(&bare, "First."), "First.\n", "  \n", bare.clone()),
        (
            "2026-12-06",
            format!("\nOnly words.\n{ends}"),
            "",
            "First.",
            format!("\nOnly words.\n{ends}\n## Notes\n\nFirst.\n"),
        ),
        ("2026-12-05", format!("{ends}\n## Notes\nFirst."), "First.", "Second.", format!("{ends}\n## Notes\nSecond.")),
        ("2026-12-04", of("<!-- Kept. -->\nFirst."), "<!-- Kept. -->\nFirst.", "Second.", of("Second.")),
    ];
    let pages: Vec<(String, String)> =
        cases.iter().map(|(date, body, ..)| (path_of_meeting(ONE, date), meeting(date, "planned", body))).collect();
    let s = saved_with(&pages.iter().map(|(path, text)| (path.as_str(), text.clone())).collect::<Vec<_>>());
    for (path, text) in &pages {
        s.write(path, &text.replace("And ends.", "An agent is writing."));
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (was, others) = (state(&s), differences(&s));
    for (date, _, held, to, want) in &cases {
        let (path, count) = (path_of_meeting(ONE, date), commits(&s));
        let undo = makes(&mut app, &path, &notes(held, to), "Notes saved");
        let want = meeting(date, "planned", want);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), want, "{date}: the notes and nothing else");
        assert_eq!(s.read(&path), want.replace("And ends.", "An agent is writing."), "{date}");
        assert_eq!(
            (touched(&s), message(&s), commits(&s)),
            (vec![path.clone()], "resources: 1 file".into(), count + 1)
        );
        assert_eq!(differences(&s), others, "{date}: what others wrote stays theirs");
        assert_eq!(Sheet(app.sheet(&path)).0["meeting"]["notes"]["text"], to.trim(), "{date}");
        takes_back(&mut app, &undo);
        let back = state(&s);
        assert_eq!((&back.index, &back.files), (&was.index, &was.files), "{date}: every byte is back");
        assert_eq!(commits(&s), count + 2, "{date}: undone in one commit");
    }
    assert_eq!(app.news(), Vec::<Vec<String>>::new(), "what the app wrote is no news");
}

#[test]
fn ac149b_notes_changed_since_or_that_would_end_the_section_are_not_saved_and_it_says_why() {
    let (path, late) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, "2026-12-08"));
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &noted(EMPTY, "First."))),
        (&late, meeting("2026-12-08", "planned", EMPTY)),
    ]);
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (to, named) in [
        ("One\n\n# Later\n\nTwo", "“# Later”"),
        ("## Later", "“## Later”"),
        ("One\n#\tTabbed", "“# Tabbed”"),
        ("  ## Set in", "“## Set in”"),
        ("Fine\n\nBudget\n---\nTwo", "“Budget”"),
        ("Budget\n===", "“Budget”"),
        ("- One\n\n## After a list", "“## After a list”"),
    ] {
        is_stopped(&mut app, &s, &path, &notes("First.", to), &[named, "###"]);
    }
    for (to, named) in [("One\n\n```rust\nlet two;", "“```rust”"), ("One\n<!-- a remark", "“<!-- a remark”")] {
        is_stopped(&mut app, &s, &path, &notes("First.", to), &[named, "never closed"]);
    }

    s.write(&path, &s.read(&path).replace("First.", "First, by an agent."));
    is_stopped(&mut app, &s, &path, &notes("First.", "Mine."), &["changed since you opened them"]);
    let answer = app.post("/api/meeting", &asks_to(&path, &notes("First.", "Mine.")));
    assert_eq!(answer["stopped"]["notes"], "First, by an agent.", "what is there now comes with it");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["then close the meeting again"]);
    makes(&mut app, &path, &notes("First, by an agent.", "Mine."), "Notes saved");
    assert_eq!(s.read(&path), meeting(TODAY, "planned", &noted(EMPTY, "Mine.")), "saved again, they take its place");
    assert_eq!(status(&s), "");

    s.stage(&path, &(s.read(&path) + "\nAbout to be saved.\n"));
    is_stopped(&mut app, &s, &path, &notes("Mine.", "More."), &["a session is about to save this page"]);
    back_to(&s, &start);
    let undo = makes(&mut app, &late, &notes("", "Mine."), "Notes saved");
    s.write(&late, &s.read(&late).replace("Mine.", "Theirs."));
    app.is_not_undone(&s, undo.as_str().expect("an undo"), "the notes were changed", "changed since");
    let unsaved = write(&s, "2026-12-07", "planned", EMPTY);
    is_stopped(&mut app, &s, &unsaved, &notes("", "Mine."), &["was never saved", &format!("pinax commit {unsaved}")]);
}

#[test]
fn ac149c_the_next_meeting_is_the_one_planned_or_the_first_date_of_its_cadence_after_today() {
    let s = alone_at("2026-12-24T09:00:00Z");
    let late = write(&s, "2026-12-01", "planned", EMPTY);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let nothing = "There were no topics.".to_owned();
    assert_eq!(
        closing(&Sheet(app.sheet(&late))),
        (nothing.clone(), vec![], "2026-12-29 from 2026-12-25".to_owned()),
        "a weekly meeting of 1 December closed on 24 December"
    );
    drop(web);

    let s = read_alone();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (date, every, next) in [
        (TODAY, "1w", "2026-12-16"),
        ("2026-12-02", "1w", "2026-12-16"),
        ("2026-12-01", "2w", "2026-12-15"),
        (TODAY, "6w", "2027-01-20"),
        ("2026-11-20", "1d", "2026-12-10"),
        ("2026-10-31", "1m", "2026-12-31"),
        (TODAY, "", "none"),
    ] {
        s.write(
            SERIES,
            &weekly().replace(
                "cadence: 1w\n",
                &if every.is_empty() { String::new() } else { format!("cadence: {every}\n") },
            ),
        );
        let path = write(&s, date, "planned", EMPTY);
        let want = (nothing.clone(), vec![], format!("{next} from 2026-12-10"));
        assert_eq!(closing(&Sheet(app.sheet(&path))), want, "{date}, every {every}");
        fs::remove_file(s.store().join(&path)).expect("a meeting removed");
    }

    s.write(SERIES, &weekly());
    let today = write(&s, TODAY, "planned", EMPTY);
    write(&s, AHEAD, "archived", EMPTY);
    let when = |app: &mut Asking, path: &str| closing(&Sheet(app.sheet(path))).2;
    assert_eq!(when(&mut app, &today), "2026-12-23 from 2026-12-10", "one set aside has its day already");
    write(&s, "2026-12-18", "planned", EMPTY);
    write(&s, "2026-12-30", "planned", EMPTY);
    assert_eq!(when(&mut app, &today), "You meet again on 18 December ; 2026-12-18", "the first planned after it");
    let earlier = write(&s, "2026-12-05", "planned", EMPTY);
    assert_eq!(when(&mut app, &today), "You meet again on 18 December ; 2026-12-18", "one forgotten before it is none");
    assert_eq!(when(&mut app, &earlier), "You meet again today ; 2026-12-09");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    assert_eq!(when(&mut app, &today), "over", "a series that ended has no next meeting");
}

#[test]
fn ac149c_closing_says_how_many_were_talked_about_and_which_come_along() {
    let s = read_alone();
    s.write(ROUTE, &project("The route", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    write(&s, LAST, "done", &with(&["Tides", "~~Time off~~"], &[]));
    let carried = ["The rota", "The bell", "~~Dropped~~", "↩ 2026-11-25#abc123 — Who *leads* [[route]]"];
    let body = with(&carried, &[]).replace("- [ ] The rota", "- [x] The rota");
    let path = write(&s, TODAY, "planned", &body);
    let (talked, along, _) = closing(&Sheet(app.sheet(&path)));
    assert_eq!(talked, "You talked about 1 of 3 topics.");
    assert_eq!(along, ["Tides", "The bell", "Who leads The route"], "with one left open before it");
    write(&s, AHEAD, "planned", &with(&["The ferry", "↩ 2026-11-25#abc123 — ~~Who leads~~"], &[]));
    let (_, along, when) = closing(&Sheet(app.sheet(&path)));
    assert_eq!(along, ["Tides", "The bell"], "one struck there on purpose does not come back");
    assert_eq!(when, "You meet again on 16 December ; 2026-12-16");
    write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    assert_eq!(closing(&Sheet(app.sheet(&path))).0, "You talked about 0 of 1 topic.");
}

type Closes<'a> = (&'a str, &'a str, Option<&'a str>, Option<(&'a str, String)>);

#[test]
fn ac149c_ac149d_closing_is_one_commit_of_what_pinax_done_and_pinax_meet_write_and_undone_byte_for_byte() {
    let last = path_of_meeting(ONE, "2026-11-25");
    let carried = "↩ 2026-11-25#67e1ed — Tides";
    let body = with(&[carried, "The rota", "The bell"], &["Go by sea"]).replace("- [ ] The rota", "- [x] The rota")
        + "\n## Odds\n\nAnd ends.\n";
    let planned = noted(&with(&[carried, "The ferry"], &[]), "Early.") + "\n## Odds\n\nAnd ends.\n";
    let cases: [Closes; 6] = [
        ("the date offered", TODAY, Some(AHEAD), None),
        ("another day", TODAY, Some("2026-12-11"), None),
        ("a meeting planned", TODAY, Some(AHEAD), Some((AHEAD, planned.clone()))),
        ("no date", TODAY, None, None),
        ("days after it was held", "2026-12-01", Some("2026-12-15"), None),
        ("late, the next one today", "2026-12-01", Some(TODAY), Some((TODAY, planned))),
    ];
    for (what, on, next, there) in cases {
        let (path, ahead) = (path_of_meeting(ONE, on), next.map(|next| path_of_meeting(ONE, next)));
        let mut pages = vec![
            (path.as_str(), meeting(on, "planned", &body)),
            (last.as_str(), meeting("2026-11-25", "done", &with(&["Tides"], &[]))),
        ];
        let is_planned = there.is_some();
        if let (Some(ahead), Some((date, body))) = (&ahead, there) {
            pages.push((ahead, meeting(date, "planned", &body)));
        }
        let s = saved_with(&pages);
        s.write("pinax.toml", TAGS);
        sends_the_notes(&s);
        let aside = |s: &Sandbox, path: &str| s.write(path, &s.read(path).replace("And ends.", "An agent is writing."));
        aside(&s, &path);
        if is_planned {
            aside(&s, ahead.as_deref().expect("a page"));
        }
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let (was, others, count) = (state(&s), differences(&s), commits(&s));
        let day = |app: &mut Asking| app.get("/api/day").to_string();
        let list = |app: &mut Asking| app.get("/api/list?of=meetings").to_string();
        let around = |app: &mut Asking| (day(app), list(app), app.sheet(PAT)["to_come"].clone());
        let open = around(&mut app);
        assert!(open.0.contains(&path) && open.1.contains(&path), "{what}: it is still to be held");
        let change = json!({"closes": {"was": "", "to": "Pat is tired.\n", "next": next}});
        let undo = makes(&mut app, &path, &change, CLOSED);
        let both: Vec<String> = ahead.iter().chain([&path]).cloned().collect();
        let mut found = touched(&s);
        found.sort();
        let mut want = both.clone();
        want.sort();
        assert_eq!((found, commits(&s)), (want, count + 1), "{what}: one commit");
        assert_eq!(message(&s), if both.len() == 1 { "resources: 1 file" } else { "resources: 2 files" });
        assert_eq!(differences(&s), others, "{what}: what others wrote stays theirs");
        let saved: Vec<String> = both.iter().map(|path| committed(&s, &format!("HEAD:{path}"))).collect();
        assert!(!day(&mut app).contains(&path) && !list(&mut app).contains(&path), "{what}: it is over");
        let told = coming(&Sheet(app.sheet(PAT)));
        let held = Sheet(app.sheet(&path));
        assert_eq!((held.facts()[0].as_str(), held.under(NOTES)), ("Held", vec!["Pat is tired.".to_owned()]));
        match &ahead {
            Some(ahead) => {
                assert!(list(&mut app).contains(ahead.as_str()), "{what}");
                assert!(told.starts_with("Next meeting") && told.contains("The bell"), "{what}: {told}");
                assert_eq!(held.0["meeting"]["lead"]["path"], json!(ahead), "{what}: the next opens from its band");
            }
            None => assert_eq!(told, "You meet on 16 December Add", "{what}: no page is made"),
        }
        assert_eq!(app.news(), Vec::<Vec<String>>::new(), "{what}: what the app wrote is no news");

        takes_back(&mut app, &undo);
        assert_eq!((touched(&s).len(), commits(&s)), (both.len(), count + 2), "{what}: undone in one commit");
        assert_eq!(around(&mut app), open, "{what}: the day, the list and the person's page are as they were");
        let mut kept = was.files.clone();
        let text = String::from_utf8(kept[&path].clone()).expect("a text");
        kept.insert(path.clone(), noted(&text, "Pat is tired.").into_bytes());
        assert_eq!(state(&s).files, kept, "{what}: every byte is back, but for the notes, which stay");
        assert_eq!(committed(&s, &format!("HEAD:{path}")), meeting(on, "planned", &noted(&body, "Pat is tired.")));
        assert_eq!(differences(&s), others, "{what}: undone, what others wrote stays theirs");

        back_to(&s, "HEAD");
        s.write("pinax.toml", TAGS);
        s.pinax(&["done", &path]).ok();
        if let Some(next) = next {
            s.pinax(&["meet", ONE, "--date", next]).ok();
        }
        let by_hand: Vec<String> = both.iter().map(|path| s.read(path)).collect();
        assert_eq!(saved, by_hand, "{what}: the bytes `pinax done` and `pinax meet` write");
    }
}

#[test]
fn ac149c_what_stops_closing_is_said_and_neither_page_is_changed() {
    let (path, ahead) = (path_of_meeting(ONE, "2026-12-03"), path_of_meeting(ONE, AHEAD));
    let s = saved_with(&[(&path, meeting("2026-12-03", "planned", &noted(&with(&["The rota"], &[]), "First.")))]);
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for day in [TODAY, "2026-12-05", "2026-12-03", LAST] {
        is_stopped(&mut app, &s, &path, &closes("First.", Some(day)), &["after today"]);
    }
    is_stopped(&mut app, &s, &path, &closes("Other.", Some(AHEAD)), &["changed since you opened them"]);
    let ends = json!({"closes": {"was": "First.", "to": "One\n## Later", "next": AHEAD}});
    is_stopped(&mut app, &s, &path, &ends, &["“## Later”"]);

    write(&s, AHEAD, "archived", EMPTY);
    s.commit_all_past_the_gate("resources: 1 file");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["16 December", "already"]);
    write(&s, AHEAD, "planned", EMPTY);
    makes(&mut app, &path, &closes("First.", Some(AHEAD)), CLOSED);
    let sides = [s.read(&ahead), committed(&s, &format!("HEAD:{ahead}"))];
    assert!(sides.iter().all(|side| side.contains("— The rota")), "planned in the file is planned: {sides:?}");
    assert!(sides[0].contains("status: planned") && sides[1].contains("status: archived"), "{sides:?}");
    back_to(&s, &start);
    write(&s, AHEAD, "planned", EMPTY);
    s.commit_all_past_the_gate("resources: 1 file");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    for on in [AHEAD, TODAY] {
        is_stopped(&mut app, &s, &path, &closes("First.", Some(on)), &["not active"]);
    }
    s.write(SERIES, &weekly());
    for next in [None, Some("2026-12-17")] {
        is_stopped(&mut app, &s, &path, &closes("First.", next), &["planned", "16 December"]);
    }
    s.stage(&ahead, &(s.read(&ahead) + "\nAbout to be saved.\n"));
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["a session is about to save this page"]);
    back_to(&s, &start);
    let unsaved = write(&s, AHEAD, "planned", EMPTY);
    let says = ["was never saved", &format!("pinax commit {unsaved}")];
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &says);
    fs::remove_file(s.store().join(&unsaved)).expect("a meeting removed");
    s.write(&unsaved, "No meeting at all.\n");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &[&unsaved]);
    fs::remove_file(s.store().join(&unsaved)).expect("a file removed");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["not active"]);
    makes(&mut app, &path, &closes("First.", None), CLOSED);
}

#[test]
fn ac149d_undoing_a_close_is_refused_when_what_it_wrote_on_either_page_was_changed_since() {
    let (path, ahead) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD));
    let body = with(&["The rota"], &[]);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &body))]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let change = closes("", Some(AHEAD));
    let start = head(&s);
    let since: [(&str, Since, &str); 6] = [
        ("the next one was written on", |s, path| s.write(path, &(s.read(path) + "\nMore.\n")), "changed since"),
        (
            "its topic was ticked, and saved",
            |s, path| {
                s.write(path, &s.read(path).replace("- [ ] ↩", "- [x] ↩"));
                s.pinax(&["commit", path]).ok();
            },
            "changed since",
        ),
        ("the next one is gone", |s, path| fs::remove_file(s.store().join(path)).expect("removed"), "changed since"),
        (
            "the next one is linked to",
            |s, path| s.write(PAT, &(s.read(PAT) + &format!("\nSee [[{}]].\n", path.trim_end_matches(".md")))),
            "linked to by now",
        ),
        (
            "it was set aside",
            |s, _| {
                let path = path_of_meeting(ONE, TODAY);
                s.write(&path, &s.read(&path).replace("status: done", "status: archived"));
            },
            "changed since",
        ),
        (
            "it was finished on another day",
            |s, _| {
                let path = path_of_meeting(ONE, TODAY);
                s.write(&path, &s.read(&path).replace("finished: 2026-12-09", "finished: 2026-12-08"));
            },
            "changed since",
        ),
    ];
    for (what, since, says) in since {
        let undo = app.makes("/api/meeting", &asks_to(&path, &change));
        since(&s, &ahead);
        app.is_not_undone(&s, &undo, what, says);
        back_to(&s, &start);
    }

    let late = write(&s, "2026-12-02", "planned", &body);
    fs::remove_file(s.store().join(&path)).expect("a meeting removed");
    s.commit_all_past_the_gate("resources: 1 file");
    let undo = makes(&mut app, &late, &change, CLOSED);
    assert!(s.read(&late).contains("updated: 2026-12-09"), "closing dates the page");
    let decided = "## Decisions\n- Pat leads\n";
    s.write(&late, &s.read(&late).replace("## Decisions\n", decided));
    takes_back(&mut app, &undo);
    let (text, want) = (s.read(&late), body.replace("## Decisions\n", decided));
    assert!(text.ends_with(&want) && !is_there(&s, &ahead), "what was written there since stays: {text}");
    assert!(text.contains("status: planned\n") && !text.contains("finished:"), "{text}");
    assert!(text.contains("updated: 2026-12-02\n"), "and the page is dated as before: {text}");
    back_to(&s, &start);

    write(&s, AHEAD, "planned", &with(&["The ferry"], &[]));
    s.commit_all_past_the_gate("resources: 1 file");
    let start = head(&s);
    let undo = makes(&mut app, &path, &change, CLOSED);
    s.write(&ahead, &s.read(&ahead).replace("- [ ] The ferry\n", "- [x] The ferry\n- [ ] The mast\n"));
    takes_back(&mut app, &undo);
    let text = s.read(&ahead);
    assert!(text.contains("- [x] The ferry\n- [ ] The mast\n") && !text.contains("The rota"), "{text}");
    back_to(&s, &start);
    let undo = app.makes("/api/meeting", &asks_to(&path, &change));
    s.write(&ahead, &s.read(&ahead).replace("— The rota", "— ~~The rota~~"));
    app.is_not_undone(&s, &undo, "the topic it carried was struck", "changed since");
    back_to(&s, &start);
    let undo = app.makes("/api/meeting", &asks_to(&path, &change));
    fs::remove_file(s.store().join(&ahead)).expect("a meeting removed");
    app.is_not_undone(&s, &undo, "the page it put topics on is gone", "changed since");
}

#[test]
fn ac149a_ac149c_notes_and_closing_are_taken_by_a_meeting_from_its_day_until_it_is_held_and_by_no_other_page() {
    let (today, ahead, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD), path_of_meeting(ONE, LAST));
    let (judged, kept) = ("resources/n-abc130.md", "resources/n-abc131.md");
    let s = saved_with(&[
        (ROUTE, project("The route", &[])),
        (&today, meeting(TODAY, "planned", EMPTY)),
        (&ahead, meeting(AHEAD, "planned", EMPTY)),
        (&last, meeting(LAST, "done", EMPTY)),
        ("areas/example-area.md", fm("Work", "area", "active", &[], "")),
        (judged, review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", EMPTY)),
        (kept, evidence_page(Some("pat-doe"), &["- 2026-12-02 — steered"]) + EMPTY),
    ]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = state(&s);
    let others = [
        &ahead,
        &last,
        SERIES,
        ROUTE,
        PAT,
        judged,
        kept,
        "log.md",
        "index.md",
        "resources/none.md",
        "../outside.md",
        "",
    ];
    let changes = [(notes("", "Mine."), "Notes saved"), (closes("Mine.", Some(AHEAD)), CLOSED)];
    for (change, says) in &changes {
        let before = state(&s);
        for other in others {
            let said = app.answer("POST", "/api/meeting", &asks_to(other, change).to_string());
            assert!((400..500).contains(&said.status), "{other}, {change}: {} {}", said.status, said.body);
            assert_eq!(state(&s), before, "{other}, {change}");
        }
        for header in FROM_ELSEWHERE {
            let said = app.answer_sent_with(header, "/api/meeting", &asks_to(&today, change).to_string());
            assert_eq!((said.status, state(&s)), (403, before.clone()), "{header:?}, {change}");
        }
        makes(&mut app, &today, change, says);
    }
    assert_ne!(state(&s), before);
    let before = state(&s);
    let bad = [json!({"closes": {"was": "", "to": ""}}), json!({"closes": {"was": "", "to": "", "next": "soon"}})];
    for change in bad.iter().chain([&json!({"notes": {"to": "Mine."}})]) {
        let said = app.answer("POST", "/api/meeting", &asks_to(&today, change).to_string());
        assert!((400..500).contains(&said.status), "{change}: {} {}", said.status, said.body);
        assert_eq!(state(&s), before, "{change}");
    }
}

#[track_caller]
fn beside_the_notes(client: &mut Client, words: &str) {
    client.until(&format!("{NOTES_BOX}?.closest('section').innerText.includes({words:?})"));
    client.until(&format!("{SAID}.includes({words:?})"));
}

#[track_caller]
fn the_notes_hold(client: &mut Client, words: &str) {
    client.until(&format!("{NOTES_BOX}?.value === {words:?}"));
}

fn is_above(theirs: &str) -> String {
    format!(
        "(() => {{
            const held = [...{NOTES_BOX}.closest('section').querySelectorAll('p')];
            const theirs = held.find((at) => at.textContent === {theirs:?});
            return theirs?.getBoundingClientRect().bottom <= {NOTES_BOX}.getBoundingClientRect().top;
        }})()"
    )
}

fn opening(path: &str) -> String {
    format!(
        "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility() && decodeURIComponent(at.pathname) === '/{path}')
            .map((at) => at.textContent)"
    )
}

fn asks_before_it_closes() -> Reading<Value> {
    let closes = "(() => {
        const closes = new Event('beforeunload', { cancelable: true });
        return !dispatchEvent(closes);
    })()";
    script(closes).called("whether the window asks before it closes")
}

const ASKED_OF_THE_MEETING: &str = "globalThis.asked.filter((at) => String(at).includes('/api/meeting'))";

fn the_notes() -> Part {
    waiting::at("main textarea[aria-label=\"Notes\"]:visible")
}

#[track_caller]
fn leaves_the_notes_as_they_were(client: &mut Client) {
    client.does(LISTS_WHAT_IS_ASKED);
    client.focuses(&the_notes());
    client.press_on(&the_notes(), "Tab");
    client.until(&format!("document.activeElement !== {NOTES_BOX}"));
    #[expect(clippy::disallowed_methods, reason = "the box was left, and what leaving it saves is asked for at once")]
    let asked = client.eval(ASKED_OF_THE_MEETING);
    assert_eq!(asked, json!([]), "left as it was, it writes nothing");
}

const REPLACE: &str = "Replace what is there with my words";

const CHANGED_SINCE: &str = "The notes were changed since you opened them. Your words are still here: you can put them in place of what is there now.";

#[test]
fn ac202b_notes_changed_since_say_what_can_be_done_with_the_words_typed_on_saving_and_on_closing() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &noted(EMPTY, "First.")))]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.write(&path, &s.read(&path).replace("First.", "First, by an agent."));
    let closes_typed = json!({"closes": {"was": "First.", "to": "Mine.", "next": AHEAD}});
    let read_first =
        "The notes were changed since you opened them. Read what is there now, then close the meeting again.";
    for (change, says) in [
        (notes("First.", "Mine."), CHANGED_SINCE),
        (closes_typed, CHANGED_SINCE),
        (closes("First.", Some(AHEAD)), read_first),
    ] {
        let before = state(&s);
        let answer = app.post("/api/meeting", &asks_to(&path, &change));
        assert_eq!(answer["stopped"]["said"], says, "{change}");
        assert_eq!(state(&s), before, "{change}: nothing is written");
    }
}

#[track_caller]
fn asks_to_close(client: &mut Client) -> String {
    client.choose("button", CLOSE);
    let dialog = text_of(&format!("{DIALOG}.innerText.replaceAll(/\\s+/g, ' ')"));
    client.waits_for(dialog, "the dialog that closes it, whole", |text| {
        text.contains("Close this meeting") && text.contains(CLOSE_IT)
    })
}

const COUNTS_ANSWERS: &str = "void (() => {
    globalThis.answered = 0;
    const real = globalThis.fetch;
    globalThis.fetch = async (at, given) => {
        const answer = await real(at, given);
        if (String(at).includes('/api/meeting')) globalThis.answered += 1;
        return answer;
    };
})()";

const OFFERS: &str = "Every week makes it Wednesday 16 December. Choose another day, or leave it empty";

fn next_day() -> Reading<Value> {
    script(&format!("{DIALOG}.querySelector('input[type=date]')?.value ?? null"))
}

#[test]
fn ac149a_ac149b_notes_are_kept_as_the_box_is_left_and_nothing_typed_is_lost() {
    let path = path_of_meeting(ONE, TODAY);
    let body = with(&["The rota"], &[]);
    let other = path_of_meeting(GROUP, TODAY);
    let theirs = of_series(GROUP, TODAY, "planned", &noted(EMPTY, "Of the harbour."));
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &noted(&body, "Pat is *tired*.\n\n- One"))),
        (HARBOUR, of_the_harbour("1w")),
        (&other, theirs.clone()),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let holds = |words: &str| meeting(TODAY, "planned", &noted(&body, words));
    let saved = |s: &Sandbox| committed(s, &format!("HEAD:{}", path_of_meeting(ONE, TODAY)));

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "the notes are a box, saved as it is left, and once", |client| {
        at(client, &web, &path, TOPICS);
        the_notes_hold(client, "Pat is *tired*.\n\n- One");
        let count = commits(&s);
        client.fill(NOTES, "Pat rested.");
        client.has(asks_before_it_closes().called("these words are not saved yet"), true);
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert_eq!((saved(&s), commits(&s)), (holds("Pat rested."), count + 1));
        client.has(asks_before_it_closes(), false);
        leaves_the_notes_as_they_were(client);
        client.offers("button", UNDO);
        assert_eq!(commits(&s), count + 1, "left as it was, it writes nothing");
        marks_nothing(client);
    });
    step(client, "Ctrl and Enter saves them and the box keeps the focus, and Undo takes them back", |client| {
        client.focuses(&the_notes());
        client.press_on(&the_notes(), "Control+End");
        client.type_on(&the_notes(), " And ate.");
        client.press_on(&the_notes(), "Control+Enter");
        client.until(&format!("!{NOTES_BOX}.closest('section').innerText.includes('Saving')"));
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s), holds("Pat rested. And ate."));
        client.has(&format!("document.activeElement === {NOTES_BOX}"), true);
        client.choose("button", UNDO);
        the_notes_hold(client, "Pat rested.");
        assert_eq!(saved(&s), holds("Pat rested."));
    });
    step(client, "left by a tick, the notes and the tick are both saved", |client| {
        let count = commits(&s);
        client.fill(NOTES, "Pat ate.");
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        assert_eq!(saved(&s), holds("Pat ate.").replace("- [ ] The rota", "- [x] The rota"));
        assert_eq!(commits(&s), count + 2);
        client.choose("checkbox", "The rota");
        done(client, "Still to talk about: The rota");
    });
    step(client, "left by a link, they are saved on the way", |client| {
        client.fill(NOTES, "Pat left.");
        client.follow("Pinax");
        client.shows(THE_DAY);
        done(client, "Notes saved");
        assert_eq!(saved(&s), holds("Pat left."));
        client.back();
        the_notes_hold(client, "Pat left.");
        marks_nothing(client);
    });
    step(client, "left by the browser's own Back or Forward, they are saved too", |client| {
        client.fill(NOTES, "Pat came back.");
        client.does("history.forward()");
        client.shows(THE_DAY);
        done(client, "Notes saved");
        assert_eq!(saved(&s), holds("Pat came back."));
        client.back();
        the_notes_hold(client, "Pat came back.");
    });
    step(client, "what an agent writes there comes into a box nobody is writing in", |client| {
        s.write(&path, &holds("Pat left early."));
        the_notes_hold(client, "Pat left early.");
        shows_a_block(client, "Changed");
        s.pinax(&["commit", &path]).ok();
    });
    step(client, "changed since, nothing is written: what is there now is above the box, the words in it", |client| {
        client.fill(NOTES, "My words");
        client.hold_answers("/api/*");
        s.write(&path, &holds("An agent wrote this."));
        let before = state(&s);
        client.press_on(&the_notes(), "Control+Enter");
        client.let_answers_come();
        beside_the_notes(client, CHANGED_SINCE);
        client.offers("button", REPLACE);
        client.has(tint("changed since you opened them"), "red");
        client.shows("An agent wrote this.");
        client.has(&is_above("An agent wrote this."), true);
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
        client.shows("Your notes are not saved");
        client.gone("Kept as soon as you leave the box");
        client.gone("Changed since you last looked: Notes");
    });
    step(client, "changed once more, and heard of, it is not written over unread either", |client| {
        s.write(&path, &holds("A third text.").replace("## Decisions\n", "## Decisions\n- Pat leads\n"));
        client.shows("Pat leads");
        client.shows("A third text.");
        client.has(script(&is_above("A third text.")).called("as soon as it is heard of"), true);
        let before = state(&s);
        client.does(COUNTS_ANSWERS);
        client.press_on(&the_notes(), "Control+Enter");
        client.until("globalThis.answered === 1");
        client.shows("A third text.");
        beside_the_notes(client, "changed since you opened them");
        client.has(&is_above("A third text."), true);
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
    });
    step(client, "saved again, they take its place", |client| {
        client.press_on(&the_notes(), "Control+Enter");
        beside_the_notes(client, "Saved");
        client.gone("A third text.");
        assert_eq!(saved(&s), holds("My words"));
        assert_eq!(s.read(&path), holds("My words").replace("## Decisions\n", "## Decisions\n- Pat leads\n"));
    });
    step(client, "a heading is refused by name, and the words are there when they are come back to", |client| {
        let before = state(&s);
        client.fill(NOTES, "One\n## Later\nTwo");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "“## Later”");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.has(asks_before_it_closes().called("wherever they were typed"), true);
        client.follow("Harbour weekly");
        is_at(client, &other);
        the_notes_hold(client, "Of the harbour.");
        leaves_the_notes_as_they_were(client);
        assert_eq!(s.read(&other), theirs, "one meeting's words are never another's");
        client.back();
        client.shows(THE_DAY);
        client.back();
        the_notes_hold(client, "One\n## Later\nTwo");
        assert_eq!(state(&s), before);
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        the_notes_hold(client, "One\n## Later\nTwo");
        client.fill(NOTES, "One\n### Later\nTwo");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s), holds("One\n### Later\nTwo"));
    });
    step_that_complains(
        client,
        "held by another meanwhile, the words stay until it is open again",
        &["404"],
        |client| {
            client.fill(NOTES, "Last words");
            let open = s.read(&path);
            s.write(&path, &open.replace("status: planned", "status: done"));
            client.shows("You meet again");
            the_notes_hold(client, "Last words");
            client.focuses(&the_notes());
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "is no meeting that takes this any more");
            the_notes_hold(client, "Last words");
            s.write(&path, &open);
            client.gone("You meet again");
            client.focuses(&the_notes());
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            assert_eq!(saved(&s), holds("Last words"));
        },
    );
    step_that_complains(
        client,
        "with Pinax gone, they stay in the box",
        &["404", "ERR_CONNECTION_REFUSED"],
        |client| {
            client.fill(NOTES, "Too late");
            web.interrupt().code(0);
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Pinax did not answer");
            the_notes_hold(client, "Too late");
            client.has(asks_before_it_closes(), true);
        },
    );
}

#[test]
fn ac149c_ac149d_ac149e_ac197h_closing_saves_the_notes_and_makes_the_next_page_and_is_undone() {
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let ahead = path_of_meeting(ONE, AHEAD);
    let body = with(&["The rota", "The bell", "The ferry"], &["Go by sea"]).replace("- [ ] The rota", "- [x] The rota");
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &body)),
        (&last, meeting(LAST, "done", &with(&[], &["Pat leads"]))),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let saved = |s: &Sandbox, path: &str| committed(s, &format!("HEAD:{path}"));

    step(client, "the day, then the person, then the meeting", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, PAT, "Next meeting");
        client.follow("9 December");
        is_at(client, &path);
        client.offers("button", CLOSE);
        client.has(green_buttons().called("it is the one green button"), [CLOSE]);
    });
    step(client, "the dialog says what was talked about, what comes along and when they meet again", |client| {
        client.fill(NOTES, "Pat is tired.");
        let count = commits(&s);
        client.does(LISTS_WHAT_IS_ASKED);
        let text = asks_to_close(client);
        for words in
            ["Close this meeting", TITLE, "You talked about 1 of 3 topics.", "The bell", "The ferry", AGAIN_ON, OFFERS]
        {
            assert!(text.contains(words), "{words:?} in {text}");
        }
        assert!(!text.contains("The rota"), "it was talked about: {text}");
        client.has(next_day(), AHEAD);
        client.until(&format!(
            "{DIALOG}.contains(document.activeElement) && document.activeElement.matches('input[type=date]')"
        ));
        #[expect(clippy::disallowed_methods, reason = "the box was left for the dialog, which is open")]
        let asked = client.eval(ASKED_OF_THE_MEETING);
        assert_eq!((asked, commits(&s)), (json!([]), count), "the words are saved with the closing");
    });
    step(client, "left, nothing is closed and the words are saved", |client| {
        press_in(client, "[role=dialog]", "Cancel");
        no_dialog(client);
        beside_the_notes(client, "Saved");
        assert_eq!(saved(&s, &path), meeting(TODAY, "planned", &noted(&body, "Pat is tired.")));
    });
    step(client, "the date can be any after today, and closing is one commit with the notes", |client| {
        client.fill(NOTES, "Pat is rested.");
        let count = commits(&s);
        asks_to_close(client);
        client.fill(AGAIN_ON, TODAY);
        press_in(client, "[role=dialog]", CLOSE_IT);
        client.until(&format!("{DIALOG}.innerText.includes('after today')"));
        client.fill(AGAIN_ON, "2026-12-18");
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        no_dialog(client);
        assert_eq!(commits(&s), count + 1);
        let text = saved(&s, &path);
        assert!(text.contains("\nPat is rested.\n") && text.contains("status: done"), "{text}");
        assert!(is_saved(&s, &path_of_meeting(ONE, "2026-12-18")));
    });
    step(client, "it reads as held, its notes among the rest", |client| {
        client.shows("You meet again");
        client.has(first(3, headings()), [DECIDED, TALKED, NOTES]);
        client.shows("Pat is rested.");
        client.gone(CLOSE);
        client.has(script(&format!("{NOTES_BOX} === undefined")).called("the notes are read"), true);
        marks_nothing(client);
    });
    step(client, "undone, it is open again with its notes and the next page is gone", |client| {
        undone(client);
        the_notes_hold(client, "Pat is rested.");
        client.offers("button", CLOSE);
        assert_eq!(saved(&s, &path), meeting(TODAY, "planned", &noted(&body, "Pat is rested.")));
        assert!(!is_there(&s, &path_of_meeting(ONE, "2026-12-18")));
    });
    step(client, "with the date taken away it says that no page is made, and none is", |client| {
        asks_to_close(client);
        client.fill(AGAIN_ON, "");
        client.until(&format!("{DIALOG}.innerText.includes('no page is made')"));
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        assert_eq!(touched(&s), [path.as_str()]);
        client.has(band("You meet again", DECIDED), "You meet again 16 December");
        undone(client);
        client.offers("button", CLOSE);
    });
    step(client, "notes changed meanwhile stop it, and are shown above the box", |client| {
        client.fill(NOTES, "My words");
        let text = s.read(&path).replace("Pat is rested.", "An agent wrote this.");
        s.write(&path, &text.replace("- Go by sea\n", "- Go by sea\n- Pat steers\n"));
        client.shows("Pat steers");
        let before = state(&s);
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        no_dialog(client);
        beside_the_notes(client, CHANGED_SINCE);
        client.shows("An agent wrote this.");
        the_notes_hold(client, "My words");
        assert_eq!(state(&s), before);
        client.offers("button", REPLACE);
    });
    step(client, "with one planned already its date is told, and the open topics go on its page", |client| {
        client.choose("button", REPLACE);
        beside_the_notes(client, "Saved");
        let kept = committed(&s, &format!("HEAD:{path}"));
        assert!(kept.contains("My words") && !kept.contains("An agent wrote this."), "{kept}");
        write(&s, AHEAD, "planned", &with(&["The mast"], &[]));
        s.pinax(&["commit", &ahead]).ok();
        at(client, &web, "", THE_DAY);
        client.has(script(&format!("({}).length", opening(&path))).called("it is of today"), 1);
        client.follow("Meetings 2");
        client.until(&format!("({}).length === 1", opening(&path)));
        client.follow("People 2");
        client.click("Pat Doe");
        client.shows("The bell");
        client.follow("9 December");
        is_at(client, &path);
        client.offers("button", CLOSE);
        let text = asks_to_close(client);
        assert!(text.contains("You meet again on 16 December, and these come along:"), "{text}");
        client.has(next_day().called("it has its date"), Value::Null);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        let text = saved(&s, &ahead);
        for topic in ["— The bell\n", "— The ferry\n", "- [ ] The mast\n"] {
            assert!(text.contains(topic), "{topic:?} in {text}");
        }
    });
    step(client, "the person's page, the list and the day, come back to, say so at once, and once undone", |client| {
        client.back();
        is_at(client, PAT);
        client.shows("Next meeting, in 7 days");
        let told = "Next meeting, in 7 days 16 December The bell The ferry The mast Add";
        client.has(band("Next meeting", "1:1s"), told);
        undone(client);
        client.gone("The mast");
        client.back();
        client.back();
        client.until(&format!("({}).length === 1", opening(&path)));
    });
    step(client, "closed again, they are followed back to the day", |client| {
        client.follow("People 2");
        client.click("Pat Doe");
        client.follow("9 December");
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        for _ in 0..3 {
            client.back();
        }
        client.until(&format!("location.pathname === '/lists/meetings' && ({}).length === 0", opening(&path)));
        client.until(&format!("({}).length === 1", opening(&ahead)));
        client.back();
        client.shows(THE_DAY);
        client.until(&format!("({}).length === 0", opening(&path)));
    });
    step(client, "the next one opens from the band of the one held", |client| {
        at(client, &web, &path, "You meet again");
        client.follow("16 December");
        is_at(client, &ahead);
        client.shows("To come");
        let carried = " Carried over from 9 December";
        let told = [format!("The bell{carried}"), format!("The ferry{carried}"), "The mast".to_owned()];
        client.has(said(TOPICS), told);
    });
}

#[test]
fn ac149b_ac149c_notes_changed_over_a_close_with_nothing_typed_are_read_and_then_closed_with() {
    let path = path_of_meeting(ONE, TODAY);
    let of = |notes: &str| meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), notes));
    let s = saved_with(&[(&path, of("Pat is tired."))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "words typed and taken away again are none", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        client.focuses(&the_notes());
        client.press_on(&the_notes(), "Control+End");
        client.type_on(&the_notes(), "!");
        client.press_on(&the_notes(), "Backspace");
        asks_to_close(client);
        client.hold_answers("/api/*");
        s.write(&path, &of("An agent wrote this."));
        press_in(client, "[role=dialog]", CLOSE_IT);
        client.let_answers_come();
        beside_the_notes(client, "Read what is there now, then close the meeting again.");
        client.shows("The meeting is not closed");
        the_notes_hold(client, "An agent wrote this.");
    });
    step(client, "closed again, it keeps what was read", |client| {
        asks_to_close(client);
        press_in(client, "[role=dialog]", CLOSE_IT);
        done(client, CLOSED);
        let text = s.read(&path);
        assert!(text.contains("\nAn agent wrote this.\n") && text.contains("status: done"), "{text}");
    });
}

#[test]
fn ac149c_with_no_date_to_offer_the_dialog_says_that_no_page_is_made() {
    let s = read_alone();
    s.write(HARBOUR, &of_the_harbour("1w").replace("cadence: 1w\n", ""));
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    let ended = write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    let seldom = path_of_meeting(GROUP, TODAY);
    s.write(&seldom, &of_series(GROUP, TODAY, "planned", &with(&["The bell"], &[])));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "with no cadence a day can be given, and none is", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &seldom, TOPICS);
        let text = asks_to_close(client);
        assert!(text.contains("no page is made") && text.contains("The bell"), "{text}");
        client.has(next_day(), "");
        client.until(&format!(
            "{DIALOG}.contains(document.activeElement) && document.activeElement.matches('input[type=date]')"
        ));
        client.fill(AGAIN_ON, AHEAD);
        client.until(&format!("!{DIALOG}.innerText.includes('no page is made')"));
        client.press_on(&the_dialog(), "Escape");
        no_dialog(client);
    });
    step(client, "of a series that ended there is none to give", |client| {
        at(client, &web, &ended, TOPICS);
        let text = asks_to_close(client);
        assert!(text.contains("no page is made") && text.contains("The rota"), "{text}");
        client.has(next_day(), Value::Null);
    });
}

#[test]
fn ac149a_ac149e_a_lock_takes_the_notes_and_what_was_not_saved_with_them() {
    let s = Sandbox::new().at(NOW);
    let path = path_of_meeting(ONE, TODAY);
    let key = s.clone_unlocked(&[
        ("now.md", &fm("Now", "now", "active", &[], "")),
        (PAT, &person("Pat Doe")),
        (SERIES, &weekly()),
        (&path, &meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), "Pat is tired."))),
    ]);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "words are typed and not saved", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        client.fill(NOTES, "Between us alone");
    });
    step(client, "a lock takes them off the screen, and nothing is asked of who closes it", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let held =
            "document.documentElement.outerHTML + [...document.querySelectorAll('textarea')].map((at) => at.value)";
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval(held).to_string();
        assert!(!text.contains("Between us alone") && !text.contains("Pat is tired"), "{text}");
        client.has(asks_before_it_closes(), false);
    });
    step(client, "unlocked, the box has what the page holds", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
        the_notes_hold(client, "Pat is tired.");
        client.has(asks_before_it_closes(), false);
    });
    step(client, "locked over the open dialog and unlocked, the box is saved as it is left", |client| {
        asks_to_close(client);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
        no_dialog(client);
        client.fill(NOTES, "Pat is rested.");
        client.press_on(&the_notes(), "Tab");
        beside_the_notes(client, "Saved");
        assert!(s.read(&path).contains("Pat is rested."));
    });
}

#[test]
fn ac149e_by_keyboard_alone_notes_are_written_and_the_meeting_is_closed_and_opened_again() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &with(&["The rota"], &[])))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "the notes are come to by Tab, written and saved", |client| {
        tab_to(client, &format!("document.activeElement === {NOTES_BOX}"));
        client.type_on(&the_notes(), "Pat is tired.");
        client.press_on(&the_notes(), "Enter");
        client.type_on(&the_notes(), "Very.");
        client.press_on(&the_notes(), "Control+Enter");
        beside_the_notes(client, "Saved");
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &noted(&with(&["The rota"], &[]), "Pat is tired.\nVery.")));
    });
    step(client, "the meeting is closed from its button, on the day chosen by Enter", |client| {
        client.does(&format!("{NOTES_BOX}.blur()"));
        tab_to(client, &format!("{FOCUSED} === {CLOSE:?}"));
        client.press_on(&named("button", CLOSE), "Enter");
        client.until(&format!("{DIALOG}?.contains(document.activeElement)"));
        tab_to(client, &format!("{FOCUSED} === {CLOSE_IT:?}"));
        client.press_on(&named("button", CLOSE_IT), "Enter");
        done(client, CLOSED);
        no_dialog(client);
        client.until("document.activeElement !== document.body");
    });
    step(client, "and opened again by Ctrl and z", |client| {
        client.press_on(&the_page(), "Control+z");
        done(client, "Undone");
        client.offers("button", CLOSE);
        assert!(s.read(&path).contains("status: planned"));
    });
    step(client, "the dialog left by Escape gives the focus back to its button", |client| {
        tab_to(client, &format!("{FOCUSED} === {CLOSE:?}"));
        client.press_on(&named("button", CLOSE), "Enter");
        client.until(&format!("{DIALOG}?.contains(document.activeElement)"));
        client.press_on(&the_dialog(), "Escape");
        no_dialog(client);
        client.until(&format!("{FOCUSED} === {CLOSE:?}"));
    });
}

#[test]
fn ac149e_the_box_and_the_dialogs_read_in_light_wide_and_in_dark_narrow() {
    let long = format!("Who learns the crane next, {}", "Unbroken".repeat(20));
    let body = with(&[&long, "The rota", "~~Dropped~~"], &["Go by sea"]);
    let of = |date: &str, status: &str, body: &str| (path_of_meeting(ONE, date), meeting(date, status, body));
    let (today, late) = (of(TODAY, "planned", &body), of("2026-12-08", "planned", &body));
    let s = saved_with(&[(&today.0, today.1.clone()), (&late.0, late.1.clone())]);
    let client = &mut s.client();
    for shape in SHAPES {
        let web = s.serve(&[]);
        step(client, "on its day, the notes saved", |client| {
            opens(client, &web, shape);
            at(client, &web, &today.0, TOPICS);
            client.fill(NOTES, &format!("Said in {}: {long}", shape.0));
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            reads_well(client, "the notes saved", shape);
        });
        step(client, "the dialog, its date to choose and taken away", |client| {
            asks_to_close(client);
            reads_well(client, "the dialog", shape);
            client.fill(AGAIN_ON, "");
            client.until(&format!("{DIALOG}.innerText.includes('no page is made')"));
            reads_well(client, "the dialog with no date", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
        step(client, "the dialog, one planned already", |client| {
            at(client, &web, &late.0, TOPICS);
            let text = asks_to_close(client);
            assert!(text.contains("You meet again today"), "{text}");
            reads_well(client, "the dialog of one planned", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
        step(client, "notes changed since, theirs above the box", |client| {
            at(client, &web, &today.0, TOPICS);
            client.fill(NOTES, "Mine");
            s.write(&today.0, &meeting(TODAY, "planned", &noted(&body, &format!("Theirs, in {}. {long}", shape.0))));
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "changed since you opened them");
            reads_well(client, "notes changed since", shape);
            client.press_on(&the_notes(), "Control+Enter");
            beside_the_notes(client, "Saved");
            client.follow("Pinax");
            client.shows(THE_DAY);
        });
    }
}
