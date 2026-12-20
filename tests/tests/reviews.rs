//! Review cycles and what they say: `reviews.cycle` and `reviews.anchor` (yours) or a person's `review_cycle` and
//! `review_anchor` declare when the next review is due, `pinax perf --list [--json]` (pinax.reviews/1) reads every
//! subject's reviews, evidence and cycle, and a cycle whose next review has no page is the `review_missing` token and
//! an item of the day's Prepare section (E14 ST34; brain.py 6134–6212 the cycles, 8333–8359 the day's Prepare, 7987 and
//! 8791 the token, 10868–10960 pinax.reviews/1; test_fast_reviews' Cycles, test_fast_day's Invariant, test_fast_contracts'
//! reviews golden, renamed by the glossary).
//!
//! A cycle's next date is the first of the anchor, the anchor plus one cycle, plus two… not before today, each counted
//! from the anchor, so a month clamped to a short month never drags the later dates down. The cycle is covered when a
//! review of its subject is due within half a cycle of that date, and missing when it is not and the date is within
//! `reviews.lead_days` (14 by default).

use std::fs;

use pinax_spec::workload::clean_store;
use pinax_spec::{Run, Sandbox, evidence_page, fm, golden, review_page};
use serde_json::{Value, json};

/// A review's body.
const BODY: &str = "\n## What is judged\n\n## Assessment\n\n## Evidence\n\n## Outcome\n\n";

/// Your own review page.
const REVIEW: &str = "resources/review-example.md";

/// Your own evidence page.
const OWN: &str = "resources/evidence-self.md";

/// A store with nothing to say at `day`, then Pat and Sam, the example area, and `config` as its pinax.toml.
fn store(day: &str, config: &str) -> Sandbox {
    let s = clean_store(&format!("{day}T09:00:00Z"));
    s.person("pat-doe");
    s.person("sam-roe");
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    if !config.is_empty() {
        s.write("pinax.toml", config);
    }
    s
}

/// pinax.toml's text declaring your own cycle.
fn cycle(cycle: &str, anchor: &str, lead: u8) -> String {
    format!("[reviews]\ncycle = \"{cycle}\"\nanchor = {anchor}\nlead_days = {lead}\n")
}

/// A person page for `slug` with the cycle `cycle` from `anchor`.
fn person_with_cycle(s: &Sandbox, slug: &str, cycle: &str, anchor: &str) {
    s.write(
        &format!("resources/{slug}.md"),
        &fm(slug, "resource", "active", &["person"], &format!("review_cycle: {cycle}\nreview_anchor: {anchor}\n")),
    );
}

/// `pinax perf --list <args>`.
fn list(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["perf", "--list"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The document `pinax perf --list --json` prints.
fn reviews(s: &Sandbox) -> Value {
    list(s, &["--json"]).ok().json()
}

/// `pinax health --no-fetch <args>`, which exits 0 or 1.
fn health(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["health", "--no-fetch"];
    argv.extend_from_slice(args);
    let run = s.pinax(&argv);
    assert!(matches!(run.code, 0 | 1), "{}", run.stderr);
    run
}

/// The token `key` of a health document, when it is raised.
fn token(doc: &Value, key: &str) -> Option<Value> {
    doc["tokens"].as_array().expect("tokens").iter().find(|t| t["key"] == key).cloned()
}

/// The items of a day document's Prepare section.
fn prepare(s: &Sandbox) -> Vec<Value> {
    s.day(&[])["sections"]["prepare"].as_array().expect("a section").clone()
}

/// What `argv` said on stderr when refused with exit 1, the store left as it was.
#[track_caller]
fn refused(s: &Sandbox, argv: &[&str]) -> String {
    let before = s.tree();
    let said = s.pinax(argv).code(1).said().join("\n");
    assert_eq!(s.tree(), before, "{argv:?} wrote nothing");
    said
}

// ------------------------------------------------------------------ AC5c: cycles

#[test]
fn ac5c_the_next_review_date_counts_each_candidate_from_the_anchor() {
    // (anchor, cycle, today, the next date)
    for (anchor, cycle_of, today, next) in [
        ("2026-01-05", "6m", "2026-12-09", "2027-01-05"),
        ("2026-01-05", "6m", "2027-01-05", "2027-01-05"),
        ("2026-01-05", "6m", "2026-01-01", "2026-01-05"),
        ("2026-12-07", "2w", "2026-12-09", "2026-12-21"),
        ("2026-12-07", "10d", "2026-12-18", "2026-12-27"),
        ("2026-01-31", "1m", "2026-03-01", "2026-03-31"),
        ("2026-01-31", "1m", "2026-02-15", "2026-02-28"),
        ("2026-01-31", "2m", "2026-04-01", "2026-05-31"),
    ] {
        let s = store(today, &cycle(cycle_of, anchor, 14));
        let doc = reviews(&s);
        assert_eq!(
            doc["subjects"][0]["cycle"]["next_date"], next,
            "anchor {anchor}, every {cycle_of}, on {today}: {doc}"
        );
    }
}

#[test]
fn ac5c_a_person_declares_their_cycle_on_their_page() {
    let s = store("2026-12-09", "");
    person_with_cycle(&s, "pat-doe", "6m", "2026-01-05");
    let doc = reviews(&s);
    let subjects = doc["subjects"].as_array().expect("subjects");
    assert_eq!(subjects.len(), 1, "only the person who declares one: {doc}");
    assert_eq!(subjects[0]["subject"]["stem"], "pat-doe");
    assert_eq!(subjects[0]["cycle"], json!({"next_date": "2027-01-05", "missing": false}));
    // a person's own cycle and yours are two subjects
    s.write("pinax.toml", &cycle("1m", "2026-01-31", 14));
    let doc = reviews(&s);
    let who: Vec<&Value> = doc["subjects"].as_array().expect("subjects").iter().map(|s| &s["title"]).collect();
    assert_eq!(who, ["Me", "pat-doe"], "you first, then people by title");
    assert_eq!(doc["subjects"][0]["cycle"]["next_date"], "2026-12-31");
}

#[test]
fn ac5c_a_cycle_that_is_none_is_a_finding_and_no_reader_loops_on_it() {
    let s = store("2026-12-09", "");
    for bad in ["0w", "0d", "0m", "6y", "w", "-1w"] {
        person_with_cycle(&s, "pat-doe", bad, "2026-06-15");
        let run = s.pinax(&["check"]).code(1);
        assert!(
            run.errors().iter().any(|e| e.starts_with("resources/pat-doe.md: review_cycle")),
            "{bad}: {}",
            run.stderr
        );
        // the readers finish and name no cycle for the person
        let doc = reviews(&s);
        assert_eq!(doc["subjects"], json!([]), "{bad}: {doc}");
        s.day(&[]);
        health(&s, &["--json"]);
    }
    // the same in pinax.toml: a configuration error, and the readers still finish
    person_with_cycle(&s, "pat-doe", "6m", "2026-06-15");
    s.write("pinax.toml", "[reviews]\ncycle = \"0m\"\nanchor = 2026-06-15\n");
    let run = s.pinax(&["config", "--check"]).code(1);
    assert!(
        run.stdout.contains("reviews.cycle") || run.stderr.contains("reviews.cycle"),
        "{}{}",
        run.stdout,
        run.stderr
    );
    let doc = reviews(&s);
    let who: Vec<&Value> = doc["subjects"].as_array().expect("subjects").iter().map(|s| &s["title"]).collect();
    assert_eq!(who, ["pat-doe"], "only the person's good cycle: {doc}");
    s.day(&[]);
    health(&s, &["--json"]);
}

// ------------------------------------------------------------------ AC5e: perf --list

/// A store at the golden's day with your own evidence (two lines) and a review due 2027-01-08 under the example area.
fn listed_store() -> Sandbox {
    let s = store("2026-12-09", "");
    s.write(
        OWN,
        &evidence_page(None, &["- 2026-11-20 — shipped the kickoff notes", "- 2026-11-10 — reviewed the plan"]),
    );
    s.write(REVIEW, &review_page("2027-01-08", "planned", None, "2026-12-01", BODY));
    s
}

#[test]
fn ac5e_list_prints_each_subject_and_its_next_review() {
    let s = listed_store();
    assert_eq!(list(&s, &[]).ok().stdout, "Me: next review 2027-01-08 (0 evidence in its window)\n");
    s.write(
        OWN,
        &evidence_page(None, &["- 2026-12-05 — in the window", "- 2026-11-20 — before it", "- 2026-12-06 — also in"]),
    );
    s.write("resources/n-0000b1.md", &review_page("2026-12-12", "done", Some("pat-doe"), "2026-12-01", BODY));
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &["- 2026-12-02 — owned it"]));
    s.write("resources/n-0000e2.md", &evidence_page(Some("sam-roe"), &[]));
    s.write("resources/n-0000b2.md", &review_page("2027-02-01", "planned", Some("sam-roe"), "2026-12-01", BODY));
    assert_eq!(
        list(&s, &[]).ok().stdout,
        "Me: next review 2027-01-08 (2 evidence in its window)\n\
         pat-doe: no open review\n\
         sam-roe: next review 2027-02-01 (0 evidence in its window)\n",
        "you first, then the people who have a review, evidence or cycle, by title; a done review is no open one"
    );
    let bare = store("2026-12-09", "");
    assert_eq!(list(&bare, &[]).ok().stdout, "(no reviews)\n");
}

#[test]
fn ac5e_list_json_gives_every_subject_as_pinax_reviews_1() {
    let s = listed_store();
    s.write("resources/review-prev.md", &review_page("2026-12-01", "done", None, "2026-11-01", BODY));
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &["- 2026-12-02 — owned it"]));
    let doc = reviews(&s);
    assert_eq!(doc["schema"], "pinax.reviews/1");
    assert_eq!(doc["date"], "2026-12-09");
    let subjects = doc["subjects"].as_array().expect("subjects");
    assert_eq!(subjects.len(), 2, "{doc}");
    let me = &subjects[0];
    assert_eq!(me["subject"], Value::Null);
    assert_eq!(me["title"], "Me");
    assert_eq!(
        me["evidence"],
        json!({
            "page": {"path": OWN, "stem": "evidence-self", "title": "Evidence", "sensitive": false},
            "count": 2,
            "latest": {"date": "2026-11-20", "text": "shipped the kickoff notes"},
        })
    );
    let row = |path: &str, stem: &str, due: &str, days: i64, status: &str| json!({"path": path, "stem": stem, "title": "Review", "sensitive": false, "due": due, "days_until": days, "status": status});
    assert_eq!(
        me["reviews"],
        json!([
            row("resources/review-prev.md", "review-prev", "2026-12-01", -8, "done"),
            row(REVIEW, "review-example", "2027-01-08", 30, "planned"),
        ]),
        "every review, by due date"
    );
    let mut next = row(REVIEW, "review-example", "2027-01-08", 30, "planned");
    next["window"] = json!({"from": "2026-12-01", "from_exclusive": true, "to": "2027-01-08"});
    next["in_window"] = json!(0);
    assert_eq!(me["next"], next, "the first open review, its window the previous review's, exclusive");
    assert_eq!(me["cycle"], Value::Null);
    assert_eq!(me["actions"], json!([]));
    let pat = &subjects[1];
    assert_eq!(
        pat["subject"],
        json!({"path": "resources/pat-doe.md", "stem": "pat-doe", "title": "pat-doe", "sensitive": false})
    );
    assert_eq!(pat["title"], "pat-doe");
    assert_eq!(pat["evidence"]["count"], 1);
    assert_eq!(pat["evidence"]["page"]["sensitive"], true, "a page about a person is sensitive");
    assert_eq!(pat["reviews"], json!([]));
    assert_eq!(pat["next"], Value::Null);
}

#[test]
fn ac5e_list_is_read_only_and_takes_no_review_or_other_flag() {
    let s = listed_store();
    let usage = "pinax: --list reads every subject's reviews: pinax perf --list [--json]";
    for argv in [
        &["perf", "--list", "review-example"][..],
        &["perf", "--list", "--new"],
        &["perf", "--list", "--write"],
        &["perf", "review-example", "--list", "--json"],
    ] {
        assert_eq!(refused(&s, argv), usage, "{argv:?}");
    }
    let before = s.tree();
    list(&s, &[]).ok();
    list(&s, &["--json"]).ok();
    assert_eq!(s.tree(), before, "--list writes nothing");
}

#[test]
fn ac5e_the_document_matches_its_golden() {
    // brain's `full` seed profile as far as reviews reads it: your own evidence page and one open review
    let s = listed_store();
    let run = list(&s, &["--json"]).ok();
    let store = fs::canonicalize(s.store()).expect("the store exists");
    let doc = run
        .stdout
        .replace(store.to_str().expect("UTF-8"), "<store>")
        .replace("2026-12-09T09:00:00+00:00", "<generated_at>");
    golden("reviews", &doc);
}

// ------------------------------------------------------------------ AC5f: review_missing and the Prepare section

#[test]
fn ac5f_nothing_is_missing_until_a_cycle_is_declared_and_its_date_is_within_the_lead() {
    let declared = cycle("6m", "2026-01-05", 14);
    // the next date is 2027-01-05 until that day is past; the lead is inclusive
    for (day, config, fires) in [
        ("2027-01-01", "", false),
        ("2026-12-09", declared.as_str(), false),
        ("2026-12-21", declared.as_str(), false),
        ("2026-12-22", declared.as_str(), true),
        ("2026-12-25", declared.as_str(), true),
        ("2027-01-05", declared.as_str(), true),
        ("2027-01-06", declared.as_str(), false),
        ("2026-12-25", cycle("6m", "2026-01-05", 5).as_str(), false),
        ("2026-12-31", cycle("6m", "2026-01-05", 5).as_str(), true),
    ] {
        let doc = health(&store(day, config), &["--json"]).json();
        assert_eq!(token(&doc, "review_missing").is_some(), fires, "{day}: {config}");
    }
}

#[test]
fn ac5f_a_missing_review_is_a_token_with_its_remedy_and_a_prepare_item() {
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    let doc = health(&s, &["--json"]).json();
    let token = token(&doc, "review_missing").expect("the token");
    assert_eq!(token["class"], "workload");
    assert_eq!(token["count"], 1);
    assert_eq!(token["detail"], "1 review to schedule");
    assert_eq!(token["remedy"], "create the page: pinax perf --new [<person>]");
    let day = s.day(&[]);
    assert_eq!(
        day["sections"]["prepare"],
        json!([{
            "type": "review", "id": "review:me@2027-01-05", "path": null, "title": "Performance review to schedule",
            "kind": null, "status": null, "attention": null, "next": null, "people": [], "date": "2027-01-05",
            "days_until": 11, "age_days": null, "quiet_days": null, "quiet_threshold": null,
            "threshold_source": null, "next_milestone": null, "task": null, "sensitive": false, "flags": [],
            "stem": null, "series": null, "actions": [], "context": null
        }])
    );
    let tokens: Vec<&str> =
        day["tokens"].as_array().expect("tokens").iter().filter_map(|t| t["key"].as_str()).collect();
    assert!(tokens.contains(&"review_missing"), "{tokens:?}");
    let text = s.pinax(&["day", "--full"]).ok().stdout;
    assert!(text.contains("To prepare") && text.contains("Performance review to schedule"), "{text}");
    for mode in ["--hook", "--notify"] {
        let out = health(&s, &[mode]).stdout;
        assert!(out.contains("1 review to schedule"), "{mode}: {out}");
    }
}

#[test]
fn ac5f_the_page_the_cycle_asks_for_ends_the_token() {
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    s.pinax(&["perf", "--new"]).ok();
    let doc = health(&s, &["--json"]).json();
    assert!(token(&doc, "review_missing").is_none(), "{doc}");
    // the page is open and due in 11 days: the Prepare section shows the page itself
    let items = prepare(&s);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], "resources/review-2027-01-05.md");
    assert_eq!(items[0]["type"], "review");
}

#[test]
fn ac5f_a_review_within_half_a_cycle_of_the_date_covers_it() {
    // every 6 months from 2026-01-05: the date is 2027-01-05, half a cycle is 90.5 days
    for (name, due, status, missing) in [
        ("within half a cycle", "2027-01-08", "planned", false),
        ("further than half a cycle", "2026-09-30", "planned", true),
        ("a done review covers it as well", "2027-01-08", "done", false),
    ] {
        let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
        s.write("resources/n-0000b1.md", &review_page(due, status, None, "2026-12-01", BODY));
        let doc = health(&s, &["--json"]).json();
        assert_eq!(token(&doc, "review_missing").is_some(), missing, "{name}");
    }
    let s = store("2026-12-25", "[reviews]\nlead_days = 14\n");
    person_with_cycle(&s, "pat-doe", "6m", "2026-01-05");
    s.write("resources/n-0000b2.md", &review_page("2027-01-08", "planned", Some("pat-doe"), "2026-12-01", BODY));
    let doc = health(&s, &["--json"]).json();
    assert!(token(&doc, "review_missing").is_none(), "a review with them as subject covers a person's cycle");
    // your own cycle is no one else's: a review of Pat does not cover yours
    s.write("pinax.toml", &cycle("6m", "2026-01-05", 14));
    let doc = health(&s, &["--json"]).json();
    assert_eq!(token(&doc, "review_missing").expect("yours is missing")["count"], 1);
}

#[test]
fn ac5f_a_person_s_missing_review_is_a_sensitive_item_that_names_no_one_elsewhere() {
    let s = store("2026-12-25", "");
    person_with_cycle(&s, "pat-doe", "6m", "2026-01-05");
    let items = prepare(&s);
    assert_eq!(items.len(), 1, "{items:?}");
    let item = &items[0];
    assert_eq!(item["type"], "review");
    assert_eq!(item["id"], "review:resources/pat-doe.md@2027-01-05");
    assert_eq!(item["title"], "Review of pat-doe to schedule");
    assert_eq!(item["people"], json!(["pat-doe"]));
    assert_eq!((&item["date"], &item["days_until"]), (&json!("2027-01-05"), &json!(11)));
    assert_eq!((&item["sensitive"], &item["flags"]), (&json!(true), &json!(["sensitive"])));
    assert_eq!(s.day(&[])["summary"]["sensitive"], 1);
    for mode in ["--hook", "--notify"] {
        let out = health(&s, &[mode]).stdout;
        assert!(
            out.contains("1 review to schedule") && !out.contains("pat-doe") && !out.contains("Pat"),
            "{mode}: {out}"
        );
    }
    // a person with no cycle of their own is not prepared for, whatever yours says
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    let ids: Vec<Value> = prepare(&s).iter().map(|i| i["id"].clone()).collect();
    assert_eq!(ids, [json!("review:me@2027-01-05")]);
}

#[test]
fn ac5f_open_review_pages_within_the_lead_are_prepare_items_beside_the_cycle_s() {
    let s = store("2026-12-09", "");
    s.write("resources/review-near.md", &review_page("2026-12-20", "planned", None, "2026-12-01", BODY));
    s.write("resources/review-far.md", &review_page("2027-01-08", "planned", None, "2026-12-01", BODY));
    s.write("resources/review-done.md", &review_page("2026-12-12", "done", None, "2026-12-01", BODY));
    let ids = |s: &Sandbox| -> Vec<Value> { prepare(s).iter().map(|i| i["id"].clone()).collect() };
    assert_eq!(
        ids(&s),
        [json!("resources/review-near.md")],
        "open, dated within the 14-day lead: no further, no done one"
    );
    let item = &prepare(&s)[0];
    assert_eq!(
        (&item["type"], &item["date"], &item["days_until"]),
        (&json!("review"), &json!("2026-12-20"), &json!(11))
    );
    assert_eq!(item["status"], "planned");
    assert_eq!(item["title"], "Review");
    s.write("pinax.toml", "[reviews]\nlead_days = 40\n");
    assert_eq!(ids(&s), [json!("resources/review-near.md"), json!("resources/review-far.md")], "by date");
    // a report's review is sensitive
    s.write("resources/n-0000b2.md", &review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", BODY));
    let items = prepare(&s);
    let report = items.iter().find(|i| i["id"] == "resources/n-0000b2.md").expect("the report's review");
    assert_eq!(report["sensitive"], true);
    assert_eq!(report["type"], "review");
}

#[test]
fn ac5f_an_overdue_review_page_is_a_review_item_of_the_overdue_section() {
    let s = store("2026-12-09", "");
    s.write("resources/n-0000b2.md", &review_page("2026-12-05", "planned", Some("pat-doe"), "2026-12-01", BODY));
    let day = s.day(&[]);
    let overdue = day["sections"]["overdue"].as_array().expect("overdue");
    assert_eq!(overdue.len(), 1, "{day}");
    assert_eq!((&overdue[0]["type"], &overdue[0]["sensitive"]), (&json!("review"), &json!(true)));
    assert_eq!(day["sections"]["prepare"], json!([]), "an overdue page is no review to prepare");
}

// ------------------------------------------------------------------ review feedback

#[test]
fn ac5e_a_cycle_inside_the_lead_is_missing_until_a_review_covers_it() {
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    assert_eq!(reviews(&s)["subjects"][0]["cycle"], json!({"next_date": "2027-01-05", "missing": true}));
    s.write(REVIEW, &review_page("2027-01-08", "planned", None, "2026-12-01", BODY));
    assert_eq!(reviews(&s)["subjects"][0]["cycle"], json!({"next_date": "2027-01-05", "missing": false}));
}

/// The sandbox's golden day.
const NOW: &str = "2026-12-09T09:00:00Z";

#[test]
fn ac5e_a_locked_store_answers_with_the_head_alone_and_the_text_refuses() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let doc = reviews(&s);
    assert_eq!(doc["schema"], "pinax.reviews/1");
    assert_eq!((&doc["store"]["state"], &doc["store"]["version"]), (&json!("locked"), &Value::Null));
    assert_eq!(doc["store"]["remedy"], "pinax encrypt --unlock (needs your GPG key)");
    assert_eq!(doc["subjects"], json!([]));
    let run = list(&s, &[]).code(1);
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("store is locked"), "{}", run.stderr);
}

#[test]
fn ac5e_a_plain_store_is_read_and_says_so() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(OWN, &evidence_page(None, &["- 2026-12-05 — a line"]));
    s.git_init();
    s.commit_all("store");
    let doc = reviews(&s);
    assert_eq!(doc["store"]["state"], "plain");
    assert_eq!(doc["subjects"][0]["evidence"]["count"], 1);
}

#[test]
fn ac5e_no_store_is_state_off() {
    let s = Sandbox::new().at(NOW);
    let doc = reviews(&s);
    let root = fs::canonicalize(s.root()).expect("the sandbox's root");
    let path = root.join("store").to_str().expect("UTF-8").to_owned();
    assert_eq!(doc["store"]["state"], "off");
    assert_eq!(doc["store"]["remedy"], format!("no pinax store at {path}: `pinax init` or `pinax clone <url>`"));
    assert_eq!(doc["subjects"], json!([]));
}

#[test]
fn ac5e_a_person_is_named_and_ordered_by_their_title() {
    let s = store("2026-12-09", "");
    for (slug, title) in [("pat-doe", "Zed Pat"), ("sam-roe", "Amy Sam")] {
        s.write(
            &format!("resources/{slug}.md"),
            &fm(title, "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2026-01-05\n"),
        );
    }
    let doc = reviews(&s);
    let titles: Vec<&Value> = doc["subjects"].as_array().expect("subjects").iter().map(|s| &s["title"]).collect();
    assert_eq!(titles, ["Amy Sam", "Zed Pat"], "by title, not by path");
    assert_eq!(doc["subjects"][0]["subject"]["stem"], "sam-roe");
    assert_eq!(list(&s, &[]).ok().stdout, "Amy Sam: no open review\nZed Pat: no open review\n");
    let s = store("2026-12-25", "");
    s.write(
        "resources/pat-doe.md",
        &fm("Pat Doe", "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2026-01-05\n"),
    );
    assert_eq!(prepare(&s)[0]["title"], "Review of Pat Doe to schedule", "by their title");
}

#[test]
fn ac5f_two_missing_cycles_are_a_plural_token_and_two_items_by_date_then_id() {
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    person_with_cycle(&s, "pat-doe", "6m", "2026-01-05");
    let doc = health(&s, &["--json"]).json();
    let token = token(&doc, "review_missing").expect("the token");
    assert_eq!((&token["count"], &token["detail"]), (&json!(2), &json!("2 reviews to schedule")));
    let ids: Vec<Value> = prepare(&s).iter().map(|i| i["id"].clone()).collect();
    assert_eq!(ids, [json!("review:me@2027-01-05"), json!("review:resources/pat-doe.md@2027-01-05")]);
    // a person whose date is earlier comes first, whatever the id
    person_with_cycle(&s, "pat-doe", "6m", "2025-12-30");
    let ids: Vec<Value> = prepare(&s).iter().map(|i| i["id"].clone()).collect();
    assert_eq!(ids, [json!("review:resources/pat-doe.md@2026-12-30"), json!("review:me@2027-01-05")]);
}

#[test]
fn ac5f_a_review_page_is_a_prepare_item_from_today_to_the_lead_and_no_further() {
    let s = store("2026-12-09", "");
    for (slug, due) in
        [("review-a", "2026-12-08"), ("review-b", "2026-12-09"), ("review-c", "2026-12-23"), ("review-d", "2026-12-24")]
    {
        s.write(&format!("resources/{slug}.md"), &review_page(due, "planned", None, "2026-12-01", BODY));
    }
    let ids: Vec<Value> = prepare(&s).iter().map(|i| i["id"].clone()).collect();
    assert_eq!(
        ids,
        [json!("resources/review-b.md"), json!("resources/review-c.md")],
        "an overdue page is the Overdue section's; 14 days out is in the lead, 15 is not"
    );
}

#[test]
fn ac5f_the_day_s_text_names_the_review_to_schedule_with_its_date_under_the_heading() {
    let s = store("2026-12-25", &cycle("6m", "2026-01-05", 14));
    let text = s.pinax(&["day", "--full"]).ok().stdout;
    let heading = text.find("To prepare").expect("the heading");
    let line = text.find("Performance review to schedule · due 2027-01-05 (in 11d)").expect("the item's line");
    assert!(heading < line, "{text}");
}

#[test]
fn ac5f_a_review_of_yours_does_not_cover_a_person_s_cycle() {
    let s = store("2026-12-25", "[reviews]\nlead_days = 14\n");
    person_with_cycle(&s, "pat-doe", "6m", "2026-01-05");
    s.write("resources/n-0000b1.md", &review_page("2027-01-08", "planned", None, "2026-12-01", BODY));
    let doc = health(&s, &["--json"]).json();
    assert_eq!(token(&doc, "review_missing").expect("Pat's is missing")["count"], 1);
}
