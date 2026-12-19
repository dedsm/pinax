//! `pinax day [--json] [--full] [--no-dstask]` (E12 ST45; brain.py 7927–8003, 8155–8297, 8360–8484, 8514–8526,
//! 8617–8921, 9583–9612, 9965–10113): the workload briefing from the pages, their milestones and the activity clock.
//! Limits and their selectors, the pick's ranking and its places, the sections (overdue and due soon from dates and
//! milestones, in flight, quiet work with its resolved threshold, stalled and orphaned goals, blocked, unscheduled,
//! the horizon), the workload tokens, the summary and its balance, the pinax.day/1 document (`actions` always []),
//! and the text from the same view, short and `--full`. The cases are test_fast_day's, renamed by the glossary: the
//! fast tier has no git, so the activity clock is degraded and each page is dated by its `created`; the balance needs
//! the clock, so its store is a repository with the pages committed on their dates. What the tasks owe and are owed
//! (owed, waiting, task items) is ST52's; meetings, reviews and the sensitive set are the Meetings context's.

use pinax_spec::Sandbox;
use pinax_spec::workload::{DAY, page, project};
use serde_json::{Value, json};

/// The instant every run here is made at: brain's workload day.
const NOW: &str = "2026-12-09T09:00:00Z";

/// A clean store (stamped, with PERSONAL.md) at `NOW`, with the stub dstask holding no task.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

/// Writes pinax.toml.
fn config(s: &Sandbox, text: &str) {
    s.write("pinax.toml", text);
}

/// The ids of the items of `items`.
fn ids(items: &Value) -> Vec<String> {
    items.as_array().expect("a list").iter().map(|i| i["id"].as_str().expect("an id").to_owned()).collect()
}

/// The ids of the pick's items.
fn picked(doc: &Value) -> Vec<String> {
    doc["pick"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|p| p["item"]["id"].as_str().expect("an id").to_owned())
        .collect()
}

/// The values of `key` across the pick's entries.
fn pick_values(doc: &Value, key: &str) -> Vec<Value> {
    doc["pick"].as_array().expect("a list").iter().map(|p| p[key].clone()).collect()
}

/// The token keys of the document, sorted.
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

/// The token `key` of the document.
#[track_caller]
fn token(doc: &Value, key: &str) -> Value {
    doc["tokens"].as_array().expect("a list").iter().find(|t| t["key"] == key).cloned().unwrap_or_else(|| {
        panic!("no {key} token in {}", doc["tokens"]);
    })
}

/// The item `id` of section `section`.
#[track_caller]
fn item(doc: &Value, section: &str, id: &str) -> Value {
    doc["sections"][section].as_array().expect("a list").iter().find(|i| i["id"] == id).cloned().unwrap_or_else(|| {
        panic!("no {id} in {section}: {}", doc["sections"][section]);
    })
}

/// The flags of `item`.
fn flags(item: &Value) -> Vec<&str> {
    item["flags"].as_array().expect("a list").iter().map(|f| f.as_str().expect("a flag")).collect()
}

/// `pinax day <args>` as text, which must succeed.
#[track_caller]
fn text(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["day"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

// ---------------------------------------------------------------------------------------------------------- limits

/// The pages of test_fast_day's Limits: one per selector each group has.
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

/// Each group's pages under pinax.toml `text`, by its key.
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
    // the defaults select what the design says
    let g = groups(&s, "[limits.focus]\nmax = 9\n[limits.active]\nmax = 9\n[limits.tracking]\nmax = 9\n");
    assert_eq!(g["focus"], json!(["goals/g1.md", "projects/f1.md"]));
    assert_eq!(g["active"], json!(["projects/f1.md", "projects/o1.md", "projects/w1.md", "projects/w2.md"]));
    assert_eq!(g["tracking"], json!(["projects/t1.md"]));
    // one page counts in every group that selects it
    let g = groups(
        &s,
        "[limits.focus]\nmax = 1\nkinds = [\"project\"]\n[limits.active]\nmax = 1\nattentions = [\"focus\", \"none\"]\n",
    );
    assert_eq!(g["focus"], json!(["projects/f1.md"]));
    assert!(g["active"].as_array().expect("a list").contains(&json!("projects/f1.md")));
    // statuses
    let g = groups(&s, "[limits.active]\nmax = 9\nstatuses = [\"active\", \"blocked\"]\n");
    let active = g["active"].as_array().expect("a list");
    assert!(active.contains(&json!("projects/b1.md")));
    assert!(!active.contains(&json!("projects/i1.md")));
    // owner
    assert_eq!(groups(&s, "[limits.active]\nmax = 9\nowner = \"other\"\n")["active"], json!(["projects/o1.md"]));
    let mine = groups(&s, "[limits.active]\nmax = 9\nowner = \"me\"\n");
    let mine = mine["active"].as_array().expect("a list");
    assert!(!mine.contains(&json!("projects/o1.md")));
    assert!(mine.contains(&json!("projects/w1.md")));
    // the `none` attention means no attention set
    assert_eq!(
        groups(&s, "[limits.active]\nmax = 9\nattentions = [\"none\"]\n")["active"],
        json!(["projects/o1.md", "projects/w1.md", "projects/w2.md"])
    );
}

#[test]
fn the_limit_token_and_where_it_shows() {
    let s = store();
    limit_pages(&s);
    // a group with no maximum is not listed
    config(&s, "");
    let doc = s.day(&[]);
    assert_eq!((&doc["limits"], &doc["summary"]["over_limits"]), (&json!([]), &json!([])));
    assert!(!keys(&doc).contains(&"limit".to_owned()));
    // silent at the maximum
    config(&s, "[limits.active]\nmax = 4\n");
    let doc = s.day(&[]);
    assert_eq!(
        doc["limits"],
        json!([{"key": "active", "count": 4, "max": 4, "over": false,
                "items": ["projects/f1.md", "projects/o1.md", "projects/w1.md", "projects/w2.md"]}])
    );
    assert!(!keys(&doc).contains(&"limit".to_owned()));
    // fires above it
    config(&s, "[limits.active]\nmax = 3\n");
    let doc = s.day(&[]);
    assert_eq!((&doc["limits"][0]["count"], &doc["limits"][0]["over"]), (&json!(4), &json!(true)));
    assert_eq!(
        token(&doc, "limit"),
        json!({"key": "limit", "class": "workload", "count": 1, "detail": "active 4>3",
               "remedy": "park one: pinax set <page> status planned"})
    );
    assert_eq!(doc["summary"]["over_limits"], json!(["active"]));
    // the header line
    config(&s, "[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[limits.tracking]\nmax = 2\n");
    assert_eq!(text(&s, &[]).lines().nth(1), Some("focus 2/2 · active 4/3 ⚠ · tracking 1/2"));
    // pages over a limit are in flight
    config(&s, "[limits.tracking]\nmax = 0\n[limits.active]\nmax = 1\n");
    let doc = s.day(&[]);
    assert!(flags(&item(&doc, "in_flight", "projects/w1.md")).contains(&"over_limit"));
}

// ------------------------------------------------------------------------------------------------------------ pick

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
    s.write("projects/f0.md", &project("F0", &[("attention", "focus")])); // no `next`: not a pick
    let doc = s.day(&[]);
    assert_eq!(picked(&doc), ["projects/za.md", "projects/zb.md", "projects/aa.md"]);
    assert_eq!(pick_values(&doc, "reason"), vec![json!("focus"); 3]);
    let dates: Vec<Value> = doc["pick"].as_array().expect("a list").iter().map(|p| p["item"]["date"].clone()).collect();
    assert_eq!(dates, [json!("2026-12-20"), json!("2027-03-01"), Value::Null]);
    let days: Vec<Value> =
        doc["pick"].as_array().expect("a list").iter().map(|p| p["item"]["days_until"].clone()).collect();
    assert_eq!(days, [json!(11), json!(82), Value::Null]);
}

// -------------------------------------------------------------------------------------------------------- sections

#[test]
fn quiet_work_and_goals() {
    let s = store();
    let quiet = |title: &str, created: &str, fields: &[(&str, &str)]| page(title, "project", "active", created, fields);
    s.write("projects/q1.md", &quiet("Q1", "2026-10-01", &[]));
    s.write("projects/q2.md", &quiet("Q2", "2026-10-01", &[("quiet_days", "5")]));
    s.write("projects/q3.md", &quiet("Q3", "2026-10-01", &[("quiet_days", "0")]));
    s.write("projects/q21.md", &quiet("Q21", "2026-11-18", &[])); // 21 days
    s.write("projects/q22.md", &quiet("Q22", "2026-11-17", &[])); // 22
    s.write("projects/ok.md", &quiet("OK", "2026-12-01", &[]));
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-10-01", &[])); // no children
    s.write("goals/g2.md", &page("G2", "goal", "active", "2026-10-01", &[]));
    s.write("projects/c2.md", &quiet("C2", "2026-11-01", &[("parent", "[[g2]]"), ("quiet_days", "0")]));
    s.write("goals/g3.md", &page("G3", "goal", "active", "2026-12-05", &[])); // fresh
    let doc = s.day(&[]);
    // quiet over the threshold, most quiet first; quiet_days 0 never
    let work: Vec<String> = ids(&doc["sections"]["quiet"]).into_iter().filter(|i| i.starts_with("projects/")).collect();
    assert_eq!(work, ["projects/q1.md", "projects/q2.md", "projects/q22.md"]);
    let q1 = item(&doc, "quiet", "projects/q1.md");
    assert!(flags(&q1).contains(&"over_threshold"));
    // silent at the threshold, quiet above it
    assert!(!ids(&doc["sections"]["quiet"]).contains(&"projects/q21.md".to_owned()));
    // each item carries its threshold and its source
    assert_eq!(
        (&q1["quiet_days"], &q1["quiet_threshold"], &q1["threshold_source"]),
        (&json!(69), &json!(21), &json!("default"))
    );
    let q2 = item(&doc, "quiet", "projects/q2.md");
    assert_eq!((&q2["quiet_threshold"], &q2["threshold_source"]), (&json!(5), &json!("page")));
    // goals are never quiet but can be stalled or orphaned
    assert!(flags(&item(&doc, "quiet", "goals/g1.md")).contains(&"orphaned"));
    assert!(flags(&item(&doc, "quiet", "goals/g2.md")).contains(&"stalled"));
    let g3 = item(&doc, "quiet", "goals/g3.md");
    assert!(!flags(&g3).contains(&"stalled"));
    for g in ["goals/g1.md", "goals/g2.md", "goals/g3.md"] {
        assert!(!flags(&item(&doc, "quiet", g)).contains(&"over_threshold"), "{g}");
    }
    assert_eq!(token(&doc, "quiet")["count"], 3); // the goals not among them
    assert_eq!(token(&doc, "quiet")["detail"], "3 gone quiet");
    assert_eq!(token(&doc, "goals")["class"], "workload");
    // g1 is both: quiet past the stall with no live child
    assert_eq!(
        (&token(&doc, "goals")["count"], &token(&doc, "goals")["detail"]),
        (&json!(4), &json!("2 goal(s) stalled, 2 orphaned"))
    );
    // pinax.toml's threshold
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
    // in flight: focus pages with next first, then the active group
    let flight = &doc["sections"]["in_flight"];
    assert_eq!((&flight[0]["id"], &flight[0]["next"]), (&json!("projects/f1.md"), &json!("go")));
    let mut rest = ids(flight).split_off(1);
    rest.sort();
    assert_eq!(rest, ["projects/f0.md", "projects/w1.md"]);
    // blocked, and planned work with no date
    assert_eq!(ids(&doc["sections"]["blocked"]), ["projects/b1.md"]);
    assert_eq!(ids(&doc["sections"]["unscheduled"]), ["projects/p1.md"]);
    assert!(flags(&doc["sections"]["unscheduled"][0]).contains(&"unscheduled"));
    assert_eq!((&doc["summary"]["blocked"], &doc["summary"]["unscheduled"]), (&json!(1), &json!(1)));
    // planned pages never push: the one token is the store's own (it is no git repository, so the clock degrades)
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
    // planned work past its date is overdue, and says it was planned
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

/// Every workload token ST45 fires, and the sections that show its items.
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
    // in the token table's order
    assert_eq!(fired, ["overdue", "quiet", "goals", "due_soon", "limit"]);
    for (key, sections) in SECTIONS {
        assert!(sections.iter().any(|s| !doc["sections"][s].as_array().expect("a list").is_empty()), "{key}");
    }
    assert_eq!(token(&doc, "due_soon")["detail"], "1 due soon");
    assert_eq!(token(&doc, "overdue")["remedy"], "re-date it or finish it: pinax day");
}

// --------------------------------------------------------------------------------------------------------- summary

#[test]
fn the_summary() {
    let s = store();
    // a quiet store says so
    let doc = s.day(&[]);
    assert_eq!(doc["summary"]["line"], "nothing pending");
    assert_eq!((&doc["pick"], &doc["summary"]["first_pick"]), (&json!([]), &Value::Null));
    assert_eq!(doc["summary"]["badge"], Value::Null);
    // the prompt line
    config(&s, "[limits.active]\nmax = 1\n");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05"), ("next", "agree scope")]));
    s.write("projects/w1.md", &project("W1", &[]));
    let doc = s.day(&[]);
    assert_eq!(doc["summary"]["line"], "active 2/1 ⚠ · 1 overdue · next: agree scope");
    assert_eq!(doc["summary"]["badge"], "1");
    // the counts
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-12")]));
    let summary = &s.day(&[])["summary"];
    assert_eq!(
        [&summary["overdue"], &summary["owed"], &summary["owed_alert"], &summary["due_soon"], &summary["waiting"]],
        [&json!(1), &json!(0), &json!(0), &json!(1), &json!(0)]
    );
    assert_eq!((&summary["due_lead"], &summary["meetings_today"]), (&json!(0), &json!(0)));
}

/// A repository store at `NOW` whose clock reads its history in full (no time budget).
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
    // nothing to balance leaves it empty
    assert_eq!(balance(&s), empty);
    s.write("projects/idle.md", &page("Idle", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-10-01", "idle");
    // deep on one page while another counted page is quiet
    assert_eq!(
        balance(&s),
        json!({"deep_on": ["projects/deep.md"], "others_quiet": 1, "owed_alert": 0,
               "line": "deep on deep (active today) · 1 other counted page quiet"})
    );
    // quiet.focus = 0 keeps it empty
    config(&s, "[quiet]\nfocus = 0\n");
    assert_eq!(balance(&s), empty);
}

// ------------------------------------------------------------------------------------------------------- documents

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
    assert_eq!((&doc["schema"], &doc["date"]), (&json!("pinax.day/1"), &json!(DAY)));
    assert_eq!(doc["generated_at"], "2026-12-09T09:00:00+00:00");
    assert_eq!(doc["store"], json!({"path": s.store().display().to_string(), "version": 23, "cli_version": 23}));
    assert_eq!(doc["config"], json!({"ok": true, "errors": []}));
    // every key of every item is always present, and an item lists no action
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
        assert_eq!(item["actions"], json!([]));
    }
    let page_item = item(&doc, "overdue", "projects/o1.md");
    assert_eq!(
        (&page_item["type"], &page_item["stem"], &page_item["title"], &page_item["kind"], &page_item["status"]),
        (&json!("page"), &json!("o1"), &json!("O1"), &json!("project"), &json!("active"))
    );
    assert_eq!(flags(&page_item), ["overdue", "focus", "over_limit"]);
    // the sections in brain's order, in the bytes printed (a parsed object keeps no order)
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
    // day never changes the store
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
    // the default lead (0): due soon, not inside the lead
    assert_eq!(pick_values(&doc, "reason"), [json!("due_soon")]);
}

// ------------------------------------------------------------------------------------------------------------ text

#[test]
fn the_counts_line_names_the_reach_it_counted() {
    // A lead longer than the window lists an item beyond the window; the count must not call it "due within" the window.
    let s = store();
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-01")]));
    s.write("projects/s1.md", &project("S1", &[("due", "2026-12-29")])); // 20 days out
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
    // the header names the store version and the dstask state; the counts line: overflow, blocked, and planned work
    // with no date
    assert_eq!(
        short.lines().collect::<Vec<_>>(),
        [
            "pinax day — Wed 2026-12-09 · store v23 · dstask ok",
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
    let skipped = text(&s, &["--no-dstask"]);
    assert_eq!(skipped.lines().next(), Some("pinax day — Wed 2026-12-09 · store v23 · dstask skipped"));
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
            "pinax day — Wed 2026-12-09 · store v23 · dstask ok",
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
