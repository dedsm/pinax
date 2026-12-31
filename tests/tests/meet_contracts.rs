use std::fs;

use pinax_spec::meeting_open::{ONE, of_series};
use pinax_spec::prepared::{
    BLANK, LEADS, MET, a_group_and_its_promises, finished, met, of_the_meeting, promised, work,
};
use pinax_spec::workload::page;
use pinax_spec::{Sandbox, golden, meeting_with, path_of_meeting, series_page};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const SID: &str = "n-0000a1";

fn seeded() -> Sandbox {
    let s = Sandbox::new().at(NOW);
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
        &json!([{"id": "u1", "summary": "a task", "tags": ["owed", "pat-doe"], "project": "",
                 "priority": "P2", "since": "2026-12-04", "due": null, "people": ["pat-doe"], "of_this_meeting": true}])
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
        let version = match name {
            "meetings" => 1,
            "series" => 2,
            _ => 4,
        };
        assert_eq!(doc["schema"], format!("pinax.{name}/{version}"));
        assert_eq!((&doc["store"]["state"], &doc["store"]["version"]), (&json!("locked"), &Value::Null), "{name}");
        assert_eq!(doc["store"]["remedy"], "pinax encrypt --unlock (needs its key file: --key-file <file>)");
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
fn ac118b_ac220e_series_is_version_2_and_prep_4_with_no_actions() {
    let s = seeded();
    for (schema, args) in [("series/2", &["--series"][..]), ("prep/4", &["pat-doe", "--prep"][..])] {
        let doc = normalised(&s, args);
        assert!(doc.contains(&format!("\"schema\": \"pinax.{schema}\"")), "{doc}");
        assert!(!doc.contains("\"actions\""), "{doc}");
    }
    assert!(normalised(&s, &["pat-doe", "--list"]).contains("\"schema\": \"pinax.meetings/1\""));
}

#[test]
fn ac220e_since_has_the_date_the_pages_with_their_news_and_the_tasks_done_and_is_null_when_never_held() {
    let s = met(NOW);
    let milestones = "\nFor [[n-abc123]].\n\n## Milestones\n\n- [ ] 2026-12-20 — The first week\n";
    s.write("goals/yard.md", &work("The yard", "goal", "active", "wait", milestones));
    s.commit_on("2026-11-26", "store: the work");
    let decided = milestones.replace("[ ]", "[x]") + "\n## Decisions\n\n### By sea — 2026-12-05\n";
    s.write("goals/yard.md", &work("The yard", "goal", "blocked", "go", &decided));
    s.write("projects/new.md", &of_the_meeting("A new one", "begin"));
    let theirs = ["i-wait", "pat-doe"];
    s.resolved(&json!([
        finished("11111111", "Found who signs", &theirs, "", "2026-12-05"),
        finished("22222222", "Sent the plan", &["they-wait", "pat-doe"], "", "2026-12-08"),
    ]));
    let read = || s.pinax(&["meet", "pat-doe", "--prep", "--json"]).ok();
    let doc = read();
    assert_eq!(
        doc.json()["since"],
        json!({
            "date": "2026-12-02",
            "pages": [
                {"path": "goals/yard.md", "stem": "yard", "title": "The yard", "kind": "goal", "status": "blocked",
                 "news": [
                    {"is": "now", "status": "blocked"},
                    {"is": "reached", "milestone": "The first week"},
                    {"is": "decided", "date": "2026-12-05", "decision": "By sea"},
                    {"is": "next", "next": "go"},
                ]},
                {"path": "projects/new.md", "stem": "new", "title": "A new one", "kind": "project", "status": "active",
                 "news": [{"is": "new"}, {"is": "next", "next": "begin"}]},
            ],
            "done": [
                {"id": "22222222-1111-4111-8111-111111111111", "by": "me", "summary": "Sent the plan",
                 "people": ["pat-doe"], "date": "2026-12-08"},
                {"id": "11111111-1111-4111-8111-111111111111", "by": "them", "summary": "Found who signs",
                 "people": ["pat-doe"], "date": "2026-12-05"},
            ],
        })
    );
    assert_eq!(read().stdout, doc.stdout, "the same store and clock give the same bytes");
    s.write(&path_of_meeting(ONE, MET), &of_series(ONE, MET, "planned", BLANK));
    let doc = read().json();
    assert!(doc.as_object().is_some_and(|doc| doc["since"] == Value::Null), "{doc}");
}

#[test]
fn ac220e_a_series_with_one_who_has_no_page_is_a_group_wherever_it_is_told() {
    let s = met(NOW);
    s.write(&format!("resources/{LEADS}.md"), &series_page("The leads", &["pat-doe", "no-page"], ""));
    s.tasks(&json!([promised("aaaaaaaa", "The spare anchor", &["they-wait", "pat-doe"], "")]));
    let doc = s.pinax(&["meet", LEADS, "--prep", "--json"]).ok().json();
    let told = (&doc["series"]["one_to_one"], &doc["promises"]["owe"][0]["of_this_meeting"]);
    assert_eq!(told, (&json!(false), &json!(false)), "{doc}");
    let of_pat = s.pinax(&["meet", "pat-doe", "--prep", "--json"]).ok().json();
    assert_eq!(of_pat["series"]["stem"], ONE, "it is no second 1:1 of the one who has a page");
}

#[test]
fn ac220e_each_open_promise_says_whether_it_is_of_this_meeting() {
    let s = met(NOW);
    a_group_and_its_promises(&s);
    let doc = s.pinax(&["meet", LEADS, "--prep", "--json"]).ok().json();
    let told = |side: &str| -> Vec<(String, bool)> {
        let promises = doc["promises"][side].as_array().expect("promises").iter();
        let told = |promise: &Value| {
            let summary = promise["summary"].as_str().expect("its text").to_owned();
            (summary, promise["of_this_meeting"].as_bool().expect("whether it is of this meeting"))
        };
        promises.map(told).collect()
    };
    let named = |of: &[(&str, bool)]| of.iter().map(|(name, is)| ((*name).to_owned(), *is)).collect::<Vec<_>>();
    assert_eq!(
        told("owe"),
        named(&[
            ("Under the port", true),
            ("Named by both", true),
            ("Named by the leads", true),
            ("Named by the leads long ago", true),
            ("Under the leads", true),
            ("The spare anchor", false),
        ])
    );
    assert_eq!(
        told("owed"),
        named(&[("Under a meeting of the leads", true), ("Between Sam and me", false), ("Named ahead", true)])
    );
    let entry = &doc["series"];
    assert_eq!((&entry["owe"], &entry["owed"]), (&json!(6), &json!(3)), "no count tells of another's: {entry}");
}
