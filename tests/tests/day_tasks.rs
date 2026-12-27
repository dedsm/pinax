use pinax_spec::workload::{DAY, page, project};
use pinax_spec::{Sandbox, evidence_page, fm, meeting_page, review_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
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
fn a_task_item_is_keyed_by_uuid_and_shows_its_whole_id() {
    let s = tagged();
    let mut first = task("u-77", 7, &["owed", "pat-doe"], "project-x");
    first["summary"] = json!("port guarantees");
    first["priority"] = json!("P1");
    first["status"] = json!("active");
    let mut paused = task("u2", 1, &["owed", "pat-doe"], "");
    paused["status"] = json!("paused");
    let done = task("u3", 1, &["owed", "pat-doe"], "");
    let resolved = task("u4", 1, &["owed", "pat-doe"], "");
    s.tasks(&json!([first, paused]));
    s.resolved(&json!([done, resolved]));
    let doc = s.day(&[]);
    let mut ids: Vec<String> = ages(&doc, "owed").into_iter().map(|(id, _)| id).collect();
    ids.sort();
    assert_eq!(ids, ["task:u-77", "task:u2"]);
    let it = item(&doc, "owed", "task:u-77");
    assert_eq!(
        (&it["type"], &it["title"], &it["path"], &it["people"], &it["status"], &it["stem"]),
        (&json!("task"), &json!("port guarantees"), &Value::Null, &json!(["pat-doe"]), &json!("active"), &Value::Null)
    );
    assert_eq!(
        it["task"],
        json!({"id": "u-77", "tags": ["owed", "pat-doe"], "project": "project-x", "priority": "P1"})
    );
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    let doc = s.day(&[]);
    let page = item(&doc, "overdue", "projects/o1.md");
    assert_eq!((&page["task"], &page["context"]), (&Value::Null, &Value::Null));
}

#[test]
fn the_owed_alert_threshold() {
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
                (t("a1", &["pat-doe"], "2026-12-04"), true, 4),
                (t("a2", &["pat-doe"], "2026-12-05"), false, 3),
                (t("a3", &["sam-roe"], "2026-12-01"), false, 7),
                (t("a4", &["sam-roe"], "2026-11-27"), true, 11),
                (t("a5", &["kim-poe"], "2026-11-01"), false, 37),
                (t("a6", &["lee-moe", "pat-doe"], "2026-12-04"), true, 4),
                (t("a7", &["kim-poe", "lee-moe"], "2026-12-02"), false, 6),
                (t("a8", &["kim-poe", "lee-moe"], "2026-12-01"), true, 7),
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
                (t("c1", &["pat-doe"], "2026-01-01"), false, 342),
                (t("c2", &["joe-poe"], "2026-12-06"), true, 3),
                (t("c3", &["joe-poe"], "2026-12-07"), false, 2),
            ],
            1,
        ),
    ];
    for (line, today, tasks, count) in runs {
        let s = Sandbox::new().at(&format!("{today}T09:00:00Z"));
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
            let it = item(&doc, "owed", &format!("task:{}", x["uuid"].as_str().expect("a uuid")));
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
    let s = tagged();
    s.tasks(&json!([
        made("u1", &["owed", "pat-doe"], "2026-12-06T10:00:00+01:00"),
        made("u2", &["owed", "pat-doe"], "2026-12-02T10:00:00+01:00"),
        made("u3", &["waiting", "pat-doe"], "2026-12-03T10:00:00+01:00"),
        task("u4", 1, &["owed", "waiting", "pat-doe"], ""),
    ]));
    let doc = s.day(&[]);
    let pairs = |v: &[(&str, i64)]| v.iter().map(|(id, a)| ((*id).to_owned(), *a)).collect::<Vec<_>>();
    assert_eq!(ages(&doc, "owed"), pairs(&[("task:u2", 7), ("task:u4", 5), ("task:u1", 3)]));
    assert_eq!(ages(&doc, "waiting"), pairs(&[("task:u3", 6), ("task:u4", 5)]));
    let summary = &doc["summary"];
    assert_eq!((&summary["owed"], &summary["waiting"], &summary["owed_alert"]), (&json!(3), &json!(2), &json!(2)));
    let alerts: Vec<(String, bool)> = section(&doc, "owed")
        .iter()
        .map(|i| (i["id"].as_str().expect("an id").to_owned(), flagged(i, "owed_alert")))
        .collect();
    assert_eq!(alerts, [("task:u2".to_owned(), true), ("task:u4".to_owned(), true), ("task:u1".to_owned(), false)]);
    assert!(
        doc["sections"]
            .as_object()
            .expect("sections")
            .values()
            .flat_map(|v| v.as_array().expect("a list"))
            .all(|i| i["type"] != "task"
                || ["task:u1", "task:u2", "task:u3", "task:u4"].contains(&i["id"].as_str().expect("an id")))
    );
}

#[test]
fn ac197f_a_store_that_sets_no_tag_has_its_promises_on_the_day() {
    let s = store();
    config(&s, "");
    person(&s, "pat-doe", "");
    s.tasks(&json!([
        made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00"),
        made("u2", &["waiting", "pat-doe"], "2026-12-08T10:00:00+01:00"),
    ]));
    let unset = s.day(&[]);
    assert_eq!((section(&unset, "owed").len(), section(&unset, "waiting").len()), (1, 1));
    assert_eq!(token(&unset, "owed").expect("the token of what is owed")["count"], 1);
    config(&s, OWED);
    let set = s.day(&[]);
    assert_eq!((&unset["sections"], &unset["tokens"]), (&set["sections"], &set["tokens"]), "as where they are set");
}

#[test]
fn no_tags_and_no_tasks_read_show_no_tasks() {
    let s = store();
    config(&s, "[tasks]\nowed_tag = \"\"\nwaiting_tag = \"\"\n");
    person(&s, "pat-doe", "");
    s.tasks(&json!([made("u1", &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00")]));
    let doc = s.day(&[]);
    assert_eq!((section(&doc, "owed").len(), section(&doc, "waiting").len()), (0, 0));
    assert_eq!(token(&doc, "owed"), None);
    config(&s, OWED);
    let doc = s.day(&["--no-tasks"]);
    assert_eq!((section(&doc, "owed").len(), &doc["summary"]["owed"]), (0, &json!(0)));
    assert_eq!(doc["sources"]["tasks"]["state"], "skipped");
}

#[test]
fn a_task_matches_a_person_or_a_series_by_tag() {
    let s = tagged();
    person(&s, "sam-roe", "task_tag: lead\n");
    s.write(
        "resources/n-0000a1.md",
        &fm("Series", "resource", "active", &["series"], "with:\n  - \"[[pat-doe]]\"\ntask_tag: weekly\n"),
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
    assert_eq!(people("owed", "task:x1"), json!([]));
    assert_eq!(people("owed", "task:x2"), json!(["pat-doe"]));
    assert_eq!(people("waiting", "task:x3"), json!(["pat-doe"]));
    assert_eq!(people("owed", "task:x4"), json!(["sam-roe"]));
    assert_eq!(people("owed", "task:x5"), json!([]));
    assert_eq!(people("waiting", "task:x6"), json!(["pat-doe"]));
    assert_eq!(people("owed", "task:x7"), json!(["pat-doe", "sam-roe"]));
}

#[test]
fn tasks_rank_in_the_pick() {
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
            "task:u1",
            "projects/l1.md",
            "projects/f1.md",
            "task:u2",
            "projects/s1.md",
            "projects/q1.md"
        ]
    );
}

#[test]
fn the_summary_counts_the_tasks() {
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
    let overdue = item(&doc, "overdue", "task:d1");
    assert_eq!(
        (&overdue["date"], &overdue["days_until"], &overdue["type"]),
        (&json!("2026-12-05"), &json!(-4), &json!("task"))
    );
    assert!(flagged(&overdue, "overdue"));
    assert_eq!(item(&doc, "owed", "task:d1")["date"], Value::Null);
    let soon = item(&doc, "due_soon", "task:d2");
    assert_eq!((&soon["date"], &soon["days_until"]), (&json!("2026-12-11"), &json!(2)));
    assert!(flagged(&soon, "in_lead"));
    let dated: Vec<String> = ["overdue", "due_soon"]
        .iter()
        .flat_map(|n| section(&doc, n))
        .map(|i| i["id"].as_str().expect("an id").to_owned())
        .collect();
    assert_eq!(dated, ["task:d1", "task:d2"]);
    assert_eq!(token(&doc, "due_soon").map(|t| t["count"].clone()), Some(json!(1)));
}

#[test]
fn a_task_carries_its_project_page_its_sources_and_its_creation_date() {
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
    let ctx = item(&doc, "owed", &format!("task:{uuid}"))["context"].clone();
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
        item(&doc, "owed", "task:u2")["context"],
        json!({"project": null, "sources": [], "created": "2026-12-04"})
    );
    assert_eq!(item(&doc, "owed", "task:u3")["context"]["project"], Value::Null);
}

#[test]
fn the_text_shows_the_tasks() {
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
    assert_eq!(item(&doc, "owed", "task:u1")["context"]["project"], Value::Null);
    assert_eq!(item(&doc, "owed", "task:u2")["context"]["project"]["path"], "projects/single.md");
}

fn sensitive_context(uuid: &str) -> Sandbox {
    let s = tagged();
    s.series("n-0000a1", "1:1 with Pat", &["pat-doe"]);
    let short = &uuid[..8];
    let meeting = meeting_page("n-0000a1", "2026-12-02");
    s.write(
        "resources/n-0000a1/2026-12-02-n-0000a1.md",
        &format!("{meeting}- [ ] Pat asked for the options audit by Friday (task:{short})\n"),
    );
    s.write(
        "projects/platform-direction.md",
        &format!("{}\nThe audit feeds the decision: task:{uuid}\n", project("Platform direction", &[])),
    );
    s.write("resources/pat-evidence.md", &evidence_page(Some("pat-doe"), &[&format!("- ran the audit task:{short}")]));
    s.write(
        "resources/notes.md",
        &format!("{}\nThe audit: task:{short}\n", fm("Notes", "resource", "active", &[], "")),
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
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let doc = sensitive_context(uuid).day(&[]);
    let ctx = item(&doc, "owed", &format!("task:{uuid}"))["context"].clone();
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
        item(&doc, "owed", "task:u2")["context"]["project"],
        json!({"path": "resources/n-0000a1.md", "stem": "n-0000a1", "title": "1:1 with Pat", "sensitive": true})
    );
    assert_eq!(
        item(&doc, "waiting", "task:u3")["context"]["project"],
        json!({"path": "areas/pat-review.md", "stem": "pat-review", "title": "Review", "sensitive": true})
    );
    assert_eq!(
        item(&doc, "waiting", "task:u4")["context"]["project"],
        json!({"path": "resources/pat-doe.md", "stem": "pat-doe", "title": "pat-doe", "sensitive": false})
    );
}

#[test]
fn ac92b_the_text_is_unchanged_by_the_flag() {
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let s = sensitive_context(uuid);
    let doc = s.day(&[]);
    let ctx = item(&doc, "owed", &format!("task:{uuid}"))["context"].clone();
    assert_eq!(ctx["sources"][0]["page"]["sensitive"], true, "{ctx}");
    insta::assert_snapshot!(s.pinax(&["day", "--full"]).ok().stdout, @r"
    pinax day — Wed 2026-12-09 · store v23 · tasks ok
    deep on platform-direction (active 8d ago) · 2 owed past 3d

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
      hooks [store] commit gate not installed — run pinax hooks --install — run `pinax hooks --install`
      encryption [store] .gitignore is not the fixed bytes pinax writes — run `pinax sync`
    ");
}

#[test]
fn ac182b_a_task_belongs_to_no_page_by_what_its_dstask_tag_says() {
    let s = tagged();
    person(&s, "sam-roe", "dstask_tag: lead\n");
    s.tasks(&json!([task("x1", 1, &["owed", "lead"], ""), task("x2", 2, &["owed", "sam-roe"], "")]));
    let day = s.day(&[]);
    assert_eq!(item(&day, "owed", "task:x1")["people"], json!([]));
    assert_eq!(item(&day, "owed", "task:x2")["people"], json!(["sam-roe"]), "by the name of the page");
}

#[test]
fn ac131d_a_page_names_a_task_by_either_reference() {
    let s = tagged();
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    let pages = ["task:4f2a9c1e", "dstask:4f2a9c1e", "task:4f2a9c1e-0000", "dstask:4f2a9c1e-0000"];
    for (n, reference) in pages.iter().enumerate() {
        s.write(&format!("projects/words{n}.md"), &format!("{}\nIt rests on {reference}\n", project("Words", &[])));
        let links = format!("links:\n  - \"{reference}\"\n");
        s.write(&format!("projects/linked{n}.md"), &fm("Linked", "project", "active", &[], &links));
    }
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &["- ran it task:4f2a9c1e"]));
    s.write("resources/n-0000e2.md", &evidence_page(Some("sam-roe"), &["- did it dstask:4f2a9c1e"]));
    s.write("projects/none.md", &format!("{}\nmultitask:4f2a9c1e, task:4f2a\n", project("None", &[])));
    s.tasks(&json!([made(uuid, &["owed", "pat-doe"], "2026-12-02T10:00:00+01:00")]));
    let context = item(&s.day(&[]), "owed", &format!("task:{uuid}"))["context"].clone();
    let mut sources: Vec<(&str, &Value)> = context["sources"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|x| (x["page"]["path"].as_str().expect("a path"), &x["line"]))
        .collect();
    sources.sort_by_key(|(path, _)| *path);
    let (words, ran, did) = (json!("It rests on"), json!("ran it"), json!("did it"));
    assert_eq!(
        sources,
        [
            ("projects/linked0.md", &Value::Null),
            ("projects/linked1.md", &Value::Null),
            ("projects/linked2.md", &Value::Null),
            ("projects/linked3.md", &Value::Null),
            ("projects/words0.md", &words),
            ("projects/words1.md", &words),
            ("projects/words2.md", &words),
            ("projects/words3.md", &words),
            ("resources/n-0000e1.md", &ran),
            ("resources/n-0000e2.md", &did),
        ]
    );
}

#[test]
fn ac131e_nothing_a_command_reads_out_names_the_old_program_nor_a_second_id() {
    let s = tagged();
    s.write("resources/n-0000a1.md", &pinax_spec::series_page("1:1 with Pat", &["pat-doe"], ""));
    s.write(
        "resources/n-0000b1.md",
        &review_page("2026-12-30", "planned", Some("pat-doe"), "2026-12-03", "\n## Notes\n"),
    );
    let uuid = |n: u32| format!("{n}f2a9c1e-0000-4000-8000-000000000001");
    let of_none = made(&uuid(3), &["owed", "nobody"], "2026-12-02T10:00:00Z");
    let mut late = made(&uuid(1), &["owed", "pat-doe"], "2026-12-02T10:00:00Z");
    late["due"] = json!("2026-12-04T00:00:00Z");
    s.tasks(&json!([late, made(&uuid(2), &["waiting", "pat-doe"], "2026-12-02T10:00:00Z"), of_none]));
    let said = |args: &[&str]| {
        let run = s.pinax(args);
        assert!(run.code < 2 && !run.stdout.is_empty(), "{args:?}: {}", run.stderr);
        for never in ["dstask", "\"uuid\""] {
            assert!(
                !run.stdout.contains(never) && !run.stderr.contains(never),
                "{args:?}: {}{}",
                run.stdout,
                run.stderr
            );
        }
        run.stdout
    };
    let whole = |args: &[&str], schema: Option<&str>, at: &str| {
        let text = said(args);
        let doc: Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(doc.get("schema").and_then(Value::as_str), schema, "{args:?}");
        assert_eq!(doc.pointer(at), Some(&json!(uuid(1))), "{args:?} {at}: {text}");
        doc
    };
    let day = whole(&["day", "--json"], Some("pinax.day/3"), "/sections/overdue/0/task/id");
    assert_eq!(day["sources"]["tasks"]["state"], "ok");
    assert_eq!(day["sections"]["overdue"][0]["id"], json!(format!("task:{}", uuid(1))));
    let review = whole(&["review", "--json"], None, "/overdue/0/task/id");
    assert_eq!((&review["tasks_open"], &review["tasks"]["state"]), (&json!(3), &json!("ok")));
    whole(&["meet", "n-0000a1", "--prep", "--json"], Some("pinax.prep/3"), "/promises/owe/0/id");
    whole(&["perf", "n-0000b1", "--json"], Some("pinax.perf/2"), "/tasks/owed/0/id");
    let health: Value = serde_json::from_str(&said(&["health", "--no-fetch", "--json"])).expect("JSON");
    assert_eq!((&health["schema"], &health["sources"]["tasks"]["state"]), (&json!("pinax.health/2"), &json!("ok")));
    assert!(health["tokens"].to_string().contains("\"tasks_unmatched\""), "{health:#}");

    assert!(said(&["day"]).starts_with("pinax day — Wed 2026-12-09 · store v23 · tasks ok\n"));
    said(&["day", "--full"]);
    assert!(said(&["day", "--no-tasks"]).contains("\ntasks skipped (--no-tasks)"));
    let review = said(&["review"]);
    assert!(review.contains("tasks (3 open)\n  task:1f2a9c1e  "), "{review}");
    said(&["health", "--no-fetch"]);
    said(&["health", "--no-fetch", "--hook"]);
    said(&["meet", "n-0000a1", "--prep"]);
    said(&["perf", "n-0000b1"]);
    said(&["perf", "n-0000b1", "--write"]);
    said(&["meet", "n-0000a1"]);
    for page in ["resources/n-0000b1.md", "resources/n-0000a1/2026-12-09-n-0000a1.md"] {
        let text = s.read(page);
        assert!(text.contains("a task") && !text.contains("dstask"), "{page}: {text}");
    }
}
