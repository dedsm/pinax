use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use pinax_spec::changing::state;
use pinax_spec::closed::locked_with_a_password;
use pinax_spec::first_start::{CLAUDE, manifest};
use pinax_spec::newest::{ADDRESS, NEW, NEWER, NOTES, RECORD, REST, page_of};
use pinax_spec::store::VERSION;
use pinax_spec::updating::{NEXT, RESTART, RETRY, UPDATE};
use pinax_spec::{APP, Asking, RESOURCES, Sandbox, bin, reminders_files};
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
    let told = |is_told: bool, version: &str| json!({"version": version, "new": format!("New: {}", NEW.join(" ")), "told": is_told, "updates": false});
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
            json!("New: A."),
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
    let s = Sandbox::new().at(MORNING).with_pinax_installed().with_curl().with_no_program_that_takes_a_sum();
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

fn with_the_next() -> Sandbox {
    let s = Sandbox::new().at(MORNING).with_the_next_released();
    s.committed_store();
    s
}

fn updated(app: &mut Asking) -> Value {
    app.get("/api/computer")["computer"]["updated"].clone()
}

fn of_the_agent(s: &Sandbox) -> Value {
    let held = fs::read(manifest(s, CLAUDE)).expect("Claude Code's part");
    serde_json::from_slice::<Value>(&held).expect("JSON")["version"].clone()
}

fn of_the_app(s: &Sandbox) -> Value {
    let held = fs::read(s.home().join(APP).join(RESOURCES).join("app/package.json")).expect("the app");
    serde_json::from_slice::<Value>(&held).expect("JSON")["version"].clone()
}

type Held = (PathBuf, u32, Vec<u8>);

fn as_the_script_left_them(s: &Sandbox) -> (Vec<Held>, Vec<u8>) {
    let folder = s.installed().parent().expect("a folder").to_owned();
    let files = fs::read_dir(folder).expect("where Pinax is").map(|file| file.expect("a file").path());
    let held = |file: PathBuf| {
        let mode = file.metadata().expect("its mode").permissions().mode();
        let bytes = fs::read(&file).expect("its bytes");
        (file, mode, bytes)
    };
    (files.map(held).collect(), s.receipt())
}

const NO_KEY: &str = "/computer#";

#[test]
fn ac270a_update_is_offered_where_the_script_put_this_one_and_a_sum_can_be_taken_and_nowhere_else() {
    let s = with_the_next();
    let offered = |s: &Sandbox, program: &Path| {
        let web = s.serve_by(program);
        let mut app = web.asked_by(s);
        app.looks_again();
        let newer = newest(&mut app)["newer"].clone();
        let in_the_bar = bar(&mut app)["updates"].clone();
        let asked = app.answer("POST", UPDATE, "").status;
        (in_the_bar, newer["update"].clone(), newer["ways"].clone(), asked)
    };
    let (in_the_bar, update, ways, _) = offered(&s, &s.installed());
    assert_eq!((in_the_bar, ways), (json!(true), json!([])));
    let says = format!("You have {VERSION}. Your brain stays as it is, and Pinax starts again when it has ended.");
    assert_eq!(update, json!({ "ready": says }));

    let s = with_the_next();
    let before = as_the_script_left_them(&s);
    let (in_the_bar, update, ways, asked) = offered(&s, &bin());
    assert_eq!((in_the_bar, update, ways, asked), (json!(false), Value::Null, json!([]), 404), "put there by neither");
    let s = s.with_no_program_that_takes_a_sum();
    let (in_the_bar, update, ways, asked) = offered(&s, &s.installed());
    assert_eq!((in_the_bar, update, asked), (json!(false), Value::Null, 404), "with nothing that takes a sum");
    assert_eq!(ways[0]["run"], INSTALL_LINE);
    assert_eq!(as_the_script_left_them(&s), before);
}

#[test]
fn ac270b_ac270c_update_puts_the_release_there_brings_what_setup_wrote_along_and_starts_again() {
    let s = with_the_next();
    s.installed_pinax().run(&["setup", "--yes", "--app"]).ok();
    let before = state(&s);
    let mut web = s.serve_by(&s.installed());
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    assert_eq!(s.installed_version(), *NEXT);
    let brought = json!(*NEXT);
    assert_eq!((of_the_agent(&s), of_the_app(&s)), (brought.clone(), brought));
    assert!(s.timers().running().is_some(), "the reminders");
    assert_eq!(state(&s), before, "nothing is written in the store");

    let mut app = web.asked_at(&s, &address);
    assert_eq!(address.split('#').next(), Some(format!("{}/computer", web.origin()).as_str()), "at the same place");
    let computer = app.get("/api/computer")["computer"].clone();
    assert_eq!((&computer["version"], &computer["newest"]["newer"]), (&json!(*NEXT), &Value::Null));
    assert_eq!(
        computer["updated"],
        json!({
            "title": format!("You have Pinax {} now", *NEXT),
            "text": format!("The app, Claude Code's part and the reminders are of {} too.", *NEXT),
            "again": false,
        })
    );
    assert_eq!(bar(&mut app), Value::Null);
    let run = web.interrupt().ok();
    assert_eq!(run.stderr.lines().filter(|line| !line.contains("PINAX_NOW")).count(), 0, "{}", run.stderr);

    let web = s.serve_by(&s.installed());
    assert_eq!(updated(&mut web.asked_by(&s)), Value::Null, "it is told once");
}

#[test]
fn ac270b_what_setup_had_not_written_is_not_added_and_what_another_wrote_is_left() {
    let s = with_the_next();
    let shells = || [".bashrc", ".bash_profile"].map(|file| fs::read(s.home().join(file)).expect("a shell's settings"));
    let before = shells();
    let mut web = s.serve_by(&s.installed());
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    let said = updated(&mut web.asked_at(&s, &address));
    assert_eq!(said, json!({"title": format!("You have Pinax {} now", *NEXT), "text": null, "again": false}));
    assert!(!manifest(&s, CLAUDE).exists() && !s.home().join(APP).exists(), "nothing is added");
    assert!(reminders_files(&s).iter().all(|file| !file.exists()));
    assert_eq!(s.timers().running(), None);
    assert_eq!(shells(), before, "no shell's settings change");
}

#[test]
fn ac270h_the_address_of_the_next_run_works_once_and_is_kept_nowhere_and_every_other_way_in_is_shut() {
    let s = with_the_next();
    let mut web = s.serve_by(&s.installed());
    let first = web.address().to_owned();
    let mut tab = web.asked_by(&s);
    assert_eq!(tab.answer("POST", RESTART, "").status, 404, "with nothing put in place there is no next run");
    tab.looks_again();
    assert_eq!(tab.get(UPDATE), json!({"in_place": false}), "none was begun");
    assert_eq!(tab.updates(), json!({"in_place": true}));
    assert_eq!(tab.get(UPDATE), json!({"in_place": true}), "asked again, it does not begin another");
    let mut others = tab.beside(&s);
    for asked in ["/api/changes", "/api/side", "/api/computer"] {
        let told = others.answer("GET", asked, "").body;
        assert!(!told.contains(NO_KEY), "another tab is told of the next run: {told}");
    }
    let address = tab.post(RESTART, &Value::Null)["address"].as_str().expect("an address").to_owned();
    let said = web.goes_on_as_the_next();
    let key = address.split_once('#').expect("a key").1;
    assert!(key.len() > 40 && !first.contains(key), "a key of its own");
    assert!(!said.contains(key), "{said}");
    if cfg!(target_os = "linux") {
        for told in ["cmdline", "environ"] {
            let held = fs::read(format!("/proc/{}/{told}", web.pid())).expect("what the run was started with");
            assert!(!String::from_utf8_lossy(&held).contains(key), "{told}");
        }
    }
    s.holds_nowhere(key);
    assert!(!tab.is_let_in_still() && !others.is_let_in_still(), "what an ended run let in");
    assert!(!web.opens_with(&s, &first), "the ended run's key");
    let mut tab = web.asked_at(&s, &address);
    assert!(tab.is_let_in_still());
    assert!(!web.opens_with(&s, &address), "a second time");
    s.holds_nowhere(key);
    let run = web.interrupt().ok();
    assert!(!run.stdout.contains(key) && !run.stderr.contains(key), "{}{}", run.stdout, run.stderr);
}

#[test]
fn ac270d_a_release_that_cannot_be_put_in_place_leaves_this_pinax_as_it_was_and_is_tried_again() {
    type Case = (&'static str, fn(&Sandbox), &'static str);
    let cases: [Case; 5] = [
        ("no network", |s| s.curl().is_offline(), "GitHub gave no answer."),
        ("no archive", |s| s.curl().has_no_archive(), "GitHub gave no answer."),
        ("another archive", |s| s.curl().hands_a_spoilt_release(), "The download did not arrive whole."),
        ("a script cut short", |s| s.curl().hands_an_installer_cut_short(), "The download did not arrive whole."),
        (
            "a script that fails once it has put another in its place",
            |s| s.curl().hands_an_installer_that_fails_once_it_replaced_pinax(),
            "The install script stopped: no room left.",
        ),
    ];
    for (which, breaks, why) in cases {
        let s = with_the_next();
        s.installed_pinax().run(&["setup", "--yes"]).ok();
        let before = (as_the_script_left_them(&s), state(&s));
        let web = s.serve_by(&s.installed());
        let mut app = web.asked_by(&s);
        app.looks_again();
        breaks(&s);
        assert_eq!(app.post(UPDATE, &Value::Null), json!({"in_place": false}), "{which}");
        let says = format!("{why} You still have {VERSION}, and it works as before.");
        assert_eq!(newest(&mut app)["newer"]["update"], json!({ "failed": says }), "{which}");
        assert_eq!(app.answer("POST", RESTART, "").status, 404, "{which}");
        assert!((as_the_script_left_them(&s), state(&s)) == before, "{which}: Pinax is not as it was");
        assert_eq!((s.installed_version().as_str(), &of_the_agent(&s)), (VERSION, &json!(VERSION)), "{which}");
        assert_eq!(bar(&mut app)["updates"], true, "{which}");
    }
}

#[test]
fn ac270d_tried_again_once_there_is_an_answer_it_is_updated() {
    let s = with_the_next();
    let mut web = s.serve_by(&s.installed());
    let mut app = web.asked_by(&s);
    app.looks_again();
    s.curl().is_offline();
    assert_eq!(app.post(UPDATE, &Value::Null), json!({"in_place": false}));
    s.curl().is_online_again();
    app.starts_again();
    web.goes_on_as_the_next();
    assert_eq!(s.installed_version(), *NEXT);
}

#[test]
fn ac270e_what_could_not_be_brought_along_is_told_with_why_and_tried_again_alone() {
    let s = with_the_next();
    s.installed_pinax().run(&["setup", "--yes", "--app"]).ok();
    s.timers().is_silent();
    let mut web = s.serve_by(&s.installed());
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    let mut app = web.asked_at(&s, &address);
    let said = updated(&mut app);
    let title = format!("You have Pinax {} now, but the reminders are still of {VERSION}", *NEXT);
    assert_eq!((&said["title"], &said["again"]), (&json!(title), &json!(true)));
    let text = said["text"].as_str().expect("why");
    let why = if cfg!(target_os = "macos") { "user gui" } else { "user scope bus" };
    assert!(text.contains(why), "the words `pinax setup` has: {text}");
    assert!(text.ends_with(&format!(". The app and Claude Code's part are of {}.", *NEXT)), "{text}");

    app.post(RETRY, &Value::Null);
    assert_eq!(updated(&mut app), said, "while they do not answer");
    s.timers().is_well();
    let of_the_agent = manifest(&s, CLAUDE);
    let changed = fs::read_to_string(&of_the_agent).expect("Claude Code's part") + " ";
    fs::write(&of_the_agent, &changed).expect("a part that is not tried again");
    app.post(RETRY, &Value::Null);
    let said = updated(&mut app);
    assert_eq!((&said["title"], &said["again"]), (&json!(format!("You have Pinax {} now", *NEXT)), &json!(false)));
    assert_eq!(
        said["text"],
        format!("The app, Claude Code's part and the reminders are of {} too.", *NEXT),
        "with all brought along"
    );
    assert!(s.timers().running().is_some());
    assert_eq!(fs::read_to_string(&of_the_agent).expect("Claude Code's part"), changed, "that part alone");
}

#[test]
fn ac270e_the_app_and_an_agent_left_behind_are_each_told_with_why_and_only_what_is_mended_is_brought_along() {
    let s = with_the_next();
    s.installed_pinax().run(&["setup", "--yes", "--app"]).ok();
    s.has_the_app_of_another_electron();
    s.curl().has_no_electron();
    let skill = s.home().join(CLAUDE).join("SKILL.md");
    fs::remove_file(&skill).expect("the skill");
    fs::create_dir(&skill).expect("a folder in its way");
    let mut web = s.serve_by(&s.installed());
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    let mut app = web.asked_at(&s, &address);
    let said = updated(&mut app);
    let title = |left: &str| format!("You have Pinax {} now, but {left} of {VERSION}", *NEXT);
    assert_eq!(
        (&said["title"], &said["again"]),
        (&json!(title("the app and Claude Code's part are still")), &json!(true))
    );
    let text = said["text"].as_str().expect("why");
    for why in ["Electron could not be fetched", "SKILL.md"] {
        assert!(text.contains(why), "expected {why:?} in {text}");
    }
    assert!(text.ends_with(&format!("The reminders are of {}.", *NEXT)), "{text}");

    s.curl().has_electron_again();
    app.post(RETRY, &Value::Null);
    let said = updated(&mut app);
    assert_eq!(said["title"], title("Claude Code's part is still"));
    let text = said["text"].as_str().expect("why");
    assert!(text.contains("SKILL.md") && !text.contains("Electron"), "{text}");
    assert_eq!(of_the_app(&s), *NEXT);

    fs::remove_dir(&skill).expect("nothing in its way");
    app.post(RETRY, &Value::Null);
    let said = updated(&mut app);
    assert_eq!((&said["title"], &said["again"]), (&json!(format!("You have Pinax {} now", *NEXT)), &json!(false)));
    assert!(skill.is_file());
}

#[test]
fn ac270e_reminders_whose_timer_does_not_start_are_left_behind_until_it_does() {
    let s = with_the_next();
    s.installed_pinax().run(&["setup", "--yes"]).ok();
    let of_an_older = &reminders_files(&s)[0];
    let held = fs::read_to_string(of_an_older).expect("the reminders") + "\n";
    fs::write(of_an_older, held).expect("reminders of an older Pinax");
    s.timers().refuses();
    let mut web = s.serve_by(&s.installed());
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    let mut app = web.asked_at(&s, &address);
    let said = updated(&mut app);
    let title = format!("You have Pinax {} now, but the reminders are still of {VERSION}", *NEXT);
    assert_eq!((&said["title"], &said["again"]), (&json!(title), &json!(true)));
    assert_eq!(app.get("/api/computer")["computer"]["connections"]["reminders"], "offered", "nothing looks");
    app.post(RETRY, &Value::Null);
    assert_eq!(updated(&mut app), said, "while it does not start");
    s.timers().is_well();
    app.post(RETRY, &Value::Null);
    let said = updated(&mut app);
    assert_eq!((&said["title"], &said["again"]), (&json!(format!("You have Pinax {} now", *NEXT)), &json!(false)));
    assert!(s.timers().running().is_some(), "the reminders");
}

#[test]
fn ac270d_interrupted_half_way_this_pinax_is_as_it_was_and_nothing_is_said_of_it() {
    let s = with_the_next();
    let before = as_the_script_left_them(&s);
    let half_way = s.has_an_installer_that_waits_once_it_replaced_pinax();
    let web = s.serve_by(&s.installed());
    let mut app = web.asked_by(&s);
    app.looks_again();
    let mut another = app.beside(&s);
    std::thread::scope(|scope| {
        let asks = scope.spawn(move || app.answer("POST", UPDATE, ""));
        assert_eq!(fs::read_to_string(&half_way).expect("the script half way").trim(), "half way");
        assert_ne!(s.receipt(), before.1);
        assert_eq!(newest(&mut another)["newer"]["update"], "busy");
        assert_eq!(bar(&mut another), Value::Null, "it is offered once");
        assert_eq!(another.post(UPDATE, &Value::Null), json!({"in_place": false}), "one at a time");
        web.interrupt().ok();
        let _ = asks.join();
    });
    assert!(as_the_script_left_them(&s) == before, "Pinax is not as it was");
    let web = s.serve_by(&s.installed());
    assert_eq!(updated(&mut web.asked_by(&s)), Value::Null);
}

#[test]
fn ac270d_a_copy_that_an_update_cut_off_left_beside_pinax_goes_with_it() {
    let s = Sandbox::new().at(MORNING).with_pinax_installed();
    let left = s.installed().with_file_name(".pinax-before");
    fs::copy(s.installed(), &left).expect("the one of before");
    let run = s.installed_pinax().run(&["uninstall", "--yes"]).ok();
    assert!(!left.exists() && !s.installed().exists(), "{}", run.stdout);
    assert!(run.stdout.contains(".pinax-before"), "{}", run.stdout);
}

#[test]
fn ac270c_what_is_private_stays_hidden_in_the_run_that_goes_on_and_in_no_other() {
    let s = with_the_next();
    let is_hidden = |app: &mut Asking| app.get("/api/changes")["hidden"].clone();
    let mut web = s.serve_by(&s.installed());
    let mut app = web.asked_by(&s);
    app.post("/api/privacy", &json!({"hidden": true}));
    let address = app.starts_again();
    web.goes_on_as_the_next();
    let mut app = web.asked_at(&s, &address);
    assert_eq!(is_hidden(&mut app), true);
    app.post("/api/privacy", &json!({"hidden": false}));
    assert_eq!(is_hidden(&mut app), false);
    drop(web);
    let web = s.serve_by(&s.installed());
    assert_eq!(is_hidden(&mut web.asked_by(&s)), false);
}

#[test]
fn ac270b_it_is_put_in_the_folder_the_person_chose_and_in_no_other() {
    let s = with_the_next();
    let chosen = s.has_pinax_installed_in("tools");
    let mut web = s.serve_by(&chosen);
    let address = web.asked_by(&s).starts_again();
    web.goes_on_as_the_next();
    assert_eq!(web.asked_at(&s, &address).get("/api/computer")["computer"]["version"], *NEXT);
    assert_eq!(s.version_of(&chosen), *NEXT);
    assert!(!s.installed().exists(), "{}", s.installed().display());
    let receipt: Value = serde_json::from_slice(&s.receipt()).expect("JSON");
    assert_eq!(receipt["install_prefix"], json!(chosen.parent()));
}

#[test]
fn ac270c_ac270h_at_a_terminal_it_goes_on_there_shows_no_new_address_and_the_interrupt_ends_it() {
    let s = Sandbox::new().at(MORNING).with_hc().with_the_next_released();
    s.committed_store();
    let terminal = s.at_a_terminal_that_stays(&s.installed());
    let shown = terminal.shows("/#");
    let address = shown.lines().find(|line| line.contains("/#")).expect("an address").trim().to_owned();
    let next = Asking::at(&s, &address).starts_again();
    let shown = terminal.shows(&NEXT);
    assert!(!shown.contains("ended"), "{shown}");
    let mut app = Asking::at(&s, &next);
    assert_eq!(app.get("/api/computer")["computer"]["version"], *NEXT);
    terminal.is_interrupted();
    let shown = terminal.shows("ended 0");
    let key = next.split_once('#').expect("a key").1;
    assert!(shown.matches("127.0.0.1").count() == 1 && !shown.contains(key), "{shown}");
}
