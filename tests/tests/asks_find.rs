use pinax_spec::found::{CREATED, NONE, NOW, OF_PAT, of_pat, store, with_a_secret};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Asking, evidence_page, meeting_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

#[track_caller]
fn sought(app: &mut Asking, words: &str) -> Value {
    app.post("/api/find", &json!({"words": words, "among": "all"}))
}

fn told(found: &Value) -> Vec<Vec<&str>> {
    let rows = found["rows"].as_array().expect("the rows");
    rows.iter().map(|row| ["title", "line"].iter().filter_map(|part| row[part].as_str()).collect()).collect()
}

#[track_caller]
fn is_found(app: &mut Asking, words: &str, rows: &[&[&str]]) {
    let found = sought(app, words);
    assert_eq!(told(&found), rows, "{words:?}");
    let note = if rows.is_empty() { json!(NONE) } else { Value::Null };
    assert_eq!((&found["none"], &found["note"]), (&json!(rows.is_empty()), &note), "{words:?}");
}

#[test]
fn ac135f_what_is_found_holds_every_word_in_its_title_or_file_name_and_stands_in_order() {
    let s = store();
    s.write("projects/harbour-cafe.md", &project("Winter hours", &[]));
    s.write("projects/opening.md", &project("Café of the Harbour", &[]));
    s.write("projects/other.md", &project("Berth feed", &[("summary", "The harbour café in winter")]));
    for (slug, title, status) in [
        ("a", "Port a done", "done"),
        ("b", "The port b", "active"),
        ("c", "port plan", "active"),
        ("d", "A port plan", "blocked"),
        ("e", "Port of call", "idea"),
        ("f", "An old port", "archived"),
        ("g", "The plan of a port", "planned"),
    ] {
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, CREATED, &[]));
    }
    for n in 0..23 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &[&[&str]]); 10] = [
        ("HARBOUR cafe", &[&["Café of the Harbour"], &["Winter hours"]]),
        ("wint harb", &[&["Winter hours"]]),
        ("cÄfe  opening", &[&["Café of the Harbour"]]),
        ("feed winter", &[]),
        ("feed", &[&["Berth feed", "The harbour café in winter"]]),
        ("projects", &[]),
        (
            "PORT",
            &[
                &["Port of call"],
                &["port plan"],
                &["A port plan"],
                &["The plan of a port"],
                &["The port b"],
                &["Port a done"],
                &["An old port"],
            ],
        ),
        ("port pl", &[&["port plan"], &["A port plan"], &["The plan of a port"]]),
        ("plan port", &[&["A port plan"], &["port plan"], &["The plan of a port"]]),
        ("going 22", &[&["Going 22"]]),
    ];
    for (words, held) in rows {
        is_found(&mut app, words, held);
    }
    let going = sought(&mut app, "going");
    let twenty: Vec<String> = (0..20).map(|n| format!("Going {n:02}")).collect();
    assert_eq!(told(&going).concat(), twenty);
    assert_eq!(going["note"], "And 3 more");
}

#[test]
fn ac135g_with_nothing_typed_it_holds_the_six_worked_on_last_by_the_clock_of_activity_without_reviews_or_evidence() {
    let s = clean_store(NOW);
    s.write("goals/far.md", &page("Sail far", "goal", "active", "2026-11-01", &[]));
    s.write("projects/one.md", &page("One", "project", "active", "2026-11-01", &[("parent", "[[far]]")]));
    s.write("projects/two.md", &page("Two", "project", "done", "2026-11-01", &[("summary", "Second of them")]));
    for name in ["three", "four", "five", "six", "seven"] {
        s.write(&format!("projects/{name}.md"), &page(name, "project", "active", "2026-11-01", &[]));
    }
    s.commit_on("2026-11-02", "pages");
    for (day, path) in [
        ("2026-12-02", "projects/seven.md"),
        ("2026-12-03", "goals/far.md"),
        ("2026-12-04", "projects/six.md"),
        ("2026-12-05", "projects/two.md"),
        ("2026-12-06", "projects/four.md"),
        ("2026-12-07", "projects/one.md"),
    ] {
        s.write(path, &(s.read(path) + "\nWorked on.\n"));
        s.commit_on(day, "work");
    }
    s.write("projects/five.md", &s.read("projects/five.md").replace("verified: 2026-11-01", "verified: 2026-12-08"));
    s.commit_on("2026-12-08", "a date alone is no work");
    s.person("pat");
    s.commit_on("2026-12-01", "pat");
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-08 — shipped it"]));
    s.write(
        "resources/mine.md",
        &evidence_page(None, &["- 2026-12-08 — mine"]).replace("title: Evidence", "title: Praise"),
    );
    s.write("resources/n-abc124.md", &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nWords.\n"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let lately: &[&[&str]] =
        &[&["One", "Sail far"], &["four"], &["Two", "Second of them"], &["six"], &["Sail far"], &["seven"]];
    for nothing in ["", "  "] {
        let found = sought(&mut app, nothing);
        assert_eq!(told(&found), lately, "{nothing:?}");
        assert_eq!((&found["heading"], &found["note"]), (&json!("Worked on lately"), &Value::Null), "{nothing:?}");
        assert!(!found.to_string().contains("n-abc12") && !found.to_string().contains("Praise"), "{found}");
    }
    for around in ["/api/side", "/api/changes", "/api/page?path=projects/one.md"] {
        let told = app.get(around).to_string();
        assert!(!told.contains("n-abc12") && !told.contains("Praise"), "{around}: {told}");
    }
    assert_eq!(sought(&mut app, "zebra")["heading"], Value::Null);
}

#[test]
fn ac135h_a_row_has_the_title_and_the_page_above_or_the_summary_and_a_review_only_whom_it_is_about() {
    let s = store();
    of_pat(&s);
    s.write("resources/n-abc125.md", &review_page("2026-06-20", "done", Some("ghost"), CREATED, ""));
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-02 — a zeppelin of mine"]));
    s.write(
        "resources/my-year.md",
        &review_page("2026-12-31", "planned", Some("me"), CREATED, "").replace("\"[[me]]\"", "me"),
    );
    s.write("areas/example-area.md", &page("Leading people", "area", "active", CREATED, &[]));
    s.write("goals/far.md", &page("Sail far", "goal", "active", CREATED, &[("summary", "To the zeppelin")]));
    s.write("projects/one.md", &project("One boat", &[("parent", "[[far]]"), ("summary", "Not this")]));
    s.write("projects/bare.md", &project("Bare boat", &[]));
    s.write("projects/child.md", &project("Child boat", &[("parent", "[[n-abc124]]"), ("summary", "Of its own")]));
    s.write("resources/n-aaaaaa.md", &series_page("1:1 with Pat Doe", &["pat"], ""));
    s.write(
        "resources/n-aaaaaa/2026-12-09-n-aaaaaa.md",
        &meeting_with("n-aaaaaa", "2026-12-09", "planned", &["zeppelin"], &[]),
    );
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &[&[&str]]); 10] = [
        ("boat", &[&["Bare boat"], &["Child boat", "Of its own"], &["One boat", "Sail far"]]),
        ("sail", &[&["Sail far", "To the zeppelin"]]),
        ("review", &[&["Review", "About you"], &["Review", "About Pat Doe"], &["Review", "About ghost"]]),
        ("evidence", &[&["Evidence", "About you"], &["Evidence", "About Pat Doe"]]),
        ("doe pat", &[&["1:1 with Pat Doe"], OF_PAT[0], OF_PAT[1], OF_PAT[2]]),
        ("2026-12-09", &[&["1:1 with Pat, 9 December", "1:1 with Pat Doe"]]),
        ("review pat", &[&["Review", "About Pat Doe"]]),
        ("doe evid", &[&["Evidence", "About Pat Doe"]]),
        ("zeppelin", &[]),
        ("ready for more", &[]),
    ];
    for (words, held) in rows {
        is_found(&mut app, words, held);
    }
    let mut said: Vec<String> = Vec::new();
    for words in rows.map(|(words, _)| words).into_iter().chain([""]) {
        let mut found = sought(&mut app, words);
        said.push(found.to_string());
        found["rows"].as_array_mut().expect("the rows").retain(|row| row["title"] != "Leading people");
        assert!(!found.to_string().contains("Leading people"), "the page above a review is told: {found}");
    }
    for around in ["/api/side", "/api/changes", "/api/page?path=projects/bare.md"] {
        said.push(app.get(around).to_string());
    }
    for told in said {
        for held in ["Ready for more", "shipped", "2026-12-20", "of a year"] {
            assert!(!told.contains(held), "{held:?} is told: {told}");
        }
    }
}

#[test]
fn ac180a_a_meeting_of_a_series_is_told_with_its_date_in_words_and_found_by_the_one_in_its_title_or_file_name() {
    let s = store();
    let held = |date: &str, title: &str| meeting_page("weekly", date).replace(&format!("Sync — {date}"), title);
    s.write("resources/weekly.md", &series_page("Harbour weekly", &[], ""));
    for (name, title) in [
        ("2026-12-09", "Harbour weekly — 2026-12-09"),
        ("2025-12-30", "Harbour weekly — 2025-12-30"),
        ("2026-12-08", "The Harbour weekly, moved — 2026-12-08"),
        ("2026-12-07", "Weekly of the harbour — 2026-12-07"),
        ("2026-12-06", "The day of the storm"),
        ("2026-12-05", "Harbour weekly, put off — 2026-12-04"),
    ] {
        s.write(&format!("resources/weekly/{name}-weekly.md"), &held(name, title));
    }
    s.write("projects/dig.md", &project("Dig — 2026-12-05", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let all: [(&str, &[&[&str]]); 9] = [
        ("harbour weekly 2026-12-09", &[&["Harbour weekly, 9 December"]]),
        ("Harbour weekly — 2026-12-09", &[&["Harbour weekly, 9 December"]]),
        ("2026-12-04", &[&["Harbour weekly, put off, 4 December"]]),
        ("2025-12-30", &[&["Harbour weekly, 30 December 2025"]]),
        ("moved", &[&["The Harbour weekly, moved, 8 December"]]),
        ("2026-12-07", &[&["Weekly of the harbour, 7 December", "Harbour weekly"]]),
        ("2026-12-06", &[&["The day of the storm", "Harbour weekly"]]),
        ("dig", &[&["Dig — 2026-12-05"]]),
        (
            "harbour weekly",
            &[
                &["Harbour weekly"],
                &["Harbour weekly, 30 December 2025"],
                &["Harbour weekly, 9 December"],
                &["Harbour weekly, put off, 4 December"],
                &["The Harbour weekly, moved, 8 December"],
                &["Weekly of the harbour, 7 December", "Harbour weekly"],
            ],
        ),
    ];
    for (words, rows) in all {
        for among in ["all", "notes"] {
            let found = app.post("/api/find", &json!({"words": words, "among": among}));
            assert_eq!(told(&found), rows, "{words:?} among {among}");
        }
    }
    let lately = sought(&mut app, "");
    assert!(told(&lately).contains(&vec!["Harbour weekly, 9 December"]), "{lately}");
}

#[test]
fn ac135i_of_a_locked_store_nothing_is_found_and_nothing_is_told() {
    let s = with_a_secret();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    is_found(&mut app, "secret", &[&["Secret project"]]);
    s.pinax(&["encrypt", "--lock"]).ok();
    for words in ["secret", ""] {
        let found = sought(&mut app, words);
        let said = "Nothing is found: the store cannot be read now.";
        assert_eq!(found, json!({"heading": null, "rows": [], "note": said, "none": false}), "{words:?}");
    }
    for around in ["/api/side", "/api/changes", "/api/day"] {
        let told = app.get(around).to_string();
        assert!(!told.contains("Secret") && !told.contains("projects/secret"), "{around}: {told}");
    }
}

#[test]
fn ac272e_what_the_log_or_raw_alone_say_is_not_found_in_the_app() {
    let s = store();
    s.write("log.md", "# Log\n\n- 2026-01-02 — The lighthouse\n");
    s.write("raw/2026-01-02-lighthouse.md", "The lighthouse\n");
    s.write("raw/inbox/2026-01-02-0900-e-00000001.md", "---\ncaptured: 2026-01-02 09:00\n---\nThe lighthouse\n");
    let web = s.serve(&[]);
    is_found(&mut web.asked_by(&s), "lighthouse", &[]);
}
