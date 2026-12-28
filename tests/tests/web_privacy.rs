use pinax_spec::broken;
use pinax_spec::changing::{FOCUSED, done, state, tab_to};
use pinax_spec::reading::{SHAPES, at, headings, never_says, opened, reads_well, shuts_the_menu};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::waiting::{field, focus_where, script, text_of, the_page, the_session};
use pinax_spec::walking::{step, step_that_complains, step_to_nothing};
use pinax_spec::workload::{page, project};
use pinax_spec::{
    Asking, Client, Sandbox, Serving, dated, evidence_page, fm, path_of_meeting, review_page, series_page,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const THE_DAY: &str = "Wednesday 9 December";

const NOOR: &str = "resources/noor-haddad.md";

const INES: &str = "resources/ines-carvalho.md";

const ONE: &str = "n-abc123";

const GROUP: &str = "n-abc124";

const SERIES: &str = "resources/n-abc123.md";

const WEEKLY: &str = "resources/n-abc124.md";

const REVIEW: &str = "resources/n-abc125.md";

const EVIDENCE: &str = "resources/n-abc126.md";

const AGENDA: &str = "resources/agenda.md";

const TRAINING: &str = "projects/crane-training.md";

const ROUTE: &str = "projects/route.md";

const DRAFT: &str = "projects/draft.md";

const TIDES: &str = "resources/tides.md";

const SAIL: &str = "goals/sail.md";

const SEA: &str = "areas/example-area.md";

const WINCH: &str = "projects/winch-course.md";

const LETTER: &str = "raw/letters/harbour-letter.md";

const LAST: &str = "2026-12-02";

const TODAY: &str = "2026-12-09";

const AHEAD: &str = "2026-12-16";

const PRIVACY: &str = "Privacy";

const PRIVACY_ON: &str = "Privacy, on";

const HIDE: &str = "Hide what is private";

const SHOW_ALL: &str = "Show everything";

const ONLY_THIS: &str = "Show only this page";

const THIS_PAGE: &str = "Show this page";

const NOTHING_HERE: &str = "There is no page here";

const MAY_BE_GONE: &str = "It may have been renamed or removed.";

const CANNOT: &str = "This cannot be changed now.";

const HIDES: &str = "Control+Shift+H";

const SHOW: &str = "Show";

const CAPTURED: &str = "What is it?";

const TOPICS: &str = "To talk about";

const BETWEEN: &str = "Between you";

const NOTES: &str = "Notes";

const DECIDED: &str = "What you decided";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\n\
    [limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[limits.tracking]\nmax = 3\n";

const NOTES_BOX: &str = "[...document.querySelectorAll('main textarea')].find((at) => at.checkVisibility())";

const PRIVATE: [&str; 26] = [
    "Noor",
    "Ines",
    "noor-haddad",
    "ines-carvalho",
    "n-abc12",
    "Harbour weekly",
    "raft of worries",
    "salt in the tea",
    "quiet words",
    "Go by sea",
    "far pier",
    "too slow",
    "steered well",
    "Agenda kept apart",
    "agenda.md",
    "Crane training",
    "crane-training",
    "Winch course",
    "winch-course",
    "Otto",
    "Mast weekly",
    "said it plainly",
    "sealed letter",
    "harbour-letter",
    "Buy a rope",
    "Tell nobody",
];

fn person(name: &str, body: &str) -> String {
    fm(name, "resource", "active", &["person"], "") + body
}

fn meeting(sid: &str, titled: &str, date: &str, status: &str, body: &str) -> String {
    let parent = format!("parent: \"[[{sid}]]\"\n");
    dated(&format!("{titled} — {date}"), status, date, &["event"], &parent) + body
}

fn of_ines(date: &str, status: &str, topics: &[&str], notes: &str, decisions: &[&str]) -> String {
    let lines = |of: &[&str], mark: &str| of.iter().map(|line| format!("- {mark}{line}\n")).collect::<String>();
    let (topics, decisions) = (lines(topics, "[ ] "), lines(decisions, ""));
    let body = format!("\n## Topics\n{topics}\n## Notes\n\n{notes}\n\n## Decisions\n{decisions}");
    meeting(ONE, "1:1 with Ines Carvalho", date, status, &body)
}

const OF_TODAY: [&str; 4] =
    ["The rota", "What Noor said about [[n-abc124]]", "Read [[route]] with Ines", "↩ 2026-12-02#f11ae7 — The talk"];

fn write_the_store(s: &Sandbox) {
    let route = project(
        "Route planner",
        &[
            ("next", "ask Noor to read the draft"),
            ("due", "2026-12-08"),
            ("attention", "focus"),
            ("parent", "[[sail]]"),
        ],
    );
    let sail = page(
        "Sail with Noor",
        "goal",
        "active",
        "2026-12-01",
        &[("parent", "[[example-area]]"), ("horizon", "quarter")],
    ) + "\n## Milestones\n\n- [ ] 2026-12-20 — Show Noor the map\n";
    let draft = project("The draft for Noor", &[("next", "print it"), ("due", "2026-12-11")]);
    let training =
        project("Crane training", &[("parent", "[[noor-haddad]]"), ("due", "2026-12-10"), ("next", "climb")]);
    let pages = [
        (
            NOOR,
            person("Noor Haddad", "\nA raft of worries.\n").replace("owner: me\n", "owner: me\nparent: example-area\n"),
        ),
        ("resources/otto-berg.md", person("Otto Berg", "").replace("status: active", "status: archived")),
        (
            "resources/n-abc127.md",
            series_page("Mast weekly", &["otto-berg"], "").replace("status: active", "status: done"),
        ),
        (
            "resources/n-abc128.md",
            review_page("2026-06-01", "done", Some("otto-berg"), "2026-05-01", "\nOtto said it plainly.\n"),
        ),
        (WINCH, project("Winch course", &[("parent", "[[crane-training]]"), ("due", "2026-12-09"), ("next", "climb")])),
        (INES, person("Ines Carvalho", "\nTakes salt in the tea.\n")),
        (SERIES, series_page("1:1 with Ines Carvalho", &["ines-carvalho"], "")),
        (WEEKLY, series_page("Harbour weekly", &["noor-haddad"], "")),
        (
            REVIEW,
            review_page(
                "2026-12-10",
                "planned",
                Some("noor-haddad"),
                "2026-12-01",
                "\n## Draft\n\nToo often too slow.\n",
            ),
        ),
        (EVIDENCE, evidence_page(Some("noor-haddad"), &["- 2026-12-02 — steered well"])),
        (AGENDA, fm("Agenda kept apart", "resource", "active", &[], "parent: \"[[n-abc123]]\"\n")),
        (TRAINING, training),
        (
            ROUTE,
            route
                + "\n## State\n\nNoor will read it, says [[noor-haddad]]. It is about [[sail]].\n\n## Decisions\n\n- By sea\n",
        ),
        (SAIL, sail),
        (DRAFT, draft),
        (TIDES, fm("Tide tables", "resource", "active", &[], "") + "\nHigh at noon.\n"),
        (SEA, fm("The sea", "area", "active", &[], "")),
        (LETTER, "# A letter\n\nA sealed letter.\n".to_owned()),
    ];
    for (path, text) in &pages {
        s.write(path, text);
    }
    let last = of_ines(LAST, "done", &["The talk"], "", &["Go by sea"]);
    let today = of_ines(
        TODAY,
        "planned",
        &OF_TODAY,
        "Ines is tired of quiet words. Noor is worse.",
        &["Ines steers", "Noor rests"],
    );
    for (date, text) in [(LAST, last), (TODAY, today), (AHEAD, of_ines(AHEAD, "planned", &["The far pier"], "", &[]))] {
        s.write(&path_of_meeting(ONE, date), &text);
    }
    let theirs = "\n## Topics\n- [ ] The buoys\n\n## Notes\n\nAll is calm.\n\n## Decisions\n";
    s.write(&path_of_meeting(GROUP, TODAY), &meeting(GROUP, "Harbour weekly", TODAY, "planned", theirs));
    s.write("pinax.toml", TAGS);
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-12-08 — [[route]]: Tell nobody\n");
}

fn store_of(s: Sandbox) -> Sandbox {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    write_the_store(&s);
    s.pinax(&["capture", "Buy a rope"]).ok();
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    s
}

fn store() -> Sandbox {
    store_of(Sandbox::new().at(NOW))
}

fn owes(s: &Sandbox, words: &str) -> String {
    s.keeps_task(words, &["they-wait", "ines-carvalho"], "2026-12-08")
}

#[track_caller]
fn hides(app: &mut Asking, is_hidden: bool) {
    let answer = app.post("/api/privacy", &json!({ "hidden": is_hidden }));
    assert_eq!(answer["hidden"], is_hidden, "{answer}");
}

fn files(s: &Sandbox) -> Vec<String> {
    s.tree().into_keys().collect()
}

fn every_answer(app: &mut Asking, paths: &[String], tasks: &[String]) -> Vec<(String, String)> {
    let lists = ["goals", "projects", "tasks", "areas", "people", "meetings", "reviews", "other", "changed", "inbox"];
    let screens = ["/api/day", "/api/side", "/api/changes", "/api/changes?since=0"].map(str::to_owned).into_iter();
    let gets = screens
        .chain(lists.map(|list| format!("/api/list?of={list}")))
        .chain(paths.iter().map(|path| format!("/api/page?path={path}")))
        .chain(paths.iter().map(|path| format!("/api/privacy?page={path}")))
        .chain(tasks.iter().map(|task| format!("/api/task?id={task}")))
        .chain([format!("/api/evidence?of={NOOR}")]);
    let mut said: Vec<(String, String)> = gets.map(|at| (at.clone(), app.answer("GET", &at, "").body)).collect();
    for among in ["all", "notes", "projects", "work"] {
        for words in ["", "noor", "a", "n-abc", "harbour"] {
            let body = json!({"words": words, "among": among}).to_string();
            said.push((format!("find {body}"), app.answer("POST", "/api/find", &body).body));
        }
    }
    let named = json!({ "pages": paths }).to_string();
    said.push(("titles".to_owned(), app.answer("POST", "/api/titles", &named).body));
    said
}

fn told_in<'a>(answers: &'a [(String, String)], word: &str) -> Vec<&'a str> {
    answers.iter().filter(|(_, body)| body.contains(word)).map(|(at, _)| at.as_str()).collect()
}

#[track_caller]
fn holds_nothing_private(answers: &[(String, String)]) {
    for word in PRIVATE {
        assert_eq!(told_in(answers, word), Vec::<&str>::new(), "{word:?} is told");
    }
}

#[test]
fn ac190b_while_it_is_on_no_answer_holds_a_word_of_what_is_private() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let task = owes(&s, "Send Ines the chart");
    s.write(ROUTE, &(s.read(ROUTE) + "\n## Noor's view\n\nNoor sees far.\n"));
    s.write(NOOR, &(s.read(NOOR) + "\nMore of it.\n"));
    s.write(TIDES, &s.read(TIDES).replace("noon", "one"));
    s.write("log.md", &s.read("log.md").replace("\n- ", "\n- 2026-12-09 — [[tides]]: Tell nobody of it\n- "));
    app.is_told_of(TIDES);
    let (paths, tasks) = (files(&s), [task]);

    let before = every_answer(&mut app, &paths, &tasks);
    for word in PRIVATE {
        assert_ne!(told_in(&before, word), Vec::<&str>::new(), "{word:?} is told while nothing is hidden");
    }
    hides(&mut app, true);
    let hidden = every_answer(&mut app, &paths, &tasks);
    holds_nothing_private(&hidden);
    for word in [
        "Route planner",
        "Tide tables",
        "High at one.",
        "The draft for someone",
        "Sail with someone",
        "Someone sees far.",
    ] {
        assert_ne!(told_in(&hidden, word), Vec::<&str>::new(), "{word:?} is still shown");
    }
    assert_eq!(told_in(&hidden, "Tell nobody"), Vec::<&str>::new(), "no line of the log is quoted");
    assert_eq!(told_in(&hidden, "Send"), Vec::<&str>::new(), "no task is told");

    hides(&mut app, false);
    let after = every_answer(&mut app, &paths, &tasks);
    for word in PRIVATE {
        assert_eq!(told_in(&after, word), told_in(&before, word), "{word:?} is told as before");
    }
}

fn rows(groups: &Value) -> Vec<(String, Vec<String>)> {
    let text = |at: &Value| at.as_str().expect("a text").to_owned();
    let each = |of: &Value| of.as_array().cloned().unwrap_or_default();
    let named =
        |group: &Value| (text(&group["name"]), each(&group["rows"]).iter().map(|row| text(&row["title"])).collect());
    each(groups).iter().map(named).collect()
}

fn group(name: &str, titles: &[&str]) -> (String, Vec<String>) {
    (name.to_owned(), titles.iter().map(|title| (*title).to_owned()).collect())
}

#[test]
fn ac190b_counts_count_what_is_shown_and_a_group_a_section_or_an_entry_with_nothing_left_is_not_there() {
    let s = store();
    owes(&s, "Send the chart");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);

    let side = app.get("/api/side");
    let lists = side["lists"].as_array().expect("the lists").iter();
    let lists: Vec<Value> = lists.map(|entry| json!([entry["name"], entry["count"]])).collect();
    assert_eq!(json!(lists), json!([["Goals", 1], ["Projects", 2], ["Areas", 1], ["Other pages", 1]]));
    assert!(side["inbox"].is_null(), "{side}");
    fn titles(branch: &Value) -> Vec<String> {
        let under = branch["under"].as_array().expect("what is under it").iter().flat_map(titles);
        std::iter::once(branch["title"].as_str().expect("a title").to_owned()).chain(under).collect()
    }
    let work: Vec<String> = side["work"].as_array().expect("the tree").iter().flat_map(titles).collect();
    assert!(["Sail with someone", "Route planner"].iter().all(|title| work.contains(&(*title).to_owned())), "{work:?}");
    assert!(!work.iter().any(|title| title.contains("course") || title.contains("training")), "{work:?}");

    let day = &app.get("/api/day")["day"];
    assert_eq!(day["said"], "One thing is late and one is due within a week.");
    let groups = [
        group("Late", &["Route planner"]),
        group("Soon", &["The draft for someone"]),
        group("If there is time", &["Show someone the map"]),
    ];
    assert_eq!(rows(&day["groups"]), groups);
    assert_eq!(rows(&day["lists"]), []);
    assert_eq!(day["groups"][0]["rows"][0]["line"], "Next: ask someone to read the draft");
    let limits = day["carry"]["limits"].as_array().expect("the limits").iter();
    let limits: Vec<Value> = limits.map(|limit| json!([limit["name"], limit["count"]])).collect();
    assert_eq!(json!(limits), json!([["In focus", 1], ["Active", 2], ["Tracking", 0]]), "{day}");
    assert!(day["coming"].is_null(), "what is to come is private or stands in a group already: {}", day["coming"]);

    let goals = app.get("/api/list?of=goals").to_string();
    assert!(goals.contains("0 of 1 milestones reached. Next: Show someone the map"), "{goals}");
    let areas = app.get("/api/list?of=areas").to_string();
    assert!(areas.contains("2 open"), "a goal and its project, and nothing under a person: {areas}");
    let goal = Sheet(app.sheet(SAIL));
    assert!(goal.0.to_string().contains("Show someone the map"), "{}", goal.0);
    let sea = Sheet(app.sheet(SEA));
    let under: Vec<&Value> =
        sea.0["work"]["rows"].as_array().expect("rows").iter().map(|row| &row["row"]["title"]).collect();
    assert_eq!(json!(under), json!(["Sail with someone"]), "{}", sea.0["work"]);
    let found = app.post("/api/find", &json!({"words": "", "among": "all"}));
    assert_eq!(found["rows"].as_array().expect("the pages").len(), 5, "{found}");
    assert!(found["note"].is_null(), "none is counted that is not shown: {found}");

    for list in ["people", "meetings", "reviews", "tasks", "inbox"] {
        let heard = app.answer("GET", &format!("/api/list?of={list}"), "");
        assert_eq!((heard.status, heard.body.as_str()), (404, "nothing here\n"), "{list}");
    }
    let sheet = Sheet(app.sheet(ROUTE));
    assert_eq!(sheet.0["history"], json!([]), "a page that is shown has no History");
    assert!(sheet.0["tasks"].is_null() && sheet.0["people"] == json!([]), "{}", sheet.0);
}

#[test]
fn ac190b_what_changed_tells_of_the_pages_shown_alone_and_a_line_of_the_log_is_news_again_once_it_is_off() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.write(ROUTE, &(s.read(ROUTE) + "\n## Noor's view\n\nFar.\n"));
    s.write(NOOR, &(s.read(NOOR) + "\nMore of it.\n"));
    s.write("log.md", &s.read("log.md").replace("\n- ", "\n- 2026-12-09 — [[tides]]: Tell nobody of it\n- "));
    hides(&mut app, true);
    assert_eq!(app.news(), [["Route planner", "Someone's view was added"]]);
    assert_eq!(app.get("/api/side")["changed"]["count"], 1);
    app.sees(ROUTE);
    app.sees(TIDES);
    assert_eq!(app.news(), Vec::<Vec<String>>::new());
    let all = json!({"pages": [{"path": NOOR, "version": "none"}], "all": true});
    app.post("/api/seen", &all);

    hides(&mut app, false);
    let news = app.news();
    let is_told = |title: &str| news.iter().any(|row| row[0] == title);
    assert!(is_told("Noor Haddad") && is_told("Tide tables") && !is_told("Route planner"), "{news:?}");
}

const SPACED: &str = "raw/letters/harbour letter.md";

const READ: [(&str, &str); 31] = [
    ("Noor will read it.", "Someone will read it."),
    ("We ask Noor first.", "We ask someone first."),
    ("We ask Noor Haddad first.", "We ask someone first."),
    ("Otto left, and Otto Berg wrote.", "Someone left, and someone wrote."),
    ("We went to Mast weekly.", "We went to a private page."),
    ("Read resources/noor-haddad.md first.", "Read someone first."),
    ("Read resources/n-abc126 first.", "Read a private page first."),
    ("Is it done? Noor knows.", "Is it done? Someone knows."),
    ("We wait… Noor knows.", "We wait… Someone knows."),
    ("Noor's draft, for Noor.", "Someone's draft, for someone."),
    ("The noor lamp and Noorish tiles stay.", "The noor lamp and Noorish tiles stay."),
    ("We will wait until Will is back.", "We will wait until someone is back."),
    ("Bell signs.", "Bell signs."),
    ("Ask Mara Olsen too.", "Ask Mara Olsen too."),
    ("**Noor** and _Noor_ agree.", "Someone and someone agree."),
    ("Zoë and Zoe\u{308} agree.", "Someone and someone agree."),
    ("See [[noor-haddad]] about it.", "See someone about it."),
    ("See [[noor-haddad|our pilot]] about it.", "See someone about it."),
    ("See [our pilot](../resources/noor-haddad.md) about it.", "See someone about it."),
    ("[[noor-haddad]] will read it.", "Someone will read it."),
    ("It is in [[n-abc124]] now.", "It is in a private page now."),
    ("It is in [the agenda](../resources/agenda.md) now.", "It is in a private page now."),
    ("It is in [[harbour-letter]] now.", "It is in a private page now."),
    ("It is in raw/letters/harbour-letter.md now.", "It is in a private page now."),
    ("It is in raw/letters/harbour letter.md now.", "It is in a private page now."),
    ("Is `harbour letter.md` read?", "Is a private page read?"),
    ("It is in [the letter](<../raw/letters/harbour letter.md>) now.", "It is in a private page now."),
    ("It is in [the letter][1] now.\n\n[1]: <../raw/letters/harbour letter.md>", "It is in a private page now."),
    ("We went to Harbour weekly on foot.", "We went to a private page on foot."),
    ("[[tides|What Noor reads]] is long.", "What someone reads is long."),
    ("Type `ask Noor` or `[[noor-haddad]]`.", "Type ask someone or someone."),
];

#[test]
fn ac190c_a_link_to_a_private_page_is_plain_text_and_a_person_s_name_reads_someone_wherever_it_stands() {
    let s = store();
    s.write("resources/will-bell.md", &person("Will Bell", ""));
    s.write(SPACED, "The sealed letter, again.\n");
    s.write("resources/zoe-blok.md", &person("Zoë Blok", "").replace("status: active", "status: archived"));
    let texts: String = READ.iter().map(|(written, _)| format!("{written}\n\n")).collect();
    let listed = "## For Noor\n\n- Noor rows\n- [ ] Ask Noor\n\n| Who |\n|---|\n| Noor |\n";
    let fields = [("next", "Noor reads, then Noor signs"), ("summary", "What Noor asks for")];
    s.write("projects/words.md", &(project("Noor's words for Noor", &fields) + "\n## Texts\n\n" + &texts + listed));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);

    let page = app.page("projects/words.md");
    let sheet = Sheet(page["page"]["laid"]["sheet"].clone());
    let read: Vec<&str> = READ.iter().map(|(_, read)| *read).collect();
    assert_eq!(sheet.under("Texts"), read);
    assert_eq!(sheet.under("For someone"), ["Someone rows", "Ask someone", "Who Someone"]);
    assert_eq!(page["page"]["title"], "Someone's words for someone");
    assert_eq!(words(&sheet.0["next"]["said"]), "Someone reads, then someone signs");
    assert_eq!(words(&sheet.0["summary"]["said"]), "What someone asks for");
    let text = sheet.0["body"].to_string();
    assert_eq!(text.matches("\"is\":\"page\"").count(), 1, "the one link left is to a page that is shown: {text}");
}

#[test]
fn ac190c_a_person_whose_page_is_half_written_still_reads_someone() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);
    let half = s.read(NOOR).replacen("\n---\n", "\n", 1);
    s.write(NOOR, &half);

    let page = app.page(ROUTE).to_string();
    assert!(!page.contains("Noor"), "{page}");
    assert!(page.contains("ask someone to read the draft"), "{page}");
}

#[test]
fn ac190d_a_private_page_and_one_that_is_missing_are_answered_alike() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);
    let mut asked = |path: &str| {
        let heard = app.answer("GET", &format!("/api/page?path={path}"), "");
        (heard.status, heard.header("content-type").map(str::to_owned), heard.body)
    };
    let missing = asked("resources/none.md");
    assert_eq!(missing.0, 404);
    let today = path_of_meeting(ONE, TODAY);
    let private = [
        NOOR,
        INES,
        SERIES,
        WEEKLY,
        REVIEW,
        EVIDENCE,
        AGENDA,
        TRAINING,
        LETTER,
        &today,
        "log.md",
        "index.md",
        "PERSONAL.md",
    ];
    for path in private {
        assert_eq!(asked(path), missing, "{path}");
    }
    for (path, is_one) in
        [(today.as_str(), true), (SERIES, false), (NOOR, false), (REVIEW, false), ("resources/none.md", false)]
    {
        let answer = app.get(&format!("/api/privacy?page={path}"));
        assert_eq!((&answer["hidden"], &answer["meeting"]), (&json!(true), &json!(is_one)), "{path}: {answer}");
    }
}

#[track_caller]
fn alone(app: &mut Asking, path: &str, shows: &str) -> Value {
    app.get(&format!("/api/alone?path={path}{shows}"))
}

#[test]
fn ac190e_a_meeting_shown_alone_has_its_own_topics_and_decisions_and_names_the_people_it_is_with() {
    let s = store();
    owes(&s, "Tell Ines what Noor wants");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let path = path_of_meeting(ONE, TODAY);
    let whole = app.sheet(&path);
    let (of_the_meeting, owed) = (&whole["meeting"], &whole["talking"]["between"][0]["promises"][0]);
    for said in [&of_the_meeting["lead"], &of_the_meeting["closes"], &of_the_meeting["notes"], &owed["settles"]] {
        assert!(!said.is_null(), "it is told while nothing is hidden: {of_the_meeting} {owed}");
    }
    for held in [&whole["above"]["pages"], &of_the_meeting["earlier"]] {
        assert_ne!(held, &json!([]), "{whole}");
    }
    let of_the_last = &app.sheet(&path_of_meeting(ONE, LAST))["meeting"];
    assert!(!of_the_last["lead"].is_null(), "the one held leads to when they meet again: {of_the_last}");
    hides(&mut app, true);

    let answer = alone(&mut app, &path, "");
    let sheet = Sheet(answer["page"]["laid"]["sheet"].clone());
    assert_eq!(answer["page"]["title"], "1:1 with Ines Carvalho");
    assert_eq!(sheet.facts(), ["Today", "9 December", "Every week"]);
    assert_eq!(sheet.names(), [TOPICS, BETWEEN, NOTES, DECIDED]);
    let topics = [
        "The rota",
        "What someone said about a private page",
        "Read Route planner with Ines",
        "The talk Carried over from 2 December",
    ];
    assert_eq!(sheet.under(TOPICS), topics);
    assert_eq!(sheet.under(DECIDED), ["Ines steers", "Someone rests"]);
    let text = answer.to_string();
    for hidden in [
        "Noor",
        "Go by sea",
        "far pier",
        "quiet words",
        "is worse",
        "Tell Ines",
        "ines-carvalho",
        "n-abc124",
        LAST,
        AHEAD,
    ] {
        assert!(!text.contains(hidden), "{hidden:?} is told: {text}");
    }
    for nothing in ["lead", "closes"] {
        assert!(sheet.0["meeting"][nothing].is_null(), "{nothing}: {}", sheet.0["meeting"]);
    }
    for (part, held) in [
        ("history", &sheet.0["history"]),
        ("people", &sheet.0["people"]),
        ("mentions", &sheet.0["mentions"]),
        ("above", &sheet.0["above"]["pages"]),
        ("earlier", &sheet.0["meeting"]["earlier"]),
    ] {
        assert_eq!(held, &json!([]), "{part}");
    }

    let answer = alone(&mut app, &path, "&notes=true");
    let sheet = Sheet(answer["page"]["laid"]["sheet"].clone());
    assert_eq!(sheet.under(NOTES), ["Ines is tired of quiet words. Someone is worse."]);
    assert!(sheet.0["meeting"]["notes"].is_null(), "they are text and no box");
    assert!(!answer.to_string().contains("Tell Ines"), "what is between them is not asked for yet");
    let answer = alone(&mut app, &path, "&between=true");
    let owed = &answer["page"]["laid"]["sheet"]["talking"]["between"][0];
    assert_eq!(
        (&owed["name"], &owed["promises"][0]["said"]),
        (&json!("You owe Ines"), &json!("Tell Ines what someone wants"))
    );
    assert!(
        owed["promises"][0]["settles"].is_null() && owed["promises"][0]["path"].is_null(),
        "it is read only: {owed}"
    );
    assert!(!answer.to_string().contains("quiet words"), "nor are the notes");

    for (date, named, facts, says) in [
        (LAST, vec!["What you talked about", NOTES, DECIDED], vec!["Held", "2 December", "Every week"], "Go by sea"),
        (AHEAD, vec![TOPICS, BETWEEN, NOTES, DECIDED], vec!["Planned", "16 December", "Every week"], "The far pier"),
    ] {
        let answer = alone(&mut app, &path_of_meeting(ONE, date), "&notes=true&between=true");
        let sheet = Sheet(answer["page"]["laid"]["sheet"].clone());
        assert!(sheet.0["meeting"]["lead"].is_null() && sheet.0["to_come"].is_null(), "{date}: {}", sheet.0);
        assert_eq!(sheet.0["meeting"]["earlier"], json!([]), "{date}");
        assert!(answer.to_string().contains(says), "{date}: {answer}");
        assert_eq!(sheet.facts()[1..], facts[1..], "{date}");
        assert!(sheet.names().iter().all(|name| named.contains(&name.as_str())), "{date}: {:?}", sheet.names());
        let others = [(LAST, "2 December"), (TODAY, "9 December"), (AHEAD, "16 December")];
        for (other, day) in others.iter().filter(|(other, _)| *other != date) {
            assert!(!answer.to_string().contains(&path_of_meeting(ONE, other)), "{date} leads to {other}: {answer}");
            assert!(!answer.to_string().contains(&format!("\"{day}")), "{date} tells of {other}: {answer}");
        }
    }

    let answer = alone(&mut app, &path_of_meeting(GROUP, TODAY), "&notes=true");
    assert_eq!(answer["page"]["title"], "Harbour weekly");
    assert_eq!(
        answer["page"]["laid"]["sheet"]["meeting"]["notes"]["text"], "All is calm.",
        "notes that name no one are a box"
    );
    for other in [NOOR, SERIES, REVIEW, AGENDA, TRAINING, "log.md", "resources/none.md"] {
        assert_eq!(app.answer("GET", &format!("/api/alone?path={other}"), "").status, 404, "{other}");
    }
    assert_eq!(
        app.answer("GET", &format!("/api/page?path={path}"), "").status,
        404,
        "it is shown to who asks for it alone"
    );
}

#[test]
fn ac190e_a_name_in_the_title_of_the_meeting_shown_alone_is_told_only_of_those_it_is_with() {
    let s = store();
    s.write(SERIES, &series_page("Noor handover", &["ines-carvalho"], ""));
    let path = path_of_meeting(ONE, TODAY);
    s.write(&path, &s.read(&path).replace("1:1 with Ines Carvalho", "Noor handover"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);

    let answer = alone(&mut app, &path, "&notes=true&between=true");
    assert!(!answer.to_string().contains("Noor"), "{answer}");
    assert_eq!(answer["page"]["title"], "Someone handover");
    let sheet = Sheet(answer["page"]["laid"]["sheet"].clone());
    assert_eq!(sheet.under(NOTES), ["Ines is tired of quiet words. Someone is worse."]);
    assert!(answer.to_string().contains("Nothing is open between you."), "{answer}");
}

#[test]
fn ac190k_a_name_a_link_hides_in_its_title_or_in_a_line_of_its_own_keeps_the_topic_and_the_notes_as_they_are() {
    let s = store();
    let path = path_of_meeting(ONE, TODAY);
    let held = s.read(&path);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);
    for (link, foot) in
        [("[the file][r]", "\n[r]: ../resources/noor-haddad.md\n"), ("[it](../projects/route.md \"for Noor\")", "")]
    {
        let text = held.replace("Ines is tired of quiet words. Noor is worse.", &format!("She read {link}."));
        let text = text.replace("- [ ] The rota\n", &format!("- [ ] Read {link}\n"));
        s.write(&path, &format!("{text}{foot}"));
        let answer = alone(&mut app, &path, "&notes=true");
        assert!(
            !answer.to_string().contains("Noor") && !answer.to_string().contains("noor-haddad"),
            "{link}: {answer}"
        );
        let sheet = &answer["page"]["laid"]["sheet"];
        assert!(sheet["meeting"]["notes"].is_null(), "{link}: the notes are text and no box: {sheet}");
        let topic = |of: &Value| {
            of["is"] == "topic"
                && of["topic"].as_str().is_some_and(|topic| topic.starts_with("Read ") && !topic.contains("with"))
        };
        let topics: Vec<Value> = sheet["body"]
            .as_array()
            .expect("a body")
            .iter()
            .filter_map(|piece| piece["holds"].as_array())
            .flatten()
            .cloned()
            .collect();
        let topic = topics.iter().find(|of| topic(of)).unwrap_or_else(|| panic!("{link}: {sheet}"));
        assert_eq!(topic["stays"], true, "{link}: {topic}");
        for change in
            [json!({"notes": {"was": "", "to": "Mine."}}), json!({"ticks": {"topic": topic["topic"], "to": true}})]
        {
            let answer = app.post("/api/meeting?alone=true", &json!({"path": path, "change": change}));
            assert_eq!(answer["stopped"]["said"], CANNOT, "{link}: {change}: {answer}");
        }
    }
}

#[test]
fn ac190f_the_hiding_is_told_to_every_window_and_ends_with_pinax_web() {
    let s = store();
    let web = s.serve(&[]);
    let mut window = opened(&s, &web);
    let mut app = web.asked_beside(&s, &mut window);
    let mut other = web.asked_beside(&s, &mut window);
    let heard = other.get("/api/changes");
    assert_eq!(heard["hidden"], false);
    hides(&mut app, true);
    s.write(NOOR, &(s.read(NOOR) + "\nMore of it.\n"));
    let told = other.get(&format!("/api/changes?since={}", heard["at"]));
    assert_eq!((&told["hidden"], &told["pages"]), (&json!(true), &json!([])), "no private page is named: {told}");
    assert_eq!(other.answer("GET", &format!("/api/page?path={NOOR}"), "").status, 404);
    drop(window);
    drop(web);
    let web = s.serve(&[]);
    assert_eq!(web.asked_by(&s).get("/api/changes")["hidden"], false);
}

fn step_from(was: Value, to: Value) -> Value {
    json!({"step": {"was": was, "to": to}})
}

#[test]
fn ac190g_a_change_of_what_is_private_is_refused_as_one_of_a_page_that_is_not_there() {
    let s = store();
    let task = owes(&s, "Send the chart");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let note = app.get("/api/list?of=inbox")["inbox"]["notes"][0].clone();
    let undo = app.makes("/api/change", &json!({"path": TRAINING, "change": {"focus": {"was": false, "to": true}}}));
    hides(&mut app, true);
    let before = state(&s);

    let of_a_page = |path: &str| {
        [
            ("/api/change", json!({"path": path, "change": {"focus": {"was": true, "to": false}}})),
            ("/api/change", json!({"path": path, "change": step_from(json!("climb"), Value::Null)})),
            ("/api/meeting", json!({"path": path, "change": {"decides": {"what": "Row", "why": ""}}})),
            ("/api/meeting", json!({"path": path, "change": {"ticks": {"topic": "The rota", "to": true}}})),
            ("/api/capture", json!({"text": "A word", "about": path})),
        ]
    };
    for path in [NOOR, TRAINING, &path_of_meeting(ONE, TODAY), SERIES] {
        for ((at, asked), (_, of_none)) in of_a_page(path).iter().zip(of_a_page("projects/none.md")) {
            let (heard, none) =
                (app.answer("POST", at, &asked.to_string()), app.answer("POST", at, &of_none.to_string()));
            assert_eq!(heard.status, 404, "{asked}: {}", heard.body);
            assert_eq!(heard.body.replace(path, "projects/none.md"), none.body, "{asked}");
        }
    }
    let others = [
        ("/api/task", json!({ "done": task })),
        ("/api/task", json!({"added": {"text": "Another", "under": null, "due": null}})),
        ("/api/inbox", json!({"path": note["path"], "mark": note["mark"], "filed": "off"})),
    ];
    for (at, asked) in &others {
        assert_eq!(app.answer("POST", at, &asked.to_string()).status, 404, "{asked}");
    }
    let answer = app.answer("POST", "/api/undo", &json!({ "undo": undo }).to_string());
    assert!(!answer.body.contains("\"made\""), "a change of a private page is not taken back: {}", answer.body);
    assert!(!answer.body.contains("Crane"), "{}", answer.body);
    assert_eq!(state(&s), before);
    assert!(s.task_is_open(&task));

    let answer = app.post("/api/capture", &json!({"text": "Ask Noor", "about": null}));
    assert_eq!(answer["made"]["said"], "Captured", "{answer}");
    assert!(answer["made"]["undo"].is_null() && answer["made"]["path"].is_null(), "{answer}");
    let kept = files(&s).into_iter().filter(|path| !before.files.contains_key(path)).collect::<Vec<_>>();
    assert!(kept.len() == 1 && s.read(&kept[0]).contains("Ask Noor"), "{kept:?}");

    hides(&mut app, false);
    let answer = app.post("/api/undo", &json!({ "undo": undo }));
    assert!(answer["made"]["said"].is_string(), "it can be taken back once nothing is hidden: {answer}");
}

#[test]
fn ac190k_words_in_which_a_name_reads_someone_cannot_be_changed_and_the_rest_of_the_page_can() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    hides(&mut app, true);
    let before = state(&s);
    let meeting = path_of_meeting(ONE, TODAY);
    let (real, read) = ("ask Noor to read the draft", "ask someone to read the draft");
    let (topic, topic_read) = ("What Noor said about [[n-abc124]]", "What someone said about a private page");
    let notes = "Ines is tired of quiet words. Someone is worse.";
    let refused = [
        ("/api/change", ROUTE, step_from(json!(real), json!("sail"))),
        ("/api/change", ROUTE, step_from(json!(read), json!("sail"))),
        ("/api/change", ROUTE, step_from(json!(read), Value::Null)),
        ("/api/change", ROUTE, step_from(Value::Null, json!("sail"))),
        ("/api/change", ROUTE, json!({"finish": {"was": "active", "step": read}})),
        ("/api/change", ROUTE, json!({"finish": {"was": "active", "step": real}})),
        ("/api/meeting?alone=true", &meeting, json!({"ticks": {"topic": topic, "to": true}})),
        ("/api/meeting?alone=true", &meeting, json!({"ticks": {"topic": topic_read, "to": true}})),
        ("/api/meeting?alone=true", &meeting, json!({"notes": {"was": notes, "to": "Mine."}})),
        ("/api/meeting?alone=true", &meeting, json!({"closes": {"was": notes, "to": notes, "next": null}})),
    ];
    for (at, path, change) in &refused {
        let answer = app.post(at, &json!({"path": path, "change": change}));
        assert_eq!(answer["stopped"]["said"], CANNOT, "{change}: {answer}");
        assert!(!answer.to_string().contains("Noor"), "{change}: {answer}");
        assert_eq!(state(&s), before, "{change}");
    }

    for (change, says) in [
        (json!({"focus": {"was": true, "to": false}}), "“The draft for someone” is not in focus now."),
        (json!({"due": {"was": null, "to": "2026-12-20"}}), "“The draft for someone” is due on 11 December now."),
        (step_from(json!("sing"), Value::Null), "“The draft for someone” has “print it” as its next step now."),
    ] {
        let answer = app.post("/api/change", &json!({"path": DRAFT, "change": change}));
        assert_eq!(answer["stopped"]["said"], says, "{change}: {answer}");
        assert_eq!(state(&s), before, "{change}");
    }

    let made = [
        ("/api/change", ROUTE, json!({"due": {"was": "2026-12-08", "to": "2026-12-15"}}), "Moved to 15 December"),
        ("/api/change", DRAFT, json!({"focus": {"was": false, "to": true}}), "“The draft for someone” is now in focus"),
        ("/api/change", DRAFT, step_from(json!("print it"), json!("send it")), "Step done, the next one is set"),
        (
            "/api/meeting?alone=true",
            &meeting,
            json!({"ticks": {"topic": "The rota", "to": true}}),
            "Talked about: The rota",
        ),
        (
            "/api/meeting?alone=true",
            &meeting,
            json!({"adds": {"topic": "The tide", "on": TODAY}}),
            "Topic added for 9 December",
        ),
        ("/api/meeting?alone=true", &meeting, json!({"decides": {"what": "Row", "why": ""}}), "Decision added"),
    ];
    for (at, path, change, says) in &made {
        let was = s.read(path);
        let answer = app.post(at, &json!({"path": path, "change": change}));
        assert_eq!(answer["made"]["said"], *says, "{change}: {answer}");
        let undo = if at.contains("alone") { "/api/undo?alone=true" } else { "/api/undo" };
        let undone = app.post(undo, &json!({"undo": answer["made"]["undo"]}));
        assert!(undone["made"]["said"].is_string() && !undone.to_string().contains("Noor"), "{change}: {undone}");
        assert_eq!(in_order(&s.read(path)), in_order(&was), "{change}");
        app.post(at, &json!({"path": path, "change": change}));
    }
    let is_written_to =
        |path: &String| ["projects/", "resources/", "raw/", "log.md"].iter().any(|at| path.starts_with(at));
    for path in files(&s).into_iter().filter(is_written_to) {
        let text = s.read(&path).to_lowercase();
        assert!(!text.contains("someone") && !text.contains("a private page"), "{path}: {text}");
    }
    assert!(s.read(ROUTE).contains(real));
}

fn in_order(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    lines
}

const MENU: &str = "document.querySelector('[role=menu]')?.innerText ?? ''";

const ASKED_WHAT_THE_PAGE_IS: &str =
    "performance.getEntriesByType('resource').filter((at) => at.name.includes('/api/privacy?page=')).length === 1";

const PATH: &str = "decodeURIComponent(location.pathname)";

#[track_caller]
fn is_on(client: &mut Client, path: &str) {
    client.has(text_of(PATH), path);
}

#[track_caller]
fn eye_has(client: &mut Client, eye: &str, has: &[&str], hasnt: &[&str]) {
    client.does("performance.clearResourceTimings()");
    client.choose("button", eye);
    client.waits_for(text_of(MENU), &format!("with {has:?}"), |menu| {
        has.iter().all(|words| menu.lines().any(|line| line == *words))
    });
    client.until(ASKED_WHAT_THE_PAGE_IS);
    client.stands_still();
    #[expect(
        clippy::disallowed_methods,
        reason = "the server said what the page is, and the menu stands still after it"
    )]
    let menu = client.eval(MENU).as_str().expect("a menu").to_owned();
    for words in hasnt {
        assert!(!menu.lines().any(|line| line == *words), "{words:?} in {menu:?}");
    }
    shuts_the_menu(client);
}

#[track_caller]
fn from_the_eye(client: &mut Client, eye: &str, words: &str) {
    client.choose("button", eye);
    client.pick(words);
}

#[track_caller]
fn is_told_nothing_since(client: &mut Client, from: usize) {
    let answers: Vec<_> = client.traffic().into_iter().skip(from).map(|heard| (heard.url, heard.body)).collect();
    holds_nothing_private(&answers);
    shows_nothing_private(client);
}

#[track_caller]
fn shows_nothing_private(client: &mut Client) {
    holds_no_private_word(
        client,
        "document.title + '\\n' + location.href + '\\n' + document.documentElement.outerHTML",
    );
}

#[track_caller]
fn holds_no_private_word(client: &mut Client, of: &str) {
    #[expect(clippy::disallowed_methods, reason = "every private word goes at once, with what was waited for")]
    let (held, text) = (client.eval(of), client.text());
    let held = held.as_str().expect("a text");
    for word in PRIVATE {
        assert!(!held.contains(word), "{word:?} is in the window: {text}");
    }
}

const SAYS_IT_IS_ON: &str = "[...document.querySelectorAll('body *')].filter((at) => {
    const own = [...at.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && /privacy|private|hidden/i.test(node.textContent));
    const { width, height } = at.getBoundingClientRect();
    return own && at.checkVisibility() && width > 1 && height > 1;
}).map((at) => at.textContent)";

const COLOURS: &str = "[...new Set([...document.querySelectorAll('html, body, body *')]
    .filter((at) => at.checkVisibility())
    .flatMap((at) => {
        const { backgroundColor, color, fill, borderTopWidth, borderTopColor, outlineStyle, outlineColor } = getComputedStyle(at);
        const border = borderTopWidth === '0px' ? '' : `border ${borderTopColor}`;
        const outline = outlineStyle === 'none' ? '' : `outline ${outlineColor}`;
        return [backgroundColor, color, fill, border, outline];
    }))]";

const TEXTS_AROUND: &str = "[...document.querySelectorAll('body *')]
    .filter((at) => at.checkVisibility() && !at.closest('main') && at.children.length === 0)
    .filter((at) => at.getBoundingClientRect().width > 1)
    .map((at) => at.textContent.trim())
    .filter((text) => text !== '')";

const BUTTONS: &str = "[...document.querySelectorAll('main button')]
    .filter((at) => at.checkVisibility())
    .map((at) => at.getAttribute('aria-label') ?? at.textContent)";

fn opened_wide(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), SHAPES[0].0, (SHAPES[0].1, 900));
    client.shows(THE_DAY);
    client
}

#[track_caller]
fn step_that_adds_none(client: &mut Client, name: &'static str, walks: impl FnOnce(&mut Client)) {
    let before = client.complaints();
    step_that_complains(client, name, &["404"], walks);
    let after = client.complaints();
    let added = after.strip_prefix(&before[..]).unwrap_or(&after);
    assert_eq!(added, Vec::<String>::new(), "{name}: what was asked for is there");
}

const EYE_PATH: &str = "[...document.querySelector('header').querySelectorAll('button[aria-haspopup]')].at(-1)?.querySelector('svg').innerHTML ?? ''";

#[test]
fn ac190a_ac190b_ac190d_the_eye_and_its_keys_hide_what_is_private_and_nothing_else_says_so() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened_wide(&s, &web);
    at(client, &web, ROUTE, "Noor will read it, says");
    let lists = ["People", "Meetings", "Reviews", "Tasks", "Inbox"];
    client.waits_for(BUTTONS, "with the step's", |buttons| buttons.to_string().contains("Step done"));
    let around = client.waits_for(TEXTS_AROUND, &format!("with {lists:?} in the side bar"), |around| {
        lists.iter().all(|list| around.to_string().contains(list))
    });
    let is_drawn = |eye: &Value| eye.as_str().is_some_and(|eye| !eye.is_empty());
    let eye = client.waits_for(EYE_PATH, "the eye", is_drawn);
    client.stands_still();
    #[expect(clippy::disallowed_methods, reason = "the page with its side bar was waited for and stands still")]
    let colours = client.eval(COLOURS);
    let mut heard = 0;

    step(client, "its menu hides what is private, and offers a meeting alone on a meeting's page only", |client| {
        eye_has(client, PRIVACY, &[HIDE], &[SHOW_ALL, ONLY_THIS, THIS_PAGE]);
        at(client, &web, NOOR, "A raft of worries.");
        eye_has(client, PRIVACY, &[HIDE], &[SHOW_ALL, ONLY_THIS, THIS_PAGE]);
        at(client, &web, &path_of_meeting(ONE, TODAY), TOPICS);
        eye_has(client, PRIVACY, &[HIDE, ONLY_THIS], &[SHOW_ALL, THIS_PAGE]);
    });
    step_that_complains(client, "turned on over a private page, the app goes to the day", &["404"], |client| {
        heard = client.traffic().len();
        from_the_eye(client, PRIVACY, HIDE);
        client.offers("button", PRIVACY_ON);
        client.shows(THE_DAY);
        client.shows("Next: ask someone to read the draft");
        is_on(client, "/");
        eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
        is_told_nothing_since(client, heard);
    });
    step_that_adds_none(client, "the menu of a row whose step names someone has no step to press", |client| {
        client.open_menu_of("Route planner");
        let is_whole = |menu: &String| menu.contains("All of it is done");
        let menu = client.waits_for(text_of(MENU), "with \"All of it is done\"", is_whole);
        assert!(!menu.contains("Step") && !menu.contains("step"), "{menu}");
        shuts_the_menu(client);
        client.open_menu_of("The draft for someone");
        client.until(&format!("({MENU}).includes('Step done')"));
        shuts_the_menu(client);
    });
    step_that_adds_none(
        client,
        "nothing else says that it is on, and no step is offered for words that cannot be changed",
        |client| {
            at(client, &web, ROUTE, "Someone will read it, says");
            client.has(SAYS_IT_IS_ON, json!([]));
            client.waits_for(EYE_PATH, "an eye crossed out", |now| is_drawn(now) && *now != eye);
            let is_new = |now: &Value, was: &Value| {
                let was = was.as_array().expect("a list").clone();
                now.as_array().expect("a list").iter().filter(|one| !was.contains(one)).cloned().collect::<Vec<_>>()
            };
            client.waits_for(TEXTS_AROUND, "with \"Sail with someone\" alone for words it has only now", |now| {
                let mut words = is_new(now, &around);
                words.retain(|text| text.as_str().is_some_and(|text| text.parse::<u32>().is_err()));
                words == [json!("Sail with someone")]
            });
            client.stands_still();
            #[expect(clippy::disallowed_methods, reason = "the page and its side bar were waited for, and stand still")]
            let (buttons, now, leaves) = (client.eval(BUTTONS).to_string(), client.eval(COLOURS), client.leaves());
            assert!(!buttons.contains("step") && !buttons.contains("Step"), "{buttons}");
            assert_eq!(is_new(&now, &colours), Vec::<Value>::new(), "a colour it has only now");
            for gone in lists {
                assert!(!leaves.contains(&gone.to_owned()), "{gone}: {leaves:?}");
            }
            client.follow("Pinax");
            client.shows(THE_DAY);
        },
    );
    step_to_nothing(
        client,
        "a private page by its address, and one that is missing, say the same and not the path",
        |client| {
            at(client, &web, NOOR, NOTHING_HERE);
            let main = "document.querySelector('main').innerText";
            let says_so = |said: &Value| said.as_str().is_some_and(|said| said.contains(MAY_BE_GONE));
            let private = client.waits_for(main, &format!("with {MAY_BE_GONE:?}"), says_so);
            assert!(!private.to_string().contains(".md"), "{private}");
            at(client, &web, "resources/none.md", NOTHING_HERE);
            client.has(main, private);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
        },
    );
    step_to_nothing(
        client,
        "a meeting opened by its address offers itself, and any other private page nothing",
        |client| {
            at(client, &web, WEEKLY, NOTHING_HERE);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL], &[HIDE, ONLY_THIS, THIS_PAGE]);
            at(client, &web, &path_of_meeting(ONE, TODAY), NOTHING_HERE);
            eye_has(client, PRIVACY_ON, &[SHOW_ALL, THIS_PAGE], &[HIDE, ONLY_THIS]);
        },
    );
    step_that_adds_none(
        client,
        "the keys turn it off where it stands, and on again over a page that is shown",
        |client| {
            client.press_on(&the_page(), HIDES);
            client.shows(TOPICS);
            client.offers("button", PRIVACY);
            at(client, &web, ROUTE, "Noor will read it, says");
            client.press_on(&the_page(), HIDES);
            client.shows("Someone will read it, says");
            is_on(client, &format!("/{ROUTE}"));
            never_says(client, "Someone will read it, says", &["History"]);
            shows_nothing_private(client);
        },
    );
    step_that_adds_none(client, "it stays on after a reload", |client| {
        client.reload();
        client.shows("Someone will read it, says");
        client.offers("button", PRIVACY_ON);
        shows_nothing_private(client);
    });
}

const TITLE_OF_THE_TAB: &str = "document.title";

const AROUND: &str = "(() => {
    const labelled = (at) => (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join('');
    const named = (at) => at.getAttribute('aria-label') ?? (labelled(at) || at.textContent.trim());
    return [...document.querySelectorAll('button, a, [aria-label=\"Lists\"], [aria-label=\"Your work\"]')]
        .filter((at) => at.checkVisibility())
        .map(named)
        .filter((name) => /^(Side bar|Lists|Your work|Find a page|Capture|Close the meeting|Undo all)/.test(name));
})()";

fn show_buttons() -> String {
    format!(
        "[...document.querySelectorAll('main button')].filter((at) => at.checkVisibility() && at.textContent.trim() === {SHOW:?})"
    )
}

fn asks_since(client: &mut Client, from: usize, words: &str) -> bool {
    client.traffic().into_iter().skip(from).any(|heard| heard.body.contains(words))
}

#[test]
fn ac190e_ac190f_ac190k_a_meeting_is_shown_alone_in_the_window_that_asked_for_it_until_it_is_left() {
    let s = store();
    owes(&s, "Send the chart");
    let web = s.serve(&[]);
    let path = path_of_meeting(ONE, TODAY);
    let (client, other) = (&mut opened_wide(&s, &web), &mut s.client());
    other.open_let_in_as(client, &format!("{}/{NOOR}", web.origin()));
    let mut heard = 0;

    step_that_adds_none(client, "asked for from its page, it is alone", |client| {
        at(client, &web, &path, TOPICS);
        client.shows("Close the meeting");
        let there = ["Side bar", "Lists", "Your work", "Find a page", "Capture", "Close the meeting"];
        client.waits_for(AROUND, &format!("with each of {there:?}, while nothing is hidden"), |around| {
            there.iter().all(|there| around.to_string().contains(there))
        });
        heard = client.traffic().len();
        from_the_eye(client, PRIVACY, ONLY_THIS);
        client.offers("button", PRIVACY_ON);
        client.until(&format!("{}.length === 2", show_buttons()));
        client.has(headings(), [TOPICS, BETWEEN, NOTES, DECIDED]);
        client.shows("1:1 with Ines Carvalho");
        client.shows("What someone said about a private page");
        client.has(AROUND, json!([]));
        client.has(TITLE_OF_THE_TAB, "Pinax");
        is_on(client, &format!("/{path}"));
        never_says(client, "1:1 with Ines Carvalho", &["Noor"]);
    });
    step_that_complains(other, "another window goes to the day, and is told nothing of it", &["404"], |other| {
        other.shows("Next: ask someone to read the draft");
        other.offers("button", PRIVACY_ON);
        shows_nothing_private(other);
    });
    step_that_adds_none(client, "no key opens what is not there", |client| {
        client.does("void document.activeElement.blur()");
        for key in ["/", "Control+K", "Meta+K", "n", "Control+Shift+L"] {
            client.press_on(&the_page(), key);
            client.stands_still();
            client.has("document.querySelector('[role=dialog]') === null", true);
        }
        client.has(headings(), [TOPICS, BETWEEN, NOTES, DECIDED]);
    });
    step_that_adds_none(client, "what is between them and the notes are asked for when they are shown", |client| {
        assert!(!asks_since(client, heard, "quiet words") && !asks_since(client, heard, "Send the chart"));
        client.does(&format!("{}[1].click()", show_buttons()));
        client.shows("Ines is tired of quiet words. Someone is worse.");
        assert!(!asks_since(client, heard, "Send the chart"));
        client.does(&format!("{}[0].click()", show_buttons()));
        client.shows("Send the chart");
        client.has(script(&format!("{NOTES_BOX} === undefined")).called("they are text and no box"), true);
        client
            .has("[...document.querySelectorAll('main button')].some((at) => at.textContent.trim() === 'Sent')", false);
    });
    step_that_adds_none(client, "a topic that names no one is ticked, and one that does is no box", |client| {
        let boxes = "[...document.querySelectorAll('main input[type=checkbox]')].map((at) => (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' '))";
        let boxes = client.waits_for(boxes, "with \"The rota\"", |boxes| boxes.to_string().contains("The rota"));
        assert!(!boxes.to_string().contains("someone"), "{boxes}");
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        assert!(s.read(&path).contains("- [x] The rota"));
        assert!(!s.read(&path).contains("someone"));
        client.shows("Ines is tired of quiet words. Someone is worse.");
    });
    step_that_adds_none(client, "what others write there comes by itself", |client| {
        s.write(&path, &s.read(&path).replace("Noor rests", "Noor rows"));
        never_says(client, "Someone rows", &["Noor"]);
    });
    step_that_adds_none(client, "going to another page ends it", |client| {
        client.follow("Route planner");
        client.shows("Someone will read it, says");
        shows_nothing_private(client);
        client.offers("button", "Capture");
    });
    step_to_nothing(client, "back at its address it is not there, and is again when it is asked for", |client| {
        client.back();
        client.shows(NOTHING_HERE);
        from_the_eye(client, PRIVACY_ON, THIS_PAGE);
        client.until(&format!("{}.length === 2", show_buttons()));
    });
    step_to_nothing(client, "a reload ends it too", |client| {
        client.reload();
        client.shows(NOTHING_HERE);
        client.offers("button", PRIVACY_ON);
        shows_nothing_private_but_the_address(client);
    });
}

#[track_caller]
fn shows_nothing_private_but_the_address(client: &mut Client) {
    holds_no_private_word(client, "document.title + '\\n' + document.documentElement.outerHTML");
}

#[test]
fn ac190f_ac190g_every_open_window_hides_at_once_with_no_reload_and_going_back_brings_nothing_private() {
    let s = store();
    let web = s.serve(&[]);
    let (client, other) = (&mut opened(&s, &web), &mut s.client());
    other.open_let_in_as(client, web.origin());
    let mut heard = 0;

    step(client, "private pages are read one after the other, each by a link", |client| {
        client.follow("Harbour weekly");
        client.shows("The buoys");
        client.follow("All meetings");
        client.shows("Every week");
        client.follow("Noor Haddad");
        client.shows("A raft of worries.");
        client.does("window.isTheSame = true");
        heard = client.traffic().len();
    });
    step(other, "another window turns it on", |other| {
        other.shows(THE_DAY);
        other.press_on(&the_page(), HIDES);
        other.shows("Next: ask someone to read the draft");
        shows_nothing_private(other);
    });
    step_that_complains(client, "this one shows no private word from then on", &["404"], |client| {
        client.shows("Next: ask someone to read the draft");
        is_on(client, "/");
        is_told_nothing_since(client, heard);
    });
    step_to_nothing(client, "nor does going back through each of them", |client| {
        for _ in 0..2 {
            client.back();
            client.shows(NOTHING_HERE);
            shows_nothing_private_but_the_address(client);
        }
        client.back();
        client.shows("Next: ask someone to read the draft");
        client.has(script("window.isTheSame").called("with no reload"), true);
        is_told_nothing_since(client, heard);
    });
    step_that_adds_none(client, "a capture is kept and says Captured alone", |client| {
        client.choose("button", "Capture");
        client.shows(CAPTURED);
        client.type_on(&field(CAPTURED), "A word of the harbour");
        client.press_on(&field(CAPTURED), "Control+Enter");
        done(client, "Captured");
        #[expect(clippy::disallowed_methods, reason = "it says Captured, and an undo or a link would be on that line")]
        let leaves = client.leaves();
        assert!(!leaves.iter().any(|leaf| leaf == "Undo" || leaf == "Show the Inbox"), "{leaves:?}");
        assert_eq!(files(&s).iter().filter(|file| file.starts_with("raw/inbox/") && file.ends_with(".md")).count(), 2);
    });
    step_that_adds_none(client, "turned off here, it is off in the other window too", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        other.shows("Next: ask Noor to read the draft");
        other.offers("button", PRIVACY);
    });
}

const LINES: &str = "document.querySelector('[data-news]') !== null";

#[test]
fn ac190b_ac190f_a_line_that_stands_an_answer_on_its_way_and_every_private_screen_are_gone_once_it_is_on() {
    let s = store();
    let task = owes(&s, "Send Ines the chart");
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);

    step(client, "the lines that name a private page and a task leave with them", |client| {
        at(client, &web, NOOR, "A raft of worries.");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.follow("Route planner");
        client.shows("Noor will read it, says");
        s.write(INES, &(s.read(INES) + "\nMore of it.\n"));
        client.until(LINES);
        client.shows("ines-carvalho");
        client.press_on(&the_page(), HIDES);
        client.shows("Someone will read it, says");
        client.stands_still();
        shows_nothing_private(client);
        client.press_on(&the_page(), HIDES);
        client.shows("Noor will read it, says");
        at(client, &web, INES, "Takes salt in the tea.");
        client.choose("button", "Sent: Send Ines the chart");
        client.shows("Sent: Send Ines the chart");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.shows("Sent: Send Ines the chart");
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask someone to read the draft");
        client.stands_still();
        shows_nothing_private(client);
        never_says(client, "Next: ask someone to read the draft", &["Undo"]);
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
    });
    step_that_complains(client, "an answer asked for before is not drawn when it comes after", &["404"], |client| {
        client.hold_answers("/api/page");
        client.follow("Harbour weekly");
        client.until(&format!("decodeURIComponent(location.pathname) === '/{}'", path_of_meeting(GROUP, TODAY)));
        client.press_on(&the_page(), HIDES);
        client.offers("button", PRIVACY_ON);
        client.let_answers_come();
        client.shows("Next: ask someone to read the draft");
        client.stands_still();
        shows_nothing_private(client);
    });
    let lists = ["lists/people", "lists/meetings", "lists/reviews", "lists/inbox", "lists/tasks"].map(str::to_owned);
    for address in lists.into_iter().chain([format!("tasks/{task}")]) {
        step_that_complains(
            client,
            "turned on over another private screen, the app goes to the day",
            &["404"],
            |client| {
                client.press_on(&the_page(), HIDES);
                client.offers("button", PRIVACY);
                client.goto(&format!("{}/{address}", web.origin()));
                client.until("[...document.querySelectorAll('h1')].some((at) => at.checkVisibility())");
                client.stands_still();
                client.press_on(&the_page(), HIDES);
                client.shows("Next: ask someone to read the draft");
                client.has(text_of(PATH).called(address), "/");
                shows_nothing_private(client);
            },
        );
    }
}

const NOT_ASKED_TO_HIDE: &str = "(() => {
    const asks = globalThis.fetch;
    globalThis.fetch = (to, how) =>
        String(to).endsWith('/api/privacy') && how?.method === 'POST' ? Promise.reject(new TypeError('gone')) : asks(to, how);
    return true;
})()";

#[test]
fn ac190a_ac190f_when_pinax_does_not_hear_that_it_is_to_hide_the_eye_does_not_say_that_it_does() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened_wide(&s, &web);
    step(client, "it says that it has stopped, and the eye is open", |client| {
        client.shows("ask Noor to read the draft");
        client.does(NOT_ASKED_TO_HIDE);
        client.press_on(&the_page(), HIDES);
        client.shows("Pinax has stopped");
        client.offers("button", PRIVACY);
    });
}

const WORDS: &str = "[...document.querySelectorAll('[role=dialog] textarea')].map((at) => at.value)";

#[test]
fn ac190a_ac190g_over_an_open_box_the_keys_put_it_away_with_its_words_which_are_there_when_it_is_off() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    step_that_complains(
        client,
        "over a box about a private page, the box goes and its words are drawn nowhere",
        &["404"],
        |client| {
            at(client, &web, NOOR, "A raft of worries.");
            client.choose("button", "Capture");
            client.shows(CAPTURED);
            client.type_on(&field(CAPTURED), "Ask about the raft of worries");
            client.press_on(&field(CAPTURED), HIDES);
            client.shows("Next: ask someone to read the draft");
            client.stands_still();
            client.has(WORDS, json!([]));
            shows_nothing_private(client);
        },
    );
    step_that_adds_none(client, "opened while it is on, it is empty, is about nothing and is kept", |client| {
        client.choose("button", "Capture");
        client.until(&format!("JSON.stringify({WORDS}) === '[\"\"]'"));
        client.shows("Nothing in particular");
        client.type_on(&field(CAPTURED), "The mast");
        client.press_on(&field(CAPTURED), "Control+Enter");
        done(client, "Captured");
    });
    step_that_adds_none(client, "turned off, the words are there to be captured", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.until(&format!("JSON.stringify({WORDS}) === '[\"Ask about the raft of worries\"]'"));
        client.press_on(&field(CAPTURED), "Control+Enter");
        client.shows("Captured");
        let kept = files(&s).into_iter().filter(|path| path.starts_with("raw/inbox/")).map(|path| s.read(&path));
        assert!(kept.collect::<String>().contains("Ask about the raft of worries"));
    });
}

#[test]
fn ac190g_notes_not_kept_yet_wait_undrawn_and_are_kept_when_asked() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    let path = path_of_meeting(GROUP, TODAY);
    at(client, &web, &path, TOPICS);
    client.fill(NOTES, "Noor is far too slow.");
    step_that_complains(client, "hidden, they are nowhere in the window and nothing is written", &["404"], |client| {
        client.press_on(&field(NOTES), HIDES);
        client.shows("Next: ask someone to read the draft");
        shows_nothing_private(client);
        assert!(!s.read(&path).contains("too slow"));
    });
    step_that_adds_none(client, "turned off, they are in their box and are kept", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.follow("Harbour weekly");
        client.until(&format!("{NOTES_BOX}?.value === 'Noor is far too slow.'"));
        client.focuses(&field(NOTES));
        client.press_on(&field(NOTES), "Control+Enter");
        client.until(&format!("!{NOTES_BOX}.closest('section').innerText.includes('Saving')"));
        client.shows("Saved");
        assert!(s.read(&path).contains("Noor is far too slow."));
    });
}

fn heard_on(stream: &str) -> String {
    format!(
        "new Promise((said) => {{
            const heard = [];
            const socket = new WebSocket(`ws://${{location.host}}{stream}`, ['pinax', sessionStorage.getItem('pinax.token')]);
            socket.binaryType = 'arraybuffer';
            const ends = () => said(heard);
            socket.addEventListener('message', (told) => {{
                heard.push(typeof told.data === 'string' ? told.data : new TextDecoder().decode(told.data));
                socket.close();
            }});
            socket.addEventListener('close', ends);
        }})"
    )
}

const SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]')";

#[test]
fn ac190b_ac213e_an_open_session_is_hidden_and_goes_on_and_none_is_started_or_shown_until_it_is_off() {
    let s = store_of(Sandbox::new().at(NOW).with_hc());
    let web = s.serve(&[]);
    let client = &mut opened(&s, &web);
    let mut heard = 0;
    step(client, "a session runs beside a page that is private, and one beside a page that is shown", |client| {
        for (path, says) in [(NOOR, "A raft of worries."), (ROUTE, "Noor will read it, says")] {
            at(client, &web, path, says);
            client.choose("button", "Start a session");
            client.shows("ready");
        }
        client.waits_for(&heard_on("/api/sessions"), "with both, while nothing is hidden", |said| {
            let said = said.to_string();
            said.contains("t1") && said.contains("t2")
        });
        heard = client.traffic().len();
    });
    step_that_complains(
        client,
        "it is hidden with what is private, and nothing says there is one",
        &["404"],
        |client| {
            client.press_on(&the_session(), HIDES);
            client.shows("Someone will read it, says");
            client.until(&format!("{SESSION} === null"));
            never_says(client, "Someone will read it, says", &["session", "Session"]);
            client.follow("Pinax");
            never_says(client, THE_DAY, &["Start a session"]);
            for stream in ["/api/sessions", "/api/session?at=t1&cols=80&rows=24", "/api/session?at=t2&cols=80&rows=24"]
            {
                client.has_by_then(
                    THE_DAY,
                    script(&heard_on(stream)).called(format!("{stream} says nothing")),
                    json!([]),
                );
            }
            is_told_nothing_since(client, heard);
            let told = client.traffic().into_iter().skip(heard).filter(|heard| heard.body.contains("hc attach"));
            assert_eq!(told.count(), 0, "no session is told");
        },
    );
    let mut app = web.asked_beside(&s, client);
    for at in [
        "/api/session?from=projects/route.md&cols=80&rows=24",
        "/api/session/end?at=t1",
        "/api/session/page?at=t1&to=projects/route.md",
    ] {
        assert_eq!(app.answer("POST", at, "").status, 404, "{at}");
    }
    assert_eq!(s.terminals().len(), 2, "both go on, and are the only ones");
    step_that_adds_none(client, "turned off, it can be shown again as it stands", |client| {
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
        client.follow("Route planner");
        client.choose("button", "Show the session");
        client.shows("ready");
    });
    step_that_adds_none(
        client,
        "a large one goes with its dialog, and is beside the page when shown again",
        |client| {
            let large = "document.querySelector('[role=dialog] .xterm') !== null";
            client.choose("button", "Open it large");
            client.until(large);
            client.press_on(&the_session(), HIDES);
            client.shows("Someone will read it, says");
            client.until(&format!("{SESSION} === null && document.querySelector('[role=dialog]') === null"));
            client.press_on(&the_page(), HIDES);
            client.choose("button", "Show the session");
            client.shows("ready");
            client.has(large, false);
        },
    );
}

const OVERFLOWS: &str = "document.documentElement.scrollWidth - document.documentElement.clientWidth";

const IN_THE_MENU: &str = "document.activeElement?.closest('[role=menu]') !== null";

fn presses_until(client: &mut Client, key: &str, words: &str) {
    client.until(IN_THE_MENU);
    let is_there = format!("{IN_THE_MENU} && {FOCUSED}.includes({words:?})");
    #[expect(
        clippy::disallowed_methods,
        reason = "a walk of the menu: the key goes from wherever the focus is, and has moved it once it is answered"
    )]
    for _ in 0..5 {
        if client.eval(&is_there) == true {
            return client.press_on(&focus_where(&is_there), "Enter");
        }
        client.press(key);
    }
    panic!("the keyboard does not come to {words:?}");
}

const NAME_OF_THE_FOCUSED: &str = "(() => {
    const at = document.activeElement;
    const named = (at.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ');
    return at.getAttribute('aria-label') ?? (named.trim() || at.textContent.trim());
})()";

#[test]
fn ac190h_it_is_done_with_the_keyboard_alone_and_reads_well_in_both_shapes() {
    let s = store();
    owes(&s, "Send the chart");
    let web = s.serve(&[]);
    let path = path_of_meeting(ONE, TODAY);
    let is_eye = |name: &str| format!("({NAME_OF_THE_FOCUSED}) === {name:?}");
    let client = &mut s.client();
    for (n, shape) in SHAPES.into_iter().enumerate() {
        if n == 0 {
            client.open_as(web.address(), shape.0, (shape.1, 900));
        } else {
            let kept = "sessionStorage.length > 0 && JSON.stringify(sessionStorage)";
            let kept = client.waits_for(kept, "kept", Value::is_string);
            client.open_as(web.origin(), shape.0, (shape.1, 900));
            client.does(&format!("void Object.assign(sessionStorage, JSON.parse({kept}))"));
            client.reload();
        }
        client.shows(THE_DAY);
        at(client, &web, &path, TOPICS);
        tab_to(client, &is_eye(PRIVACY));
        client.press_on(&focus_where(&is_eye(PRIVACY)), "Enter");
        client.until(IN_THE_MENU);
        let audit = client.audit();
        assert_eq!(broken(&audit), json!([]), "the menu of the eye, in {} at {}", shape.0, shape.1);
        client.has(script(OVERFLOWS).called(format!("the menu of the eye, in {} at {}", shape.0, shape.1)), 0);
        presses_until(client, "ArrowDown", ONLY_THIS);
        client.until(&format!("{}.length === 2", show_buttons()));
        client.until(&is_eye(PRIVACY_ON));
        reads_well(client, "a meeting alone", shape);
        for left in [1, 0] {
            let is_show = format!("{FOCUSED} === {SHOW:?}");
            tab_to(client, &is_show);
            client.press_on(&focus_where(&is_show), "Enter");
            client.until(&format!("{}.length === {left}", show_buttons()));
        }
        client.shows("Send the chart");
        reads_well(client, "a meeting alone with all it holds", shape);
        client.does("void document.activeElement.blur()");
        tab_to(client, &is_eye(PRIVACY_ON));
        client.press_on(&focus_where(&is_eye(PRIVACY_ON)), "Enter");
        presses_until(client, "ArrowDown", SHOW_ALL);
        client.shows("Close the meeting");
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask someone to read the draft");
        reads_well(client, "the day with what is private hidden", shape);
        client.press_on(&the_page(), HIDES);
        client.shows("Next: ask Noor to read the draft");
    }
}

#[test]
fn ac190j_the_manual_says_what_the_web_app_hides_and_what_it_cannot() {
    let s = Sandbox::new();
    s.committed_store();
    let manual: String = files(&s).iter().filter(|path| path.ends_with(".md")).map(|path| s.read(path)).collect();
    let manual = manual.split_whitespace().collect::<Vec<_>>().join(" ");
    let limits = [
        "a name of someone with no page",
        "a last name alone",
        "without naming them",
        "the path of a page that is shown",
        "the browser's own history and suggestions",
        "the address bar",
    ];
    for said in ["Hide what is private", "Ctrl+Shift+H"].iter().chain(&limits) {
        assert!(manual.contains(said), "the manual of a store does not say {said:?}");
    }
}
