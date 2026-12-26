use pinax_spec::reading::{SHAPES, above, at, bar, blocks, headings, in_order, opened, under};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Client, Sandbox, Serving, evidence_page, fm, meeting_with, review_page, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const PAT: &str = "resources/pat-doe.md";

const FIRST: &str = "resources/n-abc201.md";

const LAST: &str = "resources/n-abc202.md";

const NEXT: &str = "resources/n-abc203.md";

const SAVED: &str = "resources/n-abc210.md";

const ONE: &str = "n-abc123";

const JUDGED: &str = "What is judged";

const EVIDENCE: &str = "Evidence";

const ASSESSMENT: &str = "Your assessment";

const OUTCOME: &str = "Outcome";

const YOU_SAVED: &str = "What you saved";

const TALKS: &str = "1:1s held";

const KEPT: &str = "Promises you kept";

const OTHERS: &str = "Other reviews";

const BLANK: &str = "\n## What is judged\n\n## Assessment\n\n## Evidence\n\n## Outcome\n";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

fn person(name: &str, extra: &str) -> String {
    fm(name, "resource", "active", &["person"], extra)
}

fn store() -> Sandbox {
    let s = clean_store(NOW);
    s.write("pinax.toml", TAGS);
    s.write("areas/crew.md", &page("The crew", "area", "active", "2026-12-01", &[]));
    s.write(PAT, &person("Pat Doe", "parent: \"[[crew]]\"\n"));
    s.write("resources/sam-roe.md", &person("Sam Roe", ""));
    s
}

fn saved(lines: &[&str]) -> String {
    evidence_page(Some("pat-doe"), lines).replace("created: 2026-12-01", "created: 2025-07-01")
}

fn of_pat(due: &str, status: &str, body: &str) -> String {
    review_page(due, status, Some("pat-doe"), "2026-06-01", body).replace("Review", "Pat judged")
}

fn reviewed(s: &Sandbox) {
    s.write(SAVED, &saved(&["- 2026-12-02 — shipped the memo"]));
    s.write(FIRST, &of_pat("2026-01-20", "done", "\n## Outcome\n\nStays a mate.\n"));
    s.write(LAST, &of_pat("2026-07-20", "done", "\n## Outcome\n\nMade a captain.\n"));
    s.write(NEXT, &of_pat("2026-12-22", "planned", BLANK));
}

fn said(client: &mut Client, list: &str) -> Vec<String> {
    client.items(list).iter().map(|leaves| leaves.join(" ")).collect()
}

const ENTRIES: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].map((at) =>
    [at.pathname, at.innerText.split(/\\s+/).filter(Boolean).join(' '), at.getAttribute('aria-current') === 'page'])";

fn wide(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Wednesday 9 December");
    client
}

fn marked(client: &mut Client) -> Vec<Value> {
    let entries = client.eval(ENTRIES).as_array().expect("a list").clone();
    entries.into_iter().filter(|entry| entry[2] == true).map(|entry| entry[1].clone()).collect()
}

#[track_caller]
fn narrow(client: &mut Client, words: &str) {
    client.eval(
        "[...document.querySelectorAll('input[placeholder=\"Narrow down\"]')].find((at) => at.checkVisibility()).select()",
    );
    client.press("Delete");
    client.keys(words);
}

#[track_caller]
fn count(client: &mut Client, count: usize) {
    client.until(&format!("({ENTRIES}).some(([, entry]) => entry === 'Reviews {count}')"));
}

fn path_of(client: &mut Client) -> String {
    client.eval("location.pathname").as_str().expect("a path").to_owned()
}

fn opens(client: &mut Client, row: &str) -> Value {
    client.eval(&format!(
        "[...document.querySelectorAll('main li')].filter((at) => at.textContent.includes({row:?}))
            .map((at) => at.querySelector('a')?.pathname ?? null)"
    ))
}

#[track_caller]
fn nothing_told(client: &mut Client, untold: &[&str]) {
    for heard in client.traffic().into_iter().filter(|heard| !heard.url.contains("/assets/")) {
        for words in untold {
            assert!(!heard.body.contains(words), "{words:?} is told by {}: {}", heard.url, heard.body);
        }
    }
}

fn many() -> Sandbox {
    let s = store();
    reviewed(&s);
    s.write("pinax.toml", &format!("{TAGS}[reviews]\ncycle = \"6m\"\nanchor = 2026-12-15\n"));
    let sam = review_page("2026-12-05", "planned", Some("sam-roe"), "2026-11-01", "\nSecretly judged.\n");
    s.write("resources/n-abc204.md", &sam);
    let cycle = |anchor: &str| format!("review_cycle: 6m\nreview_anchor: {anchor}\n");
    s.write("resources/ada-lind.md", &person("Ada Lind", &cycle("2026-12-23")));
    s.write("resources/kim-berg.md", &person("Kim Berg", &cycle("2026-12-24")));
    s.write("resources/my-spring.md", &review_page("2026-04-10", "archived", None, "2026-03-01", ""));
    s
}

#[test]
fn ac140a_the_side_bar_has_reviews_and_its_list_those_coming_by_date_then_those_past() {
    let s = many();
    let web = s.serve(&[]);
    let mut client = wide(&s, &web);
    count(&mut client, 4);
    client.follow("Reviews 4");
    client.shows("Coming");
    assert_eq!(path_of(&mut client), "/lists/reviews");
    let entries = client.eval(ENTRIES).as_array().expect("a list").clone();
    let entries: Vec<_> = entries.iter().map(|entry| (entry[0].clone(), entry[1].clone(), entry[2] == true)).collect();
    let last = [
        ("/lists/meetings", "Meetings 0", false),
        ("/lists/reviews", "Reviews 4", true),
        ("/lists/other", "Other pages 0", false),
    ];
    assert_eq!(entries[entries.len() - 3..], last.map(|(path, name, is_open)| (json!(path), json!(name), is_open)));
    assert_eq!(headings(&mut client), ["Coming", "Past"]);
    client.lists(
        "Coming",
        &[
            &["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
            &["Your review", "No page yet", "Due in 6 days"],
            &["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
            &["Review of Ada Lind", "No page yet", "Due 23 December"],
        ],
    );
    client.lists(
        "Past",
        &[
            &["Review of Pat Doe", "Covers 21 January 2026 to 20 July", "20 July"],
            &["Your review", "Covers 1 March 2026 to 10 April 2026", "10 April 2026"],
            &["Review of Pat Doe", "Covers 1 July 2025 to 20 January 2026", "20 January 2026"],
        ],
    );
    assert_eq!(opens(&mut client, "Review of Ada Lind"), json!(["/resources/ada-lind.md"]));
    assert_eq!(opens(&mut client, "Your review"), json!([null, "/resources/my-spring.md"]));
    assert_eq!(client.eval("document.title"), "Reviews");
    nothing_told(&mut client, &["Pat judged", "ecretly", "captain", "a mate", "shipped"]);
    client.click("Review of Sam Roe");
    client.shows("Secretly judged.");
    assert_eq!(path_of(&mut client), "/resources/n-abc204.md");
    assert_eq!(marked(&mut client), ["Reviews 4"], "a review marks its list");
    at(&mut client, &web, SAVED, "shipped the memo");
    client.until(&format!("({ENTRIES}).length > 0"));
    assert_eq!(marked(&mut client), ["Reviews 4"], "and so does evidence");
}

#[test]
fn ac140a_the_list_narrows_keeps_its_place_and_shows_a_change_with_no_reload() {
    let s = many();
    for n in 0..22 {
        let due = format!("2025-{:02}-{:02}", 1 + n / 2, 5 + n % 2 * 9);
        s.write(&format!("resources/old-{n:02}.md"), &review_page(&due, "done", None, "2025-01-01", ""));
    }
    let web = s.serve(&[]);
    let mut client = wide(&s, &web);
    at(&mut client, &web, "lists/reviews", "Show 5 more");
    client.eval("globalThis.neverReloaded = true");
    assert_eq!(client.items("Past").len(), 20);
    narrow(&mut client, "doe pát");
    client.lists("Coming", &[&["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"]]);
    assert_eq!(client.items("Past").len(), 2);
    client.click("20 July");
    client.shows("Made a captain.");
    client.back();
    client.shows("Coming");
    assert_eq!(client.items("Past").len(), 2, "what was typed is still there");
    narrow(&mut client, "");
    client.shows("Your review");
    s.write(NEXT, &of_pat("2026-12-22", "done", "\n## Outcome\n\nWell done.\n"));
    client.until("document.querySelectorAll('main section')[1]?.textContent.includes('22 December')");
    count(&mut client, 3);
    assert_eq!(client.items("Coming").len(), 3);
    s.write("resources/n-abc205.md", &review_page("2026-12-23", "planned", Some("ada-lind"), "2026-12-01", ""));
    client.shows("Covers 1 December to 23 December");
    count(&mut client, 3);
    for says in ["Changed", "Just added", "Removed", "New", "What it said before", "Changed just now"] {
        assert!(!client.leaves().iter().any(|leaf| leaf == says), "on a list nothing is marked: {says}");
    }
    assert_eq!(client.eval("document.querySelectorAll('main mark').length"), 0, "nor highlighted");
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

#[test]
fn ac140a_the_day_says_the_time_a_review_covers_as_the_list_does() {
    let s = store();
    s.write(LAST, &of_pat("2026-07-20", "done", ""));
    s.write(NEXT, &of_pat("2026-12-15", "planned", BLANK));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("Covers 21 July to 15 December");
    at(&mut client, &web, "lists/reviews", "Covers 21 July to 15 December");
}

#[test]
fn ac140a_an_open_review_is_soon_from_a_week_ahead_and_says_today() {
    let s = store();
    let dues = [
        ("2026-12-09", "Today"),
        ("2026-12-10", "Due tomorrow"),
        ("2026-12-16", "Due in 7 days"),
        ("2026-12-17", "Due 17 December"),
        ("2027-01-05", "Due 5 January"),
        ("2027-06-10", "Due 10 June"),
        ("2027-06-11", "Due 11 June 2027"),
        ("2026-12-08", "1 day late"),
    ];
    for (due, _) in dues {
        s.write(&format!("resources/{due}.md"), &person(&format!("Due {due}"), ""));
        s.write(&format!("resources/of-{due}.md"), &review_page(due, "planned", Some(due), "2026-12-01", BLANK));
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/reviews", "Coming");
    let rows = client.items("Coming");
    assert_eq!(rows.len(), dues.len());
    for (due, told) in dues {
        let row = rows.iter().find(|row| row[0] == format!("Review of Due {due}")).expect("a row");
        assert_eq!(row[2], told, "due {due}");
    }
}

#[test]
fn ac140a_a_review_of_nobody_is_named_by_whom_it_names_and_one_with_no_date_is_last() {
    let s = store();
    reviewed(&s);
    let lost = review_page("2026-12-25", "planned", Some("nobody"), "2026-12-01", BLANK);
    s.write("resources/n-abc206.md", &lost.replace("Review", "Judged weak"));
    let undated = of_pat("2026-12-05", "planned", BLANK).replace("due: 2026-12-05\n", "");
    s.write("resources/n-abc207.md", &undated);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/reviews", "Coming");
    client.lists(
        "Coming",
        &[
            &["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
            &["Review of nobody", "Covers 1 December to 25 December", "Due 25 December"],
            &["Review of Pat Doe"],
        ],
    );
    nothing_told(&mut client, &["Judged weak"]);
    at(&mut client, &web, NEXT, OTHERS);
    let others = ["20 July Finished", "20 January 2026 Finished", "No date yet To come"];
    assert_eq!(said(&mut client, OTHERS), others);
}

#[test]
fn ac140a_a_review_s_dates_have_their_year_only_when_more_than_half_a_year_away() {
    let s = store();
    for (due, created) in [("2026-06-09", "2026-06-08"), ("2026-06-08", "2025-12-31")] {
        let own = review_page(due, "done", None, created, "");
        s.write(&format!("resources/of-{due}.md"), &own);
    }
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/reviews", "Past");
    client.lists(
        "Past",
        &[
            &["Your review", "Covers 9 June to 9 June", "9 June"],
            &["Your review", "Covers 31 December 2025 to 8 June 2026", "8 June 2026"],
        ],
    );
}

fn blank_review(s: &Sandbox) -> String {
    let made = s.pinax(&["new", "resource", "--perf-review", "--subject", "pat-doe", "--due", "2026-12-22"]).ok();
    made.stdout.lines().last().expect("a path").to_owned()
}

#[test]
fn ac140b_an_open_review_says_what_is_still_to_be_written_part_by_part() {
    let s = store();
    let review = blank_review(&s);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, &review, "Review of Pat Doe");
    assert_eq!(above(&mut client), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
    let parts = [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME];
    assert_eq!(bar(&mut client), parts);
    assert_eq!(headings(&mut client), parts, "with no other review nothing stands beside it");
    in_order(
        &mut client,
        &[
            "Review of Pat Doe",
            "Open",
            "Covers 9 December to 22 December",
            "Due 22 December, in 13 days",
            "Your assessment is still to be written.",
            JUDGED,
        ],
    );
    assert_eq!(under(&mut client, JUDGED), ["Not written yet."]);
    assert_eq!(under(&mut client, EVIDENCE), ["Nothing gathered yet."]);
    assert_eq!(under(&mut client, ASSESSMENT), ["Not written yet."]);
    assert_eq!(under(&mut client, OUTCOME), ["It comes after the talk."]);
    let text = client.text();
    for untold in ["<!--", "TODO", "Planned", "Performance review"] {
        assert!(!text.contains(untold), "{untold:?} in {text}");
    }
}

#[test]
fn ac140b_the_assessment_once_begun_stands_above_the_evidence_and_the_bar_follows() {
    let s = store();
    reviewed(&s);
    let body = |assessment: &str, outcome: &str| {
        format!(
            "\nBefore it all.\n\n## Salary\n\nIn March.\n\n## Evidence\n\n## Outcome\n\n{outcome}\n\n## Assessment\n\n\
             {assessment}\n\n## What is judged\n\nThe [[crew|crew's]] ladder.\n\n## Doubts\n\nNone.\n"
        )
    };
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body("<!-- Your own text, written before the review. -->", "")));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, "Before it all.");
    client.eval("globalThis.neverReloaded = true");
    let begun = [JUDGED, ASSESSMENT, EVIDENCE, OUTCOME, "Salary", "Doubts"];
    assert_eq!(bar(&mut client), [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME, "Salary", "Doubts"]);
    assert_eq!(under(&mut client, JUDGED), ["The", "crew's", "ladder."]);
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body("Leads *well*.", "")));
    client.shows("Your assessment has begun. The outcome comes after the talk.");
    assert_eq!(bar(&mut client), begun);
    assert_eq!(blocks(&mut client, ADDED), ["Leads well ."], "the assessment");
    assert_eq!(blocks(&mut client, CHANGED).len(), 1, "what the band says of it");
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.back();
    client.shows("Before it all.");
    assert_eq!([CHANGED, ADDED].map(|says| blocks(&mut client, says).len()), [0, 0]);
    assert_eq!(under(&mut client, ASSESSMENT), ["Leads", "well", "."]);
    assert_eq!(headings(&mut client), [&begun[..], &[OTHERS]].concat());
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

#[test]
fn ac140b_the_band_says_when_it_is_due_or_how_late_and_what_is_missing() {
    let s = store();
    let written = "\n## Assessment\n\nLeads well.\n";
    let both = "\n## Assessment\n\nLeads well.\n\n## Outcome\n\nA captain.\n";
    let (to_write, begun) =
        ("Your assessment is still to be written.", "Your assessment has begun. The outcome comes after the talk.");
    let missing = "Only the outcome is missing.";
    let bands = [
        ("2027-01-05", BLANK, "Due 5 January, in 27 days", to_write),
        ("2026-12-10", written, "Due 10 December, in 1 day", begun),
        ("2026-12-09", written, "Due 9 December, today", missing),
        ("2026-12-08", BLANK, "Due 8 December, 1 day late", to_write),
        ("2026-12-05", written, "Due 5 December, 4 days late", missing),
        ("2026-12-05", both, "Due 5 December, 4 days late", "The assessment and the outcome are written."),
    ];
    let path = |nth: usize| format!("resources/of-{nth}.md");
    for (nth, (due, body, ..)) in bands.iter().enumerate() {
        s.write(&path(nth), &of_pat(due, "planned", body));
    }
    let undated = of_pat("2026-12-05", "planned", BLANK).replace("due: 2026-12-05\n", "");
    s.write(NEXT, &undated);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (nth, (_, _, when, state)) in bands.iter().enumerate() {
        at(&mut client, &web, &path(nth), when);
        in_order(&mut client, &["Open", when, state, JUDGED]);
    }
    at(&mut client, &web, NEXT, to_write);
    let text = client.text();
    assert!(!text.contains("Covers") && !text.contains("Due"), "{text}");
    assert_eq!(under(&mut client, EVIDENCE), ["Nothing is gathered without a due date."]);
}

fn owed(uuid: u8, summary: &str, tags: &[&str], created: &str) -> Value {
    let mut task = task(&format!("{uuid:08}-1111-4111-8111-111111111111"), 1, tags, "");
    task["summary"] = json!(summary);
    task["created"] = json!(format!("{created}T10:00:00Z"));
    task
}

fn kept(uuid: u8, summary: &str, tags: &[&str], resolved: &str) -> Value {
    let mut task = owed(uuid, summary, tags, "2026-07-01");
    task["status"] = json!("resolved");
    task["resolved"] = json!(format!("{resolved}T10:00:00Z"));
    task
}

fn texts(of: &Value, key: &str) -> Vec<String> {
    of.as_array().expect("a list").iter().map(|one| one[key].as_str().expect("a text").to_owned()).collect()
}

fn gathered() -> Sandbox {
    let s = store();
    reviewed(&s);
    s.write("projects/route.md", &project("The route", &[]));
    let mut lines = vec![
        "- 2026-12-02 — shipped the memo — [[route]]".to_owned(),
        "- 2026-12-05 — sat with **Sam** until it held (from [[sam-roe]])".to_owned(),
    ];
    lines.extend((1..=8).rev().map(|n| format!("- 2026-11-{n:02} — line {n}")));
    lines.push("- 2026-07-20 — before it".to_owned());
    s.write(SAVED, &saved(&lines.iter().map(String::as_str).collect::<Vec<_>>()));
    s.write(&format!("resources/{ONE}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    for n in 1..=16 {
        let date = format!("2026-10-{:02}", n + 10);
        let met = meeting_with(ONE, &date, "done", &["What was said"], &[]);
        s.write(&format!("resources/{ONE}/{date}-{ONE}.md"), &met);
    }
    let theirs = ["they-wait", "pat-doe"];
    s.tasks(&json!([
        owed(1, "Ask for a room", &theirs, "2026-12-07"),
        owed(2, "Two names", &["i-wait", "pat-doe"], "2026-12-04"),
        owed(3, "Of someone else", &["they-wait", "sam-roe"], "2026-12-04"),
        owed(4, "Read the chart", &theirs, "2026-12-01"),
        owed(5, "The keys back", &["i-wait", "pat-doe"], "2026-12-08"),
    ]));
    let mut done: Vec<Value> =
        (1..=8).map(|n| kept(10 + n, &format!("Promise {n}"), &theirs, &format!("2026-09-{:02}", n + 10))).collect();
    done.push(kept(30, "Too long ago", &theirs, "2026-07-19"));
    s.resolved(&json!(done));
    s
}

#[test]
fn ac140c_the_evidence_of_a_person_s_review_is_what_pinax_perf_gathers_in_groups_the_newest_first() {
    let s = gathered();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, YOU_SAVED);
    in_order(
        &mut client,
        &[EVIDENCE, YOU_SAVED, "10", TALKS, "16", KEPT, "8", "Pat owes you", "2", "You owe Pat", "2", ASSESSMENT],
    );
    let rows = said(&mut client, YOU_SAVED);
    assert_eq!(rows.len(), 8);
    assert_eq!(rows[..3], ["sat with Sam until it held From Sam Roe 5 December", "shipped the memo The route 2 December", "line 8 8 November"]);
    assert_eq!(client.items(TALKS).len(), 15);
    assert_eq!(client.items(TALKS)[0], ["26 October"]);
    assert_eq!(said(&mut client, KEPT)[..2], ["Promise 8 18 September", "Promise 7 17 September"]);
    assert_eq!(client.items(KEPT).len(), 5);
    assert_eq!(said(&mut client, "Pat owes you"), ["The keys back 1 day", "Two names 5 days"]);
    assert_eq!(said(&mut client, "You owe Pat"), ["Ask for a room 2 days", "Read the chart 8 days"]);
    client.click("Show 1 more");
    client.shows("11 October");
    client.click("Show 2 more");
    client.shows("line 1");
    client.click("Show 3 more");
    client.shows("Promise 1");
    let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
    let mut lines: Vec<String> = texts(&doc["evidence"], "text").iter().map(|text| text.replace("**", "")).collect();
    lines.swap(0, 1);
    let rows = said(&mut client, YOU_SAVED);
    assert_eq!(rows.len(), lines.len());
    assert!(lines.iter().zip(&rows).all(|(text, row)| row.starts_with(text)), "{lines:?} are not {rows:?}");
    assert_eq!(client.items(TALKS).len(), doc["meetings"].as_array().expect("a list").len());
    let mut promises = texts(&doc["tasks"]["kept"], "summary");
    promises.reverse();
    let rows: Vec<String> = client.items(KEPT).iter().map(|row| row[0].clone()).collect();
    assert_eq!(rows, promises);
    assert!(!client.text().contains("Of someone else"), "{}", client.text());
    client.follow("26 October");
    client.shows("What was said");
    assert_eq!(path_of(&mut client), format!("/resources/{ONE}/2026-10-26-{ONE}.md"));
    client.back();
    client.shows(YOU_SAVED);
    client.follow("The route");
    client.until("location.pathname === '/projects/route.md'");
}

#[test]
fn ac140c_the_evidence_of_your_own_review_is_your_work_its_history_and_your_promises() {
    let s = store();
    let under = |title: &str, status: &str, fields: &[(&str, &str)]| {
        page(title, "project", status, "2026-06-01", &[&[("parent", "[[crew]]")], fields].concat())
    };
    s.write("projects/route.md", &under("The route", "done", &[("started", "2026-07-01"), ("finished", "2026-12-08")]));
    s.write("projects/hall.md", &under("The hall", "active", &[("started", "2026-11-02")]));
    s.write("projects/far.md", &project("Not under it", &[]));
    s.write("log.md", "# Log\n\n- 2026-12-06 — [[route]]: sailed at last\n- 2026-11-03 — began [[hall]]\n- 2026-11-01 — [[far]]\n");
    let mine = review_page("2026-12-20", "planned", None, "2026-08-01", BLANK).replace("example-area", "crew");
    s.write("resources/my-year.md", &mine);
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-01 — planned a whole day"]));
    let theirs = ["they-wait", "pat-doe"];
    s.tasks(&json!([owed(1, "Send the notes", &theirs, "2026-11-25"), owed(2, "Not late", &theirs, "2026-12-08")]));
    s.resolved(&json!([kept(3, "Read the design", &theirs, "2026-12-07")]));
    s.write("resources/mine.md", &s.read("resources/mine.md").replace("created: 2026-12-01", "created: 2026-08-01"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "resources/my-year.md", YOU_SAVED);
    assert_eq!(client.eval("[...document.querySelectorAll('h1')].map((at) => at.textContent)"), json!(["Your review"]));
    assert_eq!(above(&mut client), json!([["The crew", "/areas/crew.md"]]));
    let (work, history, late) =
        ("Work started or finished", "From the history of that work", "Promises that are late");
    in_order(&mut client, &["Covers 1 August to 20 December", YOU_SAVED, work, history, KEPT, late, ASSESSMENT]);
    assert_eq!(said(&mut client, YOU_SAVED), ["planned a whole day 1 December"]);
    assert_eq!(said(&mut client, work), ["The route Finished 8 December", "The hall Started 2 November"]);
    assert_eq!(said(&mut client, history), ["sailed at last The route 6 December", "began The hall 3 November"]);
    assert_eq!(said(&mut client, KEPT), ["Read the design To Pat Doe 7 December"]);
    assert_eq!(said(&mut client, late), ["Send the notes To Pat Doe 14 days"]);
    let text = client.text();
    for untold in ["Not late", TALKS, "owe", "Not under it"] {
        assert!(!text.contains(untold), "{untold:?} in {text}");
    }
}

#[test]
fn ac140c_each_group_of_your_own_review_is_counted_and_shows_five_rows_then_the_rest() {
    let s = store();
    let mut log = "# Log\n\n".to_owned();
    for n in 1..=7 {
        let started = format!("2026-11-{n:02}");
        let fields = [("parent", "[[crew]]"), ("started", &*started)];
        s.write(&format!("projects/work-{n}.md"), &page(&format!("Work {n}"), "project", "active", "2026-06-01", &fields));
    }
    for n in 1..=8 {
        log += &format!("- 2026-10-{n:02} — [[work-1]]: step {n}\n");
    }
    s.write("log.md", &log);
    let mine = review_page("2026-12-20", "planned", None, "2026-08-01", BLANK).replace("example-area", "crew");
    s.write("resources/my-year.md", &mine);
    let late: Vec<Value> = (1..=9)
        .map(|n| owed(n, &format!("Owed {n}"), &["they-wait", "pat-doe"], &format!("2026-11-{:02}", n + 10)))
        .collect();
    s.tasks(&json!(late));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "resources/my-year.md", EVIDENCE);
    let groups = [
        ("Work started or finished", 7, "Work 7 Started 7 November", "Show 2 more", "Work 1 Started 1 November"),
        ("From the history of that work", 8, "step 8 Work 1 8 October", "Show 3 more", "step 1 Work 1 1 October"),
        ("Promises that are late", 9, "Owed 9 To Pat Doe 20 days", "Show 4 more", "Owed 1 To Pat Doe 28 days"),
    ];
    for (name, count, first, more, last) in groups {
        in_order(&mut client, &[name, &count.to_string()]);
        let rows = said(&mut client, name);
        assert_eq!((rows.len(), &*rows[0]), (5, first), "{name}");
        client.click(more);
        client.gone(more);
        let rows = said(&mut client, name);
        assert_eq!((rows.len(), &**rows.last().expect("a row")), (count, last), "{name}");
    }
}

#[test]
fn ac140c_what_the_page_holds_outside_the_kept_region_follows_and_a_group_with_nothing_is_not_there() {
    let s = store();
    s.write(SAVED, &saved(&["- 2026-12-02 — shipped the memo"]));
    s.write(NEXT, &of_pat("2026-12-22", "planned", BLANK));
    s.pinax(&["perf", NEXT, "--write"]).ok();
    let by_hand = "<!-- END generated -->\n\nBy hand: *three* thanks.";
    let kept = s.read(NEXT).replace("<!-- END generated -->", by_hand);
    s.write(NEXT, &kept.replace("<!-- BEGIN generated", "Said before it.\n\n<!-- BEGIN generated"));
    s.write(SAVED, &saved(&["- 2026-12-08 — ran the drill", "- 2026-12-02 — shipped the memo"]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, "ran the drill");
    let evidence = under(&mut client, EVIDENCE);
    let found: Vec<&str> = evidence.iter().map(String::as_str).filter(|text| !text.contains('2') && !"()".contains(text)).collect();
    assert_eq!(found, [YOU_SAVED, "ran the drill", "8 December", "shipped the memo", "Said before it.", "By hand:", "three", "thanks."]);
    let text = client.text();
    assert!(!text.contains("generated") && !text.contains("Evidence:"), "{text}");
    client.eval("globalThis.neverReloaded = true");
    s.write(SAVED, &saved(&["- 2026-12-09 — taught the crew", "- 2026-12-08 — ran the drill"]));
    client.shows("taught the crew");
    assert_eq!(said(&mut client, YOU_SAVED).len(), 3, "the line removed is told as such");
    assert_eq!(blocks(&mut client, ADDED), ["taught the crew 9 December"]);
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

#[test]
fn ac140c_when_the_task_program_cannot_say_one_line_says_so_and_why() {
    let s = gathered();
    s.unreadable_task();
    let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
    let why = doc["tasks"]["detail"].as_str().expect("why").to_owned();
    assert!(!why.is_empty());
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, &format!("Promises could not be read: {why}"));
    let text = client.text();
    assert_eq!(text.matches("Promises").count(), 1, "{text}");
    assert_eq!(client.items(YOU_SAVED).len(), 8, "the rest is there");
}

#[test]
fn ac140c_promises_that_cannot_be_read_any_more_are_not_told_as_removed_nor_as_new_once_they_can() {
    let s = gathered();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, "You owe Pat");
    s.unreadable_task();
    s.write("projects/hall.md", &project("The hall", &[]));
    client.shows("Promises could not be read: ");
    let text = client.text();
    assert!(!text.contains("Removed") && !text.contains("Pat owes you"), "{text}");
    s.readable_again();
    s.write("projects/hall.md", &project("The old hall", &[]));
    client.shows("You owe Pat");
    assert_eq!([CHANGED, ADDED].map(|says| blocks(&mut client, says).len()), [0, 0], "{}", client.text());
    s.keeps_task("Bring the rope", &["they-wait", "pat-doe"], "2026-12-08");
    client.shows("Bring the rope");
}

#[test]
fn ac140c_with_tasks_turned_off_the_line_says_so() {
    let s = gathered();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, "Promises could not be read: tasks are turned off in local.toml");
}

fn finished() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    s.write("pinax.toml", TAGS);
    s.write(PAT, &person("Pat Doe", ""));
    s.write("projects/route.md", &project("The route", &[]));
    s.write(&format!("resources/{ONE}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    s.write(&format!("resources/{ONE}/2026-12-03-{ONE}.md"), &meeting_with(ONE, "2026-12-03", "done", &[], &[]));
    s.write(SAVED, &saved(&["- 2026-12-05 — ran the drill — [[route]]", "- 2026-12-02 — shipped the memo"]));
    let body = "\n## What is judged\n\nThe ladder.\n\n## Assessment\n\nLeads well.\n\n## Evidence\n\nBy hand.\n\n\
                ## Outcome\n\nMade a captain.\n\n## Doubts\n\nNone.\n";
    s.write(LAST, &of_pat("2026-12-08", "planned", body));
    s.tasks(&json!([
        owed(2, "Two names", &["i-wait", "pat-doe"], "2026-12-04"),
        owed(4, "Ask for a room", &["they-wait", "pat-doe"], "2026-12-06"),
    ]));
    s.resolved(&json!([kept(3, "Read the design", &["they-wait", "pat-doe"], "2026-12-07")]));
    s.pinax(&["perf", LAST, "--write"]).ok();
    s
}

#[test]
fn ac140d_a_finished_review_has_its_outcome_first_and_its_evidence_as_the_page_kept_it() {
    let s = finished();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, LAST, "Leads well.");
    client.shows("Start a session");
    s.write(LAST, &s.read(LAST).replace("status: planned", "status: done"));
    s.write(SAVED, &saved(&["- 2026-12-06 — said too late", "- 2026-12-02 — reworded since"]));
    s.tasks(&json!([]));
    s.resolved(&json!([]));
    s.write(&format!("resources/{ONE}/2026-12-04-{ONE}.md"), &meeting_with(ONE, "2026-12-04", "done", &[], &[]));
    s.write(NEXT, &of_pat("2027-06-08", "planned", BLANK));
    at(&mut client, &web, LAST, "Leads well.");
    in_order(
        &mut client,
        &["Review of Pat Doe", "Finished", "8 December. It no longer changes", "Covers 1 July 2025 to 8 December"],
    );
    let parts = [OUTCOME, ASSESSMENT, JUDGED, EVIDENCE, "Doubts"];
    assert_eq!(bar(&mut client), parts);
    assert_eq!(headings(&mut client), [&parts[..], &[OTHERS]].concat());
    assert_eq!(under(&mut client, OUTCOME), ["Made a captain."]);
    assert_eq!(said(&mut client, YOU_SAVED), ["ran the drill The route 5 December", "shipped the memo 2 December"]);
    assert_eq!(client.items(TALKS), [["3 December"]]);
    assert_eq!(said(&mut client, KEPT), ["Read the design 7 December"]);
    assert_eq!(said(&mut client, "Pat owes you"), ["Two names Since 4 December"]);
    assert_eq!(said(&mut client, "You owe Pat"), ["Ask for a room Since 6 December"]);
    in_order(&mut client, &[YOU_SAVED, TALKS, KEPT, "Pat owes you", "You owe Pat", "By hand."]);
    let text = client.text();
    for untold in ["Start a session", "Due", "Open", "too late", "reworded", "still to be", "generated"] {
        assert!(!text.contains(untold), "{untold:?} in {text}");
    }
    assert_eq!(said(&mut client, OTHERS), ["8 June To come"]);
    client.follow("8 June");
    client.shows("Start a session");
}

#[test]
fn ac140d_a_part_a_finished_review_never_had_is_not_there_and_unread_lines_stay_as_kept() {
    let s = store();
    let region = "<!-- BEGIN generated: pinax perf — from 2026-01-01 to 2026-07-20, collected 2026-07-20 -->\nEvidence:\n\
                  - none in the window\nPages that started or finished:\n- [[projects/route]] — started 2026-02-01, \
                  milestones 1/2\nLog entries:\n- 2026-03-01 — [[projects/route]]\ndstask unavailable (it broke) on \
                  2026-07-20: promises not collected\n<!-- END generated -->";
    let owing = region
        .replace("dstask unavailable (it broke) on 2026-07-20: promises not collected", "A word of thanks:\n- from the *crew*\nKept:\n- Read it (since 2026-06-01) (resolved 2026-07-10)\nLate:\n- Send the notes (since 2026-07-01)")
        .replace("2026-07-20", "2025-07-20");
    let earlier = format!("\n## Evidence\n\n{owing}\n");
    s.write("resources/older.md", &review_page("2025-07-20", "done", None, "2025-01-01", &earlier));
    s.write("projects/route.md", &project("The route", &[]));
    let body = format!("\n## What is judged\n\n## Assessment\n\nWell led.\n\n## Evidence\n\n{region}\n");
    s.write("resources/mine.md", &review_page("2026-07-20", "archived", None, "2026-01-01", &body));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "resources/mine.md", "Well led.");
    assert_eq!(bar(&mut client), [ASSESSMENT, EVIDENCE]);
    assert_eq!(said(&mut client, "Work started or finished"), ["The route Started 1 February"]);
    assert_eq!(said(&mut client, "From the history of that work"), ["The route 1 March"]);
    client.shows("Promises could not be read: it broke");
    let text = client.text();
    assert!(!text.contains(YOU_SAVED) && !text.contains("none in the window"), "{text}");
    at(&mut client, &web, "resources/older.md", EVIDENCE);
    assert_eq!(said(&mut client, KEPT), ["Read it 10 July"]);
    assert_eq!(said(&mut client, "Promises that are late"), ["Send the notes Since 1 July"]);
    client.shows("A word of thanks:");
    client.shows("from the crew");
}

#[test]
fn ac140e_beside_a_review_are_the_others_of_the_same_person_by_date() {
    let s = many();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, NEXT, OTHERS);
    assert_eq!(said(&mut client, OTHERS), ["20 July Finished", "20 January 2026 Finished"]);
    client.follow("20 July");
    client.shows("Made a captain.");
    assert_eq!(path_of(&mut client), format!("/{LAST}"));
    assert_eq!(said(&mut client, OTHERS), ["22 December To come", "20 January 2026 Finished"]);
    at(&mut client, &web, "resources/n-abc204.md", "Secretly judged.");
    assert!(!client.text().contains(OTHERS), "Sam has no other: {}", client.text());
    let mine = review_page("2027-01-20", "planned", Some("me"), "2026-12-01", BLANK).replace("\"[[me]]\"", "me");
    s.write("resources/my-winter.md", &mine);
    at(&mut client, &web, "resources/my-spring.md", OTHERS);
    assert_eq!(said(&mut client, OTHERS), ["20 January To come"], "yours, and no one else's");
}

#[test]
fn ac140e_an_evidence_page_has_every_line_the_newest_first_and_whom_it_is_about() {
    let s = store();
    s.write("projects/route.md", &project("The route", &[]));
    let mut lines: Vec<String> = (1..=28).map(|n| format!("- 2026-11-{n:02} — line {n}.")).collect();
    lines.push("- 2025-03-01 — sat with **Sam** — [[route]] (from [[sam-roe]])".to_owned());
    lines.push("- a line nobody can read".to_owned());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    s.write(SAVED, &(saved(&lines) + "\n## Kept apart\n\nMore of it.\n"));
    s.write("resources/mine.md", &evidence_page(None, &["- 2026-12-01 — planned a day"]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, SAVED, "line 28.");
    assert_eq!(client.eval("[...document.querySelectorAll('h1')].map((at) => at.textContent)"), json!([EVIDENCE]));
    assert_eq!(above(&mut client), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
    in_order(&mut client, &[EVIDENCE, "About Pat Doe. The newest first", "line 28.", "line 1.", "a line nobody can read", "Kept apart"]);
    let rows = said(&mut client, "Everything saved");
    assert_eq!(rows.len(), 29, "none is folded away");
    assert_eq!(rows[0], "line 28. 28 November");
    assert_eq!(rows[28], "sat with Sam The route From Sam Roe 1 March 2025");
    client.follow("The route");
    client.until("location.pathname === '/projects/route.md'");
    at(&mut client, &web, "resources/mine.md", "planned a day");
    client.shows("About you. The newest first");
}

const EVERYTHING_KEPT: &str = "(async () => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, document.title, location.href,
    await indexedDB.databases(), await caches.keys(),
]))()";

#[test]
fn ac140h_nowhere_else_is_a_review_or_evidence_told_but_by_its_neutral_id() {
    let s = store();
    reviewed(&s);
    s.write(NEXT, &of_pat("2026-12-22", "planned", "\n## Assessment\n\nLeads well, says [[route]] of [[n-abc123]].\n"));
    let met = format!("resources/{ONE}/2026-12-09-{ONE}.md");
    s.write(SAVED, &saved(&[&format!("- 2026-12-02 — shipped the memo — [[{}]]", met.trim_end_matches(".md"))]));
    s.write("projects/route.md", &project("The route", &[]));
    s.write(&format!("resources/{ONE}.md"), &series_page("Pat and me", &["pat-doe"], ""));
    s.write(&met, &meeting_with(ONE, "2026-12-09", "planned", &["The rota"], &[]));
    let untold = ["Pat judged", "Leads well", "shipped the memo", "captain", "n-abc20", "n-abc21"];
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, shows) in [("projects/route.md", "Started"), (&*met, "The rota"), (&format!("resources/{ONE}.md"), "Every week")] {
        at(&mut client, &web, path, shows);
        let text = client.text();
        assert!(!untold.iter().any(|words| text.contains(words)), "{path}: {text}");
        nothing_told(&mut client, &untold);
    }
    client.click("Find a page");
    client.shows("Worked on lately");
    let text = client.text();
    assert!(!untold.iter().any(|words| text.contains(words)), "{text}");
    client.press("Escape");
    for (path, shows, id) in [(NEXT, "Leads well", "n-abc203"), (SAVED, "shipped the memo", "n-abc210")] {
        at(&mut client, &web, path, shows);
        assert_eq!(client.eval("document.title"), id);
        let kept = client.eval(EVERYTHING_KEPT).to_string();
        for words in ["Pat Doe", "judged", "Leads", "the memo", "Review of"] {
            assert!(!kept.contains(words), "{words:?} is kept: {kept}");
        }
    }
    let gone: Vec<Vec<String>> = client.history();
    assert!(!json!(gone).to_string().contains("Pat Doe"), "{gone:?}");
    at(&mut client, &web, "projects/route.md", "Started");
    s.write(NEXT, &(s.read(NEXT) + "\nAnd more words.\n"));
    client.shows("resources/n-abc203.md changed.");
    let text = client.text();
    assert!(!text.contains("And more words") && !text.contains("Pat judged"), "{text}");
    s.write("resources/pat-in-words.md", &of_pat("2027-05-22", "planned", BLANK));
    s.write("resources/sam-in-words.md", &evidence_page(Some("sam-roe"), &["- 2026-12-02 — held the line"]));
    s.commit_on("2026-12-09", "all of it");
    let pages = |s: &Sandbox| s.tree().into_keys().filter(|path| path.starts_with("resources/n-")).collect::<Vec<_>>();
    for (named, shows) in [("pat-in-words", "22 May"), ("sam-in-words", "held the line")] {
        let before = pages(&s);
        s.pinax(&["mv", named, "--neutral"]).ok();
        let new: Vec<String> = pages(&s).into_iter().filter(|path| !before.contains(path)).collect();
        assert_eq!(new.len(), 1, "one page has a new neutral id: {new:?}");
        at(&mut client, &web, &new[0], shows);
        let id = new[0].trim_start_matches("resources/").trim_end_matches(".md");
        assert_eq!(client.eval("document.title"), id);
        if named.starts_with("pat") {
            at(&mut client, &web, "lists/reviews", "Due 22 May");
            assert_eq!(opens(&mut client, "Due 22 May"), json!([format!("/{}", new[0])]));
        }
    }
}

fn crowded(s: &Sandbox) {
    reviewed(s);
    let zeros = "0".repeat(400);
    s.write(PAT, &person(&format!("Pat 3{zeros}"), "parent: \"[[crew]]\"\n"));
    s.write("projects/route.md", &project(&format!("5{zeros}"), &[]));
    let line = format!("- 2026-12-02 — 1{zeros} — [[route]] (from [[pat-doe]])");
    s.write(SAVED, &saved(&[&line, "- 2026-12-01 — ran the drill"]));
    let body = format!("\n## What is judged\n\n2{zeros}\n\n## Assessment\n\nLeads well.\n\n## Outcome\n");
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body));
    s.tasks(&json!([owed(1, &format!("4{zeros}"), &["they-wait", "pat-doe"], "2026-11-01")]));
}

#[track_caller]
fn reads(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str, how: &str) {
    at(client, web, path, shows);
    assert_eq!(client.violations(), json!([]), "{path} {how}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    assert_eq!(client.eval(overflow), 0, "{path} {how}");
    assert_eq!(client.complaints(), Vec::<String>::new());
    if !path.starts_with("lists/") {
        let lines = client.long_lines();
        assert!(lines.iter().all(|(_, characters)| *characters <= 80), "{path} {how}: {lines:?}");
    }
}

#[test]
fn ac140b_the_screens_of_reviews_read_in_light_wide_and_in_dark_narrow() {
    let s = store();
    crowded(&s);
    let mut client = s.client();
    let beside = format!(
        "(() => {{
            const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
                .getBoundingClientRect();
            return box('{OTHERS}').top > box('{JUDGED}').bottom ? 'below' : 'beside';
        }})()"
    );
    for (scheme, width) in SHAPES {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (width, 900));
        client.shows("Wednesday 9 December");
        let how = format!("in {scheme} at {width}");
        for (path, shows) in [("lists/reviews", "Past"), (SAVED, "ran the drill"), (LAST, "captain"), (NEXT, "Leads well.")] {
            reads(&mut client, &web, path, shows, &how);
        }
        assert_eq!(client.eval(&beside), if width == 760 { "below" } else { "beside" }, "{how}");
    }
}

#[test]
fn ac140h_a_locked_store_replaces_a_review_and_tells_nothing_of_it() {
    let s = Sandbox::new().at(NOW);
    let review = of_pat("2026-12-22", "planned", "\n## Assessment\n\nLeads well.\n");
    let key = s.clone_unlocked(&[
        (PAT, &person("Pat Doe", "")),
        (NEXT, &review),
        (SAVED, &saved(&["- 2026-12-02 — shipped the memo"])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, shows) in [(NEXT, "Leads well."), (SAVED, "shipped the memo"), ("lists/reviews", "Review of Pat Doe")] {
        at(&mut client, &web, path, shows);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let text = client.eval("document.body.textContent").as_str().expect("a text").to_owned();
        for word in ["Pat", "Leads", "memo", "22 December"] {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows(shows);
    }
}
