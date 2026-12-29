use pinax_spec::page_read::{
    MENTIONED, NOW, OPEN, PEOPLE, WORKED, count_of, fields, first_headings, heading, joined, named, near, of, path_of,
    row, rows_of, said_of, store, the_day, told, under_it,
};
use pinax_spec::reading::{at, bar, headings, in_order, never_says};
use pinax_spec::waiting::{items, script};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Sandbox, fm, meeting_page, meeting_with, series_page};
use serde_json::{Value, json};

const LINKED: &str = "Linked from";

const ABOVE: &str = "Above";

const LOG: &str = "Log";

const WORK: &str = "The work under it";

#[test]
fn ac121b_ac138g_beside_a_page_are_those_that_link_to_it_those_above_it_its_people_and_its_other_fields() {
    let s = store();
    let above = |parent| [("parent", parent)];
    s.write("areas/sea.md", &page("The sea", "area", "active", "2026-12-01", &[]));
    s.write("goals/sail.md", &page("Sail far", "goal", "active", "2026-12-01", &above("[[sea]]")));
    s.write("resources/walks.md", &series_page("Walks", &[], "parent: \"[[sail]]\"\n"));
    let boat = fm("The boat", "resource", "active", &["event"], "parent: \"[[walks]]\"\n");
    s.write("resources/p.md", &(boat + "\nItself: [[p]]\n"));
    let first = "\nFirst [[p]], and again [[p|it]].\n\n```\n[[p]] in code\n```\n\n- [ ] then [[resources/p#part]]\n";
    s.write("projects/z.md", &(project("Harbour", &above("[[p]]")) + first));
    let twice = "---\ntitle: Twice\nkind: project\nstatus: active\nlinks:\n  - \"[[q]]\"\n  - \"[[p]]\"\nparent: p\n---\n\
                 `é` one line, [[p]]\nanother\none line, [[p]]\n`é` one line, [[p]]\n";
    s.write("areas/twice.md", twice);
    s.write("projects/q.md", &(project("Elsewhere", &[]) + "\n[[z]] and `[[p]]`\n"));
    s.write("index.md", "[[p]]\n");
    s.write("raw/n.md", "[[p]]\n");
    let log = "# Log\n\n- 2026-12-05 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n- 2026-12-07 — not it\n";
    s.write("log.md", log);
    let older = "- 2025-03-01 — began [[p]]\n- 2025-02-01 — [[resources/p]]\n- 2026-12-08 — moved [[p]] past [[q]]\n";
    s.write("log-archive/2025.md", older);
    s.write("log-archive/2024.md", "- 2025-04-01 — [[p]] again\n");

    let held = [
        ("tags", "[sea, boats]"),
        ("mood", "sunny"),
        ("crew", "[[pat-doe]] and me"),
        ("port", "North"),
        ("flag", "Red"),
        ("progress", ""),
        ("summary", "The way there"),
        ("quiet_days", "9"),
        ("due", "2026-12-20"),
        ("next", "Call the harbour"),
        ("attention", "tracking"),
        ("parent", "[[sail]]"),
    ];
    s.write("pinax.toml", "[schema]\nextra_fields = [\"crew\", \"port\", \"flag\"]\n");
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], "summary: Harbour master\n"));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], ""));
    let body = "\nWith [[sam-roe]], [[pat-doe|Pat]] and [[pier]]; itself: [[ship]].\n";
    s.write("projects/ship.md", &(project("The ship", &held) + body));
    let friends: String = (1..=8).map(|n| format!("[[friend-{n}]] ")).collect();
    let wrapped = "\nFirst a word. It needs\n[[ship]] by **spring**, e.g. before [[n-abc124]]. Then more.\n\nAnd [[ship]] again.\n";
    s.write("projects/pier.md", &(project("Pier", &[]) + wrapped + "\nWith " + &friends + "\n"));
    s.write("projects/below.md", &(project("Below", &[("parent", "[[ship]]")]) + "\nAnd [[ship]] in words.\n"));
    s.write("projects/drawn.md", &project("Drawn from it", &[("source", "[[ship]]")]));
    let listed = "\n```\n[[ship]] in code\n```\n\n- [ ] ask [[ship|her]] for the *key*. Soon.\n";
    s.write("projects/listed.md", &(project("Listed", &[]) + listed));
    for (id, tag) in [("n-abc124", "perf-review"), ("n-abc125", "evidence")] {
        let secret = fm("Pat in private", "resource", "active", &[tag], "subject: \"[[pat-doe]]\"\n");
        s.write(&format!("resources/{id}.md"), &(secret + "\nSaid of [[ship]] and of [[pier]].\n"));
    }
    for n in 1..=8 {
        let line = "\nSee [[pier]] and [[pat-doe]].\n";
        s.write(&format!("projects/m{n}.md"), &(project(&format!("Mention {n}"), &[]) + line));
        s.person(&format!("friend-{n}"));
    }
    s.write("projects/alone.md", "---\ntitle: Alone\nkind: project\n---\n\nIts text.\n");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a page of a meeting: its fields, and the pages that link to it, those above it and its log",
        |client| {
            at(client, &web, "resources/p.md", "Itself");
            let every = [
                ["kind", "resource"],
                ["status", "active"],
                ["owner", "me"],
                ["created", "2026-12-01"],
                ["updated", "2026-12-01"],
                ["started", "2026-12-01"],
                ["parent", "walks"],
                ["tags", "event"],
            ];
            client.has(fields(), json!(every));
            let doc = s.pinax(&["links", "--to", "p", "--json"]).ok().json();
            let titles: Vec<&str> =
                rows_of(&doc["from"]).iter().map(|from| from["title"].as_str().expect("a title")).collect();
            let linked =
                client.waits_for(items(LINKED), &format!("the pages the command names, {titles:?}"), |linked| {
                    linked.iter().filter_map(|from| from.first()).eq(&titles) && linked.len() == titles.len()
                });
            assert_eq!(
                linked,
                [
                    vec!["Twice", "links", "parent", "`é` one line, [[p]]", "one line, [[p]]", "`é` one line, [[p]]"],
                    vec!["Harbour", "parent", "First [[p]], and again [[p|it]].", "- [ ] then [[resources/p#part]]"],
                ]
            );
            client.has(items(ABOVE), [["Walks"], ["Sail far"], ["The sea"]]);
            let log = s.pinax(&["log", "--for", "p"]).ok().stdout;
            let unlinked = |line: &str| line.trim_start_matches("- ").replace("[[", "").replace("]]", "");
            let logged: Vec<String> = log.lines().map(unlinked).collect();
            let shown = client
                .waits_for(joined(LOG), &format!("the lines of the command, {logged:?}"), |shown| *shown == logged);
            let lines = [
                "2026-12-08 — moved p past q",
                "2026-12-05 — resources/p",
                "2025-04-01 — p again",
                "2025-03-01 — began p",
            ];
            assert_eq!(shown, lines);
        },
    );
    step(client, "each of them is gone to", |client| {
        client.follow("Harbour");
        client.shows("and again");
        client.has(path_of(), "/projects/z.md");
        client.back();
        client.shows("Itself");
        client.follow("The sea");
        client.shows(OPEN);
        client.has(path_of(), "/areas/sea.md");
    });
    step(
        client,
        "beside a sheet: six of its other fields then the rest, its people, and the pages that mention it",
        |client| {
            at(client, &web, "projects/ship.md", WORKED);
            let held = [
                ["Attention", "Tracking"],
                ["Last checked", "1 December"],
                ["Started", "1 December"],
                ["Quiet days", "9"],
                ["Tags", "sea, boats"],
                ["Crew", "Pat Doe and me"],
                ["Port", "North"],
                ["Flag", "Red"],
            ];
            client.has(fields(), json!(held[..6]));
            client.click("Show 2 more");
            client.gone("Show 2 more");
            client.has(fields(), json!(held));
            client.has(items(PEOPLE), [vec!["Pat Doe", "Harbour master"], vec!["Sam Roe"]]);
            let mentions = [
                vec!["Below", "Sits under this page"],
                vec!["Drawn from it"],
                vec!["Listed", "ask her for the key."],
                vec!["Pier", "It needs The ship by spring, e.g. before n-abc124."],
            ];
            client.has(items(MENTIONED), mentions);
            never_says(client, "Sits under this page", &["private"]);
            let heard = client.traffic();
            assert!(
                heard.iter().any(|answer| answer.body.contains("Sits under")),
                "no answer holds what is beside the page"
            );
            assert!(!heard.iter().any(|answer| answer.body.contains("in private")), "a title was sent");
        },
    );
    step(client, "a person beside it is gone to", |client| {
        client.follow("Sam Roe");
        client.shows("With Sam Roe, Pat");
        client.has(path_of(), "/resources/sam-roe.md");
    });
    step(client, "six people and six mentions, then the rest", |client| {
        at(client, &web, "projects/pier.md", WORKED);
        for (list, more) in [(PEOPLE, "Show 2 more"), (MENTIONED, "Show 3 more")] {
            client.has(count_of(list), 6);
            client.click(more);
            client.gone(more);
        }
        client.has(count_of(PEOPLE), 8);
        client.has(count_of(MENTIONED), 9);
    });
    step(client, "a block with nothing is not there", |client| {
        at(client, &web, "projects/alone.md", "Its text.");
        client.has(headings(), Vec::<String>::new());
    });
}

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
    assert_eq!(said_of(&route["body"]), "By n-abc124 , kept#Part and pat-doe .");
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

fn parent(of: &str) -> (&str, &str) {
    ("parent", of)
}

#[test]
fn ac138f_the_work_under_a_goal_and_an_area_is_drawn_eight_rows_then_the_rest_then_the_finished() {
    let s = store();
    let under_sail = |fields: &[(&'static str, &'static str)]| [&[("parent", "[[sail]]")], fields].concat();
    let sail = page("Sail far", "goal", "active", "2026-12-01", &[("summary", "Out")]);
    s.write(
        "goals/sail.md",
        &(sail + "\n## Why\n\nSo.\n\n## Milestones\n\n- [ ] 2026-12-20 — off\n\n## Then\n\nMore.\n"),
    );
    let own = under_sail(&[("next", "Paint her"), ("due", "2026-12-20")]);
    s.write("projects/fleet.md", &page("The fleet", "initiative", "active", "2026-12-01", &own));
    s.write("projects/boat.md", &project("A boat of the fleet", &[parent("[[fleet]]")]));
    s.write("projects/oars.md", &project("The oars of that boat", &[parent("[[boat]]")]));
    s.write("projects/part.md", &page("A part done", "initiative", "done", "2026-12-01", &[parent("[[fleet]]")]));
    s.write("projects/rope.md", &project("Rope", &[parent("[[part]]")]));
    s.write("projects/late.md", &project("The mast", &under_sail(&[("next", "Buy tar"), ("due", "2026-12-04")])));
    s.write("projects/twin.md", &project("a second mast", &[parent("[[late]]")]));
    let blocked = under_sail(&[("next", "Ask the port"), ("due", "2026-12-20")]);
    s.write("projects/feed.md", &page("Berths", "project", "blocked", "2026-12-01", &blocked));
    let goal = page("Sail near", "goal", "active", "2026-12-01", &under_sail(&[]));
    s.write("goals/near.md", &(goal + "\n## Milestones\n\n- [x] 2026-12-01 — one\n- [ ] 2026-12-30 — two\n"));
    s.write("projects/old.md", &page("The old one", "initiative", "done", "2026-12-01", &under_sail(&[])));
    s.write("projects/through.md", &project("Zinc", &[parent("[[old]]"), ("next", "Weigh it")]));
    s.write("projects/else.md", &project("Not hers", &[]));
    s.write("areas/coast.md", &page("The coast", "area", "active", "2026-12-01", &under_sail(&[])));

    s.write(
        "goals/bare.md",
        &(page("No steps", "goal", "active", "2026-12-01", &[]) + "\nIts text.\n\n## Why\n\nSo.\n"),
    );
    s.write("projects/bared.md", &project("Below", &[parent("[[bare]]"), ("next", "Go")]));
    for n in 1..=9 {
        s.write(&format!("projects/m{n}.md"), &project(&format!("More {n}"), &[parent("[[bare]]")]));
    }

    let line = "\n## The line\n\nHeld.\n";
    s.write("areas/sea.md", &(page("The sea", "area", "active", "2026-12-01", &[("summary", "Water")]) + line));
    s.write("areas/still.md", &(page("Still", "area", "active", "2026-12-01", &[]) + line));
    s.write("goals/tide.md", &page("Turn the tide", "goal", "active", "2026-12-01", &[parent("[[sea]]")]));
    s.write("projects/held.md", &project("Held by the goal", &[parent("[[tide]]")]));
    for n in 10..=19 {
        s.write(&format!("projects/p{n}.md"), &project(&format!("Errand {n}"), &[parent("[[sea]]"), ("next", "Go")]));
    }
    for (slug, status, over) in [("a", "done", "[[sea]]"), ("b", "archived", "[[sea]]"), ("c", "done", "[[tide]]")] {
        let title = format!("Past {slug}");
        s.write(&format!("projects/{slug}.md"), &page(&title, "project", status, "2026-11-01", &[parent(over)]));
    }
    s.write("resources/chart.md", &page("A chart", "resource", "archived", "2026-11-01", &[parent("[[sea]]")]));
    s.write("areas/shore.md", &page("The shore", "area", "active", "2026-10-01", &[]));
    for (slug, title, status, finished) in [
        ("past", "A past one", "done", Some("2026-10-02")),
        ("later", "B past one", "done", Some("2026-10-05")),
        ("aside", "C past one", "archived", Some("2026-10-04")),
        ("undated", "D past one", "done", None),
    ] {
        let finished = finished.map(|on| ("finished", on));
        let fields: Vec<_> = [parent("[[shore]]")].into_iter().chain(finished).collect();
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, "2026-10-01", &fields));
    }
    let web = s.serve(&[]);
    let client = &mut s.client();
    let titles = || items(OPEN).map(|rows| rows.iter().map(|row| row[0].clone()).collect::<Vec<_>>());
    let errands = |to: usize| (10..=to).map(|n| format!("Errand {n}")).collect::<Vec<_>>();

    step(client, "the day", |client| the_day(client, &web));
    step(
        client,
        "a goal has the open work under it that no other open goal or initiative holds, after its milestones",
        |client| {
            at(client, &web, "goals/sail.md", WORKED);
            let rows = [
                vec!["The mast", "Next: Buy tar", "5 days late"],
                vec!["Berths", "Blocked", "Next: Ask the port", "Due 20 December"],
                vec!["The fleet", "Next: Paint her", "Due 20 December"],
                vec!["a second mast", "Under The mast"],
                vec!["Sail near", "1 of 2 milestones reached. Next: two"],
                vec!["Zinc", "Next: Weigh it"],
            ];
            client.has(items(WORK), rows);
            client.has(first_headings(4), ["Why", "Milestones", WORK, "Then"]);
            client.has(bar(), ["Why", "Milestones", WORK, "Then"]);
            never_says(client, "Weigh it", &["finished"]);
        },
    );
    step(client, "a row opens its page, and a project has no such list", |client| {
        client
            .does("[...document.querySelectorAll('main a')].find((at) => at.pathname === '/projects/late.md').click()");
        client.shows("Buy tar");
        client.has(path_of(), "/projects/late.md");
        client.has(heading(), json!(["The mast"]));
        client.has(items(WORK), Vec::<Vec<String>>::new());
    });
    step(client, "with no milestones the work stands before the sections, eight rows then the rest", |client| {
        at(client, &web, "goals/bare.md", WORKED);
        client.has(first_headings(2), [WORK, "Why"]);
        in_order(client, &["Its text.", WORK, "Below", "Why"]);
        client.click("Show 2 more");
        client.shows("More 9");
        client.has(count_of(WORK), 10);
    });
    step(client, "an area has its open work first, eight rows then the rest", |client| {
        at(client, &web, "areas/sea.md", "Changed 8 days ago");
        client.has(first_headings(2), [OPEN, "The line"]);
        client.has(bar(), [OPEN, "The line"]);
        in_order(client, &["Water", OPEN, "Errand 10", "Show 3 more", "Show 3 finished", "The line", "Held."]);
        client.has(titles(), errands(17));
        client.click("Show 3 more");
        client.shows("Turn the tide");
        client.has(titles(), [errands(19), vec!["Turn the tide".to_owned()]].concat());
    });
    step(client, "then the finished", |client| {
        client.click("Show 3 finished");
        client.gone("Show 3 finished");
        client.has(
            titles().map(|titles| titles.into_iter().skip(11).collect::<Vec<_>>()),
            ["Past a", "Past b", "Past c"],
        );
    });
    step(client, "to a goal in it", |client| {
        client.follow("Turn the tide");
        client.shows(WORK);
    });
    step(client, "finished work shows alone, and says when it was done", |client| {
        at(client, &web, "areas/shore.md", OPEN);
        client.click("Show 4 finished");
        client.gone("Show 4 finished");
        let finished = [
            ["B past one", "Done 5 October"],
            ["C past one", "Set aside"],
            ["A past one", "Done 2 October"],
            ["D past one", "Done"],
        ];
        client.has(items(OPEN), finished);
    });
    step(client, "an area with none has no such list", |client| {
        at(client, &web, "areas/still.md", "Changed 8 days ago");
        never_says(client, "Changed 8 days ago", &[OPEN, "finished"]);
    });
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

const ONE_HELD: &str = "1 more is under the work above.";

const SIX_HELD: &str = "6 more are under the work above.";

fn holding() -> Sandbox {
    let s = store();
    for (top, path, kind) in [("sail", "goals/sail.md", "goal"), ("sea", "areas/sea.md", "area")] {
        s.write(path, &page(&format!("The {top}"), kind, "active", "2026-12-01", &[]));
        let [over, fleet, old, squad, wreck] =
            ["", "-fleet", "-old", "-squad", "-wreck"].map(|under| format!("[[{top}{under}]]"));
        for (slug, title, kind, status, over) in [
            ("fleet", "The fleet", "initiative", "planned", &over),
            ("boat", "A boat", "project", "active", &fleet),
            ("crew", "A crew", "project", "blocked", &fleet),
            ("whim", "A whim", "project", "idea", &fleet),
            ("squad", "A squadron", "initiative", "active", &fleet),
            ("dory", "A dory", "project", "active", &squad),
            ("wreck", "A wreck", "project", "done", &fleet),
            ("keel", "A keel", "project", "active", &wreck),
            ("old", "The old fleet", "initiative", "done", &over),
            ("raft", "A raft", "project", "active", &old),
        ] {
            s.write(&format!("projects/{top}-{slug}.md"), &page(title, kind, status, "2026-12-01", &[parent(over)]));
        }
        for n in 10..=17 {
            s.write(&format!("projects/{top}-{n}.md"), &project(&format!("Errand {n}"), &[parent(&over)]));
        }
    }
    for (path, kind) in [("goals/calm.md", "goal"), ("areas/bay.md", "area")] {
        s.write(path, &page("Calm water", kind, "active", "2026-12-01", &[]));
        let top = if kind == "goal" { "[[calm]]" } else { "[[bay]]" };
        s.write(&format!("projects/{kind}-flat.md"), &project("Flat", &[parent(top)]));
    }
    for (path, kind) in [("goals/lone.md", "goal"), ("areas/pond.md", "area")] {
        s.write(path, &page("One held", kind, "active", "2026-12-01", &[]));
        let (top, held_by) = if kind == "goal" { ("[[lone]]", "[[near-goal]]") } else { ("[[pond]]", "[[near-area]]") };
        s.write(&format!("goals/near-{kind}.md"), &page("Near", "goal", "active", "2026-12-01", &[parent(top)]));
        s.write(&format!("projects/{kind}-held.md"), &project("Held", &[parent(held_by)]));
    }
    s.write("areas/dry.md", &page("Dry land", "area", "active", "2026-12-01", &[]));
    s.write("projects/dug.md", &page("A well", "project", "done", "2026-12-01", &[parent("[[dry]]")]));
    s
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
fn ac202a_the_count_stands_beside_the_name_and_the_work_not_listed_is_told_between_the_open_rows_and_the_finished() {
    let s = holding();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "an area's count is the one its list gave", |client| {
        at(client, &web, "lists/areas", "16 open");
        client.until(
            "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility() && at.pathname === '/areas/sea.md').map((at) => at.click()).length === 1",
        );
        client.shows(OPEN);
        in_order(client, &[OPEN, "16", "A raft", "Errand 16", "Show 2 more", SIX_HELD, "Show 2 finished"]);
    });
    step(client, "it stays between the open rows and the finished when these show", |client| {
        client.click("Show 2 finished");
        client.shows("A wreck");
        in_order(client, &[OPEN, "16", "Errand 16", "Show 2 more", SIX_HELD, "A wreck", "The old fleet"]);
        client.click("Show 2 more");
        client.shows("Errand 17");
        in_order(client, &[OPEN, "16", "Errand 17", "The fleet", SIX_HELD, "A wreck", "The old fleet"]);
    });
    step(client, "work written since is counted with no reload", |client| {
        s.write("projects/sea-dinghy.md", &project("A dinghy", &[parent("[[sea-fleet]]")]));
        client.shows("7 more are under the work above.");
        in_order(client, &[OPEN, "17"]);
    });
    step(client, "a goal says it after its rows", |client| {
        at(client, &web, "goals/lone.md", WORK);
        in_order(client, &[WORK, "2", "Near", ONE_HELD]);
    });
    step(client, "and nothing when every one is listed", |client| {
        at(client, &web, "goals/calm.md", WORK);
        in_order(client, &[WORK, "1", "Flat"]);
        never_says(client, "Flat", &["under the work above"]);
    });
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

const BAND_AND_SHEET: &str = "((says) => {
    const all = [...document.querySelectorAll('main *')].filter((at) => at.checkVisibility());
    let at = all.findLast((at) => at.textContent.trim() === says);
    const grounds = [];
    for (; grounds.length < 2; at = at.parentElement)
        if (getComputedStyle(at).backgroundColor !== 'rgba(0, 0, 0, 0)') grounds.push(at.getBoundingClientRect());
    const [band, sheet] = grounds;
    return [band.top - sheet.top, sheet.bottom - band.bottom].map(Math.round);
})";

#[test]
fn ac180d_a_sheet_with_nothing_but_its_band_ends_where_the_band_does() {
    let s = store();
    s.write("projects/bare.md", &project("Bare", &[]));
    s.write("projects/empty.md", &(project("Empty", &[("next", "Call the bank")]) + "\n## Why this exists\n"));
    s.write("resources/weekly.md", &series_page("Harbour weekly", &[], ""));
    s.write("resources/weekly/2026-12-20-weekly.md", &meeting_with("weekly", "2026-12-20", "planned", &[], &[]));
    s.write("projects/full.md", &(project("Full", &[("next", "Call the port")]) + "\nIts text.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| the_day(client, &web));
    step(client, "nothing but that it has no next step", |client| {
        at(client, &web, "projects/bare.md", "No next step is set");
        client
            .has(script(&format!("{BAND_AND_SHEET}('No next step is set')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but its next step, over a section with nothing in it", |client| {
        at(client, &web, "projects/empty.md", "Call the bank");
        client.has(script(&format!("{BAND_AND_SHEET}('Call the bank')")).called("its border alone"), json!([1, 1]));
    });
    step(client, "nothing but the next one of a regular meeting", |client| {
        at(client, &web, "resources/weekly.md", "Next meeting, in 11 days");
        client.has(
            script(&format!("{BAND_AND_SHEET}('Next meeting, in 11 days')")).called("its border alone"),
            json!([1, 1]),
        );
    });
    step(client, "with a text the sheet goes on under the band", |client| {
        at(client, &web, "projects/full.md", "Its text.");
        client.waits_for(
            &format!("{BAND_AND_SHEET}('Call the port')"),
            "the sheet's border above, and its text below",
            |lies| lies[0] == 1 && lies[1].as_i64() > Some(48),
        );
    });
}
