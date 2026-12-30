use std::fs;

use pinax_spec::{CRYPT_HEADER, Run, Sandbox, TASKS_BRANCH, fm, golden, review_page, series_page, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T12:00:00Z";

const TAGS: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

const NO_TAGS: &str = "[tasks]\nowed_tag = \"\"\nwaiting_tag = \"\"\n";

fn prepare(s: &Sandbox) {
    s.opted_in_store();
    s.write("pinax.toml", TAGS);
    person(s, "pat-doe", "");
    person(s, "sam-roe", "task_tag: sr\n");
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
    listed(s, &[]).iter().map(|t| shown(s, t["id"].as_str().expect("an id"))).collect()
}

#[track_caller]
fn shown(s: &Sandbox, id: &str) -> Value {
    let doc = run(s, &["show", id, "--json"]).ok().json();
    assert_eq!(doc["schema"], "pinax.task/1");
    doc["task"].clone()
}

#[track_caller]
fn held(s: &Sandbox, id: &str) -> Value {
    kept(s)
        .into_iter()
        .find(|t| t["id"].as_str().is_some_and(|u| u.starts_with(id)))
        .unwrap_or_else(|| panic!("no open task {id}"))
}

fn open_ids(s: &Sandbox) -> Vec<String> {
    let mut ids: Vec<String> = kept(s).iter().map(|t| t["id"].as_str().expect("an id")[..8].to_owned()).collect();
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
        assert_eq!((&task["tags"], &task["page"], &task["fields"]), (&json!([]), &Value::Null, &json!({})), "{text:?}");
        assert_eq!(task["notes"], Value::Null, "{text:?}");
    }
    let mut read: Vec<String> = texts(&listed(&s, &[])).iter().map(|t| (*t).to_owned()).collect();
    read.sort();
    let mut wanted: Vec<String> = given.iter().map(|t| (*t).to_owned()).collect();
    wanted.sort();
    assert_eq!(read, wanted);
}

#[test]
fn ac129a_the_flags_put_the_tags_the_page_and_the_due_date() {
    let s = store();
    let owed = add(
        &s,
        "send the audit",
        &["--owed", "--with", "pat-doe", "--page", "atlas", "--due", "2026-12-30", "--tag", "Audit", "--tag", "q1"],
    );
    let task = held(&s, &owed);
    assert_eq!(task["tags"], json!(["audit", "owed", "pat-doe", "q1"]));
    assert_eq!(task["page"]["path"], "projects/atlas.md");
    assert_eq!(task["due"], "2026-12-30");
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
fn ac197c_with_no_tag_set_a_promise_is_put_with_owed_or_waiting_and_listed() {
    for config in ["", "[quiet]\nfocus = 5\n"] {
        let s = store();
        s.write("pinax.toml", config);
        let owed = add(&s, "send the draft", &["--owed", "--with", "pat-doe"]);
        assert_eq!(held(&s, &owed)["tags"], json!(["owed", "pat-doe"]));
        let waiting = add(&s, "get the numbers", &["--waiting", "--with", "sam-roe"]);
        assert_eq!(held(&s, &waiting)["tags"], json!(["sr", "waiting"]));
        assert_eq!(texts(&listed(&s, &["--owed"])), ["send the draft"]);
        assert_eq!(texts(&listed(&s, &["--waiting"])), ["get the numbers"]);
        run(&s, &["set", &waiting, "--owed"]).ok();
        assert_eq!(held(&s, &waiting)["tags"], json!(["owed", "sr"]));
    }
}

#[test]
fn ac197c_a_tag_the_store_sets_stands_beside_the_other_s_own_value() {
    let s = store();
    s.write("pinax.toml", "[tasks]\nowed_tag = \"they-wait\"\n");
    let owed = add(&s, "send the draft", &["--owed", "--with", "pat-doe"]);
    assert_eq!(held(&s, &owed)["tags"], json!(["pat-doe", "they-wait"]));
    let waiting = add(&s, "get the numbers", &["--waiting", "--with", "pat-doe"]);
    assert_eq!(held(&s, &waiting)["tags"], json!(["pat-doe", "waiting"]));
    s.write("pinax.toml", "[tasks]\nowed_tag = \"\"\n");
    let refusal = "pinax: tasks.owed_tag is not set in pinax.toml: name the tag it puts";
    assert_eq!(refuses(&s, &["add", "x", "--owed", "--with", "pat-doe"]), refusal);
    assert_eq!(texts(&listed(&s, &["--waiting"])), ["get the numbers"]);
}

#[test]
fn ac129a_an_empty_tag_setting_is_refused_in_add_list_and_set() {
    let s = store();
    s.write("pinax.toml", NO_TAGS);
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

    let broken = store();
    let id = add(&broken, "a", &[]);
    let file = fs::read_dir(broken.tasks_folder().join("open"))
        .expect("the open tasks")
        .next()
        .expect("one")
        .expect("its file");
    fs::write(file.path(), "text = \n").expect("the task broken by hand");
    let name = format!("open/{}", file.file_name().display());
    for args in [&["list"][..], &["done", &id], &["show", &id]] {
        let said = refuses(&broken, args);
        assert!(said.starts_with(&format!("pinax: tasks unavailable: {name}: ")), "{said}");
        let store = broken.store().canonicalize().expect("the store");
        let remedy = format!("git -C {} checkout -- tasks/{name}", store.display());
        assert!(said.contains(&remedy), "{said}");
    }
    broken.git(&["checkout", "--", &format!("tasks/{name}")]).ok();
    assert_eq!(says(&broken, &["list"]), format!("task:{id}  a"));
}

#[test]
fn ac129a_a_locked_store_or_none_is_refused_as_any_page_reader() {
    let locked = Sandbox::new().at(NOW);
    locked.locked_store();
    for args in [
        &["list"][..],
        &["add", "x"],
        &["done", "abcdef12"],
        &["start", "abcdef12"],
        &["stop", "abcdef12"],
        &["reopen", "abcdef12"],
        &["show", "abcdef12"],
        &["set", "abcdef12", "--tag", "a"],
    ] {
        let said = refuses(&locked, args);
        assert!(said.starts_with("pinax: store is locked"), "{args:?}: {said}");
    }
    let none = Sandbox::new().at(NOW);
    assert!(refuses(&none, &["list"]).starts_with("pinax: "));
}

#[test]
fn ac129c_an_id_is_the_permanent_one_or_its_start_of_eight() {
    let s = store();
    let (one, two) = ("aaaaaaaa-1111-4000-8000-000000000001", "aaaaaaaa-2222-4000-8000-000000000002");
    s.tasks(&json!([task(one, 1, &[], ""), task(two, 2, &[], "")]));
    assert_eq!(refuses(&s, &["done", "bbbbbbbb"]), "pinax: no task bbbbbbbb");
    assert_eq!(refuses(&s, &["done", "aaaaaaa"]), "pinax: no task aaaaaaa");
    assert_eq!(refuses(&s, &["start", "task:aaaaaaaa"]), format!("pinax: ambiguous task task:aaaaaaaa: {one}, {two}"));
    assert_eq!(refuses(&s, &["reopen", "1"]), "pinax: no task 1");

    let real = store();
    let id = add(&real, "a task", &[]);
    let whole = held(&real, &id)["id"].as_str().expect("an id").to_owned();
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
    let s = store();
    s.tasks(&json!([
        stub_task("dddddddd-0000-4000-8000-000000000004", 3, "fourth", &["pat-doe"], "2026-12-03", &[]),
        stub_task(
            "cccccccc-0000-4000-8000-000000000003",
            4,
            "third",
            &["sr", "waiting"],
            "2026-12-03",
            &[("status", "paused")]
        ),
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
    let mut done =
        stub_task("eeeeeeee-0000-4000-8000-000000000005", 0, "finished", &["owed", "pat-doe"], "2026-12-01", &[]);
    done["status"] = json!("resolved");
    done["resolved"] = json!("2026-12-08T18:30:00+01:00");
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
    assert_eq!(
        (&first["state"], &tasks[1]["state"], &tasks[2]["state"]),
        (&json!("started"), &json!("open"), &json!("stopped"))
    );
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
    let state = |id: &str| held(&s, id)["state"].clone();
    assert_eq!(says(&s, &["stop", &a]), format!("task:{a} is not started"));
    assert_eq!(says(&s, &["start", &a]), format!("started task:{a} a"));
    assert_eq!(says(&s, &["start", &a]), format!("task:{a} is started already"));
    assert_eq!((state(&a), state(&b)), (json!("started"), json!("open")));
    assert_eq!(says(&s, &["stop", &a]), format!("stopped task:{a} a"));
    assert_eq!(says(&s, &["stop", &a]), format!("task:{a} is not started"));
    assert_eq!((state(&a), state(&b)), (json!("stopped"), json!("open")));
    assert_eq!(says(&s, &["done", &a]), format!("done task:{a} a"));
    assert_eq!(open_ids(&s), std::slice::from_ref(&b));
    assert_eq!(says(&s, &["done", &a]), format!("task:{a} is done already"));
    for args in [&["start", a.as_str()][..], &["stop", &a], &["set", &a, "--tag", "x"]] {
        assert_eq!(refuses(&s, args), format!("pinax: task:{a} is done: reopen it first"));
    }
    assert_eq!(state(&b), json!("open"));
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
    for key in ["state", "tags", "page", "due", "text", "created", "done", "fields"] {
        assert_eq!(after[key], before[key], "{key}");
    }
    assert_eq!(held(&s, &b)["tags"], json!(["later"]));
    assert_eq!(open_ids(&s), sorted(&[&a, &b]));
}

#[test]
fn ac129e_set_puts_takes_and_replaces() {
    let s = store();
    let id = add(&s, "the audit", &["--tag", "keep", "--tag", "drop"]);
    let changed = format!("changed task:{id} the audit");
    assert_eq!(
        says(
            &s,
            &[
                "set",
                &id,
                "--owed",
                "--with",
                "pat-doe",
                "--page",
                "atlas",
                "--due",
                "2026-12-30",
                "--tag",
                "new",
                "--untag",
                "drop"
            ]
        ),
        changed
    );
    let task = held(&s, &id);
    assert_eq!((&task["tags"], &task["page"]["stem"]), (&json!(["keep", "new", "owed", "pat-doe"]), &json!("atlas")));
    assert_eq!(task["due"], "2026-12-30");
    assert_eq!(says(&s, &["set", &id, "--waiting", "--with", "sam-roe"]), changed);
    assert_eq!(held(&s, &id)["tags"], json!(["keep", "new", "sr", "waiting"]));
    assert_eq!(says(&s, &["set", &id, "--owed"]), changed);
    assert_eq!(held(&s, &id)["tags"], json!(["keep", "new", "owed", "sr"]));
    assert_eq!(says(&s, &["set", &id, "--with", "none", "--page", "none", "--due", "none"]), changed);
    let task = held(&s, &id);
    assert_eq!((&task["tags"], &task["page"]), (&json!(["keep", "new", "owed"]), &Value::Null));
    assert_eq!(task["due"], Value::Null);
    assert_eq!(
        says(&s, &["set", &id, "--due", "none", "--page", "none", "--with", "none", "--untag", "absent"]),
        changed
    );
    assert_eq!(held(&s, &id)["text"], "the audit");
}

#[test]
fn ac129e_set_needs_a_flag_and_takes_no_text_without_one() {
    let s = store();
    let id = add(&s, "a", &[]);
    assert!(refuses(&s, &["set", &id]).starts_with("pinax: "));
    let other = run(&s, &["set", &id, "a new text"]);
    assert_ne!(other.code, 0);
    assert_eq!(held(&s, &id)["text"], "a");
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
fn ac129a_no_command_writes_a_file_of_the_store_that_is_no_task_s() {
    let s = store();
    let but_tasks = |s: &Sandbox| {
        let mut tree = s.tree();
        tree.retain(|path, _| !path.starts_with("tasks/"));
        tree
    };
    let before = but_tasks(&s);
    let id = add(&s, "a", &["--with", "pat-doe", "--page", "atlas"]);
    says(&s, &["list"]);
    says(&s, &["start", &id]);
    says(&s, &["stop", &id]);
    says(&s, &["set", &id, "--page", "none"]);
    says(&s, &["done", &id]);
    says(&s, &["reopen", &id]);
    assert_eq!(but_tasks(&s), before);
}

#[test]
fn ac129b_a_tag_filter_reads_capitals_as_the_tag_was_put() {
    let s = store();
    add(&s, "a", &["--tag", "\u{c9}lan"]);
    assert_eq!(texts(&listed(&s, &["--tag", "\u{c9}lan"])), ["a"]);
}

#[test]
fn ac129a_a_tag_with_capitals_is_one_tag_to_every_reader() {
    let s = store();
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "task_tag: SR\n"));
    s.write("resources/sync-sam.md", &series_page("Sync Sam", &["sam-roe"], ""));
    s.tasks(&json!([stub_task(
        "aaaaaaaa-0000-4000-8000-000000000001",
        1,
        "promised",
        &["sr", "owed"],
        "2026-12-01",
        &[]
    )]));
    let prep = s.pinax(&["meet", "sync-sam", "--prep"]).ok().stdout;
    assert!(prep.contains("promised"), "{prep}");
}

#[test]
fn ac129a_a_tag_held_in_capitals_is_read_by_meet() {
    let s = store();
    s.write("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "task_tag: SR\n"));
    s.write("resources/sync-sam.md", &series_page("Sync Sam", &["sam-roe"], ""));
    s.tasks(&json!([stub_task(
        "aaaaaaaa-0000-4000-8000-000000000001",
        1,
        "promised",
        &["SR", "owed"],
        "2026-12-01",
        &[]
    )]));
    let prep = s.pinax(&["meet", "sync-sam", "--prep"]).ok().stdout;
    assert!(prep.contains("promised"), "{prep}");
}

fn whole(s: &Sandbox, id: &str) -> String {
    held(s, id)["id"].as_str().expect("an id").to_owned()
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

#[test]
fn ac261a_each_task_is_an_encrypted_file_of_the_store_open_or_done() {
    let s = store();
    s.commit_all("store: 5 files");
    let start = head(&s);
    let a = add(&s, "Ring the notary", &["--with", "pat-doe", "--page", "atlas", "--note", "about the attic"]);
    let b = add(&s, "Buy a rope", &[]);
    let (one, two) = (whole(&s, &a), whole(&s, &b));
    let mut open = vec![format!("open/{one}.toml"), format!("open/{two}.toml")];
    open.sort();
    assert_eq!(s.committed_tasks(), open);
    assert!(s.task_file(&format!("open/{one}.toml")).contains("Ring the notary"), "plain in an open store");
    says(&s, &["start", &a]);
    says(&s, &["done", &a]);
    assert_eq!(s.committed_tasks(), [format!("done/{one}.toml"), format!("open/{two}.toml")]);
    assert!(!s.tasks_folder().join(format!("open/{one}.toml")).exists());
    let objects = s.git(&["rev-list", "--objects", &format!("{start}..HEAD")]).ok().stdout;
    let files: Vec<&str> = objects.lines().filter(|l| l.ends_with(".toml")).collect();
    assert_eq!(files.len(), 4, "{objects}");
    for line in files {
        let id = line.split(' ').next().expect("an object");
        assert!(s.object(id).starts_with(CRYPT_HEADER), "{line}");
    }
    says(&s, &["reopen", &a]);
    assert_eq!(s.committed_tasks(), open);
    let messages = s.git(&["log", "--format=%B", &format!("{start}..HEAD")]).ok().stdout.to_lowercase();
    let names = open.join("\n");
    for word in ["ring", "notary", "attic", "rope", "pat", "atlas"] {
        assert!(!messages.contains(word) && !names.contains(word), "{word}: {messages}\n{names}");
    }
    assert_ne!(s.git(&["rev-parse", "--verify", "-q", TASKS_BRANCH]).code, 0, "no branch of their own");
    assert!(!s.branch_folder().exists());
}

#[test]
fn ac261c_nothing_that_lists_the_store_s_pages_meets_a_task_and_no_command_of_tasks_writes_the_log() {
    let s = store();
    s.pinax(&["reindex"]).ok();
    s.commit_all("store: 5 files");
    let (log, index) = (fs::read(s.store().join("log.md")).ok(), s.read("index.md"));
    let id = add(&s, "Ring the notary", &["--page", "atlas"]);
    let file = whole(&s, &id);
    says(&s, &["start", &id]);
    says(&s, &["done", &id]);
    assert!(s.tasks_folder().join("done").join(format!("{file}.toml")).is_file());
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!((fs::read(s.store().join("log.md")).ok(), s.read("index.md")), (log, index));
    s.pinax(&["reindex", "--check"]).ok();
    let check = s.pinax(&["check"]);
    let said = [
        check.stdout + &check.stderr,
        s.pinax(&["q", "--json"]).ok().stdout,
        s.pinax(&["activity", "--json"]).ok().stdout,
        s.pinax(&["find", "notary", "--json"]).ok().stdout.replace("\"notary\"", ""),
    ];
    for said in said {
        assert!(!said.contains("notary") && !said.contains("tasks/") && !said.contains(".toml\""), "{said}");
    }
}

#[test]
fn ac261b_a_change_is_one_commit_of_that_task_alone_and_the_rest_of_the_store_stays_as_it_was() {
    let s = store();
    let other = "tasks/open/ffffffff-0000-4000-8000-000000000001.toml";
    s.write(other, "text = \"Theirs\"\nstate = \"open\"\n");
    s.commit_all("store: 5 files");
    s.write("projects/staged.md", &fm("Staged", "project", "active", &[], ""));
    s.git(&["add", "projects/staged.md"]).ok();
    s.write("projects/atlas.md", "half written\n");
    s.write(other, "text = \"Theirs, by hand\"\nstate = \"open\"\n");
    let of_the_store = |s: &Sandbox| {
        let asked =
            [&["symbolic-ref", "HEAD"][..], &["status", "--porcelain"], &["diff", "--cached", "--raw"], &["diff"]];
        asked.map(|args| s.git(args).ok().stdout)
    };
    let but_the_task = |s: &Sandbox, id: &str| {
        let mut tree = s.tree();
        tree.retain(|path, _| !path.contains(id));
        tree
    };
    let (tree, before) = (s.tree(), of_the_store(&s));
    let id = add(&s, "a", &[]);
    let file = whole(&s, &id);
    let (open, done) = (format!("tasks/open/{file}.toml"), format!("tasks/done/{file}.toml"));
    let changes: [(&[&str], &[&str]); 6] = [
        (&["start", &id], &[&open]),
        (&["stop", &id], &[&open]),
        (&["set", &id, "--tag", "x", "--page", "atlas"], &[&open]),
        (&["done", &id], &[&done, &open]),
        (&["reopen", &id], &[&done, &open]),
        (&["set", &id, "--note", "more"], &[&open]),
    ];
    for (args, files) in changes {
        let was = head(&s);
        says(&s, args);
        assert_eq!(s.git(&["rev-parse", "HEAD~1"]).ok().stdout.trim(), was, "{args:?}: one commit");
        let commit = s.git(&["show", "--no-renames", "--format=%B", "--name-only", "HEAD"]).ok().stdout;
        let (message, named) = commit.trim_end().split_once("\n\n").expect("a message and its files");
        assert_eq!(message, "tasks: 1 file", "{args:?}");
        assert_eq!(named.trim().lines().collect::<Vec<_>>(), files, "{args:?}");
        assert_eq!((but_the_task(&s, &file), of_the_store(&s)), (tree.clone(), before.clone()), "{args:?}");
    }
    let last = head(&s);
    assert_eq!(says(&s, &["stop", &id]), format!("task:{id} is not started"));
    assert_eq!(head(&s), last, "what changes nothing commits nothing");
}

#[test]
fn ac261b_a_task_changed_before_the_store_s_first_commit_is_a_commit_too() {
    let s = Sandbox::new().at(NOW);
    s.initialised_store().ok();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let id = add(&s, "a", &[]);
    assert_eq!(s.task_commits(), ["tasks: 1 file"]);
    assert_eq!(s.git(&["ls-files"]).ok().stdout, format!("tasks/open/{}.toml\n", whole(&s, &id)));
    assert_eq!(says(&s, &["done", &id]), format!("done task:{id} a"));
}

#[test]
fn ac261b_a_store_written_by_a_newer_pinax_takes_no_change_of_a_task() {
    let s = store();
    let id = add(&s, "a", &[]);
    s.write(".pinax-version", "99\n");
    s.commit_all("store: 6 files");
    let before = (head(&s), s.tree());
    for args in [&["add", "b"][..], &["done", &id], &["set", &id, "--tag", "x"]] {
        let said = refuses(&s, args);
        assert!(said.contains("store v99 is newer than this CLI (v24)"), "{args:?}: {said}");
    }
    assert_eq!((head(&s), s.tree()), before);
}

#[test]
fn ac156c_a_change_that_cannot_be_committed_changes_nothing_and_says_why() {
    let s = store();
    let id = add(&s, "a", &[]);
    let status = |s: &Sandbox| s.git(&["status", "--porcelain", "-uall"]).ok().stdout;
    let before = (s.tree(), head(&s), status(&s));
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    let changes: [&[&str]; 4] = [&["add", "b"], &["start", &id], &["done", &id], &["set", &id, "--text", "c"]];
    for args in changes {
        let said = refuses(&s, args);
        assert!(said.contains("gpg"), "{args:?}: {said}");
        assert!(said.ends_with("Put that right, then try again."), "{args:?}: {said}");
        assert_eq!((s.tree(), head(&s), status(&s)), before, "{args:?}");
    }
    s.git(&["config", "commit.gpgsign", "false"]).ok();
    assert_eq!(says(&s, &["done", &id]), format!("done task:{id} a"));
}

#[test]
fn ac156c_a_first_task_that_cannot_be_committed_leaves_nothing_behind() {
    let s = store();
    s.git(&["config", "commit.gpgsign", "true"]).ok();
    s.git(&["config", "gpg.program", "/nonexistent/gpg"]).ok();
    let said = refuses(&s, &["add", "a"]);
    assert!(said.contains("gpg") && said.ends_with("Put that right, then try again."), "{said}");
    assert!(!s.tasks_folder().exists());
}

#[test]
fn ac156c_git_s_lock_taken_says_to_run_it_again() {
    let s = store();
    let id = add(&s, "a", &[]);
    let lock = s.store().join(".git/index.lock");
    fs::write(&lock, "").expect("the lock taken");
    let said = refuses(&s, &["done", &id]);
    assert!(said.contains("index.lock") && said.contains("try again"), "{said}");
    assert_eq!(open_ids(&s), std::slice::from_ref(&id));
    fs::remove_file(&lock).expect("the lock given back");
    assert_eq!(says(&s, &["done", &id]), format!("done task:{id} a"));
}

const EVERY: [&[&str]; 8] = [
    &["list"],
    &["add", "x"],
    &["done", "aaaaaaaa"],
    &["start", "aaaaaaaa"],
    &["stop", "aaaaaaaa"],
    &["reopen", "aaaaaaaa"],
    &["show", "aaaaaaaa"],
    &["set", "aaaaaaaa", "--tag", "a"],
];

#[test]
fn ac261d_until_they_are_moved_what_reads_or_changes_tasks_says_so_names_the_sync_and_changes_nothing() {
    for has_tasks in [true, false] {
        let s = store();
        if has_tasks {
            let ring = "text = \"Ring the notary\"\nstate = \"open\"\ntags = [\"owed\", \"pat-doe\"]\n";
            s.keeps_on_the_branch(&[("open/aaaaaaaa-0000-4000-8000-000000000001.toml", Some(ring))]);
        }
        s.is_of_23();
        s.commit_all("store: 5 files");
        let refs = |s: &Sandbox| s.git(&["for-each-ref"]).ok().stdout;
        let before = (s.tree(), refs(&s));
        let waits = |said: &str| said.contains("tasks unavailable: ") && said.contains("wait to be moved");
        for args in EVERY {
            let said = refuses(&s, args);
            assert!(waits(&said) && said.contains("`pinax sync`"), "{has_tasks} {args:?}: {said}");
        }
        let day = s.pinax(&["day", "--json"]).ok().json();
        assert_eq!(day["sources"]["tasks"]["state"], "unavailable", "{day}");
        let detail = day["sources"]["tasks"]["detail"].as_str().expect("a detail");
        assert!(detail.contains("wait to be moved") && detail.contains("pinax sync"), "{detail}");
        let health = s.pinax(&["health", "--no-fetch"]).stdout;
        assert!(waits(&health) && health.contains("pinax sync"), "{health}");
        assert_eq!((s.tree(), refs(&s)), before, "{has_tasks}");
        let run = s.pinax(&["mv", "pat-doe", "resources/pat-roe"]).ok();
        assert!(run.stderr.contains("tasks tagged +pat-doe could not be read"), "{}", run.stderr);
        assert!(run.stderr.contains("pinax sync"), "{}", run.stderr);
        assert_eq!(refs(&s), before.1, "{has_tasks}");
    }
}

#[test]
fn ac156d_what_a_task_says_is_changed_by_the_rules_add_has() {
    let s = store();
    let id = add(&s, "a", &["--tag", "x"]);
    assert_eq!(says(&s, &["set", &id, "--text", " +5 seats, P1 "]), format!("changed task:{id}  +5 seats, P1 "));
    let task = held(&s, &id);
    assert_eq!((&task["text"], &task["tags"]), (&json!(" +5 seats, P1 "), &json!(["x"])));
    for text in ["", "   ", "one\ntwo", "one\rtwo"] {
        let said = refuses(&s, &["set", &id, "--text", text]);
        assert_eq!(said, refuses(&s, &["add", "--", text]), "{text:?}");
    }
    assert_eq!(held(&s, &id), task);
}

#[test]
fn ac156d_notes_are_written_replaced_and_taken_away() {
    let s = store();
    let id = add(&s, "a", &["--note", "first line\n\nthird \"line\" \\ '''\n"]);
    assert_eq!(held(&s, &id)["notes"], "first line\n\nthird \"line\" \\ '''\n");
    assert_eq!(says(&s, &["set", &id, "--note", "other"]), format!("changed task:{id} a"));
    assert_eq!(held(&s, &id)["notes"], "other");
    says(&s, &["set", &id, "--note", ""]);
    assert_eq!(held(&s, &id)["notes"], Value::Null);
    assert!(!s.task_file(&format!("open/{}.toml", whole(&s, &id))).contains("notes"));
}

#[test]
fn ac156d_show_prints_a_task_whole() {
    let s = store();
    let id =
        add(&s, "a", &["--owed", "--with", "pat-doe", "--due", "2026-12-30", "--page", "atlas", "--note", "one\ntwo"]);
    let line = says(&s, &["list"]);
    assert_eq!(says(&s, &["show", &id]), format!("{line}\nopen\ncreated 2026-12-09\n\none\ntwo"));
    says(&s, &["set", &id, "--note", ""]);
    says(&s, &["start", &id]);
    assert_eq!(says(&s, &["show", &format!("task:{id}")]), format!("{line}\nstarted\ncreated 2026-12-09"));
    says(&s, &["stop", &id]);
    assert_eq!(says(&s, &["show", &id]), format!("{line}\nstopped\ncreated 2026-12-09"));
    let s = s.at("2026-12-11T12:00:00Z");
    says(&s, &["done", &id]);
    assert_eq!(says(&s, &["show", &id]), format!("{line}\ndone 2026-12-11\ncreated 2026-12-09"));
    assert_eq!(refuses(&s, &["show", "ffffffff"]), "pinax: no task ffffffff");
}

#[test]
fn ac156d_the_document_of_one_task_is_pinax_task_1() {
    let s = listing();
    let of_the_list = listed(&s, &[])[0].clone();
    let one = shown(&s, "aaaaaaaa");
    for (key, value) in of_the_list.as_object().expect("a task") {
        assert_eq!(&one[key], value, "{key}");
    }
    assert_eq!((&one["done"], &one["notes"]), (&Value::Null, &Value::Null));
    assert_eq!(one["fields"], json!({"priority": "P2"}));
    let done = shown(&s, "eeeeeeee");
    assert_eq!((&done["state"], &done["done"]), (&json!("done"), &json!("2026-12-08")));
    let run = run(&s, &["show", "aaaaaaaa", "--json"]).ok();
    let store = fs::canonicalize(s.store()).expect("the store exists").to_str().expect("UTF-8").to_owned();
    golden("task", &run.stdout.replace(&store, "<store>").replace("2026-12-09T12:00:00+00:00", "<generated_at>"));
}

#[test]
fn ac156d_no_other_output_says_a_task_has_notes() {
    let s = store();
    s.write("resources/sync-sam.md", &series_page("Sync Sam", &["sam-roe"], ""));
    s.write("resources/review-example.md", &review_page("2026-12-30", "planned", None, "2026-12-03", "\n## Notes\n"));
    add(&s, "a", &["--owed", "--with", "sam-roe", "--page", "atlas", "--due", "2026-12-01"]);
    let said = |s: &Sandbox| {
        [
            &["task", "list"][..],
            &["task", "list", "--json"],
            &["day", "--json"],
            &["day"],
            &["review", "--json"],
            &["review"],
            &["health", "--json"],
            &["health"],
            &["day", "--full"],
            &["meet", "sync-sam", "--prep"],
            &["meet", "sync-sam", "--prep", "--json"],
            &["perf", "review-example"],
            &["perf", "review-example", "--json"],
        ]
        .map(|args| {
            let run = s.pinax(args);
            assert!(!run.stdout.is_empty(), "{args:?}: {}", run.stderr);
            run.stdout
        })
    };
    let shown = |s: &Sandbox| {
        let web = s.serve(&[]);
        let mut app = web.asked_by(s);
        let pages =
            ["resources/sam-roe.md", "projects/atlas.md", "resources/sync-sam.md", "resources/review-example.md"];
        let asked = ["/api/day", "/api/side"].map(str::to_owned).into_iter();
        let asked = asked.chain(pages.map(|page| format!("/api/page?path={page}")));
        asked.map(|at| (app.get(&at).to_string(), at)).collect::<Vec<_>>()
    };
    let before = (said(&s), shown(&s));
    let id = open_ids(&s).remove(0);
    says(&s, &["set", &id, "--note", "Zanzibar"]);
    assert_eq!((said(&s), shown(&s)), before);
}

#[test]
fn ac156e_reopen_puts_a_task_back_as_started_or_stopped_as_it_was() {
    let s = store();
    let id = add(&s, "a", &[]);
    for (verb, state) in [("start", "started"), ("stop", "stopped")] {
        says(&s, &[verb, &id]);
        says(&s, &["done", &id]);
        assert_eq!(shown(&s, &id)["state"], "done");
        assert_eq!(says(&s, &["reopen", &id]), format!("reopened task:{id} a"));
        let task = held(&s, &id);
        assert_eq!((&task["state"], &task["done"]), (&json!(state), &Value::Null));
    }
    says(&s, &["done", &id]);
    let uuid = shown(&s, &id)["id"].as_str().expect("an id").to_owned();
    s.notes_by_hand(&uuid);
    assert_eq!(says(&s, &["reopen", &id]), format!("reopened task:{id} a"), "no finished task is refused");
    assert_eq!(held(&s, &id)["notes"], "by hand");
}

#[test]
fn ac156g_a_store_that_is_not_encrypted_has_no_task_and_takes_none() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.git_init();
    assert_eq!(says(&s, &["list"]), "no open tasks");
    let said = refuses(&s, &["add", "a"]);
    assert_eq!(said, refuses(&s, &["set", "abcdef12", "--tag", "x"]));
    assert!(said.starts_with("pinax: this store is not encrypted"), "{said}");
    assert!(!s.tasks_folder().exists());
}

#[test]
fn ac156j_sync_is_no_command() {
    let s = store();
    let gone = run(&s, &["sync"]).code(2);
    assert_eq!(gone.stderr.replace("sync", "nonesuch"), run(&s, &["nonesuch"]).code(2).stderr);
}

#[test]
fn ac182a_import_is_no_command_and_no_help_speaks_of_it() {
    let s = store();
    let from = s.root().join("old-tasks");
    fs::create_dir_all(from.join("pending")).expect("a folder of tasks");
    let from = from.to_str().expect("UTF-8");
    let gone = run(&s, &["import", from]).code(2);
    assert_eq!(gone.stderr.replace("import", "nonesuch"), run(&s, &["nonesuch", from]).code(2).stderr);
    for args in [&["--help"][..], &["task", "--help"], &["task", "show", "--help"]] {
        let help = s.pinax(args).ok().stdout.to_lowercase();
        assert!(!help.contains("import") && !help.contains("dstask"), "{args:?}: {help}");
    }
}

#[test]
fn ac131d_an_old_reference_names_its_task_to_every_task_command() {
    let s = Sandbox::new();
    s.clean_store();
    let id = s.keeps_task("send the audit", &[], "2026-12-01");
    let (old, new) = (format!("dstask:{}", &id[..8]), format!("task:{}", &id[..8]));
    for args in [&["show"][..], &["start"], &["stop"], &["set", "--tag", "x"], &["done"], &["reopen"]] {
        let run = s.pinax(&[&["task", args[0], &old], &args[1..]].concat()).ok();
        assert!(run.stdout.contains(&format!("{new} ")) && !run.stdout.contains(&old), "{args:?}: {}", run.stdout);
    }
}
