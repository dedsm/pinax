use std::fs;

use pinax_spec::changing::{FOCUSED, SAID, UNDO, commits, done, press_in, said, state, stopped, tab_to};
use pinax_spec::inbox::{LOG, ROUTE, captured, is_there, of_today, saved, store, store_of, work};
use pinax_spec::reading::{SHAPES, reads_well};
use pinax_spec::walking::step;
use pinax_spec::{Client, Sandbox, Serving, meeting_page, series_page};
use serde_json::Value;

const TODAY: &str = "Monday 5 January";

const PLANNER: &str = "Route planner";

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

const HARBOUR: &str = "Ask the harbour:\n\n  - which pier?  \n";

const KAJ: &str = "Kaj für Østrand, zwei Wochen?";

const KAJ_S: &str = "projects/kaj-fur-ostrand-zwei-wochen.md";

const DIALOG: &str = "document.querySelector('[role=dialog]')";

const FIELD: &str = "document.querySelector('[role=dialog] textarea')";

const HOME: &str = "document.querySelector('nav[aria-label=\"Home\"] a')";

const SESSION: &str = "document.querySelector('[aria-label=\"Agent sessions\"]')";

fn waiting(s: &Sandbox) -> Vec<String> {
    s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).collect()
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.until("document.querySelector('h1') !== null");
    client.shows("Your work");
}

#[track_caller]
fn no_dialog(client: &mut Client) {
    client.until("document.querySelector('[role=dialog], [role=menu]') === null");
}

#[track_caller]
fn escaped(client: &mut Client) {
    client.press("Escape");
    no_dialog(client);
}

#[track_caller]
fn capturing(client: &mut Client, about: &str) {
    client.press("n");
    client.until(&format!("{FIELD} !== null && document.activeElement === {FIELD}"));
    is_about(client, about);
}

#[track_caller]
fn capturing_by_its_button(client: &mut Client, about: &str) {
    client.choose("button", CAPTURE);
    client.until(&format!("{FIELD} !== null && document.activeElement === {FIELD}"));
    is_about(client, about);
}

#[track_caller]
fn is_about(client: &mut Client, about: &str) {
    let words = "[...document.querySelectorAll('[role=dialog] button[aria-haspopup]')].map((at) => at.textContent.trim()).join(' / ')";
    assert_eq!(client.eval(words), about, "what it is about");
}

#[track_caller]
fn is_disabled(client: &mut Client, button: &str) {
    client.until(&format!(
        "[...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === {button:?}).matches(':disabled, [aria-disabled=true]')"
    ));
}

const OFFERED: &str = "[...document.querySelectorAll('[role=option]')].filter((at) => at.checkVisibility()).map((at) => at.innerText.split('\\n')[0].trim())";

#[track_caller]
fn looks_for(client: &mut Client, words: &str) {
    client.until("document.activeElement.matches('input') && document.querySelector('[role=listbox]') !== null");
    client.keys(words);
}

#[track_caller]
fn is_offered(client: &mut Client, titles: &[&str]) {
    client.until(&format!("JSON.stringify(({OFFERED}).toSorted()) === JSON.stringify({titles:?})"));
}

#[track_caller]
fn takes(client: &mut Client, title: &str) {
    client.until(&format!(
        "[...document.querySelectorAll('[role=option]')].filter((at) => at.innerText.split('\\n')[0].trim() === {title:?}).map((at) => at.click()).length === 1"
    ));
    client.until("document.querySelector('[role=listbox]') === null");
}

#[track_caller]
fn picks(client: &mut Client, words: &str, title: &str) {
    looks_for(client, words);
    is_offered(client, &[title]);
    takes(client, title);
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
fn undone(client: &mut Client) {
    client.choose("button", UNDO);
    done(client, "Undone");
}

#[track_caller]
fn counts(client: &mut Client, notes: usize) {
    let entry = if notes == 0 { NOTES.to_owned() } else { format!("{NOTES} {notes}") };
    client.until(&format!(
        "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/inbox')
            ?.innerText.split(/\\s+/).filter(Boolean).join(' ') === {entry:?}"
    ));
}

#[track_caller]
fn no_news(client: &mut Client) {
    let news = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed').innerText.trim()";
    assert_eq!(client.eval(news), "What changed", "what the app writes is no news");
}

#[track_caller]
fn focus_is_on_the_note(client: &mut Client, words: &str) {
    client.until(&format!("{ROW}({words:?})?.contains(document.activeElement)"));
}

fn in_the_note(words: &str, button: &str) -> String {
    format!("{ROW}({words:?})?.contains(document.activeElement) && {FOCUSED} === {button:?}")
}

#[track_caller]
fn menu_of_the_note(client: &mut Client, words: &str) {
    tab_to(client, &in_the_note(words, ELSE));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === {START:?}"));
    client.eval("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
}

#[track_caller]
fn picks_by_keyboard(client: &mut Client, words: &str, title: &str) {
    client.press("Enter");
    looks_for(client, words);
    is_offered(client, &[title]);
    client.press("ArrowDown");
    client.press("Enter");
    client.until("document.querySelector('[role=listbox]') === null");
    client.until(&format!("{FOCUSED} === {title:?}"));
}

#[test]
fn ac147a_ac147e_a_note_is_captured_by_the_key_and_by_the_button_and_undone_from_its_line() {
    let s = store();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "the day, with nothing captured", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(TODAY);
        counts(client, 0);
        let above = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].slice(0, 4).map((at) => at.pathname).join(' ')";
        assert_eq!(client.eval(above), "/ /lists/changed /lists/inbox /lists/goals");
    });
    step(client, "the key opens the dialog, about nothing on a screen that is no page", |client| {
        capturing(client, NOTHING);
        client.shows("Ctrl and Enter captures it. You can say where it belongs later, in the Inbox.");
        let before = state(&s);
        is_disabled(client, CAPTURE);
        client.press("Control+Enter");
        escaped(client);
        assert_eq!(state(&s), before, "nothing was written, so nothing is captured");
    });
    step(client, "the key opens nothing while a box is open or with another key held", |client| {
        client.press("/");
        client.until("document.activeElement.matches('[role=dialog] input')");
        client.keys("n");
        client.until("document.querySelector('[role=dialog] input').value === 'n'");
        assert_eq!(client.eval(FIELD), Value::Null, "it is typed");
        client.eval("document.activeElement.blur()");
        client.press("n");
        client.eval("new Promise(requestAnimationFrame)");
        assert_eq!(client.eval(FIELD), Value::Null, "a box is open, wherever the focus is");
        escaped(client);
        for key in ["Control+Shift+n", "Alt+n"] {
            client.press(key);
            assert_eq!(client.eval(DIALOG), Value::Null, "{key}");
        }
    });
    step(client, "the Inbox, with nothing in it", |client| {
        client.follow(NOTES);
        client.offers("heading", NOTES);
        client.shows(NONE);
        capturing(client, NOTHING);
        escaped(client);
    });
    step(client, "a page that takes no note, and a list, are not what it is about", |client| {
        for path in ["resources/n-abc123.md", "lists/projects"] {
            at(client, &web, path);
            capturing(client, NOTHING);
            escaped(client);
        }
    });
    step(client, "the button of a page opens the dialog about it, and Ctrl and Enter captures", |client| {
        client.follow(PLANNER);
        client.offers("heading", PLANNER);
        capturing_by_its_button(client, PLANNER);
        reads_well(client, "the capture's dialog", shape);
        client.fill(WHAT, HARBOUR);
        let lock = s.store().join(".git/index.lock");
        fs::write(&lock, "").expect("a lock");
        client.press("Control+Enter");
        client.until(&format!("{DIALOG}.innerText.includes('index.lock')"));
        reads_well(client, "why it was not captured", shape);
        fs::remove_file(&lock).expect("the lock another program left");
        client.eval(&format!("{FIELD}.focus()"));
        client.press("Control+Enter");
        done(client, "Captured");
        no_dialog(client);
        let text = s.read(&waiting(&s)[0]);
        assert!(text.contains("\nabout: \"[[route]]\"\n") && text.contains("\nAsk the harbour:\n\n  - which pier?"), "{text}");
        assert_eq!(client.eval("location.pathname"), format!("/{ROUTE}"), "the person is where they were");
        client.offers("button", "Show the Inbox");
        counts(client, 1);
        no_news(client);
    });
    step(client, "the page it is about is picked, or none, and its button captures", |client| {
        at(client, &web, "resources/pat.md");
        capturing(client, "Pat Doe");
        client.keys("nine n");
        assert_eq!(client.eval(&format!("{FIELD}.value")), "nine n", "the key itself is not typed");
        press_in(client, "[role=dialog]", "Pat Doe");
        looks_for(client, "pat");
        is_offered(client, &["Pat Doe"]);
        for _ in 0..3 {
            client.press("Backspace");
        }
        is_offered(client, &[NOTHING, "Pat Doe", PLANNER, "Sail far", "The fleet", "The sea", "The voyage"]);
        client.keys("planner");
        is_offered(client, &[PLANNER]);
        takes(client, PLANNER);
        is_about(client, PLANNER);
        press_in(client, "[role=dialog]", PLANNER);
        looks_for(client, "");
        takes(client, NOTHING);
        is_about(client, NOTHING);
        press_in(client, "[role=dialog]", CAPTURE);
        done(client, "Captured");
        no_dialog(client);
        let mine = waiting(&s).into_iter().map(|path| s.read(&path)).find(|text| text.contains("nine n"));
        assert!(!mine.expect("the note").contains("about:"));
        counts(client, 2);
    });
    step(client, "a capture is undone from its line", |client| {
        undone(client);
        assert_eq!(waiting(&s).len(), 1);
        counts(client, 1);
    });
    step(client, "the line of a capture shows the Inbox", |client| {
        capturing(client, "Pat Doe");
        client.keys("Shown from its line");
        client.press("Control+Enter");
        done(client, "Captured");
        client.choose("button", "Show the Inbox");
        client.until("location.pathname === '/lists/inbox'");
        client.shows("Shown from its line");
        counts(client, 2);
    });
}

#[test]
fn ac147b_ac147c_ac147d_ac147e_notes_are_shown_and_each_is_filed_by_mouse_and_undone() {
    let s = store();
    let of_pat = format!("Of Pat {}", "o".repeat(200));
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "the day", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(TODAY);
    });
    step(client, "each note as it was written, the latest first, with when and the page it is about", |client| {
        client.follow(NOTES);
        client.offers("heading", NOTES);
        client.shows(NONE);
        captured(&s, "2026-01-05T08:43", &["--about", "route", HARBOUR]);
        captured(&s, "2026-01-02T10:00", &["--about", "route", "Three days old"]);
        captured(&s, "2026-01-04T19:12", &["Ask the sweep\n\n  about the *flue*"]);
        captured(&s, "2026-01-05T08:40", &["--about", "n-abc123", "Of the evidence"]);
        captured(&s, "2026-01-05T08:41", &["--about", "n-abc124", &format!("{KAJ}\nAsk   Ines.")]);
        captured(&s, "2026-01-05T08:42", &["--about", "pat", &of_pat]);
        s.write("raw/inbox/by-hand.md", "---\ncolour: blue\n---\nWritten *by hand*\n");
        s.write("raw/inbox/deeper/kept.md", "Not directly there\n");
        s.write("raw/inbox/notes.txt", "Not markdown\n");
        counts(client, 7);
        client.lists(
            NOTES,
            &[
                &["Ask the harbour:\n\n  - which pier?", "Captured today, 08:43", PLANNER, ADD, ELSE],
                &[&of_pat, "Captured today, 08:42", "Pat Doe", ADD, ELSE],
                &[&format!("{KAJ}\nAsk   Ines."), "Captured today, 08:41", WHERE, ADD, ELSE],
                &["Of the evidence", "Captured today, 08:40", WHERE, ADD, ELSE],
                &["Ask the sweep\n\n  about the *flue*", "Captured yesterday, 19:12", WHERE, ADD, ELSE],
                &["Three days old", "Captured 3 days ago", PLANNER, ADD, ELSE],
                &["---\ncolour: blue\n---\nWritten *by hand*", "It does not say when", WHERE, ADD, ELSE],
            ],
        );
        let drawn = format!("{ROW}('sweep').innerText.includes('Ask the sweep\\n\\n  about the *flue*')");
        assert_eq!(client.eval(&drawn), true, "its line breaks are kept");
        assert_eq!(client.eval("document.title"), NOTES);
        let current = "document.querySelector('[aria-label=\"Lists\"] [aria-current=page]').pathname";
        assert_eq!(client.eval(current), "/lists/inbox");
        client.resize(shape.1, 1400);
        reads_well(client, "the Inbox", shape);
    });
    step(client, "a note removed by another program leaves the screen", |client| {
        fs::remove_file(s.store().join("raw/inbox/by-hand.md")).expect("a note removed");
        client.gone("by hand");
        counts(client, 6);
    });
    step(client, "a note with no page waits for one, picked by mouse, and goes into its history", |client| {
        let waits = format!("[...{ROW}('sweep').querySelectorAll('button')].find((at) => at.textContent.trim() === {ADD:?}).matches(':disabled, [aria-disabled=true]')");
        assert_eq!(client.eval(&waits), true, "it waits for a page");
        press_on(client, "sweep", WHERE);
        looks_for(client, "pat");
        is_offered(client, &["Pat Doe"]);
        for _ in 0..3 {
            client.press("Backspace");
        }
        picks(client, "fleet", "The fleet");
        press_on(client, "sweep", ADD);
        done(client, "Added to the history of “The fleet”");
        client.gone("Ask the sweep");
        counts(client, 5);
        no_news(client);
        assert_eq!(of_today(&s.read(LOG)), ["- 2026-01-05 — [[fleet]]: Ask the sweep about the *flue*"]);
    });
    step(client, "the pages to pick from", |client| {
        press_on(client, "Three days old", PLANNER);
        looks_for(client, "");
        client.until(&format!("({OFFERED}).length > 0"));
        reads_well(client, "the pages to pick from", shape);
        client.press("Escape");
        client.until("document.querySelector('[role=listbox]') === null");
    });
    step(client, "a note is taken off, and comes back by Ctrl and Z", |client| {
        let before = s.tree();
        otherwise(client, "Of the evidence", TAKE_OFF);
        done(client, "Taken off the Inbox");
        client.gone("Of the evidence");
        reads_well(client, "a green line", shape);
        client.eval("document.activeElement.blur()");
        client.press("Control+z");
        done(client, "Undone");
        client.shows("Of the evidence");
        assert_eq!(s.tree(), before);
    });
    step(client, "a project is named after the note's first line, under a page that holds projects, and opens", |client| {
        starting(client, "Kaj");
        client.shows("A new project");
        assert_eq!(client.eval("document.activeElement.value"), KAJ, "its first line");
        reads_well(client, "the project's dialog", shape);
        let before = state(&s);
        client.fill(CALLED, "   ");
        is_disabled(client, START_IT);
        client.press("Enter");
        client.fill(CALLED, KAJ);
        assert_eq!(state(&s), before, "a project needs a name");
        press_in(client, "[role=dialog]", "Nothing");
        looks_for(client, "");
        is_offered(client, &["Nothing", "Sail far", "The sea", "The voyage"]);
        picks(client, "sail", "Sail far");
        client.fill(FIRST_STEP, " Ask \"Ines\": two people ");
        client.press("Enter");
        client.offers("heading", KAJ);
        done(client, &format!("“{KAJ}” is started"));
        client.until(&format!("location.pathname === '/{KAJ_S}'"));
        client.shows("started from: Kaj für Østrand");
        let made = s.read(KAJ_S);
        assert!(made.contains("\nparent: \"[[sail]]\"\n") && made.contains("\nnext: \"Ask \"Ines\": two people\"\n"), "{made}");
        counts(client, 4);
        no_news(client);
    });
    step(client, "undone, it goes back to the Inbox, where the note waits", |client| {
        undone(client);
        client.until("location.pathname === '/lists/inbox'");
        client.shows("Kaj für");
        assert!(!is_there(&s, KAJ_S));
        counts(client, 5);
        no_news(client);
    });
    step(client, "the page a note went to shows it in its history", |client| {
        client.follow("Projects 3");
        client.follow("The fleet");
        client.offers("heading", "The fleet");
        client.shows("History");
        client.shows("Ask the sweep");
    });
}

#[test]
fn ac180a_ac180e_a_meeting_is_named_with_its_date_in_words_and_a_project_as_it_is_typed() {
    let meeting = |date: &str| meeting_page("weekly", date).replace("Sync", "Harbour weekly");
    let s = store_of(&[
        (ROUTE, work(PLANNER, "project")),
        ("resources/weekly.md", series_page("Harbour weekly", &[], "")),
        ("resources/weekly/2025-12-29-weekly.md", meeting("2025-12-29")),
        ("resources/weekly/2026-01-02-weekly.md", meeting("2026-01-02")),
    ]);
    captured(&s, "2026-01-05T08:43", &["--about", "2026-01-02-weekly", "Bring the chart"]);
    captured(&s, "2026-01-05T08:40", &[HARBOUR]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let (this_year, last_year) = ("Harbour weekly, 2 January", "Harbour weekly, 29 December 2025");

    step(client, "a capture from a meeting's page is about it, by that name", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        at(client, &web, "resources/weekly/2026-01-02-weekly.md");
        capturing(client, this_year);
        escaped(client);
    });
    step(client, "a note in the Inbox names the meeting it is about", |client| {
        client.follow(&format!("{NOTES} 2"));
        client.shows("Bring the chart");
        client.lists(
            NOTES,
            &[
                &["Bring the chart", "Captured today, 08:43", this_year, ADD, ELSE],
                &["Ask the harbour:\n\n  - which pier?", "Captured today, 08:40", WHERE, ADD, ELSE],
            ],
        );
    });
    step(client, "its button is read out by that name too", |client| {
        client.offers("button", &format!("It belongs to {this_year}"));
    });
    step(client, "another is found by the date in its title, picked, and named the same way", |client| {
        press_on(client, "Bring the chart", this_year);
        looks_for(client, "2025-12-29");
        is_offered(client, &[last_year]);
        let offered = "[...document.querySelectorAll('[role=option]')].find((at) => at.checkVisibility()).innerText.trim()";
        assert_eq!(client.eval(offered), last_year, "its series is not said again");
        takes(client, last_year);
        press_on(client, "Bring the chart", last_year);
        client.press("Escape");
        client.until("document.querySelector('[role=listbox]') === null");
    });
    step(client, "it goes into the history of that meeting, said by the same name", |client| {
        press_on(client, "Bring the chart", ADD);
        done(client, &format!("Added to the history of “{last_year}”"));
        assert_eq!(of_today(&s.read(LOG)), ["- 2026-01-05 — [[resources/weekly/2025-12-29-weekly]]: Bring the chart"]);
    });
    step(client, "a project is offered a name with no colon at its end, and keeps the one that is typed", |client| {
        starting(client, "Ask the harbour");
        assert_eq!(client.eval("document.activeElement.value"), "Ask the harbour");
        client.fill(CALLED, "Ask the harbour -");
        assert_eq!(client.eval("document.activeElement.value"), "Ask the harbour -", "what is typed stays");
        client.press("Enter");
        done(client, "“Ask the harbour -” is started");
        client.offers("heading", "Ask the harbour -");
    });
}

#[test]
fn ac147g_by_keyboard_notes_are_captured_and_filed_and_the_focus_goes_to_the_next() {
    let s = store();
    captured(&s, "2026-01-05T08:43", &["--about", "route", HARBOUR]);
    captured(&s, "2026-01-05T08:42", &["--about", "pat", "Of Pat"]);
    captured(&s, "2026-01-05T08:41", &[KAJ]);
    captured(&s, "2026-01-05T08:40", &["Of the evidence"]);
    captured(&s, "2026-01-02T10:00", &["--about", "route", "Three days old"]);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "the Inbox", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows(TODAY);
        client.follow("Inbox 5");
        client.offers("heading", NOTES);
        client.shows("Three days old");
    });
    step(client, "by keyboard a note is filed, and the focus goes to the next", |client| {
        tab_to(client, &in_the_note("Of Pat", ADD));
        client.press("Enter");
        done(client, "Added to the history of “Pat Doe”");
        client.gone("Of Pat");
        focus_is_on_the_note(client, "Kaj");
    });
    step(client, "by keyboard the last is taken off, and the focus goes to the one before; undone, to it", |client| {
        menu_of_the_note(client, "Three days old");
        client.press("ArrowDown");
        client.until(&format!("{FOCUSED} === {TAKE_OFF:?}"));
        client.press("Enter");
        client.gone("Three days old");
        focus_is_on_the_note(client, "Of the evidence");
        tab_to(client, &format!("{FOCUSED} === {UNDO:?}"));
        client.press("Enter");
        client.shows("Three days old");
        focus_is_on_the_note(client, "Three days old");
    });
    step(client, "by keyboard a note is captured about a page, and the focus is where it was", |client| {
        client.eval(&format!("{HOME}.focus()"));
        capturing(client, NOTHING);
        client.keys("Ask the pilot");
        client.press("Tab");
        client.until(&format!("{FOCUSED} === {NOTHING:?}"));
        picks_by_keyboard(client, "fleet", "The fleet");
        tab_to(client, &format!("{FOCUSED} === {CAPTURE:?} && document.activeElement.closest('[role=dialog]') !== null"));
        client.press("Enter");
        done(client, "Captured");
        no_dialog(client);
        client.until(&format!("document.activeElement === {HOME}"));
    });
    step(client, "by keyboard its page is picked anew, and a project started from it", |client| {
        tab_to(client, &in_the_note("pilot", "The fleet"));
        picks_by_keyboard(client, "planner", PLANNER);
        client.until(&in_the_note("pilot", PLANNER));
        menu_of_the_note(client, "pilot");
        client.press("Enter");
        client.until("document.activeElement.matches('[role=dialog] input')");
        client.press("Tab");
        client.until(&format!("{FOCUSED} === 'Nothing'"));
        picks_by_keyboard(client, "sail", "Sail far");
        client.press("Tab");
        client.keys("Send a letter");
        client.press("Enter");
        client.offers("heading", "Ask the pilot");
        let made = s.read("projects/ask-the-pilot.md");
        assert!(made.contains("\nnext: Send a letter\n") && made.contains("\nparent: \"[[sail]]\"\n"), "{made}");
    });
    step(client, "on a low window six pages others changed cover nothing of the page's end", |client| {
        client.resize(shape.1, 700);
        for nth in 0..6 {
            s.write(&format!("projects/other-{nth}.md"), &work(&format!("Other {nth}"), "project"));
        }
        for nth in 0..6 {
            client.shows(&format!("projects/other-{nth}.md changed."));
        }
    });
    step(client, "with the lines of the others alone at the foot, neither", |client| {
        client.choose("button", "Dismiss banner");
        client.gone("is started");
    });
    step(client, "by keyboard back in the Inbox, every note is filed, and the title has the focus", |client| {
        client.resize(shape.1, 900);
        tab_to(client, "document.activeElement.pathname === '/lists/inbox'");
        client.press("Enter");
        client.shows("Ask the harbour");
        for (words, next) in [("harbour", "Kaj"), ("Three days", "Of the evidence")] {
            tab_to(client, &in_the_note(words, ADD));
            client.press("Enter");
            client.until(&format!("!{ROW}({words:?})"));
            focus_is_on_the_note(client, next);
        }
        for (words, next) in [("Kaj", Some("Of the evidence")), ("Of the evidence", None)] {
            tab_to(client, &in_the_note(words, WHERE));
            picks_by_keyboard(client, "fleet", "The fleet");
            tab_to(client, &in_the_note(words, ADD));
            client.press("Enter");
            if let Some(next) = next {
                focus_is_on_the_note(client, next);
            }
        }
        client.shows(NONE);
        client.until("document.activeElement.tagName === 'H1'");
        counts(client, 0);
        assert_eq!(
            of_today(&s.read(LOG)),
            [
                "- 2026-01-05 — [[fleet]]: Of the evidence",
                &format!("- 2026-01-05 — [[fleet]]: {KAJ}"),
                "- 2026-01-05 — [[route]]: Three days old",
                "- 2026-01-05 — [[route]]: Ask the harbour: - which pier?",
                "- 2026-01-05 — [[ask-the-pilot]]: started from: Ask the pilot",
                "- 2026-01-05 — [[pat]]: Of Pat",
            ],
            "the latest first"
        );
    });
}

#[test]
fn ac147a_ac147c_ac147f_ac147g_what_is_stopped_is_said_where_it_was_asked_and_a_lock_takes_every_title_away() {
    let s = store();
    let rope = captured(&s, "2026-01-05T08:40", &["--about", "route", &format!("Buy the rope {}", "o".repeat(200))]);
    captured(&s, "2026-01-04T10:00", &["Mend the sail"]);
    saved(&s);
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the Inbox, dark and narrow", |client| {
        client.open_as(web.address(), shape.0, (1440, 900));
        client.shows(TODAY);
        client.follow("Inbox 2");
        client.offers("heading", NOTES);
        client.shows("Mend the sail");
        client.resize(shape.1, 900);
        reads_well(client, "the Inbox", shape);
    });
    step(client, "the pages to pick from", |client| {
        press_on(client, "sail", WHERE);
        looks_for(client, "");
        client.until(&format!("({OFFERED}).length > 0"));
        reads_well(client, "the pages to pick from", shape);
        client.press("Escape");
        client.until("document.querySelector('[role=listbox]') === null");
    });
    step(client, "a note is taken off and put back", |client| {
        otherwise(client, "sail", TAKE_OFF);
        done(client, "Taken off the Inbox");
        reads_well(client, "a green line", shape);
        undone(client);
        client.shows("Mend the sail");
    });
    let text = s.read(&rope);
    step(client, "a note is filed as it was shown, or not at all", |client| {
        client.hold_answers("/api/*");
        press_on(client, "rope", ADD);
        s.write(&rope, &text.replace("rope", "chain"));
        let before = state(&s);
        client.let_answers_come();
        stopped(client, &["was changed since it was shown"]);
        assert_eq!(state(&s), before);
        client.shows("Buy the chain");
    });
    step(client, "words in no commit are not taken away", |client| {
        let before = state(&s);
        press_on(client, "chain", ADD);
        stopped(client, &["was changed after it was saved", "git restore"]);
        assert_eq!(state(&s), before);
        s.write(&rope, &text);
        client.shows("Buy the rope");
    });
    step(client, "what a session is about to save stops both, and the project's dialog keeps its words", |client| {
        s.stage(LOG, &(s.read(LOG) + "- 2026-01-01 — a session's\n"));
        let before = state(&s);
        press_on(client, "rope", ADD);
        stopped(client, &["is staged: a session is about to save it"]);
        starting(client, "sail");
        reads_well(client, "the project's dialog", shape);
        client.choose("button", START_IT);
        client.until(&format!("{DIALOG}.innerText.includes('is staged: a session is about to save it')"));
        assert_eq!(client.eval(&format!("{DIALOG}.querySelector('input').value")), "Mend the sail", "it keeps its words");
        assert_eq!(state(&s), before);
        escaped(client);
        s.git(&["checkout", "-q", "HEAD", "--", LOG]).ok();
    });
    step(client, "a capture another program's lock stops keeps its words, and is captured once it is gone", |client| {
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.offers("heading", PLANNER);
        capturing_by_its_button(client, PLANNER);
        reads_well(client, "the capture's dialog", shape);
        client.keys("Call the pilot");
        let lock = s.store().join(".git/index.lock");
        fs::write(&lock, "").expect("a lock");
        let (before, count) = (state(&s), commits(&s));
        client.press("Control+Enter");
        client.until(&format!("{DIALOG}.innerText.includes('index.lock')"));
        client.until(&format!("{SAID}.includes('index.lock')"));
        reads_well(client, "why it was not captured", shape);
        assert_eq!(client.eval(&format!("{FIELD}.value")), "Call the pilot");
        is_about(client, PLANNER);
        assert_eq!(state(&s), before);
        fs::remove_file(&lock).expect("the lock another program left");
        client.eval(&format!("{FIELD}.focus()"));
        client.press("Control+Enter");
        done(client, "Captured");
        no_dialog(client);
        assert_eq!(commits(&s), count + 1);
    });
    step(client, "the same words in the same minute are said to be there", |client| {
        let before = state(&s);
        capturing_by_its_button(client, PLANNER);
        client.keys("Call the pilot");
        client.press("Control+Enter");
        client.until(&format!("{DIALOG}.innerText.includes('the same capture in the same minute')"));
        assert_eq!(state(&s), before);
    });
    step(client, "a lock leaves the dialog and its words, and no title", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let before = state(&s);
        assert!(!client.text().contains(PLANNER), "nothing of a locked store stays: {}", client.text());
        client.eval(&format!("{FIELD}.focus()"));
        client.press("Control+Enter");
        client.until(&format!("{DIALOG}.innerText.includes('pinax encrypt --unlock')"));
        assert_eq!(client.eval(&format!("{FIELD}.value")), "Call the pilot");
        assert!(!client.text().contains(PLANNER), "nor after it was asked: {}", client.text());
        assert_eq!(state(&s), before);
    });
}

#[test]
fn ac147a_a_session_beside_the_page_keeps_its_keys_and_no_line_covers_it() {
    let s = store().with_hc();
    let local = format!("[stores.\"{0}\".hooks]\nwarm = \"off\"\n[stores.\"{0}\".web]\nagent = \"raw-agent\"\n", s.store().display());
    s.write_local(&local);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a session has the keys", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows(TODAY);
        at(client, &web, ROUTE);
        client.choose("button", "Start a session");
        client.until(&format!("{SESSION}?.querySelector('textarea') != null"));
        client.eval(&format!("{SESSION}.querySelector('textarea').focus()"));
        client.press("n");
        client.eval("new Promise(requestAnimationFrame)");
        assert_eq!(client.eval(DIALOG), Value::Null, "the session has the keys");
    });
    step(client, "with the focus out of it a note is captured, and its line stands beside the session", |client| {
        client.eval("document.activeElement.blur()");
        capturing(client, PLANNER);
        client.keys("Ask the pilot");
        client.press("Control+Enter");
        done(client, "Captured");
    });
    step(client, "the lines of what others changed stand beside it too", |client| {
        s.write("projects/other.md", &work("Another", "project"));
        client.shows("projects/other.md changed.");
    });
    step(client, "and so they do with no other line", |client| {
        client.choose("button", "Dismiss banner");
        client.until("document.querySelector('[data-line]') === null");
        assert!(!said(client).contains("Captured"));
    });
}
