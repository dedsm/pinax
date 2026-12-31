use std::fs;

use pinax_spec::changing::{LISTS_WHAT_IS_ASKED, tab_to};
use pinax_spec::closed::{LOCKED, is_opened_elsewhere};
use pinax_spec::first_start::WELCOME;
use pinax_spec::news::{
    BEGUN, BODY, FIELDS, HARBOUR, JUDGED, LAST_NIGHT, LOG, NONE, PAT, ROUTE, SEEN, THIS_MORNING, UNCOMMITTED, YARD,
    committed, edit, harbour, logged, noted, person, review, route, store, store_of, store_of_a_person,
};
use pinax_spec::reading::{SHAPES, blocks, never_says, reads_well, shows_a_block};
use pinax_spec::waiting::{Reading, field, focus_where, items, leaves, page_text, script, text_of, texts, the_session};
use pinax_spec::walking::step;
use pinax_spec::workload::{page, project};
use pinax_spec::{Client, Sandbox, Serving, meeting_page, series_page};

const TODAY: &str = "Wednesday 9 December";

const NEWS: &str = "What changed";

const UNSEEN: &str = "Not seen yet";

const ALL_SEEN: &str = "Mark all as seen";

const NO_COMPARING: &str = "It cannot be compared with what you saw";

const CHANGED: &str = "Changed";

const ADDED: &str = "Just added";

const REMOVED: &str = "Removed";

const BEFORE: &str = "What it said before";

const SINCE: &str = "Changed since you last looked:";

const SHOW_ME: &str = "Show me";

const CROSS: &str = "Hide this line";

const MET: &str = "resources/weekly/2026-12-08-weekly.md";

const PLANS: &str = "projects/plans.md";

const CHILD: &str = "projects/child.md";

const NEXT: &str = "What comes next?";

const STEP_DONE: &str = "Step done, the next one is set";

#[track_caller]
fn lose_what_was_seen(s: &Sandbox) {
    let id = noted(s)["pages"][ROUTE]["version"].as_str().expect("the version git had").to_owned();
    fs::remove_file(s.store().join(".git/objects").join(&id[..2]).join(&id[2..])).expect("the version, gone");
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
    is_opened_elsewhere(&s.store());
    s.commit_all("store: 1 file");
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
        client.shows(LOCKED);
        client.follow("Today");
        client.shows(LOCKED);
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
        client.offers("heading", WELCOME);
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
