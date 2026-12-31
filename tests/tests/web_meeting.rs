use pinax_spec::changing::{
    FOCUSED, SAID, UNDO, answers, beside_the_tasks, commits, committed, done, press_in, state, stopped, tab_to,
};
use pinax_spec::inbox::{ROUTE, is_there};
use pinax_spec::meeting_open::{
    ADD, AHEAD, BETWEEN, CLOSE, COUNTS_ANSWERS, DECIDED, DIALOG, EMPTY, GROUP, HARBOUR, LAST, MARKS, NOTES,
    NOTHING_YET, NOW, ONE, PRIVATE, SERIES, TAGS, TALKED, THE_DAY, TITLE, TODAY, TOPICS, TYPED, band,
    finishes_the_review, first, is_at, is_saved, judged, marks_nothing, meeting, no_dialog, of_series, of_the_harbour,
    opens, owed, person, read_alone, saved_with, the_dialog, the_notes_hold, undone, weekly, with, write,
};
use pinax_spec::page_read::joined as said;
use pinax_spec::prepared::{
    LEADS, PREPARE, SINCE, a_group_and_its_promises, met, of_the_meeting, prepares, promised, work,
};
use pinax_spec::reading::{
    SHAPES, at, bar, blocks, headings, in_order, long_lines, never_says, reads_well, shows_a_block, under,
};
use pinax_spec::session_beside::{
    SESSIONS, SHOW, START, ends, heard, hide, is_said_to, listed, says_under_the_bar, works_on,
};
use pinax_spec::waiting::{field, focus_where, leaves, named, page_text, script, text_of, texts, the_session};
use pinax_spec::walking::step;
use pinax_spec::work_changed::PAT;
use pinax_spec::workload::project;
use pinax_spec::{Client, Sandbox, path_of_meeting, series_page};
use serde_json::{Value, json};

const EARLIER: &str = "Earlier meetings";

const ADD_TOPIC: &str = "Add a topic";

const ADD_DECISION: &str = "Add a decision";

const WHAT: &str = "What was decided?";

const WHY: &str = "Why?";

const TOPIC_BOX: &str =
    "[...document.querySelectorAll('main input[aria-label=\"Add a topic\"]')].find((at) => at.checkVisibility())";

const BOXES: &str = "[...document.querySelectorAll('main input[type=checkbox]')].filter((at) => at.checkVisibility())
    .map((at) => [at.closest('li').innerText.split('\\n')[0].trim(), at.checked])";

#[track_caller]
fn is_ticked(client: &mut Client, topic: &str, to: bool) {
    client.until(&format!("({BOXES}).some(([topic, is_ticked]) => topic === {topic:?} && is_ticked === {to})"));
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

#[test]
fn ac148a_ac148b_ac148c_ac148d_ac148g_before_its_day_it_is_read_and_followed_and_a_topic_is_added_where_the_next_is_told()
 {
    let (ahead, meets) = (path_of_meeting(ONE, AHEAD), path_of_meeting(GROUP, "2026-12-13"));
    let body = "\nWords before any section.\n\n## Odds\n\nAnd *ends*.\n\n## Decisions\n<!-- APPEND -->\n\n## Topics\n<!-- Tick -->\n\
                - [ ] ~~Dropped~~\n- [ ] ↩ 2026-12-02#abc123 — The talk in [[route]]\n- [ ] ↩ 2026-11-25#abc124 — ~~Never mind~~\n\
                - [x] ↩ 2025-12-30#abc125 — How *long*\n- [ ] The rota\n  - and who draws it\n\nAsk Sam first.\n\n## Notes\n\n## Empty\n";
    let held = |date: &str, topics: &[&str], decisions: &[&str]| {
        (path_of_meeting(ONE, date), meeting(date, "done", &with(topics, decisions)))
    };
    let before = [
        held(LAST, &["Tides", "Time off"], &["Pat is away"]),
        held("2026-11-25", &["Tides"], &[]),
        held("2026-11-18", &[], &["Go by sea"]),
        held("2026-11-11", &[], &[]),
        held("2026-11-04", &["Tides"], &[]),
        held("2026-10-28", &["Tides"], &[]),
        held("2026-10-21", &["Tides"], &[]),
        held("2025-12-30", &["Tides"], &[]),
    ];
    let (harbour, aside) = (path_of_meeting(GROUP, LAST), path_of_meeting(ONE, "2026-12-01"));
    let mut pages = vec![
        (aside.as_str(), meeting("2026-12-01", "archived", EMPTY)),
        (ROUTE, project("The route", &[])),
        (ahead.as_str(), meeting(AHEAD, "planned", body)),
        (HARBOUR, of_the_harbour("11d")),
        (harbour.as_str(), of_series(GROUP, LAST, "done", &with(&["Time off"], &["Go by sea"]))),
    ];
    pages.extend(judged(&ahead));
    pages.extend(before.iter().map(|(path, text)| (path.as_str(), text.clone())));
    let s = saved_with(&pages);
    s.write("pinax.toml", TAGS);
    finishes_the_review(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "how it stands, and its parts, with what to talk about first", |client| {
        at(client, &web, &ahead, EARLIER);
        client.has(under(TITLE).called("nor is the date in the title too"), ["To come", "16 December", "Every week"]);
        client.has(script("document.title").called("the browser keeps a neutral name"), ONE);
        client.has(
            headings().called("a part with nothing is not there"),
            [TOPICS, SINCE, BETWEEN, DECIDED, "Odds", EARLIER],
        );
        client.has(bar(), [TOPICS, SINCE, BETWEEN, DECIDED, "Odds"]);
        client.has(first(1, under(TOPICS)).called("the open ones are counted"), ["2"]);
        in_order(client, &[TOPICS, "Dropped", "Ask Sam first.", DECIDED, NOTHING_YET, "Odds", "ends"]);
        client.has(under(DECIDED), [ADD_DECISION, NOTHING_YET]);
        client.shows("Words before any section.");
        client.has(said("You owe Pat"), ["Send the notes 1 day Sent"]);
        client.has(script(BOXES).called("nothing is ticked before its day"), json!([]));
        client.offers("button", ADD);
    });
    step(
        client,
        "a carried topic says since when, a struck one is struck and last, and no mark of the file is shown",
        |client| {
            let told = [
                "The talk in The route Carried over from 2 December",
                "How long Carried over from 30 December 2025",
                "The rota and who draws it",
                "and who draws it",
                "Dropped",
                "Never mind Carried over from 25 November",
            ];
            client.has(said(TOPICS), told);
            let struck = "[...document.querySelectorAll('main li del')].map((at) => at.textContent.trim())";
            client.has(struck, json!(["Dropped", "Never mind"]));
            let marks = ["#", "abc12", "↩", "~~", "Tick", "APPEND", "Decided last time", "Mentioned in"];
            client.waits_for(page_text(), &format!("with its topics and none of {marks:?}"), |text| {
                text.contains("Never mind") && !marks.iter().any(|mark| text.contains(mark))
            });
        },
    );
    step(client, "the six held before it, and the rest when asked for", |client| {
        let six = [
            "2 December 1 decision, 2 topics",
            "25 November 1 topic",
            "18 November 1 decision",
            "11 November No topics or decisions here",
            "4 November 1 topic",
            "28 October 1 topic",
        ];
        client.has(said(EARLIER), six);
        client.click("Show 2 more");
        client.shows("30 December 2025");
        client.has(said(EARLIER), [&six[..], &["21 October 1 topic", "30 December 2025 1 topic"]].concat());
    });
    step(client, "a page a topic names, and back", |client| {
        client.follow("The route");
        is_at(client, ROUTE);
        client.back();
        is_at(client, &ahead);
        client.shows(EARLIER);
    });
    step(client, "one of them has those before it, and the first of all has none", |client| {
        client.follow("25 November");
        is_at(client, &path_of_meeting(ONE, "2026-11-25"));
        client.shows("Held");
        client.has(first(1, said(EARLIER)).called("those before it"), ["18 November 1 decision"]);
        client.follow("30 December 2025");
        is_at(client, &path_of_meeting(ONE, "2025-12-30"));
        client.gone(EARLIER);
        client.shows("Held");
    });
    step(client, "when they meet again, and all their meetings", |client| {
        client.has(band("You meet again", DECIDED), "You meet again 16 December");
        client.follow("16 December");
        is_at(client, &ahead);
        client.shows("To come");
        client.follow("All meetings");
        is_at(client, SERIES);
        client.shows("Next meeting");
    });
    step(client, "nothing a review or evidence holds was sent", |client| {
        let traffic: Vec<_> = client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")).collect();
        assert!(traffic.iter().any(|heard| heard.body.contains("The rota")), "what is sent is read");
        for heard in traffic {
            for word in PRIVATE {
                assert!(!heard.body.contains(word), "{word:?} is told by {}: {}", heard.url, heard.body);
            }
        }
    });
    step(client, "one set aside with no topic has what is between you first", |client| {
        at(client, &web, &aside, "Set aside");
        client.has(headings(), [BETWEEN, DECIDED, EARLIER]);
        client.has(bar(), [BETWEEN, DECIDED]);
    });
    step(client, "a next meeting with no page takes a topic, or says beside the box why not", |client| {
        at(client, &web, HARBOUR, "You meet on 13 December");
        client.has(band("You meet", SINCE), "You meet on 13 December Add");
        adds(client, "~~x~~");
        beside_the_box(client, "a topic cannot start with the carry arrow or be struck through");
        assert!(!is_there(&s, &meets));
        adds(client, "The rota");
        done(client, "Topic added for 13 December");
        client.shows("Next meeting, in 4 days");
        client.has(band("Next meeting", SINCE), "Next meeting, in 4 days 13 December Time off The rota");
        assert!(is_there(&s, &meets) && is_saved(&s, &meets));
        let news = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed')?.innerText.trim()";
        client.until(&format!("({news}) === 'What changed'"));
    });
    step(client, "undone, the page is gone", |client| {
        undone(client);
        client.shows("You meet on 13 December");
        assert!(!is_there(&s, &meets) && !is_saved(&s, &meets));
    });
    step(client, "a person's page names which meeting it is and takes a topic for it", |client| {
        at(client, &web, PAT, "You meet on 13 December");
        client.has(band("You meet", BETWEEN), "You meet on 13 December Harbour weekly Add");
        adds(client, "The ferry");
        done(client, "Topic added for 13 December");
        client.shows("Next meeting, in 4 days");
        let told = "Next meeting, in 4 days 13 December Harbour weekly Time off The ferry Add";
        client.has(band("Next meeting", BETWEEN), told);
    });
}

#[test]
fn ac148b_ac148c_ac148d_ac148e_ac148f_on_its_day_topics_are_ticked_and_added_and_decisions_made_until_it_is_held() {
    let (path, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, LAST));
    let (spaced, unticked) = ("  * [X]  The   bell ", "  * [ ]  The   bell ");
    let body = with(&["The rota", "The bell", "~~Dropped~~"], &["Go by sea"])
        .replace("## Notes\n", "## Notes\n\nPat is *tired*.\n\n- One\n- Two\n")
        .replace("- [ ] The bell", spaced);
    let s = saved_with(&[
        (ROUTE, project("The route", &[])),
        (&path, meeting(TODAY, "planned", &body)),
        (&last, meeting(LAST, "done", &with(&[], &["Ostrand waits for [[route]],\n  and so do we", "Sam steers"]))),
    ]);
    s.write("pinax.toml", TAGS);
    s.keeps_task("Send the notes", &["they-wait", "pat-doe"], "2026-12-08");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day", |client| opens(client, &web, SHAPES[0]));
    step(client, "what was decided last time leads, and its notes come before what is decided", |client| {
        at(client, &web, &path, "Decided last time");
        client.has(first(4, under(TITLE)), [CLOSE, "Today", "9 December", "Every week"]);
        let told = "Decided last time, 2 December Ostrand waits for The route, and so do we";
        client.has(band("Decided last time", TOPICS), told);
        client.has(headings(), [TOPICS, SINCE, BETWEEN, NOTES, DECIDED, EARLIER]);
        the_notes_hold(client, "Pat is *tired*.\n\n- One\n- Two");
        client.has(script(BOXES).called("one struck is no box"), json!([["The rota", false], ["The bell", true]]));
        client.follow("Ostrand waits for The route, and so do we");
        is_at(client, &last);
        client.shows("Held");
        client.back();
        is_at(client, &path);
        client.shows("Decided last time");
    });
    step(client, "a topic is ticked by its box, and the tick is undone", |client| {
        client.choose("checkbox", "The rota");
        done(client, "Talked about: The rota");
        is_ticked(client, "The rota", true);
        client.has(first(1, under(TOPICS)).called("none is still open"), ["0"]);
        undone(client);
        is_ticked(client, "The rota", false);
        client.has(first(1, under(TOPICS)).called("one is still open"), ["1"]);
        marks_nothing(client);
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &body));
        client.choose("checkbox", "The bell");
        done(client, "Still to talk about: The bell");
        is_ticked(client, "The bell", false);
        let saved = committed(&s, &format!("HEAD:{path}"));
        assert_eq!(saved, meeting(TODAY, "planned", &body.replace(spaced, unticked)), "its line, as it is written");
        undone(client);
        is_ticked(client, "The bell", true);
        assert_eq!(s.read(&path), meeting(TODAY, "planned", &body));
    });
    step(client, "a topic is added by Enter, the box is ready for the next one, and it is undone", |client| {
        let waits = "[...document.querySelectorAll('main form button')].find((at) => at.checkVisibility() && at.textContent.trim() === 'Add')?.matches(':disabled, [aria-disabled=true]')";
        client.has(script(waits).called("nothing is written yet"), true);
        let was = client.waits_for(said(TOPICS), "the three topics there are", |rows| rows.len() == 3);
        client.fill(ADD_TOPIC, TYPED);
        client.press_on(&field(ADD_TOPIC), "Enter");
        done(client, "Topic added for 9 December");
        client.lists(TOPICS, &[&["The rota"], &["The   bell"], &["Who asks the", "port", "?"], &["Dropped"]]);
        client.until(&format!("{TOPIC_BOX}.value === '' && document.activeElement === {TOPIC_BOX}"));
        marks_nothing(client);
        undone(client);
        client.lists(TOPICS, &[&["The rota"], &["The   bell"], &["Dropped"]]);
        client.has(said(TOPICS), was);
    });
    step(client, "a decision is asked for with its reason, and what stops it is said in the dialog", |client| {
        deciding(client);
        let says = [ADD_DECISION, TITLE, WHAT, WHY, "In half a year this is the part you will look for.", "Cancel"];
        client.waits_for(text_of(&format!("{DIALOG}.innerText")), &format!("with all of {says:?}"), |text| {
            says.iter().all(|words| text.contains(words))
        });
        let waits = format!(
            "[...{DIALOG}.querySelectorAll('button')].find((at) => at.textContent.trim() === 'Add').matches(':disabled, [aria-disabled=true]')"
        );
        client.fill(WHAT, "   ");
        client.has_value(&field(WHAT), "   ");
        client.has(script(&waits).called("a decision says what"), true);
        let (before, count) = (state(&s), commits(&s));
        let marker = format!("{DIALOG}.innerText.includes('cannot contain an HTML comment marker')");
        client.fill(WHAT, "Go <!-- by land");
        client.press_on(&field(WHAT), "Enter");
        client.until(&marker);
        assert_eq!(state(&s), before);
        client.fill(WHAT, " Operations   signs off ");
        client.fill(WHY, "It is <!-- quick");
        press_in(client, "[role=dialog]", ADD);
        client.until(&format!("!{DIALOG}.innerText.includes('Saving') && {marker}"));
        assert_eq!(state(&s), before, "nor in the reason");
        let kept = format!("[...{DIALOG}.querySelectorAll('input, textarea')].map((at) => at.value)");
        client.has(
            script(&kept).called("the dialog keeps its words"),
            json!([" Operations   signs off ", "It is <!-- quick"]),
        );
        client.fill(WHY, "It was missed twice,\n\nand Pat  asked.\n");
        press_in(client, "[role=dialog]", ADD);
        done(client, "Decision added");
        no_dialog(client);
        client.lists(DECIDED, &[&["Go by sea"], &["Operations signs off", "It was missed twice, and Pat asked."]]);
        assert_eq!(commits(&s), count + 1);
    });
    step(client, "a decision with no reason is made by Enter and undone", |client| {
        let was = committed(&s, &format!("HEAD:{path}"));
        let line = "- Operations signs off — It was missed twice, and Pat asked.\n";
        deciding(client);
        client.fill(WHAT, "Pat leads");
        client.press_on(&field(WHAT), "Enter");
        done(client, "Decision added");
        no_dialog(client);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), was.replace(line, &format!("{line}- Pat leads\n")));
        undone(client);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), was);
    });
    step(client, "a promise is settled there and comes back, and a new one appears by itself", |client| {
        let before = beside_the_tasks(&s);
        client.choose("button", "Sent: Send the notes");
        done(client, "Sent: Send the notes");
        client.waits_for(headings(), &format!("without {BETWEEN:?}"), |headings| {
            headings.contains(&TOPICS.to_owned()) && !headings.contains(&BETWEEN.to_owned())
        });
        client.choose("button", UNDO);
        answers(client, "Undone");
        client.has(said("You owe Pat"), ["Send the notes 1 day Sent"]);
        assert_eq!(beside_the_tasks(&s), before);
        s.keeps_task("Bring the rope", &["they-wait", "pat-doe"], "2026-12-08");
        client.shows("Bring the rope");
    });
    step(client, "a topic no longer there, or in no commit, is not ticked, and it says so", |client| {
        client.hold_answers("/api/*");
        client.choose("checkbox", "The rota");
        s.write(&path, &s.read(&path).replace("The rota", "The new rota"));
        let before = state(&s);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('no longer a topic')"));
        stopped(client, &["“The rota” is no longer a topic of this meeting"]);
        assert_eq!(state(&s), before);
        client.shows("The new rota");
        client.choose("checkbox", "The new rota");
        client.until(&format!("{SAID}.includes('never saved')"));
        stopped(client, &["“The new rota” was never saved", &format!("pinax commit {path}")]);
        assert_eq!(state(&s), before);
        is_ticked(client, "The new rota", false);
        s.pinax(&["commit", &path]).ok();
        client.choose("checkbox", "The new rota");
        done(client, "Talked about: The new rota");
    });
    step(client, "what another did in the meantime is written by nobody", |client| {
        client.does(COUNTS_ANSWERS);
        client.hold_answers("/api/*");
        client.choose("checkbox", "The bell");
        s.write(&path, &s.read(&path).replace(spaced, unticked));
        s.pinax(&["commit", &path]).ok();
        let before = state(&s);
        client.let_answers_come();
        client.until("globalThis.answered === 1");
        is_ticked(client, "The bell", false);
        assert_eq!(state(&s), before, "what the page says already is written by nobody");
    });
    step(client, "what is refused is said beside the box and the words stay, until it is saved", |client| {
        let before = state(&s);
        for (topic, why) in [
            ("The  bell", "'The bell' is already a topic of this meeting."),
            ("The ferry <!-- x", "a topic cannot contain an HTML comment marker."),
            ("~~The ferry~~", "a topic cannot start with the carry arrow or be struck through."),
        ] {
            adds(client, topic);
            beside_the_box(client, why);
            client.waits_for(page_text(), &format!("with why, and nothing to put right: {topic}"), |text| {
                text.contains(why) && !text.contains("Put that right")
            });
            client.has(&format!("{TOPIC_BOX}.value"), topic);
            assert_eq!(state(&s), before, "{topic}");
        }
        s.stage(&path, &(s.read(&path) + "\nAbout to be saved.\n"));
        let before = state(&s);
        adds(client, "The ferry");
        beside_the_box(client, "a session is about to save this page");
        assert_eq!(state(&s), before);
        s.pinax(&["commit", &path]).ok();
        client.choose("button", ADD);
        done(client, "Topic added for 9 December");
        client.until(&format!("!{TOPIC_BOX}.closest('form').innerText.includes('about to save')"));
    });
    step(client, "once held, what was decided comes first and nothing is ticked or added but a decision", |client| {
        write(
            &s,
            TODAY,
            "done",
            &(body.replace("- [ ] The rota", "- [x] The rota").replace(spaced, unticked) + "\n## Odds\n\nAnd ends.\n"),
        );
        client.shows("You meet again");
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        client.shows("You meet again");
        client.has(headings(), [DECIDED, TALKED, NOTES, BETWEEN, "Odds", EARLIER]);
        client.has(bar(), [DECIDED, TALKED, NOTES, BETWEEN, "Odds"]);
        client.has(first(1, under(TALKED)).called("all but the one struck"), ["2"]);
        client.has(said(TALKED), ["The rota", "The   bell", "Dropped"]);
        let talked = "[...document.querySelectorAll('main li [role=img]')].filter((at) => at.checkVisibility()).map((at) => at.getAttribute('aria-label'))";
        client.has(&format!("({talked}).filter((name) => name === 'Talked about').length"), 1);
        client.has(script(BOXES).called("what was talked about is no longer ticked"), json!([]));
        client.offers("button", ADD_DECISION);
        client.waits_for(leaves(), "with a decision to add and no topic, as the meeting is held", |leaves| {
            leaves.contains(&ADD_DECISION.to_owned()) && !leaves.contains(&ADD.to_owned())
        });
        client.has(band("You meet again", DECIDED).called("a date with no page"), "You meet again 16 December");
        let links = "[...document.querySelectorAll('main a')].filter((at) => at.checkVisibility()).map((at) => at.innerText.trim())";
        client.waits_for(texts(links), "with the meeting before it and none of 16 December to open", |links| {
            links.contains(&"2 December".to_owned()) && !links.contains(&"16 December".to_owned())
        });
    });
    step(client, "the next one, late, is led to by its page, which has nothing to talk about", |client| {
        let late = write(&s, "2026-12-08", "planned", EMPTY);
        client.shows("1 day late");
        client.has(band("You meet again", DECIDED), "You meet again 1 day late 8 December");
        client.follow("8 December");
        is_at(client, &late);
        client.offers("heading", TOPICS);
        client.has(under(TOPICS).called("the box alone, and no count of nothing"), [ADD]);
    });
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
    let ready = with(&["The rota", "The ferry", "The bell", "The mooring"], &["Pat leads"])
        .replace("- [ ] The bell", "- [x] The bell")
        + &long;
    let removed = ready.replace("- [ ] The mooring\n", "");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "what another ticks, adds and removes is marked where it stands", |client| {
        write(&s, TODAY, "planned", &ready);
        client.shows("Pat leads");
        is_ticked(client, "The bell", true);
        client.has(blocks("Changed").called("ticked by another"), ["The bell"]);
        client.has(blocks("Just added"), ["The ferry", "Pat leads"]);
        write(&s, TODAY, "planned", &removed);
        shows_a_block(client, "Removed");
    });
    step(client, "opened again, nothing is marked", |client| {
        client.follow("Pinax");
        client.shows(THE_DAY);
        client.back();
        client.shows("Pat leads");
        client.waits_for(leaves(), "with what was added and no mark of it", |leaves| {
            leaves.contains(&"Pat leads".to_owned()) && !leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str()))
        });
    });
    step(client, "back finds it as far down and as unfolded as it was left", |client| {
        client.click("Show 3 more");
        client.shows("10 October");
        client.does("scrollTo(0, 200)");
        client.has(script("scrollY").called("the page is long enough to be left below its top"), 200);
        client.follow("2 December");
        is_at(client, &last);
        client.shows("Held");
        client.back();
        client.shows("10 October");
        client.until("scrollY === 200");
    });
    step(client, "held by another, its parts move and only what is new is marked", |client| {
        write(&s, TODAY, "done", &removed.replace("- [ ] The ferry\n", "- [ ] The ferry\n- [ ] The mast\n"));
        client.shows("You meet again");
        client.has(first(2, headings()), [DECIDED, TALKED]);
        client.has(blocks("Just added").called("what only moved is not new"), ["The mast"]);
        client.waits_for(leaves(), "with what is new, and what only moved not gone", |leaves| {
            leaves.contains(&"Just added".to_owned()) && !leaves.contains(&"Removed".to_owned())
        });
    });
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
        (SERIES, &weekly()),
        (&last, &meeting(LAST, "done", &with(&["Tides"], &["Go by sea"]))),
        (&path, &meeting(TODAY, "planned", &with(&["The rota"], &[]))),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the earlier meetings stand beside it", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, EARLIER);
        client.shows("The rota");
        client.has(BESIDE, "beside");
    });
    step(client, "and below it beside a session", |client| {
        client.choose("button", "Start a session");
        client.shows("ready");
        client.has(BESIDE, "below");
        client.offers("checkbox", "The rota");
        client.fill(ADD_TOPIC, "The bell");
    });
    step(client, "a lock takes every word of it away", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your brain is locked");
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval("document.body.textContent").to_string();
        for word in ["Pat", "The rota", "Go by sea", "2 December", "Every week"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
    });
    step(client, "unlocked, it is there again", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("The rota");
    });
}

#[test]
fn ac148g_by_keyboard_alone_a_topic_is_added_and_ticked_and_a_decision_made() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &with(&["The rota"], &[])))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the meeting, on its day", |client| {
        client.open(web.address());
        client.shows(THE_DAY);
        at(client, &web, &path, "The rota");
    });
    step(client, "a topic is ticked by Space, and the focus stays on it", |client| {
        tab_to(client, "document.activeElement.matches('main input[type=checkbox]')");
        client.press_on(&named("checkbox", "The rota"), "Space");
        done(client, "Talked about: The rota");
        client.until("document.activeElement.matches('main input[type=checkbox]') && document.activeElement.checked");
    });
    step(client, "topics are added by Enter, in the box and on its button", |client| {
        tab_to(client, &format!("document.activeElement === {TOPIC_BOX}"));
        client.type_on(&field(ADD_TOPIC), "The bell");
        client.press_on(&field(ADD_TOPIC), "Enter");
        done(client, "Topic added for 9 December");
        client.until(&format!("document.activeElement === {TOPIC_BOX} && {TOPIC_BOX}.value === ''"));
        client.type_on(&field(ADD_TOPIC), "The ferry");
        client.press_on(&field(ADD_TOPIC), "Tab");
        client.press_on(&named("button", ADD), "Enter");
        client.lists(TOPICS, &[&["The rota"], &["The bell"], &["The ferry"]]);
        client.until(&format!("document.activeElement === {TOPIC_BOX}"));
    });
    step(client, "a decision is made by Ctrl and Enter, and the focus is back on its button", |client| {
        tab_to(client, &format!("{FOCUSED} === {ADD_DECISION:?}"));
        client.press_on(&named("button", ADD_DECISION), "Enter");
        client.until("document.activeElement.matches('[role=dialog] input')");
        client.type_on(&field(WHAT), "Pat leads");
        client.press_on(&field(WHAT), "Tab");
        client.type_on(&field(WHY), "She asked");
        client.press_on(&field(WHY), "Control+Enter");
        done(client, "Decision added");
        no_dialog(client);
        client.until(&format!("{FOCUSED} === {ADD_DECISION:?}"));
    });
    step(client, "and undone", |client| {
        let is_undo = format!("{FOCUSED} === {UNDO:?}");
        tab_to(client, &is_undo);
        client.press_on(&focus_where(&is_undo), "Enter");
        done(client, "Undone");
        let text = s.read(&path);
        assert!(
            text.contains("- [x] The rota\n- [ ] The bell\n- [ ] The ferry\n") && !text.contains("Pat leads"),
            "{text}"
        );
    });
}

#[test]
fn ac148g_it_reads_in_light_wide_and_in_dark_narrow_before_during_and_after() {
    let zeros = "0".repeat(300);
    let long = [format!("1{zeros}"), "Unbroken".repeat(20)];
    let [first, second] = long.each_ref().map(String::as_str);
    let topics = with(
        &[first, second, "~~Dropped~~", "↩ 2026-12-02#abc123 — The rota"],
        &[first, &format!("Pat leads — {second}")],
    );
    let of = |date: &str, status: &str, body: &str| (path_of_meeting(ONE, date), meeting(date, status, body));
    let (ahead, today, last) =
        (of(AHEAD, "planned", &topics), of(TODAY, "planned", &topics), of(LAST, "done", &topics));
    let bare = of("2026-10-01", "done", EMPTY);
    let earlier: Vec<_> = (10..18).map(|n| of(&format!("2026-11-{n}"), "done", &topics)).collect();
    let fortnight =
        (HARBOUR.to_owned(), series_page(second, &["pat-doe", "sam-roe"], "").replace("cadence: 1w", "cadence: 2w"));
    let every: Vec<(&str, String)> = [&ahead, &today, &last, &bare, &fortnight]
        .into_iter()
        .chain(&earlier)
        .map(|(path, text)| (path.as_str(), text.clone()))
        .collect();
    let s = saved_with(&every);
    s.write("pinax.toml", TAGS);
    s.tasks(&json!([
        owed(1, first, &["they-wait", "pat-doe"], "2026-11-01"),
        owed(2, second, &["i-wait", "pat-doe"], "2026-12-08")
    ]));
    let client = &mut s.client();
    for shape in SHAPES {
        let web = s.serve(&[]);
        step(client, "before its day", |client| {
            opens(client, &web, shape);
            at(client, &web, &ahead.0, TOPICS);
            reads_well(client, "before its day", shape);
        });
        step(client, "held", |client| {
            at(client, &web, &last.0, "You meet again");
            reads_well(client, "held", shape);
        });
        step(client, "the series, its next meeting with no page", |client| {
            at(client, &web, HARBOUR, "You meet on 15 December");
            reads_well(client, "the series", shape);
        });
        step(client, "on its day, a topic refused", |client| {
            at(client, &web, &today.0, "Decided last time");
            adds(client, "The rota");
            beside_the_box(client, "is already a topic of this meeting");
            reads_well(client, "the day of the meeting, a topic refused", shape);
            client.waits_for(long_lines(), &format!("some, none past 80 characters, in {}", shape.0), |lines| {
                !lines.is_empty() && lines.iter().all(|(_, characters)| *characters <= 80)
            });
        });
        step(client, "the decision's dialog", |client| {
            at(client, &web, &bare.0, NOTHING_YET);
            deciding(client);
            reads_well(client, "the decision's dialog", shape);
            client.press_on(&the_dialog(), "Escape");
            no_dialog(client);
        });
    }
}

const DONE_BETWEEN: &str = "Done between you";

const NOTHING_NEW: &str = "Nothing new on the work of this meeting.";

const MORE_WITH: &str = "Show 2 more with Pat and Sam";

const THE_LEADS: &str = "resources/n-abc124.md";

fn seven_pages_of_the_leads(s: &Sandbox) {
    let page = |n: usize, next: &str| work(&format!("Work {n}"), "project", "active", next, "\nFor [[n-abc124]].\n");
    a_group_and_its_promises(s);
    for n in 1..=7 {
        s.write(&format!("projects/w{n}.md"), &page(n, "wait"));
    }
    s.commit_on("2026-11-26", "store: the work");
    for n in 1..=7 {
        s.write(&format!("projects/w{n}.md"), &page(n, "go"));
    }
    s.write("projects/w7.md", &page(7, "go").replace("status: active", "status: blocked"));
    s.commit_on("2026-12-05", "projects: what moved");
}

#[test]
fn ac220g_ac220h_ac220k_what_moved_is_read_followed_and_unfolded_and_the_other_promises_are_shown_in_place() {
    let s = met(NOW);
    seven_pages_of_the_leads(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the regular meeting has it first, those blocked before the others", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, THE_LEADS, SINCE);
        client.has(first(2, headings()), [SINCE, BETWEEN]);
        client.has(first(1, under(SINCE)).called("the day they last met"), ["2 December"]);
        let six = [
            "Work 7 Blocked Was active Next: go",
            "Work 1 Active Next: go",
            "Work 2 Active Next: go",
            "Work 3 Active Next: go",
            "Work 4 Active Next: go",
            "Work 5 Active Next: go",
        ];
        client.has(said(SINCE), six);
        client.has(said(DONE_BETWEEN), ["You: Drew the plan 8 December", "Sam: Signed for the port 7 December"]);
        in_order(client, &["Work 5", "Show 1 more", DONE_BETWEEN, BETWEEN, "Held"]);
    });
    step(client, "the rest are shown when asked for", |client| {
        client.click("Show 1 more");
        client.has(said(SINCE).map(|rows| rows.len()), 7_usize);
    });
    step(client, "the promises of the meeting, and those of others in place when asked for", |client| {
        client.has(first(1, under(BETWEEN)), ["From this meeting and its work"]);
        client.has(
            said("They owe you"),
            ["Sam: Under a meeting of the leads 8 days Got it", "Sam: Named ahead 8 days Got it"],
        );
        client.choose("button", MORE_WITH);
        client.waits_for(said("They owe you"), "with the other in its place", |rows| {
            rows.len() == 3 && rows[2].starts_with("Sam: Between Sam and me")
        });
        client.waits_for(said("You owe them"), "with the other in its place", |rows| {
            rows.len() == 6 && rows[5].starts_with("Pat: The spare anchor")
        });
        client.gone(MORE_WITH);
    });
    step(client, "a page of it changed by another is marked where it stands", |client| {
        s.says_next("projects/w2.md", "go", "ask the port");
        client.shows("Next: ask the port");
        client.waits_for(blocks("Changed"), "the page that changed", |blocks| {
            blocks.len() == 1 && blocks[0].starts_with("Work 2")
        });
    });
    step(client, "its title opens the page", |client| {
        client.follow("Work 7");
        is_at(client, "projects/w7.md");
    });
}

#[test]
fn ac220g_ac220k_a_meeting_to_come_has_it_after_its_topics_and_one_with_nothing_new_says_so() {
    let s = met(NOW);
    let ahead = path_of_meeting(ONE, AHEAD);
    s.write(&ahead, &of_series(ONE, AHEAD, "planned", &with(&["The rota"], &[])));
    s.tasks(&json!([promised("aaaaaaaa", "Send the plan", &["they-wait", "pat-doe"], "")]));
    s.write(THE_LEADS, &series_page("The leads", &["pat-doe", "sam-roe"], "").replace("cadence: 1w\n", ""));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "with nothing new", |client| {
        opens(client, &web, SHAPES[1]);
        at(client, &web, &ahead, SINCE);
        client.has(first(4, headings()), [TOPICS, SINCE, BETWEEN, DECIDED]);
        client.has(under(SINCE), ["2 December", NOTHING_NEW]);
        client.has(bar(), [TOPICS, SINCE, BETWEEN, DECIDED]);
    });
    step(client, "a page made for it comes by itself, and is marked", |client| {
        s.write("projects/new.md", &of_the_meeting("A new one", "begin"));
        client.shows("Next: begin");
        client.gone(NOTHING_NEW);
        shows_a_block(client, "Just added");
    });
    step(client, "with the keyboard its title is reached and opens the page", |client| {
        let is_the_page = format!("{FOCUSED} === 'A new one'");
        tab_to(client, &is_the_page);
        client.press_on(&focus_where(&is_the_page), "Enter");
        is_at(client, "projects/new.md");
    });
    step(client, "a regular meeting with no next date says when it was last held", |client| {
        at(client, &web, THE_LEADS, "No next date");
        client.has(band("Last met", SINCE), "Last met 2 December, 7 days ago No next date");
    });
}

#[test]
fn ac220k_both_screens_read_well_in_light_wide_and_in_dark_narrow_and_are_gone_through_with_the_keyboard() {
    let s = met(NOW);
    seven_pages_of_the_leads(&s);
    let long = ["Unbroken".repeat(20), format!("1{}", "0".repeat(300))];
    let body = format!("\nFor [[n-abc124]].\n\n## Decisions\n\n### {} — 2026-12-05\n", long[0]);
    s.write("projects/long.md", &work(&long[0], "project", "blocked", &long[1], &body));
    s.write(THE_LEADS, &series_page("The leads", &["pat-doe", "sam-roe"], "").replace("cadence: 1w\n", ""));
    let ahead = path_of_meeting(LEADS, AHEAD);
    let client = &mut s.client();
    for shape in SHAPES {
        let web = s.serve(&[]);
        step(client, "the meeting to come", |client| {
            opens(client, &web, shape);
            at(client, &web, &ahead, SINCE);
            client.shows(MORE_WITH);
            reads_well(client, "the meeting to come", shape);
        });
        step(client, "unfolded with the keyboard", |client| {
            for button in ["Show 2 more", MORE_WITH] {
                let is_it = format!("{FOCUSED} === {button:?}");
                tab_to(client, &is_it);
                client.press_on(&focus_where(&is_it), "Enter");
                let is_left = format!(
                    "[...document.querySelectorAll('main button')].some((at) => at.textContent === {button:?})"
                );
                client.has(&is_left, false);
            }
            client.shows("Between Sam and me");
            client.does("scrollTo(0, 0)");
            reads_well(client, "the meeting to come, unfolded", shape);
        });
        step(client, "the regular meeting, its next one planned", |client| {
            at(client, &web, THE_LEADS, SINCE);
            reads_well(client, "the regular meeting", shape);
        });
        step(client, "the regular meeting with no next date", |client| {
            std::fs::rename(s.store().join(&ahead), s.root().join("aside.md")).expect("the meeting put aside");
            client.shows("No next date");
            reads_well(client, "the regular meeting with no next date", shape);
            std::fs::rename(s.root().join("aside.md"), s.store().join(&ahead)).expect("the meeting put back");
        });
    }
}

const AT_ITS_HEADING_S_RIGHT: &str = "(() => {
    const shown = (of) => [...document.querySelectorAll(of)].filter((at) => at.checkVisibility());
    const button = shown('main button').filter((at) => at.textContent.trim() === 'Prepare with an agent');
    const heading = shown('main h2').find((at) => at.textContent.trim() === 'Since you last met');
    const [at, beside] = [button[0], heading].map((one) => one?.getBoundingClientRect());
    return button.length === 1 && at.left >= beside.right && at.top < beside.bottom && at.bottom > beside.top;
})()";

fn prepared_in_a_session() -> Sandbox {
    let s = met(NOW).with_hc();
    s.write(&path_of_meeting(ONE, AHEAD), &of_series(ONE, AHEAD, "planned", &with(&["The rota"], &[])));
    s
}

#[test]
fn ac221a_the_button_is_beside_what_moved_and_nowhere_before_a_first_meeting() {
    let s = prepared_in_a_session();
    s.write("resources/n-abc126.md", &series_page("The new crew", &["pat-doe"], ""));
    let first = of_series("n-abc126", AHEAD, "planned", &with(&["The tents"], &[]));
    s.write(&path_of_meeting("n-abc126", AHEAD), &first);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "on the regular meeting's page, also with nothing new", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, SERIES, NOTHING_NEW);
        client.until(AT_ITS_HEADING_S_RIGHT);
    });
    step(client, "on that of a meeting to come, with nothing new and with news", |client| {
        at(client, &web, &path_of_meeting(ONE, AHEAD), NOTHING_NEW);
        client.until(AT_ITS_HEADING_S_RIGHT);
        s.write("projects/new.md", &of_the_meeting("A new one", "begin"));
        at(client, &web, &path_of_meeting(ONE, AHEAD), "Next: begin");
        client.until(AT_ITS_HEADING_S_RIGHT);
    });
    step(client, "not on one held, nor where no meeting was held yet", |client| {
        at(client, &web, &path_of_meeting(ONE, LAST), "You meet again");
        never_says(client, START, &[SINCE, PREPARE]);
        at(client, &web, "resources/n-abc126.md", "The new crew");
        never_says(client, START, &[SINCE, PREPARE]);
        at(client, &web, &path_of_meeting("n-abc126", AHEAD), "The tents");
        never_says(client, START, &[SINCE, PREPARE]);
    });
}

const MAY_BE_PRESSED: &str = "[...document.querySelectorAll('main button')]
    .some((at) => at.textContent.includes('Prepare with an agent') && at.getAttribute('aria-disabled') !== 'true')";

const PRESSED_TWICE: &str = "(() => {
    const button = [...document.querySelectorAll('main button')].find((at) => at.textContent.includes('Prepare with an agent'));
    button.click();
    button.click();
})()";

#[test]
fn ac221b_ac221d_it_starts_a_session_of_the_page_and_sends_it_one_message_once_it_takes_a_line() {
    let s = prepared_in_a_session().with_hc_that_refuses_at_times();
    s.runs_the_slow_agent();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let message = prepares(ONE);

    step(client, "pressed twice it starts one session beside the page, and sends nothing yet", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, SERIES, SINCE);
        client.offers("button", PREPARE);
        client.does(PRESSED_TWICE);
        works_on(client, "Working on 1:1 with Pat", Some("/resources/n-abc123.md"));
        s.hc_is_asked("terminal.wait");
        client.does(PRESSED_TWICE);
        assert!(!s.hc_was_asked().iter().any(|asked| asked.contains("terminal.send")), "it takes no line yet");
    });
    step(client, "once it takes a line it is sent the message, once", |client| {
        s.lets_the_slow_agent("take");
        client.shows("did Prepare me for this meeting");
        heard(&s, &[&message]);
        let held = s.terminals();
        assert_eq!((held.len(), &held[0]["labels"]["pinax.page"]), (1, &json!(SERIES)));
        for asked in s.hc_was_asked() {
            assert!(!asked.contains("Pat"), "hc is told a person's name: {asked}");
        }
    });
    let sent = || s.hc_was_asked().iter().filter(|asked| asked.contains("terminal.send")).count();
    step(client, "pressed twice while a line is half typed, the same session is sent it once, after it", |client| {
        client.focuses(&the_session());
        client.type_on(&the_session(), "half");
        client.shows("half");
        client.until(MAY_BE_PRESSED);
        client.does(PRESSED_TWICE);
        assert!((0..20000).any(|_| sent() == 2), "expected hc to be asked to send it: {:?}", s.hc_was_asked());
        client.focuses(&the_session());
        client.press_on(&the_session(), "Enter");
        heard(&s, &[&message, "half", &message]);
    });
    step(client, "hidden, it is shown and sent it again", |client| {
        client.until(MAY_BE_PRESSED);
        hide(client);
        client.shows(SHOW);
        client.choose("button", PREPARE);
        client.shows("did Prepare me for this meeting");
        heard(&s, &[&message, "half", &message, &message]);
        client.until(MAY_BE_PRESSED);
        client.stands_still();
        assert_eq!((sent(), s.terminals().len()), (3, 1), "{:?}", s.hc_was_asked());
    });
}

#[test]
fn ac221b_ac221c_beside_another_page_s_session_it_starts_its_own_and_of_its_own_it_tells_the_one_started_last() {
    let s = prepared_in_a_session();
    let ahead = path_of_meeting(ONE, AHEAD);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let message = prepares(ONE);
    let screen = |at: &Value| s.hc(&[], &["read", at.as_str().expect("an address")]).ok().stdout;

    step(client, "a session of another page stays open beside this one", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, &ahead, SINCE);
        s.write_local(&format!("[stores.\"{}\".web]\nagent = \"cat\"\n", s.store().display()));
        client.choose("button", START);
        is_said_to(client, "cat", "Running");
        s.runs_the_slow_agent();
        client.follow("All meetings");
        client.shows(START);
        is_said_to(client, "cat", "Running");
    });
    step(client, "it is told nothing, and one of this page is started and told", |client| {
        client.choose("button", PREPARE);
        works_on(client, "Working on 1:1 with Pat", Some("/resources/n-abc123.md"));
        s.lets_the_slow_agent("take");
        client.shows("did Prepare me for this meeting");
        heard(&s, &[&message]);
        let held = s.terminals();
        let on: Vec<_> = held.iter().map(|one| one["labels"]["pinax.page"].clone()).collect();
        assert_eq!(on, [json!(ahead), json!(SERIES)]);
        assert!(!screen(&held[0]["address"]).contains("Prepare me"), "another page's session was told");
    });
    step(client, "of two of this page that do not wait it tells the one started last", |client| {
        client.until(MAY_BE_PRESSED);
        s.tell(s.terminals()[1]["address"].as_str().expect("an address"), "work");
        is_said_to(client, "slow-agent", "Working");
        let last = s.session(Some(SERIES), &["cat"]);
        let its_own = "1:1 with Pat";
        let of_the_next = "1:1 with Pat — 2026-12-16";
        let all: [&[&str]; 3] = [&[its_own, "Running"], &[its_own, "Working"], &[of_the_next, "Running"]];
        listed(client, SESSIONS, &all);
        client.choose("button", PREPARE);
        client.shows("Prepare me for this meeting");
        is_said_to(client, "cat", "Running");
        client.until(MAY_BE_PRESSED);
        assert!(screen(&json!(last)).contains("Prepare me for this meeting"), "the one started last was not told");
        heard(&s, &[&message, "work"]);
    });
}

#[test]
fn ac221c_ac221d_a_session_that_waits_or_ends_is_sent_nothing_and_says_so_in_red() {
    let s = prepared_in_a_session().with_hc_that_refuses_at_times();
    s.runs_the_slow_agent();
    let ahead = path_of_meeting(ONE, AHEAD);
    let asks = "The session was not told: it is waiting for your answer. Answer it first.";
    let waits = s.session(Some(&ahead), &["claude"]);
    s.tell(&waits, "wait");
    s.hc(&[], &["wait", &waits]).ok();
    s.session(Some(&ahead), &["cat"]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "it opens the one the title's button would, and says that it waits", |client| {
        opens(client, &web, SHAPES[0]);
        at(client, &web, &ahead, SHOW);
        client.choose("button", PREPARE);
        client.shows("did wait");
        says_under_the_bar(client, asks);
        heard(&s, &["wait"]);
        assert_eq!(s.terminals().len(), 2, "none is started");
    });
    step(client, "one that ends before it takes a line says that it was not told", |client| {
        at(client, &web, SERIES, START);
        client.choose("button", PREPARE);
        works_on(client, "Working on 1:1 with Pat", Some("/resources/n-abc123.md"));
        s.lets_the_slow_agent("end");
        says_under_the_bar(client, "The session was not told: hc refused (the session has ended).");
        heard(&s, &["wait"]);
    });
    step(client, "one that never says that it takes a line is told nothing, and it says so", |client| {
        let sent = || s.hc_was_asked().iter().filter(|asked| asked.contains("terminal.send")).count();
        let before = sent();
        s.has_hc_tire_of_waiting();
        at(client, &web, SERIES, START);
        client.choose("button", PREPARE);
        says_under_the_bar(
            client,
            "The session was not told: it did not say in time that it is ready. Look at it, then ask again.",
        );
        assert_eq!(sent(), before, "nothing was sent");
        client.choose("button", "End the session");
        ends(client);
        is_said_to(client, "slow-agent", "Ended");
        heard(&s, &["wait"]);
    });
    step(client, "one that cannot start says why at the title, as any other", |client| {
        s.write_local(&format!("[stores.\"{}\".web]\nagent = \"not-there\"\n", s.store().display()));
        at(client, &web, SERIES, START);
        client.choose("button", PREPARE);
        client.shows("No session was started: not-there cannot be run. Put it on PATH");
        client.offers("button", PREPARE);
    });
}

#[test]
fn ac221e_it_is_pressed_with_the_keyboard_and_reads_well_in_both_shapes_beside_a_session_too() {
    let is_it = format!("{FOCUSED} === {PREPARE:?}");
    for shape in SHAPES {
        let s = prepared_in_a_session();
        s.runs_the_slow_agent();
        let web = s.serve(&[]);
        let client = &mut s.client();
        step(client, "the button, reached with Tab", |client| {
            opens(client, &web, shape);
            at(client, &web, SERIES, SINCE);
            client.until(AT_ITS_HEADING_S_RIGHT);
            tab_to(client, &is_it);
            reads_well(client, "the regular meeting, to prepare", shape);
        });
        step(client, "pressed with Enter, while the session starts", |client| {
            client.press_on(&focus_where(&is_it), "Enter");
            client.until("document.querySelector('[aria-label=\"Agent sessions\"]') !== null");
            works_on(client, "Working on 1:1 with Pat", Some("/resources/n-abc123.md"));
            assert_eq!(client.violations_but_in_a_session(), json!([]), "starting, in {shape:?}");
        });
        step(client, "told", |client| {
            s.lets_the_slow_agent("take");
            client.shows("did Prepare me for this meeting");
            assert_eq!(client.violations_but_in_a_session(), json!([]), "told, in {shape:?}");
        });
    }
}
