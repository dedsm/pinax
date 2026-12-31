use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use pinax_spec::closed::locked_with_a_password;
use pinax_spec::newest::{ADDRESS, NEW, NEWER, NOTES, RECORD, REST, page_of};
use pinax_spec::store::VERSION;
use pinax_spec::{Asking, Sandbox, bin};
use serde_json::{Value, json};

const MORNING: &str = "2026-12-09T09:00:00Z";

const LATER: [(&str, &str, usize); 4] = [
    ("2026-12-09T21:00:00Z", "2026-12-09T09:00:00", 1),
    ("2026-12-10T08:00:00Z", "2026-12-09T09:00:00", 1),
    ("2026-12-10T09:00:00Z", "2026-12-10T09:00:00", 2),
    ("2026-12-14T12:00:00Z", "2026-12-14T12:00:00", 3),
];

const AGAIN: &str = "/api/computer/newest";

const DAILY: &str = "/api/computer/daily";

const TOLD: &str = "/api/computer/told";

const GUIDE: &str = "https://dedsm.github.io/pinax/guides/look-after-the-store/#after-you-install-a-newer-pinax";

const INSTALL_LINE: &str = "curl --proto '=https' --tlsv1.2 -LsSf https://github.com/dedsm/pinax/releases/latest/download/pinax-cli-installer.sh | sh";

fn with_a_store() -> Sandbox {
    let s = Sandbox::new().at(MORNING).with_curl();
    s.committed_store();
    s
}

fn newest(app: &mut Asking) -> Value {
    app.get("/api/computer")["computer"]["newest"].clone()
}

fn bar(app: &mut Asking) -> Value {
    app.get("/api/side")["newer"].clone()
}

#[track_caller]
fn says_nothing_yet(app: &mut Asking, which: &str) {
    let said = newest(app);
    assert_eq!((&said["looked"], &said["newer"]), (&Value::Null, &Value::Null), "{which}: {said}");
    assert_eq!(bar(app), Value::Null, "{which}");
}

#[test]
fn ac269a_an_open_pinax_asks_as_it_starts_when_a_day_has_passed_and_no_other_command_ever_does() {
    let mut s = with_a_store().with_timers();
    s.newest_is(NEWER);
    let event = json!({"session_id": "a", "cwd": s.store(), "source": "startup"}).to_string();
    for (args, codes) in [
        (&["day"][..], &[0][..]),
        (&["health"], &[0, 1]),
        (&["review"], &[0]),
        (&["sync"], &[0]),
        (&["notify", "--claim"], &[0, 3]),
        (&["notify", "--show"], &[0, 3]),
        (&["config"], &[0]),
        (&["--version"], &[0]),
        (&["setup", "--yes"], &[0]),
        (&["session-start", "claude-code"], &[0]),
    ] {
        let run = s.pinax_with_input(args, &event);
        assert!(codes.contains(&run.code), "{args:?}: {} {}{}", run.code, run.stdout, run.stderr);
    }
    s.write("log.md", "# Log\n\nA line.\n");
    s.pinax(&["commit", "log.md"]).ok();
    assert_eq!(s.curl().asked(), Vec::<String>::new(), "before Pinax is open");

    let web = s.serve(&[]);
    web.asked_by(&s).hears_of_the_newest();
    assert_eq!(s.curl().asked_for_the_newest(), 1);
    drop(web);
    for (now, last_asked, times) in LATER {
        s = s.at(now);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        app.get("/api/day");
        assert_eq!(s.last_asked_for().as_deref(), Some(last_asked), "at {now}");
        if last_asked == &now[..19] {
            while !newest(&mut app)["looked"].as_str().is_some_and(|said| said.starts_with("Looked today at ")) {
                app.is_told();
            }
        }
        assert_eq!(s.curl().asked_for_the_newest(), times, "at {now}");
    }
}

#[test]
fn ac269a_a_pinax_that_stays_open_asks_again_once_the_day_is_over() {
    let s = with_a_store();
    s.newest_is(VERSION);
    let web = s.serve(&[]);
    web.asked_by(&s).hears_of_the_newest();
    drop(web);
    let s = s.at("2026-12-10T08:59:58Z");
    let heard = s.hears_curl();
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    heard.was_asked();
    while bar(&mut app)["version"] != NEWER {
        app.is_told();
    }
    assert_eq!(s.curl().asked_for_the_newest(), 2);
}

#[test]
fn ac269a_what_is_sent_is_the_address_alone_with_nothing_of_the_store_or_the_person() {
    let s = with_a_store();
    s.write("projects/secret-boat.md", "# The secret boat\n");
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    web.asked_by(&s).hears_of_the_newest();
    let asked = s.curl().asked();
    assert_eq!(asked.len(), 1, "{asked:?}");
    let words: Vec<&str> = asked[0].split(' ').collect();
    assert_eq!(words.iter().filter(|word| word.contains("://")).collect::<Vec<_>>(), [&ADDRESS], "{asked:?}");
    let gives = ["-d", "-F", "-T", "-u", "-b", "-n", "-H", "-A", "-e", "--data", "--header", "--user", "--netrc"];
    assert!(!words.iter().any(|word| gives.contains(word) || word.starts_with("--data")), "{asked:?}");
    let home = s.home().display().to_string();
    for private in [home.as_str(), "boat", "Pinax Test", "test@pinax.invalid", VERSION] {
        assert!(!asked[0].contains(private), "{private}: {asked:?}");
    }
}

#[test]
fn ac269b_the_daily_look_is_on_until_the_setting_turns_it_off_and_look_again_asks_whatever_it_says() {
    let s = with_a_store();
    s.newest_is(NEWER);
    s.write_local("# mine\nlook_for_updates = false # not here\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    says_nothing_yet(&mut app, "turned off");
    assert_eq!((newest(&mut app)["daily"].clone(), newest(&mut app)["kept"].clone()), (json!(false), Value::Null));
    assert_eq!(app.looks_again(), json!({"answered": true}));
    assert_eq!(s.curl().asked_for_the_newest(), 1, "the one a person asked for");
    assert_eq!(newest(&mut app)["newer"]["version"], NEWER);

    let settings = || fs::read_to_string(s.local_toml()).expect("the settings");
    app.post(DAILY, &json!({"on": true}));
    assert_eq!(settings(), "# mine\nlook_for_updates = true # not here\n");
    assert_eq!(newest(&mut app)["daily"], true);
    app.post(DAILY, &json!({"on": false}));
    assert_eq!((settings().contains("look_for_updates = false"), &newest(&mut app)["daily"]), (true, &json!(false)));

    fs::remove_file(s.local_toml()).expect("no settings");
    assert_eq!(newest(&mut app)["daily"], true, "with nothing written");
    app.post(DAILY, &json!({"on": false}));
    assert_eq!(settings(), "look_for_updates = false\n");
}

#[test]
fn ac269b_where_the_settings_cannot_be_written_the_page_says_where_they_are_and_nothing_changes() {
    for is_a_link in [false, true] {
        let s = with_a_store();
        s.write_local("look_for_updates = false\n");
        if is_a_link {
            let made = s.root().join("made-by-home-manager.toml");
            fs::rename(s.local_toml(), &made).expect("Home Manager's settings");
            symlink(made, s.local_toml()).expect("Home Manager's link to them");
        }
        fs::set_permissions(s.local_toml(), fs::Permissions::from_mode(0o444)).expect("settings nobody writes");
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let said = newest(&mut app);
        assert!(said["kept"].as_str().is_some_and(|at| at.ends_with(".config/pinax/local.toml")), "{said}");
        let said = app.post(DAILY, &json!({"on": true}));
        assert!(said["refused"].is_string(), "{said}");
        assert_eq!(fs::read_to_string(s.local_toml()).expect("the settings"), "look_for_updates = false\n");
        assert_eq!(s.local_toml().is_symlink(), is_a_link);
    }
}

#[test]
fn ac269c_the_bar_and_the_day_are_told_of_a_newer_one_until_it_runs_and_the_message_once_a_version() {
    let s = with_a_store();
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    app.hears_of_the_newest();
    let told = |is_told: bool, version: &str| json!({"version": version, "new": NEW.join(" "), "told": is_told});
    assert_eq!(bar(&mut app), told(false, NEWER));
    app.post("/api/privacy", &json!({"hidden": true}));
    assert_eq!(bar(&mut app), told(false, NEWER), "while what is private is hidden");
    app.post("/api/privacy", &json!({"hidden": false}));
    app.post(TOLD, &json!({"version": NEWER}));
    assert_eq!(bar(&mut app), told(true, NEWER), "the button stays");
    drop(web);

    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    assert_eq!(bar(&mut app), told(true, NEWER), "in another run too");
    s.newest_is("99.1.0");
    app.looks_again();
    assert_eq!(bar(&mut app), told(false, "99.1.0"), "one that came after it");
    s.newest_is(VERSION);
    app.looks_again();
    assert_eq!(bar(&mut app), Value::Null, "this Pinax is that version");
}

#[test]
fn ac269c_newer_is_by_the_numbers_of_a_version_and_one_that_is_older_is_not_told() {
    let s = with_a_store();
    s.write_local("look_for_updates = false\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (version, is_newer) in [("0.0.9", false), (VERSION, false), ("0.1000.0", true)] {
        s.newest_is(version);
        app.looks_again();
        let said = newest(&mut app);
        assert!(said["looked"].is_string(), "{version}: {said}");
        assert_eq!((said["newer"].is_object(), bar(&mut app).is_object()), (is_newer, is_newer), "{version}: {said}");
    }
}

#[test]
fn ac269c_what_is_new_is_what_the_notes_say_and_with_nothing_new_it_is_the_rest_that_is_told() {
    let cases = [
        ("### Fixed\n\n- One.\n", json!([]), json!("One mended fault."), json!("One mended fault.")),
        (
            "### New\n\n- A.\n\n### Changed\n\n- B.\n- C.\n\n### Removed\n\n- D.\n\n### Fixed\n\n- E.\n",
            json!(["A."]),
            json!("Two changes, one thing taken away and one mended fault."),
            json!("A."),
        ),
        ("No list at all.\n", json!([]), Value::Null, Value::Null),
        ("", json!([]), Value::Null, Value::Null),
    ];
    let s = with_a_store();
    s.write_local("look_for_updates = false\n");
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for (notes, new, rest, message) in cases {
        s.newest_says(NEWER, notes);
        app.looks_again();
        let newer = newest(&mut app)["newer"].clone();
        assert_eq!((&newer["new"], &newer["rest"]), (&new, &rest), "{notes}");
        assert_eq!(bar(&mut app)["new"], message, "{notes}");
    }
}

#[test]
fn ac269c_a_first_start_and_a_locked_store_are_told_of_no_newer_one() {
    for (which, s) in [("locked", locked_with_a_password()), ("a first start", Sandbox::new())] {
        let s = s.with_curl();
        s.newest_is(NEWER);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let is_told_of_none =
            |app: &mut Asking| assert_eq!(app.get("/api/side").get("newer"), Some(&Value::Null), "{which}");
        is_told_of_none(&mut app);
        let record = s.home().join(RECORD);
        while !fs::read_to_string(&record).is_ok_and(|held| held.contains(NEWER)) {
            app.is_told();
        }
        is_told_of_none(&mut app);
    }
}

#[test]
fn ac269d_the_page_has_the_newer_one_with_what_is_new_and_before_that_what_is_known() {
    let s = with_a_store();
    s.newest_is(VERSION);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let said = app.hears_of_the_newest();
    assert_eq!((&said["looked"], &said["newer"]), (&json!("Looked today at 09:00."), &Value::Null), "{said}");
    s.newest_is(NEWER);
    app.looks_again();
    let newer = newest(&mut app)["newer"].clone();
    assert_eq!((&newer["version"], &newer["notes"]), (&json!(NEWER), &json!(page_of(NEWER))), "{newer}");
    assert_eq!((&newer["new"], &newer["rest"]), (&json!(NEW), &json!(REST)), "{newer}");
    assert!(!newer.to_string().contains("no release's notes"), "{newer}");
    drop(web);
    for (now, says) in [
        ("2026-12-10T08:00:00Z", "Looked yesterday at 09:00."),
        ("2026-12-13T08:00:00Z", "Looked on 9 December at 09:00."),
    ] {
        s.curl().is_offline();
        let web = s.serve_with(&[("PINAX_NOW", now)]);
        assert_eq!(newest(&mut web.asked_by(&s))["looked"], says);
        s.curl().is_online_again();
    }
}

#[test]
fn ac269d_how_the_newer_one_is_had_is_told_by_how_the_running_one_was_installed() {
    let s = Sandbox::new().at(MORNING).with_pinax_installed().with_curl();
    s.committed_store();
    s.newest_is(NEWER);
    let ways = |program: &Path| {
        let web = s.serve_by(program);
        let mut app = web.asked_by(&s);
        app.looks_again();
        let newer = newest(&mut app)["newer"].clone();
        assert_eq!(newer["guide"]["to"], GUIDE, "{newer}");
        newer["ways"].as_array().expect("the ways").iter().map(|way| way["run"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(ways(&s.installed()), [json!(INSTALL_LINE)], "what the install script put there");
    assert_eq!(ways(&bin()), Vec::<Value>::new(), "another program beside it");
}

#[test]
fn ac269e_a_daily_look_without_an_answer_says_nothing_and_look_again_says_there_was_none() {
    type Case = (&'static str, fn(&Sandbox));
    let answers: [Case; 5] = [
        ("no network", |s| s.curl().is_offline()),
        ("no release", |_| {}),
        ("no JSON", |s| s.github_answers("<html>")),
        ("another JSON", |s| s.github_answers("{\"message\": \"API rate limit exceeded\"}")),
        ("a version that is none", |s| s.newest_says("soon", NOTES)),
    ];
    for (which, answers) in answers {
        let s = with_a_store();
        answers(&s);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        assert_eq!(app.post(AGAIN, &Value::Null), json!({"answered": false}), "{which}");
        says_nothing_yet(&mut app, which);
        let run = web.interrupt();
        assert_eq!(run.stderr.lines().filter(|line| !line.contains("PINAX_NOW")).count(), 0, "{which}: {}", run.stderr);
    }

    let s = with_a_store();
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let known = app.hears_of_the_newest();
    s.curl().is_offline();
    assert_eq!(app.looks_again(), json!({"answered": false}));
    assert_eq!(newest(&mut app), known, "what was known before stays");
}

#[test]
fn ac269a_uninstall_takes_away_what_the_look_keeps() {
    let s = Sandbox::new().at(MORNING).with_pinax_installed().with_timers().with_curl();
    s.committed_store();
    s.newest_is(NEWER);
    let web = s.serve(&[]);
    web.asked_by(&s).hears_of_the_newest();
    drop(web);
    let record = s.home().join(RECORD);
    assert!(record.is_file(), "what the look keeps");
    let run = s.installed_pinax().run(&["uninstall", "--yes"]).ok();
    assert!(!record.parent().expect("its folder").exists(), "{}", run.stdout);
    assert!(run.stdout.contains(record.parent().and_then(|at| at.to_str()).expect("UTF-8")), "{}", run.stdout);
}
