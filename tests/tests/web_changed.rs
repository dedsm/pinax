use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pinax_spec::changing::LISTS_WHAT_IS_ASKED;
use pinax_spec::reading::{blocks, in_order, shows_a_block};
use pinax_spec::workload::{page, project};
use pinax_spec::{
    Client, Heard, Sandbox, Serving, broken, evidence_page, fm, meeting_page, on_path, review_page,
    series_page, undecided,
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

const FIELDS: [(&str, &str); 3] = [("due", "2026-12-20"), ("next", "Call the bank"), ("tags", "[sea]")];

const BODY: &str = "
Opening words.

## Current state

Drawn by hand. It holds.

## Risks

Few of them.
";

fn route() -> String {
    project("Route planner", &FIELDS) + BODY
}

fn harbour() -> String {
    project("The harbour", &[]) + "\n## Depth\n\nNine metres.\n"
}

fn logged(lines: &[&str]) -> String {
    format!("{LOG_HEAD}{}\n", lines.join("\n"))
}

fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    committed(&s, "2026-10-01T12:00:00+00:00");
    s.write(LOG, &logged(&["- 2026-10-02 — [[route]]: begun"]));
    for (path, text) in pages {
        s.write(path, text);
    }
    s.pinax(&["reindex"]).ok();
    committed(&s, "2026-10-02T12:00:00+00:00");
    s.with_dstask()
}

fn store() -> Sandbox {
    store_of(&[(ROUTE, route()), (HARBOUR, harbour())])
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

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(TODAY);
    client
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

#[track_caller]
fn in_the_list(client: &mut Client, web: &Serving<'_>) {
    client.goto(&format!("{}/lists/changed", web.origin()));
    client.offers("heading", NEWS);
}

const ENTRY: &str = "(() => {
    const at = [...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed');
    return at ? at.innerText.split(/\\s+/).filter(Boolean).join(' ') : 'none';
})()";

const TO_THE_LIST: &str = "(() => {
    const at = [...document.querySelectorAll('[aria-label=\"Lists\"] a')].find((at) => at.pathname === '/lists/changed');
    at?.click();
    return !!at;
})()";

#[track_caller]
fn follow_the_list(client: &mut Client) {
    client.until(TO_THE_LIST);
    client.until("location.pathname === '/lists/changed'");
    client.offers("heading", NEWS);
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
        assert_eq!(client.items(UNSEEN), Vec::<Vec<String>>::new());
        return;
    }
    client.lists(UNSEEN, rows);
}

fn highlighted(client: &mut Client) -> Value {
    client.eval("[...document.querySelectorAll('mark')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())")
}

#[track_caller]
fn has_no_mark(client: &mut Client) {
    for says in [CHANGED, ADDED, REMOVED, "New"] {
        assert_eq!(blocks(client, says), Vec::<String>::new(), "{says}");
    }
    assert_eq!(highlighted(client), json!([]));
    assert!(!client.text().contains(SINCE), "{}", client.text());
}

const HOLD_THE_NEXT_POST: &str = "(() => {
    const real = globalThis.fetch;
    globalThis.asked = new Promise((asked) => {
        globalThis.fetch = (at, given) => {
            const answer = real(at, given);
            if (given?.method !== 'POST' || !at.startsWith('/api/page')) return answer;
            globalThis.fetch = real;
            return new Promise(() => asked(true));
        };
    });
})()";

#[test]
fn ac146a_a_page_is_seen_once_another_screen_is_opened_in_the_window_that_showed_it() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    counts(&mut client, 0);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("Fog.");
    client.follow("Today");
    client.shows(TODAY);
    counts(&mut client, 0);

    edit(&s, ROUTE, "Fog.", "Fog and ice.");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("Fog and ice.");
    client.back();
    client.shows(TODAY);
    counts(&mut client, 0);

    edit(&s, HARBOUR, "Nine metres.", "Nine metres, by [[route]].");
    edit(&s, ROUTE, "Fog and ice.", "Ice.");
    counts(&mut client, 2);
    at(&mut client, &web, HARBOUR, "Nine metres, by");
    client.follow("Route planner");
    client.shows("Ice.");
    counts(&mut client, 1);
    client.follow("Projects 2");
    client.shows("Active");
    counts(&mut client, 0);
    let mut other = opened(&s, &s.serve(&[]));
    counts(&mut other, 0);
}

#[test]
fn ac146a_a_reload_an_address_typed_a_window_closed_and_a_screen_no_longer_followed_leave_it_unseen() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    counts(&mut client, 1);
    at(&mut client, &web, ROUTE, "Fog.");
    client.reload();
    client.shows("Fog.");
    counts(&mut client, 1);
    at(&mut client, &web, "", TODAY);
    counts(&mut client, 1);
    let mut closed = s.client();
    closed.open_let_in_as(&mut client, &format!("{}/{ROUTE}", web.origin()));
    closed.shows("Fog.");
    drop(closed);
    at(&mut client, &web, ROUTE, "Fog.");
    client.eval(
        "(() => {
            const real = globalThis.fetch;
            globalThis.fetch = (at, given) =>
                at.startsWith('/api/changes') ? Promise.reject(new TypeError('cut')) : real(at, given);
        })()",
    );
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    client.shows("Pinax has stopped");
    client.follow("Today");
    client.shows(TODAY);
    let again = s.serve(&[]);
    let mut other = opened(&s, &again);
    in_the_list(&mut other, &again);
    unseen(
        &mut other,
        &[&["Route planner", "Risks changed", UNCOMMITTED], &["The harbour", "Depth changed", UNCOMMITTED]],
    );
}

#[test]
fn ac146a_the_version_last_shown_is_the_one_seen_not_one_whose_answer_was_on_its_way() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    at(&mut client, &web, ROUTE, "Fog.");
    client.eval(HOLD_THE_NEXT_POST);
    edit(&s, ROUTE, "Drawn by hand.", "Drawn by machine.");
    client.eval("asked");
    follow_the_list(&mut client);
    unseen(&mut client, &[&["Route planner", "Current state changed", "Risks changed", UNCOMMITTED]]);
}

#[test]
fn ac146a_a_version_shown_is_forgotten_when_the_store_is_locked_though_no_window_asks() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let key = s.clone_unlocked(&[(ROUTE, &route())]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    committed(&s, "2026-12-08T18:20:00+00:00");
    let version = app.page(ROUTE)["page"]["version"].clone();
    assert!(version.is_string(), "a version");
    s.pinax(&["encrypt", "--lock"]).ok();
    s.write("projects/last.md", "Written once it was locked.");
    app.is_told_of("projects/last.md");
    fs::remove_file(s.store().join("projects/last.md")).expect("removed");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    app.post("/api/seen", &json!({"pages": [{"path": ROUTE, "version": version}], "all": false}));
    assert_eq!(app.news(), [["Route planner", "Risks changed"]]);
}

#[test]
fn ac146a_a_store_locked_while_a_page_is_open_leaves_it_unseen() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let key = s.clone_unlocked(&[(ROUTE, &route())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    committed(&s, "2026-12-09T07:55:00+00:00");
    at(&mut client, &web, ROUTE, "Fog.");
    counts(&mut client, 1);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    client.follow("Today");
    client.shows("Your store is locked");
    client.until(&format!("{ENTRY} === {NEWS:?}"));
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows(TODAY);
    counts(&mut client, 1);
}

#[test]
fn ac146a_a_store_lost_while_a_page_is_open_leaves_it_unseen() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("Fog.");
    let aside = s.root().join("aside");
    fs::rename(s.store(), &aside).expect("the store set aside");
    client.eval("[...document.querySelectorAll('[aria-label=\"Lists\"] a')][0].click()");
    client.shows("There is no store here");
    fs::rename(&aside, s.store()).expect("the store put back");
    let again = s.serve(&[]);
    counts(&mut opened(&s, &again), 1);
}

#[test]
fn ac146a_on_the_first_run_every_page_counts_as_seen_as_it_is() {
    let s = store();
    edit(&s, ROUTE, "Few of them.", "Fog.");
    s.write("projects/new.md", &project("Never saved", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    unseen(&mut client, &[]);
    counts(&mut client, 0);
    edit(&s, "projects/new.md", "status: active", "status: blocked");
    unseen(&mut client, &[&["Never saved", "A new page", UNCOMMITTED]]);
}

#[test]
fn ac146b_what_is_news_and_its_words() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    unseen(&mut client, &[]);
    let log = s.read(LOG);
    for (from, to, says) in [
        ("status: active", "status: blocked", "Now blocked"),
        ("status: active", "status: planned", "Now not started"),
        ("status: active", "status: done", "Now done"),
        ("status: active", "status: archived", "Now set aside"),
        ("due: 2026-12-20", "due: 2026-12-29", "The date moved to 29 December"),
        ("due: 2026-12-20\n", "", "The date was taken away"),
        ("next: Call the bank", "next: Call the port", "The next step changed"),
        ("next: Call the bank\n", "", "The next step changed"),
        ("tags: [sea]", "tags: [sea]\nattention: focus", "Put in focus"),
        ("Opening words.", "Closing words.", "The introduction changed"),
        ("\n## Risks\n", "\n## Costs\n\nNone.\n\n## Risks\n", "Costs was added"),
        ("Few of them.", "Many of them.", "Risks changed"),
        ("\n## Risks\n\nFew of them.\n", "", "Risks was removed"),
        ("tags: [sea]", "tags: [sea, land]", "Tags changed"),
        ("tags: [sea]", "tags: [sea]\nquiet_days: 30", "Quiet days changed"),
        ("owner: me", "owner: you", "Owner changed"),
    ] {
        s.write(ROUTE, &route());
        edit(&s, ROUTE, from, to);
        unseen(&mut client, &[&["Route planner", says, UNCOMMITTED]]);
    }
    s.write(ROUTE, &route());
    let entry = "- 2026-12-09 — [[route]]: the permit is signed";
    s.write(LOG, &log.replace(LOG_HEAD, &format!("{LOG_HEAD}{entry}\n")));
    unseen(&mut client, &[&["Route planner", "History has a new line: the permit is signed", UNCOMMITTED]]);
    s.write(LOG, &log.replace(LOG_HEAD, &format!("{LOG_HEAD}{entry}\n- 2026-12-08 — asked at [[route]]\n")));
    unseen(&mut client, &[&["Route planner", "History has 2 new lines", UNCOMMITTED]]);
}

#[test]
fn ac146b_a_date_given_and_a_focus_taken_away_say_so_and_a_page_never_seen_says_that_alone() {
    let given = project("Route planner", &[("attention", "focus")]);
    let s = store_of(&[(ROUTE, given.clone())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    s.write(ROUTE, &given.replace("attention: focus", "attention: focus\ndue: 2027-01-29"));
    unseen(&mut client, &[&["Route planner", "Due 29 January 2027", UNCOMMITTED]]);
    s.write(ROUTE, &given.replace("attention: focus\n", ""));
    unseen(&mut client, &[&["Route planner", "Taken out of focus", UNCOMMITTED]]);
    s.write(ROUTE, &given);
    s.write(HARBOUR, &harbour());
    s.write(LOG, &logged(&["- 2026-12-09 — [[harbour]]: dug", "- 2026-10-02 — [[route]]: begun"]));
    unseen(&mut client, &[&["The harbour", "A new page", UNCOMMITTED]]);
}

#[test]
fn ac146b_work_taken_up_again_and_a_first_next_step_say_so() {
    let waiting = page("Route planner", "project", "planned", "2026-12-01", &[]);
    let s = store_of(&[(ROUTE, waiting.clone())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    s.write(ROUTE, &waiting.replace("status: planned", "status: active"));
    unseen(&mut client, &[&["Route planner", "Now active", UNCOMMITTED]]);
    s.write(ROUTE, &waiting.replace("status: planned", "status: planned\nnext: Call the bank"));
    unseen(&mut client, &[&["Route planner", "The next step changed", UNCOMMITTED]]);
}

#[test]
fn ac146b_they_come_in_order_and_past_three_say_how_many_more() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    edit(&s, ROUTE, "tags: [sea]", "tags: [land]");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", "- 2026-10-02 — [[route]]: begun"]));
    let sailed = "History has a new line: sailed";
    unseen(&mut client, &[&["Route planner", sailed, "Tags changed", UNCOMMITTED]]);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    unseen(&mut client, &[&["Route planner", "Risks changed", sailed, "Tags changed", UNCOMMITTED]]);
    edit(&s, ROUTE, "Drawn by hand. It holds.\n", "Drawn by hand.\n\n## Costs\n\nNone.\n");
    let sections = ["Current state changed", "Costs was added", "Risks changed"];
    unseen(&mut client, &[&["Route planner", sections[0], sections[1], sections[2], "and 2 more", UNCOMMITTED]]);
    edit(&s, ROUTE, "Opening words.", "Closing words.");
    edit(&s, ROUTE, "next: Call the bank", "next: Call the port\nattention: focus");
    let first = ["The next step changed", "Put in focus", "The introduction changed"];
    unseen(&mut client, &[&["Route planner", first[0], first[1], first[2], "and 5 more", UNCOMMITTED]]);
    edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-21");
    edit(&s, ROUTE, "status: active", "status: blocked");
    let first = ["Now blocked", "The date moved to 21 December", "The next step changed"];
    unseen(&mut client, &[&["Route planner", first[0], first[1], first[2], "and 7 more", UNCOMMITTED]]);
}

#[track_caller]
fn nothing_but_the_harbour(client: &mut Client, s: &Sandbox, nth: usize, case: &str) {
    s.write(HARBOUR, &(harbour() + &format!("\n## Case {nth}\n\n{case}.\n")));
    unseen(client, &[&["The harbour", &format!("Case {nth} was added"), UNCOMMITTED]]);
}

#[test]
fn ac146c_dates_kept_by_pinax_whitespace_a_generated_region_and_a_line_put_in_the_archive_are_no_news() {
    let region = |text: &str| format!("<!-- BEGIN generated: pinax meet -->\n{text}\n<!-- END generated -->\n");
    let route = route() + "\n## Pages\n\n" + &region("- one");
    let s = store_of(&[(ROUTE, route.clone()), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    let cases = [
        ("updated: 2026-12-01", "updated: 2026-12-09"),
        ("created: 2026-12-01", "created: 2026-11-01"),
        ("started: 2026-12-01", "started: 2026-11-01"),
        ("verified: 2026-12-01", "verified: 2026-12-09"),
        ("started: 2026-12-01", "started: 2026-12-01\nfinished: 2026-12-09"),
        ("Drawn by hand. It holds.\n", "Drawn by hand.  \nIt holds.\n\n\n"),
        ("tags: [sea]", "tags:  [ sea ]"),
        ("- one", "- one\n- two"),
    ];
    for (nth, (from, to)) in cases.iter().enumerate() {
        s.write(ROUTE, &route.replacen(from, to, 1));
        nothing_but_the_harbour(&mut client, &s, nth, from);
    }
    s.write(ROUTE, &route);
    s.write(LOG, LOG_HEAD);
    s.write("log-archive/2026.md", "# Log, 2026\n\n- 2026-10-02 — [[route]]: begun\n");
    nothing_but_the_harbour(&mut client, &s, cases.len(), "a line archived");
}

#[test]
fn ac146c_a_page_moved_keeps_what_was_seen_of_it_and_a_link_that_followed_it_is_no_news() {
    let links = route().replace("Few of them.", "See [[harbour]].");
    let s = store_of(&[(ROUTE, links), (HARBOUR, harbour()), ("projects/yard.md", project("The yard", &[]))]);
    s.write(LOG, &logged(&["- 2026-12-01 — [[harbour]]: dug, for [[route]]"]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    edit(&s, ROUTE, "[[harbour]]", "[[yard]]");
    unseen(&mut client, &[&["Route planner", "Risks changed", UNCOMMITTED]]);
    edit(&s, ROUTE, "[[yard]]", "[[harbour]]");
    unseen(&mut client, &[]);
    s.pinax(&["mv", "harbour", "projects/port"]).ok();
    assert!(s.read(ROUTE).contains("[[port]]"), "{}", s.read(ROUTE));
    edit(&s, "projects/yard.md", "status: active", "status: blocked");
    unseen(&mut client, &[&["The yard", "Now blocked", UNCOMMITTED]]);
    edit(&s, "projects/port.md", "Nine metres.", "Ten metres.");
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED], &["The yard", "Now blocked", UNCOMMITTED]]);
    fs::remove_file(s.store().join("projects/yard.md")).expect("a page removed");
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
}

#[test]
fn ac146c_a_page_made_after_one_like_it_was_removed_is_a_new_page_and_not_that_one_moved() {
    let like = |title: &str| project(title, &FIELDS) + BODY;
    let s = store_of(&[("projects/ferry.md", like("The ferry")), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    fs::remove_file(s.store().join("projects/ferry.md")).expect("removed");
    committed(&s, "2026-12-07T10:00:00+00:00");
    in_the_list(&mut client, &web);
    unseen(&mut client, &[]);
    s.write("projects/barge.md", &like("The barge"));
    unseen(&mut client, &[&["The barge", "A new page", UNCOMMITTED]]);
    committed(&s, "2026-12-08T18:20:00+00:00");
    unseen(&mut client, &[&["The barge", "A new page", "yesterday, 18:20"]]);
}

#[test]
fn ac162d_a_page_moved_and_rewritten_in_one_commit_reads_as_a_new_page() {
    let s = store();
    drop(s.serve(&[]));
    s.pinax(&["mv", "harbour", "projects/port"]).ok();
    edit(&s, "projects/port.md", "Nine metres.", "Ten metres.");
    committed(&s, "2026-12-08T18:20:00+00:00");
    let web = s.serve(&[]);
    assert_eq!(web.asked_by(&s).news(), [["The harbour", "A new page"]]);
}

#[test]
fn ac146c_a_page_made_after_a_draft_like_it_was_thrown_away_is_a_new_page() {
    let like = |title: &str| project(title, &FIELDS) + BODY;
    let s = store_of(&[(HARBOUR, harbour())]);
    s.write("projects/draft.md", &like("A draft"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    fs::remove_file(s.store().join("projects/draft.md")).expect("removed");
    in_the_list(&mut client, &web);
    unseen(&mut client, &[]);
    s.write("projects/barge.md", &like("The barge"));
    committed(&s, "2026-12-08T18:20:00+00:00");
    unseen(&mut client, &[&["The barge", "A new page", "yesterday, 18:20"]]);
}

#[test]
fn ac146c_a_page_moved_and_then_rewritten_keeps_what_was_seen_of_it() {
    let s = store();
    drop(s.serve(&[]));
    s.pinax(&["mv", "harbour", "projects/port"]).ok();
    committed(&s, "2026-12-07T10:00:00+00:00");
    s.write(
        "projects/port.md",
        &(project("The harbour", &[])
            + "\n## Tides\n\nTwice a day.\n"
            + &(1..=30).map(|n| format!("\nTide {n}.\n")).collect::<String>()),
    );
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    let rows = client.items(UNSEEN);
    assert!(rows.len() == 1 && !rows[0].contains(&"A new page".to_owned()), "{rows:?}");
}

#[test]
fn ac146c_a_page_moved_more_than_once_or_first_committed_where_it_was_moved_to_keeps_what_was_seen_of_it() {
    let s = store();
    s.write("projects/quay.md", &(project("The quay", &FIELDS) + BODY));
    drop(s.serve(&[]));
    s.pinax(&["mv", "harbour", "projects/port"]).ok();
    s.pinax(&["mv", "quay", "projects/pier"]).ok();
    committed(&s, "2026-12-07T10:00:00+00:00");
    s.pinax(&["mv", "port", "projects/haven"]).ok();
    committed(&s, "2026-12-08T10:00:00+00:00");
    edit(&s, "projects/haven.md", "Nine metres.", "Ten metres.");
    let noted = fs::read(note_file(&s)).expect("what was noted");
    let listed = |when: &str| {
        let web = s.serve(&[]);
        let mut client = opened(&s, &web);
        in_the_list(&mut client, &web);
        unseen(&mut client, &[&["The harbour", "Depth changed", when]]);
    };
    listed(UNCOMMITTED);
    fs::write(s.store().join(NOTED), noted).expect("what was noted, before the move was followed");
    committed(&s, "2026-12-08T18:20:00+00:00");
    listed("yesterday, 18:20");
}

#[test]
fn ac162d_what_was_read_before_it_was_committed_is_news_again_once_the_page_is_rewritten() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Drawn by hand. It holds.", "Drawn by an agent.");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("Drawn by an agent.");
    follow_the_list(&mut client);
    unseen(&mut client, &[]);
    committed(&s, "2026-12-09T07:55:00+00:00");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
    edit(&s, ROUTE, "Drawn by an agent.", "Drawn again.");
    unseen(
        &mut client,
        &[&["Route planner", "Current state changed", UNCOMMITTED], &["The harbour", "Depth changed", UNCOMMITTED]],
    );
    client.follow("Route planner");
    client.shows("Drawn again.");
    client.click(BEFORE);
    client.shows("Drawn by hand.");
    assert!(!client.text().contains("Drawn by an agent."), "{}", client.text());
}

#[test]
fn ac146d_a_commit_alone_changes_when_on_a_list_that_is_open() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
    committed(&s, "2026-12-08T18:20:00+00:00");
    unseen(&mut client, &[&["The harbour", "Depth changed", "yesterday, 18:20"]]);
}

#[test]
fn ac146d_the_list_says_when_the_latest_first_and_what_is_not_committed_before_all() {
    let text = |name: &str| project(&format!("Page {name}"), &[]) + "\n## One\n\nFirst.\n\n## Two\n\nSecond.\n";
    let pages = [
        ("projects/a.md", "a"),
        ("projects/b.md", "b"),
        ("projects/c.md", "c"),
        ("projects/d.md", "d"),
        ("projects/e.md", "e"),
        ("projects/f.md", "f"),
    ];
    let s = store_of(&pages.map(|(path, name)| (path, text(name))));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let entries =
        "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].slice(0, 4).map((at) => at.pathname).join(' ')";
    assert_eq!(client.eval(entries), "/ /lists/changed /lists/inbox /lists/goals");
    counts(&mut client, 0);
    edit(&s, "projects/c.md", "First.", "Third.");
    committed_as(&s, "store: rebased", "2026-11-30T10:00:00+00:00", "2026-12-09T08:30:00+00:00");
    edit(&s, "projects/a.md", "First.", "Third.");
    committed(&s, "2026-12-07T10:00:00+00:00");
    s.write(LOG, &logged(&["- 2026-12-08 — [[b]]: said", "- 2026-10-02 — [[route]]: begun"]));
    committed(&s, "2026-12-08T20:20:00+02:00");
    edit(&s, "projects/a.md", "Second.", "Fourth.");
    edit(&s, "projects/d.md", "First.", "Third.");
    committed(&s, "2026-12-09T07:55:00+00:00");
    edit(&s, "projects/d.md", "Second.", "Fourth.");
    s.write(
        LOG,
        &logged(&["- 2026-12-09 — [[e]]: more", "- 2026-12-08 — [[b]]: said", "- 2026-10-02 — [[route]]: begun"]),
    );
    counts(&mut client, 5);
    client.follow(&format!("{NEWS} 5"));
    unseen(
        &mut client,
        &[
            &["Page d", "One changed", "Two changed", UNCOMMITTED],
            &["Page e", "History has a new line: more", UNCOMMITTED],
            &["Page a", "One changed", "Two changed", "today, 07:55"],
            &["Page b", "History has a new line: said", "yesterday, 18:20"],
            &["Page c", "One changed", "30 November"],
        ],
    );
    let icons = "[...document.querySelectorAll('main li')].filter((at) => at.checkVisibility()).every((at) => at.querySelector('svg'))";
    assert_eq!(client.eval(icons), true, "each has its icon");
    client.follow("Page a");
    client.shows("Fourth.");
    client.back();
    counts(&mut client, 4);
    in_order(&mut client, &["Page e", "Page b", "Page c"]);
    assert_eq!(client.items(UNSEEN).len(), 4);
}

fn person(extra: &str) -> String {
    fm("Pat Doe", "resource", "active", &["person"], extra) + "\n## Context\n\nLikes tea.\n"
}

fn review(subject: Option<&str>, body: &str) -> String {
    review_page("2026-12-22", "planned", subject, "2026-06-01", body).replace("Review", "Pat in private")
}

fn sent(client: &mut Client) -> String {
    let heard: Vec<Heard> = client.traffic().into_iter().filter(|heard| heard.url.contains("/api/")).collect();
    assert!(!heard.is_empty(), "the store was asked for");
    heard.into_iter().map(|heard| heard.body).collect()
}

#[test]
fn ac146e_a_review_and_an_evidence_page_say_no_more_than_that_they_changed() {
    let (pat, own, saved) = ("resources/n-abc201.md", "resources/n-abc202.md", "resources/n-abc203.md");
    let s = store_of(&[
        (PAT, person("")),
        (pat, review(Some("pat-doe"), "\n## Assessment\n\nSecret words.\n")),
        (own, review(None, "\n## Assessment\n\nSecret words.\n")),
        (saved, evidence_page(Some("pat-doe"), &["- 2026-12-02 — secret words"])),
        ("resources/n-abc204.md", review(Some("pat-doe"), "\n")),
        ("resources/n-abc205.md", fm("Pat at sea", "resource", "active", &[], "")),
        ("projects/torn.md", project("Torn apart", &[])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    edit(&s, pat, "Secret words.", "More secret words.");
    unseen(&mut client, &[&["A review", "It changed", UNCOMMITTED]]);
    edit(&s, own, "Secret words.", "More secret words.");
    edit(&s, saved, "secret words", "more secret words");
    let evidence = s.read("resources/n-abc204.md").replace("tags: [perf-review]", "tags: [sea]");
    assert_ne!(evidence, s.read("resources/n-abc204.md"), "it was a review");
    s.write("resources/n-abc204.md", &evidence.replace("subject:", "about:"));
    s.write("resources/n-abc205.md", &review(Some("pat-doe"), "\n"));
    s.write("resources/n-abc206.md", &review(Some("pat-doe"), "\nSecret words.\n"));
    s.write_bytes("projects/torn.md", b"---\ntitle: Pat in private\nkind: project\n---\n\xff\xfe secret words\n");
    let changed = ["It changed", UNCOMMITTED];
    client.until("document.body.innerText.includes('Your review') && document.body.innerText.includes('A new page')");
    client.shows("A page that cannot be read");
    let mut rows = client.items(UNSEEN);
    rows.sort();
    let row = |name: &str, [says, when]: [&str; 2]| vec![name.to_owned(), says.to_owned(), when.to_owned()];
    assert_eq!(
        rows,
        [
            row("A page that cannot be read", changed),
            row("A review", ["A new page", UNCOMMITTED]),
            row("A review", changed),
            row("A review", changed),
            row("A review", changed),
            row("Evidence", changed),
            row("Your review", changed),
        ]
    );
    let sent = sent(&mut client);
    assert!(!sent.contains("in private") && !sent.to_lowercase().contains("secret"), "{sent}");
}

#[test]
fn ac146e_a_person_s_row_says_nothing_of_a_review_and_no_words_of_a_line_of_the_history() {
    let judged = "resources/n-abc201.md";
    let saved = ("resources/n-abc203.md", evidence_page(Some("pat-doe"), &["- 2026-12-02 — kept"]));
    let s = store_of(&[
        (PAT, person("")),
        (judged, review(Some("pat-doe"), "\n")),
        saved,
        (ROUTE, route()),
        (HARBOUR, harbour()),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    s.write(PAT, &person("review_cycle: 6m\nreview_anchor: 2026-12-20\nowed_alert_days: 3\n"));
    let begun = "- 2026-10-02 — [[route]]: begun";
    let judging = "- 2026-12-09 — [[n-abc201]] of [[pat-doe]] begun, for [[route]]";
    s.write(LOG, &logged(&[judging, "- 2026-12-09 — [[route]]: kept in [[n-abc203]] of [[pat-doe]]", begun]));
    nothing_but_the_harbour(&mut client, &s, 1, "a review planned");
    client.follow("Today");
    client.shows(TODAY);
    counts(&mut client, 1);
    for (path, shows) in [(PAT, "Likes tea."), (ROUTE, "Few of them.")] {
        at(&mut client, &web, path, shows);
        has_no_mark(&mut client);
    }
    in_the_list(&mut client, &web);
    let line = "- 2026-12-09 — wrote the review of [[pat-doe]] beside [[route]]";
    s.write(HARBOUR, &harbour());
    s.write(LOG, &logged(&[line, begun]));
    let told = "History has a new line: wrote the review of Pat Doe beside Route planner";
    unseen(&mut client, &[&["Pat Doe", "History has a new line", UNCOMMITTED], &["Route planner", told, UNCOMMITTED]]);
    let web_says = sent(&mut client);
    assert!(!web_says.contains("n-abc201") && !web_says.contains("n-abc203"), "{web_says}");
}

#[test]
fn ac146e_a_line_that_links_to_a_review_torn_or_no_longer_tagged_is_told_nowhere() {
    let (torn, bare) = ("resources/n-abc201.md", "resources/n-abc203.md");
    let s = store_of(&[
        (PAT, person("")),
        (torn, review(Some("pat-doe"), "\n")),
        (bare, review(Some("pat-doe"), "\n")),
        (ROUTE, route()),
        (HARBOUR, harbour()),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    s.write(torn, &s.read(torn).replacen("---\n", "<<<\n", 1));
    edit(&s, bare, "tags: [perf-review]", "tags: [sea]");
    let judging = "- 2026-12-09 — [[n-abc201]] of [[pat-doe]] begun, for [[route]]";
    let judged = "- 2026-12-09 — [[route]]: kept in [[n-abc203]] of [[pat-doe]]";
    s.write(LOG, &logged(&[judging, judged, "- 2026-10-02 — [[route]]: begun"]));
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    client.shows("The harbour");
    let mut rows = client.items(UNSEEN);
    rows.sort();
    let row = |name: &str, says: &str| vec![name.to_owned(), says.to_owned(), UNCOMMITTED.to_owned()];
    let changed = |name| row(name, "It changed");
    let harbour = row("The harbour", "Depth changed");
    assert_eq!(rows, [changed("A page that cannot be read"), changed("A review"), harbour]);
    for (path, shows) in [(PAT, "Likes tea."), (ROUTE, "Few of them.")] {
        at(&mut client, &web, path, shows);
        has_no_mark(&mut client);
    }
}

fn dated(client: &mut Client) -> Vec<Vec<String>> {
    client.click(SEEN);
    client.items(SEEN)
}

#[test]
fn ac146f_what_was_worked_on_in_two_weeks_and_has_no_news_is_folded_away_with_its_date() {
    let old = |text: String| text.replace("2026-12-01", "2026-10-01");
    let s = store_of(&[(PAT, old(person(""))), (ROUTE, old(route())), (HARBOUR, old(harbour()))]);
    for (path, text, at) in [
        ("projects/old.md", project("Long ago", &[]) + "\nIt was.\n", "2026-11-24T10:00:00+00:00"),
        ("projects/edge.md", project("Two weeks ago", &[]) + "\nIt is.\n", "2026-11-25T10:00:00+00:00"),
        ("resources/n-abc201.md", review(Some("pat-doe"), "\nSecret words.\n"), "2026-12-01T10:00:00+00:00"),
        (
            "resources/n-abc202.md",
            evidence_page(Some("pat-doe"), &["- 2026-12-02 — secret words"]),
            "2026-12-01T10:00:00+00:00",
        ),
        ("projects/fresh.md", project("Yesterday's", &[]) + "\nIt is.\n", "2026-12-08T10:00:00+00:00"),
        ("projects/told.md", project("Told of", &[]) + "\nIt was.\n", "2026-11-23T10:00:00+00:00"),
        ("projects/kept.md", project("Kept by Pinax", &[]) + "\nIt was.\n", "2026-11-23T10:00:00+00:00"),
        (HARBOUR, harbour() + "\nDug.\n", "2026-12-08T11:00:00+00:00"),
    ] {
        s.write(path, &old(text));
        committed(&s, at);
    }
    s.write(LOG, &logged(&["- 2026-12-03 — [[told]]: said", "- 2026-10-02 — [[route]]: begun"]));
    committed(&s, "2026-12-03T10:00:00+00:00");
    edit(&s, "projects/kept.md", "It was.", "It is.");
    committed_as(&s, "pinax sync: 1 file", "2026-12-07T10:00:00+00:00", "2026-12-07T10:00:00+00:00");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, HARBOUR, "Dug.", "Dug deep.");
    counts(&mut client, 1);
    in_the_list(&mut client, &web);
    client.shows("The last two weeks, your own changes too");
    assert!(!client.leaves().contains(&"Two weeks ago".to_owned()), "it is folded: {:?}", client.leaves());
    let worked_on = [["Yesterday's", "yesterday"], ["Told of", "3 December"], ["Two weeks ago", "25 November"]];
    assert_eq!(dated(&mut client), worked_on);
}

#[test]
fn ac146f_marked_all_as_seen_what_landed_since_the_list_was_drawn_stays_new() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    counts(&mut client, 2);
    client.hold_answers("/api/changes?since=*");
    in_the_list(&mut client, &web);
    unseen(
        &mut client,
        &[&["Route planner", "Risks changed", UNCOMMITTED], &["The harbour", "Depth changed", UNCOMMITTED]],
    );
    edit(&s, ROUTE, "Opening words.", "Closing words.");
    client.choose("button", ALL_SEEN);
    unseen(&mut client, &[&["Route planner", "The introduction changed", "Risks changed", UNCOMMITTED]]);
    counts(&mut client, 1);
    client.let_answers_come();
    client.choose("button", ALL_SEEN);
    unseen(&mut client, &[]);
    counts(&mut client, 0);
    assert!(!client.text().contains(ALL_SEEN), "nothing is left to mark: {}", client.text());
}

fn foot(client: &mut Client) -> String {
    let said = "[...document.querySelectorAll('[aria-live] *')].map((at) => at.textContent).find((says) => says.startsWith('Changed since')) ?? ''";
    client.eval(said).as_str().expect("a text").to_owned()
}

const IN_VIEW: &str = "(says) => {
    const at = [...document.querySelectorAll('main *')].findLast((at) => at.textContent.includes(says));
    const { top, bottom } = at.getBoundingClientRect();
    return top < innerHeight && bottom > 0;
}";

#[test]
fn ac146g_an_open_page_marks_what_is_new_against_the_version_seen_until_it_is_left() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let far = (1..=60).map(|n| format!("Paragraph {n}.\n\n")).collect::<String>();
    edit(&s, ROUTE, "Opening words.\n", &format!("Opening words.\n\n{far}"));
    committed(&s, "2026-12-09T07:55:00+00:00");
    client.follow("Route planner");
    client.shows("Paragraph 60.");
    client.follow("Today");
    counts(&mut client, 0);

    edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-29");
    edit(&s, ROUTE, "It holds.", "It leaks.");
    edit(&s, ROUTE, "Few of them.", "Few of them.\n\nAnd the ice.");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", "- 2026-10-02 — [[route]]: begun"]));
    s.write("projects/child.md", &project("Child", &[("parent", "[[route]]")]));
    counts(&mut client, 2);
    client.follow("Route planner");
    client.shows("It leaks.");
    assert_eq!(blocks(&mut client, CHANGED), ["Due 29 December", "Drawn by hand. It leaks."]);
    assert_eq!(blocks(&mut client, ADDED), ["And the ice."], "what other pages give is not news of this one");
    assert_eq!(blocks(&mut client, "New"), ["9 December sailed"]);
    assert_eq!(highlighted(&mut client), json!(["Due 29 December", "It leaks."]));
    assert_eq!(foot(&mut client), format!("{SINCE} its details, Current state, Risks and History"));
    let text = client.text();
    assert!(!text.contains("Mark as read") && !text.contains("just now"), "a page has its own words: {text}");

    assert!(!client.text().contains("Drawn by hand. It holds."), "{}", client.text());
    client.eval("[...document.querySelectorAll('details:not([open]) > summary')].forEach((at) => at.click())");
    client.shows("Drawn by hand. It holds.");

    client.eval("scrollTo(0, document.documentElement.scrollHeight)");
    client.choose("button", SHOW_ME);
    client.until(&format!("({IN_VIEW})('Due 29 December')"));

    s.write("projects/child.md", &project("Child", &[("parent", "[[route]]"), ("next", "Walk")]));
    s.write("projects/other.md", &(project("Another", &[]) + "\nBy way of [[route]].\n"));
    client.shows("By way of Route planner.");
    assert!(blocks(&mut client, ADDED).iter().any(|block| block.contains("Another")), "{}", client.text());
    edit(&s, ROUTE, "\n## Current state\n\nDrawn by hand. It leaks.\n", "\n## Current state\n\n");
    shows_a_block(&mut client, REMOVED);
    edit(&s, ROUTE, "And the ice.", "And the ice. And fog.");
    client.shows("And fog.");
    assert_eq!(blocks(&mut client, ADDED).iter().filter(|block| block.contains("And the ice. And fog.")).count(), 1);

    client.choose("button", CROSS);
    client.gone(SINCE);
    assert!(!blocks(&mut client, REMOVED).is_empty(), "the cross hides the line alone");
    client.follow("Today");
    client.shows(TODAY);
    client.back();
    client.shows("And fog.");
    has_no_mark(&mut client);
}

#[test]
fn ac146g_what_was_taken_away_since_it_was_seen_is_said_and_opens_in_its_place() {
    let body = BODY.replace("It holds.\n", "It holds.\n\nBy a hand long gone.\n");
    let s = store_of(&[(ROUTE, project("Route planner", &FIELDS) + &body)]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "\nBy a hand long gone.\n", "");
    edit(&s, ROUTE, "due: 2026-12-20\n", "");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("Few of them.");
    assert_eq!(blocks(&mut client, REMOVED).len(), 2, "{}", client.text());
    assert_eq!(blocks(&mut client, CHANGED), Vec::<String>::new());
    assert_eq!(foot(&mut client), format!("{SINCE} its details and Current state"));
    assert!(!client.text().contains("long gone") && !client.text().contains("Due 20 December"), "{}", client.text());
    client.eval("[...document.querySelectorAll('details:not([open]) > summary')].forEach((at) => at.click())");
    client.shows("By a hand long gone.");
    client.shows("Due 20 December");
}

#[test]
fn ac146g_a_fact_that_is_never_news_is_not_marked_on_an_open_page_and_what_an_agent_changed_stays_marked() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.follow("Route planner");
    client.shows("Started");
    edit(&s, ROUTE, "started: 2026-12-01\n", "");
    edit(&s, ROUTE, "tags: [sea]", "tags: [ice]");
    client.until("!document.body.innerText.includes('Started')");
    client.shows("ice");
    let marked = |client: &mut Client, changed: &[&str], places: &str| {
        assert_eq!(blocks(client, CHANGED), changed);
        assert_eq!(blocks(client, REMOVED), Vec::<String>::new());
        assert_eq!(foot(client), format!("{SINCE} {places}"));
    };
    marked(&mut client, &["ice"], "its details");
    client.choose("button", "Step done");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.shows("Step done, the next one is set");
    client.shows("Rest");
    marked(&mut client, &["Rest", "ice"], "its details and History");
    assert_eq!(blocks(&mut client, "New"), ["9 December done: Call the bank"]);
}

#[test]
fn ac146h_a_step_done_and_a_status_chosen_after_an_agent_s_leave_every_other_mark_on_the_page() {
    let s = store_of(&[(ROUTE, route().replace("Opening words.", "Opening words.\n\n**Next:** Call the bank"))]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "It holds.", "It leaks.");
    edit(&s, ROUTE, "Few of them.", "Few of them.\n\nAnd the ice.");
    edit(&s, ROUTE, "status: active", "status: blocked");
    counts(&mut client, 1);
    client.follow("Route planner");
    client.shows("It leaks.");
    let marked = |client: &mut Client, changed: &[&str], places: &str| {
        assert_eq!(blocks(client, CHANGED), changed);
        assert_eq!(blocks(client, ADDED), ["And the ice."]);
        assert_eq!(blocks(client, REMOVED), Vec::<String>::new());
        assert_eq!(foot(client), format!("{SINCE} {places}"));
    };
    client.choose("button", "Blocked");
    client.choose("menuitemradio", "Active");
    client.gone("Blocked");
    marked(&mut client, &["Drawn by hand. It leaks."], "Current state and Risks");
    client.choose("button", "Step done");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.shows("Step done, the next one is set");
    client.shows("Next: Rest");
    let changed = ["Rest", "Next: Rest", "Drawn by hand. It leaks."];
    marked(&mut client, &changed, "its details, its introduction, Current state, Risks and History");
}

#[test]
fn ac146g_a_person_a_review_and_a_meeting_open_with_what_is_new_marked_too() {
    let judged = review(Some("pat-doe"), "\n## Assessment\n\nDoes it well.\n");
    let met = meeting_page("weekly", "2026-12-08") + "\n## Notes\n\nWe sat down.\n";
    let s = store_of(&[
        (PAT, person("")),
        (JUDGED, judged),
        ("resources/weekly.md", series_page("Weekly", &["pat-doe"], "")),
        (MET, met),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, from, to) in [
        (PAT, "Likes tea.", "Likes coffee."),
        (JUDGED, "Does it well.", "Does it very well."),
        (MET, "We sat down.", "We stood up."),
    ] {
        edit(&s, path, from, to);
        at(&mut client, &web, path, to);
        assert_eq!(blocks(&mut client, CHANGED), [to], "{path}");
        assert_eq!(highlighted(&mut client), json!([to]), "{path}");
        client.click(BEFORE);
        client.shows(from);
        assert!(foot(&mut client).starts_with(SINCE), "{path}");
    }
}

#[test]
fn ac146g_a_section_has_one_name_in_the_list_and_on_the_page_however_its_heading_is_written() {
    let s = store_of(&[(ROUTE, route().replace("## Risks", "Risks\n-----")), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    in_the_list(&mut client, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    unseen(&mut client, &[&["Route planner", "Risks changed", UNCOMMITTED]]);
    client.follow("Route planner");
    client.shows("Fog.");
    assert_eq!(foot(&mut client), format!("{SINCE} Risks"));
}

#[test]
fn ac146g_a_page_never_seen_and_one_with_nothing_new_have_no_mark() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    s.write("projects/new.md", &(project("Just made", &[]) + "\n## Plan\n\nTo go.\n"));
    counts(&mut client, 1);
    client.follow("Just made");
    client.shows("To go.");
    has_no_mark(&mut client);
    edit(&s, "projects/new.md", "To go.", "To stay.");
    client.shows("To stay.");
    assert_eq!(blocks(&mut client, CHANGED), ["To stay."]);
    client.follow("Today");
    counts(&mut client, 0);
    edit(&s, ROUTE, "verified: 2026-12-01", "verified: 2026-12-08");
    edit(&s, ROUTE, "Opening words.\n", "Opening\nwords.\n");
    client.follow("Route planner");
    client.shows("Few of them.");
    has_no_mark(&mut client);
}

#[test]
fn ac146h_a_change_made_in_the_app_its_entry_and_its_undo_are_no_news() {
    let dated = route().replace("due: 2026-12-20", "due: 2026-12-08").replace("Call the bank", "Call [[harbour]]");
    let s = store_of(&[(ROUTE, dated), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.open_menu_of("Route planner");
    client.choose("menuitem", "Move the date…");
    client.click("In a week");
    client.shows("Moved to 16 December");
    counts(&mut client, 0);
    client.follow("Route planner");
    client.shows("Few of them.");
    client.choose("button", "Step done");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.shows("Step done, the next one is set");
    has_no_mark(&mut client);
    follow_the_list(&mut client);
    unseen(&mut client, &[]);
    client.choose("button", "Undo");
    client.shows("Undone");
    counts(&mut client, 0);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
    edit(&s, ROUTE, "due: 2026-12-16", "due: 2026-12-17");
    unseen(
        &mut client,
        &[
            &["Route planner", "The date moved to 17 December", UNCOMMITTED],
            &["The harbour", "Depth changed", UNCOMMITTED],
        ],
    );
}

#[test]
fn ac162d_a_change_made_in_the_app_to_a_page_with_news_shows_beside_the_rest_until_the_page_is_left() {
    let step = route().replace("Call the bank", "Call [[harbour]]").replace("due: 2026-12-20", "due: 2026-12-08");
    let s = store_of(&[(ROUTE, step), (HARBOUR, harbour())]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    let agents = ["Route planner", "Risks changed", UNCOMMITTED];
    counts(&mut client, 1);
    client.open_menu_of("Route planner");
    client.choose("menuitem", "Step done, what next…");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.shows("Step done, the next one is set");
    follow_the_list(&mut client);
    let entry = "History has a new line: done: Call The harbour";
    unseen(&mut client, &[&["Route planner", "The next step changed", "Risks changed", entry, UNCOMMITTED]]);
    client.choose("button", "Undo");
    client.shows("Undone");
    assert!(s.read(ROUTE).contains("[[harbour]]") && !s.read(LOG).contains("harbour"), "{}", s.read(LOG));
    unseen(&mut client, &[&agents]);

    client.follow("Route planner");
    client.shows("Fog.");
    client.choose("button", "Step done");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.shows("Step done, the next one is set");
    assert_eq!(blocks(&mut client, CHANGED), ["Rest", "Fog."]);
    assert_eq!(blocks(&mut client, "New"), ["9 December done: Call The harbour"]);
    assert_eq!(foot(&mut client), format!("{SINCE} its details, Risks and History"));
    follow_the_list(&mut client);
    unseen(&mut client, &[]);
}

const HOLD_THE_CHANGE_S_ANSWER: &str = "(() => {
    const real = globalThis.fetch;
    const held = new Promise((come) => { globalThis.letItCome = come; });
    globalThis.fetch = async (at, given) => {
        const answer = await real(at, given);
        if (at.startsWith('/api/change') && given?.method === 'POST') {
            globalThis.isAnswered = true;
            await held;
        }
        return answer;
    };
})()";

#[test]
fn ac146h_a_page_left_before_its_own_change_was_shown_has_no_news_of_it() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let mut beside = s.client();
    let page = format!("{}/{ROUTE}", web.origin());
    beside.open_let_in_as(&mut client, &page);
    beside.resize(1440, 900);
    client.goto(&page);
    for client in [&mut client, &mut beside] {
        client.hold_answers("/api/changes?since=*");
        client.reload();
        client.shows("Few of them.");
    }
    client.eval(HOLD_THE_CHANGE_S_ANSWER);
    client.choose("button", "Step done");
    client.fill("What comes next?", "Rest");
    client.press("Enter");
    client.until("globalThis.isAnswered === true");
    for client in [&mut client, &mut beside] {
        client.eval("[...document.querySelectorAll('[aria-label=\"Lists\"] a')][0].click()");
        client.shows(TODAY);
        client.let_answers_come();
    }
    client.eval("letItCome()");
    client.shows("Step done, the next one is set");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    follow_the_list(&mut client);
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
}

#[test]
fn ac146h_what_an_agent_writes_in_a_session_beside_the_page_is_news() {
    let s = store().with_hc();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.follow("Route planner");
    client.choose("button", "Start a session");
    client.shows("ready");
    let both = format!("sed -i 's/Few of them/Fog/' {ROUTE}; sed -i 's/Nine metres/Ten metres/' {HARBOUR}");
    s.has_agent_write(&both);
    client.keys("write");
    client.press("Enter");
    client.shows("did write");
    client.shows("Fog.");
    assert_eq!(blocks(&mut client, CHANGED), ["Fog."]);
    client.choose("button", "Side bar");
    counts(&mut client, 2);
    follow_the_list(&mut client);
    unseen(&mut client, &[&["The harbour", "Depth changed", UNCOMMITTED]]);
}

#[test]
fn ac161d_a_click_asks_for_its_page_first_and_the_page_left_is_still_seen_and_said_to_be() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Few of them, and the ice.");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    counts(&mut client, 2);
    client.follow("Route planner");
    client.shows("and the ice.");
    client.eval(LISTS_WHAT_IS_ASKED);
    let mut clicks = |to: &str, shows: &str, first: &str, left: usize| {
        client.eval("void (asked.length = 0)");
        client.hold_answers("/api/seen");
        client.until(&format!("(() => {{ const at = {to}; at?.click(); return !!at }})()"));
        client.shows(shows);
        let asked = client.eval("asked");
        assert_eq!(asked[0], first, "the page clicked is asked for first: {asked}");
        client.let_answers_come();
        counts(&mut client, left);
    };
    let link = |to: &str| format!("[...document.querySelectorAll('a')].find((at) => at.pathname === {to:?})");
    clicks(&link(&format!("/{HARBOUR}")), "Ten metres.", &format!("/api/page?path={HARBOUR}"), 1);
    clicks(&link("/"), TODAY, "/api/day", 0);

    edit(&s, HARBOUR, "Ten metres.", "Eleven metres.");
    counts(&mut client, 1);
    client.follow("The harbour");
    client.shows("Eleven metres.");
    client.eval("void (asked.length = 0)");
    client.hold_answers("/api/seen");
    client.until(TO_THE_LIST);
    client.offers("heading", NEWS);
    let asked = client.eval("asked");
    assert_eq!(asked[0], "/api/list?of=changed", "the list clicked is asked for first: {asked}");
    client.let_answers_come();
    counts(&mut client, 0);
    unseen(&mut client, &[]);

    edit(&s, HARBOUR, "Eleven metres.", "Twelve metres.");
    counts(&mut client, 1);
    client.follow("The harbour");
    client.shows("Twelve metres.");
    client.hold_answers("/api/seen");
    follow_the_list(&mut client);
    client.until(&format!("(() => {{ const at = {}; at?.click(); return !!at }})()", link("/")));
    client.shows(TODAY);
    client.let_answers_come();
    counts(&mut client, 0);
    client.eval("history.back()");
    client.offers("heading", NEWS);
    unseen(&mut client, &[]);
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
fn ac162d_what_is_noted_of_a_page_seen_is_one_small_file_with_no_word_of_it_that_is_never_pushed() {
    let s = Sandbox::new().at(NOW).with_dstask();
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
    let s = Sandbox::new().at(NOW).with_dstask();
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
fn ac146i_two_windows_and_two_runs_lose_nothing_of_each_other_and_a_run_that_ends_keeps_it() {
    let s = store_of(&[(ROUTE, route()), (HARBOUR, harbour()), ("projects/yard.md", project("The yard", &[]))]);
    let (web, beside) = (s.serve(&[]), s.serve(&[]));
    let (mut one, mut two) = (opened(&s, &web), opened(&s, &beside));
    let mut third = s.client();
    third.open_let_in_as(&mut one, web.origin());
    third.resize(1440, 900);
    third.shows(TODAY);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    edit(&s, "projects/yard.md", "status: active", "status: blocked");
    for (client, title, shows) in [
        (&mut one, "Route planner", "Fog."),
        (&mut two, "The harbour", "Ten metres."),
        (&mut third, "The yard", "Blocked"),
    ] {
        counts(client, 3);
        client.follow(title);
        client.shows(shows);
    }
    let leave = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')][0].click()";
    for client in [&mut one, &mut two, &mut third] {
        client.eval(leave);
    }
    for client in [&mut one, &mut two, &mut third] {
        client.shows(TODAY);
    }
    counts(&mut one, 0);
    counts(&mut third, 0);
    drop(web);
    beside.interrupt().ok();
    let again = s.serve(&[]);
    counts(&mut opened(&s, &again), 0);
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
            on.spawn(|| pages.iter().for_each(|page| drop(app.post("/api/seen", &json!({"pages": [page], "all": false})))));
        }
    });
    assert_eq!(one.0.news(), Vec::<Vec<String>>::new());
}

#[test]
fn ac146i_a_version_that_cannot_be_read_any_more_says_so_and_marks_nothing() {
    let s = store();
    drop(s.serve(&[]));
    edit(&s, ROUTE, "Few of them.", "Fog.");
    committed(&s, "2026-12-08T18:20:00+00:00");
    lose_what_was_seen(&s);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    counts(&mut client, 1);
    in_the_list(&mut client, &web);
    unseen(&mut client, &[&["Route planner", NO_COMPARING, "yesterday, 18:20"]]);
    edit(&s, ROUTE, "Opening words.", "Closing words.");
    client.follow("Route planner");
    client.shows("Closing words.");
    client.shows(NO_COMPARING);
    has_no_mark(&mut client);
    client.follow("Today");
    counts(&mut client, 0);
}

#[test]
fn ac146i_with_no_record_or_none_that_can_be_read_it_is_the_first_run_again() {
    let s = store();
    drop(s.serve(&[]));
    edit(&s, ROUTE, "Few of them.", "Fog.");
    let news = |s: &Sandbox| s.serve(&[]).asked_by(s).news().len();
    assert_eq!(news(&s), 1);
    fs::remove_file(note_file(&s)).expect("what was noted, lost");
    assert_eq!(news(&s), 0);
    edit(&s, ROUTE, "Fog.", "Ice.");
    assert_eq!(news(&s), 1);
    fs::write(note_file(&s), "{\"pages\": {\"proj").expect("a file cut short");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(app.news().len(), 0);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    assert_eq!(app.news(), [["The harbour", "Depth changed"]]);
}

#[track_caller]
fn works_without_it(s: &Sandbox) {
    let web = s.serve(&[]);
    let mut client = opened(s, &web);
    client.until(&format!("{ENTRY} === 'none'"));
    client.follow("Route planner");
    client.shows("Few of them.");
    edit(s, ROUTE, "Few of them.", "Fog.");
    client.shows("Fog.");
    assert_eq!(blocks(&mut client, CHANGED), ["Fog."]);
    client.follow("Today");
    client.shows(TODAY);
    client.until(&format!("{ENTRY} === 'none'"));
    at(&mut client, &web, "lists/changed", "There is no page here");
}

#[test]
fn ac146i_where_it_cannot_be_kept_it_is_not_there_and_the_rest_works() {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write(ROUTE, &route());
    works_without_it(&s);

    let s = store();
    let kept = s.store().join(".git/pinax");
    fs::create_dir_all(&kept).expect("Pinax's folder");
    fs::set_permissions(&kept, Permissions::from_mode(0o500)).expect("a mode");
    works_without_it(&s);
    fs::set_permissions(&kept, Permissions::from_mode(0o700)).expect("a mode");
}

#[test]
fn ac146i_what_is_noted_is_replaced_whole_so_an_interruption_leaves_the_old_or_the_new() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (old, was) = (s.root().join("the-old-file"), noted(&s));
    fs::hard_link(note_file(&s), &old).expect("another name of the file");
    edit(&s, ROUTE, "Few of them.", "Fog.");
    app.sees(ROUTE);
    assert_ne!(noted(&s), was);
    let kept: Value = serde_json::from_slice(&fs::read(&old).expect("the old file")).expect("whole");
    assert_eq!(kept, was, "no write goes into the file a run may be reading");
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
    s.pinax(&["commit", ROUTE, "--log", "[[route]]: rested"]).ok();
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

const JUDGED: &str = "resources/n-abc201.md";

const MET: &str = "resources/weekly/2026-12-08-weekly.md";

const SCREENS: [&str; 13] = [
    "",
    "lists/projects",
    "lists/changed",
    "lists/people",
    "lists/meetings",
    "lists/reviews",
    "projects/p1.md",
    ROUTE,
    PAT,
    JUDGED,
    MET,
    "projects/far.md",
    "projects/ground.md",
];

fn asked_for(client: &mut Client, s: &Sandbox) -> Vec<String> {
    let web = s.serve(&[]);
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(TODAY);
    let mut asked: Vec<String> = Vec::new();
    for screen in SCREENS {
        client.goto(&format!("{}/{screen}", web.origin()));
        client.until("document.querySelector('h1') !== null");
        for heard in client.traffic() {
            let url = heard.url.replace(web.origin(), "");
            let is_drawn = heard.method == "GET" && heard.status == 200 && url.starts_with("/api/");
            if is_drawn && !url.starts_with("/api/changes") && !asked.contains(&url) {
                asked.push(url);
            }
        }
    }
    assert!(asked.len() > SCREENS.len(), "every screen and the side bar: {asked:?}");
    asked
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

fn first_drawn<'a>(
    client: &mut Client,
    s: &Sandbox,
    runs: &Path,
    asked: &'a [String],
    news: usize,
) -> Vec<(&'a str, usize)> {
    let web = s.serve(&[]);
    let mut app = web.asked_by(s);
    let counted = || fs::read_to_string(runs).expect("the runs").lines().count();
    let each = asked.iter().map(|url| {
        let before = counted();
        app.get(url);
        (url.as_str(), counted() - before)
    });
    let each = each.collect();
    drop(web);
    let web = s.serve(&[]);
    client.open_as(web.address(), "light", (1440, 900));
    counts(client, news);
    each
}

#[test]
fn ac146j_a_screen_runs_as_many_git_processes_with_forty_pages_new_as_with_none() {
    let s = store_of(&[
        (ROUTE, route()),
        (PAT, person("")),
        (JUDGED, review(Some("pat-doe"), "\n")),
        ("resources/weekly.md", series_page("Weekly", &["pat-doe"], "")),
        (MET, meeting_page("weekly", "2026-12-08")),
        ("projects/far.md", page("Sail far", "goal", "active", "2026-12-01", &[])),
        ("projects/ground.md", page("The ground", "area", "active", "2026-12-01", &[])),
    ]);
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    let (git, runs) = counting_git(&s);
    let s = s.with_env("PINAX_GIT", git.to_str().expect("UTF-8"));
    let forty = |says: &str| {
        let mut lines = vec!["- 2026-10-02 — [[route]]: begun".to_owned()];
        for n in 1..=40 {
            s.write(&format!("projects/p{n}.md"), &(project(&format!("Page {n}"), &[]) + "\n## One\n\n" + says + "\n"));
            lines.insert(0, format!("- 2026-12-08 — [[p{n}]]: {says}"));
        }
        s.write(LOG, &logged(&lines.iter().map(String::as_str).collect::<Vec<_>>()));
    };
    forty("First.");
    committed(&s, "2026-12-07T12:00:00+00:00");
    let client = &mut s.client();
    let asked = asked_for(client, &s);
    let forgotten = || fs::remove_file(note_file(&s)).expect("what was noted, lost");
    forgotten();
    forty("Second.");
    let with_none = first_drawn(client, &s, &runs, &asked, 0);
    forty("Third.");
    assert_eq!(first_drawn(client, &s, &runs, &asked, 40), with_none, "not committed");
    committed(&s, "2026-12-08T13:00:00+00:00");
    s.pinax(&["activity", "--warm"]).ok();
    let with_forty = first_drawn(client, &s, &runs, &asked, 40);
    forgotten();
    assert_eq!(with_forty, first_drawn(client, &s, &runs, &asked, 0), "committed");
}

#[track_caller]
fn reads_well(client: &mut Client, scheme: &str, state: &str) {
    for width in [1440, 760] {
        client.resize(width, 900);
        let audit = client.audit();
        assert_eq!(undecided(&audit), json!([]), "{state}, in {scheme} at {width}");
        assert_eq!(broken(&audit), json!([]), "{state}, in {scheme} at {width}");
        let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
        assert_eq!(client.eval(overflow), 0, "{state}, in {scheme} at {width}");
    }
    client.resize(1440, 900);
}

#[test]
fn ac146l_both_screens_read_in_light_and_dark_wide_and_at_760_pixels() {
    let s = store_of(&[(PAT, person("")), (ROUTE, route()), (HARBOUR, harbour())]);
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    committed(&s, "2026-12-08T12:00:00+00:00");
    drop(s.serve(&[]));
    edit(&s, ROUTE, "due: 2026-12-20", "due: 2026-12-29");
    edit(&s, ROUTE, "tags: [sea]", "tags: [sea, land]");
    edit(&s, ROUTE, "It holds.", "It leaks by [[harbour]] and `a name`.");
    edit(&s, ROUTE, "Few of them.", "- One\n- Two");
    s.write(LOG, &logged(&["- 2026-12-09 — [[route]]: sailed", "- 2026-10-02 — [[route]]: begun"]));
    s.write("resources/n-abc201.md", &review(Some("pat-doe"), "\n"));
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows(TODAY);
        client.goto(&format!("{}/lists/changed", web.origin()));
        client.shows("and 2 more");
        client.click(SEEN);
        client.shows("yesterday");
        reads_well(&mut client, scheme, "what changed");
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.shows("It leaks by");
        client.eval("[...document.querySelectorAll('details:not([open]) > summary')].forEach((at) => at.click())");
        reads_well(&mut client, scheme, "a page marked");
        client.goto(&format!("{}/lists/projects", web.origin()));
        client.shows("Active");
    }
}

#[track_caller]
fn tab_to(client: &mut Client, js: &str) {
    for _ in 0..80 {
        if client.eval(js) == true {
            return;
        }
        client.press("Tab");
    }
    panic!("the keyboard does not come to {js}");
}

#[test]
fn ac146l_the_list_a_page_and_its_line_are_used_by_keyboard_alone() {
    let s = store();
    edit(&s, HARBOUR, "Nine metres.", "Ten metres.");
    committed(&s, "2026-12-08T12:00:00+00:00");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    edit(&s, ROUTE, "Few of them.", "Fog.");
    counts(&mut client, 1);
    tab_to(&mut client, "document.activeElement.pathname === '/lists/changed'");
    client.press("Enter");
    client.shows("Risks changed");
    tab_to(&mut client, &format!("document.activeElement.textContent.trim() === {ALL_SEEN:?}"));
    tab_to(
        &mut client,
        "document.activeElement.pathname === '/projects/route.md' && !!document.activeElement.closest('main')",
    );
    tab_to(&mut client, &format!("document.activeElement.textContent.includes({SEEN:?})"));
    client.press("Enter");
    client.shows("yesterday");
    client.press("Shift+Tab");
    client.press("Enter");
    client.shows("Fog.");
    tab_to(&mut client, &format!("document.activeElement.textContent.trim() === {BEFORE:?}"));
    client.press("Enter");
    client.shows("Few of them.");
    tab_to(&mut client, &format!("document.activeElement.textContent.trim() === {SHOW_ME:?}"));
    client.press("Enter");
    client.until(&format!("({IN_VIEW})('Few of them.')"));
    let named = "(document.activeElement.ariaLabelledByElements?.[0]?.textContent ?? document.activeElement.ariaLabel)";
    tab_to(&mut client, &format!("{named} === {CROSS:?}"));
    client.press("Enter");
    client.gone(SINCE);
    client.until("document.activeElement !== document.body");
}
