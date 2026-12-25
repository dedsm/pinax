use std::fs;
use std::path::{Path, PathBuf};

use pinax_spec::{Run, Sandbox, copy_tree, fm, golden, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T12:00:00Z";

const TAGS: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

fn prepare(s: &Sandbox) {
    s.keep_tasks();
    s.clean_store();
    s.write("pinax.toml", TAGS);
    person(s, "pat-doe", "");
    person(s, "sam-roe", "dstask_tag: sr\n");
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
}

fn person(s: &Sandbox, slug: &str, extra: &str) {
    let title: Vec<String> = slug
        .split('-')
        .map(|w| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect())
        .collect();
    s.write(&format!("resources/{slug}.md"), &fm(&title.join(" "), "resource", "active", &["person"], extra));
}

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    prepare(&s);
    s
}

fn stubbed() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    prepare(&s);
    s
}

fn between() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask_between();
    prepare(&s);
    s
}

#[track_caller]
fn run(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["task"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

#[track_caller]
fn says(s: &Sandbox, args: &[&str]) -> String {
    run(s, args).ok().stdout.trim_end_matches('\n').to_owned()
}

#[track_caller]
fn refuses(s: &Sandbox, args: &[&str]) -> String {
    let run = run(s, args).code(1);
    assert_eq!(run.stdout, "");
    run.said().join("\n")
}

#[track_caller]
fn add(s: &Sandbox, text: &str, flags: &[&str]) -> String {
    let mut args = vec!["add"];
    args.extend_from_slice(flags);
    args.extend_from_slice(&["--", text]);
    let out = says(s, &args);
    let rest = out.strip_prefix("added task:").unwrap_or_else(|| panic!("not an add: {out}"));
    let (id, said) = rest.split_once(' ').expect("an id then the text");
    assert_eq!((id.len(), said), (8, text), "{out}");
    id.to_owned()
}

#[track_caller]
fn listed(s: &Sandbox, args: &[&str]) -> Vec<Value> {
    let mut argv = vec!["list", "--json"];
    argv.extend_from_slice(args);
    let doc = run(s, &argv).ok().json();
    assert_eq!(doc["schema"], "pinax.tasks/1");
    doc["tasks"].as_array().expect("a list").clone()
}

fn texts(tasks: &[Value]) -> Vec<&str> {
    tasks.iter().map(|t| t["text"].as_str().expect("a text")).collect()
}

#[track_caller]
fn kept(s: &Sandbox) -> Vec<Value> {
    serde_json::from_str(&s.dstask(&["show-open", "--"])).expect("the tasks as their program holds them")
}

#[track_caller]
fn held(s: &Sandbox, id: &str) -> Value {
    kept(s)
        .into_iter()
        .find(|t| t["uuid"].as_str().is_some_and(|u| u.starts_with(id)))
        .unwrap_or_else(|| panic!("no open task {id}"))
}

fn open_ids(s: &Sandbox) -> Vec<String> {
    let mut ids: Vec<String> =
        kept(s).iter().map(|t| t["uuid"].as_str().expect("a uuid")[..8].to_owned()).collect();
    ids.sort();
    ids
}

fn sorted(ids: &[&str]) -> Vec<String> {
    let mut ids: Vec<String> = ids.iter().map(|i| (*i).to_owned()).collect();
    ids.sort();
    ids
}

#[test]
fn ac129a_the_text_is_kept_as_given_and_adds_nothing_else() {
    let s = store();
    let given = [
        "Send +5 seats, P1 project:x",
        "+5 seats",
        "-1 on the plan",
        "P1",
        "project:x is late",
        "due:friday",
        "template:1",
        "--",
        "/",
        "42",
        "  spaced  out  ",
        " +lead",
    ];
    for text in given {
        let id = add(&s, text, &[]);
        let task = held(&s, &id);
        assert_eq!((&task["tags"], &task["project"], &task["priority"]), (&json!([]), &json!(""), &json!("P2")), "{text:?}");
        assert_eq!(task["notes"], "", "{text:?}");
    }
    let mut read: Vec<String> = texts(&listed(&s, &[])).iter().map(|t| (*t).to_owned()).collect();
    read.sort();
    let mut wanted: Vec<String> = given.iter().map(|t| (*t).to_owned()).collect();
    wanted.sort();
    assert_eq!(read, wanted);
}

#[test]
fn ac129a_a_context_set_in_the_task_program_adds_nothing() {
    let s = store();
    s.dstask(&["context", "+errand", "project:elsewhere"]);
    let id = add(&s, "call the bank", &[]);
    let task = held(&s, &id);
    assert_eq!((&task["tags"], &task["project"]), (&json!([]), &json!("")));
}

#[test]
fn ac129a_the_flags_put_the_tags_the_page_and_the_due_date() {
    let s = store();
    let owed = add(&s, "send the audit", &["--owed", "--with", "pat-doe", "--page", "atlas", "--due", "2026-12-30", "--tag", "Audit", "--tag", "q1"]);
    let task = held(&s, &owed);
    assert_eq!(task["tags"], json!(["audit", "owed", "pat-doe", "q1"]));
    assert_eq!(task["project"], "atlas");
    assert!(task["due"].as_str().expect("a date").starts_with("2026-12-30"), "{}", task["due"]);
    let waiting = add(&s, "get the numbers", &["--waiting", "--with", "sam-roe"]);
    assert_eq!(held(&s, &waiting)["tags"], json!(["sr", "waiting"]));
    let with = add(&s, "lunch", &["--with", "resources/sam-roe"]);
    assert_eq!(held(&s, &with)["tags"], json!(["sr"]));
}

#[test]
fn ac129a_a_flag_that_cannot_be_put_is_refused_and_adds_nothing() {
    let s = store();
    assert_eq!(refuses(&s, &["add", "x", "--owed"]), "pinax: --owed needs --with <person>");
    assert_eq!(refuses(&s, &["add", "x", "--waiting"]), "pinax: --waiting needs --with <person>");
    for text in ["", "   ", "one\ntwo", "one\rtwo"] {
        assert!(refuses(&s, &["add", "--", text]).starts_with("pinax: "), "{text:?}");
    }
    assert!(refuses(&s, &["add", "x", "--with", "atlas"]).contains("atlas"));
    assert_eq!(refuses(&s, &["add", "x", "--with", "nobody"]), "pinax: no page matching 'nobody'");
    assert_eq!(refuses(&s, &["add", "x", "--page", "nothing"]), "pinax: no page matching 'nothing'");
    for due in ["soon", "friday", "none", "12-30", "2026-13-01"] {
        assert!(refuses(&s, &["add", "x", "--due", due]).starts_with("pinax: "), "{due}");
    }
    assert_ne!(run(&s, &["add", "x", "--owed", "--waiting", "--with", "pat-doe"]).code, 0);
    for tag in ["two words", "", "project:x"] {
        assert!(refuses(&s, &["add", "x", "--tag", tag]).starts_with("pinax: "), "{tag:?}");
    }
    assert_eq!(kept(&s), Vec::<Value>::new());
}

#[test]
fn ac129a_an_empty_tag_setting_is_refused_in_add_list_and_set() {
    let s = store();
    s.write("pinax.toml", "");
    let id = add(&s, "a task", &[]);
    for (flag, key) in [("--owed", "tasks.owed_tag"), ("--waiting", "tasks.waiting_tag")] {
        let refusal = format!("pinax: {key} is not set in pinax.toml: name the tag it puts");
        assert_eq!(refuses(&s, &["add", "x", flag, "--with", "pat-doe"]), refusal);
        assert_eq!(refuses(&s, &["list", flag]), refusal);
        assert_eq!(refuses(&s, &["set", &id, flag]), refusal);
    }
    assert_eq!(open_ids(&s), [id]);
}

#[test]
fn ac129a_tasks_that_cannot_be_reached_say_why_and_how_to_mend_it() {
    let s = store();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    let off = refuses(&s, &["list"]);
    assert!(off.starts_with("pinax: tasks off: local.toml"), "{off}");
    assert!(off.contains("tasks.enabled"), "{off}");

    let gone = store().with_env("DSTASK_GIT_REPO", "/nonexistent/tasks");
    for args in [&["list"][..], &["add", "x"], &["done", "abcdef12"]] {
        let said = refuses(&gone, args);
        assert!(said.starts_with("pinax: tasks absent: no dstask repository at /nonexistent/tasks"), "{said}");
        assert!(said.contains("DSTASK_GIT_REPO"), "{said}");
    }

    let broken = stubbed();
    broken.dstask_mode("exit1");
    let said = refuses(&broken, &["list"]);
    assert!(said.starts_with("pinax: tasks unavailable: dstask: simulated failure"), "{said}");
    assert!(said.contains("DSTASK_GIT_REPO"), "{said}");
}

#[test]
fn ac129a_a_locked_store_or_none_is_refused_as_any_page_reader() {
    let locked = Sandbox::new().at(NOW);
    locked.locked_store();
    for args in [&["list"][..], &["add", "x"], &["done", "abcdef12"], &["start", "abcdef12"], &["stop", "abcdef12"], &["reopen", "abcdef12"], &["set", "abcdef12", "--tag", "a"]] {
        let said = refuses(&locked, args);
        assert!(said.starts_with("pinax: store is locked"), "{args:?}: {said}");
    }
    let none = Sandbox::new().at(NOW);
    assert!(refuses(&none, &["list"]).starts_with("pinax: "));
}

#[test]
fn ac129c_an_id_is_the_permanent_one_or_its_start_of_eight() {
    let s = stubbed();
    let (one, two) = ("aaaaaaaa-1111-4000-8000-000000000001", "aaaaaaaa-2222-4000-8000-000000000002");
    s.tasks(&json!([task(one, 1, &[], ""), task(two, 2, &[], "")]));
    assert_eq!(refuses(&s, &["done", "bbbbbbbb"]), "pinax: no task bbbbbbbb");
    assert_eq!(refuses(&s, &["done", "aaaaaaa"]), "pinax: no task aaaaaaa");
    assert_eq!(refuses(&s, &["start", "task:aaaaaaaa"]), format!("pinax: ambiguous task task:aaaaaaaa: {one}, {two}"));
    assert_eq!(refuses(&s, &["reopen", "1"]), "pinax: no task 1");

    let real = store();
    let id = add(&real, "a task", &[]);
    let whole = held(&real, &id)["uuid"].as_str().expect("a uuid").to_owned();
    assert_eq!(says(&real, &["start", &format!("task:{}", &whole[..13])]), format!("started task:{id} a task"));
    assert_eq!(says(&real, &["stop", &whole]), format!("stopped task:{id} a task"));
}

fn stub_task(uuid: &str, id: u32, summary: &str, tags: &[&str], created: &str, extra: &[(&str, &str)]) -> Value {
    let mut t = task(uuid, id, tags, "");
    t["summary"] = json!(summary);
    t["created"] = json!(format!("{created}T10:00:00+01:00"));
    for (key, value) in extra {
        t[*key] = json!(value);
    }
    t
}

fn listing() -> Sandbox {
    let s = stubbed();
    s.tasks(&json!([
        stub_task("dddddddd-0000-4000-8000-000000000004", 3, "fourth", &["pat-doe"], "2026-12-03", &[]),
        stub_task("cccccccc-0000-4000-8000-000000000003", 4, "third", &["sr", "waiting"], "2026-12-03", &[("status", "paused")]),
        stub_task(
            "aaaaaaaa-0000-4000-8000-000000000001",
            1,
            "first",
            &["owed", "pat-doe", "q1"],
            "2026-12-01",
            &[("due", "2026-12-20T00:00:00+01:00"), ("project", "atlas"), ("status", "active")]
        ),
        stub_task("bbbbbbbb-0000-4000-8000-000000000002", 2, "second", &[], "2026-12-02", &[]),
    ]));
    let mut done = stub_task("eeeeeeee-0000-4000-8000-000000000005", 0, "finished", &["owed", "pat-doe"], "2026-12-01", &[]);
    done["status"] = json!("resolved");
    s.resolved(&json!([done]));
    s
}

#[test]
fn ac129b_a_finished_task_is_not_listed() {
    let s = store();
    let id = add(&s, "a", &[]);
    says(&s, &["done", &id]);
    assert_eq!(says(&s, &["list"]), "no open tasks");
    assert_eq!(listed(&s, &[]), Vec::<Value>::new());
}

#[test]
fn ac129b_the_text_is_a_line_each_oldest_first_then_by_id() {
    let s = listing();
    assert_eq!(
        says(&s, &["list"]),
        "task:aaaaaaaa  first · owed to Pat Doe · due 2026-12-20 · Atlas\n\
         task:bbbbbbbb  second\n\
         task:cccccccc  third · waiting on Sam Roe\n\
         task:dddddddd  fourth · with Pat Doe"
    );
}

#[test]
fn ac129b_every_filter_given_must_keep_a_task() {
    let s = listing();
    let ids = |args: &[&str]| -> Vec<String> {
        listed(&s, args).iter().map(|t| t["text"].as_str().expect("a text").to_owned()).collect()
    };
    assert_eq!(ids(&["--owed"]), ["first"]);
    assert_eq!(ids(&["--waiting"]), ["third"]);
    assert_eq!(ids(&["--with", "pat-doe"]), ["first", "fourth"]);
    assert_eq!(ids(&["--with", "pat-doe", "--owed"]), ["first"]);
    assert_eq!(ids(&["--page", "atlas"]), ["first"]);
    assert_eq!(ids(&["--tag", "Q1"]), ["first"]);
    assert_eq!(ids(&["--tag", "q1", "--waiting"]), Vec::<String>::new());
    assert_eq!(says(&s, &["list", "--tag", "nothing"]), "no open tasks");
}

#[test]
fn ac129b_the_json_is_pinax_tasks_1() {
    let s = listing();
    let tasks = listed(&s, &[]);
    assert_eq!(texts(&tasks), ["first", "second", "third", "fourth"]);
    let first = &tasks[0];
    assert_eq!(first["id"], "aaaaaaaa-0000-4000-8000-000000000001");
    assert_eq!((&first["state"], &tasks[1]["state"], &tasks[2]["state"]), (&json!("started"), &json!("open"), &json!("stopped")));
    assert_eq!(first["owed"][0]["path"], "resources/pat-doe.md");
    assert_eq!(first["with"][0]["path"], "resources/pat-doe.md");
    assert_eq!(first["waiting"], json!([]));
    assert_eq!(tasks[2]["waiting"][0]["path"], "resources/sam-roe.md");
    assert_eq!(first["page"]["path"], "projects/atlas.md");
    assert_eq!(tasks[1]["page"], Value::Null);
    assert_eq!(first["tags"], json!(["owed", "pat-doe", "q1"]));
    assert_eq!((&first["due"], &tasks[1]["due"]), (&json!("2026-12-20"), &Value::Null));
    assert_eq!((&first["created"], &first["age_days"]), (&json!("2026-12-01"), &json!(8)));
}

#[test]
fn ac129b_the_document_matches_its_golden() {
    let s = listing();
    let run = run(&s, &["list", "--json"]).ok();
    run.json();
    let store = fs::canonicalize(s.store()).expect("the store exists").to_str().expect("UTF-8").to_owned();
    let doc = run.stdout.replace(&store, "<store>").replace("2026-12-09T12:00:00+00:00", "<generated_at>");
    golden("tasks", &doc);
}

#[test]
fn ac129b_nothing_open_says_so() {
    assert_eq!(says(&store(), &["list"]), "no open tasks");
}

#[test]
fn ac129c_done_start_and_stop_change_that_task_and_no_other() {
    let s = store();
    let (a, b) = (add(&s, "a", &[]), add(&s, "b", &[]));
    let state = |id: &str| held(&s, id)["status"].clone();
    assert_eq!(says(&s, &["stop", &a]), format!("task:{a} is not started"));
    assert_eq!(says(&s, &["start", &a]), format!("started task:{a} a"));
    assert_eq!(says(&s, &["start", &a]), format!("task:{a} is started already"));
    assert_eq!((state(&a), state(&b)), (json!("active"), json!("pending")));
    assert_eq!(says(&s, &["stop", &a]), format!("stopped task:{a} a"));
    assert_eq!(says(&s, &["stop", &a]), format!("task:{a} is not started"));
    assert_eq!((state(&a), state(&b)), (json!("paused"), json!("pending")));
    assert_eq!(says(&s, &["done", &a]), format!("done task:{a} a"));
    assert_eq!(open_ids(&s), std::slice::from_ref(&b));
    assert_eq!(says(&s, &["done", &a]), format!("task:{a} is done already"));
    for args in [&["start", a.as_str()][..], &["stop", &a], &["set", &a, "--tag", "x"]] {
        assert_eq!(refuses(&s, args), format!("pinax: task:{a} is done: reopen it first"));
    }
    assert_eq!(state(&b), json!("pending"));
}

#[test]
fn ac129c_finishing_a_task_again_leaves_the_one_that_took_its_number_open() {
    let s = store();
    let a = add(&s, "a", &[]);
    says(&s, &["done", &a]);
    let b = add(&s, "b", &[]);
    assert_eq!(held(&s, &b)["id"], 1);
    assert_eq!(says(&s, &["done", &a]), format!("task:{a} is done already"));
    assert_eq!(open_ids(&s), [b]);
}

const MOVED: &str = "dstask 1 done -- && dstask add -- other && dstask git revert --no-gpg-sign --no-edit HEAD~1";

const MOVED_ONTO_A_STARTED_ONE: &str =
    "dstask 1 done -- && dstask add -- other && dstask 1 start -- && dstask git revert --no-gpg-sign --no-edit HEAD~2";

#[test]
fn ac129c_a_number_another_program_moved_is_put_back_and_the_right_task_changed() {
    for (verb, args, said, status) in [
        ("done", "done", "done", None),
        ("start", "start", "started", Some("active")),
        ("modify", "set", "changed", Some("pending")),
    ] {
        let s = between();
        let a = add(&s, "a", &[]);
        s.before_the_next(verb, MOVED);
        let mut argv = vec![args, a.as_str()];
        if verb == "modify" {
            argv.extend_from_slice(&["--tag", "x"]);
        }
        assert_eq!(says(&s, &argv), format!("{said} task:{a} a"), "{verb}");
        let other = kept(&s).into_iter().find(|t| t["summary"] == "other").expect("the other task is open");
        assert_eq!((&other["status"], &other["tags"]), (&json!("pending"), &json!([])), "{verb}");
        match status {
            Some(status) => {
                assert_eq!(held(&s, &a)["status"], status, "{verb}");
                if verb == "modify" {
                    assert_eq!(held(&s, &a)["tags"], json!(["x"]));
                }
            }
            None => assert_eq!(open_ids(&s), [other["uuid"].as_str().expect("a uuid")[..8].to_owned()]),
        }
    }
}

#[test]
fn ac129c_a_stop_that_met_a_moved_number_is_put_back() {
    let s = between();
    let a = add(&s, "a", &[]);
    says(&s, &["start", &a]);
    s.before_the_next("stop", MOVED_ONTO_A_STARTED_ONE);
    assert_eq!(says(&s, &["stop", &a]), format!("stopped task:{a} a"));
    assert_eq!(held(&s, &a)["status"], "paused");
    let other = kept(&s).into_iter().find(|t| t["summary"] == "other").expect("the other task is open");
    assert_eq!(other["status"], "active");
}

#[test]
fn ac129c_a_wrong_task_that_cannot_be_put_back_is_named() {
    let s = between();
    let a = add(&s, "a", &[]);
    s.refuse_restores();
    s.before_the_next("done", "dstask 1 done -- && dstask add -- other");
    let said = refuses(&s, &["done", &a]);
    assert_eq!(open_ids(&s), Vec::<String>::new(), "the wrong task stayed finished");
    let resolved: Vec<Value> = serde_json::from_str(&s.dstask(&["show-resolved", "--"])).expect("the finished tasks");
    let other = resolved.iter().find(|t| t["summary"] == "other").expect("the wrong task");
    let other = &other["uuid"].as_str().expect("a uuid")[..8];
    assert_eq!(
        said,
        format!(
            "pinax: task:{other} was changed instead of task:{a}, and could not be put back (restore: simulated failure)"
        )
    );
}

#[test]
fn ac129c_a_change_the_task_program_refuses_is_said_and_nothing_changes() {
    let s = between();
    let id = add(&s, "a", &[]);
    let fail = "echo 'dstask: cannot' >&2; exit 1";
    for (verb, args) in [("add", &["add", "b"][..]), ("start", &["start", id.as_str()]), ("done", &["done", &id]), ("modify", &["set", &id, "--tag", "x"])] {
        let before = kept(&s);
        s.before_the_next(verb, fail);
        let said = refuses(&s, args);
        assert!(said.starts_with("pinax: tasks unavailable: dstask: cannot"), "{verb}: {said}");
        assert!(said.contains("DSTASK_GIT_REPO"), "{verb}: {said}");
        assert_eq!(kept(&s), before, "{verb}");
    }
    says(&s, &["start", &id]);
    let before = kept(&s);
    s.before_the_next("stop", fail);
    assert!(refuses(&s, &["stop", &id]).starts_with("pinax: tasks unavailable: dstask: cannot"));
    assert_eq!(kept(&s), before);
}

#[test]
fn ac129d_a_task_finished_again_is_reopened_to_what_it_last_was() {
    let s = store();
    let a = add(&s, "a", &[]);
    says(&s, &["done", &a]);
    says(&s, &["reopen", &a]);
    says(&s, &["set", &a, "--tag", "x"]);
    says(&s, &["done", &a]);
    assert_eq!(says(&s, &["reopen", &a]), format!("reopened task:{a} a"));
    assert_eq!(held(&s, &a)["tags"], json!(["x"]));
}

#[test]
fn ac129d_reopen_makes_a_finished_task_what_it_was_and_keeps_later_changes() {
    let s = store();
    let a = add(&s, "a", &["--with", "pat-doe", "--due", "2026-12-30", "--page", "atlas"]);
    let b = add(&s, "b", &[]);
    says(&s, &["start", &a]);
    let before = held(&s, &a);
    assert_eq!(says(&s, &["reopen", &a]), format!("task:{a} is open already"));
    says(&s, &["done", &a]);
    let c = add(&s, "c", &[]);
    says(&s, &["set", &b, "--tag", "later"]);
    says(&s, &["done", &c]);
    assert_eq!(says(&s, &["reopen", &a]), format!("reopened task:{a} a"));
    let after = held(&s, &a);
    for key in ["status", "tags", "project", "due", "summary", "created", "priority"] {
        assert_eq!(after[key], before[key], "{key}");
    }
    assert_eq!(held(&s, &b)["tags"], json!(["later"]));
    assert_eq!(open_ids(&s), sorted(&[&a, &b]));
}

#[test]
fn ac129d_a_task_changed_since_it_was_finished_is_refused() {
    let s = store();
    let a = add(&s, "a", &[]);
    let whole = held(&s, &a)["uuid"].as_str().expect("a uuid").to_owned();
    says(&s, &["done", &a]);
    let file = s.real().join("dstask").join("resolved").join(format!("{whole}.yml"));
    let text = fs::read_to_string(&file).expect("the finished task's file");
    fs::write(&file, text.replace("notes: \"\"", "notes: changed")).expect("the change");
    s.dstask(&["git", "commit", "-qam", "another program"]);
    assert_eq!(refuses(&s, &["reopen", &a]), format!("pinax: task:{a} changed since it was finished"));
    assert_eq!(open_ids(&s), Vec::<String>::new());
    assert!(fs::read_to_string(&file).expect("still finished").contains("notes: changed"));
}

#[test]
fn ac129d_an_uncommitted_change_to_a_finished_task_is_kept() {
    let s = store();
    let a = add(&s, "a", &[]);
    let whole = held(&s, &a)["uuid"].as_str().expect("a uuid").to_owned();
    says(&s, &["done", &a]);
    let file = s.real().join("dstask").join("resolved").join(format!("{whole}.yml"));
    let text = fs::read_to_string(&file).expect("the finished task's file");
    fs::write(&file, text.replace("notes: \"\"", "notes: by hand")).expect("the change");
    assert_eq!(refuses(&s, &["reopen", &a]), format!("pinax: task:{a} changed since it was finished"));
    assert!(fs::read_to_string(&file).expect("still finished").contains("notes: by hand"));
}

#[test]
fn ac129d_a_task_logged_as_finished_was_never_open() {
    let s = store();
    s.dstask(&["log", "did it"]);
    let resolved: Vec<Value> = serde_json::from_str(&s.dstask(&["show-resolved", "--"])).expect("the finished tasks");
    let id = resolved[0]["uuid"].as_str().expect("a uuid")[..8].to_owned();
    assert!(refuses(&s, &["reopen", &id]).starts_with(&format!("pinax: task:{id} ")));
    assert_eq!(open_ids(&s), Vec::<String>::new());
}

#[test]
fn ac129e_set_puts_takes_and_replaces() {
    let s = store();
    let id = add(&s, "the audit", &["--tag", "keep", "--tag", "drop"]);
    let changed = format!("changed task:{id} the audit");
    assert_eq!(
        says(&s, &["set", &id, "--owed", "--with", "pat-doe", "--page", "atlas", "--due", "2026-12-30", "--tag", "new", "--untag", "drop"]),
        changed
    );
    let task = held(&s, &id);
    assert_eq!((&task["tags"], &task["project"]), (&json!(["keep", "new", "owed", "pat-doe"]), &json!("atlas")));
    assert!(task["due"].as_str().expect("a date").starts_with("2026-12-30"));
    assert_eq!(says(&s, &["set", &id, "--waiting", "--with", "sam-roe"]), changed);
    assert_eq!(held(&s, &id)["tags"], json!(["keep", "new", "sr", "waiting"]));
    assert_eq!(says(&s, &["set", &id, "--owed"]), changed);
    assert_eq!(held(&s, &id)["tags"], json!(["keep", "new", "owed", "sr"]));
    assert_eq!(says(&s, &["set", &id, "--with", "none", "--page", "none", "--due", "none"]), changed);
    let task = held(&s, &id);
    assert_eq!((&task["tags"], &task["project"]), (&json!(["keep", "new", "owed"]), &json!("")));
    assert_eq!(task["due"], "0001-01-01T00:00:00Z");
    assert_eq!(says(&s, &["set", &id, "--due", "none", "--page", "none", "--with", "none", "--untag", "absent"]), changed);
    assert_eq!(held(&s, &id)["summary"], "the audit");
}

#[test]
fn ac129e_set_needs_a_flag_and_cannot_change_the_text() {
    let s = store();
    let id = add(&s, "a", &[]);
    assert!(refuses(&s, &["set", &id]).starts_with("pinax: "));
    let other = run(&s, &["set", &id, "a new text"]);
    assert_ne!(other.code, 0);
    assert_eq!(held(&s, &id)["summary"], "a");
    assert_eq!(refuses(&s, &["set", "ffffffff", "--tag", "x"]), "pinax: no task ffffffff");
}

#[test]
fn ac129e_set_refuses_what_add_refuses() {
    let s = store();
    let id = add(&s, "a", &[]);
    let before = held(&s, &id);
    for flags in [
        &["--with", "atlas"][..],
        &["--with", "nobody"],
        &["--page", "nothing"],
        &["--due", "friday"],
        &["--due", "2026-13-01"],
        &["--tag", "two words"],
        &["--tag", "project:x"],
    ] {
        let mut args = vec!["set", id.as_str()];
        args.extend_from_slice(flags);
        assert!(refuses(&s, &args).starts_with("pinax: "), "{flags:?}");
    }
    assert_ne!(run(&s, &["set", &id, "--owed", "--waiting"]).code, 0);
    assert_eq!(held(&s, &id), before);
}

#[test]
fn ac129e_an_owed_task_with_nobody_is_still_owed() {
    let s = store();
    let id = add(&s, "a", &[]);
    says(&s, &["set", &id, "--owed"]);
    assert_eq!(says(&s, &["list", "--owed"]), format!("task:{id}  a"));
    assert_eq!(listed(&s, &["--owed"])[0]["owed"], json!([]));
    says(&s, &["set", &id, "--with", "pat-doe"]);
    says(&s, &["set", &id, "--with", "none"]);
    assert_eq!(says(&s, &["list", "--owed", "--waiting"]), "no open tasks");
    assert_eq!(says(&s, &["list", "--owed"]), format!("task:{id}  a"));
}

#[test]
fn ac129a_no_command_writes_the_store() {
    let s = store();
    let before = s.tree();
    let id = add(&s, "a", &["--with", "pat-doe", "--page", "atlas"]);
    says(&s, &["list"]);
    says(&s, &["start", &id]);
    says(&s, &["stop", &id]);
    says(&s, &["set", &id, "--page", "none"]);
    says(&s, &["done", &id]);
    says(&s, &["reopen", &id]);
    assert_eq!(s.tree(), before);
}

#[test]
fn ac129c_a_change_that_failed_after_it_hit_another_task_is_still_checked() {
    let s = between();
    let a = add(&s, "a", &[]);
    s.before_the_next("done", &format!("{MOVED} && dstask 1 done -- && echo 'dstask: lost' >&2 && exit 1"));
    assert_eq!(says(&s, &["done", &a]), format!("done task:{a} a"));
    let other = kept(&s).into_iter().find(|t| t["summary"] == "other").expect("the other task is open again");
    assert_eq!(other["status"], "pending");
    assert_eq!(open_ids(&s), [other["uuid"].as_str().expect("a uuid")[..8].to_owned()]);
}

#[test]
fn ac129c_clearing_a_date_that_met_a_moved_number_is_put_back() {
    let s = between();
    let a = add(&s, "a", &["--due", "2026-12-30"]);
    s.before_the_next(
        "edit",
        "dstask 1 done -- && dstask add due:2026-11-30 -- other && \
         dstask git revert --no-gpg-sign --no-edit HEAD~1",
    );
    assert_eq!(says(&s, &["set", &a, "--due", "none", "--tag", "x"]), format!("changed task:{a} a"));
    let task = held(&s, &a);
    assert_eq!((&task["due"], &task["tags"]), (&json!("0001-01-01T00:00:00Z"), &json!(["x"])));
    let other = kept(&s).into_iter().find(|t| t["summary"] == "other").expect("the other task is open");
    assert!(other["due"].as_str().expect("a date").starts_with("2026-11-30"), "{}", other["due"]);
}

#[test]
fn ac129d_a_reopen_the_task_program_cannot_make_says_why() {
    let s = between();
    let a = add(&s, "a", &[]);
    says(&s, &["done", &a]);
    s.refuse_restores();
    let said = refuses(&s, &["reopen", &a]);
    assert!(said.starts_with("pinax: tasks unavailable: restore: simulated failure"), "{said}");
    assert_eq!(open_ids(&s), Vec::<String>::new());
}

#[test]
fn ac129d_an_edit_of_another_task_swept_into_the_finishing_change_is_kept() {
    let s = store();
    let (a, b) = (add(&s, "a", &[]), add(&s, "b", &[]));
    let whole = held(&s, &b)["uuid"].as_str().expect("a uuid").to_owned();
    let file = s.real().join("dstask").join("pending").join(format!("{whole}.yml"));
    let text = fs::read_to_string(&file).expect("the other task's file");
    fs::write(&file, text.replace("notes: \"\"", "notes: by hand")).expect("the change");
    says(&s, &["done", &a]);
    says(&s, &["reopen", &a]);
    assert_eq!(held(&s, &b)["notes"], "by hand");
    assert_eq!(open_ids(&s), sorted(&[&a, &b]));
}

#[test]
fn ac129b_a_tag_filter_reads_capitals_as_the_tag_was_put() {
    let s = store();
    add(&s, "a", &["--tag", "\u{c9}lan"]);
    assert_eq!(texts(&listed(&s, &["--tag", "\u{c9}lan"])), ["a"]);
}

#[test]
fn ac129a_a_tag_with_capitals_is_one_tag_to_every_reader() {
    let s = stubbed();
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "dstask_tag: SR\n"));
    s.write("resources/sync-sam.md", &series_page("Sync Sam", &["sam-roe"], ""));
    s.tasks(&json!([stub_task("aaaaaaaa-0000-4000-8000-000000000001", 1, "promised", &["sr", "owed"], "2026-12-01", &[])]));
    let prep = s.pinax(&["meet", "sync-sam", "--prep"]).ok().stdout;
    assert!(prep.contains("promised"), "{prep}");
}

#[test]
fn ac129c_a_task_added_meanwhile_with_a_shorter_text_is_not_taken_for_a_stray() {
    let s = between();
    let a = add(&s, "call bob", &["--tag", "x"]);
    s.before_the_next("modify", "dstask add -- call");
    assert_eq!(says(&s, &["set", &a, "--untag", "x"]), format!("changed task:{a} call bob"));
    assert!(kept(&s).iter().any(|t| t["summary"] == "call"), "{:?}", kept(&s));
}

#[test]
fn ac129c_a_task_finished_while_it_was_being_started_is_refused_as_done() {
    let s = between();
    let a = add(&s, "a", &[]);
    s.before_the_next("start", "dstask 1 done --");
    assert_eq!(refuses(&s, &["start", &a]), format!("pinax: task:{a} is done: reopen it first"));
}

#[test]
fn ac129a_a_tag_the_task_program_holds_in_capitals_is_read_by_meet() {
    let s = stubbed();
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "dstask_tag: SR\n"));
    s.write("resources/sync-sam.md", &series_page("Sync Sam", &["sam-roe"], ""));
    s.tasks(&json!([stub_task("aaaaaaaa-0000-4000-8000-000000000001", 1, "promised", &["SR", "owed"], "2026-12-01", &[])]));
    let prep = s.pinax(&["meet", "sync-sam", "--prep"]).ok().stdout;
    assert!(prep.contains("promised"), "{prep}");
}

fn two_machines() -> (Sandbox, Sandbox, PathBuf) {
    let (here, there) = (store(), store());
    let far = here.tasks_remote();
    there.sends_tasks_to(&far);
    (here, there, far)
}

#[track_caller]
fn synced(s: &Sandbox) {
    assert_eq!(says(s, &["sync"]), "tasks synced");
}

#[track_caller]
fn not_synced(s: &Sandbox) -> String {
    let said = refuses(s, &["sync"]);
    let why = said.strip_prefix("pinax: tasks not synced: ").unwrap_or_else(|| panic!("another refusal: {said}"));
    why.to_owned()
}

fn file_of(s: &Sandbox, status: &str, whole: &str) -> PathBuf {
    s.tasks_repository().join(status).join(format!("{whole}.yml"))
}

#[track_caller]
fn whole(s: &Sandbox, id: &str) -> String {
    held(s, id)["uuid"].as_str().expect("a uuid").to_owned()
}

fn finished(s: &Sandbox) -> Vec<Value> {
    serde_json::from_str(&s.dstask(&["show-resolved", "--"])).expect("the finished tasks")
}

#[track_caller]
fn hold_the_same(here: &Sandbox, there: &Sandbox) {
    let all = |s: &Sandbox| {
        let mut tasks = [kept(s), finished(s)].concat();
        for task in &mut tasks {
            task.as_object_mut().expect("a task").remove("id");
        }
        tasks.sort_by_key(|task| task["uuid"].as_str().map(str::to_owned));
        tasks
    };
    assert_eq!(all(here), all(there));
}

#[test]
fn ac130c_sync_exchanges_the_tasks_with_the_remote_both_ways() {
    let (here, there, far) = two_machines();
    let (a, b) = (add(&here, "a", &["--tag", "x"]), add(&here, "b", &[]));
    synced(&here);
    synced(&there);
    assert_eq!(open_ids(&there), sorted(&[&a, &b]));

    let (c, d) = (add(&here, "c", &[]), add(&there, "d", &[]));
    says(&here, &["done", &a]);
    says(&there, &["set", &b, "--due", "2026-12-30"]);
    synced(&here);
    synced(&there);
    synced(&here);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), sorted(&[&b, &c, &d]));
    assert_eq!(says(&there, &["reopen", &a]), format!("reopened task:{a} a"), "its history came with it");

    synced(&there);
    let sent = here.refs_of(&far);
    synced(&there);
    assert_eq!(here.refs_of(&far), sent, "with nothing new, nothing is sent");
}

#[test]
fn ac130c_a_task_changed_on_one_machine_and_finished_on_the_other_is_both() {
    let (here, there, _) = two_machines();
    let ids: Vec<String> = ["a", "b", "c"].iter().map(|text| add(&here, text, &["--tag", "old"])).collect();
    synced(&here);
    synced(&there);
    for id in &ids {
        says(&here, &["set", id, "--untag", "old", "--tag", "new"]);
        says(&there, &["done", id]);
    }
    let late = add(&here, "late", &[]);
    synced(&there);
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), [late]);
    let done = finished(&here);
    assert_eq!(done.len(), 3);
    for task in done {
        assert_eq!(task["tags"], json!(["new"]));
    }
}

#[test]
fn ac130c_no_other_command_exchanges_the_tasks() {
    let (here, there, far) = two_machines();
    let waiting = add(&there, "waiting on the remote", &[]);
    synced(&there);
    synced(&here);
    says(&there, &["done", &waiting]);
    let later = add(&there, "later", &[]);
    synced(&there);
    let sent = here.refs_of(&far);
    let a = add(&here, "a", &["--with", "pat-doe"]);
    let commands = |a: &str| {
        for args in [&["task", "list"][..], &["task", "start", a], &["task", "stop", a], &["task", "set", a, "--tag", "x"], &["task", "done", a], &["task", "reopen", a], &["day"], &["review"]] {
            here.pinax(args).ok();
        }
        assert_ne!(here.pinax(&["health"]).code, 2);
    };
    commands(&a);
    here.pinax(&["mv", "pat-doe", "resources/pat-roe"]).ok();
    assert_eq!(here.refs_of(&far), sent, "nothing is sent");
    assert_eq!(open_ids(&here), sorted(&[&a, &waiting]), "nothing is received");
    synced(&here);
    assert_ne!(here.refs_of(&far), sent);
    assert_eq!(open_ids(&here), sorted(&[&a, &later]));
}

#[test]
fn ac130c_its_help_says_that_tasks_leave_this_machine_unencrypted() {
    let help = says(&store(), &["sync", "--help"]);
    assert!(help.contains("leave this machine unencrypted"), "{help}");
}

#[test]
fn ac130c_no_remote_is_refused_with_how_to_set_one() {
    let s = store();
    let a = add(&s, "a", &[]);
    let why = not_synced(&s);
    let repository = s.tasks_repository();
    let how = format!("git -C {} remote add origin <url>", repository.display());
    assert!(why.contains(&how), "{why}");
    assert_eq!(open_ids(&s), std::slice::from_ref(&a));
    s.tasks_remote();
    synced(&s);
}

#[test]
fn ac130c_tasks_that_cannot_be_reached_or_a_locked_store_are_refused_as_any_task_command() {
    let s = store();
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert!(refuses(&s, &["sync"]).starts_with("pinax: tasks off: local.toml"));
    let gone = store().with_env("DSTASK_GIT_REPO", "/nonexistent/tasks");
    assert!(refuses(&gone, &["sync"]).starts_with("pinax: tasks absent: no dstask repository at /nonexistent/tasks"));
    let locked = Sandbox::new().at(NOW);
    locked.locked_store();
    assert!(refuses(&locked, &["sync"]).starts_with("pinax: store is locked"));
}

#[test]
fn ac130c_a_remote_that_cannot_be_reached_says_why_and_loses_nothing() {
    let s = store();
    let a = add(&s, "a", &[]);
    s.sends_tasks_to(Path::new("/nonexistent/far.git"));
    let why = not_synced(&s);
    assert!(why.contains("/nonexistent/far.git"), "{why}");
    assert_eq!(open_ids(&s), [a]);
}

fn conflicted() -> (Sandbox, Sandbox, PathBuf, String) {
    let (here, there, far) = two_machines();
    let a = add(&here, "a", &["--due", "2026-12-10"]);
    synced(&here);
    synced(&there);
    says(&here, &["set", &a, "--due", "2026-12-20"]);
    says(&there, &["set", &a, "--due", "2026-12-30"]);
    add(&here, "only here", &[]);
    add(&there, "only there", &[]);
    synced(&there);
    (here, there, far, a)
}

#[test]
fn ac130c_a_conflict_says_where_it_stands_and_how_to_settle_it_and_loses_no_task() {
    let (here, there, far, a) = conflicted();
    let (before, sent) = (kept(&here), here.refs_of(&far));
    for _ in 0..2 {
        let why = not_synced(&here);
        assert!(why.contains(&format!("task:{a}")), "{why}");
        assert!(why.contains("they are as they were here, and nothing was sent"), "{why}");
        assert_eq!(kept(&here), before, "this machine's tasks are as they were, and readable");
        assert_eq!(here.refs_of(&far), sent, "the remote's too");
    }
    let repository = here.tasks_repository();
    let why = not_synced(&here);
    let git = |args: &[&str]| here.runner("git").cwd(&repository).run(args);
    let file = file_of(&here, "pending", &whole(&here, &a));
    assert_ne!(settle_as_told(&here, &why).code, 0, "the merge stops at the conflict");

    let begun = not_synced(&here);
    assert!(begun.contains(&format!("task:{a}")) && begun.contains("a merge"), "{begun}");
    assert_eq!(here.refs_of(&far), sent);
    git(&["add", "-A"]).ok();
    let marked = not_synced(&here);
    assert!(marked.contains(&format!("task:{a}")), "a file with git's marks is never sent: {marked}");
    assert_eq!(here.refs_of(&far), sent);

    let text = fs::read_to_string(&file).expect("the conflicted file");
    let mut keep = true;
    let settled: Vec<&str> = text
        .lines()
        .filter(|line| {
            let mark = ["<<<<<<<", "=======", ">>>>>>>"].iter().any(|m| line.starts_with(m));
            keep = if line.starts_with("=======") { false } else { keep || line.starts_with(">>>>>>>") };
            keep && !mark
        })
        .collect();
    fs::write(&file, settled.join("\n") + "\n").expect("the settled file");
    git(&["add", "-A"]).ok();
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    assert_eq!(kept(&here).len(), 3);
    assert!(held(&there, &a)["due"].as_str().expect("a date").starts_with("2026-12-20"));
}

#[test]
fn ac130c_a_task_in_two_states_at_once_is_a_conflict_and_never_two_tasks() {
    let (here, there, far) = two_machines();
    let (a, b) = (add(&here, "a", &[]), add(&here, "b", &[]));
    synced(&here);
    synced(&there);
    says(&here, &["start", &a]);
    says(&there, &["done", &a]);
    says(&there, &["set", &b, "--tag", "x"]);
    synced(&there);
    let (before, sent) = (kept(&here), here.refs_of(&far));
    let why = not_synced(&here);
    assert!(why.contains(&format!("task:{a}")) && !why.contains(&b), "{why}");
    assert_eq!((kept(&here), here.refs_of(&far)), (before, sent));
    let active = file_of(&here, "active", &whole(&here, &a));
    settle_as_told(&here, &why);
    assert!(not_synced(&here).contains(&format!("task:{a}")), "not settled yet");
    fs::remove_file(active).expect("the task is the finished one");
    here.runner("git").cwd(&here.tasks_repository()).run(&["add", "-A"]).ok();
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), [b]);
}

#[test]
fn ac130c_a_task_removed_on_one_machine_and_changed_on_the_other_touches_no_other_task() {
    let (here, there, far) = two_machines();
    let a = add(&here, "call the bank", &[]);
    synced(&here);
    synced(&there);
    let file = file_of(&here, "pending", &whole(&here, &a));
    here.dstask(&["git", "rm", "-q", file.to_str().expect("UTF-8")]);
    here.dstask(&["git", "commit", "-qm", "another program"]);
    let b = add(&here, "call the bank", &[]);
    says(&there, &["set", &a, "--tag", "x"]);
    synced(&there);
    let sent = here.refs_of(&far);
    let why = not_synced(&here);
    assert!(why.contains(&format!("task:{a}")), "{why}");
    assert_eq!(held(&here, &b)["tags"], json!([]), "a new task never takes another's change");
    assert_eq!(here.refs_of(&far), sent);
    settle_as_told(&here, &why);
    here.runner("git").cwd(&here.tasks_repository()).run(&["add", "-A"]).ok();
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    assert_eq!((&held(&there, &a)["tags"], &held(&there, &b)["tags"]), (&json!(["x"]), &json!([])));
}

#[test]
fn ac130c_machines_whose_tasks_began_apart_are_told_how_to_join_them() {
    let (here, there, far) = two_machines();
    let (a, b) = (add(&here, "a", &[]), add(&there, "b", &[]));
    synced(&here);
    let sent = here.refs_of(&far);
    let why = not_synced(&there);
    assert_eq!((open_ids(&there), here.refs_of(&far)), (vec![b.clone()], sent));
    settle_as_told(&there, &why).ok();
    synced(&there);
    synced(&here);
    assert_eq!(open_ids(&here), sorted(&[&a, &b]));
    hold_the_same(&here, &there);
}

#[test]
fn ac130c_the_remote_s_branch_is_followed_whatever_this_machine_calls_its_own() {
    let (here, there, far) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    there.dstask(&["git", "symbolic-ref", "HEAD", "refs/heads/another"]);
    synced(&there);
    let b = add(&there, "b", &[]);
    synced(&there);
    assert_eq!(here.refs_of(&far).lines().count(), 1, "one branch holds the tasks");
    synced(&here);
    assert_eq!(open_ids(&here), sorted(&[&a, &b]));
}

#[test]
fn ac130c_a_remote_of_any_name_is_the_tasks_remote() {
    let (here, there) = (store(), store());
    let far = here.tasks_remote();
    there.sends_tasks_to_the_remote_named("backup", &far);
    let a = add(&here, "a", &[]);
    synced(&here);
    synced(&there);
    assert_eq!(open_ids(&there), std::slice::from_ref(&a));
    says(&there, &["set", &a, "--due", "2026-12-20"]);
    says(&here, &["set", &a, "--due", "2026-12-30"]);
    synced(&here);
    let why = not_synced(&there);
    assert!(why.contains(" merge backup/"), "{why}");
}

const LIMIT: &str = "PINAX_TASK_SYNC_TIMEOUT";

#[track_caller]
fn stopped(s: &Sandbox, begun: &Path) {
    for limit in ["1", "2", "4", "8", "16"] {
        let run = s.pinax_with_env(&["task", "sync"], LIMIT, limit).code(1);
        let said = format!("pinax: tasks not synced: the remote took more than {limit} s: run it again");
        assert_eq!((run.said(), run.stdout.as_str()), (vec![said.as_str()], ""));
        if begun.exists() {
            break;
        }
    }
}

fn hanging(s: &Sandbox, name: &str) -> (PathBuf, PathBuf) {
    let (script, pid) = (s.real().join(name), s.real().join(format!("{name}.pid")));
    fs::write(&script, format!("#!/bin/sh\necho $$ > {}\nexec sleep 60\n", pid.display())).expect("the script");
    (script, pid)
}

#[track_caller]
fn ended(s: &Sandbox, pid: &Path) {
    let pid = fs::read_to_string(pid).expect("it was run");
    assert_ne!(s.shell(&format!("kill -0 {}", pid.trim()), &[]).code, 0, "what the sync began is stopped with it");
}

#[test]
fn ac130c_a_remote_past_the_limit_is_stopped_and_the_next_sync_goes_on() {
    let (here, there, far) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    synced(&there);
    for (key, program) in [("remote.origin.uploadpack", "receives"), ("remote.origin.receivepack", "sends")] {
        let b = add(&there, program, &[]);
        let (script, pid) = hanging(&there, program);
        there.dstask(&["git", "config", key, &format!("sh {}", script.display())]);
        let sent = here.refs_of(&far);
        stopped(&there, &pid);
        ended(&there, &pid);
        assert_eq!(here.refs_of(&far), sent);
        there.dstask(&["git", "config", "--unset", key]);
        synced(&there);
        assert!(open_ids(&there).contains(&a) && open_ids(&there).contains(&b), "{program}");
        synced(&here);
        hold_the_same(&here, &there);
    }
}

#[test]
fn ac130c_a_sync_stopped_while_it_writes_the_tasks_goes_on_when_run_again() {
    let (here, there, _) = two_machines();
    let (a, b) = (add(&here, "a", &[]), add(&here, "b", &[]));
    synced(&here);
    synced(&there);
    says(&here, &["done", &a]);
    says(&here, &["set", &b, "--tag", "x"]);
    synced(&here);
    let c = add(&there, "c", &[]);
    let (script, pid) = hanging(&there, "filter");
    fs::write(there.tasks_repository().join(".git/info/attributes"), "*.yml filter=slow\n").expect("the filter");
    there.dstask(&["git", "config", "filter.slow.smudge", &format!("sh {}", script.display())]);
    stopped(&there, &pid);
    ended(&there, &pid);
    fs::remove_file(there.tasks_repository().join(".git/info/attributes")).expect("no filter");
    synced(&there);
    synced(&here);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), sorted(&[&b, &c]));
    assert_eq!(held(&there, &b)["tags"], json!(["x"]));
}

#[test]
fn ac130c_a_lock_a_dead_program_left_is_named_and_the_sync_goes_on_without_it() {
    let (here, there, _) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    let b = add(&there, "b", &[]);
    synced_after_joining(&there);
    says(&here, &["done", &a]);
    synced(&here);
    let lock = there.tasks_repository().join(".git/index.lock");
    fs::write(&lock, "").expect("the lock");
    let why = not_synced(&there);
    assert!(why.contains(lock.to_str().expect("UTF-8")), "{why}");
    fs::remove_file(&lock).expect("the lock");
    synced(&there);
    assert_eq!(open_ids(&there), [b]);
}

fn synced_after_joining(s: &Sandbox) {
    let why = not_synced(s);
    settle_as_told(s, &why).ok();
    synced(s);
}

#[track_caller]
fn settle_as_told(s: &Sandbox, why: &str) -> Run {
    let start = format!("git -C {} -c merge.directoryRenames=false merge ", s.tasks_repository().display());
    let at = why.find(&start).unwrap_or_else(|| panic!("how to settle it: {why}"));
    let words = why[at + start.len()..].split(|c: char| c.is_whitespace() || c == '`' || c == ',');
    let mut args = vec!["-c", "merge.directoryRenames=false", "merge", "--no-edit"];
    for word in words {
        args.push(word);
        if word.starts_with("origin/") {
            break;
        }
    }
    s.runner("git").cwd(&s.tasks_repository()).run(&args)
}

#[test]
fn ac130c_a_merge_begun_by_hand_and_settled_is_finished() {
    let (here, there, _) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    synced(&there);
    let b = add(&here, "b", &[]);
    synced(&here);
    let c = add(&there, "c", &[]);
    there.dstask(&["git", "fetch", "-q", "origin"]);
    let branch = there.dstask(&["git", "for-each-ref", "--format=%(refname:short)", "refs/remotes/origin"]);
    let branch = branch.split_whitespace().find(|name| name.starts_with("origin/")).expect("the remote's branch");
    there.dstask(&["git", "merge", "-q", "--no-commit", "--no-ff", branch]);
    synced(&there);
    synced(&here);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), sorted(&[&a, &b, &c]));
}

#[test]
fn ac130c_the_tasks_own_timeout_is_not_the_limit_of_a_sync() {
    let (here, there, _) = two_machines();
    for s in [&here, &there] {
        s.write("pinax.toml", &format!("{TAGS}timeout_seconds = 1\n"));
    }
    let a = add(&here, "a", &[]);
    synced(&here);
    let slow = there.real().join("slow-upload-pack");
    fs::write(&slow, "#!/bin/sh\nsleep 1.2\nexec git-upload-pack \"$@\"\n").expect("the slow remote");
    let command = format!("sh {}", slow.display());
    there.dstask(&["git", "config", "remote.origin.uploadpack", &command]);
    synced(&there);
    assert_eq!(open_ids(&there), [a]);
}

#[test]
fn ac130c_a_sync_killed_at_any_point_goes_on_when_run_again() {
    let pairs = 4;
    std::thread::scope(|scope| {
        for first in 0..pairs {
            scope.spawn(move || goes_on_when_killed_at(first, pairs));
        }
    });
}

fn goes_on_when_killed_at(first: u32, every: u32) {
    let here = store();
    let far = here.tasks_remote();
    let there = between();
    there.sends_tasks_to(&far);
    let (a, b) = (add(&here, "a", &[]), add(&here, "b", &[]));
    synced(&here);
    synced(&there);
    says(&here, &["done", &a]);
    let c = add(&there, "c", &[]);
    says(&there, &["set", &b, "--tag", "x"]);
    let file = file_of(&there, "pending", &whole(&there, &c));
    let text = fs::read_to_string(&file).expect("the task's file");
    fs::write(&file, text.replace("notes: \"\"", "notes: by hand")).expect("a change left uncommitted");
    synced(&here);
    let start = here.real().join("start");
    let kept_apart = [here.tasks_repository(), there.tasks_repository(), far];
    fs::create_dir(&start).expect("the start's folder");
    for (n, repository) in kept_apart.iter().enumerate() {
        copy_tree(repository, &start.join(n.to_string()));
    }
    let mut killed = first;
    loop {
        for (n, repository) in kept_apart.iter().enumerate() {
            fs::remove_dir_all(repository).expect("the last point's tasks");
            copy_tree(&start.join(n.to_string()), repository);
        }
        there.killed_after_calls(killed);
        let sync = run(&there, &["sync"]);
        let ended = there.outlived_its_calls();
        if ended {
            assert_eq!((sync.code, sync.stdout.as_str()), (0, "tasks synced\n"), "{}", sync.stderr);
        } else {
            assert_ne!(sync.code, 0, "killed at {killed}");
            assert_eq!(sync.said(), Vec::<&str>::new(), "killed at {killed}");
        }
        synced(&there);
        synced(&here);
        hold_the_same(&here, &there);
        assert_eq!(open_ids(&here), sorted(&[&b, &c]), "killed at {killed}");
        let done: Vec<String> =
            finished(&here).iter().map(|t| t["uuid"].as_str().expect("a uuid")[..8].to_owned()).collect();
        assert_eq!(done, [a.as_str()], "killed at {killed}");
        assert_eq!((&held(&here, &b)["tags"], &held(&here, &c)["notes"]), (&json!(["x"]), &json!("by hand")));
        if ended {
            break;
        }
        killed += every;
    }
    assert!(killed > first, "no sync was killed");
}

#[test]
fn ac130c_an_interrupted_sync_ends_whatever_it_was_doing_and_sends_nothing() {
    for signal in ["INT", "TERM"] {
        let here = store();
        let far = here.tasks_remote();
        let there = between();
        there.sends_tasks_to(&far);
        let a = add(&here, "a", &[]);
        synced(&here);
        let b = add(&here, "b", &[]);
        synced(&there);
        synced(&here);
        let c = add(&there, "c", &[]);
        let before = here.refs_of(&far);
        let mut sent = Vec::new();
        loop {
            there.signalled_after_calls(signal, u32::try_from(sent.len()).expect("a few"));
            let sync = run(&there, &["sync"]);
            if there.outlived_its_calls() {
                sync.ok();
                break;
            }
            assert_ne!(sync.code, 0, "{signal} at {}", sent.len());
            assert_eq!(sync.stdout, "", "{signal} at {}", sent.len());
            sent.push(here.refs_of(&far));
        }
        assert!(sent.len() > 1, "no sync was interrupted");
        let first = sent.iter().position(|refs| *refs != before).unwrap_or(sent.len());
        assert!(first + 1 >= sent.len(), "sent by a sync interrupted before it sends: {first} of {}", sent.len());
        synced(&here);
        assert_eq!(open_ids(&here), sorted(&[&a, &b, &c]));
    }
}

#[test]
fn ac130c_a_new_task_stays_open_when_the_other_machine_finished_all_of_its_kind() {
    let (here, there, _) = two_machines();
    let (a, b) = (add(&here, "a", &[]), add(&here, "b", &[]));
    says(&here, &["start", &b]);
    synced(&here);
    synced(&there);
    says(&there, &["done", &a]);
    says(&there, &["set", &b, "--due", "2026-12-20"]);
    says(&here, &["set", &b, "--due", "2026-12-30"]);
    let new = add(&here, "new", &[]);
    synced(&there);
    let why = not_synced(&here);
    let theirs = fs::read_to_string(file_of(&there, "active", &whole(&there, &b))).expect("their file");
    let file = file_of(&here, "active", &whole(&here, &b));
    settle_as_told(&here, &why);
    fs::write(&file, theirs).expect("settled as theirs");
    here.runner("git").cwd(&here.tasks_repository()).run(&["add", "-A"]).ok();
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&there), sorted(&[&b, &new]));
}

#[test]
fn ac130c_the_command_a_refusal_gives_runs_nothing_the_remote_s_branch_names() {
    let (here, there, far) = two_machines();
    let (a, b) = (add(&here, "a", &[]), add(&there, "b", &[]));
    let planted = there.real().join("planted");
    let branch = format!("x;touch$IFS{}", planted.display());
    here.dstask(&["git", "push", "-q", far.to_str().expect("UTF-8"), &format!("HEAD:refs/heads/{branch}")]);
    let why = not_synced(&there);
    let start = why.find("`git ").unwrap_or_else(|| panic!("how to join them: {why}")) + 1;
    let command = &why[start..start + why[start..].find('`').expect("the command's end")];
    there.shell(command, &[]).ok();
    assert!(!planted.exists(), "{command}");
    synced(&there);
    assert_eq!(open_ids(&there), sorted(&[&a, &b]));
}

#[test]
fn ac130c_a_branch_whose_name_reorders_a_line_is_not_printed_and_can_still_be_joined() {
    for hidden in ['\u{202e}', '\u{9b}'] {
        let (here, there, far) = two_machines();
        let (a, b) = (add(&here, "a", &[]), add(&there, "b", &[]));
        let branch = format!("HEAD:refs/heads/x{hidden}y");
        here.dstask(&["git", "push", "-q", far.to_str().expect("UTF-8"), &branch]);
        let why = not_synced(&there);
        assert!(!why.contains(hidden), "{why:?}");
        let start = why.find("`git ").unwrap_or_else(|| panic!("how to join them: {why}")) + 1;
        let command = &why[start..start + why[start..].find('`').expect("the command's end")];
        there.shell(command, &[]).ok();
        synced(&there);
        assert_eq!(open_ids(&there), sorted(&[&a, &b]));
    }
}

#[test]
fn ac130c_a_path_from_the_remote_adds_no_line_and_no_escape_to_a_refusal() {
    let (here, there, _) = two_machines();
    let a = add(&here, "a", &["--due", "2026-12-10"]);
    let task = whole(&here, &a);
    synced(&here);
    synced(&there);
    says(&here, &["set", &a, "--due", "2026-12-20"]);
    says(&there, &["set", &a, "--due", "2026-12-30"]);
    let (from, to) = (format!("pending/{task}.yml"), "pending/x\npinax: run this\u{1b}[31m");
    there.dstask(&["git", "mv", &from, to]);
    there.dstask(&["git", "commit", "-qm", "another program"]);
    there.dstask(&["git", "push", "-q", "origin", "HEAD"]);
    let why = not_synced(&here);
    assert!(why.contains("changed both here and on the remote") && why.contains("run this"), "{why}");
    assert!(!why.contains(['\n', '\u{1b}']), "{why:?}");
}

#[test]
fn ac130c_a_remote_that_takes_nothing_says_why_and_what_it_gave_is_kept() {
    let (here, there, far) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    synced(&there);
    let b = add(&here, "b", &[]);
    synced(&here);
    let c = add(&there, "c", &[]);
    let hook = far.join("hooks/pre-receive");
    fs::create_dir_all(far.join("hooks")).expect("the hooks");
    fs::write(&hook, "#!/bin/sh\necho 'this remote is read only' >&2\nexit 1\n").expect("the hook");
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("the hook's mode");
    let sent = here.refs_of(&far);
    let why = not_synced(&there);
    assert!(why.contains("this remote is read only"), "{why}");
    assert_eq!((open_ids(&there), here.refs_of(&far)), (sorted(&[&a, &b, &c]), sent));
    fs::remove_file(&hook).expect("the hook");
    synced(&there);
    synced(&here);
    hold_the_same(&here, &there);
}

#[test]
fn ac130c_a_sync_that_died_between_two_files_goes_on() {
    let (here, there, _) = two_machines();
    let ids: Vec<String> = ["a", "b", "c", "d"].iter().map(|text| add(&here, text, &[])).collect();
    synced(&here);
    synced(&there);
    let files: Vec<String> = ids.iter().map(|id| whole(&here, id)).collect();
    says(&here, &["done", &ids[0]]);
    says(&here, &["done", &ids[1]]);
    says(&here, &["set", &ids[2], "--tag", "x"]);
    synced(&here);
    let e = add(&there, "e", &[]);
    fs::create_dir_all(there.tasks_repository().join("resolved")).expect("the folder of the finished");
    fs::remove_file(file_of(&there, "pending", &files[0])).expect("taken away");
    fs::copy(file_of(&here, "resolved", &files[0]), file_of(&there, "resolved", &files[0])).expect("put");
    fs::remove_file(file_of(&there, "pending", &files[1])).expect("taken away, and not yet put");
    fs::remove_file(file_of(&there, "pending", &files[2])).expect("taken away, and not yet put");
    synced(&there);
    synced(&here);
    hold_the_same(&here, &there);
    assert_eq!(open_ids(&here), sorted(&[&ids[2], &ids[3], &e]));
    assert_eq!(held(&here, &ids[2])["tags"], json!(["x"]));
}

#[test]
fn ac130c_a_change_another_program_left_uncommitted_is_sent_too() {
    let (here, there, _) = two_machines();
    let a = add(&here, "a", &[]);
    synced(&here);
    synced(&there);
    let file = file_of(&here, "pending", &whole(&here, &a));
    let text = fs::read_to_string(&file).expect("the task's file");
    fs::write(&file, text.replace("notes: \"\"", "notes: by hand")).expect("the change");
    says(&there, &["set", &a, "--due", "2026-12-30"]);
    synced(&there);
    synced(&here);
    synced(&there);
    hold_the_same(&here, &there);
    let task = held(&there, &a);
    assert_eq!(task["notes"], "by hand");
    assert!(task["due"].as_str().expect("a date").starts_with("2026-12-30"), "{task}");
}

#[test]
fn ac130c_the_store_s_own_sync_leaves_the_tasks_alone() {
    let there = store();
    let far = there.tasks_remote();
    let waiting = add(&there, "waiting on the remote", &[]);
    synced(&there);
    let sent = there.refs_of(&far);
    let here = Sandbox::new();
    here.initialised_store().ok();
    here.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    here.git(&["add", "-A"]).ok();
    here.git(&["commit", "-q", "--no-verify", "-m", "the store"]).ok();
    here.keep_tasks();
    here.sends_tasks_to(&far);
    here.pinax(&["sync"]).ok();
    assert_eq!((open_ids(&here), there.refs_of(&far)), (Vec::<String>::new(), sent));
    synced(&here);
    assert_eq!(open_ids(&here), [waiting]);
}
