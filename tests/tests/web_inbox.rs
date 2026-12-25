use std::fs;

use pinax_spec::changing::{
    SAID, UNDO, answers, commits, committed, message, said, state, stopped, tint, touched,
};
use pinax_spec::workload::page;
use pinax_spec::{Client, Heard, Sandbox, Serving, broken, evidence_page, review_page, undecided};
use serde_json::{Value, json};

const NOW: &str = "2026-01-05T09:00:00Z";

const TODAY: &str = "Monday 5 January";

const LOG: &str = "log.md";

const ROUTE: &str = "projects/route.md";

const FLEET: &str = "projects/fleet.md";

const PLANNER: &str = "Route planner";

const INBOX: &str = "lists/inbox";

const NOTES: &str = "Inbox";

const NONE: &str = "Nothing is waiting";

const CAPTURE: &str = "Capture";

const WHAT: &str = "What is it?";

const NOTHING: &str = "Nothing in particular";

const WHERE: &str = "Where does it belong?";

const ADD: &str = "Add to its history";

const ELSE: &str = "Something else";

const START: &str = "Start a project from it";

const TAKE_OFF: &str = "Take it off";

const START_IT: &str = "Start it";

const CALLED: &str = "What is it called?";

const FIRST_STEP: &str = "First step";

const DIALOG: &str = "document.querySelector('[role=dialog]')";

const FIELD: &str = "document.querySelector('[role=dialog] textarea')";

fn work(title: &str, kind: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, "active", "2025-12-01", fields)
}

fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write(LOG, "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-01-02 — begun\n");
    for (path, text) in pages {
        s.write(path, text);
    }
    saved(&s);
    s.with_dstask()
}

fn saved(s: &Sandbox) {
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all is saved");
}

fn store() -> Sandbox {
    store_of(&[(ROUTE, work(PLANNER, "project", &[])), (FLEET, work("The fleet", "project", &[]))])
}

fn with_judged() -> Sandbox {
    store_of(&[
        (ROUTE, work(PLANNER, "project", &[])),
        ("areas/example-area.md", work("The sea", "area", &[])),
        ("resources/pat.md", work("Pat Doe", "resource", &[("tags", "[person]")])),
        ("resources/n-abc123.md", evidence_page(Some("pat"), &["- 2025-12-02 — steered"])),
        ("resources/n-abc124.md", review_page("2026-02-20", "planned", Some("pat"), "2025-12-01", "")),
    ])
}

fn captured(s: &Sandbox, at: &str, args: &[&str]) -> String {
    let run = s.pinax_with_env(&[&["capture"], args].concat(), "PINAX_NOW", at).ok();
    run.stdout.split(' ').next().expect("its path").to_owned()
}

fn today(s: &Sandbox, args: &[&str]) -> String {
    captured(s, "2026-01-05T08:40:00Z", args)
}

fn is_there(s: &Sandbox, path: &str) -> bool {
    s.store().join(path).exists()
}

fn is_saved(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-tree", "--name-only", "HEAD", "--", path]).ok().stdout.is_empty()
}

fn waiting(s: &Sandbox) -> Vec<String> {
    s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).collect()
}

fn entries(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.starts_with("- 2026-01-05")).collect()
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(TODAY);
    client
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.until("document.querySelector('h1') !== null");
    client.shows("Your work");
}

#[track_caller]
fn on<'s>(s: &'s Sandbox, path: &str) -> (Serving<'s>, Client) {
    let web = s.serve(&[]);
    let mut client = opened(s, &web);
    at(&mut client, &web, path);
    (web, client)
}

#[track_caller]
fn done(client: &mut Client, words: &str) {
    answers(client, words);
    assert_eq!(tint(client, words), "green", "{words}");
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until("document.querySelector('[role=dialog], [role=menu]') === null");
}

#[track_caller]
fn capturing(client: &mut Client) {
    client.press("n");
    client.until(&format!("{FIELD} !== null && document.activeElement === {FIELD}"));
}

fn shown_as_about(client: &mut Client) -> String {
    let words = "[...document.querySelectorAll('[role=dialog] button[aria-haspopup]')].map((at) => at.textContent.trim()).join(' / ')";
    client.eval(words).as_str().expect("a text").to_owned()
}

#[track_caller]
fn press_in(client: &mut Client, scope: &str, button: &str) {
    client.until(&format!(
        "[...document.querySelectorAll({scope:?} + ' button')].filter((at) => at.checkVisibility() && at.textContent.trim() === {button:?}
            && !at.matches(':disabled, [aria-disabled=true]')).map((at) => at.click()).length === 1"
    ));
}

const OFFERED: &str = "[...document.querySelectorAll('[role=option]')].filter((at) => at.checkVisibility()).map((at) => at.innerText.split('\\n')[0].trim())";

#[track_caller]
fn looks_for(client: &mut Client, words: &str) {
    client.until("document.activeElement.matches('input') && document.querySelector('[role=listbox]') !== null");
    client.keys(words);
}

#[track_caller]
fn picks(client: &mut Client, words: &str, title: &str) {
    looks_for(client, words);
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify([{title:?}])"));
    client.until(&format!(
        "[...document.querySelectorAll('[role=option]')].filter((at) => at.innerText.includes({title:?})).map((at) => at.click()).length === 1"
    ));
    client.until("document.querySelector('[role=listbox]') === null");
}

const ROW: &str = "((words) => [...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.textContent.includes(words)))";

#[track_caller]
fn press_on(client: &mut Client, note: &str, button: &str) {
    client.until(&format!(
        "[...({ROW}({note:?})?.querySelectorAll('button') ?? [])].filter((at) => at.textContent.trim() === {button:?}
            && !at.matches(':disabled, [aria-disabled=true]')).map((at) => at.click()).length === 1"
    ));
}

#[track_caller]
fn otherwise(client: &mut Client, note: &str, choice: &str) {
    press_on(client, note, ELSE);
    client.menu_has(&[&[START], &[TAKE_OFF]]);
    client.pick(choice);
}

#[track_caller]
fn starting(client: &mut Client, note: &str) {
    otherwise(client, note, START);
    client.until("document.activeElement.matches('[role=dialog] input')");
}

#[track_caller]
fn started(client: &mut Client, note: &str, title: &str) {
    starting(client, note);
    client.fill(CALLED, title);
    client.choose("button", START_IT);
    client.offers("heading", title);
}

const COUNTED: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/inbox')
    ?.innerText.split(/\\s+/).filter(Boolean).join(' ')";

#[track_caller]
fn counts(client: &mut Client, notes: usize) {
    let entry = if notes == 0 { NOTES.to_owned() } else { format!("{NOTES} {notes}") };
    client.until(&format!("{COUNTED} === {entry:?}"));
}

#[track_caller]
fn no_news(client: &mut Client, when: &str) {
    let news = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed').innerText.trim()";
    assert_eq!(client.eval(news), "What changed", "{when}");
}

fn asked(client: &mut Client, says: &str) -> Heard {
    let is_it = |heard: &Heard| heard.method == "POST" && heard.posted.contains(says) && !["/api/page", "/api/find"].iter().any(|other| heard.url.contains(other));
    client.traffic().into_iter().rfind(is_it).expect("the request that asked for it")
}

fn sent(heard: &Heard) -> Vec<(String, String)> {
    let kept = heard.sent.iter().filter(|(name, _)| !name.starts_with(':') && name != "content-length");
    kept.cloned().collect()
}

#[track_caller]
fn refused(client: &mut Client, s: &Sandbox, heard: &Heard, bodies: &[(&str, &str)]) {
    let before = state(s);
    for (from, to) in bodies {
        let body = heard.posted.replacen(from, to, 1);
        assert_ne!(body, heard.posted, "the request holds {from}");
        let said = client.request_with(&heard.method, &heard.url, &sent(heard), &body).expect("an answer");
        assert!((400..500).contains(&said.status), "{body}: {} {}", said.status, said.body);
        assert_eq!(state(s), before, "{body}");
    }
    for (name, value) in
        [("authorization", "Bearer 0000"), ("origin", "http://evil.example"), ("sec-fetch-site", "cross-site")]
    {
        let mut headers: Vec<_> = sent(heard).into_iter().filter(|(k, _)| k != name).collect();
        headers.push((name.to_owned(), value.to_owned()));
        let said = client.request_with(&heard.method, &heard.url, &headers, &heard.posted).expect("an answer");
        assert_eq!((said.status, state(s)), (403, before.clone()), "{name}");
    }
}

#[test]
fn ac147a_the_button_and_its_key_capture_what_pinax_capture_writes_and_commit_that_file_alone() {
    let (s, twin) = (store(), store());
    s.write(FLEET, &(s.read(FLEET) + "\nAn agent is writing.\n"));
    let (web, mut client) = on(&s, ROUTE);
    let count = commits(&s);
    client.choose("button", CAPTURE);
    client.until(&format!("document.activeElement === {FIELD} && {FIELD} !== null"));
    assert_eq!(shown_as_about(&mut client), PLANNER, "the open page is filled in");
    client.shows("Ctrl and Enter captures it. You can say where it belongs later, in the Inbox.");
    client.fill(WHAT, "Ask the harbour:\n\n  - which pier?  \n");
    client.press("Control+Enter");
    done(&mut client, "Captured");
    no_dialog(&mut client);
    let path = twin.pinax(&["capture", "--about", "route", "Ask the harbour:\n\n  - which pier?  \n"]).ok().stdout;
    let path = path.split(' ').next().expect("its path");
    assert_eq!(s.read(path), twin.read(path));
    assert_eq!(committed(&s, &format!("HEAD:{path}")), twin.read(path));
    assert_eq!((touched(&s), message(&s), commits(&s)), (vec![path.to_owned()], "raw: 1 file".to_owned(), count + 1));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, format!(" M {FLEET}\n"), "the agent's text stays");
    assert_eq!(client.eval("location.pathname"), format!("/{ROUTE}"), "the person is where they were");
    client.offers("button", UNDO);
    client.offers("button", "Show the Inbox");
    counts(&mut client, 1);
    client.choose("button", "Show the Inbox");
    client.until("location.pathname === '/lists/inbox'");
    client.shows("which pier?");

    at(&mut client, &web, ROUTE);
    capturing(&mut client);
    client.keys("nine n");
    assert_eq!(client.eval(&format!("{FIELD}.value")), "nine n", "the key itself is not typed");
    press_in(&mut client, "[role=dialog]", CAPTURE);
    done(&mut client, "Captured");
    assert_eq!(waiting(&s).len(), 2);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac147a_the_key_opens_nothing_while_something_is_typed_or_a_session_has_the_keys() {
    let s = store().with_hc();
    let local = format!("[stores.\"{0}\".hooks]\nwarm = \"off\"\n[stores.\"{0}\".web]\nagent = \"raw-agent\"\n", s.store().display());
    s.write_local(&local);
    let (_web, mut client) = on(&s, ROUTE);
    client.press("/");
    client.until("document.activeElement.matches('[role=dialog] input')");
    client.keys("n");
    client.until("document.querySelector('[role=dialog] input').value === 'n'");
    assert_eq!(client.eval(FIELD), Value::Null);
    client.eval("document.activeElement.blur()");
    client.press("n");
    client.eval("new Promise(requestAnimationFrame)");
    assert_eq!(client.eval(FIELD), Value::Null, "a box is open, wherever the focus is");
    client.press("Escape");
    no_dialog(&mut client);
    for key in ["Control+Shift+n", "Alt+n"] {
        client.press(key);
        assert_eq!(client.eval(DIALOG), Value::Null, "{key}");
    }
    client.choose("button", "Start a session");
    client.until("document.querySelector('[aria-label=\"Agent sessions\"] textarea') !== null");
    client.eval("document.querySelector('[aria-label=\"Agent sessions\"] textarea').focus()");
    client.press("n");
    client.eval("new Promise(requestAnimationFrame)");
    assert_eq!(client.eval(DIALOG), Value::Null, "the session has the keys");
    client.eval("document.activeElement.blur()");
    capturing(&mut client);
}

#[test]
fn ac147a_it_is_about_any_page_but_a_review_or_evidence_the_open_one_filled_in() {
    let s = with_judged();
    let (web, mut client) = on(&s, "");
    for (path, about) in [
        ("", NOTHING),
        ("lists/projects", NOTHING),
        (LOG, NOTHING),
        ("resources/pat.md", "Pat Doe"),
        ("resources/n-abc123.md", NOTHING),
        ("resources/n-abc124.md", NOTHING),
    ] {
        at(&mut client, &web, path);
        capturing(&mut client);
        assert_eq!(shown_as_about(&mut client), about, "/{path}");
        client.press("Escape");
        no_dialog(&mut client);
    }
    at(&mut client, &web, "resources/pat.md");
    capturing(&mut client);
    client.keys("She steers well");
    press_in(&mut client, "[role=dialog]", "Pat Doe");
    looks_for(&mut client, "pat");
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify(['Pat Doe'])"));
    for _ in 0..3 {
        client.press("Backspace");
    }
    client.until(&format!("({OFFERED}).includes({NOTHING:?})"));
    let offered = client.eval(OFFERED).to_string();
    assert!(!offered.contains("Review") && !offered.contains("Evidence"), "{offered}");
    picks(&mut client, "planner", PLANNER);
    assert_eq!(shown_as_about(&mut client), PLANNER);
    client.press("Escape");
    no_dialog(&mut client);

    capturing(&mut client);
    client.keys("Buy rope");
    press_in(&mut client, "[role=dialog]", "Pat Doe");
    looks_for(&mut client, "");
    client.until(&format!("({OFFERED}).includes({NOTHING:?})"));
    client.until(&format!(
        "[...document.querySelectorAll('[role=option]')].filter((at) => at.innerText.trim() === {NOTHING:?}).map((at) => at.click()).length === 1"
    ));
    client.until("document.querySelector('[role=listbox]') === null");
    press_in(&mut client, "[role=dialog]", CAPTURE);
    done(&mut client, "Captured");
    assert!(!s.read(&waiting(&s)[0]).contains("about:"), "{}", s.read(&waiting(&s)[0]));

    at(&mut client, &web, ROUTE);
    capturing(&mut client);
    client.keys("For the plan");
    client.press("Control+Enter");
    done(&mut client, "Captured");
    client.until("document.querySelector('[role=dialog]') === null");
    let heard = asked(&mut client, "For the plan");
    refused(
        &mut client,
        &s,
        &heard,
        &[
            (ROUTE, "resources/n-abc123.md"),
            (ROUTE, "resources/n-abc124.md"),
            (ROUTE, LOG),
            (ROUTE, "../outside.md"),
            (ROUTE, "projects/none.md"),
            ("For the plan", "   "),
            ("{", "{\"path\":\"projects/x.md\","),
        ],
    );
}

#[test]
fn ac147a_what_cannot_be_written_is_said_in_the_dialog_which_keeps_its_words() {
    let s = store();
    let (_web, mut client) = on(&s, ROUTE);
    let count = commits(&s);
    capturing(&mut client);
    let disabled = "[...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Capture').matches(':disabled, [aria-disabled=true]')";
    assert_eq!(client.eval(disabled), true, "nothing is written yet");
    client.press("Control+Enter");
    client.keys("Call the pilot");
    let lock = s.store().join(".git/index.lock");
    fs::write(&lock, "").expect("a lock");
    let before = state(&s);
    client.press("Control+Enter");
    client.until(&format!("{DIALOG}.innerText.includes('index.lock')"));
    client.until(&format!("{SAID}.includes('index.lock')"));
    assert_eq!(client.eval(&format!("{FIELD}.value")), "Call the pilot");
    assert_eq!(shown_as_about(&mut client), PLANNER);
    assert_eq!(state(&s), before);
    fs::remove_file(&lock).expect("a lock removed");
    client.eval(&format!("{FIELD}.focus()"));
    client.press("Control+Enter");
    done(&mut client, "Captured");
    no_dialog(&mut client);
    assert_eq!(commits(&s), count + 1);

    let before = state(&s);
    capturing(&mut client);
    client.keys("Call the pilot");
    client.press("Control+Enter");
    client.until(&format!("{DIALOG}.innerText.includes('the same capture in the same minute')"));
    assert_eq!(state(&s), before);

    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    let before = state(&s);
    client.eval(&format!("{FIELD}.focus()"));
    client.press("Control+Enter");
    client.until(&format!("{DIALOG}.innerText.includes('pinax encrypt --unlock')"));
    assert_eq!(client.eval(&format!("{FIELD}.value")), "Call the pilot");
    assert!(!client.text().contains(PLANNER), "nothing of a locked store stays: {}", client.text());
    assert_eq!(state(&s), before);
}

#[test]
fn ac147b_the_inbox_shows_each_capture_the_latest_first_with_when_and_the_page_it_is_about() {
    let s = with_judged();
    let (web, mut client) = on(&s, "");
    counts(&mut client, 0);
    let last_above = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].slice(0, 4).map((at) => at.pathname).join(' ')";
    assert_eq!(client.eval(last_above), "/ /lists/changed /lists/inbox /lists/goals");
    at(&mut client, &web, INBOX);
    client.offers("heading", NOTES);
    client.shows(NONE);
    captured(&s, "2026-01-02T10:00:00Z", &["--about", "route", "Three days old"]);
    captured(&s, "2026-01-04T19:12:00Z", &["Ask the sweep\n\n  about the *flue*"]);
    today(&s, &["--about", "n-abc123", "Of the evidence"]);
    captured(&s, "2026-01-05T08:41:00Z", &["--about", "n-abc124", "Of the review"]);
    captured(&s, "2026-01-05T08:42:00Z", &["--about", "pat", "Of Pat"]);
    s.write("raw/inbox/by-hand.md", "---\ncolour: blue\n---\nWritten *by hand*\n");
    s.write("raw/inbox/deeper/kept.md", "Not directly there\n");
    s.write("raw/inbox/notes.txt", "Not markdown\n");
    counts(&mut client, 6);
    client.lists(
        NOTES,
        &[
            &["Of Pat", "Captured today, 08:42", "Pat Doe", ADD, ELSE],
            &["Of the review", "Captured today, 08:41", WHERE, ADD, ELSE],
            &["Of the evidence", "Captured today, 08:40", WHERE, ADD, ELSE],
            &["Ask the sweep\n\n  about the *flue*", "Captured yesterday, 19:12", WHERE, ADD, ELSE],
            &["Three days old", "Captured 3 days ago", PLANNER, ADD, ELSE],
            &["---\ncolour: blue\n---\nWritten *by hand*", "It does not say when", WHERE, ADD, ELSE],
        ],
    );
    let drawn = format!("{ROW}('sweep').innerText.includes('Ask the sweep\\n\\n  about the *flue*')");
    assert_eq!(client.eval(&drawn), true, "its line breaks are kept");
    let told = client.traffic().into_iter().filter(|heard| heard.url.contains("inbox")).map(|heard| heard.body);
    let told: String = told.collect();
    assert!(!told.contains("n-abc12"), "what a review or evidence is about is not told: {told}");
    assert_eq!(client.eval("document.title"), NOTES);
    let current = "document.querySelector('[aria-label=\"Lists\"] [aria-current=page]').pathname";
    assert_eq!(client.eval(current), "/lists/inbox");
}

#[test]
fn ac147c_a_note_goes_into_the_history_of_the_page_picked_and_leaves_the_inbox_in_one_commit() {
    let s = store();
    let rope = today(&s, &["--about", "route", "--item", "dstask:42", "Buy   the rope,\n\n\tnine metres  of it"]);
    let sail = captured(&s, "2026-01-04T10:00:00Z", &["Mend the sail"]);
    saved(&s);
    s.write(LOG, &s.read(LOG).replacen("\n- ", "\n- 2026-01-04 — nobody committed this\n- ", 1));
    let (web, mut client) = on(&s, INBOX);
    let count = commits(&s);
    press_on(&mut client, "rope", ADD);
    done(&mut client, "Added to the history of “Route planner”");
    client.lists(NOTES, &[&["Mend the sail", "Captured yesterday, 10:00", WHERE, ADD, ELSE]]);
    counts(&mut client, 1);
    let entry = "- 2026-01-05 — [[route]]: Buy the rope, nine metres of it (dstask:42)";
    assert_eq!(entries(&s.read(LOG)), [entry]);
    assert_eq!(entries(&committed(&s, &format!("HEAD:{LOG}"))), [entry]);
    assert!(!committed(&s, &format!("HEAD:{LOG}")).contains("nobody committed"), "what nobody committed stays out");
    assert!(s.read(LOG).contains("nobody committed this"));
    assert_eq!((touched(&s), commits(&s)), (vec![LOG.to_owned(), rope.clone()], count + 1));
    assert_eq!(message(&s), "raw: 1 file, log");
    assert!(!is_there(&s, &rope) && !is_saved(&s, &rope));
    no_news(&mut client, "what the app writes is no news");

    let waits = format!("[...({ROW}('sail')?.querySelectorAll('button') ?? [])].find((at) => at.textContent.trim() === {ADD:?})?.matches(':disabled, [aria-disabled=true]')");
    assert_eq!(client.eval(&waits), true, "it waits for a page");
    press_on(&mut client, "sail", WHERE);
    picks(&mut client, "fleet", "The fleet");
    press_on(&mut client, "sail", ADD);
    done(&mut client, "Added to the history of “The fleet”");
    client.shows(NONE);
    counts(&mut client, 0);
    assert_eq!(entries(&s.read(LOG)), ["- 2026-01-05 — [[fleet]]: Mend the sail", entry]);
    assert!(!is_there(&s, &sail));
    at(&mut client, &web, FLEET);
    client.shows("History");
    client.shows("Mend the sail");
}

#[test]
fn ac147c_a_note_goes_to_no_review_or_evidence_and_not_when_it_or_the_log_is_not_what_was_shown() {
    let s = with_judged();
    let note = today(&s, &["--about", "route", "Buy the rope"]);
    let other = captured(&s, "2026-01-05T08:30:00Z", &["Mend the sail"]);
    saved(&s);
    let (_web, mut client) = on(&s, INBOX);
    press_on(&mut client, "sail", WHERE);
    looks_for(&mut client, "pat");
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify(['Pat Doe'])"));
    client.press("Escape");

    s.stage(LOG, &(s.read(LOG) + "- 2026-01-01 — a session's\n"));
    let before = state(&s);
    press_on(&mut client, "rope", ADD);
    stopped(&mut client, &["log.md", "is staged: a session is about to save it"]);
    assert_eq!(state(&s), before);
    s.pinax(&["commit", LOG]).ok();

    client.hold_answers("/api/*");
    press_on(&mut client, "rope", ADD);
    let text = s.read(&note);
    s.write(&note, &text.replace("rope", "chain"));
    let before = state(&s);
    client.let_answers_come();
    stopped(&mut client, &["was changed since it was shown"]);
    assert_eq!(state(&s), before, "a note is filed as it was shown, or not at all");
    client.shows("Buy the chain");
    press_on(&mut client, "chain", ADD);
    stopped(&mut client, &["was changed after it was saved", "git restore"]);
    assert_eq!(state(&s), before, "words in no commit are not taken away");
    s.write(&note, &text);

    client.shows("Buy the rope");
    press_on(&mut client, "rope", ADD);
    done(&mut client, "Added to the history of “Route planner”");
    let heard = asked(&mut client, ROUTE);
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    refused(
        &mut client,
        &s,
        &heard,
        &[
            (ROUTE, "resources/n-abc123.md"),
            (ROUTE, "resources/n-abc124.md"),
            (ROUTE, LOG),
            (ROUTE, "projects/none.md"),
            (note.as_str(), "raw/inbox/none.md"),
            (note.as_str(), "raw/other.md"),
            (note.as_str(), ROUTE),
            (note.as_str(), LOG),
            (note.as_str(), "../outside.md"),
            ("{", "{\"text\":\"mine\","),
        ],
    );
    fs::remove_file(s.store().join(&other)).expect("a note removed");
    client.gone("Mend the sail");
}

#[test]
fn ac147d_a_project_is_started_from_a_note_as_pinax_new_makes_it_and_opens() {
    let pages = [
        (ROUTE, work(PLANNER, "project", &[])),
        ("goals/sail.md", work("Sail far", "goal", &[])),
        ("areas/sea.md", work("The sea", "area", &[])),
        ("projects/voyage.md", work("The voyage", "initiative", &[])),
    ];
    let (s, twin) = (store_of(&pages), store_of(&pages));
    let note = today(&s, &["--item", "dstask:42", "Kaj für Østrand, zwei Wochen?\nAsk   Ines."]);
    saved(&s);
    let (web, mut client) = on(&s, INBOX);
    let count = commits(&s);
    starting(&mut client, "Kaj");
    client.shows("A new project");
    assert_eq!(client.eval("document.activeElement.value"), "Kaj für Østrand, zwei Wochen?", "its first line");
    press_in(&mut client, "[role=dialog]", "Nothing");
    looks_for(&mut client, "");
    client.until(&format!("JSON.stringify(({OFFERED}).toSorted()) === JSON.stringify(['Nothing', 'Sail far', 'The sea', 'The voyage'])"));
    picks(&mut client, "sail", "Sail far");
    client.fill(FIRST_STEP, " Ask \"Ines\": two people ");
    client.press("Enter");
    client.offers("heading", "Kaj für Østrand, zwei Wochen?");
    done(&mut client, "“Kaj für Østrand, zwei Wochen?” is started");
    let path = "projects/kaj-fur-ostrand-zwei-wochen.md";
    client.until(&format!("location.pathname === '/{path}'"));
    let new = ["new", "project", "kaj-fur-ostrand-zwei-wochen", "--title", "Kaj für Østrand, zwei Wochen?"];
    let fields = ["--status", "active", "--parent", "sail", "--next", "Ask \"Ines\": two people"];
    twin.pinax(&[&new[..], &fields].concat()).ok();
    assert_eq!(s.read(path), twin.read(path));
    assert_eq!(committed(&s, &format!("HEAD:{path}")), twin.read(path));
    let entry = "- 2026-01-05 — [[kaj-fur-ostrand-zwei-wochen]]: started from: Kaj für Østrand, zwei Wochen? Ask Ines.";
    assert_eq!(entries(&committed(&s, &format!("HEAD:{LOG}"))), [entry]);
    assert_eq!(entries(&s.read(LOG)), [entry]);
    assert_eq!((touched(&s), commits(&s)), (vec![LOG.to_owned(), path.to_owned(), note.clone()], count + 1));
    assert_eq!(message(&s), "projects: 1 file; raw: 1 file, log");
    assert!(!is_there(&s, &note));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    client.shows("started from: Kaj für Østrand");
    counts(&mut client, 0);
    client.follow("Pinax");
    client.shows(TODAY);
    no_news(&mut client, "a page the app made is no news");
    at(&mut client, &web, INBOX);
    client.shows(NONE);
}

#[test]
fn ac147d_the_name_of_the_page_comes_from_what_was_typed_and_never_from_one_that_is_taken() {
    let long = "The harbour master of Östersund wants a berth for every ship that waits longer than a day";
    let s = store_of(&[(ROUTE, work(PLANNER, "project", &[])), ("areas/the-pier.md", work("A pier", "area", &[]))]);
    let names = [
        ("The pier", "the-pier-2"),
        ("¡The PIER!", "the-pier-3"),
        (long, "the-harbour-master-of-ostersund-wants-a-berth-for-every-ship"),
        ("桟橋?!", "project"),
    ];
    for (nth, _) in names.iter().enumerate() {
        captured(&s, &format!("2026-01-05T08:{nth:02}:00Z"), &[&format!("Note number {nth}")]);
    }
    saved(&s);
    let (web, mut client) = on(&s, INBOX);
    for (nth, (title, slug)) in names.iter().enumerate() {
        started(&mut client, &format!("Note number {nth}"), title);
        client.until(&format!("location.pathname === '/projects/{slug}.md'"));
        let text = s.read(&format!("projects/{slug}.md"));
        assert!(text.contains(&format!("\n# {}\n", title.trim())), "{text}");
        assert!(text.contains("\nstatus: active\n") && !text.contains("\nnext:") && !text.contains("\nparent:"), "{text}");
        at(&mut client, &web, INBOX);
    }
}

#[test]
fn ac147d_a_project_needs_a_name_and_is_under_nothing_but_a_goal_an_initiative_or_an_area() {
    let s = store_of(&[(ROUTE, work(PLANNER, "project", &[])), ("goals/sail.md", work("Sail far", "goal", &[]))]);
    today(&s, &["Hoist the flag"]);
    saved(&s);
    let (_web, mut client) = on(&s, INBOX);
    let before = state(&s);
    starting(&mut client, "flag");
    client.fill(CALLED, "   ");
    let disabled = "[...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Start it').matches(':disabled, [aria-disabled=true]')";
    client.until(disabled);
    client.press("Enter");
    client.fill(CALLED, "The flag");
    press_in(&mut client, "[role=dialog]", "Nothing");
    picks(&mut client, "sail", "Sail far");
    assert_eq!(state(&s), before);
    client.choose("button", START_IT);
    done(&mut client, "“The flag” is started");
    let heard = asked(&mut client, "goals/sail.md");
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    refused(
        &mut client,
        &s,
        &heard,
        &[
            ("goals/sail.md", ROUTE),
            ("goals/sail.md", LOG),
            ("goals/sail.md", "goals/none.md"),
            ("The flag", "  "),
            ("The flag", "The flag\\nowner: you"),
        ],
    );
}

#[test]
fn ac147d_ac147e_a_note_is_taken_off_and_comes_back_byte_for_byte() {
    let s = store();
    let note = today(&s, &["--about", "route", "Buy the rope"]);
    saved(&s);
    let text = s.read(&note);
    let log = s.read(LOG);
    let (_web, mut client) = on(&s, INBOX);
    let count = commits(&s);
    otherwise(&mut client, "rope", TAKE_OFF);
    done(&mut client, "Taken off the Inbox");
    client.shows(NONE);
    assert!(!is_there(&s, &note));
    assert_eq!((touched(&s), message(&s), commits(&s)), (vec![note.clone()], "raw: 1 file".to_owned(), count + 1));
    client.eval("document.activeElement.blur()");
    client.press("Control+z");
    done(&mut client, "Undone");
    client.lists(NOTES, &[&["Buy the rope", "Captured today, 08:40", PLANNER, ADD, ELSE]]);
    assert_eq!((s.read(&note), committed(&s, &format!("HEAD:{note}"))), (text.clone(), text));
    assert_eq!((touched(&s), commits(&s)), (vec![note], count + 2));
    assert_eq!(s.read(LOG), log);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac147e_undo_takes_out_the_entry_and_the_page_it_made_and_puts_the_note_back_in_one_commit() {
    let s = store();
    let note = today(&s, &["--about", "route", "Buy the rope"]);
    saved(&s);
    s.write(LOG, &s.read(LOG).replacen("\n- ", "\n- 2026-01-04 — nobody committed this\n- ", 1));
    let first = |s: &Sandbox| {
        (s.read(LOG), committed(s, &format!("HEAD:{LOG}")), s.read(&note), committed(s, &format!("HEAD:{note}")), s.read("index.md"))
    };
    let was = first(&s);
    let (_web, mut client) = on(&s, INBOX);
    let count = commits(&s);
    press_on(&mut client, "rope", ADD);
    done(&mut client, "Added to the history");
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    client.shows("Buy the rope");
    assert_eq!((first(&s), commits(&s)), (was.clone(), count + 2));
    assert_eq!(touched(&s), [LOG.to_owned(), note.clone()]);
    no_news(&mut client, "neither is its undo");

    started(&mut client, "rope", "The rope");
    assert!(is_saved(&s, "projects/the-rope.md"));
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    client.until("location.pathname === '/lists/inbox'");
    client.shows("Buy the rope");
    assert_eq!((first(&s), commits(&s)), (was, count + 4));
    assert!(!is_there(&s, "projects/the-rope.md") && !is_saved(&s, "projects/the-rope.md"));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, format!(" M {LOG}\n"));
    counts(&mut client, 1);

    client.follow("Pinax");
    client.shows(TODAY);
    capturing(&mut client);
    client.keys("Call the pilot");
    client.press("Control+Enter");
    done(&mut client, "Captured");
    assert_eq!(waiting(&s).len(), 2);
    client.choose("button", UNDO);
    done(&mut client, "Undone");
    assert_eq!((waiting(&s), touched(&s).len(), commits(&s)), (vec![note], 1, count + 6));
}

type Since = fn(&Sandbox, &str);

#[test]
fn ac147e_undo_is_refused_whole_when_the_entry_or_the_page_changed_or_the_page_is_linked_to() {
    const ROPE: &str = "projects/the-rope.md";
    let cases: [(&str, Since, &str); 7] = [
        ("the entry is rewritten", |s, _| s.write(LOG, &s.read(LOG).replace("started from: Buy", "Buy")), "changed since"),
        ("the page is written on", |s, _| s.write(ROPE, &(s.read(ROPE) + "\nMore.\n")), "changed since"),
        ("what was written on it is saved", |s, _| {
            s.write(ROPE, &s.read(ROPE).replace("status: active", "status: blocked"));
            s.pinax(&["commit", ROPE]).ok();
        }, "changed since"),
        ("the page is gone", |s, _| fs::remove_file(s.store().join(ROPE)).expect("a page removed"), "changed since"),
        ("a page links to it", |s, _| s.write(ROUTE, &(s.read(ROUTE) + "\nSee [[the-rope]].\n")), "is linked to by now"),
        ("another entry names it", |s, _| drop(s.pinax(&["log", "[[the-rope]]: cut"]).ok()), "is linked to by now"),
        ("a note is about it", |s, _| drop(today(s, &["--about", "the-rope", "Is it long enough?"])), "is linked to by now"),
    ];
    let s = store();
    for (nth, _) in cases.iter().enumerate() {
        captured(&s, &format!("2026-01-05T08:{nth:02}:00Z"), &[&format!("Buy rope number {nth}")]);
    }
    saved(&s);
    let start = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let (web, mut client) = on(&s, INBOX);
    for (nth, (what, since, says)) in cases.into_iter().enumerate() {
        started(&mut client, &format!("number {nth}"), "The rope");
        done(&mut client, "“The rope” is started");
        since(&s, ROPE);
        let before = state(&s);
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes({says:?})"));
        answers(&mut client, says);
        assert_eq!(state(&s), before, "{what}");
        s.git(&["reset", "-q", "--hard", start.trim()]).ok();
        s.git(&["clean", "-qfd"]).ok();
        at(&mut client, &web, INBOX);
    }
    let gone = today(&s, &["--about", "route", "Buy the oars"]);
    saved(&s);
    client.shows("Buy the oars");
    press_on(&mut client, "oars", ADD);
    done(&mut client, "Added to the history of “Route planner”");
    s.write(LOG, &s.read(LOG).replace("Buy the oars", "Bought the oars"));
    let before = state(&s);
    client.choose("button", UNDO);
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);
    assert!(!is_there(&s, &gone));
}

#[test]
fn ac147f_a_note_nobody_committed_is_committed_by_itself_before_anything_is_done_with_it() {
    let s = store();
    let (_web, mut client) = on(&s, INBOX);
    let does: [(&str, &str, usize); 3] = [("Buy the rope", ADD, 2), ("Mend the sail", TAKE_OFF, 1), ("Paint the hull", START, 3)];
    for (nth, (words, how, files)) in does.into_iter().enumerate() {
        let note = captured(&s, &format!("2026-01-05T08:{nth:02}:00Z"), &["--about", "route", words]);
        let text = s.read(&note);
        assert!(!is_saved(&s, &note));
        client.shows(words);
        let count = commits(&s);
        match how {
            ADD => press_on(&mut client, words, ADD),
            TAKE_OFF => otherwise(&mut client, words, TAKE_OFF),
            _ => started(&mut client, words, words),
        }
        client.offers("button", UNDO);
        client.until(&format!("!{SAID}.includes('Undone')"));
        assert_eq!((commits(&s), touched(&s).len()), (count + 2, files), "{how}");
        assert!(!is_there(&s, &note) && !is_saved(&s, &note), "{how}");
        let first = s.git(&["show", "--name-only", "--format=%s", "HEAD~1"]).ok().stdout;
        assert_eq!(first, format!("raw: 1 file\n\n{note}\n"), "{how}: it is committed first, alone");
        assert_eq!(committed(&s, &format!("HEAD~1:{note}")), text, "{how}");
        client.choose("button", UNDO);
        done(&mut client, "Undone");
        assert_eq!((s.read(&note), committed(&s, &format!("HEAD:{note}"))), (text.clone(), text), "{how}");
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "{how}");
        client.shows(words);
    }
    let note = today(&s, &["Caulk the deck"]);
    s.git(&["add", &note]).ok();
    client.shows("Caulk the deck");
    let before = state(&s);
    otherwise(&mut client, "Caulk", TAKE_OFF);
    stopped(&mut client, &["is staged: a session is about to save it"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac147f_a_note_nobody_committed_stays_so_when_what_is_done_with_it_is_stopped() {
    let s = store();
    let (_web, mut client) = on(&s, INBOX);
    today(&s, &["--about", "route", "Buy the rope"]);
    client.shows("Buy the rope");
    s.stage(LOG, &(s.read(LOG) + "- 2026-01-01 — a session's\n"));
    let before = state(&s);
    press_on(&mut client, "rope", ADD);
    stopped(&mut client, &["is staged: a session is about to save it"]);
    assert_eq!(state(&s), before, "added to a history");
    starting(&mut client, "rope");
    client.choose("button", START_IT);
    client.until(&format!("{DIALOG}.innerText.includes('is staged: a session is about to save it')"));
    assert_eq!(client.eval(&format!("{DIALOG}.querySelector('input').value")), "Buy the rope", "the dialog keeps its words");
    assert_eq!(state(&s), before, "started as a project");
    client.press("Escape");
    no_dialog(&mut client);
    fs::remove_file(s.hooks_dir().join("pre-commit")).expect("a hook removed");
    let before = state(&s);
    otherwise(&mut client, "rope", TAKE_OFF);
    stopped(&mut client, &["commit gate not installed", "pinax hooks --install"]);
    assert_eq!(state(&s), before, "taken off");
}

#[test]
fn ac147c_ac147d_ac147e_what_is_no_well_formed_capture_is_filed_as_it_is_and_comes_back_byte_for_byte() {
    let s = store();
    let odd = [
        ("raw/inbox/by-hand.md", "---\r\ncolour: blue\r\n---\r\nWritten  by hand", "--- colour: blue --- Written by hand", "colour: blue"),
        ("raw/inbox/2026-01-03-1015-e-00000001.md", "\n\tNo head at all\n\n\n", "No head at all", "No head at all"),
    ];
    for (path, text, ..) in odd {
        s.write(path, text);
    }
    let (web, mut client) = on(&s, INBOX);
    client.shows("Written  by hand");
    s.write("index.md", "An index of an earlier day\n");
    s.git(&["add", "index.md"]).ok();
    s.git(&["commit", "-q", "--no-verify", "-m", "store: past the hooks"]).ok();
    let before = state(&s);
    otherwise(&mut client, "by hand", TAKE_OFF);
    stopped(&mut client, &["not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md"]);
    assert_eq!(state(&s), before, "the gate lets no such file into the history, so its words are kept");
    saved(&s);
    for (path, text, entry, title) in odd {
        let words = text.split_whitespace().last().expect("a word");
        let back = |client: &mut Client, how: &str| {
            assert!(!is_there(&s, path) && !is_saved(&s, path), "{path}, {how}");
            client.choose("button", UNDO);
            done(client, "Undone");
            assert_eq!(s.git_bytes(&["show", "--textconv", &format!("HEAD:{path}")]), text.as_bytes(), "{path}, {how}");
            assert_eq!(s.tree()[path], text.as_bytes(), "{path}, {how}");
            assert_eq!(entries(&s.read(LOG)), Vec::<&str>::new(), "{path}, {how}");
            assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "{path}, {how}");
        };
        press_on(&mut client, words, WHERE);
        picks(&mut client, "planner", PLANNER);
        press_on(&mut client, words, ADD);
        done(&mut client, "Added to the history of “Route planner”");
        assert_eq!(entries(&s.read(LOG)), [format!("- 2026-01-05 — [[route]]: {entry}")]);
        back(&mut client, "added to a history");
        client.shows(words);
        otherwise(&mut client, words, TAKE_OFF);
        done(&mut client, "Taken off the Inbox");
        back(&mut client, "taken off");
        client.shows(words);
        starting(&mut client, words);
        assert_eq!(client.eval("document.activeElement.value"), title);
        client.choose("button", START_IT);
        client.offers("heading", title);
        assert!(s.read(LOG).contains(&format!("]]: started from: {entry}\n")), "{}", s.read(LOG));
        back(&mut client, "started as a project");
        at(&mut client, &web, INBOX);
    }
}

#[test]
fn ac147a_a_capture_is_not_undone_when_its_words_changed_or_it_left_the_inbox_since() {
    let s = store();
    let (_web, mut client) = on(&s, ROUTE);
    type Since = fn(&Sandbox, &str);
    let cases: [(&str, Since); 2] = [
        ("Buy the rope", |s, note| s.write(note, &(s.read(note) + "Nine metres.\n"))),
        ("Mend the sail", |s, note| {
            s.git(&["rm", "-q", note]).ok();
            s.commit_past_hooks("raw: 1 file");
        }),
    ];
    for (words, since) in cases {
        capturing(&mut client);
        client.keys(words);
        client.press("Control+Enter");
        client.until(&format!("{DIALOG} === null"));
        done(&mut client, "Captured");
        since(&s, &touched(&s)[0]);
        let before = state(&s);
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes('changed since')"));
        stopped(&mut client, &["changed since"]);
        assert_eq!(state(&s), before, "{words}");
    }
}

#[test]
fn ac147a_ac147b_ac147c_a_page_whose_name_another_shares_is_named_by_its_path() {
    let s = store_of(&[
        (ROUTE, work(PLANNER, "project", &[])),
        ("projects/pier.md", work("Build the pier", "project", &[])),
        ("areas/pier.md", work("The pier's upkeep", "area", &[])),
    ]);
    let (web, mut client) = on(&s, "areas/pier.md");
    capturing(&mut client);
    client.keys("Oil the winch");
    client.press("Control+Enter");
    done(&mut client, "Captured");
    let note = waiting(&s).remove(0);
    assert!(s.read(&note).contains("\nabout: \"[[areas/pier]]\"\n"), "{}", s.read(&note));
    for (stamp, page, words) in [("08:30", "fleet", "Of one of two"), ("08:20", "gone", "Of a page that is gone")] {
        s.write(&format!("projects/{page}.md"), &work("One of these", "project", &[]));
        captured(&s, &format!("2026-01-05T{stamp}:00Z"), &["--about", page, words]);
    }
    s.write("areas/fleet.md", &work("The fleet's upkeep", "area", &[]));
    fs::remove_file(s.store().join("projects/gone.md")).expect("a page removed");
    at(&mut client, &web, INBOX);
    client.lists(
        NOTES,
        &[
            &["Oil the winch", "Captured today, 09:00", "The pier's upkeep", ADD, ELSE],
            &["Of one of two", "Captured today, 08:30", WHERE, ADD, ELSE],
            &["Of a page that is gone", "Captured today, 08:20", WHERE, ADD, ELSE],
        ],
    );
    press_on(&mut client, "winch", ADD);
    done(&mut client, "Added to the history of “The pier's upkeep”");
    assert_eq!(entries(&s.read(LOG)), ["- 2026-01-05 — [[areas/pier]]: Oil the winch"]);
}

#[track_caller]
fn tab_to(client: &mut Client, js: &str) {
    for _ in 0..80 {
        if client.eval(js) == true {
            return;
        }
        client.press("Tab");
    }
    panic!("the keyboard does not come to {js}: {}", client.text());
}

#[track_caller]
fn focus_is_on_the_note(client: &mut Client, words: &str) {
    client.until(&format!("{ROW}({words:?})?.contains(document.activeElement)"));
}

const FOCUSED: &str = "document.activeElement?.textContent?.trim()";

#[test]
fn ac147g_by_keyboard_alone_notes_are_captured_and_filed_and_the_focus_goes_to_the_next() {
    let s = store();
    s.write("goals/sail.md", &work("Sail far", "goal", &[]));
    for (at, words) in [("08:40", "Buy the rope"), ("08:30", "Mend the sail"), ("08:20", "Paint the hull"), ("08:10", "Call Ann")] {
        captured(&s, &format!("2026-01-05T{at}:00Z"), &["--about", "route", words]);
    }
    saved(&s);
    let (_web, mut client) = on(&s, INBOX);
    let in_the_note = |words: &str, button: &str| format!("{ROW}({words:?})?.contains(document.activeElement) && {FOCUSED} === {button:?}");
    tab_to(&mut client, &in_the_note("sail", ADD));
    client.press("Enter");
    done(&mut client, "Added to the history");
    client.gone("Mend the sail");
    focus_is_on_the_note(&mut client, "hull");
    tab_to(&mut client, &in_the_note("Ann", ELSE));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === {START:?}"));
    client.eval("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
    client.press("ArrowDown");
    client.until(&format!("{FOCUSED} === {TAKE_OFF:?}"));
    client.press("Enter");
    client.gone("Call Ann");
    focus_is_on_the_note(&mut client, "hull");
    tab_to(&mut client, &format!("{FOCUSED} === {UNDO:?}"));
    client.press("Enter");
    client.shows("Call Ann");
    focus_is_on_the_note(&mut client, "Ann");

    client.eval("document.querySelector('nav[aria-label=\"Home\"] a').focus()");
    capturing(&mut client);
    client.keys("Ask the pilot");
    client.press("Tab");
    client.until(&format!("{FOCUSED} === {NOTHING:?}"));
    client.press("Enter");
    looks_for(&mut client, "fleet");
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify(['The fleet'])"));
    client.press("ArrowDown");
    client.press("Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&format!("{FOCUSED} === 'The fleet'"));
    tab_to(&mut client, &format!("{FOCUSED} === {CAPTURE:?} && document.activeElement.closest('[role=dialog]') !== null"));
    client.press("Enter");
    done(&mut client, "Captured");
    no_dialog(&mut client);
    client.until("document.activeElement === document.querySelector('nav[aria-label=\"Home\"] a')");

    tab_to(&mut client, &in_the_note("pilot", "The fleet"));
    client.press("Enter");
    looks_for(&mut client, "planner");
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify([{PLANNER:?}])"));
    client.press("ArrowDown");
    client.press("Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&in_the_note("pilot", PLANNER));
    tab_to(&mut client, &in_the_note("pilot", ELSE));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === {START:?}"));
    client.eval("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
    client.press("Enter");
    client.until("document.activeElement.matches('[role=dialog] input')");
    client.press("Tab");
    client.until(&format!("{FOCUSED} === 'Nothing'"));
    client.press("Enter");
    looks_for(&mut client, "sail");
    client.until(&format!("JSON.stringify({OFFERED}) === JSON.stringify(['Sail far'])"));
    client.press("ArrowDown");
    client.press("Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&format!("{FOCUSED} === 'Sail far'"));
    client.press("Tab");
    client.keys("Send a letter");
    client.press("Enter");
    client.offers("heading", "Ask the pilot");
    let made = s.read("projects/ask-the-pilot.md");
    assert!(made.contains("\nnext: Send a letter\n") && made.contains("\nparent: \"[[sail]]\"\n"), "{made}");
    tab_to(&mut client, "document.activeElement.pathname === '/lists/inbox'");
    client.press("Enter");
    client.shows("Buy the rope");

    for (words, next) in [("rope", "hull"), ("hull", "Ann")] {
        tab_to(&mut client, &in_the_note(words, ADD));
        client.press("Enter");
        client.until(&format!("!{ROW}({words:?})"));
        focus_is_on_the_note(&mut client, next);
    }
    tab_to(&mut client, &in_the_note("Ann", ADD));
    client.press("Enter");
    client.shows(NONE);
    client.until("document.activeElement.tagName === 'H1'");
}

#[track_caller]
fn reads_well(client: &mut Client, what: &str, scheme: &str) {
    for width in [1440, 760] {
        client.resize(width, 900);
        client.until("document.getAnimations().every((at) => at.playState !== 'running' || !(at.timeline instanceof DocumentTimeline)
            || !at.effect.target.checkVisibility({ visibilityProperty: true }))");
        let audit = client.audit();
        assert_eq!(undecided(&audit), json!([]), "{what}, in {scheme} at {width}");
        assert_eq!(broken(&audit), json!([]), "{what}, in {scheme} at {width}");
        let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
        assert_eq!(client.eval(overflow), 0, "{what}, in {scheme} at {width}");
        let read_out = "[...document.querySelectorAll('live-region')].every((at) => at.getBoundingClientRect().height <= 1)";
        assert_eq!(client.eval(read_out), true, "{what}, in {scheme} at {width}: what is read out alone is not shown");
    }
}

#[test]
fn ac147g_no_wcag_violation_in_light_or_dark_wide_or_at_760_pixels_with_the_dialogs_open() {
    let s = store();
    today(&s, &["--about", "route", &format!("Buy the rope {}", "o".repeat(200))]);
    captured(&s, "2026-01-04T10:00:00Z", &["Mend the sail"]);
    saved(&s);
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows(TODAY);
        at(&mut client, &web, INBOX);
        client.shows("Mend the sail");
        reads_well(&mut client, "the Inbox", scheme);
        press_on(&mut client, "sail", WHERE);
        looks_for(&mut client, "");
        client.until(&format!("({OFFERED}).length > 0"));
        reads_well(&mut client, "the pages to pick from", scheme);
        client.press("Escape");
        client.until("document.querySelector('[role=listbox]') === null");
        starting(&mut client, "sail");
        reads_well(&mut client, "the project's dialog", scheme);
        client.press("Escape");
        no_dialog(&mut client);
        capturing(&mut client);
        reads_well(&mut client, "the capture's dialog", scheme);
        fs::write(s.store().join(".git/index.lock"), "").expect("a lock");
        client.keys("Call Ann");
        client.press("Control+Enter");
        client.until(&format!("{DIALOG}.innerText.includes('index.lock')"));
        reads_well(&mut client, "why it was not captured", scheme);
        fs::remove_file(s.store().join(".git/index.lock")).expect("a lock removed");
        client.press("Escape");
        no_dialog(&mut client);
        otherwise(&mut client, "sail", TAKE_OFF);
        client.shows("Taken off the Inbox");
        reads_well(&mut client, "a green line", scheme);
        client.choose("button", UNDO);
        client.shows("Mend the sail");
        assert!(said(&mut client).contains("Undone"));
    }
}
