use std::fs;

use pinax_spec::changing::{FOCUSED, UNDO, answers, commits, done, said, state, tab_to, touched};
use pinax_spec::inbox::{FLEET, LOG, ROUTE, SAIL};
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{Part, Reading, at, field, focus_where, script, text_of, the_box, the_date, the_page};
use pinax_spec::walking::step;
use pinax_spec::work_changed::{
    CHANGE, COMES_NEXT, DUE, FINISH, FOOT, HARBOUR, JIB, JUDGED, KEEL, LOCK, MAST, NOW, OAR, PLACE, RAISE, SEA, SHELF,
    SHOWS_ALL, STEP, STEP_DONE, STEP_FIELD, TIDES, TODAY, a_date_is_asked_for, a_step, aside, asked, due, entries,
    finish, focus, goes_to_and_enters, head, in_focus, is_a_program, is_clean, is_undone, kept, moved, moved_two_weeks,
    on_what_says, pick, puts, puts_back, reopen, saved, standing, starts, status, step_dialog, stepped, stepping,
    store_of, that_links, the_work, to, to_page, undone, unsaved, with_a_step, work,
};
use pinax_spec::workload::page;
use pinax_spec::{Client, Sandbox, task};
use serde_json::{Value, json};

const MOVE: &str = "Move the date…";

const GIVE: &str = "Give it a date…";

const QUOTED: &str = "Send \"the chart\": 2 copies #1";

const SET_STEP: &str = "Set the next step";

const WHAT_NEXT: &str = "Step done, what next…";

const SET_FIRST: &str = "Set the next step…";

const ALL_DONE: &str = "All of it is done";

const ASIDE: &str = "Set aside";

const THEIRS_IN_THE_LOG: &str = "- 2026-01-04 — nobody committed this";

fn status_of(s: &Sandbox) -> String {
    s.git(&["status", "--porcelain"]).ok().stdout
}

struct Change {
    name: &'static str,
    path: &'static str,
    asks: fn() -> Value,
    by: &'static [&'static [&'static str]],
    rewrites: Option<[&'static str; 2]>,
    entry: Option<&'static str>,
    said: &'static str,
    holds: &'static [&'static str],
    lacks: &'static [&'static str],
}

impl Change {
    fn has_a_twin(&self) -> bool {
        !self.by.is_empty()
    }
}

const CHANGES: [Change; 24] = [
    Change {
        name: "active",
        path: MAST,
        asks: || standing("waiting", "active"),
        by: &[&["set", "mast", "status", "active"]],
        rewrites: None,
        entry: None,
        said: "“The mast” is now active",
        holds: &["\nstatus: active\n", "\nstarted: 2026-01-05\n"],
        lacks: &[],
    },
    Change {
        name: "blocked",
        path: ROUTE,
        asks: || standing("active", "blocked"),
        by: &[&["set", "route", "status", "blocked"]],
        rewrites: None,
        entry: None,
        said: "“Route planner” is now blocked",
        holds: &["\nstatus: blocked\n"],
        lacks: &[],
    },
    Change {
        name: "not started",
        path: JIB,
        asks: || standing("blocked", "waiting"),
        by: &[&["set", "jib", "status", "planned"]],
        rewrites: None,
        entry: None,
        said: "“The jib” is now not started",
        holds: &["\nstatus: planned\n"],
        lacks: &[],
    },
    Change {
        name: "in focus",
        path: ROUTE,
        asks: || focus(true),
        by: &[&["set", "route", "attention", "focus"]],
        rewrites: None,
        entry: None,
        said: "“Route planner” is now in focus",
        holds: &["\nattention: focus\n"],
        lacks: &[],
    },
    Change {
        name: "out of focus",
        path: JIB,
        asks: || focus(false),
        by: &[&["unset", "jib", "attention"]],
        rewrites: None,
        entry: None,
        said: "“The jib” is no longer in focus",
        holds: &[],
        lacks: &["attention"],
    },
    Change {
        name: "a date",
        path: MAST,
        asks: || due(None, Some("2026-01-29")),
        by: &[&["set", "mast", "due", "2026-01-29"]],
        rewrites: None,
        entry: None,
        said: "Due on 29 January",
        holds: &["\ndue: 2026-01-29\n"],
        lacks: &[],
    },
    Change {
        name: "another date",
        path: ROUTE,
        asks: || due(Some(DUE.1), Some("2026-01-29")),
        by: &[&["set", "route", "due", "2026-01-29"]],
        rewrites: None,
        entry: None,
        said: "Moved to 29 January",
        holds: &["\ndue: 2026-01-29\n"],
        lacks: &[],
    },
    Change {
        name: "no date",
        path: ROUTE,
        asks: || due(Some(DUE.1), None),
        by: &[&["unset", "route", "due"]],
        rewrites: None,
        entry: None,
        said: "It has no date any more",
        holds: &[],
        lacks: &["\ndue:"],
    },
    Change {
        name: "a step and the next",
        path: ROUTE,
        asks: || stepped(Some(STEP), Some(QUOTED)),
        by: &[&["set", "route", "next", QUOTED]],
        rewrites: Some([HARBOUR, "**Next:** Send \"the chart\": 2 copies #1"]),
        entry: Some("done: Ask the harbour"),
        said: "Step done, the next one is set",
        holds: &["\n**Next:** Send \"the chart\": 2 copies #1\n", "\n**Next:** Ask the port\n"],
        lacks: &[],
    },
    Change {
        name: "a step to be done again",
        path: OAR,
        asks: || stepped(Some(STEP), Some(STEP)),
        by: &[&["set", "oar", "next", STEP]],
        rewrites: None,
        entry: Some("done: Ask the harbour"),
        said: "Step done, the next one is set",
        holds: &["\nnext: Ask the harbour\n"],
        lacks: &[],
    },
    Change {
        name: "a step and none next",
        path: ROUTE,
        asks: || stepped(Some(STEP), None),
        by: &[&["unset", "route", "next"]],
        rewrites: Some([HARBOUR, "**Next:**"]),
        entry: Some("done: Ask the harbour"),
        said: "Step done",
        holds: &["\n**Next:**\n", "\n**Next:** Ask the port\n"],
        lacks: &["\nnext:"],
    },
    Change {
        name: "a first step",
        path: MAST,
        asks: || stepped(None, Some(" Call Ann ")),
        by: &[&["set", "mast", "next", "Call Ann"]],
        rewrites: Some(["**Next:**", "**Next:** Call Ann"]),
        entry: None,
        said: "The next step is set",
        holds: &["\nnext: Call Ann\n", "\n**Next:** Call Ann\n"],
        lacks: &[],
    },
    Change {
        name: "finished",
        path: ROUTE,
        asks: || finish(None),
        by: &[&["done", "route"]],
        rewrites: None,
        entry: Some("finished"),
        said: "“Route planner” is done",
        holds: &["\nfinished: 2026-01-05\n", "\nnext: Ask the harbour\n", "\n**Next:** Ask the harbour\n"],
        lacks: &[],
    },
    Change {
        name: "finished with its last step",
        path: ROUTE,
        asks: || finish(Some(STEP)),
        by: &[&["done", "route"], &["unset", "route", "next"]],
        rewrites: Some([HARBOUR, "**Next:**"]),
        entry: Some("finished, the last step: Ask the harbour"),
        said: "“Route planner” is done",
        holds: &["\nfinished: 2026-01-05\n", "\n**Next:**\n"],
        lacks: &["\nnext:"],
    },
    Change {
        name: "set aside",
        path: ROUTE,
        asks: aside,
        by: &[&["set", "route", "status", "archived"]],
        rewrites: None,
        entry: Some("set aside"),
        said: "“Route planner” is set aside",
        holds: &["\nstatus: archived\n"],
        lacks: &["finished"],
    },
    Change {
        name: "finished work opened again",
        path: KEEL,
        asks: || reopen("done", "active"),
        by: &[&["set", "keel", "status", "active"], &["unset", "keel", "finished"]],
        rewrites: None,
        entry: None,
        said: "“The keel” is open again",
        holds: &["\nstatus: active\n", "\nstarted: 2026-01-05\n"],
        lacks: &["finished:"],
    },
    Change {
        name: "a goal set aside opened again, not started",
        path: SHELF,
        asks: || reopen("aside", "waiting"),
        by: &[&["set", "shelf", "status", "planned"]],
        rewrites: None,
        entry: None,
        said: "“Sail near” is open again",
        holds: &["\nstatus: planned\n"],
        lacks: &["finished:", "started:"],
    },
    Change {
        name: "a goal's step",
        path: SAIL,
        asks: || stepped(Some(STEP), Some("Call Ann")),
        by: &[],
        rewrites: None,
        entry: Some("done: Ask the harbour"),
        said: "Step done, the next one is set",
        holds: &["\nnext: Call Ann\n"],
        lacks: &[],
    },
    Change {
        name: "a goal finished",
        path: SAIL,
        asks: || finish(None),
        by: &[],
        rewrites: None,
        entry: Some("finished"),
        said: "“Sail far” is done",
        holds: &["\nstatus: done\n"],
        lacks: &[],
    },
    Change {
        name: "a goal finished with its last step",
        path: SAIL,
        asks: || finish(Some(STEP)),
        by: &[],
        rewrites: None,
        entry: Some("finished, the last step: Ask the harbour"),
        said: "“Sail far” is done",
        holds: &["\nstatus: done\n"],
        lacks: &["\nnext:"],
    },
    Change {
        name: "a goal set aside",
        path: SAIL,
        asks: aside,
        by: &[],
        rewrites: None,
        entry: Some("set aside"),
        said: "“Sail far” is set aside",
        holds: &["\nstatus: archived\n"],
        lacks: &["finished"],
    },
    Change {
        name: "an initiative's step",
        path: FLEET,
        asks: || stepped(Some(STEP), Some("Call Ann")),
        by: &[],
        rewrites: None,
        entry: Some("done: Ask the harbour"),
        said: "Step done, the next one is set",
        holds: &["\nnext: Call Ann\n"],
        lacks: &[],
    },
    Change {
        name: "an initiative finished with its last step",
        path: FLEET,
        asks: || finish(Some(STEP)),
        by: &[],
        rewrites: None,
        entry: Some("finished, the last step: Ask the harbour"),
        said: "“The fleet” is done",
        holds: &["\nstatus: done\n"],
        lacks: &["\nnext:"],
    },
    Change {
        name: "an initiative set aside",
        path: FLEET,
        asks: aside,
        by: &[],
        rewrites: None,
        entry: Some("set aside"),
        said: "“The fleet” is set aside",
        holds: &["\nstatus: archived\n"],
        lacks: &["finished"],
    },
];

fn stem(path: &str) -> &str {
    path.rsplit('/').next().and_then(|name| name.strip_suffix(".md")).expect("a page")
}

#[derive(Debug, PartialEq)]
struct Written {
    files: [String; 2],
    saved: [String; 2],
    commits: usize,
    told: String,
    left: String,
}

fn written(s: &Sandbox, path: &str) -> Written {
    Written {
        files: [path, LOG].map(|at| s.read(at)),
        saved: [path, LOG].map(|at| saved(s, at)),
        commits: commits(s),
        told: s.git(&["show", "--name-only", "--format=%B", "HEAD"]).ok().stdout,
        left: status_of(s),
    }
}

fn each_is_made_and_undone(is_one: impl Fn(&Change) -> bool) {
    let (s, twin) = (the_work(), the_work());
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for change in CHANGES.iter().filter(|change| is_one(change)) {
        let Change { name, path, .. } = *change;
        let has_a_twin = change.has_a_twin();
        for store in [&s, &twin].into_iter().take(1 + usize::from(has_a_twin)) {
            puts_back(store, &start);
            store.write(LOG, &store.read(LOG).replacen("\n- ", &format!("\n{THEIRS_IN_THE_LOG}\n- "), 1));
        }
        let was = written(&s, path);
        let answer = app.post(CHANGE, &asked(path, &(change.asks)()));
        assert_eq!(answer["made"]["said"], change.said, "{name}: {answer}");
        for args in change.by {
            twin.pinax(args).ok();
        }
        if let Some([was, now]) = change.rewrites {
            puts(&twin, path, was, now);
        }
        let entry = change.entry.map(|says| format!("[[{}]]: {says}", stem(path)));
        let logged: Vec<&str> = entry.iter().flat_map(|entry| ["--log", entry]).collect();
        let now = written(&s, path);
        if has_a_twin {
            twin.pinax(&[&["commit", "--checked", path][..], &logged].concat()).ok();
            assert_eq!(now, written(&twin, path), "{name}: as the command line makes it");
        }
        assert_eq!(now.commits, was.commits + 1, "{name}");
        assert_eq!(now.files[0], now.saved[0], "{name}: the page is committed as it is");
        for held in change.holds {
            assert!(now.files[0].contains(held), "{name}: {held:?} in {}", now.files[0]);
        }
        for gone in change.lacks {
            assert!(!now.files[0].contains(gone), "{name}: no {gone:?} in {}", now.files[0]);
        }
        let entry = entry.map(|entry| format!("- 2026-01-05 — {entry}"));
        assert_eq!(entries(&now.saved[1]), Vec::from_iter(entry.as_deref()), "{name}: what nobody committed stays out");
        let both: Vec<&str> = entry.as_deref().into_iter().chain([THEIRS_IN_THE_LOG]).collect();
        assert_eq!(entries(&now.files[1]), both, "{name}");
        let mut names: Vec<&str> = if entry.is_some() { vec![LOG, path] } else { vec![path] };
        names.sort_unstable();
        if name != "a step to be done again" {
            assert_eq!(touched(&s), names, "{name}");
        }
        is_undone(&mut app, answer["made"]["undo"].as_str().expect("what undoes it"), name);
        let back = written(&s, path);
        assert_eq!((back.files, back.saved, back.left), (was.files, was.saved, was.left), "{name}: undone");
        assert_eq!(back.commits, was.commits + 2, "{name}: undone by a second commit");
    }
}

#[test]
fn ac143b_ac144b_ac144d_a_fact_of_work_is_changed_as_the_command_line_changes_it_in_one_commit_and_undone_by_a_second()
{
    each_is_made_and_undone(|change| change.has_a_twin() && change.entry.is_none());
}

#[test]
fn ac144b_ac144c_ac144d_ac144e_work_is_stepped_finished_and_set_aside_with_an_entry_as_the_command_line_does_it_and_undone_whole()
 {
    each_is_made_and_undone(|change| change.has_a_twin() && change.entry.is_some());
}

#[test]
fn ac144c_ac144d_a_goal_and_an_initiative_are_stepped_finished_and_set_aside_with_an_entry_each() {
    each_is_made_and_undone(|change| !change.has_a_twin());
}

#[test]
fn ac143b_a_change_to_what_a_page_says_already_writes_nothing() {
    let s = the_work();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = state(&s);
    for (path, change) in [
        (ROUTE, standing("active", "active")),
        (ROUTE, due(Some(DUE.1), Some(DUE.1))),
        (MAST, standing("waiting", "waiting")),
        (MAST, due(None, None)),
        ("projects/idea.md", standing("waiting", "waiting")),
    ] {
        assert_eq!(app.post(CHANGE, &asked(path, &change)), "already", "{path}: {change}");
        assert_eq!(state(&s), before, "{path}: {change}: what it says already");
    }
}

const NO_WORK: [&str; 17] = [
    JUDGED[0],
    JUDGED[1],
    RAISE,
    SEA,
    TIDES,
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
];

fn offers_changes(page: &Value) -> bool {
    page.to_string().contains("\"change\":{")
}

#[test]
fn ac143a_ac143h_ac144b_ac144c_ac144d_no_kind_of_change_is_made_or_offered_on_a_page_that_is_no_open_work() {
    let s = the_work();
    fs::write(s.root().join("outside.md"), stepping("Route planner", &[DUE])).expect("a file outside");
    let outside = fs::read(s.root().join("outside.md")).expect("a file outside");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let changes = [
        standing("active", "blocked"),
        moved(),
        focus(true),
        a_step(),
        finish(Some(STEP)),
        aside(),
        reopen("done", "active"),
    ];
    let before = state(&s);
    for change in &changes {
        for path in NO_WORK {
            let answer = app.answer("POST", CHANGE, &asked(path, change).to_string());
            assert_eq!(answer.status, 404, "{path}, {change}: {}", answer.body);
        }
        assert_eq!(state(&s), before, "{change}");
    }
    assert_eq!(fs::read(s.root().join("outside.md")).expect("a file outside"), outside);
    for path in [JUDGED[0], JUDGED[1], RAISE, SEA, TIDES] {
        assert!(!offers_changes(&app.page(path)), "{path} offers no change");
    }
    assert!(offers_changes(&app.page(ROUTE)), "work offers them");
    let undo = app.makes(CHANGE, &asked(ROUTE, &changes[2]));
    puts(&s, ROUTE, "\nowner: me", "\nparent: \"[[n-abc123]]\"\nowner: me");
    s.commit_all_past_the_gate("projects: 1 file");
    app.is_not_undone(&s, &undo, "a page that became sensitive", "is no work any more");
}

const BUTTONS: &str = "[...document.querySelectorAll('main header button, main header [role=button]')]
    .filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

const ITEMS: &str = "[...document.querySelectorAll('[role=menu] [role^=menuitem]')]
    .filter((at) => at.checkVisibility()).map((at) => at.textContent.trim())";

#[track_caller]
fn a_menu_opens(client: &mut Client) {
    client.until("document.querySelector('[role=menu] [role^=menuitem]') !== null");
}

fn the_open_menu() -> Part {
    at("[role=menu], [aria-haspopup=true][aria-expanded=true]")
}

#[track_caller]
fn no_menu(client: &mut Client) {
    client.until("document.querySelector('[role=menu], [role=dialog]') === null");
}

#[track_caller]
fn escaped(client: &mut Client, from: &Part) {
    client.press_on(from, "Escape");
    no_menu(client);
}

fn said_in_the_box() -> Reading<String> {
    text_of("document.querySelector('[role=dialog]').innerText")
}

#[track_caller]
fn on_another_day(client: &mut Client, button: &str, day: &str) {
    client.choose("button", button);
    a_date_is_asked_for(client);
    client.fill("Another day", day);
    client.choose("button", "Save");
}

const SAVES: &str =
    "![...document.querySelectorAll('[role=dialog] button')].find((at) => at.textContent.trim() === 'Save')
    .matches(':disabled, [aria-disabled=true]')";

const STATUSES: [&str; 5] = ["Active", "Blocked", "Not started", "Done", ASIDE];

const FROM_TODAY: [(&str, &str); 3] =
    [("In a week", "Mon 12 January"), ("In two weeks", "Mon 19 January"), ("End of February", "Sat 28 February")];

struct Header {
    shows: &'static str,
    path: &'static str,
    title: &'static str,
    offers: &'static [&'static str],
    day: &'static str,
    days: [(&'static str, &'static str); 3],
}

const HEADERS: [Header; 8] = [
    Header {
        shows: "active work with a date to come",
        path: ROUTE,
        title: "Route planner",
        offers: &["Active", "Due 31 January", "Put in focus"],
        day: "2026-01-31",
        days: [
            ("A week later", "Sat 7 February"),
            ("Two weeks later", "Sat 14 February"),
            ("End of February", "Sat 28 February"),
        ],
    },
    Header {
        shows: "an initiative not started, in focus, with no date",
        path: FLEET,
        title: "The fleet",
        offers: &["Not started", "Give it a date", "In focus"],
        day: "",
        days: FROM_TODAY,
    },
    Header {
        shows: "blocked work that is late",
        path: MAST,
        title: "The mast",
        offers: &["Blocked", "4 days late", "Put in focus"],
        day: "2026-01-01",
        days: FROM_TODAY,
    },
    Header {
        shows: "a goal has no focus",
        path: SAIL,
        title: "Sail far",
        offers: &["Not started", "Give it a date"],
        day: "",
        days: FROM_TODAY,
    },
    Header { shows: "an area offers none", path: SEA, title: "The sea", offers: &[], day: "", days: FROM_TODAY },
    Header { shows: "a resource offers none", path: TIDES, title: "The tides", offers: &[], day: "", days: FROM_TODAY },
    Header {
        shows: "work due today",
        path: JIB,
        title: "The jib",
        offers: &["Active", "Due 5 January", "Put in focus"],
        day: "2026-01-05",
        days: FROM_TODAY,
    },
    Header {
        shows: "work due next December",
        path: KEEL,
        title: "The keel",
        offers: &["Active", "Due 28 December", "Put in focus"],
        day: "2026-12-28",
        days: [
            ("A week later", "Mon 4 January 2027"),
            ("Two weeks later", "Mon 11 January 2027"),
            ("End of January", "Sun 31 January 2027"),
        ],
    },
];

#[test]
fn ac143a_the_status_the_date_and_the_focus_under_a_title_are_what_changes_them() {
    let links = |text: String, to: &str| that_links(text, &[to]);
    let s = store_of(&[
        (ROUTE, links(work("Route planner", &[("due", "2026-01-31")]), "fleet")),
        (FLEET, links(unsaved("initiative", "The fleet", "idea", &[("attention", "focus")]), "mast")),
        (MAST, links(unsaved("project", "The mast", "blocked", &[("due", "2026-01-01")]), "sail")),
        (SAIL, links(unsaved("goal", "Sail far", "planned", &[]), "sea")),
        (SEA, links(unsaved("area", "The sea", "active", &[DUE]), "tides")),
        (TIDES, links(unsaved("resource", "The tides", "active", &[DUE]), "jib")),
        (JIB, links(work("The jib", &[("due", "2026-01-05")]), "keel")),
        (KEEL, work("The keel", &[("due", "2026-12-28")])),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the projects", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
    });
    for header in &HEADERS {
        step(client, header.shows, |client| {
            to_page(client, header.path, header.title);
            client.has(BUTTONS, json!(header.offers));
            let [status, date, ..] = header.offers else { return };
            client.choose("button", status);
            client.has(ITEMS, json!(STATUSES));
            escaped(client, &the_open_menu());
            client.choose("button", date);
            a_date_is_asked_for(client);
            let words = said_in_the_box().map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "));
            client.waits_for(words, &format!("with {:?} in that order", header.days), |words| {
                let places = header.days.map(|(name, day)| words.find(&format!("{name} {day}")));
                places.iter().all(Option::is_some) && places.is_sorted()
            });
            client.has("document.querySelector('[role=dialog] input[type=date]').value", header.day);
            client.has(script(SAVES).called("the date is the one it has"), false);
            client.choose("button", "Cancel");
            no_menu(client);
        });
    }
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
fn ac143a_ac143b_the_date_the_status_and_the_focus_are_changed_by_mouse_and_what_a_page_says_already_changes_nothing() {
    let s = store_of(&[(ROUTE, work("Route planner", &[("due", "2026-01-31")]))]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let start = commits(&s);

    step(client, "a day offered is the date, and its dialog is shut", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, ROUTE, "Route planner");
        client.choose("button", "Due 31 January");
        a_date_is_asked_for(client);
        client.click("End of February");
        done(client, "Moved to 28 February");
        no_menu(client);
        client.offers("button", "Due 28 February");
        assert!(s.read(ROUTE).contains("\ndue: 2026-02-28\n"), "{}", s.read(ROUTE));
    });
    step(client, "another day is, and none takes it away", |client| {
        on_another_day(client, "Due 28 February", "2026-03-17");
        answers(client, "Moved to 17 March");
        on_another_day(client, "Due 17 March", "");
        answers(client, "It has no date any more");
        client.offers("button", "Give it a date");
        assert!(!s.read(ROUTE).contains("due"), "{}", s.read(ROUTE));
    });
    step(client, "a day half written is not saved", |client| {
        client.choose("button", "Give it a date");
        a_date_is_asked_for(client);
        client.type_on(&the_date(), "12");
        client.until(SAVES);
        client.choose("button", "Save");
        client.shows("Write the day, the month and the year.");
        client.choose("button", "Cancel");
        no_menu(client);
    });
    step(client, "a day of another year is said with it", |client| {
        on_another_day(client, "Give it a date", "2027-01-02");
        answers(client, "Due on 2 January 2027");
        client.offers("button", "Due 2 January 2027");
        assert_eq!(commits(&s), start + 4, "one commit for each, and none for what was not saved");
    });
    step(client, "the status and the date it has already write nothing and say nothing", |client| {
        client.choose("button", "Dismiss banner");
        client.gone("Due on 2 January 2027");
        let before = state(&s);
        let asked = 4;
        client.has(ANSWERED, asked);
        client.does(LISTEN);
        status(client, "Active", "Active");
        no_menu(client);
        client.until(&format!("{ANSWERED} === {}", asked + 1));
        client.choose("button", "Due 2 January 2027");
        a_date_is_asked_for(client);
        client.press_on(&the_date(), "Enter");
        no_menu(client);
        client.until(&format!("{ANSWERED} === {}", asked + 2));
        assert_eq!(state(&s), before);
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        let heard = text_of("globalThis.heard.join(' | ')");
        let heard = client.waits_for(heard, "with what was said last", |heard| heard.contains("is now in focus"));
        for silent in ["is now active", "is now not started", "Moved to", "Due on", "no date any more"] {
            assert!(!heard.contains(silent), "{heard}");
        }
        undone(client);
        assert_eq!(state(&s).files, before.files);
        assert_eq!(commits(&s), start + 6, "a change and its undo, and nothing else");
    });
    step(client, "each status is chosen from the menu, and the focus given and taken", |client| {
        for (from, to, line) in [
            ("Active", "Blocked", "blocked"),
            ("Blocked", "Not started", "planned"),
            ("Not started", "Active", "active"),
        ] {
            status(client, from, to);
            answers(client, &format!("“Route planner” is now {}", to.to_lowercase()));
            assert!(s.read(ROUTE).contains(&format!("\nstatus: {line}\n")), "{}", s.read(ROUTE));
        }
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        client.choose("button", "In focus");
        answers(client, "“Route planner” is no longer in focus");
        client.offers("button", "Put in focus");
    });
}

#[test]
fn ac143b_ac143e_a_green_line_at_the_foot_names_the_change_and_ctrl_z_undoes_it_but_not_while_something_is_typed() {
    let filler: String = (0..60).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let s = store_of(&[
        (ROUTE, that_links(work("Route planner", &[DUE]), &["mast"]) + "\n" + &filler),
        (MAST, that_links(work("The mast", &[]), &["keel"])),
        (KEEL, that_links(work("The keel", &[]), &["route"])),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let (first, second) = ("Moved to 29 January", "“Route planner” is now blocked");
    let third = "“Route planner” is now in focus";

    step(client, "the page", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, ROUTE, "Route planner");
    });
    step(client, "a green line at the foot of the window names the change", |client| {
        moved_two_weeks(client);
        done(client, first);
        client.until(&format!("{FOOT}({first:?})"));
        client.offers("button", UNDO);
    });
    step(client, "the next change takes its place", |client| {
        status(client, "Active", "Blocked");
        answers(client, second);
        client.gone(first);
    });
    step(client, "its cross takes it away", |client| {
        client.choose("button", "Dismiss banner");
        client.gone(second);
        client.waits_for(said(), "without it", |said| !said.contains(second));
    });
    step(client, "it stays on the first page opened after it", |client| {
        client.choose("button", "Put in focus");
        answers(client, third);
        to_page(client, MAST, "The mast");
        client.shows(third);
    });
    step(client, "it leaves on the second, and takes its undo with it", |client| {
        to_page(client, KEEL, "The keel");
        client.gone(third);
        let count = commits(&s);
        client.press_on(&the_page(), "Control+z");
        client.choose("button", "Put in focus");
        answers(client, "“The keel” is now in focus");
        assert_eq!(commits(&s), count + 1);
    });
    step(client, "Ctrl and Z undoes the change, once", |client| {
        let count = commits(&s);
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+z");
        done(client, "Undone");
        client.gone("“The keel” is now in focus");
        assert_eq!(commits(&s), count + 1);
        assert!(!s.read(KEEL).contains("attention"), "{}", s.read(KEEL));
        client.press_on(&the_page(), "Control+z");
        client.choose("button", "Put in focus");
        answers(client, "“The keel” is now in focus");
        assert_eq!(commits(&s), count + 2, "an undo is not undone");
    });
    step(client, "nor while something is typed", |client| {
        let count = commits(&s);
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "/");
        let words = at("[role=dialog] input");
        client.type_on(&words, "mast");
        client.press_on(&words, "Control+z");
        escaped(client, &words);
        client.follow("Pinax");
        client.shows(TODAY);
        client.shows("“The keel” is now in focus");
        assert_eq!(commits(&s), count);
    });
    step(client, "its button undoes it on another page", |client| {
        let count = commits(&s);
        undone(client);
        assert_eq!(commits(&s), count + 1);
    });
    step(
        client,
        "a change is pushed, and what others changed meanwhile and its line do not cover each other",
        |client| {
            let store = s.store().display().to_string();
            let received = s.bare_remote().join("hooks/post-receive");
            is_a_program(&received, &format!("test -e '{store}/{LOCK}' || echo Pushed. >>'{store}/{MAST}'"));
            to(client, "/lists/projects", "Projects");
            to_page(client, KEEL, "The keel");
            client.choose("button", "Put in focus");
            let says = "“The keel” is now in focus";
            answers(client, says);
            client.shows("projects/mast.md changed.");
            assert_eq!(s.remote_head(), head(&s));
            client.until(&format!("{FOOT}({says:?})"));
            let apart = format!("{PLACE}({says:?}).bottom < {PLACE}('projects/mast.md changed.').top");
            client.has(script(&apart).called("one stands over the other"), true);
        },
    );
}

const MENU: &str = "((row) => {
    const li = [...document.querySelectorAll('main li')]
        .find((at) => at.checkVisibility() && at.querySelector('[aria-haspopup]') && [...at.querySelectorAll('*')].some((one) => one.textContent.trim() === row));
    if (!li) return null;
    const button = li.querySelector('[aria-haspopup]');
    let seen = getComputedStyle(button).visibility === 'visible' ? 1 : 0;
    for (let at = button; at !== li; at = at.parentElement) seen *= Number(getComputedStyle(at).opacity);
    const { left, width } = button.getBoundingClientRect();
    return { seen: seen === 1, hidden: seen === 0, left, width, height: li.getBoundingClientRect().height };
})";

fn menu_of(row: &str) -> Reading<Value> {
    script(&format!("{MENU}({row:?})")).called(format!("the menu of {row:?}"))
}

#[track_caller]
fn has_no_menu(client: &mut Client, row: &str) {
    let menus = format!(
        "[...document.querySelectorAll('main li')]
            .filter((at) => at.checkVisibility() && [...at.querySelectorAll('*')].some((one) => one.textContent.trim() === {row:?}))
            .map((at) => at.querySelector('[aria-haspopup]') !== null)"
    );
    client.waits_for(script(&menus).called(format!("{row} is none of these")), "a row, and with no menu", |menus| {
        menus.as_array().is_some_and(|menus| !menus.is_empty() && menus.iter().all(|has_one| *has_one == false))
    });
}

#[track_caller]
fn row_offers(client: &mut Client, row: &str, want: &[&str]) {
    client.open_menu_of(row);
    client.has(script(ITEMS).called(row), json!(want));
    escaped(client, &the_open_menu());
}

#[track_caller]
fn from_the_row(client: &mut Client, row: &str, item: &str, says: &str) {
    client.open_menu_of(row);
    pick(client, item);
    answers(client, says);
}

#[track_caller]
fn its_place_is_kept(client: &mut Client) {
    client.does("document.activeElement.blur()");
    client.point_away();
    let away = client.waits_for(menu_of("Route planner"), "hidden, its place kept", |away| {
        away["hidden"] == true && away["width"].as_f64() > Some(16.0)
    });
    client.point_at("Route planner");
    client.waits_for(menu_of("Route planner"), &format!("seen, where {away} was"), |over| {
        over["seen"] == true && ["left", "width", "height"].iter().all(|size| over[size] == away[size])
    });
    let other = menu_of("The fleet").called("only the row under the pointer");
    client.has(other.map(|menu| menu["hidden"].clone()), true);
    client.point_away();
    client.until(&format!("{MENU}('Route planner').hidden"));
    client.does(
        "[...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.querySelector('[aria-haspopup]') \
         && at.textContent.includes('Route planner')).querySelector('[aria-haspopup]').focus({ focusVisible: true })",
    );
    client.until(&format!("{MENU}('Route planner').seen"));
}

const STRUCK: &str = "[...document.querySelectorAll('[role=dialog] *')]
    .filter((at) => getComputedStyle(at).textDecorationLine === 'line-through').map((at) => at.textContent)";

const TREE: &str = "[...document.querySelectorAll('[role=treeitem]')].map((at) => at.textContent).join(' | ')";

const ROWS: &str = "[...document.querySelectorAll('main li')].filter((at) => at.closest('main').checkVisibility()).map((at) => at.textContent).join(' | ')";

#[track_caller]
fn left_the_day(client: &mut Client, title: &str) {
    client.follow("Pinax");
    client.shows(TODAY);
    client.until(&format!("!{ROWS}.includes({title:?})"));
    client.until(&format!("!{TREE}.includes({title:?})"));
}

fn rowed() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("change-rows", build_the_rows);
    s
}

const BOAT: &str = "projects/boat.md";

fn build_the_rows(s: &Sandbox) {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write(BOAT, &work("The boat", &[]));
    s.write("projects/buoy.md", &unsaved("project", "The buoy", "blocked", &[]));
    s.write("projects/net.md", &work("The net", &[("quiet_days", "60")]));
    s.commit_on("2025-12-01", "store: the pages");
    kept(
        s,
        &[
            (ROUTE, that_links(work("Route planner", &[("due", "2026-01-08")]), &["oar"])),
            (OAR, that_links(stepping("The oar", &[("due", "2026-01-07")]), &["keel"])),
            (KEEL, unsaved("project", "The keel", "done", &[("finished", "2025-12-03")])),
            (JIB, page("The jib", "project", "active", "2026-01-04", &[])),
            (FLEET, unsaved("initiative", "The fleet", "blocked", &[("attention", "focus")])),
            (SAIL, unsaved("goal", "Sail far", "active", &[("due", "2026-01-09")])),
            (SEA, unsaved("area", "The sea", "active", &[("due", "2026-01-10"), ("attention", "focus")])),
        ],
    );
}

fn with_the_rope(s: &Sandbox) {
    let mut told = task("11111111-1111-4111-8111-111111111111", 1, &[], "");
    told["summary"] = json!("Buy the rope");
    told["due"] = json!("2026-01-07T00:00:00Z");
    s.tasks(&json!([told]));
}

const BLOCKS: &str = "It is blocked";

const UNBLOCKS: &str = "Not blocked any more";

#[test]
fn ac143a_ac144a_ac144c_ac144d_a_row_of_work_has_a_menu_shown_on_hover_or_focus_that_changes_it() {
    let s = rowed();
    with_the_rope(&s);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let dated = [SET_FIRST, MOVE, "Put in focus", BLOCKS, ALL_DONE];
    let quiet = [SET_FIRST, GIVE, "Put in focus", BLOCKS, ALL_DONE, ASIDE];

    step(client, "on the day each row of work has its menu, and an area and a task none", |client| {
        starts(client, &web, shape);
        client.offers("button", "Done: Buy the rope");
        client.shows("Quiet for 35 days");
        client.does(SHOWS_ALL);
        is_clean(client, "the day", shape);
        row_offers(client, "Route planner", &dated);
        row_offers(client, "The oar", &[WHAT_NEXT, MOVE, "Put in focus", BLOCKS, ALL_DONE]);
        row_offers(client, "The fleet", &[SET_FIRST, GIVE, "Take out of focus", UNBLOCKS, ALL_DONE]);
        row_offers(client, "Sail far", &[SET_FIRST, MOVE, BLOCKS, ALL_DONE]);
        row_offers(client, "The boat", &quiet);
        for row in ["The sea", "Buy the rope"] {
            has_no_menu(client, row);
        }
    });
    step(client, "it is shown on hover or focus, in a place always kept", its_place_is_kept);
    step(client, "the step is done from it, in a dialog that strikes it through", |client| {
        client.open_menu_of("The oar");
        is_clean(client, "a row's menu", shape);
        pick(client, WHAT_NEXT);
        client.until(STEP_FIELD);
        client.waits_for(said_in_the_box(), "about the step of the oar", |said| {
            said.contains(STEP_DONE) && said.contains("The oar")
        });
        client.has(STRUCK, json!([STEP]));
        client.has(script(SAVES).called("left empty, the page has no next step"), true);
        is_clean(client, "the step's dialog", shape);
        client.fill(COMES_NEXT, "Send the chart");
        client.press_on(&field(COMES_NEXT), "Enter");
        done(client, "Step done, the next one is set");
        client.shows("Next: Send the chart");
        client.open_menu_of("Route planner");
        pick(client, SET_FIRST);
        client.until(STEP_FIELD);
        client.has(script(STRUCK).called("none is done"), json!([]));
        escaped(client, &the_box());
    });
    step(client, "the date is moved from it", |client| {
        client.open_menu_of("Route planner");
        pick(client, MOVE);
        a_date_is_asked_for(client);
        client.waits_for(said_in_the_box(), "about the route", |said| said.contains("Route planner"));
        is_clean(client, "the date's dialog", shape);
        client.click("A week later");
        answers(client, "Moved to 15 January");
        assert!(s.read(ROUTE).contains("\ndue: 2026-01-15\n"), "{}", s.read(ROUTE));
    });
    step(client, "all of it is done from it, and it leaves the day and the side bar until it is undone", |client| {
        client.until(&format!("{TREE}.includes('Sail far')"));
        from_the_row(client, "Sail far", ALL_DONE, "“Sail far” is done");
        assert!(s.read(SAIL).contains("\nfinished: 2026-01-05\n"), "{}", s.read(SAIL));
        assert_eq!(entries(&saved(&s, LOG)).first(), Some(&"- 2026-01-05 — [[sail]]: finished"));
        client.until(&format!("!{ROWS}.includes('Sail far')"));
        client.until(&format!("!{TREE}.includes('Sail far')"));
        client.shows("The oar");
        undone(client);
        client.until(&format!("{ROWS}.includes('Sail far')"));
    });
    step(client, "the list of goals has it", |client| {
        to(client, "/lists/goals", "Goals");
        row_offers(client, "Sail far", &[SET_FIRST, MOVE, BLOCKS, ALL_DONE]);
    });
    step(client, "the list of areas has none", |client| {
        to(client, "/lists/areas", "Areas");
        has_no_menu(client, "The sea");
    });
    step(client, "the list of projects has it, and work long quiet can be set aside there too", |client| {
        to(client, "/lists/projects", "Projects");
        row_offers(client, "Route planner", &dated);
        row_offers(client, "The boat", &quiet);
        for (row, blocks) in [("The jib", BLOCKS), ("The net", BLOCKS), ("The buoy", UNBLOCKS)] {
            row_offers(client, row, &[SET_FIRST, GIVE, "Put in focus", blocks, ALL_DONE]);
        }
    });
    step(client, "it is shown there on hover or focus too", its_place_is_kept);
    step(client, "what blocks work, its focus and a first date are changed from it", |client| {
        for (item, says, line) in [
            (BLOCKS, "“Route planner” is now blocked", "\nstatus: blocked\n"),
            (UNBLOCKS, "“Route planner” is now active", "\nstatus: active\n"),
            ("Put in focus", "“Route planner” is now in focus", "\nattention: focus\n"),
        ] {
            from_the_row(client, "Route planner", item, says);
            assert!(s.read(ROUTE).contains(line), "{item}: {}", s.read(ROUTE));
        }
        from_the_row(client, "Route planner", "Take out of focus", "“Route planner” is no longer in focus");
        assert!(!s.read(ROUTE).contains("attention"), "{}", s.read(ROUTE));
        client.open_menu_of("The fleet");
        pick(client, GIVE);
        a_date_is_asked_for(client);
        client.click("In a week");
        answers(client, "Due on 12 January");
        assert!(s.read(FLEET).contains("\ndue: 2026-01-12\n"));
    });
    step(client, "work long quiet is set aside from it, where it stays, and leaves the day", |client| {
        from_the_row(client, "The boat", ASIDE, "“The boat” is set aside");
        assert_eq!(touched(&s), [LOG, BOAT], "the file stays where it is");
        assert!(s.read(BOAT).contains("\nstatus: archived\n"));
        left_the_day(client, "The boat");
    });
}

const BAND: &str = "[...document.querySelectorAll('main button')].filter((at) => at.checkVisibility())
    .map((at) => at.textContent.trim()).filter((said) => ['Step done', 'Set the next step'].includes(said))";

#[track_caller]
fn has_band(client: &mut Client, says: &[&str]) {
    let says = json!(says);
    client.until(&format!("JSON.stringify({BAND}) === {:?}", says.to_string()));
}

#[track_caller]
fn next_step(client: &mut Client, opens: &str, next: &str) {
    step_dialog(client, opens);
    client.fill(COMES_NEXT, next);
    client.press_on(&field(COMES_NEXT), "Enter");
    no_menu(client);
}

#[test]
fn ac144a_ac144b_ac144c_the_band_of_work_does_its_step_sets_the_next_and_finishes_the_whole() {
    let s = store_of(&[
        (ROUTE, that_links(stepping("Route planner", &[("due", "2026-01-08")]), &["sail"])),
        (SAIL, that_links(with_a_step(&unsaved("goal", "Sail far", "planned", &[])), &["fleet"])),
        (OAR, work("The oar", &[("due", "2026-01-09")])),
        (FLEET, that_links(unsaved("initiative", "The fleet", "active", &[("due", "2026-01-09")]), &["keel"])),
        (
            KEEL,
            that_links(
                unsaved("project", "The keel", "done", &[("finished", "2025-12-03"), ("next", STEP)]),
                &["shelf"],
            ),
        ),
        (SHELF, that_links(unsaved("project", "The shelf", "archived", &[("next", STEP)]), &["sea"])),
        (SEA, that_links(unsaved("area", "The sea", "active", &[("next", STEP)]), &["route"])),
    ]);
    let web = s.serve(&[]);
    let shape = SHAPES[0];
    let client = &mut s.client();
    let start = commits(&s);

    step(client, "work with a step can have it done, and work with none have one set", |client| {
        starts(client, &web, shape);
        for (path, title) in [(ROUTE, "Route planner"), (SAIL, "Sail far")] {
            to_page(client, path, title);
            has_band(client, &[STEP_DONE]);
        }
        is_clean(client, "the band", shape);
        to_page(client, FLEET, "The fleet");
        has_band(client, &[SET_STEP]);
    });
    step(client, "with no step before and none written there is nothing to save, nor to finish by it", |client| {
        let before = state(&s);
        step_dialog(client, SET_STEP);
        for blank in ["", "   "] {
            client.fill(COMES_NEXT, blank);
            client.has(script(SAVES).called(format!("{blank:?} with none before cannot be saved")), false);
            client.press_on(&field(COMES_NEXT), "Enter");
            client.has(script("document.querySelector('[role=dialog]') !== null").called(format!("{blank:?}")), true);
        }
        assert_eq!(state(&s), before);
        client.shows(ALL_DONE);
        client.gone(FINISH);
    });
    step(client, "what is pasted from a table is one line, and the band has a step", |client| {
        client.fill(COMES_NEXT, "Count\tthe\u{2028}boats");
        client.choose("button", "Save");
        answers(client, "The next step is set");
        assert_eq!(commits(&s), start + 1, "the blanks before it saved nothing");
        assert!(s.read(FLEET).contains("\nnext: Count the boats\n"), "{}", s.read(FLEET));
        has_band(client, &[STEP_DONE]);
    });
    step(client, "closed work and an area have no band", |client| {
        for (path, title) in [(KEEL, "The keel"), (SHELF, "The shelf"), (SEA, "The sea")] {
            to_page(client, path, title);
            client.has(script(BAND).called(path), json!([]));
            if path == KEEL {
                client.choose("button", "Done");
                a_menu_opens(client);
                is_clean(client, "the status of finished work", shape);
                escaped(client, &the_open_menu());
            }
        }
    });
    step(client, "a step done and the next are said, and the history has it", |client| {
        to_page(client, ROUTE, "Route planner");
        next_step(client, STEP_DONE, QUOTED);
        done(client, "Step done, the next one is set");
        is_clean(client, "a green line", shape);
        client.shows("History");
        client.shows(&format!("done: {STEP}"));
        client.shows(QUOTED);
    });
    step(client, "a step may be done again", |client| {
        client.choose("button", "Dismiss banner");
        client.until("document.querySelector('[data-line]') === null");
        next_step(client, STEP_DONE, QUOTED);
        client.shows(&format!("done: {QUOTED}"));
        answers(client, "Step done, the next one is set");
    });
    step(client, "a step done with none next says no more than that, and a first one is set", |client| {
        client.choose("button", "Dismiss banner");
        client.until("document.querySelector('[data-line]') === null");
        next_step(client, STEP_DONE, "  ");
        client.shows("No next step is set");
        answers(client, STEP_DONE);
        client.waits_for(said(), "that, and no next one", |said| {
            said.contains(STEP_DONE) && !said.contains("the next one")
        });
        assert!(!s.read(ROUTE).contains("\nnext:"), "{}", s.read(ROUTE));
        next_step(client, SET_STEP, " Call Ann ");
        answers(client, "The next step is set");
        assert!(s.read(ROUTE).contains("\nnext: Call Ann\n"), "{}", s.read(ROUTE));
    });
    step(
        client,
        "the whole is finished from its status, and leaves the day and the side bar until it is undone",
        |client| {
            client.until(&format!("{TREE}.includes('Route planner')"));
            client.choose("button", "Active");
            a_menu_opens(client);
            is_clean(client, "the status", shape);
            pick(client, "Done");
            done(client, "“Route planner” is done");
            left_the_day(client, "Route planner");
            client.shows("The oar");
            undone(client);
            client.shows("Route planner");
        },
    );
    step(client, "it is finished with its last step from the dialog, whose field is not kept", |client| {
        to_page(client, ROUTE, "Route planner");
        step_dialog(client, STEP_DONE);
        client.fill(COMES_NEXT, "Never kept");
        client.choose("button", FINISH);
        answers(client, "“Route planner” is done");
        let last = "finished, the last step: Call Ann";
        client.shows(last);
        assert_eq!(s.read(LOG).matches(&format!("[[route]]: {last}")).count(), 1);
        let ever = s.git(&["log", "--all", "--textconv", "-p"]).ok().stdout;
        assert!(ever.contains("Route planner") && !ever.contains("Never kept"), "what the field holds is not kept");
        left_the_day(client, "Route planner");
    });
}

const CLOSED_TO: [&str; 3] = ["Active", "Blocked", "Not started"];

#[test]
fn ac144c_ac144d_a_goal_and_an_initiative_are_finished_and_set_aside_and_closed_work_is_opened_again() {
    let keel = unsaved("project", "The keel", "done", &[("finished", "2025-12-03"), ("due", "2025-12-20")]);
    let s = store_of(&[
        (FLEET, that_links(with_a_step(&unsaved("initiative", "The fleet", "active", &[])), &["sail"])),
        (SAIL, that_links(with_a_step(&unsaved("goal", "Sail far", "active", &[])), &["keel"])),
        (KEEL, that_links(in_focus(&keel), &["shelf"])),
        (SHELF, that_links(unsaved("goal", "Sail near", "archived", &[]), &["fleet"])),
    ]);
    let web = s.serve(&[]);
    let client = &mut s.client();
    let last = |stem: &str, says: &str| {
        let log = saved(&s, LOG);
        assert_eq!(entries(&log).first(), Some(&format!("- 2026-01-05 — [[{stem}]]: {says}").as_str()));
        assert_eq!(s.read(LOG), log);
    };
    let finishes = |client: &mut Client, title: &str, stem: &str| {
        next_step(client, STEP_DONE, "Call Ann");
        answers(client, "Step done, the next one is set");
        last(stem, &format!("done: {STEP}"));
        client.until(&format!("{TREE}.includes({title:?})"));
        step_dialog(client, STEP_DONE);
        client.choose("button", FINISH);
        answers(client, &format!("“{title}” is done"));
        last(stem, "finished, the last step: Call Ann");
        client.until(&format!("!{TREE}.includes({title:?})"));
        undone(client);
        client.until(&format!("{TREE}.includes({title:?})"));
    };
    let set_aside = |client: &mut Client, title: &str, stem: &str| {
        status(client, "Active", ASIDE);
        answers(client, &format!("“{title}” is set aside"));
        last(stem, "set aside");
        client.offers("button", ASIDE);
    };
    let opens = |client: &mut Client, title: &str, stands: &str, to: &str| {
        client.has(BUTTONS, json!([stands]));
        let header =
            text_of("[...document.querySelectorAll('main header')].find((at) => at.checkVisibility()).innerText");
        client.waits_for(header, "of closed work, which is not in focus", |header| {
            header.contains(stands) && !header.contains("In focus")
        });
        client.choose("button", stands);
        client.has(ITEMS, json!(CLOSED_TO));
        escaped(client, &the_open_menu());
        let log = s.read(LOG);
        status(client, stands, to);
        answers(client, &format!("“{title}” is open again"));
        assert_eq!(s.read(LOG), log, "opening again writes no entry");
        client.until(&format!("{TREE}.includes({title:?})"));
        undone(client);
        client.offers("button", stands);
    };

    step(client, "an initiative's step is done, and the whole finished and undone", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, FLEET, "The fleet");
        finishes(client, "The fleet", "fleet");
    });
    step(client, "it is set aside from its status", |client| set_aside(client, "The fleet", "fleet"));
    step(client, "a goal's step is done, and the whole finished and undone", |client| {
        to_page(client, SAIL, "Sail far");
        finishes(client, "Sail far", "sail");
    });
    step(client, "the goal is set aside from its status", |client| set_aside(client, "Sail far", "sail"));
    step(client, "finished work offers but to be opened again, and is", |client| {
        to_page(client, KEEL, "The keel");
        opens(client, "The keel", "Done", "Active");
    });
    step(client, "so does a goal set aside, and is not started then", |client| {
        to_page(client, SHELF, "Sail near");
        opens(client, "Sail near", ASIDE, "Not started");
    });
}

#[track_caller]
fn first_item_keeps_the_focus(client: &mut Client) {
    client.until("document.activeElement.matches('[role=menu] [role^=menuitem]') && document.querySelector('[role=menu] [role^=menuitem][tabindex=\"-1\"]') !== null");
    client.does("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
}

const ON_A_ROWS_MENU: &str = "document.activeElement.matches('[aria-haspopup]')";

const ROUTE_S_MENU: &str = "document.activeElement.closest('li')?.textContent.includes('Route planner') && document.activeElement.matches('[aria-haspopup]')";

#[test]
fn ac143k_ac144f_every_change_and_its_undo_are_made_by_keyboard_alone() {
    let s = store_of(&[(ROUTE, stepping("Route planner", &[DUE]))]);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "the status", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, ROUTE, "Route planner");
        goes_to_and_enters(client, "Active");
        a_menu_opens(client);
        first_item_keeps_the_focus(client);
        client.press_on(&at("[role=menu]"), "ArrowDown");
        client.press_on(&on_what_says("Blocked"), "Enter");
        answers(client, "“Route planner” is now blocked");
    });
    step(client, "the date, typed, after which the focus is on the page", |client| {
        goes_to_and_enters(client, "Due 15 January");
        a_date_is_asked_for(client);
        client.type_on(&the_date(), "01292026");
        client.press_on(&the_date(), "Enter");
        answers(client, "Moved to 29 January");
        client.until("document.querySelector('[role=dialog]') === null");
        client.until("document.activeElement !== document.body");
    });
    step(client, "the focus, and its undo", |client| {
        goes_to_and_enters(client, "Put in focus");
        answers(client, "“Route planner” is now in focus");
        goes_to_and_enters(client, UNDO);
        answers(client, "Undone");
    });
    step(client, "a row's menu, whose dialog gives the focus back to it", |client| {
        client.follow("Pinax");
        client.shows(TODAY);
        tab_to(client, ROUTE_S_MENU);
        client.press_on(&focus_where(ROUTE_S_MENU), "Enter");
        a_menu_opens(client);
        client.has(FOCUSED, WHAT_NEXT);
        first_item_keeps_the_focus(client);
        client.press_on(&on_what_says(WHAT_NEXT), "ArrowDown");
        client.press_on(&on_what_says(MOVE), "Enter");
        a_date_is_asked_for(client);
        client.press_on(&the_box(), "Escape");
        client.until("document.querySelector('[role=dialog]') === null");
        client.until(ON_A_ROWS_MENU);
        let text = s.read(ROUTE);
        assert!(text.contains("\ndue: 2026-01-29\n") && text.contains("\nstatus: blocked\n"), "{text}");
        assert!(!text.contains("attention"), "{text}");
    });
    step(client, "the step, left once and done, from a row's menu, and its undo", |client| {
        for leaves in [true, false] {
            client.press_on(&focus_where(ROUTE_S_MENU), "Enter");
            client.press_on(&on_what_says(WHAT_NEXT), "Enter");
            client.until(STEP_FIELD);
            if leaves {
                client.press_on(&field(COMES_NEXT), "Escape");
                client.until(ON_A_ROWS_MENU);
            }
        }
        client.type_on(&field(COMES_NEXT), "Send the chart");
        client.press_on(&field(COMES_NEXT), "Enter");
        answers(client, "Step done, the next one is set");
        client.until(ON_A_ROWS_MENU);
        client.press_on(&the_page(), "Control+z");
        answers(client, "Undone");
        assert!(s.read(ROUTE).contains(&format!("\nnext: {STEP}\n")));
    });
    step(client, "the whole finished from the band, and opened again", |client| {
        client.follow("Route planner");
        client.offers("button", STEP_DONE);
        goes_to_and_enters(client, STEP_DONE);
        client.until(STEP_FIELD);
        goes_to_and_enters(client, FINISH);
        answers(client, "“Route planner” is done");
        client.until("document.activeElement !== document.body");
        goes_to_and_enters(client, "Done");
        client.press_on(&on_what_says("Active"), "Enter");
        answers(client, "“Route planner” is open again");
    });
}

#[test]
fn ac143k_ac144f_ac145e_the_menus_the_dialogs_and_the_lines_are_read_in_dark_at_760_pixels() {
    let s = rowed();
    with_the_rope(&s);
    let web = s.serve(&[]);
    let shape = SHAPES[1];
    let client = &mut s.client();
    let lock = s.store().join(LOCK);

    step(client, "the day", |client| {
        starts(client, &web, shape);
        client.offers("button", "Done: Buy the rope");
        is_clean(client, "the day", shape);
    });
    step(client, "a row's menu", |client| {
        client.open_menu_of("The oar");
        a_menu_opens(client);
        is_clean(client, "a row's menu", shape);
    });
    step(client, "the dialog of its date", |client| {
        pick(client, MOVE);
        a_date_is_asked_for(client);
        is_clean(client, "the date's dialog", shape);
        escaped(client, &the_box());
    });
    step(client, "the dialog of its step", |client| {
        client.open_menu_of("The oar");
        pick(client, WHAT_NEXT);
        client.until(STEP_FIELD);
        is_clean(client, "the step's dialog", shape);
        escaped(client, &the_box());
    });
    step(client, "a page's band, and its status", |client| {
        to_page(client, OAR, "The oar");
        is_clean(client, "the band", shape);
        client.choose("button", "Active");
        a_menu_opens(client);
        is_clean(client, "the status", shape);
        escaped(client, &the_open_menu());
    });
    step(client, "a green line and a red one", |client| {
        client.choose("button", "Put in focus");
        client.shows("is now in focus");
        is_clean(client, "a green line", shape);
        fs::write(&lock, "").expect("a lock");
        client.choose("button", UNDO);
        client.shows("index.lock");
        is_clean(client, "a red line", shape);
        fs::remove_file(&lock).expect("a lock removed");
        undone(client);
    });
    step(client, "the status of finished work", |client| {
        to_page(client, KEEL, "The keel");
        client.choose("button", "Done");
        a_menu_opens(client);
        is_clean(client, "the status of finished work", shape);
    });
}
