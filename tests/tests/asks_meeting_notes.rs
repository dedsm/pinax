use std::fs;

use pinax_spec::changing::{FROM_ELSEWHERE, commits, committed, message, state, touched};
use pinax_spec::inbox::{ROUTE, is_there};
use pinax_spec::meeting_open::{
    AHEAD, CHANGED_SINCE, CLOSED, EMPTY, LAST, NOTES, ONE, SERIES, Since, TAGS, TODAY, alone_at, asks_to, back_to,
    coming, differences, joined, makes, meeting, noted, read_alone, saved_with, sends_the_notes, status, takes_back,
    weekly, with, write,
};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::work_changed::{PAT, head};
use pinax_spec::workload::project;
use pinax_spec::{Asking, Sandbox, evidence_page, fm, path_of_meeting, review_page};
use serde_json::{Value, json};

fn notes(was: &str, to: &str) -> Value {
    json!({"notes": {"was": was, "to": to}})
}

fn closes(notes: &str, next: Option<&str>) -> Value {
    json!({"closes": {"was": notes, "to": notes, "next": next}})
}

#[track_caller]
fn is_stopped(app: &mut Asking, s: &Sandbox, path: &str, change: &Value, says: &[&str]) {
    let before = state(s);
    let answer = app.post("/api/meeting", &asks_to(path, change));
    let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{change}: it was made: {answer}"));
    for words in says {
        assert!(said.contains(words), "{change}: expected {words:?} in {said:?}");
    }
    assert_eq!(answer["stopped"]["undo"], Value::Null, "{change}: nothing to undo");
    assert_eq!(state(s), before, "{change}: {said}");
}

fn closing(sheet: &Sheet) -> (String, Vec<String>, String) {
    let closes = &sheet.0["meeting"]["closes"];
    let along = closes["along"].as_array().unwrap_or_else(|| panic!("no closing: {}", sheet.0["meeting"]));
    let next = &closes["next"];
    let (planned, chosen) = (&next["planned"], &next["chosen"]);
    let when = match (planned.is_object(), chosen.is_object()) {
        (true, false) => joined(&[&planned["said"], &json!(";"), &planned["on"]]),
        (false, true) => {
            format!("{} from {}", chosen["on"].as_str().unwrap_or("none"), chosen["from"].as_str().expect("a day"))
        }
        _ => next.as_str().expect("no next meeting").to_owned(),
    };
    (closes["talked"].as_str().expect("how many").to_owned(), along.iter().map(words).collect(), when)
}

#[test]
fn ac149a_from_its_day_until_it_is_held_the_notes_are_a_box_with_what_the_page_holds_as_markdown() {
    let s = read_alone();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let written = "<!-- Kept. -->\nPat is *tired*.\n\n```\n# in code\n```\n\n- One";
    for (date, status, is_a_box) in [
        (TODAY, "planned", true),
        ("2026-12-05", "active", true),
        (AHEAD, "planned", false),
        (LAST, "done", false),
        ("2026-12-03", "archived", false),
    ] {
        let path = write(&s, date, status, &noted(EMPTY, written));
        let meeting = Sheet(app.sheet(&path)).0["meeting"].clone();
        let text = if is_a_box { json!(written) } else { Value::Null };
        assert_eq!(meeting["notes"]["text"], text, "{date} {status}");
        assert_eq!(meeting["closes"].is_object(), is_a_box, "{date} {status}: it is closed from its day on, once");
    }
    let path = write(&s, TODAY, "planned", "\nOnly words.\n");
    let sheet = Sheet(app.sheet(&path));
    assert_eq!((&sheet.0["meeting"]["notes"]["text"], sheet.under(NOTES).len()), (&json!(""), 0));
}

#[test]
fn ac149a_ac149b_notes_are_saved_as_one_commit_of_what_is_under_their_heading_and_undone_byte_for_byte() {
    let ends = "\n## Odds\n\nAnd ends.\n";
    let first = "## Topics\n- [ ] The rota\n\n## Notes\n\nFirst.\n\n\n## Decisions\n- Go by sea\n";
    let long = "Pat is *tired*.\n\n- One\n- Two\n\n```sh\n# in code\n```\n\n### Fine\n\n#tag, and a # b";
    let of = |text: &str| format!("\n{first}{ends}").replace("First.", text);
    let bare = "\n## Topics\n\n## Notes\n\n## Decisions\n".to_owned() + ends;
    let cases = [
        ("2026-12-09", bare.clone(), "", long, noted(&bare, long)),
        ("2026-12-08", of("First."), "First.", long, of(long)),
        ("2026-12-07", noted(&bare, "First."), "First.\n", "  \n", bare.clone()),
        (
            "2026-12-06",
            format!("\nOnly words.\n{ends}"),
            "",
            "First.",
            format!("\nOnly words.\n{ends}\n## Notes\n\nFirst.\n"),
        ),
        ("2026-12-05", format!("{ends}\n## Notes\nFirst."), "First.", "Second.", format!("{ends}\n## Notes\nSecond.")),
        ("2026-12-04", of("<!-- Kept. -->\nFirst."), "<!-- Kept. -->\nFirst.", "Second.", of("Second.")),
    ];
    let pages: Vec<(String, String)> =
        cases.iter().map(|(date, body, ..)| (path_of_meeting(ONE, date), meeting(date, "planned", body))).collect();
    let s = saved_with(&pages.iter().map(|(path, text)| (path.as_str(), text.clone())).collect::<Vec<_>>());
    for (path, text) in &pages {
        s.write(path, &text.replace("And ends.", "An agent is writing."));
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (was, others) = (state(&s), differences(&s));
    for (date, _, held, to, want) in &cases {
        let (path, count) = (path_of_meeting(ONE, date), commits(&s));
        let undo = makes(&mut app, &path, &notes(held, to), "Notes saved");
        let want = meeting(date, "planned", want);
        assert_eq!(committed(&s, &format!("HEAD:{path}")), want, "{date}: the notes and nothing else");
        assert_eq!(s.read(&path), want.replace("And ends.", "An agent is writing."), "{date}");
        assert_eq!(
            (touched(&s), message(&s), commits(&s)),
            (vec![path.clone()], "resources: 1 file".into(), count + 1)
        );
        assert_eq!(differences(&s), others, "{date}: what others wrote stays theirs");
        assert_eq!(Sheet(app.sheet(&path)).0["meeting"]["notes"]["text"], to.trim(), "{date}");
        takes_back(&mut app, &undo);
        let back = state(&s);
        assert_eq!((&back.index, &back.files), (&was.index, &was.files), "{date}: every byte is back");
        assert_eq!(commits(&s), count + 2, "{date}: undone in one commit");
    }
    assert_eq!(app.news(), Vec::<Vec<String>>::new(), "what the app wrote is no news");
}

#[test]
fn ac149b_notes_changed_since_or_that_would_end_the_section_are_not_saved_and_it_says_why() {
    let (path, late) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, "2026-12-08"));
    let s = saved_with(&[
        (&path, meeting(TODAY, "planned", &noted(EMPTY, "First."))),
        (&late, meeting("2026-12-08", "planned", EMPTY)),
    ]);
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (to, named) in [
        ("One\n\n# Later\n\nTwo", "“# Later”"),
        ("## Later", "“## Later”"),
        ("One\n#\tTabbed", "“# Tabbed”"),
        ("  ## Set in", "“## Set in”"),
        ("Fine\n\nBudget\n---\nTwo", "“Budget”"),
        ("Budget\n===", "“Budget”"),
        ("- One\n\n## After a list", "“## After a list”"),
    ] {
        is_stopped(&mut app, &s, &path, &notes("First.", to), &[named, "###"]);
    }
    for (to, named) in [("One\n\n```rust\nlet two;", "“```rust”"), ("One\n<!-- a remark", "“<!-- a remark”")] {
        is_stopped(&mut app, &s, &path, &notes("First.", to), &[named, "never closed"]);
    }

    s.write(&path, &s.read(&path).replace("First.", "First, by an agent."));
    is_stopped(&mut app, &s, &path, &notes("First.", "Mine."), &["changed since you opened them"]);
    let answer = app.post("/api/meeting", &asks_to(&path, &notes("First.", "Mine.")));
    assert_eq!(answer["stopped"]["notes"], "First, by an agent.", "what is there now comes with it");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["then close the meeting again"]);
    makes(&mut app, &path, &notes("First, by an agent.", "Mine."), "Notes saved");
    assert_eq!(s.read(&path), meeting(TODAY, "planned", &noted(EMPTY, "Mine.")), "saved again, they take its place");
    assert_eq!(status(&s), "");

    s.stage(&path, &(s.read(&path) + "\nAbout to be saved.\n"));
    is_stopped(&mut app, &s, &path, &notes("Mine.", "More."), &["a session is about to save this page"]);
    back_to(&s, &start);
    let undo = makes(&mut app, &late, &notes("", "Mine."), "Notes saved");
    s.write(&late, &s.read(&late).replace("Mine.", "Theirs."));
    app.is_not_undone(&s, undo.as_str().expect("an undo"), "the notes were changed", "changed since");
    let unsaved = write(&s, "2026-12-07", "planned", EMPTY);
    is_stopped(&mut app, &s, &unsaved, &notes("", "Mine."), &["was never saved", &format!("pinax commit {unsaved}")]);
}

#[test]
fn ac149c_the_next_meeting_is_the_one_planned_or_the_first_date_of_its_cadence_after_today() {
    let s = alone_at("2026-12-24T09:00:00Z");
    let late = write(&s, "2026-12-01", "planned", EMPTY);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let nothing = "There were no topics.".to_owned();
    assert_eq!(
        closing(&Sheet(app.sheet(&late))),
        (nothing.clone(), vec![], "2026-12-29 from 2026-12-25".to_owned()),
        "a weekly meeting of 1 December closed on 24 December"
    );
    drop(web);

    let s = read_alone();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (date, every, next) in [
        (TODAY, "1w", "2026-12-16"),
        ("2026-12-02", "1w", "2026-12-16"),
        ("2026-12-01", "2w", "2026-12-15"),
        (TODAY, "6w", "2027-01-20"),
        ("2026-11-20", "1d", "2026-12-10"),
        ("2026-10-31", "1m", "2026-12-31"),
        (TODAY, "", "none"),
    ] {
        s.write(
            SERIES,
            &weekly().replace(
                "cadence: 1w\n",
                &if every.is_empty() { String::new() } else { format!("cadence: {every}\n") },
            ),
        );
        let path = write(&s, date, "planned", EMPTY);
        let want = (nothing.clone(), vec![], format!("{next} from 2026-12-10"));
        assert_eq!(closing(&Sheet(app.sheet(&path))), want, "{date}, every {every}");
        fs::remove_file(s.store().join(&path)).expect("a meeting removed");
    }

    s.write(SERIES, &weekly());
    let today = write(&s, TODAY, "planned", EMPTY);
    write(&s, AHEAD, "archived", EMPTY);
    let when = |app: &mut Asking, path: &str| closing(&Sheet(app.sheet(path))).2;
    assert_eq!(when(&mut app, &today), "2026-12-23 from 2026-12-10", "one set aside has its day already");
    write(&s, "2026-12-18", "planned", EMPTY);
    write(&s, "2026-12-30", "planned", EMPTY);
    assert_eq!(when(&mut app, &today), "You meet again on 18 December ; 2026-12-18", "the first planned after it");
    let earlier = write(&s, "2026-12-05", "planned", EMPTY);
    assert_eq!(when(&mut app, &today), "You meet again on 18 December ; 2026-12-18", "one forgotten before it is none");
    assert_eq!(when(&mut app, &earlier), "You meet again today ; 2026-12-09");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    assert_eq!(when(&mut app, &today), "over", "a series that ended has no next meeting");
}

#[test]
fn ac149c_closing_says_how_many_were_talked_about_and_which_come_along() {
    let s = read_alone();
    s.write(ROUTE, &project("The route", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    write(&s, LAST, "done", &with(&["Tides", "~~Time off~~"], &[]));
    let carried = ["The rota", "The bell", "~~Dropped~~", "↩ 2026-11-25#abc123 — Who *leads* [[route]]"];
    let body = with(&carried, &[]).replace("- [ ] The rota", "- [x] The rota");
    let path = write(&s, TODAY, "planned", &body);
    let (talked, along, _) = closing(&Sheet(app.sheet(&path)));
    assert_eq!(talked, "You talked about 1 of 3 topics.");
    assert_eq!(along, ["Tides", "The bell", "Who leads The route"], "with one left open before it");
    write(&s, AHEAD, "planned", &with(&["The ferry", "↩ 2026-11-25#abc123 — ~~Who leads~~"], &[]));
    let (_, along, when) = closing(&Sheet(app.sheet(&path)));
    assert_eq!(along, ["Tides", "The bell"], "one struck there on purpose does not come back");
    assert_eq!(when, "You meet again on 16 December ; 2026-12-16");
    write(&s, TODAY, "planned", &with(&["The rota"], &[]));
    assert_eq!(closing(&Sheet(app.sheet(&path))).0, "You talked about 0 of 1 topic.");
}

type Closes<'a> = (&'a str, &'a str, Option<&'a str>, Option<(&'a str, String)>);

#[test]
fn ac149c_ac149d_closing_is_one_commit_of_what_pinax_done_and_pinax_meet_write_and_undone_byte_for_byte() {
    let last = path_of_meeting(ONE, "2026-11-25");
    let carried = "↩ 2026-11-25#67e1ed — Tides";
    let body = with(&[carried, "The rota", "The bell"], &["Go by sea"]).replace("- [ ] The rota", "- [x] The rota")
        + "\n## Odds\n\nAnd ends.\n";
    let planned = noted(&with(&[carried, "The ferry"], &[]), "Early.") + "\n## Odds\n\nAnd ends.\n";
    let cases: [Closes; 6] = [
        ("the date offered", TODAY, Some(AHEAD), None),
        ("another day", TODAY, Some("2026-12-11"), None),
        ("a meeting planned", TODAY, Some(AHEAD), Some((AHEAD, planned.clone()))),
        ("no date", TODAY, None, None),
        ("days after it was held", "2026-12-01", Some("2026-12-15"), None),
        ("late, the next one today", "2026-12-01", Some(TODAY), Some((TODAY, planned))),
    ];
    for (what, on, next, there) in cases {
        let (path, ahead) = (path_of_meeting(ONE, on), next.map(|next| path_of_meeting(ONE, next)));
        let mut pages = vec![
            (path.as_str(), meeting(on, "planned", &body)),
            (last.as_str(), meeting("2026-11-25", "done", &with(&["Tides"], &[]))),
        ];
        let is_planned = there.is_some();
        if let (Some(ahead), Some((date, body))) = (&ahead, there) {
            pages.push((ahead, meeting(date, "planned", &body)));
        }
        let s = saved_with(&pages);
        s.write("pinax.toml", TAGS);
        sends_the_notes(&s);
        let aside = |s: &Sandbox, path: &str| s.write(path, &s.read(path).replace("And ends.", "An agent is writing."));
        aside(&s, &path);
        if is_planned {
            aside(&s, ahead.as_deref().expect("a page"));
        }
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let (was, others, count) = (state(&s), differences(&s), commits(&s));
        let day = |app: &mut Asking| app.get("/api/day").to_string();
        let list = |app: &mut Asking| app.get("/api/list?of=meetings").to_string();
        let around = |app: &mut Asking| (day(app), list(app), app.sheet(PAT)["to_come"].clone());
        let open = around(&mut app);
        assert!(open.0.contains(&path) && open.1.contains(&path), "{what}: it is still to be held");
        let change = json!({"closes": {"was": "", "to": "Pat is tired.\n", "next": next}});
        let undo = makes(&mut app, &path, &change, CLOSED);
        let both: Vec<String> = ahead.iter().chain([&path]).cloned().collect();
        let mut found = touched(&s);
        found.sort();
        let mut want = both.clone();
        want.sort();
        assert_eq!((found, commits(&s)), (want, count + 1), "{what}: one commit");
        assert_eq!(message(&s), if both.len() == 1 { "resources: 1 file" } else { "resources: 2 files" });
        assert_eq!(differences(&s), others, "{what}: what others wrote stays theirs");
        let saved: Vec<String> = both.iter().map(|path| committed(&s, &format!("HEAD:{path}"))).collect();
        assert!(!day(&mut app).contains(&path) && !list(&mut app).contains(&path), "{what}: it is over");
        let told = coming(&Sheet(app.sheet(PAT)));
        let held = Sheet(app.sheet(&path));
        assert_eq!((held.facts()[0].as_str(), held.under(NOTES)), ("Held", vec!["Pat is tired.".to_owned()]));
        match &ahead {
            Some(ahead) => {
                assert!(list(&mut app).contains(ahead.as_str()), "{what}");
                assert!(told.starts_with("Next meeting") && told.contains("The bell"), "{what}: {told}");
                assert_eq!(held.0["meeting"]["lead"]["path"], json!(ahead), "{what}: the next opens from its band");
            }
            None => assert_eq!(told, "You meet on 16 December Add", "{what}: no page is made"),
        }
        assert_eq!(app.news(), Vec::<Vec<String>>::new(), "{what}: what the app wrote is no news");

        takes_back(&mut app, &undo);
        assert_eq!((touched(&s).len(), commits(&s)), (both.len(), count + 2), "{what}: undone in one commit");
        assert_eq!(around(&mut app), open, "{what}: the day, the list and the person's page are as they were");
        let mut kept = was.files.clone();
        let text = String::from_utf8(kept[&path].clone()).expect("a text");
        kept.insert(path.clone(), noted(&text, "Pat is tired.").into_bytes());
        assert_eq!(state(&s).files, kept, "{what}: every byte is back, but for the notes, which stay");
        assert_eq!(committed(&s, &format!("HEAD:{path}")), meeting(on, "planned", &noted(&body, "Pat is tired.")));
        assert_eq!(differences(&s), others, "{what}: undone, what others wrote stays theirs");

        back_to(&s, "HEAD");
        s.write("pinax.toml", TAGS);
        s.pinax(&["done", &path]).ok();
        if let Some(next) = next {
            s.pinax(&["meet", ONE, "--date", next]).ok();
        }
        let by_hand: Vec<String> = both.iter().map(|path| s.read(path)).collect();
        assert_eq!(saved, by_hand, "{what}: the bytes `pinax done` and `pinax meet` write");
    }
}

#[test]
fn ac149c_what_stops_closing_is_said_and_neither_page_is_changed() {
    let (path, ahead) = (path_of_meeting(ONE, "2026-12-03"), path_of_meeting(ONE, AHEAD));
    let s = saved_with(&[(&path, meeting("2026-12-03", "planned", &noted(&with(&["The rota"], &[]), "First.")))]);
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for day in [TODAY, "2026-12-05", "2026-12-03", LAST] {
        is_stopped(&mut app, &s, &path, &closes("First.", Some(day)), &["after today"]);
    }
    is_stopped(&mut app, &s, &path, &closes("Other.", Some(AHEAD)), &["changed since you opened them"]);
    let ends = json!({"closes": {"was": "First.", "to": "One\n## Later", "next": AHEAD}});
    is_stopped(&mut app, &s, &path, &ends, &["“## Later”"]);

    write(&s, AHEAD, "archived", EMPTY);
    s.commit_all_past_the_gate("resources: 1 file");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["16 December", "already"]);
    write(&s, AHEAD, "planned", EMPTY);
    makes(&mut app, &path, &closes("First.", Some(AHEAD)), CLOSED);
    let sides = [s.read(&ahead), committed(&s, &format!("HEAD:{ahead}"))];
    assert!(sides.iter().all(|side| side.contains("— The rota")), "planned in the file is planned: {sides:?}");
    assert!(sides[0].contains("status: planned") && sides[1].contains("status: archived"), "{sides:?}");
    back_to(&s, &start);
    write(&s, AHEAD, "planned", EMPTY);
    s.commit_all_past_the_gate("resources: 1 file");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    for on in [AHEAD, TODAY] {
        is_stopped(&mut app, &s, &path, &closes("First.", Some(on)), &["not active"]);
    }
    s.write(SERIES, &weekly());
    for next in [None, Some("2026-12-17")] {
        is_stopped(&mut app, &s, &path, &closes("First.", next), &["planned", "16 December"]);
    }
    s.stage(&ahead, &(s.read(&ahead) + "\nAbout to be saved.\n"));
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["a session is about to save this page"]);
    back_to(&s, &start);
    let unsaved = write(&s, AHEAD, "planned", EMPTY);
    let says = ["was never saved", &format!("pinax commit {unsaved}")];
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &says);
    fs::remove_file(s.store().join(&unsaved)).expect("a meeting removed");
    s.write(&unsaved, "No meeting at all.\n");
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &[&unsaved]);
    fs::remove_file(s.store().join(&unsaved)).expect("a file removed");
    s.write(SERIES, &weekly().replace("status: active", "status: archived"));
    is_stopped(&mut app, &s, &path, &closes("First.", Some(AHEAD)), &["not active"]);
    makes(&mut app, &path, &closes("First.", None), CLOSED);
}

#[test]
fn ac149d_undoing_a_close_is_refused_when_what_it_wrote_on_either_page_was_changed_since() {
    let (path, ahead) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD));
    let body = with(&["The rota"], &[]);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &body))]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let change = closes("", Some(AHEAD));
    let start = head(&s);
    let since: [(&str, Since, &str); 6] = [
        ("the next one was written on", |s, path| s.write(path, &(s.read(path) + "\nMore.\n")), "changed since"),
        (
            "its topic was ticked, and saved",
            |s, path| {
                s.write(path, &s.read(path).replace("- [ ] ↩", "- [x] ↩"));
                s.pinax(&["commit", path]).ok();
            },
            "changed since",
        ),
        ("the next one is gone", |s, path| fs::remove_file(s.store().join(path)).expect("removed"), "changed since"),
        (
            "the next one is linked to",
            |s, path| s.write(PAT, &(s.read(PAT) + &format!("\nSee [[{}]].\n", path.trim_end_matches(".md")))),
            "linked to by now",
        ),
        (
            "it was set aside",
            |s, _| {
                let path = path_of_meeting(ONE, TODAY);
                s.write(&path, &s.read(&path).replace("status: done", "status: archived"));
            },
            "changed since",
        ),
        (
            "it was finished on another day",
            |s, _| {
                let path = path_of_meeting(ONE, TODAY);
                s.write(&path, &s.read(&path).replace("finished: 2026-12-09", "finished: 2026-12-08"));
            },
            "changed since",
        ),
    ];
    for (what, since, says) in since {
        let undo = app.makes("/api/meeting", &asks_to(&path, &change));
        since(&s, &ahead);
        app.is_not_undone(&s, &undo, what, says);
        back_to(&s, &start);
    }

    let late = write(&s, "2026-12-02", "planned", &body);
    fs::remove_file(s.store().join(&path)).expect("a meeting removed");
    s.commit_all_past_the_gate("resources: 1 file");
    let undo = makes(&mut app, &late, &change, CLOSED);
    assert!(s.read(&late).contains("updated: 2026-12-09"), "closing dates the page");
    let decided = "## Decisions\n- Pat leads\n";
    s.write(&late, &s.read(&late).replace("## Decisions\n", decided));
    takes_back(&mut app, &undo);
    let (text, want) = (s.read(&late), body.replace("## Decisions\n", decided));
    assert!(text.ends_with(&want) && !is_there(&s, &ahead), "what was written there since stays: {text}");
    assert!(text.contains("status: planned\n") && !text.contains("finished:"), "{text}");
    assert!(text.contains("updated: 2026-12-02\n"), "and the page is dated as before: {text}");
    back_to(&s, &start);

    write(&s, AHEAD, "planned", &with(&["The ferry"], &[]));
    s.commit_all_past_the_gate("resources: 1 file");
    let start = head(&s);
    let undo = makes(&mut app, &path, &change, CLOSED);
    s.write(&ahead, &s.read(&ahead).replace("- [ ] The ferry\n", "- [x] The ferry\n- [ ] The mast\n"));
    takes_back(&mut app, &undo);
    let text = s.read(&ahead);
    assert!(text.contains("- [x] The ferry\n- [ ] The mast\n") && !text.contains("The rota"), "{text}");
    back_to(&s, &start);
    let undo = app.makes("/api/meeting", &asks_to(&path, &change));
    s.write(&ahead, &s.read(&ahead).replace("— The rota", "— ~~The rota~~"));
    app.is_not_undone(&s, &undo, "the topic it carried was struck", "changed since");
    back_to(&s, &start);
    let undo = app.makes("/api/meeting", &asks_to(&path, &change));
    fs::remove_file(s.store().join(&ahead)).expect("a meeting removed");
    app.is_not_undone(&s, &undo, "the page it put topics on is gone", "changed since");
}

#[test]
fn ac149a_ac149c_notes_and_closing_are_taken_by_a_meeting_from_its_day_until_it_is_held_and_by_no_other_page() {
    let (today, ahead, last) = (path_of_meeting(ONE, TODAY), path_of_meeting(ONE, AHEAD), path_of_meeting(ONE, LAST));
    let (judged, kept) = ("resources/n-abc130.md", "resources/n-abc131.md");
    let s = saved_with(&[
        (ROUTE, project("The route", &[])),
        (&today, meeting(TODAY, "planned", EMPTY)),
        (&ahead, meeting(AHEAD, "planned", EMPTY)),
        (&last, meeting(LAST, "done", EMPTY)),
        ("areas/example-area.md", fm("Work", "area", "active", &[], "")),
        (judged, review_page("2026-12-20", "planned", Some("pat-doe"), "2026-12-01", EMPTY)),
        (kept, evidence_page(Some("pat-doe"), &["- 2026-12-02 — steered"]) + EMPTY),
    ]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = state(&s);
    let others = [
        &ahead,
        &last,
        SERIES,
        ROUTE,
        PAT,
        judged,
        kept,
        "log.md",
        "index.md",
        "resources/none.md",
        "../outside.md",
        "",
    ];
    let changes = [(notes("", "Mine."), "Notes saved"), (closes("Mine.", Some(AHEAD)), CLOSED)];
    for (change, says) in &changes {
        let before = state(&s);
        for other in others {
            let said = app.answer("POST", "/api/meeting", &asks_to(other, change).to_string());
            assert!((400..500).contains(&said.status), "{other}, {change}: {} {}", said.status, said.body);
            assert_eq!(state(&s), before, "{other}, {change}");
        }
        for header in FROM_ELSEWHERE {
            let said = app.answer_sent_with(header, "/api/meeting", &asks_to(&today, change).to_string());
            assert_eq!((said.status, state(&s)), (403, before.clone()), "{header:?}, {change}");
        }
        makes(&mut app, &today, change, says);
    }
    assert_ne!(state(&s), before);
    let before = state(&s);
    let bad = [json!({"closes": {"was": "", "to": ""}}), json!({"closes": {"was": "", "to": "", "next": "soon"}})];
    for change in bad.iter().chain([&json!({"notes": {"to": "Mine."}})]) {
        let said = app.answer("POST", "/api/meeting", &asks_to(&today, change).to_string());
        assert!((400..500).contains(&said.status), "{change}: {} {}", said.status, said.body);
        assert_eq!(state(&s), before, "{change}");
    }
}

#[test]
fn ac202b_notes_changed_since_say_what_can_be_done_with_the_words_typed_on_saving_and_on_closing() {
    let path = path_of_meeting(ONE, TODAY);
    let s = saved_with(&[(&path, meeting(TODAY, "planned", &noted(EMPTY, "First.")))]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.write(&path, &s.read(&path).replace("First.", "First, by an agent."));
    let closes_typed = json!({"closes": {"was": "First.", "to": "Mine.", "next": AHEAD}});
    let read_first =
        "The notes were changed since you opened them. Read what is there now, then close the meeting again.";
    for (change, says) in [
        (notes("First.", "Mine."), CHANGED_SINCE),
        (closes_typed, CHANGED_SINCE),
        (closes("First.", Some(AHEAD)), read_first),
    ] {
        let before = state(&s);
        let answer = app.post("/api/meeting", &asks_to(&path, &change));
        assert_eq!(answer["stopped"]["said"], says, "{change}");
        assert_eq!(state(&s), before, "{change}: nothing is written");
    }
}
