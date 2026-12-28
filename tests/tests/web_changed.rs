use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use pinax_spec::changing::{LISTS_WHAT_IS_ASKED, tab_to};
use pinax_spec::reading::{SHAPES, blocks, never_says, reads_well, shows_a_block};
use pinax_spec::waiting::{Reading, field, focus_where, items, leaves, page_text, script, text_of, texts, the_session};
use pinax_spec::walking::step;
use pinax_spec::workload::{page, project};
use pinax_spec::{
    Asking, Client, Sandbox, Serving, evidence_page, fm, meeting_page, on_path, review_page, series_page, words,
};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const TODAY: &str = "Wednesday 9 December";

const NEWS: &str = "What changed";

const UNSEEN: &str = "Not seen yet";

const SEEN: &str = "Already seen";

const ALL_SEEN: &str = "Mark all as seen";

const UNCOMMITTED: &str = "not committed yet";

const NO_COMPARING: &str = "It cannot be compared with what you saw";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const BEFORE: &str = "What it said before";

const SINCE: &str = "Changed since you last looked:";

const SHOW_ME: &str = "Show me";

const CROSS: &str = "Hide this line";

const NOTED: &str = ".git/pinax/seen-v1.json";

const LOG: &str = "log.md";

const LOG_HEAD: &str = "# Log\n\nAppend-only activity log. Newest first.\n\n";

const ROUTE: &str = "projects/route.md";

const HARBOUR: &str = "projects/harbour.md";

const PAT: &str = "resources/pat-doe.md";

const JUDGED: &str = "resources/n-abc201.md";

const MET: &str = "resources/weekly/2026-12-08-weekly.md";

const FIELDS: [(&str, &str); 3] = [("due", "2026-12-20"), ("next", "Call the bank"), ("tags", "[sea]")];

const BODY: &str = "
Opening words.

## Current state

Drawn by hand. It holds.

## Risks

Few of them.
";

const YARD: &str = "projects/yard.md";

const PLANS: &str = "projects/plans.md";

const PORT: &str = "projects/port.md";

const CHILD: &str = "projects/child.md";

const BEGUN: &str = "- 2026-10-02 — [[route]]: begun";

const LAST_NIGHT: &str = "2026-12-08T18:20:00+00:00";

const THIS_MORNING: &str = "2026-12-09T07:55:00+00:00";

const NEXT: &str = "What comes next?";

const STEP_DONE: &str = "Step done, the next one is set";

fn route() -> String {
    project("Route planner", &FIELDS) + BODY
}

fn harbour() -> String {
    project("The harbour", &[]) + "\n## Depth\n\nNine metres.\n"
}

fn logged(lines: &[&str]) -> String {
    format!("{LOG_HEAD}{}\n", lines.join("\n"))
}

fn build(s: &Sandbox, pages: &[(&str, String)]) {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    committed(s, "2026-10-01T12:00:00+00:00");
    s.write(LOG, &logged(&[BEGUN]));
    for (path, text) in pages {
        s.write(path, text);
    }
    s.pinax(&["reindex"]).ok();
    committed(s, "2026-10-02T12:00:00+00:00");
}

fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    build(&s, pages);
    s
}

fn build_the_store(s: &Sandbox) {
    build(s, &[(ROUTE, route()), (HARBOUR, harbour()), (YARD, project("The yard", &[]))]);
}

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("changed-three-projects", build_the_store);
    s
}

fn build_a_person_s(s: &Sandbox) {
    build(
        s,
        &[
            (PAT, person("")),
            (JUDGED, review(Some("pat-doe"), "\n## Assessment\n\nSecret words.\n")),
            (OWN, review(None, "\n## Assessment\n\nSecret words.\n")),
            (SAVED, evidence_page(Some("pat-doe"), &["- 2026-12-02 — secret words"])),
            (BARE, review(Some("pat-doe"), "\n")),
            (AT_SEA, fm("Pat at sea", "resource", "active", &[], "")),
            (TORN, project("Torn apart", &[])),
            (ROUTE, route()),
            (HARBOUR, harbour()),
        ],
    );
}

fn store_of_a_person() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("changed-a-person", build_a_person_s);
    s
}

const OWN: &str = "resources/n-abc202.md";

const SAVED: &str = "resources/n-abc203.md";

const BARE: &str = "resources/n-abc204.md";

const AT_SEA: &str = "resources/n-abc205.md";

const TORN: &str = "projects/torn.md";

fn person(extra: &str) -> String {
    fm("Pat Doe", "resource", "active", &["person"], extra) + "\n## Context\n\nLikes tea.\n"
}

fn review(subject: Option<&str>, body: &str) -> String {
    review_page("2026-12-22", "planned", subject, "2026-06-01", body).replace("Review", "Pat in private")
}

fn committed(s: &Sandbox, at: &str) {
    committed_as(s, "store: pages", at, at);
}

fn committed_as(s: &Sandbox, subject: &str, written: &str, recorded: &str) {
    s.git(&["add", "-A"]).ok();
    let past = ["-c", "core.hooksPath=/dev/null", "-c", "maintenance.auto=false", "commit", "-q", "-m", subject];
    s.git_env(&[("GIT_AUTHOR_DATE", written), ("GIT_COMMITTER_DATE", recorded)], &past).ok();
}

fn edit(s: &Sandbox, path: &str, from: &str, to: &str) {
    let text = s.read(path);
    assert!(text.contains(from), "{from:?} in {path}:\n{text}");
    s.write(path, &text.replacen(from, to, 1));
}

fn is_gone(s: &Sandbox, path: &str) {
    fs::remove_file(s.store().join(path)).expect("a page removed");
}

fn list(app: &mut Asking) -> Value {
    app.get("/api/list?of=changed")["changed"].clone()
}

const NONE: [[&str; 0]; 0] = [];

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

#[track_caller]
fn note_file(s: &Sandbox) -> PathBuf {
    let path = s.store().join(NOTED);
    assert!(path.is_file(), "what is noted of the pages seen is in no {NOTED}");
    path
}

#[track_caller]
fn noted(s: &Sandbox) -> Value {
    let text = fs::read_to_string(note_file(s)).expect("a file that reads");
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{why}:\n{text}"))
}

#[track_caller]
fn lose_what_was_seen(s: &Sandbox) {
    let id = noted(s)["pages"][ROUTE]["version"].as_str().expect("the version git had").to_owned();
    fs::remove_file(s.store().join(".git/objects").join(&id[..2]).join(&id[2..])).expect("the version, gone");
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

#[track_caller]
fn opens_the_day(client: &mut Client, web: &Serving<'_>) {
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(TODAY);
}

#[track_caller]
fn today(client: &mut Client) {
    client.follow("Today");
    client.shows(TODAY);
}

fn link(to: &str) -> String {
    format!("[...document.querySelectorAll('a')].find((at) => decodeURIComponent(at.pathname) === {to:?})")
}

#[track_caller]
fn clicks(client: &mut Client, at: &str) {
    client.until(&format!("(() => {{ const at = {at}; at?.click(); return !!at }})()"));
}

#[track_caller]
fn shows_page(client: &mut Client, title: &str, words: &str) {
    client.follow(title);
    client.shows(words);
}

const ENTRY: &str = "(() => {
    const at = [...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed');
    return at ? at.innerText.split(/\\s+/).filter(Boolean).join(' ') : 'none';
})()";

const THE_LIST: &str =
    "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed')";

#[track_caller]
fn is_on_the_list(client: &mut Client) {
    client.until("location.pathname === '/lists/changed'");
    client.offers("heading", NEWS);
}

#[track_caller]
fn follow_the_list(client: &mut Client) {
    clicks(client, THE_LIST);
    is_on_the_list(client);
}

#[track_caller]
fn counts(client: &mut Client, pages: usize) {
    let entry = if pages == 0 { NEWS.to_owned() } else { format!("{NEWS} {pages}") };
    client.until(&format!("{ENTRY} === {entry:?}"));
}

#[track_caller]
fn unseen(client: &mut Client, rows: &[&[&str]]) {
    if rows.is_empty() {
        client.shows("Nothing is new since you last looked.");
    }
    client.lists(UNSEEN, rows);
}

fn highlighted() -> Reading<Vec<String>> {
    texts(
        "[...document.querySelectorAll('mark')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())",
    )
}

#[track_caller]
fn has_no_mark(client: &mut Client, after: &str) {
    for says in [CHANGED, ADDED, REMOVED, "New"] {
        client.has_by_then(after, blocks(says).called(says), Vec::<String>::new());
    }
    client.has_by_then(after, highlighted(), Vec::<String>::new());
    never_says(client, after, &[SINCE]);
}

fn foot() -> Reading<String> {
    let said = "[...document.querySelectorAll('[aria-live] *')].map((at) => at.textContent).find((says) => says.startsWith('Changed since')) ?? ''";
    text_of(said)
}

const IN_VIEW: &str = "(says) => {
    const at = [...document.querySelectorAll('main *')].findLast((at) => at.textContent.includes(says));
    const { top, bottom } = at.getBoundingClientRect();
    return top < innerHeight && bottom > 0;
}";

#[track_caller]
fn is_in_view(client: &mut Client, words: &str) {
    client.until(&format!("({IN_VIEW})({words:?})"));
}

const OPENS_WHAT_IT_SAID: &str =
    "[...document.querySelectorAll('details:not([open]) > summary')].forEach((at) => at.click())";

#[track_caller]
fn marks(client: &mut Client, of: [&[&str]; 4], places: &str) {
    for (says, want) in [CHANGED, ADDED, REMOVED, "New"].into_iter().zip(of) {
        client.has(blocks(says).called(says), want);
    }
    client.has(foot(), format!("{SINCE} {places}"));
}

#[track_caller]
fn step_done(client: &mut Client, next: &str) {
    client.choose("button", "Step done");
    sets_next(client, next);
}

#[track_caller]
fn tab_and_press(client: &mut Client, js: &str, key: &str) {
    tab_to(client, js);
    client.press_on(&focus_where(js), key);
}

#[track_caller]
fn sets_next(client: &mut Client, next: &str) {
    client.fill(NEXT, next);
    client.press_on(&field(NEXT), "Enter");
    client.shows(STEP_DONE);
}

#[test]
fn ac146a_ac146d_ac146f_a_page_is_seen_once_it_is_left_in_its_window_and_the_list_draws_and_marks_the_rest() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let route = ["Route planner", "Risks changed", UNCOMMITTED];

    step(client, "the day, with nothing new", |client| {
        opens_the_day(client, &web);
        counts(client, 0);
        let entries =
            "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].slice(0, 4).map((at) => at.pathname).join(' ')";
        client.has(entries, "/ /lists/changed /lists/inbox /lists/goals");
    });
    step(client, "a page is seen once another screen is opened from it", |client| {
        edit(&s, ROUTE, "Few of them.", "Fog.");
        counts(client, 1);
        shows_page(client, "Route planner", "Fog.");
        today(client);
        counts(client, 0);
    });
    step(client, "and once the window goes back", |client| {
        edit(&s, ROUTE, "Fog.", "Fog and ice.");
        counts(client, 1);
        shows_page(client, "Route planner", "Fog and ice.");
        client.back();
        client.shows(TODAY);
        counts(client, 0);
    });
    step(client, "of two pages each as it is left, for a page and for a list", |client| {
        edit(&s, HARBOUR, "Nine metres.", "Nine metres, by [[route]].");
        edit(&s, ROUTE, "Fog and ice.", "Ice.");
        counts(client, 2);
        shows_page(client, "The harbour", "Nine metres, by");
        shows_page(client, "Route planner", "Ice.");
        counts(client, 1);
        client.follow("Projects 3");
        client.shows("Active");
        counts(client, 0);
    });
    step(client, "a reload, an address typed and a window closed leave it unseen", |client| {
        today(client);
        edit(&s, ROUTE, "Ice.", "Fog.");
        counts(client, 1);
        shows_page(client, "Route planner", "Fog.");
        client.reload();
        client.shows("Fog.");
        counts(client, 1);
        client.goto(web.origin());
        client.shows(TODAY);
        counts(client, 1);
        let mut closed = s.client();
        closed.open_let_in_as(client, &format!("{}/{ROUTE}", web.origin()));
        closed.shows("Fog.");
        drop(closed);
        edit(&s, HARBOUR, "Nine metres, by", "Ten metres, by");
        counts(client, 2);
    });
    step(client, "the list draws each with its icon, its words and when", |client| {
        client.follow(&format!("{NEWS} 2"));
        is_on_the_list(client);
        unseen(client, &[&route, &["The harbour", "Depth changed", UNCOMMITTED]]);
        let icons = "[...document.querySelectorAll('main li')].filter((at) => at.checkVisibility()).every((at) => at.querySelector('svg'))";
        client.has(script(icons).called("each has its icon"), true);
    });
    step(client, "a commit alone changes when, on the list that is open", |client| {
        committed(&s, LAST_NIGHT);
        let when = "yesterday, 18:20";
        unseen(client, &[&["Route planner", "Risks changed", when], &["The harbour", "Depth changed", when]]);
    });
    step(client, "a page opened from the list is off it once the window is back", |client| {
        shows_page(client, "The harbour", "Ten metres, by");
        client.back();
        counts(client, 1);
        unseen(client, &[&["Route planner", "Risks changed", "yesterday, 18:20"]]);
    });
    step(client, "marked all as seen, what landed since the list was drawn stays new", |client| {
        edit(&s, HARBOUR, "Ten metres, by", "Nine metres, by");
        counts(client, 2);
        client.hold_answers("/api/changes?since=*");
        client.reload();
        unseen(
            client,
            &[&["The harbour", "Depth changed", UNCOMMITTED], &["Route planner", "Risks changed", "yesterday, 18:20"]],
        );
        edit(&s, HARBOUR, "\n## Depth", "\nBy the sea.\n\n## Depth");
        client.choose("button", ALL_SEEN);
        unseen(client, &[&["The harbour", "The introduction changed", "Depth changed", UNCOMMITTED]]);
        counts(client, 1);
        client.let_answers_come();
        client.choose("button", ALL_SEEN);
        unseen(client, &[]);
        counts(client, 0);
        client.waits_for(page_text(), "with nothing left to mark", |text| !text.contains(ALL_SEEN));
    });
    step(client, "what was worked on lately is folded away, with its date", |client| {
        client.shows("The last two weeks, your own changes too");
        client.waits_for(leaves(), "folded", |leaves| !leaves.contains(&"yesterday".to_owned()));
        client.click(SEEN);
        client.shows("yesterday");
        let row = ["Route planner", "yesterday"].map(str::to_owned).to_vec();
        client.waits_for(items(SEEN), &format!("with {row:?}"), |rows| rows.contains(&row));
    });
}

#[test]
fn ac146a_a_store_locked_or_lost_while_a_page_is_open_leaves_it_unseen() {
    let s = store();
    let key = s.export_key_at(&s.store(), "store").display().to_string();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page with news is open", |client| {
        edit(&s, ROUTE, "Few of them.", "Fog.");
        committed(&s, THIS_MORNING);
        opens_the_day(client, &web);
        counts(client, 1);
        shows_page(client, "Route planner", "Fog.");
        counts(client, 1);
    });
    step(client, "the store is locked, another screen is opened, and nothing is counted", |client| {
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        client.follow("Today");
        client.shows("Your store is locked");
        client.until(&format!("{ENTRY} === {NEWS:?}"));
    });
    step(client, "unlocked, it is news still", |client| {
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows(TODAY);
        counts(client, 1);
    });
    step(client, "and so it is once the store is lost and found while it is open", |client| {
        shows_page(client, "Route planner", "Fog.");
        let aside = s.root().join("aside");
        fs::rename(s.store(), &aside).expect("the store set aside");
        clicks(client, &link("/"));
        client.shows("There is no store here");
        fs::rename(&aside, s.store()).expect("the store put back");
        assert_eq!(s.serve(&[]).asked_by(&s).news(), [["Route planner", "Risks changed"]]);
    });
}

#[test]
fn ac146g_an_open_page_marks_what_is_new_against_the_version_seen_until_it_is_left() {
    let far = (1..=60).map(|n| format!("Paragraph {n}.\n\n")).collect::<String>();
    let long = route().replace("Opening words.\n", &format!("Opening words.\n\n{far}"));
    let old = BODY.replace("It holds.\n", "It holds.\n\nBy a hand long gone.\n\nIt is old.\n");
    let s = store_of(&[
        (ROUTE, long),
        (HARBOUR, harbour().replace("## Depth", "Depth\n-----")),
        (PLANS, project("Old plans", &[("due", "2026-12-29")]) + &old),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let child = |fields: &[(&str, &str)]| project("Child", &[&[("parent", "[[route]]")], fields].concat());

    step(client, "the day, with two pages of news", |client| {
        opens_the_day(client, &web);
        edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-29");
        edit(&s, ROUTE, "It holds.", "It leaks.");
        edit(&s, ROUTE, "Few of them.", "Few of them.\n\nAnd the ice.");
        s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", BEGUN]));
        s.write(CHILD, &child(&[]));
        counts(client, 2);
    });
    step(client, "each block that changed is marked, and the line at the foot names where", |client| {
        shows_page(client, "Route planner", "It leaks.");
        let changed = ["Due 29 December", "Drawn by hand. It leaks."];
        let places = "its details, Current state, Risks and History";
        marks(client, [&changed, &["And the ice."], &[], &["9 December sailed"]], places);
        let under = "innerHeight - document.querySelector('[data-since] [aria-live]').getBoundingClientRect().bottom";
        client.has(script(under).called("the line floats over the window's edge"), 24);
        client.has(highlighted(), ["Due 29 December", "It leaks."]);
        never_says(client, "And the ice.", &["Mark as read", "just now"]);
    });
    step(client, "what a block said before opens in its place", |client| {
        never_says(client, "And the ice.", &["Drawn by hand. It holds."]);
        client.does(OPENS_WHAT_IT_SAID);
        client.shows("Drawn by hand. It holds.");
    });
    step(client, "the line goes to the first", |client| {
        client.does("scrollTo(0, document.documentElement.scrollHeight)");
        client.choose("button", SHOW_ME);
        is_in_view(client, "Due 29 December");
    });
    step(client, "what changes while it is open is marked too", |client| {
        s.write(CHILD, &child(&[("next", "Walk")]));
        s.write("projects/other.md", &(project("Another", &[]) + "\nBy way of [[route]].\n"));
        client.shows("By way of Route planner.");
        client.waits_for(blocks(ADDED), "with the other page", |added| {
            added.iter().any(|block| block.contains("Another"))
        });
        edit(&s, ROUTE, "\n## Current state\n\nDrawn by hand. It leaks.\n", "\n## Current state\n");
        shows_a_block(client, REMOVED);
        edit(&s, ROUTE, "And the ice.", "And the ice. And fog.");
        client.shows("And fog.");
        client.waits_for(blocks(ADDED), "with the ice and the fog in one", |added| {
            added.iter().filter(|block| block.contains("And the ice. And fog.")).count() == 1
        });
    });
    step(client, "its cross hides the line alone", |client| {
        client.choose("button", CROSS);
        client.gone(SINCE);
        client.waits_for(blocks(REMOVED).called("the marks stay"), "one at least", |removed| !removed.is_empty());
    });
    step(client, "left and opened again it has no mark", |client| {
        today(client);
        client.back();
        has_no_mark(client, "And fog.");
    });
    step(client, "what was taken away is said, and opens in its place", |client| {
        today(client);
        edit(&s, PLANS, "\nBy a hand long gone.\n", "");
        edit(&s, PLANS, "due: 2026-12-29\n", "");
        counts(client, 3);
        shows_page(client, "Old plans", "Few of them.");
        client.has(blocks(REMOVED).map(|removed| removed.len()), 2);
        client.has_by_then("Few of them.", blocks(CHANGED), Vec::<String>::new());
        client.has(foot(), format!("{SINCE} its details and Current state"));
        never_says(client, "Few of them.", &["long gone", "Due 29 December"]);
        client.does(OPENS_WHAT_IT_SAID);
        client.shows("By a hand long gone.");
        client.shows("Due 29 December");
    });
    step(client, "a page never seen has no mark, but what changes while it is open", |client| {
        s.write("projects/new.md", &(project("Just made", &[]) + "\n## Plan\n\nTo go.\n"));
        today(client);
        shows_page(client, "Just made", "To go.");
        has_no_mark(client, "To go.");
        edit(&s, "projects/new.md", "To go.", "To stay.");
        client.shows("To stay.");
        client.has(blocks(CHANGED), ["To stay."]);
    });
    step(client, "a page with nothing that is news has none", |client| {
        today(client);
        edit(&s, HARBOUR, "verified: 2026-12-01", "verified: 2026-12-08");
        edit(&s, HARBOUR, "Nine metres.", "Nine\nmetres.");
        client.follow("Projects 6");
        client.follow("The harbour");
        has_no_mark(client, "8 December");
    });
    step(client, "a section has one name in the list and on the page, however its heading is written", |client| {
        today(client);
        edit(&s, HARBOUR, "Nine\nmetres.", "Ten metres.");
        follow_the_list(client);
        let new = |title| [title, "A new page", UNCOMMITTED];
        unseen(client, &[&new("Another"), &new("Child"), &["The harbour", "Depth changed", UNCOMMITTED]]);
        shows_page(client, "The harbour", "Ten metres.");
        client.has(foot(), format!("{SINCE} Depth"));
    });
}

#[test]
fn ac146g_ac146h_what_others_changed_stays_marked_beside_the_app_s_own_and_a_person_a_review_and_a_meeting_mark_it_too()
{
    let s = store_of(&[
        (ROUTE, route().replace("Opening words.", "Opening words.\n\n**Next:** Call the bank")),
        (HARBOUR, project("The harbour", &FIELDS) + BODY),
        ("areas/example-area.md", page("The sea", "area", "active", "2026-10-01", &[])),
        (PAT, person("")),
        (JUDGED, review(Some("pat-doe"), "\n## Assessment\n\nDoes it well.\n")),
        ("resources/weekly.md", series_page("Weekly", &["pat-doe"], "")),
        (MET, meeting_page("weekly", "2026-12-08") + "\n## Notes\n\nWe sat down.\n"),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page an agent changed", |client| {
        opens_the_day(client, &web);
        edit(&s, ROUTE, "It holds.", "It leaks.");
        edit(&s, ROUTE, "Few of them.", "Few of them.\n\nAnd the ice.");
        edit(&s, ROUTE, "status: active", "status: blocked");
        counts(client, 1);
        shows_page(client, "Route planner", "It leaks.");
    });
    step(client, "a status chosen after the agent's leaves every other mark", |client| {
        client.choose("button", "Blocked");
        client.choose("menuitemradio", "Active");
        client.gone("Blocked");
        let changed = ["Drawn by hand. It leaks."];
        marks(client, [&changed, &["And the ice."], &[], &[]], "Current state and Risks");
    });
    step(client, "and so does a step done, which is marked beside them", |client| {
        step_done(client, "Rest");
        client.shows("Next: Rest");
        let changed = ["Rest", "Next: Rest", "Drawn by hand. It leaks."];
        let places = "its details, its introduction, Current state, Risks and History";
        marks(client, [&changed, &["And the ice."], &[], &["9 December done: Call the bank"]], places);
    });
    step(client, "a fact that is never news is not marked on an open page", |client| {
        today(client);
        shows_page(client, "The harbour", "Started");
        edit(&s, HARBOUR, "started: 2026-12-01\n", "");
        edit(&s, HARBOUR, "tags: [sea]", "tags: [ice]");
        client.until("!document.body.innerText.includes('Started')");
        client.shows("ice");
        marks(client, [&["ice"], &[], &[], &[]], "its details");
    });
    step(client, "what the agent changed there stays marked after a step done", |client| {
        step_done(client, "Rest");
        client.shows("Rest");
        marks(client, [&["Rest", "ice"], &[], &[], &["9 December done: Call the bank"]], "its details and History");
    });
    for (name, path, from, to) in [
        ("a person's page marks what is new", PAT, "Likes tea.", "Likes coffee."),
        ("a review's page marks what is new", JUDGED, "Does it well.", "Does it very well."),
        ("a meeting's page marks what is new", MET, "We sat down.", "We stood up."),
    ] {
        step(client, name, |client| {
            edit(&s, path, from, to);
            follow_the_list(client);
            clicks(client, &link(&format!("/{path}")));
            client.shows(to);
            client.has(blocks(CHANGED), [to]);
            client.has(highlighted(), [to]);
            client.click(BEFORE);
            client.shows(from);
            client.waits_for(foot(), &format!("begun by {SINCE:?}"), |foot| foot.starts_with(SINCE));
        });
    }
}

#[test]
fn ac146h_ac162d_a_change_made_in_the_app_is_no_news_but_beside_another_s_until_the_page_is_left() {
    let dated = route().replace("due: 2026-12-20", "due: 2026-12-08").replace("Call the bank", "Call [[harbour]]");
    let s = store_of(&[(ROUTE, dated), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let harbour = ["The harbour", "Depth changed", UNCOMMITTED];
    let agents = ["Route planner", "Risks changed", UNCOMMITTED];

    step(client, "a date moved from its row on the day", |client| {
        opens_the_day(client, &web);
        client.open_menu_of("Route planner");
        client.choose("menuitem", "Move the date…");
        client.click("In a week");
        client.shows("Moved to 16 December");
        counts(client, 0);
    });
    step(client, "a step done on its page, with its entry, marks nothing", |client| {
        shows_page(client, "Route planner", "Few of them.");
        step_done(client, "Rest");
        has_no_mark(client, "Rest");
        follow_the_list(client);
        unseen(client, &[]);
    });
    step(client, "nor is its undo news", |client| {
        client.choose("button", "Undo");
        client.shows("Undone");
        counts(client, 0);
        unseen(client, &[]);
    });
    step(client, "what another changes since is, of its own page and of that one", |client| {
        edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
        unseen(client, &[&harbour]);
        edit(&s, ROUTE, "due: 2026-12-16", "due: 2026-12-08");
        unseen(client, &[&["Route planner", "The date moved to 8 December", UNCOMMITTED], &harbour]);
        committed(&s, THIS_MORNING);
        let when = "today, 07:55";
        unseen(
            client,
            &[&["Route planner", "The date moved to 8 December", when], &["The harbour", "Depth changed", when]],
        );
        client.choose("button", ALL_SEEN);
        unseen(client, &[]);
    });
    step(client, "a step done from its row on a page with news shows beside the rest", |client| {
        edit(&s, ROUTE, "Few of them.", "Fog.");
        unseen(client, &[&agents]);
        today(client);
        client.open_menu_of("Route planner");
        client.choose("menuitem", "Step done, what next…");
        sets_next(client, "Rest");
        follow_the_list(client);
        let entry = "History has a new line: done: Call The harbour";
        unseen(client, &[&["Route planner", "The next step changed", "Risks changed", entry, UNCOMMITTED]]);
    });
    step(client, "undone, the rest alone is news", |client| {
        client.choose("button", "Undo");
        client.shows("Undone");
        assert!(s.read(ROUTE).contains("[[harbour]]") && !s.read(LOG).contains("harbour"), "{}", s.read(LOG));
        unseen(client, &[&agents]);
    });
    step(client, "on its page both are marked", |client| {
        shows_page(client, "Route planner", "Fog.");
        step_done(client, "Rest");
        marks(
            client,
            [&["Rest", "Fog."], &[], &[], &["9 December done: Call The harbour"]],
            "its details, Risks and History",
        );
    });
    step(client, "and left, all of it is seen", |client| {
        follow_the_list(client);
        unseen(client, &[]);
    });
}

#[test]
fn ac146h_what_an_agent_writes_in_a_session_beside_the_page_is_news() {
    let s = store().with_hc();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a session beside a page", |client| {
        opens_the_day(client, &web);
        client.follow("Route planner");
        client.choose("button", "Start a session");
        client.shows("ready");
    });
    step(client, "what its agent writes on the page is marked", |client| {
        let both = format!("sed -i 's/Few of them/Fog/' {ROUTE}; sed -i 's/Nine metres/Ten metres/' {HARBOUR}");
        s.has_agent_write(&both);
        client.type_on(&the_session(), "write");
        client.press_on(&the_session(), "Enter");
        client.shows("did write");
        client.shows("Fog.");
        client.has(blocks(CHANGED), ["Fog."]);
    });
    step(client, "and is news in the list, the page left seen", |client| {
        client.choose("button", "Side bar");
        counts(client, 2);
        follow_the_list(client);
        unseen(client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
    });
}

const ASKED_BUT_THE_WAIT_FOR_CHANGES: &str = "asked.filter((at) => !at.startsWith('/api/changes'))";

#[track_caller]
fn asks_first(client: &mut Client, at: &str, first: &str, shows: impl FnOnce(&mut Client)) {
    client.does("void (asked.length = 0)");
    client.hold_answers("/api/seen");
    clicks(client, at);
    shows(client);
    let asked = script(ASKED_BUT_THE_WAIT_FOR_CHANGES).map(|asked| asked[0].clone());
    client.has(asked.called("what was clicked is asked for first"), first);
    client.let_answers_come();
}

#[test]
fn ac161d_a_click_asks_for_its_page_first_and_the_page_left_is_still_seen_and_said_to_be() {
    let s = store();
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a page with news is open", |client| {
        opens_the_day(client, &web);
        edit(&s, ROUTE, "Few of them.", "Few of them, and the ice.");
        edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
        counts(client, 2);
        shows_page(client, "Route planner", "and the ice.");
        client.does(LISTS_WHAT_IS_ASKED);
    });
    step(client, "another page is clicked", |client| {
        let first = format!("/api/page?path={HARBOUR}");
        asks_first(client, &link(&format!("/{HARBOUR}")), &first, |client| client.shows("Ten metres."));
        counts(client, 1);
    });
    step(client, "the day is clicked", |client| {
        asks_first(client, &link("/"), "/api/day", |client| client.shows(TODAY));
        counts(client, 0);
    });
    step(client, "the list is clicked", |client| {
        edit(&s, HARBOUR, "Ten metres.", "Eleven metres.");
        counts(client, 1);
        shows_page(client, "The harbour", "Eleven metres.");
        asks_first(client, THE_LIST, "/api/list?of=changed", |client| client.offers("heading", NEWS));
        counts(client, 0);
        unseen(client, &[]);
    });
    step(client, "the list left before it was told so does not show it once it is back", |client| {
        edit(&s, HARBOUR, "Eleven metres.", "Twelve metres.");
        counts(client, 1);
        shows_page(client, "The harbour", "Twelve metres.");
        client.hold_answers("/api/seen");
        follow_the_list(client);
        clicks(client, &link("/"));
        client.shows(TODAY);
        client.let_answers_come();
        counts(client, 0);
        client.back();
        client.offers("heading", NEWS);
        unseen(client, &[]);
    });
}

#[test]
fn ac146i_two_windows_and_two_runs_lose_nothing_of_each_other_and_a_version_lost_marks_nothing() {
    let s = store();
    let (web, beside) = (s.serve(&[]), s.serve(&[]));
    let (one, mut two, mut third) = (&mut s.client(), s.client(), s.client());

    step(one, "two windows of one run and one of another, each on a page of its own", |one| {
        opens_the_day(one, &web);
        opens_the_day(&mut two, &beside);
        third.open_let_in_as(one, web.origin());
        third.resize(1440, 900);
        third.shows(TODAY);
        edit(&s, ROUTE, "Few of them.", "Fog.");
        edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
        edit(&s, YARD, "status: active", "status: blocked");
        for (client, title, shows) in [
            (&mut *one, "Route planner", "Fog."),
            (&mut two, "The harbour", "Ten metres."),
            (&mut third, "The yard", "Blocked"),
        ] {
            counts(client, 3);
            shows_page(client, title, shows);
        }
    });
    step(one, "all three are left at once, and all are seen", |one| {
        let leave = format!("{}.click()", link("/"));
        for client in [&mut *one, &mut two, &mut third] {
            client.does(&leave);
        }
        for client in [&mut *one, &mut two, &mut third] {
            client.shows(TODAY);
        }
        counts(one, 0);
        counts(&mut third, 0);
    });
    drop((web, two, third));
    beside.interrupt().ok();
    let again = s.serve(&[]);
    assert_eq!(again.asked_by(&s).news(), NONE, "a run that ends keeps what was seen");
    drop(again);
    committed(&s, "2026-12-08T12:00:00+00:00");
    edit(&s, ROUTE, "Opening words.", "Closing words.");
    committed(&s, LAST_NIGHT);
    lose_what_was_seen(&s);
    let web = s.serve(&[]);
    step(one, "a version that cannot be read any more says so in the list", |one| {
        opens_the_day(one, &web);
        counts(one, 1);
        follow_the_list(one);
        unseen(one, &[&["Route planner", NO_COMPARING, "yesterday, 18:20"]]);
    });
    step(one, "and on its page, where nothing is marked", |one| {
        edit(&s, ROUTE, "Closing words.", "Last words.");
        shows_page(one, "Route planner", "Last words.");
        one.shows(NO_COMPARING);
        has_no_mark(one, "Last words.");
    });
    step(one, "left, the page is seen", |one| {
        today(one);
        counts(one, 0);
    });
}

#[test]
fn ac146b_ac146l_the_list_a_page_and_its_line_are_used_by_keyboard_alone_and_read_in_light_wide_and_in_dark_at_760_pixels()
 {
    let s = store_of_a_person();
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    committed(&s, "2026-12-08T12:00:00+00:00");
    drop(s.serve(&[]));
    edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-29");
    edit(&s, ROUTE, "tags: [sea]", "tags: [sea, land]");
    edit(&s, ROUTE, "It holds.", "It leaks by [[harbour]] and `a name`.");
    edit(&s, ROUTE, "Few of them.", "- One\n- Two");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", BEGUN]));
    edit(&s, JUDGED, "Secret words.", "More secret words.");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let on_the_page =
        "document.activeElement.pathname === '/projects/route.md' && !!document.activeElement.closest('main')";
    let on_what_is_folded =
        format!("document.activeElement !== document.body && document.activeElement.textContent.includes({SEEN:?})");
    let focused = |says: &str| format!("document.activeElement.textContent.trim() === {says:?}");
    let route = [
        "Route planner",
        "The date moved to 29 December",
        "Current state changed",
        "Risks changed",
        "and 2 more",
        UNCOMMITTED,
    ];

    step(client, "by its keys the list is opened", |client| {
        opens_the_day(client, &web);
        counts(client, 2);
        tab_and_press(client, "document.activeElement.pathname === '/lists/changed'", "Enter");
        is_on_the_list(client);
        unseen(client, &[&["A review", "It changed", UNCOMMITTED], &route]);
    });
    step(client, "the keyboard comes to what marks all, to a page and to what is folded, which it opens", |client| {
        tab_to(client, &focused(ALL_SEEN));
        tab_to(client, on_the_page);
        tab_and_press(client, &on_what_is_folded, "Enter");
        client.shows("yesterday");
        reads_well(client, "what changed", SHAPES[0]);
    });
    step(client, "back by a key, a page is opened", |client| {
        client.press_on(&focus_where(&on_what_is_folded), "Shift+Tab");
        client.press_on(&focus_where(on_the_page), "Enter");
        client.shows("It leaks by");
    });
    step(client, "what a block said before is opened by a key", |client| {
        never_says(client, "It leaks by", &["Due 20 December"]);
        tab_and_press(client, &focused(BEFORE), "Enter");
        client.shows("Due 20 December");
        client.does(OPENS_WHAT_IT_SAID);
        reads_well(client, "a page marked", SHAPES[0]);
    });
    step(client, "the line at the foot goes to the first, and leaves, by a key", |client| {
        tab_and_press(client, &focused(SHOW_ME), "Enter");
        is_in_view(client, "Due 29 December");
        let named =
            "(document.activeElement.ariaLabelledByElements?.[0]?.textContent ?? document.activeElement.ariaLabel)";
        tab_and_press(client, &format!("{named} === {CROSS:?}"), "Enter");
        client.gone(SINCE);
        client.until("document.activeElement !== document.body");
    });
    let web = s.serve(&[]);
    step(client, "the list, dark and narrow", |client| {
        let (scheme, width) = SHAPES[1];
        client.open_as(web.address(), scheme, (width, 900));
        client.shows(TODAY);
        client.goto(&format!("{}/lists/changed", web.origin()));
        client.shows("and 2 more");
        client.click(SEEN);
        client.shows("yesterday");
        reads_well(client, "what changed", SHAPES[1]);
    });
    step(client, "a page marked, dark and narrow", |client| {
        shows_page(client, "Route planner", "It leaks by");
        shows_a_block(client, CHANGED);
        client.does(OPENS_WHAT_IT_SAID);
        reads_well(client, "a page marked", SHAPES[1]);
    });
}
