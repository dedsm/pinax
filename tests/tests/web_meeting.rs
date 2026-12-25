use std::fs;

use pinax_spec::changing::{
    FOCUSED, SAID, UNDO, answers, asked, commits, committed, done, message, press_in, refused, state, stopped, tab_to,
    touched,
};
use pinax_spec::reading::{at, bar, blocks, headings, in_order, opened, reads_well, shows_a_block, under};
use pinax_spec::workload::project;
use pinax_spec::{Client, Sandbox, Serving, dated, evidence_page, fm, path_of_meeting, review_page, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const ONE: &str = "n-abc123";

const GROUP: &str = "n-abc124";

const PAT: &str = "resources/pat-doe.md";

const SERIES: &str = "resources/n-abc123.md";

const TITLE: &str = "1:1 with Pat";

const LAST: &str = "2026-12-02";

const TODAY: &str = "2026-12-09";

const AHEAD: &str = "2026-12-16";

const TOPICS: &str = "To talk about";

const TALKED: &str = "What you talked about";

const DECIDED: &str = "What you decided";

const NOTES: &str = "Notes";

const BETWEEN: &str = "Between you";

const EARLIER: &str = "Earlier meetings";

const NOTHING_YET: &str = "Nothing decided yet.";

const ADD_TOPIC: &str = "Add a topic";

const ADD: &str = "Add";

const ADD_DECISION: &str = "Add a decision";

const WHAT: &str = "What was decided?";

const WHY: &str = "Why?";

const DIALOG: &str = "document.querySelector('[role=dialog]')";

const TOPIC_BOX: &str = "document.querySelector('main input[aria-label=\"Add a topic\"]')";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const EMPTY: &str = "\n## Topics\n\n## Notes\n\n## Decisions\n";

fn person(name: &str) -> String {
    fm(name, "resource", "active", &["person"], "")
}

fn meeting(date: &str, status: &str, body: &str) -> String {
    of_series(ONE, date, status, body)
}

fn of_series(sid: &str, date: &str, status: &str, body: &str) -> String {
    let parent = format!("parent: \"[[{sid}]]\"\n");
    dated(&format!("{TITLE} — {date}"), status, date, &["event"], &parent) + body
}

fn with(topics: &[&str], decisions: &[&str]) -> String {
    let topics: String = topics.iter().map(|topic| format!("- [ ] {topic}\n")).collect();
    let decisions: String = decisions.iter().map(|decision| format!("- {decision}\n")).collect();
    format!("\n## Topics\n{topics}\n## Notes\n\n## Decisions\n{decisions}")
}

fn write(s: &Sandbox, date: &str, status: &str, body: &str) -> String {
    let path = path_of_meeting(ONE, date);
    s.write(&path, &meeting(date, status, body));
    path
}

fn read_alone() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write(PAT, &person("Pat Doe"));
    s.write("resources/sam-roe.md", &person("Sam Roe"));
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], ""));
    s
}

fn saved_with(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-12-01 — begun\n");
    s.write(PAT, &person("Pat Doe"));
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], ""));
    for (path, text) in pages {
        s.write(path, text);
    }
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all is saved");
    s.with_dstask()
}

fn saved(date: &str, status: &str, body: &str) -> (Sandbox, String) {
    let path = path_of_meeting(ONE, date);
    let s = saved_with(&[(&path, meeting(date, status, body))]);
    (s, path)
}

#[track_caller]
fn on<'s>(s: &'s Sandbox, path: &str, shows: &str) -> (Serving<'s>, Client) {
    let web = s.serve(&[]);
    let mut client = opened(s, &web);
    at(&mut client, &web, path, shows);
    (web, client)
}

fn said(client: &mut Client, list: &str) -> Vec<String> {
    client.items(list).iter().map(|leaves| leaves.join(" ")).collect()
}

fn band(client: &mut Client, from: &str, to: &str) -> String {
    let leaves = client.leaves();
    let Some(from) = leaves.iter().position(|leaf| leaf.starts_with(from)) else { return String::new() };
    let to = leaves[from..].iter().position(|leaf| leaf == to).unwrap_or_else(|| panic!("no {to:?}: {leaves:?}"));
    leaves[from..from + to].join(" ")
}

const BOXES: &str = "[...document.querySelectorAll('main input[type=checkbox]')].filter((at) => at.checkVisibility())
    .map((at) => [at.closest('li').innerText.split('\\n')[0].trim(), at.checked])";

fn boxes(client: &mut Client) -> Value {
    client.eval(BOXES)
}

#[track_caller]
fn is_ticked(client: &mut Client, topic: &str, to: bool) {
    client.until(&format!("({BOXES}).some(([topic, is_ticked]) => topic === {topic:?} && is_ticked === {to})"));
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until(&format!("{DIALOG} === null"));
}

#[track_caller]
fn adds(client: &mut Client, topic: &str) {
    client.fill(ADD_TOPIC, topic);
    client.choose("button", ADD);
}

#[track_caller]
fn beside_the_box(client: &mut Client, words: &str) {
    client.until(&format!("{TOPIC_BOX}.closest('form').innerText.includes({words:?})"));
    client.until(&format!("{SAID}.includes({words:?})"));
}

#[track_caller]
fn deciding(client: &mut Client) {
    client.choose("button", ADD_DECISION);
    client.until("document.activeElement.matches('[role=dialog] input')");
}

fn differences(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let text = s.git(&[&["diff", "--textconv", "-U0"], args].concat()).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

fn is_there(s: &Sandbox, path: &str) -> bool {
    s.store().join(path).exists()
}

fn is_saved(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-tree", "--name-only", "HEAD", "--", path]).ok().stdout.is_empty()
}

#[test]
fn ac148a_under_the_title_it_says_how_it_stands_its_date_and_how_often_it_is() {
    let s = read_alone();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (date, status, told) in [
        (AHEAD, "planned", ["To come", "16 December", "Every week"]),
        ("2027-01-05", "planned", ["To come", "5 January 2027", "Every week"]),
        (TODAY, "planned", ["Today", "9 December", "Every week"]),
        ("2026-12-08", "planned", ["1 day late", "8 December", "Every week"]),
        ("2026-12-05", "active", ["4 days late", "5 December", "Every week"]),
        (LAST, "done", ["Held", "2 December", "Every week"]),
        (TODAY, "done", ["Held", "9 December", "Every week"]),
        ("2026-12-03", "archived", ["Set aside", "3 December", "Every week"]),
    ] {
        let path = write(&s, date, status, EMPTY);
        at(&mut client, &web, &path, told[0]);
        let said = under(&mut client, TITLE);
        let band = &said[told.len()..];
        assert_eq!(said[..told.len()], told, "{date} {status}");
        assert!(band.is_empty() || status == "done" && band[0] == "You meet again", "the date is not in the title too: {date} {status} {said:?}");
        assert_eq!(client.eval("document.title"), ONE, "the browser keeps a neutral name");
    }
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w\n", ""));
    at(&mut client, &web, &path_of_meeting(ONE, AHEAD), "To come");
    assert_eq!(under(&mut client, TITLE), ["To come", "16 December"]);
    client.follow("All meetings");
    client.until(&format!("location.pathname === '/{SERIES}'"));
}

#[test]
fn ac148a_beside_it_are_the_six_held_before_it_and_the_rest_when_asked_for() {
    let s = read_alone();
    let topics = ["Tides", "Time off", "Who learns the crane"];
    write(&s, LAST, "done", &with(&topics, &["Pat is away", "Sam steers"]).replace("- [ ] Tides", "- [ ] ~~Dropped~~\n- [x] Tides"));
    write(&s, "2026-11-25", "done", &with(&["Tides"], &[]));
    write(&s, "2026-11-18", "done", &with(&[], &["Go by sea"]));
    write(&s, "2026-11-11", "done", EMPTY);
    for date in ["2026-11-04", "2026-10-28", "2026-10-21", "2025-12-30"] {
        write(&s, date, "done", &with(&["How the week went"], &[]));
    }
    write(&s, "2026-11-20", "archived", &with(&["Never held"], &[]));
    write(&s, "2026-11-21", "planned", &with(&["Nor this"], &[]));
    write(&s, AHEAD, "planned", EMPTY);
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], ""));
    s.write(&format!("resources/{GROUP}.md"), &series_page("Harbour weekly", &["pat-doe", "sam-roe"], ""));
    s.write(&path_of_meeting(GROUP, "2026-12-01"), &of_series(GROUP, "2026-12-01", "done", EMPTY));
    let (web, mut client) = on(&s, &path_of_meeting(ONE, AHEAD), EARLIER);
    let six = [
        "2 December 2 decisions, 3 topics",
        "25 November 1 topic",
        "18 November 1 decision",
        "11 November No topics or decisions here",
        "4 November 1 topic",
        "28 October 1 topic",
    ];
    assert_eq!(said(&mut client, EARLIER), six);
    client.click("Show 2 more");
    client.shows("30 December 2025");
    assert_eq!(said(&mut client, EARLIER)[6..], ["21 October 1 topic", "30 December 2025 1 topic"]);
    client.follow("25 November");
    client.until(&format!("location.pathname === '/{}'", path_of_meeting(ONE, "2026-11-25")));
    client.shows("Held");
    assert_eq!(said(&mut client, EARLIER)[0], "18 November 1 decision", "those before it");
    at(&mut client, &web, &path_of_meeting(ONE, "2025-12-30"), "Held");
    assert!(!client.text().contains(EARLIER), "none was before the first: {}", client.text());
}

#[test]
fn ac148a_a_decision_counts_once_whatever_is_under_it_and_a_struck_one_neither_counts_nor_leads() {
    let s = read_alone();
    let decided = ["~~Go by air~~", "Go by sea — It is cheaper\n  - Slower\n  - And wet", "> Pat said go"];
    let last = write(&s, LAST, "done", &with(&["Tides"], &decided));
    let (web, mut client) = on(&s, &write(&s, TODAY, "planned", EMPTY), EARLIER);
    assert_eq!(said(&mut client, EARLIER), ["2 December 2 decisions, 1 topic"]);
    assert_eq!(band(&mut client, "Decided last time", TOPICS), "Decided last time, 2 December Go by sea");
    at(&mut client, &web, &last, "Held");
    in_order(&mut client, &[DECIDED, "Go by air", "Go by sea", "It is cheaper", "Slower", "And wet", "Pat said go"]);
    write(&s, LAST, "done", &(with(&["Tides"], &[]) + "\n---\n"));
    at(&mut client, &web, &path_of_meeting(ONE, TODAY), EARLIER);
    assert_eq!(said(&mut client, EARLIER), ["2 December 1 topic"], "a line across decides nothing");
    assert!(!client.text().contains("Decided last time"), "{}", client.text());
}

#[test]
fn ac148b_set_aside_with_no_topic_what_is_between_you_still_comes_first() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    let body = EMPTY.replace("## Notes\n", "## Notes\n\nWritten early.\n");
    let (_web, mut client) = on(&s, &write(&s, LAST, "archived", &body), "Set aside");
    assert_eq!(headings(&mut client), [BETWEEN, DECIDED, NOTES]);
}

#[test]
fn ac148b_before_it_what_to_talk_about_comes_first_and_what_you_decided_is_always_there() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    let body = "\nWords before any section.\n\n## Odds\n\nAnd *ends*.\n\n## Decisions\n<!-- APPEND -->\n\n## Topics\n<!-- Tick -->\n\
                - [ ] The rota\n- [x] Done early\n- [ ] ~~Dropped~~\n- [ ] The bell\n\nAsk Sam first.\n\n## Notes\n\n## Empty\n";
    write(&s, LAST, "done", &with(&[], &["Go by sea"]));
    let path = write(&s, AHEAD, "planned", body);
    let (web, mut client) = on(&s, &path, TOPICS);
    assert_eq!(headings(&mut client), [TOPICS, DECIDED, "Odds", EARLIER], "a part with nothing is not there");
    assert_eq!(bar(&mut client), [TOPICS, DECIDED, "Odds"]);
    assert_eq!(under(&mut client, TOPICS)[0], "2", "the open ones are counted");
    assert_eq!(said(&mut client, TOPICS), ["The rota", "Done early", "The bell", "Dropped"]);
    in_order(&mut client, &[TOPICS, "Dropped", "Ask Sam first.", DECIDED, NOTHING_YET, "Odds", "ends"]);
    assert_eq!(under(&mut client, DECIDED), [ADD_DECISION, NOTHING_YET]);
    client.shows("Words before any section.");
    let text = client.text();
    assert!(!text.contains("Decided last time") && !text.contains("Tick") && !text.contains("APPEND"), "{text}");

    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    write(&s, AHEAD, "planned", &with(&["The rota"], &["Go by land"]));
    at(&mut client, &web, &path, "Send the notes");
    assert_eq!(headings(&mut client), [TOPICS, BETWEEN, DECIDED, EARLIER]);
    assert_eq!(said(&mut client, DECIDED), ["Go by land"]);
    assert!(!client.text().contains(NOTHING_YET), "{}", client.text());

    write(&s, AHEAD, "planned", &with(&["The rota"], &[]).replace("## Notes\n", "## Notes\n\nWritten early.\n"));
    at(&mut client, &web, &path, "Written early.");
    assert_eq!(headings(&mut client), [TOPICS, BETWEEN, DECIDED, NOTES, EARLIER], "what is written is shown");

    write(&s, AHEAD, "planned", EMPTY);
    s.tasks(&json!([]));
    at(&mut client, &web, &path, NOTHING_YET);
    assert_eq!(headings(&mut client), [TOPICS, DECIDED, EARLIER]);
    assert_eq!(under(&mut client, TOPICS), [ADD], "the box alone, and no count of nothing");
}

#[test]
fn ac148b_on_its_day_and_after_the_band_has_what_was_decided_last_and_the_notes_come_before() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    s.write("projects/route.md", &project("The route", &[]));
    write(&s, "2026-11-25", "done", &with(&[], &["Long over"]));
    let last = write(&s, LAST, "done", &with(&["Tides"], &["Ostrand waits for [[route]],\n  and so do we", "Sam steers"]));
    let notes = with(&["The rota"], &["Go by land"]).replace("## Notes\n", "## Notes\n\nPat is *tired*.\n\n- One\n- Two\n");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for date in [TODAY, "2026-12-05"] {
        let path = write(&s, date, "planned", &notes);
        at(&mut client, &web, &path, "Decided last time");
        let told = "Decided last time, 2 December Ostrand waits for The route, and so do we";
        assert_eq!(band(&mut client, "Decided last time", TOPICS), told, "{date}");
        assert_eq!(headings(&mut client), [TOPICS, BETWEEN, NOTES, DECIDED, EARLIER], "{date}");
        assert_eq!(under(&mut client, NOTES), ["Pat is", "tired", ".", "One", "Two"], "{date}");
        client.follow("Ostrand waits for The route, and so do we");
        client.until(&format!("location.pathname === '/{last}'"));
        client.shows("Held");
    }
    fs::remove_file(s.store().join(path_of_meeting(ONE, "2026-12-05"))).expect("a meeting removed");
    write(&s, LAST, "done", &with(&["Tides"], &[]));
    at(&mut client, &web, &path_of_meeting(ONE, TODAY), "The rota");
    let text = client.text();
    assert!(!text.contains("Decided last time") && !text.contains("Long over"), "nothing was decided last time: {text}");
    write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    s.tasks(&json!([]));
    at(&mut client, &web, &path_of_meeting(ONE, TODAY), NOTHING_YET);
    assert_eq!(headings(&mut client), [TOPICS, DECIDED, EARLIER], "notes that say nothing are not there");
}

#[test]
fn ac148b_once_held_the_band_says_when_they_meet_next_and_what_was_decided_comes_first() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08")]));
    let body = with(&["The rota", "The bell"], &["Go by land", "Pat leads — She asked for it, says [[route]]"])
        .replace("## Notes\n", "## Notes\n\nPat is tired.\n")
        .replace("- [ ] The rota", "- [x] The rota\n- [ ] ~~Dropped~~");
    s.write("projects/route.md", &project("The route", &[]));
    let path = write(&s, LAST, "done", &(body + "\n## Odds\n\nAnd ends.\n"));
    let (web, mut client) = on(&s, &path, "You meet again");
    assert_eq!(band(&mut client, "You meet again", DECIDED), "You meet again Today", "a week later, with no page");
    assert_eq!(headings(&mut client), [DECIDED, TALKED, NOTES, BETWEEN, "Odds"]);
    assert_eq!(bar(&mut client), [DECIDED, TALKED, NOTES, BETWEEN, "Odds"]);
    assert_eq!(said(&mut client, DECIDED), ["Go by land", "Pat leads She asked for it, says The route"]);
    assert_eq!(under(&mut client, TALKED)[0], "2", "all but the one struck");
    assert_eq!(said(&mut client, TALKED), ["The rota", "The bell", "Dropped"]);
    let talked = "[...document.querySelectorAll('main li [role=img]')].map((at) => at.getAttribute('aria-label'))";
    assert_eq!(client.eval(&format!("({talked}).filter((name) => name === 'Talked about').length")), 1);
    assert_eq!(boxes(&mut client), json!([]), "what was talked about is no longer ticked");
    client.offers("button", ADD_DECISION);
    assert!(!client.leaves().contains(&ADD.to_owned()), "a meeting held takes no topic: {}", client.text());

    let weekly = s.read(SERIES);
    s.write(SERIES, &weekly.replace("cadence: 1w", "cadence: 2w"));
    at(&mut client, &web, &path, "You meet again");
    assert_eq!(band(&mut client, "You meet again", DECIDED), "You meet again 16 December", "a date with no page");
    let links = "[...document.querySelectorAll('main a')].map((at) => at.innerText.trim())";
    assert!(!client.eval(links).as_array().expect("links").contains(&json!("16 December")), "there is none to open");
    s.write(SERIES, &weekly);
    for (date, told) in [
        (AHEAD, "You meet again 16 December"),
        (TODAY, "You meet again Today"),
        ("2026-12-08", "You meet again 1 day late 8 December"),
    ] {
        let next = write(&s, date, "planned", EMPTY);
        at(&mut client, &web, &path, "You meet again");
        assert_eq!(band(&mut client, "You meet again", DECIDED), told);
        client.follow(told.rsplit(" again ").next().expect("its day").trim_start_matches("1 day late "));
        client.until(&format!("location.pathname === '/{next}'"));
    }
    for date in [AHEAD, TODAY, "2026-12-08"] {
        fs::remove_file(s.store().join(path_of_meeting(ONE, date))).expect("a meeting removed");
    }
    for ended in [("status: active", "status: archived"), ("cadence: 1w\n", "")] {
        s.write(SERIES, &series_page("Pat and me", &["pat-doe"], "").replace(ended.0, ended.1));
        at(&mut client, &web, &path, "Go by land");
        assert!(!client.text().contains("You meet"), "{ended:?}: {}", client.text());
    }
}

fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

#[test]
fn ac148c_a_carried_topic_says_since_when_and_a_struck_one_is_struck_and_last() {
    let s = read_alone();
    s.write("projects/route.md", &project("The route", &[]));
    let topics = "\n## Topics\n- [ ] ~~Dropped~~\n- [ ] ↩ 2026-12-02#abc123 — The talk in [[route]]\n\
                  - [ ] ↩ 2026-11-25#abc124 — ~~Never mind~~\n- [x] ↩ 2025-12-30#abc125 — How *long*\n- [ ] The rota\n\
                  \u{20} - and who draws it\n\n## Decisions\n";
    let path = write(&s, AHEAD, "planned", topics);
    let (web, mut client) = on(&s, &path, TOPICS);
    let told = [
        "The talk in The route Carried over from 2 December",
        "How long Carried over from 30 December 2025",
        "The rota and who draws it",
        "and who draws it",
        "Dropped",
        "Never mind Carried over from 25 November",
    ];
    assert_eq!(said(&mut client, TOPICS), told);
    assert_eq!(under(&mut client, TOPICS)[0], "2");
    let struck = "[...document.querySelectorAll('main li del')].map((at) => at.textContent.trim())";
    assert_eq!(client.eval(struck), json!(["Dropped", "Never mind"]));
    let text = client.text();
    assert!(!text.contains('#') && !text.contains("abc12") && !text.contains('↩') && !text.contains("~~"), "{text}");
    client.follow("The route");
    client.until("location.pathname === '/projects/route.md'");
    write(&s, AHEAD, "done", topics);
    at(&mut client, &web, &path, TALKED);
    assert_eq!(said(&mut client, TALKED), told);
}

#[test]
fn ac148c_between_you_has_the_tasks_pinax_meet_lists_for_the_series_read_now() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    let group = format!("resources/{GROUP}.md");
    s.write(&group, &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "dstask_tag: harbour\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-02"),
        owed(2, "Two names", &["i-wait", "Pat-Doe"], "2026-12-08"),
        owed(3, "Of the harbour", &["they-wait", "harbour"], "2026-12-08"),
        owed(4, "Of both", &["they-wait", "i-wait", "pat-doe"], "2026-12-08"),
        owed(5, "Not between them", &["they-wait", "sam-roe"], "2026-11-01"),
        owed(6, "No promise", &["pat-doe"], "2026-11-01"),
    ]));
    let kept = "\n## Topics\n\n## Promises\n<!-- BEGIN generated: pinax meet — open dstask tasks for this series on 2026-12-01 -->\n\
                I owe:\n- An old promise — dstask:00000001\n<!-- END generated -->\n\n## Decisions\n";
    let path = write(&s, AHEAD, "planned", kept);
    let (web, mut client) = on(&s, &path, BETWEEN);
    let mine = ["Send the notes 7 days, too long Sent", "Of both 1 day Sent"];
    assert_eq!(said(&mut client, "You owe Pat"), mine);
    assert_eq!(said(&mut client, "Pat owes you"), ["Two names 1 day Got it", "Of both 1 day Sent"]);
    assert_eq!(headings(&mut client), [TOPICS, BETWEEN, DECIDED]);
    let text = client.text();
    assert!(!text.contains("An old promise") && !text.contains("Promises") && !text.contains("I owe:"), "{text}");

    write(&s, AHEAD, "planned", &kept.replace("generated -->\n\n## D", "generated -->\n\nAsk about the rest.\n\n## D"));
    at(&mut client, &web, &path, "Ask about the rest.");
    assert!(!client.text().contains("An old promise"), "{}", client.text());

    let met = path_of_meeting(GROUP, AHEAD);
    s.write(&met, &of_series(GROUP, AHEAD, "planned", EMPTY));
    at(&mut client, &web, &met, BETWEEN);
    assert_eq!(said(&mut client, "You owe them"), ["Of the harbour 1 day Sent"], "its own tag, as pinax meet reads it");
    assert_eq!(said(&mut client, "They owe you"), Vec::<String>::new());
    s.write(&group, &series_page("Harbour weekly", &["pat-doe", "sam-roe"], ""));
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "dstask_tag: sam\n"));
    s.tasks(&json!([
        owed(1, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
        owed(2, "By the tag Sam has", &["they-wait", "sam"], "2026-12-08"),
        owed(3, "By the name of the page", &["they-wait", "sam-roe"], "2026-12-08"),
        owed(4, "Of the harbour", &["they-wait", "harbour"], "2026-12-08"),
    ]));
    at(&mut client, &web, &met, "By the tag Sam has");
    let theirs = ["Send the notes 1 day Sent", "By the tag Sam has 1 day Sent"];
    assert_eq!(said(&mut client, "You owe them"), theirs, "each person's own tag, else their page's name");
    s.dstask_mode("exit1");
    at(&mut client, &web, &path, TOPICS);
    assert!(!client.text().contains(BETWEEN), "{}", client.text());
}

#[test]
fn ac148c_a_promise_is_settled_on_the_meeting_s_page() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(PAT, &person("Pat Doe"));
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], ""));
    s.write("pinax.toml", TAGS);
    s.keep_tasks();
    s.keeps_task("Send the notes", &["they-wait", "pat-doe"], "2026-12-08");
    let path = write(&s, TODAY, "planned", EMPTY);
    let (_web, mut client) = on(&s, &path, BETWEEN);
    let before = s.tree();
    client.choose("button", "Sent: Send the notes");
    done(&mut client, "Sent: Send the notes");
    assert!(!headings(&mut client).contains(&BETWEEN.to_owned()), "{}", client.text());
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!(said(&mut client, "You owe Pat"), ["Send the notes 1 day Sent"]);
    assert_eq!(s.tree(), before);
}

#[test]
fn ac148d_a_topic_is_added_as_pinax_meet_adds_it_in_one_commit_and_undone() {
    let body = with(&["The rota"], &[]);
    let ((s, path), (twin, _)) = (saved(AHEAD, "planned", &body), saved(AHEAD, "planned", &body));
    let was = s.read(&path);
    let edited = was.replace("## Notes\n", "## Notes\n\nAn agent is writing.\n");
    s.write(&path, &edited);
    let (_web, mut client) = on(&s, &path, "The rota");
    let count = commits(&s);
    let waits = "[...document.querySelectorAll('main form button')].find((at) => at.textContent.trim() === 'Add')?.matches(':disabled, [aria-disabled=true]')";
    assert_eq!(client.eval(waits), true, "nothing is written yet");
    client.fill(ADD_TOPIC, "  Who asks   the [[pat-doe|port]]? ");
    client.press("Enter");
    done(&mut client, "Topic added for 16 December");
    twin.pinax(&["meet", ONE, "--date", AHEAD, "--topic", "  Who asks   the [[pat-doe|port]]? "]).ok();
    assert_eq!(committed(&s, &format!("HEAD:{path}")), twin.read(&path));
    assert_eq!(differences(&s, &["--", &path]), ["+An agent is writing.", "+"], "what others wrote stays theirs");
    assert_eq!((touched(&s), message(&s), commits(&s)), (vec![path.clone()], "resources: 1 file".to_owned(), count + 1));
    client.lists(TOPICS, &[&["The rota"], &["Who asks the", "port", "?"]]);
    assert_eq!(client.eval(&format!("{TOPIC_BOX}.value")), "");
    assert_eq!(client.eval(&format!("document.activeElement === {TOPIC_BOX}")), true, "ready for the next one");
    let marks = ["Changed", "Just added", "Removed"].map(|says| blocks(&mut client, says).len());
    assert_eq!(marks, [0, 0, 0], "one's own is not marked: {}", client.text());
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    assert_eq!((s.read(&path), committed(&s, &format!("HEAD:{path}")), commits(&s)), (edited, was, count + 2));
    client.lists(TOPICS, &[&["The rota"]]);
}

#[test]
fn ac148d_what_pinax_meet_refuses_is_said_beside_the_box_and_the_words_stay() {
    let (s, path) = saved(TODAY, "planned", &with(&["The rota"], &[]));
    let (_web, mut client) = on(&s, &path, "The rota");
    let before = state(&s);
    for (topic, why) in [
        ("The  rota", "'The rota' is already a topic of this meeting"),
        ("The bell <!-- x", "a topic cannot contain an HTML comment marker"),
        ("~~The bell~~", "a topic cannot start with the carry arrow or be struck through"),
    ] {
        adds(&mut client, topic);
        beside_the_box(&mut client, &format!("{why}."));
        assert!(!client.text().contains("Put that right"), "there is nothing to put right: {topic}");
        assert_eq!(client.eval(&format!("{TOPIC_BOX}.value")), topic);
        assert_eq!(state(&s), before, "{topic}");
    }
    let lock = s.store().join(".git/index.lock");
    fs::write(&lock, "").expect("a lock");
    adds(&mut client, "The bell");
    beside_the_box(&mut client, "index.lock");
    assert_eq!(client.eval(&format!("{TOPIC_BOX}.value")), "The bell");
    fs::remove_file(&lock).expect("a lock removed");
    s.stage(&path, &(s.read(&path) + "\nAbout to be saved.\n"));
    let before = state(&s);
    client.choose("button", ADD);
    beside_the_box(&mut client, "a session is about to save this page");
    assert_eq!(state(&s), before);
    s.pinax(&["commit", &path]).ok();
    client.choose("button", ADD);
    done(&mut client, "Topic added for 9 December");
    client.until(&format!("!{TOPIC_BOX}.closest('form').innerText.includes('about to save')"));
}

#[test]
fn ac148d_an_undo_of_a_topic_is_refused_once_it_was_ticked_struck_or_reworded() {
    let (s, path) = saved(TODAY, "planned", &with(&["The rota"], &[]));
    let start = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let (web, mut client) = on(&s, &path, "The rota");
    for since in ["- [x] The bell", "- [ ] ~~The bell~~", "- [ ] The bells"] {
        adds(&mut client, "The bell");
        done(&mut client, "Topic added");
        s.write(&path, &s.read(&path).replace("- [ ] The bell", since));
        let before = state(&s);
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes('changed since')"));
        stopped(&mut client, &["changed since"]);
        assert_eq!(state(&s), before, "{since}");
        s.git(&["reset", "-q", "--hard", start.trim()]).ok();
        at(&mut client, &web, &path, "The rota");
    }
}

#[test]
fn ac148d_a_next_meeting_with_no_page_is_made_with_the_topic_and_undo_removes_it() {
    let held = with(&["Tides", "Time off"], &["Go by sea"]).replace("- [ ] Tides", "- [x] Tides");
    let store = || {
        let fortnight = series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w", "cadence: 2w");
        let last = path_of_meeting(ONE, LAST);
        saved_with(&[(SERIES, fortnight + "\n## Purpose\n\nTo talk.\n"), (&last, meeting(LAST, "done", &held))])
    };
    let (s, twin) = (store(), store());
    let path = path_of_meeting(ONE, AHEAD);
    let (_web, mut client) = on(&s, SERIES, "You meet on 16 December");
    assert_eq!(band(&mut client, "You meet", "Held"), "You meet on 16 December Add");
    let count = commits(&s);
    adds(&mut client, "~~x~~");
    beside_the_box(&mut client, "a topic cannot start with the carry arrow or be struck through");
    assert!(!is_there(&s, &path));
    adds(&mut client, "The rota");
    done(&mut client, "Topic added for 16 December");
    twin.pinax(&["meet", ONE, "--date", AHEAD, "--topic", "The rota"]).ok();
    assert_eq!((s.read(&path), committed(&s, &format!("HEAD:{path}"))), (twin.read(&path), twin.read(&path)));
    assert_eq!((touched(&s), commits(&s)), (vec![path.clone()], count + 1));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    client.shows("Next meeting, in 7 days");
    assert_eq!(band(&mut client, "Next meeting", "Held"), "Next meeting, in 7 days 16 December Time off The rota");
    let news = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed')?.innerText.trim()";
    client.resize(1440, 900);
    client.until(&format!("({news}) === 'What changed'"));
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    client.shows("You meet on 16 December");
    assert!(!is_there(&s, &path) && !is_saved(&s, &path));
    assert_eq!(commits(&s), count + 2);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

type Since = fn(&Sandbox, &str);

#[test]
fn ac148d_ac148f_a_page_made_with_a_topic_stays_when_more_was_written_on_it_and_all_of_it_when_linked_to() {
    let cases: [(&str, Since); 2] = [
        ("written on, in no commit", |s, path| s.write(path, &(s.read(path) + "\nMore.\n"))),
        ("written on, and saved", |s, path| {
            s.pinax(&["meet", ONE, "--date", AHEAD, "--topic", "The bell"]).ok();
            s.pinax(&["commit", path]).ok();
        }),
    ];
    let last = path_of_meeting(ONE, LAST);
    let fortnight = series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w", "cadence: 2w");
    let s = saved_with(&[(SERIES, fortnight), (&last, meeting(LAST, "done", EMPTY))]);
    let start = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let path = path_of_meeting(ONE, AHEAD);
    let (web, mut client) = on(&s, SERIES, "You meet on 16 December");
    for (what, since) in cases {
        adds(&mut client, "The rota");
        done(&mut client, "Topic added for 16 December");
        since(&s, &path);
        let want = s.read(&path).replace("- [ ] The rota\n", "");
        client.choose("button", UNDO);
        done(&mut client, "Undone");
        assert_eq!(s.read(&path), want, "{what}: the topic alone is taken back");
        assert!(is_saved(&s, &path) && !committed(&s, &format!("HEAD:{path}")).contains("The rota"), "{what}");
        s.git(&["reset", "-q", "--hard", start.trim()]).ok();
        at(&mut client, &web, SERIES, "You meet on 16 December");
    }
    adds(&mut client, "The rota");
    done(&mut client, "Topic added for 16 December");
    s.write(PAT, &(s.read(PAT) + &format!("\nSee [[{}]].\n", path.trim_end_matches(".md"))));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('linked to by now')"));
    assert_eq!(state(&s), before, "a link to it would lead nowhere");
}

#[test]
fn ac148d_a_next_date_that_passed_or_is_today_is_today_and_none_without_a_cadence_or_when_it_ended() {
    let s = read_alone();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    write(&s, "2026-11-25", "done", EMPTY);
    s.write(SERIES, &(series_page("Pat and me", &["pat-doe"], "") + "\n## Purpose\n\nTo talk.\n"));
    at(&mut client, &web, SERIES, "To talk.");
    assert_eq!(band(&mut client, "You meet", "Held"), "You meet today Add", "a week after the last is over");
    s.write(SERIES, &s.read(SERIES).replace("cadence: 1w", "cadence: 6w"));
    at(&mut client, &web, SERIES, "You meet on 6 January 2027");
    for (was, now) in [("status: active", "status: archived"), ("cadence: 6w\n", "")] {
        let text = s.read(SERIES);
        s.write(SERIES, &text.replace(was, now));
        at(&mut client, &web, SERIES, "To talk.");
        assert!(!client.text().contains("You meet"), "{now}: {}", client.text());
        at(&mut client, &web, PAT, "Pat Doe");
        client.shows("All 1 held");
        assert!(!client.text().contains("You meet"), "{now}: {}", client.text());
        s.write(SERIES, &text);
    }
}

#[test]
fn ac148d_a_person_s_page_takes_a_topic_for_the_first_of_their_meetings_named_when_which_is_not_plain() {
    let ahead = path_of_meeting(ONE, "2026-12-14");
    let s = saved_with(&[
        ("resources/sam-roe.md", person("Sam Roe")),
        (SERIES, series_page("Pat and me", &["pat-doe"], "").replace("cadence: 1w", "cadence: 6w")),
    ]);
    let (web, mut client) = on(&s, PAT, "You meet on");
    assert_eq!(band(&mut client, "You meet", "1:1s"), "You meet on 12 January 2027 Add", "the only one is not named");
    let planned = with(&["The rota"], &[]);
    s.write(&ahead, &meeting("2026-12-14", "planned", &planned));
    s.commit_all_past_the_gate("resources: 1 file");
    at(&mut client, &web, PAT, "Next meeting, in 5 days");
    assert_eq!(band(&mut client, "Next meeting", "1:1s"), "Next meeting, in 5 days 14 December The rota Add");
    adds(&mut client, "The bell");
    done(&mut client, "Topic added for 14 December");
    assert!(committed(&s, &format!("HEAD:{ahead}")).contains("\n- [ ] The rota\n- [ ] The bell\n"));
    client.shows("Next meeting, in 5 days");
    assert_eq!(band(&mut client, "Next meeting", "1:1s"), "Next meeting, in 5 days 14 December The rota The bell Add");

    let walks = "resources/n-abc125.md";
    s.write(walks, &series_page("Walks", &["pat-doe"], "").replace("cadence: 1w", "cadence: 2w"));
    s.commit_all_past_the_gate("resources: 1 file");
    at(&mut client, &web, PAT, "Next meeting, in 5 days");
    let told = "Next meeting, in 5 days 14 December Pat and me The rota The bell Add";
    assert_eq!(band(&mut client, "Next meeting", "1:1s"), told, "with two, which one it is");
    s.write(walks, &s.read(walks).replace("cadence: 2w", "cadence: 1w"));
    at(&mut client, &web, PAT, "You meet today");
    assert_eq!(band(&mut client, "You meet", "1:1s"), "You meet today Walks Add");

    s.write(&format!("resources/{GROUP}.md"), &series_page("Harbour weekly", &["pat-doe", "sam-roe"], "").replace("cadence: 1w", "cadence: 11d"));
    fs::remove_file(s.store().join(walks)).expect("a series removed");
    s.commit_all_past_the_gate("resources: 2 files");
    at(&mut client, &web, PAT, "You meet on 12 December");
    assert_eq!(band(&mut client, "You meet", "1:1s"), "You meet on 12 December Harbour weekly Add", "a group's is named");
    adds(&mut client, "The ferry");
    done(&mut client, "Topic added for 12 December");
    let made = path_of_meeting(GROUP, "2026-12-12");
    assert!(committed(&s, &format!("HEAD:{made}")).contains("\n- [ ] The ferry\n"));
    client.shows("Next meeting, in 3 days");
    let told = "Next meeting, in 3 days 12 December Harbour weekly The ferry Add";
    assert_eq!(band(&mut client, "Next meeting", "1:1s"), told);
}

#[test]
fn ac148d_ac148e_ac148f_a_request_names_a_meeting_and_a_change_it_takes_and_nothing_else() {
    let (today, ahead, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD), path_of_meeting(ONE, LAST));
    let judged = "resources/n-abc130.md";
    let kept = "resources/n-abc131.md";
    let topics = with(&["The rota", "The bell", "~~Dropped~~"], &["Go by sea"]);
    let s = saved_with(&[
        ("projects/route.md", project("The route", &[])),
        (&today, meeting(TODAY, "planned", &topics)),
        (&ahead, meeting(AHEAD, "planned", &topics)),
        (&last, meeting(LAST, "done", &topics.replace("- [ ]", "- [x]"))),
        ("areas/example-area.md", fm("Work", "area", "active", &[], "")),
        (judged, review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", &topics)),
        (kept, evidence_page(Some("pat-doe"), &["- 2026-12-02 — steered"]) + &topics),
    ]);
    let (web, mut client) = on(&s, &today, "The rota");
    let others = |mine: &str, more: &[&str]| -> Vec<(String, String)> {
        let paths = ["projects/route.md", PAT, judged, kept, "log.md", "index.md", "resources/none.md", "../outside.md", ""];
        paths.iter().chain(more).map(|other| (mine.to_owned(), (*other).to_owned())).collect()
    };
    let undone = |client: &mut Client, says: &str, bodies: Vec<(String, String)>| {
        let heard = asked(client, says);
        client.choose("button", UNDO);
        done(client, "Undone");
        let bodies: Vec<(&str, &str)> = bodies.iter().map(|(from, to)| (from.as_str(), to.as_str())).collect();
        refused(client, &s, &heard, &bodies);
    };
    client.choose("checkbox", "The rota");
    done(&mut client, "Talked about: The rota");
    let mut bodies = others(&today, &[&ahead, &last, SERIES]);
    bodies.extend([("true", "\"yes\""), ("{", "{\"text\":\"mine\",")].map(|(a, b)| (a.to_owned(), b.to_owned())));
    undone(&mut client, "The rota", bodies);

    adds(&mut client, "The ferry");
    done(&mut client, "Topic added");
    let mut bodies = others(&today, &[&last, SERIES]);
    bodies.extend([("The ferry", "  "), (TODAY, "soon"), ("{", "{\"text\":\"mine\",")].map(|(a, b)| (a.to_owned(), b.to_owned())));
    undone(&mut client, "The ferry", bodies);

    deciding(&mut client);
    client.fill(WHAT, "Pat leads");
    client.fill(WHY, "She asked");
    press_in(&mut client, "[role=dialog]", ADD);
    done(&mut client, "Decision added");
    let mut bodies = others(&today, &[SERIES]);
    let forged = [("Pat leads", " "), ("Pat leads", "Pat leads\\n## Notes"), ("{", "{\"text\":\"mine\",")];
    bodies.extend(forged.map(|(a, b)| (a.to_owned(), b.to_owned())));
    undone(&mut client, "Pat leads", bodies);
    at(&mut client, &web, &today, "Go by sea");
    assert_eq!(client.complaints().into_iter().filter(|said| !said.contains("Failed to load")).count(), 0);
}

#[test]
fn ac148e_before_its_day_and_once_held_a_topic_is_no_box_and_in_between_it_is_one() {
    let s = read_alone();
    let topics = with(&["The rota", "~~Dropped~~"], &[]).replace("- [ ] The rota", "- [ ] The rota\n- [x] The bell");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let open = json!([["The rota", false], ["The bell", true]]);
    for (date, status, want) in [
        (AHEAD, "planned", json!([])),
        (TODAY, "planned", open.clone()),
        ("2026-12-08", "planned", open),
        (LAST, "done", json!([])),
        ("2026-12-01", "archived", json!([])),
    ] {
        let path = write(&s, date, status, &topics);
        at(&mut client, &web, &path, "The rota");
        assert_eq!(boxes(&mut client), want, "{date} {status}");
        assert_eq!(client.leaves().contains(&ADD.to_owned()), status == "planned", "{date} {status}");
    }
    s.write(SERIES, &series_page("Pat and me", &["pat-doe"], "").replace("status: active", "status: archived"));
    at(&mut client, &web, &path_of_meeting(ONE, AHEAD), "To come");
    client.shows("The rota");
    assert!(!client.leaves().contains(&ADD.to_owned()), "a series that ended takes no topic: {}", client.text());
}

#[test]
fn ac148e_a_tick_writes_its_own_line_and_nothing_else_and_so_does_its_undo() {
    let odd = "\n## Topics\n- [ ] The rota\n  * [X] ↩ 2026-12-02#abc123 —  Who   leads \n- [ ] The bell\n\n## Notes\n\n- [ ] The rota\n\n## Decisions\n";
    let (s, path) = saved(TODAY, "planned", odd);
    let was = s.read(&path);
    s.write(&path, &was.replace("## Notes\n", "## Notes\n\nAn agent is writing.\n"));
    let (_web, mut client) = on(&s, &path, "The rota");
    let count = commits(&s);
    client.choose("checkbox", "The rota");
    done(&mut client, "Talked about: The rota");
    is_ticked(&mut client, "The rota", true);
    assert_eq!(differences(&s, &["HEAD~1", "HEAD", "--", &path]), ["-- [ ] The rota", "+- [x] The rota"]);
    assert_eq!(differences(&s, &["--", &path]), ["+An agent is writing.", "+"]);
    assert_eq!((touched(&s), message(&s), commits(&s)), (vec![path.clone()], "resources: 1 file".to_owned(), count + 1));
    assert_eq!(under(&mut client, TOPICS)[0], "1", "one is still open");
    client.choose("checkbox", "Who leads");
    done(&mut client, "Still to talk about: Who leads");
    let line = "  * [X] ↩ 2026-12-02#abc123 —  Who   leads ";
    let now = line.replace("[X]", "[ ]");
    assert_eq!(differences(&s, &["HEAD~1", "HEAD", "--", &path]), [format!("-{line}"), format!("+{now}")]);
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    assert!(s.read(&path).contains(&format!("\n{line}\n")), "the mark it had comes back: {}", s.read(&path));
    client.choose("checkbox", "The rota");
    done(&mut client, "Still to talk about: The rota");
    assert_eq!((committed(&s, &format!("HEAD:{path}")), commits(&s)), (was, count + 4));
    let marks = ["Changed", "Just added", "Removed"].map(|says| blocks(&mut client, says).len());
    assert_eq!(marks, [0, 0, 0], "one's own is not marked: {}", client.text());
}

#[test]
fn ac148e_a_topic_no_longer_there_or_in_no_commit_changes_nothing_and_says_so() {
    let (s, path) = saved(TODAY, "planned", &with(&["The rota", "The bell"], &[]));
    let was = s.read(&path);
    let (_web, mut client) = on(&s, &path, "The rota");
    client.hold_answers("/api/*");
    client.choose("checkbox", "The rota");
    s.write(&path, &was.replace("The rota", "The new rota"));
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('no longer a topic')"));
    stopped(&mut client, &["“The rota” is no longer a topic of this meeting"]);
    assert_eq!(state(&s), before);
    client.shows("The new rota");
    client.choose("checkbox", "The new rota");
    client.until(&format!("{SAID}.includes('never saved')"));
    stopped(&mut client, &["“The new rota” was never saved", &format!("pinax commit {path}")]);
    assert_eq!(state(&s), before);
    is_ticked(&mut client, "The new rota", false);

    s.pinax(&["commit", &path]).ok();
    client.choose("checkbox", "The new rota");
    done(&mut client, "Talked about: The new rota");
    s.write(&path, &s.read(&path).replace("The new rota", "Another rota"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('changed since')"));
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);

    s.write(&path, &s.read(&path).replace("- [ ] The bell", "- [x] The bell"));
    s.pinax(&["commit", &path]).ok();
    is_ticked(&mut client, "The bell", true);
    client.hold_answers("/api/*");
    client.choose("checkbox", "The bell");
    s.write(&path, &s.read(&path).replace("- [x] The bell", "- [ ] The bell"));
    s.pinax(&["commit", &path]).ok();
    let before = state(&s);
    client.let_answers_come();
    is_ticked(&mut client, "The bell", false);
    assert_eq!(state(&s), before, "what the page says already is written by nobody");
}

#[test]
fn ac148f_a_decision_is_asked_for_with_its_reason_and_appended_in_one_commit() {
    let body = "\n## Topics\n\n## Decisions\n<!-- APPEND. -->\n- Go by sea\n\n## Odds\n\nAnd ends.\n";
    let (s, path) = saved(TODAY, "planned", body);
    let was = s.read(&path);
    s.write(&path, &was.replace("And ends.", "An agent is writing."));
    let (_web, mut client) = on(&s, &path, "Go by sea");
    let count = commits(&s);
    deciding(&mut client);
    let text = client.eval(&format!("{DIALOG}.innerText")).as_str().expect("a text").to_owned();
    for words in [ADD_DECISION, TITLE, WHAT, WHY, "In half a year this is the part you will look for.", "Cancel"] {
        assert!(text.contains(words), "{words:?} in {text}");
    }
    let waits = format!("[...{DIALOG}.querySelectorAll('button')].find((at) => at.textContent.trim() === 'Add').matches(':disabled, [aria-disabled=true]')");
    client.fill(WHAT, "   ");
    assert_eq!(client.eval(&waits), true, "a decision says what");
    client.fill(WHAT, " Operations   signs off ");
    client.fill(WHY, "It was missed twice,\n\nand Pat  asked.\n");
    press_in(&mut client, "[role=dialog]", ADD);
    done(&mut client, "Decision added");
    no_dialog(&mut client);
    let line = "- Operations signs off — It was missed twice, and Pat asked.";
    let want = was.replace("- Go by sea\n", &format!("- Go by sea\n{line}\n"));
    assert_eq!(committed(&s, &format!("HEAD:{path}")), want);
    assert_eq!(differences(&s, &["--", &path]), ["-And ends.", "+An agent is writing."]);
    assert_eq!((touched(&s), message(&s), commits(&s)), (vec![path.clone()], "resources: 1 file".to_owned(), count + 1));
    client.lists(DECIDED, &[&["Go by sea"], &["Operations signs off", "It was missed twice, and Pat asked."]]);
    deciding(&mut client);
    client.fill(WHAT, "Pat leads");
    client.press("Enter");
    done(&mut client, "Decision added");
    no_dialog(&mut client);
    assert!(committed(&s, &format!("HEAD:{path}")).contains(&format!("\n{line}\n- Pat leads\n\n## Odds\n")));
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    assert_eq!((committed(&s, &format!("HEAD:{path}")), commits(&s)), (want, count + 3));
}

#[test]
fn ac148f_a_meeting_held_or_with_no_such_section_takes_one_too_and_what_stops_it_is_said_in_the_dialog() {
    let (s, path) = saved(LAST, "done", "\nOnly words.");
    let was = s.read(&path);
    let (_web, mut client) = on(&s, &path, NOTHING_YET);
    let before = state(&s);
    deciding(&mut client);
    let marker = format!("{DIALOG}.innerText.includes('cannot contain an HTML comment marker')");
    client.fill(WHAT, "Go <!-- by sea");
    client.press("Enter");
    client.until(&marker);
    assert_eq!(state(&s), before);
    let lock = s.store().join(".git/index.lock");
    fs::write(&lock, "").expect("a lock");
    client.fill(WHAT, "Go by sea");
    client.fill(WHY, "It is quick");
    press_in(&mut client, "[role=dialog]", ADD);
    client.until(&format!("{DIALOG}.innerText.includes('index.lock')"));
    client.until(&format!("{SAID}.includes('index.lock')"));
    let kept = format!("[...{DIALOG}.querySelectorAll('input, textarea')].map((at) => at.value)");
    assert_eq!(client.eval(&kept), json!(["Go by sea", "It is quick"]));
    fs::remove_file(&lock).expect("a lock removed");
    client.fill(WHY, "It is <!-- quick");
    press_in(&mut client, "[role=dialog]", ADD);
    client.until(&marker);
    assert_eq!(state(&s), before, "nor in the reason");
    client.fill(WHY, "It is quick");
    press_in(&mut client, "[role=dialog]", ADD);
    done(&mut client, "Decision added");
    let now = committed(&s, &format!("HEAD:{path}"));
    assert_eq!(now, format!("{was}\n\n## Decisions\n- Go by sea — It is quick\n"));
    client.lists(DECIDED, &[&["Go by sea", "It is quick"]]);

    s.write(&path, &s.read(&path).replace("It is quick", "It is slow"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('changed since')"));
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac148g_nothing_of_a_review_or_evidence_is_told_beyond_what_the_page_itself_says() {
    let s = read_alone();
    s.write("pinax.toml", TAGS);
    let review = fm("Pat in private", "resource", "active", &["perf-review"], "subject: \"[[pat-doe]]\"\ndue: 2026-12-20\n");
    let path = path_of_meeting(ONE, TODAY);
    s.write("resources/n-abc130.md", &(review + &format!("\nSecret words of [[{}]].\n", path.trim_end_matches(".md"))));
    let line = format!("- 2026-12-02 — secret words, [[{}]]", path.trim_end_matches(".md"));
    s.write("resources/n-abc131.md", &evidence_page(Some("pat-doe"), &[&line]));
    s.tasks(&json!([
        owed(1, "Finish [[n-abc130]]", &["they-wait", "pat-doe"], "2026-12-01"),
        owed(2, "Send the notes", &["they-wait", "pat-doe"], "2026-12-08"),
    ]));
    write(&s, LAST, "done", &with(&["Read [[n-abc131]]", "Tides"], &["As [[n-abc130]] says", "Go by sea"]));
    write(&s, TODAY, "planned", &with(&["The rota", "What [[n-abc130]] says"], &[]));
    let (web, mut client) = on(&s, &path, "The rota");
    assert_eq!(band(&mut client, "Decided last time", TOPICS), "Decided last time, 2 December Go by sea");
    assert_eq!(said(&mut client, EARLIER), ["2 December 1 decision, 1 topic"]);
    assert_eq!(said(&mut client, "You owe Pat"), ["Send the notes 1 day Sent"]);
    assert_eq!(said(&mut client, TOPICS), ["The rota", "What n-abc130 says"], "what was written there stays, by its neutral name");
    assert!(!client.text().contains("Mentioned in"), "{}", client.text());
    let mut traffic = client.traffic();
    at(&mut client, &web, &path_of_meeting(ONE, LAST), "Go by sea");
    traffic.extend(client.traffic());
    assert!(traffic.iter().any(|heard| heard.body.contains("The rota")), "what is sent is read");
    for heard in traffic.into_iter().filter(|heard| !heard.url.contains("/assets/")) {
        for word in ["in private", "ecret words", "Finish"] {
            assert!(!heard.body.contains(word), "{word:?} is told by {}: {}", heard.url, heard.body);
        }
    }
}

#[test]
fn ac148g_what_others_change_is_marked_where_it_stands_and_back_finds_the_page_as_it_was_left() {
    let s = read_alone();
    let last = write(&s, LAST, "done", &with(&["Tides"], &["Go by sea"]));
    for n in 10..=17 {
        write(&s, &format!("2026-10-{n}"), "done", &with(&["Tides"], &[]));
    }
    let long = "\n## Odds\n\n".to_owned() + &"And ends.\n\n".repeat(60);
    let path = write(&s, TODAY, "planned", &(with(&["The rota", "The bell", "The mooring"], &[]) + &long));
    let (_web, mut client) = on(&s, &path, "The rota");
    let ready = with(&["The rota", "The ferry", "The bell", "The mooring"], &["Pat leads"]).replace("- [ ] The bell", "- [x] The bell") + &long;
    write(&s, TODAY, "planned", &ready);
    client.shows("Pat leads");
    is_ticked(&mut client, "The bell", true);
    assert_eq!(blocks(&mut client, "Changed"), ["The bell"], "ticked by another");
    assert_eq!(blocks(&mut client, "Just added"), ["The ferry", "Pat leads"]);
    let removed = ready.replace("- [ ] The mooring\n", "");
    write(&s, TODAY, "planned", &removed);
    shows_a_block(&mut client, "Removed");
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.back();
    client.shows("Pat leads");
    let marks = ["Changed", "Just added", "Removed"].map(|says| blocks(&mut client, says).len());
    assert_eq!(marks, [0, 0, 0], "{}", client.text());
    client.click("Show 3 more");
    client.shows("10 October");
    client.eval("scrollTo(0, 200)");
    assert_eq!(client.eval("scrollY"), 200, "the page is long enough to be left below its top");
    client.follow("2 December");
    client.until(&format!("location.pathname === '/{last}'"));
    client.shows("Held");
    client.back();
    client.shows("10 October");
    client.until("scrollY === 200");

    let held = removed.replace("- [ ] The ferry\n", "- [ ] The ferry\n- [ ] The mast\n");
    write(&s, TODAY, "done", &held);
    client.shows("You meet again");
    assert_eq!(headings(&mut client)[..2], [DECIDED, TALKED]);
    let marked = ["Just added", "Removed"].map(|says| blocks(&mut client, says));
    assert_eq!(marked, [vec!["The mast".to_owned()], vec![]], "what only moved is not new, nor gone: {}", client.text());
}

const BESIDE: &str = "(() => {
    const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name).getBoundingClientRect();
    return box('Earlier meetings').top > box('What you decided').bottom ? 'below' : 'beside';
})()";

#[test]
fn ac148g_a_session_beside_it_leaves_it_whole_and_a_locked_store_takes_it_away() {
    let s = Sandbox::new().at(NOW).with_hc();
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let key = s.clone_unlocked(&[
        (PAT, &person("Pat Doe")),
        (SERIES, &series_page("Pat and me", &["pat-doe"], "")),
        (&last, &meeting(LAST, "done", &with(&["Tides"], &["Go by sea"]))),
        (&path, &meeting(TODAY, "planned", &with(&["The rota"], &[]))),
    ]);
    let (_web, mut client) = on(&s, &path, "The rota");
    client.shows(EARLIER);
    assert_eq!(client.eval(BESIDE), "beside");
    client.choose("button", "Start a session");
    client.shows("ready");
    assert_eq!(client.eval(BESIDE), "below");
    client.offers("checkbox", "The rota");
    client.fill(ADD_TOPIC, "The bell");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    let text = client.eval("document.body.textContent").as_str().expect("a text").to_owned();
    for word in ["Pat", "The rota", "Go by sea", "2 December", "Every week"] {
        assert!(!text.contains(word), "{word:?} in {text}");
    }
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("The rota");
}

#[test]
fn ac148g_by_keyboard_alone_a_topic_is_added_and_ticked_and_a_decision_made() {
    let (s, path) = saved(TODAY, "planned", &with(&["The rota"], &[]));
    let (_web, mut client) = on(&s, &path, "The rota");
    tab_to(&mut client, "document.activeElement.matches('main input[type=checkbox]')");
    client.press("Space");
    done(&mut client, "Talked about: The rota");
    client.until("document.activeElement.matches('main input[type=checkbox]') && document.activeElement.checked");
    tab_to(&mut client, &format!("document.activeElement === {TOPIC_BOX}"));
    client.keys("The bell");
    client.press("Enter");
    done(&mut client, "Topic added for 9 December");
    client.until(&format!("document.activeElement === {TOPIC_BOX} && {TOPIC_BOX}.value === ''"));
    client.keys("The ferry");
    client.press("Tab");
    client.until(&format!("{FOCUSED} === {ADD:?}"));
    client.press("Enter");
    client.lists(TOPICS, &[&["The rota"], &["The bell"], &["The ferry"]]);
    client.until(&format!("document.activeElement === {TOPIC_BOX}"));
    tab_to(&mut client, &format!("{FOCUSED} === {ADD_DECISION:?}"));
    client.press("Enter");
    client.until("document.activeElement.matches('[role=dialog] input')");
    client.keys("Pat leads");
    client.press("Tab");
    client.keys("She asked");
    client.press("Control+Enter");
    done(&mut client, "Decision added");
    no_dialog(&mut client);
    client.until(&format!("{FOCUSED} === {ADD_DECISION:?}"));
    tab_to(&mut client, &format!("{FOCUSED} === {UNDO:?}"));
    client.press("Enter");
    done(&mut client, "Undone");
    let text = s.read(&path);
    assert!(text.contains("- [x] The rota\n- [ ] The bell\n- [ ] The ferry\n") && !text.contains("Pat leads"), "{text}");
}

#[test]
fn ac148g_it_reads_in_light_and_dark_wide_and_narrow_before_during_and_after() {
    let zeros = "0".repeat(300);
    let long = [format!("1{zeros}"), "Unbroken".repeat(20)];
    let [first, second] = long.each_ref().map(String::as_str);
    let topics = with(&[first, second, "~~Dropped~~", "↩ 2026-12-02#abc123 — The rota"], &[first, &format!("Pat leads — {second}")]);
    let pages = [(AHEAD, "planned"), (TODAY, "planned"), (LAST, "done")];
    let text = |(date, status)| (path_of_meeting(ONE, date), meeting(date, status, &topics));
    let all = pages.map(text);
    let held = |n: u32| (path_of_meeting(ONE, &format!("2026-11-{n}")), meeting(&format!("2026-11-{n}"), "done", &topics));
    let earlier: Vec<_> = (10..18).map(held).collect();
    let fortnight = (format!("resources/{GROUP}.md"), series_page(second, &["pat-doe", "sam-roe"], "").replace("cadence: 1w", "cadence: 2w"));
    let sam = ("resources/sam-roe.md".to_owned(), person("Sam Roe"));
    let bare = (path_of_meeting(ONE, "2026-10-01"), meeting("2026-10-01", "done", EMPTY));
    let every: Vec<(&str, String)> =
        all.iter().chain(&earlier).chain([&fortnight, &sam, &bare]).map(|(path, text)| (path.as_str(), text.clone())).collect();
    let s = saved_with(&every);
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([owed(1, first, &["they-wait", "pat-doe"], "2026-11-01"), owed(2, second, &["i-wait", "pat-doe"], "2026-12-08")]));
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows("Wednesday 9 December");
        for (path, shows) in [(&all[0].0, TOPICS), (&all[2].0, "You meet again"), (&fortnight.0, "You meet on 15 December")] {
            at(&mut client, &web, path, shows);
            reads_well(&mut client, path, scheme);
        }
        at(&mut client, &web, &all[1].0, "Decided last time");
        adds(&mut client, "The rota");
        beside_the_box(&mut client, "is already a topic of this meeting");
        reads_well(&mut client, "the day of the meeting, a topic refused", scheme);
        let lines = client.long_lines();
        let widest = lines.iter().map(|(_, characters)| *characters).max();
        assert!(widest.is_some_and(|widest| widest <= 80), "in {scheme}: {lines:?}");
        at(&mut client, &web, &bare.0, NOTHING_YET);
        deciding(&mut client);
        reads_well(&mut client, "the decision's dialog", scheme);
        client.press("Escape");
        no_dialog(&mut client);
        assert_eq!(client.complaints(), Vec::<String>::new());
    }
}
