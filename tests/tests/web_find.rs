use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Heard, Sandbox, Serving, evidence_page, meeting_with, review_page, series_page};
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

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

#[track_caller]
fn let_in(s: &Sandbox, web: &Serving<'_>, scheme: &str) -> Client {
    let mut client = s.client();
    opens_the_day(&mut client, web, scheme);
    client
}

#[track_caller]
fn opens_the_day(client: &mut Client, web: &Serving<'_>, scheme: &str) {
    client.open_as(web.address(), scheme, (1440, 900));
    client.shows("Wednesday 9 December");
}

#[track_caller]
fn open(client: &mut Client) {
    client.shows("Find a page");
    client.press("Control+k");
    is_open(client);
}

#[track_caller]
fn is_open(client: &mut Client) {
    client.until(&format!("{FIELD} !== null && document.activeElement === {FIELD}"));
}

#[track_caller]
fn is_shut(client: &mut Client) {
    client.until("document.querySelector('[role=\"dialog\"]') === null");
}

#[track_caller]
fn find(client: &mut Client, words: &str) {
    client.press("Control+a");
    client.press("Delete");
    client.keys(words);
}

#[track_caller]
fn finds(client: &mut Client, words: &str, rows: &[&[&str]]) {
    find(client, words);
    rows_are(client, rows);
}

#[track_caller]
fn rows_are(client: &mut Client, rows: &[&[&str]]) {
    let wanted = json!(rows).to_string();
    if client.eval(&format!("JSON.stringify({ROWS})")) != wanted.as_str() {
        client.until(&format!("JSON.stringify({ROWS}) === {}", json!(wanted)));
    }
}

#[track_caller]
fn finds_none(client: &mut Client, words: &str) {
    assert_ne!(client.eval(ROWS), json!([]), "with no row before, that none is left proves nothing");
    find(client, words);
    client.shows(NONE);
    rows_are(client, &[]);
}

#[track_caller]
fn titles_are(client: &mut Client, titles: &[&str]) {
    let wanted = json!(json!(titles).to_string());
    client.until(&format!("JSON.stringify(({ROWS}).map((words) => words[0])) === {wanted}"));
}

fn resource(title: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, "resource", status, CREATED, fields)
}

#[test]
fn ac135e_a_button_and_either_key_open_the_box_over_the_screen_and_escape_gives_the_focus_back() {
    let s = store();
    s.write("projects/route.md", &project("Route planner", &[]));
    s.write("projects/feed.md", &project("Berth feed", &[]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    for path in ["", "lists/projects", "projects/route.md", "projects/none.md"] {
        client.goto(&format!("{}/{path}", web.origin()));
        client.shows("Find a page");
        client.shows("Your work");
        for key in ["/", "Control+k"] {
            client.eval("document.querySelector('nav[aria-label=\"Home\"] a').focus()");
            client.press(key);
            is_open(&mut client);
            assert_eq!(client.eval(&format!("{FIELD}.value")), "", "{key} is typed in the field at /{path}");
            client.press("Escape");
            is_shut(&mut client);
            client.until("document.activeElement === document.querySelector('nav[aria-label=\"Home\"] a')");
        }
    }
    client.goto(web.origin());
    client.shows("Your work");
    client.click("Find a page");
    is_open(&mut client);
    client.press("Escape");
    is_shut(&mut client);
    client.until("document.activeElement.tagName === 'BUTTON' && document.activeElement.textContent.includes('Find a page')");
}

#[test]
fn ac135e_neither_key_opens_the_box_while_something_is_typed_in_a_field() {
    let s = store();
    s.write("projects/route.md", &project("Route a/b", &[]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    client.shows("Find a page");
    client.goto(&format!("{}/lists/projects", web.origin()));
    client.shows("Route a/b");
    let field = "document.querySelector('input[placeholder=\"Narrow down\"]')";
    client.eval(&format!("{field}.focus()"));
    client.keys("a/b");
    client.press("Control+k");
    client.until(&format!("{field}.value === 'a/b'"));
    assert_eq!(client.eval("document.querySelector('[role=\"dialog\"]') === null"), true);
    client.eval(&format!("{field}.blur()"));
    client.press("/");
    is_open(&mut client);
    client.keys("a/b");
    client.until(&format!("{FIELD}.value === 'a/b'"));
}

#[test]
fn ac135e_a_session_gets_both_keys() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    s.write("projects/x.md", &project("Route planner", &[]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    client.shows("Find a page");
    client.goto(&format!("{}/projects/x.md", web.origin()));
    client.shows("Start a session");
    client.choose("button", "Start a session");
    client.shows("ready");
    client.keys("a/b");
    client.press("Control+k");
    client.shows("a/b^K");
    client.press("Enter");
    client.shows("did a/b");
    assert_eq!(client.eval("document.querySelector('[role=\"dialog\"]') === null"), true);
    client.click("Find a page");
    is_open(&mut client);
}

#[test]
fn ac135f_it_finds_by_title_and_file_name_with_every_word_somewhere_in_either_case_and_accents_aside() {
    let s = store();
    s.write("projects/harbour-cafe.md", &project("Winter hours", &[]));
    s.write("projects/opening.md", &project("Café of the Harbour", &[]));
    s.write("projects/other.md", &project("Berth feed", &[("summary", "The harbour café in winter")]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    finds(&mut client, "HARBOUR cafe", &[&["Café of the Harbour"], &["Winter hours"]]);
    finds(&mut client, "wint harb", &[&["Winter hours"]]);
    finds(&mut client, "cÄfe  opening", &[&["Café of the Harbour"]]);
    finds_none(&mut client, "feed winter");
    finds(&mut client, "feed", &[&["Berth feed", "The harbour café in winter"]]);
    finds_none(&mut client, "projects");
}

#[test]
fn ac135f_open_pages_come_first_then_titles_that_start_with_the_words_then_by_title() {
    let s = store();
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
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    find(&mut client, "PORT");
    titles_are(
        &mut client,
        &["Port of call", "port plan", "A port plan", "The plan of a port", "The port b", "Port a done", "An old port"],
    );
    find(&mut client, "port pl");
    titles_are(&mut client, &["port plan", "A port plan", "The plan of a port"]);
    find(&mut client, "plan port");
    titles_are(&mut client, &["A port plan", "port plan", "The plan of a port"]);
}

#[test]
fn ac135f_arrow_keys_choose_and_enter_opens_and_at_most_twenty_are_shown_with_how_many_more() {
    let s = store();
    for n in 0..23 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    find(&mut client, "going");
    client.until(&format!("({ROWS}).length === 20 && ({ROWS})[19][0] === 'Going 19'"));
    client.until(
        "(() => {
            const said = document.querySelector('[role=\"dialog\"]').innerText.split('\\n').map((line) => line.trim());
            return said.some((line) => /^(And )?3 more/.test(line));
        })()",
    );
    client.until(&format!("{CHOSEN}?.textContent.includes('Going 00')"));
    client.press("ArrowDown");
    client.press("ArrowDown");
    client.press("ArrowDown");
    client.press("ArrowUp");
    client.until(&format!("{CHOSEN}?.textContent.includes('Going 02')"));
    is_open(&mut client);
    client.press("Enter");
    client.until("location.pathname === '/projects/p02.md'");
    is_shut(&mut client);
    client.shows("Going 02");

    open(&mut client);
    client.keys("going 17");
    client.press("Enter");
    client.until("location.pathname === '/projects/p17.md'");
    is_shut(&mut client);
    open(&mut client);
    find(&mut client, "going 05");
    titles_are(&mut client, &["Going 05"]);
    client.until(
        "(() => {
            const row = document.querySelector('[role=\"dialog\"] [role=\"option\"]');
            row?.click();
            return row !== null;
        })()",
    );
    client.until("location.pathname === '/projects/p05.md'");
    is_shut(&mut client);
}

#[track_caller]
fn note_answers(client: &mut Client) {
    client.eval(
        "(() => {
            const real = globalThis.fetch;
            globalThis.fetch = async (at, given) => {
                const answer = await real(at, given);
                await answer.clone().text();
                if (at === '/api/find') globalThis.answered = given.body;
                return answer;
            };
            return true;
        })()",
    );
}

#[track_caller]
fn answered(client: &mut Client, words: &str) {
    client.until(&format!("globalThis.answered?.includes({})", json!(json!(words).to_string())));
}

#[track_caller]
fn hold_answers(client: &mut Client) {
    client.eval(
        "(() => {
            const real = globalThis.fetch;
            const held = new Promise((free) => { globalThis.freed = free; });
            globalThis.fetch = (at, given) => real(at, given).then((answer) => held.then(() => answer));
            return true;
        })()",
    );
}

#[test]
fn ac135f_the_page_chosen_stays_chosen_when_the_answer_for_the_last_letter_comes_after_the_arrow_key() {
    let s = store();
    for (name, title) in [("home", "Goin home"), ("p0", "Going 0"), ("p1", "Going 1"), ("p2", "Going 2")] {
        s.write(&format!("projects/{name}.md"), &project(title, &[]));
    }
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    find(&mut client, "goin");
    titles_are(&mut client, &["Goin home", "Going 0", "Going 1", "Going 2"]);
    client.until(&format!("{CHOSEN}?.textContent.includes('Goin home')"));
    hold_answers(&mut client);
    client.keys("g");
    client.press("ArrowDown");
    client.press("ArrowDown");
    client.until(&format!("{CHOSEN}?.textContent.includes('Going 1')"));
    client.eval("(globalThis.freed(), true)");
    titles_are(&mut client, &["Going 0", "Going 1", "Going 2"]);
    client.until(&format!("{CHOSEN}?.textContent.includes('Going 1')"));
    client.press("Enter");
    client.until("location.pathname === '/projects/p1.md'");
}

#[test]
fn ac135f_enter_opens_the_page_chosen_even_when_the_late_answer_no_longer_holds_it() {
    let s = store();
    for (name, title) in [("home", "Goin home"), ("p0", "Going 0")] {
        s.write(&format!("projects/{name}.md"), &project(title, &[]));
    }
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    find(&mut client, "goin");
    client.until(&format!("{CHOSEN}?.textContent.includes('Goin home')"));
    hold_answers(&mut client);
    client.keys("g");
    client.press("ArrowDown");
    client.press("ArrowUp");
    client.until(&format!("{CHOSEN}?.textContent.includes('Goin home')"));
    client.press("Enter");
    client.eval("(globalThis.freed(), true)");
    client.until("location.pathname.startsWith('/projects/')");
    assert_eq!(client.eval("location.pathname"), "/projects/home.md");
}

#[test]
fn ac135g_with_nothing_typed_it_shows_the_six_worked_on_last_by_the_clock_of_activity_without_reviews_or_evidence() {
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
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-08 — mine"]).replace("title: Evidence", "title: Praise"));
    s.write("resources/n-abc124.md", &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nWords.\n"));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    client.goto(&format!("{}/projects/one.md", web.origin()));
    client.shows("Your work");
    open(&mut client);
    let lately: &[&[&str]] =
        &[&["One", "Sail far"], &["four"], &["Two", "Second of them"], &["six"], &["Sail far"], &["seven"]];
    rows_are(&mut client, lately);
    client.shows("Worked on lately");
    let told = told_since(&mut client, "Second of them");
    assert!(!told.iter().any(|heard| heard.body.contains("n-abc12") || heard.body.contains("Praise")), "{told:?}");
    find(&mut client, "zebra");
    client.shows(NONE);
    client.gone("Worked on lately");
    client.press("Control+a");
    client.press("Delete");
    rows_are(&mut client, lately);
}

#[track_caller]
fn told_since(client: &mut Client, words: &str) -> Vec<Heard> {
    let told: Vec<Heard> = client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")).collect();
    assert!(told.iter().any(|heard| heard.body.contains(words)), "no answer holds {words:?}: {told:?}");
    told
}

fn reviewed() -> Sandbox {
    let s = store();
    s.write("resources/pat.md", &resource("Pat Doe", "active", &[("tags", "[person]"), ("summary", "Staff engineer")]));
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-02 — shipped the zeppelin"]));
    s.write(
        "resources/n-abc124.md",
        &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nA zeppelin of a year.\n")
            .replace("due:", "summary: Ready for more\ndue:"),
    );
    s.write("resources/n-abc125.md", &review_page("2026-06-20", "done", Some("ghost"), CREATED, ""));
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-02 — a zeppelin of mine"]));
    s.write("resources/my-year.md", &review_page("2026-12-31", "planned", Some("me"), CREATED, "").replace("\"[[me]]\"", "me"));
    s
}

#[test]
fn ac135h_a_row_has_the_title_and_the_page_above_or_the_summary_and_a_review_only_whom_it_is_about() {
    let s = reviewed();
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
    let mut client = let_in(&s, &web, "light");
    client.shows("Your work");
    client.goto(&format!("{}/projects/bare.md", web.origin()));
    client.shows("Your work");
    note_answers(&mut client);
    open(&mut client);
    finds(&mut client, "boat", &[&["Bare boat"], &["Child boat", "Of its own"], &["One boat", "Sail far"]]);
    finds(&mut client, "sail", &[&["Sail far", "To the zeppelin"]]);
    finds(&mut client, "review", &[&["Review", "About you"], &["Review", "About Pat Doe"], &["Review", "About ghost"]]);
    answered(&mut client, "review");
    finds(&mut client, "evidence", &[&["Evidence", "About you"], &["Evidence", "About Pat Doe"]]);
    answered(&mut client, "evidence");
    finds(
        &mut client,
        "doe pat",
        &[
            &["1:1 with Pat Doe"],
            &["Evidence", "About Pat Doe"],
            &["Pat Doe", "Staff engineer"],
            &["Review", "About Pat Doe"],
        ],
    );
    answered(&mut client, "doe pat");
    finds(&mut client, "2026-12-09", &[&["1:1 with Pat — 2026-12-09", "1:1 with Pat Doe"]]);
    finds(&mut client, "review pat", &[&["Review", "About Pat Doe"]]);
    answered(&mut client, "review pat");
    finds(&mut client, "doe evid", &[&["Evidence", "About Pat Doe"]]);
    answered(&mut client, "doe evid");
    finds_none(&mut client, "zeppelin");
    finds(&mut client, "sail", &[&["Sail far", "To the zeppelin"]]);
    finds_none(&mut client, "ready for more");
    let mut searched = Vec::new();
    for heard in told_since(&mut client, "To the zeppelin") {
        for held in ["Ready for more", "shipped", "2026-12-20", "of a year"] {
            assert!(!heard.body.contains(held), "{held:?} is told: {}", heard.body);
        }
        let typed: Value = serde_json::from_str(&heard.posted).unwrap_or_default();
        let found: Value = serde_json::from_str(&heard.body).unwrap_or_default();
        let (Some(words), Some(rows)) = (typed["words"].as_str(), found["rows"].as_array()) else { continue };
        let others: Vec<&Value> = rows.iter().filter(|row| row["title"] != "Leading people").collect();
        assert!(!json!(others).to_string().contains("Leading people"), "the page above a review is told: {found}");
        searched.push(words.to_owned());
    }
    for words in ["review", "evidence", "doe pat", "review pat", "doe evid"] {
        assert!(searched.iter().any(|typed| typed == words), "{words:?} was not heard: {searched:?}");
    }
}

const EVERYTHING_KEPT: &str = "indexedDB.databases().then(async (databases) => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, databases, await caches.keys(),
]))";

#[test]
fn ac135i_what_is_typed_goes_in_the_body_with_the_token_and_is_kept_by_neither_side() {
    let s = store();
    s.write("projects/route.md", &project("Route planner", &[]));
    s.write("projects/sea.md", &project("Quixoti", &[]));
    let before = s.tree();
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    client.keys("quixoti");
    titles_are(&mut client, &["Quixoti"]);
    client.keys("c");
    client.shows(NONE);
    let traffic = client.traffic();
    let carries: Vec<&Heard> = traffic.iter().filter(|heard| heard.posted.contains("quixotic")).collect();
    assert!(!carries.is_empty(), "no request's body holds what was typed");
    let token = client.eval("sessionStorage.getItem('pinax.token')").as_str().expect("a token").to_owned();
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
        assert!(!heard.posted.contains("quix") || carries.iter().any(|other| other.url == heard.url), "{}", heard.url);
    }
    let is_kept = |client: &mut Client| {
        let kept = client.eval(EVERYTHING_KEPT).as_str().expect("text").to_owned();
        let past = format!("{:?}", client.history());
        ["quix", "anner rou"].iter().any(|typed| kept.contains(typed) || past.contains(typed))
    };
    assert!(!is_kept(&mut client));
    client.press("Escape");
    is_shut(&mut client);
    assert!(!is_kept(&mut client));
    open(&mut client);
    assert_eq!(client.eval(&format!("{FIELD}.value")), "");
    titles_are(&mut client, &["Quixoti", "Route planner"]);
    find(&mut client, "anner rou");
    titles_are(&mut client, &["Route planner"]);
    client.press("Enter");
    client.until("location.pathname === '/projects/route.md'");
    assert!(!is_kept(&mut client));
    client.back();
    client.shows("Wednesday 9 December");
    is_shut(&mut client);
    assert_eq!(client.complaints(), Vec::<String>::new());
    let run = web.interrupt();
    assert!(!format!("{}{}", run.stdout, run.stderr).contains("quix"), "{} {}", run.stdout, run.stderr);
    assert_eq!(s.tree(), before);
    let written = s.shell("grep -rlE 'quixotic|anner rou' .", &[]);
    assert_eq!((written.code, written.stdout.as_str()), (1, ""), "{}", written.stderr);
}

#[test]
fn ac142b_once_the_run_ended_the_box_says_so() {
    let s = clean_store(NOW);
    s.write("projects/route.md", &project("Route planner", &[]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    web.interrupt().ok();
    client.shows("This is the page as it was at");
    open(&mut client);
    client.keys("route");
    client.until("document.querySelector('[role=\"dialog\"]').innerText.includes('Pinax has stopped.')");
    assert_eq!(client.eval(ROWS), json!([]));
}

#[test]
fn ac135i_of_a_locked_store_nothing_is_found() {
    let s = clean_store(NOW);
    s.write("projects/secret.md", &project("Secret project", &[]));
    s.commit_on("2026-12-08", "a project");
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    finds(&mut client, "secret", &[&["Secret project"]]);
    client.press("Escape");
    is_shut(&mut client);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    client.reload();
    client.shows("Your store is locked");
    note_answers(&mut client);
    open(&mut client);
    client.keys("secret");
    answered(&mut client, "secret");
    client.until(&format!("{FIELD}.value === 'secret'"));
    client.until("document.querySelector('[role=\"dialog\"]').innerText.trim() !== 'Find a page'");
    assert_eq!(client.eval(ROWS), json!([]));
    let told = client.traffic();
    assert!(told.iter().any(|heard| heard.posted.contains("secret")), "the locked store was not asked");
    assert!(!told.iter().any(|heard| heard.body.contains("Secret") || heard.body.contains("projects/secret")));
}

#[test]
fn ac135i_a_store_locked_while_the_box_is_open_takes_what_was_found_away() {
    let s = clean_store(NOW);
    s.write("projects/secret.md", &project("Secret project", &[]));
    s.commit_on("2026-12-08", "a project");
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    open(&mut client);
    finds(&mut client, "secret", &[&["Secret project"]]);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.until(&format!("({ROWS}).length === 0"));
    client.gone("Secret project");
    client.until(&format!("{FIELD}?.value === 'secret'"));
}

#[test]
fn ac135e_no_wcag_violation_in_the_box_in_light_or_dark() {
    let s = reviewed();
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        opens_the_day(&mut client, &web, scheme);
        open(&mut client);
        client.shows("Worked on lately");
        assert_eq!(client.violations(), json!([]), "with nothing typed, in {scheme}");
        find(&mut client, "pat");
        client.shows("About Pat Doe");
        client.until(&format!("{CHOSEN} !== null"));
        assert_eq!(client.violations(), json!([]), "with rows, in {scheme}");
        client.resize(400, 700);
        find(&mut client, "zebra");
        client.shows(NONE);
        assert_eq!(client.violations(), Value::from(Vec::<Value>::new()), "with none, in {scheme}");
        assert_eq!(client.complaints(), Vec::<String>::new());
    }
}

#[test]
fn ac147a_when_nothing_is_found_the_words_can_be_captured() {
    let s = store();
    s.hooked_store();
    s.write("projects/route.md", &project("Route planner", &[]));
    s.commit_all_past_the_gate("store: a page");
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    client.goto(&format!("{}/projects/route.md", web.origin()));
    client.offers("heading", "Route planner");
    let offers = "[...document.querySelectorAll('[role=\"dialog\"] button')].filter((at) => at.textContent.trim() === 'Capture these words')";
    open(&mut client);
    client.shows("Worked on lately");
    assert_eq!(client.eval(&format!("{offers}.length")), 0, "nothing is typed yet");
    finds(&mut client, "route", &[&["Route planner"]]);
    assert_eq!(client.eval(&format!("{offers}.length")), 0, "a page is found");
    finds_none(&mut client, "Paint the hull");
    client.until(&format!("{offers}.length === 1"));
    client.press("Tab");
    client.until("document.activeElement.textContent.trim() === 'Capture these words'");
    client.press("Enter");
    let field = "document.querySelector('[role=\"dialog\"] textarea')";
    client.until(&format!("{field} !== null && document.activeElement === {field}"));
    assert_eq!(client.eval(&format!("{field}.value")), "Paint the hull");
    client.shows("What is it?");
    client.press("Control+Enter");
    client.shows("Captured");
    is_shut(&mut client);
    let held = s.git(&["show", "--textconv", "--format=", "HEAD", "--", "raw/inbox"]).ok().stdout;
    assert!(held.contains("+Paint the hull\n") && held.contains("+about: \"[[route]]\"\n"), "{held}");
}
