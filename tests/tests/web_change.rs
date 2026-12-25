use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::changing::{
    FOCUSED, GENERATED, LISTS_WHAT_IS_ASKED, SAID, State, UNDO, answers, commits, committed, message, said, sent, state, stopped, tab_to, tint,
    touched,
};
use pinax_spec::workload::page;
use pinax_spec::{Asking, Client, Heard, Sandbox, Serving, dated, path_of_meeting, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-01-05T09:00:00Z";

const TODAY: &str = "Monday 5 January";

const ROUTE: &str = "projects/route.md";

const BODY: &str = "\n## Current state\n\nDrawn by hand.\n";

const CHANGE: &str = "/api/change";

const SAVING: &str = "Saving…";

const MOVE: &str = "Move the date…";

const BLOCKED_IN_FOCUS: &str = "Show 1 more";

const GIVE: &str = "Give it a date…";

const LOG: &str = "log.md";

const STEP: &str = "Ask the harbour";

const STEP_DONE: &str = "Step done";

const SET_STEP: &str = "Set the next step";

const WHAT_NEXT: &str = "Step done, what next…";

const SET_FIRST: &str = "Set the next step…";

const ALL_DONE: &str = "All of it is done";

const ASIDE: &str = "Set aside";

const FINISH: &str = "That was all of it: finish";

const SOON: &str = "a session is about to save this page";

fn unsaved(kind: &str, title: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, status, "2025-12-01", fields) + BODY
}

fn work(title: &str, fields: &[(&str, &str)]) -> String {
    unsaved("project", title, "active", fields)
}

fn route(due: &str) -> String {
    work("Route planner", &[("due", due)])
}

fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    kept(&s, pages);
    s.with_dstask()
}

fn kept(s: &Sandbox, pages: &[(&str, String)]) {
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write(LOG, "# Log\n\nAppend-only activity log. Newest first.\n\n- Store created by `pinax init`.\n");
    for (path, text) in pages {
        s.write(path, text);
    }
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the pages are saved");
}

fn store() -> Sandbox {
    store_of(&[(ROUTE, route("2026-01-15"))])
}

#[track_caller]
fn opened(s: &Sandbox, web: &Serving<'_>) -> Client {
    let mut client = s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(TODAY);
    client
}

#[track_caller]
fn at(client: &mut Client, web: &Serving<'_>, path: &str) {
    client.goto(&format!("{}/{path}", web.origin()));
    client.until("document.querySelector('h1') !== null");
}

#[track_caller]
fn on_page<'s>(s: &'s Sandbox, path: &str) -> (Serving<'s>, Client) {
    let web = s.serve(&[]);
    let mut client = opened(s, &web);
    at(&mut client, &web, path);
    (web, client)
}

fn differences(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let text = s.git(&[&["diff", "--textconv", "-U0"], args].concat()).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

const BUTTONS: &str = "[...document.querySelectorAll('main header button, main header [role=button]')]
    .filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

fn buttons(client: &mut Client) -> Value {
    client.eval(BUTTONS)
}

const ITEMS: &str = "[...document.querySelectorAll('[role=menu] [role^=menuitem]')]
    .filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

#[track_caller]
fn items(client: &mut Client) -> Value {
    client.until("document.querySelector('[role=menu] [role^=menuitem]') !== null");
    client.eval(ITEMS)
}

#[track_caller]
fn no_menu(client: &mut Client) {
    client.until("document.querySelector('[role=menu], [role=dialog]') === null");
}

#[track_caller]
fn pick(client: &mut Client, item: &str) {
    client.until(&format!(
        "[...document.querySelectorAll('[role=menu] [role^=menuitem]')].filter((at) => at.textContent.trim() === {item:?})
            .map((at) => at.click()).length === 1"
    ));
}

#[track_caller]
fn status(client: &mut Client, from: &str, to: &str) {
    client.choose("button", from);
    pick(client, to);
}

#[track_caller]
fn dialog(client: &mut Client) -> String {
    client.until("document.querySelector('[role=dialog] input[type=date]') !== null");
    client.eval("document.querySelector('[role=dialog]').innerText").as_str().expect("a text").to_owned()
}

#[track_caller]
fn on_another_day(client: &mut Client, button: &str, day: &str) {
    client.choose("button", button);
    dialog(client);
    client.fill("Another day", day);
    client.choose("button", "Save");
}

#[track_caller]
fn moved_two_weeks(client: &mut Client) {
    client.choose("button", "Due 15 January");
    dialog(client);
    client.click("Two weeks later");
}

#[test]
fn ac143a_the_status_the_date_and_the_focus_under_a_title_are_what_changes_them() {
    let s = store_of(&[
        (ROUTE, route("2026-01-15")),
        ("projects/fleet.md", unsaved("initiative", "The fleet", "idea", &[("attention", "focus")])),
        ("projects/late.md", unsaved("project", "The mast", "blocked", &[("due", "2026-01-01")])),
        ("goals/sail.md", unsaved("goal", "Sail far", "planned", &[])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[])),
        ("resources/tides.md", unsaved("resource", "The tides", "active", &[("due", "2026-01-15")])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    for (path, want) in [
        (ROUTE, &["Active", "Due 15 January", "Put in focus"][..]),
        ("projects/fleet.md", &["Not started", "Give it a date", "In focus"]),
        ("projects/late.md", &["Blocked", "4 days late", "Put in focus"]),
        ("goals/sail.md", &["Not started", "Give it a date"]),
        ("areas/sea.md", &[]),
        ("resources/tides.md", &[]),
    ] {
        at(&mut client, &web, path);
        assert_eq!(buttons(&mut client), json!(want), "{path}");
        let Some(status) = want.first() else { continue };
        client.choose("button", status);
        assert_eq!(items(&mut client), json!(["Active", "Blocked", "Not started", "Done", ASIDE]), "{path}");
        client.press("Escape");
        no_menu(&mut client);
    }
    assert_eq!(client.complaints(), Vec::<String>::new());
}

const MENU: &str = "((row) => {
    const li = [...document.querySelectorAll('main li')]
        .find((at) => at.querySelector('[aria-haspopup]') && [...at.querySelectorAll('*')].some((one) => one.textContent.trim() === row));
    if (!li) return null;
    const button = li.querySelector('[aria-haspopup]');
    let seen = getComputedStyle(button).visibility === 'visible' ? 1 : 0;
    for (let at = button; at !== li; at = at.parentElement) seen *= Number(getComputedStyle(at).opacity);
    const { left, width } = button.getBoundingClientRect();
    return { seen: seen === 1, hidden: seen === 0, left, width, height: li.getBoundingClientRect().height };
})";

fn menu_of(client: &mut Client, row: &str) -> Value {
    client.eval(&format!("{MENU}({row:?})"))
}

#[track_caller]
fn row_offers(client: &mut Client, row: &str, want: &[&str]) {
    client.open_menu_of(row);
    assert_eq!(items(client), json!(want), "{row}");
    client.press("Escape");
    no_menu(client);
}

fn rowed() -> Sandbox {
    let s = store_of(&[
        (ROUTE, work("Route planner", &[("due", "2026-01-08")])),
        ("projects/fleet.md", unsaved("initiative", "The fleet", "blocked", &[("attention", "focus")])),
        ("goals/sail.md", unsaved("goal", "Sail far", "active", &[("due", "2026-01-09")])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[("due", "2026-01-10"), ("attention", "focus")])),
    ]);
    let mut told = task("11111111-1111-4111-8111-111111111111", 1, &[], "");
    told["summary"] = json!("Buy the rope");
    told["due"] = json!("2026-01-07T00:00:00Z");
    s.tasks(&json!([told]));
    s
}

#[test]
fn ac143a_a_row_of_work_has_a_menu_shown_on_hover_or_focus_whose_place_is_always_kept() {
    let s = rowed();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("Buy the rope");
    client.click(BLOCKED_IN_FOCUS);
    row_offers(&mut client, "Route planner", &[SET_FIRST, MOVE, "Put in focus", "It is blocked", ALL_DONE]);
    row_offers(&mut client, "The fleet", &[SET_FIRST, GIVE, "Take out of focus", "Not blocked any more", ALL_DONE]);
    row_offers(&mut client, "Sail far", &[SET_FIRST, MOVE, "It is blocked", ALL_DONE]);
    for row in ["The sea", "Buy the rope"] {
        assert_eq!(menu_of(&mut client, row), Value::Null, "{row} is none of these");
    }
    for (path, row, want) in [
        ("lists/projects", "Route planner", &[SET_FIRST, MOVE, "Put in focus", "It is blocked", ALL_DONE][..]),
        ("lists/goals", "Sail far", &[SET_FIRST, MOVE, "It is blocked", ALL_DONE]),
    ] {
        at(&mut client, &web, path);
        row_offers(&mut client, row, want);
    }
    at(&mut client, &web, "lists/areas");
    assert_eq!(menu_of(&mut client, "The sea"), Value::Null);

    for path in ["", "lists/projects"] {
        at(&mut client, &web, path);
        client.shows("Your work");
        if path.is_empty() {
            client.click(BLOCKED_IN_FOCUS);
        }
        client.eval("document.activeElement.blur()");
        client.point_away();
        client.until(&format!("{MENU}('Route planner').hidden"));
        let away = menu_of(&mut client, "Route planner");
        assert!(away["width"].as_f64() > Some(16.0), "its place is kept: {away}");
        client.point_at("Route planner");
        client.until(&format!("{MENU}('Route planner').seen"));
        let over = menu_of(&mut client, "Route planner");
        for size in ["left", "width", "height"] {
            assert_eq!(over[size], away[size], "{size} on /{path}");
        }
        assert_eq!(menu_of(&mut client, "The fleet")["hidden"], true, "only the row under the pointer");
        client.point_away();
        client.until(&format!("{MENU}('Route planner').hidden"));
        client.eval(
            "[...document.querySelectorAll('main li')].find((at) => at.querySelector('[aria-haspopup]') \
             && at.textContent.includes('Route planner')).querySelector('[aria-haspopup]').focus({ focusVisible: true })",
        );
        client.until(&format!("{MENU}('Route planner').seen"));
    }
}

#[test]
fn ac143a_a_row_s_menu_moves_the_date_the_focus_and_what_blocks_it() {
    let s = rowed();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.open_menu_of("Route planner");
    pick(&mut client, MOVE);
    assert!(dialog(&mut client).contains("Route planner"));
    client.click("A week later");
    answers(&mut client, "Moved to 15 January");
    assert!(s.read(ROUTE).contains("\ndue: 2026-01-15\n"), "{}", s.read(ROUTE));
    at(&mut client, &web, "lists/projects");
    for (row, item, says, line) in [
        ("Route planner", "It is blocked", "“Route planner” is now blocked", "\nstatus: blocked\n"),
        ("Route planner", "Not blocked any more", "“Route planner” is now active", "\nstatus: active\n"),
        ("Route planner", "Put in focus", "“Route planner” is now in focus", "\nattention: focus\n"),
    ] {
        client.open_menu_of(row);
        pick(&mut client, item);
        answers(&mut client, says);
        assert!(s.read(ROUTE).contains(line), "{item}: {}", s.read(ROUTE));
    }
    client.open_menu_of("Route planner");
    pick(&mut client, "Take out of focus");
    answers(&mut client, "“Route planner” is no longer in focus");
    assert!(!s.read(ROUTE).contains("attention"), "{}", s.read(ROUTE));
    client.open_menu_of("The fleet");
    pick(&mut client, GIVE);
    dialog(&mut client);
    client.click("In a week");
    answers(&mut client, "Due on 12 January");
    assert!(s.read("projects/fleet.md").contains("\ndue: 2026-01-12\n"));
}

const SAVES: &str = "![...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Save')
    .matches(':disabled, [aria-disabled=true]')";

#[test]
fn ac143a_the_date_s_dialog_offers_days_from_the_date_it_has_or_from_today_and_any_other() {
    let s = store_of(&[
        (ROUTE, route("2026-01-31")),
        ("projects/today.md", work("The jib", &[("due", "2026-01-05")])),
        ("projects/late.md", work("The mast", &[("due", "2026-01-01")])),
        ("goals/none.md", unsaved("goal", "Sail far", "active", &[])),
        ("projects/december.md", work("The keel", &[("due", "2026-12-28")])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let from_today = [("In a week", "Mon 12 January"), ("In two weeks", "Mon 19 January"), ("End of February", "Sat 28 February")];
    for (path, button, held, offers) in [
        (
            ROUTE,
            "Due 31 January",
            "2026-01-31",
            [("A week later", "Sat 7 February"), ("Two weeks later", "Sat 14 February"), ("End of February", "Sat 28 February")],
        ),
        (
            "projects/today.md",
            "Due 5 January",
            "2026-01-05",
            from_today,
        ),
        ("projects/late.md", "4 days late", "2026-01-01", from_today),
        ("goals/none.md", "Give it a date", "", from_today),
        (
            "projects/december.md",
            "Due 28 December",
            "2026-12-28",
            [
                ("A week later", "Mon 4 January 2027"),
                ("Two weeks later", "Mon 11 January 2027"),
                ("End of January", "Sun 31 January 2027"),
            ],
        ),
    ] {
        at(&mut client, &web, path);
        client.choose("button", button);
        let text = dialog(&mut client);
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let places: Vec<Option<usize>> =
            offers.iter().map(|(name, day)| words.find(&format!("{name} {day}"))).collect();
        assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{path} offers {offers:?} in {words}");
        assert_eq!(client.eval("document.querySelector('[role=dialog] input[type=date]').value"), held, "{path}");
        assert_eq!(client.eval(SAVES), false, "{path}: the date is the one it has");
        client.choose("button", "Cancel");
        no_menu(&mut client);
    }
    let before = commits(&s);
    at(&mut client, &web, ROUTE);
    client.choose("button", "Due 31 January");
    dialog(&mut client);
    client.click("End of February");
    answers(&mut client, "Moved to 28 February");
    client.until("document.querySelector('[role=dialog]') === null");
    on_another_day(&mut client, "Due 28 February", "2026-03-17");
    answers(&mut client, "Moved to 17 March");
    on_another_day(&mut client, "Due 17 March", "");
    answers(&mut client, "It has no date any more");
    client.shows("Give it a date");
    assert!(!s.read(ROUTE).contains("due"), "{}", s.read(ROUTE));
    client.choose("button", "Give it a date");
    dialog(&mut client);
    client.keys("12");
    client.until(SAVES);
    client.choose("button", "Save");
    client.shows("Write the day, the month and the year.");
    client.choose("button", "Cancel");
    no_menu(&mut client);
    on_another_day(&mut client, "Give it a date", "2027-01-02");
    answers(&mut client, "Due on 2 January 2027");
    assert_eq!(commits(&s), before + 4);
    client.shows("Due 2 January 2027");
}

fn by_the_command_line(s: &Sandbox, args: &[&str]) {
    s.pinax(args).ok();
    s.pinax(&["commit", ROUTE]).ok();
}

#[test]
fn ac143b_a_change_writes_what_pinax_set_does_and_commits_it_under_the_message_pinax_commit_makes() {
    let first = |status: &str| {
        let s = Sandbox::new().at(NOW);
        s.hooked_store();
        let page = unsaved("project", "Route planner", status, &[]).replace("\nowner: me", "\nnext: Ask\nowner: me");
        kept(&s, &[(ROUTE, page)]);
        s
    };
    let (s, twin) = (first("planned"), first("planned"));
    let (_web, mut client) = on_page(&s, ROUTE);
    let same = |step: &str| {
        assert_eq!(s.read(ROUTE), twin.read(ROUTE), "{step}");
        assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), twin.read(ROUTE), "{step}, committed");
        assert_eq!((message(&s), commits(&s)), (message(&twin), commits(&twin)), "{step}");
        let told = |s: &Sandbox| s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
        assert_eq!(told(&s), told(&twin), "{step}");
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "{step}");
    };
    status(&mut client, "Not started", "Active");
    answers(&mut client, "“Route planner” is now active");
    by_the_command_line(&twin, &["set", "route", "status", "active"]);
    assert!(s.read(ROUTE).contains("\nstarted: 2026-01-05\n"), "{}", s.read(ROUTE));
    same("active");
    status(&mut client, "Active", "Blocked");
    answers(&mut client, "“Route planner” is now blocked");
    by_the_command_line(&twin, &["set", "route", "status", "blocked"]);
    same("blocked");
    status(&mut client, "Blocked", "Not started");
    answers(&mut client, "“Route planner” is now not started");
    by_the_command_line(&twin, &["set", "route", "status", "planned"]);
    same("planned");
    client.choose("button", "Put in focus");
    answers(&mut client, "“Route planner” is now in focus");
    by_the_command_line(&twin, &["set", "route", "attention", "focus"]);
    same("in focus");
    client.choose("button", "In focus");
    answers(&mut client, "“Route planner” is no longer in focus");
    by_the_command_line(&twin, &["unset", "route", "attention"]);
    same("out of focus");
    on_another_day(&mut client, "Give it a date", "2026-01-29");
    answers(&mut client, "Due on 29 January");
    by_the_command_line(&twin, &["set", "route", "due", "2026-01-29"]);
    same("a date");
    on_another_day(&mut client, "Due 29 January", "");
    answers(&mut client, "It has no date any more");
    by_the_command_line(&twin, &["unset", "route", "due"]);
    same("no date");
}

const LISTEN: &str = "globalThis.heard = [];
    new MutationObserver(() => {
        for (const at of document.querySelectorAll('[role=status], [role=alert], [aria-live]')) {
            const said = at.textContent.trim();
            if (said && !globalThis.heard.includes(said)) globalThis.heard.push(said);
        }
    }).observe(document.body, { childList: true, subtree: true, characterData: true })";

const ANSWERED: &str =
    "performance.getEntriesByType('resource').filter(({ name }) => new URL(name).pathname === '/api/change').length";

#[test]
fn ac143b_a_change_to_what_the_page_says_already_writes_nothing_and_says_nothing() {
    let s = store_of(&[
        ("projects/idea.md", unsaved("project", "The jib", "idea", &[])),
        ("projects/plan.md", unsaved("project", "The mast", "planned", &[])),
        (ROUTE, route("2026-01-15")),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let before = state(&s);
    for (path, title, status_now, date) in [
        ("projects/idea.md", "The jib", "Not started", "Give it a date"),
        ("projects/plan.md", "The mast", "Not started", "Give it a date"),
        (ROUTE, "Route planner", "Active", "Due 15 January"),
    ] {
        at(&mut client, &web, path);
        client.eval(LISTEN);
        status(&mut client, status_now, status_now);
        no_menu(&mut client);
        client.until(&format!("{ANSWERED} === 1"));
        client.choose("button", date);
        dialog(&mut client);
        client.until("document.activeElement.matches('input[type=date]')");
        client.press("Enter");
        no_menu(&mut client);
        client.until(&format!("{ANSWERED} === 2"));
        client.choose("button", "Put in focus");
        let says = format!("“{title}” is now in focus");
        answers(&mut client, &says);
        let heard = client.eval("globalThis.heard.join(' | ')").as_str().expect("a text").to_owned();
        for silent in ["is now active", "is now not started", "Moved to", "Due on", "no date any more"] {
            assert!(!heard.contains(silent), "{path}: {heard}");
        }
        client.choose("button", UNDO);
        answers(&mut client, "Undone");
        assert_eq!(state(&s).files, before.files, "{path}");
    }
    assert_eq!(commits(&s), before_count(&s, &before) + 6, "a change and its undo on each page, and nothing else");
}

fn before_count(s: &Sandbox, before: &State) -> usize {
    s.git(&["rev-list", "--count", before.head.trim()]).ok().stdout.trim().parse().expect("a count")
}

#[test]
fn ac143c_the_commit_holds_the_change_alone_and_what_others_wrote_or_staged_stays_theirs() {
    let s = store_of(&[
        (ROUTE, route("2026-01-15")),
        ("projects/mast.md", work("The mast", &[])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[])),
    ]);
    let (_web, mut client) = on_page(&s, ROUTE);
    let agent = s.read(ROUTE).replace("Drawn by hand.", "Drawn by an agent.");
    s.write(ROUTE, &agent);
    s.write("areas/sea.md", &(s.read("areas/sea.md") + "\nNot saved yet.\n"));
    s.stage("projects/mast.md", &(s.read("projects/mast.md") + "\nAbout to be saved.\n"));
    s.stage("projects/new.md", &work("The keel", &[]));
    s.write("projects/loose.md", &work("The oar", &[]));
    client.shows("Drawn by an agent.");
    let before = state(&s);
    let staged = s.git(&["diff", "--cached"]).ok().stdout;

    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    assert_eq!(touched(&s), [ROUTE]);
    assert_eq!(
        differences(&s, &["HEAD~1", "HEAD", "--", ROUTE]),
        ["-updated: 2025-12-01", "+updated: 2026-01-05", "-due: 2026-01-15", "+due: 2026-01-29"]
    );
    let unsaved = ["-Drawn by hand.", "+Drawn by an agent."];
    assert_eq!(differences(&s, &["--", ROUTE]), unsaved, "git diff shows the agent's text and nothing else");
    assert_eq!(s.git(&["diff", "--cached"]).ok().stdout, staged, "what was staged stays staged");
    let mut files = before.files;
    let of_mine = s.read(ROUTE);
    assert_eq!(of_mine, agent.replace("due: 2026-01-15", "due: 2026-01-29").replace("updated: 2025-12-01", "updated: 2026-01-05"));
    files.insert(ROUTE.to_owned(), of_mine.into_bytes());
    let mut now = s.tree();
    for generated in GENERATED {
        files.remove(generated);
        now.remove(generated);
    }
    assert_eq!(now, files, "every other file is as it was");
    let saved = committed(&s, "HEAD:index.md");
    assert!(!saved.contains("keel") && !saved.contains("oar"), "{saved}");
    let raw = s.blob(&format!("HEAD:{ROUTE}"));
    assert!(raw.starts_with(pinax_spec::CRYPT_HEADER), "the page is committed encrypted");
}

#[test]
fn ac143c_the_fact_changed_is_the_same_in_the_commit_and_in_the_file_whatever_each_held() {
    let s = store_of(&[(ROUTE, route("2026-01-01"))]);
    s.write(ROUTE, &route("2026-01-15"));
    let (_web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    assert!(committed(&s, &format!("HEAD:{ROUTE}")).contains("\ndue: 2026-01-29\n"));
    assert!(s.read(ROUTE).contains("\ndue: 2026-01-29\n"));
    assert_eq!(differences(&s, &["HEAD", "--", ROUTE]), Vec::<String>::new());
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

const PLACE: &str = "((words) => [...document.querySelectorAll('body *')]
    .findLast((at) => at.textContent?.includes(words) && at.checkVisibility()).getBoundingClientRect())";

const LAST: &str = "Math.max(...[...document.querySelectorAll('h2, p, dt, dd')]
    .filter((at) => !at.closest('[aria-live]') && at.checkVisibility()).map((at) => at.getBoundingClientRect().bottom))";

#[test]
fn ac143c_a_page_another_session_staged_or_nobody_ever_saved_is_not_changed() {
    let s = store_of(&[(ROUTE, route("2026-01-15")), ("projects/mast.md", work("The mast", &[]))]);
    s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
    s.write("projects/new.md", &route("2026-01-15").replace("Route planner", "The keel"));
    s.stage("projects/added.md", &route("2026-01-15").replace("Route planner", "The oar"));
    let (web, mut client) = on_page(&s, ROUTE);
    let before = state(&s);
    moved_two_weeks(&mut client);
    stopped(&mut client, &["“Route planner” is staged", SOON]);
    assert_eq!(state(&s), before);
    at(&mut client, &web, "projects/new.md");
    client.choose("button", "Put in focus");
    let never = "“The keel” was never saved";
    stopped(&mut client, &[never, "pinax commit projects/new.md"]);
    assert_eq!(state(&s), before);
    client.resize(760, 900);
    client.until("innerWidth === 760");
    client.eval("document.documentElement.scrollTop = document.documentElement.scrollHeight");
    client.until(&format!("{LAST} <= {PLACE}({never:?}).top"));
    client.resize(1440, 900);
    at(&mut client, &web, "projects/added.md");
    client.choose("button", "Put in focus");
    stopped(&mut client, &[SOON]);
    assert_eq!(state(&s), before);
    at(&mut client, &web, "projects/mast.md");
    client.choose("button", "Put in focus");
    answers(&mut client, "“The mast” is now in focus");
}

#[test]
fn ac143d_a_change_is_made_against_what_the_screen_shows() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    client.hold_answers(CHANGE);
    moved_two_weeks(&mut client);
    s.write(ROUTE, &route("2026-01-22"));
    let before = state(&s);
    client.shows("Due 22 January");
    client.let_answers_come();
    client.until(&format!("/22 January/.test({SAID})"));
    stopped(&mut client, &["22 January"]);
    assert_eq!(state(&s), before);

    client.hold_answers(CHANGE);
    status(&mut client, "Active", "Blocked");
    s.write(ROUTE, &route("2026-01-22").replace("status: active", "status: done"));
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("/is done now/.test({SAID})"));
    stopped(&mut client, &["“Route planner” is done now"]);
    assert_eq!(state(&s), before);

    s.write(ROUTE, &route("2026-01-22"));
    client.shows("Active");
    client.hold_answers(CHANGE);
    client.choose("button", "Put in focus");
    s.write(ROUTE, &route("2026-01-22").replace("\nowner: me", "\nattention: focus\nowner: me"));
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("/is in focus now/.test({SAID})"));
    stopped(&mut client, &["“Route planner” is in focus now"]);
    assert_eq!(state(&s), before);

    s.write(ROUTE, &route("2026-01-22"));
    client.shows("Put in focus");
    client.hold_answers(CHANGE);
    client.choose("button", "Put in focus");
    let others = route("2026-01-23").replace("status: active", "status: blocked").replace("Drawn by hand.", "Drawn again.");
    s.write(ROUTE, &others);
    client.let_answers_come();
    answers(&mut client, "“Route planner” is now in focus");
    let now = s.read(ROUTE);
    for held in ["\ndue: 2026-01-23\n", "\nstatus: blocked\n", "\nattention: focus\n", "Drawn again."] {
        assert!(now.contains(held), "{held:?} in {now}");
    }
    let saved = committed(&s, &format!("HEAD:{ROUTE}"));
    assert!(saved.contains("\ndue: 2026-01-15\n") && saved.contains("\nattention: focus\n"), "{saved}");
}

const FOOT: &str = "((words) => {
    const at = [...document.querySelectorAll('body *')].findLast((at) => at.textContent.includes(words) && at.checkVisibility());
    const { top, bottom } = at.getBoundingClientRect();
    return bottom <= innerHeight && top > innerHeight * 0.75;
})";

#[test]
fn ac143e_a_green_line_at_the_foot_names_the_change_and_leaves_by_its_cross_the_next_change_or_the_second_page() {
    let filler: String = (0..60).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let s = store_of(&[
        (ROUTE, route("2026-01-15") + "\n[[mast]]\n\n" + &filler),
        ("projects/mast.md", work("The mast", &[]) + "\nSee [[keel]].\n"),
        ("projects/keel.md", work("The keel", &[]) + "\nSee [[mast]].\n"),
    ]);
    let (_web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    let first = "Moved to 29 January";
    answers(&mut client, first);
    client.until(&format!("{FOOT}({first:?})"));
    assert_eq!(tint(&mut client, first), "green");
    assert!(client.leaves().contains(&UNDO.to_owned()));
    status(&mut client, "Active", "Blocked");
    let second = "“Route planner” is now blocked";
    answers(&mut client, second);
    assert!(!client.text().contains(first), "{}", client.text());
    client.choose("button", "Dismiss banner");
    client.gone(second);
    assert!(!said(&mut client).contains(second));

    client.choose("button", "Put in focus");
    let third = "“Route planner” is now in focus";
    answers(&mut client, third);
    client.follow("The mast");
    client.until("location.pathname === '/projects/mast.md'");
    client.shows("See");
    client.shows(third);
    client.follow("The keel");
    client.until("location.pathname === '/projects/keel.md'");
    client.gone(third);
    let count = commits(&s);
    client.press("Control+z");
    client.choose("button", "Put in focus");
    answers(&mut client, "“The keel” is now in focus");
    assert_eq!(commits(&s), count + 1, "a line that left takes its undo with it");
}

#[test]
fn ac143b_a_change_is_pushed_as_any_commit_is_and_its_line_and_what_others_changed_do_not_cover_each_other() {
    let s = store_of(&[(ROUTE, route("2026-01-15")), ("projects/mast.md", work("The mast", &[]))]);
    let received = s.bare_remote().join("hooks/post-receive");
    let store = s.store().display().to_string();
    let says_so = format!("#!/bin/sh\ntest -e '{store}/.git/index.lock' || echo Pushed. >>'{store}/projects/mast.md'\n");
    fs::write(&received, says_so).expect("a hook");
    fs::set_permissions(&received, fs::Permissions::from_mode(0o755)).expect("executable");
    let (_web, mut client) = on_page(&s, ROUTE);
    client.choose("button", "Put in focus");
    let says = "“Route planner” is now in focus";
    answers(&mut client, says);
    client.shows("projects/mast.md changed.");
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim());
    client.until(&format!("{FOOT}({says:?})"));
    let apart = format!("{PLACE}({says:?}).bottom < {PLACE}('projects/mast.md changed.').top");
    assert_eq!(client.eval(&apart), true, "one stands over the other");
}

#[test]
fn ac162f_what_the_push_of_a_change_refuses_is_said_where_the_app_runs_with_the_way_back() {
    let s = store_of(&[(ROUTE, route("2026-01-15"))]);
    s.bare_remote();
    let sent = s.remote_head();
    let fake = s.root().join("fake-git-crypt");
    fs::write(&fake, "#!/bin/sh\nexec cat\n").expect("written");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("executable");
    s.git(&["config", "filter.git-crypt.clean", &format!("\"{}\" clean", fake.display())]).ok();
    let mut web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let change = json!({"path": ROUTE, "change": {"due": {"was": "2026-01-15", "to": "2026-01-22"}}});
    let answer = app.post("/api/change", &change);
    assert!(answer["made"]["said"].is_string(), "{answer}");
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    web.notes(&format!("pinax-gate: {head} {ROUTE}: not ciphertext"));
    web.notes(&format!("reset {head}~1"));
    web.notes("pinax: not pushed");
    assert_eq!(s.remote_head(), sent);
}

#[test]
fn ac143e_ctrl_z_is_undo_but_not_while_something_is_typed() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    let before = commits(&s);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    client.eval("document.activeElement.blur()");
    client.press("Control+z");
    answers(&mut client, "Undone");
    assert_eq!(commits(&s), before + 2);
    assert!(s.read(ROUTE).contains("\ndue: 2026-01-15\n"));
    client.press("Control+z");

    client.choose("button", "Put in focus");
    answers(&mut client, "“Route planner” is now in focus");
    client.eval("document.activeElement.blur()");
    client.press("/");
    client.until("document.activeElement.matches('[role=dialog] input')");
    client.keys("mast");
    client.press("Control+z");
    client.press("Escape");
    no_menu(&mut client);
    client.follow("Pinax");
    client.shows(TODAY);
    client.shows("“Route planner” is now in focus");
    assert_eq!(commits(&s), before + 3, "one undo by its keys, and none while typing");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!(commits(&s), before + 4);
}

#[test]
fn ac143e_ctrl_z_belongs_to_the_session_that_has_the_keys() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    kept(&s, &[(ROUTE, route("2026-01-15"))]);
    let s = s.with_dstask().with_hc();
    let store = s.store().display().to_string();
    s.write_local(&format!("[stores.\"{store}\".hooks]\nwarm = \"off\"\n[stores.\"{store}\".web]\nagent = \"marking-agent\"\n"));
    let (_web, mut client) = on_page(&s, ROUTE);
    client.choose("button", "Start a session");
    client.shows("marks asked");
    let before = commits(&s);
    client.choose("button", "Put in focus");
    answers(&mut client, "“Route planner” is now in focus");
    let apart = format!("{PLACE}('is now in focus').right <= document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect().left");
    assert_eq!(client.eval(&apart), true, "the line covers no row of the session's");
    client.eval("document.querySelector('[aria-label=\"Agent sessions\"] textarea').focus()");
    client.press("Control+z");
    client.keys("|");
    client.shows("^Z|");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!(commits(&s), before + 2);
}

#[test]
fn ac143f_undo_is_a_second_commit_that_puts_back_what_the_change_replaced_and_nothing_else() {
    let s = store_of(&[(ROUTE, route("2026-01-01")), ("areas/sea.md", unsaved("area", "The sea", "active", &[]))]);
    let was = committed(&s, &format!("HEAD:{ROUTE}"));
    let edited = route("2026-01-15").replace("updated: 2025-12-01", "updated: 2026-01-02").replace("by hand", "by an agent");
    s.write(ROUTE, &edited);
    let (_web, mut client) = on_page(&s, ROUTE);
    let before = commits(&s);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    s.write(ROUTE, &(s.read(ROUTE) + "\nWritten since.\n"));
    s.write("areas/sea.md", &(s.read("areas/sea.md") + "\nWritten since.\n"));
    let sea = s.read("areas/sea.md");
    client.shows("Written since.");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!((commits(&s), touched(&s)), (before + 2, vec![ROUTE.to_owned()]));
    assert_eq!(message(&s), "projects: 1 file");
    assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), was, "in the commit what was committed");
    assert_eq!(s.read(ROUTE), edited + "\nWritten since.\n", "in the file what the file had");
    assert_eq!(s.read("areas/sea.md"), sea);
    client.shows("Due 15 January");
    client.gone("Moved to 29 January");
}

#[test]
fn ac143f_undo_takes_back_what_the_change_stamped_unless_corrected_and_leaves_what_was_committed_since() {
    let s = store_of(&[(ROUTE, unsaved("project", "Route planner", "planned", &[]))]);
    let was = s.read(ROUTE);
    let (_web, mut client) = on_page(&s, ROUTE);
    status(&mut client, "Not started", "Active");
    answers(&mut client, "“Route planner” is now active");
    assert!(s.read(ROUTE).contains("\nstarted: 2026-01-05\n"));
    s.pinax(&["set", "route", "next", "Ask the harbour"]).ok();
    s.pinax(&["commit", ROUTE]).ok();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let want = was.replace("\nowner: me", "\nnext: Ask the harbour\nowner: me");
    assert_eq!(s.read(ROUTE), want);
    assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), want);

    status(&mut client, "Not started", "Active");
    answers(&mut client, "“Route planner” is now active");
    s.write(ROUTE, &s.read(ROUTE).replace("started: 2026-01-05", "started: 2025-12-20"));
    let before = state(&s);
    client.choose("button", UNDO);
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac143f_undo_refuses_when_what_it_would_put_back_changed_since_and_updated_alone_never_refuses_it() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    s.write(ROUTE, &s.read(ROUTE).replace("due: 2026-01-29", "due: 2026-02-03"));
    client.shows("Due 3 February");
    let before = state(&s);
    client.choose("button", UNDO);
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);

    status(&mut client, "Active", "Blocked");
    answers(&mut client, "“Route planner” is now blocked");
    s.write(ROUTE, &s.read(ROUTE).replace("updated: 2026-01-05", "updated: 2026-01-04"));
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let now = s.read(ROUTE);
    assert!(now.contains("\nstatus: active\n") && now.contains("\nupdated: 2026-01-04\n"), "{now}");
    assert!(committed(&s, &format!("HEAD:{ROUTE}")).contains("\nstatus: active\n"));
}

fn posted(client: &mut Client) -> Heard {
    let is_a_change = |heard: &Heard| heard.method == "POST" && heard.posted.contains(ROUTE) && !heard.url.contains("/api/page");
    let heard = client.traffic().into_iter().rfind(is_a_change);
    heard.expect("the request that asked for the change")
}

fn again(client: &mut Client, heard: &Heard, body: &str) -> u64 {
    client.request_with(&heard.method, &heard.url, &sent(heard), body).expect("an answer").status
}

#[test]
fn ac143a_a_review_or_evidence_that_is_a_project_too_is_changed_neither_on_its_page_nor_by_asking() {
    let judged = ["perf-review", "evidence"].map(|tag| {
        let fields = [("due", "2026-01-15"), ("tags", &*format!("[{tag}]"))];
        (format!("projects/{tag}.md"), work("Judged", &fields))
    });
    let mut pages = vec![(ROUTE, route("2026-01-15"))];
    pages.extend(judged.iter().map(|(path, text)| (path.as_str(), text.clone())));
    let s = store_of(&pages);
    let (web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    let heard = posted(&mut client);
    let before = state(&s);
    for (path, _) in &judged {
        assert_eq!(again(&mut client, &heard, &heard.posted.replace(ROUTE, path)), 404, "{path}");
        assert_eq!(state(&s), before, "{path}");
        at(&mut client, &web, path);
        assert_eq!(buttons(&mut client), json!([]), "{path}");
    }
}

#[test]
fn ac143f_undo_takes_back_a_change_once_and_only_one_this_run_made() {
    let s = store();
    let (web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    let already = client.traffic().len();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert!(!client.leaves().contains(&UNDO.to_owned()), "an undo is not undone");
    let asked = client.traffic().split_off(already).into_iter().find(|heard| heard.method == "POST" && !heard.url.contains("/api/page"));
    let undo = asked.expect("the request that asked for the undo");
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    let before = state(&s);
    again(&mut client, &undo, &undo.posted);
    assert_eq!(state(&s), before, "a change is taken back once");
    let headers = sent(&undo);
    let port = web.port();
    drop(web);
    let next = s.serve(&["--port", &port.to_string()]);
    let mut other = s.client();
    other.open(next.address());
    other.shows(TODAY);
    let token = other.eval("sessionStorage.getItem('pinax.token')").as_str().expect("the token").to_owned();
    let with_it: Vec<(String, String)> = headers
        .into_iter()
        .map(|(name, value)| if name == "authorization" { (name, format!("Bearer {token}")) } else { (name, value) })
        .collect();
    other.request_with(&undo.method, &undo.url, &with_it, &undo.posted).expect("an answer");
    assert_eq!(state(&s), before, "another run made it");
}

type Stops = fn(&Sandbox);

#[test]
fn ac143g_when_nothing_can_be_written_all_is_as_it_was_and_a_red_line_says_what_to_do() {
    let stops: [(&str, Stops, Stops, &[&str]); 7] = [
        (
            "the gate is not installed",
            |s| fs::remove_file(s.hooks_dir().join("pre-commit")).expect("a hook removed"),
            |s| drop(s.install_hooks()),
            &["commit gate not installed", "pinax hooks --install"],
        ),
        (
            "another program holds the index",
            |s| fs::write(s.store().join(".git/index.lock"), "").expect("a lock"),
            |s| fs::remove_file(s.store().join(".git/index.lock")).expect("a lock removed"),
            &["index.lock", "Let it finish, then try again"],
        ),
        (
            "a merge is not concluded",
            |s| {
                let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
                fs::write(s.store().join(".git/MERGE_HEAD"), head).expect("a merge");
            },
            |s| fs::remove_file(s.store().join(".git/MERGE_HEAD")).expect("a merge ended"),
            &["merge", "git merge --abort"],
        ),
        (
            "the page is not valid",
            |s| s.write(ROUTE, &s.read(ROUTE).replace("\nverified: 2025-12-01", "\nverified: soon")),
            |s| s.write(ROUTE, &s.read(ROUTE).replace("\nverified: soon", "\nverified: 2025-12-01")),
            &["verified 'soon' is not an ISO YYYY-MM-DD date", "Put that right, then try again"],
        ),
        (
            "the page has no frontmatter",
            |s| s.write(ROUTE, &s.read(ROUTE).replacen("---\n", "", 1)),
            |s| s.write(ROUTE, &format!("---\n{}", s.read(ROUTE))),
            &["has no frontmatter", ROUTE, "Put that right, then try again"],
        ),
        (
            "the page is gone",
            |s| fs::remove_file(s.store().join(ROUTE)).expect("a page removed"),
            |s| s.write(ROUTE, &route("2026-01-15")),
            &["is gone", ROUTE, "open it from where it is now"],
        ),
        (
            "the gate refuses",
            |s| {
                for (path, other) in [("areas/c1.md", "c2"), ("areas/c2.md", "c1")] {
                    s.write(path, &unsaved("area", other, "active", &[("parent", &format!("[[{other}]]"))]));
                }
                s.git(&["add", "areas"]).ok();
                s.commit_past_hooks("areas: 2 files");
            },
            |_| {},
            &["parent cycle", "Put that right, then try again"],
        ),
    ];
    let s = store();
    let (web, mut client) = on_page(&s, ROUTE);
    let count = commits(&s);
    for (what, stop, mend, words) in stops {
        at(&mut client, &web, ROUTE);
        client.shows("Drawn by hand.");
        client.hold_answers(CHANGE);
        moved_two_weeks(&mut client);
        stop(&s);
        let before = state(&s);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes({:?})", words[0]));
        stopped(&mut client, words);
        assert_eq!(state(&s), before, "{what}");
        let lock = s.store().join(".git/index.lock").exists();
        assert_eq!(lock, what.contains("holds the index"), "{what}: no lock is left behind");
        mend(&s);
    }
    assert_eq!(commits(&s), count + 1, "the one this test made");
}

#[test]
fn ac143g_an_undo_that_cannot_be_written_leaves_all_as_it_was_and_can_be_asked_again() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    fs::write(s.store().join(".git/index.lock"), "").expect("a lock");
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('index.lock')"));
    answers(&mut client, "index.lock");
    assert_eq!(tint(&mut client, "index.lock"), "red");
    assert_eq!(state(&s), before);
    fs::remove_file(s.store().join(".git/index.lock")).expect("a lock removed");
    let whole = s.read(ROUTE);
    s.write(ROUTE, &whole.replacen("---\n", "", 1));
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('has no frontmatter')"));
    s.write(ROUTE, &whole);
    s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes({SOON:?})"));
    answers(&mut client, SOON);
    assert_eq!(state(&s), before, "a page another session staged since is not committed");
    s.pinax(&["commit", ROUTE]).ok();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert!(s.read(ROUTE).contains("\ndue: 2026-01-15\n") && s.read(ROUTE).contains("About to be saved."));
}

#[test]
fn ac143g_a_store_locked_meanwhile_takes_no_change_and_says_how_to_unlock_it() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    client.hold_answers(CHANGE);
    moved_two_weeks(&mut client);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
    stopped(&mut client, &["store is locked"]);
    assert_eq!(state(&s), before);
    assert!(!client.text().contains("Route"), "{}", client.text());
}

#[test]
fn ac143g_after_a_lock_that_took_a_dialog_away_a_change_on_its_way_says_so_again() {
    let s = store();
    let key = s.export_key_at(&s.store(), "store").display().to_string();
    let (_web, mut client) = on_page(&s, ROUTE);
    client.choose("button", "Due 15 January");
    dialog(&mut client);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    client.shows("Put in focus");
    client.hold_answers(CHANGE);
    client.choose("button", "Put in focus");
    answers(&mut client, SAVING);
    client.let_answers_come();
    answers(&mut client, "is now in focus");
}

#[test]
fn ac143g_a_change_on_its_way_says_so_after_300_ms_no_sooner_and_a_second_click_makes_none() {
    let s = store();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.time_stands_still("2026-01-05T09:00:00");
    at(&mut client, &web, ROUTE);
    client.hold_answers(CHANGE);
    let before = commits(&s);
    client.choose("button", "Put in focus");
    client.time_passes(299);
    assert!(!client.text().contains(SAVING), "{}", client.text());
    client.time_passes(2);
    answers(&mut client, SAVING);
    let again = "[...document.querySelectorAll('main header button')]
        .filter((at) => ['Put in focus', 'In focus'].includes(at.textContent.trim())).map((at) => at.click()).length";
    assert_eq!(client.eval(again), 1, "a second click was made");
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('is now in focus')"));
    client.gone(SAVING);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('Undone')"));
    assert_eq!(commits(&s), before + 2, "one change and its undo");
    assert!(!s.read(ROUTE).contains("attention"));
}

#[test]
fn ac143h_a_change_needs_the_token_and_the_app_s_own_origin_and_names_a_change_and_a_page_of_work() {
    let sid = "n-abc123";
    let s = store_of(&[
        (ROUTE, route("2026-01-15")),
        ("projects/raise.md", work("Raise for Pat", &[("parent", "[[n-abc123]]"), ("due", "2026-01-15")])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[("due", "2026-01-15")])),
        ("resources/tides.md", unsaved("resource", "The tides", "active", &[("due", "2026-01-15")])),
        ("raw/notes.md", route("2026-01-15")),
        ("projects/turns.md", work("The keel", &[])),
    ]);
    s.write("resources/pat.md", &unsaved("resource", "Pat", "active", &[("tags", "[person]")]));
    s.write(&format!("resources/{sid}.md"), &series_page("Pat and me", &["pat"], ""));
    s.commit_all_past_the_gate("resources: 2 files");
    fs::write(s.root().join("outside.md"), route("2026-01-15")).expect("a file outside");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.goto(&format!("{}/projects/raise.md", web.origin()));
    client.shows("Drawn by hand.");
    let said = client.leaves();
    assert!(!said.iter().any(|leaf| leaf == "Put in focus"), "a sensitive page is none of these: {said:?}");
    at(&mut client, &web, ROUTE);
    status(&mut client, "Active", "Blocked");
    answers(&mut client, "“Route planner” is now blocked");
    let blocks = posted(&mut client);
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    client.choose("button", "Put in focus");
    answers(&mut client, "“Route planner” is now in focus");
    let focuses = posted(&mut client);
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    at(&mut client, &web, "projects/turns.md");
    client.choose("button", "Put in focus");
    answers(&mut client, "“The keel” is now in focus");
    s.write("projects/turns.md", &s.read("projects/turns.md").replace("\nowner: me", "\nparent: \"[[n-abc123]]\"\nowner: me"));
    s.commit_all_past_the_gate("projects: 1 file");
    let before = state(&s);
    client.choose("button", UNDO);
    answers(&mut client, "is no work any more");
    assert_eq!(state(&s), before, "a page that became sensitive is not written by an undo either");
    at(&mut client, &web, ROUTE);
    moved_two_weeks(&mut client);
    answers(&mut client, "Moved to 29 January");
    let change = posted(&mut client);
    s.write(ROUTE, &route("2026-01-15"));
    s.pinax(&["commit", ROUTE]).ok();
    let before = state(&s);
    let outside = fs::read(s.root().join("outside.md")).expect("a file outside");

    let headers = sent(&change);
    let but = |name: &str, value: Option<&str>| -> Vec<(String, String)> {
        let kept = headers.iter().filter(|(k, _)| k != name).cloned();
        kept.chain(value.map(|value| (name.to_owned(), value.to_owned()))).collect()
    };
    for headers in [
        but("authorization", None),
        but("authorization", Some("Bearer 0000")),
        but("origin", Some("http://evil.example")),
        but("host", Some("evil.example")),
        but("sec-fetch-site", Some("cross-site")),
    ] {
        let said = client.request_with(&change.method, &change.url, &headers, &change.posted).expect("an answer");
        assert_eq!(said.status, 403, "{headers:?}");
        assert_eq!(state(&s), before, "{headers:?}");
    }
    for other in [
        "projects/raise.md",
        "areas/sea.md",
        "resources/tides.md",
        "resources/pat.md",
        "resources/n-abc123.md",
        "raw/notes.md",
        "index.md",
        "pinax.toml",
        ".git/config",
        "projects/none.md",
        "projects",
        "../outside.md",
        "projects/../../outside.md",
        "/etc/hostname",
        "",
    ] {
        let status = again(&mut client, &change, &change.posted.replace(ROUTE, other));
        assert!((400..500).contains(&status), "{other}: {status}");
        assert_eq!(state(&s), before, "{other}");
    }
    for (request, from, to) in [
        (&change, "\"due\"", "\"next\""),
        (&change, "\"due\"", "\"owner\""),
        (&change, "\"due\"", "\"title\""),
        (&change, "\"due\"", "\"parent\""),
        (&change, "\"2026-01-29\"", "\"soon\""),
        (&change, "\"2026-01-29\"", "\"2026-02-30\""),
        (&change, "\"2026-01-29\"", "\"2026-01-29\\nowner: you\""),
        (&change, "\"2026-01-29\"", "[\"2026-01-29\"]"),
        (&change, "{", "{\"next\":\"Take it all\","),
        (&change, "{", ""),
        (&blocks, "\"blocked\"", "\"done\""),
        (&blocks, "\"blocked\"", "\"archived\""),
        (&blocks, "\"blocked\"", "\"idea\""),
        (&blocks, "\"blocked\"", "\"active\\nowner: you\""),
        (&focuses, "true", "\"tracking\""),
        (&focuses, "true", "\"focus\\nowner: you\""),
    ] {
        let body = request.posted.replacen(from, to, 1);
        assert_ne!(body, request.posted, "the request holds {from}");
        let status = again(&mut client, request, &body);
        assert!((400..500).contains(&status), "{body}: {status}");
        assert_eq!(state(&s), before, "{body}");
    }
    assert_eq!(fs::read(s.root().join("outside.md")).expect("a file outside"), outside);
    assert_eq!(again(&mut client, &change, &change.posted), 200, "the same request, unchanged, is a change");
    assert_ne!(state(&s), before);
}

#[track_caller]
fn first_item_keeps_the_focus(client: &mut Client) {
    client.until("document.activeElement.matches('[role=menu] [role^=menuitem]') && document.querySelector('[role=menu] [role^=menuitem][tabindex=\"-1\"]') !== null");
    client.eval("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
}

#[test]
fn ac143k_every_change_and_its_undo_are_made_by_keyboard_alone() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    tab_to(&mut client, &format!("{FOCUSED} === 'Active'"));
    client.press("Enter");
    items(&mut client);
    first_item_keeps_the_focus(&mut client);
    client.press("ArrowDown");
    client.until(&format!("{FOCUSED} === 'Blocked'"));
    client.press("Enter");
    answers(&mut client, "“Route planner” is now blocked");
    tab_to(&mut client, &format!("{FOCUSED} === 'Due 15 January'"));
    client.press("Enter");
    dialog(&mut client);
    client.until("document.activeElement.matches('input[type=date]')");
    client.keys("01292026");
    client.press("Enter");
    answers(&mut client, "Moved to 29 January");
    client.until("document.querySelector('[role=dialog]') === null");
    client.until("document.activeElement !== document.body");
    tab_to(&mut client, &format!("{FOCUSED} === 'Put in focus'"));
    client.press("Enter");
    answers(&mut client, "“Route planner” is now in focus");
    tab_to(&mut client, &format!("{FOCUSED} === '{UNDO}'"));
    client.press("Enter");
    answers(&mut client, "Undone");

    client.follow("Pinax");
    client.shows(TODAY);
    tab_to(&mut client, "document.activeElement.closest('li')?.textContent.includes('Route planner') && document.activeElement.matches('[aria-haspopup]')");
    client.press("Enter");
    items(&mut client);
    client.until(&format!("{FOCUSED} === '{SET_FIRST}'"));
    first_item_keeps_the_focus(&mut client);
    client.press("ArrowDown");
    client.until(&format!("{FOCUSED} === '{MOVE}'"));
    client.press("Enter");
    dialog(&mut client);
    client.press("Escape");
    client.until("document.querySelector('[role=dialog]') === null");
    client.until("document.activeElement.matches('[aria-haspopup]')");
    let text = s.read(ROUTE);
    assert!(text.contains("\ndue: 2026-01-29\n") && text.contains("\nstatus: blocked\n") && !text.contains("attention"), "{text}");
}

#[test]
fn ac143k_ac144f_ac145e_no_wcag_violation_in_light_or_dark_with_the_menus_the_dialogs_and_the_lines_open() {
    let s = rowed();
    s.write(ROUTE, &stepping("Route planner", &[("due", "2026-01-08")]));
    s.write("projects/keel.md", &unsaved("project", "The keel", "done", &[("finished", "2025-12-03")]));
    s.commit_all_past_the_gate("store: a step and finished work");
    let web = s.serve(&[]);
    let mut keys = opened(&s, &web);
    let mut client = s.client();
    for (scheme, width) in [("light", 1440), ("dark", 1440), ("light", 760), ("dark", 760)] {
        let kept = keys.eval("JSON.stringify(sessionStorage)");
        client.open_as(web.origin(), scheme, (width, 900));
        client.eval(&format!("void Object.assign(sessionStorage, JSON.parse({kept}))"));
        client.reload();
        client.shows(TODAY);
        let clean = |client: &mut Client, what: &str| {
            client.until("document.getAnimations().every((at) => at.playState !== 'running' || !(at.timeline instanceof DocumentTimeline))");
            assert_eq!(client.violations(), json!([]), "{what} in {scheme} at {width}");
            let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
            assert_eq!(client.eval(overflow), 0, "{what} in {scheme} at {width}");
        };
        client.offers("button", "Done: Buy the rope");
        clean(&mut client, "the day");
        client.open_menu_of("Route planner");
        items(&mut client);
        clean(&mut client, "a row's menu");
        pick(&mut client, MOVE);
        dialog(&mut client);
        clean(&mut client, "the dialog");
        client.press("Escape");
        client.until("document.querySelector('[role=dialog]') === null");
        client.open_menu_of("Route planner");
        pick(&mut client, WHAT_NEXT);
        client.until(STEP_FIELD);
        clean(&mut client, "the step's dialog");
        client.press("Escape");
        no_menu(&mut client);
        at(&mut client, &web, "projects/keel.md");
        client.choose("button", "Done");
        items(&mut client);
        clean(&mut client, "the status of finished work");
        at(&mut client, &web, ROUTE);
        clean(&mut client, "the band");
        client.choose("button", "Active");
        items(&mut client);
        clean(&mut client, "the status");
        client.press("Escape");
        no_menu(&mut client);
        client.choose("button", "Put in focus");
        client.shows("is now in focus");
        clean(&mut client, "a green line");
        fs::write(s.store().join(".git/index.lock"), "").expect("a lock");
        client.choose("button", UNDO);
        client.shows("index.lock");
        clean(&mut client, "a red line");
        fs::remove_file(s.store().join(".git/index.lock")).expect("a lock removed");
        client.choose("button", UNDO);
        client.shows("Undone");
        let complaints: Vec<String> =
            client.complaints().into_iter().filter(|said| !said.contains("Failed to load resource")).collect();
        assert_eq!(complaints, Vec::<String>::new());
    }
}

fn stepping(title: &str, fields: &[(&str, &str)]) -> String {
    work(title, fields).replacen("\nowner:", &format!("\nnext: {STEP}\nowner:"), 1)
}

fn entry(says: &str) -> String {
    format!("- 2026-01-05 — [[route]]: {says}")
}

fn entries(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.starts_with("- 20")).collect()
}

fn is_unsaved(s: &Sandbox, at: &str) -> bool {
    !s.git(&["status", "--porcelain", "--", at]).ok().stdout.is_empty()
}

const STEP_FIELD: &str = "document.activeElement?.matches('[role=dialog] input:not([type=date])')";

#[track_caller]
fn step_dialog(client: &mut Client, opens: &str) {
    client.choose("button", opens);
    client.until(STEP_FIELD);
}

#[track_caller]
fn next_step(client: &mut Client, opens: &str, next: &str) {
    step_dialog(client, opens);
    client.fill("What comes next?", next);
    client.press("Enter");
    no_menu(client);
}

const BAND: &str = "[...document.querySelectorAll('main button')].filter((at) => at.checkVisibility())
    .map((at) => at.textContent.trim()).filter((said) => ['Step done', 'Set the next step'].includes(said))";

const STRUCK: &str = "[...document.querySelectorAll('[role=dialog] *')]
    .filter((at) => getComputedStyle(at).textDecorationLine === 'line-through').map((at) => at.textContent)";

#[test]
fn ac144a_the_band_and_a_row_s_menu_open_one_dialog_for_the_step_done_and_the_one_that_comes_next() {
    let s = store_of(&[
        (ROUTE, stepping("Route planner", &[("due", "2026-01-08")])),
        ("projects/fleet.md", unsaved("initiative", "The fleet", "active", &[("due", "2026-01-09")])),
        ("goals/sail.md", unsaved("goal", "Sail far", "planned", &[("next", "Buy a boat")])),
        ("projects/done.md", unsaved("project", "The keel", "done", &[("finished", "2025-12-03"), ("next", STEP)])),
        ("projects/shelf.md", unsaved("project", "The oar", "archived", &[("next", STEP)])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[("next", STEP)])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    row_offers(&mut client, "Route planner", &[WHAT_NEXT, MOVE, "Put in focus", "It is blocked", ALL_DONE]);
    row_offers(&mut client, "The fleet", &[SET_FIRST, MOVE, "Put in focus", "It is blocked", ALL_DONE]);
    client.open_menu_of("Route planner");
    pick(&mut client, WHAT_NEXT);
    client.until(STEP_FIELD);
    let said = client.eval("document.querySelector('[role=dialog]').innerText").as_str().expect("a text").to_owned();
    assert!(said.contains(STEP_DONE) && said.contains("Route planner"), "{said}");
    assert_eq!(client.eval(STRUCK), json!([STEP]));
    assert_eq!(client.eval(SAVES), true, "left empty, the page has no next step");
    client.fill("What comes next?", "Send the chart");
    client.press("Enter");
    answers(&mut client, "Step done, the next one is set");
    client.shows("Next: Send the chart");
    client.open_menu_of("The fleet");
    pick(&mut client, SET_FIRST);
    client.until(STEP_FIELD);
    assert_eq!(client.eval(STRUCK), json!([]));
    client.press("Escape");
    no_menu(&mut client);

    for (path, want) in [
        (ROUTE, json!([STEP_DONE])),
        ("projects/fleet.md", json!([SET_STEP])),
        ("goals/sail.md", json!([STEP_DONE])),
        ("projects/done.md", json!([])),
        ("projects/shelf.md", json!([])),
        ("areas/sea.md", json!([])),
    ] {
        at(&mut client, &web, path);
        assert_eq!(client.eval(BAND), want, "{path}");
    }
    let before = state(&s);
    at(&mut client, &web, "projects/fleet.md");
    step_dialog(&mut client, SET_STEP);
    for blank in ["", "   "] {
        client.fill("What comes next?", blank);
        assert_eq!(client.eval(SAVES), false, "{blank:?} with none before cannot be saved");
        client.press("Enter");
        assert_eq!(client.eval("document.querySelector('[role=dialog]') !== null"), true, "{blank:?}");
    }
    assert_eq!(state(&s), before);
    client.shows(ALL_DONE);
    client.gone(FINISH);
    client.fill("What comes next?", "Count\tthe\u{2028}boats");
    client.choose("button", "Save");
    answers(&mut client, "The next step is set");
    assert!(s.read("projects/fleet.md").contains("\nnext: Count the boats\n"), "what is pasted from a table is one line");
    client.until(&format!("{BAND}.join() === '{STEP_DONE}'"));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[track_caller]
fn cleared(client: &mut Client) {
    client.choose("button", "Dismiss banner");
    client.until("document.querySelector('[data-line]') === null");
}

fn beside_a_twin(text: &str) -> (Sandbox, Sandbox) {
    let made = || {
        let s = Sandbox::new().at(NOW);
        s.hooked_store();
        kept(&s, &[(ROUTE, text.to_owned())]);
        s.write(LOG, &s.read(LOG).replacen("\n- ", "\n- 2026-01-04 — nobody committed this\n- ", 1));
        s
    };
    (made(), made())
}

#[track_caller]
fn same(s: &Sandbox, twin: &Sandbox, step: &str) {
    for at in [ROUTE, LOG] {
        assert_eq!(s.read(at), twin.read(at), "{step}: {at}");
        let saved = format!("HEAD:{at}");
        assert_eq!(committed(s, &saved), committed(twin, &saved), "{step}: {at}, committed");
    }
    assert_eq!((message(s), commits(s)), (message(twin), commits(twin)), "{step}");
    let told = |s: &Sandbox| s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
    assert_eq!(told(s), told(twin), "{step}");
    let left = |s: &Sandbox| s.git(&["status", "--porcelain"]).ok().stdout;
    assert_eq!(left(s), left(twin), "{step}");
}

fn saved_with(twin: &Sandbox, args: &[&str], says: &str) {
    twin.pinax(args).ok();
    twin.pinax(&["commit", ROUTE, "--log", &format!("[[route]]: {says}")]).ok();
}

#[test]
fn ac144b_a_step_done_and_the_next_are_one_commit_as_pinax_set_and_commit_log_write_them() {
    let (s, twin) = beside_a_twin(&stepping("Route planner", &[]));
    let (_web, mut client) = on_page(&s, ROUTE);
    let quoted = "Send \"the chart\": 2 copies #1";
    next_step(&mut client, STEP_DONE, quoted);
    answers(&mut client, "Step done, the next one is set");
    saved_with(&twin, &["set", "route", "next", quoted], &format!("done: {STEP}"));
    same(&s, &twin, "a step and the next");
    assert_eq!(touched(&s), [LOG, ROUTE]);
    let log = committed(&s, &format!("HEAD:{LOG}"));
    assert_eq!(entries(&log), [entry(&format!("done: {STEP}"))], "what nobody committed stays out");
    assert_eq!(entries(&s.read(LOG)).len(), 2);
    client.shows("History");
    client.shows(&format!("done: {STEP}"));

    cleared(&mut client);
    next_step(&mut client, STEP_DONE, quoted);
    client.shows(&format!("done: {quoted}"));
    answers(&mut client, "Step done, the next one is set");
    saved_with(&twin, &["set", "route", "next", quoted], &format!("done: {quoted}"));
    same(&s, &twin, "a step to be done again");

    cleared(&mut client);
    next_step(&mut client, STEP_DONE, "  ");
    client.shows("No next step is set");
    answers(&mut client, STEP_DONE);
    assert!(!said(&mut client).contains("the next one"), "none was set: {}", said(&mut client));
    assert!(!s.read(ROUTE).contains("\nnext:"), "{}", s.read(ROUTE));
    saved_with(&twin, &["unset", "route", "next"], &format!("done: {quoted}"));
    same(&s, &twin, "a step and none next");

    let log = s.read(LOG);
    next_step(&mut client, SET_STEP, " Call Ann ");
    answers(&mut client, "The next step is set");
    by_the_command_line(&twin, &["set", "route", "next", "Call Ann"]);
    same(&s, &twin, "a first step");
    assert_eq!(s.read(LOG), log, "a first step writes no entry");
}

#[test]
fn ac144b_the_line_of_the_text_that_says_the_next_step_changes_with_it_and_one_that_says_another_stays() {
    let told = |step: &str| stepping("Route planner", &[]).replace("\n## Current", &format!("\n**Next:**{step}\n\n## Current"));
    let lines = |text: &str| -> Vec<String> {
        text.lines().filter(|line| line.starts_with("**Next:**")).map(str::to_owned).collect()
    };
    let s = store_of(&[
        (ROUTE, told(" Ask the harbour") + "\n**Next:** Ask the port\n"),
        ("projects/mast.md", told(" Ask the harbour").replace("Route planner", "The mast")),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    at(&mut client, &web, ROUTE);
    let first = s.read(ROUTE);
    let same_in_both = |step: &str| {
        let now = s.read(ROUTE);
        assert_eq!(lines(&now), [step, "**Next:** Ask the port"]);
        assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), now);
    };
    next_step(&mut client, STEP_DONE, "Send the chart");
    answers(&mut client, "Step done, the next one is set");
    same_in_both("**Next:** Send the chart");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!(s.read(ROUTE), first);
    cleared(&mut client);
    next_step(&mut client, STEP_DONE, "");
    client.shows("No next step is set");
    answers(&mut client, STEP_DONE);
    same_in_both("**Next:**");
    next_step(&mut client, SET_STEP, "Call Ann");
    answers(&mut client, "The next step is set");
    same_in_both("**Next:** Call Ann");

    let agent = s.read("projects/mast.md").replace("**Next:** Ask the harbour", "**Next:** Ask whoever is there");
    s.write("projects/mast.md", &agent);
    at(&mut client, &web, "projects/mast.md");
    next_step(&mut client, STEP_DONE, "Paint it");
    answers(&mut client, "Step done, the next one is set");
    assert_eq!(lines(&s.read("projects/mast.md")), ["**Next:** Ask whoever is there"], "in the file, the agent's");
    assert_eq!(lines(&committed(&s, "HEAD:projects/mast.md")), ["**Next:** Paint it"], "in the commit, the step's");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    assert_eq!(s.read("projects/mast.md"), agent, "in the file what the file had");
    assert_eq!(lines(&committed(&s, "HEAD:projects/mast.md")), ["**Next:** Ask the harbour"]);

    s.pinax(&["new", "project", "fleet"]).ok();
    s.pinax(&["commit", "projects/fleet.md"]).ok();
    assert!(lines(&s.read("projects/fleet.md"))[0].contains("<!--"), "a new page says how to fill it");
    at(&mut client, &web, "projects/fleet.md");
    next_step(&mut client, SET_STEP, "Count the boats");
    answers(&mut client, "The next step is set");
    assert_eq!(lines(&s.read("projects/fleet.md")), ["**Next:** Count the boats"]);
}

#[test]
fn ac144b_what_stops_an_entry_leaves_the_page_and_the_log_as_they_were() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[("due", "2026-01-15")]))]);
    let (_web, mut client) = on_page(&s, ROUTE);
    s.stage(LOG, &(s.read(LOG) + "- 2026-01-04 — about to be saved\n"));
    let before = state(&s);
    next_step(&mut client, STEP_DONE, "Send the chart");
    stopped(&mut client, &[LOG, "a session is about to save it"]);
    assert_eq!(state(&s), before);
    cleared(&mut client);
    status(&mut client, "Active", "Done");
    stopped(&mut client, &[LOG, "a session is about to save it"]);
    assert_eq!(state(&s), before);
    client.choose("button", "Put in focus");
    answers(&mut client, "“Route planner” is now in focus");
    assert!(is_unsaved(&s, LOG), "a change with no entry needs no log");
    s.pinax(&["commit", LOG]).ok();

    client.hold_answers(CHANGE);
    next_step(&mut client, STEP_DONE, "Send the chart");
    s.write(ROUTE, &s.read(ROUTE).replace(STEP, "Ask Ann instead"));
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('Ask Ann instead')"));
    stopped(&mut client, &["Ask Ann instead"]);
    assert_eq!(state(&s), before, "a step is done against what the screen shows");

    client.until("document.querySelector('main').textContent.includes('Ask Ann instead')");
    client.hold_answers(CHANGE);
    step_dialog(&mut client, STEP_DONE);
    client.choose("button", FINISH);
    s.write(ROUTE, &s.read(ROUTE).replace("Ask Ann instead", "Ask Bo instead"));
    let before = state(&s);
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('Ask Bo instead')"));
    stopped(&mut client, &["Ask Bo instead"]);
    assert_eq!(state(&s), before, "nor is the last step another");

    client.until("document.querySelector('main').textContent.includes('Ask Bo instead')");
    for (path, other) in [("areas/c1.md", "c2"), ("areas/c2.md", "c1")] {
        s.write(path, &unsaved("area", other, "active", &[("parent", &format!("[[{other}]]"))]));
    }
    s.git(&["add", "areas"]).ok();
    s.commit_past_hooks("areas: 2 files");
    let before = state(&s);
    next_step(&mut client, STEP_DONE, "Send the chart");
    client.until(&format!("{SAID}.includes('parent cycle')"));
    stopped(&mut client, &["parent cycle"]);
    assert_eq!(state(&s), before, "the gate refuses the page and the entry together");
}

#[test]
fn ac144b_no_request_writes_more_than_one_line_as_a_step_nor_a_step_done_that_is_none() {
    let s = store_of(&[
        (ROUTE, stepping("Route planner", &[])),
        ("areas/sea.md", unsaved("area", "The sea", "active", &[("next", STEP)])),
    ]);
    let (_web, mut client) = on_page(&s, ROUTE);
    next_step(&mut client, STEP_DONE, "Send the chart");
    answers(&mut client, "Step done, the next one is set");
    let step = posted(&mut client);
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let before = state(&s);
    let next = "\"Send the chart\"";
    for (from, to) in [
        (next, "\"Send\\nstatus: done\""),
        (next, "\"Send\\r- 2026-01-05 — forged\""),
        (next, "\"Send\\u2028the chart\""),
        (next, "[\"Send\"]"),
        (next, "7"),
        (ROUTE, "areas/sea.md"),
    ] {
        let body = step.posted.replacen(from, to, 1);
        assert_ne!(body, step.posted, "the request holds {from}");
        let status = again(&mut client, &step, &body);
        assert!((400..500).contains(&status), "{body}: {status}");
        assert_eq!(state(&s), before, "{body}");
    }
    step_dialog(&mut client, STEP_DONE);
    client.choose("button", FINISH);
    answers(&mut client, "“Route planner” is done");
    let finish = posted(&mut client);
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let before = state(&s);
    for request in [&step, &finish] {
        for forged in ["A step nobody set", "Ask the harbour\\n- 2026-01-05 — forged"] {
            let body = request.posted.replacen(&format!("\"{STEP}\""), &format!("\"{forged}\""), 1);
            assert_ne!(body, request.posted, "the request holds the step the screen showed");
            again(&mut client, request, &body);
            assert_eq!(state(&s), before, "a step the page does not have is never written as done: {body}");
        }
    }
    let blank = step.posted.replacen(next, "\"  \"", 1);
    again(&mut client, &step, &blank);
    let (page, log) = (s.read(ROUTE), s.read(LOG));
    assert!(page.contains(&format!("\nnext: {STEP}\n")) || !page.contains("\nnext"), "no blank step: {page}");
    assert!(entries(&log).len() <= 1, "{log}");
}

const TREE: &str = "[...document.querySelectorAll('[role=treeitem]')].map((at) => at.textContent).join(' | ')";

const ROWS: &str = "[...document.querySelectorAll('main li')].map((at) => at.textContent).join(' | ')";

#[track_caller]
fn left_the_day(client: &mut Client, title: &str) {
    client.follow("Pinax");
    client.shows(TODAY);
    client.until(&format!("!{ROWS}.includes({title:?})"));
    client.until(&format!("!{TREE}.includes({title:?})"));
}

#[test]
fn ac144c_the_whole_of_it_is_finished_from_the_dialog_a_row_s_menu_or_the_status() {
    let text = stepping("Route planner", &[("due", "2026-01-08")]).replace("\n## Current", "\n**Next:** Ask the harbour\n\n## Current");
    let (s, twin) = beside_a_twin(&text);
    s.write("projects/other.md", &work("The oar", &[("due", "2026-01-09")]));
    let (web, mut client) = on_page(&s, ROUTE);
    client.until(&format!("{TREE}.includes('Route planner')"));
    status(&mut client, "Active", "Done");
    answers(&mut client, "“Route planner” is done");
    saved_with(&twin, &["done", "route"], "finished");
    twin.write("projects/other.md", &s.read("projects/other.md"));
    same(&s, &twin, "from the status");
    let now = s.read(ROUTE);
    assert!(now.contains("\nfinished: 2026-01-05\n") && now.contains(&format!("\nnext: {STEP}\n")), "{now}");
    assert!(now.contains("\n**Next:** Ask the harbour\n"), "{now}");
    left_the_day(&mut client, "Route planner");
    client.shows("The oar");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    client.shows("Route planner");

    client.open_menu_of("Route planner");
    pick(&mut client, ALL_DONE);
    answers(&mut client, "“Route planner” is done");
    assert_eq!(s.read(ROUTE), now, "from a row's menu the same");
    assert_eq!(entries(&committed(&s, &format!("HEAD:{LOG}"))), [entry("finished")]);
    client.until(&format!("!{ROWS}.includes('Route planner')"));
    client.choose("button", UNDO);
    answers(&mut client, "Undone");

    at(&mut client, &web, ROUTE);
    step_dialog(&mut client, STEP_DONE);
    client.fill("What comes next?", "Never kept");
    client.choose("button", FINISH);
    answers(&mut client, "“Route planner” is done");
    let last = format!("finished, the last step: {STEP}");
    let log = committed(&s, &format!("HEAD:{LOG}"));
    assert_eq!(entries(&log), [entry(&last)], "one entry");
    assert_eq!(s.read(LOG).matches("[[route]]").count(), 1);
    let want = now.replace(&format!("next: {STEP}\n"), "").replace("**Next:** Ask the harbour", "**Next:**");
    assert_eq!(s.read(ROUTE), want, "as pinax done makes it, with no next step");
    assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), want);
    let ever = s.git(&["log", "--all", "--textconv", "-p"]).ok().stdout;
    assert!(ever.contains("Route planner") && !ever.contains("Never kept"), "what the field holds is not kept");
    assert_eq!(touched(&s), [LOG, ROUTE]);
    client.shows(&last);
    left_the_day(&mut client, "Route planner");
}

#[test]
fn ac144c_a_goal_and_an_initiative_are_stepped_finished_and_set_aside_as_a_project_is() {
    let s = store_of(&[
        ("projects/fleet.md", unsaved("initiative", "The fleet", "active", &[("next", STEP), ("due", "2026-01-08")])),
        ("goals/sail.md", unsaved("goal", "Sail far", "active", &[("next", STEP), ("due", "2026-01-09")])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let last = |stem: &str, says: &str| {
        let log = committed(&s, &format!("HEAD:{LOG}"));
        assert_eq!(entries(&log).first(), Some(&format!("- 2026-01-05 — [[{stem}]]: {says}").as_str()));
        assert_eq!(s.read(LOG), log);
    };
    client.open_menu_of("Sail far");
    pick(&mut client, ALL_DONE);
    answers(&mut client, "“Sail far” is done");
    last("sail", "finished");
    left_the_day(&mut client, "Sail far");
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    for (path, stem, title) in [("projects/fleet.md", "fleet", "The fleet"), ("goals/sail.md", "sail", "Sail far")] {
        at(&mut client, &web, path);
        next_step(&mut client, STEP_DONE, "Call Ann");
        answers(&mut client, "Step done, the next one is set");
        last(stem, &format!("done: {STEP}"));
        step_dialog(&mut client, STEP_DONE);
        client.choose("button", FINISH);
        answers(&mut client, &format!("“{title}” is done"));
        last(stem, "finished, the last step: Call Ann");
        assert!(s.read(path).contains("\nstatus: done\n"));
        client.until(&format!("!{TREE}.includes({title:?})"));
        client.choose("button", UNDO);
        answers(&mut client, "Undone");
        status(&mut client, "Active", ASIDE);
        answers(&mut client, &format!("“{title}” is set aside"));
        last(stem, "set aside");
    }
}

#[test]
fn ac144d_work_is_set_aside_from_its_status_or_when_quiet_from_its_row() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write(ROUTE, &work("Route planner", &[]));
    s.write("projects/mast.md", &work("The mast", &[]));
    s.write("projects/oar.md", &unsaved("project", "The oar", "blocked", &[]));
    s.write("projects/net.md", &work("The net", &[("quiet_days", "60")]));
    s.commit_on("2025-12-01", "store: the pages");
    s.write("projects/jib.md", &page("The jib", "project", "active", "2026-01-04", &[]));
    s.commit_all_past_the_gate("projects: 1 file");
    let s = s.with_dstask();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("Quiet for 35 days");
    row_offers(&mut client, "Route planner", &[SET_FIRST, GIVE, "Put in focus", "It is blocked", ALL_DONE, ASIDE]);
    at(&mut client, &web, "lists/projects");
    row_offers(&mut client, "Route planner", &[SET_FIRST, GIVE, "Put in focus", "It is blocked", ALL_DONE, ASIDE]);
    for (row, blocks) in [("The jib", "It is blocked"), ("The net", "It is blocked"), ("The oar", "Not blocked any more")] {
        row_offers(&mut client, row, &[SET_FIRST, GIVE, "Put in focus", blocks, ALL_DONE]);
    }
    client.open_menu_of("Route planner");
    pick(&mut client, ASIDE);
    answers(&mut client, "“Route planner” is set aside");
    let now = s.read(ROUTE);
    assert!(now.contains("\nstatus: archived\n") && !now.contains("finished"), "{now}");
    assert_eq!(committed(&s, &format!("HEAD:{ROUTE}")), now);
    assert_eq!(entries(&committed(&s, &format!("HEAD:{LOG}"))), [entry("set aside")]);
    assert_eq!(touched(&s), [LOG, ROUTE], "the file stays where it is");
    left_the_day(&mut client, "Route planner");

    at(&mut client, &web, "projects/mast.md");
    status(&mut client, "Active", ASIDE);
    answers(&mut client, "“The mast” is set aside");
    assert!(s.read("projects/mast.md").contains("\nstatus: archived\n"));
    let both = ["- 2026-01-05 — [[mast]]: set aside".to_owned(), entry("set aside")];
    assert_eq!(entries(&committed(&s, &format!("HEAD:{LOG}"))), both);
    assert_eq!(entries(&s.read(LOG)), both);
}

#[test]
fn ac144d_finished_work_and_work_set_aside_is_opened_again_from_its_status() {
    let s = store_of(&[
        (ROUTE, unsaved("project", "Route planner", "done", &[("finished", "2025-12-03"), ("due", "2025-12-20")]).replacen("\nowner:", "\nattention: focus\nowner:", 1)),
        ("goals/sail.md", unsaved("goal", "Sail far", "archived", &[])),
    ]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let log = s.read(LOG);
    for (path, title, stands, to, line) in [
        (ROUTE, "Route planner", "Done", "Active", "\nstatus: active\n"),
        ("goals/sail.md", "Sail far", ASIDE, "Not started", "\nstatus: planned\n"),
    ] {
        at(&mut client, &web, path);
        assert_eq!(buttons(&mut client), json!([stands]), "{path}");
        let header = client.eval("document.querySelector('main header').innerText");
        assert!(!header.as_str().expect("a text").contains("In focus"), "closed work is not in focus: {header}");
        client.choose("button", stands);
        assert_eq!(items(&mut client), json!(["Active", "Blocked", "Not started"]), "{path}");
        client.press("Escape");
        no_menu(&mut client);
        let (was, before) = (s.read(path), commits(&s));
        status(&mut client, stands, to);
        answers(&mut client, &format!("“{title}” is open again"));
        let now = s.read(path);
        assert!(now.contains(line) && !now.contains("finished:"), "{now}");
        assert_eq!(now.contains("\nstarted: 2026-01-05\n"), to == "Active", "as pinax set writes it: {now}");
        assert_eq!(committed(&s, &format!("HEAD:{path}")), now);
        assert_eq!((touched(&s), commits(&s)), (vec![path.to_owned()], before + 1));
        client.until(&format!("{TREE}.includes({title:?})"));
        client.choose("button", UNDO);
        answers(&mut client, "Undone");
        assert_eq!(s.read(path), was);
    }
    assert_eq!(s.read(LOG), log, "opening again writes no entry");
}

type Makes<'m> = &'m dyn Fn(&mut Client);

#[test]
fn ac144e_undo_takes_back_the_fields_and_the_entry_together_and_leaves_none_of_its_own() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[]))]);
    let (_web, mut client) = on_page(&s, ROUTE);
    s.write(LOG, &s.read(LOG).replacen("\n- ", "\n- 2026-01-04 — nobody committed this\n- ", 1));
    let first = [ROUTE, LOG].map(|at| (s.read(at), committed(&s, &format!("HEAD:{at}"))));
    let set_aside = |client: &mut Client| status(client, "Active", ASIDE);
    let finished = |client: &mut Client| {
        step_dialog(client, STEP_DONE);
        client.choose("button", FINISH);
    };
    let changes: [(Makes<'_>, &str); 3] = [
        (&|client| next_step(client, STEP_DONE, ""), "Step done"),
        (&finished, "“Route planner” is done"),
        (&set_aside, "“Route planner” is set aside"),
    ];
    for (change, says) in changes {
        let before = commits(&s);
        change(&mut client);
        answers(&mut client, says);
        assert_ne!(s.read(LOG), first[1].0, "{says}");
        client.choose("button", UNDO);
        answers(&mut client, "Undone");
        let now = [ROUTE, LOG].map(|at| (s.read(at), committed(&s, &format!("HEAD:{at}"))));
        assert_eq!(now, first, "{says}");
        assert_eq!((touched(&s), commits(&s)), (vec![LOG.to_owned(), ROUTE.to_owned()], before + 2), "{says}");
    }

    next_step(&mut client, STEP_DONE, "Send the chart");
    answers(&mut client, "Step done, the next one is set");
    s.pinax(&["log", "[[route]]: seen by Ann"]).ok();
    s.pinax(&["commit", LOG]).ok();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let theirs = "- 2026-01-05 — [[route]]: seen by Ann";
    assert_eq!(entries(&s.read(LOG)), [theirs, "- 2026-01-04 — nobody committed this"]);
    assert_eq!(s.read(ROUTE), first[0].0);
}

#[test]
fn ac144e_undo_is_refused_when_the_entry_is_no_longer_in_the_log_as_it_was_written() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[]))]);
    let (_web, mut client) = on_page(&s, ROUTE);
    let done = entry(&format!("done: {STEP}"));
    for (rewritten, step, next) in [(format!("{done}, at last"), STEP, "Send the chart"), (String::new(), "Send the chart", "Call Ann")] {
        next_step(&mut client, STEP_DONE, next);
        client.shows(&format!("done: {step}"));
        let mine = entry(&format!("done: {step}"));
        let log = s.read(LOG);
        assert!(log.contains(&mine), "{log}");
        s.write(LOG, &log.replace(&mine, &rewritten));
        let before = state(&s);
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes('changed since')"));
        stopped(&mut client, &["changed since"]);
        assert_eq!(state(&s), before, "{rewritten:?}");
        s.pinax(&["commit", LOG]).ok();
    }
}

#[test]
fn ac144e_undo_is_refused_whole_when_a_field_changed_since_and_waits_for_a_session_that_staged_the_log() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[]))]);
    let (_web, mut client) = on_page(&s, ROUTE);
    next_step(&mut client, STEP_DONE, "Send the chart");
    answers(&mut client, "Step done, the next one is set");
    let held = s.read(LOG);
    s.stage(LOG, &(held.clone() + "- 2026-01-04 — about to be saved\n"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('a session is about to save it')"));
    assert_eq!(state(&s), before, "a log another session staged is not committed by an undo");
    s.pinax(&["commit", LOG]).ok();
    s.write(ROUTE, &s.read(ROUTE).replace("next: Send the chart", "next: Send the tide tables"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('changed since')"));
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before, "neither the step nor the entry");

    status(&mut client, "Active", "Done");
    answers(&mut client, "“Route planner” is done");
    s.write(ROUTE, &s.read(ROUTE).replace("finished: 2026-01-05", "finished: 2026-01-02"));
    let before = state(&s);
    client.choose("button", UNDO);
    client.until(&format!("{SAID}.includes('changed since')"));
    stopped(&mut client, &["changed since"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac144f_a_step_is_done_and_undone_and_the_whole_finished_by_keyboard_alone() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[("due", "2026-01-08")]))]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    tab_to(&mut client, "document.activeElement.closest('li')?.textContent.includes('Route planner') && document.activeElement.matches('[aria-haspopup]')");
    client.press("Enter");
    client.until(&format!("{FOCUSED} === '{WHAT_NEXT}'"));
    client.press("Enter");
    client.until(STEP_FIELD);
    client.press("Escape");
    client.until("document.activeElement.matches('[aria-haspopup]')");
    client.press("Enter");
    client.until(&format!("{FOCUSED} === '{WHAT_NEXT}'"));
    client.press("Enter");
    client.until(STEP_FIELD);
    client.keys("Send the chart");
    client.press("Enter");
    answers(&mut client, "Step done, the next one is set");
    client.until("document.activeElement.matches('[aria-haspopup]')");
    client.press("Control+z");
    answers(&mut client, "Undone");
    assert!(s.read(ROUTE).contains(&format!("\nnext: {STEP}\n")));

    at(&mut client, &web, ROUTE);
    tab_to(&mut client, &format!("{FOCUSED} === '{STEP_DONE}'"));
    client.press("Enter");
    client.until(STEP_FIELD);
    tab_to(&mut client, &format!("{FOCUSED} === '{FINISH}'"));
    client.press("Enter");
    answers(&mut client, "“Route planner” is done");
    client.until("document.activeElement !== document.body");
    tab_to(&mut client, &format!("{FOCUSED} === 'Done'"));
    client.press("Enter");
    client.until(&format!("{FOCUSED} === 'Active'"));
    client.press("Enter");
    answers(&mut client, "“Route planner” is open again");
}

const PAT: &str = "resources/pat-doe.md";

const PROMISES: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\ntimeout_seconds = 2\n\
                        [day]\npick_max = 2\nfocus_reserve = 0\n";

const MINE: [&str; 2] = ["they-wait", "pat-doe"];

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const ROTA: &str = "Send the rota";

const NOTES: &str = "Write the notes";

const NAMES: &str = "Two names";

const WAITING: &str = "Waiting and blocked";

const MARKS: [&str; 4] = ["New", "Changed just now", "Changed", "Just added"];

fn promising_in(s: Sandbox, pages: &[(&str, String)]) -> Sandbox {
    s.hooked_store();
    let pat = unsaved("resource", "Pat Doe", "active", &[("tags", "[person]")]);
    kept(&s, &[&[("pinax.toml", PROMISES.to_owned()), (PAT, pat)], pages].concat());
    s.keep_tasks();
    s
}

fn promising(pages: &[(&str, String)]) -> Sandbox {
    promising_in(Sandbox::new().at(NOW).with_dstask_between(), pages)
}

fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

fn is_open(s: &Sandbox, uuid: &str) -> bool {
    s.kept_task(uuid)["status"] != "resolved"
}

fn finishes(s: &Sandbox, uuid: &str) {
    s.pinax(&["task", "done", uuid]).ok();
}

fn task_history(s: &Sandbox) -> String {
    s.runner("git").cwd(&s.real().join("dstask")).run(&["log", "--all", "--format=%H %s"]).ok().stdout
}

#[track_caller]
fn settle(client: &mut Client, how: &str, text: &str) {
    client.choose("button", &format!("{how}: {text}"));
}

fn after(client: &mut Client, leaf: &str) -> String {
    let leaves = client.leaves();
    let at = leaves.iter().rposition(|held| held == leaf).unwrap_or_else(|| panic!("no {leaf:?}: {leaves:?}"));
    leaves[at + 1].clone()
}

#[track_caller]
fn has_no_mark(client: &mut Client, when: &str) {
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str())), "{when}: {leaves:?}");
}

const AT_THE_END: &str = "((row) => {
    const li = [...document.querySelectorAll('main li')]
        .find((at) => at.checkVisibility() && [...at.querySelectorAll('*')].some((one) => one.textContent.trim() === row));
    const button = li.querySelector('button:not([aria-haspopup])');
    if (!button) return null;
    let seen = getComputedStyle(button).visibility === 'visible' ? 1 : 0;
    for (let at = button; at !== li; at = at.parentElement) seen *= Number(getComputedStyle(at).opacity);
    const time = [...li.querySelectorAll('*')].find((at) => /^(Owed for|For|Due)/.test(at.textContent));
    return {
        seen: seen === 1,
        tick: button.querySelector('svg') !== null && button.innerText.trim() === '',
        last: button.getBoundingClientRect().left >= time.getBoundingClientRect().right,
    };
})";

fn at_the_end(client: &mut Client, row: &str) -> Value {
    client.eval(&format!("{AT_THE_END}({row:?})"))
}

#[test]
fn ac145a_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow() {
    let s = promising(&[(ROUTE, route("2026-01-01")), ("projects/mast.md", unsaved("project", "The mast", "blocked", &[]))]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let both = s.keeps_task("The ledger", &["they-wait", "i-wait", "pat-doe"], "2025-12-24");
    let names = s.keeps_task(NAMES, &THEIRS, "2025-12-30");
    let rope = s.keeps_task("Buy the rope", &[], "2025-12-30");
    s.rewrite_task(&rope, "pending", |line| line.starts_with("due: ").then(|| "due: 2026-01-07T00:00:00Z".to_owned()));
    s.keeps_task("Lend the drill", &MINE, "2026-01-03");
    let paint = s.keeps_task("Sort the paint", &[], "2025-12-30");
    s.rewrite_task(&paint, "pending", |line| line.starts_with("due: ").then(|| "due: 2026-01-18T00:00:00Z".to_owned()));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    client.point_away();
    assert_eq!(under_today(&mut client), "One thing is late, three have been owed too long and one is due within a week.");
    assert_eq!(after(&mut client, "Late"), "4");
    client.eval("document.querySelectorAll('main section').forEach((at) => {
        if (!at.textContent.startsWith('Late')) [...at.querySelectorAll('button')].filter((one) => one.textContent.startsWith('Show')).forEach((one) => one.click());
    })");
    client.shows("Buy the rope");
    let there = json!({"seen": true, "tick": true, "last": true});
    for row in [ROTA, NAMES, "Buy the rope", "Lend the drill", "Sort the paint"] {
        assert_eq!(at_the_end(&mut client, row), there, "{row}");
    }
    client.offers("button", "Sent: Lend the drill");
    client.offers("button", "Done: Sort the paint");
    for row in ["Route planner", "The mast"] {
        assert_eq!(at_the_end(&mut client, row), Value::Null, "{row} is no task");
    }
    assert!(!client.text().contains(NOTES), "it is behind Show more: {}", client.text());

    let before = state(&s);
    settle(&mut client, "Sent", ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    assert!(!late(&mut client).contains(&ROTA.to_owned()), "{}", client.text());
    client.shows(NOTES);
    assert_eq!(after(&mut client, "Late"), "3");
    assert_eq!(under_today(&mut client), "One thing is late, two have been owed too long and one is due within a week.");
    has_no_mark(&mut client, "a row that moved up");
    settle(&mut client, "Got it", NAMES);
    answers(&mut client, &format!("Got it: {NAMES}"));
    assert!(!client.items(WAITING).concat().contains(&NAMES.to_owned()), "{}", client.text());
    assert_eq!(after(&mut client, WAITING), "1");
    settle(&mut client, "Done", "Buy the rope");
    answers(&mut client, "Done: Buy the rope");
    client.gone("Soon");
    assert!(!client.items("Soon").concat().contains(&"Buy the rope".to_owned()), "{}", client.text());
    assert_eq!(under_today(&mut client), "One thing is late and two have been owed too long.");
    settle(&mut client, "Sent", NOTES);
    answers(&mut client, &format!("Sent: {NOTES}"));
    client.shows("The ledger");
    settle(&mut client, "Sent", "The ledger");
    answers(&mut client, "Sent: The ledger");
    assert_eq!(under_today(&mut client), "One thing is late.");
    client.choose("button", UNDO);
    client.gone("Sent: The ledger");
    client.until("document.querySelector('main').textContent.includes('The ledger')");
    has_no_mark(&mut client, "a row an undo put back");
    assert_eq!(after(&mut client, "Late"), "2");
    assert_eq!(under_today(&mut client), "One thing is late and one has been owed too long.");
    assert_eq!(state(&s), before, "nothing is written in the store");
    assert_eq!([&rota, &notes, &both, &names, &rope].map(|uuid| is_open(&s, uuid)), [false, false, true, false, false]);

    s.write(ROUTE, &route("2026-01-02"));
    client.shows(MARKS[1]);
    let marked = client.leaves().iter().filter(|leaf| MARKS.contains(&leaf.as_str())).count();
    assert_eq!(marked, 1, "what another changed is marked, and that alone: {}", client.text());
}

fn under_today(client: &mut Client) -> String {
    after(client, TODAY)
}

#[test]
fn ac145b_undo_makes_the_task_what_it_was_and_keeps_every_other_change() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    let mut other = s.client();
    other.open_let_in_as(&mut client, web.origin());
    other.shows(ROTA);
    s.pinax(&["task", "set", &rota, "--due", "2026-01-20", "--tag", "harbour"]).ok();
    s.pinax(&["task", "start", &rota]).ok();
    let was = s.kept_task(&rota);
    settle(&mut client, "Sent", ROTA);
    let green = format!("Sent: {ROTA}");
    answers(&mut client, &green);
    client.until(&format!("{FOOT}({green:?})"));
    assert_eq!(tint(&mut client, &green), "green");
    assert!(!is_open(&s, &rota));
    other.reload();
    other.shows(NOTES);
    assert!(!other.text().contains(ROTA), "another window follows with its next load: {}", other.text());

    let late = s.keeps_task("Added since", &MINE, "2026-01-02");
    s.pinax(&["task", "set", &notes, "--tag", "later"]).ok();
    let already = client.traffic().len();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    client.offers("button", &format!("Sent: {ROTA}"));
    assert!(!client.leaves().contains(&UNDO.to_owned()), "an undo is not undone");
    s.write("projects/keel.md", &work("The keel", &[("due", "2026-01-08")]));
    other.shows("The keel");
    other.shows(ROTA);
    let now = s.kept_task(&rota);
    for key in ["status", "tags", "project", "due", "summary", "notes", "created", "resolved", "priority"] {
        assert_eq!(now[key], was[key], "{key}");
    }
    assert!(is_open(&s, &late));
    assert!(s.kept_task(&notes)["tags"].as_array().expect("tags").contains(&json!("later")));

    let is_an_undo = |heard: &Heard| heard.method == "POST";
    let undo = client.traffic().split_off(already).into_iter().find(is_an_undo).expect("the request that asked for the undo");
    finishes(&s, &rota);
    let history = task_history(&s);
    again(&mut client, &undo, &undo.posted);
    assert_eq!(task_history(&s), history, "a finishing is undone once");
}

fn settling(client: &mut Client, uuid: &str) -> Heard {
    let asks = |heard: &Heard| heard.method == "POST" && heard.posted.contains(uuid) && !heard.posted.contains("\"was\"");
    client.traffic().into_iter().rfind(asks).expect("the request that asked for it")
}

#[test]
fn ac145b_undo_takes_back_only_the_finishing_this_run_made() {
    let s = promising(&[]);
    let reopened: Meanwhile<'_> = &|s, uuid| {
        s.pinax(&["task", "reopen", uuid]).ok();
    };
    let finished_again: Meanwhile<'_> = &|s, uuid| {
        s.pinax(&["task", "reopen", uuid]).ok();
        finishes(s, uuid);
    };
    let noted: Meanwhile<'_> = &|s, uuid| {
        s.rewrite_task(uuid, "resolved", |line| line.starts_with("notes: ").then(|| "notes: by hand".to_owned()));
    };
    let since = "changed since it was finished";
    let cases = [
        (ROTA, reopened, "is open already", true),
        (NOTES, finished_again, since, false),
        ("The ledger", noted, since, false),
    ];
    let days = ["2025-12-20", "2025-12-21", "2025-12-22"];
    let tasks: Vec<String> = cases.iter().zip(days).map(|((text, ..), day)| s.keeps_task(text, &MINE, day)).collect();
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    client.click(BLOCKED_IN_FOCUS);
    for ((text, meanwhile, why, is_there), uuid) in cases.into_iter().zip(&tasks) {
        settle(&mut client, "Sent", text);
        answers(&mut client, &format!("Sent: {text}"));
        meanwhile(&s, uuid);
        let history = task_history(&s);
        client.choose("button", UNDO);
        stopped(&mut client, &[&format!("{} {why}", short(uuid)), "Nothing was changed"]);
        assert_eq!((task_history(&s), is_open(&s, uuid)), (history, is_there), "{text}");
        assert_eq!(late(&mut client).contains(&text.to_owned()), is_there, "the rows say what the tasks do: {text}");
    }
}

fn late(client: &mut Client) -> Vec<String> {
    client.items("Late").concat()
}

type Meanwhile<'m> = &'m dyn Fn(&Sandbox, &str);

#[test]
fn ac145c_what_stops_a_finishing_is_said_as_pinax_task_says_it_and_the_rows_say_what_the_tasks_do() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    s.keeps_task(NOTES, &MINE, "2025-12-22");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    let dir = s.real().join("dstask-between");
    let then_fails = format!(
        "dstask 1 done -- && echo show-open > {0}/verb && echo 'echo cannot say >&2; exit 1' > {0}/script",
        dir.display()
    );
    let id = short(&rota);
    let slow: Meanwhile<'_> = &|s, _| s.before_the_next("done", "kill -STOP $PPID");
    let late_to_say: Meanwhile<'_> = &|s, _| s.before_the_next("done", "dstask 1 done -- && kill -STOP $PPID");
    let lost: Meanwhile<'_> =
        &|s, _| s.before_the_next("done", "dstask 1 done -- >/dev/null 2>&1 && echo lost >&2 && exit 1");
    let refuses: Meanwhile<'_> = &|s, _| s.before_the_next("done", "echo 'cannot do it' >&2; exit 1");
    let half: Meanwhile<'_> = &|s, _| s.before_the_next("done", &then_fails);
        let timed_out = ["tasks unavailable: ", "timed out after 2s — check dstask and DSTASK_GIT_REPO"];
    for (meanwhile, words, is_there) in [
        (slow, &timed_out[..], true),
        (late_to_say, &timed_out, false),
        (lost, &["tasks unavailable: lost — check dstask and DSTASK_GIT_REPO"], false),
        (refuses, &["tasks unavailable: cannot do it — check dstask and DSTASK_GIT_REPO"], true),
        (half, &["tasks unavailable: cannot say — check dstask and DSTASK_GIT_REPO"], false),
    ] {
        client.reload();
        client.shows(ROTA);
        meanwhile(&s, &rota);
        settle(&mut client, "Sent", ROTA);
        stopped(&mut client, words);
        assert_eq!(late(&mut client).contains(&ROTA.to_owned()), is_there, "{words:?}: {}", client.text());
        assert_eq!(is_open(&s, &rota), is_there, "{words:?}");
        assert!(late(&mut client).contains(&NOTES.to_owned()), "{words:?}: {}", client.text());
        assert!(!client.text().contains("Nothing was changed"), "Pinax cannot say so: {}", client.text());
        if !is_there {
            s.pinax(&["task", "reopen", &rota]).ok();
        }
    }
    client.reload();
    client.shows(ROTA);
    s.dstask(&["git", "rm", "-q", &format!("pending/{rota}.yml")]);
    s.dstask(&["git", "commit", "-qm", "another program"]);
    settle(&mut client, "Sent", ROTA);
    stopped(&mut client, &["Nothing was changed", &format!("no task {id}")]);
    assert!(s.pinax(&["task", "done", &id]).code(1).stderr.contains(&format!("no task {id}")));
    assert!(!late(&mut client).contains(&ROTA.to_owned()), "{}", client.text());
}

#[test]
fn ac145c_with_the_task_program_off_or_absent_the_red_line_says_so_and_no_task_is_shown() {
    let s = promising_in(Sandbox::new().at(NOW), &[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    let (repo, away) = (s.real().join("dstask"), s.real().join("away"));
    fs::rename(&repo, &away).expect("the tasks moved away");
    settle(&mut client, "Sent", ROTA);
    let said = s.pinax(&["task", "done", &rota]).code(1).stderr;
    let said = said.lines().last().expect("a line").strip_prefix("pinax: ").expect("a refusal").to_owned();
    assert!(said.starts_with("tasks absent: "), "{said}");
    stopped(&mut client, &[&said, "Nothing was changed"]);
    assert!(!late(&mut client).contains(&ROTA.to_owned()), "{}", client.text());
    fs::rename(&away, &repo).expect("the tasks back");
    client.reload();
    client.shows(ROTA);
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    settle(&mut client, "Sent", ROTA);
    stopped(&mut client, &["tasks off: local.toml — set tasks.enabled = true in local.toml", "Nothing was changed"]);
    client.until(&format!("!document.querySelector('main').textContent.includes({ROTA:?})"));
    assert!(is_open(&s, &rota));
}

#[test]
fn ac145c_a_task_finished_elsewhere_leaves_with_no_red_line_and_a_second_click_changes_nothing_more() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let [first, names, second, _] =
        [("First", "2025-12-21"), (NAMES, "2025-12-22"), ("Second", "2025-12-23"), ("Third", "2025-12-24")]
        .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    finishes(&s, &rota);
    let history = task_history(&s);
    settle(&mut client, "Sent", ROTA);
    client.until(&format!("!document.querySelector('main').textContent.includes({ROTA:?})"));
    assert_eq!(said(&mut client).trim(), "");
    assert_eq!(task_history(&s), history);
    s.before_the_next("done", "dstask 2 done --");
    settle(&mut client, "Sent", NOTES);
    client.until(&format!("!document.querySelector('main').textContent.includes({NOTES:?})"));
    assert!(!is_open(&s, &notes));
    assert!(!client.leaves().contains(&UNDO.to_owned()), "another finished it: {}", client.text());

    settle(&mut client, "Got it", "First");
    answers(&mut client, "Got it: First");
    let asked = settling(&mut client, &first);
    let path = asked.url.strip_prefix(web.origin()).expect("a path of the app");
    let is_asked = |heard: &Heard| heard.method == "POST" && heard.url == asked.url;
    let count = client.traffic().iter().filter(|heard| is_asked(heard)).count();
    client.hold_answers(path);
    let press = |times: &str| {
        format!(
            "(() => {{
                const row = [...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.querySelector('button'));
                const button = row.querySelector('button');
                for (const detail of {times}) button.dispatchEvent(new MouseEvent('click', {{ bubbles: true, cancelable: true, detail }}));
                return row.textContent;
            }})()"
        )
    };
    let pressed = client.eval(&press("[1, 1]"));
    assert!(pressed.as_str().is_some_and(|row| row.contains(NAMES)), "{pressed}");
    answers(&mut client, SAVING);
    client.let_answers_come();
    answers(&mut client, &format!("Got it: {NAMES}"));
    assert!(!is_open(&s, &names));
    let pressed = client.eval(&press("[2]"));
    assert!(pressed.as_str().is_some_and(|row| row.contains("Second")), "the row that moved up: {pressed}");
    settle(&mut client, "Got it", "Third");
    answers(&mut client, "Got it: Third");
    assert!(is_open(&s, &second), "the second press of a double click settles nothing");
    let now = client.traffic().iter().filter(|heard| is_asked(heard)).count();
    assert_eq!(now, count + 2, "one request for the two clicks, none for the second press, one for the last");
}

#[test]
fn ac145c_a_store_locked_meanwhile_finishes_no_task_and_says_how_to_unlock_it() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    settle(&mut client, "Sent", NOTES);
    answers(&mut client, &format!("Sent: {NOTES}"));
    let url = settling(&mut client, &notes).url;
    client.hold_answers(url.strip_prefix(web.origin()).expect("a path of the app"));
    settle(&mut client, "Sent", ROTA);
    s.pinax(&["encrypt", "--lock"]).ok();
    client.shows("Your store is locked");
    client.let_answers_come();
    client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
    stopped(&mut client, &["store is locked", "Nothing was changed"]);
    let text = client.text();
    assert!(!text.contains(ROTA) && !text.contains(NOTES), "a locked store's screen names no task: {text}");
    assert!(is_open(&s, &rota));
}

#[test]
fn ac145c_an_undo_the_task_program_did_not_carry_out_says_why_and_can_be_asked_again() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    settle(&mut client, "Sent", ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    s.before_the_next("show-resolved", "echo 'cannot say' >&2; exit 1");
    client.choose("button", UNDO);
    answers(&mut client, "tasks unavailable: cannot say — check dstask and DSTASK_GIT_REPO");
    assert_eq!(tint(&mut client, "cannot say"), "red");
    assert!(!is_open(&s, &rota));
    client.eval("document.activeElement.blur()");
    client.press("Control+z");
    answers(&mut client, "Undone");
    client.shows(ROTA);
    assert!(is_open(&s, &rota));
}

#[track_caller]
fn kept_out(client: &mut Client, asked: &Heard) {
    let headers = sent(asked);
    let but = |name: &str, value: Option<&str>| -> Vec<(String, String)> {
        let kept = headers.iter().filter(|(k, _)| k != name).cloned();
        kept.chain(value.map(|value| (name.to_owned(), value.to_owned()))).collect()
    };
    for headers in [
        but("authorization", None),
        but("authorization", Some("Bearer 0000")),
        but("origin", Some("http://evil.example")),
        but("host", Some("evil.example")),
        but("sec-fetch-site", Some("cross-site")),
    ] {
        let said = client.request_with(&asked.method, &asked.url, &headers, &asked.posted).expect("an answer");
        assert_eq!(said.status, 403, "{headers:?}");
    }
}

#[test]
fn ac145d_a_request_names_one_task_by_its_whole_id_and_finishes_it_and_nothing_else() {
    let s = promising(&[]);
    let far = s.real().join("far.git");
    s.runner("git").run(&["init", "-q", "--bare", far.to_str().expect("UTF-8")]).ok();
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    s.dstask(&["git", "remote", "add", "origin", far.to_str().expect("UTF-8")]);
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    settle(&mut client, "Sent", ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    let asked = settling(&mut client, &rota);
    let already = client.traffic().len();
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    let undo = client.traffic().split_off(already).into_iter().find(|heard| heard.method == "POST").expect("the undo's request");
    kept_out(&mut client, &asked);
    assert!(is_open(&s, &rota));
    settle(&mut client, "Sent", ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    let undoes = |heard: &Heard| {
        let answer: Value = serde_json::from_str(&heard.body).expect("JSON");
        answer["made"]["undo"].as_str().expect("what undoes it").to_owned()
    };
    let this_time = undoes(&settling(&mut client, &rota));
    let undo = Heard { posted: undo.posted.replace(&undoes(&asked), &this_time), ..undo };
    kept_out(&mut client, &undo);
    assert!(!is_open(&s, &rota));
    assert_eq!(again(&mut client, &undo, &undo.posted), 200, "the same request, its headers unchanged, undoes it");
    assert!(is_open(&s, &rota));
    let before = (task_history(&s), state(&s));
    let headers = sent(&asked);
    let got = client.request_with("GET", &asked.url, &headers, "").expect("an answer");
    assert_eq!(got.status, 405);
    let (verb, _) = asked.posted.split_once(&rota).expect("the id is whole");
    for body in [
        String::new(),
        "{}".to_owned(),
        json!([rota]).to_string(),
        asked.posted.replace(&format!("\"{rota}\""), &json!([rota, notes]).to_string()),
        asked.posted.replacen('{', "{\"tags\":[\"x\"],", 1),
        format!("{{\"start\":\"{rota}\"}}"),
        format!("{{\"stop\":\"{rota}\"}}"),
        "{\"add\":\"A task\"}".to_owned(),
    ] {
        let status = again(&mut client, &asked, &body);
        assert!((400..500).contains(&status), "{body}: {status}");
    }
    for id in ["", "1", &rota[..8], &rota[..35], &short(&rota), &format!("{rota} --"), "ffffffff-ffff-4fff-8fff-ffffffffffff"] {
        again(&mut client, &asked, &asked.posted.replace(&rota, id));
        assert_eq!(task_history(&s), before.0, "{id:?} after {verb}");
    }
    assert_eq!((task_history(&s), state(&s)), before);
    let refs = s.runner("git").cwd(&far).run(&["for-each-ref"]).ok().stdout;
    assert_eq!(refs, "", "no task is sent anywhere");
    assert_eq!(again(&mut client, &asked, &asked.posted), 200, "the same request, unchanged, finishes it");
    assert_eq!((is_open(&s, &rota), is_open(&s, &notes)), (false, true));
}

#[track_caller]
fn focus_is_on(client: &mut Client, row: &str) {
    client.until(&format!(
        "document.activeElement !== document.body && !document.activeElement.matches('h1, h2, h3')
            && document.activeElement.closest('main li')?.textContent.includes({row:?})"
    ));
}

#[track_caller]
fn heading_has_the_focus(client: &mut Client, heading: &str) {
    client.until(&format!("document.activeElement.matches('h1, h2, h3') && {FOCUSED} === {heading:?}"));
}

#[track_caller]
fn settle_by_key(client: &mut Client, row: &str) {
    tab_to(client, &format!("document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes({row:?})"));
    client.press("Enter");
}

#[test]
fn ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading() {
    let s = promising(&[("projects/mast.md", unsaved("project", "The mast", "blocked", &[]))]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let [first, second, third] = [("First", "2025-12-20"), ("Second", "2025-12-21"), ("Third", "2025-12-22")]
        .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows("Third");
    assert_eq!(after(&mut client, WAITING), "4");
    settle_by_key(&mut client, "First");
    answers(&mut client, "Got it: First");
    focus_is_on(&mut client, "Second");
    tab_to(&mut client, &format!("{FOCUSED} === '{UNDO}'"));
    client.press("Enter");
    answers(&mut client, "Undone");
    focus_is_on(&mut client, "First");
    client.press("Enter");
    answers(&mut client, "Got it: First");
    focus_is_on(&mut client, "Second");
    client.press("Tab");
    focus_is_on(&mut client, "Third");
    client.press("Enter");
    answers(&mut client, "Got it: Third");
    focus_is_on(&mut client, "Second");
    client.press("Enter");
    answers(&mut client, "Got it: Second");
    focus_is_on(&mut client, "The mast");
    assert_eq!([&first, &second, &third].map(|uuid| is_open(&s, uuid)), [false; 3]);

    client.reload();
    client.shows(ROTA);
    settle_by_key(&mut client, ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    heading_has_the_focus(&mut client, TODAY);

    for (text, created) in [("One", "2025-12-20"), (NOTES, "2025-12-21"), ("Three", "2025-12-22")] {
        s.keeps_task(text, &MINE, created);
    }
    s.keeps_task(NAMES, &THEIRS, "2025-12-22");
    at(&mut client, &web, PAT);
    settle_by_key(&mut client, "One");
    answers(&mut client, "Sent: One");
    focus_is_on(&mut client, NOTES);
    client.press("Tab");
    focus_is_on(&mut client, "Three");
    client.press("Enter");
    answers(&mut client, "Sent: Three");
    focus_is_on(&mut client, NOTES);
    client.press("Enter");
    answers(&mut client, &format!("Sent: {NOTES}"));
    heading_has_the_focus(&mut client, "You owe Pat");
}

#[test]
fn ac145e_a_held_key_settles_nothing_and_a_row_with_no_button_is_no_next_row() {
    let s = promising(&[]);
    let [_, second, _] = [("First", "2025-12-20"), ("Second", "2025-12-21"), ("Third", "2025-12-22")]
        .map(|(text, created)| s.keeps_task(text, &MINE, created));
    let (_web, mut client) = on_page(&s, PAT);
    client.shows("Third");
    finishes(&s, &second);
    s.write("projects/keel.md", &(work("The keel", &[]) + "\nWith [[pat-doe]].\n"));
    client.shows("Removed");
    tab_to(&mut client, "document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes('First')");
    let held = "((key) => !document.activeElement.dispatchEvent(
        new KeyboardEvent('keydown', { key, repeat: true, bubbles: true, cancelable: true })))";
    let stops = ["Enter", " ", "Tab", "ArrowDown"].map(|key| client.eval(&format!("{held}({key:?})")));
    assert_eq!(stops, [true, true, false, false].map(Value::from));
    client.press("Enter");
    answers(&mut client, "Sent: First");
    focus_is_on(&mut client, "Third");
}

struct Watched<'w> {
    client: &'w mut Client,
    app: Asking,
    news: usize,
}

impl Watched<'_> {
    #[track_caller]
    fn has_heard_all(&mut self) {
        let at = &self.app.get("/api/changes")["at"];
        self.client.until(&format!("asked.includes('/api/changes?since={at}')"));
    }

    #[track_caller]
    fn is_told_news(&mut self, s: &Sandbox) {
        self.news += 1;
        let (news, beside) = (format!("resources/news-{}.md", self.news), s.root().join("news.md"));
        fs::write(&beside, unsaved("resource", &format!("News {}", self.news), "active", &[])).expect("a file");
        fs::rename(&beside, s.store().join(&news)).expect("a page, whole at once");
        self.app.is_told_of(&news);
        self.has_heard_all();
    }

    #[track_caller]
    fn asked_since(&mut self, before: &Value) -> [usize; 2] {
        let asked = self.client.eval(&format!("asked.slice({before})"));
        let asked: Vec<&str> = asked.as_array().expect("a list").iter().filter_map(Value::as_str).collect();
        let of = |paths: &[&str]| asked.iter().filter(|at| paths.iter().any(|path| at.starts_with(path))).count();
        [of(&["/api/page", "/api/day", "/api/list"]), of(&["/api/side"])]
    }

    #[track_caller]
    fn asks_once(&mut self, s: &Sandbox, words: &str, change: impl FnOnce(&mut Client)) {
        let before = self.client.eval("asked.length");
        change(self.client);
        answers(self.client, words);
        self.has_heard_all();
        assert_eq!(self.asked_since(&before), [1, 1], "{words}: the screen and the side bar, once for the change");
        self.is_told_news(s);
        assert_eq!(self.asked_since(&before), [2, 2], "{words}: once more when the store changes again");
    }
}

#[test]
fn ac161a_after_a_change_its_window_asks_once_for_the_page_and_once_for_the_side_bar() {
    let meeting = path_of_meeting("n-abc123", "2026-01-12");
    let with = "parent: \"[[n-abc123]]\"\n";
    let planned = dated("Pat and me — 2026-01-12", "planned", "2026-01-12", &["event"], with) + "\n## Topics\n\n## Decisions\n";
    let s = promising(&[
        (ROUTE, route("2026-01-15").replace("\nowner: me", "\nnext: Ask\nowner: me")),
        ("resources/n-abc123.md", series_page("Pat and me", &["pat-doe"], "")),
        (&meeting, planned),
    ]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut client = opened(&s, &web);
    client.shows(ROTA);
    let undo = |client: &mut Client| client.choose("button", UNDO);
    let watched = |client: &mut Client| client.eval(LISTS_WHAT_IS_ASKED);

    watched(&mut client);
    let app = web.asked_beside(&s, &mut client);
    let mut on = Watched { client: &mut client, app, news: 0 };
    on.is_told_news(&s);
    on.asks_once(&s, &format!("Sent: {ROTA}"), |client| settle(client, "Sent", ROTA));
    on.asks_once(&s, "Undone", undo);

    on.client.follow("Route planner");
    on.client.offers("button", "Step done");
    on.is_told_news(&s);
    on.asks_once(&s, "is now blocked", |client| status(client, "Active", "Blocked"));
    on.asks_once(&s, "Undone", undo);
    on.asks_once(&s, "Step done, the next one is set", |client| {
        client.choose("button", "Step done");
        client.fill("What comes next?", "Rest");
        client.press("Enter");
    });

    at(on.client, &web, &meeting);
    watched(on.client);
    on.is_told_news(&s);
    on.asks_once(&s, "Topic added for 12 January", |client| {
        client.fill("Add a topic", "The rota");
        client.press("Enter");
    });
    on.asks_once(&s, "Undone", undo);

    at(on.client, &web, "lists/inbox");
    watched(on.client);
    on.is_told_news(&s);
    on.asks_once(&s, "Captured", |client| {
        client.choose("button", "Capture");
        client.fill("What is it?", "Mend the sail");
        client.press("Control+Enter");
    });
}

const IS_MARKED: &str = "(words) => [...document.querySelectorAll('mark')].some((at) => at.checkVisibility() && at.textContent.includes(words))";

#[track_caller]
fn is_marked(client: &mut Client, words: &str) {
    client.shows(words);
    client.until(&format!("({IS_MARKED})({words:?})"));
}

#[test]
fn ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window() {
    let (harbour, mast) = ("projects/harbour.md", "projects/mast.md");
    let of = |title: &str| unsaved("project", title, "active", &[]);
    let s = promising(&[(ROUTE, route("2026-01-15")), (harbour, of("The harbour")), (mast, of("The mast"))]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let s = s.with_git_that_lets_others_write();
    let (web, mut client) = on_page(&s, ROUTE);
    client.shows("Drawn by hand.");
    let mut other = s.client();
    other.open_let_in_as(&mut client, &format!("{}/{ROUTE}", web.origin()));
    other.shows("Drawn by hand.");
    s.others_write_during_the_next_commit(&format!(
        "sed -i 's/Drawn by hand/Drawn by an agent/' {ROUTE}; sed -i 's/The harbour/The old harbour/' {harbour}"
    ));
    status(&mut client, "Active", "Blocked");
    answers(&mut client, "“Route planner” is now blocked");
    for client in [&mut client, &mut other] {
        is_marked(client, "an agent");
        client.shows(harbour);
        client.shows("What it said before");
        client.shows("Blocked");
    }

    client.hold_answers("/api/page*");
    client.eval(LISTS_WHAT_IS_ASKED);
    status(&mut client, "Blocked", "Active");
    client.until("asked.some((at) => at.startsWith('/api/page'))");
    s.write(ROUTE, &s.read(ROUTE).replace("Drawn by an agent", "Drawn by two agents"));
    s.write(mast, &of("The old mast"));
    client.let_answers_come();
    for client in [&mut client, &mut other] {
        is_marked(client, "two agents");
        client.shows(mast);
    }

    let agents = |from: &str, to: &str| format!("sed -i 's/{from} agents/{to} agents/' {ROUTE}");
    s.others_write_during_the_next_commit(&agents("two", "three"));
    client.choose("button", UNDO);
    answers(&mut client, "Undone");
    is_marked(&mut client, "three agents");
    is_marked(&mut other, "three agents");

    s.others_write_during_the_next_commit(&agents("three", "four"));
    client.choose("button", "Capture");
    client.fill("What is it?", "Mend the sail");
    client.press("Control+Enter");
    answers(&mut client, "Captured");
    is_marked(&mut client, "four agents");
    is_marked(&mut other, "four agents");

    at(&mut client, &web, "");
    client.shows(ROTA);
    s.before_the_next("done", &format!("(cd '{}' && {})", s.store().display(), agents("four", "five")));
    settle(&mut client, "Sent", ROTA);
    answers(&mut client, &format!("Sent: {ROTA}"));
    client.shows(ROUTE);
    is_marked(&mut other, "five agents");
}
