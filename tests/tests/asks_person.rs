use pinax_spec::person_shown::{
    GROUP, MINE, NESTED, OF_THE_GROUP, ONE, PAT, REVIEW, ROUTE, SAM, SUMMARY, TAGS, THEIRS, held, known, meeting,
    meets, names_it, of_the_group, owed, person, review, store, talked,
};
use pinax_spec::workload::project;
use pinax_spec::{Asking, Sandbox, path_of_meeting, series_page, words};
use serde_json::{Value, json};

const WORKED: &str = "Changed 8 days ago";

const NOTHING_SAID: &[&str] = &[];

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
    joined(
        [text(&band["label"]), text(&band["at"]["said"]), text(&band["day"]["said"]), text(&band["of"])]
            .into_iter()
            .chain(topics)
            .chain([more, adds]),
    )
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
        joined(
            [text(&of["day"]["said"])].into_iter().chain(said(&of["decisions"]).into_iter().map(Some)).chain([topics]),
        )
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
    let told =
        to_come.into_iter().chain([before]).chain(earlier.iter().map(|review| text(&review["said"]))).chain(saved);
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

#[test]
fn ac139b_what_each_owes_the_other_is_told_by_age_and_as_too_long_past_the_limit() {
    let s = store();
    s.write("pinax.toml", TAGS);
    s.write("resources/ada.md", &person("Ada Lind", "owed_alert_days: 1\n"));
    s.write(
        &format!("resources/{GROUP}.md"),
        &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "task_tag: harbour\n"),
    );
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
    let own = |(name, promises): &(&str, &[&str])| {
        ((*name).to_owned(), promises.iter().map(|said| (*said).to_owned()).collect())
    };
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
    for (limit, told) in
        [("", "6 days, too long"), ("owed_alert_days: 10\n", "6 days"), ("owed_alert_days: 0\n", "6 days")]
    {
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
    for (config, when) in
        [(off, "with both tags empty"), ("[tasks]\nenabled = false\nowed_tag = \"they-wait\"\n", "with tasks off")]
    {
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
    let sides =
        [("You owe Pat", &["Send the notes 1 day Sent"][..]), ("Pat owes you", &["Read the chart 1 day Got it"])];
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
    let decided =
        "2 December Two ships a week at most only from January ring twice So said the port. Go by sea <!-- x -->";
    assert_eq!(held_of(&cy), [decided, "25 November"], "all that was decided");
}

const WALKS: &str = "n-abc125";

fn walked(s: &Sandbox) {
    meets(s, ONE, "Pat and me", &["pat-doe"]);
    meets(s, WALKS, "Walks with Pat", &["pat-doe"]);
    let days = [
        (ONE, "2026-11-11", "Fourth"),
        (ONE, "2026-11-18", "Third"),
        (WALKS, "2026-11-25", "Second"),
        (ONE, "2026-12-02", "First"),
    ];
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
        assert_eq!(
            (facts_of(&of_it), band_of(&of_it)),
            (facts.iter().map(|fact| (*fact).to_owned()).collect(), band.to_owned())
        );
    }
}

fn pages_read() -> [String; 4] {
    [
        PAT.to_owned(),
        format!("resources/{ONE}.md"),
        path_of_meeting(ONE, "2026-12-09"),
        path_of_meeting(ONE, "2026-12-02"),
    ]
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
