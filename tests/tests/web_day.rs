use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, Serving, fm, golden, meeting_with, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const GROUPS: [&str; 4] = ["Late", "Soon", "In focus", "If there is time"];

const WAITING: &str = "Waiting and blocked";

const ALSO: &str = "Also open";

const COMING: &str = "Coming up";

const CARRY: &str = "How much you carry";

const ABOUT: &str = "About your store";

fn quiet() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

fn rows(client: &mut Client, named: &str) -> Vec<String> {
    client.items(named).iter().map(|leaves| leaves.join(" | ")).collect()
}

fn told(client: &mut Client) -> String {
    client.leaves().join(" | ")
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
fn opened(s: &Sandbox) -> (Serving<'_>, Client) {
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows(TODAY);
    (web, client)
}

#[track_caller]
fn counted(client: &mut Client, name: &str, count: &str) {
    let leaves = client.leaves();
    assert!(leaves.windows(2).any(|pair| pair == [name, count]), "expected {name} {count} in {leaves:?}");
}

fn grouped() -> Sandbox {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[day]\npick_max = 2\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nowed_alert_days = 3\n",
    );
    person(&s, "ines", "Ines Carvalho");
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
    s
}

#[test]
fn ac137a_the_picks_stand_in_one_sheet_under_their_groups_and_the_rest_of_each_is_behind_show_more() {
    let s = grouped();
    let (_web, mut client) = opened(&s);
    client.shows("Renew the lease");
    counted(&mut client, "Late", "4");
    counted(&mut client, "Soon", "2");
    counted(&mut client, "In focus", "2");
    counted(&mut client, "If there is time", "1");
    assert_eq!(rows(&mut client, "Late"), ["Renew the lease | 4 days late", "Return the keys | 3 days late"]);
    for hidden in ["Soon", "In focus", "If there is time"] {
        assert_eq!(rows(&mut client, hidden), Vec::<String>::new(), "{hidden} holds no pick");
    }
    let leaves = client.leaves();
    let at = |word: &str| leaves.iter().position(|leaf| leaf == word).unwrap_or_else(|| panic!("no {word}: {leaves:?}"));
    assert!(GROUPS.windows(2).all(|pair| at(pair[0]) < at(pair[1])), "{leaves:?}");

    let buttons = "[...document.querySelectorAll('main button:not([aria-haspopup])')].map((at) => at.textContent)";
    assert_eq!(client.eval(buttons), json!(["Show 2 more", "Show 2 more", "Show 2 more", "Show 1 more"]));
    client.eval("document.querySelectorAll('main button:not([aria-haspopup])').forEach((at) => at.click())");
    assert_eq!(
        rows(&mut client, "Late"),
        [
            "Renew the lease | 4 days late",
            "Return the keys | 3 days late",
            "Sign the form | 2 days late",
            "Send the notes | To Ines Carvalho | Owed for 7 days",
        ]
    );
    assert_eq!(rows(&mut client, "If there is time"), ["Lend the drill | To Ines Carvalho | Owed for 2 days"]);
    assert_eq!(
        rows(&mut client, "Soon"),
        ["Book the train | Due tomorrow", "Order the shelves | Due in 7 days"]
    );
    assert_eq!(rows(&mut client, "In focus"), ["Write the talk | Next: the outline", "Tune the piano"]);
    let also = rows(&mut client, ALSO);
    assert_eq!(also, ["Learn to sail | Quiet for 24 days", "Fix the roof | Due 17 December"]);
}

#[test]
fn ac137a_a_project_due_tomorrow_is_soon_with_no_setting_of_dates_and_a_group_with_nothing_is_not_shown() {
    let s = quiet();
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    let (_web, mut client) = opened(&s);
    client.shows("Book the train");
    assert_eq!(rows(&mut client, "Soon"), ["Book the train | Due tomorrow"]);
    counted(&mut client, "Soon", "1");
    let leaves = client.leaves();
    for absent in ["Late", "If there is time", WAITING] {
        assert!(!leaves.contains(&absent.to_owned()), "{absent} in {leaves:?}");
    }
    assert!(!leaves.windows(2).any(|pair| pair[0] == "In focus" && pair[1].parse::<u32>().is_ok()), "{leaves:?}");
}

#[test]
fn ac137a_a_due_soon_past_seven_days_and_quiet_work_picked_are_if_there_is_time() {
    let s = quiet();
    s.write("projects/s2.md", &project("Fix the roof", &[("due", "2026-12-17")]));
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[]));
    let (_web, mut client) = opened(&s);
    client.shows("Learn to sail");
    assert_eq!(
        rows(&mut client, "If there is time"),
        ["Fix the roof | Due 17 December", "Learn to sail | Quiet for 24 days"]
    );
}

#[test]
fn ac137a_a_due_lead_past_seven_days_is_soon_whether_picked_or_not() {
    let s = quiet();
    s.write("pinax.toml", "[due]\nlead_days = 14\n[day]\npick_max = 1\nfocus_reserve = 0\n");
    s.write("projects/s1.md", &project("Order the shelves", &[("due", "2026-12-20")]));
    s.write("projects/s2.md", &project("Fix the roof", &[("due", "2026-12-21")]));
    let (_web, mut client) = opened(&s);
    client.shows("Order the shelves");
    counted(&mut client, "Soon", "2");
    client.click("Show 1 more");
    assert_eq!(rows(&mut client, "Soon"), ["Order the shelves | Due 20 December", "Fix the roof | Due 21 December"]);
}

fn meeting_and_dates() -> Sandbox {
    let s = quiet();
    s.write("pinax.toml", "[due]\nlead_days = 3\n");
    person(&s, "pat-doe", "Pat Doe");
    meets(&s, "n-abc123", "1:1 with Pat", &["pat-doe"], "2026-12-09", &[]);
    s.write("projects/d0.md", &project("Sign the form", &[("due", "2026-12-09")]));
    s.write("projects/d3.md", &project("Book the train", &[("due", "2026-12-12")]));
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s
}

#[test]
fn ac137b_a_meeting_of_today_is_picked_before_all_that_is_not_late_in_the_text_the_document_and_the_page() {
    let s = meeting_and_dates();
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

    let (_web, mut client) = opened(&s);
    client.shows("1:1 with Pat");
    let soon: Vec<String> = client.items("Soon").iter().map(|leaves| leaves[0].clone()).collect();
    assert_eq!(soon, ["1:1 with Pat", "Sign the form", "Book the train"]);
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

fn told_apart() -> Sandbox {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[day]\npick_max = 20\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 3\n",
    );
    person(&s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Customs pilot", &[("due", "2026-12-04"), ("next", "sign the agreement")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write(
        "projects/route.md",
        &project("Route planner", &[("attention", "focus"), ("due", "2026-12-30"), ("next", "decide")]),
    );
    s.write("projects/berth.md", &page("Berth data feed", "project", "blocked", "2026-12-01", &[("next", "ask")]));
    s.write("projects/handbook.md", &page("Support handbook", "project", "active", "2026-11-15", &[]));
    s.write("goals/cut.md", &with_milestone(page("Cut delays", "goal", "active", "2026-12-01", &[]), "2026-12-13", "First port plans a week"));
    s.write("goals/dutch.md", &page("Speak Dutch", "goal", "active", "2026-10-01", &[]));
    s.write("resources/review-me.md", &fm("Review", "resource", "planned", &["perf-review"], "due: 2026-12-15\n"));
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[
        "The winter rota",
        "The fuel dock",
        "↩ 2026-12-02#abc123 — The crane",
    ]);
    s.write(
        "resources/n-abc123/2026-12-02-n-abc123.md",
        &meeting_with("n-abc123", "2026-12-02", "done", &[], &["Send dstask:00000001 to Ines"]),
    );
    let mut booked = owed(2, "Book a room", &["they-wait", "ines"], "2026-12-07");
    booked["project"] = json!("berth");
    person(&s, "sam", "Sam Roe");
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
    s
}

#[track_caller]
fn row_of(client: &mut Client, named: &str, title: &str) -> String {
    let found = rows(client, named);
    let row = found.iter().find(|row| row.split(" | ").next() == Some(title));
    row.unwrap_or_else(|| panic!("no {title} under {named}: {found:?}")).clone()
}

const LOOK: &str = "(word) => {
    const at = [...document.querySelectorAll('li *')].filter((at) => at.textContent.trim() === word).at(-1);
    return getComputedStyle(at).color.match(/[\\d.]+/g).slice(0, 3).map(Number);
}";

#[track_caller]
fn color(client: &mut Client, word: &str) -> [u64; 3] {
    let found = client.eval(&format!("({LOOK})({word:?})"));
    std::array::from_fn(|at| found[at].as_f64().expect("a colour").round() as u64)
}

#[test]
fn ac137c_a_row_has_its_title_one_second_line_and_one_time() {
    let s = told_apart();
    let (_web, mut client) = opened(&s);
    client.shows("Customs pilot");
    for (named, title, row) in [
        ("Late", "Customs pilot", "Customs pilot | Next: sign the agreement | 5 days late"),
        ("Late", "Send the rota", "Send the rota | To Ines Carvalho, from your 1:1 on 2 December | Owed for 7 days"),
        ("Soon", "1:1 with Ines", "1:1 with Ines | 3 topics, 1 carried over from last time | Today"),
        ("Soon", "Book the train", "Book the train | Due tomorrow"),
        ("Soon", "First port plans a week", "First port plans a week | A milestone of Cut delays | Due in 4 days"),
        ("Soon", "Your review", "Your review | Covers 1 December to 15 December | Due in 6 days"),
        ("In focus", "Route planner", "Route planner | Next: decide | Due 30 December"),
        ("Late", "Return the keys", "Return the keys | 1 day late"),
        ("Soon", "Sign the form", "Sign the form | Today"),
        ("If there is time", "Book a room", "Book a room | To Ines Carvalho, for Berth data feed | Owed for 2 days"),
        ("If there is time", "Lend the drill", "Lend the drill | To Ines Carvalho and Sam Roe, from Kickoff | Owed for 1 day"),
        ("If there is time", "Find the photo", "Find the photo | To Sam Roe | Owed for 2 days"),
        (ALSO, "Far works", "Far works | Due 29 January 2027"),
        ("If there is time", "Support handbook", "Support handbook | Quiet for 24 days"),
        (WAITING, "Berth data feed", "Berth data feed | Blocked | Next: ask"),
        (WAITING, "Two names", "Two names | From Ines Carvalho | For 5 days"),
        (ALSO, "Speak Dutch", "Speak Dutch | Stalled | No live work serves it"),
    ] {
        client.eval("document.querySelectorAll('main button:not([aria-haspopup])').forEach((at) => at.click())");
        assert_eq!(row_of(&mut client, named, title), row, "under {named}");
    }
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows(TODAY);
        for late in ["5 days late", "Owed for 7 days"] {
            let [red, green, blue] = color(&mut client, late);
            assert!(red > 2 * green && red > 2 * blue, "{late} in {scheme}: {red} {green} {blue}");
        }
        for soon in ["Due tomorrow", "Today"] {
            let [red, green, blue] = color(&mut client, soon);
            assert!(red > green && green > blue + 20 && red < 2 * green, "{soon} in {scheme}: {red} {green} {blue}");
        }
        let [red, green, blue] = color(&mut client, "Owed for 1 day");
        assert!(red.abs_diff(blue) < 60 && red.abs_diff(green) < 60, "plain in {scheme}: {red} {green} {blue}");
    }
}

fn outside() -> Sandbox {
    let s = quiet();
    s.write(
        "pinax.toml",
        "[day]\npick_max = 1\nfocus_reserve = 0\n[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\n",
    );
    person(&s, "ines", "Ines Carvalho");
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
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-10", &[]);
    s
}

#[test]
fn ac137d_what_the_sheet_does_not_hold_stands_once_in_one_of_two_lists_four_rows_then_show_more() {
    let s = outside();
    let (_web, mut client) = opened(&s);
    client.shows("Renew the lease");
    counted(&mut client, WAITING, "5");
    counted(&mut client, ALSO, "6");
    let waiting: Vec<String> = client.items(WAITING).iter().map(|leaves| leaves[0].clone()).collect();
    assert_eq!(waiting, ["Paint the hall", "Sweep the yard", "Mend the gate", "Oil the door"]);
    let also: Vec<String> = client.items(ALSO).iter().map(|leaves| leaves[0].clone()).collect();
    assert_eq!(also, ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps"]);
    let under = format!("document.querySelector('ul[aria-label=\"{WAITING}\"]').parentElement.querySelector('button:not([aria-haspopup])')");
    assert_eq!(client.eval(&format!("{under}.textContent")), "Show 1 more");
    client.eval(&format!("{under}.click()"));
    client.click("Show 2 more");
    assert_eq!(client.items(WAITING).len(), 5);
    assert_eq!(client.items(WAITING)[4][0], "Get the keys back");
    let also: Vec<String> = client.items(ALSO).iter().map(|leaves| leaves[0].clone()).collect();
    assert_eq!(
        also,
        ["Learn to row", "Learn to sail", "Sort the photos", "Cross the Alps", "Archive the maps", "Build a shed"]
    );
}

fn coming() -> Sandbox {
    let s = quiet();
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    person(&s, "ines", "Ines Carvalho");
    s.write(
        "resources/noor.md",
        &fm("Noor Haddad", "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2027-01-05\n"),
    );
    person(&s, "ravi", "Ravi Menon");
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    meets(&s, "n-abc124", "Port managers", &["ines", "ravi"], "2026-12-16", &[]);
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
    s.write(
        "projects/m.md",
        &with_milestone(project("Route planner", &[]), "2027-01-12", "Port sign-off"),
    );
    s.write(
        "goals/g.md",
        &page("Cut delays", "goal", "active", "2026-12-01", &[("horizon", "half"), ("due", "2027-01-29")]),
    );
    let mut booked = owed(1, "Book a room", &[], "2026-12-07");
    booked["due"] = json!("2027-01-20T10:00:00Z");
    s.tasks(&json!([booked]));
    s
}

#[test]
fn ac137e_coming_up_has_what_has_a_date_and_is_not_in_the_sheet_each_date_once_six_then_show_more() {
    let s = coming();
    let (_web, mut client) = opened(&s);
    client.shows("Platform leads");
    assert_eq!(
        rows(&mut client, COMING),
        [
            "Tue | 15 | Dec | Platform leads | Every week",
            "Wed | 16 | Dec | Port managers | Every week",
            "Wed | 23 | Dec | Review of Ravi Menon | Performance review",
            "Wed | 30 | Dec | Agree the number | Due",
            "Tue | 5 | Jan | Review of Noor Haddad | Performance review, no page yet",
            "Tue | 12 | Jan | Port sign-off | Milestone",
        ]
    );
    let also: Vec<String> = client.items(ALSO).iter().map(|leaves| leaves[0].clone()).collect();
    assert!(also.contains(&"Agree the number".to_owned()), "{also:?}");
    client.click("Show 2 more");
    let coming = rows(&mut client, COMING);
    assert_eq!(
        coming[6..],
        ["Wed | 20 | Jan | Book a room | Task", "Fri | 29 | Jan | Cut delays | Goal"]
    );
}

#[test]
fn ac137e_a_date_of_several_is_written_once() {
    let s = quiet();
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/a.md", &project("Alpha", &[("due", "2027-01-05")]));
    s.write("projects/b.md", &project("Beta", &[("due", "2027-01-05")]));
    let (_web, mut client) = opened(&s);
    client.shows("Alpha");
    assert_eq!(rows(&mut client, COMING), ["Tue | 5 | Jan | Alpha | Due | Beta | Due"]);
}

#[test]
fn ac137e_a_review_still_to_be_scheduled_today_is_coming_up() {
    let s = quiet();
    s.write(
        "resources/kim.md",
        &fm("Kim Berg", "resource", "active", &["person"], "review_cycle: 6m\nreview_anchor: 2026-12-09\n"),
    );
    let (_web, mut client) = opened(&s);
    client.shows("Review of Kim Berg");
    assert_eq!(rows(&mut client, COMING), ["Wed | 9 | Dec | Review of Kim Berg | Performance review, no page yet"]);
}

fn under_the_date(client: &mut Client) -> String {
    let leaves = client.leaves();
    let at = leaves.iter().position(|leaf| leaf == TODAY).expect("the date");
    leaves[at + 1].clone()
}

#[test]
fn ac137f_one_sentence_under_the_date_counts_in_words_what_is_late_and_soon() {
    let s = quiet();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\nowed_alert_days = 3\n");
    person(&s, "ines", "Ines Carvalho");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    s.write("projects/d2.md", &project("Order the shelves", &[("due", "2026-12-13")]));
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-02")]));
    let (_web, mut client) = opened(&s);
    client.shows("Renew the lease");
    assert_eq!(
        under_the_date(&mut client),
        "One thing is late, one has been owed too long, two are due within a week and you meet Ines today."
    );

    let s = quiet();
    let (_web, mut client) = opened(&s);
    client.shows("Nothing needs you today");
    assert_eq!(under_the_date(&mut client), "Nothing is late, owed or due soon.");

    let s = quiet();
    person(&s, "ines", "Ines Carvalho");
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    let (_web, mut client) = opened(&s);
    client.shows("1:1 with Ines");
    assert_eq!(under_the_date(&mut client), "You meet Ines today.");

    let s = quiet();
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/o2.md", &project("Return the keys", &[("due", "2026-12-06")]));
    let (_web, mut client) = opened(&s);
    client.shows("Return the keys");
    assert_eq!(under_the_date(&mut client), "Two things are late.");

    let s = quiet();
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    for (slug, name) in [("ines", "Ines Carvalho"), ("sam", "Sam Roe"), ("ravi", "Ravi Menon")] {
        person(&s, slug, name);
    }
    for (slug, title, due) in [
        ("o1", "Renew the lease", "2026-12-05"),
        ("o2", "Return the keys", "2026-12-06"),
        ("d1", "Book the train", "2026-12-10"),
    ] {
        s.write(&format!("projects/{slug}.md"), &project(title, &[("due", due)]));
    }
    meets(&s, "n-abc123", "1:1 with Ines", &["ines"], "2026-12-09", &[]);
    meets(&s, "n-abc124", "1:1 with Sam", &["sam"], "2026-12-09", &[]);
    meets(&s, "n-abc125", "Platform leads", &["ines", "ravi"], "2026-12-09", &[]);
    let (_web, mut client) = opened(&s);
    client.shows("Renew the lease");
    assert_eq!(
        under_the_date(&mut client),
        "Two things are late, one is due within a week and you meet Ines, Sam and Ravi today."
    );
}

fn token(doc: &Value, key: &str) -> [String; 2] {
    let token = list(&doc["tokens"]).iter().find(|token| token["key"] == key);
    let token = token.unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"]));
    ["detail", "remedy"].map(|part| token[part].as_str().expect("a text").replace('`', ""))
}

#[test]
fn ac137g_how_much_you_carry_has_each_limit_and_how_much_is_over_it_in_amber() {
    let s = clean_store(NOW);
    s.write("pinax.toml", "[limits.focus]\nmax = 1\n[limits.active]\nmax = 4\n[limits.tracking]\nmax = 1\n");
    for (slug, attention) in [("f1", "focus"), ("f2", "focus"), ("t1", "tracking"), ("t2", "tracking")] {
        s.write(&format!("projects/{slug}.md"), &project(slug, &[("attention", attention), ("next", "x")]));
    }
    s.write("projects/d1.md", &project("Book the train", &[("due", "2026-12-10")]));
    let (_web, mut client) = opened(&s);
    client.shows(CARRY);
    assert_eq!(
        rows(&mut client, CARRY),
        ["In focus | 2 of 1 | 1 over", "Active | 3 of 4", "Tracking | 2 of 1 | 1 over"]
    );
    assert_eq!(color(&mut client, "1 over"), color(&mut client, "Due tomorrow"), "over a limit is amber, as soon is");
}

fn mentions(client: &mut Client, doc: &Value, key: &str) {
    let text = client.text();
    let foot = text.split_once(ABOUT).map(|(_, foot)| foot).unwrap_or_default();
    for part in token(doc, key) {
        assert!(foot.contains(&part), "expected {part:?} of {key} under {ABOUT} in:\n{text}");
    }
}

#[test]
fn ac137g_about_your_store_is_there_only_for_a_source_s_token_with_what_to_type() {
    let s = clean_store(NOW);
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    s.write("projects/q1.md", &page("Learn to sail", "project", "active", "2026-11-15", &[("verified", "\"\"")]));
    s.commit_on("2026-12-01", "a page");
    let (_web, mut client) = opened(&s);
    client.shows("Learn to sail");
    let doc = s.day(&[]);
    assert!(list(&doc["tokens"]).iter().any(|token| token["key"] == "unverified"), "{}", doc["tokens"]);
    assert!(!client.text().contains(ABOUT), "a token of no source: {}", client.text());

    s.dstask_mode("exit1");
    client.reload();
    client.shows(ABOUT);
    mentions(&mut client, &s.day(&[]), "dstask");
    s.dstask_mode("json");
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait"], "2026-12-07")]));
    client.reload();
    client.shows("Send the notes");
    mentions(&mut client, &s.day(&[]), "dstask_unmatched");

    let s = quiet();
    s.git_init();
    s.commit_on("2026-12-01", "store");
    s.write("PERSONAL.md", "# Personal\n");
    s.commit_on("2026-12-02", "theirs");
    s.bare_remote();
    s.git(&["reset", "-q", "--hard", "HEAD~1"]).ok();
    s.write("log.md", "# Log\n");
    s.commit_on("2026-12-02", "log");
    let (_web, mut client) = opened(&s);
    client.shows(ABOUT);
    let doc = s.day(&[]);
    for key in ["hooks", "encryption", "behind", "ahead"] {
        mentions(&mut client, &doc, key);
    }

    let s = quiet();
    let (_web, mut client) = opened(&s);
    client.shows(ABOUT);
    mentions(&mut client, &s.day(&[]), "clock");
}

#[test]
fn ac137g_the_page_says_neither_the_balance_a_limit_on_a_row_nor_a_next_milestone() {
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
    let (_web, mut client) = opened(&s);
    client.shows("Idle");
    let text = told(&mut client);
    for gone in [line.as_str(), "Over your limit"] {
        assert!(!text.contains(gone), "{gone:?} in:\n{text}");
    }
    let listed = rows(&mut client, ALSO).join("\n");
    assert!(listed.contains("Cross the Alps") && !listed.contains("port sign-off"), "{listed}");
}

#[test]
fn ac137i_the_groups_order_dates_and_words_come_from_the_server() {
    let s = quiet();
    let (_web, mut client) = opened(&s);
    client.shows("Nothing needs you today");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    s.write("projects/a.md", &project("Alpha", &[("due", "2026-12-31")]));
    s.write("projects/z.md", &project("Zed", &[("due", "2026-12-30")]));
    client.reload();
    client.shows("Zed");
    let heard = client.traffic();
    let said = heard.iter().rfind(|heard| heard.url.ends_with("/api/day") && heard.body.contains("Renew the lease")).expect("the day heard");
    for word in ["Late", "4 days late", "One thing is late.", "Due 30 December", "Wed", "Thu", "Dec"] {
        assert!(said.body.contains(word), "expected {word:?} from the server in {}", said.body);
    }
    let at = |word: &str| said.body.find(word).expect("a title");
    assert!(at("\"Zed\"") < at("\"Alpha\""), "by due date, as the server orders them: {}", said.body);
}

#[track_caller]
fn accessible(client: &mut Client, scheme: &str) {
    assert_eq!(client.violations(), json!([]), "in {scheme}");
    let audit = client.audit();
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
    let at = document.querySelector('li');
    while (at && /^(transparent|rgba\\(.*, 0\\))$/.test(getComputedStyle(at).backgroundColor)) at = at.parentElement;
    const [red, green, blue] = getComputedStyle(at ?? document.body).backgroundColor.match(/[\\d.]+/g).map(Number);
    return (red + green + blue) / 3;
})()";

#[test]
fn ac137i_the_day_reads_in_light_and_dark_and_what_is_beside_the_sheet_falls_below_it_when_narrow() {
    let s = told_apart();
    s.write("projects/long.md", &project(&"Unbroken".repeat(20), &[]));
    s.write("projects/far.md", &project("Far off", &[("due", "2027-03-01")]));
    let mut backdrops = Vec::new();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        let mut client = s.client();
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows(TODAY);
        accessible(&mut client, scheme);
        assert_eq!(client.eval(OVERFLOW), 0, "wide, in {scheme}");
        assert_eq!(client.eval(BESIDE), "beside", "wide, in {scheme}");
        client.resize(760, 900);
        assert_eq!(client.eval(OVERFLOW), 0, "narrow, in {scheme}");
        assert_eq!(client.eval(BESIDE), "below", "narrow, in {scheme}");
        accessible(&mut client, scheme);
        assert_eq!(client.complaints(), Vec::<String>::new());
        backdrops.push(client.eval(BACKDROP).as_f64().expect("a colour"));
    }
    assert!(backdrops[0] > 200.0 && backdrops[1] < 60.0, "light, then dark: {backdrops:?}");
}

const OPENS: &str = "(says) => {
    const at = [...document.querySelectorAll('li *')].find((at) => at.childElementCount === 0 && at.textContent === says);
    at.scrollIntoView({ block: 'center' });
    const { left, top, width, height } = at.getBoundingClientRect();
    return document.elementFromPoint(left + width / 2, top + height / 2).closest('a')?.getAttribute('href') ?? null;
}";

#[test]
fn ac137h_the_whole_row_opens_its_page_and_one_with_no_page_opens_nothing() {
    let s = told_apart();
    let (_web, mut client) = opened(&s);
    client.shows("Customs pilot");
    for says in ["Customs pilot", "Next: sign the agreement", "5 days late"] {
        assert_eq!(client.eval(&format!("({OPENS})({says:?})")), "/projects/o1.md", "{says}");
    }
    assert_eq!(client.eval(&format!("({OPENS})('Owed for 2 days')")), Value::Null);
}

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

#[test]
fn ac137i_the_whole_day_is_reached_by_keyboard_alone() {
    let s = told_apart();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1024, 260));
    client.shows("Customs pilot");
    assert_eq!(client.eval(ENDS_IN_VIEW), false, "the day is taller than the window");
    client.press("End");
    assert_eq!(client.eval(ENDS_IN_VIEW), true, "the End key brings the last row into view");
    assert_eq!(client.eval(CLICKABLE_BUT_UNREACHABLE), json!([]));
    let controls = client.eval(CONTROLS).as_u64().expect("a count");
    for _ in 0..controls {
        client.press("Tab");
        client.eval(FOCUSED);
    }
    assert_eq!(client.eval(FOCUSED), json!(controls), "Tab reaches each control");
}

#[test]
fn ac137b_the_day_s_own_text_keeps_the_balance_the_limits_and_the_new_order() {
    let s = Sandbox::new().at(NOW).with_dstask();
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

#[test]
fn ac137a_a_clean_store_shows_only_the_date_and_that_nothing_needs_you() {
    let s = clean_store(NOW);
    assert_eq!(s.day(&[])["tokens"], json!([]));
    let (_web, mut client) = opened(&s);
    client.shows("Nothing needs you today");
    let leaves = client.leaves();
    for absent in ["Late", "Soon", "If there is time", WAITING, ALSO, COMING, ABOUT] {
        assert!(!leaves.contains(&absent.to_owned()), "{absent} in {leaves:?}");
    }
    let headed = |pair: &[String]| pair[0] == "In focus" && pair[1].parse::<u32>().is_ok();
    assert!(!leaves.windows(2).any(headed), "{leaves:?}");
}

#[test]
fn ac137b_a_meeting_of_today_stands_in_soon_though_an_older_one_was_never_closed() {
    let s = quiet();
    person(&s, "pat", "Pat Doe");
    meets(&s, "n-abc123", "Pat and me", &["pat"], "2026-12-08", &[]);
    s.write("resources/n-abc123/2026-12-09-n-abc123.md", &meeting_with("n-abc123", "2026-12-09", "planned", &[], &[]));
    let reasons: Vec<Value> = list(&s.day(&[])["pick"]).iter().map(|pick| pick["reason"].clone()).collect();
    assert_eq!(reasons, [json!("overdue"), json!("meeting_today")]);
    let (_web, mut client) = opened(&s);
    assert_eq!(rows(&mut client, "Soon"), ["Pat and me | Nothing to talk about yet | Today"]);
    client.shows("One thing is late and you meet Pat today.");
    assert!(!client.leaves().contains(&COMING.to_owned()), "{}", client.text());
}

#[test]
fn ac137a_what_is_owed_or_in_focus_and_due_within_seven_days_is_soon_and_says_when() {
    let s = quiet();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    person(&s, "ines", "Ines Carvalho");
    let mut notes = owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-08");
    notes["due"] = json!("2026-12-09T12:00:00Z");
    s.tasks(&json!([notes]));
    let fields = [("due", "2026-12-10"), ("attention", "focus"), ("next", "go")];
    s.write("projects/a.md", &project("Paint", &fields));
    let (_web, mut client) = opened(&s);
    assert_eq!(rows(&mut client, "Soon"), ["Paint | Next: go | Due tomorrow", "Send the notes | To Ines Carvalho | Today"]);
    client.shows("Two things are due within a week.");
}

#[test]
fn ac137f_work_in_its_lead_past_seven_days_is_not_said_to_be_due_within_a_week() {
    let s = quiet();
    s.write("pinax.toml", "[due]\nlead_days = 14\n");
    s.write("projects/a.md", &project("Alpha", &[("due", "2026-12-20")]));
    let (_web, mut client) = opened(&s);
    client.shows("One thing is due soon.");
}

#[test]
fn ac137a_a_focus_area_no_pick_shows_stands_in_focus() {
    let s = quiet();
    s.write("pinax.toml", "[day]\npick_max = 1\nfocus_reserve = 0\n");
    s.write("projects/o1.md", &project("Renew the lease", &[("due", "2026-12-05")]));
    let fields = [("attention", "focus"), ("next", "walk it")];
    s.write("areas/yard.md", &page("The yard", "area", "active", "2026-12-08", &fields));
    let (_web, mut client) = opened(&s);
    counted(&mut client, "In focus", "1");
    client.click("Show 1 more");
    assert_eq!(rows(&mut client, "In focus"), ["The yard | Next: walk it"]);
}

#[test]
fn ac137e_a_milestone_of_a_page_that_is_not_work_is_not_coming_up() {
    let s = quiet();
    let notes = fm("Notes", "resource", "active", &[], "");
    s.write("resources/notes.md", &with_milestone(notes, "2026-12-20", "not work"));
    let (_web, mut client) = opened(&s);
    assert!(!client.text().contains("not work"), "{}", client.text());
}

#[test]
fn ac137c_a_person_is_named_by_their_own_page_and_two_of_one_first_name_by_their_full_names() {
    let s = quiet();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    person(&s, "sam-roe", "Sam Roe");
    person(&s, "sam-hill", "Sam Hill");
    person(&s, "ines", "Ines Carvalho");
    s.write("projects/ines.md", &project("Onboard the new hand", &[]));
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "ines"], "2026-12-08")]));
    meets(&s, "n-abc123", "Berths", &["sam-roe"], "2026-12-09", &[]);
    meets(&s, "n-abc124", "Cranes", &["sam-hill"], "2026-12-09", &[]);
    let (_web, mut client) = opened(&s);
    client.shows("You meet Sam Roe and Sam Hill today.");
    client.shows("To Ines Carvalho");
}

#[test]
fn ac137e_a_review_says_whose_it_is() {
    let s = quiet();
    person(&s, "ravi", "Ravi Menon");
    let fields = "due: 2027-01-30\nsubject: \"[[ravi]]\"\n";
    s.write("resources/winter.md", &fm("Review", "resource", "planned", &["perf-review"], fields));
    let (_web, mut client) = opened(&s);
    assert_eq!(rows(&mut client, COMING), ["Sat | 30 | Jan | Review of Ravi Menon | Performance review"]);
}

#[test]
fn ac137f_with_no_pick_the_day_says_so_above_what_no_pick_shows() {
    let s = quiet();
    s.write("projects/a.md", &page("Alpha", "project", "active", "2026-12-08", &[("attention", "focus")]));
    let (_web, mut client) = opened(&s);
    client.shows("Nothing needs you today");
    counted(&mut client, "In focus", "1");
    let leaves = client.leaves();
    let at = |said: &str| leaves.iter().position(|leaf| leaf == said).expect(said);
    assert!(at("Nothing needs you today") < at("In focus"), "{leaves:?}");
    assert!(!client.text().contains("is below"), "{}", client.text());
}

#[test]
fn ac137a_quiet_work_due_beyond_what_counts_as_soon_stays_if_there_is_time() {
    let s = quiet();
    s.write("pinax.toml", "[due]\nwindow_days = 3\n");
    s.write("projects/a.md", &page("Alpha", "project", "active", "2026-10-01", &[("due", "2026-12-14")]));
    let (_web, mut client) = opened(&s);
    client.shows("Alpha");
    counted(&mut client, "If there is time", "1");
    client.shows("Nothing is late, owed or due soon.");
}
