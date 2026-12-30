use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use pinax_spec::coded::codes_in;
use pinax_spec::news::{
    AT_SEA, BARE, BEGUN, HARBOUR, JUDGED, LAST_NIGHT, LOG, LOG_HEAD, NONE, NOTED, NOW, OWN, PAT, ROUTE, SAVED, SEEN,
    THIS_MORNING, TORN, UNCOMMITTED, YARD, committed, committed_as, edit, harbour, logged, noted, person, review,
    route, store, store_of, store_of_a_person,
};
use pinax_spec::workload::{page, project};
use pinax_spec::{Asking, Sandbox, Serving, evidence_page, on_path, words};
use serde_json::{Value, json};

const PORT: &str = "projects/port.md";

fn is_gone(s: &Sandbox, path: &str) {
    fs::remove_file(s.store().join(path)).expect("a page removed");
}

fn list(app: &mut Asking) -> Value {
    app.get("/api/list?of=changed")["changed"].clone()
}

#[track_caller]
fn is_not_marked(app: &mut Asking, path: &str) {
    let page = app.get(&format!("/api/page?path={path}"));
    assert!(page["now"]["page"].is_object(), "{path} is shown: {page}");
    assert_eq!((&page["marked"], &page["uncompared"]), (&Value::Null, &Value::Null), "{path}");
}

struct Row {
    of: (&'static str, &'static str),
    from: &'static str,
    to: &'static str,
    says: &'static str,
}

const PLANNER: (&str, &str) = (ROUTE, "Route planner");

const GIVEN: (&str, &str) = ("projects/given.md", "In focus, no date");

const WAITING: (&str, &str) = ("projects/waiting.md", "Not begun");

const AIM: (&str, &str) = ("goals/aim.md", "A calm harbour");

const fn row(of: (&'static str, &'static str), from: &'static str, to: &'static str, says: &'static str) -> Row {
    Row { of, from, to, says }
}

const WORDS: [Row; 20] = [
    row(PLANNER, "status: active", "status: blocked", "Now blocked"),
    row(PLANNER, "status: active", "status: planned", "Now not started"),
    row(PLANNER, "status: active", "status: done", "Now done"),
    row(PLANNER, "status: active", "status: archived", "Now set aside"),
    row(PLANNER, "due: 2026-12-20", "due: 2026-12-29", "The date moved to 29 December"),
    row(PLANNER, "due: 2026-12-20\n", "", "The date was taken away"),
    row(PLANNER, "next: Call the bank", "next: Call the port", "The next step changed"),
    row(PLANNER, "next: Call the bank\n", "", "The next step changed"),
    row(PLANNER, "tags: [sea]", "tags: [sea]\nattention: focus", "Put in focus"),
    row(PLANNER, "Opening words.", "Closing words.", "The introduction changed"),
    row(PLANNER, "\n## Risks\n", "\n## Costs\n\nNone.\n\n## Risks\n", "Costs was added"),
    row(PLANNER, "Few of them.", "Many of them.", "Risks changed"),
    row(PLANNER, "\n## Risks\n\nFew of them.\n", "", "Risks was removed"),
    row(PLANNER, "tags: [sea]", "tags: [sea, land]", "Tags changed"),
    row(PLANNER, "tags: [sea]", "tags: [sea]\nquiet_days: 30", "Quiet days changed"),
    row(PLANNER, "owner: me", "owner: you", "Owner changed"),
    row(GIVEN, "attention: focus", "attention: focus\ndue: 2027-01-29", "Due 29 January 2027"),
    row(GIVEN, "attention: focus\n", "", "Taken out of focus"),
    row(WAITING, "status: planned", "status: active", "Now active"),
    row(WAITING, "status: planned", "status: planned\nnext: Call the bank", "The next step changed"),
];

#[test]
fn ac146b_ac146d_ac197b_each_thing_that_changed_is_news_in_its_words_and_a_page_never_seen_says_that_alone() {
    let s = store_of(&[
        (ROUTE, route()),
        (GIVEN.0, project(GIVEN.1, &[("attention", "focus")])),
        (WAITING.0, page(WAITING.1, "project", "planned", "2026-12-01", &[])),
        (AIM.0, page(AIM.1, "goal", "active", "2026-12-01", &[("horizon", "half")])),
    ]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news_and_when(), NONE);
    for Row { of: (path, title), from, to, says } in WORDS {
        let was = s.read(path);
        edit(&s, path, from, to);
        assert_eq!(app.news_and_when(), [[title, says, UNCOMMITTED]], "{from:?} is {to:?} in {path}");
        s.write(path, &was);
    }
    let was = s.read(AIM.0);
    edit(&s, AIM.0, "horizon: half", "horizon: year");
    assert_eq!(app.news_and_when(), [[AIM.1, "Time frame changed", UNCOMMITTED]], "by its name in Details");
    s.write(AIM.0, &was);
    let entry = "- 2026-12-09 — [[route]]: the permit is signed";
    for (lines, says) in [
        (&[entry, BEGUN][..], "History has a new line: the permit is signed"),
        (&[entry, "- 2026-12-08 — asked at [[route]]", BEGUN], "History has 2 new lines"),
    ] {
        s.write(LOG, &logged(lines));
        assert_eq!(app.news_and_when(), [["Route planner", says, UNCOMMITTED]], "{lines:?}");
    }
    s.write(HARBOUR, &harbour());
    s.write(LOG, &logged(&["- 2026-12-09 — [[harbour]]: dug", BEGUN]));
    assert_eq!(app.news_and_when(), [["The harbour", "A new page", UNCOMMITTED]], "a page never seen");
}

fn marked_details(app: &mut Asking) -> Vec<Value> {
    let page = app.get(&format!("/api/page?path={ROUTE}"));
    let details = page["marked"]["page"]["laid"]["sheet"]["details"].as_array().expect("its details").clone();
    details.into_iter().filter(|field| !field["mark"].is_null()).collect()
}

#[test]
fn ac180b_an_owner_that_is_me_is_no_news_and_any_other_is_marked_against_what_it_was() {
    let owned = |by: &str| route().replace("owner: me\n", by);
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "owner: me\n", "");
    assert_eq!(app.news_and_when(), NONE, "taken away");
    is_not_marked(&mut app, ROUTE);
    s.write(ROUTE, &owned("owner: you\n"));
    assert_eq!(app.news_and_when(), [["Route planner", "Owner changed", UNCOMMITTED]]);
    let marked = marked_details(&mut app);
    let [owner] = &marked[..] else { panic!("one alone: {marked:?}") };
    assert_eq!((&owner["name"], words(&owner["mark"]["was"])), (&json!("Owner"), vec!["me".to_owned()]));

    for was in ["owner: you\n", ""] {
        let s = store_of(&[(ROUTE, owned(was))]);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        assert_eq!(app.news_and_when(), NONE);
        s.write(ROUTE, &route());
        assert_eq!(app.news_and_when(), NONE, "it was {was:?}");
        is_not_marked(&mut app, ROUTE);
        edit(&s, ROUTE, "tags: [sea]", "tags: [sea, land]");
        assert_eq!(app.news_and_when(), [["Route planner", "Tags changed", UNCOMMITTED]], "it was {was:?}");
        let marked = marked_details(&mut app);
        assert_eq!(marked.iter().map(|field| &field["name"]).collect::<Vec<_>>(), ["Tags"], "it was {was:?}");
    }
}

#[test]
fn ac146b_they_come_in_order_and_past_three_say_how_many_more() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let mut say = |what: &str, says: &[&str]| {
        let row = [&["Route planner"], says, &[UNCOMMITTED]].concat();
        assert_eq!(app.news_and_when(), [row], "{what}");
    };
    edit(&s, ROUTE, "tags: [sea]", "tags: [land]");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", BEGUN]));
    let sailed = "History has a new line: sailed";
    say("the history before the other fields", &[sailed, "Tags changed"]);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    say("a section before both", &["Risks changed", sailed, "Tags changed"]);
    edit(&s, ROUTE, "Drawn by hand. It holds.\n", "Drawn by hand.\n\n## Costs\n\nNone.\n");
    say("the sections as they stand", &["Current state changed", "Costs was added", "Risks changed", "and 2 more"]);
    edit(&s, ROUTE, "Opening words.", "Closing words.");
    edit(&s, ROUTE, "next: Call the bank", "next: Call the port\nattention: focus");
    let first = ["The next step changed", "Put in focus", "The introduction changed", "and 5 more"];
    say("the step, the focus and the introduction before them", &first);
    edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-21");
    edit(&s, ROUTE, "status: active", "status: blocked");
    let first = ["Now blocked", "The date moved to 21 December", "The next step changed", "and 7 more"];
    say("the status and the date before all", &first);
}

#[test]
fn ac146a_ac146c_what_was_there_on_the_first_run_dates_kept_by_pinax_whitespace_a_region_and_an_archived_line_are_no_news()
 {
    let region = |text: &str| format!("<!-- BEGIN generated: pinax meet -->\n{text}\n<!-- END generated -->\n");
    let route = route() + "\n## Pages\n\n" + &region("- one");
    let s = store();
    s.write(ROUTE, &route);
    committed(&s, THIS_MORNING);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    s.write("projects/new.md", &project("Never saved", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news_and_when(), NONE, "on the first run every page counts as seen as it is");
    for (from, to) in [
        ("updated: 2026-12-01", "updated: 2026-12-09"),
        ("created: 2026-12-01", "created: 2026-11-01"),
        ("started: 2026-12-01", "started: 2026-11-01"),
        ("verified: 2026-12-01", "verified: 2026-12-09"),
        ("started: 2026-12-01", "started: 2026-12-01\nfinished: 2026-12-09"),
        ("Drawn by hand. It holds.\n", "Drawn by hand.  \nIt holds.\n\n\n"),
        ("tags: [sea]", "tags:  [ sea ]"),
        ("- one", "- one\n- two"),
    ] {
        s.write(ROUTE, &route);
        edit(&s, ROUTE, from, to);
        assert_eq!(app.news_and_when(), NONE, "{from:?} is {to:?}");
    }
    s.write(ROUTE, &route);
    s.write(LOG, LOG_HEAD);
    s.write("log-archive/2026.md", &format!("# Log, 2026\n\n{BEGUN}\n"));
    assert_eq!(app.news_and_when(), NONE, "a line put in the archive");
    edit(&s, "projects/new.md", "status: active", "status: blocked");
    assert_eq!(
        app.news_and_when(),
        [["Never saved", "A new page", UNCOMMITTED]],
        "there on the first run, in no commit, and changed since"
    );
}

#[test]
fn ac146c_a_page_moved_keeps_what_was_seen_of_it_and_a_link_that_followed_it_is_no_news() {
    let s = store();
    edit(&s, ROUTE, "Few of them.", "See [[harbour]].");
    s.write(LOG, &logged(&["- 2026-12-01 — [[harbour]]: dug, for [[route]]"]));
    committed(&s, THIS_MORNING);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "[[harbour]]", "[[yard]]");
    assert_eq!(app.news_and_when(), [["Route planner", "Risks changed", UNCOMMITTED]], "a link to another page");
    edit(&s, ROUTE, "[[yard]]", "[[harbour]]");
    assert_eq!(app.news_and_when(), NONE, "and back");
    s.pinax(&["mv", "harbour", "projects/port"]).ok();
    assert!(s.read(ROUTE).contains("[[port]]"), "{}", s.read(ROUTE));
    assert_eq!(app.news_and_when(), NONE, "moved, and the link that followed it");
    let yard = ["The yard", "Now blocked", UNCOMMITTED];
    let port = ["The harbour", "Depth changed", UNCOMMITTED];
    edit(&s, YARD, "status: active", "status: blocked");
    assert_eq!(app.news_and_when(), [yard], "another page");
    edit(&s, PORT, "Nine metres.", "Ten metres.");
    assert_eq!(app.news_and_when(), [port, yard], "the page moved, changed since");
    is_gone(&s, YARD);
    assert_eq!(app.news_and_when(), [port], "a page removed");
}

#[test]
fn ac146c_ac162d_a_page_moved_then_rewritten_is_known_and_one_moved_and_rewritten_in_one_commit_is_new() {
    let moved = || {
        let s = store();
        drop(s.serve(&[]));
        s.pinax(&["mv", "harbour", "projects/port"]).ok();
        s
    };
    let s = moved();
    edit(&s, PORT, "Nine metres.", "Ten metres.");
    committed(&s, LAST_NIGHT);
    assert_eq!(s.serve(&[]).asked_by(&s).news(), [["The harbour", "A new page"]], "in one commit");
    let s = moved();
    committed(&s, "2026-12-07T10:00:00+00:00");
    let tides = (1..=30).map(|n| format!("\nTide {n}.\n")).collect::<String>();
    s.write(PORT, &(project("The harbour", &[]) + "\n## Tides\n\nTwice a day.\n" + &tides));
    let rows = s.serve(&[]).asked_by(&s).news();
    assert!(rows.len() == 1 && !rows[0].contains(&"A new page".to_owned()), "moved first: {rows:?}");
}

#[test]
fn ac146d_ac146f_the_latest_is_first_what_is_not_committed_before_all_and_what_was_worked_on_has_its_date() {
    let text = |name: &str| project(&format!("Page {name}"), &[]) + "\n## One\n\nFirst.\n\n## Two\n\nSecond.\n";
    let old = |text: String| text.replace("2026-12-01", "2026-10-01");
    let lettered = ["a", "b", "c", "d", "e", "f"].map(|name| (format!("projects/{name}.md"), old(text(name))));
    let mut pages: Vec<_> = lettered.iter().map(|(path, text)| (path.as_str(), text.clone())).collect();
    pages.extend([(PAT, old(person(""))), (ROUTE, old(route())), (HARBOUR, old(harbour()))]);
    let s = store_of(&pages);
    for (path, text, at) in [
        ("projects/old.md", project("Long ago", &[]) + "\nIt was.\n", "2026-11-24T10:00:00+00:00"),
        ("projects/edge.md", project("Two weeks ago", &[]) + "\nIt is.\n", "2026-11-25T10:00:00+00:00"),
        (JUDGED, review(Some("pat-doe"), "\nSecret words.\n"), "2026-12-01T10:00:00+00:00"),
        (OWN, evidence_page(Some("pat-doe"), &["- 2026-12-02 — secret words"]), "2026-12-01T10:00:00+00:00"),
        ("projects/fresh.md", project("Yesterday's", &[]) + "\nIt is.\n", "2026-12-08T10:00:00+00:00"),
        ("projects/told.md", project("Told of", &[]) + "\nIt was.\n", "2026-11-23T10:00:00+00:00"),
        ("projects/kept.md", project("Kept by Pinax", &[]) + "\nIt was.\n", "2026-11-23T10:00:00+00:00"),
        (HARBOUR, harbour() + "\nDug.\n", "2026-12-08T11:00:00+00:00"),
    ] {
        s.write(path, &old(text));
        committed(&s, at);
    }
    let told = "- 2026-12-03 — [[told]]: said";
    s.write(LOG, &logged(&[told, BEGUN]));
    committed(&s, "2026-12-03T10:00:00+00:00");
    edit(&s, "projects/kept.md", "It was.", "It is.");
    committed_as(&s, "pinax sync: 1 file", "2026-12-07T10:00:00+00:00", "2026-12-07T10:00:00+00:00");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, HARBOUR, "Dug.", "Dug deep.");
    let seen = list(&mut app)["seen"].clone();
    assert_eq!((&seen["name"], &seen["says"]), (&json!(SEEN), &json!("The last two weeks, your own changes too")));
    let rows: Vec<_> = seen["rows"].as_array().expect("rows").iter().map(|row| [&row["title"], &row["when"]]).collect();
    assert_eq!(
        json!(rows),
        json!([["Yesterday's", "yesterday"], ["Told of", "3 December"], ["Two weeks ago", "25 November"]]),
        "worked on in two weeks, with no news, no review and no evidence, by no commit of Pinax's own"
    );
    app.sees(HARBOUR);

    edit(&s, "projects/c.md", "First.", "Third.");
    committed_as(&s, "store: rebased", "2026-11-30T10:00:00+00:00", "2026-12-09T08:30:00+00:00");
    edit(&s, "projects/a.md", "First.", "Third.");
    committed(&s, "2026-12-07T10:00:00+00:00");
    let said = "- 2026-12-08 — [[b]]: said";
    s.write(LOG, &logged(&[said, told, BEGUN]));
    committed(&s, "2026-12-08T20:20:00+02:00");
    edit(&s, "projects/a.md", "Second.", "Fourth.");
    edit(&s, "projects/d.md", "First.", "Third.");
    committed(&s, THIS_MORNING);
    edit(&s, "projects/d.md", "Second.", "Fourth.");
    s.write(LOG, &logged(&["- 2026-12-09 — [[e]]: more", said, told, BEGUN]));
    assert_eq!(
        json!(app.news_and_when()),
        json!([
            ["Page d", "One changed", "Two changed", UNCOMMITTED],
            ["Page e", "History has a new line: more", UNCOMMITTED],
            ["Page a", "One changed", "Two changed", "today, 07:55"],
            ["Page b", "History has a new line: said", "yesterday, 18:20"],
            ["Page c", "One changed", "30 November"],
        ])
    );
}

#[track_caller]
fn tells_nothing_of(app: &mut Asking, words: &[&str], last: &str) {
    app.is_told_of(last);
    let told = app.get("/api/changes?since=0");
    assert!(told["pages"].as_array().is_some_and(|pages| !pages.is_empty()), "the changes name their pages: {told}");
    for (at, said) in
        [("the list", app.get("/api/list?of=changed")), ("the side bar", app.get("/api/side")), ("the changes", told)]
    {
        let said = said.to_string().to_lowercase();
        for word in words {
            assert!(!said.contains(word), "{at} says {word:?}: {said}");
        }
    }
}

fn sorted(mut rows: Vec<Vec<String>>) -> Vec<Vec<String>> {
    rows.sort();
    rows
}

#[test]
fn ac146e_a_review_and_an_evidence_page_say_no_more_than_that_they_changed() {
    let s = store_of_a_person();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, JUDGED, "Secret words.", "More secret words.");
    assert_eq!(app.news_and_when(), [["A review", "It changed", UNCOMMITTED]], "a review");
    edit(&s, OWN, "Secret words.", "More secret words.");
    edit(&s, SAVED, "secret words", "more secret words");
    edit(&s, BARE, "tags: [perf-review]", "tags: [sea]");
    edit(&s, BARE, "subject:", "about:");
    s.write(AT_SEA, &review(Some("pat-doe"), "\n"));
    s.write("resources/n-abc206.md", &review(Some("pat-doe"), "\nSecret words.\n"));
    s.write_bytes(TORN, b"---\ntitle: Pat in private\nkind: project\n---\n\xff\xfe secret words\n");
    assert_eq!(
        sorted(app.news_and_when()),
        [
            ["A page that cannot be read", "It changed", UNCOMMITTED],
            ["A review", "A new page", UNCOMMITTED],
            ["A review", "It changed", UNCOMMITTED],
            ["A review", "It changed", UNCOMMITTED],
            ["A review", "It changed", UNCOMMITTED],
            ["Evidence", "It changed", UNCOMMITTED],
            ["Your review", "It changed", UNCOMMITTED],
        ],
        "a review, one's own, evidence, one that was a review, one that is one now, a new one and one torn"
    );
    tells_nothing_of(&mut app, &["in private", "secret"], TORN);
}

#[test]
fn ac146e_a_line_of_the_history_that_links_to_a_review_is_told_nowhere_and_a_person_s_row_has_no_words_of_one() {
    let s = store_of_a_person();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let harbour_alone = [["The harbour", "Depth changed", UNCOMMITTED]];
    s.write(PAT, &person("review_cycle: 6m\nreview_anchor: 2026-12-20\nowed_alert_days: 3\n"));
    let judging = "- 2026-12-09 — [[n-abc201]] of [[pat-doe]] begun, for [[route]]";
    s.write(LOG, &logged(&[judging, "- 2026-12-09 — [[route]]: kept in [[n-abc203]] of [[pat-doe]]", BEGUN]));
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    assert_eq!(app.news_and_when(), harbour_alone, "a review planned, and lines that link to it and to evidence");
    for path in [PAT, ROUTE] {
        is_not_marked(&mut app, path);
    }
    tells_nothing_of(&mut app, &["n-abc201", "n-abc203"], HARBOUR);

    s.write(HARBOUR, &harbour());
    s.write(LOG, &logged(&["- 2026-12-09 — wrote the review of [[pat-doe]] beside [[route]]", BEGUN]));
    let told = "History has a new line: wrote the review of Pat Doe beside Route planner";
    assert_eq!(
        json!(app.news_and_when()),
        json!([["Pat Doe", "History has a new line", UNCOMMITTED], ["Route planner", told, UNCOMMITTED]]),
        "a line that names no review"
    );
    tells_nothing_of(&mut app, &["n-abc201", "n-abc203"], HARBOUR);

    s.write(JUDGED, &s.read(JUDGED).replacen("---\n", "<<<\n", 1));
    edit(&s, BARE, "tags: [perf-review]", "tags: [sea]");
    s.write(LOG, &logged(&[judging, "- 2026-12-09 — [[route]]: kept in [[n-abc204]] of [[pat-doe]]", BEGUN]));
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    let changed = |title: &str| [title, "It changed", UNCOMMITTED].map(str::to_owned).to_vec();
    let rows =
        [changed("A page that cannot be read"), changed("A review"), harbour_alone[0].map(str::to_owned).to_vec()];
    assert_eq!(sorted(app.news_and_when()), rows, "one review torn, one no longer tagged");
    for path in [PAT, ROUTE] {
        is_not_marked(&mut app, path);
    }
}

fn every_file(s: &Sandbox) -> Vec<(PathBuf, Vec<u8>)> {
    let files = walkdir::WalkDir::new(s.real()).into_iter().map(|entry| entry.expect("an entry"));
    let read = files.filter(|entry| entry.file_type().is_file());
    read.filter_map(|entry| Some((entry.path().to_owned(), fs::read(entry.path()).ok()?))).collect()
}

fn holds(bytes: &[u8], word: &str) -> bool {
    bytes.windows(word.len()).any(|at| at == word.as_bytes())
}

#[test]
fn ac146a_a_version_shown_is_forgotten_when_the_store_is_locked_though_no_window_asks() {
    let s = Sandbox::new().at(NOW);
    let key = s.clone_unlocked(&[(ROUTE, &route())]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    committed(&s, "2026-12-08T18:20:00+00:00");
    let version = app.page(ROUTE)["page"]["version"].clone();
    assert!(version.is_string(), "a version");
    s.pinax(&["encrypt", "--lock"]).ok();
    let at = app.get("/api/changes")["at"].as_u64().expect("a count");
    s.write("projects/last.md", "Written once it was locked.");
    let told = app.get(&format!("/api/changes?since={at}"));
    assert!(told["at"].as_u64().is_some_and(|now| now > at), "the store is read again once it is locked: {told}");
    fs::remove_file(s.store().join("projects/last.md")).expect("removed");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    app.post("/api/seen", &json!({"pages": [{"path": ROUTE, "version": version}], "all": false}));
    assert_eq!(app.news(), [["Route planner", "Risks changed"]]);
}

#[test]
fn ac162d_what_is_noted_of_a_page_seen_is_one_small_file_with_no_word_of_it_that_is_never_pushed() {
    let s = Sandbox::new().at(NOW);
    let key = s.clone_unlocked(&[(ROUTE, &route()), (HARBOUR, &harbour())]);
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: mumbled", "- 2026-12-08 — [[route]]: hummed"]));
    edit(&s, ROUTE, "Few of them.", "Whispered words.");
    s.write("projects/new.md", &project("Never saved", &[]));
    let web = s.serve(&[]);
    let version = |of: &str| s.git(&["rev-parse", of]).ok().stdout.trim().to_owned();
    let first = noted(&s);
    let pages = first["pages"].as_object().expect("each page seen");
    assert!([ROUTE, HARBOUR, "projects/new.md"].iter().all(|path| pages.contains_key(*path)), "{first}");
    assert_eq!(pages[ROUTE]["version"], json!(version(&format!("HEAD:{ROUTE}"))));
    assert_eq!((&pages[ROUTE]["lines"], &pages[HARBOUR]["lines"]), (&json!(2), &json!(0)));
    assert_eq!(pages["projects/new.md"]["version"], Value::Null, "git had none of it");
    for (path, note) in pages {
        let digest = note["digest"].as_str().expect("a digest");
        assert!(digest.len() == 64 && digest.chars().all(|at| at.is_ascii_hexdigit()), "{path}: {note}");
        let mut names: Vec<&String> = note.as_object().expect("what is noted").keys().collect();
        names.sort();
        assert_eq!(names, ["digest", "lines", "version"], "{path}");
    }
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "Whispered words.", "Murmured words.");
    app.sees(ROUTE);
    assert_eq!(app.news(), Vec::<Vec<String>>::new());
    let second = noted(&s);
    assert_ne!(second["pages"][ROUTE]["digest"], first["pages"][ROUTE]["digest"]);
    assert_eq!(second["pages"][ROUTE]["version"], first["pages"][ROUTE]["version"]);

    edit(&s, ROUTE, "Murmured words.", "Said aloud.");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: spoken"]));
    fs::remove_file(s.store().join("projects/new.md")).expect("removed");
    committed(&s, "2026-12-09T07:55:00+00:00");
    s.pinax(&["encrypt", "--lock"]).ok();
    let words = ["Whispered", "Murmured", "mumbled", "hummed", "Never saved"];
    for (path, bytes) in every_file(&s) {
        assert!(!words.iter().any(|word| holds(&bytes, word)), "{}", path.display());
    }
    let all = s.git(&["cat-file", "--batch-all-objects", "--batch"]).ok().stdout;
    assert!(!words.iter().any(|word| all.contains(word)), "an object holds the words");
    let refs = s.git(&["for-each-ref", "--format=%(refname)"]).ok().stdout;
    assert!(!refs.contains("pinax"), "{refs}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "git does not see the file");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    assert_eq!(app.news().len(), 1);
}

#[test]
fn ac162d_what_was_read_is_no_news_until_its_text_changes_and_then_all_that_differs_is() {
    let s = Sandbox::new().at(NOW);
    let key = s.clone_unlocked(&[(ROUTE, &route()), (HARBOUR, &harbour())]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let none = Vec::<Vec<String>>::new();
    edit(&s, ROUTE, "Few of them.", "Fog.");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed"]));
    let whole = ["Route planner", "Risks changed", "History has a new line: sailed"];
    assert_eq!(app.news(), [whole]);
    app.sees(ROUTE);
    assert_eq!(app.news(), none, "read, and not committed");
    committed(&s, "2026-12-08T18:20:00+00:00");
    assert_eq!(app.news(), none, "committed as it was read");
    s.pinax(&["encrypt", "--lock"]).ok();
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    assert_eq!(app.news(), none, "locked and unlocked");
    let text = s.read(ROUTE);
    fs::remove_file(s.store().join(ROUTE)).expect("removed");
    assert_eq!(app.news(), none);
    s.write(ROUTE, &text);
    assert_eq!(app.news(), none, "written anew with the same text, and its line of the log is the one seen");
    drop(web);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news(), none, "in another run");

    edit(&s, ROUTE, "Opening words.", "Closing words.");
    assert_eq!(app.news(), [["Route planner", "The introduction changed", "Risks changed"]]);
    s.write(ROUTE, &text);
    assert_eq!(app.news(), none, "as it was read again");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: landed", "- 2026-12-09 — [[route]]: sailed"]));
    assert_eq!(app.news(), [["Route planner", "History has a new line: landed"]]);
    let list = app.get("/api/list?of=changed");
    let version = &list["changed"]["unseen"]["rows"][0]["version"];
    app.post("/api/seen", &json!({"pages": [{"path": ROUTE, "version": version}], "all": true}));
    assert_eq!(app.news(), none, "marked as seen");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    assert_eq!(app.news(), [["The harbour", "Depth changed"]]);
}

#[test]
fn ac162d_what_was_read_before_it_was_committed_is_news_again_once_the_page_is_rewritten_told_from_what_git_had() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "Drawn by hand. It holds.", "Drawn by an agent.");
    app.sees(ROUTE);
    assert_eq!(app.news_and_when(), NONE, "read");
    committed(&s, THIS_MORNING);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    let harbour = ["The harbour", "Depth changed", UNCOMMITTED];
    assert_eq!(app.news_and_when(), [harbour], "committed as it was read");
    edit(&s, ROUTE, "Drawn by an agent.", "Drawn again.");
    assert_eq!(app.news_and_when(), [["Route planner", "Current state changed", UNCOMMITTED], harbour], "rewritten");
    let page = app.get(&format!("/api/page?path={ROUTE}")).to_string();
    assert!(page.contains("Drawn again.") && page.contains("Drawn by hand."), "{page}");
    assert!(!page.contains("Drawn by an agent."), "{page}");
}

#[test]
fn ac146i_two_runs_that_note_pages_as_seen_at_once_lose_none() {
    let page = |n: usize, says: &str| {
        (format!("projects/p{n}.md"), project(&format!("Page {n}"), &[]) + "\n## One\n\n" + says + "\n")
    };
    let s = store_of(&[]);
    let write = |says: &str| {
        for (path, text) in (0..30).map(|n| page(n, says)) {
            s.write(&path, &text);
        }
    };
    write("First.");
    committed(&s, "2026-12-07T10:00:00+00:00");
    let (web, beside) = (s.serve(&[]), s.serve(&[]));
    write("Second.");
    let sees = |web: &Serving<'_>, from: usize| {
        let mut app = web.asked_by(&s);
        let rows = app.get("/api/list?of=changed")["changed"]["unseen"]["rows"].as_array().expect("rows").clone();
        let of = |row: &Value| json!({"path": row["path"], "version": row["version"]});
        (app, rows.iter().skip(from).step_by(2).map(of).collect::<Vec<Value>>())
    };
    let (mut one, mut two) = (sees(&web, 0), sees(&beside, 1));
    std::thread::scope(|on| {
        for (app, pages) in [&mut one, &mut two] {
            on.spawn(|| {
                pages.iter().for_each(|page| drop(app.post("/api/seen", &json!({"pages": [page], "all": false}))))
            });
        }
    });
    assert_eq!(one.0.news(), Vec::<Vec<String>>::new());
}

#[test]
fn ac146i_nothing_but_the_web_app_writes_it() {
    let s = store();
    s.pinax(&["day"]).ok();
    assert!(!s.store().join(NOTED).exists());
    drop(s.serve(&[]));
    let kept = noted(&s);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    s.pinax(&["set", "route", "next", "Rest"]).ok();
    s.pinax(&["commit", "--checked", ROUTE, "--log", "[[route]]: rested"]).ok();
    s.pinax(&["day"]).ok();
    assert_eq!(noted(&s), kept);
}

fn counting_git(s: &Sandbox) -> (PathBuf, PathBuf) {
    let (path, runs) = (s.root().join("git-counting"), s.root().join("git-runs"));
    let script = format!("#!/bin/sh\necho run >> {}\nexec {} \"$@\"\n", runs.display(), on_path("git").display());
    fs::write(&path, script).expect("a program");
    fs::set_permissions(&path, Permissions::from_mode(0o755)).expect("its mode");
    (path, runs)
}

fn old_versions_told(news: usize) -> (usize, usize, usize) {
    let s = store_of(&[]);
    let page = |n: usize, says: &str| project(&format!("Page {n}"), &[]) + "\n## One\n\n" + says + "\n";
    let write = |s: &Sandbox, says: &str, pages: usize| {
        for n in 1..=pages {
            s.write(&format!("projects/p{n}.md"), &page(n, says));
        }
    };
    write(&s, "First.", 12);
    let (git, runs) = counting_git(&s);
    let s = s.with_env("PINAX_GIT", git.to_str().expect("UTF-8")).counting_programs();
    s.commit_uncounted("projects: 12 files");
    drop(s.serve(&[]));
    write(&s, "Second.", news);
    s.commit_uncounted("projects: files");
    s.programs_started();
    fs::write(&runs, "").expect("none counted yet");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news().len(), news);
    let own = fs::read_to_string(&runs).expect("the runs").lines().count();
    let all = s.programs_started().len();
    write(&s, "Third.", 1);
    s.commit_uncounted("projects: 1 file");
    app.is_told();
    s.programs_started();
    assert_eq!(app.news().len(), news);
    let again = s.programs_started();
    assert!(!again.iter().any(|program| program.contains("smudge")), "an older version is read once a run: {again:?}");
    (own, all, again.len())
}

#[test]
fn ac162a_each_other_page_with_news_adds_at_most_4_programs_once_and_none_of_pinax_s_own() {
    let ((own, all, again), (own_of_ten, all_of_ten, again_of_ten)) = (old_versions_told(1), old_versions_told(10));
    assert_eq!(own, own_of_ten, "the programs Pinax starts itself");
    assert_eq!(again, again_of_ten, "once a run: the next answer costs as much with ten as with one");
    assert!(all_of_ten <= all + 9 * 4, "{all_of_ten} for ten pages, {all} for one");
}

const AFLOAT: &str = "\n## Milestones\n\n- [ ] 2027-01-31 — Report sent\n- [x] Begun\n";

#[test]
fn ac264e_a_code_that_is_given_is_never_news_and_what_changed_beside_it_is() {
    let s = store();
    s.pinax(&["sync"]).ok();
    s.write(ROUTE, &(route() + AFLOAT));
    s.write(HARBOUR, &(harbour() + AFLOAT));
    committed(&s, "2026-12-07T10:00:00+00:00");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news_and_when(), NONE);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    edit(&s, YARD, "# The yard\n", &format!("# The yard\n{AFLOAT}"));
    assert_eq!(app.news().len(), 2);
    app.sees(YARD);
    s.pinax(&["commit", HARBOUR, YARD]).ok();
    assert_eq!((codes_in(&s.read(HARBOUR)).len(), codes_in(&s.read(YARD)).len()), (2, 2), "both were given codes");
    let news = app.news();
    assert_eq!(news, [["The harbour", "Depth changed"]], "what was seen before its commit gave it codes stays seen");
    app.sees(HARBOUR);
    assert_eq!(app.news_and_when(), NONE);

    s.pinax(&["sync"]).ok();
    assert_eq!(codes_in(&s.read(ROUTE)).len(), 2, "given by the sync");
    assert_eq!(app.news_and_when(), NONE);
    for path in [ROUTE, HARBOUR, YARD] {
        is_not_marked(&mut app, path);
    }
    edit(&s, ROUTE, "Few of them.", "Many of them.");
    assert_eq!(app.news(), [["Route planner", "Risks changed"]]);
    let marked = app.get(&format!("/api/page?path={ROUTE}"))["marked"].to_string();
    assert!(marked.contains("Many of them.") && !marked.contains("^m"), "{marked}");
}

#[test]
fn ac264e_a_page_moved_by_the_commit_that_gives_its_codes_is_known() {
    let s = store_of(&[(ROUTE, route() + AFLOAT), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news_and_when(), NONE);
    s.pinax(&["mv", "route", "projects/way"]).ok();
    s.pinax(&["commit", ROUTE, "projects/way.md"]).ok();
    assert_eq!(codes_in(&s.read("projects/way.md")).len(), 2);
    assert_eq!(app.news_and_when(), NONE, "the page that was read, elsewhere and with its codes");
}

#[test]
fn ac261c_a_change_of_a_task_is_no_news_and_no_activity_of_its_page() {
    let s = store_of(&[(ROUTE, route())]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let page = |app: &mut Asking| app.get(&format!("/api/page?path={ROUTE}"))["now"]["page"].clone();
    let (before, news) = (page(&mut app), list(&mut app));
    let activity = s.pinax(&["activity", "--json"]).ok().stdout;
    let slug = ROUTE.trim_start_matches("projects/").trim_end_matches(".md");
    let added = s.pinax(&["task", "add", "Ring the notary", "--page", slug]).ok().stdout;
    assert_eq!(s.committed_tasks().len(), 1, "{added}");
    let id = &added["added ".len()..][.."task:".len() + 8];
    s.pinax(&["task", "done", id]).ok();
    assert_eq!(list(&mut app), news);
    is_not_marked(&mut app, ROUTE);
    assert_eq!(page(&mut app)["activity"], before["activity"]);
    assert_eq!(s.pinax(&["activity", "--json"]).ok().stdout, activity);
}
