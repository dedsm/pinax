use pinax_spec::reading::SHAPES;
use pinax_spec::workload::{clean_store, page};
use pinax_spec::{Client, Sandbox, Serving, evidence_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

const NOT_IN_THE_TREE: &str =
    "![...document.querySelectorAll('[role=tree]')].some((tree) => tree.innerText.includes('Berth feed'))";

const NOW: &str = "2026-12-09T09:00:00Z";

const CREATED: &str = "2026-12-01";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s
}

fn goal(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "goal", "active", CREATED, fields)
}

fn project(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "project", "active", CREATED, fields)
}

fn area(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "area", "active", CREATED, fields)
}

fn under(title: &str, parent: &str) -> String {
    let parent = format!("[[{parent}]]");
    project(title, &[("parent", &parent)])
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    opened_at(s, web, (1440, 900))
}

#[track_caller]
fn opened_at(s: &Sandbox, web: &Serving<'_>, size: (u32, u32)) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), "light", size);
    client.shows("Wednesday 9 December");
    client
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str, shows: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.shows(shows);
}

const ENTRIES: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"] a')].filter((at) => at.checkVisibility()).map((at) => {
    const walker = document.createTreeWalker(at, NodeFilter.SHOW_TEXT);
    const words = [];
    while (walker.nextNode()) if (walker.currentNode.textContent.trim()) words.push(walker.currentNode.textContent.trim());
    return [words.join(' '), at.getAttribute('aria-current') === 'page'];
})";

const TREE: &str = "[...document.querySelectorAll('[role=\"tree\"][aria-label=\"Your work\"] [role=\"treeitem\"]')].filter((at) => at.checkVisibility()).map((at) => [
    Number(at.getAttribute('aria-level')),
    document.getElementById(at.getAttribute('aria-labelledby').split(' ')[0]).textContent.trim(),
    at.getAttribute('aria-expanded'),
    at.getAttribute('aria-current') === 'true',
])";

fn entries(client: &mut Client) -> Value {
    client.eval(ENTRIES)
}

#[track_caller]
fn entries_are(client: &mut Client, want: Value) {
    client.until(&format!("JSON.stringify({ENTRIES}) === {}", json!(want.to_string())));
}

#[track_caller]
fn tree_is(client: &mut Client, want: &[(u64, &str, Option<bool>)]) {
    let want: Vec<Value> = want.iter().map(|(level, title, open)| json!([level, title, open.map(|open| open.to_string())])).collect();
    let want = json!(Value::from(want).to_string());
    client.until(&format!("JSON.stringify(({TREE}).map((row) => row.slice(0, 3))) === {want}"));
}

#[track_caller]
fn unfold(client: &mut Client, title: &str) {
    let title = json!(title);
    client.until(&format!(
        "[...document.querySelectorAll('[role=\"treeitem\"]')].some((at) => {{
            const label = document.getElementById(at.getAttribute('aria-labelledby').split(' ')[0]);
            if (label.textContent.trim() !== {title}) return false;
            at.focus();
            return true;
        }})"
    ));
    client.press("ArrowRight");
}

fn headings(client: &mut Client) -> Value {
    client.eval("[...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())")
}

fn address(client: &mut Client) -> String {
    client.eval("location.pathname").as_str().expect("a path").to_owned()
}

fn narrow(client: &mut Client, words: &str) {
    client.eval(
        "[...document.querySelectorAll('input[placeholder=\"Narrow down\"]')].find((at) => at.checkVisibility()).select()",
    );
    client.press("Delete");
    client.keys(words);
}

fn worked() -> Sandbox {
    let s = store();
    s.write("goals/port.md", &goal("Cut port delays", &[]));
    s.write("goals/nights.md", &goal("Quiet nights", &[("horizon", "half")]));
    s.write("goals/rest.md", &under("Rest better", "port").replace("kind: project", "kind: goal"));
    s.write("goals/won.md", &page("Won already", "goal", "done", CREATED, &[]));
    s.write("areas/house.md", &area("House", &[]));
    s.write("projects/ship.md", &page("Ship it", "initiative", "done", CREATED, &[("parent", "[[port]]")]));
    s.write("projects/feed.md", &under("Berth feed", "ship"));
    s.write("projects/route.md", &project("Route planner", &[("parent", "[[port]]")]));
    s.write("projects/deep.md", &project("Deep focus", &[("parent", "[[rest]]"), ("attention", "focus")]));
    s.write("projects/plan.md", &page("Night plan", "initiative", "planned", CREATED, &[("parent", "[[port]]")]));
    s.write("projects/hold.md", &page("Held work", "project", "blocked", CREATED, &[("parent", "[[plan]]")]));
    s.write("projects/idea.md", &page("Tide idea", "project", "idea", CREATED, &[("parent", "[[nights]]")]));
    s.write("projects/lease.md", &under("Office lease", "house"));
    s.write("projects/stale.md", &page("Old one", "project", "archived", CREATED, &[("parent", "[[port]]")]));
    s.write("projects/loop-a.md", &under("Loop one", "loop-b"));
    s.write("projects/loop-b.md", &under("Loop two", "loop-a"));
    s
}

#[test]
fn ac134a_every_screen_has_a_side_bar_of_the_lists_that_exist_with_the_open_one_marked() {
    let s = worked();
    s.write("resources/note.md", &page("A plain note", "resource", "active", CREATED, &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let side = |today: bool, goals: bool, projects: bool, areas: bool| {
        json!([
            ["Today", today],
            ["Inbox", false],
            ["Goals 3", goals],
            ["Projects 9", projects],
            ["Areas 1", areas],
            ["People 0", false],
            ["Meetings 0", false],
            ["Reviews 0", false],
            ["Other pages 1", false]
        ])
    };
    entries_are(&mut client, side(true, false, false, false));
    client.shows("Your work");
    for (path, shows, marks) in [
        ("lists/goals", "This quarter", side(false, true, false, false)),
        ("lists/projects", "In focus", side(false, false, true, false)),
        ("lists/areas", "All areas", side(false, false, false, true)),
        ("areas/house.md", "House", side(false, false, false, true)),
        ("projects/ship.md", "Ship it", side(false, false, true, false)),
        ("goals/won.md", "Won already", side(false, true, false, false)),
        ("projects/route.md", "Route planner", side(false, false, false, false)),
    ] {
        at(&mut client, &web, path, shows);
        entries_are(&mut client, marks);
    }
    at(&mut client, &web, "projects/route.md", "Route planner");
    let current: Value = client.eval(&format!("({TREE}).filter((row) => row[3]).map((row) => row[1])"));
    assert_eq!(current, json!(["Route planner"]));
    at(&mut client, &web, "projects/none.md", "here is no page here");
    assert_eq!(entries(&mut client).as_array().map(Vec::len), Some(9));
}

#[test]
fn ac134b_your_work_is_the_open_work_under_the_nearest_open_one_with_focus_and_the_way_to_the_open_page_unfolded() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    tree_is(
        &mut client,
        &[
            (1, "Cut port delays", Some(true)),
            (2, "Berth feed", None),
            (2, "Night plan", Some(false)),
            (2, "Rest better", Some(true)),
            (3, "Deep focus", None),
            (2, "Route planner", None),
            (1, "Quiet nights", Some(false)),
            (1, "Under no goal", Some(false)),
        ],
    );
    at(&mut client, &web, "projects/loop-b.md", "Loop two");
    tree_is(
        &mut client,
        &[
            (1, "Cut port delays", Some(true)),
            (2, "Berth feed", None),
            (2, "Night plan", Some(false)),
            (2, "Rest better", Some(true)),
            (3, "Deep focus", None),
            (2, "Route planner", None),
            (1, "Quiet nights", Some(false)),
            (1, "Under no goal", Some(true)),
            (2, "Loop one", Some(true)),
            (3, "Loop two", None),
            (2, "Office lease", None),
        ],
    );
    unfold(&mut client, "Night plan");
    client.shows("Held work");
    client.eval(
        "[...document.querySelectorAll('[role=\"treeitem\"]')].find((at) => at.textContent.includes('Berth feed') && at.getAttribute('aria-level') === '2').querySelector('[id$=content], [id]').click()",
    );
    client.until("location.pathname === '/projects/feed.md'");
}

fn listed() -> Sandbox {
    let s = clean_store(NOW);
    s.write(
        "projects/quiet.md",
        &page("Old handbook", "project", "active", "2026-11-01", &[]),
    );
    s.write("projects/held.md", &page("Berth feed", "project", "blocked", "2026-11-01", &[]));
    s.write("projects/slow.md", &page("Slow burner", "project", "active", "2026-11-01", &[("quiet_days", "50")]));
    s.write("projects/aging.md", &page("Aging dues", "project", "active", "2026-11-01", &[("due", "2027-02-01")]));
    s.commit_on("2026-11-01", "quiet");
    s.write("areas/house.md", &area("House", &[("summary", "The house through the year")]));
    s.write("areas/writing.md", &area("Writing", &[]));
    s.write(
        "projects/focus.md",
        &project("Route planner", &[("attention", "focus"), ("next", "decide the solver"), ("due", "2026-12-20")]),
    );
    s.write(
        "projects/late.md",
        &project("Customs pilot", &[("due", "2026-12-04"), ("next", "get it signed"), ("parent", "[[house]]")]),
    );
    s.write("projects/later.md", &project("Windows", &[("due", "2027-01-08"), ("parent", "[[house]]")]));
    s.write("projects/soon.md", &project("Yard", &[("due", "2026-12-30")]));
    s.write("projects/stuck.md", &page("Stuck focus", "project", "blocked", CREATED, &[("attention", "focus")]));
    s.write("projects/wanted.md", &page("Wanted focus", "project", "planned", CREATED, &[("attention", "focus")]));
    s.write("projects/deep.md", &project("Deep one", &[("parent", "[[delays]]")]));
    s.write("projects/gone.md", &page("Gone initiative", "initiative", "done", CREATED, &[("parent", "[[house]]")]));
    s.write("projects/under.md", &page("Under the gone", "project", "planned", CREATED, &[("parent", "[[gone]]")]));
    s.write("projects/maybe.md", &page("Tide essay", "project", "idea", CREATED, &[("parent", "[[writing]]")]));
    s.write("projects/plan.md", &page("Night rota", "initiative", "planned", CREATED, &[]));
    s.write("projects/done.md", &page("Finished one", "project", "done", CREATED, &[("parent", "[[house]]")]));
    s.write(
        "goals/delays.md",
        &(goal("Cut delays", &[("due", "2026-12-28"), ("parent", "[[house]]"), ("summary", "Faster ports")])
            + "\n## Milestones\n\n- [x] 2026-12-01 — one port\n- [ ] 2027-01-15 — every port\n- [ ] 2026-12-20 — a full week\n"),
    );
    s.write("goals/nights.md", &goal("Quiet nights", &[("horizon", "half"), ("summary", "Sleep through")]));
    s.write("goals/zeta.md", &goal("Zeta late", &[("horizon", "quarter"), ("due", "2026-12-05")]));
    s.write("goals/alpha.md", &goal("Alpha aim", &[("horizon", "quarter")]));
    s.write("goals/warm.md", &goal("A warm house", &[("horizon", "year"), ("due", "2027-11-30")]));
    s.commit_on("2026-12-08", "the rest");
    s
}

#[test]
fn ac134c_the_lists_group_order_and_word_their_rows_and_show_twenty_of_a_group_at_first() {
    let s = listed();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/projects", "In focus");
    assert_eq!(headings(&mut client), json!(["In focus", "Active", "Blocked", "Not started"]));
    client.lists(
        "In focus",
        &[&["Route planner", "Next: decide the solver", "Due 20 December"], &["Stuck focus"], &["Wanted focus"]],
    );
    client.lists(
        "Active",
        &[
            &["Customs pilot", "Next: get it signed", "5 days late"],
            &["Yard", "Due 30 December"],
            &["Windows", "Under House", "Due 8 January 2027"],
            &["Aging dues", "Due 1 February 2027"],
            &["Deep one", "Under Cut delays"],
            &["Old handbook", "Quiet for 38 days"],
            &["Slow burner"],
        ],
    );
    client.lists("Blocked", &[&["Berth feed"]]);
    client.lists(
        "Not started",
        &[&["Night rota"], &["Tide essay", "Under Writing"], &["Under the gone", "Under Gone initiative"]],
    );
    let said: String = client.traffic().into_iter().map(|heard| heard.body).collect();
    for words in ["In focus", "5 days late", "Due 20 December", "Quiet for 38 days", "Next: decide the solver"] {
        assert!(said.contains(words), "the server's answers do not hold {words:?}: {said}");
    }

    at(&mut client, &web, "lists/goals", "This quarter");
    assert_eq!(headings(&mut client), json!(["This quarter", "This half", "This year"]));
    client.lists(
        "This quarter",
        &[
            &["Zeta late", "4 days late"],
            &["Cut delays", "1 of 3 milestones reached. Next: a full week", "Due 28 December"],
            &["Alpha aim"],
        ],
    );
    client.lists("This half", &[&["Quiet nights", "Sleep through"]]);
    client.lists("This year", &[&["A warm house", "Due 30 November 2027"]]);

    at(&mut client, &web, "lists/areas", "All areas");
    assert_eq!(headings(&mut client), json!(["All areas"]));
    client.lists("All areas", &[&["House", "The house through the year", "5 open"], &["Writing", "1 open"]]);

    for n in 0..23 {
        s.write(&format!("projects/many-{n:02}.md"), &page(&format!("Many {n:02}"), "project", "planned", CREATED, &[]));
    }
    at(&mut client, &web, "lists/projects", "Show 6 more");
    assert_eq!(client.items("Not started").len(), 20);
    client.click("Show 6 more");
    client.gone("Show 6 more");
    assert_eq!(client.items("Not started").len(), 26);
}

#[test]
fn ac134d_the_box_narrows_to_the_titles_that_hold_the_words_case_and_accents_aside() {
    let s = store();
    s.write("projects/open.md", &project("Open the yard", &[("due", "2026-12-12")]));
    s.write("projects/cafe.md", &project("Café opening hours", &[("due", "2026-12-20")]));
    s.write("projects/other.md", &project("Berth feed", &[("next", "open the gate")]));
    for n in 0..24 {
        s.write(&format!("projects/z{n:02}.md"), &project(&format!("Zulu {n:02}"), &[]));
    }
    s.write("goals/g.md", &goal("Keep the café open", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/projects", "Berth feed");
    narrow(&mut client, "OPEN");
    client.lists("Active", &[&["Open the yard", "Due 12 December"], &["Café opening hours", "Due 20 December"]]);
    narrow(&mut client, "cafe hours");
    client.lists("Active", &[&["Café opening hours", "Due 20 December"]]);
    narrow(&mut client, "zulu 23");
    client.lists("Active", &[&["Zulu 23"]]);
    narrow(&mut client, "zebra");
    client.shows("No title here holds those words.");
    assert_eq!(headings(&mut client), json!([]));
    narrow(&mut client, "yärd");
    client.lists("Active", &[&["Open the yard", "Due 12 December"]]);
    at(&mut client, &web, "lists/goals", "This quarter");
    narrow(&mut client, "CAFE");
    client.lists("This quarter", &[&["Keep the café open"]]);
}

#[track_caller]
fn press_link(client: &mut Client, title: &str) {
    let title = json!(title);
    client.eval(&format!(
        "[...document.querySelectorAll('main a')].find((at) => at.checkVisibility() && at.textContent.startsWith({title})).click()"
    ));
}

#[test]
fn ac134e_each_list_has_an_address_that_opens_it_reloads_and_goes_back_to_as_it_was_left() {
    let s = store();
    for n in 0..30 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    let web = s.serve(&[]);
    let mut client = opened_at(&s, &web, (1440, 500));
    client.follow("Projects 30");
    client.shows("Show 10 more");
    assert_eq!(address(&mut client), "/lists/projects");
    client.reload();
    client.shows("Show 10 more");
    assert_eq!(address(&mut client), "/lists/projects");
    client.click("Show 10 more");
    client.eval("scrollTo(0, 300)");
    press_link(&mut client, "Going 12");
    client.until("location.pathname === '/projects/p12.md'");
    client.shows("Going 12");
    client.back();
    client.until("location.pathname === '/lists/projects' && scrollY === 300");
    assert_eq!(client.items("Active").len(), 30);
    client.follow("Today");
    client.shows("Wednesday 9 December");
    client.back();
    client.until("location.pathname === '/lists/projects'");
    assert_eq!(client.items("Active").len(), 30);
    narrow(&mut client, "Going 1");
    assert_eq!(client.items("Active").len(), 12);
    press_link(&mut client, "Going 12");
    client.until("location.pathname === '/projects/p12.md'");
    client.back();
    client.until("location.pathname === '/lists/projects'");
    assert_eq!(client.items("Active").len(), 12);
    at(&mut client, &web, "lists/nothing", "here is no page here");
}

#[test]
fn ac134f_a_page_made_finished_renamed_or_moved_shows_in_the_side_bar_and_an_open_list_with_no_reload() {
    let s = store();
    s.write("goals/port.md", &goal("Cut delays", &[]));
    s.write("projects/first.md", &project("First one", &[]));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/projects", "First one");
    client.eval("globalThis.neverReloaded = true");
    let side = |goals: usize, projects: usize| {
        json!([
            ["Today", false],
            ["Inbox", false],
            [format!("Goals {goals}"), false],
            [format!("Projects {projects}"), true],
            ["Areas 0", false],
            ["People 0", false],
            ["Meetings 0", false],
            ["Reviews 0", false],
            ["Other pages 0", false]
        ])
    };

    s.write("projects/second.md", &project("Second one", &[("attention", "focus"), ("parent", "[[port]]")]));
    client.lists("In focus", &[&["Second one", "Under Cut delays"]]);
    entries_are(&mut client, side(1, 2));
    tree_is(
        &mut client,
        &[(1, "Cut delays", Some(true)), (2, "Second one", None), (1, "Under no goal", Some(false))],
    );
    s.pinax(&["done", "second"]).ok();
    client.gone("Second one");
    entries_are(&mut client, side(1, 1));
    s.pinax(&["mv", "first", "projects/renamed"]).ok();
    s.write("projects/renamed.md", &project("Renamed one", &[]));
    client.lists("Active", &[&["Renamed one"]]);
    s.write("projects/renamed.md", &project("Renamed one", &[("parent", "[[port]]")]));
    client.lists("Active", &[&["Renamed one", "Under Cut delays"]]);
    unfold(&mut client, "Cut delays");
    tree_is(&mut client, &[(1, "Cut delays", Some(true)), (2, "Renamed one", None)]);
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

fn uncounted(marked: &str) -> Value {
    let names = ["Today", "What changed", "Inbox", "Goals", "Projects", "Areas", "People", "Meetings", "Reviews", "Other pages"];
    names.iter().map(|name| json!([name, *name == marked])).collect()
}

#[test]
fn ac134f_a_locked_store_shows_neither_titles_nor_counts() {
    let s = Sandbox::new().at(NOW).with_dstask();
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    std::fs::write(origin.join("projects/open.md"), project("Secret project", &[])).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let (from, to) = (origin.to_str().expect("UTF-8").to_owned(), s.store());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows("Your store is locked");
    entries_are(&mut client, uncounted("Today"));
    at(&mut client, &web, "lists/projects", "Your store is locked");
    assert!(!client.text().contains("Secret"), "{}", client.text());
    assert_eq!(client.eval(TREE), json!([]));
    assert!(!client.traffic().iter().any(|heard| heard.body.contains("Secret") || heard.body.contains("GITCRYPT")));
}

#[test]
fn ac134f_a_store_locked_while_a_list_is_open_takes_the_counts_and_the_titles_away() {
    let s = clean_store(NOW);
    s.write("projects/secret.md", &project("Secret project", &[]));
    s.commit_on("2026-12-08", "a project");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, "lists/projects", "Secret project");
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    client.gone("Secret project");
    entries_are(&mut client, uncounted("Projects"));
    assert_eq!(client.eval(TREE), json!([]));
}

const OVER_THE_PAGE: &str = "document.querySelector('[role=\"dialog\"] [aria-label=\"Lists\"]') !== null";

const BESIDE_THE_PAGE: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"]')].some((at) => at.checkVisibility() && !at.closest('[role=\"dialog\"]'))";

#[track_caller]
fn toggle(client: &mut Client) {
    client.until("!!document.evaluate('//button[@aria-labelledby=//*[normalize-space()=\"Side bar\"]/@id or @aria-label=\"Side bar\"]', document, null, 9, null).singleNodeValue");
    client.eval("document.evaluate('//button[@aria-labelledby=//*[normalize-space()=\"Side bar\"]/@id or @aria-label=\"Side bar\"]', document, null, 9, null).singleNodeValue.click()");
}

#[test]
fn ac134g_under_1280_pixels_the_side_bar_is_tucked_away_and_a_button_opens_it_over_the_page() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened_at(&s, &web, (1279, 900));
    client.until("!!document.evaluate('//button[@aria-labelledby=//*[normalize-space()=\"Side bar\"]/@id or @aria-label=\"Side bar\"]', document, null, 9, null).singleNodeValue");
    assert_eq!(client.eval(BESIDE_THE_PAGE), false);
    assert_eq!(client.eval(OVER_THE_PAGE), false);
    toggle(&mut client);
    client.until(OVER_THE_PAGE);
    client.follow("Projects 9");
    client.until("location.pathname === '/lists/projects'");
    client.until(&format!("!({OVER_THE_PAGE})"));
    client.resize(1280, 900);
    client.until(BESIDE_THE_PAGE);
}

#[test]
fn ac134g_beside_an_open_session_the_side_bar_is_tucked_away_at_any_width() {
    let s = Sandbox::new().at(NOW).with_dstask().with_hc();
    s.clean_store();
    s.write("projects/x.md", &project("Route planner", &[]));
    let web = s.serve(&[]);
    let mut client = opened_at(&s, &web, (1900, 1000));
    at(&mut client, &web, "projects/x.md", "Start a session");
    client.until(BESIDE_THE_PAGE);
    client.choose("button", "Start a session");
    client.shows("Same session in a terminal:");
    client.until(&format!("!({BESIDE_THE_PAGE})"));
    toggle(&mut client);
    client.until(OVER_THE_PAGE);
}

const EVERYTHING_KEPT: &str = "indexedDB.databases().then((databases) => JSON.stringify([localStorage, sessionStorage, document.cookie, history.state, databases, caches ? [] : []]))";

#[test]
fn ac134g_what_is_shown_and_unfolded_is_remembered_by_neutral_id_with_no_title_or_path() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    unfold(&mut client, "Under no goal");
    unfold(&mut client, "Loop one");
    client.shows("Loop two");
    fold(&mut client, "Cut port delays");
    client.until(NOT_IN_THE_TREE);
    client.reload();
    client.shows("Loop two");
    assert_eq!(client.eval(TREE).as_array().map(|rows| rows.len()), Some(6));
    let kept = client.eval(EVERYTHING_KEPT).as_str().expect("text").to_owned();
    for held in ["Office", "lease", "Loop", "loop-", "port", "Cut", "projects/", "goals/"] {
        assert!(!kept.contains(held), "{held:?} is kept: {kept}");
    }
    assert!(client.eval("document.cookie.length").as_u64() > Some(0), "nothing is remembered between visits");
    toggle(&mut client);
    client.until(&format!("!({BESIDE_THE_PAGE})"));
    client.reload();
    client.shows("Wednesday 9 December");
    assert_eq!(client.eval(BESIDE_THE_PAGE), false);
    toggle(&mut client);
    client.until(BESIDE_THE_PAGE);
}

#[track_caller]
fn fold(client: &mut Client, title: &str) {
    let title = json!(title);
    client.until(&format!(
        "[...document.querySelectorAll('[role=\"treeitem\"]')].some((at) => {{
            const label = document.getElementById(at.getAttribute('aria-labelledby').split(' ')[0]);
            if (label.textContent.trim() !== {title}) return false;
            at.focus();
            return true;
        }})"
    ));
    client.press("ArrowLeft");
}

#[test]
fn ac134h_the_keyboard_reaches_every_row_and_the_tree_is_moved_in_with_the_arrow_keys() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.until("document.querySelector('[role=\"treeitem\"]') !== null");
    client.eval("document.querySelector('[role=\"treeitem\"]').focus()");
    let focused = "document.getElementById(document.activeElement.getAttribute('aria-labelledby').split(' ')[0]).textContent.trim()";
    assert_eq!(client.eval(focused), "Cut port delays");
    client.press("ArrowDown");
    assert_eq!(client.eval(focused), "Berth feed");
    client.press("ArrowUp");
    assert_eq!(client.eval(focused), "Cut port delays");
    client.press("ArrowLeft");
    client.until(NOT_IN_THE_TREE);
    client.press("ArrowRight");
    client.until(&format!("!({NOT_IN_THE_TREE})"));
    client.press("ArrowDown");
    client.press("ArrowDown");
    client.press("ArrowDown");
    assert_eq!(client.eval(focused), "Rest better");
    client.press("Enter");
    client.until("location.pathname === '/goals/rest.md'");
    let stops = "[...document.querySelectorAll('[role=\"treeitem\"]')].filter((at) => at.tabIndex === 0).length";
    assert_eq!(client.eval(stops), 1);

    at(&mut client, &web, "lists/projects", "Route planner");
    client.eval("document.querySelector('input[placeholder=\"Narrow down\"]').focus()");
    let rows = client.eval(
        "[...document.querySelectorAll('main ul[aria-labelledby] a')].filter((at) => at.checkVisibility()).map((at) => at.getAttribute('href'))",
    );
    let mut reached = Vec::new();
    while reached.len() < rows.as_array().expect("a list").len() {
        client.press("Tab");
        let at = client.eval("[document.activeElement.closest('main') !== null, document.activeElement.getAttribute('href')]");
        assert_eq!(at[0], true, "Tab left the list past {reached:?}");
        reached.extend(at[1].is_string().then(|| at[1].clone()));
    }
    assert_eq!(json!(reached), rows);
    assert_eq!(reached.len(), 9);
}

#[test]
fn ac134h_no_wcag_violation_in_light_or_dark() {
    let s = listed();
    let mut client = s.client();
    for (scheme, projects) in SHAPES {
        let web = s.serve(&[]);
        client.open_as(web.address(), scheme, (1440, 900));
        client.shows("Wednesday 9 December");
        for (width, path, shows) in [
            (projects, "lists/projects", "In focus"),
            (1440, "lists/goals", "This quarter"),
            (1440, "lists/areas", "All areas"),
        ] {
            client.resize(width, 900);
            at(&mut client, &web, path, shows);
            assert_eq!(client.violations(), json!([]), "{path} at {width} in {scheme}");
            let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
            assert_eq!(client.eval(overflow), 0, "{path} at {width} in {scheme}");
            assert_eq!(client.complaints(), Vec::<String>::new());
        }
        client.resize(760, 900);
        toggle(&mut client);
        client.until(OVER_THE_PAGE);
        assert_eq!(client.violations(), json!([]), "the side bar over the page in {scheme}");
    }
}

#[test]
fn ac134g_what_was_folded_is_still_folded_at_the_next_run_on_another_port() {
    let s = worked();
    let first = s.serve(&[]);
    let mut client = opened(&s, &first);
    fold(&mut client, "Cut port delays");
    client.until(NOT_IN_THE_TREE);
    toggle(&mut client);
    client.until(&format!("!({BESIDE_THE_PAGE})"));
    let second = s.serve(&[]);
    assert_ne!(first.port(), second.port());
    client.goto(second.address());
    client.shows("Wednesday 9 December");
    client.until("document.querySelector('header button') !== null");
    assert_eq!(client.eval(BESIDE_THE_PAGE), false);
    toggle(&mut client);
    client.until(BESIDE_THE_PAGE);
    client.shows("Under no goal");
    assert_eq!(client.eval(NOT_IN_THE_TREE), true, "{}", client.text());
    let kept = client.eval("document.cookie").as_str().expect("text").to_owned();
    for held in ["Office", "lease", "Loop", "port", "Cut", "projects", "goals"] {
        assert!(!kept.contains(held), "{held:?} is kept: {kept}");
    }
}

const PANEL: &str = "(() => {
    const panel = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const top = document.querySelector('header').getBoundingClientRect();
    return panel.top >= top.bottom - 1 && panel.bottom <= innerHeight + 1;
})()";

#[test]
fn ac134g_an_open_session_stands_between_the_top_bar_and_the_windows_foot() {
    let s = Sandbox::new().at(NOW).with_dstask().with_hc();
    s.clean_store();
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    s.write("projects/x.md", &(project("Route planner", &[]) + &body));
    let web = s.serve(&[]);
    let mut client = opened_at(&s, &web, (1440, 700));
    at(&mut client, &web, "projects/x.md", "Start a session");
    client.choose("button", "Start a session");
    client.shows("Same session in a terminal:");
    client.until(PANEL);
    client.eval("scrollTo(0, 400)");
    client.until(PANEL);
}

#[test]
fn ac134g_the_side_bar_opened_over_the_page_stays_shut_on_back() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened_at(&s, &web, (1000, 900));
    toggle(&mut client);
    client.until(OVER_THE_PAGE);
    client.follow("Today");
    client.until(&format!("!({OVER_THE_PAGE})"));
    toggle(&mut client);
    client.until(OVER_THE_PAGE);
    client.follow("Projects 9");
    client.until("location.pathname === '/lists/projects'");
    client.back();
    client.shows("Wednesday 9 December");
    assert_eq!(client.eval(OVER_THE_PAGE), false);
}

#[test]
fn ac134h_the_focus_stays_in_the_tree_when_a_page_is_opened_from_it() {
    let s = worked();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.until("document.querySelector('[role=\"treeitem\"]') !== null");
    client.eval("document.querySelector('[role=\"treeitem\"]').focus()");
    client.press("ArrowDown");
    client.press("Enter");
    client.until("location.pathname === '/projects/feed.md'");
    client.shows("Berth feed");
    client.until("document.activeElement.getAttribute('role') === 'treeitem'");
}

#[test]
fn ac134e_a_page_in_a_folder_named_lists_keeps_its_address_and_a_stray_percent_names_nothing() {
    let s = store();
    s.write("lists/books.md", "# Books\n\nTo read in winter.\n");
    let web = s.serve(&[]);
    let mut client = s.client();
    client.open(web.address());
    client.shows("Nothing is late");
    at(&mut client, &web, "lists/books.md", "To read in winter.");
    at(&mut client, &web, "raw/100%.md", "here is no page here");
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

fn resource(title: &str, status: &str, tag: &str, fields: &[(&str, &str)]) -> String {
    let tags = format!("[{tag}]");
    let fields: Vec<(&str, &str)> = fields.iter().copied().chain((!tag.is_empty()).then_some(("tags", tags.as_str()))).collect();
    page(title, "resource", status, CREATED, &fields)
}

fn meets(s: &Sandbox, sid: &str, date: &str, status: &str, topics: &[&str]) {
    s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, status, topics, &[]));
}

fn met() -> Sandbox {
    let s = store();
    for (slug, name, summary) in [
        ("bo", "Bo Dahl", "Crane crew"),
        ("ines", "Ines Carvalho", "Head of operations"),
        ("noor", "noor Haddad", ""),
        ("ravi", "Ravi Menon", "Port integrations"),
        ("dag", "Dag Vik", "Finance"),
        ("zoe", "Zoe Ames", "Customs"),
        ("alma", "alma Aalto", "Harbour office"),
        ("cy", "Cy Holm", ""),
    ] {
        s.write(&format!("resources/{slug}.md"), &resource(name, "active", "person", &[("summary", summary)]));
    }
    s.write("resources/gone.md", &resource("Gone Person", "archived", "person", &[]));
    s.write("resources/n-aaaaaa.md", &series_page("1:1 with Bo Dahl", &["bo"], ""));
    s.write("resources/n-bbbbbb.md", &series_page("harbour weekly", &["ines", "noor"], "").replace("1w", "2w"));
    s.write("resources/n-cccccc.md", &series_page("Closed today", &["ravi"], "").replace("1w", "3m"));
    s.write("resources/n-dddddd.md", &series_page("Late ones", &["dag"], "").replace("cadence: 1w\n", ""));
    s.write(
        "resources/n-eeeeee.md",
        &series_page("Ended", &["cy"], "").replace("status: active", "status: archived"),
    );
    meets(&s, "n-aaaaaa", "2026-12-08", "planned", &["Rota", "↩ 2026-12-01#abc123 — Budget", "~~Dropped~~", "Talked through"]);
    meets(&s, "n-aaaaaa", "2026-12-31", "planned", &["Only one"]);
    meets(&s, "n-aaaaaa", "2027-01-05", "planned", &[]);
    meets(&s, "n-bbbbbb", "2026-12-09", "planned", &[]);
    meets(&s, "n-cccccc", "2026-12-09", "done", &["Was said"]);
    meets(&s, "n-cccccc", "2026-12-16", "archived", &["Called off"]);
    meets(&s, "n-dddddd", "2026-12-01", "planned", &["All said"]);
    for (path, topic) in [
        ("resources/n-aaaaaa/2026-12-08-n-aaaaaa.md", "- [ ] Talked through"),
        ("resources/n-dddddd/2026-12-01-n-dddddd.md", "- [ ] All said"),
    ] {
        s.write(path, &s.read(path).replace(topic, &topic.replace("[ ]", "[x]")));
    }
    meets(&s, "n-eeeeee", "2026-12-20", "planned", &[]);
    s
}

const PEOPLE: [(&str, bool); 9] = [
    ("Today", false),
    ("Inbox", false),
    ("Goals 0", false),
    ("Projects 0", false),
    ("Areas 0", false),
    ("People 8", true),
    ("Meetings 6", false),
    ("Reviews 0", false),
    ("Other pages 0", false),
];

#[test]
fn ac135a_people_are_those_met_regularly_then_everyone_else_with_the_next_meeting_planned() {
    let s = met();
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    at(&mut client, &web, "lists/people", "You meet regularly");
    assert_eq!(headings(&mut client), json!(["You meet regularly", "Everyone else"]));
    client.lists(
        "You meet regularly",
        &[
            &["Bo Dahl", "Crane crew", "Next 31 December"],
            &["Dag Vik", "Finance"],
            &["Ines Carvalho", "Head of operations", "Next today"],
            &["noor Haddad", "Next today"],
            &["Ravi Menon", "Port integrations"],
        ],
    );
    client.lists("Everyone else", &[&["alma Aalto", "Harbour office"], &["Cy Holm", "Next 20 December"], &["Zoe Ames", "Customs"]]);
    entries_are(&mut client, json!(PEOPLE));
    at(&mut client, &web, "resources/bo.md", "Bo Dahl");
    entries_are(&mut client, json!(PEOPLE));
}

#[test]
fn ac135b_meetings_are_every_one_still_planned_by_date_then_the_regular_ones() {
    let s = met();
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    at(&mut client, &web, "lists/meetings", "Coming");
    assert_eq!(headings(&mut client), json!(["Coming", "Regular meetings"]));
    client.lists(
        "Coming",
        &[
            &["Late ones", "Nothing to talk about yet", "8 days late"],
            &["1:1 with Bo Dahl", "2 topics, 1 carried over from last time", "1 day late"],
            &["harbour weekly", "Nothing to talk about yet", "Today"],
            &["Ended", "Nothing to talk about yet", "20 December"],
            &["1:1 with Bo Dahl", "1 topic", "31 December"],
            &["1:1 with Bo Dahl", "Nothing to talk about yet", "5 January 2027"],
        ],
    );
    client.lists(
        "Regular meetings",
        &[
            &["1:1 with Bo Dahl", "Every week"],
            &["Closed today", "Every three months"],
            &["harbour weekly", "Every two weeks"],
            &["Late ones"],
        ],
    );
    let counted = json!(PEOPLE.map(|(name, _)| (name, name.starts_with("Meetings"))));
    entries_are(&mut client, counted.clone());
    for (path, shows) in
        [("resources/n-aaaaaa.md", "1:1 with Bo Dahl"), ("resources/n-cccccc/2026-12-09-n-cccccc.md", "Was said")]
    {
        at(&mut client, &web, path, shows);
        entries_are(&mut client, counted.clone());
    }
    at(&mut client, &web, "lists/meetings", "Coming");
    press_link(&mut client, "harbour weekly");
    client.until("location.pathname === '/resources/n-bbbbbb/2026-12-09-n-bbbbbb.md'");
}

fn others() -> Sandbox {
    let s = store();
    s.person("pat");
    s.write("resources/vik.md", &resource("port of Vik", "active", "org", &[]));
    s.write("resources/kestrel.md", &resource("Kestrel Legal", "active", "org", &[("summary", "Contracts")]));
    s.write("resources/closed.md", &resource("Closed Org", "archived", "org", &[]));
    s.write("resources/tides.md", &resource("How the tides work", "active", "", &[("summary", "Twice a day")]));
    s.write("resources/books.md", &resource("books to lend", "active", "", &[]));
    s.write("resources/talk.md", &resource("A talk heard", "done", "event", &[]));
    s.write("resources/fair.md", &resource("The boat fair", "planned", "event", &[]));
    s.write("mocs/map.md", &page("Map of harbours", "moc", "active", CREATED, &[]));
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-02 — shipped it"]).replace("Evidence", "Praise kept"));
    s.write("resources/mine.md", &evidence_page(None, &[]).replace("title: Evidence", "title: My own praise"));
    s.write("resources/n-abc124.md", &review_page("2026-12-20", "planned", Some("pat"), CREATED, "").replace("Review", "Judgement"));
    s.write(
        "projects/judged.md",
        &project("Judged as work", &[("tags", "[perf-review]"), ("subject", "[[pat]]"), ("attention", "focus")]),
    );
    s
}

#[test]
fn ac135b_how_often_a_regular_meeting_is_held_is_said_in_words_up_to_ten() {
    let s = store();
    for (at, cadence) in ["1d", "1m", "10d", "14d", "12w"].iter().enumerate() {
        let series = series_page(&format!("Meeting {at}"), &["pat"], "").replace("1w", cadence);
        s.write(&format!("resources/n-aaaaa{at}.md"), &series);
    }
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    at(&mut client, &web, "lists/meetings", "Regular meetings");
    client.lists(
        "Regular meetings",
        &[
            &["Meeting 0", "Every day"],
            &["Meeting 1", "Every month"],
            &["Meeting 2", "Every ten days"],
            &["Meeting 3", "Every 14 days"],
            &["Meeting 4", "Every 12 weeks"],
        ],
    );
}

#[test]
fn ac135c_a_review_or_evidence_kept_as_a_meeting_is_in_neither_list_of_meetings_and_nobody_s_next() {
    let s = store();
    s.series("n-aaaaaa", "Harbour weekly", &["pat"]);
    meets(&s, "n-aaaaaa", "2026-12-16", "planned", &[]);
    s.write(
        "resources/n-aaaaaa/2026-12-10-n-aaaaaa.md",
        &meeting_with("n-aaaaaa", "2026-12-10", "planned", &["Judged"], &[]).replace("[event]", "[event, perf-review]"),
    );
    s.write("resources/n-bbbbbb.md", &series_page("Praise kept", &["pat"], "").replace("[series]", "[series, evidence]"));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    at(&mut client, &web, "lists/meetings", "Coming");
    client.lists("Coming", &[&["Harbour weekly", "Nothing to talk about yet", "16 December"]]);
    client.lists("Regular meetings", &[&["Harbour weekly", "Every week"]]);
    at(&mut client, &web, "lists/people", "You meet regularly");
    client.lists("You meet regularly", &[&["pat", "Next 16 December"]]);
}

#[test]
fn ac135c_other_pages_are_the_open_ones_no_other_list_holds_and_never_a_review_or_evidence() {
    let s = others();
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    at(&mut client, &web, "lists/other", "Organisations");
    assert_eq!(headings(&mut client), json!(["Organisations", "Reference"]));
    client.lists("Organisations", &[&["Kestrel Legal", "Contracts"], &["port of Vik"]]);
    client.lists(
        "Reference",
        &[&["books to lend"], &["How the tides work", "Twice a day"], &["Map of harbours"], &["The boat fair"]],
    );
    let counts = |marked: &str| {
        let names = ["Today", "Inbox", "Goals 0", "Projects 0", "Areas 0", "People 1", "Meetings 0", "Reviews 2", "Other pages 6"];
        Value::from_iter(names.map(|name| json!([name, name == marked])))
    };
    entries_are(&mut client, counts("Other pages 6"));
    for list in ["projects", "people", "meetings", "other"] {
        client.goto(&format!("{}/lists/{list}", web.origin()));
        client.until("document.querySelector('h1') !== null");
        for heard in client.traffic() {
            for told in ["Judge", "judged", "raise", "n-abc12", "mine.md"] {
                assert!(!heard.body.contains(told) || heard.url.contains("/assets/"), "{told:?} is told by {}", heard.url);
            }
        }
    }
    for (path, shows, marked) in [
        ("resources/talk.md", "A talk heard", "Other pages 6"),
        ("resources/vik.md", "port of Vik", "Other pages 6"),
        ("resources/mine.md", "My own praise", "Reviews 2"),
        ("resources/n-abc123.md", "Praise kept", "Reviews 2"),
        ("resources/n-abc124.md", "Review of pat", "Reviews 2"),
        ("projects/judged.md", "Review of pat", "Reviews 2"),
    ] {
        at(&mut client, &web, path, shows);
        entries_are(&mut client, counts(marked));
    }
}

#[test]
fn ac135d_the_three_narrow_down_fold_after_twenty_keep_their_address_and_show_a_change_within_a_moment() {
    let s = met();
    for n in 0..22 {
        s.write(&format!("resources/p{n:02}.md"), &resource(&format!("Person {n:02}"), "active", "person", &[]));
        s.write(&format!("resources/o{n:02}.md"), &resource(&format!("Café {n:02}"), "active", "", &[]));
        s.write(
            &format!("resources/n-f000{n:02}.md"),
            &series_page(&format!("Weekly {n:02}"), &["zoe"], ""),
        );
    }
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    for (entry, address_of, group, more, words, found) in [
        ("People 30", "/lists/people", "Everyone else", "Show 4 more", "person 21", "Person 21"),
        ("Meetings 6", "/lists/meetings", "Regular meetings", "Show 6 more", "WEEKLY 21", "Weekly 21"),
        ("Other pages 22", "/lists/other", "Reference", "Show 2 more", "cafe 21", "Café 21"),
    ] {
        client.follow(entry);
        client.shows(more);
        assert_eq!(address(&mut client), address_of);
        client.reload();
        client.shows(more);
        assert_eq!(client.items(group).len(), 20, "{group}");
        client.click(more);
        client.gone(more);
        assert!(client.items(group).len() > 20, "{group}");
        narrow(&mut client, words);
        client.until(&format!("document.querySelectorAll('main ul[aria-labelledby] a').length === 1 && document.querySelector('main ul[aria-labelledby] a').textContent.includes({})", json!(found)));
        narrow(&mut client, "zebra");
        client.shows("No title here holds those words.");
    }
    at(&mut client, &web, "lists/people", "Zoe Ames");
    client.eval("globalThis.neverReloaded = true");
    s.pinax(&["set", "zoe", "title", "Zoe Berg"]).ok();
    client.shows("Zoe Berg");
    meets(&s, "n-f00000", "2026-12-10", "planned", &[]);
    client.shows("Next 10 December");
    client.follow("Meetings 7");
    client.shows("Weekly 01");
    s.write("resources/n-f00001.md", &series_page("Monthly now", &["zoe"], ""));
    client.shows("Monthly now");
    meets(&s, "n-f00001", "2026-12-11", "planned", &[]);
    client.shows("11 December");
    client.follow("Other pages 22");
    client.shows("Café 01");
    s.write("resources/vik.md", &resource("Port of Vik", "active", "org", &[]));
    client.lists("Organisations", &[&["Port of Vik"]]);
    client.until(&format!("({ENTRIES}).some(([entry]) => entry === 'Other pages 23')"));
    client.until(&format!("({ENTRIES}).some(([entry]) => entry === 'Meetings 8')"));
    assert_eq!(client.eval("globalThis.neverReloaded === true"), true);
}

#[test]
fn ac135d_the_keyboard_reaches_every_row_of_the_three() {
    let s = met();
    s.write("resources/tides.md", &resource("Tides", "active", "", &[]));
    s.write("resources/vik.md", &resource("Vik", "active", "org", &[]));
    let web = s.serve(&[]);
    let mut client = let_in(&s, &web, "light");
    for (path, shows, rows) in
        [("lists/people", "Everyone else", 8), ("lists/meetings", "Regular meetings", 10), ("lists/other", "Reference", 2)]
    {
        at(&mut client, &web, path, shows);
        client.eval("document.querySelector('input[placeholder=\"Narrow down\"]').focus()");
        let links = client.eval("[...document.querySelectorAll('main ul[aria-labelledby] a')].map((at) => at.getAttribute('href'))");
        let mut reached = Vec::new();
        for _ in 0..rows {
            client.press("Tab");
            reached.push(client.eval("document.activeElement.getAttribute('href')"));
        }
        assert_eq!(json!(reached), links, "{path}");
    }
}

#[test]
fn ac135d_no_wcag_violation_in_the_three_in_light_or_dark() {
    let s = met();
    s.write("resources/tides.md", &resource("Tides", "active", "", &[("summary", "Twice a day")]));
    s.write("resources/vik.md", &resource("Vik", "active", "org", &[]));
    let mut client = s.client();
    for scheme in ["light", "dark"] {
        let web = s.serve(&[]);
        opens_the_day(&mut client, &web, scheme);
        for (width, path, shows) in [
            (1440, "lists/people", "Next today"),
            (760, "lists/meetings", "1 day late"),
            (1440, "lists/other", "Organisations"),
        ] {
            client.resize(width, 900);
            at(&mut client, &web, path, shows);
            assert_eq!(client.violations(), json!([]), "{path} at {width} in {scheme}");
            let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
            assert_eq!(client.eval(overflow), 0, "{path} at {width} in {scheme}");
            assert_eq!(client.complaints(), Vec::<String>::new());
        }
    }
}
