use pinax_spec::Sandbox;
use pinax_spec::workload::{DAY, page, project};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

fn config(s: &Sandbox, text: &str) {
    s.write("pinax.toml", text);
}

fn ids(items: &Value) -> Vec<String> {
    items.as_array().expect("a list").iter().map(|i| i["id"].as_str().expect("an id").to_owned()).collect()
}

fn picked(doc: &Value) -> Vec<String> {
    doc["pick"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|p| p["item"]["id"].as_str().expect("an id").to_owned())
        .collect()
}

fn pick_values(doc: &Value, key: &str) -> Vec<Value> {
    doc["pick"].as_array().expect("a list").iter().map(|p| p[key].clone()).collect()
}

fn keys(doc: &Value) -> Vec<String> {
    let mut keys: Vec<String> = doc["tokens"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|t| t["key"].as_str().expect("a key").to_owned())
        .collect();
    keys.sort();
    keys
}

#[track_caller]
fn token(doc: &Value, key: &str) -> Value {
    doc["tokens"].as_array().expect("a list").iter().find(|t| t["key"] == key).cloned().unwrap_or_else(|| {
        panic!("no {key} token in {}", doc["tokens"]);
    })
}

#[track_caller]
fn item(doc: &Value, section: &str, id: &str) -> Value {
    doc["sections"][section].as_array().expect("a list").iter().find(|i| i["id"] == id).cloned().unwrap_or_else(|| {
        panic!("no {id} in {section}: {}", doc["sections"][section]);
    })
}

fn flags(item: &Value) -> Vec<&str> {
    item["flags"].as_array().expect("a list").iter().map(|f| f.as_str().expect("a flag")).collect()
}

#[track_caller]
fn text(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["day"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

fn limit_pages(s: &Sandbox) {
    s.write("projects/f1.md", &project("F1", &[("attention", "focus"), ("next", "go")]));
    s.write("projects/w1.md", &project("W1", &[]));
    s.write("projects/w2.md", &project("W2", &[]));
    s.write("projects/t1.md", &project("T1", &[("attention", "tracking")]));
    s.write("projects/o1.md", &project("O1", &[("owner", "sam-roe")]));
    s.write("projects/b1.md", &page("B1", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/i1.md", &page("I1", "project", "idea", "2026-12-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-12-01", &[("attention", "focus")]));
}

fn groups(s: &Sandbox, text: &str) -> Value {
    config(s, text);
    let doc = s.day(&[]);
    let mut out = serde_json::Map::new();
    for limit in doc["limits"].as_array().expect("a list") {
        out.insert(limit["key"].as_str().expect("a key").to_owned(), limit["items"].clone());
    }
    Value::Object(out)
}

#[test]
fn the_selectors() {
    let s = store();
    limit_pages(&s);
    let g = groups(&s, "[limits.focus]\nmax = 9\n[limits.active]\nmax = 9\n[limits.tracking]\nmax = 9\n");
    assert_eq!(g["focus"], json!(["goals/g1.md", "projects/f1.md"]));
    assert_eq!(g["active"], json!(["projects/f1.md", "projects/o1.md", "projects/w1.md", "projects/w2.md"]));
    assert_eq!(g["tracking"], json!(["projects/t1.md"]));
    let g = groups(
        &s,
        "[limits.focus]\nmax = 1\nkinds = [\"project\"]\n[limits.active]\nmax = 1\nattentions = [\"focus\", \"none\"]\n",
    );
    assert_eq!(g["focus"], json!(["projects/f1.md"]));
    assert!(g["active"].as_array().expect("a list").contains(&json!("projects/f1.md")));
    let g = groups(&s, "[limits.active]\nmax = 9\nstatuses = [\"active\", \"blocked\"]\n");
    let active = g["active"].as_array().expect("a list");
    assert!(active.contains(&json!("projects/b1.md")));
    assert!(!active.contains(&json!("projects/i1.md")));
    assert_eq!(groups(&s, "[limits.active]\nmax = 9\nowner = \"other\"\n")["active"], json!(["projects/o1.md"]));
    let mine = groups(&s, "[limits.active]\nmax = 9\nowner = \"me\"\n");
    let mine = mine["active"].as_array().expect("a list");
    assert!(!mine.contains(&json!("projects/o1.md")));
    assert!(mine.contains(&json!("projects/w1.md")));
    assert_eq!(
        groups(&s, "[limits.active]\nmax = 9\nattentions = [\"none\"]\n")["active"],
        json!(["projects/o1.md", "projects/w1.md", "projects/w2.md"])
    );
}

#[test]
fn the_limit_token_and_where_it_shows() {
    let s = store();
    limit_pages(&s);
    config(&s, "");
    let doc = s.day(&[]);
    assert_eq!((&doc["limits"], &doc["summary"]["over_limits"]), (&json!([]), &json!([])));
    assert!(!keys(&doc).contains(&"limit".to_owned()));
    config(&s, "[limits.active]\nmax = 4\n");
    let doc = s.day(&[]);
    assert_eq!(
        doc["limits"],
        json!([{"key": "active", "count": 4, "max": 4, "over": false,
                "items": ["projects/f1.md", "projects/o1.md", "projects/w1.md", "projects/w2.md"]}])
    );
    assert!(!keys(&doc).contains(&"limit".to_owned()));
    config(&s, "[limits.active]\nmax = 3\n");
    let doc = s.day(&[]);
    assert_eq!((&doc["limits"][0]["count"], &doc["limits"][0]["over"]), (&json!(4), &json!(true)));
    assert_eq!(
        token(&doc, "limit"),
        json!({"key": "limit", "class": "workload", "count": 1, "detail": "active 4>3",
               "remedy": "park one: pinax set <page> status planned"})
    );
    assert_eq!(doc["summary"]["over_limits"], json!(["active"]));
    config(&s, "[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[limits.tracking]\nmax = 2\n");
    assert_eq!(text(&s, &[]).lines().nth(1), Some("focus 2/2 · active 4/3 ⚠ · tracking 1/2"));
    config(&s, "[limits.tracking]\nmax = 0\n[limits.active]\nmax = 1\n");
    let doc = s.day(&[]);
    assert!(flags(&item(&doc, "in_flight", "projects/w1.md")).contains(&"over_limit"));
}

#[test]
fn the_ranking_rules_in_order() {
    let s = store();
    config(&s, "[due]\nlead_days = 3\n[day]\npick_max = 8\n");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s.write("projects/of.md", &project("OF", &[("due", "2026-12-06"), ("attention", "focus"), ("next", "x")]));
    s.write("projects/l1.md", &project("L1", &[("due", "2026-12-11")]));
    s.write("projects/f1.md", &project("F1", &[("attention", "focus"), ("next", "walk it")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    let doc = s.day(&[]);
    assert_eq!(
        pick_values(&doc, "reason"),
        [json!("overdue"), json!("overdue"), json!("due_lead"), json!("focus"), json!("due_soon"), json!("quiet")]
    );
    assert_eq!(
        picked(&doc),
        ["projects/o1.md", "projects/of.md", "projects/l1.md", "projects/f1.md", "projects/s1.md", "projects/q1.md"]
    );
    assert_eq!(pick_values(&doc, "rank"), (1..=6).map(|n| json!(n)).collect::<Vec<_>>());
    assert_eq!(doc["summary"]["first_pick"], "projects/o1.md");
}

#[test]
fn focus_picks_rank_by_due_date_undated_last() {
    let s = store();
    config(&s, "[day]\npick_max = 8\nfocus_reserve = 2\n");
    s.write("projects/aa.md", &project("AA", &[("attention", "focus"), ("next", "a")]));
    s.write("projects/zb.md", &project("ZB", &[("attention", "focus"), ("next", "b"), ("due", "2027-03-01")]));
    s.write("projects/za.md", &project("ZA", &[("attention", "focus"), ("next", "c"), ("due", "2026-12-20")]));
    s.write("projects/f0.md", &project("F0", &[("attention", "focus")]));
    let doc = s.day(&[]);
    assert_eq!(picked(&doc), ["projects/za.md", "projects/zb.md", "projects/aa.md"]);
    assert_eq!(pick_values(&doc, "reason"), vec![json!("focus"); 3]);
    let dates: Vec<Value> = doc["pick"].as_array().expect("a list").iter().map(|p| p["item"]["date"].clone()).collect();
    assert_eq!(dates, [json!("2026-12-20"), json!("2027-03-01"), Value::Null]);
    let days: Vec<Value> =
        doc["pick"].as_array().expect("a list").iter().map(|p| p["item"]["days_until"].clone()).collect();
    assert_eq!(days, [json!(11), json!(82), Value::Null]);
}

#[test]
fn quiet_work_and_goals() {
    let s = store();
    let quiet = |title: &str, created: &str, fields: &[(&str, &str)]| page(title, "project", "active", created, fields);
    s.write("projects/q1.md", &quiet("Q1", "2026-10-01", &[]));
    s.write("projects/q2.md", &quiet("Q2", "2026-10-01", &[("quiet_days", "5")]));
    s.write("projects/q3.md", &quiet("Q3", "2026-10-01", &[("quiet_days", "0")]));
    s.write("projects/q21.md", &quiet("Q21", "2026-11-18", &[]));
    s.write("projects/q22.md", &quiet("Q22", "2026-11-17", &[]));
    s.write("projects/ok.md", &quiet("OK", "2026-12-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-10-01", &[]));
    s.write("goals/g2.md", &page("G2", "goal", "active", "2026-10-01", &[]));
    s.write("projects/c2.md", &quiet("C2", "2026-11-01", &[("parent", "[[g2]]"), ("quiet_days", "0")]));
    s.write("goals/g3.md", &page("G3", "goal", "active", "2026-12-05", &[]));
    let doc = s.day(&[]);
    let work: Vec<String> = ids(&doc["sections"]["quiet"]).into_iter().filter(|i| i.starts_with("projects/")).collect();
    assert_eq!(work, ["projects/q1.md", "projects/q2.md", "projects/q22.md"]);
    let q1 = item(&doc, "quiet", "projects/q1.md");
    assert!(flags(&q1).contains(&"over_threshold"));
    assert!(!ids(&doc["sections"]["quiet"]).contains(&"projects/q21.md".to_owned()));
    assert_eq!(
        (&q1["quiet_days"], &q1["quiet_threshold"], &q1["threshold_source"]),
        (&json!(69), &json!(21), &json!("default"))
    );
    let q2 = item(&doc, "quiet", "projects/q2.md");
    assert_eq!((&q2["quiet_threshold"], &q2["threshold_source"]), (&json!(5), &json!("page")));
    assert!(flags(&item(&doc, "quiet", "goals/g1.md")).contains(&"orphaned"));
    assert!(flags(&item(&doc, "quiet", "goals/g2.md")).contains(&"stalled"));
    let g3 = item(&doc, "quiet", "goals/g3.md");
    assert!(!flags(&g3).contains(&"stalled"));
    for g in ["goals/g1.md", "goals/g2.md", "goals/g3.md"] {
        assert!(!flags(&item(&doc, "quiet", g)).contains(&"over_threshold"), "{g}");
    }
    assert_eq!(token(&doc, "quiet")["count"], 3);
    assert_eq!(token(&doc, "quiet")["detail"], "3 gone quiet");
    assert_eq!(token(&doc, "goals")["class"], "workload");
    assert_eq!(
        (&token(&doc, "goals")["count"], &token(&doc, "goals")["detail"]),
        (&json!(4), &json!("2 goal(s) stalled, 2 orphaned"))
    );
    config(&s, "[quiet]\nordinary = 30\n");
    let q1 = item(&s.day(&[]), "quiet", "projects/q1.md");
    assert_eq!((&q1["quiet_threshold"], &q1["threshold_source"]), (&json!(30), &json!("pinax.toml")));
}

#[test]
fn in_flight_blocked_and_unscheduled() {
    let s = store();
    s.write("projects/f1.md", &project("F1", &[("attention", "focus"), ("next", "go")]));
    s.write("projects/f0.md", &project("F0", &[("attention", "focus")]));
    s.write("projects/w1.md", &project("W1", &[]));
    s.write("projects/t1.md", &project("T1", &[("attention", "tracking")]));
    s.write("projects/b1.md", &page("B1", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/p1.md", &page("P1", "project", "planned", "2026-12-01", &[]));
    s.write("projects/p2.md", &page("P2", "project", "planned", "2026-12-01", &[("due", "2027-03-01")]));
    s.write(
        "projects/p3.md",
        &(page("P3", "project", "planned", "2026-12-01", &[]) + "\n## Milestones\n\n- [ ] 2027-03-01 — x\n"),
    );
    s.write("projects/i1.md", &page("I1", "project", "idea", "2026-12-01", &[]));
    let doc = s.day(&[]);
    let flight = &doc["sections"]["in_flight"];
    assert_eq!((&flight[0]["id"], &flight[0]["next"]), (&json!("projects/f1.md"), &json!("go")));
    let mut rest = ids(flight).split_off(1);
    rest.sort();
    assert_eq!(rest, ["projects/f0.md", "projects/w1.md"]);
    assert_eq!(ids(&doc["sections"]["blocked"]), ["projects/b1.md"]);
    assert_eq!(ids(&doc["sections"]["unscheduled"]), ["projects/p1.md"]);
    assert!(flags(&doc["sections"]["unscheduled"][0]).contains(&"unscheduled"));
    assert_eq!((&doc["summary"]["blocked"], &doc["summary"]["unscheduled"]), (&json!(1), &json!(1)));
    assert_eq!(keys(&doc), ["clock"]);
}

#[test]
fn horizon_lists_live_half_and_year_goals() {
    let s = store();
    s.write(
        "goals/y1.md",
        &(page("Y1", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-06-30")])
            + "\n## Milestones\n\n- [ ] 2027-02-01 — first\n- [ ] 2027-01-15 — earlier\n"),
    );
    s.write("goals/h1.md", &page("H1", "goal", "active", "2026-12-01", &[("horizon", "half")]));
    s.write("goals/q1.md", &page("Q1", "goal", "active", "2026-12-01", &[]));
    s.write("goals/yd.md", &page("YD", "goal", "done", "2026-12-01", &[("horizon", "year")]));
    let doc = s.day(&[]);
    let mut horizon = ids(&doc["sections"]["horizon"]);
    horizon.sort();
    assert_eq!(horizon, ["goals/h1.md", "goals/y1.md"]);
    let y1 = item(&doc, "horizon", "goals/y1.md");
    assert_eq!((&y1["date"], &y1["days_until"]), (&json!("2027-06-30"), &json!(203)));
    assert_eq!(y1["next_milestone"], json!({"date": "2027-01-15", "text": "earlier"}));
    assert_eq!(item(&doc, "horizon", "goals/h1.md")["next_milestone"], Value::Null);
    assert!(
        text(&s, &["--full"]).contains("Y1 · due 2027-06-30 (in 203d) · next milestone 2027-01-15 — earlier"),
        "{}",
        text(&s, &["--full"])
    );
}

#[test]
fn a_dated_milestone_is_an_item_of_its_own() {
    let s = store();
    s.write(
        "projects/m1.md",
        &(project("M1", &[]) + "\n## Milestones\n\n- [ ] 2026-12-05 — ship it\n- [x] 2026-12-06 — done already\n"),
    );
    let doc = s.day(&[]);
    let overdue = &doc["sections"]["overdue"];
    assert_eq!(ids(overdue), ["projects/m1.md#m-2026-12-05-6d9e64db"]);
    let m = &overdue[0];
    assert_eq!(
        (&m["type"], &m["path"], &m["title"], &m["date"], &m["days_until"], &m["next"]),
        (
            &json!("milestone"),
            &json!("projects/m1.md"),
            &json!("ship it"),
            &json!("2026-12-05"),
            &json!(-4),
            &Value::Null
        )
    );
    assert_eq!(flags(m), ["overdue"]);
    assert_eq!(token(&doc, "overdue")["detail"], "1 overdue");
    s.write("projects/p1.md", &page("P1", "project", "planned", "2026-12-01", &[("due", "2026-12-05")]));
    let doc = s.day(&[]);
    let p1 = item(&doc, "overdue", "projects/p1.md");
    assert_eq!(flags(&p1), ["overdue", "planned_past"]);
    assert_eq!(token(&doc, "overdue")["detail"], "2 overdue");
    assert!(
        text(&s, &[]).contains("  1. overdue     ship it (milestone of projects/m1.md) · due 2026-12-05 (4d ago)"),
        "{}",
        text(&s, &[])
    );
}

const SECTIONS: [(&str, &[&str]); 5] = [
    ("overdue", &["overdue"]),
    ("quiet", &["quiet"]),
    ("goals", &["quiet"]),
    ("due_soon", &["due_soon"]),
    ("limit", &["in_flight"]),
];

#[test]
fn each_token_shows_an_item() {
    let s = store();
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-10")]));
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-10-01", &[]));
    config(&s, "[due]\nlead_days = 3\n[limits.active]\nmax = 1\n");
    let doc = s.day(&[]);
    let fired: Vec<String> = doc["tokens"]
        .as_array()
        .expect("a list")
        .iter()
        .filter(|t| t["class"] == "workload")
        .map(|t| t["key"].as_str().expect("a key").to_owned())
        .collect();
    assert_eq!(fired, ["overdue", "quiet", "goals", "due_soon", "limit"]);
    for (key, sections) in SECTIONS {
        assert!(sections.iter().any(|s| !doc["sections"][s].as_array().expect("a list").is_empty()), "{key}");
    }
    assert_eq!(token(&doc, "due_soon")["detail"], "1 due soon");
    assert_eq!(token(&doc, "overdue")["remedy"], "re-date it or finish it: pinax day");
}

#[test]
fn the_summary() {
    let s = store();
    let doc = s.day(&[]);
    assert_eq!(doc["summary"]["line"], "nothing pending");
    assert_eq!((&doc["pick"], &doc["summary"]["first_pick"]), (&json!([]), &Value::Null));
    config(&s, "[limits.active]\nmax = 1\n");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05"), ("next", "agree scope")]));
    s.write("projects/w1.md", &project("W1", &[]));
    let doc = s.day(&[]);
    assert_eq!(doc["summary"]["line"], "active 2/1 ⚠ · 1 overdue · next: agree scope");
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-12")]));
    let summary = &s.day(&[])["summary"];
    assert_eq!(
        [&summary["overdue"], &summary["owed"], &summary["owed_alert"], &summary["due_soon"], &summary["waiting"]],
        [&json!(1), &json!(0), &json!(0), &json!(1), &json!(0)]
    );
    assert_eq!((&summary["due_lead"], &summary["meetings_today"]), (&json!(0), &json!(0)));
}

fn dated_store() -> Sandbox {
    let s = store();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-09-01", "the store");
    s
}

#[test]
fn the_balance() {
    let s = dated_store();
    let empty = json!({"deep_on": [], "others_quiet": 0, "owed_alert": 0, "line": null});
    let deep = page("Deep", "project", "active", "2026-12-08", &[]);
    s.write("projects/deep.md", &deep);
    s.commit_on("2026-12-08", "deep");
    s.write("projects/deep.md", &(deep + "\nworked on it today\n"));
    s.commit_on(DAY, "deep again");
    let balance = |s: &Sandbox| {
        let doc = s.day(&[]);
        assert_eq!(doc["sources"]["clock"]["state"], "ok", "{}", doc["sources"]);
        doc["summary"]["balance"].clone()
    };
    assert_eq!(balance(&s), empty);
    s.write("projects/idle.md", &page("Idle", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-10-01", "idle");
    assert_eq!(
        balance(&s),
        json!({"deep_on": ["projects/deep.md"], "others_quiet": 1, "owed_alert": 0,
               "line": "deep on deep (active today) · 1 other counted page quiet"})
    );
    config(&s, "[quiet]\nfocus = 0\n");
    assert_eq!(balance(&s), empty);
}

#[test]
fn the_day_document() {
    let s = store();
    config(&s, "[due]\nlead_days = 3\n[limits.active]\nmax = 1\n");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05"), ("attention", "focus"), ("next", "x")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-11")]));
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-06-30")]));
    let before = s.tree();
    let printed = s.pinax(&["day", "--json"]).ok();
    let doc = printed.json();
    assert_eq!((&doc["schema"], &doc["date"]), (&json!("pinax.day/3"), &json!(DAY)));
    assert_eq!(doc["generated_at"], "2026-12-09T09:00:00+00:00");
    assert_eq!(doc["store"], json!({"path": s.store().display().to_string(), "version": 23, "cli_version": 23}));
    assert_eq!(doc["config"], json!({"ok": true, "errors": []}));
    let mut keys = None;
    let items = doc["sections"]
        .as_object()
        .expect("sections")
        .values()
        .flat_map(|sec| sec.as_array().expect("a list").iter())
        .chain(doc["pick"].as_array().expect("a list").iter().map(|p| &p["item"]));
    for item in items {
        let mine: Vec<&String> = item.as_object().expect("an item").keys().collect();
        let keys = keys.get_or_insert_with(|| mine.clone());
        assert_eq!(&mine, keys);
        assert!(item.get("actions").is_none(), "{item}");
    }
    let page_item = item(&doc, "overdue", "projects/o1.md");
    assert_eq!(
        (&page_item["type"], &page_item["stem"], &page_item["title"], &page_item["kind"], &page_item["status"]),
        (&json!("page"), &json!("o1"), &json!("O1"), &json!("project"), &json!("active"))
    );
    assert_eq!(flags(&page_item), ["overdue", "focus", "over_limit"]);
    let printed = &printed.stdout;
    let sections = &printed[printed.find("\n  \"sections\": {").expect("the sections")..];
    let at = |key: &str| sections.find(&format!("\n    \"{key}\": [")).unwrap_or_else(|| panic!("no section {key}"));
    let order = [
        "overdue",
        "owed",
        "due_soon",
        "meetings",
        "prepare",
        "in_flight",
        "quiet",
        "waiting",
        "blocked",
        "horizon",
        "unscheduled",
    ];
    assert!(order.windows(2).all(|w| at(w[0]) < at(w[1])), "{sections}");
    text(&s, &[]);
    text(&s, &["--full"]);
    assert_eq!(s.tree(), before);
}

#[test]
fn an_invalid_config_is_reported_and_the_run_uses_the_defaults() {
    let s = store();
    config(&s, "[due]\nlead_days = 999\n");
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-11")]));
    let doc = s.day(&[]);
    assert_eq!(doc["config"]["ok"], false);
    let errors = doc["config"]["errors"].as_array().expect("a list");
    assert!(errors.iter().any(|e| e.as_str().expect("an error").contains("lead_days")), "{errors:?}");
    assert_eq!(pick_values(&doc, "reason"), [json!("due_soon")]);
}

#[test]
fn the_counts_line_names_the_reach_it_counted() {
    let s = store();
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-01")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-29")]));
    config(&s, "[due]\nlead_days = 30\n[day]\npick_max = 1\nfocus_reserve = 0\n");
    let short = text(&s, &[]);
    assert!(short.contains("1 due within 20d"), "{short}");
    assert!(!short.contains("due within 14d"), "{short}");
}

#[test]
fn the_text_view_is_short_by_default_and_full_on_request() {
    let s = store();
    config(&s, "[due]\nlead_days = 3\n[day]\npick_max = 3\n");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05"), ("attention", "focus"), ("next", "x")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-11")]));
    s.write("projects/s2.md", &project("S2", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-06-30")]));
    s.write("projects/b1.md", &page("B1", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/p1.md", &page("P1", "project", "planned", "2026-12-01", &[]));
    s.write("projects/p2.md", &page("P2", "project", "planned", "2026-12-01", &[]));
    let short = text(&s, &[]);
    assert_eq!(
        short.lines().collect::<Vec<_>>(),
        [
            "pinax day — Wed 2026-12-09 · store v23 · tasks ok",
            "",
            "Pick",
            "  1. overdue     O1 · due 2026-12-05 (4d ago) → x",
            "  2. due lead    S1 · due 2026-12-11 (in 2d)",
            "  3. due soon    S2 · due 2026-12-20 (in 11d)",
            "",
            "+ 1 more quiet · 1 blocked · 2 unscheduled",
            "",
            "git off (not a git repository) · clock degraded (not a git repository) · encryption off (not a git repository)",
            "",
            "pinax day --full for everything",
        ]
    );
    let skipped = text(&s, &["--no-tasks"]);
    assert_eq!(skipped.lines().next(), Some("pinax day — Wed 2026-12-09 · store v23 · tasks skipped"));
    let full = text(&s, &["--full"]);
    for head in [
        "Overdue (1)",
        "Due soon (2)",
        "In flight (",
        "Gone quiet (1)",
        "Blocked (1)",
        "Unscheduled (2)",
        "Horizon (1)",
        "Tokens",
    ] {
        assert!(full.contains(&format!("\n{head}")), "{head}:\n{full}");
    }
    assert!(full.contains("\n  Q1 · quiet 69d > 21d\n"), "{full}");
    assert!(full.contains("\n  overdue [workload] 1 overdue — re-date it or finish it: pinax day\n"), "{full}");
    assert!(!full.contains("pinax day --full"), "{full}");
}

#[test]
fn an_empty_section_is_left_out_of_the_full_view_and_an_empty_pick_says_so() {
    let s = store();
    let full = text(&s, &["--full"]);
    assert_eq!(
        full.lines().collect::<Vec<_>>(),
        [
            "pinax day — Wed 2026-12-09 · store v23 · tasks ok",
            "",
            "Pick",
            "  nothing to pick",
            "",
            "Tokens",
            "  clock [store] activity clock degraded (not a git repository) — run `pinax activity --warm` (a shallow clone: git fetch --unshallow)",
            "",
            "git off (not a git repository) · clock degraded (not a git repository) · encryption off (not a git repository)",
        ]
    );
}

#[test]
fn ac118b_the_day_document_is_version_3_with_no_actions_and_no_badge() {
    let s = store();
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    let doc = s.pinax(&["day", "--json"]).ok().json();
    assert_eq!(doc["schema"], "pinax.day/3");
    assert!(doc["summary"].get("badge").is_none(), "{}", doc["summary"]);
    let text = doc.to_string();
    assert!(!text.contains("\"actions\""), "{text}");
}

#[test]
fn ac131a_the_old_flags_are_unknown_ones() {
    let s = Sandbox::new().at("2026-12-09T09:00:00Z");
    s.clean_store();
    s.person("pat-doe");
    for args in
        [&["day", "--no-dstask"][..], &["new", "resource", "--series", "--with", "pat-doe", "--dstask-tag", "leads"]]
    {
        let run = s.pinax(args).code(2);
        assert!(run.stderr.contains("unexpected argument '--"), "{args:?}: {}", run.stderr);
        assert!(run.stderr.contains("dstask"), "{args:?}: {}", run.stderr);
    }
    let run = s.pinax(&["set", "pat-doe", "dstask_tag", "leads"]).code(1);
    assert!(run.stderr.contains("field 'dstask_tag' is not settable via `set`"), "{}", run.stderr);
    s.pinax(&["day", "--no-tasks"]).ok();
    s.pinax(&["set", "pat-doe", "task_tag", "leads"]).ok();
    assert!(s.read("resources/pat-doe.md").contains("\ntask_tag: leads\n"));
}

#[test]
fn ac264g_a_milestone_s_code_is_in_no_view_of_the_day_and_in_no_item() {
    let s = store();
    let coded = "\n## Milestones\n\n- [ ] 2026-12-05 — ship it ^maaaa\n- [ ] 2027-01-15 — the next ^mbbbb\n";
    s.write("projects/m1.md", &(project("M1", &[]) + coded));
    s.write("goals/y1.md", &(page("Y1", "goal", "active", "2026-12-01", &[("horizon", "year")]) + coded));
    let plain =
        |s: &Sandbox| [text(s, &[]), text(s, &["--full"]), text(s, &["--json"]), text(s, &["--full", "--json"])];
    let shown = plain(&s);
    for said in &shown {
        assert!(said.contains("ship it") && !said.contains("^m"), "{said}");
    }
    for path in ["projects/m1.md", "goals/y1.md"] {
        s.write(path, &s.read(path).replace(" ^maaaa", "").replace(" ^mbbbb", ""));
    }
    assert_eq!(plain(&s), shown, "a day with codes is the day without them");
}
