use pinax_spec::changing::{FROM_ELSEWHERE, beside_the_tasks, state};
use pinax_spec::tasks_shown::{
    BELLS, BERTH, CREW, DOCK, EVIDENCE, JUDGED, KEYS, LEASE, MINE, NOTES, OLD, PAT, PRAISED, REVIEW, SAILS, SERIES,
    YARD, YEAR, all, id, open, pages, short, some_of_each, stocked, text,
};
use pinax_spec::workload::project;
use pinax_spec::{Asking, Sandbox, TASKS, path_of_meeting, series_page};
use serde_json::{Value, json};

const PRIVATE: [&str; 4] = [JUDGED, PRAISED, REVIEW, EVIDENCE];

const LIST: &str = "/api/list?of=tasks";

const TASK: &str = "/api/task";

const UNDOES: &str = "/api/undo";

fn list(of: &Value) -> &[Value] {
    of.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn row(of: &Value) -> String {
    let settles = text(&of["settles"]["name"]).map(|name| format!("[{name}]"));
    let parts = [text(&of["title"]), text(&of["line"]), text(&of["at"]["said"]), settles];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" | ")
}

fn rows(of: &Value) -> Vec<String> {
    list(&of["rows"]).iter().map(row).collect()
}

type Groups = Vec<(String, Vec<String>)>;

fn groups(of: &Value) -> Groups {
    list(&of["groups"]).iter().map(|group| (text(&group["name"]).expect("a name"), rows(group))).collect()
}

fn grouped(groups: &[(&str, &[&str])]) -> Groups {
    groups.iter().map(|(name, rows)| ((*name).to_owned(), rows.iter().map(|row| (*row).to_owned()).collect())).collect()
}

fn listed(app: &mut Asking) -> Value {
    let answer = app.get(LIST);
    assert!(answer["tasks"].is_object(), "no list of tasks: {answer}");
    answer["tasks"].clone()
}

fn counted(app: &mut Asking) -> Value {
    let side = app.get("/api/side");
    list(&side["lists"]).iter().find(|entry| entry["list"] == "tasks").expect("an entry for the tasks")["count"].clone()
}

fn shown(app: &mut Asking, uuid: &str) -> Value {
    let answer = app.get(&format!("{TASK}?id={uuid}"));
    assert!(answer["task"].is_object(), "{uuid} is shown as no task: {answer}");
    answer["task"].clone()
}

#[test]
fn ac184a_every_open_task_is_once_in_the_first_group_that_takes_it_with_whom_it_is_with_its_page_and_its_time() {
    let s = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let side = app.get("/api/side");
    let names: Vec<&str> = list(&side["lists"]).iter().filter_map(|entry| entry["name"].as_str()).collect();
    assert_eq!(names, ["Goals", "Projects", "Tasks", "Areas", "People", "Meetings", "Reviews", "Other pages"]);
    assert_eq!(counted(&mut app), 15);
    let tasks = listed(&mut app);
    assert_eq!((&tasks["title"], &tasks["open"]["count"]), (&json!("Tasks"), &json!(15)));
    let want = grouped(&[
        (
            "Late",
            &[
                "Renew the lease | 4 days late | [Done]",
                "Return the keys | From Pat Doe | 2 days late | [Got it]",
                "Write the plan | To Pat Doe | Owed for 19 days | [Sent]",
                "Send the notes | To Pat Doe, from your 1:1 on 2 December | Owed for 7 days | [Sent]",
            ],
        ),
        (
            "With a date",
            &["Pay the pilot | To Pat Doe | Due 9 December | [Sent]", "Book the train | Due 20 December | [Done]"],
        ),
        (
            "You owe",
            &[
                "Lend the drill | To Sam Roe, for Berth data feed | Owed for 2 days | [Sent]",
                "Both ways | To Pat Doe | Owed for 1 day | [Sent]",
                "Thank them | Owed for 1 day | [Sent]",
            ],
        ),
        ("You wait for", &["Get the crane | From Pat Doe | For 38 days | [Got it]"]),
        (
            "Everything else",
            &[
                "Ask about sails | With Pat Doe | Open for 8 days | [Done]",
                "Buy the rope | Open for 6 days | [Done]",
                "Speak of the year | With Pat Doe | Open for 5 days | [Done]",
                "Tell the crew | With Pat Doe | Open for 4 days | [Done]",
                "Oil the gate | For A dock that lasts | Added today | [Done]",
            ],
        ),
    ]);
    assert_eq!(groups(&tasks["open"]), want);
    let presses: Vec<&Value> =
        list(&tasks["open"]["groups"]).iter().map(|group| &group["rows"][0]["at"]["presses"]).collect();
    assert_eq!(presses, ["late", "nothing", "nothing", "nothing", "nothing"]);
    assert_eq!(list(&tasks["open"]["groups"][0]["rows"])[3]["at"]["presses"], "late", "owed too long is red too");
    for private in PRIVATE {
        assert!(!tasks.to_string().contains(private), "{private} is named: {tasks}");
    }
    s.tasks(&all([
        open(1, "Late since", &MINE, "2026-12-08").due("2026-12-07"),
        open(2, "Far off", &MINE, "2026-11-20").due("2027-01-05"),
        open(3, "Nearer", &MINE, "2026-11-25").due("2026-12-30"),
        open(4, "The older", &MINE, "2026-11-10"),
        open(5, "The oldest", &MINE, "2026-11-01"),
    ]));
    let late = groups(&listed(&mut app)["open"]);
    let titles: Vec<&str> = late[0].1.iter().filter_map(|row| row.split(" | ").next()).collect();
    assert_eq!((late.len(), late[0].0.as_str()), (1, "Late"));
    assert_eq!(titles, ["Late since", "Nearer", "Far off", "The oldest", "The older"], "by date, then the oldest");
}

#[test]
fn ac234b_a_task_named_on_a_meeting_with_more_than_one_person_names_the_meeting_and_never_says_your_1_1() {
    let s = stocked();
    let meeting = path_of_meeting(SERIES, "2026-12-02");
    s.write(&meeting, &s.read(&meeting).replace("title: 1:1 with Pat — 2026-12-02", "title: The leads that day"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (with, line, from) in [
        (&["pat-doe"][..], "your 1:1 on 2 December", "Your 1:1 on 2 December"),
        (&["pat-doe", "sam-roe"], "The leads that day", "The leads that day"),
        (&["pat-doe", "kim-lund"], "The leads that day", "The leads that day"),
        (&["kim-lund", "lee-marsh"], "The leads that day", "The leads that day"),
    ] {
        s.write(&format!("resources/{SERIES}.md"), &series_page("Pat and me", with, ""));
        let late = groups(&listed(&mut app)["open"])[0].1.clone();
        let row = format!("Send the notes | To Pat Doe, from {line} | Owed for 7 days | [Sent]");
        assert!(late.contains(&row), "{with:?}: {late:?}");
        assert_eq!(shown(&mut app, &id(3))["from"]["title"], from, "{with:?}");
        let day = app.get("/api/day").to_string();
        assert!(day.contains(&format!("from {line}")), "{with:?}, on the day: {day}");
    }
}

#[test]
fn ac184b_finished_tasks_are_by_month_the_latest_first_and_an_empty_or_shut_list_says_why() {
    let s = pages();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let nothing = |app: &mut Asking| {
        let tasks = listed(app);
        ["open", "finished"].map(|side| tasks[side]["nothing"].as_str().unwrap_or_default().to_owned())
    };
    assert_eq!(nothing(&mut app), ["No tasks here yet", "No tasks here yet"]);
    assert_eq!(counted(&mut app), 0);

    s.resolved(&all([
        open(30, "The first of the month", &[], "2026-11-20").finished("2026-12-01T08:00:00Z"),
        open(31, "The last of it", &MINE, "2026-11-20").finished("2026-12-08T08:00:00Z").with("project", "berth"),
        open(32, "In between", &[], "2026-11-20").finished("2026-12-04T08:00:00Z").due("2026-12-02"),
        open(33, "A month before", &[], "2026-11-01").finished("2026-11-30T08:00:00Z"),
        open(34, "A year before", &[], "2025-11-01").finished("2025-12-05T08:00:00Z"),
        open(35, "Of the review", &[], "2025-11-01").finished("2025-12-04T08:00:00Z").with("project", REVIEW),
        open(36, "Later that day", &[], "2026-11-01").finished("2026-12-04T17:00:00Z"),
        open(29, "Last that day", &[], "2026-10-01").finished("2026-12-04T19:30:00+01:00"),
    ]));
    let tasks = listed(&mut app);
    assert_eq!((&tasks["open"]["count"], &tasks["finished"]["count"]), (&json!(0), &json!(8)));
    let want = grouped(&[
        (
            "December 2026",
            &[
                "The last of it | To Pat Doe, for Berth data feed | 8 December",
                "Last that day | 4 December",
                "Later that day | 4 December",
                "In between | 4 December",
                "The first of the month | 1 December",
            ],
        ),
        ("November 2026", &["A month before | 30 November"]),
        ("December 2025", &["A year before | 5 December 2025", "Of the review | 4 December 2025"]),
    ]);
    assert_eq!(groups(&tasks["finished"]), want);
    assert_eq!(nothing(&mut app), ["No task is open.", ""]);
    s.tasks(&all([open(1, LEASE, &[], "2026-12-01")]));
    s.resolved(&json!([]));
    assert_eq!(nothing(&mut app), ["", "No task is finished yet."]);

    s.unreadable_task();
    let day = app.get("/api/day");
    let says = list(&day["day"]["about"]["said"])
        .iter()
        .filter_map(|line| line["text"].as_str())
        .find(|said| said.contains("tasks"));
    let says = says.expect("why the day has no tasks").to_owned();
    assert_eq!(listed(&mut app)["unread"], json!(says), "in the words the day has");
    assert_eq!(counted(&mut app), Value::Null);
    cannot_be_read(&mut app, &id(1), says.trim_end_matches('.'));
    s.readable_again();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(listed(&mut app)["unread"], "tasks off: local.toml — set tasks.enabled = true in local.toml");
    assert_eq!(counted(&mut app), Value::Null);
    cannot_be_read(&mut app, &id(1), "tasks off: local.toml — set tasks.enabled = true in local.toml");
}

#[track_caller]
fn cannot_be_read(app: &mut Asking, uuid: &str, why: &str) {
    let screen = &app.get(&format!("{TASK}?id={uuid}"))["unreadable"];
    assert_eq!(screen["title"], "This task cannot be read");
    assert!(screen.to_string().contains(&json!(why).to_string()), "why, and no stop after a command: {screen}");
}

fn named(of: &Value) -> Vec<String> {
    list(of).iter().map(|page| text(&page["title"]).expect("a title")).collect()
}

fn also(task: &Value) -> Vec<String> {
    let row = |of: &Value| [&of["title"], &of["said"]].map(|of| text(of).expect("a text")).join(" | ");
    list(&task["also"]["rows"]).iter().map(row).collect()
}

fn told(task: &Value) -> Vec<String> {
    let with = &task["with"];
    let whom = with
        .is_object()
        .then(|| format!("{} {}", with["says"].as_str().expect("a word"), named(&with["people"]).join(", ")));
    let part = |name: &str, of: &Value| text(of).map(|of| format!("{name}: {of}"));
    let mut told = vec![format!("above: {}", named(&task["above"]).join(" / "))];
    told.extend(whom);
    told.extend(text(&task["at"]["said"]));
    told.extend(text(&task["due"]));
    told.extend(part("button", &task["settles"]["name"]));
    told.extend(part("added", &task["added"]));
    told.extend(part("for", &task["under"]["title"]));
    told.extend(part("from", &task["from"]["title"]));
    told.extend(part("also", &task["also"]["name"]));
    told.extend(also(task));
    told
}

#[test]
fn ac184d_a_task_s_screen_says_what_it_is_for_whom_it_is_with_how_long_and_what_else_is_open_there() {
    let s = stocked();
    s.resolved(&all([open(40, "Paid the toll", &MINE, "2026-11-20")
        .finished("2026-12-08T08:00:00Z")
        .due("2026-12-01")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let with_pat = [
        "Get the crane | Waiting for 38 days",
        "Write the plan | Owed for 19 days",
        "Ask about sails | Open for 8 days",
        "Send the notes | Owed for 7 days",
        "Return the keys | Waiting for 3 days",
        "Pay the pilot | Owed for 2 days",
        "Both ways | Owed for 1 day",
    ];
    let others = |but: &str| -> Vec<String> {
        let kept = with_pat.iter().filter(|row| !row.starts_with(but)).map(|row| (*row).to_owned());
        ["also: Also between you and Pat".to_owned()].into_iter().chain(kept).collect()
    };
    let cases: [(u32, &[&str], Vec<String>); 8] = [
        (
            3,
            &[
                "above: Kestrel Legal / Pat Doe",
                "You owe it to Pat Doe",
                "Owed for 7 days, too long",
                "button: Sent",
                "added: 2 December",
                "from: Your 1:1 on 2 December",
            ],
            others(NOTES),
        ),
        (
            2,
            &[
                "above: Kestrel Legal / Pat Doe",
                "You wait for it from Pat Doe",
                "Waiting for 3 days",
                "Due 7 December",
                "button: Got it",
                "added: 6 December",
            ],
            others(KEYS),
        ),
        (
            8,
            &[
                "above: Kestrel Legal / Pat Doe",
                "You owe it to Pat Doe",
                "Owed for 1 day",
                "button: Sent",
                "added: 8 December",
            ],
            others("Both"),
        ),
        (
            7,
            &[
                "above: The yard / A dock that lasts / Berth data feed",
                "You owe it to Sam Roe",
                "Owed for 2 days",
                "button: Sent",
                "added: 7 December",
                "for: Berth data feed",
            ],
            Vec::new(),
        ),
        (
            10,
            &["above: Kestrel Legal / Pat Doe", "With Pat Doe", "Open for 8 days", "button: Done", "added: 1 December"],
            others(SAILS),
        ),
        (11, &["above: ", "Open for 6 days", "button: Done", "added: 3 December"], Vec::new()),
        (
            13,
            &["above: Kestrel Legal / Pat Doe", "With Pat Doe", "Open for 5 days", "button: Done", "added: 4 December"],
            others("-"),
        ),
        (
            40,
            &[
                "above: Kestrel Legal / Pat Doe",
                "You owe it to Pat Doe",
                "Done 8 December",
                "Due 1 December",
                "added: 20 November",
            ],
            others("-"),
        ),
    ];
    for (n, want, others) in cases {
        let task = shown(&mut app, &id(n));
        let want: Vec<String> = want.iter().map(|said| (*said).to_owned()).chain(others).collect();
        assert_eq!(told(&task), want, "{}", task["title"]);
        assert_eq!(task["id"], json!(id(n)));
    }
    assert_eq!(shown(&mut app, &id(3))["at"]["presses"], "late");
    s.tasks(&all([
        open(1, "The first", &[], "2026-12-01").with("project", "berth"),
        open(2, "The second", &["sam-roe"], "2026-12-02").with("project", "berth"),
        open(3, "The third", &[], "2026-12-03").with("project", "berth"),
        open(4, "Of the goal", &[], "2026-12-03").with("project", "dock"),
    ]));
    let alone = told(&shown(&mut app, &id(3)));
    let also = ["also: Also for Berth data feed", "The first | Open for 8 days", "The second | Open for 7 days"];
    assert_eq!(alone[alone.len() - 3..], also, "with nobody, the others of its page");
    for unknown in [id(99), short(&id(1)), id(1)[..8].to_owned(), "..".to_owned()] {
        assert_eq!(app.answer("GET", &format!("{TASK}?id={unknown}"), "").status, 404, "{unknown}");
    }
}

#[test]
fn ac184j_a_review_or_evidence_page_is_named_on_no_screen_of_a_task_nor_offered_and_a_link_to_one_opens_nothing() {
    let s = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let year = shown(&mut app, &id(13));
    let notes = year["notes"].to_string();
    assert_eq!(notes.matches("a private page").count(), 2, "{notes}");
    assert!(notes.contains(BERTH), "another page's link opens it: {notes}");
    for n in [3, 10, 13, 14] {
        let told = shown(&mut app, &id(n)).to_string();
        for private in PRIVATE.iter().chain(&["the talk", "the praise"]) {
            assert!(!told.contains(private), "{private} is named on the screen of {n}: {told}");
        }
    }
    for n in [3, 9, 10] {
        let also = also(&shown(&mut app, &id(n))).join("\n");
        assert!(also.contains("Both ways") && !also.contains(YEAR) && !also.contains(CREW), "{also}");
    }
    let written = [
        format!("[[resources/{REVIEW}.md|the praise]]"),
        format!("[[resources/{REVIEW}.md]]"),
        format!("[[old/{REVIEW}|the praise]]"),
        format!("[[old/{REVIEW} #talk|the praise]]"),
        format!("| a |\n|---|\n| [[{REVIEW}\\|the praise]] |"),
    ];
    for link in written {
        s.tasks(&all([open(22, "Speak of it", &[], "2026-12-05").with("notes", &link)]));
        let notes = shown(&mut app, &id(22))["notes"].to_string();
        assert!(notes.contains("a private page"), "{link}: {notes}");
        assert!(!notes.contains("the praise") && !notes.contains(REVIEW), "{link}: {notes}");
        let beside = open(23, &format!("Read {link}"), &["pat-doe"], "2026-12-05");
        s.tasks(&all([open(22, "Speak of it", &["pat-doe"], "2026-12-05"), beside]));
        assert_eq!(also(&shown(&mut app, &id(22))), Vec::<String>::new(), "{link}");
    }
    let alone = |n: u32, text: &str| open(n, text, &[], "2026-12-05").with("project", REVIEW);
    s.tasks(&all([alone(20, "Speak alone"), alone(21, "Write alone")]));
    for n in [20, 21] {
        let task = shown(&mut app, &id(n));
        assert_eq!(told(&task), ["above: ", "Open for 4 days", "button: Done", "added: 5 December"]);
        for private in PRIVATE {
            assert!(!task.to_string().contains(private), "{private} is named on the screen of {n}: {task}");
        }
    }
    let of_nobody = ["Speak alone | Open for 4 days | [Done]", "Write alone | Open for 4 days | [Done]"];
    assert_eq!(groups(&listed(&mut app)["open"]), grouped(&[("Everything else", &of_nobody)]));
    for words in ["", "private", "praise", "n-abc"] {
        let found = app.post("/api/find", &json!({"words": words, "among": "work"})).to_string();
        for private in PRIVATE {
            assert!(!found.contains(private), "{private} is offered: {found}");
        }
    }
    let judged = json!({"under": {"task": id(11), "page": format!("resources/{REVIEW}.md")}});
    assert!(app.post(TASK, &judged)["stopped"]["said"].is_string(), "no task is put under a review");
}

fn history(s: &Sandbox) -> String {
    s.git(&["log", "--format=%H %s", "--", TASKS]).ok().stdout
}

fn is_one_commit(s: &Sandbox, before: &str, what: &str) {
    let now = history(s);
    let made = now.strip_suffix(before).unwrap_or_else(|| panic!("{what}: the history was written anew: {now}"));
    let subjects: Vec<&str> =
        made.lines().filter_map(|line| line.split_once(' ')).map(|(_, subject)| subject).collect();
    assert_eq!(subjects, ["tasks: 1 file"], "{what}");
}

fn undone(app: &mut Asking, undo: &str) -> String {
    let answer = app.post(UNDOES, &json!({ "undo": undo }));
    answer["made"]["said"].as_str().unwrap_or_else(|| panic!("it was not undone: {answer}")).to_owned()
}

fn asks_for_a_date(task: &str, was: Option<&str>, to: Option<&str>) -> Value {
    json!({"due": {"task": task, "was": was, "to": to}})
}

fn asks_to_be_under(task: &str, page: &str) -> Value {
    json!({"under": {"task": task, "page": page}})
}

#[test]
fn ac184f_a_date_and_a_page_are_set_as_pinax_task_set_does_in_one_commit_undone_until_the_task_changes() {
    let s = stocked();
    let twin = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let store = beside_the_tasks(&s);
    let rope = id(11);
    let cases: [(u32, Value, &[&str], &str, &str); 5] = [
        (
            11,
            asks_for_a_date(&rope, None, Some("2026-12-20")),
            &["--due", "2026-12-20"],
            "Due on 20 December",
            "Undone: “Buy the rope” is without a date again",
        ),
        (
            5,
            asks_for_a_date(&id(5), Some("2026-12-20"), Some("2027-01-02")),
            &["--due", "2027-01-02"],
            "Moved to 2 January 2027",
            "Undone: “Book the train” is due on 20 December again",
        ),
        (
            2,
            asks_for_a_date(&id(2), Some("2026-12-07"), None),
            &["--due", "none"],
            "It has no date any more",
            "Undone: “Return the keys” is due on 7 December again",
        ),
        (
            11,
            asks_to_be_under(&rope, BERTH),
            &["--page", "berth"],
            "“Buy the rope” is now under “Berth data feed”",
            "Undone: “Buy the rope” is under no page again",
        ),
        (
            11,
            asks_to_be_under(&rope, YARD),
            &["--page", "yard"],
            "“Buy the rope” is now under “The yard”",
            "Undone: “Buy the rope” is under no page again",
        ),
    ];
    for (n, asked, set, says, unsays) in cases {
        let (uuid, was, before) = (id(n), s.kept_task(&id(n)), history(&s));
        let answer = app.post(TASK, &asked);
        assert_eq!(answer["made"]["said"], says, "{answer}");
        is_one_commit(&s, &before, says);
        let old = twin.kept_task(&uuid);
        twin.pinax(&[&["task", "set", &uuid][..], set].concat()).ok();
        assert_eq!(s.kept_task(&uuid), twin.kept_task(&uuid), "{says}: as pinax task set");
        twin.tasks(&all(some_of_each()));
        assert_eq!(twin.kept_task(&uuid), old);
        assert_eq!(undone(&mut app, answer["made"]["undo"].as_str().expect("an undo")), unsays);
        assert_eq!(s.kept_task(&uuid), was, "{unsays}");
    }
    assert_eq!(beside_the_tasks(&s), store, "nothing else is written in the store");

    let undo = app.makes(TASK, &asks_for_a_date(&rope, None, Some("2026-12-20")));
    s.pinax(&["task", "set", &rope, "--note", "nine metres"]).ok();
    let before = history(&s);
    app.is_not_undone(&s, &undo, "the notes changed since", &format!("{} changed since", short(&rope)));
    assert_eq!(history(&s), before);
    let stale = app.post(TASK, &asks_for_a_date(&rope, None, Some("2026-12-24")));
    let said =
        stale["stopped"]["said"].as_str().unwrap_or_else(|| panic!("a date that had moved was changed: {stale}"));
    assert!(said.contains("“Buy the rope” is due on 20 December now."), "{said}");
    assert_eq!(app.post(TASK, &asks_for_a_date(&rope, Some("2026-12-20"), Some("2026-12-20"))), "already");
    assert_eq!(history(&s), before);
}

#[test]
fn ac184f_a_task_can_be_put_under_an_open_project_initiative_goal_or_area_and_nothing_else() {
    let s = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let found = app.post("/api/find", &json!({"words": "", "among": "work"}));
    let mut offered = named(&found["rows"]);
    offered.sort();
    assert_eq!(offered, ["A dock that lasts", "Berth data feed", "The bells", "The yard"]);
    let before = history(&s);
    let again = |app: &mut Asking, asked: &Value| app.post(TASK, asked)["stopped"]["said"].as_str().map(str::to_owned);
    for page in [PAT, OLD, "resources/kestrel.md", "projects/none.md", "../out.md"] {
        assert!(again(&mut app, &asks_to_be_under(&id(11), page)).is_some(), "{page}");
        let new = json!({"added": {"text": "Go", "under": page, "due": null}});
        assert!(again(&mut app, &new).is_some(), "a new one under {page}");
    }
    for n in [7, 10, 13] {
        let said = again(&mut app, &asks_to_be_under(&id(n), BERTH));
        assert!(said.is_some(), "one with a person or a page is put under none here: {n}");
    }
    assert_eq!(history(&s), before);
    let unfiled = |app: &mut Asking, n: u32| shown(app, &id(n))["unfiled"].clone();
    let told = [11, 5, 7, 10, 12, 13].map(|n| unfiled(&mut app, n));
    assert_eq!(told, [true, true, false, false, false, false].map(Value::from));
}

#[test]
fn ac184g_a_new_task_is_what_pinax_task_add_adds_and_its_undo_takes_it_away_until_it_changes() {
    let s = pages();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let store = beside_the_tasks(&s);
    let text = "  Ask \"Ines\": two  people";
    let plain = json!({"added": {"text": text, "under": null, "due": null}});
    let answer = app.post(TASK, &plain);
    assert_eq!(answer["made"]["said"], format!("Task added: {text}"), "{answer}");
    let at = answer["made"]["path"].as_str().expect("where it opens").to_owned();
    let uuid = at.strip_prefix("tasks/").unwrap_or_else(|| panic!("{at} is no task's")).to_owned();
    is_one_commit(&s, "", "the first task");
    let twin = pages();
    twin.pinax(&["task", "add", text]).ok();
    assert_eq!(s.kept_task(&uuid), twin.kept_task(&uuid), "as pinax task add");
    let whole = json!({"added": {"text": "Go to Sète", "under": BERTH, "due": "2026-12-20"}});
    let before = history(&s);
    let answer = app.post(TASK, &whole);
    is_one_commit(&s, &before, "with a page and a date");
    let made = answer["made"]["path"].as_str().expect("where it opens").replace("tasks/", "");
    twin.pinax(&["task", "add", "Go to Sète", "--page", "berth", "--due", "2026-12-20"]).ok();
    assert_eq!(s.kept_task(&made), twin.kept_task(&made), "as pinax task add");
    assert_eq!(beside_the_tasks(&s), store, "nothing else is written in the store");

    let undo = answer["made"]["undo"].as_str().expect("an undo").to_owned();
    let before = history(&s);
    assert_eq!(undone(&mut app, &undo), "Undone: “Go to Sète” is taken away again");
    is_one_commit(&s, &before, "taken away");
    s.pinax(&["task", "show", &made]).code(1);
    assert!(s.task_is_open(&uuid), "the other one stays");
    for (text, meanwhile) in [("Go on", &["set", "--due", "today"][..]), ("Go back", &["done"])] {
        let undo = app.makes(TASK, &json!({"added": {"text": text, "under": null, "due": null}}));
        let made = listed_id(&mut app, text);
        s.pinax(&[&["task", meanwhile[0], &made][..], &meanwhile[1..]].concat()).ok();
        app.is_not_undone(&s, &undo, text, &format!("{} changed since", short(&made)));
        s.pinax(&["task", "show", &made]).ok();
    }

    s.write("projects/Crane.md", &project("The crane", &[]));
    let before = history(&s);
    for (text, under, says) in [
        ("One\nTwo", Value::Null, "a task's text is one line, and not empty"),
        ("  ", Value::Null, "a task's text is one line, and not empty"),
        (
            "Lift it",
            json!("projects/Crane.md"),
            "projects/Crane.md: a task cannot be tied to a page whose name has capitals",
        ),
    ] {
        let answer = app.post(TASK, &json!({"added": {"text": text, "under": under, "due": null}}));
        assert_eq!(answer["stopped"]["said"], says, "{answer}");
    }
    assert_eq!(history(&s), before);
}

fn listed_id(app: &mut Asking, title: &str) -> String {
    let tasks = listed(app);
    let mut rows = list(&tasks["open"]["groups"]).iter().flat_map(|group| list(&group["rows"]));
    let row = rows.find(|row| row["title"] == title).unwrap_or_else(|| panic!("no {title} in {tasks}"));
    row["path"].as_str().and_then(|path| path.strip_prefix("tasks/")).expect("where it opens").to_owned()
}

#[test]
fn ac184d_ac184e_a_task_is_finished_undone_and_opened_again_as_pinax_task_does() {
    let s = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let notes = id(3);
    let was = s.kept_task(&notes);
    let answer = app.post(TASK, &json!({ "done": notes }));
    assert_eq!(answer["made"]["said"], "Sent: Send the notes");
    let finished = shown(&mut app, &notes);
    assert_eq!((&finished["at"]["said"], &finished["settles"]), (&json!("Done 9 December"), &Value::Null));
    assert_eq!(
        undone(&mut app, answer["made"]["undo"].as_str().expect("an undo")),
        "Undone: “Send the notes” is open again"
    );
    assert_eq!(s.kept_task(&notes), was);
    app.makes(TASK, &json!({ "done": notes }));
    let before = history(&s);
    assert_eq!(app.post(TASK, &json!({ "reopened": notes }))["made"]["said"], "“Send the notes” is open again");
    is_one_commit(&s, &before, "opened again");
    assert_eq!(s.kept_task(&notes), was);
    assert_eq!(app.post(TASK, &json!({ "reopened": notes })), "already");
}

#[test]
fn ac184k_a_request_names_a_whole_permanent_id_and_one_change_and_is_refused_without_the_token_or_from_elsewhere() {
    let s = stocked();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (rope, before, was) = (id(11), state(&s), history(&s));
    let changes = [
        json!({ "done": rope }),
        json!({ "reopened": rope }),
        asks_for_a_date(&rope, None, Some("2026-12-20")),
        asks_to_be_under(&rope, BERTH),
        json!({"added": {"text": "Go", "under": null, "due": null}}),
    ];
    for asked in &changes {
        let body = asked.to_string();
        let url = format!("{}{TASK}", web.origin());
        assert_eq!(
            s.client().request_with("POST", &url, &[], &body).expect("an answer").status,
            403,
            "{asked}, no token"
        );
        for header in FROM_ELSEWHERE.into_iter().chain([("host", "evil.example")]) {
            assert_eq!(app.answer_sent_with(header, TASK, &body).status, 403, "{asked}: {header:?}");
        }
    }
    for given in [short(&rope), rope[..8].to_owned(), format!("task:{rope}"), "../rope".to_owned()] {
        for body in changes[..4].iter().map(|asked| asked.to_string().replace(&rope, &given)) {
            let answer = app.answer("POST", TASK, &body);
            assert!(answer.status >= 400 || answer.body.contains("\"stopped\""), "{body}: {}", answer.body);
        }
    }
    for body in [
        json!({"text": {"task": rope, "to": "Another"}}),
        json!({"notes": {"task": rope, "to": "Another"}}),
        json!({"due": {"task": rope, "was": null, "to": "2026-12-20", "text": "Another"}}),
        json!({"due": {"task": rope, "to": "2026-12-20"}}),
        json!({"due": {"task": rope, "was": null, "to": "soon"}}),
        json!({"under": {"task": rope}}),
        json!({"added": {"text": "Go", "under": null, "due": null, "notes": "n"}}),
        json!({"added": {"text": "Go", "under": null, "due": null, "tags": ["a"]}}),
        json!({"added": {"text": "Go"}}),
        json!({"done": rope, "due": {"task": rope, "was": null, "to": null}}),
    ] {
        let status = app.answer("POST", TASK, &body.to_string()).status;
        assert!((400..500).contains(&status), "{body}: {status}");
    }
    assert_eq!((state(&s), history(&s)), (before, was));
    let beside = beside_the_tasks(&s);
    app.makes(TASK, &changes[2]);
    let due = shown(&mut app, &rope);
    assert_eq!(
        (due["due"].as_str(), beside_the_tasks(&s)),
        (Some("Due 20 December"), beside),
        "asked as the app asks it"
    );
}

#[test]
fn ac184h_an_open_page_has_the_open_tasks_tied_to_it_alone_the_oldest_first_and_without_its_name() {
    let s = stocked();
    let mut tasks = some_of_each();
    tasks.push(open(20, "Paint the crane", &[], "2026-11-29").with("project", "berth"));
    tasks.push(open(21, "Ring them", &[], "2026-12-08").with("project", "yard"));
    tasks.push(open(22, "Of the old", &[], "2026-12-08").with("project", "old"));
    tasks.push(open(23, "Cast it", &[], "2026-12-08").with("project", "bells").due("2026-12-15"));
    s.tasks(&all(tasks));
    s.resolved(&all([open(40, "Dug it", &[], "2026-11-20").finished("2026-12-08T08:00:00Z").with("project", "berth")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (path, want) in [
        (
            BERTH,
            &["Paint the crane | Open for 10 days | [Done]", "Lend the drill | To Sam Roe | Owed for 2 days | [Sent]"]
                [..],
        ),
        (DOCK, &["Oil the gate | Added today | [Done]"]),
        (YARD, &["Ring them | Open for 1 day | [Done]"]),
        (BELLS, &["Cast it | Due 15 December | [Done]"]),
    ] {
        let tasks = app.sheet(path)["tasks"].clone();
        assert_eq!(
            (&tasks["name"], rows(&tasks)),
            (&json!("Tasks"), want.iter().map(|row| (*row).to_owned()).collect()),
            "{path}"
        );
    }
    for none in [OLD, PAT, "resources/kestrel.md"] {
        assert_eq!(app.sheet(none)["tasks"], Value::Null, "{none}");
    }
    s.pinax(&["task", "done", &id(12)]).ok();
    assert_eq!(app.sheet(DOCK)["tasks"], Value::Null, "with none there is no such part");
}
