use std::fs;

use pinax_spec::changing::{
    FOCUSED, FROM_ELSEWHERE, LISTS_WHAT_IS_ASKED, UNDO, answers, done, green_buttons, is_written_in_red, state,
    stopped, tab_to, tint,
};
use pinax_spec::reading::{SHAPES, above, bar, breaks_no_rule, headings, in_order, under};
use pinax_spec::waiting::{Part, Reading, at as part, field, focus_where, items, text_of, the_box, the_date};
use pinax_spec::walking::{step, step_to_nothing};
use pinax_spec::workload::{build_clean_store, page, project};
use pinax_spec::{
    Asking, Client, Sandbox, Serving, TASKS_BRANCH, evidence_page, fm, meeting_with, path_of_meeting, review_page,
    series_page, task,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const DAY: &str = "Wednesday 9 December";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const PAT: &str = "resources/pat-doe.md";

const SAM: &str = "resources/sam-roe.md";

const DOCK: &str = "goals/dock.md";

const BERTH: &str = "projects/berth.md";

const YARD: &str = "areas/yard.md";

const BELLS: &str = "projects/bells.md";

const OLD: &str = "projects/old.md";

const SERIES: &str = "n-abc123";

const REVIEW: &str = "n-abc202";

const EVIDENCE: &str = "n-abc203";

const JUDGED: &str = "Pat told in private";

const PRAISED: &str = "Praise kept apart";

const PRIVATE: [&str; 4] = [JUDGED, PRAISED, REVIEW, EVIDENCE];

const MINE: [&str; 2] = ["they-wait", "pat-doe"];

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const LIST: &str = "/api/list?of=tasks";

const TASK: &str = "/api/task";

const UNDOES: &str = "/api/undo";

const GIVE: &str = "Give it a date";

const PUT: &str = "Put it under a page";

const NEW: &str = "New task";

const SAYS: &str = "What is to be done?";

const NO_NOTES: &str = "Nothing is noted yet.";

const LEASE: &str = "Renew the lease";

const KEYS: &str = "Return the keys";

const NOTES: &str = "Send the notes";

const PLAN: &str = "Write the plan";

const TRAIN: &str = "Book the train";

const DRILL: &str = "Lend the drill";

const CRANE: &str = "Get the crane";

const SAILS: &str = "Ask about sails";

const ROPE: &str = "Buy the rope";

const GATE: &str = "Oil the gate";

const YEAR: &str = "Speak of the year";

const CREW: &str = "Tell the crew";

fn id(n: u32) -> String {
    format!("{n:08x}-1111-4111-8111-111111111111")
}

fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

struct Task(Value);

fn open(n: u32, text: &str, tags: &[&str], created: &str) -> Task {
    let mut task = task(&id(n), n, tags, "");
    task["summary"] = json!(text);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task["priority"] = json!("");
    Task(task)
}

impl Task {
    fn with(mut self, key: &str, value: &str) -> Task {
        self.0[key] = json!(value);
        self
    }

    fn due(self, day: &str) -> Task {
        self.with("due", &format!("{day}T00:00:00Z"))
    }

    fn finished(self, at: &str) -> Task {
        self.with("resolved", at)
    }
}

fn all(tasks: impl IntoIterator<Item = Task>) -> Value {
    tasks.into_iter().map(|task| task.0).collect()
}

fn build_the_pages(s: &Sandbox) {
    build_clean_store(s);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.write("pinax.toml", TAGS);
    s.write("resources/kestrel.md", &fm("Kestrel Legal", "resource", "active", &["org"], ""));
    s.write(PAT, &fm("Pat Doe", "resource", "active", &["person"], "parent: \"[[kestrel]]\"\n"));
    s.write(SAM, &fm("Sam Roe", "resource", "active", &["person"], ""));
    s.write(YARD, &page("The yard", "area", "active", "2026-12-01", &[]));
    s.write(DOCK, &page("A dock that lasts", "goal", "active", "2026-12-01", &[("parent", "[[yard]]")]));
    s.write(BERTH, &project("Berth data feed", &[("parent", "[[dock]]")]));
    s.write(BELLS, &page("The bells", "initiative", "active", "2026-12-01", &[]));
    s.write(OLD, &page("The old quay", "project", "done", "2026-12-01", &[("parent", "[[dock]]")]));
    s.write(&format!("resources/{SERIES}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    let said = format!("Send the notes ({})", short(&id(3)));
    s.write(&path_of_meeting(SERIES, "2026-12-02"), &meeting_with(SERIES, "2026-12-02", "done", &[], &[&said]));
    let review = review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", "");
    s.write(&format!("resources/{REVIEW}.md"), &review.replace("title: Review", &format!("title: {JUDGED}")));
    let line = format!("- 2026-12-05 — told the crew ({})", short(&id(14)));
    let evidence = evidence_page(Some("pat-doe"), &[&line]);
    let evidence = evidence.replace("title: Evidence", &format!("title: {PRAISED}\ndate: 2026-12-05"));
    s.write(&format!("resources/{EVIDENCE}.md"), &evidence);
    s.commit_on("2026-12-02", "the pages");
}

fn pages() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("pages of tasks", build_the_pages);
    s
}

fn some_of_each() -> Vec<Task> {
    let judged =
        format!("Said in [[{REVIEW}|the talk]] and in [the praise](/resources/{EVIDENCE}.md), after [[berth]].");
    vec![
        open(1, LEASE, &[], "2026-12-01").due("2026-12-05"),
        open(2, KEYS, &THEIRS, "2026-12-06").due("2026-12-07"),
        open(3, NOTES, &MINE, "2026-12-02"),
        open(4, PLAN, &MINE, "2026-11-20").due("2027-01-05"),
        open(5, TRAIN, &[], "2026-12-01").due("2026-12-20"),
        open(6, "Pay the pilot", &MINE, "2026-12-07").due("2026-12-09"),
        open(7, DRILL, &["they-wait", "sam-roe"], "2026-12-07").with("project", "berth"),
        open(8, "Both ways", &["they-wait", "i-wait", "pat-doe"], "2026-12-08"),
        open(9, CRANE, &THEIRS, "2026-11-01"),
        open(10, SAILS, &["pat-doe"], "2026-12-01"),
        open(11, ROPE, &[], "2026-12-03"),
        open(12, GATE, &[], "2026-12-09").with("project", "dock"),
        open(13, YEAR, &["pat-doe"], "2026-12-04").with("project", REVIEW).with("notes", &judged),
        open(14, CREW, &["pat-doe"], "2026-12-05"),
        open(15, "Thank them", &["they-wait"], "2026-12-08"),
    ]
}

fn stocked() -> Sandbox {
    let s = pages();
    s.tasks(&all(some_of_each()));
    s
}

fn text(of: &Value) -> Option<String> {
    of.as_str().map(str::to_owned)
}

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
    let says = list(&day["day"]["about"]["said"]).iter().filter_map(Value::as_str).find(|said| said.contains("tasks"));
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
    s.git(&["log", "--format=%H %s", TASKS_BRANCH, "--"]).ok().stdout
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
    let store = state(&s);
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
    assert_eq!(state(&s), store, "nothing is written in the store");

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
    let store = state(&s);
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
    assert_eq!(state(&s), store, "nothing is written in the store");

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
    assert_eq!((state(&s), history(&s)), (before.clone(), was));
    app.makes(TASK, &changes[2]);
    let due = shown(&mut app, &rope);
    assert_eq!((due["due"].as_str(), state(&s)), (Some("Due 20 December"), before), "asked as the app asks it");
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

#[track_caller]
fn starts(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(DAY);
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str, title: &str) {
    client.goto(&format!("{}{path}", web.origin()));
    client.offers("heading", title);
}

#[track_caller]
fn is_at(client: &mut Client, path: &str, title: &str) {
    client.until(&format!("location.pathname === {path:?}"));
    client.offers("heading", title);
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until("document.querySelector('[role=dialog], [role=menu]') === null");
}

#[track_caller]
fn focus_is_on(client: &mut Client, says: &str) {
    client.until(&format!("{FOCUSED} === {says:?}"));
}

#[track_caller]
fn focus_is_in_the_row(client: &mut Client, row: &str) {
    client.until(&format!("document.activeElement.closest('main li')?.textContent.includes({row:?}) === true"));
}

#[track_caller]
fn goes_to(client: &mut Client, says: &str) {
    tab_to(client, &format!("{FOCUSED} === {says:?}"));
}

#[track_caller]
fn enters(client: &mut Client, says: &str) {
    client.press_on(&focus_where(&format!("{FOCUSED} === {says:?}")), "Enter");
}

#[track_caller]
fn goes_to_and_enters(client: &mut Client, js: &str) {
    tab_to(client, js);
    client.press_on(&focus_where(js), "Enter");
}

fn the_words() -> Part {
    part("[role=dialog] input:not([type=date])")
}

fn item(list: &str, nth: usize) -> Reading<Vec<String>> {
    items(list).map(move |rows| rows.get(nth).cloned().unwrap_or_default()).called(format!("its item {nth}"))
}

#[track_caller]
fn opens_the_task(client: &mut Client, among: &str, n: u32) {
    client.until(&format!(
        "(() => {{
            const link = [...document.querySelectorAll({among:?})].find((at) => at.checkVisibility() && at.pathname === {:?});
            link?.click();
            return !!link;
        }})()",
        task_path(n)
    ));
}

const MAIN: &str = "[...document.querySelectorAll('main')].find((at) => at.checkVisibility())";

#[track_caller]
fn left(client: &mut Client, text: &str) {
    client.until(&format!("!{MAIN}.innerText.includes({text:?})"));
}

fn on_the_switch_to(side: &str) -> String {
    format!("document.activeElement.matches('[aria-label=\"Which tasks\"] button') && {FOCUSED}.startsWith({side:?})")
}

#[track_caller]
fn switches_to(client: &mut Client, side: &str) {
    goes_to_and_enters(client, &on_the_switch_to(side));
}

fn tick_of(row: &str) -> String {
    format!(
        "document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes({row:?})"
    )
}

const SWITCH: &str = "[...document.querySelectorAll('main [aria-label=\"Which tasks\"] button')].map((at) => {
    const [, words, count] = at.textContent.match(/^([a-z]+)(\\d+)/i);
    return [`${words} ${count}`, at.getAttribute('aria-current') === 'true' || at.getAttribute('aria-pressed') === 'true'];
})";

const LIST_PATH: &str = "/lists/tasks";

fn task_path(n: u32) -> String {
    format!("/tasks/{}", id(n))
}

fn many_finished() -> Value {
    let of_december = (0..22u32)
        .map(|n| open(50 + n, &format!("Chore {n}"), &[], "2026-11-20").finished(&format!("2026-12-08T08:{n:02}:00Z")));
    all(of_december.chain([open(80, "Older chore", &[], "2026-11-01").finished("2026-11-30T08:00:00Z")]))
}

const TO_SHOW_THE_REST: &str = "document.activeElement.textContent.startsWith('Show ')";

const ON_THE_TITLE: &str = "document.activeElement.matches('h1')";

const ON_THE_MENU_OF_PAGES: &str = "document.activeElement.matches('[role=dialog] button[aria-haspopup]')";

const IN_THE_LIST_OF_PAGES: &str =
    "document.activeElement.matches('input') && document.querySelector('[role=listbox]') !== null";

const OFFERED: &str = "[...document.querySelectorAll('[role=option]')].filter((at) => at.checkVisibility()).map((at) => at.innerText.split('\\n')[0].trim())";

const OPEN_WORK: [&str; 4] = ["A dock that lasts", "Berth data feed", "The bells", "The yard"];

#[track_caller]
fn picks_by_keyboard(client: &mut Client, offered: &[&str], words: &str, title: &str) {
    goes_to_and_enters(client, ON_THE_MENU_OF_PAGES);
    let filter = focus_where(IN_THE_LIST_OF_PAGES);
    client.has_the_focus(&filter);
    client.until(&format!("JSON.stringify(({OFFERED}).toSorted()) === JSON.stringify({offered:?})"));
    client.type_on(&filter, words);
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify([{title:?}])"));
    client.press_on(&filter, "Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&format!(
        "document.querySelector('[role=dialog] button[aria-haspopup]').textContent.includes({title:?})"
    ));
}

#[test]
fn ac184a_ac184b_ac184c_ac184o_the_list_is_narrowed_switched_and_worked_through_by_keyboard() {
    let s = stocked();
    s.resolved(&many_finished());
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "it opens from the side bar, all its groups on one screen", |client| {
        starts(client, &web, SHAPES[0]);
        client.follow("Tasks 15");
        is_at(client, LIST_PATH, "Tasks");
        in_order(
            client,
            &[
                "Tasks",
                NEW,
                "Late",
                "4",
                "With a date",
                "2",
                "You owe",
                "3",
                "You wait for",
                "1",
                "Everything else",
                "5",
            ],
        );
        client.has(SWITCH, json!([["Open 15", true], ["Finished 23", false]]));
        client.lists(
            "You owe",
            &[
                &[DRILL, "To Sam Roe, for Berth data feed", "Owed for 2 days"],
                &["Both ways", "To Pat Doe", "Owed for 1 day"],
                &["Thank them", "Owed for 1 day"],
            ],
        );
        client.has(item("Late", 0), [LEASE, "4 days late"]);
        client.has(item("Everything else", 1), [ROPE, "Open for 6 days"]);
        for (words, is_red) in [("4 days late", true), ("Owed for 7 days", true), ("Open for 6 days", false)] {
            client.has(is_written_in_red(words), is_red);
        }
        breaks_no_rule(client, "the open tasks", SHAPES[0]);
    });
    step(client, "words typed leave the rows that hold them, and the counts whole", |client| {
        client.fill("Narrow down", "the ro");
        left(client, LEASE);
        client.shows(ROPE);
        client.has(SWITCH, json!([["Open 15", true], ["Finished 23", false]]));
        client.fill("Narrow down", "nowhere");
        client.shows("No title here holds those words.");
        client.fill("Narrow down", "");
        client.shows(LEASE);
    });
    step(client, "the finished are by month, twenty at once, with no button", |client| {
        switches_to(client, "Finished");
        client.shows("December 2026");
        in_order(
            client,
            &[
                "December 2026",
                "22",
                "Chore 21",
                "8 December",
                "Chore 2",
                "Show 2 more",
                "November 2026",
                "Older chore",
            ],
        );
        client.has(&format!("{MAIN}.querySelectorAll('ul[aria-labelledby] button').length"), 0);
        breaks_no_rule(client, "the finished tasks", SHAPES[0]);
        goes_to_and_enters(client, TO_SHOW_THE_REST);
        client.shows("Chore 0");
        client.fill("Narrow down", "older");
        left(client, "Chore 21");
        client.shows("Older chore");
        client.fill("Narrow down", "");
    });
    step(client, "one finished by its tick leaves, and the focus goes to the next, then back", |client| {
        switches_to(client, "Open");
        client.shows(LEASE);
        goes_to_and_enters(client, &tick_of(LEASE));
        done(client, "Done: Renew the lease");
        focus_is_in_the_row(client, KEYS);
        client.until(&format!("{MAIN}.textContent.includes('Finished')"));
        client.has(SWITCH, json!([["Open 14", true], ["Finished 24", false]]));
        goes_to(client, UNDO);
        enters(client, UNDO);
        answers(client, "Undone");
        focus_is_in_the_row(client, LEASE);
    });
    step(client, "from the last of a group it goes to the one before, and from the only one to the title", |client| {
        goes_to_and_enters(client, &tick_of("Thank them"));
        done(client, "Sent: Thank them");
        focus_is_in_the_row(client, "Both ways");
        for (row, says) in [(TRAIN, "Done: Book the train"), ("Pay the pilot", "Sent: Pay the pilot")] {
            goes_to_and_enters(client, &tick_of(row));
            done(client, says);
        }
        client.gone("With a date");
        client.until(ON_THE_TITLE);
    });
    step(client, "a change made elsewhere shows", |client| {
        s.pinax(&["task", "done", &id(9)]).ok();
        left(client, CRANE);
        client.gone("You wait for");
    });
    step(client, "a row opens the task", |client| {
        goes_to_and_enters(
            client,
            "document.activeElement.matches('main li a') && document.activeElement.textContent.includes('Buy the rope')",
        );
        is_at(client, &task_path(11), ROPE);
        client.back();
        is_at(client, LIST_PATH, "Tasks");
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, LIST_PATH, "Tasks");
        client.shows("Everything else");
        breaks_no_rule(client, "the open tasks", SHAPES[1]);
        switches_to(client, "Finished");
        client.shows("December 2026");
        breaks_no_rule(client, "the finished tasks", SHAPES[1]);
        client.press_on(&focus_where(&on_the_switch_to("Finished")), "Shift+Tab");
        client.press_on(&focus_where(&on_the_switch_to("Open")), "Enter");
        client.shows("Everything else");
    });
    step(client, "with the tasks off it says why", |client| {
        s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
        client.reload();
        client.shows("tasks off: local.toml — set tasks.enabled = true in local.toml");
        #[expect(
            clippy::disallowed_methods,
            reason = "the list says why it has no task, and would have had them in its place"
        )]
        let text = client.text();
        assert!(!text.contains(NOTES), "{text}");
    });
}

#[test]
fn ac184c_a_task_opens_from_the_day_a_person_a_meeting_and_a_page_and_an_unknown_one_is_no_page() {
    let s = stocked();
    let today = path_of_meeting(SERIES, "2026-12-16");
    s.write(&today, &meeting_with(SERIES, "2026-12-16", "planned", &["The rota"], &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let opens = |client: &mut Client, from: &str, title: &str, n: u32| {
        at(client, &web, from, title);
        opens_the_task(client, "main a", n);
    };

    step(client, "from the day, its sheet and what is coming up", |client| {
        starts(client, &web, SHAPES[0]);
        opens(client, "/", DAY, 1);
        is_at(client, &task_path(1), LEASE);
        at(client, &web, "/", DAY);
        opens_the_task(client, "ul[aria-label=\"Coming up\"] a", 5);
        is_at(client, &task_path(5), TRAIN);
    });
    step(client, "from what is between a person and me, and the meeting it came from is a link", |client| {
        opens(client, &format!("/{PAT}"), "Pat Doe", 3);
        is_at(client, &task_path(3), NOTES);
        client.follow("Your 1:1 on 2 December");
        client.until(&format!("location.pathname === '/{}'", path_of_meeting(SERIES, "2026-12-02")));
    });
    step(client, "from a meeting", |client| {
        opens(client, &format!("/{today}"), "1:1 with Pat", 3);
        is_at(client, &task_path(3), NOTES);
    });
    step(client, "from a page's own", |client| {
        opens(client, &format!("/{BERTH}"), "Berth data feed", 7);
        is_at(client, &task_path(7), DRILL);
        client.follow("A dock that lasts");
        is_at(client, &format!("/{DOCK}"), "A dock that lasts");
    });
    step_to_nothing(client, "an id no task has is no page", |client| {
        at(client, &web, &task_path(99), "There is no page here");
    });
}

const BUTTONS: &str = "[...document.querySelectorAll('main header button')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

#[test]
fn ac184d_ac184e_ac184f_ac184o_a_task_is_read_dated_put_under_a_page_and_finished_on_its_screen() {
    let s = stocked();
    let mut rows = some_of_each();
    rows[2] =
        open(3, NOTES, &MINE, "2026-12-02").with("notes", "Two things:\n\n- the **rota**\n- the route, in [[berth]]\n");
    s.tasks(&all(rows));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a promise says whose it is, how long, and what else is between us", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, &task_path(3), NOTES);
        client.has(above(), json!([["Kestrel Legal", "/resources/kestrel.md"], ["Pat Doe", format!("/{PAT}")]]));
        client.shows("You owe it to");
        client.shows("Owed for 7 days, too long");
        client.has(under("Notes"), ["Two things:", "the", "rota", "the route, in", "Berth data feed"]);
        client.has(headings(), ["Notes", "Details", "Also between you and Pat"]);
        client.has(green_buttons(), ["Sent"]);
        breaks_no_rule(client, "a promise", SHAPES[0]);
        client.has(
            "document.querySelector('[aria-label=\"Lists\"] [aria-current=page]')?.textContent.includes('Tasks')",
            true,
        );
    });
    step(client, "one with nobody and nothing to say", |client| {
        at(client, &web, &task_path(11), ROPE);
        client.shows("Open for 6 days");
        client.shows(NO_NOTES);
        client.has(above(), json!([]));
        client.has(green_buttons(), ["Done"]);
        breaks_no_rule(client, "a task of nobody's", SHAPES[0]);
    });
    step(client, "it is given a date by keyboard, and the focus comes back", |client| {
        goes_to(client, GIVE);
        enters(client, GIVE);
        client.offers("dialog", GIVE);
        client.has_the_focus(&the_date());
        breaks_no_rule(client, "its date's box", SHAPES[0]);
        client.press_on(&the_date(), "Escape");
        no_dialog(client);
        enters(client, GIVE);
        client.shows("Wed 16 December");
        client.click("In a week");
        done(client, "Due on 16 December");
        focus_is_on(client, "Due 16 December");
    });
    step(client, "its date opens the same box, which moves it and takes it away", |client| {
        enters(client, "Due 16 December");
        client.offers("dialog", "Move the date");
        client.shows("Wed 23 December");
        client.click("A week later");
        done(client, "Moved to 23 December");
        enters(client, "Due 23 December");
        client.offers("dialog", "Move the date");
        client.fill("Another day", "");
        client.press_on(&field("Another day"), "Enter");
        done(client, "It has no date any more");
        focus_is_on(client, GIVE);
    });
    step(client, "and is put under a page, one of the open ones", |client| {
        goes_to(client, PUT);
        enters(client, PUT);
        client.offers("dialog", PUT);
        client.offers("button", "Under Pick a page");
        breaks_no_rule(client, "the box of its page", SHAPES[0]);
        client.press_on(&the_box(), "Escape");
        no_dialog(client);
        enters(client, PUT);
        picks_by_keyboard(client, &OPEN_WORK, "berth", "Berth data feed");
        goes_to(client, "Save");
        enters(client, "Save");
        done(client, "“Buy the rope” is now under “Berth data feed”");
        client.gone(PUT);
        focus_is_on(client, GIVE);
        client.until(&format!("[...document.querySelectorAll('main a')].some((at) => at.pathname === '/{BERTH}')"));
        assert_eq!(s.kept_task(&id(11))["page"]["path"], BERTH);
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.offers("button", PUT);
    });
    step(client, "finished, it stays, says so and can be opened again alone", |client| {
        goes_to(client, "Done");
        enters(client, "Done");
        done(client, "Done: Buy the rope");
        is_at(client, &task_path(11), ROPE);
        client.shows("Done 9 December");
        client.has(BUTTONS, json!(["Open it again"]));
        client.stands_still();
        client.has(green_buttons(), Vec::<String>::new());
        client.until("document.activeElement !== document.body");
        breaks_no_rule(client, "a finished task", SHAPES[0]);
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.shows("Open for 6 days");
        client.choose("button", "Done");
        client.shows("Done 9 December");
        goes_to(client, "Open it again");
        enters(client, "Open it again");
        done(client, "“Buy the rope” is open again");
        client.until("document.activeElement !== document.body");
        client.offers("button", "Done");
        assert!(s.task_is_open(&id(11)));
    });
    step(client, "it follows what is changed elsewhere", |client| {
        s.pinax(&[
            "task",
            "set",
            &id(11),
            "--text",
            "Buy the blue rope",
            "--note",
            "nine metres of it",
            "--due",
            "2026-12-24",
        ])
        .ok();
        client.offers("heading", "Buy the blue rope");
        client.shows("nine metres of it");
        client.gone(NO_NOTES);
        client.offers("button", "Due 24 December");
    });
    step(client, "what cannot be saved is said in red, and the screen stays as it was", |client| {
        s.git(&["config", "commit.gpgsign", "true"]).ok();
        s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
        client.choose("button", "Done");
        stopped(client, &["Your tasks could not be saved.", "/nonexistent/gpg"]);
        client.offers("button", "Done");
        s.git(&["config", "commit.gpgsign", "false"]).ok();
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, &task_path(3), NOTES);
        client.shows("Also between you and Pat");
        breaks_no_rule(client, "a promise", SHAPES[1]);
        client.choose("button", GIVE);
        client.offers("dialog", GIVE);
        breaks_no_rule(client, "its date's box", SHAPES[1]);
        at(client, &web, &task_path(11), "Buy the blue rope");
        client.choose("button", PUT);
        client.offers("dialog", PUT);
        breaks_no_rule(client, "the box of its page", SHAPES[1]);
    });
}

#[test]
fn ac184g_ac184o_a_new_task_is_asked_for_in_a_box_that_keeps_its_words_when_it_is_stopped() {
    let s = stocked();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let faded = "[...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Add').matches(':disabled, [aria-disabled=true]')";

    step(client, "its box opens from the list, and Add waits for the words", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, LIST_PATH, "Tasks");
        client.shows(LEASE);
        goes_to(client, NEW);
        enters(client, NEW);
        client.offers("dialog", "A new task");
        in_order(client, &["A new task", SAYS, "Under", "Nothing", "Due", "Cancel", "Add"]);
        client.has_the_focus(&the_words());
        client.has(faded, true);
        breaks_no_rule(client, "the box of a new task", SHAPES[0]);
        client.press_on(&the_words(), "Escape");
        no_dialog(client);
        focus_is_on(client, NEW);
    });
    step(client, "stopped, it says why and keeps the words", |client| {
        enters(client, NEW);
        client.type_on(&the_words(), "Mend the net");
        client.has(faded, false);
        s.git(&["config", "commit.gpgsign", "true"]).ok();
        s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
        client.press_on(&the_words(), "Enter");
        client.until("document.querySelector('[role=dialog]')?.textContent.includes('Your tasks could not be saved.')");
        client.has(tint("Your tasks could not be saved."), "red");
        client.has("document.querySelector('[role=dialog] input:not([type=date])').value", "Mend the net");
        s.git(&["config", "commit.gpgsign", "false"]).ok();
    });
    step(client, "added, its line opens it", |client| {
        picks_by_keyboard(
            client,
            &["A dock that lasts", "Berth data feed", "Nothing", "The bells", "The yard"],
            "yard",
            "The yard",
        );
        client.fill("Due", "2026-12-20");
        client.choose("button", "Add");
        no_dialog(client);
        done(client, "Task added: Mend the net");
        client.until(&format!("{MAIN}.textContent.includes('Mend the net')"));
        focus_is_on(client, NEW);
        client.follow("Task added: Mend the net");
        client.until("location.pathname.startsWith('/tasks/')");
        client.offers("heading", "Mend the net");
        client.shows("Due 20 December");
        client.shows("The yard");
    });
    step_to_nothing(client, "and its undo takes it away", |client| {
        client.choose("button", UNDO);
        answers(client, "Undone: “Mend the net” is taken away again");
        client.shows("There is no page here");
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, LIST_PATH, "Tasks");
        client.choose("button", NEW);
        client.offers("dialog", "A new task");
        breaks_no_rule(client, "the box of a new task", SHAPES[1]);
    });
}

#[test]
fn ac184h_ac184o_a_page_s_tasks_stand_after_the_work_under_it_and_are_finished_there() {
    let s = stocked();
    let mut rows = some_of_each();
    rows.push(open(20, "Paint the crane", &[], "2026-12-01").with("project", "dock"));
    s.tasks(&all(rows));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "in its sheet, with their count, and in the bar of its sections", |client| {
        starts(client, &web, SHAPES[0]);
        at(client, &web, &format!("/{DOCK}"), "A dock that lasts");
        client.shows("Paint the crane");
        in_order(
            client,
            &["The work under it", "Berth data feed", "Tasks", "2", "Paint the crane", "Open for 8 days", GATE],
        );
        client.has(bar(), ["The work under it", "Tasks"]);
        breaks_no_rule(client, "a goal with tasks", SHAPES[0]);
    });
    step(client, "one finished by keyboard leaves, and the last takes the part with it", |client| {
        goes_to_and_enters(client, &tick_of("Paint the crane"));
        done(client, "Done: Paint the crane");
        client.press_on(&focus_where(&tick_of(GATE)), "Enter");
        done(client, "Done: Oil the gate");
        left(client, GATE);
        client.until(ON_THE_TITLE);
        client.waits_for(headings(), "without the tasks", |headings| !headings.iter().any(|held| held == "Tasks"));
    });
    let web = s.serve(&[]);
    step(client, "dark and narrow it breaks no rule either", |client| {
        starts(client, &web, SHAPES[1]);
        at(client, &web, &format!("/{BERTH}"), "Berth data feed");
        client.shows(DRILL);
        breaks_no_rule(client, "a project with tasks", SHAPES[1]);
    });
}

#[test]
fn ac184k_the_words_of_a_task_are_in_no_address_that_is_asked() {
    let s = stocked();
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "opened, dated and finished, the addresses hold its id alone", |client| {
        starts(client, &web, SHAPES[0]);
        client.does(LISTS_WHAT_IS_ASKED);
        client.follow("Tasks 15");
        client.shows(ROPE);
        opens_the_task(client, "main a", 11);
        client.offers("button", "Done");
        client.choose("button", "Done");
        done(client, "Done: Buy the rope");
        let asked = client.waits_for(text_of("asked.join(' ')"), "with its id", |asked| asked.contains(&id(11)));
        assert!(!asked.to_lowercase().contains("rope"), "{asked}");
    });
    assert!(fs::exists(s.tasks_folder().join(format!("done/{}.toml", id(11)))).expect("a look"));
}
