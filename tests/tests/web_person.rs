use pinax_spec::reading::{above, at, bar, blocks, headings, in_order, opened, shows_a_block, under};
use pinax_spec::workload::{clean_store, project};
use pinax_spec::{Client, Sandbox, evidence_page, fm, meeting_with, path_of_meeting, review_page, series_page, task};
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

fn person(name: &str, extra: &str) -> String {
    fm(name, "resource", "active", &["person"], &format!("summary: {SUMMARY}\n{extra}"))
}

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
    s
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

#[test]
fn ac139a_the_band_has_the_meeting_planned_with_them_that_comes_first_a_group_s_named() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meets(&s, GROUP, "Harbour weekly", &["sam-roe", "pat-doe"]);
    meets(&s, "n-abc125", "Sam and me", &["sam-roe"]);
    meeting(&s, "n-abc125", "2026-12-10", "planned", &["Not with Pat"], &[]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Who learns the **crane**", "The talk in [[route]]"], &[]);
    meeting(&s, ONE, "2026-12-30", "planned", &["Too far ahead"], &[]);
    let topics = ["The rota", "↩ 2026-12-02#abc123 — The fuel dock", "Winter hours", "The buoys", "The ferry", "The bell"];
    meeting(&s, GROUP, "2026-12-11", "planned", &topics, &[]);
    let path = path_of_meeting(GROUP, "2026-12-11");
    s.write(&path, &s.read(&path).replace("- [ ] The rota", "- [ ] ~~Dropped~~\n- [x] Talked through\n- [ ] The rota"));
    s.write("projects/route.md", &project("The route", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, SUMMARY);
    let group = "Next meeting, in 2 days 11 December Harbour weekly The rota The fuel dock Winter hours The buoys 2 more Add";
    assert_eq!(band(&mut client), group);
    client.follow("11 December");
    client.shows("The bell");
    assert_eq!(path_of(&mut client), format!("/{path}"));

    std::fs::remove_file(s.store().join(&path)).expect("the group's meeting removed");
    let group = format!("resources/{GROUP}.md");
    s.write(&group, &s.read(&group).replace("cadence: 1w", "cadence: 4w"));
    at(&mut client, &web, PAT, SUMMARY);
    let own = "Next meeting, in 7 days 16 December Who learns the crane The talk in The route Add";
    assert_eq!(band(&mut client), own, "one with them alone is not named, and all its topics are there");
}

#[test]
fn ac139a_the_band_says_today_and_how_late_and_is_not_there_when_nothing_is_planned() {
    let s = store();
    let now_and_then = series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w\n", "");
    s.write(&format!("resources/{ONE}.md"), &now_and_then);
    meeting(&s, ONE, "2026-12-02", "archived", &["Never held"], &[]);
    held(&s, ONE, "2026-12-01", &["Long over"], &[]);
    let ended = series_page("Walks", &["pat-doe"], "").replace("status: active", "status: archived");
    s.write("resources/n-abc125.md", &ended);
    meeting(&s, "n-abc125", "2026-05-05", "planned", &["Left behind"], &[]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, SUMMARY);
    assert_eq!(band(&mut client), "");
    let four = ["One", "Two", "Three", "Four"];
    for (date, topics, told) in [
        ("2027-01-05", &[][..], "Next meeting, in 27 days 5 January 2027 Add"),
        ("2026-12-10", &four, "Next meeting, in 1 day 10 December One Two Three Four Add"),
        ("2026-12-09", &four[..1], "Next meeting Today 9 December One Add"),
        ("2026-12-08", &four[..1], "Next meeting 1 day late 8 December One Add"),
        ("2026-12-05", &four[..1], "Next meeting 4 days late 5 December One Add"),
    ] {
        meeting(&s, ONE, date, "planned", topics, &[]);
        at(&mut client, &web, PAT, SUMMARY);
        assert_eq!(band(&mut client), told);
    }
}

fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

#[test]
fn ac139b_between_you_has_what_each_owes_the_other_and_for_how_long() {
    let s = store();
    s.write("pinax.toml", TAGS);
    s.write("resources/ada.md", &person("Ada Lind", "owed_alert_days: 1\n"));
    s.write(&format!("resources/{GROUP}.md"), &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "dstask_tag: harbour\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-04"),
        owed(2, "Ask for a room", &["they-wait", "Pat-Doe"], "2026-12-03"),
        owed(3, "Print the rota", &["they-wait", "harbour"], "2026-12-08"),
        owed(4, "Write it today", &["they-wait", "pat-doe"], "2026-12-09"),
        owed(5, "Two names", &["i-wait", "pat-doe"], "2026-11-01"),
        owed(6, "Not between them", &["they-wait", "sam-roe"], "2026-11-01"),
        owed(7, "Not a promise", &["pat-doe"], "2026-11-01"),
        owed(8, "The plan for both", &["they-wait", "pat-doe", "ada"], "2026-12-07"),
    ]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, BETWEEN);
    let mine = [
        "Ask for a room 6 days, too long Sent",
        "Send the notes 5 days Sent",
        "The plan for both 2 days, too long Sent",
        "Print the rota 1 day Sent",
        "Write it today Today Sent",
    ];
    assert_eq!(said(&mut client, "You owe Pat"), mine);
    assert_eq!(said(&mut client, "Pat owes you"), ["Two names 38 days Got it"], "what they owe has no limit");
    let day = s.day(&[]);
    let late = day["sections"]["owed"].as_array().expect("a list").iter().filter(|item| {
        let flags = item["flags"].as_array().expect("a list");
        item["people"].as_array().expect("a list").contains(&json!("pat-doe")) && flags.contains(&json!("owed_alert"))
    });
    assert_eq!(late.count(), 2, "too long is what the day alerts to");
    let [red, green, blue] = color_of(&mut client, "6 days, too long");
    assert!(red > 2 * green && red > 2 * blue, "red, not {red} {green} {blue}");
    assert_ne!(color_of(&mut client, "5 days"), [red, green, blue]);
    let sides = "(() => {
        const [mine, theirs] = ['You owe Pat', 'Pat owes you'].map((name) =>
            [...document.querySelectorAll('main *')].findLast((at) => at.textContent === name).getBoundingClientRect());
        return mine.top === theirs.top && mine.right < theirs.left;
    })()";
    assert_eq!(client.eval(sides), true, "side by side");
}

#[test]
fn ac139b_a_person_s_own_limit_stands_before_the_store_s_and_none_is_no_limit() {
    let s = store();
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-03")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (limit, told) in [("", "6 days, too long"), ("owed_alert_days: 10\n", "6 days"), ("owed_alert_days: 0\n", "6 days")] {
        s.write(PAT, &person("Pat Doe", limit));
        at(&mut client, &web, PAT, BETWEEN);
        assert_eq!(client.items("You owe Pat"), [["Send the notes", told, "Sent"]], "{limit}");
    }
}

#[test]
fn ac139b_a_side_with_nothing_says_so_and_one_whose_tag_is_not_set_is_not_there() {
    let s = store();
    let notes = |tag: &str| json!([owed(1, "Send the notes", &[tag, "pat-doe"], "2026-12-08")]);
    s.write("pinax.toml", TAGS);
    s.tasks(&notes("i-wait"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, BETWEEN);
    assert_eq!(under(&mut client, BETWEEN), ["You owe Pat", "Nothing", "Pat owes you", "Send the notes", "1 day", "Got it"]);
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    s.tasks(&notes("they-wait"));
    at(&mut client, &web, PAT, BETWEEN);
    assert_eq!(under(&mut client, BETWEEN), ["You owe Pat", "Send the notes", "1 day", "Sent"]);
    s.tasks(&json!([]));
    at(&mut client, &web, PAT, SUMMARY);
    assert!(!client.text().contains(BETWEEN), "with nothing between you there is no block: {}", client.text());
}

#[test]
fn ac139b_without_the_task_program_or_its_tags_there_is_no_such_block() {
    let s = store();
    s.write("pinax.toml", TAGS);
    let notes = owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08");
    s.tasks(&json!([notes]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, SUMMARY);
    assert_eq!(headings(&mut client), [BETWEEN]);
    for (config, mode) in [("", "json"), (TAGS, "exit1"), ("[tasks]\nenabled = false\nowed_tag = \"they-wait\"\n", "json")] {
        s.write("pinax.toml", config);
        s.dstask_mode(mode);
        at(&mut client, &web, PAT, SUMMARY);
        assert!(!client.text().contains(BETWEEN), "{config:?} {mode}: {}", client.text());
        assert!(!client.text().contains("owe"), "{config:?} {mode}: {}", client.text());
    }
}

#[test]
fn ac139c_the_last_three_held_with_them_alone_have_their_date_their_decisions_and_their_topics() {
    let s = store();
    s.write("projects/route.md", &project("The route", &[]));
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
    meets(&s, "n-abc126", "Crane crew", &["sam-roe", "pat-doe"]);
    held(&s, GROUP, "2026-12-08", &["Not with Pat alone"], &["Not theirs"]);
    meeting(&s, ONE, "2026-12-03", "archived", &["Never held"], &["Never so"]);
    held(&s, ONE, "2025-11-25", &["A year ago"], &[]);
    held(&s, ONE, "2026-11-18", &["How the week went"], &[]);
    held(&s, ONE, "2026-11-25", &["What to tell the port"], &["Pat tells the **port managers** why"]);
    meeting(&s, ONE, "2026-12-16", "planned", &["Still ahead"], &["Not yet"]);
    let topics = ["Tides", "Time off", "Who learns the crane"];
    let decisions = ["Ostrand waits for [[route]],\n  and so does the crew", "Pat is away until 4 January"];
    held(&s, ONE, "2026-12-02", &topics, &decisions);
    let path = path_of_meeting(ONE, "2026-12-02");
    s.write(&path, &s.read(&path).replace("- [ ] Tides", "- [ ] ~~Dropped~~\n- [x] Tides"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(
        said(&mut client, TALKS),
        [
            "2 December Ostrand waits for The route , and so does the crew Pat is away until 4 January \
             Tides · Time off · Who learns the crane",
            "25 November Pat tells the port managers why What to tell the port",
            "18 November How the week went",
        ]
    );
    let block = under(&mut client, TALKS);
    assert!(block.contains(&"Every week".to_owned()), "{block:?}");
    client.follow("25 November");
    client.shows("What to tell the port");
    assert_eq!(path_of(&mut client), format!("/{}", path_of_meeting(ONE, "2026-11-25")));
    client.back();
    client.shows("All 4 held");
    client.follow("All 4 held");
    client.shows("25 November 2025");
    assert_eq!(path_of(&mut client), format!("/resources/{ONE}.md"));
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(said(&mut client, ALSO), ["Crane crew", "Harbour weekly"]);
    client.follow("Harbour weekly");
    client.shows("Not theirs");
    assert_eq!(path_of(&mut client), format!("/resources/{GROUP}.md"));
}

#[test]
fn ac139c_all_that_was_decided_is_there_and_a_meeting_with_nothing_written_says_so() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    let nested = "Two ships a week <!-- ask\n  Sam --> at most\n  - only from January\n\n  ```\n  ring twice\n  ```\n\n  So said the port.";
    held(&s, ONE, "2026-12-02", &[], &[nested, "Go by `sea <!-- x -->`"]);
    held(&s, ONE, "2026-11-25", &[], &[]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(
        client.items(TALKS),
        [
            vec![
                "2 December",
                "Two ships a week",
                "at most",
                "only from January",
                "ring twice",
                "So said the port.",
                "Go by",
                "sea <!-- x -->",
            ],
            vec!["25 November", "No topics or decisions here"],
        ]
    );
}

#[test]
fn ac139c_two_regular_1_1s_are_each_named_and_with_none_there_is_no_such_block() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meets(&s, "n-abc125", "Walks with Pat", &["pat-doe"]);
    for (sid, date, topic) in [
        (ONE, "2026-11-11", "Fourth"),
        (ONE, "2026-11-18", "Third"),
        ("n-abc125", "2026-11-25", "Second"),
        (ONE, "2026-12-02", "First"),
    ] {
        held(&s, sid, date, &[topic], &[]);
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(said(&mut client, TALKS), ["2 December First", "25 November Second", "18 November Third"]);
    in_order(&mut client, &["Third", "Pat and me", "All 3 held", "Walks with Pat", "All 1 held"]);
    let text = client.text();
    assert!(!text.contains(ALSO) && !text.contains("Every week"), "how often is told of one alone: {text}");
    client.follow("All 1 held");
    client.shows("Second");
    assert_eq!(path_of(&mut client), "/resources/n-abc125.md");

    let ended = s.read("resources/n-abc125.md").replace("status: active", "status: archived");
    s.write("resources/n-abc125.md", &ended);
    s.write(&format!("resources/{GROUP}.md"), &series_page("Harbour weekly", &["sam-roe", "pat-doe"], "").replace("status: active", "status: done"));
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(said(&mut client, TALKS)[1], "25 November Second", "what was held stays when the regular 1:1 ended");
    in_order(&mut client, &["Pat and me", "All 3 held", "Walks with Pat", "All 1 held"]);
    assert!(!client.text().contains(ALSO), "a group that ended is no regular meeting: {}", client.text());

    at(&mut client, &web, "resources/sam-roe.md", SUMMARY);
    assert!(!client.text().contains(TALKS) && !client.text().contains(ALSO), "{}", client.text());
    meets(&s, "n-abc126", "Port sync", &["sam-roe", "pat-doe"]);
    at(&mut client, &web, "resources/sam-roe.md", ALSO);
    assert!(!client.text().contains(TALKS), "{}", client.text());
    assert_eq!(said(&mut client, ALSO), ["Port sync"]);

    let ended = series_page("Sam and me", &["sam-roe"], "").replace("status: active", "status: archived");
    s.write("resources/n-abc129.md", &ended);
    at(&mut client, &web, "resources/sam-roe.md", ALSO);
    assert!(!client.text().contains(TALKS), "one that ended with nothing held is not there: {}", client.text());
    held(&s, "n-abc129", "2026-12-01", &["The last one"], &[]);
    at(&mut client, &web, "resources/sam-roe.md", "All 1 held");
    assert_eq!(said(&mut client, TALKS), ["1 December The last one"]);
    assert!(!client.text().contains("Every week"), "one that ended is not every week: {}", client.text());
}

#[test]
fn ac139c_a_regular_1_1_with_nothing_held_yet_says_so() {
    let s = store();
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    meeting(&s, ONE, "2026-12-16", "planned", &["The rota"], &[]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, TALKS);
    assert_eq!(under(&mut client, TALKS)[..2], ["Every week", "None held yet"]);
    client.follow("None held yet");
    client.shows("Pat and me");
    assert_eq!(path_of(&mut client), format!("/resources/{ONE}.md"));
}

#[test]
fn ac139d_a_regular_meeting_s_page_has_how_often_the_next_one_and_every_one_held_then_its_sections() {
    let s = store();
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
    let mut client = opened(&s, &web);
    at(&mut client, &web, &format!("resources/{GROUP}.md"), "Purpose");
    let title = under(&mut client, "Harbour weekly");
    assert_eq!(title[..2], ["Every two weeks", "Next 16 December"], "{title:?}");
    in_order(
        &mut client,
        &["Every two weeks", "Next meeting, in 7 days", "16 December", "One", "Four", "1 more", "The crews, together", HELD],
    );
    assert_eq!(under(&mut client, HELD)[0], "14");
    let rows = said(&mut client, HELD);
    assert_eq!((rows.len(), rows[0].as_str(), rows[11].as_str()), (12, "13 November Choice 13 Topic 13", "2 November Topic 2"));
    client.click("Show 2 more");
    client.shows("The oldest");
    let rows = said(&mut client, HELD);
    assert_eq!(rows[12..], ["1 November Topic 1", "30 December 2025 The oldest"]);
    assert_eq!(headings(&mut client)[..4], [HELD, "Purpose", "Agreements", "Odds"]);
    assert_eq!(bar(&mut client), [HELD, "Purpose", "Agreements", "Odds"]);
    assert_eq!(under(&mut client, "Purpose"), ["To hear how it goes."]);
    assert_eq!(said(&mut client, "People"), [format!("Pat Doe {SUMMARY}"), format!("Sam Roe {SUMMARY}")]);
    client.follow("30 December 2025");
    client.shows("The oldest");
    assert_eq!(path_of(&mut client), format!("/{}", path_of_meeting(GROUP, "2025-12-30")));

    s.write("resources/n-abc125.md", &series_page("Now and then", &["pat-doe"], "").replace("cadence: 1w\n", ""));
    at(&mut client, &web, "resources/n-abc125.md", "Now and then");
    let text = client.text();
    assert!(!text.contains("Every ") && !text.contains(HELD) && !text.contains("Next meeting"), "{text}");

    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    for (date, next, told) in [("2026-12-09", vec!["Next today"], "Today"), ("2026-12-08", vec![], "1 day late")] {
        meeting(&s, ONE, date, "planned", &[], &[]);
        at(&mut client, &web, &format!("resources/{ONE}.md"), told);
        let title = under(&mut client, "Pat and me");
        assert_eq!(title[0], "Every week", "{title:?}");
        let said: Vec<_> = title.iter().filter(|said| said.starts_with("Next ") && *said != "Next meeting").collect();
        assert_eq!(said, next, "{title:?}");
    }
}

fn names_of_icon(client: &mut Client, name: &str) -> Value {
    client.eval(&format!("document.querySelectorAll('main [role=img][aria-label=\"{name}\"]').length"))
}

#[test]
fn ac139e_the_rest_is_as_on_the_pages_of_work_with_no_status_while_active_and_no_details() {
    let s = clean_store(NOW);
    let about = "\n## Context\n\nWants to lead [[route]].\n\nAsks [[sam-roe]].\n\n## Nothing yet\n\n## Likes\n\nTea.\n";
    s.write("resources/port.md", &fm("The port", "resource", "active", &["org"], ""));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
    s.write(PAT, &(person("Pat Doe", "parent: \"[[port]]\"\nreview_cycle: 6m\nowed_alert_days: 9\n") + about));
    s.write("projects/route.md", &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]] alone.\n"));
    let series = series_page("Pat and me", &["pat-doe"], "parent: \"[[pat-doe]]\"\n");
    s.write(&format!("resources/{ONE}.md"), &(series + "\n## Purpose\n\nTo talk.\n"));
    held(&s, ONE, "2026-12-02", &["Tides"], &[]);
    held(&s, ONE, "2026-11-25", &["What [[pat-doe]] saw"], &[]);
    s.write("projects/talks.md", &(project("Better talks", &[]) + &format!("\nIt began in [[{ONE}|our talks]].\n")));
    s.write("log.md", &format!("# Log\n\n- 2026-12-07 — met [[pat-doe]]\n- 2026-12-06 — began [[{ONE}]]\n"));
    s.commit_on("2026-12-01", "all of it");
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, SUMMARY);
    assert_eq!(above(&mut client), json!([["The port", "/resources/port.md"]]));
    assert_eq!(names_of_icon(&mut client, "Person"), 1);
    assert_eq!(under(&mut client, "Pat Doe"), ["Changed 8 days ago"]);
    in_order(&mut client, &["Changed 8 days ago", SUMMARY, BETWEEN]);
    let sections = [BETWEEN, TALKS, "Context", "Likes", "History"];
    assert_eq!(bar(&mut client), sections);
    let all = [&sections[..], &["Mentioned in"]].concat();
    assert_eq!(headings(&mut client), all, "no list of persons beside a person");
    assert_eq!(under(&mut client, "Context"), ["Wants to lead", "The route", ".", "Asks", "Sam Roe", "."]);
    assert_eq!(said(&mut client, "History"), ["7 December met Pat Doe"]);
    assert_eq!(
        client.items("Mentioned in"),
        [["The route", "It is drawn by Pat Doe alone."], ["1:1 with Pat — 2026-11-25", "What Pat Doe saw"]],
        "a page that stands on this one already is there only when its text names it"
    );
    for word in ["Details", "Active", "Owner", "Status", "Review", "6m", "Nothing yet"] {
        assert!(!client.text().contains(word), "{word}: {}", client.text());
    }

    at(&mut client, &web, &format!("resources/{ONE}.md"), "To talk.");
    assert_eq!(above(&mut client), json!([["The port", "/resources/port.md"], ["Pat Doe", format!("/{PAT}")]]));
    assert_eq!(names_of_icon(&mut client, "Meeting"), 1);
    assert_eq!(under(&mut client, "Pat and me"), ["Every week", "Changed 8 days ago"]);
    assert_eq!(bar(&mut client), [HELD, "Purpose", "History"]);
    let all = [HELD, "Purpose", "History", "Mentioned in"];
    assert_eq!(headings(&mut client), all, "the one person it is with stands above it already");
    assert_eq!(said(&mut client, "History"), ["6 December began Pat and me"]);
    assert_eq!(client.items("Mentioned in"), [["Better talks", "It began in our talks."]]);
    for word in ["Details", "Active", "Owner", "Status", "Cadence"] {
        assert!(!client.text().contains(word), "{word}: {}", client.text());
    }

    for path in [PAT, &format!("resources/{ONE}.md")] {
        s.write(path, &s.read(path).replace("status: active", "status: archived"));
        at(&mut client, &web, path, "Set aside");
    }
}

fn known(is_reviewed: bool) -> Sandbox {
    let s = store();
    let cycle = if is_reviewed { "review_cycle: 6m\nreview_anchor: 2026-12-20\n" } else { "" };
    s.write(PAT, &(person("Pat Doe", cycle) + "\n## Context\n\nLikes tea.\n"));
    meets(&s, ONE, "Pat and me", &["pat-doe"]);
    held(&s, ONE, "2026-12-02", &["Tides"], &["Go by sea"]);
    let day = path_of_meeting(ONE, "2026-12-09");
    meeting(&s, ONE, "2026-12-09", "planned", &["The rota"], &[]);
    let meeting = day.trim_end_matches(".md");
    let mut log = format!("# Log\n\n- 2026-12-05 — met [[pat-doe]], [[{ONE}]] and [[{meeting}]]\n");
    s.write("log.md", &log);
    let mut tasks = vec![owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")];
    s.git_init();
    s.commit_on("2026-12-05", "all but the review");
    if is_reviewed {
        let links = format!("\nSecret words of [[pat-doe]], [[{ONE}]] and [[{meeting}]].\n");
        let review = fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
        s.write("resources/n-abc127.md", &(review + &links));
        let line = format!("- 2026-12-02 — secret words, [[{meeting}]] and [[{ONE}]]");
        s.write("resources/n-abc128.md", &evidence_page(Some("pat-doe"), &[&line]));
        log += &format!("- 2026-12-07 — [[n-abc127]] of [[pat-doe]] begun after [[{meeting}]] of [[{ONE}]]\n");
        tasks.push(owed(2, "Finish [[n-abc127]] for Pat", &["they-wait", "pat-doe"], "2026-11-01"));
        log += &format!("- 2026-12-06 — [[pat-doe]], [[{ONE}]] and [[{meeting}]]: a line in [[resources/n-abc128|the notes]]\n");
    }
    s.write("log.md", &log);
    s.commit_on("2026-12-07", "the review");
    s.write("pinax.toml", TAGS);
    s.tasks(&json!(tasks));
    s
}

fn read_of(s: &Sandbox) -> Vec<(Vec<String>, String)> {
    let web = s.serve(&[]);
    let mut client = opened(s, &web);
    let pages = [
        (PAT.to_owned(), "Likes tea."),
        (format!("resources/{ONE}.md"), "Go by sea"),
        (path_of_meeting(ONE, "2026-12-09"), "The rota"),
        (path_of_meeting(ONE, "2026-12-02"), "Go by sea"),
    ];
    let read = pages.map(|(path, shows)| {
        at(&mut client, &web, &path, shows);
        client.shows("Find a page");
        let mut heard = client.traffic();
        heard.retain(|answer| answer.url.contains("/api/page"));
        assert!(!heard.is_empty(), "the page was asked for");
        let mut leaves = client.leaves();
        leaves.retain(|leaf| !leaf.ends_with("/no-hc"));
        (leaves, heard.iter().map(|answer| answer.body.as_str()).collect())
    });
    read.into()
}

#[test]
fn ac139f_a_person_with_a_review_and_evidence_reads_as_one_without_but_for_its_dates_and_so_do_their_meetings() {
    let without = read_of(&known(false));
    assert!(without[..3].iter().all(|(_, sent)| sent.contains("met ")), "the log is sent: {without:?}");
    assert!(without[0].0.iter().any(|line| line == "Changed 4 days ago"), "{without:?}");
    let s = known(true);
    let check = |how: &str| {
        let mut with = read_of(&s);
        let shown = &mut with[0].0;
        let from = shown.iter().position(|line| line == PERFORMANCE).unwrap_or_else(|| panic!("{how}: {shown:?}"));
        let told: Vec<String> = shown.drain(from..from + 4).collect();
        assert_eq!(told, [PERFORMANCE, "Next review", "20 December", "in 11 days"], "{how}");
        assert_eq!(with[0].0, without[0].0, "what else is shown, {how}");
        let sent = with[0].1.replace("Send the notes", "a promise");
        for word in ["in private", "ecret words", "the notes", "Finish"] {
            assert!(!sent.contains(word), "{word:?} is sent, {how}: {sent}");
        }
        assert_eq!(with[1..], without[1..], "their meetings, shown and sent, {how}");
    };
    check("as it is");
    s.write("pinax.toml", &format!("{TAGS}[contexts]\nmeetings = \"off\"\n"));
    check("whatever the switch says");
}

#[test]
fn ac139f_a_topic_or_a_decision_that_names_a_review_or_evidence_is_told_on_its_meeting_s_page_alone() {
    let s = known(true);
    s.write(PAT, &s.read(PAT).replace("Likes tea.", "Likes tea, says [[n-abc127]]."));
    held(&s, ONE, "2026-12-02", &["Go over [[n-abc127]]", "Tides"], &["As [[resources/n-abc128|noted]]", "Go by sea"]);
    meeting(&s, ONE, "2026-12-09", "planned", &["The rota", "What [[n-abc127]] says"], &[]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, "Likes tea, says n-abc127.");
    assert_eq!(band(&mut client), "Next meeting Today 9 December The rota Add");
    assert_eq!(said(&mut client, TALKS), ["2 December Go by sea Tides"]);
    s.tasks(&json!([owed(2, "Finish [[n-abc127]] for Pat", &["they-wait", "pat-doe"], "2026-11-01")]));
    at(&mut client, &web, PAT, "Likes tea, says n-abc127.");
    assert!(!client.text().contains(BETWEEN), "with no other task there is no block: {}", client.text());
    at(&mut client, &web, &format!("resources/{ONE}.md"), HELD);
    assert_eq!(said(&mut client, HELD), ["2 December Go by sea Tides"]);
    assert!(!client.text().contains("n-abc127") && !client.text().contains("What"), "{}", client.text());
    s.write("resources/sam-roe.md", &person("Sam Roe", "").replace(SUMMARY, "Ready for more, see [[n-abc127]]"));
    meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
    at(&mut client, &web, &format!("resources/{GROUP}.md"), "People");
    assert_eq!(said(&mut client, "People"), [format!("Pat Doe {SUMMARY}"), "Sam Roe".to_owned()]);
    assert!(!client.traffic().iter().any(|answer| answer.body.contains("Ready for more")), "nor is it sent");
    at(&mut client, &web, &path_of_meeting(ONE, "2026-12-02"), "Go over n-abc127");
    assert!(!client.traffic().iter().any(|answer| answer.body.contains("in private")), "its title is never sent");
}

#[test]
fn ac139f_a_review_or_evidence_written_beside_an_open_page_is_told_by_its_neutral_path_alone() {
    let s = known(true);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, shows) in [(PAT.to_owned(), "Likes tea."), (format!("resources/{ONE}.md"), HELD)] {
        at(&mut client, &web, &path, shows);
        for name in ["resources/n-abc127.md", "resources/n-abc128.md"] {
            s.write(name, &(s.read(name) + "\nMore secret words of [[pat-doe]].\n"));
            client.shows(&format!("{name} changed."));
        }
        assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
        let text = client.text();
        assert!(!text.contains("in private") && !text.contains("ecret words"), "{text}");
        let sent = client.traffic();
        assert!(!sent.iter().any(|at| at.body.contains("in private") || at.body.contains("ecret words")));
    }
}

#[test]
fn ac139f_a_sentence_that_names_a_review_beside_the_person_is_not_told_on_their_page() {
    let s = known(true);
    s.write("projects/pay.md", &(project("Pay", &[]) + "\nFor [[pat-doe]] see [[n-abc127]]. And [[pat-doe]] again.\n"));
    s.write("projects/crew.md", &(project("Crew", &[]) + "\nWith [[pat-doe]]. See [[n-abc127]].\n"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, "Mentioned in");
    assert_eq!(client.items("Mentioned in"), [vec!["Crew", "With Pat Doe."], vec!["Pay"]]);
    let mut sent = client.traffic();
    sent.retain(|answer| !answer.url.contains("/assets/"));
    assert!(sent.iter().any(|answer| answer.body.contains("With ")), "the page's own answer is read");
    assert!(!sent.iter().any(|answer| answer.body.contains("See ") || answer.body.contains(" see ")), "{sent:?}");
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
    let kept = owed(1, "Ask for a room", &["they-wait", "pat-doe"], "2026-12-05");
    s.tasks(&json!([kept, owed(2, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, TALKS);
    client.eval("globalThis.neverReloaded = true");
    let read = |client: &mut Client| {
        client.follow("Pinax");
        client.shows("Wednesday 9 December");
        client.back();
        client.shows(TALKS);
        assert_eq!([CHANGED, ADDED, REMOVED].map(|says| blocks(client, says).len()), [0, 0, 0]);
    };
    held(&s, ONE, "2026-12-02", &["First"], &["Go by sea"]);
    client.shows("Go by sea");
    assert_eq!(blocks(&mut client, CHANGED), ["2 December Go by sea First"]);
    read(&mut client);
    meeting(&s, ONE, "2026-12-09", "planned", &["The rota", "The bell"], &[]);
    client.shows("The bell");
    let marked = blocks(&mut client, CHANGED);
    assert_eq!(marked, ["Next meeting Today 9 December The rota The bell"]);
    read(&mut client);
    held(&s, ONE, "2026-12-09", &["The rota"], &["Go by land"]);
    client.shows("Go by land");
    assert_eq!(said(&mut client, TALKS).len(), 3);
    assert_eq!(blocks(&mut client, ADDED), ["9 December Go by land The rota"]);
    assert_eq!(blocks(&mut client, REMOVED), Vec::<String>::new(), "a meeting that was held was not removed");
    read(&mut client);
    meeting(&s, ONE, "2026-12-16", "planned", &["The bell"], &[]);
    client.shows("The bell");
    assert_eq!(blocks(&mut client, ADDED), ["Next meeting, in 7 days 16 December The bell"]);
    read(&mut client);
    std::fs::remove_file(s.store().join(path_of_meeting(ONE, "2026-12-16"))).expect("a planned meeting removed");
    shows_a_block(&mut client, REMOVED);
    assert_eq!(blocks(&mut client, REMOVED), ["16 December"], "one that was called off says which");
    read(&mut client);
    std::fs::remove_file(s.store().join(path_of_meeting(ONE, "2026-12-02"))).expect("a meeting removed");
    client.shows("Third");
    assert_eq!([CHANGED, ADDED].map(|says| blocks(&mut client, says).len()), [0, 0], "one that moves up is not new");
    assert_eq!(blocks(&mut client, REMOVED).len(), 1);
    read(&mut client);
    let reworded = owed(2, "Send both notes", &["they-wait", "pat-doe"], "2026-12-08");
    s.tasks(&json!([kept, reworded, owed(3, "Two names", &["i-wait", "pat-doe"], "2026-12-07")]));
    meets(&s, GROUP, "Harbour weekly", &["pat-doe", "sam-roe"]);
    client.shows("Harbour weekly");
    assert_eq!(blocks(&mut client, CHANGED), ["Send both notes 1 day Sent"], "a promise");
    assert_eq!(blocks(&mut client, ADDED), ["Two names 2 days Got it", "Harbour weekly"], "and a group they are part of");
    read(&mut client);
    meeting(&s, GROUP, "2026-12-09", "planned", &["The ferry"], &[]);
    client.shows("The ferry");
    read(&mut client);
    held(&s, GROUP, "2026-12-09", &["The ferry"], &[]);
    client.gone("The ferry");
    assert_eq!(band(&mut client), "");
    assert_eq!(blocks(&mut client, REMOVED), Vec::<String>::new(), "a group's meeting that was held was not removed");
    s.tasks(&json!([kept]));
    s.write("projects/route.md", &project("The route", &[]));
    shows_a_block(&mut client, REMOVED);
    assert_eq!([REMOVED, CHANGED, ADDED].map(|says| blocks(&mut client, says).len()), [2, 0, 0]);
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);

    at(&mut client, &web, &format!("resources/{ONE}.md"), HELD);
    held(&s, ONE, "2026-11-25", &["Third"], &["Not by land"]);
    client.shows("Not by land");
    assert_eq!(blocks(&mut client, CHANGED), ["25 November Not by land Third"]);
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

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
        .getBoundingClientRect();
    return box('Mentioned in').top > box('Context').bottom ? 'below' : 'beside';
})()";

#[test]
fn ac139g_ac145e_both_pages_read_in_light_and_dark_wide_and_narrow() {
    let s = store();
    crowded(&s);
    let mut client = s.client();
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    let pages = [(PAT.to_owned(), TALKS), (format!("resources/{ONE}.md"), HELD)];
    for (scheme, width) in [("light", 1440), ("dark", 1440), ("light", 760), ("dark", 760)] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (width, 900));
        client.shows("Wednesday 9 December");
        for (path, shows) in &pages {
            at(&mut client, &web, path, shows);
            let settled = client.eval("[...document.querySelectorAll('main li button')].filter((at) => ['Sent', 'Got it'].includes(at.textContent.trim())).length");
            assert_eq!(settled, if *path == PAT { 3 } else { 0 }, "{path} in {scheme} at {width}");
            assert_eq!(client.violations(), json!([]), "{path} in {scheme} at {width}");
            assert_eq!(client.eval(overflow), 0, "{path} in {scheme} at {width}");
            assert_eq!(client.complaints(), Vec::<String>::new());
            let lines = client.long_lines();
            let widest = lines.iter().map(|(_, characters)| *characters).max();
            assert!(widest.is_some_and(|widest| widest <= 80), "{path} in {scheme} at {width}: {lines:?}");
        }
        at(&mut client, &web, PAT, "It is drawn by Pat Doe.");
        assert_eq!(client.eval(BESIDE), if width == 760 { "below" } else { "beside" }, "in {scheme} at {width}");
    }
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    let web = s.serve(&[]);
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Wednesday 9 December");
    at(&mut client, &web, PAT, BETWEEN);
    let lines = client.long_lines();
    assert!(lines.iter().all(|(_, characters)| *characters <= 80), "one side has the whole sheet: {lines:?}");
}

#[test]
fn ac139g_back_and_a_session_work_as_on_the_pages_of_work() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    held_often(&s);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, &format!("resources/{ONE}.md"), HELD);
    client.click("Show 2 more");
    client.shows("11 November");
    client.eval("scrollTo(0, 200)");
    let left = client.eval("scrollY");
    assert_eq!(left, 200, "the page is long enough to be left below its top");
    client.follow("12 November");
    client.shows("1:1 with Pat");
    client.back();
    client.shows("11 November");
    client.until("scrollY === 200");
    assert_eq!(said(&mut client, HELD).len(), 14);

    at(&mut client, &web, PAT, "It is drawn by Pat Doe.");

    assert_eq!(client.eval(BESIDE), "beside");
    client.choose("button", "Start a session");
    client.shows("ready");
    assert_eq!(client.eval(BESIDE), "below");
}

fn held_often(s: &Sandbox) {
    s.write(PAT, &(person("Pat Doe", "") + "\n## Context\n\nLikes tea.\n"));
    s.write("projects/route.md", &(project("The route", &[]) + "\nIt is drawn by [[pat-doe]].\n"));
    meets(s, ONE, "Pat and me", &["pat-doe"]);
    for n in 11..=24 {
        held(s, ONE, &format!("2026-11-{n}"), &[&format!("Topic {n}")], &[]);
    }
}

#[test]
fn ac139g_a_locked_store_replaces_both_pages_and_tells_nothing_of_them() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let series = series_page("Pat and me", &["pat-doe"], "");
    let met = meeting_with(ONE, "2026-12-02", "done", &["Tides"], &["Go by sea"]);
    let (series_at, met_at) = (format!("resources/{ONE}.md"), path_of_meeting(ONE, "2026-12-02"));
    let key = s.clone_unlocked(&[(PAT, &person("Pat Doe", "")), (&series_at, &series), (&met_at, &met)]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, shows) in [(PAT, "2 December"), (&series_at, HELD)] {
        at(&mut client, &web, path, shows);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let text = client.eval("document.body.textContent").as_str().expect("a text").to_owned();
        for word in ["Pat", "Tides", "Go by sea", "2 December", "Every week"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
        client.reload();
        client.shows("Your store is locked");
        assert!(!client.traffic().iter().any(|answer| answer.body.contains("Go by sea")));
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("Go by sea");
    }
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
fn ac140f_performance_has_the_dates_of_the_reviews_and_how_much_was_saved_and_no_word_of_them() {
    let s = store();
    judged(&s);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, PERFORMANCE);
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
    assert_eq!(under(&mut client, PERFORMANCE), told);
    no_word_is_told(&mut client, "with the page");
    client.follow("20 July");
    client.shows("A secret raise.");
    assert_eq!(path_of(&mut client), "/resources/n-abc133.md");
    client.back();
    client.shows(PERFORMANCE);
    client.follow("22 December");
    client.shows("Leads in secret.");
    assert_eq!(path_of(&mut client), format!("/{REVIEW}"));
    at(&mut client, &web, "resources/sam-roe.md", SUMMARY);
    assert!(!client.text().contains(PERFORMANCE), "nothing is known of Sam: {}", client.text());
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
    let mut client = s.client();
    client.open(web.address());
    client.shows("Thursday 24 December");
    for (nth, (anchor, due, told)) in people.iter().enumerate() {
        at(&mut client, &web, &format!("resources/mate-{nth}.md"), PERFORMANCE);
        assert_eq!(under(&mut client, PERFORMANCE), [&["Next review"][..], told].concat(), "{anchor:?}, due {due:?}");
        let link = format!("[...document.querySelectorAll('main a')].some((at) => at.textContent === {:?})", told[0]);
        assert_eq!(client.eval(&link), !told[1].contains("no page"), "{anchor:?}, due {due:?}");
    }
    at(&mut client, &web, "lists/reviews", "Review of Mate 4");
    assert!(!client.text().contains("Review of Mate 5"), "too far off for the list: {}", client.text());
}

#[test]
fn ac140f_a_cycle_a_finished_review_covers_is_no_review_to_come() {
    let s = store();
    s.write(PAT, &person("Pat Doe", "review_cycle: 6m\nreview_anchor: 2027-01-05\n"));
    s.write(REVIEW, &review("2026-12-01", "done"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, PERFORMANCE);
    assert_eq!(under(&mut client, PERFORMANCE), ["Earlier reviews", "1 December"]);
}

#[test]
fn ac140f_evidence_is_counted_from_the_last_finished_review_and_is_not_there_when_there_is_none() {
    let s = store();
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", "- 2026-11-01 — another secret"]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, PERFORMANCE);
    assert_eq!(under(&mut client, PERFORMANCE), ["Evidence", "2 saved", "last on 2 December", SHOW], "every line");
    s.write(REVIEW, &review("2026-12-05", "done"));
    client.shows("None since 5 December");
    let told = ["Earlier reviews", "5 December", "Evidence", "None since 5 December", "last on 2 December", SHOW];
    assert_eq!(under(&mut client, PERFORMANCE), told);
    client.click(SHOW);
    client.shows(EVER);
    assert!(!client.text().contains("secret"), "none of them was counted: {}", client.text());
    s.write(SAVED, &evidence(&[]));
    client.gone("None since");
    assert_eq!(under(&mut client, PERFORMANCE), ["Earlier reviews", "5 December"]);
    std::fs::remove_file(s.store().join(REVIEW)).expect("the review removed");
    client.gone("Earlier reviews");
    at(&mut client, &web, PAT, SUMMARY);
    assert!(!client.text().contains(PERFORMANCE), "{}", client.text());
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

#[test]
fn ac140g_show_evidence_shows_the_lines_counted_in_place_and_they_are_closed_on_the_next_visit() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let route = project("The route", &[]);
    let lines = [
        "- 2026-11-01 — a secret kept (from [[sam-roe]])",
        "- 2026-12-02 — ran the **secret** drill — [[route]]",
        "- 2026-07-20 — long before",
    ];
    let key = s.clone_unlocked(&[
        (PAT, &(person("Pat Doe", "") + "\n## Context\n\nKnows [[route]].\n")),
        ("resources/sam-roe.md", &person("Sam Roe", "")),
        ("projects/route.md", &route),
        (REVIEW, &review("2026-07-20", "done")),
        (SAVED, &evidence(&lines)),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, PAT, SHOW);
    let show = |client: &mut Client| {
        client.click(SHOW);
        client.lists(
            "Lines of evidence",
            &[&["2 December", "ran the", "secret", "drill", "The route"], &["1 November", "a secret kept", "From Sam Roe"]],
        );
    };
    is_closed(&mut client, "at first");
    show(&mut client);
    in_order(&mut client, &["Hide evidence", "2 December", "1 November", EVER]);
    let asked: Vec<_> = client.traffic().into_iter().filter(|heard| heard.body.contains("secret")).collect();
    assert_eq!(asked.len(), 1, "one answer holds them: {asked:?}");
    assert!(!asked[0].body.contains("long before"), "only the lines counted are sent: {}", asked[0].body);
    assert_eq!(asked[0].headers["cache-control"], "no-store");
    let host = [("host".to_owned(), format!("127.0.0.1:{}", web.port()))];
    let said = client.request(&asked[0].method, &asked[0].url, &host).expect("an answer");
    assert_eq!((said.status, said.body.contains("secret")), (403, false), "none without the token");
    client.click("Hide evidence");
    is_closed(&mut client, "hidden again");

    show(&mut client);
    client.follow("The route");
    client.until("location.pathname === '/projects/route.md'");
    client.until("!document.documentElement.outerHTML.includes('a secret kept')");
    client.back();
    is_closed(&mut client, "after Back");
    show(&mut client);
    client.reload();
    is_closed(&mut client, "after a reload");
    show(&mut client);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    assert!(!client.eval("document.documentElement.outerHTML").as_str().expect("a text").contains("a secret kept"));
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    is_closed(&mut client, "after a lock");
    show(&mut client);
    client.follow(EVER);
    client.shows("long before");
    assert_eq!(path_of(&mut client), format!("/{SAVED}"));
}

#[test]
fn ac140g_evidence_shown_follows_a_change_and_reads_in_light_and_dark_wide_and_narrow() {
    let s = store();
    judged(&s);
    let zeros = "0".repeat(400);
    s.write(SAVED, &evidence(&["- 2026-12-02 — a secret", &format!("- 2026-12-01 — 1{zeros} — [[route]]")]));
    let mut client = s.client();
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    for (scheme, width) in [("light", 1440), ("dark", 1440), ("light", 760), ("dark", 760)] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (width, 900));
        client.shows("Wednesday 9 December");
        at(&mut client, &web, PAT, SHOW);
        client.click(SHOW);
        client.shows("a secret");
        assert_eq!(client.violations(), json!([]), "in {scheme} at {width}");
        assert_eq!(client.eval(overflow), 0, "in {scheme} at {width}");
        assert_eq!(client.complaints(), Vec::<String>::new());
    }
    let web = s.serve(&[]);
    client.open(web.address());
    client.shows("Wednesday 9 December");
    at(&mut client, &web, PAT, SHOW);
    client.click(SHOW);
    client.shows("a secret");
    s.write(SAVED, &evidence(&["- 2026-12-08 — one more", "- 2026-12-02 — a secret"]));
    client.lists("Lines of evidence", &[&["8 December", "one more"], &["2 December", "a secret"]]);
    client.shows("last on 8 December");
}

fn promised() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAT, &person("Pat Doe", ""));
    s.write("pinax.toml", TAGS);
    s.keep_tasks();
    s
}

#[test]
fn ac145a_ac145b_a_promise_is_settled_on_the_person_s_page_and_back_on_today_it_is_not_there() {
    let s = promised();
    s.keeps_task("Send the notes", &["they-wait", "pat-doe"], "2026-12-01");
    s.keeps_task("The plan for both", &["they-wait", "i-wait", "pat-doe"], "2026-12-07");
    s.keeps_task("Two names", &["i-wait", "pat-doe"], "2026-12-04");
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Send the notes");
    client.follow("People 1");
    client.click("Pat Doe");
    client.shows(BETWEEN);
    let both = "The plan for both 2 days Sent";
    assert_eq!(said(&mut client, "You owe Pat"), ["Send the notes 8 days, too long Sent", both]);
    assert_eq!(said(&mut client, "Pat owes you"), ["Two names 5 days Got it", both], "one tagged as both is owed");
    client.point_away();
    let seen = "[...document.querySelectorAll('main li button')].every((button) => {
        for (let at = button; at; at = at.parentElement) if (getComputedStyle(at).opacity !== '1') return false;
        return getComputedStyle(button).visibility === 'visible';
    })";
    assert_eq!(client.eval(seen), true, "always shown");
    let before = s.tree();
    client.choose("button", "Sent: Send the notes");
    client.shows("Sent: Send the notes");
    assert_eq!(said(&mut client, "You owe Pat"), [both]);
    client.choose("button", "Got it: Two names");
    client.shows("Got it: Two names");
    assert_eq!(said(&mut client, "Pat owes you"), [both]);
    client.choose("button", "Undo");
    client.shows("Undone");
    assert_eq!(said(&mut client, "Pat owes you"), ["Two names 5 days Got it", both]);
    let marks = [CHANGED, ADDED, REMOVED].map(|says| blocks(&mut client, says).len());
    assert_eq!(marks, [0, 0, 0], "one's own is not marked: {}", client.text());
    assert_eq!(s.tree(), before, "nothing is written in the store");
    client.back();
    client.back();
    client.shows("Wednesday 9 December");
    client.until("[...document.querySelectorAll('main')].some((at) => at.checkVisibility() && at.textContent.includes('Two names') && !at.textContent.includes('Send the notes'))");

    client.follow("People 1");
    client.click("Pat Doe");
    client.shows(BETWEEN);
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.choose("button", "Got it: Two names");
    client.shows("Got it: Two names");
    client.back();
    client.shows(BETWEEN);
    client.lists("Pat owes you", &[&["The plan for both", "2 days", "Sent"]]);
}
