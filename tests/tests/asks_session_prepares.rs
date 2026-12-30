use pinax_spec::meeting_open::{AHEAD, NOW, ONE, SERIES, of_series, with};
use pinax_spec::prepared::{LEADS, met, prepares};
use pinax_spec::session_beside::heard;
use pinax_spec::work_changed::PAT;
use pinax_spec::workload::project;
use pinax_spec::{Asking, Sandbox, path_of_meeting};
use serde_json::{Value, json};

const ROUTE: &str = "projects/route.md";

const ENDED: &str = "The session was not told: `hc` refused (the session has ended).";

fn store() -> Sandbox {
    let s = met(NOW).with_hc();
    s.write(ROUTE, &project("Route planner", &[]));
    s.write(&path_of_meeting(ONE, AHEAD), &of_series(ONE, AHEAD, "planned", &with(&["The rota"], &[])));
    s.write(&path_of_meeting(LEADS, AHEAD), &of_series(LEADS, AHEAD, "planned", &with(&["The rota"], &[])));
    s
}

fn prepare(at: &str, page: &str) -> String {
    format!("/api/session/prepare?at={at}&for={page}")
}

#[track_caller]
fn started(app: &mut Asking, from: &str) -> String {
    let said = app.post(&format!("/api/session?from={from}&cols=80&rows=24"), &Value::Null);
    said["session"].as_str().unwrap_or_else(|| panic!("no session: {said}")).to_owned()
}

#[test]
fn ac221b_ac221c_the_one_message_names_the_regular_meeting_by_its_id_from_its_page_and_from_a_meeting_s() {
    let s = store();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let ahead = path_of_meeting(ONE, AHEAD);
    let theirs = path_of_meeting(LEADS, AHEAD);
    let mut lines = Vec::new();
    for (page, series) in [(SERIES, ONE), (&ahead, ONE), (&theirs, LEADS)] {
        let at = s.session(Some(page), &["claude"]);
        assert_eq!(app.post(&prepare(&at, page), &Value::Null), "done", "{page}");
        lines.push(prepares(series));
        heard(&s, &lines.iter().map(String::as_str).collect::<Vec<_>>());
        let held = s.terminals();
        let told = held.iter().find(|one| one["address"] == *at).expect("the session told");
        assert_eq!(told["labels"]["pinax.page"], *page, "it is on the page it was on");
    }
}

#[test]
fn ac221b_nothing_is_sent_for_a_page_that_is_no_meeting_or_to_a_session_that_is_not_the_store_s() {
    let s = store();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let at = s.session(Some(SERIES), &["claude"]);
    let other = s.session_of_another_store(&["claude"]);
    let mut status = |at: &str, page: &str| app.answer("POST", &prepare(at, page), "").status;
    for page in [ROUTE, PAT, "resources/none.md", "../x.md", "tasks/0000000b-1111-4111-8111-111111111111", ""] {
        assert_eq!(status(&at, page), 404, "{page:?}");
    }
    assert_eq!((status(&other, SERIES), status("t99", SERIES)), (404, 404));
    assert_eq!(status(&at, SERIES), 200);
    heard(&s, &[&prepares(ONE)]);
}

#[test]
fn ac221c_a_session_that_waits_for_an_answer_is_sent_nothing_and_is_told_once_it_was_answered() {
    let s = store();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let at = s.session(Some(SERIES), &["claude"]);
    s.tell(&at, "wait");
    s.hc(&[], &["wait", &at]).ok();
    let asks = "The session was not told: it is waiting for your answer. Answer it first.";
    assert_eq!(app.post(&prepare(&at, SERIES), &Value::Null), json!({ "failed": asks }));
    s.tell(&at, "work");
    heard(&s, &["wait", "work"]);
    assert_eq!(app.post(&prepare(&at, SERIES), &Value::Null), "done", "one that works is sent it");
    heard(&s, &["wait", "work", &prepares(ONE)]);
}

#[test]
fn ac221d_one_just_started_that_asks_something_or_ends_first_is_never_told_and_the_answer_says_so() {
    let s = store();
    s.runs_the_slow_agent();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let asks = "The session was not told: it is waiting for your answer. Answer it first.";
    for (then, why) in [("ask", asks), ("end", ENDED)] {
        let at = started(app, SERIES);
        s.lets_the_slow_agent(then);
        let said = app.post(&prepare(&at, SERIES), &Value::Null);
        assert_eq!(said, json!({ "failed": why }), "{then}");
    }
    let asking = s.terminals()[0]["address"].as_str().expect("an address").to_owned();
    s.tell(&asking, "clear");
    heard(&s, &["clear"]);
}

#[test]
fn ac221d_one_that_never_says_that_it_takes_a_line_is_told_nothing_later_until_it_is_asked_for_again() {
    let s = store().with_hc_that_refuses_at_times();
    s.runs_the_slow_agent();
    s.has_hc_tire_of_waiting();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let at = started(app, SERIES);
    let said = app.post(&prepare(&at, SERIES), &Value::Null);
    let why = "The session was not told: it did not say in time that it is ready. Look at it, then ask again.";
    assert_eq!(said, json!({ "failed": why }));
    assert!(!s.hc_was_asked().iter().any(|asked| asked.contains("terminal.send")), "nothing was sent");
    s.lets_the_slow_agent("run");
    s.tell(&at, "clear");
    heard(&s, &["clear"]);
    assert_eq!(app.post(&prepare(&at, SERIES), &Value::Null), "done", "a program that never says what it does");
    heard(&s, &["clear", &prepares(ONE)]);
}

#[test]
fn ac221d_what_hc_refuses_while_it_is_waited_for_or_told_is_said_and_nothing_is_sent() {
    let s = store().with_hc_that_refuses_at_times();
    s.runs_the_slow_agent();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let refused = json!({ "failed": "The session was not told: `hc` refused (the core is full)." });
    let at = started(app, SERIES);
    s.has_hc_refuse("terminal.wait");
    assert_eq!(app.post(&prepare(&at, SERIES), &Value::Null), refused);
    assert!(!s.hc_was_asked().iter().any(|asked| asked.contains("terminal.send")), "sent though it was not waited for");
    s.has_hc_refuse("");
    let waits = || s.hc_was_asked().iter().filter(|asked| asked.contains("terminal.wait")).count();
    let before = waits();
    s.has_hc_tire_of_waiting();
    let late = "The session was not told: it did not say in time that it is ready. Look at it, then ask again.";
    assert_eq!(app.post(&prepare(&at, SERIES), &Value::Null), json!({ "failed": late }));
    assert_eq!(waits(), before + 1, "it is waited for again");
    assert!(!s.hc_was_asked().iter().any(|asked| asked.contains("terminal.send")), "it is still not ready");
    s.waits_with_hc_again();
    s.lets_the_slow_agent("end");
    s.has_hc_refuse("terminal.send");
    let another = started(app, SERIES);
    s.lets_the_slow_agent("take");
    assert_eq!(app.post(&prepare(&another, SERIES), &Value::Null), refused);
}
