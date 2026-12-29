use pinax_spec::lists_shown::{CREATED, every_list, meets, project, resource, store};
use pinax_spec::workload::page;
use pinax_spec::{Asking, Sandbox, evidence_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

fn others() -> Sandbox {
    let s = store();
    s.person("pat");
    s.write("resources/vik.md", &resource("port of Vik", "active", "org", &[]));
    s.write("resources/kestrel.md", &resource("Kestrel Legal", "active", "org", &[("summary", "Contracts")]));
    s.write("resources/closed.md", &resource("Closed Org", "archived", "org", &[]));
    s.write("resources/tides.md", &resource("How the tides work", "active", "", &[("summary", "Twice a day")]));
    s.write("resources/books.md", &resource("books to lend", "active", "", &[]));
    s.write("resources/talk.md", &resource("A talk heard", "done", "event", &[]));
    s.write("resources/fair.md", &resource("The boat fair", "planned", "event", &[]));
    s.write("mocs/map.md", &page("Map of harbours", "moc", "active", CREATED, &[]));
    s.write(
        "resources/n-abc123.md",
        &evidence_page(Some("pat"), &["- 2026-12-02 — shipped it"]).replace("Evidence", "Praise kept"),
    );
    s.write("resources/mine.md", &evidence_page(None, &[]).replace("title: Evidence", "title: My own praise"));
    s.write(
        "resources/n-abc124.md",
        &review_page("2026-12-20", "planned", Some("pat"), CREATED, "").replace("Review", "Judgement"),
    );
    s.write(
        "projects/judged.md",
        &project("Judged as work", &[("tags", "[perf-review]"), ("subject", "[[pat]]"), ("attention", "focus")]),
    );
    s
}

fn listed(app: &mut Asking, list: &str) -> Value {
    let answer = app.get(&format!("/api/list?of={list}"));
    let words = |row: &Value| -> Vec<Value> {
        let held = [&row["title"], &row["blocked"], &row["line"], &row["at"]["said"]];
        held.into_iter().filter(|word| !word.is_null()).cloned().collect()
    };
    let groups = answer["list"]["groups"].as_array().unwrap_or_else(|| panic!("no list of {list}: {answer}"));
    groups
        .iter()
        .map(|group| {
            json!([group["name"], group["rows"].as_array().expect("its rows").iter().map(words).collect::<Vec<_>>()])
        })
        .collect()
}

fn counts(app: &mut Asking) -> Value {
    let side = app.get("/api/side");
    side["lists"].as_array().expect("the lists").iter().map(|entry| json!([entry["name"], entry["count"]])).collect()
}

#[test]
fn ac134c_ac135a_ac135b_the_server_words_groups_and_orders_the_lists_and_says_which_holds_a_page() {
    let s = every_list();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let focus = json!([
        "In focus",
        [["Route planner", "Next: decide the solver", "Due 20 December"], ["Stuck focus"], ["Wanted focus"]]
    ]);
    let projects = listed(app, "projects");
    assert_eq!(projects[0], focus);
    assert_eq!(projects[1][1][0], json!(["Customs pilot", "Next: get it signed", "5 days late"]));
    assert_eq!(projects[1][1][5], json!(["Old handbook", "Quiet for 38 days"]));
    let every = [
        ("Goals", 5),
        ("Projects", 14),
        ("Tasks", 0),
        ("Areas", 2),
        ("People", 8),
        ("Meetings", 6),
        ("Reviews", 0),
        ("Other pages", 2),
    ];
    assert_eq!(counts(app), json!(every));
    for (path, list) in [
        ("resources/bo.md", "people"),
        ("resources/n-aaaaaa.md", "meetings"),
        ("resources/n-cccccc/2026-12-09-n-cccccc.md", "meetings"),
        ("resources/tides.md", "other"),
        ("areas/house.md", "areas"),
        ("projects/done.md", "projects"),
        ("goals/delays.md", "goals"),
    ] {
        assert_eq!(app.page(path)["page"]["list"], list, "{path}");
    }
}

#[test]
fn ac135b_ac135c_how_often_is_said_in_words_and_a_review_kept_as_a_meeting_is_in_neither_list() {
    let s = store();
    for (at, cadence) in ["1d", "1m", "10d", "14d", "12w"].iter().enumerate() {
        let series = series_page(&format!("Meeting {at}"), &["pat"], "").replace("1w", cadence);
        s.write(&format!("resources/n-aaaaa{at}.md"), &series);
    }
    s.series("n-aaaaaa", "Harbour weekly", &["pat"]);
    meets(&s, "n-aaaaaa", "2026-12-16", "planned", &[]);
    s.write(
        "resources/n-aaaaaa/2026-12-10-n-aaaaaa.md",
        &meeting_with("n-aaaaaa", "2026-12-10", "planned", &["Judged"], &[]).replace("[event]", "[event, perf-review]"),
    );
    s.write(
        "resources/n-bbbbbb.md",
        &series_page("Praise kept", &["pat"], "").replace("[series]", "[series, evidence]"),
    );
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let meetings = json!([
        ["Coming", [["Harbour weekly", "Nothing to talk about yet", "16 December"]]],
        [
            "Regular meetings",
            [
                ["Harbour weekly", "Every week"],
                ["Meeting 0", "Every day"],
                ["Meeting 1", "Every month"],
                ["Meeting 2", "Every ten days"],
                ["Meeting 3", "Every 14 days"],
                ["Meeting 4", "Every 12 weeks"]
            ]
        ]
    ]);
    assert_eq!(listed(app, "meetings"), meetings);
    assert_eq!(listed(app, "people"), json!([["You meet regularly", [["pat", "Next 16 December"]]]]));
}

#[test]
fn ac135c_other_pages_are_the_open_ones_no_other_list_holds_and_never_a_review_or_evidence() {
    let s = others();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let other = json!([
        ["Organisations", [["Kestrel Legal", "Contracts"], ["port of Vik"]]],
        [
            "Reference",
            [["books to lend"], ["How the tides work", "Twice a day"], ["Map of harbours"], ["The boat fair"]]
        ]
    ]);
    assert_eq!(listed(app, "other"), other);
    let every = [
        ("Goals", 0),
        ("Projects", 0),
        ("Tasks", 0),
        ("Areas", 0),
        ("People", 1),
        ("Meetings", 0),
        ("Reviews", 2),
        ("Other pages", 6),
    ];
    assert_eq!(counts(app), json!(every));
    let lists = ["projects", "people", "meetings", "other"].map(|list| format!("/api/list?of={list}"));
    for at in lists.iter().map(String::as_str).chain(["/api/side", "/api/changes"]) {
        let heard = app.answer("GET", at, "");
        assert_eq!(heard.status, 200, "{at}");
        for told in ["Judge", "judged", "raise", "n-abc12", "mine.md"] {
            assert!(!heard.body.contains(told), "{told:?} is told by {at}: {}", heard.body);
        }
    }
    for (path, title, list) in [
        ("resources/talk.md", "A talk heard", "other"),
        ("resources/vik.md", "port of Vik", "other"),
        ("resources/mine.md", "My own praise", "reviews"),
        ("resources/n-abc123.md", "Praise kept", "reviews"),
        ("resources/n-abc124.md", "Review of pat", "reviews"),
        ("projects/judged.md", "Review of pat", "reviews"),
    ] {
        let shown = app.page(path);
        assert_eq!((&shown["page"]["title"], &shown["page"]["list"]), (&json!(title), &json!(list)), "{path}");
    }
}
