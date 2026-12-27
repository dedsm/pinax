use pinax_spec::reading::{SHAPES, breaks_no_rule};
use pinax_spec::waiting::{Part, Reading, at as part_at, focus_where, items, script};
use pinax_spec::walking::step;
use pinax_spec::workload::{build_clean_store, page};
use pinax_spec::{Asking, Client, Sandbox, Serving, evidence_page, meeting_with, review_page, series_page};
use serde_json::{Value, json};

const NOT_IN_THE_TREE: &str =
    "![...document.querySelectorAll('[role=tree]')].some((tree) => tree.innerText.includes('Berth feed'))";

const NOW: &str = "2026-12-09T09:00:00Z";

const CREATED: &str = "2026-12-01";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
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
fn opens(client: &mut Client, web: &Serving<'_>, scheme: &str, size: (u32, u32)) {
    client.open_as(web.address(), scheme, size);
    client.shows("Wednesday 9 December");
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

#[track_caller]
fn entries_are(client: &mut Client, want: Value) {
    client.until(&format!("JSON.stringify({ENTRIES}) === {}", json!(want.to_string())));
}

#[track_caller]
fn tree_is(client: &mut Client, want: &[(u64, &str, Option<bool>)]) {
    let want: Vec<Value> =
        want.iter().map(|(level, title, open)| json!([level, title, open.map(|open| open.to_string())])).collect();
    let want = json!(Value::from(want).to_string());
    client.until(&format!("JSON.stringify(({TREE}).map((row) => row.slice(0, 3))) === {want}"));
}

fn on_the_branch(title: &str) -> Part {
    let title = json!(title);
    focus_where(&format!("document.activeElement?.matches('[role=\"treeitem\"]') && {FOCUSED} === {title}"))
}

#[track_caller]
fn press_in_the_tree(client: &mut Client, title: &str, key: &str) {
    let named = json!(title);
    client.until(&format!(
        "[...document.querySelectorAll('[role=\"treeitem\"]')].some((at) => {{
            const label = document.getElementById(at.getAttribute('aria-labelledby').split(' ')[0]);
            if (label.textContent.trim() !== {named}) return false;
            at.focus();
            return document.activeElement === at;
        }})"
    ));
    client.press_on(&on_the_branch(title), key);
}

#[track_caller]
fn unfold(client: &mut Client, title: &str) {
    press_in_the_tree(client, title, "ArrowRight");
}

#[track_caller]
fn fold(client: &mut Client, title: &str) {
    press_in_the_tree(client, title, "ArrowLeft");
}

fn headings() -> Reading<Value> {
    script(
        "[...document.querySelectorAll('main h2')].filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())",
    )
}

#[track_caller]
fn holds_rows(client: &mut Client, list: &str, count: usize) {
    client.has(items(list).map(|rows| rows.len()), count);
}

const NARROW: &str = "input[placeholder=\"Narrow down\"]";

#[track_caller]
fn selects_the_box(client: &mut Client) {
    client.until(&format!(
        "[...document.querySelectorAll('{NARROW}')].some((at) => at.checkVisibility() && (at.select(), document.activeElement === at))"
    ));
}

#[track_caller]
fn narrow(client: &mut Client, words: &str) {
    selects_the_box(client);
    client.press_on(&part_at(NARROW), "Delete");
    client.type_on(&part_at(NARROW), words);
}

#[track_caller]
fn press_link(client: &mut Client, title: &str) {
    let title = json!(title);
    client.until(&format!(
        "(() => {{
            const at = [...document.querySelectorAll('main a')].find((at) => at.checkVisibility() && at.textContent.startsWith({title}));
            at?.click();
            return !!at;
        }})()"
    ));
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

const OVER_THE_PAGE: &str = "document.querySelector('[role=\"dialog\"] [aria-label=\"Lists\"]') !== null";

const BESIDE_THE_PAGE: &str = "[...document.querySelectorAll('[aria-label=\"Lists\"]')].some((at) => at.checkVisibility() && !at.closest('[role=\"dialog\"]'))";

#[track_caller]
fn toggle(client: &mut Client) {
    client.until("!!document.evaluate('//button[@aria-labelledby=//*[normalize-space()=\"Side bar\"]/@id or @aria-label=\"Side bar\"]', document, null, 9, null).singleNodeValue");
    client.does("document.evaluate('//button[@aria-labelledby=//*[normalize-space()=\"Side bar\"]/@id or @aria-label=\"Side bar\"]', document, null, 9, null).singleNodeValue.click()");
}

fn resource(title: &str, status: &str, tag: &str, fields: &[(&str, &str)]) -> String {
    let tags = format!("[{tag}]");
    let fields: Vec<(&str, &str)> =
        fields.iter().copied().chain((!tag.is_empty()).then_some(("tags", tags.as_str()))).collect();
    page(title, "resource", status, CREATED, &fields)
}

fn meets(s: &Sandbox, sid: &str, date: &str, status: &str, topics: &[&str]) {
    s.write(&format!("resources/{sid}/{date}-{sid}.md"), &meeting_with(sid, date, status, topics, &[]));
}

fn meet(s: &Sandbox) {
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
    s.write("resources/left.md", &resource("Gone Person", "archived", "person", &[]));
    s.write("resources/n-aaaaaa.md", &series_page("1:1 with Bo Dahl", &["bo"], ""));
    s.write("resources/n-bbbbbb.md", &series_page("harbour weekly", &["ines", "noor"], "").replace("1w", "2w"));
    s.write("resources/n-cccccc.md", &series_page("Closed today", &["ravi"], "").replace("1w", "3m"));
    s.write("resources/n-dddddd.md", &series_page("Late ones", &["dag"], "").replace("cadence: 1w\n", ""));
    s.write("resources/n-eeeeee.md", &series_page("Ended", &["cy"], "").replace("status: active", "status: archived"));
    meets(
        s,
        "n-aaaaaa",
        "2026-12-08",
        "planned",
        &["Rota", "↩ 2026-12-01#abc123 — Budget", "~~Dropped~~", "Talked through"],
    );
    meets(s, "n-aaaaaa", "2026-12-31", "planned", &["Only one"]);
    meets(s, "n-aaaaaa", "2027-01-05", "planned", &[]);
    meets(s, "n-bbbbbb", "2026-12-09", "planned", &[]);
    meets(s, "n-cccccc", "2026-12-09", "done", &["Was said"]);
    meets(s, "n-cccccc", "2026-12-16", "archived", &["Called off"]);
    meets(s, "n-dddddd", "2026-12-01", "planned", &["All said"]);
    for (path, topic) in [
        ("resources/n-aaaaaa/2026-12-08-n-aaaaaa.md", "- [ ] Talked through"),
        ("resources/n-dddddd/2026-12-01-n-dddddd.md", "- [ ] All said"),
    ] {
        s.write(path, &s.read(path).replace(topic, &topic.replace("[ ]", "[x]")));
    }
    meets(s, "n-eeeeee", "2026-12-20", "planned", &[]);
}

fn every_list() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("every list", build_every_list);
    s
}

fn build_every_list(s: &Sandbox) {
    build_clean_store(s);
    s.write("projects/quiet.md", &page("Old handbook", "project", "active", "2026-11-01", &[]));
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
    meet(s);
    s.write("resources/tides.md", &resource("Tides", "active", "", &[("summary", "Twice a day")]));
    s.write("resources/vik.md", &resource("Vik", "active", "org", &[]));
    s.commit_on("2026-12-08", "the rest");
}

fn uncounted(marked: &str) -> Value {
    let names = [
        "Today",
        "What changed",
        "Inbox",
        "Goals",
        "Projects",
        "Tasks",
        "Areas",
        "People",
        "Meetings",
        "Reviews",
        "Other pages",
    ];
    names.iter().map(|name| json!([name, *name == marked])).collect()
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
    s.write(
        "resources/n-abc123.md",
        &evidence_page(Some("pat"), &["- 2026-12-02 — shipped it"]).replace("Evidence", "Praise kept"),
    );
    s.write("resources/mine.md", &evidence_page(None, &[]).replace("title: Evidence", "title: My own praise"));
    s.write(
        "resources/n-abc124.md",
        &review_page("2026-12-20", "planned", Some("pat"), CREATED, "").replace("Review", "Judgement"),
    );
    s.write(
        "projects/judged.md",
        &project("Judged as work", &[("tags", "[perf-review]"), ("subject", "[[pat]]"), ("attention", "focus")]),
    );
    s
}

const EVERYTHING_KEPT: &str = "indexedDB.databases().then((databases) => JSON.stringify([localStorage, sessionStorage, document.cookie, history.state, databases, caches ? [] : []]))";

const PANEL: &str = "(() => {
    const panel = document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect();
    const top = document.querySelector('header').getBoundingClientRect();
    return panel.top >= top.bottom - 1 && panel.bottom <= innerHeight + 1;
})()";

#[test]
fn ac134a_ac134b_the_side_bar_marks_the_open_list_and_your_work_unfolds_to_the_open_page() {
    let s = worked();
    s.write("resources/note.md", &page("A plain note", "resource", "active", CREATED, &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let side = |marked: &str| {
        let names = [
            "Today",
            "Inbox",
            "Goals 3",
            "Projects 9",
            "Tasks 0",
            "Areas 1",
            "People 0",
            "Meetings 0",
            "Reviews 0",
            "Other pages 1",
        ];
        Value::from_iter(names.map(|name| json!([name, name == marked])))
    };
    let port = [
        (1, "Cut port delays", Some(true)),
        (2, "Berth feed", None),
        (2, "Night plan", Some(false)),
        (2, "Rest better", Some(true)),
        (3, "Deep focus", None),
        (2, "Route planner", None),
        (1, "Quiet nights", Some(false)),
    ];

    step(client, "the day, with the lists that exist and the open work", |client| {
        opens(client, &web, "light", (1440, 900));
        client.shows("Your work");
        entries_are(client, side("Today"));
        tree_is(client, &[&port[..], &[(1, "Under no goal", Some(false))]].concat());
    });
    step(client, "each list is marked while it is open", |client| {
        for (entry, shows) in [("Goals 3", "This quarter"), ("Projects 9", "In focus"), ("Areas 1", "All areas")] {
            client.follow(entry);
            client.shows(shows);
            entries_are(client, side(entry));
        }
    });
    step(client, "a page the tree does not hold marks its list", |client| {
        press_link(client, "House");
        client.until("location.pathname === '/areas/house.md'");
        entries_are(client, side("Areas 1"));
    });
    step(client, "so does a finished page", |client| {
        at(client, &web, "goals/won.md", "Won already");
        entries_are(client, side("Goals 3"));
        at(client, &web, "projects/ship.md", "Ship it");
        entries_are(client, side("Projects 9"));
    });
    step(client, "a path with no page keeps the side bar, and a page the tree holds is marked there alone", |client| {
        at(client, &web, "projects/none.md", "here is no page here");
        client.has(script(ENTRIES).map(|entries| entries.as_array().map(Vec::len)), Some(10));
        at(client, &web, "projects/route.md", "Route planner");
        entries_are(client, side(""));
        client.until(&format!(
            "JSON.stringify(({TREE}).filter((row) => row[3]).map((row) => row[1])) === '[\"Route planner\"]'"
        ));
    });
    step(client, "the tree is unfolded down to the open page", |client| {
        client.follow("Projects 9");
        client.shows("In focus");
        press_link(client, "Loop two");
        client.until("location.pathname === '/projects/loop-b.md'");
        client.offers("heading", "Loop two");
        let loops = [
            (1, "Under no goal", Some(true)),
            (2, "Loop one", Some(true)),
            (3, "Loop two", None),
            (2, "Office lease", None),
        ];
        tree_is(client, &[&port[..], &loops].concat());
    });
    step(client, "a branch is unfolded, and a click opens the page", |client| {
        unfold(client, "Night plan");
        client.shows("Held work");
        client.does(
            "[...document.querySelectorAll('[role=\"treeitem\"]')].find((at) => at.textContent.includes('Berth feed') && at.getAttribute('aria-level') === '2').querySelector('[id$=content], [id]').click()",
        );
        client.until("location.pathname === '/projects/feed.md'");
    });
}

const FOCUSED: &str =
    "document.getElementById(document.activeElement.getAttribute('aria-labelledby').split(' ')[0]).textContent.trim()";

#[track_caller]
fn tab_reaches_every_row(client: &mut Client, count: usize) {
    let rows = client.waits_for(
        "[...document.querySelectorAll('main ul[aria-labelledby] a')].filter((at) => at.checkVisibility()).map((at) => at.getAttribute('href'))",
        &format!("{count} rows"),
        |rows| rows.as_array().map(Vec::len) == Some(count),
    );
    selects_the_box(client);
    let mut reached = Vec::new();
    #[expect(clippy::disallowed_methods, reason = "a walk of the keyboard: Tab goes from wherever the focus is")]
    while reached.len() < count {
        client.press("Tab");
        let at = client
            .eval("[document.activeElement.closest('main') !== null, document.activeElement.getAttribute('href')]");
        assert_eq!(at[0], true, "Tab left the list past {reached:?}");
        reached.extend(at[1].is_string().then(|| at[1].clone()));
    }
    assert_eq!(json!(reached), rows);
}

#[test]
fn ac134g_ac134h_ac135d_the_keyboard_reaches_every_row_and_a_narrow_window_tucks_the_side_bar_away() {
    let s = worked();
    meet(&s);
    s.write("resources/tides.md", &resource("Tides", "active", "", &[]));
    s.write("resources/vik.md", &resource("Vik", "active", "org", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the arrow keys move in the tree and fold it", |client| {
        opens(client, &web, "light", (1440, 900));
        client.until("document.querySelector('[role=\"treeitem\"]') !== null");
        client.does("document.querySelector('[role=\"treeitem\"]').focus()");
        client.has(FOCUSED, "Cut port delays");
        client.press_on(&on_the_branch("Cut port delays"), "ArrowDown");
        client.has(FOCUSED, "Berth feed");
        client.press_on(&on_the_branch("Berth feed"), "ArrowUp");
        client.has(FOCUSED, "Cut port delays");
        client.press_on(&on_the_branch("Cut port delays"), "ArrowLeft");
        client.until(NOT_IN_THE_TREE);
        client.press_on(&on_the_branch("Cut port delays"), "ArrowRight");
        client.until(&format!("!({NOT_IN_THE_TREE})"));
    });
    step(client, "Enter opens a page, and the focus stays in the tree", |client| {
        for from in ["Cut port delays", "Berth feed", "Night plan"] {
            client.press_on(&on_the_branch(from), "ArrowDown");
        }
        client.has(FOCUSED, "Rest better");
        client.press_on(&on_the_branch("Rest better"), "Enter");
        client.until("location.pathname === '/goals/rest.md'");
        client.offers("heading", "Rest better");
        client.until("document.activeElement.getAttribute('role') === 'treeitem'");
        let stops = "[...document.querySelectorAll('[role=\"treeitem\"]')].filter((at) => at.tabIndex === 0).length";
        client.has(stops, 1);
    });
    step(client, "Tab reaches every row of a list", |client| {
        client.follow("Projects 9");
        client.offers("heading", "Projects");
        tab_reaches_every_row(client, 9);
    });
    step(client, "and of the people, the meetings and the other pages", |client| {
        for (entry, heading, rows) in
            [("People 8", "People", 8), ("Meetings 6", "Meetings", 10), ("Other pages 2", "Other pages", 2)]
        {
            client.follow(entry);
            client.offers("heading", heading);
            tab_reaches_every_row(client, rows);
        }
    });
    step(client, "under 1280 pixels the side bar is tucked away", |client| {
        client.resize(1279, 900);
        client.until(&format!("!({BESIDE_THE_PAGE})"));
        client.offers("button", "Side bar");
        client.has(OVER_THE_PAGE, false);
    });
    step(client, "its button opens it over the page, and a list opened from it shuts it", |client| {
        toggle(client);
        client.until(OVER_THE_PAGE);
        client.follow("Projects 9");
        client.until("location.pathname === '/lists/projects'");
        client.until(&format!("!({OVER_THE_PAGE})"));
    });
    step(client, "at 1280 pixels it stands beside the page", |client| {
        client.resize(1280, 900);
        client.until(BESIDE_THE_PAGE);
    });
    step(client, "opened over a page and left, it stays shut on Back", |client| {
        client.resize(1000, 900);
        at(client, &web, "", "Wednesday 9 December");
        client.until(&format!("!({BESIDE_THE_PAGE})"));
        toggle(client);
        client.until(OVER_THE_PAGE);
        client.follow("Today");
        client.until(&format!("!({OVER_THE_PAGE})"));
        toggle(client);
        client.until(OVER_THE_PAGE);
        client.follow("Projects 9");
        client.until("location.pathname === '/lists/projects'");
        client.back();
        client.shows("Wednesday 9 December");
        client.has(OVER_THE_PAGE, false);
    });
}

#[track_caller]
fn keeps_no_name(client: &mut Client, js: &str) {
    #[expect(
        clippy::disallowed_methods,
        reason = "each caller waited for a screen made of what is kept, so it is kept by now"
    )]
    let kept = client.eval(js).as_str().expect("text").to_owned();
    for held in ["Office", "lease", "Loop", "loop-", "port", "Cut", "projects", "goals"] {
        assert!(!kept.contains(held), "{held:?} is kept: {kept}");
    }
}

#[test]
fn ac134g_what_is_shown_and_unfolded_is_remembered_by_neutral_id_with_no_title_or_path() {
    let s = worked();
    let first = s.serve(&[]);
    let second = s.serve(&[]);
    let client = &mut s.client();

    step(client, "what was folded and unfolded is so after a reload", |client| {
        opens(client, &first, "light", (1440, 900));
        unfold(client, "Under no goal");
        unfold(client, "Loop one");
        client.shows("Loop two");
        fold(client, "Cut port delays");
        client.until(NOT_IN_THE_TREE);
        client.reload();
        client.shows("Loop two");
        client.has(script(TREE).map(|rows| rows.as_array().map(Vec::len)), Some(6));
    });
    step(client, "the browser keeps no title and no path of it", |client| {
        client
            .waits_for("document.cookie.length", "something remembered between visits", |kept| kept.as_u64() > Some(0));
        keeps_no_name(client, EVERYTHING_KEPT);
    });
    step(client, "a side bar put away stays away after a reload, until it is asked for", |client| {
        toggle(client);
        client.until(&format!("!({BESIDE_THE_PAGE})"));
        client.reload();
        client.shows("Wednesday 9 December");
        client.offers("button", "Side bar");
        client.has(BESIDE_THE_PAGE, false);
        toggle(client);
        client.until(BESIDE_THE_PAGE);
    });
    step(client, "and at the next run, on another port", |client| {
        toggle(client);
        client.until(&format!("!({BESIDE_THE_PAGE})"));
        assert_ne!(first.port(), second.port());
        client.goto(second.address());
        client.shows("Wednesday 9 December");
        client.offers("button", "Side bar");
        client.has(BESIDE_THE_PAGE, false);
    });
    step(client, "where what was folded is still folded", |client| {
        toggle(client);
        client.until(BESIDE_THE_PAGE);
        client.shows("Loop two");
        client.shows("Under no goal");
        client.has(NOT_IN_THE_TREE, true);
        keeps_no_name(client, "document.cookie");
    });
}

#[test]
fn ac134g_beside_an_open_session_the_side_bar_is_tucked_away_and_the_session_stays_in_view() {
    let s = Sandbox::new().at(NOW).with_hc();
    s.clean_store();
    let body: String = (0..80).map(|n| format!("Line {n}\n\n")).collect();
    s.write("projects/x.md", &(project("Route planner", &[]) + &body));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "with no session the side bar stands beside the page", |client| {
        opens(client, &web, "light", (1900, 1000));
        press_in_the_tree(client, "Under no goal", "ArrowRight");
        press_in_the_tree(client, "Route planner", "Enter");
        client.shows("Start a session");
        client.until(BESIDE_THE_PAGE);
    });
    step(client, "beside a session it is tucked away at any width", |client| {
        client.choose("button", "Start a session");
        client.shows("Same session in a terminal:");
        client.until(&format!("!({BESIDE_THE_PAGE})"));
    });
    step(client, "the session stands between the top bar and the window's foot, wherever the page is", |client| {
        client.resize(1440, 700);
        client.until(PANEL);
        client.does("scrollTo(0, 400)");
        client.until("scrollY === 400");
        client.until(PANEL);
    });
    step(client, "the side bar opens over the page", |client| {
        toggle(client);
        client.until(OVER_THE_PAGE);
    });
}

#[test]
fn ac134c_ac134h_ac135a_ac135b_ac135d_each_list_is_drawn_in_its_groups_and_reads_in_light_and_in_dark() {
    let s = every_list();
    let (day, night) = (s.serve(&[]), s.serve(&[]));
    let client = &mut s.client();
    let drawn = |client: &mut Client, entry: &str, groups: &[&str]| {
        client.follow(entry);
        client.until(&format!("({ENTRIES}).some(([entry, marked]) => marked && entry === {entry:?})"));
        client.shows(groups[0]);
        client.has(headings(), json!(groups));
    };
    let looked_at = |client: &mut Client, scheme: &str, width: u32, path: &str, shows: &str| {
        client.resize(width, 900);
        let web = if scheme == "light" { &day } else { &night };
        at(client, web, path, shows);
        breaks_no_rule(client, path, (scheme, width));
    };
    let [(light, wide), (dark, narrow)] = SHAPES;

    step(client, "projects, in light", |client| {
        opens(client, &day, light, (wide, 900));
        drawn(client, "Projects 14", &["In focus", "Active", "Blocked", "Not started"]);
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
        breaks_no_rule(client, "projects", SHAPES[0]);
    });
    step(client, "goals, in light", |client| {
        drawn(client, "Goals 5", &["This quarter", "This half", "This year"]);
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
        breaks_no_rule(client, "goals", SHAPES[0]);
    });
    step(client, "areas, in light", |client| {
        drawn(client, "Areas 2", &["All areas"]);
        client.lists("All areas", &[&["House", "The house through the year", "5 open"], &["Writing", "1 open"]]);
        breaks_no_rule(client, "areas", SHAPES[0]);
    });
    step(client, "people, in light", |client| {
        drawn(client, "People 8", &["You meet regularly", "Everyone else"]);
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
        client.lists(
            "Everyone else",
            &[&["alma Aalto", "Harbour office"], &["Cy Holm", "Next 20 December"], &["Zoe Ames", "Customs"]],
        );
        breaks_no_rule(client, "people", SHAPES[0]);
    });
    step(client, "other pages, in light", |client| {
        drawn(client, "Other pages 2", &["Organisations", "Reference"]);
        client.lists("Organisations", &[&["Vik"]]);
        client.lists("Reference", &[&["Tides", "Twice a day"]]);
        breaks_no_rule(client, "other pages", SHAPES[0]);
    });
    step(client, "meetings, in light", |client| {
        drawn(client, "Meetings 6", &["Coming", "Regular meetings"]);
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
        client.resize(narrow, 900);
        client.until(&format!("!({BESIDE_THE_PAGE})"));
        breaks_no_rule(client, "meetings", (light, narrow));
    });
    step(client, "the side bar over the page, in light", |client| {
        toggle(client);
        client.until(OVER_THE_PAGE);
        assert_eq!(client.violations(), json!([]));
    });
    step(client, "goals and areas, in dark", |client| {
        opens(client, &night, dark, (wide, 900));
        looked_at(client, dark, wide, "lists/goals", "This quarter");
        looked_at(client, dark, wide, "lists/areas", "All areas");
    });
    step(client, "people and other pages, in dark", |client| {
        looked_at(client, dark, wide, "lists/people", "Next today");
        looked_at(client, dark, wide, "lists/other", "Organisations");
    });
    step(client, "projects and meetings, in dark", |client| {
        looked_at(client, dark, narrow, "lists/projects", "In focus");
        looked_at(client, dark, narrow, "lists/meetings", "1 day late");
    });
    step(client, "the side bar over the page, in dark", |client| {
        toggle(client);
        client.until(OVER_THE_PAGE);
        assert_eq!(client.violations(), json!([]));
    });
}

#[test]
fn ac134d_ac134e_a_list_narrows_keeps_its_address_and_comes_back_as_it_was_left() {
    let s = store();
    for n in 0..30 {
        s.write(&format!("projects/p{n:02}.md"), &project(&format!("Going {n:02}"), &[]));
    }
    s.write("projects/yard.md", &project("Open the yard", &[("due", "2026-12-12")]));
    s.write("projects/cafe.md", &project("Café opening hours", &[("due", "2026-12-20")]));
    s.write("projects/other.md", &project("Berth feed", &[("next", "open the gate")]));
    s.write("goals/g.md", &goal("Keep the café open", &[]));
    s.write("lists/books.md", "# Books\n\nTo read in winter.\n");
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "a list has an address that opens it, reloaded too", |client| {
        opens(client, &web, "light", (1440, 500));
        client.follow("Projects 33");
        client.shows("Show 13 more");
        client.has("location.pathname", "/lists/projects");
        client.reload();
        client.shows("Show 13 more");
        client.has("location.pathname", "/lists/projects");
        holds_rows(client, "Active", 20);
    });
    step(client, "the box narrows to the titles that hold the words, case and accents aside", |client| {
        narrow(client, "OPEN");
        client.lists("Active", &[&["Open the yard", "Due 12 December"], &["Café opening hours", "Due 20 December"]]);
        narrow(client, "cafe hours");
        client.lists("Active", &[&["Café opening hours", "Due 20 December"]]);
        narrow(client, "going 29");
        client.lists("Active", &[&["Going 29"]]);
        narrow(client, "zebra");
        client.shows("No title here holds those words.");
        client.has(headings(), json!([]));
        narrow(client, "yärd");
        client.lists("Active", &[&["Open the yard", "Due 12 December"]]);
        narrow(client, "");
        client.shows("Show 13 more");
    });
    step(client, "Back from a page returns to the list where it was left, all of it shown", |client| {
        client.click("Show 13 more");
        client.gone("Show 13 more");
        client.does("scrollTo(0, 300)");
        press_link(client, "Going 12");
        client.until("location.pathname === '/projects/p12.md'");
        client.shows("Going 12");
        client.back();
        client.until("location.pathname === '/lists/projects' && scrollY === 300");
        holds_rows(client, "Active", 33);
    });
    step(client, "and Back from the day", |client| {
        client.follow("Today");
        client.shows("Wednesday 9 December");
        client.back();
        client.until("location.pathname === '/lists/projects'");
        holds_rows(client, "Active", 33);
    });
    step(client, "what it was narrowed to comes back too", |client| {
        narrow(client, "Going 1");
        holds_rows(client, "Active", 12);
        press_link(client, "Going 12");
        client.until("location.pathname === '/projects/p12.md'");
        client.back();
        client.until("location.pathname === '/lists/projects'");
        holds_rows(client, "Active", 12);
    });
    step(client, "another list narrows the same way", |client| {
        client.follow("Goals 1");
        client.shows("This quarter");
        narrow(client, "CAFE");
        client.lists("This quarter", &[&["Keep the café open"]]);
        narrow(client, "yard");
        client.shows("No title here holds those words.");
    });
    step(client, "a list there is none of, a stray percent, and a page in a folder named lists", |client| {
        at(client, &web, "lists/nothing", "here is no page here");
        at(client, &web, "raw/100%.md", "here is no page here");
        at(client, &web, "lists/books.md", "To read in winter.");
    });
}

#[test]
fn ac134f_ac135d_people_meetings_and_other_pages_fold_and_narrow_and_every_list_shows_a_change_with_no_reload() {
    let s = store();
    meet(&s);
    for n in 0..22 {
        s.write(&format!("resources/p{n:02}.md"), &resource(&format!("Person {n:02}"), "active", "person", &[]));
        s.write(&format!("resources/o{n:02}.md"), &resource(&format!("Café {n:02}"), "active", "", &[]));
        s.write(&format!("resources/n-f000{n:02}.md"), &series_page(&format!("Weekly {n:02}"), &["zoe"], ""));
    }
    s.write("goals/port.md", &goal("Cut delays", &[]));
    s.write("projects/first.md", &project("First one", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let folds = |client: &mut Client,
                 (entry, address_of, group, more, words, found): (&str, &str, &str, &str, &str, &str)| {
        client.follow(entry);
        client.shows(more);
        client.has("location.pathname", address_of);
        client.reload();
        client.shows(more);
        holds_rows(client, group, 20);
        client.click(more);
        client.gone(more);
        client.waits_for(items(group), "more than twenty", |rows| rows.len() > 20);
        narrow(client, words);
        client.until(&format!("document.querySelectorAll('main ul[aria-labelledby] a').length === 1 && document.querySelector('main ul[aria-labelledby] a').textContent.includes({})", json!(found)));
        narrow(client, "zebra");
        client.shows("No title here holds those words.");
    };
    let side = |client: &mut Client, goals: usize, projects: usize| {
        let entries = [
            ("Today".to_owned(), false),
            ("Inbox".to_owned(), false),
            (format!("Goals {goals}"), false),
            (format!("Projects {projects}"), true),
            ("Tasks 0".to_owned(), false),
            ("Areas 0".to_owned(), false),
            ("People 30".to_owned(), false),
            ("Meetings 8".to_owned(), false),
            ("Reviews 0".to_owned(), false),
            ("Other pages 23".to_owned(), false),
        ];
        entries_are(client, json!(entries));
    };

    step(client, "people fold after twenty and narrow", |client| {
        opens(client, &web, "light", (1440, 900));
        folds(client, ("People 30", "/lists/people", "Everyone else", "Show 4 more", "person 21", "Person 21"));
    });
    step(client, "so do meetings", |client| {
        folds(client, ("Meetings 6", "/lists/meetings", "Regular meetings", "Show 6 more", "WEEKLY 21", "Weekly 21"));
    });
    step(client, "and other pages", |client| {
        folds(client, ("Other pages 22", "/lists/other", "Reference", "Show 2 more", "cafe 21", "Café 21"));
    });
    step(client, "a person renamed and a meeting planned show in the people", |client| {
        client.does("globalThis.neverReloaded = true");
        client.follow("People 30");
        client.shows("Zoe Ames");
        s.pinax(&["set", "zoe", "title", "Zoe Berg"]).ok();
        client.shows("Zoe Berg");
        meets(&s, "n-f00000", "2026-12-10", "planned", &[]);
        client.shows("Next 10 December");
    });
    step(client, "a regular meeting renamed and one planned show in the meetings", |client| {
        client.follow("Meetings 7");
        client.shows("Weekly 01");
        s.write("resources/n-f00001.md", &series_page("Monthly now", &["zoe"], ""));
        client.shows("Monthly now");
        meets(&s, "n-f00001", "2026-12-11", "planned", &[]);
        client.shows("11 December");
    });
    step(client, "a planned meeting opens its own page", |client| {
        press_link(client, "harbour weekly");
        client.until("location.pathname === '/resources/n-bbbbbb/2026-12-09-n-bbbbbb.md'");
    });
    step(client, "a new organisation shows in the other pages, and in their count", |client| {
        client.follow("Other pages 22");
        client.shows("Café 01");
        s.write("resources/vik.md", &resource("Port of Vik", "active", "org", &[]));
        client.lists("Organisations", &[&["Port of Vik"]]);
        client.until(&format!("({ENTRIES}).some(([entry]) => entry === 'Other pages 23')"));
        client.until(&format!("({ENTRIES}).some(([entry]) => entry === 'Meetings 8')"));
    });
    step(client, "a project made shows in its list, in the side bar and in the tree", |client| {
        client.follow("Projects 1");
        client.lists("Active", &[&["First one"]]);
        s.write("projects/second.md", &project("Second one", &[("attention", "focus"), ("parent", "[[port]]")]));
        client.lists("In focus", &[&["Second one", "Under Cut delays"]]);
        side(client, 1, 2);
        tree_is(client, &[(1, "Cut delays", Some(true)), (2, "Second one", None), (1, "Under no goal", Some(false))]);
    });
    step(client, "one finished leaves them", |client| {
        s.pinax(&["done", "second"]).ok();
        client.gone("Second one");
        side(client, 1, 1);
    });
    step(client, "one renamed and moved is where it goes", |client| {
        s.pinax(&["mv", "first", "projects/renamed"]).ok();
        s.write("projects/renamed.md", &project("Renamed one", &[]));
        client.lists("Active", &[&["Renamed one"]]);
        s.write("projects/renamed.md", &project("Renamed one", &[("parent", "[[port]]")]));
        client.lists("Active", &[&["Renamed one", "Under Cut delays"]]);
        unfold(client, "Cut delays");
        tree_is(client, &[(1, "Cut delays", Some(true)), (2, "Renamed one", None)]);
        client.has("globalThis.neverReloaded === true", true);
    });
}

#[test]
fn ac134f_a_locked_store_shows_neither_titles_nor_counts() {
    let s = Sandbox::new().at(NOW);
    let origin = s.root().join("origin");
    s.crypt_store_at(&origin);
    std::fs::write(origin.join("projects/secret.md"), project("Secret project", &[])).expect("a page written");
    s.commit_all_at(&origin, "projects: 1 file");
    let (from, to) = (origin.to_str().expect("UTF-8").to_owned(), s.store());
    s.git_in(s.root(), &["clone", "-q", &from, to.to_str().expect("UTF-8")]).set_up();
    s.install_hooks();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let nothing_is_told = |client: &mut Client, marked: &str| {
        entries_are(client, uncounted(marked));
        client.has(TREE, json!([]));
        #[expect(
            clippy::disallowed_methods,
            reason = "the locked page and its side bar are there, which a title would have come with"
        )]
        let text = client.text();
        assert!(!text.contains("Secret"), "{text}");
    };
    let nothing_is_sent = |client: &mut Client| {
        assert!(!client.traffic().iter().any(|heard| heard.body.contains("Secret") || heard.body.contains("GITCRYPT")));
    };

    step(client, "a store never unlocked here shows neither", |client| {
        client.open_as(web.address(), "light", (1440, 900));
        client.shows("Your store is locked");
        nothing_is_told(client, "Today");
        nothing_is_sent(client);
    });
    step(client, "nor does a list loaded there", |client| {
        at(client, &web, "lists/projects", "Your store is locked");
        nothing_is_told(client, "Projects");
        nothing_is_sent(client);
    });
    step(client, "a store locked while a list is open takes the counts and the titles away", |client| {
        let key = s.origin_key();
        s.pinax(&["encrypt", "--unlock", "--key-file", key.to_str().expect("UTF-8")]).ok();
        client.reload();
        client.shows("Secret project");
        client.until(&format!("({ENTRIES}).some(([entry]) => /^Projects [1-9]/.test(entry))"));
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        client.gone("Secret project");
        nothing_is_told(client, "Projects");
    });
}

fn listed(app: &mut Asking, list: &str) -> Value {
    let answer = app.get(&format!("/api/list?of={list}"));
    let words = |row: &Value| -> Vec<Value> {
        let held = [&row["title"], &row["blocked"], &row["line"], &row["at"]["said"]];
        held.into_iter().filter(|word| !word.is_null()).cloned().collect()
    };
    let groups = answer["list"]["groups"].as_array().unwrap_or_else(|| panic!("no list of {list}: {answer}"));
    groups
        .iter()
        .map(|group| {
            json!([group["name"], group["rows"].as_array().expect("its rows").iter().map(words).collect::<Vec<_>>()])
        })
        .collect()
}

fn counts(app: &mut Asking) -> Value {
    let side = app.get("/api/side");
    side["lists"].as_array().expect("the lists").iter().map(|entry| json!([entry["name"], entry["count"]])).collect()
}

#[test]
fn ac134c_ac135a_ac135b_the_server_words_groups_and_orders_the_lists_and_says_which_holds_a_page() {
    let s = every_list();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let focus = json!([
        "In focus",
        [["Route planner", "Next: decide the solver", "Due 20 December"], ["Stuck focus"], ["Wanted focus"]]
    ]);
    let projects = listed(app, "projects");
    assert_eq!(projects[0], focus);
    assert_eq!(projects[1][1][0], json!(["Customs pilot", "Next: get it signed", "5 days late"]));
    assert_eq!(projects[1][1][5], json!(["Old handbook", "Quiet for 38 days"]));
    let every = [
        ("Goals", 5),
        ("Projects", 14),
        ("Tasks", 0),
        ("Areas", 2),
        ("People", 8),
        ("Meetings", 6),
        ("Reviews", 0),
        ("Other pages", 2),
    ];
    assert_eq!(counts(app), json!(every));
    for (path, list) in [
        ("resources/bo.md", "people"),
        ("resources/n-aaaaaa.md", "meetings"),
        ("resources/n-cccccc/2026-12-09-n-cccccc.md", "meetings"),
        ("resources/tides.md", "other"),
        ("areas/house.md", "areas"),
        ("projects/done.md", "projects"),
        ("goals/delays.md", "goals"),
    ] {
        assert_eq!(app.page(path)["page"]["list"], list, "{path}");
    }
}

#[test]
fn ac135b_ac135c_how_often_is_said_in_words_and_a_review_kept_as_a_meeting_is_in_neither_list() {
    let s = store();
    for (at, cadence) in ["1d", "1m", "10d", "14d", "12w"].iter().enumerate() {
        let series = series_page(&format!("Meeting {at}"), &["pat"], "").replace("1w", cadence);
        s.write(&format!("resources/n-aaaaa{at}.md"), &series);
    }
    s.series("n-aaaaaa", "Harbour weekly", &["pat"]);
    meets(&s, "n-aaaaaa", "2026-12-16", "planned", &[]);
    s.write(
        "resources/n-aaaaaa/2026-12-10-n-aaaaaa.md",
        &meeting_with("n-aaaaaa", "2026-12-10", "planned", &["Judged"], &[]).replace("[event]", "[event, perf-review]"),
    );
    s.write(
        "resources/n-bbbbbb.md",
        &series_page("Praise kept", &["pat"], "").replace("[series]", "[series, evidence]"),
    );
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let meetings = json!([
        ["Coming", [["Harbour weekly", "Nothing to talk about yet", "16 December"]]],
        [
            "Regular meetings",
            [
                ["Harbour weekly", "Every week"],
                ["Meeting 0", "Every day"],
                ["Meeting 1", "Every month"],
                ["Meeting 2", "Every ten days"],
                ["Meeting 3", "Every 14 days"],
                ["Meeting 4", "Every 12 weeks"]
            ]
        ]
    ]);
    assert_eq!(listed(app, "meetings"), meetings);
    assert_eq!(listed(app, "people"), json!([["You meet regularly", [["pat", "Next 16 December"]]]]));
}

#[test]
fn ac135c_other_pages_are_the_open_ones_no_other_list_holds_and_never_a_review_or_evidence() {
    let s = others();
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let other = json!([
        ["Organisations", [["Kestrel Legal", "Contracts"], ["port of Vik"]]],
        [
            "Reference",
            [["books to lend"], ["How the tides work", "Twice a day"], ["Map of harbours"], ["The boat fair"]]
        ]
    ]);
    assert_eq!(listed(app, "other"), other);
    let every = [
        ("Goals", 0),
        ("Projects", 0),
        ("Tasks", 0),
        ("Areas", 0),
        ("People", 1),
        ("Meetings", 0),
        ("Reviews", 2),
        ("Other pages", 6),
    ];
    assert_eq!(counts(app), json!(every));
    let lists = ["projects", "people", "meetings", "other"].map(|list| format!("/api/list?of={list}"));
    for at in lists.iter().map(String::as_str).chain(["/api/side", "/api/changes"]) {
        let heard = app.answer("GET", at, "");
        assert_eq!(heard.status, 200, "{at}");
        for told in ["Judge", "judged", "raise", "n-abc12", "mine.md"] {
            assert!(!heard.body.contains(told), "{told:?} is told by {at}: {}", heard.body);
        }
    }
    for (path, title, list) in [
        ("resources/talk.md", "A talk heard", "other"),
        ("resources/vik.md", "port of Vik", "other"),
        ("resources/mine.md", "My own praise", "reviews"),
        ("resources/n-abc123.md", "Praise kept", "reviews"),
        ("resources/n-abc124.md", "Review of pat", "reviews"),
        ("projects/judged.md", "Review of pat", "reviews"),
    ] {
        let shown = app.page(path);
        assert_eq!((&shown["page"]["title"], &shown["page"]["list"]), (&json!(title), &json!(list)), "{path}");
    }
}

const TOLD_WHOLE: &str = "[...document.querySelectorAll('[role=tooltip], [popover]')]
    .filter((at) => at.matches(':popover-open')).map((at) => at.textContent.trim())";

const HEARD: &str = "(title) => {
    const row = [...document.querySelectorAll('[role=treeitem]')].findLast((at) => at.textContent.includes(title));
    const of = (name) => (row.getAttribute(name) ?? '').split(' ').filter(Boolean)
        .map((id) => document.getElementById(id)?.textContent ?? '').join(' ');
    const heard = [of('aria-labelledby'), of('aria-describedby')].join(' ');
    const beside = [...row.querySelectorAll('[role=tooltip], [popover]')].filter((at) => at.textContent.includes(title));
    return heard.split(title).length - 1 === 1 && beside.every((at) => at.getAttribute('aria-hidden') === 'true');
}";

#[test]
fn ac184q_a_title_cut_short_in_your_work_is_shown_whole_to_the_pointer_and_the_keyboard_and_heard_once() {
    let s = store();
    let long = "Agree with all three ports on who answers when a berth is given away";
    s.write("projects/long.md", &project(long, &[("attention", "focus")]));
    s.write("projects/short.md", &project("Short one", &[]));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let whole = json!([long]);
    let none = json!([]);
    let tells = |client: &mut Client, want: &Value| {
        client.until(&format!("JSON.stringify({TOLD_WHOLE}) === {}", json!(want.to_string())));
    };

    step(client, "while the pointer is on its row", |client| {
        opens(client, &web, "light", (1440, 900));
        client.shows("Short one");
        tells(client, &none);
        client.point_at_branch(long);
        tells(client, &whole);
        breaks_no_rule(client, "a title shown whole", ("light", 1440));
        client.point_away();
        tells(client, &none);
    });
    step(client, "one that fits has none", |client| {
        client.point_at_branch("Short one");
        client.stands_still();
        tells(client, &none);
        client.point_away();
    });
    step(client, "while the keyboard is on it, and Escape takes it away", |client| {
        press_in_the_tree(client, long, "ArrowDown");
        client.stands_still();
        press_in_the_tree(client, "Short one", "ArrowUp");
        tells(client, &whole);
        client.press_on(&on_the_branch(long), "Escape");
        tells(client, &none);
        press_in_the_tree(client, long, "ArrowDown");
        press_in_the_tree(client, "Short one", "ArrowUp");
        tells(client, &whole);
        client.press_on(&on_the_branch(long), "ArrowDown");
        tells(client, &none);
    });
    step(client, "a screen reader hears it once", |client| {
        press_in_the_tree(client, "Short one", "ArrowUp");
        tells(client, &whole);
        for title in [long, "Short one"] {
            client.has(script(&format!("({HEARD})({})", json!(title))).called(title), true);
        }
    });
}
