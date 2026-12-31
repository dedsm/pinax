use Says::{Dates, Never, No, Nothing, Rows, Under};
use pinax_spec::day_shown::{
    ALSO, COMING, FOCUS, LATE, NOTHING, NOW, OWED, SOON, TIME, TODAY, WAITING, all_groups, coming, dated, grouped,
    list, meets, no_pick, outside, owed, person, quiet, text, token, with_due, with_milestone, worded,
};
use pinax_spec::newest::{NEWER, RECORD};
use pinax_spec::noted::news;
use pinax_spec::reports::{AROUND, WISH, asked_for, elsewhere, reported, three};
use pinax_spec::store::{MANUAL_BEHIND, PINAX_BEHIND};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Asking, Sandbox, fm, golden, meeting_with, task};
use serde_json::{Value, json};

const NOT_DUE: &str = "Nothing is late, owed or due soon.";

const ONE_PICK: &str = "[day]\npick_max = 1\nfocus_reserve = 0\n";

fn meeting_and_dates(s: &Sandbox) {
    s.write("pinax.toml", "[due]\nlead_days = 3\n");
    person(s, "pat-doe", "Pat Doe");
    meets(s, "n-abc123", "1:1 with Pat", &["pat-doe"], "2026-12-09", &[]);
    s.write("projects/d0.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/d3.md", &project("Book the train", &[("due", "2026-12-12")]));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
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

fn asks_for_a_sync(text: &str) -> Value {
    json!({"text": text, "syncs": true})
}

#[test]
fn ac268g_a_line_about_the_store_says_whether_it_asks_for_a_sync() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("AGENTS.md", "# An older manual\n");
    s.write(".gitignore", "mine\n");
    std::fs::remove_file(s.store().join(".git/hooks/pre-commit")).expect("the gate");
    let web = s.serve(&[]);
    let said = web.asked_by(&s).get("/api/day")["day"]["about"]["said"].clone();
    let syncs = |of: &str| {
        let line = list(&said).iter().find(|line| line["text"].as_str().is_some_and(|text| text.contains(of)));
        line.unwrap_or_else(|| panic!("no line of {of}: {said}"))["syncs"].clone()
    };
    let asked = ["the store's manual", ".gitignore", "commit gate not installed"].map(syncs);
    assert_eq!(asked, [true, true, false].map(Value::Bool), "{said}");
}

#[test]
fn ac268g_tasks_that_wait_for_a_sync_ask_for_one() {
    let s = clean_store(NOW);
    s.is_of_23();
    s.keeps_on_the_branch(&[]);
    let said = asked(&s)["about"]["said"].clone();
    let waits = "tasks unavailable: a Pinax of before kept them on a branch of their own, and they wait to be moved \
                 into the store — `pinax sync`";
    assert!(list(&said).contains(&asks_for_a_sync(waits)), "{said}");
}

#[test]
fn ac227a_a_manual_behind_or_a_pinax_behind_is_told_under_about_your_store() {
    let s = clean_store(NOW);
    assert_eq!(asked(&s)["about"], Value::Null, "the manual of this Pinax");
    s.write("AGENTS.md", "# An older manual\n");
    assert_eq!(
        asked(&s)["about"],
        json!({"name": "About your store", "said": [asks_for_a_sync(&MANUAL_BEHIND.replace("pinax sync", "`pinax sync`"))]})
    );
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    assert_eq!(
        asked(&s)["about"],
        json!({"name": "About your store", "said": [{"text": PINAX_BEHIND, "syncs": false}]})
    );
}

#[test]
fn ac228c_what_is_new_and_not_told_yet_is_said_under_about_your_store() {
    let s = clean_store(NOW);
    s.was_told(&news()[2..]);
    assert_eq!(
        asked(&s)["about"],
        json!({"name": "About your store", "said": [asks_for_a_sync("2 new in Pinax — run `pinax sync`")]})
    );
    s.write("AGENTS.md", "# An older manual\n");
    assert_eq!(
        asked(&s)["about"]["said"],
        json!([asks_for_a_sync(&MANUAL_BEHIND.replace("pinax sync", "`pinax sync`"))]),
        "the sync is asked for once"
    );
}

fn of_reports(app: &mut Asking) -> Value {
    let answer = app.get("/api/day");
    assert_eq!(answer["day"]["date"], TODAY, "{answer}");
    answer["day"]["reports"].clone()
}

#[track_caller]
fn closes(app: &mut Asking, told: &Value) {
    let body = json!({ "at": told["at"] }).to_string();
    assert_eq!(app.answer("POST", "/api/reports/told", &body).status, 204, "{told}");
}

fn first_words(told: &Value) -> [&str; 2] {
    ["title", "newest"].map(|part| told[part].as_str().unwrap_or_else(|| panic!("no {part}: {told}")))
}

#[test]
fn ac276a_the_day_tells_how_many_reports_there_are_and_what_the_newest_says_until_all_are_put_away() {
    let s = asked_for();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(of_reports(&mut app), Value::Null);
    let [newest, wish, fault] = three(&s);
    let told = of_reports(&mut app);
    assert_eq!(first_words(&told), ["3 reports about Pinax", &format!("The newest: {AROUND}")]);
    s.wants_reports(Some(false));
    assert_eq!(of_reports(&mut app), told, "those there are wait to be read, also once they are turned off");
    for id in [&newest, &fault] {
        s.pinax(&["report", "done", id]).ok();
    }
    assert_eq!(first_words(&of_reports(&mut app)), ["1 report about Pinax", &format!("The newest: {WISH}")]);
    s.pinax(&["report", "done", &wish]).ok();
    assert_eq!(of_reports(&mut app), Value::Null);
}

#[test]
fn ac276a_closed_it_stays_away_in_any_browser_and_after_a_new_start_until_there_is_a_newer_report() {
    let s = asked_for();
    let [newest, ..] = three(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let told = of_reports(&mut app);
    assert_eq!(told["count"], 3, "{told}");
    closes(&mut app, &told);
    assert_eq!(of_reports(&mut app), Value::Null);
    assert_eq!(of_reports(&mut app.beside(&s)), Value::Null, "in another browser too");
    let kept = std::fs::read_to_string(s.home().join(RECORD)).expect("where the closed message of a newer Pinax is");
    let kept: Value = serde_json::from_str(&kept).expect("JSON");
    assert_eq!(kept["reports"], "2026-12-09T11:20:00Z", "{kept}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "nothing of it is in the store");
    drop(app);
    web.interrupt().ok();

    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(of_reports(&mut app), Value::Null, "after a new start");
    elsewhere(&s, "0000", "2026-12-09T13:00:00+02:00", "Written before it, where it is later in the day");
    s.pinax(&["report", "done", &newest]).ok();
    assert_eq!(of_reports(&mut app), Value::Null, "an older one is no news");
    reported(&s, "2026-12-09T11:21:00Z", &["wish", "One more"]);
    let newer = of_reports(&mut app);
    assert_eq!(first_words(&newer), ["4 reports about Pinax", "The newest: One more"]);
    closes(&mut app, &told);
    assert_eq!(of_reports(&mut app), newer, "one closed before stays the older one");
    closes(&mut app, &newer);
    closes(&mut app, &told);
    assert_eq!(of_reports(&mut app), Value::Null, "and takes nothing back");
}

#[test]
fn ac276a_closing_it_and_closing_a_newer_pinax_s_message_forget_nothing_of_each_other() {
    let s = asked_for().with_curl();
    three(&s);
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let newer = |app: &mut Asking| app.get("/api/side")["newer"].clone();
    let looks = |app: &mut Asking| assert_eq!(app.post("/api/computer/newest", &Value::Null)["answered"], true);
    looks(&mut app);
    assert_eq!(newer(&mut app)["told"], false);
    let version = json!({ "version": NEWER }).to_string();
    assert_eq!(app.answer("POST", "/api/computer/told", &version).status, 204);
    let told = of_reports(&mut app);
    closes(&mut app, &told);
    for when in ["once both are closed", "after another look"] {
        assert_eq!((&newer(&mut app)["version"], &newer(&mut app)["told"]), (&json!(NEWER), &json!(true)), "{when}");
        assert_eq!(of_reports(&mut app), Value::Null, "{when}");
        looks(&mut app);
    }
}
