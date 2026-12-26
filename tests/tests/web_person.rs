use pinax_spec::reading::{SHAPES, above, at, bar, blocks, headings, in_order, reads_well, shows_a_block, under};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, project};
use pinax_spec::{
    Asking, Client, Sandbox, evidence_page, fm, meeting_with, path_of_meeting, review_page, series_page, task, words,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const PAT: &str = "resources/pat-doe.md";

const ONE: &str = "n-abc123";

const GROUP: &str = "n-abc124";

const SUMMARY: &str = "Runs the crane crew.";

const BETWEEN: &str = "Between you";

const TALKS: &str = "1:1s";

const ALSO: &str = "Also in";

const HELD: &str = "Held";

const PERFORMANCE: &str = "Performance";

const SHOW: &str = "Show evidence";

const EVER: &str = "All that was ever saved";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const SAM: &str = "resources/sam-roe.md";

const ROUTE: &str = "projects/route.md";

const DAY: &str = "Wednesday 9 December";

const MINE: [&str; 2] = ["they-wait", "pat-doe"];

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const WORKED: &str = "Changed 8 days ago";

const NOTHING_SAID: &[&str] = &[];

fn person(name: &str, extra: &str) -> String {
    fm(name, "resource", "active", &["person"], &format!("summary: {SUMMARY}\n{extra}"))
}

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    build_store(&s);
    s
}

fn build_store(s: &Sandbox) {
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
}

fn meets(s: &Sandbox, sid: &str, title: &str, with: &[&str]) {
    s.write(&format!("resources/{sid}.md"), &series_page(title, with, ""));
}

fn meeting(s: &Sandbox, sid: &str, date: &str, status: &str, topics: &[&str], decisions: &[&str]) {
    s.write(&path_of_meeting(sid, date), &meeting_with(sid, date, status, topics, decisions));
}

fn held(s: &Sandbox, sid: &str, date: &str, topics: &[&str], decisions: &[&str]) {
    meeting(s, sid, date, "done", topics, decisions);
}

fn said(client: &mut Client, list: &str) -> Vec<String> {
    client.items(list).iter().map(|leaves| leaves.join(" ")).collect()
}

fn band(client: &mut Client) -> String {
    let leaves = client.leaves();
    let Some(from) = leaves.iter().position(|leaf| leaf.starts_with("Next meeting")) else { return String::new() };
    let to = leaves[from..].iter().position(|leaf| leaf == SUMMARY).expect("the summary after the band");
    leaves[from..from + to].join(" ")
}

fn path_of(client: &mut Client) -> String {
    client.eval("location.pathname").as_str().expect("a path").to_owned()
}

fn color_of(client: &mut Client, words: &str) -> [u64; 3] {
    let color = client.eval(&format!(
        "getComputedStyle([...document.querySelectorAll('main *')].findLast((at) => at.textContent.trim() === {words:?}))
            .color.match(/[\\d.]+/g).slice(0, 3).map(Number)"
    ));
    serde_json::from_value(color).expect("red, green and blue")
}

fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn names_of_icon(client: &mut Client, name: &str) -> Value {
    client.eval(&format!("document.querySelectorAll('main [role=img][aria-label=\"{name}\"]').length"))
}

fn list(of: &Value) -> &[Value] {
    of.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn text(of: &Value) -> Option<String> {
    of.as_str().map(str::to_owned)
}

fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn band_of(sheet: &Value) -> String {
    let band = &sheet["to_come"];
    let more = band["more"].as_u64().filter(|more| *more > 0).map(|more| format!("{more} more"));
    let topics = list(&band["topics"]).iter().map(|topic| Some(words(topic).join(" ")));
    let adds = band["adds"].is_object().then(|| "Add".to_owned());
    joined([text(&band["label"]), text(&band["at"]["said"]), text(&band["day"]["said"]), text(&band["of"])].into_iter().chain(topics).chain([more, adds]))
}

fn sides_of(sheet: &Value) -> Vec<(String, Vec<String>)> {
    let promise = |of: &Value| joined([text(&of["said"]), text(&of["since"]["said"]), text(&of["settles"]["name"])]);
    let side = |of: &Value| (text(&of["name"]).expect("a name"), list(&of["promises"]).iter().map(promise).collect());
    list(&sheet["talking"]["between"]).iter().map(side).collect()
}

fn held_of(sheet: &Value) -> Vec<String> {
    let row = |of: &Value| {
        let said = |of: &Value| list(of).iter().map(|said| words(said).join(" ")).collect::<Vec<_>>();
        let topics = Some(said(&of["topics"]).join(" · ")).filter(|topics| !topics.is_empty());
        joined([text(&of["day"]["said"])].into_iter().chain(said(&of["decisions"]).into_iter().map(Some)).chain([topics]))
    };
    list(&sheet["talking"]["talks"]["rows"]).iter().map(row).collect()
}

fn regular_of(of: &Value) -> Vec<String> {
    list(of).iter().map(|of| joined([text(&of["page"]["title"]), text(&of["held"])])).collect()
}

#[derive(Debug, PartialEq)]
struct Talks {
    often: String,
    held: Vec<String>,
    regular: Vec<String>,
    also: Vec<String>,
}

fn talks_of(sheet: &Value) -> Talks {
    let talks = &sheet["talking"]["talks"];
    Talks {
        often: words(&talks["often"]["said"]).join(" "),
        held: held_of(sheet),
        regular: regular_of(&talks["regular"]),
        also: regular_of(&sheet["talking"]["groups"]),
    }
}

fn talks(often: &str, held: &[&str], regular: &[&str], also: &[&str]) -> Talks {
    let own = |of: &[&str]| of.iter().map(|text| (*text).to_owned()).collect();
    Talks { often: often.to_owned(), held: own(held), regular: own(regular), also: own(also) }
}

fn facts_of(sheet: &Value) -> Vec<String> {
    list(&sheet["facts"]).iter().map(|fact| words(&fact["said"]).join(" ")).collect()
}

fn performance_of(sheet: &Value) -> Vec<String> {
    let performance = &sheet["performance"];
    let (next, counted) = (&performance["next"], &performance["evidence"]);
    let earlier = list(&performance["earlier"]);
    let to_come = [next.is_object().then(|| "Next review".to_owned()), text(&next["on"]["said"]), text(&next["said"])];
    let before = (!earlier.is_empty()).then(|| "Earlier reviews".to_owned());
    let saved = [text(&counted["said"]), text(&counted["last"])];
    let told = to_come.into_iter().chain([before]).chain(earlier.iter().map(|review| text(&review["said"]))).chain(saved);
    told.flatten().collect()
}

#[test]
fn ac139a_the_band_has_the_first_meeting_planned_with_them_and_how_far_off_it_is() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let now_and_then = series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w\n", "");
    s.write(&format!("resources/{ONE}.md"), &now_and_then);
    meeting(&s, ONE, "2026-12-02", "archived", &["Never held"], &[]);
    held(&s, ONE, "2026-12-01", &["Long over"], &[]);
    let ended = series_page("Walks", &["pat-doe"], "").replace("status: active", "status: archived");
    s.write("resources/n-abc125.md", &ended);
    meeting(&s, "n-abc125", "2026-05-05", "planned", &["Left behind"], &[]);
    assert_eq!(app.sheet(PAT)["to_come"], Value::Null, "nothing is planned");
    let four = ["One", "Two", "Three", "Four"];
    for (date, topics, told) in [
        ("2027-01-05", &[][..], "Next meeting, in 27 days 5 January 2027 Add"),
        ("2026-12-10", &four, "Next meeting, in 1 day 10 December One Two Three Four Add"),
        ("2026-12-09", &four[..1], "Next meeting Today 9 December One Add"),
        ("2026-12-08", &four[..1], "Next meeting 1 day late 8 December One Add"),
        ("2026-12-05", &four[..1], "Next meeting 4 days late 5 December One Add"),
    ] {
        meeting(&s, ONE, date, "planned", topics, &[]);
        assert_eq!(band_of(&app.sheet(PAT)), told);
    }
}

#[test]
fn ac139a_a_group_s_meeting_is_named_and_one_with_them_alone_has_all_its_topics() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meets(&s, GROUP, "Harbour weekly", &["sam-roe", "pat-doe"]);
    meets(&s, "n-abc125", "Sam and me", &["sam-roe"]);
    meeting(&s, "n-abc125", "2026-12-10", "planned", &["Not with Pat"], &[]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Who learns the **crane**", "The talk in [[route]]"], &[]);
    meeting(&s, ONE, "2026-12-30", "planned", &["Too far ahead"], &[]);
    let path = of_the_group(&s);
    s.write(ROUTE, &project("The route", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(band_of(&app.sheet(PAT)), OF_THE_GROUP);
    std::fs::remove_file(s.store().join(&path)).expect("the group's meeting removed");
    let group = format!("resources/{GROUP}.md");
    s.write(&group, &s.read(&group).replace("cadence: 1w", "cadence: 4w"));
    let own = "Next meeting, in 7 days 16 December Who learns the crane The talk in The route Add";
    assert_eq!(band_of(&app.sheet(PAT)), own);
}

const OF_THE_GROUP: &str =
    "Next meeting, in 2 days 11 December Harbour weekly The rota The fuel dock Winter hours The buoys 2 more Add";

fn of_the_group(s: &Sandbox) -> String {
    let topics = ["The rota", "↩ 2026-12-02#abc123 — The fuel dock", "Winter hours", "The buoys", "The ferry", "The bell"];
    meeting(s, GROUP, "2026-12-11", "planned", &topics, &[]);
    let path = path_of_meeting(GROUP, "2026-12-11");
    s.write(&path, &s.read(&path).replace("- [ ] The rota", "- [ ] ~~Dropped~~\n- [x] Talked through\n- [ ] The rota"));
    path
}

#[test]
fn ac139b_what_each_owes_the_other_is_told_by_age_and_as_too_long_past_the_limit() {
    let s = store();
    s.write("pinax.toml", TAGS);
    s.write("resources/ada.md", &person("Ada Lind", "owed_alert_days: 1\n"));
    s.write(&format!("resources/{GROUP}.md"), &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "task_tag: harbour\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &MINE, "2026-12-04"),
        owed(2, "Ask for a room", &["they-wait", "Pat-Doe"], "2026-12-03"),
        owed(3, "Print the rota", &["they-wait", "harbour"], "2026-12-08"),
        owed(4, "Write it today", &MINE, "2026-12-09"),
        owed(5, "Two names", &THEIRS, "2026-11-01"),
        owed(6, "Not between them", &["they-wait", "sam-roe"], "2026-11-01"),
        owed(7, "Not a promise", &["pat-doe"], "2026-11-01"),
        owed(8, "The plan for both", &["they-wait", "pat-doe", "ada"], "2026-12-07"),
    ]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let mine = [
        "Ask for a room 6 days, too long Sent",
        "Send the notes 5 days Sent",
        "The plan for both 2 days, too long Sent",
        "Print the rota 1 day Sent",
        "Write it today Today Sent",
    ];
    let sides = [("You owe Pat", &mine[..]), ("Pat owes you", &["Two names 38 days Got it"])];
    is_between(&mut app, &sides, "what they owe has no limit");
    let day = s.day(&[]);
    let late = day["sections"]["owed"].as_array().expect("a list").iter().filter(|item| {
        let flags = item["flags"].as_array().expect("a list");
        item["people"].as_array().expect("a list").contains(&json!("pat-doe")) && flags.contains(&json!("owed_alert"))
    });
    assert_eq!(late.count(), 2, "too long is what the day alerts to");
}

#[track_caller]
fn is_between(app: &mut Asking, sides: &[(&str, &[&str])], when: &str) {
    let own = |(name, promises): &(&str, &[&str])| ((*name).to_owned(), promises.iter().map(|said| (*said).to_owned()).collect());
    assert_eq!(sides_of(&app.sheet(PAT)), sides.iter().map(own).collect::<Vec<_>>(), "{when}");
}

#[test]
fn ac139b_the_limit_the_tags_and_the_tasks_there_are_say_what_stands_between_you() {
    let s = store();
    s.write("pinax.toml", TAGS);
    let notes = |tags: &[&str], on: &str| json!([owed(1, "Send the notes", tags, on)]);
    s.tasks(&notes(&MINE, "2026-12-03"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (limit, told) in [("", "6 days, too long"), ("owed_alert_days: 10\n", "6 days"), ("owed_alert_days: 0\n", "6 days")] {
        s.write(PAT, &person("Pat Doe", limit));
        let told = format!("Send the notes {told} Sent");
        let sides = [("You owe Pat", &[told.as_str()][..]), ("Pat owes you", &[])];
        is_between(&mut app, &sides, limit);
    }
    s.tasks(&notes(&THEIRS, "2026-12-08"));
    let sides = [("You owe Pat", NOTHING_SAID), ("Pat owes you", &["Send the notes 1 day Got it"])];
    is_between(&mut app, &sides, "a side with nothing is there");
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"\"\n");
    s.tasks(&notes(&MINE, "2026-12-08"));
    let one = [("You owe Pat", &["Send the notes 1 day Sent"][..])];
    is_between(&mut app, &one, "a side whose tag is empty is not");
    let off = "[tasks]\nowed_tag = \"\"\nwaiting_tag = \"\"\n";
    for (config, when) in [(off, "with both tags empty"), ("[tasks]\nenabled = false\nowed_tag = \"they-wait\"\n", "with tasks off")] {
        s.write("pinax.toml", config);
        owes_nothing(&mut app, when);
    }
    s.write("pinax.toml", TAGS);
    assert_eq!(sides_of(&app.sheet(PAT)).len(), 2);
    s.unreadable_task();
    owes_nothing(&mut app, "with a task that cannot be read");
    s.readable_again();
    s.tasks(&json!([]));
    owes_nothing(&mut app, "with no task");
}

#[test]
fn ac197f_a_person_s_page_has_its_two_sides_in_a_store_that_sets_no_tag() {
    let s = store();
    s.write("pinax.toml", "");
    s.tasks(&json!([
        owed(1, "Send the notes", &["owed", "pat-doe"], "2026-12-08"),
        owed(2, "Read the chart", &["waiting", "pat-doe"], "2026-12-08"),
    ]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sides = [("You owe Pat", &["Send the notes 1 day Sent"][..]), ("Pat owes you", &["Read the chart 1 day Got it"])];
    is_between(&mut app, &sides, "with no tag set");
}

#[track_caller]
fn owes_nothing(app: &mut Asking, when: &str) {
    let answer = app.page(PAT);
    assert_eq!(answer["page"]["laid"]["sheet"]["talking"], Value::Null, "{when}");
    assert!(!answer.to_string().contains("owe"), "{when}: {answer}");
}

#[test]
fn ac139c_the_last_held_with_them_alone_and_the_groups_they_are_part_of() {
    let s = store();
    s.write(ROUTE, &project("The route", &[]));
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
    meets(&s, "n-abc126", "Crane crew", &["sam-roe", "pat-doe"]);
    held(&s, GROUP, "2026-12-08", &["Not with Pat alone"], &["Not theirs"]);
    meeting(&s, ONE, "2026-12-03", "archived", &["Never held"], &["Never so"]);
    held(&s, ONE, "2025-11-25", &["A year ago"], &[]);
    held(&s, ONE, "2026-11-18", &["How the week went"], &[]);
    held(&s, ONE, "2026-11-25", &["What to tell the port"], &["Pat tells the **port managers** why"]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Still ahead"], &["Not yet"]);
    talked(&s);
    s.write("resources/cy.md", &person("Cy Holm", ""));
    meets(&s, "n-abc130", "Cy and me", &["cy"]);
    held(&s, "n-abc130", "2026-12-02", &[], &NESTED);
    held(&s, "n-abc130", "2026-11-25", &[], &[]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let last = [
        "2 December Ostrand waits for The route , and so does the crew Pat is away until 4 January \
         Tides · Time off · Who learns the crane",
        "25 November Pat tells the port managers why What to tell the port",
        "18 November How the week went",
    ];
    let also = ["Crane crew", "Harbour weekly"];
    let of_pat = app.sheet(PAT);
    assert_eq!(talks_of(&of_pat), talks("Every week", &last, &["Pat and me All 4 held"], &also));
    let cy = app.sheet("resources/cy.md");
    let decided = "2 December Two ships a week at most only from January ring twice So said the port. Go by sea <!-- x -->";
    assert_eq!(held_of(&cy), [decided, "25 November"], "all that was decided");
}

const NESTED: [&str; 2] = [
    "Two ships a week <!-- ask\n  Sam --> at most\n  - only from January\n\n  ```\n  ring twice\n  ```\n\n  So said the port.",
    "Go by `sea <!-- x -->`",
];

fn talked(s: &Sandbox) {
    let topics = ["Tides", "Time off", "Who learns the crane"];
    let decisions = ["Ostrand waits for [[route]],\n  and so does the crew", "Pat is away until 4 January"];
    held(s, ONE, "2026-12-02", &topics, &decisions);
    let path = path_of_meeting(ONE, "2026-12-02");
    s.write(&path, &s.read(&path).replace("- [ ] Tides", "- [ ] ~~Dropped~~\n- [x] Tides"));
}

const WALKS: &str = "n-abc125";

fn walked(s: &Sandbox) {
    meets(s, ONE, "Pat and me", &["pat-doe"]);
    meets(s, WALKS, "Walks with Pat", &["pat-doe"]);
    let days = [(ONE, "2026-11-11", "Fourth"), (ONE, "2026-11-18", "Third"), (WALKS, "2026-11-25", "Second"), (ONE, "2026-12-02", "First")];
    for (sid, date, topic) in days {
        held(s, sid, date, &[topic], &[]);
    }
}

#[test]
fn ac139c_two_regular_1_1s_are_each_named_and_one_that_ended_leaves_what_was_held() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meeting(&s, ONE, "2026-12-16", "planned", &["The rota"], &[]);
    let none = talks("Every week", &[], &["Pat and me None held yet"], &[]);
    assert_eq!(talks_of(&app.sheet(PAT)), none, "with nothing held yet");

    walked(&s);
    let two = talks(
        "",
        &["2 December First", "25 November Second", "18 November Third"],
        &["Pat and me All 3 held", "Walks with Pat All 1 held"],
        &[],
    );
    assert_eq!(talks_of(&app.sheet(PAT)), two, "how often is told of one alone");
    let walks = format!("resources/{WALKS}.md");
    s.write(&walks, &s.read(&walks).replace("status: active", "status: archived"));
    let group = series_page("Harbour weekly", &["sam-roe", "pat-doe"], "").replace("status: active", "status: done");
    s.write(&format!("resources/{GROUP}.md"), &group);
    assert_eq!(talks_of(&app.sheet(PAT)), two, "what was held stays, and a group that ended is no regular meeting");

    assert_eq!(app.sheet(SAM)["talking"], Value::Null);
    meets(&s, "n-abc126", "Port sync", &["sam-roe", "pat-doe"]);
    let of_sam = app.sheet(SAM);
    assert_eq!((&of_sam["talking"]["talks"], talks_of(&of_sam)), (&Value::Null, talks("", &[], &[], &["Port sync"])));
    let ended = series_page("Sam and me", &["sam-roe"], "").replace("status: active", "status: archived");
    s.write("resources/n-abc129.md", &ended);
    assert_eq!(app.sheet(SAM)["talking"]["talks"], Value::Null, "one that ended with nothing held");
    held(&s, "n-abc129", "2026-12-01", &["The last one"], &[]);
    let last = talks("", &["1 December The last one"], &["Sam and me All 1 held"], &["Port sync"]);
    assert_eq!(talks_of(&app.sheet(SAM)), last, "one that ended is not every week");
}

#[test]
fn ac139d_a_regular_meeting_says_how_often_it_is_and_when_the_next_one_is() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.write("resources/n-abc125.md", &series_page("Now and then", &["pat-doe"], "").replace("cadence: 1w\n", ""));
    let answer = app.page("resources/n-abc125.md");
    let of_it = &answer["page"]["laid"]["sheet"];
    assert_eq!((&of_it["talking"], &of_it["to_come"]), (&Value::Null, &Value::Null), "{answer}");
    let told = answer.to_string();
    assert!(!told.contains("Every ") && !told.contains("Next meeting"), "{answer}");

    let path = format!("resources/{ONE}.md");
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    for (date, facts, band) in [
        ("2026-12-16", &["Every week", "Next 16 December", WORKED][..], "Next meeting, in 7 days 16 December"),
        ("2026-12-09", &["Every week", "Next today", WORKED], "Next meeting Today 9 December"),
        ("2026-12-08", &["Every week", WORKED], "Next meeting 1 day late 8 December"),
    ] {
        meeting(&s, ONE, date, "planned", &[], &[]);
        let of_it = app.sheet(&path);
        assert_eq!((facts_of(&of_it), band_of(&of_it)), (facts.iter().map(|fact| (*fact).to_owned()).collect(), band.to_owned()));
    }
}

fn known(is_reviewed: bool) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    let mut tasks = vec![owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")];
    if is_reviewed {
        s.built_once("one with a review", |s| build_known(s, true));
        tasks.push(owed(2, "Finish [[n-abc127]] for Pat", &["they-wait", "pat-doe"], "2026-11-01"));
    } else {
        build_known(&s, false);
    }
    s.write("pinax.toml", TAGS);
    s.tasks(&json!(tasks));
    s
}

fn build_known(s: &Sandbox, is_reviewed: bool) {
    build_store(s);
    let cycle = if is_reviewed { "review_cycle: 6m\nreview_anchor: 2026-12-20\n" } else { "" };
    s.write(PAT, &(person("Pat Doe", cycle) + "\n## Context\n\nLikes tea.\n"));
    meets(s, ONE, "Pat and me", &["pat-doe"]);
    held(s, ONE, "2026-12-02", &["Tides"], &["Go by sea"]);
    let day = path_of_meeting(ONE, "2026-12-09");
    meeting(s, ONE, "2026-12-09", "planned", &["The rota"], &[]);
    let meeting = day.trim_end_matches(".md");
    let mut log = format!("# Log\n\n- 2026-12-05 — met [[pat-doe]], [[{ONE}]] and [[{meeting}]]\n");
    s.write("log.md", &log);
    s.git_init();
    s.commit_on("2026-12-05", "all but the review");
    if is_reviewed {
        let links = format!("\nSecret words of [[pat-doe]], [[{ONE}]] and [[{meeting}]].\n");
        let review = fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
        s.write("resources/n-abc127.md", &(review + &links));
        let line = format!("- 2026-12-02 — secret words, [[{meeting}]] and [[{ONE}]]");
        s.write("resources/n-abc128.md", &evidence_page(Some("pat-doe"), &[&line]));
        log += &format!("- 2026-12-07 — [[n-abc127]] of [[pat-doe]] begun after [[{meeting}]] of [[{ONE}]]\n");
        log += &format!("- 2026-12-06 — [[pat-doe]], [[{ONE}]] and [[{meeting}]]: a line in [[resources/n-abc128|the notes]]\n");
    }
    s.write("log.md", &log);
    s.commit_on("2026-12-07", "the review");
}

fn pages_read() -> [String; 4] {
    [PAT.to_owned(), format!("resources/{ONE}.md"), path_of_meeting(ONE, "2026-12-09"), path_of_meeting(ONE, "2026-12-02")]
}

fn read_of(s: &Sandbox) -> [Value; 4] {
    let web = s.serve(&[]);
    let mut app = web.asked_by(s);
    pages_read().map(|path| app.page(&path)["page"].clone())
}

#[test]
fn ac139f_a_person_with_a_review_and_evidence_is_told_as_one_without_but_for_its_dates_and_so_are_their_meetings() {
    let without = read_of(&known(false));
    assert!(without[..3].iter().all(|page| page.to_string().contains("met ")), "the log is sent: {without:?}");
    assert_eq!(facts_of(&without[0]["laid"]["sheet"]), ["Changed 4 days ago"]);
    let s = known(true);
    let check = |how: &str| {
        let mut with = read_of(&s);
        let sent = with[0].to_string();
        for word in ["in private", "ecret words", "the notes\"", "Finish"] {
            let is_the_promise = word == "the notes\"";
            assert_eq!(sent.matches(word).count(), usize::from(is_the_promise), "{word:?}, {how}: {sent}");
        }
        let of_pat = &mut with[0]["laid"]["sheet"];
        assert_eq!(performance_of(of_pat), ["Next review", "20 December", "in 11 days"], "{how}");
        assert_eq!(of_pat["performance"]["earlier"], json!([]), "{how}");
        assert_eq!(of_pat["performance"]["evidence"], Value::Null, "{how}");
        of_pat["performance"] = Value::Null;
        with[0]["version"] = without[0]["version"].clone();
        assert_eq!(with, without, "{how}");
    };
    check("as it is");
    s.write("pinax.toml", &format!("{TAGS}[contexts]\nmeetings = \"off\"\n"));
    check("whatever the switch says");
}

#[test]
fn ac139f_a_topic_or_a_decision_that_names_a_review_or_evidence_is_told_on_its_meeting_s_page_alone() {
    let s = known(true);
    names_it(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let of_pat = app.sheet(PAT);
    assert_eq!(words(&of_pat["body"]), ["Context", "Likes tea, says", "n-abc127", "."]);
    assert_eq!(band_of(&of_pat), "Next meeting Today 9 December The rota Add");
    assert_eq!(held_of(&of_pat), ["2 December Go by sea Tides"]);
    s.tasks(&json!([owed(2, "Finish [[n-abc127]] for Pat", &MINE, "2026-11-01")]));
    assert_eq!(app.sheet(PAT)["talking"]["between"], json!([]), "with no other task there is no block");
    let answer = app.page(&format!("resources/{ONE}.md"));
    assert_eq!(held_of(&answer["page"]["laid"]["sheet"]), ["2 December Go by sea Tides"]);
    let told = answer.to_string();
    assert!(!told.contains("n-abc127") && !told.contains("What"), "{told}");
    s.write(SAM, &person("Sam Roe", "").replace(SUMMARY, "Ready for more, see [[n-abc127]]"));
    meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
    let answer = app.page(&format!("resources/{GROUP}.md"));
    let near = list(&answer["page"]["laid"]["sheet"]["people"]);
    let near: Vec<_> = near.iter().map(|one| (&one["page"]["title"], &one["said"])).collect();
    assert_eq!(near, [(&json!("Pat Doe"), &json!(SUMMARY)), (&json!("Sam Roe"), &Value::Null)]);
    assert!(!answer.to_string().contains("Ready for more"), "nor is it sent: {answer}");
    let met = app.page(&path_of_meeting(ONE, "2026-12-02"));
    let body = words(&met["page"]["laid"]["sheet"]["body"]).join(" ");
    assert!(body.contains("Go over n-abc127") && body.contains("As noted"), "{body}");
    assert!(!met.to_string().contains("in private"), "its title is never sent: {met}");
}

fn names_it(s: &Sandbox) {
    s.write(PAT, &s.read(PAT).replace("Likes tea.", "Likes tea, says [[n-abc127]]."));
    held(s, ONE, "2026-12-02", &["Go over [[n-abc127]]", "Tides"], &["As [[resources/n-abc128|noted]]", "Go by sea"]);
    meeting(s, ONE, "2026-12-09", "planned", &["The rota", "What [[n-abc127]] says"], &[]);
}

const NAMED: [&str; 4] = ["in private", "ecret words", "See ", " see "];

#[track_caller]
fn no_word_is_sent(client: &mut Client) {
    let mut sent = client.traffic();
    sent.retain(|answer| !answer.url.contains("/assets/"));
    assert!(!sent.iter().any(|at| NAMED.iter().any(|word| at.body.contains(word))), "{sent:?}");
}

#[test]
fn ac139f_a_review_is_told_beside_a_person_and_their_1_1_by_its_neutral_path_alone() {
    let s = known(true);
    names_it(&s);
    s.write("projects/pay.md", &(project("Pay", &[]) + "\nFor [[pat-doe]] see [[n-abc127]]. And [[pat-doe]] again.\n"));
    s.write("projects/crew.md", &(project("Crew", &[]) + "\nWith [[pat-doe]]. See [[n-abc127]].\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let written_beside = |client: &mut Client| {
        for name in ["resources/n-abc127.md", "resources/n-abc128.md"] {
            s.write(name, &(s.read(name) + "\nMore secret words of [[pat-doe]].\n"));
            client.shows(&format!("{name} changed."));
        }
        assert_eq!(blocks(client, CHANGED), Vec::<String>::new());
        let text = client.text();
        assert!(!text.contains("in private") && !text.contains("ecret words"), "{text}");
        no_word_is_sent(client);
    };
    step(client, "the person's page, which names no topic, decision, task or sentence of a review", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, "Likes tea, says n-abc127.");
        assert_eq!(band(client), "Next meeting Today 9 December The rota Add");
        assert_eq!(said(client, "You owe Pat"), ["Send the notes 1 day Sent"]);
        assert_eq!(said(client, TALKS), ["2 December Go by sea Tides"]);
        assert_eq!(under(client, PERFORMANCE), ["Next review", "20 December", "in 11 days"]);
        assert_eq!(client.items("Mentioned in"), [vec!["Crew", "With Pat Doe."], vec!["Pay"]]);
        let sent = client.traffic();
        assert!(sent.iter().any(|answer| answer.body.contains("With ")), "the page's own answer is read");
        no_word_is_sent(client);
    });
    step(client, "both written beside the person's page", written_beside);
    step(client, "both written beside the page of their 1:1", |client| {
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        assert_eq!(said(client, HELD), ["2 December Go by sea Tides"]);
        written_beside(client);
    });
}

const PORT: &str = "resources/port.md";

const ADA: &str = "resources/ada.md";

fn at_work() -> Sandbox {
    let s = clean_store(NOW);
    let about = "\n## Context\n\nWants to lead [[route]].\n\nAsks [[sam-roe]].\n\n## Nothing yet\n\n## Likes\n\nTea.\n";
    s.write(PORT, &fm("The port", "resource", "active", &["org"], ""));
    s.write(SAM, &person("Sam Roe", ""));
    s.write(PAT, &(person("Pat Doe", "parent: \"[[port]]\"\nreview_cycle: 6m\n") + about));
    s.write(ROUTE, &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]] alone.\n"));
    let series = series_page("Pat and me", &["pat-doe"], "parent: \"[[pat-doe]]\"\n");
    s.write(&format!("resources/{ONE}.md"), &(series + "\n## Purpose\n\nTo talk.\n"));
    talked(&s);
    held(&s, ONE, "2026-11-25", &["What [[pat-doe]] saw"], &[]);
    held(&s, ONE, "2026-11-18", &[], &[]);
    held(&s, ONE, "2025-11-25", &["A year ago"], &[]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Still ahead"], &["Not yet"]);
    meets(&s, GROUP, "Harbour weekly", &["sam-roe", "pat-doe"]);
    of_the_group(&s);
    held(&s, GROUP, "2026-12-08", &["Not with Pat alone"], &["Not theirs"]);
    let now_and_then = series_page("Crane crew", &["sam-roe", "pat-doe"], "").replace("cadence: 1w\n", "");
    s.write("resources/n-abc126.md", &now_and_then);
    s.write("projects/talks.md", &(project("Better talks", &[]) + &format!("\nIt began in [[{ONE}|our talks]].\n")));
    s.write("log.md", &format!("# Log\n\n- 2026-12-07 — met [[pat-doe]]\n- 2026-12-06 — began [[{ONE}]]\n"));
    s.write(ADA, &person("Ada Lind", ""));
    meets(&s, "n-abc125", "Walks with Ada", &["ada"]);
    meets(&s, "n-abc127", "Ada and me", &["ada"]);
    held(&s, "n-abc125", "2026-11-25", &["Second"], &NESTED);
    s.write("resources/bo.md", &person("Bo Dahl", "owed_alert_days: 9\n"));
    meets(&s, "n-abc128", "Bo and me", &["bo"]);
    s.commit_on("2026-12-01", "all of it");
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([
        owed(1, "Send the notes", &MINE, "2026-12-04"),
        owed(2, "Ask for a room", &MINE, "2026-12-03"),
        owed(3, "Two names", &THEIRS, "2026-11-01"),
        owed(4, "Say which day", &["i-wait", "ada"], "2026-12-08"),
    ]));
    s
}

#[track_caller]
fn says_none_of(client: &mut Client, words: &[&str]) {
    let text = client.text();
    for word in words {
        assert!(!text.contains(word), "{word}: {text}");
    }
}

#[test]
fn ac139a_ac139b_ac139c_ac139e_a_person_s_page_has_what_is_planned_owed_held_and_written_with_them() {
    let s = at_work();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let series = format!("resources/{ONE}.md");
    step(client, "the person's page, in the order of a page of work, with no status and no details", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, SUMMARY);
        assert_eq!(above(client), json!([["The port", format!("/{PORT}")]]));
        assert_eq!(names_of_icon(client, "Person"), 1);
        assert_eq!(under(client, "Pat Doe"), ["Changed 8 days ago"]);
        in_order(client, &["Changed 8 days ago", "Next meeting, in 2 days", SUMMARY, BETWEEN]);
        let sections = [BETWEEN, TALKS, "Context", "Likes", "History"];
        assert_eq!(bar(client), sections);
        assert_eq!(headings(client), [&sections[..], &["Mentioned in"]].concat(), "no list of persons beside a person");
        assert_eq!(under(client, "Context"), ["Wants to lead", "The route", ".", "Asks", "Sam Roe", "."]);
        assert_eq!(said(client, "History"), ["7 December met Pat Doe"]);
        assert_eq!(
            client.items("Mentioned in"),
            [["The route", "It is drawn by Pat Doe alone."], ["1:1 with Pat — 2026-11-25", "What Pat Doe saw"]],
            "a page that stands on this one already is there only when its text names it"
        );
        says_none_of(client, &["Details", "Active", "Owner", "Status", "Review", "6m", "Nothing yet"]);
    });
    step(client, "what each owes the other, side by side, what is too long in red", |client| {
        assert_eq!(said(client, "You owe Pat"), ["Ask for a room 6 days, too long Sent", "Send the notes 5 days Sent"]);
        assert_eq!(said(client, "Pat owes you"), ["Two names 38 days Got it"]);
        let [red, green, blue] = color_of(client, "6 days, too long");
        assert!(red > 2 * green && red > 2 * blue, "red, not {red} {green} {blue}");
        assert_ne!(color_of(client, "5 days"), [red, green, blue]);
        let sides = "(() => {
            const [mine, theirs] = ['You owe Pat', 'Pat owes you'].map((name) =>
                [...document.querySelectorAll('main *')].findLast((at) => at.textContent === name).getBoundingClientRect());
            return mine.top === theirs.top && mine.right < theirs.left;
        })()";
        assert_eq!(client.eval(sides), true, "side by side");
    });
    step(client, "the last three held with them alone, and the groups", |client| {
        assert_eq!(
            said(client, TALKS),
            [
                "2 December Ostrand waits for The route , and so does the crew Pat is away until 4 January \
                 Tides · Time off · Who learns the crane",
                "25 November What Pat Doe saw",
                "18 November No topics or decisions here",
            ]
        );
        in_order(client, &[TALKS, "Every week", "2 December", "18 November", "All 4 held", ALSO, "Crane crew"]);
        says_none_of(client, &["Pat and me"]);
        assert_eq!(said(client, ALSO), ["Crane crew", "Harbour weekly"]);
    });
    step(client, "the band names the group and leads to its meeting", |client| {
        assert_eq!(band(client), OF_THE_GROUP);
        client.follow("11 December");
        client.shows("The bell");
        assert_eq!(path_of(client), format!("/{}", path_of_meeting(GROUP, "2026-12-11")));
        client.back();
        client.shows("All 4 held");
    });
    step(client, "a day leads to its meeting, and a group to its page", |client| {
        client.follow("25 November");
        client.shows("1:1 with Pat");
        assert_eq!(path_of(client), format!("/{}", path_of_meeting(ONE, "2026-11-25")));
        client.back();
        client.shows("All 4 held");
        client.follow("Harbour weekly");
        client.shows("Not theirs");
        assert_eq!(path_of(client), format!("/resources/{GROUP}.md"));
        client.back();
        client.shows("All 4 held");
    });
    step(client, "all that were held leads to the page of the 1:1, laid out like it", |client| {
        client.follow("All 4 held");
        client.shows("25 November 2025");
        assert_eq!(path_of(client), format!("/{series}"));
        assert_eq!(above(client), json!([["The port", format!("/{PORT}")], ["Pat Doe", format!("/{PAT}")]]));
        assert_eq!(names_of_icon(client, "Meeting"), 1);
        assert_eq!(under(client, "Pat and me"), ["Every week", "Next 16 December", "Changed 8 days ago"]);
        assert_eq!(bar(client), [HELD, "Purpose", "History"]);
        let all = [HELD, "Purpose", "History", "Mentioned in"];
        assert_eq!(headings(client), all, "the one person it is with stands above it already");
        assert_eq!(said(client, "History"), ["6 December began Pat and me"]);
        assert_eq!(client.items("Mentioned in"), [["Better talks", "It began in our talks."]]);
        says_none_of(client, &["Details", "Active", "Owner", "Status", "Cadence"]);
    });
    step(client, "all that was decided, two regular 1:1s each named, and a side with nothing", |client| {
        at(client, &web, ADA, TALKS);
        let decided = ["Two ships a week", "at most", "only from January", "ring twice", "So said the port.", "Go by", "sea <!-- x -->"];
        assert_eq!(client.items(TALKS)[0], [&["25 November"][..], &decided, &["Second"]].concat(), "all that was decided");
        in_order(client, &["Second", "Ada and me", "None held yet", "Walks with Ada", "All 1 held"]);
        says_none_of(client, &["Every week", ALSO]);
        assert_eq!(under(client, BETWEEN), ["You owe Ada", "Nothing", "Ada owes you", "Say which day", "1 day", "Got it"]);
        assert_eq!(band(client), "", "nothing is planned with them");
        client.follow("All 1 held");
        client.shows("Second");
        assert_eq!(path_of(client), "/resources/n-abc125.md");
    });
    step(client, "a regular 1:1 with nothing held yet says so", |client| {
        at(client, &web, "resources/bo.md", TALKS);
        assert_eq!(headings(client), [TALKS]);
        assert_eq!(under(client, TALKS)[..2], ["Every week", "None held yet"]);
        client.follow("None held yet");
        client.shows("Bo and me");
        assert_eq!(path_of(client), "/resources/n-abc128.md");
    });
    step(client, "a page set aside says so", |client| {
        for path in [PAT, &series] {
            s.write(path, &s.read(path).replace("status: active", "status: archived"));
            at(client, &web, path, "Set aside");
        }
    });
}

#[test]
fn ac139d_ac139g_a_regular_meeting_s_page_is_drawn_left_and_come_back_to_and_a_session_stands_beside_a_person() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    s.write(PAT, &(person("Pat Doe", "") + "\n## Context\n\nLikes tea.\n"));
    s.write(SAM, &person("Sam Roe", ""));
    s.write(ROUTE, &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]].\n"));
    let body = "\n## Purpose\n\nTo hear how it goes.\n\n## Agreements\n\nNobody is late.\n\n## Odds\n\nAnd ends.\n";
    let series = series_page("Harbour weekly", &["pat-doe", "sam-roe"], "summary: The crews, together\n");
    s.write(&format!("resources/{GROUP}.md"), &(series.replace("cadence: 1w", "cadence: 2w") + body));
    for n in 1..=9 {
        held(&s, GROUP, &format!("2026-11-0{n}"), &[&format!("Topic {n}")], &[]);
    }
    for n in 10..=13 {
        held(&s, GROUP, &format!("2026-11-{n}"), &[&format!("Topic {n}")], &[&format!("Choice {n}")]);
    }
    held(&s, GROUP, "2025-12-30", &["The oldest"], &[]);
    meeting(&s, GROUP, "2026-11-20", "archived", &["Never held"], &[]);
    meeting(&s, GROUP, "2026-12-16", "planned", &["One", "Two", "Three", "Four", "Five"], &[]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "how often it is, the next one, those held, then its sections", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, &format!("resources/{GROUP}.md"), "Purpose");
        let title = under(client, "Harbour weekly");
        assert_eq!(title, ["Start a session", "Every two weeks", "Next 16 December", "Changed 8 days ago"]);
        in_order(
            client,
            &["Every two weeks", "Next meeting, in 7 days", "16 December", "One", "Four", "1 more", "The crews, together", HELD],
        );
        assert_eq!(headings(client)[..4], [HELD, "Purpose", "Agreements", "Odds"]);
        assert_eq!(bar(client), [HELD, "Purpose", "Agreements", "Odds"]);
        assert_eq!(under(client, "Purpose"), ["To hear how it goes."]);
        assert_eq!(said(client, "People"), [format!("Pat Doe {SUMMARY}"), format!("Sam Roe {SUMMARY}")]);
    });
    step(client, "twelve of those held, then the rest", |client| {
        assert_eq!(under(client, HELD)[0], "14");
        let rows = said(client, HELD);
        assert_eq!((rows.len(), rows[0].as_str(), rows[11].as_str()), (12, "13 November Choice 13 Topic 13", "2 November Topic 2"));
        client.click("Show 2 more");
        client.shows("The oldest");
        let rows = said(client, HELD);
        assert_eq!(rows[12..], ["1 November Topic 1", "30 December 2025 The oldest"]);
    });
    step(client, "Back returns to where it was left, with what was opened", |client| {
        client.eval("scrollTo(0, 200)");
        assert_eq!(client.eval("scrollY"), 200, "the page is long enough to be left below its top");
        client.follow("12 November");
        client.shows("1:1 with Pat");
        client.back();
        client.shows("The oldest");
        client.until("scrollY === 200");
        assert_eq!(said(client, HELD).len(), 14);
        client.follow("30 December 2025");
        client.shows("1:1 with Pat");
        assert_eq!(path_of(client), format!("/{}", path_of_meeting(GROUP, "2025-12-30")));
    });
    step(client, "a session beside a person moves what is beside the page below it", |client| {
        at(client, &web, PAT, "It is drawn by Pat Doe.");
        assert_eq!(client.eval(BESIDE), "beside");
        client.choose("button", "Start a session");
        client.shows("ready");
        assert_eq!(client.eval(BESIDE), "below");
    });
}

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
        .getBoundingClientRect();
    return box('Mentioned in').top > box('Context').bottom ? 'below' : 'beside';
})()";

#[track_caller]
fn seen(client: &mut Client) {
    client.follow("Pinax");
    client.shows(DAY);
    client.back();
    client.shows(TALKS);
    assert_eq!([CHANGED, ADDED, REMOVED].map(|says| blocks(client, says).len()), [0, 0, 0]);
}

#[test]
fn ac139g_a_change_is_marked_where_it_stands_and_a_meeting_that_makes_room_is_not_told_as_removed() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    for (date, topic) in [("2026-11-18", "Fourth"), ("2026-11-25", "Third"), ("2026-12-01", "Second"), ("2026-12-02", "First")] {
        held(&s, ONE, date, &[topic], &[]);
    }
    meeting(&s, ONE, "2026-12-09", "planned", &["The rota"], &[]);
    s.write("pinax.toml", TAGS);
    let kept = owed(1, "Ask for a room", &MINE, "2026-12-05");
    s.tasks(&json!([kept, owed(2, "Send the notes", &MINE, "2026-12-08")]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let removed = |sid: &str, date: &str| {
        std::fs::remove_file(s.store().join(path_of_meeting(sid, date))).expect("a meeting removed");
    };
    step(client, "a decision written on a meeting that was held", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, TALKS);
        client.eval("globalThis.neverReloaded = true");
        held(&s, ONE, "2026-12-02", &["First"], &["Go by sea"]);
        client.shows("Go by sea");
        assert_eq!(blocks(client, CHANGED), ["2 December Go by sea First"]);
        seen(client);
    });
    step(client, "a topic added to the one planned", |client| {
        meeting(&s, ONE, "2026-12-09", "planned", &["The rota", "The bell"], &[]);
        client.shows("The bell");
        assert_eq!(blocks(client, CHANGED), ["Next meeting Today 9 December The rota The bell"]);
        seen(client);
    });
    step(client, "the one planned was held", |client| {
        held(&s, ONE, "2026-12-09", &["The rota"], &["Go by land"]);
        client.shows("Go by land");
        assert_eq!(said(client, TALKS).len(), 3);
        assert_eq!(blocks(client, ADDED), ["9 December Go by land The rota"]);
        assert_eq!(blocks(client, REMOVED), Vec::<String>::new(), "a meeting that was held was not removed");
        seen(client);
    });
    step(client, "another is planned, then called off", |client| {
        meeting(&s, ONE, "2026-12-16", "planned", &["The bell"], &[]);
        client.shows("The bell");
        assert_eq!(blocks(client, ADDED), ["Next meeting, in 7 days 16 December The bell"]);
        seen(client);
        removed(ONE, "2026-12-16");
        shows_a_block(client, REMOVED);
        assert_eq!(blocks(client, REMOVED), ["16 December"], "one that was called off says which");
        seen(client);
    });
    step(client, "one held is removed, and an older one moves up", |client| {
        removed(ONE, "2026-12-02");
        client.shows("Third");
        assert_eq!([CHANGED, ADDED].map(|says| blocks(client, says).len()), [0, 0], "one that moves up is not new");
        assert_eq!(blocks(client, REMOVED).len(), 1);
        seen(client);
    });
    step(client, "a promise reworded, another made, and a group they are part of", |client| {
        let reworded = owed(2, "Send both notes", &MINE, "2026-12-08");
        s.tasks(&json!([kept, reworded, owed(3, "Two names", &THEIRS, "2026-12-07")]));
        meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
        client.shows("Harbour weekly");
        assert_eq!(blocks(client, CHANGED), ["Send both notes 1 day Sent"], "a promise");
        assert_eq!(blocks(client, ADDED), ["Two names 2 days Got it", "Harbour weekly"], "and a group they are part of");
        seen(client);
    });
    step(client, "a group's meeting is planned, then held", |client| {
        meeting(&s, GROUP, "2026-12-09", "planned", &["The ferry"], &[]);
        client.shows("The ferry");
        seen(client);
        held(&s, GROUP, "2026-12-09", &["The ferry"], &[]);
        client.gone("The ferry");
        assert_eq!(band(client), "");
        assert_eq!(blocks(client, REMOVED), Vec::<String>::new(), "a group's meeting that was held was not removed");
    });
    step(client, "two promises kept", |client| {
        s.tasks(&json!([kept]));
        s.write(ROUTE, &project("The route", &[]));
        shows_a_block(client, REMOVED);
        assert_eq!([REMOVED, CHANGED, ADDED].map(|says| blocks(client, says).len()), [2, 0, 0]);
        assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
    });
    step(client, "a decision written, on the page of the 1:1", |client| {
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        held(&s, ONE, "2026-11-25", &["Third"], &["Not by land"]);
        client.shows("Not by land");
        assert_eq!(blocks(client, CHANGED), ["25 November Not by land Third"]);
    });
}

fn crowded(s: &Sandbox) {
    s.write("pinax.toml", TAGS);
    let zeros = "0".repeat(400);
    let long = "Unbroken".repeat(20);
    let body = "\n## Context\n\nLikes tea.\n";
    s.write(PAT, &(person("Pat Doe", "parent: \"[[port]]\"\n") + body));
    s.write("resources/port.md", &fm("The port", "resource", "active", &["org"], ""));
    s.write("projects/route.md", &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]].\n"));
    meets(s, ONE, &format!("5{zeros}"), &["pat-doe"]);
    meets(s, "n-abc125", "Walks", &["pat-doe"]);
    meets(s, GROUP, &long, &["pat-doe", "sam-roe"]);
    for n in 1..=14 {
        let (topic, decision) = (format!("1{zeros}"), format!("2{zeros}"));
        held(s, ONE, &format!("2026-11-{:02}", n + 10), &[&topic, "And more"], &[&decision, &long]);
    }
    meeting(s, ONE, "2026-12-08", "planned", &[&format!("3{zeros}"), &long], &[]);
    s.tasks(&json!([
        owed(1, &format!("4{zeros}"), &["they-wait", "pat-doe"], "2026-11-01"),
        owed(2, "Ask for a room", &["they-wait", "pat-doe"], "2026-12-08"),
        owed(3, &long, &["i-wait", "pat-doe"], "2026-11-01"),
    ]));
}

fn reads(shape: (&'static str, u32)) {
    let s = store();
    judged(&s);
    crowded(&s);
    let zeros = "0".repeat(400);
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", &format!("- 2026-12-01 — 1{zeros} — [[route]]")]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let settles = "[...document.querySelectorAll('main li button')].filter((at) => ['Sent', 'Got it'].includes(at.textContent.trim())).length";
    let holds_eighty = |client: &mut Client, what: &str| {
        let lines = client.long_lines();
        let widest = lines.iter().map(|(_, characters)| *characters).max();
        assert!(widest.is_some_and(|widest| widest <= 80), "{what}: {lines:?}");
    };
    step(client, "a regular meeting's page", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(DAY);
        at(client, &web, &format!("resources/{ONE}.md"), HELD);
        assert_eq!(client.eval(settles), 0);
        reads_well(client, "a regular meeting's page", shape);
        holds_eighty(client, "a regular meeting's page");
    });
    step(client, "a person's page, and where what is beside it stands", |client| {
        at(client, &web, PAT, "It is drawn by Pat Doe.");
        client.shows(TALKS);
        assert_eq!(client.eval(settles), 3);
        reads_well(client, "a person's page", shape);
        holds_eighty(client, "a person's page");
        assert_eq!(client.eval(BESIDE), if shape.1 == 760 { "below" } else { "beside" });
    });
    step(client, "the evidence shown", |client| {
        client.click(SHOW);
        client.shows("a secret");
        client.eval("scrollTo(0, 0)");
        reads_well(client, "the evidence shown", shape);
    });
    if shape == SHAPES[0] {
        step(client, "the evidence shown follows a change", |client| {
            s.write(SAVED, &evidence(&["- 2026-12-08 — one more", "- 2026-12-02 — a secret"]));
            client.lists("Lines of evidence", &[&["8 December", "one more"], &["2 December", "a secret"]]);
            client.shows("last on 8 December");
        });
        step(client, "one side alone has the whole sheet", |client| {
            s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
            client.reload();
            client.shows(BETWEEN);
            assert_eq!(client.items("Pat owes you").len(), 0);
            holds_eighty(client, "one side alone");
        });
    }
}

#[test]
fn ac139g_ac145e_ac140g_both_pages_and_the_evidence_shown_read_in_light_wide() {
    reads(SHAPES[0]);
}

#[test]
fn ac139g_ac145e_ac140g_both_pages_and_the_evidence_shown_read_in_dark_narrow() {
    reads(SHAPES[1]);
}

const REVIEW: &str = "resources/n-abc130.md";

const SAVED: &str = "resources/n-abc131.md";

fn review(due: &str, status: &str) -> String {
    let body = "\n## Assessment\n\nLeads in secret.\n\n## Outcome\n\nA secret raise.\n";
    review_page(due, status, Some("pat-doe"), "2026-01-02", body).replace("Review", "Pat in private")
}

fn evidence(lines: &[&str]) -> String {
    evidence_page(Some("pat-doe"), lines).replace("created: 2026-12-01", "created: 2025-07-01")
}

fn judged(s: &Sandbox) {
    s.write("resources/n-abc132.md", &review("2026-01-20", "done"));
    s.write("resources/n-abc133.md", &review("2026-07-20", "archived"));
    s.write(REVIEW, &review("2026-12-22", "planned"));
    let lines = [
        "- 2026-11-01 — a secret kept (from [[sam-roe]])",
        "- 2026-12-02 — ran the **secret** drill — [[route]]",
        "- 2026-07-20 — on the day itself",
        "- 2026-03-01 — long before",
    ];
    s.write(SAVED, &evidence(&lines));
    s.write("projects/route.md", &project("The route", &[]));
}

const WORDS: [&str; 7] =
    ["secret", "on the day itself", "long before", "in private", "Leads in", "Performance review", "raise"];

#[track_caller]
fn no_word_is_told(client: &mut Client, when: &str) {
    for heard in client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")) {
        for word in WORDS {
            assert!(!heard.body.contains(word), "{word:?} is told by {}, {when}: {}", heard.url, heard.body);
        }
    }
}

#[test]
fn ac140f_the_next_review_says_how_far_off_it_is_and_whether_it_has_a_page() {
    let s = store().at("2026-12-24T09:00:00Z");
    let people = [
        (None, Some("2026-12-24"), ["24 December", "Today"]),
        (None, Some("2026-12-25"), ["25 December", "in 1 day"]),
        (None, Some("2026-12-23"), ["23 December", "1 day late"]),
        (None, Some("2026-12-20"), ["20 December", "4 days late"]),
        (Some("2027-01-05"), None, ["5 January", "in 12 days, no page yet"]),
        (Some("2027-04-03"), None, ["3 April", "in 100 days, no page yet"]),
        (Some("2026-12-24"), None, ["24 December", "Today, no page yet"]),
        (Some("2027-01-05"), Some("2027-01-08"), ["8 January", "in 15 days"]),
        (Some("2027-01-05"), Some("2027-05-20"), ["5 January", "in 12 days, no page yet"]),
    ];
    for (nth, (anchor, due, _)) in people.iter().enumerate() {
        let cycle = anchor.map(|anchor| format!("review_cycle: 6m\nreview_anchor: {anchor}\n")).unwrap_or_default();
        s.write(&format!("resources/mate-{nth}.md"), &person(&format!("Mate {nth}"), &cycle));
        if let Some(due) = due {
            let page = review(due, "planned").replace("pat-doe", &format!("mate-{nth}"));
            s.write(&format!("resources/of-{nth}.md"), &page);
        }
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (anchor, due, told)) in people.iter().enumerate() {
        let of_them = app.sheet(&format!("resources/mate-{nth}.md"));
        assert_eq!(performance_of(&of_them), [&["Next review"][..], told].concat(), "{anchor:?}, due {due:?}");
        let on = &of_them["performance"]["next"]["on"]["path"];
        let page = (!told[1].contains("no page")).then(|| format!("resources/of-{nth}.md"));
        assert_eq!(*on, json!(page), "{anchor:?}, due {due:?}");
    }
    let listed = app.get("/api/list?of=reviews").to_string();
    assert!(listed.contains("Review of Mate 4"), "{listed}");
    assert!(!listed.contains("Review of Mate 5"), "too far off for the list: {listed}");

    s.write(PAT, &person("Pat Doe", "review_cycle: 6m\nreview_anchor: 2027-01-05\n"));
    s.write(REVIEW, &review("2026-12-01", "done"));
    let covered = performance_of(&app.sheet(PAT));
    assert_eq!(covered, ["Earlier reviews", "1 December"], "a cycle a finished review covers is no review to come");
}

#[test]
fn ac140f_performance_has_the_dates_of_the_reviews_and_how_much_was_saved_and_no_word_of_them() {
    let s = store();
    judged(&s);
    s.write(SAM, &person("Sam Roe", "review_cycle: 6m\nreview_anchor: 2027-01-05\n"));
    s.write(ADA, &person("Ada Lind", ""));
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "the dates and the count, and no word", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, PERFORMANCE);
        let told = [
            "Next review",
            "22 December",
            "in 13 days",
            "Earlier reviews",
            "20 July",
            "20 January 2026",
            "Evidence",
            "2 since 20 July",
            "last on 2 December",
            SHOW,
        ];
        assert_eq!(under(client, PERFORMANCE), told);
        no_word_is_told(client, "with the page");
    });
    step(client, "each date leads to its review", |client| {
        client.follow("20 July");
        client.shows("A secret raise.");
        assert_eq!(path_of(client), "/resources/n-abc133.md");
        client.back();
        client.shows(PERFORMANCE);
        client.follow("22 December");
        client.shows("Leads in secret.");
        assert_eq!(path_of(client), format!("/{REVIEW}"));
    });
    step(client, "a review to come with no page is no link", |client| {
        at(client, &web, SAM, PERFORMANCE);
        assert_eq!(under(client, PERFORMANCE), ["Next review", "5 January", "in 27 days, no page yet"]);
        let link = "[...document.querySelectorAll('main a')].some((at) => at.textContent === '5 January')";
        assert_eq!(client.eval(link), false);
    });
    step(client, "with none known there is no such block", |client| {
        at(client, &web, ADA, SUMMARY);
        says_none_of(client, &[PERFORMANCE]);
    });
}

#[test]
fn ac140f_evidence_is_counted_from_the_last_finished_review_and_is_not_there_when_there_is_none() {
    let s = store();
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", "- 2026-11-01 — another secret"]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    step(client, "with no review, every line", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, PERFORMANCE);
        assert_eq!(under(client, PERFORMANCE), ["Evidence", "2 saved", "last on 2 December", SHOW]);
    });
    step(client, "none since the last review, and none shown", |client| {
        s.write(REVIEW, &review("2026-12-05", "done"));
        client.shows("None since 5 December");
        let told = ["Earlier reviews", "5 December", "Evidence", "None since 5 December", "last on 2 December", SHOW];
        assert_eq!(under(client, PERFORMANCE), told);
        client.click(SHOW);
        client.shows(EVER);
        says_none_of(client, &["secret"]);
    });
    step(client, "with nothing saved, then with no review", |client| {
        s.write(SAVED, &evidence(&[]));
        client.gone("None since");
        assert_eq!(under(client, PERFORMANCE), ["Earlier reviews", "5 December"]);
        std::fs::remove_file(s.store().join(REVIEW)).expect("the review removed");
        client.gone("Earlier reviews");
        client.reload();
        client.shows(SUMMARY);
        says_none_of(client, &[PERFORMANCE]);
    });
}

const KEPT_BY_THE_BROWSER: &str = "indexedDB.databases().then(async (databases) => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, document.title, databases,
    await caches.keys(),
]))";

#[track_caller]
fn is_closed(client: &mut Client, when: &str) {
    client.shows(SHOW);
    let held = client.eval("document.documentElement.outerHTML").as_str().expect("a text").to_owned();
    let kept = client.eval(KEPT_BY_THE_BROWSER).as_str().expect("a text").to_owned();
    let past = json!(client.history()).to_string();
    for word in WORDS {
        assert!(!held.contains(word), "{word:?} is still held, {when}");
        assert!(!kept.contains(word) && !past.contains(word), "{word:?} is kept, {when}: {kept} {past}");
    }
}

const LINES: &str = "Lines of evidence";

#[track_caller]
fn show(client: &mut Client) {
    client.click(SHOW);
    client.lists(
        LINES,
        &[&["2 December", "ran the", "secret", "drill", "The route"], &["1 November", "a secret kept", "From Sam Roe"]],
    );
}

#[test]
fn ac140g_ac139g_evidence_shown_is_closed_on_the_next_visit_and_a_lock_takes_all_of_both_pages() {
    let s = Sandbox::new().at(NOW);
    let lines = [
        "- 2026-11-01 — a secret kept (from [[sam-roe]])",
        "- 2026-12-02 — ran the **secret** drill — [[route]]",
        "- 2026-07-20 — long before",
    ];
    let series = series_page("Pat and me", &["pat-doe"], "");
    let met = meeting_with(ONE, "2026-12-02", "done", &["Tides"], &["Go by sea"]);
    let (series_at, met_at) = (format!("resources/{ONE}.md"), path_of_meeting(ONE, "2026-12-02"));
    let key = s.clone_unlocked(&[
        (PAT, &(person("Pat Doe", "") + "\n## Context\n\nKnows [[route]].\n")),
        (SAM, &person("Sam Roe", "")),
        (ROUTE, &project("The route", &[])),
        (REVIEW, &review("2026-07-20", "done")),
        (SAVED, &evidence(&lines)),
        (&series_at, &series),
        (&met_at, &met),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let locks = |client: &mut Client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let text = client.eval("document.body.textContent").as_str().expect("a text").to_owned();
        for word in ["Pat", "Tides", "Go by sea", "2 December", "Every week"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
        assert!(!client.eval("document.documentElement.outerHTML").as_str().expect("a text").contains("a secret kept"));
        client.reload();
        client.shows("Your store is locked");
        assert!(!client.traffic().iter().any(|answer| answer.body.contains("Go by sea")));
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("Go by sea");
    };
    step(client, "closed at first, then shown in place, the lines counted alone, in one answer kept nowhere", |client| {
        client.open(web.address());
        client.shows(DAY);
        at(client, &web, PAT, SHOW);
        is_closed(client, "at first");
        show(client);
        in_order(client, &["Hide evidence", "2 December", "1 November", EVER]);
        let asked: Vec<_> = client.traffic().into_iter().filter(|heard| heard.body.contains("secret")).collect();
        assert_eq!(asked.len(), 1, "one answer holds them: {asked:?}");
        assert!(!asked[0].body.contains("long before"), "only the lines counted are sent: {}", asked[0].body);
        assert_eq!(asked[0].headers["cache-control"], "no-store");
        let host = [("host".to_owned(), format!("127.0.0.1:{}", web.port()))];
        let said = client.request(&asked[0].method, &asked[0].url, &host).expect("an answer");
        assert_eq!((said.status, said.body.contains("secret")), (403, false), "none without the token");
    });
    step(client, "hidden again", |client| {
        client.click("Hide evidence");
        is_closed(client, "hidden again");
    });
    step(client, "closed after another page and Back", |client| {
        show(client);
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.until("!document.documentElement.outerHTML.includes('a secret kept')");
        client.back();
        is_closed(client, "after Back");
    });
    step(client, "closed after a reload", |client| {
        show(client);
        client.reload();
        is_closed(client, "after a reload");
    });
    step(client, "a lock takes the evidence and the page away, and after it the evidence is closed", |client| {
        show(client);
        locks(client);
        is_closed(client, "after a lock");
    });
    step(client, "all that was ever saved is a page of its own", |client| {
        show(client);
        client.follow(EVER);
        client.shows("long before");
        assert_eq!(path_of(client), format!("/{SAVED}"));
    });
    step(client, "a lock takes the page of the 1:1 away", |client| {
        at(client, &web, &series_at, HELD);
        locks(client);
    });
}

fn promised() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("pinax.toml", TAGS);
    s
}

#[test]
fn ac145a_ac145b_a_promise_is_settled_on_the_person_s_page_and_back_on_today_it_is_not_there() {
    let s = promised();
    s.keeps_task("Send the notes", &MINE, "2026-12-01");
    s.keeps_task("The plan for both", &["they-wait", "i-wait", "pat-doe"], "2026-12-07");
    s.keeps_task("Two names", &THEIRS, "2026-12-04");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let both = "The plan for both 2 days Sent";
    let before = s.tree();
    let from_the_day = |client: &mut Client| {
        client.follow("People 1");
        client.click("Pat Doe");
        client.shows(BETWEEN);
    };
    step(client, "each promise has its button, always shown", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Send the notes");
        from_the_day(client);
        assert_eq!(said(client, "You owe Pat"), ["Send the notes 8 days, too long Sent", both]);
        assert_eq!(said(client, "Pat owes you"), ["Two names 5 days Got it", both], "one tagged as both is owed");
        client.point_away();
        let seen = "[...document.querySelectorAll('main li button')].every((button) => {
            for (let at = button; at; at = at.parentElement) if (getComputedStyle(at).opacity !== '1') return false;
            return getComputedStyle(button).visibility === 'visible';
        })";
        assert_eq!(client.eval(seen), true, "always shown");
    });
    step(client, "one of each side is settled", |client| {
        client.choose("button", "Sent: Send the notes");
        client.shows("Sent: Send the notes");
        assert_eq!(said(client, "You owe Pat"), [both]);
        client.choose("button", "Got it: Two names");
        client.shows("Got it: Two names");
        assert_eq!(said(client, "Pat owes you"), [both]);
    });
    step(client, "the last is undone, and one's own is not marked", |client| {
        client.choose("button", "Undo");
        client.shows("Undone");
        assert_eq!(said(client, "Pat owes you"), ["Two names 5 days Got it", both]);
        let marks = [CHANGED, ADDED, REMOVED].map(|says| blocks(client, says).len());
        assert_eq!(marks, [0, 0, 0], "one's own is not marked: {}", client.text());
        assert_eq!(s.tree(), before, "nothing is written in the store");
    });
    step(client, "back on today it is not there", |client| {
        client.back();
        client.back();
        client.shows(DAY);
        client.until("[...document.querySelectorAll('main')].some((at) => at.checkVisibility() && at.textContent.includes('Two names') && !at.textContent.includes('Send the notes'))");
    });
    step(client, "one settled on today is not there back on the person's page", |client| {
        from_the_day(client);
        client.follow("Pinax");
        client.shows(DAY);
        client.choose("button", "Got it: Two names");
        client.shows("Got it: Two names");
        client.back();
        client.shows(BETWEEN);
        client.lists("Pat owes you", &[&["The plan for both", "2 days", "Sent"]]);
    });
}
