use pinax_spec::changing::state;
use pinax_spec::hidden::{
    AGENDA, AHEAD, BETWEEN, DECIDED, DRAFT, EVIDENCE, GROUP, INES, LAST, LETTER, NOOR, NOTES, ONE, PRIVATE, REVIEW,
    ROUTE, SAIL, SEA, SERIES, TIDES, TODAY, TOPICS, TRAINING, WEEKLY, files, hides, holds_nothing_private, owes,
    person, store, told_in,
};
use pinax_spec::meeting_open::of_series;
use pinax_spec::prepared::{BLANK, LEADS, SINCE, finished, met, promised, since_of, work};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::workload::project;
use pinax_spec::{Asking, Sandbox, path_of_meeting, series_page};
use serde_json::{Value, json};

const CANNOT: &str = "This cannot be changed now.";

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
    assert_eq!(sheet.names(), [TOPICS, SINCE, BETWEEN, NOTES, DECIDED]);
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
        (
            AHEAD,
            vec![TOPICS, SINCE, BETWEEN, NOTES, DECIDED],
            vec!["Planned", "16 December", "Every week"],
            "The far pier",
        ),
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

#[test]
fn ac220i_what_moved_since_the_last_meeting_is_asked_for_apart_and_nothing_hidden_tells_of_it() {
    let s = store();
    let decided = "\n### Go by land with Noor — 2026-12-05\n\n### Read [[n-abc124]] again — 2026-12-04\n";
    s.write(ROUTE, &(s.read(ROUTE) + decided));
    s.resolved(&json!([finished("11111111", "Drew Noor a chart", &["i-wait", "ines-carvalho"], "", "2026-12-06")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let path = path_of_meeting(ONE, TODAY);
    let told = |answer: &Value| since_of(&Sheet(answer["page"]["laid"]["sheet"].clone()));
    let whole = Sheet(app.sheet(&path));
    assert_eq!(
        since_of(&whole),
        [
            "Route planner | Active | Decided 5 December: Go by land with Noor | Decided 4 December: Read Harbour weekly again",
            "Ines: Drew Noor a chart | 6 December",
        ]
    );
    hides(&mut app, true);
    for shows in ["", "&notes=true&between=true"] {
        let answer = alone(&mut app, &path, shows);
        for word in ["Go by land", "Drew", "\"said\":\"2 December\"", "Someone: ", "Ines: "] {
            assert!(!answer.to_string().contains(word), "{word:?} is told before it is asked for: {answer}");
        }
        assert_eq!(answer["page"]["laid"]["sheet"]["talking"]["since"], Value::Null, "{answer}");
    }
    let answer = alone(&mut app, &path, "&since=true");
    assert_eq!(
        told(&answer),
        [
            "Route planner | Active | Decided 5 December: Go by land with someone | Decided 4 December: Read a private page again",
            "Ines: Drew someone a chart | 6 December",
        ]
    );
    assert_eq!(answer["page"]["laid"]["sheet"]["talking"]["since"]["day"]["said"], "2 December");
    assert!(!answer.to_string().contains("Noor") && !answer.to_string().contains("n-abc124"), "{answer}");
    let (paths, tasks) = (files(&s), ["11111111-1111-4111-8111-111111111111".to_owned()]);
    let hidden = every_answer(&mut app, &paths, &tasks);
    holds_nothing_private(&hidden);
    for word in ["Drew", "Since you last met", "a chart"] {
        assert_eq!(told_in(&hidden, word), Vec::<&str>::new(), "{word:?} is told while what is private is hidden");
    }
}

#[test]
fn ac220f_ac220i_what_a_meeting_shown_alone_leaves_out_is_what_it_leaves_out_when_nothing_is_hidden() {
    let s = met("2026-12-09T09:00:00Z");
    let body = "\nFor [[n-abc123]] and [[n-abc124]].\n\n## Milestones\n\n- [ ] Read [[n-abc126]]\n- [ ] Sail\n";
    s.write("projects/port.md", &work("The port", "project", "active", "wait", body));
    s.write(
        "resources/n-abc126.md",
        &pinax_spec::review_page("2026-12-20", "active", Some("pat-doe"), "2026-12-05", ""),
    );
    s.commit_on("2026-11-26", "store: the work");
    let decided = "\n## Decisions\n\n### Pay Pat more, from [[2026-12-02-n-abc123]] — 2026-12-05\n\n\
                   ### As [[n-abc126]] says — 2026-12-05\n\n### By sea, says [[pat-doe]] — 2026-12-05\n";
    let body = body.replace("[ ]", "[x]") + decided;
    s.write("projects/port.md", &work("The port", "project", "active", "finish [[n-abc126]]", &body));
    let mine = ["they-wait", "pat-doe"];
    s.tasks(&json!([promised("aaaaaaaa", "Do as [[2026-12-02-n-abc123]] settled", &mine, "n-abc124")]));
    s.resolved(&json!([finished("bbbbbbbb", "Did as [[n-abc123]] settled", &mine, "n-abc124", "2026-12-08")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let told = |answer: &Value| since_of(&Sheet(answer["page"]["laid"]["sheet"].clone()));
    let by_sea = "Decided 5 December: By sea, says Pat Doe";
    let pays = "Decided 5 December: Pay Pat more, from ";
    for (sid, of_pat, leaves) in [(LEADS, false, &["Pay Pat", "settled", "private page"][..]), (ONE, true, &[])] {
        let path = path_of_meeting(sid, "2026-12-16");
        s.write(&path, &of_series(sid, "2026-12-16", "planned", BLANK));
        hides(&mut app, false);
        let whole = since_of(&Sheet(app.sheet(&path)));
        hides(&mut app, true);
        let answer = alone(&mut app, &path, "&since=true&between=true");
        let hidden = told(&answer);
        for lines in [&whole, &hidden] {
            assert!(lines[0].starts_with("The port | Active | Reached: Sail | Decided"), "{path}: {lines:?}");
            assert!(lines[0].ends_with(by_sea), "{path}: {lines:?}");
            assert_eq!(lines[0].contains(pays), of_pat, "{path}: {lines:?}");
            assert_eq!(lines.len(), if of_pat { 2 } else { 1 }, "{path}: {lines:?}");
        }
        for word in ["Read ", "says —", "As ", "finish", "n-abc126"].iter().chain(leaves) {
            let talking = answer["page"]["laid"]["sheet"]["talking"].to_string();
            assert!(!talking.contains(word), "{path} tells {word:?}: {talking}");
        }
    }
}
