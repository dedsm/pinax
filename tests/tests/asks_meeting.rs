use std::fs;

use pinax_spec::changing::{FROM_ELSEWHERE, commits, committed, message, state, touched};
use pinax_spec::inbox::{ROUTE, is_there};
use pinax_spec::meeting_open::{
    AHEAD, BETWEEN, DECIDED, EMPTY, GROUP, HARBOUR, LAST, NOTES, NOTHING_YET, ONE, PRIVATE, SAM, SERIES, Since, TAGS,
    TALKED, TITLE, TODAY, TOPICS, TYPED, asks_to, back_to, between, coming, differences, earlier, finishes_the_review,
    is_saved, joined, judged, makes, meeting, of_series, of_the_harbour, owed, read_alone, saved_with, sends_the_notes,
    status, takes_back, topics, weekly, with, write,
};
use pinax_spec::prepared::SINCE;
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::work_changed::{PAT, head};
use pinax_spec::workload::project;
use pinax_spec::{evidence_page, fm, path_of_meeting, review_page, series_page};
use serde_json::{Value, json};

fn lead(sheet: &Sheet) -> String {
    let lead = &sheet.0["meeting"]["lead"];
    joined(&[&lead["label"], &lead["at"]["said"], &lead["said"]])
}

fn how_topics_stand(sheet: &Sheet) -> Vec<(String, bool, bool)> {
    let stands = |topic: &Value| (words(&topic["holds"]), topic["ticked"] == true, topic["struck"] == true);
    topics(sheet).iter().map(stands).collect()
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
        ([TOPICS, SINCE, BETWEEN, DECIDED].map(str::to_owned).to_vec(), vec!["Go by land".to_owned()])
    );
    assert_eq!((lead(&sheet).as_str(), earlier(&sheet).len()), ("", 1), "before its day nothing leads");
    write(&s, AHEAD, "planned", &noted(&with(&["The rota"], &[]), "Written early."));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!(sheet.names(), [TOPICS, SINCE, BETWEEN, DECIDED, NOTES], "what is written is shown");
    assert_eq!(sheet.under(NOTES), ["Written early."]);
    write(&s, AHEAD, "planned", EMPTY);
    s.tasks(&json!([]));
    let sheet = Sheet(app.sheet(&ahead));
    assert_eq!(
        (sheet.names(), sheet.under(DECIDED)),
        ([TOPICS, SINCE, DECIDED].map(str::to_owned).to_vec(), vec![NOTHING_YET.to_owned()])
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
        assert_eq!(sheet.names(), [TOPICS, SINCE, BETWEEN, NOTES, DECIDED], "{date}");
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
    assert_eq!(sheet.names(), [TOPICS, SINCE, NOTES, DECIDED], "notes still to be written have their place");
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
    let not_of_it = |sheet: Value| between(&Sheet(json!({"talking": sheet["talking"]["others"]})));
    let theirs = [side("You owe them", &["Pat and Sam: Of the harbour 1 day Sent"]), side("They owe you", &[])];
    assert_eq!(not_of_it(app.sheet(&met)), theirs, "its own tag, as pinax meet reads it");
    s.write(HARBOUR, &of_the_harbour("1w"));
    s.write(SAM, &fm("Sam Roe", "resource", "active", &["person"], "task_tag: sam\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
        owed(2, "By the tag Sam has", &["they-wait", "sam"], "2026-12-08"),
        owed(3, "By the name of the page", &["they-wait", "sam-roe"], "2026-12-08"),
        owed(4, "Of the harbour", &["they-wait", "harbour"], "2026-12-08"),
    ]));
    let theirs = side("You owe them", &["Pat: Send the notes 1 day Sent", "Sam: By the tag Sam has 1 day Sent"]);
    assert_eq!(not_of_it(app.sheet(&met))[0], theirs, "each person's own tag, else their page's name");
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
