//! The tasks in `pinax day` (brain.py 6650–6656, 8256–8295, 8384–8416, 8663–8706, 14774–14826).

use pinax_spec::workload::{DAY, page, project};
use pinax_spec::{Sandbox, evidence_page, fm, meeting_page, review_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn tagged() -> Sandbox {
    let s = store();
    config(&s, OWED);
    person(&s, "pat-doe", "");
    s
}

fn config(s: &Sandbox, text: &str) {
    s.write("pinax.toml", text);
}

fn person(s: &Sandbox, slug: &str, extra: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(slug, "resource", "active", &["person"], extra));
}

fn made(uuid: &str, tags: &[&str], created: &str) -> Value {
    let mut t = task(uuid, 1, tags, "");
    t["created"] = json!(created);
    t
}

fn section(doc: &Value, section: &str) -> Vec<Value> {
    doc["sections"][section].as_array().expect("a list").clone()
}

#[track_caller]
fn item(doc: &Value, name: &str, id: &str) -> Value {
    section(doc, name).into_iter().find(|i| i["id"] == id).unwrap_or_else(|| {
        panic!("no {id} in {name}: {}", doc["sections"][name]);
    })
}

fn ages(doc: &Value, name: &str) -> Vec<(String, i64)> {
    section(doc, name)
        .iter()
        .map(|i| (i["id"].as_str().expect("an id").to_owned(), i["age_days"].as_i64().expect("an age")))
        .collect()
}

fn flagged(item: &Value, flag: &str) -> bool {
    item["flags"].as_array().expect("a list").iter().any(|f| f == flag)
}

fn token(doc: &Value, key: &str) -> Option<Value> {
    doc["tokens"].as_array().expect("a list").iter().find(|t| t["key"] == key).cloned()
}

fn picked(doc: &Value) -> Vec<String> {
    doc["pick"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|p| p["item"]["id"].as_str().expect("an id").to_owned())
        .collect()
}

#[test]
fn a_task_item_is_keyed_by_uuid_and_shows_dstask_s_id() {
    // test_fast_dstask: Reader.test_a_task_item.
    let s = tagged();
    let mut first = task("u-77", 7, &["owed", "pat-doe"], "project-x");
    first["summary"] = json!("port guarantees");
    first["priority"] = json!("P1");
    first["status"] = json!("active");
    let mut paused = task("u2", 1, &["owed", "pat-doe"], "");
    paused["status"] = json!("paused");
    let mut done = task("u3", 1, &["owed", "pat-doe"], "");
    done["status"] = json!("done");
    let mut resolved = task("u4", 1, &["owed", "pat-doe"], "");
    resolved["status"] = json!("resolved");
    s.tasks(&json!([first, paused, done, resolved]));
    let doc = s.day(&[]);
    let mut ids: Vec<String> = ages(&doc, "owed").into_iter().map(|(id, _)| id).collect();
    ids.sort();
    assert_eq!(ids, ["dstask:u-77", "dstask:u2"]);
    let it = item(&doc, "owed", "dstask:u-77");
    assert_eq!(
        (&it["type"], &it["title"], &it["path"], &it["people"], &it["status"], &it["stem"]),
        (&json!("task"), &json!("port guarantees"), &Value::Null, &json!(["pat-doe"]), &json!("active"), &Value::Null)
    );
    assert_eq!(
        it["task"],
        json!({"uuid": "u-77", "id": 7, "tags": ["owed", "pat-doe"], "project": "project-x", "priority": "P1"})
    );
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    let doc = s.day(&[]);
    let page = item(&doc, "overdue", "projects/o1.md");
    assert_eq!((&page["task"], &page["context"]), (&Value::Null, &Value::Null));
}

#[test]
fn the_owed_alert_threshold() {
    // test_fast_dstask: Owed.test_the_alert_threshold. An owed task alerts when its age (calendar days from its
    // creation date as written) passes the smallest non-zero `owed_alert_days` of its people (a person without one
    // takes the store's; 0 = never).
    let at = |date: &str| if date.contains('T') { date.to_owned() } else { format!("{date}T10:00:00+01:00") };
    let t = |uuid: &str, people: &[&str], created: &str| {
        let mut tags = vec!["owed"];
        tags.extend_from_slice(people);
        made(uuid, &tags, &at(created))
    };
    #[allow(clippy::type_complexity)]
    let runs: Vec<(&str, &str, Vec<(Value, bool, i64)>, i64)> = vec![
        (
            "",
            "2026-12-08",
            vec![
                (t("a1", &["pat-doe"], "2026-12-04"), true, 4),  // the store's 3, passed
                (t("a2", &["pat-doe"], "2026-12-05"), false, 3), // at it: silent
                (t("a3", &["sam-roe"], "2026-12-01"), false, 7), // a person's 10
                (t("a4", &["sam-roe"], "2026-11-27"), true, 11),
                (t("a5", &["kim-poe"], "2026-11-01"), false, 37), // a person's 0: never
                (t("a6", &["lee-moe", "pat-doe"], "2026-12-04"), true, 4), // smallest: 3
                (t("a7", &["kim-poe", "lee-moe"], "2026-12-02"), false, 6), // 0 skipped: 6
                (t("a8", &["kim-poe", "lee-moe"], "2026-12-01"), true, 7),
                // 23:59 in a far-west zone is already the 5th in UTC; the user saw the 4th
                (t("a9", &["pat-doe"], "2026-12-04T23:59:00-05:00"), true, 4),
                (t("a10", &["pat-doe"], "2026-12-08T00:01:00+01:00"), false, 0),
            ],
            5,
        ),
        (
            "owed_alert_days = 7\n",
            "2026-12-09",
            vec![(t("b1", &["pat-doe"], "2026-12-02"), false, 7), (t("b2", &["pat-doe"], "2026-12-01"), true, 8)],
            1,
        ),
        (
            "owed_alert_days = 0\n",
            "2026-12-09",
            vec![
                (t("c1", &["pat-doe"], "2026-01-01"), false, 342), // the store's 0: never
                (t("c2", &["joe-poe"], "2026-12-06"), true, 3),    // but a person's value
                (t("c3", &["joe-poe"], "2026-12-07"), false, 2),
            ],
            1,
        ),
    ];
    for (line, today, tasks, count) in runs {
        let s = Sandbox::new().at(&format!("{today}T09:00:00Z")).with_dstask();
        s.clean_store();
        config(&s, &format!("{OWED}{line}"));
        person(&s, "pat-doe", "");
        person(&s, "sam-roe", "owed_alert_days: 10\n");
        person(&s, "kim-poe", "owed_alert_days: 0\n");
        person(&s, "lee-moe", "owed_alert_days: 6\n");
        person(&s, "joe-poe", "owed_alert_days: 2\n");
        s.tasks(&Value::Array(tasks.iter().map(|(x, _, _)| x.clone()).collect()));
        let doc = s.day(&[]);
        let store = if line.is_empty() { "default" } else { line.trim() };
        for (x, alerts, age) in &tasks {
            let it = item(&doc, "owed", &format!("dstask:{}", x["uuid"].as_str().expect("a uuid")));
            assert_eq!((flagged(&it, "owed_alert"), it["age_days"].as_i64()), (*alerts, Some(*age)), "{store}: {x}");
        }
        assert_eq!(doc["summary"]["owed"], json!(tasks.len()), "{store}");
        assert_eq!(doc["summary"]["owed_alert"], json!(count), "{store}");
        let oldest = tasks.iter().filter(|(_, alerts, _)| *alerts).map(|(_, _, age)| *age).max().expect("an alert");
        let tok = token(&doc, "owed").unwrap_or_else(|| panic!("{store}: no owed token in {}", doc["tokens"]));
        assert_eq!(
            (&tok["class"], &tok["count"], &tok["detail"], &tok["remedy"]),
            (
                &json!("workload"),
                &json!(count),
                &json!(format!("{count} owed, oldest {oldest}d")),
                &json!("answer or renegotiate it: pinax day")
            ),
            "{store}"
        );
    }
}

#[test]
fn owed_and_waiting_sections() {
    // test_fast_dstask: Owed.test_owed_and_waiting_sections. Oldest first; a task with both tags is in both.
    let s = tagged();
    s.tasks(&json!([
        made("u1", &["owed", "pat-doe"], "2026-12-06T10:00:00+01:00"),
        made("u2", &["owed", "pat-doe"], "2026-12-02T10:00:00+01:00"),
        made("u3", &["waiting", "pat-doe"], "2026-12-03T10:00:00+01:00"),
        task("u4", 1, &["owed", "waiting", "pat-doe"], ""),
    ]));
    let doc = s.day(&[]);
    let pairs = |v: &[(&str, i64)]| v.iter().map(|(id, a)| ((*id).to_owned(), *a)).collect::<Vec<_>>();
    assert_eq!(ages(&doc, "owed"), pairs(&[("dstask:u2", 7), ("dstask:u4", 5), ("dstask:u1", 3)]));
    assert_eq!(ages(&doc, "waiting"), pairs(&[("dstask:u3", 6), ("dstask:u4", 5)]));
    let summary = &doc["summary"];
    assert_eq!((&summary["owed"], &summary["waiting"], &summary["owed_alert"]), (&json!(3), &json!(2), &json!(2)));
    let alerts: Vec<(String, bool)> = section(&doc, "owed")
        .iter()
        .map(|i| (i["id"].as_str().expect("an id").to_owned(), flagged(i, "owed_alert")))
        .collect();
    assert_eq!(
        alerts,
        [("dstask:u2".to_owned(), true), ("dstask:u4".to_owned(), true), ("dstask:u1".to_owned(), false)]
    );
    assert!(
        doc["sections"]
            .as_object()
            .expect("sections")
            .values()
            .flat_map(|v| v.as_array().expect("a list"))
            .all(|i| i["type"] != "task"
                || ["dstask:u1", "dstask:u2", "dstask:u3", "dstask:u4"].contains(&i["id"].as_str().expect("an id")))
    );
}

#[test]
fn no_tags_and_no_dstask_show_no_tasks() {
    let s = store();
    person(&s, "pat-doe", "");
    s.tasks(&json!([made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00")]));
    let doc = s.day(&[]);
    assert_eq!((section(&doc, "owed").len(), section(&doc, "waiting").len()), (0, 0));
    assert_eq!(token(&doc, "owed"), None);
    config(&s, OWED);
    let doc = s.day(&["--no-dstask"]);
    assert_eq!((section(&doc, "owed").len(), &doc["summary"]["owed"]), (0, &json!(0)));
    assert_eq!(doc["sources"]["dstask"]["state"], "skipped");
}

#[test]
fn a_task_matches_a_person_or_a_series_by_tag() {
    // test_fast_dstask: People.test_a_task_matches_a_person_or_a_series_by_tag, its items.
    let s = tagged();
    person(&s, "sam-roe", "dstask_tag: lead\n");
    s.write(
        "resources/n-0000a1.md",
        &fm("Series", "resource", "active", &["series"], "with:\n  - \"[[pat-doe]]\"\ndstask_tag: weekly\n"),
    );
    s.tasks(&json!([
        task("x1", 1, &["owed"], ""),
        task("x2", 2, &["owed", "pat-doe"], ""),
        task("x3", 3, &["waiting", "pat-doe"], ""),
        task("x4", 4, &["owed", "lead"], ""),
        task("x5", 5, &["owed", "sam-roe"], ""),
        task("x6", 6, &["waiting", "weekly"], ""),
        task("x7", 7, &["owed", "lead", "pat-doe"], ""),
    ]));
    let doc = s.day(&[]);
    let people = |section: &str, id: &str| item(&doc, section, id)["people"].clone();
    assert_eq!(people("owed", "dstask:x1"), json!([])); // only the marker
    assert_eq!(people("owed", "dstask:x2"), json!(["pat-doe"])); // a person's stem
    assert_eq!(people("waiting", "dstask:x3"), json!(["pat-doe"]));
    assert_eq!(people("owed", "dstask:x4"), json!(["sam-roe"])); // a person's dstask_tag
    assert_eq!(people("owed", "dstask:x5"), json!([])); // the old stem, replaced by the tag
    assert_eq!(people("waiting", "dstask:x6"), json!(["pat-doe"])); // a series' tag: the people it is with
    assert_eq!(people("owed", "dstask:x7"), json!(["pat-doe", "sam-roe"])); // sorted
}

#[test]
fn tasks_rank_in_the_pick() {
    // test_fast_day: Pick.test_the_ranking_rules_in_order, with the owed reasons; and the badge counts an owed task
    // past its alert (test_the_badge_counts_what_needs_the_person_today, less the meeting).
    let s = tagged();
    config(&s, &format!("{OWED}[due]\nlead_days = 3\n[day]\npick_max = 8\n"));
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s.write("projects/of.md", &project("OF", &[("due", "2026-12-06"), ("attention", "focus"), ("next", "x")]));
    s.write("projects/l1.md", &project("L1", &[("due", "2026-12-11")]));
    s.write("projects/f1.md", &project("F1", &[("attention", "focus"), ("next", "walk it")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.tasks(&json!([
        made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00"),
        made("u2", &["owed", "pat-doe"], "2026-12-08T10:00:00+01:00"),
    ]));
    let doc = s.day(&[]);
    let reasons: Vec<&str> =
        doc["pick"].as_array().expect("a list").iter().map(|p| p["reason"].as_str().expect("a reason")).collect();
    assert_eq!(reasons, ["overdue", "overdue", "owed_alert", "due_lead", "focus", "owed", "due_soon", "quiet"]);
    assert_eq!(
        picked(&doc),
        [
            "projects/o1.md",
            "projects/of.md",
            "dstask:u1",
            "projects/l1.md",
            "projects/f1.md",
            "dstask:u2",
            "projects/s1.md",
            "projects/q1.md"
        ]
    );
    assert_eq!(doc["summary"]["badge"], "3");
}

#[test]
fn the_summary_counts_the_tasks() {
    // test_fast_day: Summary.test_the_summary, the prompt line and the counts.
    let s = tagged();
    config(&s, &format!("{OWED}[limits.active]\nmax = 1\n"));
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05"), ("next", "agree scope")]));
    s.write("projects/w1.md", &project("W1", &[]));
    s.tasks(&json!([made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00")]));
    assert_eq!(s.day(&[])["summary"]["line"], "active 2/1 ⚠ · 1 overdue · 1 owed ⚠ · next: agree scope");
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-12")]));
    s.tasks(&json!([
        made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00"),
        made("u3", &["owed", "pat-doe"], "2026-12-08T10:00:00+01:00"),
        task("u2", 2, &["waiting", "pat-doe"], ""),
    ]));
    let sm = s.day(&[])["summary"].clone();
    let counts: Vec<&Value> = ["overdue", "owed", "owed_alert", "due_soon", "waiting", "due_lead", "meetings_today"]
        .iter()
        .map(|k| &sm[*k])
        .collect();
    assert_eq!(counts, [&json!(1), &json!(2), &json!(1), &json!(1), &json!(1), &json!(0), &json!(0)]);
}

#[test]
fn an_owed_task_past_its_alert_weighs_in_the_balance() {
    // test_fast_day: Summary.test_the_balance, "owed past the alert counts too": the clock needs a repository.
    let s = tagged();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-09-01", "the store");
    let deep = page("Deep", "project", "active", "2026-12-08", &[]);
    s.write("projects/deep.md", &deep);
    s.commit_on("2026-12-08", "deep");
    s.write("projects/deep.md", &(deep + "\nworked on it today\n"));
    s.commit_on(DAY, "deep again");
    s.tasks(&json!([made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00")]));
    let doc = s.day(&[]);
    assert_eq!(doc["sources"]["clock"]["state"], "ok", "{}", doc["sources"]);
    assert_eq!(
        doc["summary"]["balance"],
        json!({"deep_on": ["projects/deep.md"], "others_quiet": 0, "owed_alert": 1,
               "line": "deep on deep (active today) · 1 owed past 3d"})
    );
}

#[test]
fn tasks_with_due_dates_join_the_dated_items() {
    // brain's `_date_items`: a task's `due` (its date as written, dstask's 0001-01-01 unset) at the store's lead.
    let s = tagged();
    config(&s, &format!("{OWED}[due]\nlead_days = 3\n"));
    let due = |uuid: &str, tags: &[&str], due: &str| {
        let mut t = task(uuid, 1, tags, "");
        t["due"] = json!(due);
        t
    };
    s.tasks(&json!([
        due("d1", &["owed", "pat-doe"], "2026-12-05T23:59:00-05:00"),
        due("d2", &["errand"], "2026-12-11T10:00:00+01:00"),
        due("d3", &["errand"], "2027-03-01T10:00:00+01:00"),
        due("d4", &["errand"], "0001-01-01T00:00:00Z"),
    ]));
    let doc = s.day(&[]);
    let overdue = item(&doc, "overdue", "dstask:d1");
    assert_eq!(
        (&overdue["date"], &overdue["days_until"], &overdue["type"]),
        (&json!("2026-12-05"), &json!(-4), &json!("task"))
    );
    assert!(flagged(&overdue, "overdue"));
    assert_eq!(item(&doc, "owed", "dstask:d1")["date"], Value::Null);
    let soon = item(&doc, "due_soon", "dstask:d2");
    assert_eq!((&soon["date"], &soon["days_until"]), (&json!("2026-12-11"), &json!(2)));
    assert!(flagged(&soon, "in_lead"));
    let dated: Vec<String> = ["overdue", "due_soon"]
        .iter()
        .flat_map(|n| section(&doc, n))
        .map(|i| i["id"].as_str().expect("an id").to_owned())
        .collect();
    assert_eq!(dated, ["dstask:d1", "dstask:d2"]); // past the window and unset: not dated
    assert_eq!(token(&doc, "due_soon").map(|t| t["count"].clone()), Some(json!(1)));
}

#[test]
fn a_task_carries_its_project_page_its_sources_and_its_creation_date() {
    // test_fast_day: Documents.test_a_task_carries_its_project_page_its_sources_and_its_creation_date; the meeting
    // page's sensitivity is the next tests'.
    let s = tagged();
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let short = &uuid[..8];
    s.write(
        "resources/n-0000a1.md",
        &fm("1:1 with Pat", "resource", "active", &["series"], "with:\n  - \"[[pat-doe]]\"\ncadence: 1w\n"),
    );
    let meeting = |date: &str, body: &str| {
        let path = format!("resources/n-0000a1/{date}-n-0000a1.md");
        let text = fm(&format!("1:1 with Pat — {date}"), "resource", "done", &["event"], "parent: \"[[n-0000a1]]\"\n");
        s.write(&path, &format!("{text}\n## Topics\n\n## Notes\n\n## Decisions\n{body}"));
    };
    meeting("2026-12-02", &format!("- [ ] Pat asked for the options audit by Friday (dstask:{short})\n"));
    // a meeting's generated Promises region is no source
    meeting(
        "2026-11-25",
        &format!(
            "\n## Promises\n<!-- BEGIN generated: pinax meet -->\n- owe: a task — dstask:{short}\n<!-- END generated -->\n"
        ),
    );
    s.write(
        "projects/platform-direction.md",
        &format!("{}\nThe audit feeds the decision: dstask:{uuid}\n", project("Platform direction", &[])),
    );
    s.write("projects/other.md", &fm("Other", "project", "active", &[], &format!("links:\n  - \"dstask:{uuid}\"\n")));
    s.write("projects/unrelated.md", &format!("{}\n- dstask:6 and dstask:ffffffff\n", project("Unrelated", &[])));
    let mut first = made(uuid, &["owed", "pat-doe"], "2026-12-02T10:00:00+01:00");
    first["project"] = json!("platform-direction");
    s.tasks(&json!([first, task("u2", 2, &["owed"], "no-such-page"), task("u3", 3, &["owed"], "")]));
    let doc = s.day(&[]);
    let ctx = item(&doc, "owed", &format!("dstask:{uuid}"))["context"].clone();
    assert_eq!(
        ctx["project"],
        json!({"path": "projects/platform-direction.md", "stem": "platform-direction",
               "title": "Platform direction", "sensitive": false})
    );
    assert_eq!(ctx["created"], "2026-12-02");
    let sources: Vec<(Value, Value, Value)> = ctx["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|x| (x["page"]["path"].clone(), x["date"].clone(), x["line"].clone()))
        .collect();
    assert_eq!(
        sources,
        [
            (
                json!("resources/n-0000a1/2026-12-02-n-0000a1.md"),
                json!("2026-12-02"),
                json!("Pat asked for the options audit by Friday")
            ),
            (json!("projects/other.md"), Value::Null, Value::Null),
            (json!("projects/platform-direction.md"), Value::Null, json!("The audit feeds the decision")),
        ]
    );
    assert_eq!(ctx["sources"][0]["page"]["stem"], "2026-12-02-n-0000a1");
    assert_eq!(
        item(&doc, "owed", "dstask:u2")["context"],
        json!({"project": null, "sources": [], "created": "2026-12-04"})
    );
    assert_eq!(item(&doc, "owed", "dstask:u3")["context"]["project"], Value::Null);
}

#[test]
fn the_text_shows_the_tasks() {
    // brain's `_item_line` and `_counts_line`: a task's people and age, the owed alert named; waiting counted.
    let s = tagged();
    let mut owed = made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00");
    owed["summary"] = json!("send the audit");
    let mut waiting = made("u2", &["waiting", "pat-doe"], "2026-12-03T10:00:00+01:00");
    waiting["summary"] = json!("the budget figures");
    s.tasks(&json!([owed, waiting]));
    let short = s.pinax(&["day"]).ok().stdout;
    assert!(short.contains("  1. owed alert  send the audit · pat-doe · 8d old · owed alert\n"), "{short}");
    assert!(short.contains("+ 1 waiting (6d)\n"), "{short}");
    let full = s.pinax(&["day", "--full"]).ok().stdout;
    assert!(full.contains("Owed (1)\n  send the audit · pat-doe · 8d old · owed alert\n"), "{full}");
    assert!(full.contains("Waiting on others (1)\n  the budget figures · pat-doe · 6d old\n"), "{full}");
    assert!(full.contains("  owed [workload] 1 owed, oldest 8d — answer or renegotiate it: pinax day\n"), "{full}");
}

#[test]
fn a_project_two_pages_carry_names_no_page() {
    let s = tagged();
    s.write("projects/shared.md", &project("Shared", &[]));
    s.write("areas/shared.md", &page("Shared area", "area", "active", "2026-12-01", &[]));
    s.write("projects/single.md", &project("Single", &[]));
    s.tasks(&json!([task("u1", 1, &["owed"], "shared"), task("u2", 2, &["owed"], "single")]));
    let doc = s.day(&[]);
    assert_eq!(item(&doc, "owed", "dstask:u1")["context"]["project"], Value::Null);
    assert_eq!(item(&doc, "owed", "dstask:u2")["context"]["project"]["path"], "projects/single.md");
}

/// A store where the task `uuid` is mentioned in a meeting of a 1:1 series, in evidence about Pat, in a project page and
/// in a plain resource; the other tasks' `project:` names the series, a review of Pat and Pat's own page.
fn sensitive_context(uuid: &str) -> Sandbox {
    let s = tagged();
    s.series("n-0000a1", "1:1 with Pat", &["pat-doe"]);
    let short = &uuid[..8];
    let meeting = meeting_page("n-0000a1", "2026-12-02");
    s.write(
        "resources/n-0000a1/2026-12-02-n-0000a1.md",
        &format!("{meeting}- [ ] Pat asked for the options audit by Friday (dstask:{short})\n"),
    );
    s.write(
        "projects/platform-direction.md",
        &format!("{}\nThe audit feeds the decision: dstask:{uuid}\n", project("Platform direction", &[])),
    );
    s.write(
        "resources/pat-evidence.md",
        &evidence_page(Some("pat-doe"), &[&format!("- ran the audit dstask:{short}")]),
    );
    s.write(
        "resources/notes.md",
        &format!("{}\nThe audit: dstask:{short}\n", fm("Notes", "resource", "active", &[], "")),
    );
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    s.write("areas/pat-review.md", &review_page("2027-01-08", "planned", Some("pat-doe"), "2026-12-03", ""));
    let mut first = made(uuid, &["owed", "pat-doe"], "2026-12-02T10:00:00+01:00");
    first["summary"] = json!("send the options audit");
    first["project"] = json!("platform-direction");
    let mut second = made("u2", &["owed", "pat-doe"], "2026-12-03T10:00:00+01:00");
    second["summary"] = json!("book the follow-up");
    second["project"] = json!("n-0000a1");
    let mut third = made("u3", &["waiting", "pat-doe"], "2026-12-03T10:00:00+01:00");
    third["summary"] = json!("the review's self-assessment");
    third["project"] = json!("pat-review");
    let mut fourth = made("u4", &["waiting", "pat-doe"], "2026-12-04T10:00:00+01:00");
    fourth["summary"] = json!("the budget figures");
    fourth["project"] = json!("pat-doe");
    s.tasks(&json!([first, second, third, fourth]));
    s
}

#[test]
fn ac92a_a_task_s_context_pages_carry_their_sensitivity() {
    // brain.py 14800–14826 `_task_context`: each PageRef's `sensitive` is the page's place in the sensitive set.
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let doc = sensitive_context(uuid).day(&[]);
    let ctx = item(&doc, "owed", &format!("dstask:{uuid}"))["context"].clone();
    let sources: Vec<(Value, Value)> = ctx["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|x| (x["page"]["path"].clone(), x["page"]["sensitive"].clone()))
        .collect();
    assert_eq!(
        sources,
        [
            (json!("resources/n-0000a1/2026-12-02-n-0000a1.md"), json!(true)),
            (json!("projects/platform-direction.md"), json!(false)),
            (json!("resources/notes.md"), json!(false)),
            (json!("resources/pat-evidence.md"), json!(true)),
        ]
    );
    assert_eq!(
        ctx["project"],
        json!({"path": "projects/platform-direction.md", "stem": "platform-direction",
               "title": "Platform direction", "sensitive": false})
    );
    assert_eq!(
        item(&doc, "owed", "dstask:u2")["context"]["project"],
        json!({"path": "resources/n-0000a1.md", "stem": "n-0000a1", "title": "1:1 with Pat", "sensitive": true})
    );
    assert_eq!(
        item(&doc, "waiting", "dstask:u3")["context"]["project"],
        json!({"path": "areas/pat-review.md", "stem": "pat-review", "title": "Review", "sensitive": true})
    );
    assert_eq!(
        item(&doc, "waiting", "dstask:u4")["context"]["project"],
        json!({"path": "resources/pat-doe.md", "stem": "pat-doe", "title": "pat-doe", "sensitive": false})
    );
}

#[test]
fn ac92b_the_text_is_unchanged_by_the_flag() {
    // The flag is in the JSON (the change happened), and the text is as brain's `_item_line` (brain.py 9984–10006)
    // shows a task, its summary, its people, its age and its alert, naming no context page.
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let s = sensitive_context(uuid);
    let doc = s.day(&[]);
    let ctx = item(&doc, "owed", &format!("dstask:{uuid}"))["context"].clone();
    assert_eq!(ctx["sources"][0]["page"]["sensitive"], true, "{ctx}");
    insta::assert_snapshot!(s.pinax(&["day", "--full"]).ok().stdout, @r"
    pinax day — Wed 2026-12-09 · store v23 · dstask ok

    Pick
      1. owed alert  send the options audit · pat-doe · 7d old · owed alert
      2. owed alert  book the follow-up · pat-doe · 6d old · owed alert
      3. meeting today 1:1 with Pat · meeting 2026-12-09 (today)

    + 2 waiting (6d)

    Owed (2)
      send the options audit · pat-doe · 7d old · owed alert
      book the follow-up · pat-doe · 6d old · owed alert

    Meetings (1)
      1:1 with Pat · meeting 2026-12-09 (today)

    In flight (1)
      Platform direction

    Waiting on others (2)
      the review's self-assessment · pat-doe · 6d old
      the budget figures · pat-doe · 5d old

    Tokens
      unverified [store] 1 never verified — check its claims, then pinax set <page> verified <today>
      owed [workload] 2 owed, oldest 7d — answer or renegotiate it: pinax day
      clock [store] activity clock degraded (not a git repository) — run `pinax activity --warm` (a shallow clone: git fetch --unshallow)

    git off (not a git repository) · clock degraded (not a git repository) · encryption off (not a git repository)
    ");
}
