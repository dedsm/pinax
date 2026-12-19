//! The activity clock's cache and `pinax activity --warm` (ST20; brain.py 7757–7822 `_cache_read`, `_cache_write`,
//! `_clock_history`, 11985–12016 `_warm`, `cmd_activity`; the cache cases of test_slow_activity).
//!
//! A read of the history leaves `.git/pinax/activity-v2.json` behind: the head it read up to, the page set there (each
//! page's blob id) and each page's history entry (date, `commit` or `log`, commit id): paths, dates and ids only,
//! never page text. The next read reuses it at the same head, extends it from its head when that is an ancestor of
//! HEAD, and recomputes it otherwise, or when it is not a cache of this algorithm and these paths. A read that fails
//! writes none; a cache that cannot be written is gone without. `pinax activity --warm` builds it in full.

use pinax_spec::Sandbox;
use serde_json::Value;

const NOW: &str = "2026-12-09T09:00:00Z";
const CACHE: &str = ".git/pinax/activity-v2.json";
const PX: &str = "projects/px.md";

/// A project created on `created`, its body its own.
fn project(created: &str) -> String {
    format!(
        "---\ntitle: PX\nkind: project\nstatus: active\nowner: me\ncreated: {created}\nupdated: {created}\n\
         verified: {created}\nstarted: {created}\n---\n\n# PX\n\nwork notes on px, kept apart from the others\n"
    )
}

/// A plain git store with px committed on 2026-11-01 and worked on, committed, on 2026-11-10; no cache yet.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.git_init();
    s.write(PX, &project("2026-11-01"));
    s.commit_on("2026-11-01", "store: 3 files");
    s.write(PX, &(s.read(PX) + "second\n"));
    s.commit_on("2026-11-10", "projects: 1 file");
    assert!(!s.store().join(CACHE).exists(), "no cache before a read");
    s
}

fn cache_text(s: &Sandbox) -> String {
    std::fs::read_to_string(s.store().join(CACHE)).unwrap_or_else(|e| panic!("{CACHE}: {e}"))
}

fn cache(s: &Sandbox) -> Value {
    serde_json::from_str(&cache_text(s)).unwrap_or_else(|e| panic!("{CACHE} is no JSON: {e}"))
}

fn write_cache(s: &Sandbox, doc: &Value) {
    std::fs::write(s.store().join(CACHE), doc.to_string()).expect("the cache written");
}

/// A date only the cache has, for a read that reuses it to show.
fn mark(s: &Sandbox) {
    let mut doc = cache(s);
    doc["dates"][PX][0] = "2026-11-30".into();
    write_cache(s, &doc);
}

/// px's date, as `pinax activity --json` gives it with the clock ok.
#[track_caller]
fn date(s: &Sandbox) -> String {
    let doc = s.pinax(&["activity", "--json"]).ok().json();
    assert_eq!(doc["clock"]["state"], "ok", "{doc}");
    doc["pages"][PX]["date"].as_str().unwrap_or_else(|| panic!("px dated: {doc}")).to_owned()
}

#[test]
fn warm_builds_the_cache_which_holds_paths_dates_and_ids_only() {
    let s = store();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    let blob = s.git(&["rev-parse", &format!("HEAD:{PX}")]).ok().stdout.trim().to_owned();
    let run = s.pinax(&["activity", "--warm"]).ok();
    assert_eq!(run.stdout, "activity: 1 page(s) dated\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    let text = cache_text(&s);
    for word in ["work notes", "second", "PX"] {
        assert!(!text.contains(word), "page text in the cache: {word}: {text}");
    }
    let doc = cache(&s);
    let keys: Vec<&str> = doc.as_object().expect("an object").keys().map(String::as_str).collect();
    assert_eq!(keys, ["algo", "dates", "head", "pages", "paths"]);
    assert_eq!(doc["algo"], 2);
    assert_eq!(doc["head"], head.as_str());
    assert_eq!(doc["pages"], serde_json::json!({PX: blob}));
    assert_eq!(doc["dates"], serde_json::json!({PX: ["2026-11-10", "commit", head]}));
    let paths: Vec<&str> = doc["paths"].as_array().expect("a list").iter().filter_map(Value::as_str).collect();
    for path in ["areas", "projects", "resources", "archive", "log.md", "log-archive"] {
        assert!(paths.contains(&path), "{path} in {paths:?}");
    }
}

#[test]
fn a_read_reuses_the_cache_extends_it_and_recomputes_it_after_a_reset() {
    let s = store();
    assert_eq!(date(&s), "2026-11-10");
    assert!(s.store().join(CACHE).exists(), "a read writes the cache");
    mark(&s);
    assert_eq!(date(&s), "2026-11-30", "reused at the same head");
    s.write("projects/other.md", &project("2026-12-01").replace("PX", "OTHER").replace("on px", "on other"));
    s.commit_on("2026-12-01", "projects: 1 file");
    assert_eq!(date(&s), "2026-11-30", "extended after a new commit: older commits are not read again");
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    assert_eq!(cache(&s)["head"], head.as_str());
    assert_eq!(cache(&s)["dates"]["projects/other.md"][0], "2026-12-01");
    s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
    assert_eq!(date(&s), "2026-11-10", "recomputed after a reset");
    // q --stale reads it too
    mark(&s);
    let stale = s.pinax(&["q", "--stale", "20", "--json"]).ok().json();
    assert_eq!(stale, serde_json::json!([]), "px is 9 days quiet by the cache's date, 29 by its history");
}

#[test]
fn a_cache_of_another_algorithm_or_other_paths_or_unreadable_is_recomputed() {
    let s = store();
    assert_eq!(date(&s), "2026-11-10");
    let good = cache(&s);
    let mut cases: Vec<(&str, String)> = Vec::new();
    let with = |change: &dyn Fn(&mut Value)| {
        let mut doc = good.clone();
        doc["dates"][PX][0] = "2026-11-30".into();
        change(&mut doc);
        doc.to_string()
    };
    cases.push(("another algorithm", with(&|d| d["algo"] = 1.into())));
    cases.push((
        "a path added to those read",
        with(&|d| d["paths"].as_array_mut().expect("a list").push("newbucket".into())),
    ));
    cases.push(("a date that is none", with(&|d| d["dates"][PX][0] = "2026-13-01".into())));
    cases.push(("an evidence that is none", with(&|d| d["dates"][PX][1] = "rumour".into())));
    cases.push(("no head", with(&|d| d["head"] = Value::Null)));
    cases.push(("not JSON", "{\"algo\": 2,".to_owned()));
    cases.push(("not an object", "[]".to_owned()));
    for (name, text) in cases {
        std::fs::write(s.store().join(CACHE), &text).expect("the cache written");
        assert_eq!(date(&s), "2026-11-10", "{name}");
        assert_eq!(cache(&s), good, "{name}: rewritten");
    }
}

#[test]
fn a_cache_that_cannot_be_written_is_gone_without() {
    let s = store();
    std::fs::create_dir_all(s.store().join(".git")).expect(".git");
    std::fs::write(s.store().join(".git/pinax"), "a file where the cache's folder goes\n").expect("written");
    assert_eq!(date(&s), "2026-11-10");
    let run = s.pinax(&["activity", "--warm"]).ok();
    assert_eq!(run.stdout, "activity: 1 page(s) dated\n");
}

#[test]
fn a_failing_git_writes_no_cache_and_warm_says_so() {
    let s = store().with_failing_git("log");
    let run = s.pinax(&["activity", "--warm"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said().len(), 1, "{}", run.stderr);
    assert!(run.said()[0].starts_with("pinax activity: clock degraded: git log: "), "{}", run.stderr);
    assert!(run.stderr.contains("simulated log failure"), "{}", run.stderr);
    let doc = s.pinax(&["activity", "--json"]).ok().json();
    assert_eq!(doc["clock"]["state"], "degraded");
    assert_eq!(doc["pages"][PX], serde_json::json!({"date": "2026-11-01", "evidence": "created"}));
    assert!(!s.store().join(CACHE).exists(), "no cache from a failed read");
}

#[test]
fn a_failing_working_tree_read_still_leaves_the_history_s_cache() {
    // The history read succeeded before the working tree's failed: its cache (history only, valid) is written, though
    // this run's dates fall back to `created`.
    let s = store().with_failing_git("diff-index");
    let doc = s.pinax(&["activity", "--json"]).ok().json();
    assert_eq!(doc["clock"]["state"], "degraded");
    assert!(doc["clock"]["detail"].as_str().is_some_and(|d| d.starts_with("git diff-index: ")), "{doc}");
    assert_eq!(cache(&s)["dates"][PX][0], "2026-11-10");
}

#[test]
fn warm_on_a_store_with_no_git_says_the_clock_is_degraded() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PX, &project("2026-11-01"));
    let run = s.pinax(&["activity", "--warm"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["pinax activity: clock degraded: not a git repository"]);
}
