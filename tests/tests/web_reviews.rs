use pinax_spec::reading::{SHAPES, above, at, bar, blocks, headings, in_order, long_lines, reads_well, under};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::waiting::{self, Reading, items, leaves, page_text, script};
use pinax_spec::walking::step;
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Asking, Client, Sandbox, evidence_page, fm, meeting_with, review_page, series_page, task};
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

const WORK: &str = "Work started or finished";

const PAST_WORK: &str = "From the history of that work";

const LATE: &str = "Promises that are late";

const TO_WRITE: &str = "Your assessment is still to be written.";

const BEGUN: &str = "Your assessment has begun. The outcome comes after the talk.";

const BLANK: &str = "\n## What is judged\n\n## Assessment\n\n## Evidence\n\n## Outcome\n";

const TAGS: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const START: &str = "Start a session";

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

fn text(of: &Value) -> String {
    of.as_str().expect("a text").to_owned()
}

fn list(of: &Value) -> &Vec<Value> {
    of.as_array().unwrap_or_else(|| panic!("no list: {of}"))
}

fn reviews(app: &mut Asking) -> Vec<Value> {
    list(&app.get("/api/list?of=reviews")["list"]["groups"]).clone()
}

fn names(groups: &[Value]) -> Vec<String> {
    groups.iter().map(|group| text(&group["name"])).collect()
}

fn under_name(groups: &[Value], name: &str) -> Vec<Value> {
    let found = groups.iter().find(|group| group["name"] == name);
    list(&found.unwrap_or_else(|| panic!("no {name:?} in {:?}", names(groups)))["rows"]).clone()
}

fn listed(groups: &[Value], name: &str) -> Vec<Vec<String>> {
    let told = |row: &Value| {
        let said = [&row["title"], &row["line"], &row["at"]["said"]];
        said.into_iter().filter(|said| !said.is_null()).map(text).collect()
    };
    under_name(groups, name).iter().map(told).collect()
}

fn paths(groups: &[Value], name: &str) -> Vec<Value> {
    under_name(groups, name).iter().map(|row| row["path"].clone()).collect()
}

fn row_said(row: &Value) -> String {
    let said = [words(&row["said"])];
    let others = [&row["page"]["said"], &row["whom"], &row["at"]["said"]];
    let others = others.into_iter().filter_map(|said| said.as_str().map(str::to_owned));
    said.into_iter().filter(|said| !said.is_empty()).chain(others).collect::<Vec<_>>().join(" ")
}

fn groups(sheet: &Sheet) -> Vec<Value> {
    list(&sheet.0["review"]["groups"]).clone()
}

fn gathered_in(sheet: &Sheet, name: &str) -> Vec<String> {
    under_name(&groups(sheet), name).iter().map(row_said).collect()
}

fn others(sheet: &Sheet) -> Vec<String> {
    let said = |one: &Value| format!("{} {}", text(&one["page"]["title"]), text(&one["said"]));
    list(&sheet.0["review"]["others"]).iter().map(said).collect()
}

fn crumbs(sheet: &Sheet) -> Vec<(String, String)> {
    list(&sheet.0["above"]["pages"]).iter().map(|page| (text(&page["title"]), text(&page["path"]))).collect()
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(title, path)| ((*title).to_owned(), (*path).to_owned())).collect()
}

fn told_by(app: &mut Asking, at: &str) -> String {
    let answer = app.answer("GET", at, "");
    assert_eq!(answer.status, 200, "{at}: {}", answer.body);
    answer.body
}

fn page_told(app: &mut Asking, path: &str) -> String {
    told_by(app, &format!("/api/page?path={path}"))
}

#[track_caller]
fn tells_none(told: &str, untold: &[&str]) {
    for words in untold {
        assert!(!told.contains(words), "{words:?} is told: {told}");
    }
}

fn of_mine(due: &str) -> String {
    review_page(due, "planned", None, "2026-08-01", BLANK).replace("example-area", "crew")
}

fn undated() -> String {
    of_pat("2026-12-05", "planned", BLANK).replace("due: 2026-12-05\n", "")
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

fn finished() -> Sandbox {
    let s = clean_store(NOW);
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
fn ac140a_the_list_has_those_coming_by_date_then_those_past_and_tells_nothing_of_what_they_say() {
    let s = many();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let side = app.get("/api/side");
    let entries: Vec<_> =
        list(&side["lists"]).iter().map(|entry| (text(&entry["name"]), entry["count"].clone())).collect();
    let last = [("Meetings", 0), ("Reviews", 4), ("Other pages", 0)];
    assert_eq!(entries[entries.len() - 3..], last.map(|(name, count)| (name.to_owned(), json!(count))));
    let groups = reviews(&mut app);
    assert_eq!(names(&groups), ["Coming", "Past"]);
    assert_eq!(
        listed(&groups, "Coming"),
        [
            ["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
            ["Your review", "No page yet", "Due in 6 days"],
            ["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
            ["Review of Ada Lind", "No page yet", "Due 23 December"],
        ]
    );
    assert_eq!(
        paths(&groups, "Coming"),
        [json!("resources/n-abc204.md"), Value::Null, json!(NEXT), json!("resources/ada-lind.md")]
    );
    assert_eq!(
        listed(&groups, "Past"),
        [
            ["Review of Pat Doe", "Covers 21 January 2026 to 20 July", "20 July"],
            ["Your review", "Covers 1 March 2026 to 10 April 2026", "10 April 2026"],
            ["Review of Pat Doe", "Covers 1 July 2025 to 20 January 2026", "20 January 2026"],
        ]
    );
    assert_eq!(paths(&groups, "Past"), [LAST, "resources/my-spring.md", FIRST]);
    for at in ["/api/list?of=reviews", "/api/side", "/api/day"] {
        tells_none(&told_by(&mut app, at), &["Pat judged", "ecretly", "captain", "a mate", "shipped"]);
    }
}

#[test]
fn ac140a_the_day_says_the_time_a_review_covers_as_the_list_does() {
    let s = store();
    s.write(LAST, &of_pat("2026-07-20", "done", ""));
    s.write(NEXT, &of_pat("2026-12-15", "planned", BLANK));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let covers = "Covers 21 July to 15 December";
    let day = told_by(&mut app, "/api/day");
    assert!(day.contains(covers), "{day}");
    assert_eq!(listed(&reviews(&mut app), "Coming")[0][1], covers);
}

#[test]
fn ac140a_an_open_review_is_soon_from_a_week_ahead_and_a_date_has_its_year_only_when_more_than_half_a_year_away() {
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
    for (due, created) in [("2026-06-09", "2026-06-08"), ("2026-06-08", "2025-12-31")] {
        s.write(&format!("resources/of-{due}.md"), &review_page(due, "done", None, created, ""));
    }
    let web = s.serve(&[]);
    let groups = reviews(&mut web.asked_by(&s));
    let rows = listed(&groups, "Coming");
    assert_eq!(rows.len(), dues.len());
    for (due, told) in dues {
        let row = rows.iter().find(|row| row[0] == format!("Review of Due {due}")).expect("a row");
        assert_eq!(row[2], told, "due {due}");
    }
    assert_eq!(
        listed(&groups, "Past"),
        [
            ["Your review", "Covers 9 June to 9 June", "9 June"],
            ["Your review", "Covers 31 December 2025 to 8 June 2026", "8 June 2026"],
        ]
    );
}

#[test]
fn ac140a_a_review_of_nobody_is_named_by_whom_it_names_and_one_with_no_date_is_last() {
    let s = store();
    reviewed(&s);
    let lost = review_page("2026-12-25", "planned", Some("nobody"), "2026-12-01", BLANK);
    s.write("resources/n-abc206.md", &lost.replace("Review", "Judged weak"));
    s.write("resources/n-abc207.md", &undated());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let coming: [&[&str]; 3] = [
        &["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
        &["Review of nobody", "Covers 1 December to 25 December", "Due 25 December"],
        &["Review of Pat Doe"],
    ];
    assert_eq!(listed(&reviews(&mut app), "Coming"), coming);
    for at in ["/api/list?of=reviews", "/api/side", "/api/day"] {
        tells_none(&told_by(&mut app, at), &["Judged weak"]);
    }
    let told = others(&Sheet(app.sheet(NEXT)));
    assert_eq!(told, ["20 July Finished", "20 January 2026 Finished", "No date yet To come"]);
}

#[test]
fn ac140b_an_open_review_says_what_is_still_to_be_written_part_by_part() {
    let s = store();
    let made = s.pinax(&["new", "resource", "--perf-review", "--subject", "pat-doe", "--due", "2026-12-22"]).ok();
    let review = made.stdout.lines().last().expect("a path").to_owned();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(&review));
    assert_eq!(app.page(&review)["page"]["title"], "Review of Pat Doe");
    assert_eq!(crumbs(&sheet), pairs(&[("The crew", "areas/crew.md"), ("Pat Doe", PAT)]));
    assert_eq!(sheet.facts(), ["Open", "Covers 9 December to 22 December"]);
    let due = &sheet.0["review"]["due"];
    assert_eq!([&due["when"], &due["says"]], ["Due 22 December, in 13 days", TO_WRITE]);
    assert_eq!(sheet.names(), [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME]);
    assert_eq!(sheet.under(JUDGED), ["Not written yet."]);
    assert_eq!(sheet.under(EVIDENCE), ["Nothing gathered yet."]);
    assert_eq!(groups(&sheet), Vec::<Value>::new());
    assert_eq!(sheet.under(ASSESSMENT), ["Not written yet."]);
    assert_eq!(sheet.under(OUTCOME), ["It comes after the talk."]);
    assert_eq!(others(&sheet), Vec::<String>::new());
    tells_none(&page_told(&mut app, &review), &["<!--", "TODO", "Planned", "Performance review"]);
}

#[test]
fn ac140b_the_band_says_when_it_is_due_or_how_late_and_what_is_missing() {
    let s = store();
    let written = "\n## Assessment\n\nLeads well.\n";
    let both = "\n## Assessment\n\nLeads well.\n\n## Outcome\n\nA captain.\n";
    let missing = "Only the outcome is missing.";
    let bands = [
        ("2027-01-05", BLANK, "Due 5 January, in 27 days", TO_WRITE),
        ("2026-12-10", written, "Due 10 December, in 1 day", BEGUN),
        ("2026-12-09", written, "Due 9 December, today", missing),
        ("2026-12-08", BLANK, "Due 8 December, 1 day late", TO_WRITE),
        ("2026-12-05", written, "Due 5 December, 4 days late", missing),
        ("2026-12-05", both, "Due 5 December, 4 days late", "The assessment and the outcome are written."),
    ];
    let path = |nth: usize| format!("resources/of-{nth}.md");
    for (nth, (due, body, ..)) in bands.iter().enumerate() {
        s.write(&path(nth), &of_pat(due, "planned", body));
    }
    s.write(NEXT, &undated());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (_, _, when, state)) in bands.iter().enumerate() {
        let sheet = Sheet(app.sheet(&path(nth)));
        let due = &sheet.0["review"]["due"];
        assert_eq!([&due["when"], &due["says"]], [when, state]);
        assert_eq!((&*sheet.facts()[0], &*sheet.names()[0]), ("Open", JUDGED), "{when}");
    }
    let sheet = Sheet(app.sheet(NEXT));
    let due = &sheet.0["review"]["due"];
    assert_eq!((&due["when"], &due["says"]), (&Value::Null, &json!(TO_WRITE)));
    assert_eq!(sheet.facts(), ["Open"]);
    assert_eq!(sheet.under(EVIDENCE), ["Nothing is gathered without a due date."]);
    tells_none(&page_told(&mut app, NEXT), &["Covers", "Due"]);
}

#[test]
fn ac140c_the_evidence_of_a_person_s_review_is_what_pinax_perf_gathers_in_groups_the_newest_first() {
    let s = gathered();
    let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(NEXT));
    assert_eq!(names(&groups(&sheet)), [YOU_SAVED, TALKS, KEPT, "Pat owes you", "You owe Pat"]);
    assert_eq!(sheet.names(), [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME]);
    let rows = gathered_in(&sheet, YOU_SAVED);
    assert_eq!(rows.len(), 10);
    assert_eq!(
        rows[..3],
        [
            "sat with Sam until it held From Sam Roe 5 December",
            "shipped the memo The route 2 December",
            "line 8 8 November"
        ]
    );
    let mut lines: Vec<String> = texts(&doc["evidence"], "text").iter().map(|text| text.replace("**", "")).collect();
    lines.swap(0, 1);
    assert_eq!(rows.len(), lines.len());
    assert!(lines.iter().zip(&rows).all(|(text, row)| row.starts_with(text)), "{lines:?} are not {rows:?}");
    let talks = gathered_in(&sheet, TALKS);
    assert_eq!((talks.len(), &*talks[0], &*talks[15]), (16, "26 October", "11 October"));
    assert_eq!(talks.len(), list(&doc["meetings"]).len());
    let promises = under_name(&groups(&sheet), KEPT);
    let said: Vec<String> = promises.iter().map(|row| words(&row["said"])).collect();
    let mut kept = texts(&doc["tasks"]["kept"], "summary");
    kept.reverse();
    assert_eq!((said.len(), said), (8, kept));
    assert_eq!(gathered_in(&sheet, KEPT)[..2], ["Promise 8 18 September", "Promise 7 17 September"]);
    assert_eq!(gathered_in(&sheet, "Pat owes you"), ["The keys back 1 day", "Two names 5 days"]);
    assert_eq!(gathered_in(&sheet, "You owe Pat"), ["Ask for a room 2 days", "Read the chart 8 days"]);
    tells_none(&page_told(&mut app, NEXT), &["Of someone else"]);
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
    s.write(
        "log.md",
        "# Log\n\n- 2026-12-06 — [[route]]: sailed at last\n- 2026-11-03 — began [[hall]]\n- 2026-11-01 — [[far]]\n",
    );
    s.write("resources/my-year.md", &of_mine("2026-12-20"));
    let mine = evidence_page(None, &["- 2026-12-01 — planned a whole day"]);
    s.write("resources/mine.md", &mine.replace("created: 2026-12-01", "created: 2026-08-01"));
    let theirs = ["they-wait", "pat-doe"];
    s.tasks(&json!([owed(1, "Send the notes", &theirs, "2026-11-25"), owed(2, "Not late", &theirs, "2026-12-08")]));
    s.resolved(&json!([kept(3, "Read the design", &theirs, "2026-12-07")]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet("resources/my-year.md"));
    assert_eq!(app.page("resources/my-year.md")["page"]["title"], "Your review");
    assert_eq!(crumbs(&sheet), pairs(&[("The crew", "areas/crew.md")]));
    assert_eq!(sheet.facts(), ["Open", "Covers 1 August to 20 December"]);
    assert_eq!(names(&groups(&sheet)), [YOU_SAVED, WORK, PAST_WORK, KEPT, LATE]);
    assert_eq!(gathered_in(&sheet, YOU_SAVED), ["planned a whole day 1 December"]);
    assert_eq!(gathered_in(&sheet, WORK), ["The route Finished 8 December", "The hall Started 2 November"]);
    assert_eq!(gathered_in(&sheet, PAST_WORK), ["sailed at last The route 6 December", "began The hall 3 November"]);
    assert_eq!(gathered_in(&sheet, KEPT), ["Read the design To Pat Doe 7 December"]);
    assert_eq!(gathered_in(&sheet, LATE), ["Send the notes To Pat Doe 14 days"]);
    tells_none(&page_told(&mut app, "resources/my-year.md"), &["Not late", TALKS, "owe", "Not under it"]);
    let evidence = Sheet(app.sheet("resources/mine.md"));
    assert_eq!(evidence.facts(), ["About you. The newest first"]);
    let saved: Vec<String> = list(&evidence.0["saved"]).iter().map(row_said).collect();
    assert_eq!(saved, ["planned a whole day 1 December"]);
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
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(NEXT));
    assert_eq!(names(&groups(&sheet)), [YOU_SAVED]);
    assert_eq!(gathered_in(&sheet, YOU_SAVED), ["ran the drill 8 December", "shipped the memo 2 December"]);
    assert_eq!(sheet.under(EVIDENCE), ["Said before it.", "By hand: three thanks."]);
    tells_none(&page_told(&mut app, NEXT), &["generated", "Evidence:"]);
}

#[test]
fn ac140c_when_the_tasks_cannot_be_read_or_are_turned_off_one_line_says_so_and_why() {
    let s = gathered();
    s.unreadable_task();
    let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
    let why = text(&doc["tasks"]["detail"]);
    assert!(!why.is_empty());
    {
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let sheet = Sheet(app.sheet(NEXT));
        assert_eq!(sheet.0["review"]["unread"], format!("Promises could not be read: {why}"));
        assert_eq!(names(&groups(&sheet)), [YOU_SAVED, TALKS]);
        assert_eq!(gathered_in(&sheet, YOU_SAVED).len(), 10, "the rest is there");
        assert_eq!(page_told(&mut app, NEXT).matches("Promises").count(), 1);
    }
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    let web = s.serve(&[]);
    let off = Sheet(web.asked_by(&s).sheet(NEXT));
    assert_eq!(off.0["review"]["unread"], "Promises could not be read: tasks are turned off in local.toml");
}

#[test]
fn ac140d_a_finished_review_keeps_its_evidence_as_the_page_kept_it() {
    let s = finished();
    s.write(LAST, &s.read(LAST).replace("status: planned", "status: done"));
    s.write(SAVED, &saved(&["- 2026-12-06 — said too late", "- 2026-12-02 — reworded since"]));
    s.tasks(&json!([]));
    s.resolved(&json!([]));
    s.write(&format!("resources/{ONE}/2026-12-04-{ONE}.md"), &meeting_with(ONE, "2026-12-04", "done", &[], &[]));
    s.write(NEXT, &of_pat("2027-06-08", "planned", BLANK));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet(LAST));
    assert_eq!(app.page(LAST)["page"]["title"], "Review of Pat Doe");
    assert_eq!(sheet.facts(), ["Finished", "8 December. It no longer changes", "Covers 1 July 2025 to 8 December"]);
    assert_eq!((&sheet.0["review"]["finished"], &sheet.0["review"]["due"]), (&json!(true), &Value::Null));
    assert_eq!(sheet.names(), [OUTCOME, ASSESSMENT, JUDGED, EVIDENCE, "Doubts"]);
    assert_eq!(sheet.under(OUTCOME), ["Made a captain."]);
    assert_eq!(sheet.under(EVIDENCE), ["By hand."]);
    assert_eq!(names(&groups(&sheet)), [YOU_SAVED, TALKS, KEPT, "Pat owes you", "You owe Pat"]);
    assert_eq!(gathered_in(&sheet, YOU_SAVED), ["ran the drill The route 5 December", "shipped the memo 2 December"]);
    assert_eq!(gathered_in(&sheet, TALKS), ["3 December"]);
    assert_eq!(gathered_in(&sheet, KEPT), ["Read the design 7 December"]);
    assert_eq!(gathered_in(&sheet, "Pat owes you"), ["Two names Since 4 December"]);
    assert_eq!(gathered_in(&sheet, "You owe Pat"), ["Ask for a room Since 6 December"]);
    assert_eq!(others(&sheet), ["8 June To come"]);
    tells_none(&page_told(&mut app, LAST), &["Due", "Open", "too late", "reworded", "still to be", "generated"]);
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
    let mut app = web.asked_by(&s);
    let sheet = Sheet(app.sheet("resources/mine.md"));
    assert_eq!(sheet.names(), [ASSESSMENT, EVIDENCE]);
    assert_eq!(sheet.under(ASSESSMENT), ["Well led."]);
    assert_eq!(names(&groups(&sheet)), [WORK, PAST_WORK], "and nothing you saved");
    assert_eq!(gathered_in(&sheet, WORK), ["The route Started 1 February"]);
    assert_eq!(gathered_in(&sheet, PAST_WORK), ["The route 1 March"]);
    assert_eq!(sheet.0["review"]["unread"], "Promises could not be read: it broke");
    tells_none(&page_told(&mut app, "resources/mine.md"), &[YOU_SAVED, "none in the window"]);
    let sheet = Sheet(app.sheet("resources/older.md"));
    assert_eq!(gathered_in(&sheet, KEPT), ["Read it 10 July"]);
    assert_eq!(gathered_in(&sheet, LATE), ["Send the notes Since 1 July"]);
    let left = sheet.under(EVIDENCE).join(" ");
    assert!(left.contains("A word of thanks:") && left.contains("from the crew"), "{left}");
}

#[test]
fn ac140e_beside_a_review_are_the_others_of_the_same_person_by_date() {
    let s = many();
    let mine = review_page("2027-01-20", "planned", Some("me"), "2026-12-01", BLANK).replace("\"[[me]]\"", "me");
    s.write("resources/my-winter.md", &mine);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let beside: [(&str, &[&str]); 4] = [
        (NEXT, &["20 July Finished", "20 January 2026 Finished"]),
        (LAST, &["22 December To come", "20 January 2026 Finished"]),
        ("resources/n-abc204.md", &[]),
        ("resources/my-spring.md", &["20 January To come"]),
    ];
    for (path, told) in beside {
        assert_eq!(others(&Sheet(app.sheet(path))), told, "{path}");
    }
}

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
    let mut app = web.asked_by(&s);
    let pages =
        [("projects/route.md", "Started"), (&*met, "The rota"), (&*format!("resources/{ONE}.md"), "Every week")];
    for (path, shows) in pages {
        let told = page_told(&mut app, path);
        assert!(told.contains(shows), "{path}: {told}");
        tells_none(&told, &untold);
    }
    tells_none(&told_by(&mut app, "/api/side"), &untold);
    let day = told_by(&mut app, "/api/day");
    assert!(day.contains(NEXT), "{day}");
    tells_none(&day, &untold[..4]);
    let found = app.post("/api/find", &json!({"words": "", "among": "all"})).to_string();
    assert!(found.contains("Worked on lately"), "{found}");
    tells_none(&found, &untold);
    for (path, id) in [(NEXT, "n-abc203"), (SAVED, "n-abc210")] {
        assert_eq!(app.page(path)["page"]["tab"], id);
    }
    s.write("resources/pat-in-words.md", &of_pat("2027-05-22", "planned", BLANK));
    s.write("resources/sam-in-words.md", &evidence_page(Some("sam-roe"), &["- 2026-12-02 — held the line"]));
    s.commit_on("2026-12-09", "all of it");
    let pages = |s: &Sandbox| s.tree().into_keys().filter(|path| path.starts_with("resources/n-")).collect::<Vec<_>>();
    for (named, shows) in [("pat-in-words", "22 May"), ("sam-in-words", "held the line")] {
        let before = pages(&s);
        s.pinax(&["mv", named, "--neutral"]).ok();
        let new: Vec<String> = pages(&s).into_iter().filter(|path| !before.contains(path)).collect();
        assert_eq!(new.len(), 1, "one page has a new neutral id: {new:?}");
        let shown = app.page(&new[0]);
        assert!(shown.to_string().contains(shows), "{shown}");
        assert_eq!(shown["page"]["tab"], new[0].trim_start_matches("resources/").trim_end_matches(".md"));
        if named.starts_with("pat") {
            let coming = under_name(&reviews(&mut app), "Coming");
            let of_may: Vec<_> = coming.iter().filter(|row| row["at"]["said"] == "Due 22 May").collect();
            assert_eq!(of_may.len(), 1, "{coming:?}");
            assert_eq!(of_may[0]["path"], new[0]);
        }
    }
}

fn said(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.iter().map(|leaves| leaves.join(" ")).collect())
}

fn how_many<T: 'static>(of: Reading<Vec<T>>) -> Reading<usize> {
    of.map(|found| found.len())
}

fn first<T: 'static>(count: usize, of: Reading<Vec<T>>) -> Reading<Vec<T>> {
    of.map(move |found| found.into_iter().take(count).collect())
}

fn how_many_and_first(of: Reading<Vec<String>>) -> Reading<(usize, Option<String>)> {
    of.map(|found| (found.len(), found.first().cloned()))
}

fn how_many_and_last(of: Reading<Vec<String>>) -> Reading<(usize, Option<String>)> {
    of.map(|found| (found.len(), found.last().cloned()))
}

const ENTRIES: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].map((at) =>
    [at.pathname, at.innerText.split(/\\s+/).filter(Boolean).join(' '), at.getAttribute('aria-current') === 'page'])";

fn entries() -> Reading<Vec<Value>> {
    script(ENTRIES).map(|entries| list(&entries).clone())
}

fn marked() -> Reading<Vec<Value>> {
    entries()
        .map(|entries| entries.into_iter().filter(|entry| entry[2] == true).map(|entry| entry[1].clone()).collect())
}

const NARROW: &str = "input[placeholder=\"Narrow down\"]";

#[track_caller]
fn narrow(client: &mut Client, words: &str) {
    let narrow = format!("[...document.querySelectorAll({NARROW:?})].find((at) => at.checkVisibility())");
    client.until(&format!("{narrow} !== undefined"));
    client.does(&format!("{narrow}.select()"));
    client.press_on(&waiting::at(NARROW), "Delete");
    client.type_on(&waiting::at(NARROW), words);
}

#[track_caller]
fn count(client: &mut Client, count: usize) {
    client.until(&format!("({ENTRIES}).some(([, entry]) => entry === 'Reviews {count}')"));
}

const PATH: &str = "location.pathname";

fn opens(row: &str) -> Reading<Value> {
    script(&format!(
        "[...document.querySelectorAll('main li')].filter((at) => at.checkVisibility() && at.textContent.includes({row:?}))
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

const EVERYTHING_KEPT: &str = "(async () => JSON.stringify([
    {...localStorage}, {...sessionStorage}, document.cookie, history.state, document.title, location.href,
    await indexedDB.databases(), await caches.keys(),
]))()";

#[track_caller]
fn keeps_nothing_but_its_id(client: &mut Client, id: &str, untold: &[&str]) {
    client.has("document.title", id);
    #[expect(
        clippy::disallowed_methods,
        reason = "the page is shown under its neutral name, and nothing was ever kept"
    )]
    let (kept, history) = (client.eval(EVERYTHING_KEPT).to_string(), client.history());
    tells_none(&kept, untold);
    tells_none(&json!(history).to_string(), &["Pat Doe"]);
}

const TITLES: &str =
    "[...document.querySelectorAll('h1')].filter((at) => at.checkVisibility()).map((at) => at.textContent)";

#[track_caller]
fn shows_none(client: &mut Client, sign: &str, untold: &[&str]) {
    client.shows(sign);
    #[expect(clippy::disallowed_methods, reason = "what comes with the words that must not is shown")]
    let text = client.text();
    tells_none(&text, untold);
}

#[track_caller]
fn never_marks(client: &mut Client, marks: &[&str]) {
    #[expect(clippy::disallowed_methods, reason = "the change is shown, and a mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| marks.contains(&leaf.as_str())), "none of {marks:?} is marked: {leaves:?}");
}

#[track_caller]
fn left_and_come_back(client: &mut Client, shows: &str) {
    client.follow("Pinax");
    client.shows("Wednesday 9 December");
    client.back();
    client.shows(shows);
    client.waits_for(leaves(), "with nothing marked, once seen", |leaves| {
        !leaves.is_empty() && !leaves.iter().any(|leaf| [CHANGED, ADDED, REMOVED].contains(&leaf.as_str()))
    });
}

const NEVER_RELOADED: &str = "globalThis.neverReloaded === true";

#[test]
fn ac140a_the_side_bar_has_reviews_and_its_list_narrows_keeps_its_place_and_shows_a_change_with_no_reload() {
    let s = many();
    for n in 0..22 {
        let due = format!("2025-{:02}-{:02}", 1 + n / 2, 5 + n % 2 * 9);
        s.write(&format!("resources/old-{n:02}.md"), &review_page(&due, "done", None, "2025-01-01", ""));
    }
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the day says the time a review covers", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.shows("Covers 1 November to 5 December");
        client.does("globalThis.neverReloaded = true");
        count(client, 4);
    });
    step(client, "the side bar leads to the reviews, those coming, then those past", |client| {
        client.follow("Reviews 4");
        client.shows("Coming");
        client.has(PATH, "/lists/reviews");
        let last = [
            json!(["/lists/meetings", "Meetings 0", false]),
            json!(["/lists/reviews", "Reviews 4", true]),
            json!(["/lists/other", "Other pages 0", false]),
        ];
        client.has(entries().map(|entries| entries.into_iter().rev().take(3).rev().collect::<Vec<_>>()), last);
        client.has(headings(), ["Coming", "Past"]);
        client.lists(
            "Coming",
            &[
                &["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
                &["Your review", "No page yet", "Due in 6 days"],
                &["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"],
                &["Review of Ada Lind", "No page yet", "Due 23 December"],
            ],
        );
        client.has(opens("Review of Ada Lind"), json!(["/resources/ada-lind.md"]));
        client.has(
            opens("Your review").map(|own| [own[0].clone(), own[1].clone()]),
            [Value::Null, json!("/resources/my-spring.md")],
        );
        client.has("document.title", "Reviews");
        nothing_told(client, &["Pat judged", "ecretly", "captain", "a mate", "shipped"]);
        client.shows("Show 5 more");
        client.has(how_many(items("Past")), 20);
    });
    step(client, "narrowed, it has those of the words typed", |client| {
        narrow(client, "doe pát");
        client.lists("Coming", &[&["Review of Pat Doe", "Covers 21 July to 22 December", "Due 22 December"]]);
        client.lists(
            "Past",
            &[
                &["Review of Pat Doe", "Covers 21 January 2026 to 20 July", "20 July"],
                &["Review of Pat Doe", "Covers 1 July 2025 to 20 January 2026", "20 January 2026"],
            ],
        );
    });
    step(client, "a review marks its list, and back finds what was typed", |client| {
        client.click("20 July");
        client.shows("Made a captain.");
        client.has(PATH, format!("/{LAST}").as_str());
        client.has(marked(), ["Reviews 4"]);
        client.back();
        client.shows("Coming");
        client.has(how_many(items("Past")).called("what was typed is still there"), 2);
        narrow(client, "");
        client.shows("Your review");
    });
    step(client, "a review finished meanwhile goes to those past", |client| {
        s.write(NEXT, &of_pat("2026-12-22", "done", "\n## Outcome\n\nWell done.\n"));
        client.lists(
            "Coming",
            &[
                &["Review of Sam Roe", "Covers 1 November to 5 December", "4 days late"],
                &["Your review", "No page yet", "Due in 6 days"],
                &["Review of Ada Lind", "No page yet", "Due 23 December"],
            ],
        );
        client.has(first(1, items("Past")), [["Review of Pat Doe", "Covers 21 July to 22 December", "22 December"]]);
        count(client, 3);
    });
    step(client, "one written meanwhile takes the place of the one to write, and nothing is marked", |client| {
        s.write("resources/n-abc205.md", &review_page("2026-12-23", "planned", Some("ada-lind"), "2026-12-01", ""));
        client.shows("Covers 1 December to 23 December");
        count(client, 3);
        never_marks(client, &["Changed", "Just added", "Removed", "New", "What it said before", "Changed just now"]);
        client.has_by_then(
            "Covers 1 December to 23 December",
            script("document.querySelectorAll('main mark').length").called("nor highlighted"),
            0,
        );
    });
    step(client, "a review with no other has nothing beside it", |client| {
        client.click("Review of Sam Roe");
        client.shows("Secretly judged.");
        client.has(PATH, "/resources/n-abc204.md");
        client.has(marked(), ["Reviews 3"]);
        client.waits_for(page_text(), &format!("the review of Sam, without {OTHERS:?}"), |text| {
            text.contains("Secretly judged.") && !text.contains(OTHERS)
        });
        client.has(NEVER_RELOADED, true);
    });
}

#[test]
fn ac140b_ac140c_ac140d_ac140e_ac140h_a_review_is_read_written_and_finished_with_no_reload_and_only_news_is_marked() {
    let s = gathered().with_hc();
    let body = |assessment: &str| {
        format!(
            "\nBefore it all.\n\n## Salary\n\nIn March.\n\n## Evidence\n\nBy hand: *three* thanks.\n\n## Outcome\n\n\
             ## Assessment\n\n{assessment}\n\n## What is judged\n\nThe [[crew|crew's]] ladder.\n\n## Doubts\n\nNone.\n"
        )
    };
    s.write(NEXT, &of_pat("2026-12-22", "planned", &body("<!-- Your own text, written before the review. -->")));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let promises = ["Pat owes you", "You owe Pat"];
    let begun = [JUDGED, ASSESSMENT, EVIDENCE, OUTCOME, "Salary", "Doubts"];

    step(
        client,
        "an open review says when it is due and what is missing, then its parts, the evidence in groups",
        |client| {
            client.open_as(web.address(), "light", (1440, 900));
            client.shows("Wednesday 9 December");
            at(client, &web, NEXT, "Before it all.");
            client.shows(YOU_SAVED);
            client.does("globalThis.neverReloaded = true");
            client.has(TITLES, json!(["Review of Pat Doe"]));
            client.has(above(), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
            client.has(bar(), [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME, "Salary", "Doubts"]);
            in_order(
                client,
                &[
                    "Review of Pat Doe",
                    "Open",
                    "Covers 21 July to 22 December",
                    "Due 22 December, in 13 days",
                    TO_WRITE,
                    "Before it all.",
                    JUDGED,
                ],
            );
            in_order(
                client,
                &[
                    TO_WRITE,
                    EVIDENCE,
                    YOU_SAVED,
                    "10",
                    TALKS,
                    "16",
                    KEPT,
                    "8",
                    promises[0],
                    "2",
                    promises[1],
                    "2",
                    "By hand:",
                    "three",
                    "thanks.",
                    ASSESSMENT,
                    "Not written yet.",
                    OUTCOME,
                    "It comes after the talk.",
                ],
            );
            client.has(under(JUDGED), ["The", "crew's", "ladder."]);
            client.shows(START);
        },
    );
    step(client, "each group shows its first rows, and the rest when asked", |client| {
        client.has(how_many(said(YOU_SAVED)), 8);
        client.has(
            first(3, said(YOU_SAVED)),
            [
                "sat with Sam until it held From Sam Roe 5 December",
                "shipped the memo The route 2 December",
                "line 8 8 November",
            ],
        );
        client.has(how_many(items(TALKS)), 15);
        client.has(first(1, items(TALKS)), [["26 October"]]);
        client.has(first(2, said(KEPT)), ["Promise 8 18 September", "Promise 7 17 September"]);
        client.has(how_many(items(KEPT)), 5);
        client.has(said(promises[0]), ["The keys back 1 day", "Two names 5 days"]);
        client.has(said(promises[1]), ["Ask for a room 2 days", "Read the chart 8 days"]);
        for (more, name, count, last) in [
            ("Show 1 more", TALKS, 16, "11 October"),
            ("Show 2 more", YOU_SAVED, 10, "line 1 1 November"),
            ("Show 3 more", KEPT, 8, "Promise 1 11 September"),
        ] {
            client.click(more);
            client.gone(more);
            client.has(how_many_and_last(said(name)), (count, Some(last.to_owned())));
        }
    });
    step(client, "a 1:1 and a page a row names are followed, and nothing there tells of the review", |client| {
        client.follow("26 October");
        client.shows("What was said");
        client.has(PATH, format!("/resources/{ONE}/2026-10-26-{ONE}.md").as_str());
        client.back();
        client.shows(YOU_SAVED);
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.offers("heading", "The route");
        client.click("Find a page");
        shows_none(
            client,
            "Worked on lately",
            &["Pat judged", "Leads well", "shipped the memo", "captain", "n-abc20", "n-abc21"],
        );
        client.press_on(&waiting::at("[role=dialog]"), "Escape");
        client.until("document.querySelector('[role=dialog]') === null");
        client.back();
        client.shows(YOU_SAVED);
    });
    step(client, "beside it are the others of the same person", |client| {
        client.has(said(OTHERS), ["20 July Finished", "20 January 2026 Finished"]);
        client.follow("20 July");
        client.shows("Made a captain.");
        client.has(PATH, format!("/{LAST}").as_str());
        client.has(said(OTHERS), ["22 December To come", "20 January 2026 Finished"]);
        client.back();
        client.shows("Before it all.");
    });
    step(
        client,
        "the assessment once begun stands above the evidence, the bar follows, and both are marked",
        |client| {
            s.write(NEXT, &of_pat("2026-12-22", "planned", &body("Leads *well*.")));
            client.shows(BEGUN);
            client.has(bar(), begun);
            client.has(blocks(ADDED).called("the assessment"), ["Leads well ."]);
            client.has(how_many(blocks(CHANGED)).called("what the band says of it"), 1);
        },
    );
    step(client, "once seen nothing is marked, and the browser keeps nothing of it but its id", |client| {
        left_and_come_back(client, "Before it all.");
        client.has(under(ASSESSMENT), ["Leads", "well", "."]);
        client.has(headings(), [&begun[..], &[OTHERS]].concat());
        keeps_nothing_but_its_id(client, "n-abc203", &["Pat Doe", "judged", "Leads", "the memo", "Review of"]);
    });
    step(client, "a line of evidence saved meanwhile is marked, and one removed is told as such", |client| {
        let held = s.read(SAVED);
        let shipped = "- 2026-12-02 — shipped the memo — [[route]]";
        s.write(SAVED, &held.replace(shipped, "- 2026-12-09 — taught the crew — [[route]]"));
        client.shows("taught the crew");
        client.has(blocks(ADDED), ["taught the crew The route 9 December"]);
        client.has(how_many(blocks(REMOVED)).called("the line removed is told as such"), 1);
        in_order(client, &[YOU_SAVED, "10", TALKS]);
        left_and_come_back(client, "taught the crew");
    });
    step(client, "promises that cannot be read any more are not told as removed", |client| {
        s.unreadable_task();
        s.write("projects/hall.md", &project("The hall", &[]));
        let doc = s.pinax(&["perf", NEXT, "--json"]).ok().json();
        client.shows(&format!("Promises could not be read: {}", text(&doc["tasks"]["detail"])));
        client.waits_for(page_text(), "with promises told of once, none of them and none as removed", |text| {
            text.matches("Promises").count() == 1 && !text.contains(REMOVED) && !text.contains(promises[0])
        });
        client.has(how_many(items(YOU_SAVED)).called("the rest is there"), 10);
    });
    step(client, "nor as new once they can", |client| {
        s.readable_again();
        s.write("projects/hall.md", &project("The old hall", &[]));
        client.shows(promises[1]);
        never_marks(client, &[CHANGED, ADDED]);
    });
    step(client, "a promise made meanwhile appears", |client| {
        s.keeps_task("Bring the rope", &["they-wait", "pat-doe"], "2026-12-08");
        client.shows("Bring the rope");
        client.has(NEVER_RELOADED, true);
    });
    step(client, "finished meanwhile, another page names it by its id alone", |client| {
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
        client.offers("heading", "The route");
        s.pinax(&["perf", NEXT, "--write"]).ok();
        let done = s.read(NEXT).replace("status: planned", "status: done");
        s.write(NEXT, &done.replace("## Outcome\n", "## Outcome\n\nA captain at last.\n"));
        s.write("resources/n-abc208.md", &of_pat("2027-06-08", "planned", BLANK));
        client.shows("resources/n-abc203.md changed.");
        shows_none(client, "resources/n-abc208.md changed.", &["captain", "Pat judged"]);
    });
    step(
        client,
        "finished, its outcome is first, its evidence is as the page kept it, and no session starts",
        |client| {
            client.back();
            client.shows("A captain at last.");
            left_and_come_back(client, "A captain at last.");
            in_order(
                client,
                &[
                    "Review of Pat Doe",
                    "Finished",
                    "22 December. It no longer changes",
                    "Covers 21 July to 22 December",
                ],
            );
            let parts = [OUTCOME, ASSESSMENT, JUDGED, EVIDENCE, "Salary", "Doubts"];
            client.has(bar(), parts);
            client.has(headings(), [&parts[..], &[OTHERS]].concat());
            client.has(under(OUTCOME), ["A captain at last."]);
            client.has(said(promises[0]), ["The keys back Since 8 December", "Two names Since 4 December"]);
            in_order(client, &[EVIDENCE, YOU_SAVED, TALKS, KEPT, promises[0], promises[1], "By hand:", "Salary"]);
            let over = [START, "Due", "Open", "still to be", "generated"];
            client.waits_for(page_text(), &format!("finished, with none of {over:?}"), |text| {
                text.contains("It no longer changes") && !over.iter().any(|words| text.contains(words))
            });
            client.has(said(OTHERS), ["8 June To come", "20 July Finished", "20 January 2026 Finished"]);
            client.follow("8 June");
            client.shows(START);
        },
    );
}

#[test]
fn ac140b_ac140c_ac140e_ac140h_your_own_review_is_read_and_an_evidence_page_has_every_line_the_newest_first() {
    let s = store();
    let mut log = "# Log\n\n".to_owned();
    for n in 1..=7 {
        let started = format!("2026-11-{n:02}");
        let fields = [("parent", "[[crew]]"), ("started", &*started)];
        s.write(
            &format!("projects/work-{n}.md"),
            &page(&format!("Work {n}"), "project", "active", "2026-06-01", &fields),
        );
    }
    for n in 1..=8 {
        log += &format!("- 2026-10-{n:02} — [[work-1]]: step {n}\n");
    }
    s.write("log.md", &log);
    s.write("resources/my-year.md", &of_mine("2026-12-20"));
    let late: Vec<Value> = (1..=9)
        .map(|n| owed(n, &format!("Owed {n}"), &["they-wait", "pat-doe"], &format!("2026-11-{:02}", n + 10)))
        .collect();
    s.tasks(&json!(late));
    s.write("projects/route.md", &project("The route", &[]));
    let mut lines: Vec<String> = (1..=28).map(|n| format!("- 2026-11-{n:02} — line {n}.")).collect();
    lines.push("- 2025-03-01 — sat with **Sam** — [[route]] (from [[sam-roe]])".to_owned());
    lines.push("- a line nobody can read".to_owned());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    s.write(SAVED, &(saved(&lines) + "\n## Kept apart\n\nMore of it.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "your own review, none of it written, with no other beside it", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.follow("Reviews 1");
        client.click("Your review");
        client.shows(EVIDENCE);
        client.has(TITLES, json!(["Your review"]));
        client.has(above(), json!([["The crew", "/areas/crew.md"]]));
        let parts = [JUDGED, EVIDENCE, ASSESSMENT, OUTCOME];
        client.has(bar(), parts);
        client.has(headings().called("with no other review nothing stands beside it"), parts);
        in_order(
            client,
            &[
                "Your review",
                "Open",
                "Covers 1 August to 20 December",
                "Due 20 December, in 11 days",
                TO_WRITE,
                EVIDENCE,
                WORK,
                PAST_WORK,
                LATE,
                ASSESSMENT,
            ],
        );
        client.has(under(JUDGED), ["Not written yet."]);
        client.has(under(ASSESSMENT), ["Not written yet."]);
        client.has(under(OUTCOME), ["It comes after the talk."]);
        shows_none(client, "It comes after the talk.", &["<!--", "TODO", "Planned", "Performance review"]);
    });
    step(client, "each group of it is counted and shows five rows, then the rest", |client| {
        let groups = [
            (WORK, 7, "Work 7 Started 7 November", "Show 2 more", "Work 1 Started 1 November"),
            (PAST_WORK, 8, "step 8 Work 1 8 October", "Show 3 more", "step 1 Work 1 1 October"),
            (LATE, 9, "Owed 9 To Pat Doe 20 days", "Show 4 more", "Owed 1 To Pat Doe 28 days"),
        ];
        for (name, count, first, more, last) in groups {
            in_order(client, &[name, &count.to_string()]);
            client.has(how_many_and_first(said(name)), (5, Some(first.to_owned())));
            client.click(more);
            client.gone(more);
            client.has(how_many_and_last(said(name)), (count, Some(last.to_owned())));
        }
    });
    step(
        client,
        "an evidence page has every line and whom it is about, marks the reviews, and is kept by its id",
        |client| {
            at(client, &web, SAVED, "line 28.");
            client.until(&format!("({ENTRIES}).length > 0"));
            client.has(marked().called("evidence marks the list too"), ["Reviews 1"]);
            client.has(TITLES, json!([EVIDENCE]));
            client.has(above(), json!([["The crew", "/areas/crew.md"], ["Pat Doe", "/resources/pat-doe.md"]]));
            in_order(
                client,
                &[
                    EVIDENCE,
                    "About Pat Doe. The newest first",
                    "line 28.",
                    "line 1.",
                    "a line nobody can read",
                    "Kept apart",
                ],
            );
            let rows = || said("Everything saved").called("none is folded away");
            client.has(how_many_and_first(rows()), (29, Some("line 28. 28 November".to_owned())));
            client.has(
                how_many_and_last(rows()),
                (29, Some("sat with Sam The route From Sam Roe 1 March 2025".to_owned())),
            );
            keeps_nothing_but_its_id(client, "n-abc210", &["Pat Doe", "judged", "Review of", "line 28", "sat with"]);
        },
    );
    step(client, "a page a line names is followed", |client| {
        client.follow("The route");
        client.until("location.pathname === '/projects/route.md'");
    });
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
fn no_line_is_too_long(client: &mut Client) {
    client.waits_for(long_lines(), "some, none past 80 characters", |lines| {
        !lines.is_empty() && lines.iter().all(|(_, characters)| *characters <= 80)
    });
}

#[track_caller]
fn read_in(shape: (&str, u32), stands: &str) {
    let s = store();
    crowded(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let beside = format!(
        "(() => {{
            const box = (name) => [...document.querySelectorAll('main h2')].find((at) => at.textContent === name)
                .getBoundingClientRect();
            return box('{OTHERS}').top > box('{JUDGED}').bottom ? 'below' : 'beside';
        }})()"
    );

    step(client, "the list", |client| {
        client.open_as(web.address(), shape.0, (shape.1, 900));
        client.shows("Wednesday 9 December");
        at(client, &web, "lists/reviews", "Past");
        reads_well(client, "the list", shape);
    });
    step(client, "an open review", |client| {
        at(client, &web, NEXT, "Leads well.");
        reads_well(client, "an open review", shape);
        no_line_is_too_long(client);
        client.has(&beside, stands);
    });
    step(client, "a finished one", |client| {
        at(client, &web, LAST, "captain");
        reads_well(client, "a finished review", shape);
        no_line_is_too_long(client);
    });
    step(client, "an evidence page", |client| {
        at(client, &web, SAVED, "ran the drill");
        reads_well(client, "an evidence page", shape);
        no_line_is_too_long(client);
    });
}

#[test]
fn ac140b_the_screens_of_reviews_read_in_light_wide() {
    read_in(SHAPES[0], "beside");
}

#[test]
fn ac140b_the_screens_of_reviews_read_in_dark_narrow() {
    read_in(SHAPES[1], "below");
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
    let client = &mut s.client();
    let locked_and_unlocked = |client: &mut Client, shows: &str| {
        client.shows(shows);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        #[expect(clippy::disallowed_methods, reason = "the store is said to be locked, and no word may outlast that")]
        let text = client.eval("document.body.textContent").to_string();
        tells_none(&text, &["Pat", "Leads", "memo", "22 December"]);
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows(shows);
    };

    step(client, "the list of reviews", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Wednesday 9 December");
        client.follow("Reviews 1");
        locked_and_unlocked(client, "Review of Pat Doe");
    });
    step(client, "a review", |client| {
        client.click("Review of Pat Doe");
        locked_and_unlocked(client, "Leads well.");
    });
    step(client, "an evidence page", |client| {
        at(client, &web, SAVED, "shipped the memo");
        locked_and_unlocked(client, "shipped the memo");
    });
}
