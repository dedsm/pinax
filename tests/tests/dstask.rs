use pinax_spec::{Run, Sandbox, fm, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T12:00:00Z";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("now.md", "# Now\n");
    s
}

fn person(s: &Sandbox, slug: &str, extra: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(slug, "resource", "active", &["person"], extra));
}

#[track_caller]
fn mv(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["mv"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok()
}

fn real(prepare: impl Fn(Sandbox) -> Sandbox) -> Sandbox {
    let s = prepare(Sandbox::new().at(NOW));
    s.keep_tasks();
    s.clean_store();
    s.write("now.md", "# Now\n");
    s
}

fn tags(s: &Sandbox, uuid: &str) -> Value {
    s.kept_task(uuid)["tags"].clone()
}

fn says_nothing_of_tasks(run: &Run, why: &str) {
    let said = format!("{}{}", run.stdout, run.stderr);
    assert!(!said.contains("tagged") && !said.contains("dstask"), "{why}: {said}");
}

const FINISH: &str = "`pinax task list --tag pat-doe`";
const FINISH_EACH: &str = "`pinax task set <id> --untag pat-doe --tag pat-roe`";

fn how_to_finish(note: &str) {
    assert!(note.contains(FINISH) && note.contains(FINISH_EACH), "{note}");
}

#[test]
fn ac130a_renaming_a_person_puts_the_new_tag_on_each_open_task_that_carries_the_old_one() {
    let s = real(|s| s);
    person(&s, "pat-doe", "");
    let owed = s.keeps_task("send the audit", &["owed", "pat-doe"], "2026-12-01");
    let started = s.keeps_task("start it", &["pat-doe"], "2026-12-02");
    let stopped = s.keeps_task("stop it", &["pat-doe"], "2026-12-03");
    let other = s.keeps_task("buy milk", &["errand"], "2026-12-04");
    let done = s.keeps_task("finished", &["pat-doe"], "2026-12-05");
    for args in [["start", &started], ["start", &stopped], ["stop", &stopped], ["done", &done]] {
        s.pinax(&[&["task"], &args[..]].concat()).ok();
    }
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert!(run.stdout.ends_with("\n3 task(s) now tagged +pat-roe\n"), "last on stdout:\n{}", run.stdout);
    assert!(!run.stderr.contains("tagged"), "{}", run.stderr);
    assert!(!run.stdout.contains("dstask"), "{}", run.stdout);
    assert_eq!(tags(&s, &owed), json!(["owed", "pat-roe"]));
    assert_eq!((tags(&s, &started), &s.kept_task(&started)["status"]), (json!(["pat-roe"]), &json!("active")));
    assert_eq!((tags(&s, &stopped), &s.kept_task(&stopped)["status"]), (json!(["pat-roe"]), &json!("paused")));
    assert_eq!(tags(&s, &other), json!(["errand"]));
    assert_eq!(tags(&s, &done), json!(["pat-doe"]), "a finished task is left as it is");
    assert!(s.store().join("resources/pat-roe.md").exists(), "the move is written");
}

#[test]
fn ac130a_renaming_a_series_puts_its_new_tag_on_its_tasks() {
    let s = real(|s| s);
    s.write("resources/sync-sam.md", &fm("Sync Sam", "resource", "active", &["series"], ""));
    let task = s.keeps_task("bring the numbers", &["owed", "sync-sam"], "2026-12-01");
    let run = mv(&s, &["sync-sam", "--neutral"]);
    let line = run.stdout.lines().last().expect("a last line");
    let new = line.strip_prefix("1 task(s) now tagged +").expect("what became of its tasks");
    assert!(pinax_spec::is_neutral(new), "by the neutral id: {line}");
    let mut held = vec!["owed", new];
    held.sort_unstable();
    assert_eq!(tags(&s, &task), json!(held));
}

#[test]
fn ac130a_a_series_with_a_tag_of_its_own_keeps_it() {
    let s = real(|s| s);
    s.write("resources/sync-sam.md", &fm("Sync Sam", "resource", "active", &["series"], "dstask_tag: weekly\n"));
    s.write("resources/sync-kim.md", &fm("Sync Kim", "resource", "active", &["series"], ""));
    let kept = s.keeps_task("bring the numbers", &["sync-sam", "weekly"], "2026-12-01");
    s.keeps_task("bring the plan", &["sync-kim"], "2026-12-01");
    says_nothing_of_tasks(&mv(&s, &["sync-sam", "--neutral"]), "a series with a tag of its own");
    assert_eq!(tags(&s, &kept), json!(["sync-sam", "weekly"]));
    assert!(mv(&s, &["sync-kim", "--neutral"]).stdout.contains("\n1 task(s) now tagged +"));
}

#[test]
fn ac130a_a_stem_with_capitals_is_its_tag_in_lower_case() {
    let s = real(|s| s);
    person(&s, "Pat-Doe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    let run = mv(&s, &["Pat-Doe", "resources/Pat-Roe"]);
    assert!(run.stdout.ends_with("\n1 task(s) now tagged +pat-roe\n"), "{}", run.stdout);
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
    says_nothing_of_tasks(&mv(&s, &["Pat-Roe", "resources/pat-roe"]), "the same tag");
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
}

#[test]
fn ac130a_a_number_another_program_moved_puts_no_tag_on_another_task() {
    let s = real(Sandbox::with_dstask_between);
    person(&s, "pat-doe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    s.before_the_next(
        "modify",
        "dstask 1 done -- && dstask add -- other && dstask git revert --no-gpg-sign --no-edit HEAD~1",
    );
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert!(run.stdout.ends_with("\n1 task(s) now tagged +pat-roe\n"), "{}", run.stdout);
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
    let open: Vec<Value> = serde_json::from_str(&s.dstask(&["show-open", "--"])).expect("the open tasks");
    let other = open.iter().find(|t| t["summary"] == "other").expect("the other task");
    assert_eq!(other["tags"], json!([]));
}

#[test]
fn ac130a_a_person_with_no_open_task_or_a_tag_of_their_own_prints_nothing() {
    let s = real(|s| s);
    person(&s, "pat-doe", "");
    person(&s, "sam-roe", "dstask_tag: lead\n");
    person(&s, "kim-poe", "");
    s.write("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    let tagged = ["sam-roe", "kim-poe", "p1"].map(|tag| (tag, s.keeps_task(tag, &[tag], "2026-12-01")));
    says_nothing_of_tasks(&mv(&s, &["pat-doe", "resources/pat-poe"]), "no task carries it");
    for (args, why) in [
        (["sam-roe", "resources/sam-poe"], "a page with a tag of its own keeps it"),
        (["kim-poe", "archive/kim-poe"], "a move that keeps the stem"),
        (["p1", "projects/p2"], "a page that is neither a person nor a series"),
    ] {
        says_nothing_of_tasks(&mv(&s, &args), why);
    }
    for (tag, uuid) in tagged {
        assert_eq!(tags(&s, &uuid), json!([tag]));
    }
    person(&s, "pat-doe", "");
    let task = s.keeps_task("the proof", &["pat-doe"], "2026-12-01");
    mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
}

#[test]
fn a_page_whose_tag_stays_never_reads_the_tasks() {
    let s = store();
    person(&s, "sam-roe", "dstask_tag: lead\n");
    person(&s, "kim-poe", "");
    s.write("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    for args in [["sam-roe", "resources/sam-poe"], ["kim-poe", "archive/kim-poe"], ["p1", "projects/p2"]] {
        mv(&s, &args);
    }
    assert_eq!(s.dstask_calls(), Vec::<String>::new());
}

#[test]
fn ac130a_a_refused_move_changes_no_task() {
    let s = real(|s| s);
    person(&s, "pat-doe", "");
    person(&s, "pat-roe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    s.pinax(&["mv", "pat-doe", "resources/pat-roe"]).code(1);
    assert_eq!(tags(&s, &task), json!(["pat-doe"]));
    mv(&s, &["pat-doe", "resources/pat-poe"]);
    assert_eq!(tags(&s, &task), json!(["pat-poe"]));
}

#[test]
fn ac130a_a_context_set_in_the_task_program_hides_no_task() {
    let s = real(|s| s);
    person(&s, "pat-doe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    s.dstask(&["context", "+errand"]);
    assert!(mv(&s, &["pat-doe", "resources/pat-roe"]).stdout.ends_with("\n1 task(s) now tagged +pat-roe\n"));
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
}

#[test]
fn ac130b_tasks_that_cannot_be_read_are_said_on_stderr_and_the_move_stands() {
    for (mode, tasks, why) in [
        ("exit1", json!([]), "dstask: simulated failure"),
        ("badjson", json!([]), "dstask output is not JSON"),
        ("json", json!({"tasks": []}), "dstask output is not JSON (a list of tasks)"),
    ] {
        let s = store();
        person(&s, "pat-doe", "");
        s.dstask_mode(mode);
        s.tasks(&tasks);
        let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
        let note = run.stderr.lines().find(|l| l.contains("tagged")).unwrap_or_else(|| panic!("{mode}: {}", run.stderr));
        assert!(note.starts_with(&format!("note: tasks tagged +pat-doe could not be read ({why})")), "{mode}: {note}");
        how_to_finish(note);
        assert!(!run.stdout.contains("tagged"), "{mode}: {}", run.stdout);
        assert!(run.stdout.starts_with("moved resources/pat-doe.md → resources/pat-roe.md"), "{mode}");
        assert!(s.store().join("resources/pat-roe.md").exists(), "{mode}");
    }
}

#[test]
fn ac130b_tasks_past_their_timeout_are_not_waited_for() {
    let s = store();
    person(&s, "pat-doe", "");
    s.write("pinax.toml", "[tasks]\ntimeout_seconds = 1\n");
    s.dstask_mode("timeout");
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = run.stderr.lines().find(|l| l.contains("tagged")).expect("a note");
    assert!(note.starts_with("note: tasks tagged +pat-doe could not be read ("), "{note}");
    assert!(note.contains("timed out after 1s)"), "{note}");
    how_to_finish(note);
    assert!(s.store().join("resources/pat-roe.md").exists());
}

#[test]
fn ac130b_a_task_that_cannot_be_changed_is_counted_and_the_others_are_changed() {
    let s = real(Sandbox::with_dstask_between);
    person(&s, "pat-doe", "");
    let tasks = ["one", "two", "three"].map(|text| s.keeps_task(text, &["pat-doe"], "2026-12-01"));
    s.before_the_next("modify", "echo 'dstask: cannot' >&2; exit 1");
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = run.stderr.lines().find(|l| l.contains("tagged")).expect("a note");
    assert!(note.starts_with("note: 1 task(s) still tagged +pat-doe (dstask: cannot)"), "{note}");
    how_to_finish(note);
    assert!(run.stdout.ends_with("\n2 task(s) now tagged +pat-roe\n"), "{}", run.stdout);
    let left: Vec<&String> = tasks.iter().filter(|uuid| tags(&s, uuid) == json!(["pat-doe"])).collect();
    let [left] = left.as_slice() else { panic!("one task left: {left:?}") };
    assert_eq!(tasks.iter().filter(|uuid| tags(&s, uuid) == json!(["pat-roe"])).count(), 2);
    let listed = s.pinax(&["task", "list", "--tag", "pat-doe"]).ok().stdout;
    let id = listed.split_whitespace().next().expect("the one still tagged");
    assert_eq!(id, format!("task:{}", &left[..8]));
    s.pinax(&["task", "set", id, "--untag", "pat-doe", "--tag", "pat-roe"]).ok();
    assert_eq!(tags(&s, left), json!(["pat-roe"]), "what the note says finishes it");
}

#[test]
fn ac130b_when_no_task_can_be_changed_each_is_counted_and_nothing_is_said_done() {
    let s = store();
    person(&s, "pat-doe", "");
    s.tasks(&json!([
        task("aaaaaaaa-1", 1, &["pat-doe"], ""),
        task("bbbbbbbb-2", 2, &["pat-doe"], ""),
        task("cccccccc-3", 3, &["errand"], "")
    ]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = run.stderr.lines().find(|l| l.contains("tagged")).expect("a note");
    assert!(note.starts_with("note: 2 task(s) still tagged +pat-doe ("), "{note}");
    how_to_finish(note);
    assert!(!run.stdout.contains("tagged"), "{}", run.stdout);
}

#[test]
fn ac130b_a_change_past_the_tasks_timeout_is_not_waited_for() {
    let s = real(Sandbox::with_dstask_between);
    person(&s, "pat-doe", "");
    s.write("pinax.toml", "[tasks]\ntimeout_seconds = 1\n");
    let task = s.keeps_task("one", &["pat-doe"], "2026-12-01");
    s.before_the_next("modify", "kill -STOP $PPID");
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = run.stderr.lines().find(|l| l.contains("tagged")).expect("a note");
    assert!(note.starts_with("note: 1 task(s) still tagged +pat-doe ("), "{note}");
    assert!(note.contains("timed out after 1s)"), "{note}");
    assert_eq!(tags(&s, &task), json!(["pat-doe"]));
    assert!(s.store().join("resources/pat-roe.md").exists());
}

#[test]
fn ac130b_a_program_that_hangs_at_each_change_is_not_asked_for_every_task() {
    let s = real(Sandbox::with_dstask_between);
    person(&s, "pat-doe", "");
    s.write("pinax.toml", "[tasks]\ntimeout_seconds = 1\n");
    for text in ["one", "two", "three", "four", "five"] {
        s.keeps_task(text, &["pat-doe"], "2026-12-01");
    }
    let asked = s.real().join("asked");
    s.before_every("modify", &format!("echo asked >> {}; kill -STOP $PPID", asked.display()));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = run.stderr.lines().find(|l| l.contains("tagged")).expect("a note");
    assert!(note.starts_with("note: 5 task(s) still tagged +pat-doe ("), "{note}");
    let asked = std::fs::read_to_string(asked).expect("it was asked").lines().count();
    assert!(asked < 3, "asked {asked} times");
}

#[test]
fn ac130b_a_task_changed_though_the_program_failed_is_not_counted_as_left() {
    let s = real(Sandbox::with_dstask_between);
    person(&s, "pat-doe", "");
    let task = s.keeps_task("one", &["pat-doe"], "2026-12-01");
    s.before_the_next("modify", "dstask 1 modify +pat-roe -pat-doe -- && echo 'dstask: lost' >&2 && exit 1");
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert!(run.stdout.ends_with("\n1 task(s) now tagged +pat-roe\n"), "{}", run.stdout);
    assert!(!run.stderr.contains("tagged"), "{}", run.stderr);
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
}

#[test]
fn ac130b_tasks_off_or_with_no_repository_say_nothing() {
    let s = store();
    person(&s, "pat-doe", "");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    says_nothing_of_tasks(&mv(&s, &["pat-doe", "resources/pat-roe"]), "off");
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "tasks switched off are never read");

    let s = store();
    person(&s, "pat-doe", "");
    let nowhere = s.root().join("nowhere").join("dstask");
    let run = s.pinax_with_env(&["mv", "pat-doe", "resources/pat-roe"], "PINAX_DSTASK", nowhere.to_str().unwrap()).ok();
    says_nothing_of_tasks(&run, "a missing program");

    let s = Sandbox::new().at(NOW).with_dstask_on_path().with_env("DSTASK_GIT_REPO", "/nonexistent/dstask");
    s.clean_store();
    s.write("now.md", "# Now\n");
    person(&s, "pat-doe", "");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    says_nothing_of_tasks(&mv(&s, &["pat-doe", "resources/pat-roe"]), "no repository");
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "no repository: the program is never run");

    let s = store();
    person(&s, "pat-doe", "");
    s.dstask_mode("exit1");
    assert!(mv(&s, &["pat-doe", "resources/pat-roe"]).stderr.contains("could not be read"), "on, they are read");
}

fn capture_store() -> Sandbox {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("projects/project-y.md", &fm("Project Y", "project", "active", &[], ""));
    s
}

#[track_caller]
fn captured(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["capture"];
    argv.extend_from_slice(args);
    let run = s.pinax(&argv).ok();
    let inbox: Vec<(String, Vec<u8>)> = s.tree().into_iter().filter(|(p, _)| p.starts_with("raw/inbox/")).collect();
    assert_eq!(inbox.len(), 1, "{args:?}: one capture in the inbox");
    let (path, bytes) = &inbox[0];
    assert!(run.stdout.starts_with(&format!("{path} ← entry e-")), "{}", run.stdout);
    let content = String::from_utf8(bytes.clone()).expect("a capture is text");
    std::fs::remove_file(s.store().join(path)).expect("the capture removed");
    content
}

#[test]
fn item_is_recorded_after_about() {
    let s = capture_store();
    assert_eq!(
        captured(
            &s,
            &["--about", "project-x", "--item", "projects/project-x.md", "ask when it is due"]
        ),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: projects/project-x.md\n---\nask when it is due\n"
    );
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "an item that is not a dstask task reads no dstask");
}

#[test]
fn a_dstask_item_with_no_about_is_about_its_project_s_page() {
    let s = capture_store();
    s.write("projects/twin.md", &fm("Twin", "project", "active", &[], ""));
    s.write("areas/twin.md", &fm("Twin", "area", "active", &[], ""));
    s.tasks(&json!([
        task("u-1", 1, &[], "project-x"),
        task("u-2", 2, &[], "no-such-page"),
        task("u-3", 3, &[], ""),
        task("u-4", 4, &[], "twin"),
    ]));
    assert_eq!(
        captured(&s, &["--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
    assert_eq!(s.dstask_calls(), ["show-open --"]);
    for uuid in ["u-2", "u-3", "u-4", "gone"] {
        assert_eq!(
            captured(&s, &["--item", &format!("dstask:{uuid}"), "call them"]),
            format!("---\ncaptured: 2026-12-09 12:00\nitem: \"dstask:{uuid}\"\n---\ncall them\n"),
            "{uuid}: no page, no project, two pages of that name, no such task"
        );
    }
}

#[test]
fn an_explicit_about_wins_over_the_task_s_project_and_reads_no_dstask() {
    let s = capture_store();
    s.tasks(&json!([task("u-1", 1, &[], "project-x")]));
    assert_eq!(
        captured(&s, &["--about", "project-y", "--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-y]]\"\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
    assert_eq!(s.dstask_calls(), Vec::<String>::new());
}

#[test]
fn an_unreadable_dstask_leaves_the_capture_about_nothing() {
    let s = capture_store();
    s.dstask_mode("exit1");
    assert_eq!(
        captured(&s, &["--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
}

#[test]
fn item_refusals() {
    let s = capture_store();
    let refused = |args: &[&str]| {
        let mut argv = vec!["capture"];
        argv.extend_from_slice(args);
        let before = s.tree();
        let run = s.pinax(&argv).code(1);
        assert_eq!(s.tree(), before, "{args:?} wrote nothing");
        run.said().join("\n")
    };
    assert_eq!(
        refused(&["--title", "t2", "--item", "x", "x"]),
        "pinax: --item goes with an inbox capture, not a named raw file"
    );
    for item in [" padded ", "two\nlines", ""] {
        assert_eq!(refused(&["--item", item, "x"]), format!("pinax: --item '{item}' is not a valid value"), "{item:?}");
    }
    assert_eq!(s.dstask_calls(), Vec::<String>::new());
}
