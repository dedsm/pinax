use std::fs;

use pinax_spec::changing::{FROM_ELSEWHERE, commits, state, touched};
use pinax_spec::coded::{code_on, codes_in, without_codes};
use pinax_spec::hidden::hides;
use pinax_spec::inbox::{FLEET, ROUTE, SAIL};
use pinax_spec::milestones_shown::{
    CUTTER, HELD, MILESTONE, PIER, adds, asks, dates, planned, reaches, reopens, shown, steps_of, with,
};
use pinax_spec::page_read::sections;
use pinax_spec::work_changed::{
    JIB, JUDGED, KEEL, LOCK, RAISE, SEA, SHELF, SOON, TIDES, is_stopped, is_undone, puts, saved, store_of, unsaved,
};
use pinax_spec::{Asking, Sandbox, series_page};
use serde_json::{Value, json};

const FIRST: &str = "Two ports live";

const LAID: &str = "The keel is laid";

const BARE: &str = "goals/tide.md";

const COAST: &str = "areas/coast.md";

fn sensitive() -> [(&'static str, String); 4] {
    let held = |fields: &[(&str, &str)]| unsaved("project", "The raise", "active", fields) + HELD;
    [
        (JUDGED[0], held(&[("tags", "[perf-review]")])),
        (RAISE, held(&[("parent", "[[n-abc123]]")])),
        ("resources/pat.md", unsaved("resource", "Pat", "active", &[("tags", "[person]")])),
        ("resources/n-abc123.md", series_page("Pat and me", &["pat"], "")),
    ]
}

fn is_clean(s: &Sandbox) -> bool {
    s.git(&["status", "--porcelain"]).ok().stdout.is_empty()
}

#[track_caller]
fn is_made(app: &mut Asking, path: &str, change: &Value, said: &str) -> String {
    let answer = app.post(MILESTONE, &asks(path, change));
    assert_eq!(answer["made"]["said"], said, "{path}: {change}: {answer}");
    answer["made"]["undo"].as_str().unwrap_or_else(|| panic!("nothing to undo: {answer}")).to_owned()
}

#[track_caller]
fn is_as_the_command_makes_it(path: &str, change: impl Fn(&mut Asking) -> Value, by: &[&str], said: &str) {
    let (s, twin) = (store_of(&planned()), store_of(&planned()));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (was, n) = (s.read(path), commits(&s));
    let change = change(&mut app);
    let undo = is_made(&mut app, path, &change, said);
    twin.pinax(&[&["milestone"], by].concat()).ok();
    assert_eq!(s.read(path), twin.read(path), "{path}: as the command writes it");
    assert_eq!((saved(&s, path), commits(&s), touched(&s)), (s.read(path), n + 1, vec![path.to_owned()]), "{path}");
    assert!(is_clean(&s), "{path}");
    is_undone(&mut app, &undo, path);
    assert_eq!((s.read(path), saved(&s, path), commits(&s)), (was.clone(), was, n + 2), "{path}: undone by a second");
    assert!(is_clean(&s), "{path}");
}

#[test]
fn ac265a_a_milestone_is_reached_and_reopened_as_the_commands_do_it_in_one_commit_and_undone_by_a_second() {
    for (path, named) in [(SAIL, "sail"), (FLEET, "fleet"), (ROUTE, "route"), (SEA, "sea")] {
        let reached = |app: &mut Asking| reaches(&shown(app, path, FIRST));
        is_as_the_command_makes_it(path, reached, &["done", named, "^mbbbb"], "Two ports live: reached.");
    }
    let reopened = |app: &mut Asking| reopens(&shown(app, ROUTE, LAID));
    is_as_the_command_makes_it(
        ROUTE,
        reopened,
        &["reopen", "route", "maaaa"],
        "The keel is laid: not reached any more.",
    );
}

#[test]
fn ac265a_the_page_shows_a_milestone_as_reached_with_the_count() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let count = |app: &mut Asking| {
        let body = app.sheet(ROUTE)["body"].clone();
        let head = body.as_array().into_iter().flatten().find(|piece| piece["caption"]["part"].is_object()).cloned();
        head.expect("a count")["caption"].clone()
    };
    assert_eq!(count(&mut app), json!({"said": "1 of 4 reached", "part": {"done": 1, "of": 4}}));
    let first = shown(&mut app, ROUTE, FIRST);
    let undo = is_made(&mut app, ROUTE, &reaches(&first), "Two ports live: reached.");
    assert_eq!(count(&mut app), json!({"said": "2 of 4 reached", "part": {"done": 2, "of": 4}}));
    let ticked: Vec<Value> = steps_of(&mut app, ROUTE).iter().map(|step| step["reached"].clone()).collect();
    assert_eq!(ticked, [true, true, false, false]);
    let said = is_undone(&mut app, &undo, "reached");
    assert!(said.contains("Two ports live"), "{said}");
    assert_eq!(count(&mut app)["said"], "1 of 4 reached");
}

#[test]
fn ac265a_ac265b_ac265c_a_change_commits_nothing_that_nobody_committed_and_leaves_it_as_it_is() {
    let first = |app: &mut Asking| shown(app, ROUTE, FIRST);
    type Change<'c> = (&'c str, &'c dyn Fn(&mut Asking) -> Value, [&'c str; 2]);
    let changes: [Change<'_>; 4] = [
        ("reached", &|app| reaches(&first(app)), ["- [ ] 2026-01-15 — Two", "- [x] 2026-01-15 — Two"]),
        (
            "reopened",
            &|app| reopens(&shown(app, ROUTE, LAID)),
            ["- [x] 2025-12-28 — The keel", "- [ ] 2025-12-28 — The keel"],
        ),
        ("dated", &|app| dates(&first(app), "2026-02-05"), ["2026-01-15 — Two", "2026-02-05 — Two"]),
        (
            "added",
            &|_| adds("Half way", "2026-01-20"),
            ["- [ ] 2026-01-29 — Three", "- [ ] 2026-01-20 — Half way\n- [ ] 2026-01-29 — Three"],
        ),
    ];
    for (name, change, [was, now]) in changes {
        let s = store_of(&planned());
        let theirs = [
            ("Drawn by hand.", "Drawn anew."),
            ("- [ ] Paint her ^mdddd\n", "- [ ] 2026-03-01 — Nobody committed this\n- [ ] Paint her ^mdddd\n"),
        ];
        for (old, new) in theirs {
            puts(&s, ROUTE, old, new);
        }
        puts(&s, SAIL, "Drawn by hand.", "Drawn anew.");
        s.write("resources/mine.md", "mine\n");
        s.git(&["add", "resources/mine.md"]).ok();
        let (file, committed) = (s.read(ROUTE), saved(&s, ROUTE));
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let change = change(&mut app);
        let undo = app.makes(MILESTONE, &asks(ROUTE, &change));
        let today = |text: &str| text.replacen("updated: 2025-12-01", "updated: 2026-01-05", 1);
        let changed = |text: &str| today(text).replacen(was, now, 1);
        let read = |text: String| if name == "added" { without_codes(&text) } else { text };
        assert_eq!(read(saved(&s, ROUTE)), read(changed(&committed)), "{name}: what was committed, changed");
        assert_eq!(read(s.read(ROUTE)), read(changed(&file)), "{name}: what the file has, changed");
        assert_eq!(touched(&s), [ROUTE], "{name}");
        if name == "added" {
            assert_eq!(code_on(&s.read(ROUTE), "Half way"), code_on(&saved(&s, ROUTE), "Half way"), "one code");
            assert_eq!(codes_in(&s.read(ROUTE)).len(), 5, "what nobody committed has none: {}", s.read(ROUTE));
        }
        is_undone(&mut app, &undo, name);
        assert_eq!((s.read(ROUTE), saved(&s, ROUTE)), (file, committed), "{name}: undone in each");
        let left = s.git(&["status", "--porcelain"]).ok().stdout;
        assert_eq!(left, " M goals/sail.md\n M projects/route.md\nA  resources/mine.md\n", "{name}");
    }
}

#[test]
fn ac265b_a_milestone_is_added_as_the_command_adds_it_in_the_same_place_and_taken_out_again() {
    for (path, named, on) in [
        (ROUTE, "route", "2026-01-20"),
        (ROUTE, "route", "2026-01-15"),
        (SAIL, "sail", "2026-04-01"),
        (SEA, "sea", "2025-12-01"),
        (JIB, "jib", "2026-01-20"),
        (BARE, "tide", "2026-01-20"),
        (CUTTER, "cutter", "2026-01-20"),
        (PIER, "pier", "2026-01-20"),
    ] {
        is_as_the_command_makes_it(path, |_| adds("Half way", on), &["add", named, on, "Half way"], "Half way: added.");
    }
}

#[test]
fn ac265b_a_milestone_is_added_to_a_new_page_where_its_template_has_them() {
    let new = |s: &Sandbox| {
        s.pinax(&["new", "goal", "port", "--status", "active"]).ok();
        s.pinax(&["commit", "goals/port.md"]).ok();
    };
    let (s, twin) = (store_of(&planned()), store_of(&planned()));
    for store in [&s, &twin] {
        new(store);
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let was = s.read("goals/port.md");
    assert!(was.contains("\n## Milestones\n\n<!--"), "a new goal says how to fill it: {was}");
    let undo = is_made(&mut app, "goals/port.md", &adds("Half way", "2026-01-20"), "Half way: added.");
    twin.pinax(&["milestone", "add", "port", "2026-01-20", "Half way"]).ok();
    assert_eq!(s.read("goals/port.md"), twin.read("goals/port.md"));
    is_undone(&mut app, &undo, "a new goal");
    assert_eq!(s.read("goals/port.md"), was);
}

#[test]
fn ac265b_what_is_no_milestone_is_not_added() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = state(&s);
    for change in [
        adds("", "2026-01-20"),
        adds("  ", "2026-01-20"),
        adds("One\nTwo", "2026-01-20"),
        adds("Half way", ""),
        adds("Half way", "2026-02-30"),
        json!({"added": {"text": "Half way"}}),
        json!({"added": {"text": "Half way", "on": null}}),
    ] {
        let answer = app.answer("POST", MILESTONE, &asks(ROUTE, &change).to_string());
        assert_eq!(answer.status, 400, "{change}: {}", answer.body);
        assert_eq!(state(&s), before, "{change}");
    }
    let coded = adds("Half way ^m1234", "2026-01-20");
    is_stopped(&mut app, MILESTONE, &asks(ROUTE, &coded), &["not read as a milestone"], "one that ends as a code");
    assert_eq!(state(&s), before);
}

#[test]
fn ac265c_another_day_is_written_in_its_line_which_keeps_its_code_its_words_and_its_place() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (text, to, was, now, said) in [
        (
            FIRST,
            "2026-02-05",
            "- [ ] 2026-01-15 — Two ports live ^mbbbb",
            "- [ ] 2026-02-05 — Two ports live ^mbbbb",
            "Two ports live: moved to 5 February.",
        ),
        (
            "Paint her",
            "2027-02-05",
            "- [ ] Paint her ^mdddd",
            "- [ ] 2027-02-05 — Paint her ^mdddd",
            "Paint her: moved to 5 February 2027.",
        ),
    ] {
        let (before, n) = (s.read(ROUTE), commits(&s));
        let milestone = shown(&mut app, ROUTE, text);
        let undo = is_made(&mut app, ROUTE, &dates(&milestone, to), said);
        let want = before.replacen("updated: 2025-12-01", "updated: 2026-01-05", 1).replacen(was, now, 1);
        assert_eq!((s.read(ROUTE), saved(&s, ROUTE)), (want.clone(), want));
        assert_eq!((commits(&s), touched(&s)), (n + 1, vec![ROUTE.to_owned()]));
        is_undone(&mut app, &undo, text);
        assert_eq!((s.read(ROUTE), saved(&s, ROUTE), commits(&s)), (before.clone(), before, n + 2));
    }
    let before = state(&s);
    let same = dates(&shown(&mut app, ROUTE, FIRST), "2026-01-15");
    assert_eq!(app.post(MILESTONE, &asks(ROUTE, &same)), "already");
    for to in ["", "soon", "2026-02-30"] {
        let change = dates(&shown(&mut app, ROUTE, FIRST), to);
        assert_eq!(app.answer("POST", MILESTONE, &asks(ROUTE, &change).to_string()).status, 400, "{to:?}");
    }
    assert_eq!(state(&s), before);
}

fn offers(app: &mut Asking, path: &str) -> (bool, usize, bool) {
    let sheet = app.sheet(path);
    let is_named = sections(&sheet["body"]).iter().any(|name| name == "Milestones");
    let changed = steps_of(app, path).iter().filter(|step| step["milestone"].is_object()).count();
    (is_named, changed, sheet["milestones"].is_object())
}

#[test]
fn ac265d_an_open_page_of_work_offers_milestones_an_area_only_when_it_has_some_and_a_closed_page_nothing_to_press() {
    let mut pages = planned();
    pages.push((TIDES, unsaved("resource", "The tides", "active", &[]) + HELD));
    pages.extend(sensitive());
    let s = store_of(&pages);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (path, want) in [
        (SAIL, (true, 4, true)),
        (FLEET, (true, 4, true)),
        (ROUTE, (true, 4, true)),
        (SEA, (true, 4, true)),
        (JIB, (true, 0, true)),
        (BARE, (true, 0, true)),
        (CUTTER, (true, 0, true)),
        (PIER, (true, 0, true)),
        (KEEL, (true, 0, false)),
        (SHELF, (false, 0, false)),
        (COAST, (false, 0, false)),
        (TIDES, (true, 0, false)),
    ] {
        assert_eq!(offers(&mut app, path), want, "{path}: the section, what can be changed, and adding one");
    }
    for path in [JUDGED[0], RAISE] {
        let page = app.page(path).to_string();
        assert!(page.contains("Two ports live"), "{path}: {page}");
        for offered in ["\"milestone\":{", "\"milestones\":{"] {
            assert!(!page.contains(offered), "{path} is no plan of work: {page}");
        }
    }
    let named = sections(&app.sheet(JIB)["body"]);
    assert_eq!(named, ["Current state", "Milestones", "Decisions"], "where one would be added");
    let milestone = shown(&mut app, ROUTE, FIRST);
    let before = state(&s);
    for path in [KEEL, SHELF, TIDES, JUDGED[0], RAISE, "projects/none.md", "index.md", "../outside.md", ""] {
        for change in [
            reaches(&milestone),
            reopens(&shown(&mut app, ROUTE, LAID)),
            dates(&milestone, "2026-02-05"),
            adds("Half way", "2026-01-20"),
        ] {
            let answer = app.answer("POST", MILESTONE, &asks(path, &change).to_string());
            assert_eq!(answer.status, 404, "{path}: {change}: {}", answer.body);
        }
    }
    assert_eq!(state(&s), before);
}

fn holding(body: &str) -> String {
    let page = unsaved("project", "Route planner", "active", &[]);
    let (fields, _) = page.split_once("\n---\n").expect("the end of its fields");
    format!("{fields}\n---\n{body}")
}

#[test]
fn ac265a_ac265c_a_row_changes_the_milestone_it_shows_on_a_page_that_opens_with_boxes() {
    let kept = "- [ ] 2026-01-15 — One\n- [ ] 2026-01-16 — Two\n- [ ] 2026-01-17 — Three\n";
    for opening in ["- [ ] Call the harbour\n- [x] Ask\n", "> - [ ] Call the harbour\n", "Words.\n\n1. [ ] Call\n"] {
        let s = store_of(&[(ROUTE, holding(&format!("\n{opening}\n## Milestones\n\n{kept}")))]);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        for text in ["One", "Two", "Three"] {
            assert_eq!(shown(&mut app, ROUTE, text)["text"], text, "{opening}");
        }
        let two = shown(&mut app, ROUTE, "Two");
        app.makes(MILESTONE, &asks(ROUTE, &reaches(&two)));
        assert!(s.read(ROUTE).contains("- [x] 2026-01-16 — Two"), "{opening}: {}", s.read(ROUTE));
    }
}

#[test]
fn ac265d_the_section_of_a_page_with_no_milestones_stands_where_the_first_one_is_then_added() {
    for (body, want) in [
        ("\nWords.\n", vec!["Milestones"]),
        ("\n## Why\n\nIt is.\n\n## Decisions\n\n- One\n", vec!["Why", "Milestones", "Decisions"]),
        ("\n## Decisions ##\n\n- One\n\n## After\n\nIt is.\n", vec!["Decisions", "After", "Milestones"]),
        ("\n## **Decisions**\n\n- One\n", vec!["Decisions", "Milestones"]),
        ("\n# Decisions\n\n- One\n\n## Decisions\n\n- Two\n", vec!["Decisions", "Milestones", "Decisions"]),
        ("\n```\n## Decisions\n```\n\n## Why\n\nIt is.\n", vec!["Why", "Milestones"]),
        ("\n## Milestones\n\n## Why\n\nIt is.\n\n## Decisions\n\n- One\n", vec!["Milestones", "Why", "Decisions"]),
    ] {
        let s = store_of(&[(ROUTE, holding(body))]);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        assert_eq!(sections(&app.sheet(ROUTE)["body"]), want, "{body}");
        app.makes(MILESTONE, &asks(ROUTE, &adds("Half way", "2026-01-20")));
        assert_eq!(sections(&app.sheet(ROUTE)["body"]), want, "{body}: once it is added");
    }
}

#[test]
fn ac265a_ac265d_each_step_is_changed_as_the_milestone_it_is_beside_boxes_that_are_none() {
    let body = "\n## Current state\n\n- [ ] 2026-01-15 — A\n\n## Milestones\n\n1. [ ] A\n\n+ [ ] 2026-01-15 — A\n\n\
                - [ ] 2026-01-15 — A ^maaaa\n  - [ ] 2026-01-15 — A ^mbbbb\n- by the way\n- [ ] 2026-01-15 — A ^mcccc\n  and more\n\n\
                ## Later\n\n- [ ] 2026-01-15 — A\n";
    for (nth, code) in [(0, "maaaa"), (1, "mcccc")] {
        let s = store_of(&[(ROUTE, unsaved("project", "Route planner", "active", &[]) + body)]);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let steps = steps_of(&mut app, ROUTE);
        let changed: Vec<&Value> = steps.iter().map(|step| &step["milestone"]).filter(|of| of.is_object()).collect();
        assert_eq!(changed.len(), 2, "{steps:?}");
        app.makes(MILESTONE, &asks(ROUTE, &reaches(changed[nth])));
        let text = s.read(ROUTE);
        let ticked: Vec<&str> = text.lines().filter(|line| line.contains("[x]")).collect();
        assert_eq!(ticked, [format!("- [x] 2026-01-15 — A ^{code}")], "{text}");
    }
}

#[test]
fn ac265e_a_committed_milestone_with_no_code_is_changed_all_the_same_and_the_commit_gives_it_one() {
    let bare = without_codes(HELD);
    type Change = (&'static str, fn(&Value) -> Value, &'static str);
    let changes: [(Change, &str); 3] = [
        (("reached", reaches, "- [x] 2026-01-15 — Two ports live"), FIRST),
        (("dated", |of| dates(of, "2026-02-05"), "- [ ] 2026-02-05 — Two ports live"), FIRST),
        (("reopened", reopens, "- [ ] 2025-12-28 — The keel is laid"), LAID),
    ];
    for ((name, change, line), text) in changes {
        let s = store_of(&[(ROUTE, with("project", "Route planner", "active", &bare))]);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let of = shown(&mut app, ROUTE, text);
        let undo = app.makes(MILESTONE, &asks(ROUTE, &change(&of)));
        let now = s.read(ROUTE);
        assert_eq!((codes_in(&now).len(), &now), (4, &saved(&s, ROUTE)), "{name}: {now}");
        assert!(now.contains(&format!("\n{line} {}\n", code_on(&now, text))), "{name}: {now}");
        is_undone(&mut app, &undo, name);
        let back = s.read(ROUTE);
        assert_eq!(without_codes(&back), with("project", "Route planner", "active", &bare), "{name}: undone");
        assert_eq!(back, saved(&s, ROUTE), "{name}");
    }
}

#[test]
fn ac265e_a_milestone_whose_line_differs_from_the_committed_one_by_its_code_alone_is_changed() {
    let s = store_of(&[(ROUTE, with("project", "Route planner", "active", &without_codes(HELD)))]);
    s.pinax(&["milestone", "add", "route", "2026-01-20", "Half way"]).ok();
    assert_eq!((codes_in(&s.read(ROUTE)).len(), codes_in(&saved(&s, ROUTE)).len()), (5, 0));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    type Change = (&'static str, fn(&Value) -> Value, &'static str);
    let changes: [Change; 3] = [
        (FIRST, reaches, "- [x] 2026-01-15 — Two ports live"),
        (LAID, reopens, "- [ ] 2025-12-28 — The keel is laid"),
        ("Three ports live", |of| dates(of, "2026-02-05"), "- [ ] 2026-02-05 — Three ports live"),
    ];
    for (text, change, line) in changes {
        let code = code_on(&s.read(ROUTE), text);
        let of = shown(&mut app, ROUTE, text);
        app.makes(MILESTONE, &asks(ROUTE, &change(&of)));
        for held in [s.read(ROUTE), saved(&s, ROUTE)] {
            assert!(held.contains(&format!("\n{line} {code}\n")), "{text}: {held}");
        }
    }
    assert!(s.read(ROUTE).contains("Half way") && !saved(&s, ROUTE).contains("Half way"), "what is not committed");
}

const NOT_COMMITTED: &str = "is not committed yet";

const CHANGED_SINCE: &str = "was changed or taken away";

#[test]
fn ac265e_a_milestone_whose_line_is_not_the_committed_one_is_not_changed() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let was = s.read(ROUTE);
    let line = "- [ ] 2026-01-15 — Two ports live ^mbbbb";
    for (what, now, text) in [
        ("one nobody committed", format!("{line}\n- [ ] 2026-01-16 — A new one"), "A new one"),
        ("another day", line.replace("01-15", "01-16"), FIRST),
        ("other words", line.replace("Two ports", "Both ports"), "Both ports live"),
        ("ticked", line.replace("[ ]", "[x]"), FIRST),
    ] {
        s.write(ROUTE, &was.replacen(line, &now, 1));
        let of = shown(&mut app, ROUTE, text);
        let before = state(&s);
        let tick = if of["reached"] == true { reopens(&of) } else { reaches(&of) };
        for change in [tick, dates(&of, "2026-02-05")] {
            is_stopped(&mut app, MILESTONE, &asks(ROUTE, &change), &[text, NOT_COMMITTED], what);
            assert_eq!(state(&s), before, "{what}");
        }
    }
}

#[test]
fn ac265e_a_milestone_changed_or_taken_away_since_the_page_was_read_is_not_changed() {
    let line = "- [ ] 2026-01-15 — Two ports live ^mbbbb\n";
    let laid = "- [x] 2025-12-28 — The keel is laid ^maaaa\n";
    let cases = [
        (FIRST, "taken away", line, String::new()),
        (FIRST, "another day", line, line.replace("01-15", "01-16")),
        (FIRST, "other words", line, line.replace("Two ports", "Both ports")),
        (FIRST, "reached", line, line.replace("[ ]", "[x]")),
        (LAID, "taken away", laid, String::new()),
        (LAID, "other words", laid, laid.replace("keel", "mast")),
        (LAID, "not reached any more", laid, laid.replace("[x]", "[ ]")),
    ];
    for (text, what, line, now) in &cases {
        for (is_committed, is_coded) in [(true, true), (false, true), (true, false), (false, false)] {
            let written = |text: &str| if is_coded { text.to_owned() } else { without_codes(text) };
            let s = store_of(&[(ROUTE, with("project", "Route planner", "active", &written(HELD)))]);
            let web = s.serve(&[]);
            let mut app = web.asked_by(&s);
            let of = shown(&mut app, ROUTE, text);
            puts(&s, ROUTE, &written(line), &written(now));
            if is_committed {
                s.commit_all_past_the_gate("projects: 1 file");
            }
            let before = state(&s);
            let tick = if *text == LAID { reopens(&of) } else { reaches(&of) };
            for change in [tick, dates(&of, "2026-02-05")] {
                is_stopped(&mut app, MILESTONE, &asks(ROUTE, &change), &[text, CHANGED_SINCE], what);
                assert_eq!(state(&s), before, "{what}: with its code: {is_coded}");
            }
        }
    }
}

#[test]
fn ac265e_a_milestone_moved_in_the_page_since_it_was_read_is_the_one_that_is_changed() {
    let laid = "- [x] 2025-12-28 — The keel is laid ^maaaa\n";
    for is_coded in [true, false] {
        for now in [String::new(), format!("- [ ] 2025-12-20 — One before it\n{laid}")] {
            let written = |text: &str| if is_coded { text.to_owned() } else { without_codes(text) };
            let s = store_of(&[(ROUTE, with("project", "Route planner", "active", &written(HELD)))]);
            let web = s.serve(&[]);
            let mut app = web.asked_by(&s);
            let of = shown(&mut app, ROUTE, FIRST);
            puts(&s, ROUTE, &written(laid), &written(&now));
            s.commit_all_past_the_gate("projects: 1 file");
            let ticked = |text: &str| text.lines().filter(|line| line.contains("[x]")).count();
            let was = ticked(&s.read(ROUTE));
            is_made(&mut app, ROUTE, &reaches(&of), "Two ports live: reached.");
            let text = s.read(ROUTE);
            assert!(text.contains("- [x] 2026-01-15 — Two ports live ^m"), "{text}");
            assert_eq!(ticked(&text), was + 1, "it alone: {text}");
        }
    }
}

#[test]
fn ac265a_ac265b_ac265c_an_undo_keeps_what_was_written_since_and_is_refused_when_its_own_was_changed() {
    let first = |app: &mut Asking| shown(app, ROUTE, "Two ports");
    type Case<'c> = (&'c str, &'c dyn Fn(&mut Asking) -> Value, [&'c str; 2], [&'c str; 2]);
    let cases: [Case<'_>; 4] = [
        (
            "reached",
            &|app| reaches(&first(app)),
            ["— Two ports live", "— Two ports and more"],
            ["- [x] 2026-01-15 — Two", "- [ ] 2026-01-15 — Two"],
        ),
        (
            "reopened",
            &|app| reopens(&shown(app, ROUTE, "The keel is")),
            ["— The keel is laid", "— The keel is laid down"],
            ["- [ ] 2025-12-28 — The", "- [x] 2025-12-28 — The"],
        ),
        (
            "dated",
            &|app| dates(&first(app), "2026-02-05"),
            ["— Two ports live", "— Two ports and more"],
            ["2026-02-05 — Two", "2026-02-06 — Two"],
        ),
        (
            "added",
            &|_| adds("Half way", "2026-01-20"),
            ["Drawn by hand.", "Drawn anew."],
            ["— Half way", "— More than half way"],
        ),
    ];
    for (name, change, [was, since], [own, others]) in cases {
        let s = store_of(&planned());
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let before = s.read(ROUTE);
        let asked = asks(ROUTE, &change(&mut app));
        let undo = app.makes(MILESTONE, &asked);
        puts(&s, ROUTE, was, since);
        s.commit_all_past_the_gate("projects: 1 file");
        is_undone(&mut app, &undo, name);
        assert_eq!(s.read(ROUTE), before.replacen(was, since, 1), "{name}: what was written since stays");
        let asked = asks(ROUTE, &change(&mut app));
        let undo = app.makes(MILESTONE, &asked);
        puts(&s, ROUTE, own, others);
        app.is_not_undone(&s, &undo, name, "changed since");
    }
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let undo = app.makes(MILESTONE, &asks(ROUTE, &adds("Half way", "2026-01-20")));
    let line = format!("Half way {}\n", code_on(&s.read(ROUTE), "Half way"));
    puts(&s, ROUTE, &line, &format!("{line}  - and what is under it\n"));
    app.is_not_undone(&s, &undo, "written on under it", "changed since");
}

#[test]
fn ac265f_while_what_is_private_is_hidden_no_change_of_a_milestone_is_offered_or_made() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (of, laid) = (shown(&mut app, ROUTE, FIRST), shown(&mut app, ROUTE, LAID));
    hides(&mut app, true);
    let before = state(&s);
    assert_eq!(offers(&mut app, ROUTE), (true, 0, false));
    assert_eq!(offers(&mut app, JIB), (false, 0, false), "nor is one asked for");
    for change in [reaches(&of), reopens(&laid), dates(&of, "2026-02-05"), adds("Half way", "2026-01-20")] {
        assert_eq!(app.answer("POST", MILESTONE, &asks(ROUTE, &change).to_string()).status, 404, "{change}");
    }
    assert_eq!(state(&s), before);
    hides(&mut app, false);
    assert_eq!(offers(&mut app, ROUTE), (true, 4, true));
}

#[test]
fn ac265a_ac265b_ac265c_what_stands_in_the_way_of_any_change_stops_these_too_and_they_need_the_token() {
    let s = store_of(&planned());
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let of = shown(&mut app, ROUTE, FIRST);
    let changes = [reaches(&of), dates(&of, "2026-02-05"), adds("Half way", "2026-01-20")];
    let all_stop = |app: &mut Asking, path: &str, says: &[&str], what: &str| {
        let before = state(&s);
        for change in &changes {
            is_stopped(app, MILESTONE, &asks(path, change), says, what);
            assert_eq!(state(&s), before, "{what}: {change}");
        }
    };
    let before = state(&s);
    for change in &changes {
        let body = asks(ROUTE, change).to_string();
        for header in FROM_ELSEWHERE {
            assert_eq!(app.answer_sent_with(header, MILESTONE, &body).status, 403, "{header:?}");
        }
    }
    assert_eq!(state(&s), before);
    s.write(NEVER_SAVED, &with("project", "The rudder", "active", HELD));
    all_stop(
        &mut app,
        NEVER_SAVED,
        &["“The rudder” was never saved", "pinax commit projects/rudder.md"],
        "never saved",
    );
    fs::write(s.store().join(LOCK), "another's").expect("a lock");
    all_stop(&mut app, ROUTE, &["index.lock", "Let it finish, then try again"], "another program holds the index");
    fs::remove_file(s.store().join(LOCK)).expect("a lock removed");
    s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
    all_stop(&mut app, ROUTE, &["“Route planner” is staged", SOON], "a session staged the page");
}

const NEVER_SAVED: &str = "projects/rudder.md";
