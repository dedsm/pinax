use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::workload::page;
use pinax_spec::{Client, Heard, Sandbox, Serving, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-01-05T09:00:00Z";

const TODAY: &str = "Monday 5 January";

const ROUTE: &str = "projects/route.md";

const BODY: &str = "\n## Current state\n\nDrawn by hand.\n";

const GENERATED: [&str; 3] = ["index.md", "mocs/people.md", "mocs/orgs.md"];

const CHANGE: &str = "/api/change";

const UNDO: &str = "Undo";

const SAVING: &str = "Saving…";

const MOVE: &str = "Move the date…";

const BLOCKED_IN_FOCUS: &str = "Show 1 more";

const GIVE: &str = "Give it a date…";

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

fn commits(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

fn message(s: &Sandbox) -> String {
    s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end().to_owned()
}

fn committed(s: &Sandbox, at: &str) -> String {
    s.git(&["show", "--textconv", at]).ok().stdout
}

fn touched(s: &Sandbox) -> Vec<String> {
    let names = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
    names.lines().filter(|name| !GENERATED.contains(name)).map(str::to_owned).collect()
}

fn differences(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let text = s.git(&[&["diff", "--textconv", "-U0"], args].concat()).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

#[derive(Debug, PartialEq)]
struct State {
    head: String,
    index: String,
    files: BTreeMap<String, Vec<u8>>,
}

fn state(s: &Sandbox) -> State {
    State {
        head: s.git(&["rev-parse", "HEAD"]).ok().stdout,
        index: s.git(&["ls-files", "-s"]).ok().stdout,
        files: s.tree(),
    }
}

const SAID: &str = "[...document.querySelectorAll('[role=status], [role=alert], [aria-live]')].map((at) => at.textContent).join(' ')";

#[track_caller]
fn answers(client: &mut Client, words: &str) {
    client.shows(words);
    assert!(said(client).contains(words), "a screen reader is told {words:?}, not {:?}", said(client));
}

fn said(client: &mut Client) -> String {
    client.eval(SAID).as_str().expect("a text").to_owned()
}

const TINT: &str = "((words) => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found = [];
    while (walker.nextNode()) if (walker.currentNode.textContent.includes(words)) found.push(walker.currentNode.parentElement);
    let at = found.at(-1);
    while (getComputedStyle(at).backgroundColor === 'rgba(0, 0, 0, 0)') at = at.parentElement;
    const pen = new OffscreenCanvas(1, 1).getContext('2d');
    pen.fillStyle = getComputedStyle(at).backgroundColor;
    pen.fillRect(0, 0, 1, 1);
    const [red, green, blue] = pen.getImageData(0, 0, 1, 1).data;
    return red > green && red > blue ? 'red' : green > red && green > blue ? 'green' : [red, green, blue].join(' ');
})";

fn tint(client: &mut Client, words: &str) -> Value {
    client.eval(&format!("{TINT}({words:?})"))
}

#[track_caller]
fn stopped(client: &mut Client, words: &[&str]) {
    for word in words {
        answers(client, word);
    }
    assert_eq!(tint(client, words[0]), "red", "{words:?}");
    assert!(!client.leaves().contains(&UNDO.to_owned()), "nothing was changed: {}", client.text());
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
        ("projects/done.md", unsaved("project", "The keel", "done", &[("finished", "2025-12-03")])),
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
        ("projects/done.md", &[]),
        ("areas/sea.md", &[]),
        ("resources/tides.md", &[]),
    ] {
        at(&mut client, &web, path);
        assert_eq!(buttons(&mut client), json!(want), "{path}");
        let Some(status) = want.first() else { continue };
        client.choose("button", status);
        assert_eq!(items(&mut client), json!(["Active", "Blocked", "Not started"]), "{path}");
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
    row_offers(&mut client, "Route planner", &[MOVE, "Put in focus", "It is blocked"]);
    row_offers(&mut client, "The fleet", &[GIVE, "Take out of focus", "Not blocked any more"]);
    row_offers(&mut client, "Sail far", &[MOVE, "It is blocked"]);
    for row in ["The sea", "Buy the rope"] {
        assert_eq!(menu_of(&mut client, row), Value::Null, "{row} is none of these");
    }
    for (path, row, want) in [
        ("lists/projects", "Route planner", &[MOVE, "Put in focus", "It is blocked"][..]),
        ("lists/goals", "Sail far", &[MOVE, "It is blocked"]),
    ] {
        at(&mut client, &web, path);
        row_offers(&mut client, row, want);
    }
    at(&mut client, &web, "lists/areas");
    assert_eq!(menu_of(&mut client, "The sea"), Value::Null);

    for path in ["", "lists/projects"] {
        at(&mut client, &web, path);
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
        client.choose("button", date);
        dialog(&mut client);
        client.until("document.activeElement.matches('input[type=date]')");
        client.press("Enter");
        no_menu(&mut client);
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
    .findLast((at) => at.textContent.includes(words) && at.checkVisibility()).getBoundingClientRect())";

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
    client.until(&format!("/Done/.test({SAID})"));
    stopped(&mut client, &["Done"]);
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
    client.click("Start a session here");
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

fn sent(heard: &Heard) -> Vec<(String, String)> {
    let kept = heard.sent.iter().filter(|(name, _)| !name.starts_with(':') && name != "content-length");
    kept.cloned().collect()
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

const FOCUSED: &str = "document.activeElement?.textContent?.trim()";

#[track_caller]
fn tab_to(client: &mut Client, js: &str) {
    for _ in 0..80 {
        if client.eval(js) == true {
            return;
        }
        client.press("Tab");
    }
    panic!("Tab never reached {js}: {}", client.text());
}

#[test]
fn ac143k_every_change_and_its_undo_are_made_by_keyboard_alone() {
    let s = store();
    let (_web, mut client) = on_page(&s, ROUTE);
    tab_to(&mut client, &format!("{FOCUSED} === 'Active'"));
    client.press("Enter");
    items(&mut client);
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
fn ac143k_no_wcag_violation_in_light_or_dark_with_the_menus_the_dialog_and_the_lines_open() {
    let s = rowed();
    let web = s.serve(&[]);
    let mut keys = opened(&s, &web);
    for (scheme, width) in [("light", 1440), ("dark", 1440), ("light", 760), ("dark", 760)] {
        let mut client = s.client();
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
        clean(&mut client, "the day");
        client.open_menu_of("Route planner");
        items(&mut client);
        clean(&mut client, "a row's menu");
        pick(&mut client, MOVE);
        dialog(&mut client);
        clean(&mut client, "the dialog");
        client.press("Escape");
        client.until("document.querySelector('[role=dialog]') === null");
        at(&mut client, &web, ROUTE);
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
