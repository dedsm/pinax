use std::fs;

use pinax_spec::changing::{FROM_ELSEWHERE, GENERATED, commits, message, state, touched};
use pinax_spec::inbox::{LOG, ROUTE, SAIL};
use pinax_spec::work_changed::{
    CHANGE, DUE, HARBOUR, JIB, KEEL, LOCK, MAST, MINE, OAR, ROTA, SEA, SOON, STEP, TASK, UNDOES, a_step, aside, asked,
    due, encrypts_nothing, entries, finish, focus, head, is_a_program, is_stopped, is_undone, moved, promising, puts,
    puts_back, reopen, saved, standing, stepped, task_history, the_work, unsaved, work,
};
use pinax_spec::{Asking, Sandbox, Serving, TASKS_BRANCH};
use serde_json::{Value, json};

const STAGED_LOG: &str = "a session is about to save it";

fn differences(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let text = s.git(&[&["diff", "--textconv", "-U0"], args].concat()).ok().stdout;
    let is_line = |line: &&str| line.starts_with(['+', '-']) && !line.starts_with("+++") && !line.starts_with("---");
    text.lines().filter(is_line).map(str::to_owned).collect()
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
