use std::fs;

use pinax_spec::changing::{FROM_ELSEWHERE, State, commits, committed, message, state, touched};
use pinax_spec::inbox::{
    FLEET, LOG, ROUTE, SAIL, captured, is_there, of_a_person, of_today, saved, store, store_of, work,
};
use pinax_spec::long_log::{LIMIT, as_rotate_log_leaves, commits_a_log, committed_logs, log_of, logs};
use pinax_spec::{Asking, Sandbox};
use serde_json::{Value, json};

const STARTED: &str = "projects/kaj-fur-ostrand-zwei-wochen.md";

const TITLE: &str = "Kaj für Østrand, zwei Wochen?";

const STEP: &str = "Ask \"Ines\": two people";

const WORDS: &str = "Ask the harbour:\n\n  - which pier?  \n";

const NOTE: &str = "Buy   the rope,\n\n\tnine metres  of it";

const UNSAVED: &str = "nobody committed this";

const LOCK: &str = ".git/index.lock";

fn today(s: &Sandbox, args: &[&str]) -> String {
    captured(s, "2026-01-05T08:40", args)
}

fn is_saved(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-tree", "--name-only", "HEAD", "--", path]).ok().stdout.is_empty()
}

fn status(s: &Sandbox) -> String {
    s.git(&["status", "--porcelain"]).ok().stdout
}

fn notes(app: &mut Asking) -> Vec<Value> {
    app.get("/api/list?of=inbox")["inbox"]["notes"].as_array().expect("the notes").clone()
}

fn mark(app: &mut Asking, note: &str) -> Value {
    let held = notes(app);
    held.iter().find(|row| row["path"] == note).unwrap_or_else(|| panic!("no {note} in {held:?}"))["mark"].clone()
}

struct Write {
    name: &'static str,
    at: &'static str,
    filed: fn() -> Value,
    said: &'static str,
    message: &'static str,
    entry: Option<&'static str>,
    makes: Option<&'static str>,
}

const WRITES: [Write; 4] = [
    Write {
        name: "captured",
        at: "/api/capture",
        filed: || Value::Null,
        said: "Captured",
        message: "raw: 1 file",
        entry: None,
        makes: None,
    },
    Write {
        name: "added to a history",
        at: "/api/inbox",
        filed: || json!({ "history": ROUTE }),
        said: "Added to the history of “Route planner”",
        message: "raw: 1 file, log",
        entry: Some("- 2026-01-05 — [[route]]: Buy the rope, nine metres of it (dstask:42)"),
        makes: None,
    },
    Write {
        name: "started as a project",
        at: "/api/inbox",
        filed: || json!({"project": {"title": TITLE, "under": SAIL, "step": STEP}}),
        said: "“Kaj für Østrand, zwei Wochen?” is started",
        message: "projects: 1 file; raw: 1 file, log",
        entry: Some("- 2026-01-05 — [[kaj-fur-ostrand-zwei-wochen]]: started from: Buy the rope, nine metres of it"),
        makes: Some(STARTED),
    },
    Write {
        name: "taken off",
        at: "/api/inbox",
        filed: || json!("off"),
        said: "Taken off the Inbox",
        message: "raw: 1 file",
        entry: None,
        makes: None,
    },
];

impl Write {
    fn files_a_note(&self) -> bool {
        self.at == "/api/inbox"
    }

    fn body(&self, note: &str, mark: &Value) -> Value {
        if self.files_a_note() {
            json!({"path": note, "mark": mark, "filed": (self.filed)()})
        } else {
            json!({"about": ROUTE, "text": WORDS})
        }
    }

    #[track_caller]
    fn is_made(&self, app: &mut Asking, note: &str) -> Value {
        let mark = mark(app, note);
        let answer = app.post(self.at, &self.body(note, &mark));
        assert_eq!(answer["made"]["said"], self.said, "{}: {answer}", self.name);
        assert_eq!(answer["made"]["path"].as_str(), self.makes, "{}: {answer}", self.name);
        answer["made"]["undo"].clone()
    }
}

#[track_caller]
fn is_undone(app: &mut Asking, undo: &Value, name: &str) {
    let answer = app.post("/api/undo", &json!({ "undo": undo }));
    let said = answer["made"]["said"].as_str().unwrap_or_else(|| panic!("{name}: not undone: {answer}"));
    assert!(said.starts_with("Undone"), "{name}: {said}");
}

fn is_as_it_was(s: &Sandbox, was: &State, name: &str) {
    let now = state(s);
    assert_eq!((&now.index, &now.files), (&was.index, &was.files), "{name}: every byte is back");
}

#[test]
fn ac147a_ac147c_ac147d_ac147e_each_write_is_one_commit_of_its_own_files_undone_once_byte_for_byte_and_nothing_of_it_is_left_in_the_clear()
 {
    let s = store();
    let note = today(&s, &["--about", "route", "--item", "dstask:42", NOTE]);
    saved(&s);
    s.write(FLEET, &(s.read(FLEET) + "\nAn agent is writing.\n"));
    s.write(LOG, &s.read(LOG).replacen("\n- ", &format!("\n- 2026-01-04 — {UNSAVED}\n- "), 1));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let (was, text, news) = (state(&s), s.read(&note), app.news());
    let others = format!(" M {LOG}\n M {FLEET}\n");
    assert_eq!(status(&s), others);
    let mut made = Vec::new();
    for write in &WRITES {
        let name = write.name;
        let count = commits(&s);
        let undo = write.is_made(&mut app, &note);
        assert_eq!((commits(&s), message(&s).as_str()), (count + 1, write.message), "{name}");
        let new: Vec<String> = s.tree().into_keys().filter(|path| !was.files.contains_key(path)).collect();
        let mut files = new.clone();
        files.extend(write.files_a_note().then(|| note.clone()));
        files.extend(write.entry.map(|_| LOG.to_owned()));
        files.sort();
        assert_eq!(touched(&s), files, "{name}: its own files alone");
        assert_eq!(is_there(&s, &note) || is_saved(&s, &note), !write.files_a_note(), "{name}: the note is gone");
        let saved_log = committed(&s, &format!("HEAD:{LOG}"));
        assert_eq!(of_today(&saved_log), Vec::from_iter(write.entry), "{name}");
        assert_eq!(of_today(&s.read(LOG)), Vec::from_iter(write.entry), "{name}");
        assert!(!saved_log.contains(UNSAVED), "{name}: what nobody committed stays out");
        assert!(s.read(LOG).contains(UNSAVED), "{name}");
        assert_eq!(status(&s), others, "{name}: the others' text stays as it was");
        assert_eq!(app.news(), news, "{name}: what the app writes is no news");
        for path in &new {
            assert_eq!(committed(&s, &format!("HEAD:{path}")), s.read(path), "{name}");
            made.push((path.clone(), s.read(path)));
        }

        is_undone(&mut app, &undo, name);
        assert_eq!((commits(&s), touched(&s)), (count + 2, files), "{name}: undone in one commit");
        is_as_it_was(&s, &was, name);
        assert_eq!(committed(&s, &format!("HEAD:{note}")), text, "{name}");
        assert_eq!(app.news(), news, "{name}: neither is its undo");
        let after = state(&s);
        let again = app.answer("POST", "/api/undo", &json!({ "undo": undo }).to_string());
        assert!(!again.body.contains("\"made\":{"), "{name}: it is undone once: {}", again.body);
        assert_eq!(state(&s), after, "{name}: undone once");
    }
    let all = s.git(&["cat-file", "--batch-all-objects", "--batch"]).ok().stdout;
    for words in ["which pier", "nine metres", "Kaj für", "two people", UNSAVED, "Route planner"] {
        assert!(!all.contains(words), "a git object holds {words:?} in the clear");
    }

    let said = s.pinax(&["capture", "--about", "route", WORDS]).ok().stdout;
    let new = ["new", "project", "kaj-fur-ostrand-zwei-wochen", "--title", TITLE, "--status", "active"];
    s.pinax(&[&new[..], &["--parent", "sail", "--next", STEP]].concat()).ok();
    let path = said.split(' ').next().expect("its path");
    let by_hand = [path, STARTED].map(|path| (path.to_owned(), s.read(path)));
    assert_eq!(made, by_hand, "the bytes `pinax capture` and `pinax new` write");
}

#[test]
fn ac147f_a_note_nobody_committed_is_committed_by_itself_before_it_is_filed_and_undo_leaves_it_saved() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, write) in WRITES.iter().filter(|write| write.files_a_note()).enumerate() {
        let name = write.name;
        let note = captured(&s, &format!("2026-01-05T08:{nth:02}"), &["--about", "route", "--item", "dstask:42", NOTE]);
        let text = s.read(&note);
        assert!(!is_saved(&s, &note));
        let count = commits(&s);
        let undo = write.is_made(&mut app, &note);
        let files = 1 + usize::from(write.entry.is_some()) + usize::from(write.makes.is_some());
        assert_eq!((commits(&s), touched(&s).len()), (count + 2, files), "{name}");
        assert!(!is_there(&s, &note) && !is_saved(&s, &note), "{name}");
        let first = s.git(&["show", "--name-only", "--format=%s", "HEAD~1"]).ok().stdout;
        assert_eq!(first, format!("raw: 1 file\n\n{note}\n"), "{name}: it is committed first, alone");
        assert_eq!(committed(&s, &format!("HEAD~1:{note}")), text, "{name}");
        is_undone(&mut app, &undo, name);
        assert_eq!((s.read(&note), committed(&s, &format!("HEAD:{note}"))), (text.clone(), text), "{name}");
        assert_eq!(status(&s), "", "{name}");
    }
}

struct Obstacle {
    name: &'static str,
    stands: fn(&Sandbox, &str),
    leaves: fn(&Sandbox, &str),
    says: &'static [&'static str],
    stops: fn(&Write) -> bool,
    is_shown_first: bool,
}

const OBSTACLES: [Obstacle; 6] = [
    Obstacle {
        name: "another program holds the index",
        stands: |s, _| fs::write(s.store().join(LOCK), "another's").expect("a lock"),
        leaves: |s, _| {
            assert_eq!(
                fs::read_to_string(s.store().join(LOCK)).ok().as_deref(),
                Some("another's"),
                "its lock is its own"
            );
            fs::remove_file(s.store().join(LOCK)).expect("a lock removed");
        },
        says: &["index.lock"],
        stops: |_| true,
        is_shown_first: false,
    },
    Obstacle {
        name: "a session staged the log",
        stands: |s, _| s.stage(LOG, &(s.read(LOG) + "- 2026-01-01 — a session's\n")),
        leaves: |s, _| drop(s.git(&["checkout", "-q", "HEAD", "--", LOG]).ok()),
        says: &["is staged: a session is about to save it"],
        stops: |write| write.entry.is_some(),
        is_shown_first: false,
    },
    Obstacle {
        name: "a session staged the note",
        stands: |s, note| drop(s.git(&["add", note]).ok()),
        leaves: |s, note| drop(s.git(&["rm", "-q", "--cached", note]).ok()),
        says: &["is staged: a session is about to save it"],
        stops: Write::files_a_note,
        is_shown_first: false,
    },
    Obstacle {
        name: "the note is not what was shown",
        stands: |s, note| s.write(note, &s.read(note).replace("rope", "chain")),
        leaves: |s, note| s.write(note, &s.read(note).replace("chain", "rope")),
        says: &["was changed since it was shown"],
        stops: Write::files_a_note,
        is_shown_first: false,
    },
    Obstacle {
        name: "the words shown are in no commit",
        stands: |s, note| {
            s.git(&["add", note]).ok();
            s.commit_past_hooks("raw: 1 file");
            s.write(note, &s.read(note).replace("rope", "chain"));
        },
        leaves: |s, note| drop(s.git(&["checkout", "-q", "HEAD", "--", note]).ok()),
        says: &["was changed after it was saved", "git restore"],
        stops: Write::files_a_note,
        is_shown_first: true,
    },
    Obstacle {
        name: "the store is locked",
        stands: |s, _| drop(s.pinax(&["encrypt", "--lock"]).ok()),
        leaves: |_, _| {},
        says: &["pinax encrypt --unlock"],
        stops: |_| true,
        is_shown_first: false,
    },
];

#[test]
fn ac147a_ac147c_ac147d_ac147f_each_write_is_stopped_whole_by_what_stands_in_its_way_which_it_leaves_as_it_was() {
    let s = store();
    let note = today(&s, &["--about", "route", "--item", "dstask:42", NOTE]);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = mark(&mut app, &note);
    for obstacle in &OBSTACLES {
        (obstacle.stands)(&s, &note);
        let mark = if obstacle.is_shown_first { mark(&mut app, &note) } else { shown.clone() };
        let before = state(&s);
        for write in WRITES.iter().filter(|write| (obstacle.stops)(write)) {
            let what = format!("{}, while {}", write.name, obstacle.name);
            let answer = app.post(write.at, &write.body(&note, &mark));
            let said = answer["stopped"]["said"].as_str().unwrap_or_else(|| panic!("{what}: it was made: {answer}"));
            for says in obstacle.says {
                assert!(said.contains(says), "{what}: expected {says:?} in {said:?}");
            }
            assert_eq!(answer["stopped"]["undo"], Value::Null, "{what}: nothing to undo");
            assert_eq!(state(&s), before, "{what}: nothing was changed");
        }
        (obstacle.leaves)(&s, &note);
    }
}

type Since = fn(&Sandbox, &str);

#[test]
fn ac147a_ac147e_an_undo_is_refused_whole_when_what_it_would_take_back_changed_or_is_linked_to() {
    const ROPE: &str = "projects/the-rope.md";
    let s = store();
    let note = today(&s, &["--about", "route", "Buy the rope"]);
    saved(&s);
    let start = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let starts = json!({"project": {"title": "The rope", "under": null, "step": null}});
    let history = json!({ "history": ROUTE });
    let cases: [(&str, &Value, Since, &str); 8] = [
        (
            "the entry is rewritten",
            &starts,
            |s, _| s.write(LOG, &s.read(LOG).replace("started from: Buy", "Buy")),
            "changed since",
        ),
        ("the page is written on", &starts, |s, _| s.write(ROPE, &(s.read(ROPE) + "\nMore.\n")), "changed since"),
        (
            "what was written on it is saved",
            &starts,
            |s, _| {
                s.write(ROPE, &s.read(ROPE).replace("status: active", "status: blocked"));
                s.pinax(&["commit", "--checked", ROPE]).ok();
            },
            "changed since",
        ),
        (
            "the page is gone",
            &starts,
            |s, _| fs::remove_file(s.store().join(ROPE)).expect("a page removed"),
            "changed since",
        ),
        (
            "a page links to it",
            &starts,
            |s, _| s.write(ROUTE, &(s.read(ROUTE) + "\nSee [[the-rope]].\n")),
            "is linked to by now",
        ),
        (
            "another entry names it",
            &starts,
            |s, _| drop(s.pinax(&["log", "[[the-rope]]: cut"]).ok()),
            "is linked to by now",
        ),
        (
            "a note is about it",
            &starts,
            |s, _| drop(today(s, &["--about", "the-rope", "Is it long enough?"])),
            "is linked to by now",
        ),
        (
            "the entry of its page is rewritten",
            &history,
            |s, _| s.write(LOG, &s.read(LOG).replace("Buy the rope", "Bought the rope")),
            "changed since",
        ),
    ];
    for (what, filed, since, says) in cases {
        let mark = mark(&mut app, &note);
        let undo = app.makes("/api/inbox", &json!({"path": note, "mark": mark, "filed": filed}));
        assert!(!is_there(&s, &note), "{what}");
        assert_eq!(is_saved(&s, ROPE), filed == &starts, "{what}");
        since(&s, ROPE);
        app.is_not_undone(&s, &undo, what, says);
        s.git(&["reset", "-q", "--hard", start.trim()]).ok();
        s.git(&["clean", "-qfd"]).ok();
    }
    let captures: [(&str, Since); 2] = [
        ("Mend the sail", |s, note| s.write(note, &(s.read(note) + "Nine metres.\n"))),
        ("Paint the hull", |s, note| {
            s.git(&["rm", "-q", note]).ok();
            s.commit_past_hooks("raw: 1 file");
        }),
    ];
    for (words, since) in captures {
        let undo = app.makes("/api/capture", &json!({"about": ROUTE, "text": words}));
        since(&s, &touched(&s)[0]);
        app.is_not_undone(&s, &undo, words, "changed since");
    }
}

#[test]
fn ac147a_ac147c_ac147d_what_no_page_of_the_app_would_ask_is_refused_and_changes_nothing() {
    let s = store();
    let note = today(&s, &["--about", "route", "--item", "dstask:42", NOTE]);
    saved(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = mark(&mut app, &note);
    let no_place = ["resources/n-abc123.md", "resources/n-abc124.md", LOG, "../outside.md", "projects/none.md"];
    let to_a_page = no_place.map(|to| (ROUTE, to));
    let of_a_capture = [("{", "{\"path\":\"projects/x.md\",")];
    let no_note = ["raw/inbox/none.md", "raw/other.md", ROUTE, LOG, "../outside.md"].map(|to| (note.as_str(), to));
    let no_parent = [ROUTE, LOG, "goals/none.md"].map(|to| (SAIL, to));
    let wrongs =
        [[&to_a_page[..], &of_a_capture].concat(), [&to_a_page[..], &no_note].concat(), no_parent.to_vec(), Vec::new()];
    let before = state(&s);
    for (write, wrongs) in WRITES.iter().zip(wrongs) {
        let body = write.body(&note, &shown).to_string();
        for (from, to) in wrongs {
            let wrong = body.replacen(from, to, 1);
            assert_ne!(wrong, body, "{}: the request holds {from}", write.name);
            let said = app.answer("POST", write.at, &wrong);
            assert!((400..500).contains(&said.status), "{wrong}: {} {}", said.status, said.body);
            assert_eq!(state(&s), before, "{wrong}");
        }
        for header in FROM_ELSEWHERE {
            let said = app.answer_sent_with(header, write.at, &body);
            assert_eq!((said.status, state(&s)), (403, before.clone()), "{}: {header:?}", write.name);
        }
    }
    let empty = app.answer("POST", "/api/capture", &json!({"about": ROUTE, "text": "   "}).to_string());
    assert!((400..500).contains(&empty.status), "{} {}", empty.status, empty.body);
    assert_eq!(state(&s), before, "no words");
    for path in ["resources/n-abc123.md", "resources/n-abc124.md", LOG] {
        assert_eq!(app.page(path)["page"]["takes_notes"], false, "{path}");
    }
    for path in [ROUTE, "resources/pat.md"] {
        assert_eq!(app.page(path)["page"]["takes_notes"], true, "{path}");
    }
}

#[test]
fn ac180e_the_name_offered_for_a_project_ends_in_no_mark_that_leads_to_more() {
    let s = store();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (nth, (words, name)) in [
        (WORDS, "Ask the harbour"),
        ("Buy rope,\nand tar", "Buy rope"),
        ("Buy rope ;", "Buy rope"),
        ("Buy rope -", "Buy rope"),
        ("Buy rope –", "Buy rope"),
        ("Buy rope — :", "Buy rope"),
        ("Buy rope ―", "Buy rope"),
        ("Tar: buy it, soon - or not?", "Tar: buy it, soon - or not?"),
        ("Call the A-team.", "Call the A-team."),
    ]
    .into_iter()
    .enumerate()
    {
        let note = captured(&s, &format!("2026-01-05T08:{nth:02}"), &[words]);
        let held = notes(&mut app);
        let row = held.iter().find(|row| row["path"] == note.as_str()).expect("the note");
        assert_eq!((&row["name"], &row["text"]), (&json!(name), &json!(words.trim_end())), "{words:?}");
    }
}

#[test]
fn ac147d_the_page_of_a_project_is_named_after_what_was_typed_and_never_as_one_that_is_taken() {
    let long = "The harbour master of Östersund wants a berth for every ship that waits longer than a day";
    let s = store_of(&[(ROUTE, work("Route planner", "project")), ("areas/the-pier.md", work("A pier", "area"))]);
    let names = [
        ("The pier", "the-pier-2"),
        ("¡The PIER!", "the-pier-3"),
        (long, "the-harbour-master-of-ostersund-wants-a-berth-for-every-ship"),
        ("桟橋?!", "project"),
    ];
    for (nth, _) in names.iter().enumerate() {
        captured(&s, &format!("2026-01-05T08:{nth:02}"), &[&format!("Note number {nth}")]);
    }
    saved(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (note, (title, slug)) in notes(&mut app).iter().zip(names) {
        let filed = json!({"project": {"title": title, "under": null, "step": null}});
        let answer = app.post("/api/inbox", &json!({"path": note["path"], "mark": note["mark"], "filed": filed}));
        assert_eq!(answer["made"]["path"], format!("projects/{slug}.md"), "{title}");
        let text = s.read(&format!("projects/{slug}.md"));
        assert!(text.contains(&format!("\n# {title}\n")), "{text}");
        assert!(
            text.contains("\nstatus: active\n") && !text.contains("\nnext:") && !text.contains("\nparent:"),
            "{text}"
        );
    }
}

#[test]
fn ac147a_ac147b_ac147c_a_page_whose_name_another_shares_is_named_by_its_path_and_a_note_about_one_of_two_is_about_none()
 {
    let s = store_of(
        &[
            &[
                (ROUTE, work("Route planner", "project")),
                ("projects/pier.md", work("Build the pier", "project")),
                ("areas/pier.md", work("The pier's upkeep", "area")),
            ][..],
            &of_a_person(),
        ]
        .concat(),
    );
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.makes("/api/capture", &json!({"about": "areas/pier.md", "text": "Oil the winch"}));
    let note = touched(&s).remove(0);
    assert!(s.read(&note).contains("\nabout: \"[[areas/pier]]\"\n"), "{}", s.read(&note));
    for (stamp, page, words) in [("08:30", "fleet", "Of one of two"), ("08:20", "gone", "Of a page that is gone")] {
        s.write(&format!("projects/{page}.md"), &work("One of these", "project"));
        captured(&s, &format!("2026-01-05T{stamp}"), &["--about", page, words]);
    }
    s.write("areas/fleet.md", &work("The fleet's upkeep", "area"));
    fs::remove_file(s.store().join("projects/gone.md")).expect("a page removed");
    captured(&s, "2026-01-05T08:10", &["--about", "n-abc123", "Of the evidence"]);
    captured(&s, "2026-01-05T08:00", &["--about", "n-abc124", "Of the review"]);
    let held = notes(&mut app);
    let rows: Vec<_> = held.iter().map(|row| ["text", "when", "about"].map(|key| row[key].clone())).collect();
    let upkeep = json!({"path": "areas/pier.md", "title": "The pier's upkeep"});
    assert_eq!(
        json!(rows),
        json!([
            ["Oil the winch", "Captured today, 09:00", upkeep],
            ["Of one of two", "Captured today, 08:30", null],
            ["Of a page that is gone", "Captured today, 08:20", null],
            ["Of the evidence", "Captured today, 08:10", null],
            ["Of the review", "Captured today, 08:00", null],
        ])
    );
    let list = app.get("/api/list?of=inbox").to_string();
    assert!(!list.contains("n-abc12"), "what a review or evidence is about is not told: {list}");
    let filed = json!({"history": "areas/pier.md"});
    let asked = json!({"path": note, "mark": held[0]["mark"], "filed": filed});
    assert_eq!(app.post("/api/inbox", &asked)["made"]["said"], "Added to the history of “The pier's upkeep”");
    assert_eq!(of_today(&s.read(LOG)), ["- 2026-01-05 — [[areas/pier]]: Oil the winch"]);
}

#[test]
fn ac255a_ac255c_a_note_filed_with_an_entry_archives_the_older_ones_and_its_undo_leaves_the_archive_as_it_is() {
    let s = store();
    let note = today(&s, &["--about", "route", "--item", "dstask:42", NOTE]);
    commits_a_log(&s, &log_of(LIMIT, "- 2025-12-29 — the oldest of all"));
    let start = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    let before = logs(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for write in WRITES.iter().filter(|write| write.entry.is_some()) {
        let (name, entry) = (write.name, write.entry.expect("an entry"));
        let undo = write.is_made(&mut app, &note);
        let after = logs(&s);
        let logged = before[0].as_deref().expect("a log").replacen("\n- ", &format!("\n{entry}\n- "), 1);
        assert_eq!(after, as_rotate_log_leaves(&s, &before, &logged), "{name}");
        assert_eq!((&after, status(&s)), (&committed_logs(&s), String::new()), "{name}");
        is_undone(&mut app, &undo, name);
        let back = logs(&s);
        let kept = after[0].as_deref().map(|log| log.replacen(&format!("{entry}\n"), "", 1));
        assert_eq!((&back[0], &back[1..]), (&kept, &after[1..]), "{name}");
        assert_eq!((&back, status(&s)), (&committed_logs(&s), String::new()), "{name}");
        s.git(&["reset", "-q", "--hard", &start]).ok();
    }
}
