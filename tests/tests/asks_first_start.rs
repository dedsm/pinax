use pinax_spec::closed::{an_origin_with_a_password, locked_with_a_password};
use pinax_spec::first_start::{ANTIGRAVITY, CLAUDE, is_marked_by, manifest};
use pinax_spec::typed::{OFFERED, PASSWORD};
use pinax_spec::{Asking, Sandbox, Serving, reminders_files};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;

const CONNECT: &str = "/api/start/connect";

const STANDS: &str = "/api/start/connections";

#[test]
fn ac238e_a_copy_of_the_key_is_never_saved_inside_the_store_it_opens() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let made = asking.post("/api/start/make", &json!({"place": s.store(), "who": null, "opens": "file"}));
    assert!(made["made"]["place"].is_string(), "{made}");
    fs::create_dir(s.store().join(".git-crypt")).expect("the folder a GPG key would make");
    let mut copied = |to| asking.post("/api/start/copy", &json!({"to": to, "replaces": false}));
    for place in [".git-crypt", "", ".git-crypt/mine.key", "people/../pinax.key", ".git/pinax.key"] {
        let said = copied(s.store().join(place));
        assert!(said["unwritten"].as_str().is_some_and(|why| why.contains("is inside your brain")), "{place}: {said}");
    }
    let changed = s.git(&["status", "--porcelain", "--ignored"]).ok().stdout;
    assert_eq!(changed, "", "nothing was written there");
    assert!(!s.store().join(".git/pinax.key").exists());
    let said = copied(s.home());
    assert_eq!(said["whole"]["at"], "~/pinax.key", "{said}");
}

fn with_both_agents() -> Sandbox {
    let s = Sandbox::with_nothing_yet().with_timers();
    s.home_dir(".gemini");
    s
}

#[track_caller]
fn makes_it(s: &Sandbox, web: &Serving<'_>) -> Asking {
    let mut asking = web.asked_by(s);
    let made = asking.post("/api/start/make", &json!({"place": s.store(), "who": null, "opens": "file"}));
    assert!(made["made"]["place"].is_string(), "{made}");
    asking
}

#[track_caller]
fn brings_it(s: &Sandbox, web: &Serving<'_>) -> Asking {
    let mut asking = web.asked_by(s);
    let from = s.root().join("origin");
    let begun = asking.post("/api/start/bring", &json!({"address": from, "place": s.store()}));
    assert!(begun["settled"].is_string(), "{begun}");
    let came = (0..100).map(|_| asking.get("/api/start/brought")).find(|came| !came.is_null()).expect("it came");
    assert!(came["here"]["place"].is_string(), "{came}");
    asking
}

fn ticks(agents: bool, reminders: bool) -> Value {
    json!({"agents": agents, "reminders": reminders})
}

fn stand(said: &Value) -> (Vec<(&str, &Value)>, &Value) {
    let agents = said["agents"].as_array().expect("the agents").iter();
    (agents.map(|agent| (agent["name"].as_str().expect("a name"), &agent["stands"])).collect(), &said["reminders"])
}

#[track_caller]
fn stands(said: &Value, agents: &[(&str, &str)], reminders: &str) {
    let wanted: Vec<_> = agents.iter().map(|(name, stands)| (*name, json!(stands))).collect();
    let (held, of_the_reminders) = stand(said);
    let held: Vec<_> = held.into_iter().map(|(name, stands)| (name, stands.clone())).collect();
    assert_eq!((held, of_the_reminders), (wanted, &json!(reminders)), "{said}");
}

fn there(s: &Sandbox) -> (bool, bool, Vec<bool>, bool) {
    let is_file = |folder: &str| s.home().join(folder).exists();
    let units = reminders_files(s).iter().map(|file| file.exists()).collect();
    (is_file(CLAUDE), is_file(ANTIGRAVITY), units, s.timers().running().is_some())
}

fn all_or_none(s: &Sandbox, agents: bool, reminders: bool) -> (bool, bool, Vec<bool>, bool) {
    (agents, agents, vec![reminders; reminders_files(s).len()], reminders)
}

#[track_caller]
fn setup_has_nothing_to_change(s: &Sandbox) {
    let (files, running) = (s.files_of_home(), s.timers().running());
    let run = s.pinax(&["setup", "--yes"]).ok();
    assert_eq!(run.stdout.matches("nothing to change").count(), 3, "both agents and the reminders: {}", run.stdout);
    assert_eq!((s.files_of_home(), s.timers().running()), (files, running), "the same files and the same timer");
}

#[test]
fn ac267a_what_is_ticked_is_connected_as_pinax_setup_does_it_and_what_is_not_is_left() {
    for (agents, reminders) in [(true, true), (true, false), (false, true), (false, false)] {
        let s = with_both_agents();
        let web = s.serve(&[]);
        let mut asking = makes_it(&s, &web);
        let before = s.files_of_home();
        stands(&asking.get(STANDS), &[("Claude Code", "offered"), ("Antigravity", "offered")], "offered");
        assert_eq!(s.files_of_home(), before, "to look writes nothing");

        let said = asking.post(CONNECT, &ticks(agents, reminders));
        let became = |is_ticked| if is_ticked { "connected" } else { "offered" };
        stands(&said, &[("Claude Code", became(agents)), ("Antigravity", became(agents))], became(reminders));
        assert_eq!(there(&s), all_or_none(&s, agents, reminders), "agents {agents}, reminders {reminders}");
        assert_eq!(asking.get(STANDS), said, "looked at again, it stands as it was said to");
        if agents && reminders {
            setup_has_nothing_to_change(&s);
        }
        if !agents && !reminders {
            assert_eq!(s.files_of_home(), before);
        }
    }
}

#[test]
fn ac267a_ac267f_a_store_brought_here_is_connected_once_it_is_open_and_not_before() {
    let s = an_origin_with_a_password().with_timers();
    s.home_dir(".gemini");
    let web = s.serve(&[]);
    let mut asking = brings_it(&s, &web);
    let before = s.files_of_home();
    is_refused(&mut asking);
    let wrong = asking.post("/api/start/open", &json!({"password": "ten herons"}));
    assert_eq!(wrong, json!("wrong"));
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "nothing is written");

    let opened = asking.post("/api/start/open", &json!({"password": PASSWORD}));
    assert!(opened["opened"]["place"].is_string(), "{opened}");
    stands(&asking.get(STANDS), &[("Claude Code", "offered"), ("Antigravity", "offered")], "offered");
    let said = asking.post(CONNECT, &ticks(true, true));
    stands(&said, &[("Claude Code", "connected"), ("Antigravity", "connected")], "connected");
    setup_has_nothing_to_change(&s);
}

#[test]
fn ac267b_antigravity_is_beside_claude_code_only_where_its_folder_is() {
    let s = Sandbox::with_nothing_yet().with_timers();
    let web = s.serve(&[]);
    let mut asking = makes_it(&s, &web);
    stands(&asking.get(STANDS), &[("Claude Code", "offered")], "offered");
    stands(&asking.post(CONNECT, &ticks(true, false)), &[("Claude Code", "connected")], "offered");
    assert!(!s.home().join(".gemini").exists());
}

type Case = (&'static str, fn(&Sandbox), [&'static str; 3]);

#[test]
fn ac267c_ac267e_what_this_pinax_or_home_manager_wrote_is_connected_and_what_another_wrote_is_neither() {
    let cases: [Case; 8] = [
        ("this Pinax", |_| {}, ["connected", "connected", "connected"]),
        (
            "Home Manager",
            |s| {
                let files = [manifest(s, CLAUDE), manifest(s, ANTIGRAVITY)].into_iter().chain(reminders_files(s));
                files.for_each(|file| is_marked_by(&file, "Home Manager"));
            },
            ["connected", "connected", "connected"],
        ),
        (
            "somebody else",
            |s| {
                let files = [manifest(s, CLAUDE), manifest(s, ANTIGRAVITY)].into_iter().chain(reminders_files(s));
                files.for_each(|file| is_marked_by(&file, "another"));
            },
            ["left", "left", "left"],
        ),
        (
            "somebody else, one of the agents",
            |s| is_marked_by(&manifest(s, CLAUDE), "another"),
            ["left", "connected", "connected"],
        ),
        (
            "somebody else, beside an agent that is not there",
            |s| {
                is_marked_by(&manifest(s, CLAUDE), "another");
                fs::remove_dir_all(s.home().join(ANTIGRAVITY)).expect("its folder taken away");
            },
            ["left", "offered", "connected"],
        ),
        (
            "Home Manager, beside a timer that is not there",
            |s| {
                is_marked_by(&manifest(s, CLAUDE), "Home Manager");
                s.timers().is_stopped_by_hand();
                reminders_files(s).iter().for_each(|file| fs::remove_file(file).expect("a file of the timer's"));
            },
            ["connected", "connected", "offered"],
        ),
        (
            "another Pinax, one of the agents",
            |s| fs::write(s.home().join(CLAUDE).join("SKILL.md"), "of an older one").expect("an older skill"),
            ["offered", "connected", "connected"],
        ),
        ("a timer that was stopped", |s| s.timers().is_stopped_by_hand(), ["connected", "connected", "offered"]),
    ];
    for (who, plant, [claude, antigravity, reminders]) in cases {
        let s = with_both_agents();
        s.pinax(&["setup", "--yes"]).ok();
        plant(&s);
        let web = s.serve(&[]);
        let mut asking = makes_it(&s, &web);
        let said = asking.get(STANDS);
        assert_eq!(
            stand(&said),
            (vec![("Claude Code", &json!(claude)), ("Antigravity", &json!(antigravity))], &json!(reminders)),
            "{who}"
        );
        let before = (s.files_of_home(), s.timers().running());
        let now = asking.post(CONNECT, &ticks(true, true));
        let done = |stood| if stood == "offered" { "connected" } else { stood };
        stands(&now, &[("Claude Code", done(claude)), ("Antigravity", done(antigravity))], done(reminders));
        let after = (s.files_of_home(), s.timers().running());
        let of = |files: &BTreeMap<String, (u32, Vec<u8>)>, folder: &str| {
            files.iter().filter(|(path, _)| path.starts_with(folder)).map(|(_, held)| held.clone()).collect::<Vec<_>>()
        };
        for (folder, stood) in [(CLAUDE, claude), (ANTIGRAVITY, antigravity)] {
            assert_eq!(of(&before.0, folder) == of(&after.0, folder), stood != "offered", "{who}: {folder}");
        }
        assert_eq!(before.1 == after.1, reminders != "offered", "{who}: the timer");
        assert_eq!(asking.get(STANDS), now, "{who}: looked at again, what was offered is in place");
    }
}

#[test]
fn ac267c_a_timer_no_system_would_run_is_not_offered_and_does_not_count() {
    let s = with_both_agents();
    s.timers().is_silent();
    let web = s.serve(&[]);
    let mut asking = makes_it(&s, &web);
    stands(&asking.get(STANDS), &[("Claude Code", "offered"), ("Antigravity", "offered")], "left");
}

#[track_caller]
fn why(stands: &Value) -> &str {
    stands["failed"].as_str().unwrap_or_else(|| panic!("it did not fail: {stands}"))
}

#[test]
fn ac267d_a_part_that_fails_says_why_as_pinax_setup_does_and_the_rest_is_done() {
    let s = with_both_agents();
    let in_the_way = s.home().join(".claude/skills");
    s.home_dir(".claude");
    fs::write(&in_the_way, "not a folder").expect("a file in the way");
    s.timers().refuses();
    let web = s.serve(&[]);
    let mut asking = makes_it(&s, &web);

    let said = asking.post(CONNECT, &ticks(true, true));
    let (agents, reminders) = stand(&said);
    assert_eq!(agents[1], ("Antigravity", &json!("connected")), "{said}");
    let of_setup = s.pinax(&["setup", "--yes"]).code(1).stderr;
    for (part, why) in [("Claude Code: ", why(agents[0].1)), ("reminders: ", why(reminders))] {
        let mut lines = of_setup.lines().filter(|line| line.contains(part));
        assert!(lines.any(|line| line.ends_with(&format!("left out: {why}"))), "{part}{why}: {of_setup}");
    }
    assert!(why(reminders).starts_with("the timer did not start ("), "{said}");
    assert_eq!(fs::read_to_string(&in_the_way).expect("the file"), "not a folder");

    s.timers().is_silent();
    let said = asking.post(CONNECT, &ticks(false, true));
    assert!(why(&said["reminders"]).contains("does not answer"), "gone silent since it was offered: {said}");

    s.timers().is_well();
    fs::remove_file(&in_the_way).expect("the file taken away");
    let said = asking.post(CONNECT, &ticks(true, true));
    stands(&said, &[("Claude Code", "connected"), ("Antigravity", "connected")], "connected");
    setup_has_nothing_to_change(&s);
}

#[test]
fn ac267a_the_brain_the_reminders_are_of_is_named_when_a_variable_names_another() {
    let named_by_a_variable = with_both_agents();
    let noted = with_both_agents().without("PINAX_DIR").without("PINAX_NOW");
    let by_a_link = with_both_agents().without("PINAX_NOW");
    std::os::unix::fs::symlink(by_a_link.store(), by_a_link.default_store()).expect("a link to where it will be");
    for (s, reminds_of) in [(named_by_a_variable, json!("~/pinax")), (noted, Value::Null), (by_a_link, Value::Null)] {
        let web = s.serve(&[]);
        let mut asking = makes_it(&s, &web);
        assert_eq!(asking.get(STANDS)["reminds_of"], reminds_of);
        assert_eq!(asking.post(CONNECT, &ticks(false, true))["reminds_of"], reminds_of);
        let is_by_its_default = s.default_store().exists() || reminds_of.is_string();
        let store = if is_by_its_default { "~/pinax".to_owned() } else { s.store().display().to_string() };
        fs::remove_file(&reminders_files(&s)[0]).expect("a file of the timer's");
        let look = s.pinax(&["setup"]).code(2).stdout;
        assert!(look.contains(&format!("a reminder of the store in {store} is due")), "as pinax setup says: {look}");
    }
}

#[track_caller]
fn is_refused(asking: &mut Asking) {
    assert_eq!(asking.answer("GET", STANDS, "").status, 404);
    assert_eq!(asking.answer("POST", CONNECT, &ticks(true, true).to_string()).status, 404);
}

#[test]
fn ac267f_only_the_run_that_made_the_store_connects_and_any_other_is_refused_and_writes_nothing() {
    let s = with_both_agents();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!(s.files_of_home(), before, "with no store yet");
    s.typing(&["init", "--password"], &[(OFFERED, "")]).ok();
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "one that another program made meanwhile");
    drop(web);
    let s = with_both_agents();

    let web = s.serve(&[]);
    let mut asking = makes_it(&s, &web);
    asking.get(STANDS);
    assert_eq!(asking.answer("POST", CONNECT, "{\"agents\": true}").status, 400, "half an answer is none");
    drop(web);

    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "a run that began with the store");

    let s = locked_with_a_password().with_timers();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let opened = asking.post("/api/start/open", &json!({"password": PASSWORD}));
    assert!(opened["opened"]["place"].is_string(), "{opened}");
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "a store that was here, and locked");
}
