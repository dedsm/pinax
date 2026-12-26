use pinax_spec::Sandbox;
use pinax_spec::workload::{page, project};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write("projects/p1.md", &project("P1", &[]));
    s
}

fn repository() -> Sandbox {
    let s = store();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-11-20", "the store");
    s
}

#[track_caller]
fn text(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["day"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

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
    let lines: Vec<String> = text(&s, &[]).lines().map(str::to_owned).collect();
    assert!(lines.contains(&"encryption plain (not encrypted)".to_owned()), "{lines:?}");
}

#[test]
fn the_dstask_read_as_the_day_names_it() {
    let s = store();
    assert_eq!(s.day(&["--no-dstask"])["sources"]["dstask"], json!({"state": "skipped", "detail": "--no-dstask"}));
    let skipped = text(&s, &["--no-dstask"]);
    assert!(skipped.lines().next().is_some_and(|l| l.ends_with(" · dstask skipped")), "{skipped}");
    assert!(skipped.contains("\ndstask skipped (--no-dstask) · git off"), "{skipped}");
    s.unreadable_task();
    let dstask = &s.day(&[])["sources"]["dstask"];
    assert_eq!(dstask["state"], "unavailable");
    assert!(dstask["detail"].as_str().is_some_and(|d| d.starts_with("open/broken.toml: ")), "{dstask}");
    let day = text(&s, &[]);
    assert!(day.lines().next().is_some_and(|l| l.ends_with(" · dstask unavailable")), "{day}");
    let said = day.lines().find(|l| l.contains("tasks unavailable: open/broken.toml: ")).unwrap_or_else(|| panic!("{day}"));
    assert!(said.contains(" checkout -- open/broken.toml"), "how to put it back: {said}");
    s.readable_again();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(s.day(&[])["sources"]["dstask"], json!({"state": "off", "detail": "local.toml"}));
}

#[test]
fn a_git_slower_than_the_time_budget_degrades_the_clock_not_the_day() {
    let s = repository();
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-10-01", &[]));
    s.commit_on("2026-12-08", "q1");
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 1\n", s.store().display()));
    let git = s.hanging_git("log");
    let s = s.with_env("PINAX_GIT", &git);
    let doc = s.day(&[]);
    assert_eq!(
        doc["sources"]["clock"],
        json!({"state": "degraded", "kind": "activity", "detail": "time budget exceeded (1 s)"})
    );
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
    assert_eq!(doc["sections"]["quiet"], json!([]));
}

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

fn sorted(values: &[Value]) -> Vec<Value> {
    let mut values = values.to_vec();
    values.sort_by_key(ToString::to_string);
    values
}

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
    let schema = pinax_spec::schema("pinax.day/2");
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
