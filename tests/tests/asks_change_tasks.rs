use std::fs;

use pinax_spec::work_changed::{
    KEEL, LOCK, MINE, NAMES, NOT_SAVED, NOTES, ROTA, TASK, UNDOES, encrypts_nothing, finishes, head, is_stopped,
    is_undone, promising, signs_with_nothing, takes_out_the_task, task_history, unsaved,
};
use pinax_spec::{Asking, Sandbox, TASKS_BRANCH};
use serde_json::{Value, json};

#[test]
fn ac261b_a_task_changed_in_the_app_is_sent_as_any_commit_and_what_was_not_says_so_where_the_app_runs() {
    let s = promising(&[]);
    let [rota, notes] = [ROTA, NOTES].map(|text| s.keeps_task(text, &MINE, "2025-12-20"));
    let remote = s.bare_remote();
    let away = s.root().join("away.git");
    fs::rename(&remote, &away).expect("the remote gone");
    let mut web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.makes(TASK, &json!({"done": rota}));
    web.notes("pinax: not pushed — could not rebase on the remote (unreachable?); the commit is kept");
    fs::rename(&away, &remote).expect("the remote back");
    let sent = s.remote_head();
    encrypts_nothing(&s);
    app.makes(TASK, &json!({"done": notes}));
    let tip = head(&s);
    web.notes(&format!("pinax-gate: {tip} tasks/done/{notes}.toml: not ciphertext"));
    web.notes(&format!("reset {tip}~1"));
    web.notes("pinax: not pushed — the pre-push check refused it (above)");
    assert_eq!(s.remote_head(), sent, "nothing of it is sent");
}

fn short(uuid: &str) -> String {
    format!("task:{}", &uuid[..8])
}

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
    let onto = ["commit-tree", "HEAD~1^{tree}", "-p", "HEAD~1", "-m", "tasks: 1 file"];
    let theirs = s.git(&onto).ok().stdout;
    s.git(&["-c", "core.hooksPath=/dev/null", "rebase", "-q", "--onto", theirs.trim(), "HEAD~1"]).ok();
    assert!(!s.task_is_open(&rebased));
    is_undone(&mut app, &undo, "rebased on another machine's");
    assert!(s.task_is_open(&rebased));

    let undo = app.makes(TASK, &json!({"done": rebased}));
    let file = s.tasks_folder().join(format!("done/{rebased}.toml"));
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
    fs::write(s.store().join(LOCK), "").expect("git's lock");
    is_not_saved(&mut app, (TASK, &done), ONCE_GIT_IS_FREE, &["index.lock"], "git's lock, taken");
    fs::remove_file(s.store().join(LOCK)).expect("the lock gone");
    let file = s.tasks_folder().join(format!("open/{rota}.toml"));
    let kept = fs::read(&file).expect("the task's file");
    fs::write(&file, "text = \n").expect("the file, broken");
    let (named, way) =
        (format!("tasks unavailable: open/{rota}.toml: "), format!("checkout -- tasks/open/{rota}.toml"));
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

#[test]
fn ac261b_a_task_changed_in_the_app_is_one_commit_of_it_alone_beside_a_page_half_written_and_one_staged() {
    let s = promising(&[(KEEL, unsaved("project", "The keel", "active", &[]))]);
    let rota = s.keeps_task(ROTA, &MINE, "2025-12-20");
    s.write(KEEL, "half written\n");
    s.stage("projects/mast.md", &unsaved("project", "The mast", "active", &[]));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let of_the_store = |s: &Sandbox| {
        [&["status", "--porcelain"][..], &["diff", "--cached", "--raw"], &["diff"]].map(|args| s.git(args).ok().stdout)
    };
    let (before, was) = (of_the_store(&s), head(&s));
    let undo = app.makes(TASK, &json!({"done": rota}));
    assert_eq!(s.git(&["rev-parse", "HEAD~1"]).ok().stdout.trim(), was);
    let commit = s.git(&["show", "--no-renames", "--format=%B", "--name-only", "HEAD"]).ok().stdout;
    assert_eq!(commit.trim_end(), format!("tasks: 1 file\n\n\ntasks/done/{rota}.toml\ntasks/open/{rota}.toml"));
    assert_eq!(of_the_store(&s), before);
    is_undone(&mut app, &undo, ROTA);
    assert_eq!(s.git(&["rev-parse", "HEAD~2"]).ok().stdout.trim(), was);
    assert_eq!((of_the_store(&s), s.read(KEEL)), (before, "half written\n".to_owned()));
}

#[test]
fn ac261d_until_they_are_moved_the_app_says_so_where_tasks_are_and_changes_none() {
    let s = promising(&[]);
    let id = "aaaaaaaa-0000-4000-8000-000000000001";
    let tip = s.keeps_on_the_branch(&[(&format!("open/{id}.toml"), Some("text = \"Ring\"\nstate = \"open\"\n"))]);
    s.is_of_23();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = head(&s);
    for at in ["/api/day".to_owned(), "/api/list?of=tasks".to_owned(), format!("{TASK}?id={id}")] {
        let said = app.get(&at).to_string();
        assert!(said.contains("wait to be moved") && said.contains("pinax sync"), "{at}: {said}");
    }
    for asked in [json!({ "done": id }), json!({"added": {"text": "Go", "under": null, "due": null}})] {
        is_not_saved(&mut app, (TASK, &asked), ONCE_THEY_ARE_READ, &["wait to be moved", "pinax sync"], "the move");
    }
    assert_eq!((head(&s), s.git(&["rev-parse", TASKS_BRANCH]).ok().stdout.trim()), (before, tip.as_str()));
    s.pinax(&["sync"]).ok();
    app.makes(TASK, &json!({ "done": id }));
    assert!(!s.task_is_open(id));
}
