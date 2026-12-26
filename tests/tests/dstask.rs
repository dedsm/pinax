use std::fs;

use pinax_spec::{Run, Sandbox, fm, golden, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T12:00:00Z";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.opted_in_store();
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
    let s = store();
    person(&s, "pat-doe", "");
    let owed = s.keeps_task("send the audit", &["owed", "pat-doe"], "2026-12-01");
    let started = s.keeps_task("start it", &["pat-doe"], "2026-12-02");
    let stopped = s.keeps_task("stop it", &["pat-doe"], "2026-12-03");
    let other = s.keeps_task("buy milk", &["errand"], "2026-12-04");
    let done = s.keeps_task("finished", &["pat-doe"], "2026-12-05");
    for args in [["start", &started], ["start", &stopped], ["stop", &stopped], ["done", &done]] {
        s.pinax(&[&["task"], &args[..]].concat()).ok();
    }
    let before = s.task_commits().len();
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let since = s.task_commits();
    assert_eq!(since.len(), before + 1, "one commit for them all");
    assert!(since.iter().any(|message| message.trim_end().ends_with("tasks: 3 files")), "{since:?}");
    assert!(run.stdout.ends_with("\n3 task(s) now tagged +pat-roe\n"), "last on stdout:\n{}", run.stdout);
    assert!(!run.stderr.contains("tagged"), "{}", run.stderr);
    assert!(!run.stdout.contains("dstask"), "{}", run.stdout);
    assert_eq!(tags(&s, &owed), json!(["owed", "pat-roe"]));
    assert_eq!((tags(&s, &started), &s.kept_task(&started)["state"]), (json!(["pat-roe"]), &json!("started")));
    assert_eq!((tags(&s, &stopped), &s.kept_task(&stopped)["state"]), (json!(["pat-roe"]), &json!("stopped")));
    assert_eq!(tags(&s, &other), json!(["errand"]));
    assert_eq!(tags(&s, &done), json!(["pat-doe"]), "a finished task is left as it is");
    assert!(s.store().join("resources/pat-roe.md").exists(), "the move is written");
}

#[test]
fn ac130a_renaming_a_series_puts_its_new_tag_on_its_tasks() {
    let s = store();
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
    let s = store();
    s.write("resources/sync-sam.md", &fm("Sync Sam", "resource", "active", &["series"], "task_tag: weekly\n"));
    s.write("resources/sync-kim.md", &fm("Sync Kim", "resource", "active", &["series"], ""));
    let kept = s.keeps_task("bring the numbers", &["sync-sam", "weekly"], "2026-12-01");
    s.keeps_task("bring the plan", &["sync-kim"], "2026-12-01");
    says_nothing_of_tasks(&mv(&s, &["sync-sam", "--neutral"]), "a series with a tag of its own");
    assert_eq!(tags(&s, &kept), json!(["sync-sam", "weekly"]));
    assert!(mv(&s, &["sync-kim", "--neutral"]).stdout.contains("\n1 task(s) now tagged +"));
}

#[test]
fn ac130a_a_stem_with_capitals_is_its_tag_in_lower_case() {
    let s = store();
    person(&s, "Pat-Doe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    let run = mv(&s, &["Pat-Doe", "resources/Pat-Roe"]);
    assert!(run.stdout.ends_with("\n1 task(s) now tagged +pat-roe\n"), "{}", run.stdout);
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
    says_nothing_of_tasks(&mv(&s, &["Pat-Roe", "resources/pat-roe"]), "the same tag");
    assert_eq!(tags(&s, &task), json!(["pat-roe"]));
}

#[test]
fn ac130a_a_person_with_no_open_task_or_a_tag_of_their_own_prints_nothing() {
    let s = store();
    person(&s, "pat-doe", "");
    person(&s, "sam-roe", "task_tag: lead\n");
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
fn ac182b_a_person_s_tasks_are_those_of_their_page_s_name_whatever_dstask_tag_says() {
    let s = store();
    person(&s, "lee-moe", "dstask_tag: lead\n");
    let [named, lead] = ["lee-moe", "lead"].map(|tag| s.keeps_task(tag, &[tag], "2026-12-01"));
    let run = mv(&s, &["lee-moe", "resources/lee-poe"]);
    assert!(run.stdout.ends_with("\n1 task(s) now tagged +lee-poe\n"), "{}", run.stdout);
    assert_eq!((tags(&s, &named), tags(&s, &lead)), (json!(["lee-poe"]), json!(["lead"])));
    assert!(s.read("resources/lee-poe.md").contains("\ndstask_tag: lead\n"), "the key is kept as it is");
}

#[test]
fn ac130a_a_refused_move_changes_no_task() {
    let s = store();
    person(&s, "pat-doe", "");
    person(&s, "pat-roe", "");
    let task = s.keeps_task("send the audit", &["pat-doe"], "2026-12-01");
    s.pinax(&["mv", "pat-doe", "resources/pat-roe"]).code(1);
    assert_eq!(tags(&s, &task), json!(["pat-doe"]));
    mv(&s, &["pat-doe", "resources/pat-poe"]);
    assert_eq!(tags(&s, &task), json!(["pat-poe"]));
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
    fs::remove_file(s.store().join(path)).expect("the capture removed");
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
}

#[test]
fn a_task_item_with_no_about_is_about_its_project_s_page() {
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
        captured(&s, &["--item", "task:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: \"task:u-1\"\n---\ncall them\n"
    );
    for uuid in ["u-2", "u-3", "u-4", "gone"] {
        assert_eq!(
            captured(&s, &["--item", &format!("task:{uuid}"), "call them"]),
            format!("---\ncaptured: 2026-12-09 12:00\nitem: \"task:{uuid}\"\n---\ncall them\n"),
            "{uuid}: no page, no project, two pages of that name, no such task"
        );
    }
}

#[test]
fn an_explicit_about_wins_over_the_task_s_project() {
    let s = capture_store();
    s.tasks(&json!([task("u-1", 1, &[], "project-x")]));
    assert_eq!(
        captured(&s, &["--about", "project-y", "--item", "task:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-y]]\"\nitem: \"task:u-1\"\n---\ncall them\n"
    );
}

#[test]
fn ac131d_a_capture_s_item_names_its_task_by_either_reference_and_is_kept_as_given() {
    let s = capture_store();
    let uuid = "4f2a9c1e-0000-4000-8000-000000000001";
    s.tasks(&json!([task(uuid, 1, &[], "project-x")]));
    for item in [format!("task:{uuid}"), format!("dstask:{uuid}"), "task:4f2a9c1e".into(), "dstask:4f2a9c1e".into()] {
        assert_eq!(
            captured(&s, &["--item", &item, "call them"]),
            format!("---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: \"{item}\"\n---\ncall them\n")
        );
    }
}

#[test]
fn unreadable_tasks_leave_the_capture_about_nothing() {
    let s = capture_store();
    s.unreadable_task();
    assert_eq!(
        captured(&s, &["--item", "task:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nitem: \"task:u-1\"\n---\ncall them\n"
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
}

fn note_of(run: &Run) -> &str {
    run.stderr.lines().find(|l| l.contains("tagged")).unwrap_or_else(|| panic!("no note: {}", run.stderr))
}

#[test]
fn ac130b_tasks_that_cannot_be_read_are_said_on_stderr_and_the_move_stands() {
    let s = store();
    person(&s, "pat-doe", "");
    s.unreadable_task();
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = note_of(&run);
    assert!(note.starts_with("note: tasks tagged +pat-doe could not be read (open/broken.toml: "), "{note}");
    how_to_finish(note);
    assert!(!run.stdout.contains("tagged"), "{}", run.stdout);
    assert!(run.stdout.starts_with("moved resources/pat-doe.md → resources/pat-roe.md"), "{}", run.stdout);
    assert!(s.store().join("resources/pat-roe.md").exists());
}

#[test]
fn ac130b_tasks_that_cannot_be_changed_are_counted_and_the_move_stands() {
    let s = store();
    person(&s, "pat-doe", "");
    let tasks = ["one", "two"].map(|text| s.keeps_task(text, &["pat-doe"], "2026-12-01"));
    s.keeps_task("three", &["errand"], "2026-12-01");
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let note = note_of(&run);
    assert!(note.starts_with("note: 2 task(s) still tagged +pat-doe ("), "{note}");
    how_to_finish(note);
    assert!(!run.stdout.contains("tagged"), "{}", run.stdout);
    assert!(s.store().join("resources/pat-roe.md").exists());
    s.git(&["config", "commit.gpgsign", "false"]).ok();
    for task in &tasks {
        assert_eq!(tags(&s, task), json!(["pat-doe"]));
        s.pinax(&["task", "set", &task[..8], "--untag", "pat-doe", "--tag", "pat-roe"]).ok();
        assert_eq!(tags(&s, task), json!(["pat-roe"]), "what the note says finishes it");
    }
}

#[test]
fn ac130b_tasks_off_or_a_store_that_never_had_one_say_nothing() {
    let s = store();
    person(&s, "pat-doe", "");
    says_nothing_of_tasks(&mv(&s, &["pat-doe", "resources/pat-poe"]), "no task yet");
    s.unreadable_task();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    says_nothing_of_tasks(&mv(&s, &["pat-poe", "resources/pat-roe"]), "off");
}

const AUDIT: &str = "0a0a0a0a-1111-4000-8000-000000000001";

const HELD: &str = r#"text = "Send the audit: \"today\""
state = "started"
tags = ["owed", "pat-doe"]
project = "atlas"
due = 2026-12-30
created = 2026-12-01T10:00:00.123456789+01:00
notes = "first line\n\nthird 'line'"

[fields]
priority = "P1"
subtasks = "[{\"resolved\":true,\"summary\":\"print it\"}]"
"#;

#[test]
fn ac156b_a_task_s_file_has_the_format_the_glossary_holds() {
    let s = store();
    s.keeps_task_file(&format!("open/{AUDIT}.toml"), HELD);
    let shown = s.pinax(&["task", "show", AUDIT]).ok().stdout;
    assert!(shown.contains("\npriority: P1\nsubtasks: [{"), "what Pinax has no key for is kept and shown: {shown}");
    s.pinax(&["task", "done", AUDIT]).ok();
    golden("task-file", &s.task_file(&format!("done/{AUDIT}.toml")));
}
