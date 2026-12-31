use pinax_spec::closed::{an_origin_with_a_key_file, an_origin_with_a_password, locked_with_a_password};
use pinax_spec::first_start::{ANTIGRAVITY, CLAUDE, LeavesOneTalking, ROBIN, is_marked_by, manifest};
use pinax_spec::typed::PASSWORD;
use pinax_spec::{Asking, Does, First, Part, Sandbox, Serving, Stands, reminders_files};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::time::Duration;

const CONNECT: &str = "/api/start/connect";

const STANDS: &str = "/api/start/connections";

#[test]
fn ac238e_a_copy_of_the_key_is_never_saved_inside_the_store_it_opens() {
    let s = Sandbox::with_nothing_yet();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let made = asking.post("/api/start/make", &json!({"place": s.store(), "opens": "file"}));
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
    let made = asking.post("/api/start/make", &json!({"place": s.store(), "opens": "file"}));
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
            ["configured", "configured", "configured"],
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
            ["configured", "connected", "offered"],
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
fn ac267f_ac268f_it_is_answered_in_any_run_with_a_store_that_is_there_and_open_and_in_no_other() {
    let s = with_both_agents();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "with no store yet");
    drop(web);

    let web = s.serve(&[]);
    let mut asking = makes_it(&s, &web);
    asking.get(STANDS);
    assert_eq!(asking.answer("POST", CONNECT, "{\"agents\": true}").status, 400, "half an answer is none");
    drop(web);

    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    stands(&asking.get(STANDS), &[("Claude Code", "offered"), ("Antigravity", "offered")], "offered");
    let said = asking.post(CONNECT, &ticks(true, true));
    stands(&said, &[("Claude Code", "connected"), ("Antigravity", "connected")], "connected");
    setup_has_nothing_to_change(&s);

    let s = locked_with_a_password().with_timers();
    let web = s.serve(&[]);
    let mut asking = web.asked_by(&s);
    let before = s.files_of_home();
    is_refused(&mut asking);
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None), "a store that is locked");
    let opened = asking.post("/api/start/open", &json!({"password": PASSWORD}));
    assert!(opened["opened"]["place"].is_string(), "{opened}");
    stands(&asking.post(CONNECT, &ticks(true, true)), &[("Claude Code", "connected")], "connected");
}

const NAME: &str = "user.name";

const ADDRESS: &str = "user.email";

#[track_caller]
fn holds_what_was_missing(s: &Sandbox, said: &Value, given: &[(&str, &str)], who: (&str, &str)) {
    let named = if given.is_empty() { Value::Null } else { json!({"name": who.0, "address": who.1}) };
    assert_eq!(said["named"], named, "{given:?}: {said}");
    for key in [NAME, ADDRESS] {
        let kept = s.git(&["config", "--local", "--get", key]);
        let wanted = given.iter().find(|(of, _)| *of == key).map(|(_, value)| *value).unwrap_or_default();
        assert_eq!(kept.stdout.trim(), wanted, "{key}, in the store's own settings");
    }
    let carries = s.git(&["var", "GIT_COMMITTER_IDENT"]).ok().stdout;
    assert!(carries.starts_with(&format!("{} <{}> ", who.0, who.1)), "{given:?}: {carries}");
}

type Has = (Option<&'static str>, Option<&'static str>);

const HAS: [Has; 4] = [
    (None, None),
    (Some("Ines Carvalho"), None),
    (None, Some("ines@example.org")),
    (Some("Ines Carvalho"), Some("ines@example.org")),
];

#[track_caller]
fn has(s: &Sandbox, (name, address): Has) -> (String, String, Vec<(&'static str, String)>) {
    s.forgets_who_commits(&[NAME, ADDRESS]);
    let given_address = format!("{}@localhost", s.login());
    for (key, value) in [(NAME, name), (ADDRESS, address)] {
        if let Some(value) = value {
            s.git_in(s.root(), &["config", "--global", key, value]).ok();
        }
    }
    let mut given = Vec::new();
    if name.is_none() {
        given.push((NAME, ROBIN.to_owned()));
    }
    if address.is_none() {
        given.push((ADDRESS, given_address.clone()));
    }
    let or = |had: Option<&str>, made: String| had.map_or(made, str::to_owned);
    (or(name, ROBIN.to_owned()), or(address, given_address), given)
}

#[test]
fn ac271e_a_store_made_or_brought_here_gets_the_name_and_the_address_git_lacks_and_what_git_has_stays() {
    for had in HAS {
        for is_brought in [false, true] {
            let s = if is_brought { an_origin_with_a_password() } else { Sandbox::with_nothing_yet() };
            let (name, address, given) = has(&s, had);
            let given: Vec<(&str, &str)> = given.iter().map(|(key, value)| (*key, value.as_str())).collect();
            let of_git = fs::read(s.root().join("gitconfig")).expect("git's settings");
            let web = s.serve_with(&[("PATH", &s.path_with_an_account(true))]);
            let said = if is_brought {
                brings_it(&s, &web).post("/api/start/open", &json!({"password": PASSWORD}))["opened"].clone()
            } else {
                let made = json!({"place": s.store(), "opens": "file"});
                web.asked_by(&s).post("/api/start/make", &made)["made"].clone()
            };
            assert!(said["place"].is_string(), "{had:?}, brought {is_brought}: {said}");
            holds_what_was_missing(&s, &said, &given, (&name, &address));
            assert_eq!(fs::read(s.root().join("gitconfig")).expect("git's settings"), of_git, "git's own stay");
            if !is_brought {
                let who = s.git(&["log", "--format=%an <%ae>, %cn <%ce>"]).ok().stdout;
                assert_eq!(who.trim(), format!("{name} <{address}>, {name} <{address}>"), "its first commit");
            }
        }
    }
}

#[test]
fn ac271e_an_account_with_no_name_gives_its_login() {
    let s = Sandbox::with_nothing_yet();
    s.forgets_who_commits(&[NAME, ADDRESS]);
    let path = s.path_with_an_account(false);
    let web = s.serve_with(&[("PATH", &path)]);
    let made = web.asked_by(&s).post("/api/start/make", &json!({"place": s.store(), "opens": "file"}));
    let (login, address) = (s.login(), format!("{}@localhost", s.login()));
    let given = [(NAME, login.as_str()), (ADDRESS, address.as_str())];
    holds_what_was_missing(&s, &made["made"], &given, (&login, &address));
}

#[test]
fn ac271e_the_name_is_told_once_and_a_store_opened_again_says_nothing_of_it() {
    let s = an_origin_with_a_password();
    s.forgets_who_commits(&[NAME, ADDRESS]);
    let web = s.serve(&[]);
    let mut asking = brings_it(&s, &web);
    let opens = |asking: &mut Asking| asking.post("/api/start/open", &json!({"password": PASSWORD}))["opened"].clone();
    let first = opens(&mut asking);
    assert!(first["named"]["name"].is_string(), "{first}");
    s.pinax(&["encrypt", "--lock"]).ok();
    let again = opens(&mut asking);
    assert!(again["place"].is_string() && again["named"].is_null(), "{again}");
}

#[test]
fn ac271e_a_store_brought_here_has_its_name_before_it_is_opened_and_a_key_file_s_opening_tells_it() {
    let (s, key) = an_origin_with_a_key_file();
    let (name, address, given) = has(&s, (None, None));
    let given: Vec<(&str, &str)> = given.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let web = s.serve_with(&[("PATH", &s.path_with_an_account(true)), ("GIT_AUTHOR_NAME", "Of This Shell")]);
    let mut asking = brings_it(&s, &web);
    let kept = s.git(&["config", "--local", "--get", NAME]).ok().stdout;
    assert_eq!(kept.trim(), ROBIN, "one that is unlocked in a terminal has it too");
    let bytes = fs::read(&key).expect("the key file");
    let opened = asking.post("/api/start/open", &json!({"file": bytes}))["opened"].clone();
    assert!(opened["place"].is_string(), "{opened}");
    holds_what_was_missing(&s, &opened, &given, (&name, &address));
}

#[test]
fn ac271e_a_name_git_has_for_the_folder_of_the_store_alone_is_one_it_has() {
    let s = Sandbox::with_nothing_yet();
    s.forgets_who_commits(&[NAME, ADDRESS]);
    let of_it = s.root().join("of-the-store");
    fs::write(&of_it, "[user]\n\tname = Ines Carvalho\n\temail = ines@example.org\n").expect("settings");
    let above = fs::canonicalize(s.store().parent().expect("a folder above it")).expect("its folder");
    let folder = above.join(s.store().file_name().expect("its name"));
    let condition = format!("includeIf.gitdir:{}/.path", folder.display());
    s.git_in(s.root(), &["config", "--global", &condition, &of_it.display().to_string()]).ok();
    let web = s.serve_with(&[("PATH", &s.path_with_an_account(true))]);
    let made = web.asked_by(&s).post("/api/start/make", &json!({"place": s.store(), "opens": "file"}));
    assert!(made["made"]["place"].is_string(), "{made}");
    holds_what_was_missing(&s, &made["made"], &[], ("Ines Carvalho", "ines@example.org"));
}

struct OfParts {
    which: &'static str,
    first: First,
    parts: &'static [Part],
    is_offered: bool,
}

const fn part(made: &'static str, stands: Stands, is_here: bool) -> Part {
    Part { does: Does::Encrypts, made, stands, is_here }
}

const fn signs(made: &'static str, is_here: bool) -> Part {
    Part { does: Does::Signs, made, stands: Stands::Usable, is_here }
}

const KEYS: [OfParts; 13] = [
    OfParts {
        which: "the newest is elsewhere and an older one here",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), part("20200103", Stands::Usable, false)],
        is_offered: false,
    },
    OfParts {
        which: "the newest is elsewhere, and one newer that has expired is here",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, false), part("20200103", Stands::Expired, true)],
        is_offered: false,
    },
    OfParts {
        which: "of two made at once the first is elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, false), part("20200102", Stands::Usable, true)],
        is_offered: false,
    },
    OfParts {
        which: "the newest is here and an older one elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, false), part("20200103", Stands::Usable, true)],
        is_offered: true,
    },
    OfParts {
        which: "of two made at once the first is here",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), part("20200102", Stands::Usable, false)],
        is_offered: true,
    },
    OfParts {
        which: "one that has expired is newer, and elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), part("20200103", Stands::Expired, false)],
        is_offered: true,
    },
    OfParts {
        which: "one that is revoked is newer, and elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), part("20200103", Stands::Revoked, false)],
        is_offered: true,
    },
    OfParts {
        which: "older ones that have expired or are revoked are elsewhere",
        first: First::Signs,
        parts: &[
            part("20200102", Stands::Expired, false),
            part("20200103", Stands::Revoked, false),
            part("20200104", Stands::Usable, true),
        ],
        is_offered: true,
    },
    OfParts {
        which: "a newer part that signs is here, and the one that encrypts elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, false), signs("20200103", true)],
        is_offered: false,
    },
    OfParts {
        which: "a newer part that signs is elsewhere, and the one that encrypts here",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), signs("20200103", false)],
        is_offered: true,
    },
    OfParts {
        which: "one dated in a time to come is here, and the newest of before elsewhere",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, false), part("20990103", Stands::Usable, true)],
        is_offered: false,
    },
    OfParts {
        which: "one dated in a time to come is elsewhere, and the newest of before here",
        first: First::Signs,
        parts: &[part("20200102", Stands::Usable, true), part("20990103", Stands::Usable, false)],
        is_offered: true,
    },
    OfParts {
        which: "its first part encrypts, and it has no other",
        first: First::Encrypts,
        parts: &[],
        is_offered: true,
    },
];

#[test]
fn ac274a_a_gpg_key_is_offered_when_the_part_gpg_would_lock_the_store_to_is_here_and_then_opens_it_again() {
    for OfParts { which, first, parts, is_offered } in KEYS {
        let s = Sandbox::with_nothing_yet();
        let key = s.gpg_key_of("robin", first, parts);
        let web = s.serve(&[]);
        let mut asking = web.asked_by(&s);
        let begins = asking.get("/api/start");
        let offered: Vec<&Value> = begins["keys"].as_array().expect("the keys").iter().map(|key| &key["id"]).collect();
        let wanted: &[&str] = if is_offered { &[&key] } else { &[] };
        assert_eq!(offered, wanted, "{which}: {begins}");
        let made = asking.post("/api/start/make", &json!({"place": s.store(), "opens": {"gpg": key}}));
        assert_eq!(made["made"].is_object(), is_offered, "{which}: {made}");
        assert_eq!(s.store().exists(), is_offered, "{which}: nothing is made with a key that is not offered");
        if is_offered {
            s.pinax(&["encrypt", "--lock"]).ok();
            let opened = asking.post("/api/start/open", &json!("gpg"));
            let state = s.pinax(&["encrypt", "--status", "--json"]).ok().json()["state"].clone();
            assert_eq!(state, "unlocked", "{which}: {opened}");
        }
    }
}

#[test]
fn ac274a_beside_a_key_that_is_not_offered_the_other_is() {
    let s = Sandbox::with_nothing_yet();
    s.gpg_key_of("away", First::Signs, KEYS[0].parts);
    let here = s.gpg_key_of("here", First::Signs, KEYS[3].parts);
    let web = s.serve(&[]);
    let begins = web.asked_by(&s).get("/api/start");
    assert_eq!(begins["keys"], json!([{"id": here, "whose": "here, here@example.invalid"}]), "{begins}");
}

fn a_fetch_whose_git_leaves_one_talking() -> (Sandbox, LeavesOneTalking) {
    let s = an_origin_with_a_password();
    let git = LeavesOneTalking::of(&s);
    (s, git)
}

#[track_caller]
fn is_begun(s: &Sandbox, web: &Serving<'_>, from: &str) -> Asking {
    let mut asking = web.asked_by(s);
    let begun = asking.post("/api/start/bring", &json!({"address": s.root().join(from), "place": s.store()}));
    assert!(begun["settled"].is_string(), "{begun}");
    asking
}

const SOON_AFTER_THE_FIVE_SECONDS_IT_IS_GIVEN: Duration = Duration::from_secs(9);

#[test]
fn ac274b_a_fetch_whose_git_left_a_program_that_goes_on_writing_ends_by_itself_in_time_and_says_what_git_said() {
    let ends = |(from, became, says): (&str, &str, &str)| {
        let (s, git) = a_fetch_whose_git_leaves_one_talking();
        let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
        let mut asking = is_begun(&s, &web, from);
        let _left = git.git_has_ended();
        let came = asking.is_answered_within(SOON_AFTER_THE_FIVE_SECONDS_IT_IS_GIVEN, "GET", "/api/start/brought");
        let came = came.unwrap_or_else(|| panic!("{from}: nothing became of it in time: what git left still writes"));
        let said = came.pointer(became).and_then(Value::as_str);
        assert!(said.is_some_and(|said| said.contains(says)), "{from}: {came}");
    };
    std::thread::scope(|both| {
        both.spawn(|| ends(("nowhere", "/unfetched", "does not exist")));
        ends(("origin", "/here/place", "/"));
    });
}

const IS_TOLD: &str = "told to stop\n";

#[test]
fn ac274b_ac278h_stop_ends_a_fetch_whose_git_left_a_program_that_goes_on_writing_and_that_program() {
    let (s, git) = a_fetch_whose_git_leaves_one_talking();
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    let mut asking = is_begun(&s, &web, "origin");
    let left = git.git_has_ended();
    let stopped = asking.is_answered_within(SOON_AFTER_THE_FIVE_SECONDS_IT_IS_GIVEN, "POST", "/api/start/stop");
    assert_eq!(stopped, Some(json!("stopped")), "it is answered, though what git left still writes");
    assert_eq!(left.last_words(), IS_TOLD, "it is not waited for alone");
    assert!(!s.store().exists(), "nothing is left of it");
}

#[test]
fn ac274b_ac278h_the_end_of_pinax_ends_a_fetch_whose_git_left_a_program_that_goes_on_writing_and_that_program() {
    let (s, git) = a_fetch_whose_git_leaves_one_talking();
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    is_begun(&s, &web, "origin");
    let left = git.git_has_ended();
    assert_eq!(web.interrupt().code, 0);
    assert_eq!(left.last_words(), IS_TOLD, "it is not waited for alone");
    assert!(!s.store().exists(), "nothing is left of it");
}
