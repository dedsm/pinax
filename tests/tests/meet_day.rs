//! The meetings in `pinax day` and `pinax health` (E14 ST32; brain.py 8298–8332 `_meeting_items`, and `_state`'s
//! meeting items, `meetings` token, `meeting_today` pick and sensitive count; test_fast_series' DayAndTokens, renamed
//! by the glossary).
//!
//! An active series whose next meeting is overdue (its next meeting plus its grace days is past, or a planned page is
//! dated before today) is an item of the Overdue section, and the `meetings` token counts them; one whose next meeting
//! falls within `meetings.lead_days` (today included) is an item of the Meetings section, a pick when it is today.
//! An item stands for the series' next meeting: its path is the planned page when there is one, else the series'.
//! A sensitive page's item says so, and the summary line, the hook and the notification name none.

use pinax_spec::workload::{DAY, clean_store, project};
use pinax_spec::{Run, Sandbox, fm, meeting_page};
use serde_json::{Value, json};

/// The 1:1 series with Pat.
const SID: &str = "n-0000a1";

/// A store at `day` with nothing to say, then Pat and the weekly 1:1 `SID` with Pat, created on 2026-12-01.
fn store(day: &str) -> Sandbox {
    let s = clean_store(&format!("{day}T09:00:00+01:00"));
    s.series(SID, "1:1 with Pat", &["pat-doe"]);
    s
}

/// A meeting of `SID` on `date`, of `status`.
fn meeting(s: &Sandbox, date: &str, status: &str) -> String {
    let rel = format!("resources/{SID}/{date}-{SID}.md");
    s.write(&rel, &meeting_page(SID, date).replace("status: done", &format!("status: {status}")));
    rel
}

/// `pinax health --no-fetch <args>`, which exits 0 or 1.
fn health(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["health", "--no-fetch"];
    argv.extend_from_slice(args);
    let run = s.pinax(&argv);
    assert!(matches!(run.code, 0 | 1), "{}", run.stderr);
    run
}

/// The keys of the tokens a health document raises.
fn keys(doc: &Value) -> Vec<&str> {
    doc["tokens"].as_array().expect("tokens").iter().filter_map(|t| t["key"].as_str()).collect()
}

/// The items of a day document's section `name` of type `meeting`.
fn meetings<'a>(doc: &'a Value, name: &str) -> Vec<&'a Value> {
    doc["sections"][name].as_array().expect("a section").iter().filter(|i| i["type"] == "meeting").collect()
}

#[test]
fn an_overdue_series_everywhere_it_is_reported() {
    // last held 12-09, so next 12-16, overdue from 12-17; a page due 12-10 is overdue beside it
    let at = |day: &str| {
        let s = store(day);
        meeting(&s, DAY, "done");
        s.write("projects/p1.md", &project("P1", &[("due", "2026-12-10")]));
        s
    };
    let doc = health(&at("2026-12-16"), &["--json"]).json();
    assert!(!keys(&doc).contains(&"meetings"), "not on the day of the next meeting: {:?}", keys(&doc));
    let s = at("2026-12-17");
    let doc = health(&s, &["--json"]).json();
    let token = doc["tokens"].as_array().expect("tokens").iter().find(|t| t["key"] == "meetings").expect("the token");
    assert_eq!((&token["class"], &token["count"]), (&json!("workload"), &json!(1)));
    assert_eq!(token["detail"], "1 meeting overdue");
    let day = s.day(&[]);
    let items = meetings(&day, "overdue");
    assert_eq!(
        items,
        [&json!({
            "type": "meeting", "id": "resources/n-0000a1.md@2026-12-16", "path": "resources/n-0000a1.md",
            "title": "1:1 with Pat", "kind": "resource", "status": "active", "attention": null, "next": null,
            "people": ["pat-doe"], "date": "2026-12-16", "days_until": -1, "age_days": null, "quiet_days": null,
            "quiet_threshold": null, "threshold_source": null, "next_milestone": null, "task": null,
            "sensitive": true, "flags": ["overdue", "sensitive"], "stem": null,
            "series": {"path": "resources/n-0000a1.md", "stem": "n-0000a1", "title": "1:1 with Pat", "sensitive": true},
            "actions": [], "context": null
        })]
    );
    let types: Vec<&str> =
        day["sections"]["overdue"].as_array().expect("overdue").iter().filter_map(|i| i["type"].as_str()).collect();
    assert_eq!(types, ["page", "meeting"], "the whole Overdue section, by date");
    assert_eq!(day["summary"]["overdue"], 2);
    let line = day["summary"]["line"].as_str().expect("a line");
    assert!(line.contains("2 overdue") && !line.contains("Pat"), "{line}");
    let text = s.pinax(&["day", "--full"]).ok().stdout;
    assert!(text.contains("1:1 with Pat"), "the text view names the meeting: {text}");
    for mode in ["--hook", "--notify"] {
        let out = health(&s, &[mode]).stdout;
        assert!(out.contains("1 meeting overdue"), "{mode}: {out}");
        assert!(!out.contains("Pat") && !out.contains(SID), "{mode} names no one: {out}");
    }
    s.pinax(&["review"]).ok();
    let review = s.pinax(&["review", "--json"]).ok().json();
    assert!(
        review["overdue"].as_array().expect("overdue").iter().any(|i| i["type"] == "meeting"),
        "the review copes with an overdue series: {review}"
    );
}

#[test]
fn a_planned_meeting_by_its_distance_from_today() {
    struct Case {
        name: &'static str,
        date: &'static str,
        day: &'static str,
        lead: Option<u8>,
        listed: usize,
    }
    let cases = [
        Case {
            name: "today: a pick, counted, sensitive through its series",
            date: DAY,
            day: DAY,
            lead: None,
            listed: 1,
        },
        Case { name: "tomorrow: inside the default lead, listed", date: "2026-12-10", day: DAY, lead: None, listed: 1 },
        Case { name: "tomorrow with lead_days 0: not listed", date: "2026-12-10", day: DAY, lead: Some(0), listed: 0 },
        Case { name: "outside the lead: not listed", date: "2026-12-20", day: DAY, lead: None, listed: 0 },
        Case {
            name: "yesterday: overdue with planned_past",
            date: "2026-12-10",
            day: "2026-12-11",
            lead: None,
            listed: 0,
        },
    ];
    for case in cases {
        let s = store(case.day);
        if let Some(lead) = case.lead {
            s.write("pinax.toml", &format!("[meetings]\nlead_days = {lead}\n"));
        }
        let rel = meeting(&s, case.date, "planned");
        let doc = s.day(&[]);
        let listed = meetings(&doc, "meetings");
        assert_eq!(listed.len(), case.listed, "{}", case.name);
        if case.date == case.day {
            let item = listed[0];
            assert_eq!(item["path"], rel.as_str(), "{}: the planned page", case.name);
            assert_eq!(item["stem"], format!("{}-{SID}", case.date), "{}", case.name);
            assert_eq!(item["flags"], json!(["due_today", "sensitive"]), "{}", case.name);
            assert_eq!(item["days_until"], 0, "{}", case.name);
            assert_eq!(doc["summary"]["meetings_today"], 1, "{}", case.name);
            assert_eq!(doc["summary"]["sensitive"], 1, "{}", case.name);
            let reasons: Vec<&Value> = doc["pick"].as_array().expect("a pick").iter().map(|p| &p["reason"]).collect();
            assert_eq!(reasons, [&json!("meeting_today")], "{}", case.name);
            assert_eq!(doc["pick"][0]["item"]["type"], "meeting", "{}", case.name);
            let line = doc["summary"]["line"].as_str().expect("a line");
            assert!(line.contains("1 meeting today") && !line.contains("Pat"), "{}: {line}", case.name);
        } else if case.date < case.day {
            let overdue = meetings(&doc, "overdue");
            assert_eq!(overdue.len(), 1, "{}", case.name);
            assert_eq!(overdue[0]["flags"], json!(["overdue", "planned_past", "sensitive"]), "{}", case.name);
            assert_eq!(overdue[0]["path"], rel.as_str(), "{}", case.name);
        } else {
            assert_eq!(doc["pick"], json!([]), "{}", case.name);
            if case.listed == 1 {
                assert_eq!(listed[0]["flags"], json!(["in_lead", "sensitive"]), "{}", case.name);
                assert_eq!(listed[0]["days_until"], 1, "{}", case.name);
            }
        }
    }
}

#[test]
fn an_own_review_is_not_sensitive_but_a_report_review_is() {
    let s = store(DAY);
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-05\n"));
    s.write(
        "resources/n-0000b1.md",
        &fm("Review of Pat", "resource", "planned", &["perf-review"], "due: 2026-12-06\nsubject: \"[[pat-doe]]\"\n"),
    );
    let doc = s.day(&[]);
    let by: Vec<(&str, &Value)> = doc["sections"]["overdue"]
        .as_array()
        .expect("overdue")
        .iter()
        .filter_map(|i| Some((i["id"].as_str()?, &i["sensitive"])))
        .collect();
    assert!(by.contains(&("resources/review-me.md", &json!(false))), "{by:?}");
    assert!(by.contains(&("resources/n-0000b1.md", &json!(true))), "{by:?}");
}

#[test]
fn switched_off_meetings_add_no_item_and_no_token() {
    let s = store("2026-12-17");
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    let doc = s.day(&[]);
    assert!(meetings(&doc, "overdue").is_empty() && meetings(&doc, "meetings").is_empty(), "{doc}");
    assert!(!keys(&health(&s, &["--json"]).json()).contains(&"meetings"));
}
