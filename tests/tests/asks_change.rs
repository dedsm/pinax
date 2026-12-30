use std::fs;

use pinax_spec::Sandbox;
use pinax_spec::changing::{commits, state, touched};
use pinax_spec::inbox::{FLEET, LOG, ROUTE, SAIL};
use pinax_spec::long_log::{LIMIT, THEIRS, as_rotate_log_leaves, commits_a_log, committed_logs, log_of, logs};
use pinax_spec::work_changed::{
    CHANGE, DUE, HARBOUR, JIB, JUDGED, KEEL, MAST, OAR, QUOTED, RAISE, SEA, SHELF, STEP, TIDES, a_step, aside, asked,
    due, entries, finish, focus, head, is_undone, moved, puts, puts_back, reopen, saved, standing, stepped, stepping,
    the_work,
};
use serde_json::Value;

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

const OLDEST: &str = "- 2025-12-29 — the oldest of all";

fn with_an_entry(log: &str, entry: &str) -> String {
    log.replacen("\n- ", &format!("\n{entry}\n- "), 1)
}

#[test]
fn ac255a_ac255c_a_change_archives_the_older_entries_and_its_undo_takes_out_its_own_entry_alone() {
    let s = the_work();
    commits_a_log(&s, &log_of(LIMIT, OLDEST));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (before, n) = (logs(&s), commits(&s));
    let entry = "- 2026-01-05 — [[sail]]: done: Ask the harbour";
    let undo = app.makes(CHANGE, &asked(SAIL, &a_step()));
    let after = logs(&s);
    let logged = with_an_entry(before[0].as_deref().expect("a log"), entry);
    assert_eq!(after, as_rotate_log_leaves(&s, &before, &logged));
    assert_eq!((&after, commits(&s), status_of(&s)), (&committed_logs(&s), n + 1, String::new()));
    assert_eq!(touched(&s), [SAIL, "log-archive/2025.md", "log-archive/2026.md", LOG]);

    is_undone(&mut app, &undo, "a change that archived");
    let back = logs(&s);
    let kept = after[0].as_deref().expect("a log").replacen(&format!("{entry}\n"), "", 1);
    assert_eq!(back[0].as_deref(), Some(kept.as_str()), "its own entry is out");
    assert_eq!(back[1..], after[1..], "the archive is left as it is");
    assert_eq!((&back, commits(&s), status_of(&s)), (&committed_logs(&s), n + 2, String::new()));
}

#[test]
fn ac255b_a_change_archives_nothing_while_the_log_holds_what_nobody_committed() {
    let s = the_work();
    commits_a_log(&s, &log_of(LIMIT, OLDEST));
    let was = s.read(LOG);
    s.write(LOG, &with_an_entry(&was, THEIRS));
    let before = logs(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.makes(CHANGE, &asked(SAIL, &a_step()));
    assert_eq!(logs(&s)[1..], before[1..]);
    assert!(s.read(LOG).contains(THEIRS) && !saved(&s, LOG).contains(THEIRS));
    s.write(LOG, &saved(&s, LOG));
    app.makes(CHANGE, &asked(ROUTE, &a_step()));
    assert_eq!(s.read(LOG).lines().count(), 154, "the next that finds none of it does");
}

#[test]
fn ac255a_ac255c_a_change_that_writes_no_entry_and_an_undo_archive_nothing_of_a_log_past_its_limit() {
    let s = the_work();
    commits_a_log(&s, &log_of(LIMIT + 1, OLDEST));
    let before = logs(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let undo = app.makes(CHANGE, &asked(ROUTE, &moved()));
    assert_eq!(logs(&s), before, "a date");
    is_undone(&mut app, &undo, "a date");
    assert_eq!(logs(&s), before, "a date undone");

    s.write(LOG, &with_an_entry(&s.read(LOG), THEIRS));
    let undo = app.makes(CHANGE, &asked(SAIL, &a_step()));
    s.write(LOG, &saved(&s, LOG));
    is_undone(&mut app, &undo, "a step");
    assert_eq!((logs(&s), committed_logs(&s)), (before.clone(), before), "its entry alone is out");
}
