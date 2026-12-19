//! What `pinax day` reads besides the pages (E12 ST45; brain.py 8485–8513 `_git_source`/`_remote_source`, 8554–8563
//! `_encryption_source`, 8617–8664 `_state`'s reads, 9583–9612, 9965–10113): the sources its document and its text
//! name (dstask's read, git, the activity clock, the encryption, the remote) and the activity clock read within the
//! machine's time budget, `activity.budget_seconds` (0: no limit), a git that hangs degrading the clock instead of the
//! day (brain's BRAIN_TEST_CLOCK_BUDGET case of test_slow_activity). And the contract: every enum of pinax.day/1 is
//! in its schema (test_fast_day's). The remote's ahead, behind and last fetch, and the store tokens, are ST27's.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::Sandbox;
use pinax_spec::workload::{page, project};
use serde_json::{Value, json};

/// The instant every run here is made at: brain's workload day.
const NOW: &str = "2026-12-09T09:00:00Z";

/// A clean store (stamped, with PERSONAL.md) at `NOW` holding one project, with the stub dstask holding no task.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("projects/p1.md", &project("P1", &[]));
    s
}

/// The same store made a repository, everything committed on 2026-11-20, its clock given no time budget (a loaded
/// machine must not degrade it).
fn repository() -> Sandbox {
    let s = store();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-11-20", "the store");
    s
}

/// `pinax day <args>` as text, which must succeed.
#[track_caller]
fn text(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["day"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

/// The off remote: no repository to read it from, or no `origin`.
fn remote_off() -> Value {
    json!({"state": "off", "detail": null, "fetched_at": null, "behind": null, "ahead": null})
}

#[test]
fn the_sources_of_a_store_that_is_no_repository() {
    let s = store();
    let doc = s.day(&[]);
    assert_eq!(
        doc["sources"],
        json!({
            "dstask": {"state": "ok", "detail": null},
            "git": {"state": "off", "detail": "not a git repository"},
            "clock": {"state": "degraded", "kind": "activity", "detail": "not a git repository"},
            "encryption": {"state": "off", "detail": "not a git repository"},
            "remote": remote_off(),
        })
    );
    // a degraded clock dates each page by its `created`: no balance
    assert_eq!(doc["summary"]["balance"]["line"], Value::Null);
}

#[test]
fn the_sources_of_a_repository() {
    let s = repository();
    let doc = s.day(&[]);
    assert_eq!(doc["sources"]["git"], json!({"state": "ok", "detail": null}));
    assert_eq!(doc["sources"]["clock"], json!({"state": "ok", "kind": "activity", "detail": null}));
    assert_eq!(doc["sources"]["encryption"], json!({"state": "plain", "detail": "not encrypted"}));
    assert_eq!(doc["sources"]["remote"], remote_off());
    // the text names only the sources that are not ok, nor off without a reason
    let lines: Vec<String> = text(&s, &[]).lines().map(str::to_owned).collect();
    assert!(lines.contains(&"encryption plain (not encrypted)".to_owned()), "{lines:?}");
}

#[test]
fn the_dstask_read_as_the_day_names_it() {
    let s = store();
    // skipped on request
    assert_eq!(s.day(&["--no-dstask"])["sources"]["dstask"], json!({"state": "skipped", "detail": "--no-dstask"}));
    assert!(s.dstask_calls().is_empty(), "{:?}", s.dstask_calls());
    let skipped = text(&s, &["--no-dstask"]);
    assert!(skipped.lines().next().is_some_and(|l| l.ends_with(" · dstask skipped")), "{skipped}");
    assert!(skipped.contains("\ndstask skipped (--no-dstask) · git off"), "{skipped}");
    // read with `show-open --`
    s.day(&[]);
    assert_eq!(s.dstask_calls(), ["show-open --"]);
    // unavailable, with its reason, never "no tasks"
    s.dstask_mode("exit1");
    let dstask = &s.day(&[])["sources"]["dstask"];
    assert_eq!(dstask["state"], "unavailable");
    assert!(dstask["detail"].as_str().is_some_and(|d| d.contains("simulated failure")), "{dstask}");
    assert!(text(&s, &[]).lines().next().is_some_and(|l| l.ends_with(" · dstask unavailable")));
    // off on this machine
    s.dstask_mode("json");
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(s.day(&[])["sources"]["dstask"], json!({"state": "off", "detail": "local.toml"}));
}

/// A git that runs the git on PATH, but hangs (sleeps a minute) on a run naming `word`: the program to name in
/// PINAX_GIT.
fn hanging_git(s: &Sandbox, word: &str) -> String {
    let path = s.root().join(format!("git-hanging-{word}"));
    let script =
        format!("#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in {word}) exec sleep 60;; esac; done\nexec git \"$@\"\n");
    fs::write(&path, script).expect("setting up the test: a hanging git");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("setting up the test: its mode");
    path.display().to_string()
}

#[test]
fn a_git_slower_than_the_time_budget_degrades_the_clock_not_the_day() {
    let s = repository();
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-12-08", "q1");
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 1\n", s.store().display()));
    let git = hanging_git(&s, "log");
    let s = s.with_env("PINAX_GIT", &git);
    let doc = s.day(&[]);
    assert_eq!(
        doc["sources"]["clock"],
        json!({"state": "degraded", "kind": "activity", "detail": "time budget exceeded (1 s)"})
    );
    // every page is dated by its `created`: q1 is quiet, though a commit touched it yesterday
    let quiet: Vec<&Value> = doc["sections"]["quiet"].as_array().expect("a list").iter().map(|i| &i["id"]).collect();
    assert_eq!(quiet, [&json!("projects/q1.md")]);
    let shown = text(&s, &[]);
    assert!(shown.contains("clock degraded (time budget exceeded (1 s))"), "{shown}");
}

#[test]
fn with_no_time_budget_the_clock_reads_the_history() {
    let s = repository();
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-12-08", "q1");
    let doc = s.day(&[]);
    assert_eq!(doc["sources"]["clock"]["state"], "ok");
    // dated by the commit that wrote it: not quiet
    assert_eq!(doc["sections"]["quiet"], json!([]));
}

/// The values a schema allows, following a `$ref` to its definition and the branches of an `anyOf` / `oneOf`.
fn enum_of(root: &Value, schema: &Value) -> Vec<Value> {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let target = root.pointer(reference.trim_start_matches('#')).unwrap_or_else(|| panic!("no {reference}"));
        return enum_of(root, target);
    }
    if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        let mut values = values.clone();
        if schema.get("type").and_then(Value::as_array).is_some_and(|t| t.contains(&json!("null")))
            && !values.contains(&Value::Null)
        {
            values.push(Value::Null);
        }
        return values;
    }
    if let Some(value) = schema.get("const") {
        return vec![value.clone()];
    }
    if schema.get("type") == Some(&json!("null")) {
        return vec![Value::Null];
    }
    let branches = schema.get("anyOf").or_else(|| schema.get("oneOf")).and_then(Value::as_array);
    branches.map(|b| b.iter().flat_map(|s| enum_of(root, s)).collect()).unwrap_or_default()
}

/// `values`, sorted by their JSON text.
fn sorted(values: &[Value]) -> Vec<Value> {
    let mut values = values.to_vec();
    values.sort_by_key(ToString::to_string);
    values
}

/// The schema of the object at `pointer` (a `$ref` followed).
fn object_at<'a>(root: &'a Value, pointer: &str) -> &'a Value {
    let mut found = root.pointer(pointer).unwrap_or_else(|| panic!("no {pointer} in the schema"));
    while let Some(reference) = found.get("$ref").and_then(Value::as_str) {
        found = root.pointer(reference.trim_start_matches('#')).unwrap_or_else(|| panic!("no {reference}"));
    }
    if let Some(items) = found.get("items") {
        return object_at_value(root, items);
    }
    found
}

fn object_at_value<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    match schema.get("$ref").and_then(Value::as_str) {
        Some(reference) => object_at_value(
            root,
            root.pointer(reference.trim_start_matches('#')).unwrap_or_else(|| panic!("no {reference}")),
        ),
        None => schema,
    }
}

#[test]
fn every_enum_of_the_contract_is_in_the_schema() {
    let schema = pinax_spec::schema("pinax.day/1");
    let pick = object_at(&schema, "/properties/pick");
    let item = object_at_value(&schema, &pick["properties"]["item"]);
    let reason = enum_of(&schema, &pick["properties"]["reason"]);
    assert_eq!(
        sorted(&reason),
        sorted(&[
            json!("overdue"),
            json!("owed_alert"),
            json!("due_lead"),
            json!("meeting_today"),
            json!("focus"),
            json!("owed"),
            json!("due_soon"),
            json!("quiet")
        ])
    );
    assert_eq!(
        sorted(&enum_of(&schema, &item["properties"]["type"])),
        sorted(&["page", "milestone", "task", "meeting", "review"].map(|v| json!(v)))
    );
    let flags = object_at_value(&schema, &item["properties"]["flags"]["items"]);
    assert_eq!(
        sorted(&enum_of(&schema, flags)),
        sorted(
            &[
                "overdue",
                "due_today",
                "in_lead",
                "in_window",
                "owed_alert",
                "over_threshold",
                "stalled",
                "orphaned",
                "blocked",
                "focus",
                "tracking",
                "over_limit",
                "carried",
                "planned_past",
                "sensitive",
                "unscheduled"
            ]
            .map(|v| json!(v))
        )
    );
    assert_eq!(
        sorted(&enum_of(&schema, &item["properties"]["threshold_source"])),
        sorted(&[
            json!("default"),
            json!("built-in"),
            json!("pinax.toml"),
            json!("local.toml"),
            json!("ancestor"),
            json!("page"),
            json!("flag"),
            Value::Null
        ])
    );
    let sources = object_at(&schema, "/properties/sources");
    for source in ["dstask", "git", "clock", "encryption", "remote"] {
        let s = object_at_value(&schema, &sources["properties"][source]);
        assert_eq!(
            sorted(&enum_of(&schema, &s["properties"]["state"])),
            sorted(
                &["ok", "unavailable", "off", "skipped", "degraded", "absent", "locked", "plain", "stale"]
                    .map(|v| json!(v))
            ),
            "{source}"
        );
    }
    let clock = object_at_value(&schema, &sources["properties"]["clock"]);
    assert_eq!(sorted(&enum_of(&schema, &clock["properties"]["kind"])), sorted(&[json!("activity"), Value::Null]));
    let tokens = object_at(&schema, "/properties/tokens");
    assert_eq!(sorted(&enum_of(&schema, &tokens["properties"]["class"])), sorted(&[json!("store"), json!("workload")]));
}
