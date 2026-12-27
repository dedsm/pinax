use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Part, at, field, named, script, the_page, the_session};
use pinax_spec::walking::{NOBODY_ANSWERS, interrupted, step, step_that_complains};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Asking, Client, Heard, Sandbox, evidence_page, meeting_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const CREATED: &str = "2026-12-01";

const NONE: &str = "No page has these words in its title or name.";

const FIELD: &str = "document.querySelector('[role=\"dialog\"] input')";

const CHOSEN: &str = "document.querySelector('[role=\"dialog\"] [role=\"option\"][aria-selected=\"true\"]')";

const ROWS: &str = "[...document.querySelectorAll('[role=\"dialog\"] [role=\"option\"]')].map((at) => {
    const walker = document.createTreeWalker(at, NodeFilter.SHOW_TEXT);
    const words = [];
    while (walker.nextNode()) if (walker.currentNode.textContent.trim()) words.push(walker.currentNode.textContent.trim());
    return words;
})";

const NOT_OPEN: &str = "document.querySelector('[role=\"dialog\"]') === null";

const HOME: &str = "document.querySelector('nav[aria-label=\"Home\"] a')";

const LATELY: [&[&str]; 6] =
    [&["Berth a/b"], &["Going 00"], &["Going 01"], &["Going 02"], &["Going 03"], &["Going 04"]];

const PATH: &str = "location.pathname";

const EVERYTHING_KEPT: &str = "indexedDB.databases().then(async (databases) => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, databases, await caches.keys(),
]))";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

fn the_box() -> Part {
    field("Title or name")
}

fn the_note() -> Part {
    at("[role=\"dialog\"] textarea")
}

fn narrow() -> Part {
    at("input[placeholder=\"Narrow down\"]")
}

#[track_caller]
fn open(client: &mut Client) {
    client.shows("Find a page");
    client.press_on(&the_page(), "Control+k");
    is_open(client);
}

#[track_caller]
fn is_open(client: &mut Client) {
    client.until(&format!("{FIELD} !== null && document.activeElement === {FIELD}"));
}

#[track_caller]
fn is_shut(client: &mut Client) {
    client.until(NOT_OPEN);
}

#[track_caller]
fn clears(client: &mut Client) {
    client.press_on(&the_box(), "Control+a");
    client.press_on(&the_box(), "Delete");
}

#[track_caller]
fn find(client: &mut Client, words: &str) {
    clears(client);
    client.type_on(&the_box(), words);
}

#[track_caller]
fn finds(client: &mut Client, words: &str, rows: &[&[&str]]) {
    find(client, words);
    rows_are(client, rows);
}

#[track_caller]
fn rows_are(client: &mut Client, rows: &[&[&str]]) {
    client.has(ROWS, json!(rows));
}

#[track_caller]
fn finds_none(client: &mut Client, words: &str) {
    client.waits_for(
        script(ROWS).called("with no row before, that none is left proves nothing"),
        "some rows",
        |rows| rows.as_array().is_some_and(|rows| !rows.is_empty()),
    );
    find(client, words);
    client.shows(NONE);
    rows_are(client, &[]);
}

#[track_caller]
fn titles_are(client: &mut Client, titles: &[&str]) {
    let wanted = json!(json!(titles).to_string());
    client.until(&format!("JSON.stringify(({ROWS}).map((words) => words[0])) === {wanted}"));
}

#[track_caller]
fn hold_answers(client: &mut Client) {
    client.does(
        "(() => {
            const real = globalThis.fetch;
            const held = new Promise((free) => { globalThis.freed = free; });
            globalThis.fetch = (at, given) => real(at, given).then((answer) => held.then(() => answer));
            return true;
        })()",
    );
}

#[track_caller]
fn escaped(client: &mut Client) {
    client.press_on(&the_box(), "Escape");
    is_shut(client);
}

#[track_caller]
fn is_chosen(client: &mut Client, title: &str) {
    client.until(&format!("{CHOSEN}?.textContent.includes({title:?})"));
}

#[track_caller]
fn comes_to(client: &mut Client, path: &str) {
    client.until(&format!("{PATH} === {path:?}"));
    is_shut(client);
}

fn of_pat(s: &Sandbox) {
    s.write(
        "resources/pat.md",
        &page("Pat Doe", "resource", "active", CREATED, &[("tags", "[person]"), ("summary", "Staff engineer")]),
    );
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-02 — shipped the zeppelin"]));
    s.write(
        "resources/n-abc124.md",
        &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nA zeppelin of a year.\n")
            .replace("due:", "summary: Ready for more\ndue:"),
    );
}

const OF_PAT: [&[&str]; 3] =
    [&["Evidence", "About Pat Doe"], &["Pat Doe", "Staff engineer"], &["Review", "About Pat Doe"]];

#[track_caller]
fn sought(app: &mut Asking, words: &str) -> Value {
    app.post("/api/find", &json!({"words": words, "among": "all"}))
}

fn told(found: &Value) -> Vec<Vec<&str>> {
    let rows = found["rows"].as_array().expect("the rows");
    rows.iter().map(|row| ["title", "line"].iter().filter_map(|part| row[part].as_str()).collect()).collect()
}

#[track_caller]
fn is_found(app: &mut Asking, words: &str, rows: &[&[&str]]) {
    let found = sought(app, words);
    assert_eq!(told(&found), rows, "{words:?}");
    let note = if rows.is_empty() { json!(NONE) } else { Value::Null };
    assert_eq!((&found["none"], &found["note"]), (&json!(rows.is_empty()), &note), "{words:?}");
}

#[test]
fn ac135f_what_is_found_holds_every_word_in_its_title_or_file_name_and_stands_in_order() {
    let s = store();
    s.write("projects/harbour-cafe.md", &project("Winter hours", &[]));
    s.write("projects/opening.md", &project("Café of the Harbour", &[]));
    s.write("projects/other.md", &project("Berth feed", &[("summary", "The harbour café in winter")]));
    for (slug, title, status) in [
        ("a", "Port a done", "done"),
        ("b", "The port b", "active"),
        ("c", "port plan", "active"),
        ("d", "A port plan", "blocked"),
        ("e", "Port of call", "idea"),
        ("f", "An old port", "archived"),
        ("g", "The plan of a port", "planned"),
    ] {
        s.write(&format!("projects/{slug}.md"), &page(title, "project", status, CREATED, &[]));
    }
    for n in 0..23 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &[&[&str]]); 10] = [
        ("HARBOUR cafe", &[&["Café of the Harbour"], &["Winter hours"]]),
        ("wint harb", &[&["Winter hours"]]),
        ("cÄfe  opening", &[&["Café of the Harbour"]]),
        ("feed winter", &[]),
        ("feed", &[&["Berth feed", "The harbour café in winter"]]),
        ("projects", &[]),
        (
            "PORT",
            &[
                &["Port of call"],
                &["port plan"],
                &["A port plan"],
                &["The plan of a port"],
                &["The port b"],
                &["Port a done"],
                &["An old port"],
            ],
        ),
        ("port pl", &[&["port plan"], &["A port plan"], &["The plan of a port"]]),
        ("plan port", &[&["A port plan"], &["port plan"], &["The plan of a port"]]),
        ("going 22", &[&["Going 22"]]),
    ];
    for (words, held) in rows {
        is_found(&mut app, words, held);
    }
    let going = sought(&mut app, "going");
    let twenty: Vec<String> = (0..20).map(|n| format!("Going {n:02}")).collect();
    assert_eq!(told(&going).concat(), twenty);
    assert_eq!(going["note"], "And 3 more");
}

#[test]
fn ac135g_with_nothing_typed_it_holds_the_six_worked_on_last_by_the_clock_of_activity_without_reviews_or_evidence() {
    let s = clean_store(NOW);
    s.write("goals/far.md", &page("Sail far", "goal", "active", "2026-11-01", &[]));
    s.write("projects/one.md", &page("One", "project", "active", "2026-11-01", &[("parent", "[[far]]")]));
    s.write("projects/two.md", &page("Two", "project", "done", "2026-11-01", &[("summary", "Second of them")]));
    for name in ["three", "four", "five", "six", "seven"] {
        s.write(&format!("projects/{name}.md"), &page(name, "project", "active", "2026-11-01", &[]));
    }
    s.commit_on("2026-11-02", "pages");
    for (day, path) in [
        ("2026-12-02", "projects/seven.md"),
        ("2026-12-03", "goals/far.md"),
        ("2026-12-04", "projects/six.md"),
        ("2026-12-05", "projects/two.md"),
        ("2026-12-06", "projects/four.md"),
        ("2026-12-07", "projects/one.md"),
    ] {
        s.write(path, &(s.read(path) + "\nWorked on.\n"));
        s.commit_on(day, "work");
    }
    s.write("projects/five.md", &s.read("projects/five.md").replace("verified: 2026-11-01", "verified: 2026-12-08"));
    s.commit_on("2026-12-08", "a date alone is no work");
    s.person("pat");
    s.commit_on("2026-12-01", "pat");
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-08 — shipped it"]));
    s.write(
        "resources/mine.md",
        &evidence_page(None, &["- 2026-12-08 — mine"]).replace("title: Evidence", "title: Praise"),
    );
    s.write("resources/n-abc124.md", &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nWords.\n"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let lately: &[&[&str]] =
        &[&["One", "Sail far"], &["four"], &["Two", "Second of them"], &["six"], &["Sail far"], &["seven"]];
    for nothing in ["", "  "] {
        let found = sought(&mut app, nothing);
        assert_eq!(told(&found), lately, "{nothing:?}");
        assert_eq!((&found["heading"], &found["note"]), (&json!("Worked on lately"), &Value::Null), "{nothing:?}");
        assert!(!found.to_string().contains("n-abc12") && !found.to_string().contains("Praise"), "{found}");
    }
    for around in ["/api/side", "/api/changes", "/api/page?path=projects/one.md"] {
        let told = app.get(around).to_string();
        assert!(!told.contains("n-abc12") && !told.contains("Praise"), "{around}: {told}");
    }
    assert_eq!(sought(&mut app, "zebra")["heading"], Value::Null);
}

#[test]
fn ac135h_a_row_has_the_title_and_the_page_above_or_the_summary_and_a_review_only_whom_it_is_about() {
    let s = store();
    of_pat(&s);
    s.write("resources/n-abc125.md", &review_page("2026-06-20", "done", Some("ghost"), CREATED, ""));
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-02 — a zeppelin of mine"]));
    s.write(
        "resources/my-year.md",
        &review_page("2026-12-31", "planned", Some("me"), CREATED, "").replace("\"[[me]]\"", "me"),
    );
    s.write("areas/example-area.md", &page("Leading people", "area", "active", CREATED, &[]));
    s.write("goals/far.md", &page("Sail far", "goal", "active", CREATED, &[("summary", "To the zeppelin")]));
    s.write("projects/one.md", &project("One boat", &[("parent", "[[far]]"), ("summary", "Not this")]));
    s.write("projects/bare.md", &project("Bare boat", &[]));
    s.write("projects/child.md", &project("Child boat", &[("parent", "[[n-abc124]]"), ("summary", "Of its own")]));
    s.write("resources/n-aaaaaa.md", &series_page("1:1 with Pat Doe", &["pat"], ""));
    s.write(
        "resources/n-aaaaaa/2026-12-09-n-aaaaaa.md",
        &meeting_with("n-aaaaaa", "2026-12-09", "planned", &["zeppelin"], &[]),
    );
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let rows: [(&str, &[&[&str]]); 10] = [
        ("boat", &[&["Bare boat"], &["Child boat", "Of its own"], &["One boat", "Sail far"]]),
        ("sail", &[&["Sail far", "To the zeppelin"]]),
        ("review", &[&["Review", "About you"], &["Review", "About Pat Doe"], &["Review", "About ghost"]]),
        ("evidence", &[&["Evidence", "About you"], &["Evidence", "About Pat Doe"]]),
        ("doe pat", &[&["1:1 with Pat Doe"], OF_PAT[0], OF_PAT[1], OF_PAT[2]]),
        ("2026-12-09", &[&["1:1 with Pat, 9 December", "1:1 with Pat Doe"]]),
        ("review pat", &[&["Review", "About Pat Doe"]]),
        ("doe evid", &[&["Evidence", "About Pat Doe"]]),
        ("zeppelin", &[]),
        ("ready for more", &[]),
    ];
    for (words, held) in rows {
        is_found(&mut app, words, held);
    }
    let mut said: Vec<String> = Vec::new();
    for words in rows.map(|(words, _)| words).into_iter().chain([""]) {
        let mut found = sought(&mut app, words);
        said.push(found.to_string());
        found["rows"].as_array_mut().expect("the rows").retain(|row| row["title"] != "Leading people");
        assert!(!found.to_string().contains("Leading people"), "the page above a review is told: {found}");
    }
    for around in ["/api/side", "/api/changes", "/api/page?path=projects/bare.md"] {
        said.push(app.get(around).to_string());
    }
    for told in said {
        for held in ["Ready for more", "shipped", "2026-12-20", "of a year"] {
            assert!(!told.contains(held), "{held:?} is told: {told}");
        }
    }
}

#[test]
fn ac180a_a_meeting_of_a_series_is_told_with_its_date_in_words_and_found_by_the_one_in_its_title_or_file_name() {
    let s = store();
    let held = |date: &str, title: &str| meeting_page("weekly", date).replace(&format!("Sync — {date}"), title);
    s.write("resources/weekly.md", &series_page("Harbour weekly", &[], ""));
    for (name, title) in [
        ("2026-12-09", "Harbour weekly — 2026-12-09"),
        ("2025-12-30", "Harbour weekly — 2025-12-30"),
        ("2026-12-08", "The Harbour weekly, moved — 2026-12-08"),
        ("2026-12-07", "Weekly of the harbour — 2026-12-07"),
        ("2026-12-06", "The day of the storm"),
        ("2026-12-05", "Harbour weekly, put off — 2026-12-04"),
    ] {
        s.write(&format!("resources/weekly/{name}-weekly.md"), &held(name, title));
    }
    s.write("projects/dig.md", &project("Dig — 2026-12-05", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let all: [(&str, &[&[&str]]); 9] = [
        ("harbour weekly 2026-12-09", &[&["Harbour weekly, 9 December"]]),
        ("Harbour weekly — 2026-12-09", &[&["Harbour weekly, 9 December"]]),
        ("2026-12-04", &[&["Harbour weekly, put off, 4 December"]]),
        ("2025-12-30", &[&["Harbour weekly, 30 December 2025"]]),
        ("moved", &[&["The Harbour weekly, moved, 8 December"]]),
        ("2026-12-07", &[&["Weekly of the harbour, 7 December", "Harbour weekly"]]),
        ("2026-12-06", &[&["The day of the storm", "Harbour weekly"]]),
        ("dig", &[&["Dig — 2026-12-05"]]),
        (
            "harbour weekly",
            &[
                &["Harbour weekly"],
                &["Harbour weekly, 30 December 2025"],
                &["Harbour weekly, 9 December"],
                &["Harbour weekly, put off, 4 December"],
                &["The Harbour weekly, moved, 8 December"],
                &["Weekly of the harbour, 7 December", "Harbour weekly"],
            ],
        ),
    ];
    for (words, rows) in all {
        for among in ["all", "notes"] {
            let found = app.post("/api/find", &json!({"words": words, "among": among}));
            assert_eq!(told(&found), rows, "{words:?} among {among}");
        }
    }
    let lately = sought(&mut app, "");
    assert!(told(&lately).contains(&vec!["Harbour weekly, 9 December"]), "{lately}");
}

#[test]
fn ac135i_of_a_locked_store_nothing_is_found_and_nothing_is_told() {
    let s = with_a_secret();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    is_found(&mut app, "secret", &[&["Secret project"]]);
    s.pinax(&["encrypt", "--lock"]).ok();
    for words in ["secret", ""] {
        let found = sought(&mut app, words);
        let said = "Nothing is found: the store cannot be read now.";
        assert_eq!(found, json!({"heading": null, "rows": [], "note": said, "none": false}), "{words:?}");
    }
    for around in ["/api/side", "/api/changes", "/api/day"] {
        let told = app.get(around).to_string();
        assert!(!told.contains("Secret") && !told.contains("projects/secret"), "{around}: {told}");
    }
}

fn with_a_secret() -> Sandbox {
    let s = clean_store(NOW);
    s.write("projects/secret.md", &project("Secret project", &[]));
    s.commit_on("2026-12-08", "a project");
    s
}

const OFFERS: &str = "[...document.querySelectorAll('[role=\"dialog\"] button')].filter((at) => at.textContent.trim() === 'Capture these words').length";

const NOTE: &str = "document.querySelector('[role=\"dialog\"] textarea')";

fn of_many_pages() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    of_pat(&s);
    s.write("projects/route.md", &project("Route planner", &[]));
    s.write("areas/example-area.md", &page("The sea", "area", "active", CREATED, &[]));
    s.write("projects/feed.md", &project("Berth a/b", &[]));
    s.write("goals/far.md", &page("Sail far", "goal", "active", CREATED, &[]));
    s.write("projects/one.md", &project("One boat", &[("parent", "[[far]]"), ("summary", "Not this")]));
    for n in 0..23 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    for (name, title) in [("home", "Rowin home"), ("r0", "Rowing 0"), ("r1", "Rowing 1"), ("r2", "Rowing 2")] {
        s.write(&format!("projects/{name}.md"), &project(title, &[]));
    }
    s.commit_all_past_the_gate("store: the pages");
    s
}

#[test]
fn ac135e_ac135f_ac135g_ac147a_ac197g_the_box_opens_over_each_screen_chooses_opens_and_captures_what_it_does_not_find()
{
    let s = of_many_pages();
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();

    step(client, "its button opens it, and Escape gives the button the focus back", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Wednesday 9 December");
        client.shows("Your work");
        client.click("Find a page");
        is_open(client);
        escaped(client);
        client.until(
            "document.activeElement.tagName === 'BUTTON' && document.activeElement.textContent.includes('Find a page')",
        );
    });
    step(client, "each key opens it over each screen, and Escape gives the focus back", |client| {
        for path in ["", "projects/none.md", "projects/route.md", "lists/projects"] {
            client.goto(&format!("{}/{path}", web.origin()));
            client.shows("Find a page");
            client.shows("Your work");
            for key in ["/", "Control+k", "Meta+k"] {
                client.focuses(&named("link", "Pinax"));
                client.press_on(&named("link", "Pinax"), key);
                is_open(client);
                client.has(
                    script(&format!("{FIELD}.value")).called(format!("{key} is typed in the field at /{path}")),
                    "",
                );
                escaped(client);
                client.until(&format!("document.activeElement === {HOME}"));
            }
        }
    });
    step(client, "no key opens it while something is typed in a field", |client| {
        client.shows("Berth a/b");
        client.focuses(&narrow());
        client.type_on(&narrow(), "a/b");
        client.press_on(&narrow(), "Control+k");
        client.press_on(&narrow(), "Meta+k");
        client.has_value(&narrow(), "a/b");
        client.has(NOT_OPEN, true);
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "/");
        is_open(client);
        client.type_on(&the_box(), "a/b");
        client.has_value(&the_box(), "a/b");
        escaped(client);
    });
    step(
        client,
        "with nothing typed it shows what was worked on lately, and again once the words are gone",
        |client| {
            open(client);
            client.shows("Worked on lately");
            let lately: &[&[&str]] = &LATELY;
            rows_are(client, lately);
            client.has_by_then(
                "Worked on lately",
                script(CHOSEN).called("none is chosen before a word is typed"),
                Value::Null,
            );
            assert_eq!(client.violations(), json!([]), "with nothing typed");
            find(client, "zebra");
            client.shows(NONE);
            client.gone("Worked on lately");
            clears(client);
            rows_are(client, lately);
            client.shows("Worked on lately");
        },
    );
    step(client, "a row says its title and its line, the first one chosen", |client| {
        finds(client, "boat", &[&["One boat", "Sail far"]]);
        finds(client, "pat", &[OF_PAT[1], OF_PAT[0], OF_PAT[2]]);
        is_chosen(client, "Pat Doe");
        assert_eq!(client.violations(), json!([]), "with rows");
    });
    step(client, "twenty are shown with how many more, and the arrow keys choose what Enter opens", |client| {
        find(client, "going");
        client.until(&format!("({ROWS}).length === 20 && ({ROWS})[19][0] === 'Going 19'"));
        client.until(
            "(() => {
                const said = document.querySelector('[role=\"dialog\"]').innerText.split('\\n').map((line) => line.trim());
                return said.some((line) => /^(And )?3 more/.test(line));
            })()",
        );
        is_chosen(client, "Going 00");
        for key in ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowUp"] {
            client.press_on(&the_box(), key);
        }
        is_chosen(client, "Going 02");
        is_open(client);
        client.press_on(&the_box(), "Enter");
        comes_to(client, "/projects/p02.md");
        client.shows("Going 02");
    });
    step(client, "Enter pressed before the answer opens what it finds, and so does a click on a row", |client| {
        open(client);
        client.type_on(&the_box(), "going 17");
        client.press_on(&the_box(), "Enter");
        comes_to(client, "/projects/p17.md");
        open(client);
        find(client, "going 05");
        titles_are(client, &["Going 05"]);
        client.until(
            "(() => {
                const row = document.querySelector('[role=\"dialog\"] [role=\"option\"]');
                row?.click();
                return row !== null;
            })()",
        );
        comes_to(client, "/projects/p05.md");
    });
    step(
        client,
        "the page chosen stays chosen when the answer for the last letter comes after the arrow key",
        |client| {
            open(client);
            find(client, "rowin");
            titles_are(client, &["Rowin home", "Rowing 0", "Rowing 1", "Rowing 2"]);
            is_chosen(client, "Rowin home");
            hold_answers(client);
            client.type_on(&the_box(), "g");
            client.press_on(&the_box(), "ArrowDown");
            client.press_on(&the_box(), "ArrowDown");
            is_chosen(client, "Rowing 1");
            client.does("(globalThis.freed(), true)");
            titles_are(client, &["Rowing 0", "Rowing 1", "Rowing 2"]);
            is_chosen(client, "Rowing 1");
            client.press_on(&the_box(), "Enter");
            comes_to(client, "/projects/r1.md");
        },
    );
    step(client, "Enter opens the page chosen even when the late answer no longer holds it", |client| {
        open(client);
        find(client, "rowin");
        is_chosen(client, "Rowin home");
        hold_answers(client);
        client.type_on(&the_box(), "g");
        client.press_on(&the_box(), "ArrowDown");
        client.press_on(&the_box(), "ArrowUp");
        is_chosen(client, "Rowin home");
        client.press_on(&the_box(), "Enter");
        client.does("(globalThis.freed(), true)");
        client.until("location.pathname !== '/projects/r1.md'");
        client.has(PATH, "/projects/home.md");
        is_shut(client);
    });
    step(client, "on a small window it says that nothing is found", |client| {
        client.resize(400, 700);
        client.press_on(&the_page(), "/");
        is_open(client);
        find(client, "zebra");
        client.shows(NONE);
        assert_eq!(client.violations(), json!([]), "with none");
        escaped(client);
        client.resize(shape.1, 900);
    });
    step(client, "the words that find nothing are captured about the page it was opened over", |client| {
        client.goto(&format!("{}/projects/route.md", web.origin()));
        client.offers("heading", "Route planner");
        open(client);
        client.shows("Worked on lately");
        client.has(script(OFFERS).called("nothing is typed yet"), 0);
        finds(client, "route", &[&["Route planner"]]);
        client.has(script(OFFERS).called("a page is found"), 0);
        finds_none(client, "Paint the hull");
        client.until(&format!("{OFFERS} === 1"));
        client.press_on(&the_box(), "Tab");
        client.until("document.activeElement.textContent.trim() === 'Capture these words'");
        client.press_on(&named("button", "Capture these words"), "Enter");
        client.until(&format!("{NOTE} !== null && document.activeElement === {NOTE}"));
        client.has_value(&the_note(), "Paint the hull");
        client.shows("What is it?");
        client.press_on(&the_note(), "Control+Enter");
        client.shows("Captured");
        is_shut(client);
        let held = s.git(&["show", "--textconv", "--format=", "HEAD", "--", "raw/inbox"]).ok().stdout;
        assert!(held.contains("+Paint the hull\n") && held.contains("+about: \"[[route]]\"\n"), "{held}");
    });
}

fn is_kept(client: &mut Client) -> bool {
    #[expect(
        clippy::disallowed_methods,
        reason = "what would have kept it was waited for: an answer, a page opened, the box shut"
    )]
    let (kept, past) = (client.eval(EVERYTHING_KEPT), format!("{:?}", client.history()));
    let kept = kept.as_str().expect("text");
    ["quix", "anner rou"].iter().any(|typed| kept.contains(typed) || past.contains(typed))
}

#[test]
fn ac135e_ac135i_ac142b_what_is_typed_goes_in_the_body_with_the_token_and_is_kept_by_neither_side() {
    let s = store();
    of_pat(&s);
    s.write("projects/route.md", &project("Route planner", &[]));
    s.write("projects/sea.md", &project("Quixoti", &[]));
    let before = s.tree();
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();

    step(client, "the box with nothing typed, dark and narrow", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Wednesday 9 December");
        open(client);
        client.shows("Worked on lately");
        titles_are(client, &["Pat Doe", "Quixoti", "Route planner"]);
        assert_eq!(client.violations(), json!([]), "with nothing typed");
    });
    step(client, "the box with rows", |client| {
        finds(client, "pat", &[OF_PAT[1], OF_PAT[0], OF_PAT[2]]);
        client.until(&format!("{CHOSEN} !== null"));
        assert_eq!(client.violations(), json!([]), "with rows");
    });
    step(client, "what is typed goes in the body alone, with the token", |client| {
        find(client, "quixoti");
        titles_are(client, &["Quixoti"]);
        client.type_on(&the_box(), "c");
        client.shows(NONE);
        let traffic = client.traffic();
        let carries: Vec<&Heard> = traffic.iter().filter(|heard| heard.posted.contains("quixotic")).collect();
        assert!(!carries.is_empty(), "no request's body holds what was typed");
        let token = client.waits_for("sessionStorage.getItem('pinax.token')", "a token", Value::is_string);
        let token = token.as_str().expect("a token");
        for heard in &carries {
            assert!(heard.url.starts_with(web.origin()), "{}", heard.url);
            assert_eq!(heard.method, "POST");
            assert_eq!(heard.status, 200);
            assert!(heard.sent.contains(&("authorization".to_owned(), format!("Bearer {token}"))), "{:?}", heard.sent);
            assert_eq!(heard.header("cache-control"), Some("no-store"));
            let refused = client.request("POST", &heard.url, &[]).expect("an answer");
            assert_eq!(refused.status, 403);
        }
        for heard in &traffic {
            let headers = format!("{:?}", heard.sent);
            assert!(!heard.url.contains("quix") && !headers.contains("quix"), "{} {headers}", heard.url);
            let is_sought = carries.iter().any(|other| other.url == heard.url);
            assert!(!heard.posted.contains("quix") || is_sought, "{}", heard.url);
        }
        assert!(!is_kept(client));
    });
    step(client, "nor is it kept once the box is shut, which opens empty again", |client| {
        escaped(client);
        assert!(!is_kept(client));
        open(client);
        client.has_value(&the_box(), "");
        titles_are(client, &["Pat Doe", "Quixoti", "Route planner"]);
    });
    step(client, "nor once it opened a page, and the way back finds the box shut", |client| {
        find(client, "anner rou");
        titles_are(client, &["Route planner"]);
        client.press_on(&the_box(), "Enter");
        comes_to(client, "/projects/route.md");
        assert!(!is_kept(client));
        client.back();
        client.shows("Wednesday 9 December");
        is_shut(client);
    });
    step(client, "on a small window it says that nothing is found", |client| {
        client.resize(400, 700);
        client.press_on(&the_page(), "/");
        is_open(client);
        find(client, "zebra");
        client.shows(NONE);
        assert_eq!(client.violations(), json!([]), "with none");
        escaped(client);
        client.resize(shape.1, 900);
    });
    let mut run = None;
    step_that_complains(client, "once the run ended the box says so", NOBODY_ANSWERS, |client| {
        run = Some(interrupted(client, web));
        client.shows("This is the page as it was at");
        open(client);
        client.type_on(&the_box(), "route");
        client.until("document.querySelector('[role=\"dialog\"]').innerText.includes('Pinax has stopped.')");
        client.has(ROWS, json!([]));
    });
    let run = run.expect("the run");
    assert!(!format!("{}{}", run.stdout, run.stderr).contains("quix"), "{} {}", run.stdout, run.stderr);
    assert_eq!(s.tree(), before);
    let written = s.shell("grep -rlE 'quixotic|anner rou' .", &[]);
    assert_eq!((written.code, written.stdout.as_str()), (1, ""), "{}", written.stderr);
}

#[test]
fn ac135i_a_store_locked_while_the_box_is_open_takes_what_was_found_away_and_finds_nothing_after() {
    let s = with_a_secret();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page is found", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        open(client);
        finds(client, "secret", &[&["Secret project"]]);
    });
    step(client, "the lock takes it away and leaves the words", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.until(&format!("({ROWS}).length === 0"));
        client.gone("Secret project");
        client.until(&format!("{FIELD}?.value === 'secret'"));
        escaped(client);
        client.shows("Your store is locked");
    });
    step(client, "loaded again, the box says that nothing is found, and nothing is told", |client| {
        client.reload();
        client.shows("Your store is locked");
        client.hold_answers("/api/find");
        open(client);
        client.type_on(&the_box(), "secret");
        client.until(&format!("{FIELD}.value === 'secret'"));
        client.let_answers_come();
        client.shows("Nothing is found: the store cannot be read now.");
        client.has(ROWS, json!([]));
        let told = client.traffic();
        assert!(told.iter().any(|heard| heard.posted.contains("\"secret\"")), "the locked store was not asked");
        assert!(!told.iter().any(|heard| heard.body.contains("Secret") || heard.body.contains("projects/secret")));
    });
}

#[test]
fn ac135e_a_session_gets_both_keys() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    s.write("projects/x.md", &project("Route planner", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a session is started", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.goto(&format!("{}/projects/x.md", web.origin()));
        client.shows("Start a session");
        client.choose("button", "Start a session");
        client.shows("ready");
    });
    step(client, "both keys are typed in it", |client| {
        client.type_on(&the_session(), "a/b");
        client.press_on(&the_session(), "Control+k");
        client.shows("a/b^K");
        client.press_on(&the_session(), "Enter");
        client.shows("did a/b");
        client.has(NOT_OPEN, true);
    });
    step(client, "the button opens the box beside it", |client| {
        client.click("Find a page");
        is_open(client);
    });
}

const ENTER_AS_IT_IS_ANSWERED: &str = "(() => {
    const read = Response.prototype.text;
    Response.prototype.text = async function () {
        const said = await read.call(this);
        if (this.url.endsWith('/api/find') && document.querySelector('[role=combobox]')?.value === 'Pat Doe') {
            (async () => {
                for (let turn = 0; turn < 50; turn += 1) await null;
                const field = document.querySelector('[role=combobox]');
                field?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
            })();
        }
        return said;
    };
    return true;
})()";

#[test]
fn ac135f_enter_opens_the_first_row_when_it_comes_with_the_answer() {
    let s = store();
    of_pat(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();
    client.open_as(web.address(), SHAPES[0].0, (SHAPES[0].1, 900));
    open(client);
    client.does(ENTER_AS_IT_IS_ANSWERED);
    client.fill("Title or name", "Pat Doe");
    comes_to(client, "/resources/pat.md");
}
