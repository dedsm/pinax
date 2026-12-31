use pinax_spec::page_read::{
    NOW, ONE_HELD, OPEN, SIX_HELD, WORK, WORKED, holding, named, near, of, parent, row, rows_of, said_of, store, told,
    under_it,
};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{fm, meeting_page};
use serde_json::{Value, json};

#[test]
fn ac121a_ac138g_ac138h_each_kind_s_fields_and_people_and_a_review_s_name_are_told_by_the_server() {
    let s = store();
    s.series("n-abc123", "Pat and me", &["pat-doe", "sam-roe"]);
    s.write("resources/n-abc123/plan.md", &meeting_page("n-abc123", "2026-12-01"));
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\"]\n");
    s.person("pat-doe");
    let due = [("due", "2026-12-20")];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &due));
    s.write("resources/tides.md", &page("The tides", "resource", "active", "2026-12-01", &due));
    s.write("resources/chart.md", &page("The chart", "resource", "archived", "2026-12-01", &due));
    s.write("projects/keel.md", &page("The keel", "project", "done", "2026-12-01", &due));
    s.write("projects/boat.md", &project("The boat", &[("crew", "[[pat-doe]]")]));
    let secret = |tag: &str| fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
    s.write("resources/n-abc124.md", &(secret("perf-review") + "\nOf [[route]].\n"));
    s.write("resources/kept.md", &(secret("evidence") + "\nOf [[route]].\n"));
    let fields = [("next", "Read [[n-abc124]]"), ("source", "[[kept]]"), ("summary", "After [[kept]]")];
    let route = project("Route planner", &fields) + "\nBy [[n-abc124]], [[kept#Part]] and [[pat-doe]].\n";
    s.write("projects/route.md", &route);
    s.write("projects/hub.md", &(project("The hub", &[]) + "\nIn [[kept]], of [[route]].\n"));
    s.write("projects/below.md", &(project("Below it", &[("parent", "[[kept]]")]) + "\nAfter it.\n"));
    s.write("log.md", "# Log\n\n- 2026-12-08 — [[route]] after [[n-abc124]]\n");
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &[]));
    let above_it = fm("Pat in private", "resource", "active", &["perf-review"], "parent: \"[[sail]]\"\n");
    s.write("resources/n-abc126.md", &above_it);
    s.write("projects/under.md", &project("Under it", &[("parent", "[[n-abc126]]")]));
    s.write("projects/own.md", &project("Own", &[("parent", "[[sail]]")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);

    let plan = app.page("resources/n-abc123/plan.md");
    let every = [
        ["kind", "resource"],
        ["status", "done"],
        ["owner", "me"],
        ["created", "2026-12-01"],
        ["updated", "2026-12-01"],
        ["parent", "n-abc123"],
        ["tags", "event"],
    ];
    assert_eq!(named(&plan["page"]["laid"]["plain"]["fields"]), every, "one kept with a meeting that is none");
    for (path, status, due) in [
        ("areas/sea.md", Some("Active"), Some("20 December")),
        ("resources/tides.md", Some("Active"), Some("20 December")),
        ("resources/chart.md", Some("Set aside"), None),
        ("projects/keel.md", None, None),
    ] {
        let details = named(&app.sheet(path)["details"]);
        assert!(!details.is_empty(), "{path}");
        let of = |name: &str| details.iter().find(|field| field[0] == name).map(|field| field[1].as_str());
        assert_eq!((of("Status"), of("Due")), (status, due), "{path}: {details:?}");
    }
    assert_eq!(near(&app.sheet("projects/boat.md")["people"]), [["pat-doe"]], "whom a field alone names");

    let route = app.sheet("projects/route.md");
    assert_eq!(said_of(&route["next"]["said"]), "Read n-abc124");
    assert_eq!(said_of(&route["summary"]["said"]), "After kept");
    let body = said_of(&route["body"]);
    assert_eq!(body.split(" Milestones").next(), Some("By n-abc124 , kept#Part and pat-doe ."), "{body}");
    assert_eq!(told(&route["history"]), ["8 December Route planner after n-abc124"]);
    assert_eq!(near(&route["mentions"]), [["The hub", "In kept, of Route planner."]]);
    assert!(named(&route["details"]).contains(&["Source".to_owned(), "kept".to_owned()]));
    let below = app.sheet("projects/below.md");
    assert_eq!(below["above"]["pages"], json!([{"path": "resources/kept.md", "title": "kept"}]));
    let sail = app.sheet("goals/sail.md");
    assert_eq!(
        under_it(&sail["work"], "rows"),
        [["Own"], ["Under it"]],
        "no review above it is named, nor the page it stands on"
    );
    for at in [
        "/api/page?path=projects/route.md",
        "/api/page?path=projects/below.md",
        "/api/page?path=goals/sail.md",
        "/api/list?of=projects",
        "/api/side",
        "/api/changes",
        "/api/day",
    ] {
        let answer = app.answer("GET", at, "");
        assert!(answer.status == 200 && !answer.body.contains("in private"), "{at}: {} {}", answer.status, answer.body);
    }
    assert!(app.get("/api/list?of=projects").to_string().contains("Under it"));
}

#[test]
fn ac138a_what_to_know_of_each_page_and_the_pages_above_it_are_told_by_the_server() {
    let s = clean_store(NOW);
    let done = [("due", "2026-12-04"), ("finished", "2026-12-03"), ("parent", "[[sail]]")];
    s.write("areas/sea.md", &of("The sea", "area", "active", &[]));
    s.write("goals/sail.md", &of("Sail far", "goal", "blocked", &[("parent", "[[sea]]"), ("due", "2027-01-29")]));
    let fleet = [("parent", "[[sail]]"), ("due", "2026-12-04"), ("attention", "focus")];
    s.write("projects/fleet.md", &of("The fleet", "initiative", "planned", &fleet));
    s.write("goals/ebb.md", &of("The ebb", "goal", "active", &[("due", "2026-12-08"), ("attention", "focus")]));
    s.write("projects/done.md", &of("The keel", "project", "done", &done));
    s.write("archive/aside.md", &of("The sloop", "project", "archived", &done));
    s.write("projects/idea.md", &of("The jib", "project", "idea", &[("due", "2026-12-09")]));
    s.write("resources/tides.md", &of("The tides", "resource", "active", &[]));
    s.write("mocs/ports.md", &of("The ports", "moc", "active", &[]));
    s.write("resources/yard.md", &of("The yard", "resource", "active", &[("tags", "[org]")]));
    s.write("resources/fair.md", &of("The fair", "resource", "active", &[("tags", "[event]")]));
    s.write("raw/notes.md", "In the text.\n");
    s.commit_on("2026-12-01", "the rest");
    let steps = s.read("projects/fleet.md").replace("\nstatus:", "\nnext: Buy paint\nstatus:");
    s.write("projects/fleet.md", &steps);
    s.commit_on("2026-12-05", "a next step alone");
    s.write("resources/tides.md", &(s.read("resources/tides.md") + "\nFrom the port.\n"));
    s.commit_on("2026-12-06", "the tides told");
    let boat = [("parent", "[[fleet]]"), ("due", "2026-12-20"), ("attention", "focus")];
    s.write("projects/boat.md", &of("The boat", "project", "active", &boat));
    let late = of("The mast", "project", "active", &[("due", "2026-12-04"), ("parent", "[[boat]]")]);
    s.write("projects/late.md", &late);
    s.commit_on("2026-12-08", "the boat");
    s.write("log.md", "# Log\n\n- 2026-12-08 — launched [[idea]]\n");
    s.commit_on("2026-12-08", "a line of the log");
    s.write("projects/late.md", &(late + "\nNot committed yet.\n"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sea = ("areas/sea.md", "The sea");
    let sail = ("goals/sail.md", "Sail far");
    let fleet = ("projects/fleet.md", "The fleet");
    let boat = ("projects/boat.md", "The boat");
    let old = WORKED;
    let (is_in, is_out) = (Some(true), Some(false));
    for (path, title, icon, over, facts, focus) in [
        (
            boat.0,
            boat.1,
            "Project",
            &[sea, sail, fleet][..],
            &["Active", "Due 20 December", "In focus", "Worked on yesterday"][..],
            is_in,
        ),
        (
            "projects/late.md",
            "The mast",
            "Project",
            &[sea, sail, fleet, boat],
            &["Active", "5 days late", "Worked on today"],
            is_out,
        ),
        (fleet.0, fleet.1, "Initiative", &[sea, sail], &["Not started", "5 days late", "In focus", old], is_in),
        ("goals/ebb.md", "The ebb", "Goal", &[], &["Active", "1 day late", "In focus", old], None),
        (sail.0, sail.1, "Goal", &[sea], &["Blocked", "Due 29 January 2027", old], None),
        ("projects/done.md", "The keel", "Project", &[sea, sail], &["Done", old], None),
        ("archive/aside.md", "The sloop", "Project", &[sea, sail], &["Set aside", old], None),
        (
            "projects/idea.md",
            "The jib",
            "Project",
            &[],
            &["Not started", "Due 9 December", "Worked on yesterday"],
            is_out,
        ),
        (sea.0, sea.1, "Area", &[], &["Changed today"], None),
        ("resources/tides.md", "The tides", "Reference", &[], &["Reference", "Changed 3 days ago"], None),
        ("mocs/ports.md", "The ports", "Map", &[], &["Changed 8 days ago"], None),
        ("resources/yard.md", "The yard", "Organisation", &[], &["Changed 8 days ago"], None),
        ("resources/fair.md", "The fair", "Event", &[], &["Changed 8 days ago"], None),
        ("raw/notes.md", "notes", "File", &[], &[], None),
    ] {
        assert_eq!(app.page(path)["page"]["title"], title, "{path}");
        let sheet = app.sheet(path);
        let over: Vec<_> = over.iter().map(|(path, title)| json!({"path": path, "title": title})).collect();
        assert_eq!(sheet["above"]["pages"], json!(over), "{path}");
        let told: Vec<String> = rows_of(&sheet["facts"]).iter().map(|fact| said_of(&fact["said"])).collect();
        assert_eq!(told, facts, "{path}");
        assert_eq!(sheet["named"], icon, "{path}");
        assert_eq!(sheet["change"]["open"]["focus"].as_bool(), focus, "whether {path} is offered the focus");
    }
}

#[test]
fn ac138f_which_work_is_under_a_page_and_what_its_rows_say_is_told_by_the_server() {
    let s = clean_store(NOW);
    let of = |title: &str, status: &str, fields: &[(&str, &str)]| {
        page(title, "project", status, "2026-10-01", &[&[("parent", "[[shore]]")], fields].concat())
    };
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-10-01", &[]));
    s.write("projects/b.md", &of("B quiet", "active", &[("next", "Ask again")]));
    s.commit_on("2026-10-01", "long ago");
    s.write("projects/a.md", &of("A calm one", "active", &[("next", "Go")]));
    s.write("projects/c.md", &of("C soon", "blocked", &[("next", "Wait"), ("due", "2026-12-20")]));
    s.write("projects/z.md", &of("Z late", "active", &[("next", "Hurry"), ("due", "2026-12-04")]));
    s.commit_on("2026-12-08", "lately");
    for (top, kind) in [("goals/sail.md", "goal"), ("areas/sea.md", "area")] {
        s.write(top, &page("The top", kind, "active", "2026-12-01", &[]));
        let top = if kind == "goal" { "sail" } else { "sea" };
        let (in_top, in_fleet, in_stuck) =
            (format!("[[{top}]]"), format!("[[fleet-{top}]]"), format!("[[stuck-{top}]]"));
        for (name, title, kind, status, over) in [
            ("whim", "A whim", "project", "idea", &in_top),
            ("plan", "Begun soon", "project", "planned", &in_top),
            ("fleet", "One day", "initiative", "planned", &in_top),
            ("stuck", "Stuck", "initiative", "blocked", &in_top),
            ("held", "Held by the planned", "project", "idea", &in_fleet),
            ("kept", "Held by the blocked", "project", "active", &in_stuck),
        ] {
            s.write(&format!("projects/{name}-{top}.md"), &page(title, kind, status, "2026-12-01", &[parent(over)]));
        }
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows = [
        vec!["Z late", "Next: Hurry", "5 days late"],
        vec!["C soon", "Blocked", "Next: Wait", "Due 20 December"],
        vec!["A calm one", "Next: Go"],
        vec!["B quiet", "Next: Ask again", "Quiet for 69 days"],
    ];
    assert_eq!(under_it(&app.sheet("areas/shore.md")["work"], "rows"), rows);
    for (path, list) in [("goals/sail.md", WORK), ("areas/sea.md", OPEN)] {
        let work = &app.sheet(path)["work"];
        assert_eq!(work["name"], list);
        assert_eq!(
            under_it(work, "rows"),
            [vec!["A whim"], vec!["Begun soon"], vec!["One day"], vec!["Stuck", "Blocked"]]
        );
        assert_eq!(under_it(work, "finished"), Vec::<Vec<String>>::new());
    }
}

#[test]
fn ac202a_the_work_under_a_page_is_counted_whole_as_the_list_of_areas_counts_it_and_says_how_many_it_does_not_list() {
    let s = holding();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (path, count, listed, held) in [
        ("goals/sail.md", 16, 10, json!(SIX_HELD)),
        ("areas/sea.md", 16, 10, json!(SIX_HELD)),
        ("goals/lone.md", 2, 1, json!(ONE_HELD)),
        ("areas/pond.md", 2, 1, json!(ONE_HELD)),
        ("goals/calm.md", 1, 1, Value::Null),
        ("areas/bay.md", 1, 1, Value::Null),
        ("areas/dry.md", 0, 0, Value::Null),
    ] {
        let work = &app.sheet(path)["work"];
        assert_eq!((&work["count"], &work["held"]), (&json!(count), &held), "{path}");
        assert_eq!(under_it(work, "rows").len(), listed, "{path}: the rows stay as they are");
    }
    let areas = app.get("/api/list?of=areas");
    let said: Vec<Vec<String>> =
        rows_of(&areas["list"]["groups"][0]["rows"]).iter().map(|of| row(&json!({"row": of}))).collect();
    assert_eq!(
        said,
        [["Calm water", "1 open"], ["Dry land", "0 open"], ["One held", "2 open"], ["The sea", "16 open"]]
    );
}

#[test]
fn ac180b_ac197b_details_have_their_names_in_words_and_leave_out_what_is_said_above_them_and_an_owner_that_is_me() {
    let s = clean_store(NOW);
    let begun = "created: 2026-11-01\nupdated: 2026-12-01\n";
    let of =
        |kind: &str, fields: &str| format!("---\ntitle: One\nkind: {kind}\nstatus: active\n{fields}---\n\nIts text.\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &str, &[[&str; 2]]); 7] = [
        ("project", "owner: me\n", &[["Created", "1 November"]]),
        ("project", "owner: me\nstarted: 2026-11-08\n", &[["Started", "8 November"]]),
        ("project", "owner: you\nstarted: 2026-11-08\n", &[["Owner", "you"], ["Started", "8 November"]]),
        ("area", "owner: me\n", &[["Status", "Active"], ["Created", "1 November"]]),
        ("project", "started:\n", &[["Created", "1 November"]]),
        (
            "project",
            "tags: [sea]\nverified: 2026-12-02\nstarted: 2026-11-08\n",
            &[["Last checked", "2 December"], ["Started", "8 November"], ["Tags", "sea"]],
        ),
        (
            "goal",
            "verified: 2026-12-01\nhorizon: year\n",
            &[["Created", "1 November"], ["Last checked", "1 December"], ["Time frame", "Year"]],
        ),
    ];
    for (kind, fields, details) in rows {
        s.write("projects/one.md", &of(kind, &format!("{begun}{fields}")));
        assert_eq!(named(&app.sheet("projects/one.md")["details"]), details, "{kind}: {fields}");
    }
    s.write("projects/one.md", &of("project", "owner: me\nupdated: 2026-12-01\n"));
    s.commit_on("2026-12-02", "one");
    let sheet = app.sheet("projects/one.md");
    assert_eq!(named(&sheet["details"]), Vec::<[String; 2]>::new());
    let facts: Vec<_> = rows_of(&sheet["facts"]).iter().map(|fact| said_of(&fact["said"])).collect();
    assert_eq!(facts, ["Active", "Worked on 7 days ago"], "what `updated` would say");
}

#[test]
fn ac180c_a_page_that_the_lists_of_work_show_is_not_among_those_that_mention_it() {
    let s = store();
    let says =
        |title: &str, fields: &[(&str, &str)], top: &str| project(title, fields) + &format!("\nPart of [[{top}]].\n");
    for (path, kind, top) in [("goals/sail.md", "goal", "sail"), ("areas/sea.md", "area", "sea")] {
        s.write(path, &page("The top", kind, "active", "2026-12-01", &[]));
        let link = format!("[[{top}]]");
        s.write(&format!("projects/{top}-a.md"), &says("Shown", &[("parent", &link)], top));
        s.write(&format!("projects/{top}-b.md"), &project("Shown and silent", &[("parent", &link)]));
        s.write(
            &format!("projects/{top}-c.md"),
            &says("Held by the shown", &[("parent", &format!("[[{top}-d]]"))], top),
        );
        s.write(
            &format!("projects/{top}-d.md"),
            &page("The fleet", "initiative", "active", "2026-12-01", &[("parent", &link)]),
        );
        let done = page("Finished", "project", "done", "2026-12-01", &[("parent", &link)]);
        s.write(&format!("projects/{top}-e.md"), &(done + &format!("\nPart of [[{top}]].\n")));
        s.write(&format!("projects/{top}-f.md"), &says("Elsewhere", &[], top));
        s.write(
            &format!("resources/{top}-g.md"),
            &page("A chart", "resource", "active", "2026-12-01", &[("parent", &link)]),
        );
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let part = "Part of The top.";
    let [chart, elsewhere, held] =
        [["A chart", "Sits under this page"], ["Elsewhere", part], ["Held by the shown", part]];
    for (path, mentions) in [
        ("areas/sea.md", &[chart, elsewhere, held][..]),
        ("goals/sail.md", &[chart, elsewhere, ["Finished", "Sits under this page"], held]),
    ] {
        let sheet = app.sheet(path);
        assert_eq!(under_it(&sheet["work"], "rows").len(), 3, "{path}");
        let mut told = near(&sheet["mentions"]);
        told.sort();
        assert_eq!(told, mentions, "{path}");
    }
}
