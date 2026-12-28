use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::changing::{
    FOCUSED, FROM_ELSEWHERE, GENERATED, LISTS_WHAT_IS_ASKED, SAID, UNDO, answers, commits, committed, done, message,
    said, state, stopped, tab_to, tint, touched,
};
use pinax_spec::reading::SHAPES;
use pinax_spec::waiting::{
    Part, Reading, at, field, focus_where, items, leaves, script, text_of, texts, the_box, the_date, the_page,
    the_session,
};
use pinax_spec::walking::step;
use pinax_spec::workload::page;
use pinax_spec::{Asking, Client, Heard, Sandbox, Serving, TASKS_BRANCH, dated, path_of_meeting, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-01-05T09:00:00Z";

const TODAY: &str = "Monday 5 January";

const ROUTE: &str = "projects/route.md";

const MAST: &str = "projects/mast.md";

const JIB: &str = "projects/jib.md";

const OAR: &str = "projects/oar.md";

const KEEL: &str = "projects/keel.md";

const FLEET: &str = "projects/fleet.md";

const RAISE: &str = "projects/raise.md";

const SAIL: &str = "goals/sail.md";

const SHELF: &str = "goals/shelf.md";

const SEA: &str = "areas/sea.md";

const TIDES: &str = "resources/tides.md";

const LOG: &str = "log.md";

const LOCK: &str = ".git/index.lock";

const BODY: &str = "\n## Current state\n\nDrawn by hand.\n";

const CHANGE: &str = "/api/change";

const TASK: &str = "/api/task";

const UNDOES: &str = "/api/undo";

const SAVING: &str = "Saving…";

const MOVE: &str = "Move the date…";

const GIVE: &str = "Give it a date…";

const STEP: &str = "Ask the harbour";

const QUOTED: &str = "Send \"the chart\": 2 copies #1";

const STEP_DONE: &str = "Step done";

const SET_STEP: &str = "Set the next step";

const WHAT_NEXT: &str = "Step done, what next…";

const SET_FIRST: &str = "Set the next step…";

const COMES_NEXT: &str = "What comes next?";

const ALL_DONE: &str = "All of it is done";

const ASIDE: &str = "Set aside";

const FINISH: &str = "That was all of it: finish";

const SOON: &str = "a session is about to save this page";

const STAGED_LOG: &str = "a session is about to save it";

const THEIRS_IN_THE_LOG: &str = "- 2026-01-04 — nobody committed this";

fn unsaved(kind: &str, title: &str, status: &str, fields: &[(&str, &str)]) -> String {
    page(title, kind, status, "2025-12-01", fields) + BODY
}

fn work(title: &str, fields: &[(&str, &str)]) -> String {
    unsaved("project", title, "active", fields)
}

fn stepping(title: &str, fields: &[(&str, &str)]) -> String {
    with_a_step(&work(title, fields))
}

fn with_a_step(text: &str) -> String {
    text.replacen("\nowner:", &format!("\nnext: {STEP}\nowner:"), 1)
}

fn in_focus(text: &str) -> String {
    text.replacen("\nowner:", "\nattention: focus\nowner:", 1)
}

fn that_links(text: String, to: &[&str]) -> String {
    text + &to.iter().map(|to| format!("\nThen [[{to}]].\n")).collect::<String>()
}

fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    kept(&s, pages);
    s
}

fn kept(s: &Sandbox, pages: &[(&str, String)]) {
    s.git(&["rm", "-q", "--ignore-unmatch", "--", "projects/p.md"]).ok();
    s.write(LOG, "# Log\n\nAppend-only activity log. Newest first.\n\n- Store created by `pinax init`.\n");
    for (path, text) in pages {
        s.write(path, text);
    }
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the pages are saved");
}

const DUE: (&str, &str) = ("due", "2026-01-15");

fn build_the_work(s: &Sandbox) {
    s.hooked_store();
    let telling = |text: String, lines: &str| text.replace("\n## Current", &format!("\n{lines}\n\n## Current"));
    let kept_with = |kind: &str, title: &str| with_a_step(&unsaved(kind, title, "active", &[DUE]));
    let judged = |tag: &str| stepping("Judged", &[DUE, ("tags", tag)]);
    let route = telling(stepping("Route planner", &[DUE]), "**Next:** Ask the harbour\n\n**Next:** Ask the port");
    kept(
        s,
        &[
            (ROUTE, route),
            (MAST, telling(unsaved("project", "The mast", "planned", &[]), "**Next:**")),
            (JIB, in_focus(&unsaved("project", "The jib", "blocked", &[]))),
            (OAR, stepping("The oar", &[("updated", "2026-01-05")])),
            (KEEL, unsaved("project", "The keel", "done", &[("finished", "2025-12-03")])),
            ("projects/idea.md", unsaved("project", "The idea", "idea", &[])),
            (FLEET, kept_with("initiative", "The fleet")),
            (SAIL, kept_with("goal", "Sail far")),
            (SHELF, unsaved("goal", "Sail near", "archived", &[])),
            (RAISE, stepping("Raise for Pat", &[DUE, ("parent", "[[n-abc123]]")])),
            (SEA, kept_with("area", "The sea")),
            (TIDES, kept_with("resource", "The tides")),
            ("raw/notes.md", stepping("Route planner", &[DUE])),
            (JUDGED[0], judged("[perf-review]")),
            (JUDGED[1], judged("[evidence]")),
            ("resources/pat.md", unsaved("resource", "Pat", "active", &[("tags", "[person]")])),
            ("resources/n-abc123.md", series_page("Pat and me", &["pat"], "")),
        ],
    );
}

fn the_work() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("change-work", build_the_work);
    s
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

fn puts_back(s: &Sandbox, start: &str) {
    s.git(&["reset", "-q", "--hard", start]).ok();
    s.git(&["clean", "-qfd"]).ok();
}

fn puts(s: &Sandbox, path: &str, was: &str, now: &str) {
    let text = s.read(path);
    assert!(text.contains(was), "{was:?} in {text}");
    s.write(path, &text.replace(was, now));
}

fn status_of(s: &Sandbox) -> String {
    s.git(&["status", "--porcelain"]).ok().stdout
}

fn saved(s: &Sandbox, path: &str) -> String {
    committed(s, &format!("HEAD:{path}"))
}

fn differences(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let text = s.git(&[&["diff", "--textconv", "-U0"], args].concat()).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
}

fn entries(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.starts_with("- 20")).collect()
}

fn asked(path: &str, change: &Value) -> Value {
    json!({"path": path, "change": change})
}

fn standing(was: &str, to: &str) -> Value {
    json!({"standing": {"was": was, "to": to}})
}

fn focus(to: bool) -> Value {
    json!({"focus": {"was": !to, "to": to}})
}

fn due(was: Option<&str>, to: Option<&str>) -> Value {
    json!({"due": {"was": was, "to": to}})
}

fn stepped(was: Option<&str>, to: Option<&str>) -> Value {
    json!({"step": {"was": was, "to": to}})
}

fn finish(step: Option<&str>) -> Value {
    json!({"finish": {"was": "active", "step": step}})
}

fn aside() -> Value {
    json!({"aside": {"was": "active"}})
}

fn reopen(was: &str, to: &str) -> Value {
    json!({"reopen": {"was": was, "to": to}})
}

#[track_caller]
fn is_undone(app: &mut Asking, undo: &str, what: &str) -> String {
    let answer = app.post(UNDOES, &json!({ "undo": undo }));
    let said = answer["made"]["said"].as_str().unwrap_or_else(|| panic!("{what}: it was not undone: {answer}"));
    assert!(said.starts_with("Undone"), "{what}: {said}");
    said.to_owned()
}

#[track_caller]
fn is_stopped(app: &mut Asking, at: &str, asked: &Value, says: &[&str], what: &str) {
    let answer = app.post(at, asked);
    let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{what}: {asked} was made: {answer}"));
    for says in says {
        assert!(said.contains(says), "{what}: {asked}: expected {says:?} in {said:?}");
    }
    assert_eq!(answer["stopped"]["undo"], Value::Null, "{what}: {asked}: nothing to undo");
}

const HARBOUR: &str = "**Next:** Ask the harbour";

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

#[test]
fn ac143c_ac143f_ac144e_the_commit_and_its_undo_hold_the_change_alone_and_what_others_wrote_or_staged_stays_theirs() {
    let s = the_work();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let since = "\nWritten since.\n";

    let was = saved(&s, ROUTE);
    puts(&s, ROUTE, "due: 2026-01-15", "due: 2026-01-10");
    puts(&s, ROUTE, "updated: 2025-12-01", "updated: 2026-01-02");
    puts(&s, ROUTE, "by hand", "by an agent");
    let edited = s.read(ROUTE);
    let count = commits(&s);
    let undo = app.makes(CHANGE, &asked(ROUTE, &due(Some("2026-01-10"), Some("2026-01-29"))));
    for (held, by) in [(saved(&s, ROUTE), "the commit"), (s.read(ROUTE), "the file")] {
        assert!(held.contains("\ndue: 2026-01-29\n"), "{by}, whatever each held: {held}");
    }
    for path in [ROUTE, SEA] {
        s.write(path, &(s.read(path) + since));
    }
    let sea = s.read(SEA);
    is_undone(&mut app, &undo, "a date");
    assert_eq!((commits(&s), touched(&s)), (count + 2, vec![ROUTE.to_owned()]));
    assert_eq!(message(&s), "projects: 1 file");
    assert_eq!(saved(&s, ROUTE), was, "in the commit what was committed");
    assert_eq!(s.read(ROUTE), edited + since, "in the file what the file had");
    assert_eq!(s.read(SEA), sea);

    puts(&s, OAR, "\nowner:", "\ndue: 2026-01-15\nowner:");
    s.pinax(&["commit", OAR]).ok();
    puts(&s, OAR, "due: 2026-01-15", "due: 2026-01-16");
    app.makes(CHANGE, &asked(OAR, &due(Some("2026-01-16"), Some("2026-01-29"))));
    assert_eq!(differences(&s, &["HEAD", "--", OAR]), Vec::<String>::new(), "the fact changed is the same in both");
    assert_eq!(s.git(&["status", "--porcelain", "--", OAR]).ok().stdout, "");

    let undo = app.makes(CHANGE, &asked(MAST, &standing("waiting", "active")));
    assert!(s.read(MAST).contains("\nstarted: 2026-01-05\n"));
    s.pinax(&["set", "mast", "attention", "focus"]).ok();
    s.pinax(&["commit", MAST]).ok();
    let want = s.read(MAST).replace("status: active", "status: planned").replace("started: 2026-01-05\n", "");
    let want = want.replace("updated: 2026-01-05", "updated: 2025-12-01");
    is_undone(&mut app, &undo, "the status, and what it stamped");
    assert_eq!((s.read(MAST), saved(&s, MAST)), (want.clone(), want), "what was committed since stays");

    let agent = s.read(SAIL).replace("Drawn by hand.", "Drawn by an agent.");
    s.write(SAIL, &agent);
    s.stage(JIB, &(s.read(JIB) + "\nAbout to be saved.\n"));
    s.stage("projects/new.md", &work("The rudder", &[]));
    s.write("projects/loose.md", &work("The anchor", &[]));
    let mut files = state(&s).files;
    let staged = s.git(&["diff", "--cached"]).ok().stdout;
    app.makes(CHANGE, &asked(SAIL, &due(Some(DUE.1), Some("2026-01-29"))));
    assert_eq!(touched(&s), [SAIL]);
    assert_eq!(
        differences(&s, &["HEAD~1", "HEAD", "--", SAIL]),
        ["-updated: 2025-12-01", "+updated: 2026-01-05", "-due: 2026-01-15", "+due: 2026-01-29"]
    );
    let theirs = ["-Drawn by hand.", "+Drawn by an agent."];
    assert_eq!(differences(&s, &["--", SAIL]), theirs, "git diff shows the agent's text and nothing else");
    assert_eq!(s.git(&["diff", "--cached"]).ok().stdout, staged, "what was staged stays staged");
    let mine = s.read(SAIL);
    let want =
        agent.replace("due: 2026-01-15", "due: 2026-01-29").replace("updated: 2025-12-01", "updated: 2026-01-05");
    assert_eq!(mine, want);
    files.insert(SAIL.to_owned(), mine.into_bytes());
    let mut now = s.tree();
    for generated in GENERATED {
        files.remove(generated);
        now.remove(generated);
    }
    assert_eq!(now, files, "every other file is as it was");
    let index = saved(&s, "index.md");
    assert!(!index.contains("rudder") && !index.contains("anchor"), "{index}");
    assert!(s.blob(&format!("HEAD:{SAIL}")).starts_with(pinax_spec::CRYPT_HEADER), "the page is committed encrypted");
}

#[test]
fn ac144b_ac144e_the_text_s_line_that_says_another_step_stays_and_an_undo_leaves_the_entries_of_others() {
    let s = the_work();
    let lines = |text: &str| -> Vec<String> {
        text.lines().filter(|line| line.starts_with("**Next:**")).map(str::to_owned).collect()
    };
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let first = s.read(ROUTE);
    let undo = app.makes(CHANGE, &asked(ROUTE, &stepped(Some(STEP), Some("Send the chart"))));
    s.pinax(&["log", "[[route]]: seen by Ann"]).ok();
    s.pinax(&["commit", LOG]).ok();
    is_undone(&mut app, &undo, "a step, once another logged");
    assert_eq!(entries(&s.read(LOG)), ["- 2026-01-05 — [[route]]: seen by Ann"]);
    assert_eq!(s.read(ROUTE), first);

    let whoever = "**Next:** Ask whoever is there";
    let port = "**Next:** Ask the port";
    let agent = first.replace(HARBOUR, whoever);
    s.write(ROUTE, &agent);
    let undo = app.makes(CHANGE, &asked(ROUTE, &stepped(Some(STEP), Some("Paint it"))));
    assert_eq!(lines(&s.read(ROUTE)), [whoever, port], "in the file, the agent's");
    assert_eq!(lines(&saved(&s, ROUTE)), ["**Next:** Paint it", port], "in the commit, the step's");
    is_undone(&mut app, &undo, "a step, beside the agent's line");
    assert_eq!(s.read(ROUTE), agent, "in the file what the file had");
    assert_eq!(lines(&saved(&s, ROUTE)), [HARBOUR, port]);

    s.pinax(&["new", "project", "pier"]).ok();
    s.pinax(&["commit", "projects/pier.md"]).ok();
    assert!(lines(&s.read("projects/pier.md"))[0].contains("<!--"), "a new page says how to fill it");
    app.makes(CHANGE, &asked("projects/pier.md", &stepped(None, Some("Count the boats"))));
    assert_eq!(lines(&s.read("projects/pier.md")), ["**Next:** Count the boats"]);
}

struct Obstacle {
    name: &'static str,
    stands: fn(&Sandbox),
    path: &'static str,
    stops: fn() -> Vec<Value>,
    says: &'static [&'static str],
}

fn a_step() -> Value {
    stepped(Some(STEP), Some("Send the chart"))
}

fn moved() -> Value {
    due(Some(DUE.1), Some("2026-01-29"))
}

const OBSTACLES: [Obstacle; 12] = [
    Obstacle {
        name: "another program holds the index",
        stands: |s| fs::write(s.store().join(LOCK), "another's").expect("a lock"),
        path: ROUTE,
        stops: || vec![moved(), a_step()],
        says: &["index.lock", "Let it finish, then try again"],
    },
    Obstacle {
        name: "the page is not valid",
        stands: |s| puts(s, ROUTE, "\nverified: 2025-12-01", "\nverified: soon"),
        path: ROUTE,
        stops: || vec![moved()],
        says: &["verified 'soon' is not an ISO YYYY-MM-DD date", "Put that right, then try again"],
    },
    Obstacle {
        name: "the gate refuses",
        stands: |s| {
            for (path, other) in [("areas/c1.md", "c2"), ("areas/c2.md", "c1")] {
                s.write(path, &unsaved("area", other, "active", &[("parent", &format!("[[{other}]]"))]));
            }
            s.git(&["add", "areas"]).ok();
            s.commit_past_hooks("areas: 2 files");
        },
        path: ROUTE,
        stops: || vec![moved()],
        says: &["parent cycle", "Put that right, then try again"],
    },
    Obstacle {
        name: "a session staged the page",
        stands: |s| s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n")),
        path: ROUTE,
        stops: || vec![moved(), a_step()],
        says: &["“Route planner” is staged", SOON],
    },
    Obstacle {
        name: "the page was never saved",
        stands: |s| s.write("projects/new.md", &work("The rudder", &[])),
        path: "projects/new.md",
        stops: || vec![focus(true)],
        says: &["“The rudder” was never saved", "pinax commit projects/new.md"],
    },
    Obstacle {
        name: "a session staged a page not saved before",
        stands: |s| s.stage("projects/new.md", &work("The rudder", &[])),
        path: "projects/new.md",
        stops: || vec![focus(true)],
        says: &[SOON],
    },
    Obstacle {
        name: "a session staged the log",
        stands: |s| s.stage(LOG, &(s.read(LOG) + "- 2026-01-04 — about to be saved\n")),
        path: ROUTE,
        stops: || vec![a_step(), finish(None), finish(Some(STEP)), aside()],
        says: &[LOG, STAGED_LOG],
    },
    Obstacle {
        name: "the date shown is another by now",
        stands: |s| puts(s, ROUTE, "due: 2026-01-15", "due: 2026-01-22"),
        path: ROUTE,
        stops: || vec![moved()],
        says: &["“Route planner” is due on 22 January now"],
    },
    Obstacle {
        name: "the status shown is another by now",
        stands: |s| puts(s, ROUTE, "status: active", "status: done"),
        path: ROUTE,
        stops: || vec![standing("active", "blocked")],
        says: &["“Route planner” is done now"],
    },
    Obstacle {
        name: "it is in focus by now",
        stands: |s| puts(s, ROUTE, "\nowner: me", "\nattention: focus\nowner: me"),
        path: ROUTE,
        stops: || vec![focus(true)],
        says: &["“Route planner” is in focus now"],
    },
    Obstacle {
        name: "the step shown is another by now",
        stands: |s| puts(s, ROUTE, "next: Ask the harbour", "next: Ask Ann instead"),
        path: ROUTE,
        stops: || vec![a_step(), finish(Some(STEP))],
        says: &["Ask Ann instead"],
    },
    Obstacle {
        name: "the store is locked",
        stands: |s| drop(s.pinax(&["encrypt", "--lock"]).ok()),
        path: ROUTE,
        stops: || vec![moved(), a_step()],
        says: &["store is locked", "pinax encrypt --unlock"],
    },
];

#[test]
fn ac143c_ac143d_ac143g_ac144b_what_stands_in_the_way_of_a_change_stops_it_whole_and_says_what_to_do() {
    let s = the_work();
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for Obstacle { name, stands, path, stops, says } in &OBSTACLES {
        stands(&s);
        let before = state(&s);
        for change in stops() {
            is_stopped(&mut app, CHANGE, &asked(path, &change), says, name);
            assert_eq!(state(&s), before, "{name}: {change}");
        }
        let lock = s.store().join(LOCK);
        assert_eq!(lock.exists(), name.contains("holds the index"), "{name}: no lock is left behind");
        if lock.exists() {
            assert_eq!(fs::read_to_string(&lock).expect("a lock"), "another's");
            fs::remove_file(lock).expect("a lock removed");
        }
        if name.contains("staged the log") {
            app.makes(CHANGE, &asked(ROUTE, &focus(true)));
            assert_ne!(
                s.git(&["status", "--porcelain", "--", LOG]).ok().stdout,
                "",
                "a change with no entry needs no log"
            );
        }
        if !name.contains("locked") {
            puts_back(&s, &start);
        }
    }
}

#[test]
fn ac143d_ac143g_ac144e_an_unrelated_edit_stops_nothing_and_an_undo_that_waits_can_be_asked_again() {
    let s = the_work();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    puts(&s, SAIL, "due: 2026-01-15", "due: 2026-01-23");
    puts(&s, SAIL, "status: active", "status: blocked");
    puts(&s, SAIL, "Drawn by hand.", "Drawn again.");
    app.makes(CHANGE, &asked(SAIL, &stepped(Some(STEP), Some("Rest"))));
    let now = s.read(SAIL);
    for held in ["\ndue: 2026-01-23\n", "\nstatus: blocked\n", "\nnext: Rest\n", "Drawn again."] {
        assert!(now.contains(held), "{held:?} in {now}");
    }
    let held = saved(&s, SAIL);
    assert!(held.contains("\ndue: 2026-01-15\n") && held.contains("\nnext: Rest\n"), "{held}");

    let undo = app.makes(CHANGE, &asked(ROUTE, &moved()));
    s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
    app.is_not_undone(&s, &undo, "a session staged the page since", SOON);
    s.pinax(&["commit", "--checked", ROUTE]).ok();
    is_undone(&mut app, &undo, "the page, saved");
    assert!(s.read(ROUTE).contains("\ndue: 2026-01-15\n") && s.read(ROUTE).contains("About to be saved."));

    let undo = app.makes(CHANGE, &asked(ROUTE, &a_step()));
    s.stage(LOG, &(s.read(LOG) + "- 2026-01-04 — about to be saved\n"));
    app.is_not_undone(&s, &undo, "the log is staged", STAGED_LOG);
    s.pinax(&["commit", LOG]).ok();
    is_undone(&mut app, &undo, "the log, saved");
    assert_eq!(
        entries(&s.read(LOG)),
        ["- 2026-01-05 — [[sail]]: done: Ask the harbour", "- 2026-01-04 — about to be saved"]
    );
}

type Since = fn(&Sandbox);

#[test]
fn ac143f_ac144e_undo_is_refused_whole_when_what_it_put_there_changed_since_and_updated_alone_never_refuses_it() {
    let cases: [(&str, &str, Value, Since); 10] = [
        ("the date", ROUTE, moved(), |s| puts(s, ROUTE, "due: 2026-01-29", "due: 2026-02-03")),
        ("the step", ROUTE, a_step(), |s| puts(s, ROUTE, "next: Send the chart", "next: Send the tide tables")),
        ("the entry", ROUTE, a_step(), |s| puts(s, LOG, "done: Ask the harbour", "done: Ask the harbour, at last")),
        ("the entry, taken out", ROUTE, a_step(), |s| {
            puts(s, LOG, "- 2026-01-05 — [[route]]: done: Ask the harbour\n", "");
        }),
        ("the day it finished", ROUTE, finish(Some(STEP)), |s| {
            puts(s, ROUTE, "finished: 2026-01-05", "finished: 2026-01-02");
        }),
        ("the day it started", MAST, standing("waiting", "active"), |s| {
            puts(s, MAST, "started: 2026-01-05", "started: 2025-12-20");
        }),
        ("the status", ROUTE, standing("active", "blocked"), |s| puts(s, ROUTE, "status: blocked", "status: waiting")),
        ("the focus", ROUTE, focus(true), |s| puts(s, ROUTE, "attention: focus", "attention: tracking")),
        ("the status it was set aside with", ROUTE, aside(), |s| puts(s, ROUTE, "status: archived", "status: active")),
        ("the status it was opened again with", KEEL, reopen("done", "active"), |s| {
            puts(s, KEEL, "status: active", "status: blocked");
        }),
    ];
    let s = the_work();
    let start = head(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (what, path, change, since) in cases {
        let undo = app.makes(CHANGE, &asked(path, &change));
        since(&s);
        app.is_not_undone(&s, &undo, what, "changed since");
        puts_back(&s, &start);
    }
    let undo = app.makes(CHANGE, &asked(ROUTE, &standing("active", "blocked")));
    puts(&s, ROUTE, "updated: 2026-01-05", "updated: 2026-01-04");
    is_undone(&mut app, &undo, "the day it was updated, alone");
    let now = s.read(ROUTE);
    assert!(now.contains("\nstatus: active\n") && now.contains("\nupdated: 2026-01-04\n"), "{now}");
    assert!(saved(&s, ROUTE).contains("\nstatus: active\n"));
}

const JUDGED: [&str; 2] = ["projects/judged.md", "projects/evidence.md"];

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

#[track_caller]
fn kept_out(s: &Sandbox, app: &mut Asking, web: &Serving<'_>, at: &str, asked: &Value) {
    let (before, history, body) = (state(s), task_history(s), asked.to_string());
    let url = format!("{}{at}", web.origin());
    let said = s.client().request_with("POST", &url, &[], &body).expect("an answer");
    assert_eq!(said.status, 403, "{asked}: with no token");
    for header in FROM_ELSEWHERE.into_iter().chain([("host", "evil.example")]) {
        let said = app.answer_sent_with(header, at, &body);
        assert_eq!(said.status, 403, "{asked}: {header:?}");
    }
    assert_eq!((state(s), task_history(s)), (before, history), "{asked}");
}

#[test]
fn ac143h_ac145d_a_change_a_finishing_and_their_undoing_need_the_token_and_the_app_s_own_origin() {
    let s = promising(&[(ROUTE, work("Route planner", &[DUE]))]);
    let far = s.real().join("far.git");
    s.runner("git").run(&["init", "-q", "--bare", far.to_str().expect("UTF-8")]).ok();
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    s.git(&["remote", "add", "origin", far.to_str().expect("UTF-8")]).ok();
    let keel = s.root().join("keel.md");
    fs::write(&keel, work("The keel", &[("due", "2026-01-04")])).expect("a page to come");
    let received = far.join("hooks/post-receive");
    is_a_program(&received, &format!("cp '{}' '{}/projects/keel.md'", keel.display(), s.store().display()));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let asks = json!({ "done": rota });
    kept_out(&s, &mut app, &web, TASK, &asks);
    assert!(s.task_is_open(&rota));
    let undoes = json!({"undo": app.makes(TASK, &asks)});
    app.is_told_of(KEEL);
    let refs = s.runner("git").cwd(&far).run(&["for-each-ref", "--format=%(refname)"]).ok().stdout;
    assert_eq!(refs.trim(), format!("refs/heads/{TASKS_BRANCH}"), "the tasks' branch is sent, and nothing else");
    kept_out(&s, &mut app, &web, UNDOES, &undoes);
    assert!(!s.task_is_open(&rota));
    assert!(app.post(UNDOES, &undoes)["made"].is_object(), "the same request, let in, undoes it");
    assert!(s.task_is_open(&rota));

    s.git(&["remote", "remove", "origin"]).ok();
    let asks = asked(ROUTE, &moved());
    kept_out(&s, &mut app, &web, CHANGE, &asks);
    let before = s.read(ROUTE);
    let undoes = json!({"undo": app.makes(CHANGE, &asks)});
    assert_ne!(s.read(ROUTE), before, "the same request, let in, is a change");
    kept_out(&s, &mut app, &web, UNDOES, &undoes);
    assert!(app.post(UNDOES, &undoes)["made"].is_object());
}

fn is_a_program(at: &std::path::Path, does: &str) {
    fs::write(at, format!("#!/bin/sh\n{does}\n")).expect("a program");
    fs::set_permissions(at, fs::Permissions::from_mode(0o755)).expect("executable");
}

fn encrypts_nothing(s: &Sandbox) {
    let fake = s.root().join("fake-git-crypt");
    is_a_program(&fake, "exec cat");
    s.git(&["config", "filter.git-crypt.clean", &format!("\"{}\" clean", fake.display())]).ok();
}

#[test]
fn ac162f_what_the_push_of_a_change_refuses_is_said_where_the_app_runs_with_the_way_back() {
    let s = the_work();
    s.bare_remote();
    let sent = s.remote_head();
    encrypts_nothing(&s);
    let mut web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let answer = app.post(CHANGE, &asked(ROUTE, &moved()));
    assert!(answer["made"]["said"].is_string(), "{answer}");
    let head = head(&s);
    web.notes(&format!("pinax-gate: {head} {ROUTE}: not ciphertext"));
    web.notes(&format!("reset {head}~1"));
    web.notes("pinax: not pushed");
    assert_eq!(s.remote_head(), sent);
}

#[test]
fn ac156f_a_task_changed_in_the_app_that_was_not_sent_says_so_where_the_app_runs() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let remote = s.bare_remote();
    let away = s.root().join("away.git");
    fs::rename(&remote, &away).expect("the remote gone");
    let mut web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.makes(TASK, &json!({"done": rota}));
    web.notes("pinax: the change of the tasks is kept but not sent");
    fs::rename(&away, &remote).expect("the remote back");
    encrypts_nothing(&s);
    app.makes(TASK, &json!({"done": notes}));
    let tip = s.git(&["rev-parse", TASKS_BRANCH]).ok().stdout.trim().to_owned();
    web.notes(&format!("pinax-gate: {tip} done/{notes}.toml: not ciphertext"));
    web.notes(&format!("reset --hard {tip}~1"));
    web.notes("pinax: not pushed — the pre-push check refused it (above)");
    assert_ne!(s.runner("git").cwd(&remote).run(&["rev-parse", "--verify", "-q", TASKS_BRANCH]).code, 0);
}

const PAT: &str = "resources/pat-doe.md";

const PROMISES: &str = "[tasks]\nowed_tag = \"they-wait\"\nwaiting_tag = \"i-wait\"\nowed_alert_days = 5\n\
                        [day]\npick_max = 2\nfocus_reserve = 0\n";

const MINE: [&str; 2] = ["they-wait", "pat-doe"];

const THEIRS: [&str; 2] = ["i-wait", "pat-doe"];

const ROTA: &str = "Send the rota";

const NOTES: &str = "Write the notes";

const NAMES: &str = "Two names";

const WAITING: &str = "Waiting and blocked";

const MARKS: [&str; 4] = ["New", "Changed just now", "Changed", "Just added"];

fn build_the_promises(s: &Sandbox) {
    s.hooked_store();
    let pat = unsaved("resource", "Pat Doe", "active", &[("tags", "[person]")]);
    kept(s, &[("pinax.toml", PROMISES.to_owned()), (PAT, pat)]);
}

fn promising(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("change-promises", build_the_promises);
    if !pages.is_empty() {
        for (path, text) in pages {
            s.write(path, text);
        }
        s.commit_all_past_the_gate("store: more pages");
    }
    s
}

fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

fn finishes(s: &Sandbox, uuid: &str) {
    s.pinax(&["task", "done", uuid]).ok();
}

fn task_history(s: &Sandbox) -> String {
    s.git(&["log", "--format=%H %s", TASKS_BRANCH, "--"]).ok().stdout
}

fn takes_out_the_task(s: &Sandbox, file: &str) {
    let folder = s.tasks_folder();
    s.git_in(&folder, &["rm", "-q", file]).ok();
    s.git_in(&folder, &["-c", "core.hooksPath=/dev/null", "commit", "-qm", "tasks: 1 file"]).ok();
}

const NOT_SAVED: &str = "Your tasks could not be saved.";

const AS_GIT_SAYS: &str = "Put right what git says below, then try again.";

const ONCE_GIT_IS_FREE: &str = "Another program is using git: let it finish, then try again.";

const ONCE_THEY_ARE_READ: &str = "They cannot be read: put right what is said below, then try again.";

#[track_caller]
fn is_not_saved(app: &mut Asking, (at, asked): (&str, &Value), to_do: &str, why: &[&str], what: &str) {
    let answer = app.post(at, asked);
    let part = |name: &str| {
        answer["stopped"][name].as_str().unwrap_or_else(|| panic!("{what}: no {name}: {answer}")).to_owned()
    };
    let (said, detail) = (part("said"), part("detail"));
    assert_eq!(said, format!("{NOT_SAVED} {to_do}"), "{what}");
    for why in why {
        assert!(detail.contains(why) && !said.contains(why), "{what}: {why:?} is its detail alone: {answer}");
    }
}

#[track_caller]
fn has_its_reason_under_it(client: &mut Client, why: &str) {
    let below = format!(
        "(() => {{
            const at = (says) => [...document.querySelectorAll('[data-line] *')].findLast((one) => one.textContent.includes(says)).getBoundingClientRect();
            return at({why:?}).top >= at({NOT_SAVED:?}).bottom - 1;
        }})()"
    );
    client.has(script(&below).called(format!("{why} stands under what is said")), true);
}

fn signs_with_nothing(s: &Sandbox, signs: bool) {
    s.git(&["config", "commit.gpgsign", if signs { "true" } else { "false" }]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
}

#[test]
fn ac145b_undo_makes_the_task_what_it_was_and_keeps_every_other_change() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    s.pinax(&["task", "set", &rota, "--due", "2026-01-20", "--tag", "harbour"]).ok();
    s.pinax(&["task", "start", &rota]).ok();
    let was = s.kept_task(&rota);
    let undo = app.makes(TASK, &json!({"done": rota}));
    assert!(!s.task_is_open(&rota));
    let late = s.keeps_task("Added since", &MINE, "2026-01-02");
    s.pinax(&["task", "set", &notes, "--tag", "later"]).ok();
    is_undone(&mut app, &undo, ROTA);
    let now = s.kept_task(&rota);
    for key in ["state", "tags", "page", "due", "text", "notes", "created", "done", "fields"] {
        assert_eq!(now[key], was[key], "{key}");
    }
    assert!(s.task_is_open(&rota) && s.task_is_open(&late));
    assert!(s.kept_task(&notes)["tags"].as_array().expect("tags").contains(&json!("later")));
}

#[test]
fn ac145b_undo_takes_back_only_the_finishing_this_run_made_after_a_rebase_on_another_machine_s_tasks_too() {
    let s = promising(&[]);
    let reopened: fn(&Sandbox, &str) = |s, uuid| drop(s.pinax(&["task", "reopen", uuid]).ok());
    let finished_again: fn(&Sandbox, &str) = |s, uuid| {
        s.pinax(&["task", "reopen", uuid]).ok();
        finishes(s, uuid);
    };
    let cases =
        [(ROTA, reopened, "is open already", true), (NOTES, finished_again, "changed since it was finished", false)];
    let tasks = cases.map(|(text, ..)| s.keeps_task(text, &MINE, "2025-12-20"));
    let rebased = s.keeps_task("The ledger", &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for ((text, meanwhile, why, is_there), uuid) in cases.into_iter().zip(&tasks) {
        let undo = app.makes(TASK, &json!({"done": uuid}));
        meanwhile(&s, uuid);
        let history = task_history(&s);
        app.is_not_undone(&s, &undo, text, &format!("{} {why}", short(uuid)));
        assert_eq!((task_history(&s), s.task_is_open(uuid)), (history, is_there), "{text}");
    }
    let undo = app.makes(TASK, &json!({"done": rebased}));
    let folder = s.tasks_folder();
    let onto = ["commit-tree", "HEAD~1^{tree}", "-p", "HEAD~1", "-m", "tasks: 1 file"];
    let theirs = s.git_in(&folder, &onto).ok().stdout;
    s.git_in(&folder, &["-c", "core.hooksPath=/dev/null", "rebase", "-q", "--onto", theirs.trim(), "HEAD~1"]).ok();
    assert!(!s.task_is_open(&rebased));
    is_undone(&mut app, &undo, "rebased on another machine's");
    assert!(s.task_is_open(&rebased));

    let undo = app.makes(TASK, &json!({"done": rebased}));
    let file = folder.join(format!("done/{rebased}.toml"));
    let by_hand = format!("{}notes = \"Said by hand\"\n", fs::read_to_string(&file).expect("the task's file"));
    fs::write(&file, &by_hand).expect("a note written by hand");
    let why = format!("{} changed since it was finished", short(&rebased));
    app.is_not_undone(&s, &undo, "a note was written by hand", &why);
    assert_eq!(fs::read_to_string(&file).expect("the task's file"), by_hand);
    assert!(!s.task_is_open(&rebased));
}

#[test]
fn ac145c_ac184m_what_stops_a_finishing_is_said_and_why_under_it_and_leaves_the_task_as_it_was() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let done = json!({ "done": rota });
    let history = task_history(&s);
    signs_with_nothing(&s, true);
    is_not_saved(&mut app, (TASK, &done), AS_GIT_SAYS, &["/nonexistent/gpg"], "a commit that cannot be signed");
    assert_eq!((s.task_is_open(&rota), task_history(&s)), (true, history.clone()));
    signs_with_nothing(&s, false);
    let lock = s.git_in(&s.tasks_folder(), &["rev-parse", "--path-format=absolute", "--git-path", "index.lock"]).ok();
    let lock = lock.stdout.trim();
    fs::write(lock, "").expect("git's lock");
    is_not_saved(&mut app, (TASK, &done), ONCE_GIT_IS_FREE, &[lock], "git's lock, taken");
    fs::remove_file(lock).expect("the lock gone");
    let file = s.tasks_folder().join(format!("open/{rota}.toml"));
    let kept = fs::read(&file).expect("the task's file");
    fs::write(&file, "text = \n").expect("the file, broken");
    let (named, way) = (format!("tasks unavailable: open/{rota}.toml: "), format!("checkout -- open/{rota}.toml"));
    is_not_saved(&mut app, (TASK, &done), ONCE_THEY_ARE_READ, &[&named, &way], "a file that cannot be read");
    fs::write(&file, kept).expect("the file, as it was");
    assert_eq!(task_history(&s), history);

    app.makes(TASK, &done);
    let history = task_history(&s);
    assert_eq!(app.post(TASK, &done), "already");
    assert_eq!(task_history(&s), history, "it is finished already");
    takes_out_the_task(&s, &format!("done/{rota}.toml"));
    let id = short(&rota);
    is_stopped(&mut app, TASK, &done, &[&format!("no task {id}")], "a task that is gone");
    assert!(s.pinax(&["task", "done", &id]).code(1).stderr.contains(&format!("no task {id}")));
}

#[test]
fn ac184m_every_change_of_a_task_that_cannot_be_saved_says_so_and_what_to_do_and_its_undo_too() {
    let s = promising(&[(KEEL, unsaved("project", "The keel", "active", &[]))]);
    let [rota, notes, names] = [ROTA, NOTES, NAMES].map(|text| s.keeps_task(text, &[], "2025-12-20"));
    finishes(&s, &names);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let finished = app.makes(TASK, &json!({ "done": notes }));
    let dated = app.makes(TASK, &json!({"due": {"task": rota, "was": null, "to": "2026-01-20"}}));
    let added = app.makes(TASK, &json!({"added": {"text": "Go", "under": null, "due": null}}));
    let history = task_history(&s);
    signs_with_nothing(&s, true);
    for (at, asked, what) in [
        (TASK, json!({ "done": rota }), "a finishing"),
        (TASK, json!({ "reopened": names }), "one opened again"),
        (TASK, json!({"due": {"task": rota, "was": "2026-01-20", "to": null}}), "a date"),
        (TASK, json!({"under": {"task": rota, "page": KEEL}}), "a page"),
        (TASK, json!({"added": {"text": "Come", "under": null, "due": null}}), "a new one"),
        (UNDOES, json!({ "undo": finished }), "a finishing's undo"),
        (UNDOES, json!({ "undo": dated }), "a date's undo"),
        (UNDOES, json!({ "undo": added }), "a new one's undo"),
    ] {
        is_not_saved(&mut app, (at, &asked), AS_GIT_SAYS, &["/nonexistent/gpg"], what);
    }
    assert_eq!(task_history(&s), history);
}

#[track_caller]
fn is_clean(client: &mut Client, what: &str, (scheme, width): (&str, u32)) {
    assert_eq!(client.violations(), json!([]), "{what}, in {scheme} at {width}");
    let overflow = "document.documentElement.scrollWidth - document.documentElement.clientWidth";
    client.has(script(overflow).called(format!("{what}, in {scheme} at {width}")), 0);
}

#[track_caller]
fn starts(client: &mut Client, web: &Serving<'_>, (scheme, width): (&str, u32)) {
    client.open_as(web.address(), scheme, (width, 900));
    client.shows(TODAY);
}

#[track_caller]
fn to(client: &mut Client, path: &str, title: &str) {
    client.until(&format!(
        "(() => {{
            const at = [...document.querySelectorAll('a')].find((at) => at.checkVisibility() && at.pathname === {path:?});
            at?.click();
            return !!at;
        }})()"
    ));
    client.until(&format!("location.pathname === {path:?}"));
    client.offers("heading", title);
}

#[track_caller]
fn to_page(client: &mut Client, path: &str, title: &str) {
    to(client, &format!("/{path}"), title);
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
fn a_date_is_asked_for(client: &mut Client) {
    client.until("document.querySelector('[role=dialog] input[type=date]') !== null");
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

#[track_caller]
fn undone(client: &mut Client) {
    client.choose("button", UNDO);
    answers(client, "Undone");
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

const PLACE: &str = "((words) => [...document.querySelectorAll('body *')]
    .findLast((at) => at.textContent?.includes(words) && at.checkVisibility()).getBoundingClientRect())";

const FOOT: &str = "((words) => {
    const at = [...document.querySelectorAll('body *')].findLast((at) => at.textContent.includes(words) && at.checkVisibility());
    const { top, bottom } = at.getBoundingClientRect();
    return bottom <= innerHeight && top > innerHeight * 0.75;
})";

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

#[track_caller]
fn moved_two_weeks(client: &mut Client) {
    client.choose("button", "Due 15 January");
    a_date_is_asked_for(client);
    client.click("Two weeks later");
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

const SHOWS_ALL: &str = "document.querySelectorAll('main section').forEach((at) => {
    if (!at.textContent.startsWith('Late'))
        [...at.querySelectorAll('button')].filter((one) => one.textContent.startsWith('Show')).forEach((one) => one.click());
})";

const STEP_FIELD: &str = "document.activeElement?.matches('[role=dialog] input:not([type=date])')";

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
fn step_dialog(client: &mut Client, opens: &str) {
    client.choose("button", opens);
    client.until(STEP_FIELD);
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

#[test]
fn ac143c_ac143d_ac143f_ac143g_ac144b_what_stops_a_change_or_an_undo_is_said_in_red_where_it_was_asked() {
    let filler: String = (0..40).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let s = store_of(&[
        (ROUTE, stepping("Route planner", &[DUE])),
        (MAST, that_links(work("The mast", &[]), &["route"])),
        (OAR, work("The oar", &[DUE])),
    ]);
    let key = s.export_key_at(&s.store(), "store").display().to_string();
    let new = "projects/new.md";
    s.write(new, &(that_links(work("The keel", &[]), &["mast"]) + "\n" + &filler));
    s.stage(OAR, &(s.read(OAR) + "\nAbout to be saved.\n"));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let never = "“The keel” was never saved";

    step(client, "a page another session staged is not changed", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, OAR, "The oar");
        let before = state(&s);
        moved_two_weeks(client);
        stopped(client, &["“The oar” is staged", SOON]);
        is_clean(client, "a red line", SHAPES[0]);
        assert_eq!(state(&s), before);
    });
    step(client, "nor one nobody ever saved, said where a narrow window shows it below the page's end", |client| {
        let before = state(&s);
        to(client, "/lists/projects", "Projects");
        to_page(client, new, "The keel");
        client.choose("button", "Put in focus");
        stopped(client, &[never, "pinax commit projects/new.md"]);
        assert_eq!(state(&s), before);
        client.resize(760, 900);
        client.until("innerWidth === 760");
    });
    step(client, "another page is, beside them", |client| {
        client.resize(1440, 900);
        to_page(client, MAST, "The mast");
        client.choose("button", "Put in focus");
        done(client, "“The mast” is now in focus");
        s.git(&["add", new]).ok();
        s.commit_past_hooks("projects: 2 files");
    });
    step(client, "a date is moved from the one the screen showed, or not at all", |client| {
        to_page(client, ROUTE, "Route planner");
        client.hold_answers(CHANGE);
        moved_two_weeks(client);
        puts(&s, ROUTE, "due: 2026-01-15", "due: 2026-01-22");
        let before = state(&s);
        client.offers("button", "Due 22 January");
        client.let_answers_come();
        client.until(&format!("/22 January/.test({SAID})"));
        stopped(client, &["22 January"]);
        assert_eq!(state(&s), before);
    });
    step(client, "a status, a focus and a step too", |client| {
        let asks: [(&str, &str, &str, &str); 3] = [
            ("the status", "status: active", "status: done", "“Route planner” is done now"),
            ("the focus", "\nowner: me", "\nattention: focus\nowner: me", "“Route planner” is in focus now"),
            ("the last step", "next: Ask the harbour", "next: Ask Bo instead", "Ask Bo instead"),
        ];
        for (what, was, now, says) in asks {
            let kept = s.read(ROUTE);
            client.offers("button", "Put in focus");
            client.hold_answers(CHANGE);
            match what {
                "the status" => status(client, "Active", "Blocked"),
                "the focus" => client.choose("button", "Put in focus"),
                _ => {
                    step_dialog(client, STEP_DONE);
                    client.choose("button", FINISH);
                }
            }
            puts(&s, ROUTE, was, now);
            let before = state(&s);
            client.let_answers_come();
            client.until(&format!("{SAID}.includes({says:?})"));
            stopped(client, &[says]);
            assert_eq!(state(&s), before, "{what}");
            s.write(ROUTE, &kept);
        }
    });
    step(client, "an undo of what changed since is refused, and is offered no more", |client| {
        client.offers("button", "Due 22 January");
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        puts(&s, ROUTE, "attention: focus", "attention: tracking");
        client.offers("button", "Put in focus");
        let before = state(&s);
        client.choose("button", UNDO);
        stopped(client, &["changed since"]);
        assert_eq!(state(&s), before);
    });
    step(client, "one that must wait can be asked again", |client| {
        status(client, "Active", "Blocked");
        answers(client, "“Route planner” is now blocked");
        s.stage(ROUTE, &(s.read(ROUTE) + "\nAbout to be saved.\n"));
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes({SOON:?})"));
        client.has(tint(SOON), "red");
        s.pinax(&["commit", "--checked", ROUTE]).ok();
        undone(client);
        assert!(s.read(ROUTE).contains("\nstatus: active\n") && s.read(ROUTE).contains("About to be saved."));
    });
    step(client, "after a lock took a dialog away, a change on its way says so again", |client| {
        client.choose("button", "Due 22 January");
        a_date_is_asked_for(client);
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
        client.shows("Put in focus");
        client.hold_answers(CHANGE);
        client.choose("button", "Put in focus");
        answers(client, SAVING);
        client.let_answers_come();
        answers(client, "is now in focus");
    });
    step(client, "a store locked meanwhile takes no change, names nothing and says how to unlock it", |client| {
        client.hold_answers(CHANGE);
        status(client, "Active", "Blocked");
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        let before = state(&s);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
        stopped(client, &["store is locked"]);
        assert_eq!(state(&s), before);
        #[expect(
            clippy::disallowed_methods,
            reason = "the store is shut and the answer said: a name would stand beside it"
        )]
        let text = client.text();
        assert!(!text.contains("Route"), "{text}");
    });
}

#[test]
fn ac143g_a_change_on_its_way_says_so_after_300_ms_no_sooner_and_a_second_click_makes_none() {
    let s = the_work();
    let web = s.serve(&[]);
    let client = &mut s.client();
    let before = commits(&s);

    step(client, "the page, its clock stopped", |client| {
        starts(client, &web, SHAPES[0]);
        client.time_stands_still("2026-01-05T09:00:00");
        client.goto(&format!("{}/{ROUTE}", web.origin()));
        client.offers("button", "Put in focus");
    });
    step(client, "nothing is said for 299 ms, and then that it is saving", |client| {
        client.hold_answers(CHANGE);
        client.choose("button", "Put in focus");
        client.time_passes(299);
        #[expect(clippy::disallowed_methods, reason = "the clock stands at 299 ms, before anything may be said")]
        let text = client.text();
        assert!(!text.contains(SAVING), "{text}");
        client.time_passes(2);
        answers(client, SAVING);
    });
    step(client, "a second click meanwhile makes no change", |client| {
        let again = "[...document.querySelectorAll('main header button')]
            .filter((at) => ['Put in focus', 'In focus'].includes(at.textContent.trim())).map((at) => at.click()).length";
        client.has(script(again).called("a second click was made"), 1);
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('is now in focus')"));
        client.gone(SAVING);
        let asked = client.traffic().iter().filter(|heard| heard.url.ends_with(CHANGE)).count();
        assert_eq!(asked, 1, "the second click asked for nothing");
        client.choose("button", UNDO);
        client.until(&format!("{SAID}.includes('Undone')"));
        assert_eq!(commits(&s), before + 2, "one change and its undo");
        assert!(!s.read(ROUTE).contains("attention"));
    });
}

#[track_caller]
fn first_item_keeps_the_focus(client: &mut Client) {
    client.until("document.activeElement.matches('[role=menu] [role^=menuitem]') && document.querySelector('[role=menu] [role^=menuitem][tabindex=\"-1\"]') !== null");
    client.does("new Promise((after_the_menu_s_own_timer) => setTimeout(after_the_menu_s_own_timer))");
}

const ON_A_ROWS_MENU: &str = "document.activeElement.matches('[aria-haspopup]')";

const ROUTE_S_MENU: &str = "document.activeElement.closest('li')?.textContent.includes('Route planner') && document.activeElement.matches('[aria-haspopup]')";

fn on_what_says(text: &str) -> Part {
    focus_where(&format!("{FOCUSED} === {text:?}"))
}

#[track_caller]
fn goes_to_and_enters(client: &mut Client, text: &str) {
    tab_to(client, &format!("{FOCUSED} === {text:?}"));
    client.press_on(&on_what_says(text), "Enter");
}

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

#[test]
fn ac143e_ctrl_z_belongs_to_the_session_that_has_the_keys() {
    let s = store_of(&[(ROUTE, work("Route planner", &[DUE]))]).with_hc();
    let store = s.store().display().to_string();
    s.write_local(&format!(
        "[stores.\"{store}\".hooks]\nwarm = \"off\"\n[stores.\"{store}\".web]\nagent = \"marking-agent\"\n"
    ));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let before = commits(&s);

    step(client, "a session beside the page", |client| {
        starts(client, &web, SHAPES[0]);
        to(client, "/lists/projects", "Projects");
        to_page(client, ROUTE, "Route planner");
        client.choose("button", "Start a session");
        client.shows("marks asked");
    });
    step(client, "the line of a change covers no row of the session's", |client| {
        client.choose("button", "Put in focus");
        answers(client, "“Route planner” is now in focus");
        let apart = format!(
            "{PLACE}('is now in focus').right <= document.querySelector('[aria-label=\"Agent sessions\"]').getBoundingClientRect().left"
        );
        client.has(&apart, true);
    });
    step(client, "with the keys its own, Ctrl and Z is the session's, and undoes nothing", |client| {
        client.focuses(&the_session());
        client.press_on(&the_session(), "Control+z");
        client.type_on(&the_session(), "|");
        client.shows("^Z|");
        undone(client);
        assert_eq!(commits(&s), before + 2);
    });
}

#[track_caller]
fn settle(client: &mut Client, how: &str, text: &str) {
    client.choose("button", &format!("{how}: {text}"));
}

#[track_caller]
fn settled(client: &mut Client, how: &str, text: &str) {
    settle(client, how, text);
    answers(client, &format!("{how}: {text}"));
}

fn after(leaf: &'static str) -> Reading<String> {
    let next = move |leaves: Vec<String>| {
        let at = leaves.iter().rposition(|held| held == leaf);
        at.and_then(|at| leaves.get(at + 1).cloned()).unwrap_or_default()
    };
    leaves().map(next).called(format!("what comes after {leaf:?}"))
}

fn under_today() -> Reading<String> {
    after(TODAY)
}

#[track_caller]
fn has_no_mark(client: &mut Client, when: &str) {
    #[expect(clippy::disallowed_methods, reason = "the row is there, and its mark would have come with it")]
    let leaves = client.leaves();
    assert!(!leaves.iter().any(|leaf| MARKS.contains(&leaf.as_str())), "{when}: {leaves:?}");
}

fn listed(list: &str) -> Reading<Vec<String>> {
    items(list).map(|rows| rows.concat())
}

#[track_caller]
fn left_the_list(client: &mut Client, list: &str, text: &str) {
    client.waits_for(listed(list), &format!("without {text:?}"), |held| !held.iter().any(|held| held == text));
}

#[track_caller]
fn nothing_is_said(client: &mut Client) {
    #[expect(clippy::disallowed_methods, reason = "the row has left, and a line about it would have come by then")]
    let said = client.eval(SAID);
    assert_eq!(said.as_str().map(str::trim), Some(""));
}

#[track_caller]
fn left(client: &mut Client, text: &str) {
    client.until(&format!("!document.querySelector('main').textContent.includes({text:?})"));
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

fn at_the_end(row: &str) -> Reading<Value> {
    script(&format!("{AT_THE_END}({row:?})")).called(format!("the end of the row {row:?}"))
}

#[test]
fn ac145a_ac145b_a_task_on_today_has_a_tick_that_finishes_it_and_the_counts_and_the_sentence_follow() {
    let mast = unsaved("project", "The mast", "blocked", &[]);
    let s = promising(&[(ROUTE, work("Route planner", &[("due", "2026-01-01")])), (MAST, mast)]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let both = s.keeps_task("The ledger", &["they-wait", "i-wait", "pat-doe"], "2025-12-24");
    let names = s.keeps_task(NAMES, &THEIRS, "2025-12-30");
    let rope = s.keeps_task_due("Buy the rope", &[], "2025-12-30", Some("2026-01-07"));
    s.keeps_task("Lend the drill", &MINE, "2026-01-03");
    s.keeps_task_due("Sort the paint", &[], "2025-12-30", Some("2026-01-18"));
    let before = state(&s);
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "each task has a tick at its row's end, always shown, and work none", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows(ROTA);
        client.point_away();
        let says = "One thing is late, three have been owed too long and one is due within a week.";
        client.has(under_today(), says);
        client.has(after("Late"), "4");
        client.does(SHOWS_ALL);
        client.shows("Buy the rope");
        let there = json!({"seen": true, "tick": true, "last": true});
        for row in [ROTA, NAMES, "Buy the rope", "Lend the drill", "Sort the paint"] {
            client.has(at_the_end(row), there.clone());
        }
        client.offers("button", "Sent: Lend the drill");
        client.offers("button", "Done: Sort the paint");
        for row in ["Route planner", "The mast"] {
            client.has(at_the_end(row).called("it is no task"), Value::Null);
        }
        #[expect(clippy::disallowed_methods, reason = "the rows it would stand among are there, each looked at above")]
        let text = client.text();
        assert!(!text.contains(NOTES), "it is behind Show more: {text}");
    });
    step(client, "one sent leaves with a green line at the foot, and the next moves up unmarked", |client| {
        settle(client, "Sent", ROTA);
        let green = format!("Sent: {ROTA}");
        done(client, &green);
        client.until(&format!("{FOOT}({green:?})"));
        left_the_list(client, "Late", ROTA);
        client.shows(NOTES);
        client.has(after("Late"), "3");
        let says = "One thing is late, two have been owed too long and one is due within a week.";
        client.has(under_today(), says);
        has_no_mark(client, "a row that moved up");
    });
    step(client, "one waited for leaves its list", |client| {
        settled(client, "Got it", NAMES);
        left_the_list(client, WAITING, NAMES);
        client.has(after(WAITING), "1");
    });
    step(client, "the last of a list takes the list with it", |client| {
        settled(client, "Done", "Buy the rope");
        client.gone("Soon");
        left_the_list(client, "Soon", "Buy the rope");
        client.has(under_today(), "One thing is late and two have been owed too long.");
    });
    step(client, "the last owed too long leaves the sentence", |client| {
        settled(client, "Sent", NOTES);
        client.shows("The ledger");
        settled(client, "Sent", "The ledger");
        client.has(under_today(), "One thing is late.");
    });
    step(client, "an undo puts it back unmarked, and is not undone itself", |client| {
        client.choose("button", UNDO);
        client.gone("Sent: The ledger");
        client.until("document.querySelector('main').textContent.includes('The ledger')");
        answers(client, "Undone");
        client.offers("button", "Sent: The ledger");
        client.waits_for(leaves(), "with no undo", |leaves| !leaves.iter().any(|leaf| leaf == UNDO));
        has_no_mark(client, "a row an undo put back");
        client.has(after("Late"), "2");
        client.has(under_today(), "One thing is late and one has been owed too long.");
        assert_eq!(state(&s), before, "nothing is written in the store");
        let open = [&rota, &notes, &both, &names, &rope].map(|uuid| s.task_is_open(uuid));
        assert_eq!(open, [false, false, true, false, false]);
    });
    step(client, "what another changed is marked, and that alone", |client| {
        puts(&s, ROUTE, "due: 2026-01-01", "due: 2026-01-02");
        client.shows(MARKS[1]);
        let marked = leaves().map(|leaves| leaves.iter().filter(|leaf| MARKS.contains(&leaf.as_str())).count());
        client.has(marked.called("how many marks there are"), 1);
    });
}

fn settling(client: &mut Client, uuid: &str) -> Heard {
    let asks =
        |heard: &Heard| heard.method == "POST" && heard.posted.contains(uuid) && !heard.posted.contains("\"was\"");
    client.hears(&format!("what settles {uuid}"), asks)
}

const TWO_READS_OF_THE_DAY_ANSWERED_TOGETHER: &str = "void (() => {
    globalThis.daysAsked = 0;
    let bothAsked;
    const both = new Promise((asked) => { bothAsked = asked });
    const real = globalThis.fetch;
    globalThis.fetch = async (at, given) => {
        const answer = real(at, given);
        if (at !== '/api/day') return answer;
        globalThis.daysAsked += 1;
        if (globalThis.daysAsked === 2) bothAsked();
        await both;
        return answer;
    };
})()";

const FIRST_ROW: &str =
    "[...document.querySelectorAll('main li')].find((at) => at.checkVisibility() && at.querySelector('button'))";

#[track_caller]
fn presses_the_first_row(client: &mut Client, row: &str, times: &str) {
    let first = text_of(&format!("{FIRST_ROW}.textContent")).called("the first row");
    client.waits_for(first, &format!("the one of {row:?}"), |first| first.contains(row));
    client.does(&format!(
        "(() => {{
            const button = {FIRST_ROW}.querySelector('button');
            for (const detail of {times}) button.dispatchEvent(new MouseEvent('click', {{ bubbles: true, cancelable: true, detail }}));
        }})()"
    ));
}

#[test]
fn ac145c_ac184m_a_task_finished_elsewhere_leaves_in_silence_two_clicks_finish_one_and_what_stops_it_is_said_in_red() {
    let s = promising(&[]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    let notes = s.keeps_task(NOTES, &MINE, "2025-12-22");
    let [first, names, second, third] =
        [("First", "2025-12-21"), (NAMES, "2025-12-22"), ("Second", "2025-12-23"), ("Third", "2025-12-24")]
            .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let client = &mut s.client();
    let is_asked = |heard: &Heard| heard.method == "POST" && heard.url == format!("{}{TASK}", web.origin());
    let count = |client: &mut Client| client.traffic().iter().filter(|heard| is_asked(heard)).count();
    let mut asked = 0;

    step(client, "one finished elsewhere, or gone, leaves with no line", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows(ROTA);
        finishes(&s, &rota);
        let history = task_history(&s);
        left(client, ROTA);
        nothing_is_said(client);
        assert_eq!(task_history(&s), history);
        takes_out_the_task(&s, &format!("open/{notes}.toml"));
        left(client, NOTES);
        nothing_is_said(client);
    });
    step(client, "a task is asked for once however often it is clicked while it is on its way", |client| {
        settled(client, "Got it", "First");
        assert!(settling(client, &first).url.ends_with(TASK));
        asked = count(client);
        client.hold_answers(TASK);
        presses_the_first_row(client, NAMES, "[1, 1]");
        answers(client, SAVING);
        client.let_answers_come();
        answers(client, &format!("Got it: {NAMES}"));
        assert!(!s.task_is_open(&names));
    });
    step(client, "the second press of a double click does nothing to the row that moved up", |client| {
        presses_the_first_row(client, "Second", "[2]");
        settled(client, "Got it", "Third");
        assert!(s.task_is_open(&second), "the second press of a double click settles nothing");
        let now = count(client);
        assert_eq!(now, asked + 2, "one request for the two clicks, none for the second press, one for the last");
    });
    step(client, "an undo that could not be kept says why, and can be asked again", |client| {
        signs_with_nothing(&s, true);
        client.choose("button", UNDO);
        answers(client, NOT_SAVED);
        client.has(tint("/nonexistent/gpg"), "red");
        has_its_reason_under_it(client, "/nonexistent/gpg");
        assert!(!s.task_is_open(&third));
        signs_with_nothing(&s, false);
        client.does("document.activeElement.blur()");
        client.press_on(&the_page(), "Control+z");
        answers(client, "Undone");
        client.offers("button", "Got it: Third");
        assert!(s.task_is_open(&third));
    });
    step(client, "a finishing that could not be kept says why, and its row stays", |client| {
        signs_with_nothing(&s, true);
        settle(client, "Got it", "Third");
        stopped(client, &[NOT_SAVED, "/nonexistent/gpg", "Nothing was changed"]);
        has_its_reason_under_it(client, "/nonexistent/gpg");
        client.waits_for(listed(WAITING), "with the third", |held| held.iter().any(|held| held == "Third"));
        assert!(s.task_is_open(&third));
        signs_with_nothing(&s, false);
    });
    step(client, "with tasks off the red line says so, and no task is shown", |client| {
        let local = |text: &str| s.write_local(&format!("[stores.\"{}\".{text}\n", s.store().display()));
        local("tasks]\nenabled = false");
        settle(client, "Got it", "Third");
        stopped(client, &["tasks off: local.toml — set tasks.enabled = true in local.toml", "Nothing was changed"]);
        left(client, "Third");
        assert!(s.task_is_open(&third));
        local("hooks]\nwarm = \"off\"");
    });
    step(client, "a store locked meanwhile finishes none, names none and says how to unlock it", |client| {
        client.reload();
        client.offers("button", "Got it: Third");
        client.hold_answers(TASK);
        settle(client, "Got it", "Third");
        s.pinax(&["encrypt", "--lock"]).ok();
        client.shows("Your store is locked");
        client.does(TWO_READS_OF_THE_DAY_ANSWERED_TOGETHER);
        s.write(KEEL, &work("The keel", &[]));
        client.until("daysAsked === 1");
        client.let_answers_come();
        client.until(&format!("{SAID}.includes('pinax encrypt --unlock')"));
        stopped(client, &["store is locked", "Nothing was changed"]);
        #[expect(
            clippy::disallowed_methods,
            reason = "the store is shut and the answer said: a name would stand beside it"
        )]
        let text = client.text();
        assert!(!text.contains("Third") && !text.contains("Second"), "a locked store's screen names no task: {text}");
        assert!(s.task_is_open(&third));
    });
}

fn in_the_row(row: &str) -> String {
    format!(
        "document.activeElement !== document.body && !document.activeElement.matches('h1, h2, h3')
            && document.activeElement.closest('main li')?.textContent.includes({row:?})"
    )
}

#[track_caller]
fn focus_is_on(client: &mut Client, row: &str) {
    client.until(&in_the_row(row));
}

#[track_caller]
fn enters_on(client: &mut Client, row: &str) {
    client.press_on(&focus_where(&in_the_row(row)), "Enter");
}

#[track_caller]
fn heading_has_the_focus(client: &mut Client, heading: &str) {
    client.until(&format!("document.activeElement.matches('h1, h2, h3') && {FOCUSED} === {heading:?}"));
}

#[track_caller]
fn settle_by_key(client: &mut Client, row: &str) {
    let its_tick = format!(
        "document.activeElement.matches('main li button') && document.activeElement.closest('li').textContent.includes({row:?})"
    );
    tab_to(client, &its_tick);
    client.press_on(&focus_where(&its_tick), "Enter");
}

#[test]
fn ac145e_by_keyboard_alone_the_focus_goes_to_the_next_row_the_one_before_or_the_heading() {
    let s = promising(&[(MAST, unsaved("project", "The mast", "blocked", &[]))]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let tasks = [("First", "2025-12-20"), ("Second", "2025-12-21"), ("Third", "2025-12-22")]
        .map(|(text, created)| s.keeps_task(text, &THEIRS, created));
    let web = s.serve(&[]);
    let client = &mut s.client();

    step(client, "to the next row, and undone, to its own", |client| {
        starts(client, &web, SHAPES[0]);
        client.shows("Third");
        client.has(after(WAITING), "4");
        settle_by_key(client, "First");
        answers(client, "Got it: First");
        focus_is_on(client, "Second");
        goes_to_and_enters(client, UNDO);
        answers(client, "Undone");
        focus_is_on(client, "First");
    });
    step(client, "from the last task to the one before, and then to the work after it", |client| {
        enters_on(client, "First");
        answers(client, "Got it: First");
        focus_is_on(client, "Second");
        settle_by_key(client, "Third");
        answers(client, "Got it: Third");
        focus_is_on(client, "Second");
        enters_on(client, "Second");
        answers(client, "Got it: Second");
        focus_is_on(client, "The mast");
        assert_eq!(tasks.each_ref().map(|uuid| s.task_is_open(uuid)), [false; 3]);
    });
    step(client, "to the day's heading once its list is gone", |client| {
        settle_by_key(client, ROTA);
        answers(client, &format!("Sent: {ROTA}"));
        heading_has_the_focus(client, TODAY);
    });
    step(client, "on a person's page the same, and to the heading of the list", |client| {
        for (text, created) in [("One", "2025-12-20"), (NOTES, "2025-12-21"), ("Three", "2025-12-22")] {
            s.keeps_task(text, &MINE, created);
        }
        s.keeps_task(NAMES, &THEIRS, "2025-12-22");
        to(client, "/lists/people", "People");
        to_page(client, PAT, "Pat Doe");
        settle_by_key(client, "One");
        answers(client, "Sent: One");
        focus_is_on(client, NOTES);
        settle_by_key(client, "Three");
        answers(client, "Sent: Three");
        focus_is_on(client, NOTES);
        enters_on(client, NOTES);
        answers(client, &format!("Sent: {NOTES}"));
        heading_has_the_focus(client, "You owe Pat");
    });
    step(client, "a row with no button is no next row", |client| {
        let [_, fifth, _] = [("Fourth", "2025-12-20"), ("Fifth", "2025-12-21"), ("Sixth", "2025-12-22")]
            .map(|(text, created)| s.keeps_task(text, &MINE, created));
        client.follow("Pinax");
        client.shows(TODAY);
        to(client, "/lists/people", "People");
        to_page(client, PAT, "Pat Doe");
        client.shows("Sixth");
        finishes(&s, &fifth);
        s.write(KEEL, &(work("The keel", &[]) + "\nWith [[pat-doe]].\n"));
        client.shows("Removed");
        settle_by_key(client, "Fourth");
        answers(client, "Sent: Fourth");
        focus_is_on(client, "Sixth");
    });
}

struct Watched {
    app: Asking,
    news: usize,
}

impl Watched {
    #[track_caller]
    fn has_heard_all(&mut self, client: &mut Client) {
        let at = &self.app.get("/api/changes")["at"];
        client.until(&format!("asked.includes('/api/changes?since={at}')"));
    }

    #[track_caller]
    fn is_told_news(&mut self, s: &Sandbox, client: &mut Client) {
        self.news += 1;
        let (news, beside) = (format!("resources/news-{}.md", self.news), s.root().join("news.md"));
        fs::write(&beside, unsaved("resource", &format!("News {}", self.news), "active", &[])).expect("a file");
        fs::rename(&beside, s.store().join(&news)).expect("a page, whole at once");
        self.app.is_told_of(&news);
        self.has_heard_all(client);
    }

    #[track_caller]
    fn asks_once(&mut self, s: &Sandbox, client: &mut Client, words: &str, change: impl FnOnce(&mut Client)) {
        client.does("void (asked.length = 0)");
        change(client);
        answers(client, words);
        self.has_heard_all(client);
        client.has(screens_asked(&format!("{words}: the screen and the side bar, once for the change")), [1, 1]);
        self.is_told_news(s, client);
        client.has(screens_asked(&format!("{words}: once more when the store changes again")), [2, 2]);
    }
}

fn screens_asked(why: &str) -> Reading<[usize; 2]> {
    let counted = |asked: Vec<String>| {
        let of = |paths: &[&str]| asked.iter().filter(|at| paths.iter().any(|path| at.starts_with(path))).count();
        [of(&["/api/page", "/api/day", "/api/list"]), of(&["/api/side"])]
    };
    texts("asked").map(counted).called(why)
}

#[test]
fn ac161a_after_a_change_its_window_asks_once_for_the_page_and_once_for_the_side_bar() {
    let meeting = path_of_meeting("n-abc123", "2026-01-12");
    let with = "parent: \"[[n-abc123]]\"\n";
    let planned =
        dated("Pat and me — 2026-01-12", "planned", "2026-01-12", &["event"], with) + "\n## Topics\n\n## Decisions\n";
    let s = promising(&[
        (ROUTE, stepping("Route planner", &[DUE])),
        ("resources/n-abc123.md", series_page("Pat and me", &["pat-doe"], "")),
        (&meeting, planned),
    ]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let web = s.serve(&[]);
    let client = &mut s.client();
    let undo = |client: &mut Client| client.choose("button", UNDO);
    starts(client, &web, SHAPES[0]);
    client.shows(ROTA);
    client.does(LISTS_WHAT_IS_ASKED);
    let mut on = Watched { app: web.asked_beside(&s, client), news: 0 };

    step(client, "of a task", |client| {
        on.is_told_news(&s, client);
        on.asks_once(&s, client, &format!("Sent: {ROTA}"), |client| settle(client, "Sent", ROTA));
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of a page's status", |client| {
        client.follow("Route planner");
        client.offers("button", STEP_DONE);
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "is now blocked", |client| status(client, "Active", "Blocked"));
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of a page's step", |client| {
        on.asks_once(&s, client, "Step done, the next one is set", |client| {
            client.choose("button", STEP_DONE);
            client.fill(COMES_NEXT, "Rest");
            client.press_on(&field(COMES_NEXT), "Enter");
        });
    });
    step(client, "of a meeting's topics", |client| {
        client.goto(&format!("{}/{meeting}", web.origin()));
        client.until("document.querySelector('h1') !== null");
        client.does(LISTS_WHAT_IS_ASKED);
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "Topic added for 12 January", |client| {
            client.fill("Add a topic", "The rota");
            client.press_on(&field("Add a topic"), "Enter");
        });
        on.asks_once(&s, client, "Undone", undo);
    });
    step(client, "of the Inbox", |client| {
        to(client, "/lists/inbox", "Inbox");
        on.is_told_news(&s, client);
        on.asks_once(&s, client, "Captured", |client| {
            client.choose("button", "Capture");
            client.fill("What is it?", "Mend the sail");
            client.press_on(&field("What is it?"), "Control+Enter");
        });
    });
}

const IS_MARKED: &str = "(words) => [...document.querySelectorAll('mark')].some((at) => at.checkVisibility() && at.textContent.includes(words))";

#[track_caller]
fn is_marked(client: &mut Client, words: &str) {
    client.shows(words);
    client.until(&format!("({IS_MARKED})({words:?})"));
}

#[test]
fn ac145b_ac161b_what_another_writes_while_the_app_saves_is_marked_in_every_window_and_a_task_follows_in_each() {
    let harbour = "projects/harbour.md";
    let s = promising(&[
        (ROUTE, work("Route planner", &[DUE])),
        (harbour, work("The harbour", &[])),
        (MAST, work("The mast", &[])),
    ]);
    s.keeps_task(ROTA, &MINE, "2025-12-20");
    let s = s.with_git_that_lets_others_write();
    let web = s.serve(&[]);
    let (client, other) = (&mut s.client(), &mut s.client());
    let agents = |from: &str, to: &str| format!("sed -i 's/{from} agents/{to} agents/' {ROUTE}");

    step(client, "a page open in two windows", |client| {
        starts(client, &web, SHAPES[0]);
        client.follow("Route planner");
        client.shows("Drawn by hand.");
        other.open_let_in_as(client, &format!("{}/{ROUTE}", web.origin()));
        other.shows("Drawn by hand.");
    });
    step(client, "while a change is committed", |client| {
        s.others_write_during_the_next_commit(&format!(
            "sed -i 's/Drawn by hand/Drawn by an agent/' {ROUTE}; sed -i 's/The harbour/The old harbour/' {harbour}"
        ));
        status(client, "Active", "Blocked");
        answers(client, "“Route planner” is now blocked");
        for client in [client, &mut *other] {
            is_marked(client, "an agent");
            client.shows(harbour);
            client.shows("What it said before");
            client.shows("Blocked");
        }
    });
    step(client, "while its page is asked for again", |client| {
        client.hold_answers("/api/page*");
        client.does(LISTS_WHAT_IS_ASKED);
        status(client, "Blocked", "Active");
        client.until("asked.some((at) => at.startsWith('/api/page'))");
        puts(&s, ROUTE, "Drawn by an agent", "Drawn by two agents");
        s.write(MAST, &work("The old mast", &[]));
        client.let_answers_come();
        for client in [client, &mut *other] {
            is_marked(client, "two agents");
            client.shows(MAST);
        }
    });
    step(client, "while an undo is committed", |client| {
        s.others_write_during_the_next_commit(&agents("two", "three"));
        undone(client);
        is_marked(client, "three agents");
        is_marked(other, "three agents");
    });
    step(client, "while a capture is", |client| {
        s.others_write_during_the_next_commit(&agents("three", "four"));
        client.choose("button", "Capture");
        client.fill("What is it?", "Mend the sail");
        client.press_on(&field("What is it?"), "Control+Enter");
        answers(client, "Captured");
        is_marked(client, "four agents");
        is_marked(other, "four agents");
    });
    step(client, "while a task is", |client| {
        client.follow("Pinax");
        client.shows(ROTA);
        s.others_write_during_the_next_commit(&agents("four", "five"));
        settled(client, "Sent", ROTA);
        client.shows(ROUTE);
        is_marked(other, "five agents");
    });
    step(client, "another window has the task gone with its next load, and back once it is undone", |client| {
        other.follow("Pinax");
        other.shows(TODAY);
        #[expect(clippy::disallowed_methods, reason = "the day is there, and comes with every task it has")]
        let text = other.text();
        assert!(!text.contains(ROTA), "{text}");
        undone(client);
        client.offers("button", &format!("Sent: {ROTA}"));
        s.write(KEEL, &work("The keel", &[("due", "2026-01-08")]));
        other.shows("The keel");
        other.shows(ROTA);
    });
}
