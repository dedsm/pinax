use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, TASKS_BRANCH, fm, golden, review_page, series_page, task};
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
        captured(&s, &["--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
    for uuid in ["u-2", "u-3", "u-4", "gone"] {
        assert_eq!(
            captured(&s, &["--item", &format!("dstask:{uuid}"), "call them"]),
            format!("---\ncaptured: 2026-12-09 12:00\nitem: \"dstask:{uuid}\"\n---\ncall them\n"),
            "{uuid}: no page, no project, two pages of that name, no such task"
        );
    }
}

#[test]
fn an_explicit_about_wins_over_the_task_s_project() {
    let s = capture_store();
    s.tasks(&json!([task("u-1", 1, &[], "project-x")]));
    assert_eq!(
        captured(&s, &["--about", "project-y", "--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-y]]\"\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
}

#[test]
fn unreadable_tasks_leave_the_capture_about_nothing() {
    let s = capture_store();
    s.unreadable_task();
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

#[test]
fn ac156a_no_command_runs_dstask() {
    let s = Sandbox::new().at(NOW);
    s.opted_in_store();
    person(&s, "pat-doe", "");
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    let s = s.with_a_dstask_that_fails();
    s.write("resources/sync-pat.md", &series_page("Sync Pat", &["pat-doe"], ""));
    s.write("resources/review-example.md", &review_page("2026-12-30", "planned", None, "2026-12-03", "\n## Notes\n"));
    let id = s.keeps_task("send the audit", &["pat-doe", "owed"], "2026-12-01");
    let planted = Repository::planted(&s);
    let folder = planted.at.to_str().expect("UTF-8").to_owned();
    for args in [
        &["task", "add", "a"][..],
        &["task", "list"],
        &["task", "show", &id],
        &["task", "start", &id],
        &["task", "stop", &id],
        &["task", "set", &id, "--tag", "x"],
        &["task", "done", &id],
        &["task", "reopen", &id],
        &["task", "import", &folder],
        &["day", "--json"],
        &["health", "--json"],
        &["review"],
        &["capture", "--item", &format!("dstask:{id}"), "words"],
        &["meet", "sync-pat", "--prep"],
        &["perf", "review-example"],
        &["mv", "pat-doe", "resources/pat-roe"],
    ] {
        let run = s.pinax(args);
        assert!(run.code == 0 || (args[0] == "health" && run.code == 1), "{args:?}: {}", run.stderr);
        assert!(!s.dstask_ran(), "{args:?} ran dstask");
    }
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for at in ["/api/day", "/api/side", "/api/page?path=resources/pat-roe.md"] {
        app.get(at);
        assert!(!s.dstask_ran(), "{at} ran dstask");
    }
    let was = s.kept_task(&id)["state"].clone();
    let undo = app.makes("/api/task", &json!({"done": id}));
    assert_eq!(s.kept_task(&id)["state"], "done");
    let answer = app.post("/api/undo", &json!({ "undo": undo }));
    assert!(answer["made"].is_object(), "{answer}");
    assert_eq!(s.kept_task(&id)["state"], was);
    assert!(!s.dstask_ran(), "a task finished in the app and taken back ran dstask");
}

struct Repository {
    at: PathBuf,
}

const AUDIT: &str = "0a0a0a0a-1111-4000-8000-000000000001";
const STARTED: &str = "0b0b0b0b-1111-4000-8000-000000000002";
const PAUSED: &str = "0c0c0c0c-1111-4000-8000-000000000003";
const HANDED: &str = "0d0d0d0d-1111-4000-8000-000000000004";
const FINISHED: &str = "0e0e0e0e-1111-4000-8000-000000000005";

const PLAIN: &str = "notes: \"\"\ntags: []\nproject: \"\"\npriority: P2\ndelegatedto: \"\"\nsubtasks: []\ndependencies: \
                     []\ncreated: 2026-11-20T08:15:00+01:00\nresolved: 0001-01-01T00:00:00Z\ndue: 0001-01-01T00:00:00Z\n";

impl Repository {
    fn planted(s: &Sandbox) -> Repository {
        let repository = Repository { at: s.root().join("old-tasks") };
        repository.holds(
            "pending",
            AUDIT,
&format!("summary: 'Send the audit: today'\nnotes: |-\n  first line\n\n  third line\ntags:\n- owed\n- pat-doe\nproject: \
             atlas\npriority: P1\ndelegatedto: \"\"\nsubtasks:\n- summary: print it\n  resolved: true\ndependencies:\n- {STARTED}\nsomeday: \
             maybe\ncreated: 2026-12-01T10:00:00.123456789+01:00\nresolved: 0001-01-01T00:00:00Z\ndue: 2026-12-30T00:00:00+01:00\n"),
        );
        repository.holds("active", STARTED, &format!("summary: start it\n{PLAIN}"));
        repository.holds("paused", PAUSED, &format!("summary: ' +5 seats'\n{PLAIN}"));
        repository.holds("delegated", HANDED, &format!("summary: hand it over\n{PLAIN}").replace("delegatedto: \"\"", "delegatedto: sam"));
        repository.holds("resolved", FINISHED, &format!("summary: it is over\n{PLAIN}").replace("resolved: 0001-01-01T00:00:00Z", "resolved: 2026-12-02T18:30:00Z"));
        fs::create_dir_all(repository.at.join(".git/dstask")).expect("its own folder");
        fs::write(repository.at.join(".git/dstask/ids.bin"), "x").expect("its own file");
        repository
    }

    fn holds(&self, state: &str, id: &str, text: &str) {
        fs::create_dir_all(self.at.join(state)).expect("a folder of tasks");
        fs::write(self.at.join(state).join(format!("{id}.yml")), text).expect("a task's file");
    }

    fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(dir).expect("a folder").flatten() {
                match entry.path() {
                    path if path.is_dir() => walk(&path, found),
                    path => found.push((path.clone(), fs::read(&path).expect("a file"))),
                }
            }
        }
        let mut found = Vec::new();
        walk(&self.at, &mut found);
        found.sort();
        found
    }
}

fn import(s: &Sandbox, from: &Repository) -> Run {
    s.pinax(&["task", "import", from.at.to_str().expect("UTF-8")])
}

fn commits(s: &Sandbox) -> usize {
    s.task_commits().len()
}

#[test]
fn ac156i_import_brings_in_every_task_as_it_was() {
    let s = store();
    person(&s, "pat-doe", "");
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    let from = Repository::planted(&s);
    let before = from.files();
    assert_eq!(import(&s, &from).ok().stdout, "imported 5 task(s), 0 already here\n");
    assert_eq!(from.files(), before, "nothing there is changed");
    assert_eq!(commits(&s), 1);

    let audit = s.kept_task(AUDIT);
    assert_eq!((&audit["id"], &audit["text"], &audit["state"]), (&json!(AUDIT), &json!("Send the audit: today"), &json!("open")));
    assert_eq!((&audit["tags"], &audit["page"]["stem"]), (&json!(["owed", "pat-doe"]), &json!("atlas")));
    assert_eq!((&audit["created"], &audit["due"], &audit["done"]), (&json!("2026-12-01"), &json!("2026-12-30"), &Value::Null));
    assert_eq!(audit["notes"], "first line\n\nthird line");
    assert_eq!(audit["fields"]["priority"], "P1");
    let subtasks = audit["fields"]["subtasks"].as_str().expect("the subtasks");
    assert!(subtasks.contains("print it") && subtasks.contains("true"), "{subtasks}");
    let dependencies = audit["fields"]["dependencies"].as_str().expect("what it waits for");
    assert!(dependencies.contains(STARTED), "{dependencies}");
    assert_eq!(audit["fields"]["someday"], "maybe", "a field Pinax does not know");
    let states = [STARTED, PAUSED, HANDED, FINISHED].map(|id| s.kept_task(id)["state"].clone());
    assert_eq!(states, ["started", "stopped", "open", "done"].map(|state| json!(state)));
    assert_eq!(s.kept_task(PAUSED)["text"], "+5 seats", "the space Pinax put before a text for dstask is gone");
    assert_eq!(s.kept_task(HANDED)["fields"], json!({"delegatedto": "sam", "priority": "P2", "state": "delegated"}));
    assert_eq!(s.kept_task(FINISHED)["done"], "2026-12-02");
    let shown = s.pinax(&["task", "show", HANDED]).ok().stdout;
    assert!(shown.ends_with("\nopen\ncreated 2026-11-20\ndelegatedto: sam\npriority: P2\nstate: delegated\n"), "{shown}");

    let shown = s.pinax(&["task", "show", AUDIT]).ok().stdout;
    let (head, notes) = shown.split_once("\n\n").expect("its notes after an empty line");
    assert!(head.contains("\nopen\ncreated 2026-12-01\ndependencies: "), "{shown}");
    assert!(head.contains("\npriority: P1\n") && notes == "first line\n\nthird line\n", "{shown}");

    s.pinax(&["task", "reopen", FINISHED]).ok();
    assert_eq!(s.kept_task(FINISHED)["state"], "open", "an imported one is reopened as open");
}

#[test]
fn ac156i_import_run_again_adds_only_what_is_new() {
    let s = store();
    let from = Repository::planted(&s);
    import(&s, &from).ok();
    s.pinax(&["task", "set", AUDIT, "--text", "changed here"]).ok();
    s.pinax(&["task", "done", STARTED]).ok();
    assert_eq!(import(&s, &from).ok().stdout, "imported 0 task(s), 5 already here\n");
    assert_eq!(commits(&s), 3, "nothing new, nothing committed");
    for (here, state) in (5..).zip(["template", "deferred", "recurring"]) {
        let id = format!("0f0f0f0f-1111-4000-8000-00000000000{here}");
        from.holds(state, &id, &format!("summary: weekly\n{PLAIN}"));
        assert_eq!(import(&s, &from).ok().stdout, format!("imported 1 task(s), {here} already here\n"), "{state}");
        let weekly = s.kept_task(&id);
        assert_eq!((&weekly["state"], &weekly["fields"]["state"]), (&json!("open"), &json!(state)));
    }
    assert_eq!((&s.kept_task(AUDIT)["text"], &s.kept_task(STARTED)["state"]), (&json!("changed here"), &json!("done")));
}

#[test]
fn ac156i_a_file_that_cannot_be_read_is_named_and_nothing_is_imported() {
    let s = store();
    let from = Repository::planted(&s);
    let broken = "0f0f0f0f-1111-4000-8000-000000000006";
    for text in ["summary: [\n", "- a list\n", "summary: x\ncreated: whenever\n"] {
        from.holds("pending", broken, text);
        let run = import(&s, &from).code(1);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(&format!("pending/{broken}.yml")), "{text:?}: {}", run.stderr);
        assert_ne!(s.git(&["rev-parse", "--verify", "-q", TASKS_BRANCH]).code, 0, "{text:?}: nothing is written");
    }
    for nowhere in ["nowhere", "store"] {
        let run = s.pinax(&["task", "import", s.root().join(nowhere).to_str().expect("UTF-8")]).code(1);
        assert!(run.stderr.contains(nowhere), "{}", run.stderr);
    }
}

#[test]
fn ac156c_an_import_that_cannot_be_committed_brings_in_nothing_and_says_why() {
    let s = store();
    s.keeps_task("a", &[], "2026-12-01");
    let folder = s.tasks_folder();
    let held = |s: &Sandbox| (s.git(&["ls-tree", "-r", TASKS_BRANCH]).ok().stdout, s.pinax(&["task", "list"]).ok().stdout);
    let before = held(&s);
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    let run = import(&s, &Repository::planted(&s)).code(1);
    assert!(run.stderr.contains("/nonexistent/gpg"), "{}", run.stderr);
    assert_eq!((held(&s), run.stdout.as_str()), (before, ""));
    assert_eq!(s.git_in(&folder, &["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac156i_a_file_that_is_no_task_of_its_own_is_named_and_nothing_is_imported() {
    let s = store();
    let one = "0f0f0f0f-1111-4000-8000-000000000006";
    for (state, name, text, why) in [
        ("pending", "call-ana-about-her-raise", format!("summary: a\n{PLAIN}"), "permanent id"),
        ("pending", "0F0F0F0F-1111-4000-8000-000000000006", format!("summary: a\n{PLAIN}"), "permanent id"),
        ("resolved", AUDIT, format!("summary: a\n{PLAIN}"), "pending"),
        ("pending", one, format!("summary: \"a\\nb\"\n{PLAIN}"), "one line"),
        ("pending", one, format!("summary: a\n{PLAIN}").replace("tags: []", "tags: [two words]"), "is not a tag"),
    ] {
        let from = Repository::planted(&s);
        from.holds(state, name, &text);
        let run = import(&s, &from).code(1);
        assert!(run.stderr.contains(&format!("{state}/{name}.yml")) && run.stderr.contains(why), "{name}: {}", run.stderr);
        assert_ne!(s.git(&["rev-parse", "--verify", "-q", TASKS_BRANCH]).code, 0, "{name}: nothing is written");
        fs::remove_file(from.at.join(state).join(format!("{name}.yml"))).expect("the file taken away");
    }
}

#[test]
fn ac156b_a_task_s_file_has_the_format_the_glossary_holds() {
    let s = store();
    let from = Repository { at: s.root().join("old-tasks") };
    from.holds(
        "active",
        AUDIT,
        "summary: 'Send the audit: \"today\"'\nnotes: |-\n  first line\n\n  third 'line'\ntags: [owed, pat-doe]\nproject: \
         atlas\npriority: P1\nsubtasks:\n- summary: print it\n  resolved: true\ncreated: \
         2026-12-01T10:00:00.123456789+01:00\ndue: 2026-12-30T00:00:00+01:00\n",
    );
    import(&s, &from).ok();
    s.pinax(&["task", "done", AUDIT]).ok();
    golden("task-file", &s.task_file(&format!("done/{AUDIT}.toml")));
}
