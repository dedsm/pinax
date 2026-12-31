use std::fs;

use pinax_spec::changing::{commits, message, state, touched};
use pinax_spec::closed::locked_with_a_password;
use pinax_spec::computer::HALL;
use pinax_spec::hidden::{hides, told_in};
use pinax_spec::reports::{AROUND, FAULT, WISH, asked_for, elsewhere, reported, three};
use pinax_spec::{Asking, Sandbox, fm};
use serde_json::{Value, json};

const REPORTS: &str = "/api/reports";

const DONE: &str = "/api/reports/done";

const WANTED: &str = "/api/reports/wanted";

fn shown(app: &mut Asking) -> Value {
    let answer = app.get(REPORTS);
    assert!(answer["reports"].is_object(), "no page of reports: {answer}");
    answer["reports"].clone()
}

fn rows(app: &mut Asking) -> Vec<Value> {
    shown(app)["reports"].as_array().expect("the reports").clone()
}

fn told(row: &Value) -> [Option<&str>; 5] {
    ["named", "when", "page", "text", "beside"].map(|part| row[part].as_str())
}

fn wanted(s: &Sandbox) -> Value {
    s.pinax(&["report", "--json"]).ok().json()["wanted"].clone()
}

#[test]
fn ac276b_the_page_lists_the_newest_first_with_what_each_says_and_has_an_address_of_its_own() {
    let s = asked_for();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.answer("GET", "/reports", "").status, 200, "an address of its own");
    assert_eq!(rows(&mut app), Vec::<Value>::new());
    three(&s);
    let older = reported(&s, "2026-11-29T08:05:00Z", &["wish", "Older", "--instead", "nothing", "--page", "hall"]);
    let last_year = reported(&s, "2025-11-29T08:05:00Z", &["wish", "Of last year"]);
    fs::remove_file(s.store().join(HALL)).expect("the page a report was about");
    let gone: Vec<_> = rows(&mut app).iter().map(|row| row["page"].clone()).collect();
    assert_eq!(gone, vec![Value::Null; 5], "a page that is gone has no title");
    s.git(&["checkout", "--", HALL]).ok();
    let rows = rows(&mut app);
    let hall = Some("Shelves for the hall");
    let expected = [
        [
            Some("Went around it"),
            Some("Today, 11:20"),
            hall,
            Some(AROUND),
            Some("Used: pinax find. Did instead: grep over log.md."),
        ],
        [Some("Wish"), Some("Yesterday, 16:05"), None, Some(WISH), None],
        [Some("Fault"), Some("Monday, 09:40"), None, Some(FAULT), Some("Used: pinax meet --list.")],
        [Some("Wish"), Some("29 November, 08:05"), hall, Some("Older"), Some("Did instead: nothing.")],
        [Some("Wish"), Some("29 November 2025, 08:05"), None, Some("Of last year"), None],
    ];
    assert_eq!(rows.iter().map(told).collect::<Vec<_>>(), expected);
    assert_eq!([&rows[3]["id"], &rows[4]["id"]], [older.as_str(), last_year.as_str()]);
}

#[test]
fn ac276b_a_page_that_shares_its_name_keeps_its_title_and_the_hour_and_the_order_are_those_of_where_it_was_written() {
    let s = asked_for();
    s.write("areas/hall.md", &fm("The hall itself", "area", "active", &[], ""));
    s.pinax(&["reindex"]).ok();
    s.is_saved_as_it_is();
    reported(&s, "2026-12-09T10:00:00Z", &["wish", "Of the project", "--page", HALL]);
    reported(&s, "2026-12-09T09:00:00Z", &["wish", "Of the area", "--page", "areas/hall.md"]);
    elsewhere(&s, "0000", "2026-12-09T11:30:00+02:00", "Written further east");
    let web = s.serve(&[]);
    let rows = rows(&mut web.asked_by(&s));
    let expected = [
        [Some("Of the project"), Some("Today, 10:00"), Some("Shelves for the hall")],
        [Some("Written further east"), Some("Today, 11:30"), None],
        [Some("Of the area"), Some("Today, 09:00"), Some("The hall itself")],
    ];
    assert_eq!(
        rows.iter().map(|row| ["text", "when", "page"].map(|part| row[part].as_str())).collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn ac276b_ac276c_what_is_changed_or_staged_beside_a_report_or_the_setting_stays_as_it_was() {
    let s = asked_for();
    let [newest, ..] = three(&s);
    s.write("raw/staged.txt", "staged\n");
    s.git(&["add", "raw/staged.txt"]).ok();
    s.write(HALL, &(s.read(HALL) + "\nNot committed yet.\n"));
    let beside = |s: &Sandbox| s.git(&["status", "--porcelain"]).ok().stdout;
    let before = beside(&s);
    assert_eq!(before.lines().count(), 2, "{before}");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let undo = app.post(DONE, &json!({ "id": newest }))["made"]["undo"].clone();
    assert_eq!((touched(&s), beside(&s)), (vec![format!("reports/{newest}.toml")], before.clone()));
    assert!(app.post("/api/undo", &json!({ "undo": undo }))["made"].is_object());
    assert_eq!((touched(&s), beside(&s)), (vec![format!("reports/{newest}.toml")], before.clone()));
    assert!(app.post(WANTED, &json!({"on": false}))["made"].is_object());
    assert_eq!((touched(&s), beside(&s)), (vec!["pinax.toml".to_owned()], before));
}

#[test]
fn ac276b_what_is_copied_is_the_report_as_text_without_the_page_it_was_about() {
    let s = asked_for();
    three(&s);
    let web = s.serve(&[]);
    let rows = rows(&mut web.asked_by(&s));
    let copied =
        format!("Went around it, 2026-12-09 11:20\n{AROUND}\nUsed: pinax find\nDid instead: grep over log.md.");
    assert_eq!(rows[0]["copy"], copied);
    assert_eq!(rows[1]["copy"], format!("Wish, 2026-12-08 16:05\n{WISH}"));
}

#[test]
fn ac276b_done_takes_one_away_as_the_command_does_and_it_can_be_put_back() {
    let s = asked_for();
    let [newest, wish, _] = three(&s);
    let file = format!("reports/{wish}.toml");
    let held = s.read(&file);
    s.bare_remote();
    s.git(&["push", "-q", "--no-verify", "origin", "HEAD:main"]).ok();
    let git = s.watched_git();
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    let mut app = web.asked_by(&s);
    let before = commits(&s);
    let answer = app.post(DONE, &json!({ "id": wish }));
    assert_eq!(answer["made"]["said"], "The report is put away", "{answer}");
    assert_eq!((commits(&s), message(&s), touched(&s)), (before + 1, "reports: 1 file".to_owned(), vec![file.clone()]));
    git.has_pushed();
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim(), "sent");
    assert!(!s.store().join(&file).exists());
    assert_eq!(rows(&mut app).len(), 2);
    assert!(!s.pinax(&["report"]).ok().stdout.contains(&wish));

    let stood = state(&s);
    let again = app.answer("POST", DONE, &json!({ "id": wish }).to_string());
    assert!(again.status == 404 && again.body.contains("no longer there"), "{} {}", again.status, again.body);
    assert_eq!(state(&s), stood);

    let undone = app.post("/api/undo", &json!({ "undo": answer["made"]["undo"] }));
    assert_eq!(undone["made"]["said"], "Undone: it is listed again", "{undone}");
    assert_eq!((message(&s), touched(&s)), ("reports: 1 file".to_owned(), vec![file.clone()]));
    assert_eq!(s.read(&file), held);
    let ids: Vec<Value> = rows(&mut app).iter().map(|row| row["id"].clone()).collect();
    assert_eq!(ids[..2], [json!(newest), json!(wish)]);
}

#[test]
fn ac276b_a_report_written_or_taken_away_elsewhere_is_heard_of() {
    let s = asked_for();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(rows(&mut app).len(), 0);
    let [id, ..] = three(&s);
    app.is_told();
    while rows(&mut app).len() < 3 {
        app.is_told();
    }
    s.pinax(&["report", "done", &id]).ok();
    while rows(&mut app).len() > 2 {
        app.is_told();
    }
}

#[test]
fn ac276b_a_file_that_is_no_report_is_named_and_a_store_that_is_locked_shows_none() {
    let s = asked_for();
    three(&s);
    s.write("reports/0000.toml", "text = 3\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let page = shown(&mut app);
    assert!(page["unread"].as_str().is_some_and(|why| why.starts_with("reports/0000.toml: ")), "{page}");
    assert!(page["unread"].as_str().is_some_and(|why| why.ends_with("No other report is touched.")), "{page}");
    assert_eq!((&page["wanted"], page["reports"].as_array().map(Vec::len)), (&json!(true), Some(3)));
    assert_eq!(app.get("/api/day")["day"]["reports"]["count"], 3, "the day tells of the others");
    hides(&mut app, true);
    assert_eq!(shown(&mut app)["unread"], Value::Null);

    let s = locked_with_a_password();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert!(app.get(REPORTS)["locked"].is_object());
    let before = s.tree();
    for (at, body) in [(DONE, json!({"id": "0000"})), (WANTED, json!({"on": true}))] {
        assert!(app.post(at, &body)["stopped"].is_object(), "{at}");
    }
    assert_eq!(s.tree(), before);
}

#[test]
fn ac276c_the_switch_turns_the_setting_on_and_off_in_a_commit_of_that_file_alone() {
    let s = asked_for();
    s.wants_reports(None);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!((shown(&mut app)["wanted"].clone(), wanted(&s)), (json!(false), Value::Null));
    for (on, says) in [(false, "Reports are off"), (true, "Reports are on"), (false, "Reports are off")] {
        let (before, was) = (commits(&s), s.read("pinax.toml"));
        let answer = app.post(WANTED, &json!({ "on": on }));
        assert_eq!(answer["made"]["said"], says, "{answer}");
        assert_eq!((shown(&mut app)["wanted"].clone(), wanted(&s)), (json!(on), json!(on)));
        assert_eq!(
            (commits(&s), message(&s), touched(&s)),
            (before + 1, "store: 1 file".to_owned(), vec!["pinax.toml".to_owned()])
        );
        let now = s.read("pinax.toml");
        if was.contains("\nwanted = ") {
            let turned = was.replace(&format!("\nwanted = {}", !on), &format!("\nwanted = {on}"));
            assert_eq!(now, turned, "every other byte is kept");
        } else {
            assert!(now.starts_with(was.trim_end()), "every other line is kept: {now}");
        }
        let stood = state(&s);
        assert_eq!(app.post(WANTED, &json!({ "on": on })), json!("already"));
        assert_eq!(state(&s), stood);
    }
    s.write("pinax.toml", "[quiet]\nfocus = -1\n");
    let answer = app.post(WANTED, &json!({"on": true}));
    let said = answer["stopped"]["said"].as_str().unwrap_or_default();
    assert!(said.starts_with("pinax.toml: quiet.focus: "), "{answer}");
}

#[test]
fn ac276e_while_what_is_private_is_hidden_no_answer_holds_a_word_of_a_report_and_the_switch_still_turns() {
    let s = asked_for();
    let [id, ..] = three(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.get("/api/day")["day"]["reports"]["count"], 3);
    let undo = app.post(DONE, &json!({ "id": id }))["made"]["undo"].clone();
    let before = [app.get("/api/day"), app.get(REPORTS)];
    let every = |app: &mut Asking| {
        let gets = ["/api/day", REPORTS, "/api/side", "/api/changes?since=0", "/api/list?of=changed", "/api/computer"];
        let mut said: Vec<_> = gets.map(|at| (at.to_owned(), app.answer("GET", at, "").body)).into();
        for (at, body) in [(DONE, json!({ "id": id })), ("/api/undo", json!({ "undo": undo }))] {
            said.push((at.to_owned(), app.answer("POST", at, &body.to_string()).body));
        }
        said.push((
            "find".to_owned(),
            app.answer("POST", "/api/find", &json!({"words": "", "among": "all"}).to_string()).body,
        ));
        said
    };
    hides(&mut app, true);
    let hidden = every(&mut app);
    for word in [AROUND, WISH, FAULT, "reports about Pinax", id.as_str()] {
        assert_eq!(told_in(&hidden, word), Vec::<&str>::new(), "{word:?} is told");
    }
    let day = app.get("/api/day");
    assert!(day["day"].is_object() && day["day"]["reports"].is_null(), "{day}");
    assert_eq!(shown(&mut app), json!({"wanted": true, "unread": null, "reports": []}));
    let stood = state(&s);
    assert_eq!(app.answer("POST", DONE, &json!({ "id": id }).to_string()).status, 404);
    assert!(app.post("/api/undo", &json!({ "undo": undo }))["stopped"].is_object());
    assert_eq!(state(&s), stood);
    let turned = app.post(WANTED, &json!({"on": false}));
    assert_eq!(turned["made"]["said"], "Reports are off", "{turned}");
    app.post(WANTED, &json!({"on": true}));
    hides(&mut app, false);
    assert_eq!([app.get("/api/day"), app.get(REPORTS)], before);
}
