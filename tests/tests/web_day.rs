use std::fs;

use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Reading, items, leaves, page_text, script, the_page};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, broken, fm, golden, meeting_with, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const LATE: &str = "Late";

const SOON: &str = "Soon";

const FOCUS: &str = "In focus";

const TIME: &str = "If there is time";

const GROUPS: [&str; 4] = [LATE, SOON, FOCUS, TIME];

const WAITING: &str = "Waiting and blocked";

const ALSO: &str = "Also open";

const COMING: &str = "Coming up";

const CARRY: &str = "How much you carry";

const ABOUT: &str = "About your store";

const NOTHING: &str = "Nothing needs you today";

const NOT_DUE: &str = "Nothing is late, owed or due soon.";

const ONE_PICK: &str = "[day]\npick_max = 1\nfocus_reserve = 0\n";

const OWED: &str = "[tasks]\nowed_tag = \"they-wait\"\n";

fn quiet() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

fn rows(named: &str) -> Reading<Vec<String>> {
    items(named).map(|rows| rows.iter().map(|leaves| leaves.join(" | ")).collect())
}

fn titles(named: &str) -> Reading<Vec<String>> {
    items(named).map(|rows| rows.iter().map(|leaves| leaves[0].clone()).collect())
}

fn stand_in_order(leaves: &[String], words: &[&str]) -> bool {
    let places: Option<Vec<usize>> = words.iter().map(|word| leaves.iter().position(|leaf| leaf == word)).collect();
    places.is_some_and(|places| places.is_sorted())
}

fn owed(uuid: u32, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), uuid, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn with_milestone(page: String, date: &str, text: &str) -> String {
    format!("{page}\n## Milestones\n\n- [ ] {date} — {text}\n")
}

fn person(s: &Sandbox, slug: &str, name: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(name, "resource", "active", &["person"], ""));
}

fn meets(s: &Sandbox, sid: &str, title: &str, with: &[&str], date: &str, topics: &[&str]) {
    s.series(sid, title, with);
    s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, "planned", topics, &[]));
}

#[track_caller]
fn counted(client: &mut Client, name: &str, count: &str) {
    client.waits_for(leaves(), &format!("with {name} {count}"), |leaves| {
        leaves.windows(2).any(|pair| pair == [name, count])
    });
}

fn grouped(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 2\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nowed_alert_days = 3\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06")]));
    s.write("projects/o3.md", &project("Sign the form", &[("due", "2026-12-07")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-16")]));
    s.write("projects/s2.md", &project("Fix the roof", &[("due", "2026-12-17")]));
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "the outline")]));
    s.write("projects/f2.md", &project("Tune the piano", &[("attention", "focus")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-02"),
        owed(2, "Lend the drill", &["they-wait", "ines"], "2026-12-07"),
    ]));
}

fn meeting_and_dates(s: &Sandbox) {
    s.write("pinax.toml", "[due]\nlead_days = 3\n");
    person(s, "pat-doe", "Pat Doe");
    meets(s, "n-abc123", "1:1 with Pat", &["pat-doe"], "2026-12-09", &[]);
    s.write("projects/d0.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/d3.md", &project("Book the train", &[("due", "2026-12-12")]));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
}

fn told_apart(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 20\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Customs pilot", &[("due", "2026-12-04"), ("next", "sign the agreement")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write(
        "projects/route.md",
        &project("Route planner", &[("attention", "focus"), ("due", "2026-12-30"), ("next", "decide")]),
    );
    s.write("projects/berth.md", &page("Berth data feed", "project", "blocked", "2026-12-01", &[("next", "ask")]));
    s.write("projects/handbook.md", &page("Support handbook", "project", "active", "2026-11-15", &[]));
    s.write(
        "goals/cut.md",
        &with_milestone(
            page("Cut delays", "goal", "active", "2026-12-01", &[]),
            "2026-12-13",
            "First port plans a week",
        ),
    );
    s.write("goals/dutch.md", &page("Speak Dutch", "goal", "active", "2026-10-01", &[]));
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-15\n"));
    meets(
        s,
        "n-abc123",
        "1:1 with Ines",
        &["ines"],
        "2026-12-09",
        &["The winter rota", "The fuel dock", "↩ 2026-12-02#abc123 — The crane"],
    );
    s.write(
        "resources/n-abc123/2026-12-02-n-abc123.md",
        &meeting_with("n-abc123", "2026-12-02", "done", &[], &["Send dstask:00000001 to Ines"]),
    );
    let mut booked = owed(2, "Book a room", &["they-wait", "ines"], "2026-12-07");
    booked["project"] = json!("berth");
    person(s, "sam", "Sam Roe");
    s.write("projects/sign.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/keys.md", &project("Return the keys", &[("due", "2026-12-08")]));
    s.write("projects/far.md", &project("Far works", &[("due", "2027-01-29")]));
    for (path, title, says) in [
        ("resources/2026-12-01-notes", "Harbour notes", "dstask:00000004 and dstask:00000002"),
        ("resources/2026-12-03-kickoff", "Kickoff", "dstask:00000004"),
        ("resources/loose", "Loose ends", "dstask:00000005"),
    ] {
        s.write(&format!("{path}.md"), &(fm(title, "resource", "active", &[], "") + &format!("\nSee {says}.\n")));
    }
    s.tasks(&json!([
        owed(1, "Send the rota", &["they-wait", "ines"], "2026-12-02"),
        booked,
        owed(3, "Two names", &["i-wait", "ines"], "2026-12-04"),
        owed(4, "Lend the drill", &["they-wait", "ines", "sam"], "2026-12-08"),
        owed(5, "Find the photo", &["they-wait", "sam"], "2026-12-07"),
    ]));
}

fn outside(s: &Sandbox) {
    s.write(
        "pinax.toml",
        "[day]\npick_max = 1\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\n",
    );
    person(s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[("due", "2026-12-20")]));
    for (slug, title) in [("b2", "Sweep the yard"), ("b3", "Mend the gate"), ("b4", "Oil the door")] {
        s.write(&format!("projects/{slug}.md"), &page(title, "project", "blocked", "2026-12-01", &[]));
    }
    s.tasks(&json!([
        owed(1, "Get the keys back", &["i-wait", "ines"], "2026-12-07"),
        owed(2, "Swap the drills", &["they-wait", "i-wait", "ines"], "2026-12-08"),
    ]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    s.write("projects/q2.md", &page("Learn to row", "project", "active", "2026-11-01", &[]));
    s.write("projects/p1.md", &page("Build a shed", "project", "planned", "2026-12-01", &[]));
    s.write("projects/p2.md", &page("Archive the maps", "project", "planned", "2026-12-01", &[]));
    s.write(
        "goals/g1.md",
        &page("Cross the Alps", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-03-01")]),
    );
    s.write("projects/u1.md", &project("Sort the photos", &[("due", "2027-02-01")]));
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-19\n"));
    meets(s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-10", &[]);
}

fn coming(s: &Sandbox) {
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    person(s, "ines", "Ines Carvalho");
    s.write(
        "resources/noor.md",
        &fm("Noor Haddad", "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2027-01-05\n"),
    );
    person(s, "ravi", "Ravi Menon");
    meets(s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    meets(s, "n-abc124", "Port managers", &["ines", "ravi"], "2026-12-16", &[]);
    s.series("n-abc125", "Platform leads", &["ines", "ravi"]);
    s.meeting("n-abc125", "2026-12-08");
    s.write(
        "resources/n-abc126.md",
        &fm(
            "Review of Ravi Menon",
            "resource",
            "planned",
            &["perf-review"],
            "due: 2026-12-23\nsubject: \"[[ravi]]\"\n",
        ),
    );
    s.write("projects/a.md", &project("Agree the number", &[("due", "2026-12-30")]));
    s.write("projects/m.md", &with_milestone(project("Route planner", &[]), "2027-01-12", "Port sign-off"));
    s.write(
        "goals/g.md",
        &page("Cut delays", "goal", "active", "2026-12-01", &[("horizon", "half"), ("due", "2027-01-29")]),
    );
    let mut booked = owed(1, "Book a room", &[], "2026-12-07");
    booked["due"] = json!("2027-01-20T10:00:00Z");
    s.tasks(&json!([booked]));
}

fn text(value: &Value) -> Option<&str> {
    value.as_str()
}

fn worded(row: &Value) -> String {
    let flags = list(&row["flags"]).iter().map(|flag| &flag["said"]);
    let words = [&row["title"]].into_iter().chain(flags).chain([&row["line"], &row["at"]["said"]]);
    words.filter_map(text).collect::<Vec<_>>().join(" | ")
}

fn dated(date: &Value) -> String {
    let entries = list(&date["entries"]).iter().flat_map(|entry| [&entry["title"], &entry["line"]]);
    let words = [&date["weekday"], &date["day"], &date["month"]].into_iter().chain(entries);
    words.filter_map(text).collect::<Vec<_>>().join(" | ")
}

fn carried(limit: &Value) -> String {
    [&limit["name"], &limit["said"], &limit["over"]].into_iter().filter_map(text).collect::<Vec<_>>().join(" | ")
}

fn all_groups(day: &Value) -> impl Iterator<Item = &Value> {
    list(&day["groups"]).iter().chain(list(&day["lists"]))
}

fn names(day: &Value) -> Vec<&str> {
    let beside = ["coming", "carry", "about"].map(|part| &day[part]["name"]);
    all_groups(day).map(|group| &group["name"]).chain(beside).filter_map(text).collect()
}

#[track_caller]
fn asked(s: &Sandbox) -> Value {
    let web = s.serve(&[]);
    let answer = web.asked_by(s).get("/api/day");
    assert_eq!(answer["day"]["date"], TODAY, "{answer}");
    answer["day"].clone()
}

enum Says {
    Rows(&'static str, usize, &'static [&'static str]),
    Dates(usize, &'static [&'static str]),
    Under(&'static str),
    Nothing,
    No(&'static [&'static str]),
    Never(&'static str),
}

use Says::{Dates, Never, No, Nothing, Rows, Under};

type OfAStore = (&'static str, fn(&Sandbox), &'static [Says]);

#[track_caller]
fn says(rows: &[OfAStore]) {
    for (name, fills, says) in rows {
        let s = quiet();
        fills(&s);
        let day = asked(&s);
        for said in *says {
            match said {
                Rows(under, shown, rows) => {
                    let group = all_groups(&day).find(|group| group["name"] == *under);
                    let group = group.unwrap_or_else(|| panic!("{name}: no {under} in {day}"));
                    let found: Vec<String> = list(&group["rows"]).iter().map(worded).collect();
                    assert_eq!((found, &group["shown"]), (owned(rows), &json!(shown)), "{name}: {under}");
                }
                Dates(shown, dates) => {
                    let found: Vec<String> = list(&day["coming"]["dates"]).iter().map(dated).collect();
                    assert_eq!((found, &day["coming"]["shown"]), (owned(dates), &json!(shown)), "{name}");
                }
                Under(sentence) => assert_eq!(day["said"], *sentence, "{name}"),
                Nothing => assert_eq!(day["nothing"]["title"], NOTHING, "{name}"),
                No(absent) => {
                    let names = names(&day);
                    assert!(!names.iter().any(|name| absent.contains(name)), "{name}: {absent:?} in {names:?}");
                }
                Never(words) => assert!(!day.to_string().contains(words), "{name}: {words:?} in {day}"),
            }
        }
    }
}

fn owned(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|row| (*row).to_owned()).collect()
}

fn with_due(s: &Sandbox, pages: &[(&str, &str)]) {
    for (title, due) in pages {
        s.write(&format!("projects/{}.md", title.to_lowercase().replace(' ', "-")), &project(title, &[("due", due)]));
    }
}

#[test]
fn ac137a_ac137b_ac137d_each_item_is_under_one_name_in_order_with_its_words_and_how_many_show_at_once() {
    says(&[
        (
            "four groups, two picks",
            grouped,
            &[
                Rows(
                    LATE,
                    2,
                    &[
                        "Renew the lease | 4 days late",
                        "Return the keys | 3 days late",
                        "Sign the form | 2 days late",
                        "Send the notes | To Ines Carvalho | Owed for 7 days",
                    ],
                ),
                Rows(SOON, 1, &["Book the train | Due tomorrow", "Order the shelves | Due in 7 days"]),
                Rows(FOCUS, 1, &["Write the talk | Next: the outline", "Tune the piano"]),
                Rows(TIME, 1, &["Lend the drill | To Ines Carvalho | Owed for 2 days"]),
                Rows(ALSO, 2, &["Learn to sail | Quiet for 24 days", "Fix the roof | Due 17 December"]),
            ],
        ),
        (
            "due tomorrow, with no setting of dates",
            |s| with_due(s, &[("Book the train", "2026-12-10")]),
            &[Rows(SOON, 1, &["Book the train | Due tomorrow"]), No(&[LATE, TIME, WAITING, FOCUS])],
        ),
        (
            "due soon past seven days, and quiet work, picked",
            |s| {
                with_due(s, &[("Fix the roof", "2026-12-17")]);
                s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
            },
            &[Rows(TIME, 2, &["Fix the roof | Due 17 December", "Learn to sail | Quiet for 24 days"])],
        ),
        (
            "in its lead past seven days, picked or not",
            |s| {
                s.write("pinax.toml", &format!("[due]\nlead_days = 14\n{ONE_PICK}"));
                with_due(s, &[("Order the shelves", "2026-12-20"), ("Fix the roof", "2026-12-21")]);
            },
            &[Rows(SOON, 1, &["Order the shelves | Due 20 December", "Fix the roof | Due 21 December"])],
        ),
        (
            "a meeting of today",
            meeting_and_dates,
            &[Rows(
                SOON,
                3,
                &[
                    "1:1 with Pat | Nothing to talk about yet | Today",
                    "Sign the form | Today",
                    "Book the train | Due in 3 days",
                ],
            )],
        ),
        (
            "a meeting of today, an older one never closed",
            an_older_meeting,
            &[
                Rows(SOON, 1, &["Pat and me | Nothing to talk about yet | Today"]),
                Under("One thing is late and you meet Pat today."),
                No(&[COMING]),
            ],
        ),
        (
            "owed or in focus, and due within seven days",
            |s| {
                s.write("pinax.toml", OWED);
                person(s, "ines", "Ines Carvalho");
                let mut notes = owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-08");
                notes["due"] = json!("2026-12-09T12:00:00Z");
                s.tasks(&json!([notes]));
                let fields = [("due", "2026-12-10"), ("attention", "focus"), ("next", "go")];
                s.write("projects/a.md", &project("Paint", &fields));
            },
            &[
                Rows(SOON, 2, &["Paint | Next: go | Due tomorrow", "Send the notes | To Ines Carvalho | Today"]),
                Under("Two things are due within a week."),
            ],
        ),
        (
            "an area in focus that no pick shows",
            |s| {
                s.write("pinax.toml", ONE_PICK);
                with_due(s, &[("Renew the lease", "2026-12-05")]);
                let fields = [("attention", "focus"), ("next", "walk it")];
                s.write("areas/yard.md", &page("The yard", "area", "active", "2026-12-08", &fields));
            },
            &[Rows(FOCUS, 1, &["The yard | Next: walk it"])],
        ),
        (
            "quiet work due beyond what counts as soon",
            |s| {
                s.write("pinax.toml", "[due]\nwindow_days = 3\n");
                s.write("projects/a.md", &page("Alpha", "project", "active", "2026-10-01", &[("due", "2026-12-14")]));
            },
            &[Rows(TIME, 1, &["Alpha | Quiet for 69 days"]), Under(NOT_DUE)],
        ),
        ("no pick", no_pick, &[Nothing, Rows(FOCUS, 1, &["Alpha"]), Never("is below")]),
        (
            "what the sheet does not hold",
            outside,
            &[
                Rows(LATE, 1, &["Renew the lease | 4 days late"]),
                Rows(
                    WAITING,
                    4,
                    &[
                        "Paint the hall | Blocked | Due 20 December",
                        "Sweep the yard | Blocked",
                        "Mend the gate | Blocked",
                        "Oil the door | Blocked",
                        "Get the keys back | From Ines Carvalho | For 2 days",
                    ],
                ),
                Rows(
                    ALSO,
                    4,
                    &[
                        "Learn to row | Quiet for 38 days",
                        "Learn to sail | Quiet for 24 days",
                        "Sort the photos | Due 1 February 2027",
                        "Cross the Alps | Due 1 March 2027",
                        "Archive the maps",
                        "Build a shed",
                    ],
                ),
            ],
        ),
        (
            "by due date",
            |s| {
                with_due(s, &[("Renew the lease", "2026-12-05"), ("Alpha", "2026-12-31"), ("Zed", "2026-12-30")]);
            },
            &[
                Rows(LATE, 1, &["Renew the lease | 4 days late"]),
                Under("One thing is late."),
                Rows(ALSO, 2, &["Zed | Due 30 December", "Alpha | Due 31 December"]),
                Dates(2, &["Wed | 30 | Dec | Zed | Due", "Thu | 31 | Dec | Alpha | Due"]),
            ],
        ),
    ]);
}

#[test]
fn ac184l_a_group_with_no_pick_shows_its_first_item_and_never_a_button_alone() {
    let s = quiet();
    grouped(&s);
    let day = asked(&s);
    let shown: Vec<(&str, u64)> = list(&day["groups"])
        .iter()
        .map(|group| (group["name"].as_str().expect("a name"), group["shown"].as_u64().expect("a count")))
        .collect();
    assert_eq!(shown, [(LATE, 2), (SOON, 1), (FOCUS, 1), (TIME, 1)]);
}

fn an_older_meeting(s: &Sandbox) {
    person(s, "pat", "Pat Doe");
    meets(s, "n-abc123", "Pat and me", &["pat"], "2026-12-08", &[]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
}

fn no_pick(s: &Sandbox) {
    s.write("projects/a.md", &page("Alpha", "project", "active", "2026-12-08", &[("attention", "focus")]));
}

#[test]
fn ac137e_what_has_a_date_and_is_not_in_the_sheet_is_coming_up_each_date_once_and_six_at_once() {
    says(&[
        (
            "what has a date",
            coming,
            &[
                Dates(
                    6,
                    &[
                        "Tue | 15 | Dec | Platform leads | Every week",
                        "Wed | 16 | Dec | Port managers | Every week",
                        "Wed | 23 | Dec | Review of Ravi Menon | Performance review",
                        "Wed | 30 | Dec | Agree the number | Due",
                        "Tue | 5 | Jan | Review of Noor Haddad | Performance review, no page yet",
                        "Tue | 12 | Jan | Port sign-off | Milestone",
                        "Wed | 20 | Jan | Book a room | Task",
                        "Fri | 29 | Jan | Cut delays | Goal",
                    ],
                ),
                Rows(
                    ALSO,
                    3,
                    &["Agree the number | Due 30 December", "Cut delays | Due 29 January 2027", "Route planner"],
                ),
            ],
        ),
        (
            "a date of several",
            |s| {
                s.write("pinax.toml", ONE_PICK);
                with_due(s, &[("Renew the lease", "2026-12-05"), ("Alpha", "2027-01-05"), ("Beta", "2027-01-05")]);
            },
            &[Dates(1, &["Tue | 5 | Jan | Alpha | Due | Beta | Due"])],
        ),
        (
            "a review still to be scheduled today",
            |s| {
                let every_half = "review_cycle: 6m\nreview_anchor: 2026-12-09\n";
                s.write("resources/kim.md", &fm("Kim Berg", "resource", "active", &["person"], every_half));
            },
            &[Dates(1, &["Wed | 9 | Dec | Review of Kim Berg | Performance review, no page yet"])],
        ),
        (
            "a milestone of a page that is not work",
            |s| {
                let notes = fm("Notes", "resource", "active", &[], "");
                s.write("resources/notes.md", &with_milestone(notes, "2026-12-20", "not work"));
            },
            &[Never("not work")],
        ),
        (
            "a review says whose it is",
            |s| {
                person(s, "ravi", "Ravi Menon");
                let fields = "due: 2027-01-30\nsubject: \"[[ravi]]\"\n";
                s.write("resources/winter.md", &fm("Review", "resource", "planned", &["perf-review"], fields));
            },
            &[Dates(1, &["Sat | 30 | Jan | Review of Ravi Menon | Performance review"])],
        ),
    ]);
}

fn meets_ines(s: &Sandbox) {
    person(s, "ines", "Ines Carvalho");
    meets(s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
}

fn two_sams(s: &Sandbox) {
    s.write("pinax.toml", OWED);
    person(s, "sam-roe", "Sam Roe");
    person(s, "sam-hill", "Sam Hill");
    person(s, "ines", "Ines Carvalho");
    s.write("projects/ines.md", &project("Onboard the new hand", &[]));
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-08")]));
    meets(s, "n-abc123", "Berths", &["sam-roe"], "2026-12-09", &[]);
    meets(s, "n-abc124", "Cranes", &["sam-hill"], "2026-12-09", &[]);
}

#[test]
fn ac137c_ac137f_one_sentence_under_the_date_counts_in_words_what_is_late_and_soon_and_names_whom_you_meet() {
    says(&[
        (
            "of each, one or two",
            |s| {
                s.write("pinax.toml", &format!("{OWED}owed_alert_days = 3\n"));
                with_due(
                    s,
                    &[
                        ("Renew the lease", "2026-12-05"),
                        ("Book the train", "2026-12-10"),
                        ("Order the shelves", "2026-12-13"),
                    ],
                );
                meets_ines(s);
                s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-02")]));
            },
            &[Under(
                "One thing is late, one has been owed too long, two are due within a week and you meet Ines today.",
            )],
        ),
        ("nothing", |_| {}, &[Under(NOT_DUE), Nothing]),
        ("a meeting alone", meets_ines, &[Under("You meet Ines today.")]),
        (
            "two late",
            |s| with_due(s, &[("Renew the lease", "2026-12-05"), ("Return the keys", "2026-12-06")]),
            &[Under("Two things are late.")],
        ),
        (
            "three to meet, one of them twice, and one pick",
            |s| {
                s.write("pinax.toml", ONE_PICK);
                meets_ines(s);
                person(s, "sam", "Sam Roe");
                person(s, "ravi", "Ravi Menon");
                with_due(
                    s,
                    &[
                        ("Renew the lease", "2026-12-05"),
                        ("Return the keys", "2026-12-06"),
                        ("Book the train", "2026-12-10"),
                    ],
                );
                meets(s, "n-abc124", "1:1 with Sam", &["sam"], "2026-12-09", &[]);
                meets(s, "n-abc125", "Platform leads", &["ines", "ravi"], "2026-12-09", &[]);
            },
            &[Under("Two things are late, one is due within a week and you meet Ines, Sam and Ravi today.")],
        ),
        (
            "in its lead past seven days",
            |s| {
                s.write("pinax.toml", "[due]\nlead_days = 14\n");
                with_due(s, &[("Alpha", "2026-12-20")]);
            },
            &[Under("One thing is due soon.")],
        ),
        (
            "two of one first name, and a project of a person's",
            two_sams,
            &[
                Under("You meet Sam Roe and Sam Hill today."),
                Rows(TIME, 1, &["Send the notes | To Ines Carvalho | Owed for 1 day"]),
            ],
        ),
    ]);
}

#[test]
fn ac137b_a_meeting_of_today_is_picked_before_all_that_is_not_late_in_the_text_and_the_document() {
    let s = quiet();
    meeting_and_dates(&s);
    let doc = s.day(&[]);
    let picked: Vec<[&str; 2]> = list(&doc["pick"])
        .iter()
        .map(|pick| [pick["reason"].as_str().expect("a reason"), pick["item"]["title"].as_str().expect("a title")])
        .collect();
    assert_eq!(
        picked,
        [
            ["overdue", "Renew the lease"],
            ["meeting_today", "1:1 with Pat"],
            ["due_lead", "Sign the form"],
            ["due_lead", "Book the train"],
        ]
    );
    let text = s.pinax(&["day"]).ok().stdout;
    let at = |word: &str| text.find(word).unwrap_or_else(|| panic!("no {word} in:\n{text}"));
    assert!(at("Renew the lease") < at("1:1 with Pat"), "{text}");
    assert!(at("1:1 with Pat") < at("Sign the form") && at("Sign the form") < at("Book the train"), "{text}");

    let s = quiet();
    an_older_meeting(&s);
    let reasons: Vec<Value> = list(&s.day(&[])["pick"]).iter().map(|pick| pick["reason"].clone()).collect();
    assert_eq!(reasons, [json!("overdue"), json!("meeting_today")]);
}

#[test]
fn ac137b_the_manual_a_store_holds_ranks_a_meeting_of_today_before_a_due_lead() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let manual = std::fs::read_to_string(s.store().join(".agents/rules/daily.md")).expect("the manual");
    let at = |word: &str| manual.find(word).unwrap_or_else(|| panic!("no {word} in:\n{manual}"));
    assert!(at("`owed_alert`") < at("`meeting_today`"), "{manual}");
    assert!(at("`meeting_today`") < at("`due_lead`"), "{manual}");
}

#[test]
fn ac137b_the_day_s_own_text_keeps_the_balance_the_limits_and_the_new_order() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(
        "pinax.toml",
        "[due]\nlead_days = 3\n[day]\npick_max = 12\n[limits.focus]\nmax = 2\n[limits.active]\nmax = 3\n[tasks]\n\
         owed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    s.write("resources/pat-doe.md", &fm("Pat Doe", "resource", "active", &["person"], ""));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05"), ("next", "call the bank")]));
    s.write("projects/o2.md", &project("<b>Bold</b> & <img src=x onerror=alert(1)>", &[("due", "2026-12-06")]));
    s.write("projects/f1.md", &project("Write the talk", &[("attention", "focus"), ("next", "the outline")]));
    s.write("projects/l1.md", &project("Book the train", &[("due", "2026-12-11")]));
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-20")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-09-01", &[]));
    s.write("projects/b1.md", &page("Paint the hall", "project", "blocked", "2026-12-01", &[]));
    s.write("projects/t1.md", &project("Watch the market", &[("attention", "tracking")]));
    let task = |uuid: &str, summary: &str, tag: &str| {
        let mut task = task(uuid, 1, &[tag, "pat-doe"], "");
        task["summary"] = json!(summary);
        task
    };
    s.tasks(&json!([
        task("11111111-1111-4111-8111-111111111111", "Send Pat the notes", "they-wait"),
        task("22222222-2222-4222-8222-222222222222", "Get the keys back", "i-wait"),
    ]));
    s.series("n-abc123", "Pat / me", &["pat-doe"]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    golden("day-text", &s.pinax(&["day", "--full"]).ok().stdout);
}

fn token(doc: &Value, key: &str) -> [String; 2] {
    let token = list(&doc["tokens"]).iter().find(|token| token["key"] == key);
    let token = token.unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"]));
    ["detail", "remedy"].map(|part| token[part].as_str().expect("a text").replace('`', ""))
}

#[track_caller]
fn tells(day: &Value, doc: &Value, key: &str) {
    let said = day["about"]["said"].to_string().replace('`', "");
    for part in token(doc, key) {
        let part = json!(part).to_string();
        assert!(said.contains(part.trim_matches('"')), "expected {part} of {key} in {said}");
    }
}

#[test]
fn ac137g_about_your_store_is_there_only_for_a_source_s_token_with_what_to_type() {
    let s = clean_store(NOW);
    s.write("pinax.toml", OWED);
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[("verified", "\"\"")]));
    s.commit_on("2026-12-01", "a page");
    let doc = s.day(&[]);
    assert!(list(&doc["tokens"]).iter().any(|token| token["key"] == "unverified"), "{}", doc["tokens"]);
    let day = asked(&s);
    assert_eq!(day["about"], Value::Null, "a token of no source");
    assert_eq!(all_groups(&day).flat_map(|group| list(&group["rows"])).count(), 1, "{day}");
    s.unreadable_task();
    tells(&asked(&s), &s.day(&[]), "tasks");
    s.readable_again();
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait"], "2026-12-07")]));
    tells(&asked(&s), &s.day(&[]), "tasks_unmatched");

    let s = quiet();
    s.git_init();
    s.commit_on("2026-12-01", "store");
    s.write("PERSONAL.md", "# Personal\n");
    s.commit_on("2026-12-02", "theirs");
    s.bare_remote();
    s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
    s.write("log.md", "# Log\n");
    s.commit_on("2026-12-02", "log");
    let (day, doc) = (asked(&s), s.day(&[]));
    for key in ["hooks", "encryption", "behind", "ahead"] {
        tells(&day, &doc, key);
    }

    let s = quiet();
    tells(&asked(&s), &s.day(&[]), "clock");
}

#[test]
fn ac137g_the_page_is_told_neither_the_balance_a_limit_on_a_row_nor_a_next_milestone() {
    let s = quiet();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-09-01", "the store");
    let deep = page("Deep", "project", "active", "2026-12-08", &[]);
    s.write("pinax.toml", "[limits.active]\nmax = 1\n");
    s.write("projects/deep.md", &deep);
    s.commit_on("2026-12-08", "deep");
    s.write("projects/deep.md", &(deep + "\nworked on it today\n"));
    s.commit_on("2026-12-09", "deep again");
    s.write("projects/idle.md", &page("Idle", "project", "active", "2026-10-01", &[]));
    let alps = page("Cross the Alps", "goal", "active", "2026-12-01", &[("horizon", "year")]);
    s.write("goals/g.md", &with_milestone(alps, "2027-01-14", "port sign-off"));
    s.commit_on("2026-10-01", "idle");
    let line = s.day(&[])["summary"]["balance"]["line"].as_str().expect("a balance line").to_owned();
    let day = asked(&s);
    let told = day.to_string();
    assert!(told.contains("\"Idle\""), "{told}");
    for gone in [line.as_str(), "Over your limit"] {
        assert!(!told.contains(gone), "{gone:?} in {told}");
    }
    let also = all_groups(&day).find(|group| group["name"] == ALSO).expect("what is also open");
    let listed: Vec<String> = list(&also["rows"]).iter().map(worded).collect();
    let listed = listed.join("\n");
    assert!(listed.contains("Cross the Alps") && !listed.contains("port sign-off"), "{listed}");
}

fn row_of(named: &str, title: &'static str) -> Reading<Option<String>> {
    rows(named).map(move |rows| rows.into_iter().find(|row| row.split(" | ").next() == Some(title)))
}

const LOOK: &str = "(word) => {
    const at = [...document.querySelectorAll('li *')].filter((at) => at.textContent.trim() === word).at(-1);
    return getComputedStyle(at).color.match(/[\\d.]+/g).slice(0, 3).map(Number);
}";

fn color(word: &str) -> Reading<[u64; 3]> {
    script(&format!("({LOOK})({word:?})"))
        .map(|found| std::array::from_fn(|at| found[at].as_f64().expect("a colour").round() as u64))
        .called(format!("the colour of {word:?}"))
}

fn is_amber([red, green, blue]: &[u64; 3]) -> bool {
    *red > *green && *green > *blue + 20 && *red < 2 * *green
}

#[track_caller]
fn colours(client: &mut Client) {
    for late in ["5 days late", "Owed for 7 days"] {
        client.waits_for(color(late), "red", |[red, green, blue]| *red > 2 * *green && *red > 2 * *blue);
    }
    for soon in ["Due tomorrow", "Today"] {
        client.waits_for(color(soon), "amber", is_amber);
    }
    client.waits_for(color("Owed for 1 day"), "plain", |[red, green, blue]| {
        red.abs_diff(*blue) < 60 && red.abs_diff(*green) < 60
    });
}

#[track_caller]
fn accessible(client: &mut Client, scheme: &str) {
    let audit = client.audit();
    assert_eq!(broken(&audit), json!([]), "in {scheme}");
    assert_eq!(audit["incomplete"], json!([]), "in {scheme}");
    let passed: Vec<&Value> = list(&audit["passes"]).iter().map(|rule| &rule["id"]).collect();
    for rule in ["color-contrast", "document-title", "html-has-lang"] {
        assert!(passed.contains(&&json!(rule)), "{rule} judged nothing in {scheme}: {passed:?}");
    }
}

const OVERFLOW: &str = "document.documentElement.scrollWidth - document.documentElement.clientWidth";

const BESIDE: &str = "(() => {
    const named = (name) => [...document.querySelectorAll('ul, ol')].find((list) => name ===
        (list.getAttribute('aria-label') ?? document.getElementById(list.getAttribute('aria-labelledby'))?.textContent));
    const [pane, sheet, low] = ['Coming up', 'Late', 'Also open'].map((name) => named(name).getBoundingClientRect());
    return pane.left >= sheet.right ? 'beside' : pane.top >= low.bottom ? 'below' : 'elsewhere';
})()";

const BACKDROP: &str = "(() => {
    let at = document.querySelector('main li');
    while (at && /^(transparent|rgba\\(.*, 0\\))$/.test(getComputedStyle(at).backgroundColor)) at = at.parentElement;
    const [red, green, blue] = getComputedStyle(at ?? document.body).backgroundColor.match(/[\\d.]+/g).map(Number);
    return (red + green + blue) / 3;
})()";

const OPENS: &str = "(says) => {
    const at = [...document.querySelectorAll('main li *')].find((at) => at.childElementCount === 0 && at.textContent === says);
    at.scrollIntoView({ block: 'center' });
    const { left, top, width, height } = at.getBoundingClientRect();
    return document.elementFromPoint(left + width / 2, top + height / 2).closest('a')?.getAttribute('href') ?? null;
}";

const ENDS_IN_VIEW: &str = "new Promise((done) => {
    const last = [...document.querySelectorAll('main li')].filter((at) => at.checkVisibility()).at(-1);
    let frames = 0;
    const look = () => {
        const reached = last.getBoundingClientRect().bottom <= innerHeight;
        if (reached || ++frames > 120) done(reached);
        else requestAnimationFrame(look);
    };
    look();
})";

const CONTROLS: &str = "[...document.querySelectorAll('a, button, input, select, textarea, summary, [role=button], [role=link], \
                        [tabindex]')].filter((at) => at.checkVisibility() && at.tabIndex >= 0).length";

const CLICKABLE_BUT_UNREACHABLE: &str = "[...document.querySelectorAll('body *')].filter((at) => \
                                         getComputedStyle(at).cursor === 'pointer' && \
                                         !at.closest('a, button, input, select, textarea, summary, label, [tabindex=\"0\"]')\
                                         ).map((at) => at.outerHTML)";

const FOCUSED: &str = "(() => {
    const seen = (globalThis.reached ??= new Set());
    if (document.activeElement && document.activeElement !== document.body) seen.add(document.activeElement);
    return seen.size;
})()";

const SHOWS_ALL: &str = "[...document.querySelectorAll('main button')].filter((at) => at.textContent.startsWith('Show ')).forEach((at) => at.click())";

const TOLD_APART: [(&str, &str); 17] = [
    (LATE, "Customs pilot | Next: sign the agreement | 5 days late"),
    (LATE, "Send the rota | To Ines Carvalho, from your 1:1 on 2 December | Owed for 7 days"),
    (SOON, "1:1 with Ines | 3 topics, 1 carried over from last time | Today"),
    (SOON, "Book the train | Due tomorrow"),
    (SOON, "First port plans a week | A milestone of Cut delays | Due in 4 days"),
    (SOON, "Your review | Covers 1 December to 15 December | Due in 6 days"),
    (FOCUS, "Route planner | Next: decide | Due 30 December"),
    (LATE, "Return the keys | 1 day late"),
    (SOON, "Sign the form | Today"),
    (TIME, "Book a room | To Ines Carvalho, for Berth data feed | Owed for 2 days"),
    (TIME, "Lend the drill | To Ines Carvalho and Sam Roe, from Kickoff | Owed for 1 day"),
    (TIME, "Find the photo | To Sam Roe | Owed for 2 days"),
    (ALSO, "Far works | Due 29 January 2027"),
    (TIME, "Support handbook | Quiet for 24 days"),
    (WAITING, "Berth data feed | Blocked | Next: ask"),
    (WAITING, "Two names | From Ines Carvalho | For 5 days"),
    (ALSO, "Speak Dutch | Stalled | No live work serves it"),
];

fn told_apart_with_a_long_title() -> Sandbox {
    let s = quiet();
    told_apart(&s);
    s.write("projects/long.md", &project(&"Unbroken".repeat(20), &[]));
    s.write("projects/far-off.md", &project("Far off", &[("due", "2027-03-01")]));
    s
}

#[test]
fn ac137c_ac137h_ac137i_the_day_is_told_apart_opened_and_reached_by_keyboard_in_light_and_wide() {
    let s = told_apart_with_a_long_title();
    let web = s.serve(&[]);
    let (scheme, width) = SHAPES[0];
    let client = &mut s.client();

    step(client, "the day reads, what is beside the sheet beside it", |client| {
        client.open_as(web.address(), scheme, (width, 900));
        client.shows(TODAY);
        client.shows("Customs pilot");
        accessible(client, scheme);
        client.has(OVERFLOW, 0);
        client.has(BESIDE, "beside");
        client.waits_for(BACKDROP, "light", |backdrop| backdrop.as_f64().is_some_and(|backdrop| backdrop > 200.0));
    });
    step(client, "what is late, soon and neither has its colour", colours);
    step(client, "the whole row opens its page, and a task its screen", |client| {
        for says in ["Customs pilot", "Next: sign the agreement", "5 days late"] {
            client.has(script(&format!("({OPENS})({says:?})")).called(says), "/projects/o1.md");
        }
        client.waits_for(&format!("({OPENS})('Owed for 2 days')"), "the address of a task", |opens| {
            opens.as_str().is_some_and(|at| at.starts_with("/tasks/"))
        });
    });
    step(client, "each row has its title, one second line and one time", |client| {
        client.does(SHOWS_ALL);
        for (named, row) in TOLD_APART {
            let title = row.split(" | ").next().expect("a title");
            client.has(row_of(named, title), Some(row.to_owned()));
        }
    });
    step(client, "the End key brings the last row of a low window into view", |client| {
        client.resize(1024, 260);
        client.does("scrollTo(0, 0)");
        client.has(script(ENDS_IN_VIEW).called("the day is taller than the window"), false);
        client.press_on(&the_page(), "End");
        client.has(script(ENDS_IN_VIEW).called("the End key brings the last row into view"), true);
    });
    step(client, "Tab reaches each control", |client| {
        client.has(CLICKABLE_BUT_UNREACHABLE, json!([]));
        let controls =
            client.waits_for(script(CONTROLS).map(|count| count.as_u64()), "one for each row at least", |count| {
                count.is_some_and(|count| count >= TOLD_APART.len() as u64)
            });
        for _ in 0..controls.expect("a count") {
            #[expect(clippy::disallowed_methods, reason = "Tab goes on from wherever the one before it went")]
            client.press("Tab");
            client.does(FOCUSED);
        }
        client.has(script(FOCUSED).called("Tab reaches each control"), json!(controls));
    });
}

#[test]
fn ac137c_ac137i_the_day_reads_in_dark_and_narrow_where_what_is_beside_the_sheet_falls_below_it() {
    let s = told_apart_with_a_long_title();
    let web = s.serve(&[]);
    let (scheme, width) = SHAPES[1];
    let client = &mut s.client();

    step(client, "the day reads, what is beside the sheet below it", |client| {
        client.open_as(web.address(), scheme, (width, 900));
        client.shows(TODAY);
        client.shows("Customs pilot");
        accessible(client, scheme);
        client.has(OVERFLOW, 0);
        client.has(BESIDE, "below");
        client.waits_for(BACKDROP, "dark", |backdrop| backdrop.as_f64().is_some_and(|backdrop| backdrop < 60.0));
    });
    step(client, "what is late, soon and neither has its colour", colours);
}

fn holds_now(s: &Sandbox, fills: fn(&Sandbox)) {
    for folder in ["projects", "goals", "areas", "resources"] {
        let _ = fs::remove_dir_all(s.store().join(folder));
    }
    s.write("pinax.toml", "");
    s.tasks(&json!([]));
    fills(s);
}

fn carries(s: &Sandbox) {
    s.write("pinax.toml", "[limits.focus]\nmax = 1\n[limits.active]\nmax = 4\n[limits.tracking]\nmax = 1\n");
    for (slug, attention) in [("f1", "focus"), ("f2", "focus"), ("t1", "tracking"), ("t2", "tracking")] {
        s.write(&format!("projects/{slug}.md"), &project(slug, &[("attention", attention), ("next", "x")]));
    }
    with_due(s, &[("Book the train", "2026-12-10")]);
}

#[track_caller]
fn is_drawn(client: &mut Client, day: &Value) {
    client.waits_for(leaves(), &format!("with {} under the date", day["said"]), |leaves| {
        let under = leaves.iter().skip_while(|leaf| *leaf != TODAY).nth(1);
        under.is_some_and(|said| day["said"] == *said)
    });
    for group in all_groups(day) {
        let name = group["name"].as_str().expect("a name");
        let (words, shown) = (list(&group["rows"]), group["shown"].as_u64().expect("a count") as usize);
        let words: Vec<String> = words.iter().map(worded).collect();
        client.has(rows(name), &words[..shown.min(words.len())]);
        counted(client, name, &words.len().to_string());
    }
    if !day["coming"].is_null() {
        let dates: Vec<String> = list(&day["coming"]["dates"]).iter().map(dated).collect();
        let shown = day["coming"]["shown"].as_u64().expect("a count") as usize;
        client.has(rows(COMING), &dates[..shown.min(dates.len())]);
    }
    if !day["carry"].is_null() {
        let limits: Vec<String> = list(&day["carry"]["limits"]).iter().map(carried).collect();
        client.has(rows(CARRY), limits);
    }
}

#[test]
fn ac137a_ac137d_ac137e_ac137f_ac137g_the_day_is_drawn_as_the_server_words_it_and_more_is_shown_when_asked() {
    let s = clean_store(NOW);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let shows_the_day = |client: &mut Client, fills: fn(&Sandbox), shows: &str| {
        holds_now(&s, fills);
        client.reload();
        client.shows(shows);
        let day = web.asked_beside(&s, client).get("/api/day")["day"].clone();
        is_drawn(client, &day);
    };

    step(client, "a clean store shows only the date and that nothing needs you", |client| {
        assert_eq!(s.day(&[])["tokens"], json!([]));
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        client.shows(NOTHING);
        #[expect(
            clippy::disallowed_methods,
            reason = "the day is drawn whole, in one answer, and says nothing needs you"
        )]
        let leaves = client.leaves();
        for absent in [LATE, SOON, TIME, WAITING, ALSO, COMING, ABOUT] {
            assert!(!leaves.contains(&absent.to_owned()), "{absent} in {leaves:?}");
        }
        let headed = |pair: &[String]| pair[0] == FOCUS && pair[1].parse::<u32>().is_ok();
        assert!(!leaves.windows(2).any(headed), "{leaves:?}");
    });
    step(client, "about your store says what a source's token does and what to type", |client| {
        s.write("pinax.toml", OWED);
        s.unreadable_task();
        client.reload();
        client.shows(ABOUT);
        for part in token(&s.day(&[]), "tasks") {
            client.waits_for(page_text(), &format!("with {part:?} under {ABOUT}"), |text| {
                text.split_once(ABOUT).is_some_and(|(_, foot)| foot.contains(&part))
            });
        }
        s.readable_again();
    });
    step(client, "with no pick the day says so above what no pick shows", |client| {
        shows_the_day(client, no_pick, "Alpha");
        client.shows(NOTHING);
        counted(client, FOCUS, "1");
        let order = [NOTHING, FOCUS];
        client.waits_for(leaves(), &format!("with {order:?} in that order"), |leaves| stand_in_order(leaves, &order));
        #[expect(clippy::disallowed_methods, reason = "the sheet is drawn, and these words would have come with it")]
        let text = client.text();
        assert!(!text.contains("is below"), "{text}");
    });
    step(client, "the picks stand in one sheet under their groups, in order, each with its count", |client| {
        shows_the_day(client, grouped, "Renew the lease");
        for (name, count) in GROUPS.into_iter().zip(["4", "2", "2", "1"]) {
            counted(client, name, count);
        }
        client.has(rows(LATE), ["Renew the lease | 4 days late", "Return the keys | 3 days late"]);
        for (name, first) in [
            (SOON, "Book the train | Due tomorrow"),
            (FOCUS, "Write the talk | Next: the outline"),
            (TIME, "Lend the drill | To Ines Carvalho | Owed for 2 days"),
        ] {
            client.has(rows(name).called(format!("{name} holds no pick, and shows its first")), [first]);
        }
        client.waits_for(leaves(), &format!("with {GROUPS:?} in that order"), |leaves| stand_in_order(leaves, &GROUPS));
    });
    step(client, "the rest of each group is behind its Show more", |client| {
        let buttons =
            "[...document.querySelectorAll('main button')].filter((at) => at.textContent.startsWith('Show '))";
        client.has(
            &format!("{buttons}.map((at) => at.textContent)"),
            json!(["Show 2 more", "Show 1 more", "Show 1 more"]),
        );
        client.does(&format!("{buttons}.forEach((at) => at.click())"));
        client.has(
            rows(LATE),
            [
                "Renew the lease | 4 days late",
                "Return the keys | 3 days late",
                "Sign the form | 2 days late",
                "Send the notes | To Ines Carvalho | Owed for 7 days",
            ],
        );
        client.has(rows(SOON), ["Book the train | Due tomorrow", "Order the shelves | Due in 7 days"]);
        client.has(rows(FOCUS), ["Write the talk | Next: the outline", "Tune the piano"]);
        client.has(rows(TIME), ["Lend the drill | To Ines Carvalho | Owed for 2 days"]);
    });
    step(client, "what the sheet does not hold stands once in one of two lists, four rows, then Show more", |client| {
        shows_the_day(client, outside, "Sweep the yard");
        counted(client, WAITING, "5");
        counted(client, ALSO, "6");
        client.has(titles(WAITING), ["Paint the hall", "Sweep the yard", "Mend the gate", "Oil the door"]);
        client.has(titles(ALSO), ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps"]);
        let under = format!(
            "document.querySelector('ul[aria-label=\"{WAITING}\"]').parentElement.querySelector('button:not([aria-haspopup])')"
        );
        client.has(&format!("{under}.textContent"), "Show 1 more");
        client.does(&format!("{under}.click()"));
        client.click("Show 2 more");
        client.waits_for(titles(WAITING), "five, the last of them \"Get the keys back\"", |waiting| {
            waiting.len() == 5 && waiting[4] == "Get the keys back"
        });
        client.has(
            titles(ALSO),
            ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps", "Archive the maps", "Build a shed"],
        );
    });
    step(client, "six dates are coming up, then Show more", |client| {
        shows_the_day(client, coming, "Platform leads");
        client.has(rows(COMING).map(|dates| dates.len()), 6);
        client.offers("button", "Show 2 more");
        client.click("Show 2 more");
        let rest = rows(COMING).map(|dates| dates.into_iter().skip(6).collect::<Vec<_>>());
        client.has(rest, ["Wed | 20 | Jan | Book a room | Task", "Fri | 29 | Jan | Cut delays | Goal"]);
    });
    step(client, "how much you carry has each limit, and how much is over it in amber", |client| {
        shows_the_day(client, carries, CARRY);
        client.has(rows(CARRY), ["In focus | 2 of 1 | 1 over", "Active | 3 of 4", "Tracking | 2 of 1 | 1 over"]);
        let soon = client.waits_for(color("Due tomorrow"), "amber", is_amber);
        client.has(color("1 over").called("over a limit is amber, as soon is"), soon);
    });
}
