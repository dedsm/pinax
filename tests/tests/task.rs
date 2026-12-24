use std::fs;

use pinax_spec::{Run, Sandbox, fm, golden, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T12:00:00Z";

const TAGS: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

fn prepare(s: &Sandbox) {
    let repo = s.real().join("dstask");
    s.runner("git").run(&["init", "-q", repo.to_str().expect("UTF-8")]).set_up();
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
