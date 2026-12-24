//! `pinax meet --json`: series, prep and meetings contracts (brain.py 10690–10794: `_series_entry`, `_series_list`,
//! `_series_doc`, `_prep_doc`, `_meetings_doc`; test_fast_contracts' series, prep and meetings goldens).

use std::fs;

use pinax_spec::workload::page;
use pinax_spec::{Sandbox, golden, meeting_with, series_page};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

// brain's seed profile series.
const SID: &str = "n-0000a1";

// brain's `full` seed profile as far as the meetings read it.
fn seeded() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("resources/pat-doe.md", &page("Pat Doe", "resource", "active", "2026-12-01", &[("tags", "[person]")]));
    s.write(&format!("resources/{SID}.md"), &series_page("1:1 with Pat", &["pat-doe"], ""));
    let meeting = meeting_with(SID, "2026-12-02", "done", &["agree the review date"], &[])
        .replace("- [ ] agree the review date\n", "- [ ] agree the review date\n- [x] covered\n");
    s.write(&format!("resources/{SID}/2026-12-02-{SID}.md"), &meeting);
    s
}

fn store_path(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("the store exists").to_str().expect("UTF-8").to_owned()
}

fn normalised(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["meet"];
    argv.extend_from_slice(args);
    argv.push("--json");
    let run = s.pinax(&argv).ok();
    assert!(run.stdout.contains("\"generated_at\": \"2026-12-09T09:00:00+00:00\",\n"), "{}", run.stdout);
    run.stdout.replace(&store_path(s), "<store>").replace("2026-12-09T09:00:00+00:00", "<generated_at>")
}

const READS: [(&str, &[&str]); 3] =
    [("series", &["--series"]), ("prep", &["pat-doe", "--prep"]), ("meetings", &["pat-doe", "--list"])];

#[test]
fn each_document_matches_its_golden_and_reads_the_same_twice() {
    let s = seeded();
    for (name, args) in READS {
        let doc = normalised(&s, args);
        golden(name, &doc);
        assert_eq!(normalised(&s, args), doc, "{name}: a second read differs");
    }
}

#[test]
fn a_read_names_its_series_by_id_as_by_person() {
    let s = seeded();
    for (name, read) in [("prep", "--prep"), ("meetings", "--list")] {
        assert_eq!(normalised(&s, &[SID, read]), normalised(&s, &["pat-doe", read]), "{name}");
    }
    let run = s.pinax(&["meet", "nobody", "--prep", "--json"]).code(1);
    assert_eq!(run.stdout, "", "a refusal prints no document");
    assert_eq!(run.said(), ["pinax: no page matching 'nobody'"]);
}

#[test]
fn the_entry_counts_the_series_promises() {
    // brain's test_tasks_count_for_the_series_people: what I owe and what I am owed, for the series' people
    let s = seeded();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n");
    s.tasks(&json!([
        pinax_spec::task("u1", 1, &["owed", "pat-doe"], ""),
        pinax_spec::task("u2", 2, &["waiting", "pat-doe"], ""),
        pinax_spec::task("u3", 3, &["waiting", "pat-doe"], ""),
        pinax_spec::task("u4", 4, &["owed", "sam-roe"], ""),
    ]));
    let doc = s.pinax(&["meet", "--series", "--json"]).ok().json();
    let entry = &doc["series"][0];
    assert_eq!((&entry["owe"], &entry["owed"], &entry["tasks_state"]), (&json!(1), &json!(2), &json!("ok")));
    let prep = s.pinax(&["meet", "pat-doe", "--prep", "--json"]).ok().json();
    assert_eq!(prep["promises"]["state"], "ok");
    let owe = &prep["promises"]["owe"];
    assert_eq!(
        owe,
        &json!([{"uuid": "u1", "id": 1, "summary": "a task", "tags": ["owed", "pat-doe"], "project": "",
                 "priority": "P2", "since": "2026-12-04", "due": null, "people": ["pat-doe"]}])
    );
    assert_eq!(prep["promises"]["owed"].as_array().map(Vec::len), Some(2));
}

#[test]
fn a_locked_store_answers_with_the_head_alone_and_the_text_forms_refuse() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    for (name, args) in READS {
        let mut argv = vec!["meet"];
        argv.extend_from_slice(args);
        let doc = s.pinax(&[argv.clone(), vec!["--json"]].concat()).ok().json();
        let version = if name == "meetings" { 1 } else { 2 };
        assert_eq!(doc["schema"], format!("pinax.{name}/{version}"));
        assert_eq!((&doc["store"]["state"], &doc["store"]["version"]), (&json!("locked"), &Value::Null), "{name}");
        assert_eq!(doc["store"]["remedy"], "pinax encrypt --unlock (needs your GPG key)");
        for (key, value) in doc.as_object().expect("an object") {
            if let Value::Array(items) = value {
                assert!(items.is_empty(), "{name}: {key}");
            }
        }
        if name != "series" {
            assert_eq!(doc["series"], Value::Null, "{name}");
        }
        let run = s.pinax(&argv).code(1);
        assert_eq!(run.stdout, "", "{name}: the text form of a locked store");
        assert!(run.stderr.contains("store is locked"), "{name}: {}", run.stderr);
    }
}

#[test]
fn a_plain_store_is_read_and_says_so() {
    let s = seeded();
    s.git_init();
    s.commit_all("store");
    for (name, args) in READS {
        let mut argv = vec!["meet"];
        argv.extend_from_slice(args);
        argv.push("--json");
        let doc = s.pinax(&argv).ok().json();
        assert_eq!(doc["store"]["state"], "plain", "{name}");
    }
    let doc = s.pinax(&["meet", "--series", "--json"]).ok().json();
    assert_eq!(doc["series"][0]["stem"], SID);
}

#[test]
fn no_store_is_state_off() {
    let s = Sandbox::new().at(NOW);
    for (name, args) in READS {
        let mut argv = vec!["meet"];
        argv.extend_from_slice(args);
        argv.push("--json");
        let doc = s.pinax(&argv).ok().json();
        let root = fs::canonicalize(s.root()).expect("the sandbox's root");
        let path = root.join("store").to_str().expect("UTF-8").to_owned();
        assert_eq!(doc["store"]["state"], "off", "{name}");
        assert_eq!(doc["store"]["remedy"], format!("no pinax store at {path}: `pinax init` or `pinax clone <url>`"));
    }
}

#[test]
fn ac118b_series_and_prep_are_version_2_with_no_actions() {
    let s = seeded();
    for (name, args) in [("series", &["--series"][..]), ("prep", &["pat-doe", "--prep"][..])] {
        let doc = normalised(&s, args);
        assert!(doc.contains(&format!("\"schema\": \"pinax.{name}/2\"")), "{doc}");
        assert!(!doc.contains("\"actions\""), "{doc}");
    }
    assert!(normalised(&s, &["pat-doe", "--list"]).contains("\"schema\": \"pinax.meetings/1\""));
}
