use pinax_spec::session_beside::{BUY, NOW, PLANNER, ROPE, machine, roped, store};
use pinax_spec::workload::project;
use pinax_spec::{HERDR_ON_PATH, Sandbox};
use serde_json::{Value, json};

const FROM_A_PAGE: &str = "/api/session?from=projects/x.md&cols=80&rows=24";

fn space_of(s: &Sandbox, address: &Value) -> Value {
    let held = s.terminals();
    let started = held.iter().find(|one| one["address"] == *address).expect("the session it started");
    started["labels"]["herdr.space"].clone()
}

#[test]
fn ac183c_ac183d_ac183e_ac183j_a_session_is_in_the_one_space_brain_whatever_run_starts_it_and_starts_without_one() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let first = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    let spaces = herdr.spaces();
    let made = &spaces[2];
    let of_it = |key: &str| made[key].as_str().map(str::to_owned);
    assert_eq!(of_it("name").as_deref(), Some("Brain"));
    assert_eq!(std::fs::canonicalize(of_it("folder").expect("a folder")).expect("a folder"), {
        std::fs::canonicalize(s.store()).expect("the store")
    });
    assert_eq!(made["active"], false, "what the window shows does not change");
    assert_eq!(space_of(&s, &first), made["id"]);
    let second = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &second), made["id"]);
    drop(web);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    let third = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &third), herdr.spaces().len()), (made["id"].clone(), 3), "no second space is made");

    let asked = herdr.asked();
    machine(&s, "labels = [\"herdr.space=sp1\"]");
    let named = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!((space_of(&s, &named), herdr.asked()), (json!("sp1"), asked.clone()), "herdr is asked nothing");
    machine(&s, "labels = []");
    drop(web);

    let other = s.herdr_at("another-herdr");
    let s = s.with_env("PINAX_HERDR", other.to_str().expect("UTF-8"));
    let web = s.serve(&[]);
    let by_variable = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_variable), s.herdr("another-herdr").spaces()[2]["id"]);
    assert_eq!(herdr.asked(), asked, "the one PATH has is not asked");
    drop(web);
    let s = s.with_env("PINAX_HERDR", "");
    let web = s.serve(&[]);
    let by_path = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
    assert_eq!(space_of(&s, &by_path), made["id"]);
    assert!(herdr.asked().len() > asked.len(), "an empty variable is none");
    drop(web);
    for missing in ["/nonexistent/herdr", "/dev/null"] {
        let web = s.serve_with(&[("PINAX_HERDR", missing)]);
        let with_none = web.asked_by(&s).post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &with_none), Value::Null, "{missing}");
    }
}

#[test]
fn ac183e_a_session_starts_with_no_space_when_herdr_never_answers() {
    let s = store().with_herdr();
    let herdr = s.herdr(HERDR_ON_PATH);
    let web = s.serve(&[]);
    let app = &mut web.asked_by(&s);
    for word in ["ls", "space.new"] {
        herdr.is_well();
        herdr.hangs_at(word);
        let started = app.post(FROM_A_PAGE, &Value::Null)["session"].clone();
        assert_eq!(space_of(&s, &started), Value::Null, "it hangs at {word}");
        assert!(herdr.asked().iter().any(|asked| asked.contains(word)), "{word}: {:?}", herdr.asked());
    }
}

#[test]
fn ac184i_a_session_starts_on_a_task_there_is_and_on_no_other() {
    let s = store();
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let start = |app: &mut pinax_spec::Asking, of: &str| {
        app.answer("POST", &format!("/api/session?from=tasks/{of}&cols=80&rows=24"), "").status
    };
    for of in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(start(&mut app, of), 404, "{of:?}");
    }
    assert!(s.terminals().is_empty());
    assert_eq!(start(&mut app, ROPE), 200);
    assert_eq!(s.terminals()[0]["labels"]["pinax.task"], ROPE);
    let on_a_page = s.session(Some("projects/x.md"), &["cat"]);
    let moves = |app: &mut pinax_spec::Asking, to: &str| {
        app.answer("POST", &format!("/api/session/page?at={on_a_page}&to=tasks/{to}"), "").status
    };
    let labels = |s: &Sandbox| {
        s.terminals().into_iter().find(|one| one["address"] == *on_a_page).expect("the session")["labels"].clone()
    };
    let was = labels(&s);
    for to in [ROPE.replace("0b-", "0c-").as_str(), "task:0000000b", "0000000b", "..", ""] {
        assert_eq!(moves(&mut app, to), 404, "{to:?}");
    }
    assert_eq!(labels(&s), was);
    assert!(!s.hc(&[], &["read", &on_a_page]).ok().stdout.contains("I am now on"));
    assert_eq!(moves(&mut app, ROPE), 200);
    assert_eq!(labels(&s)["pinax.task"], ROPE);
}

#[test]
fn ac184i_a_task_that_cannot_be_read_has_its_short_id_for_a_name_and_none_of_its_words() {
    let s = Sandbox::new().at(NOW).with_hc();
    let key = s.clone_unlocked(&[("projects/x.md", &project(PLANNER, &[]))]);
    s.tasks(&roped(BUY));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let at = format!("tasks/{ROPE}");
    let named = |app: &mut pinax_spec::Asking| {
        app.post("/api/titles", &json!({ "pages": [at] }))["titles"][&at].as_str().expect("a name").to_owned()
    };
    assert_eq!(named(&mut app), BUY);
    s.pinax(&["encrypt", "--lock"]).ok();
    assert_eq!(named(&mut app), "task:0000000b", "locked");
    s.pinax(&["encrypt", "--unlock", "--key-file", &key]).ok();
    assert_eq!(named(&mut app), BUY);
    let file = s.tasks_folder().join(format!("open/{ROPE}.toml"));
    let kept = std::fs::read(&file).expect("the task's file");
    std::fs::write(&file, "text = \n").expect("the file, broken");
    assert_eq!(named(&mut app), "task:0000000b", "broken");
    std::fs::write(&file, kept).expect("the file, as it was");
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    assert_eq!(named(&mut app), "task:0000000b", "with the tasks off");
}
