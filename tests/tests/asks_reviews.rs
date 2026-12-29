use pinax_spec::reviews_shown::{
    ASSESSMENT, BEGUN, BLANK, EVIDENCE, FIRST, JUDGED, KEPT, LAST, LATE, NEXT, NOW, ONE, OUTCOME, PAST_WORK, PAT,
    SAVED, TAGS, TALKS, TO_WRITE, WORK, YOU_SAVED, gathered, kept, list, many, of_mine, of_pat, owed, person, reviewed,
    saved, store, tells_none, text,
};
use pinax_spec::sheets::{Sheet, words};
use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Asking, Sandbox, evidence_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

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

fn undated() -> String {
    of_pat("2026-12-05", "planned", BLANK).replace("due: 2026-12-05\n", "")
}

fn texts(of: &Value, key: &str) -> Vec<String> {
    of.as_array().expect("a list").iter().map(|one| one[key].as_str().expect("a text").to_owned()).collect()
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
