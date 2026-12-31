use std::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use pinax_spec::closed::locked_with_a_password;
use pinax_spec::coded::without_codes;
use pinax_spec::computer::{GATE_SAID, HALL, OLDER, TO_BE_CODED};
use pinax_spec::first_start::{ANTIGRAVITY, CLAUDE, is_marked_by, manifest};
use pinax_spec::noted::{Note, news};
use pinax_spec::store::{NEWER, VERSION};
use pinax_spec::typed::PASSWORD;
use pinax_spec::{Asking, Sandbox, fm, reminders_files};
use serde_json::{Value, json};

const COMPUTER: &str = "/api/computer";

const SYNC: &str = "/api/computer/sync";

const STANDS: &str = "/api/start/connections";

const CONNECT: &str = "/api/start/connect";

const OF_AN_OLDER: &str = "The manual in your brain is of an older Pinax. A sync brings it up to date";

const TELLS: &str = ", and tells what is new.";

const BY_A_NEWER: &str =
    "Your brain was synced by a newer Pinax than the one on this computer. Bring this one up to date.";

fn synced() -> Sandbox {
    let s = Sandbox::new();
    s.committed_store();
    s
}

fn behind() -> Sandbox {
    let s = Sandbox::new();
    s.left_by_an_older_pinax();
    s
}

fn manual(app: &mut Asking) -> Value {
    app.get(COMPUTER)["computer"]["manual"].clone()
}

fn hides(app: &mut Asking, hidden: bool) {
    app.post("/api/privacy", &json!({ "hidden": hidden }));
}

fn head(s: &Sandbox) -> String {
    s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned()
}

type Stood = (String, BTreeMap<String, Vec<u8>>, String);

fn stood(s: &Sandbox) -> Stood {
    (head(s), s.tree(), s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout)
}

fn asks_for_a_sync(s: &Sandbox) -> bool {
    let tokens = s.pinax(&["health", "--json"]).json()["tokens"].clone();
    let tokens = tokens.as_array().expect("the tokens").clone();
    tokens.iter().any(|token| token["remedy"].as_str().is_some_and(|remedy| remedy.contains("pinax sync")))
}

#[test]
fn ac268a_the_page_tells_the_version_that_runs_is_there_while_what_is_private_is_hidden_and_names_no_page() {
    let s = behind();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = app.get(COMPUTER);
    assert_eq!(shown["computer"]["version"], VERSION, "{shown}");
    assert_eq!(app.answer("GET", "/computer", "").status, 200, "an address of its own");
    hides(&mut app, true);
    assert_eq!(app.get(COMPUTER), shown, "the same page");
    s.write(HALL, "# Not saved\n");
    for (at, asked) in [(SYNC, "GET"), (SYNC, "POST")] {
        let said = app.answer(asked, at, "");
        assert_eq!(said.status, 200, "{asked}: {}", said.body);
        assert!(!said.body.contains("hall"), "{asked}: {}", said.body);
    }
    let said = app.post(SYNC, &Value::Null);
    let told = "1 file holds changes that are not committed yet. If your agent is at work, let it end first.";
    assert_eq!(said, json!({"refused": {"said": told, "detail": null}}));
    s.git(&["checkout", "--", HALL]).ok();
    let said = app.post(SYNC, &Value::Null);
    let to_check = &said["synced"]["to_check"];
    assert!(to_check.as_str().is_some_and(|said| said.contains(" in 1 file.")), "{said}");
    assert!(!said.to_string().contains("PERSONAL.md"), "{said}");
}

#[test]
fn ac268b_the_manual_is_up_to_date_when_health_asks_for_no_sync_and_the_box_says_why_when_it_does() {
    type Case = (&'static str, fn(&Sandbox), Value);
    let cases: [Case; 12] = [
        ("as this Pinax left it", |_| {}, json!({"current": format!("Synced with Pinax {VERSION}.")})),
        (
            "with a page that waits to be saved",
            |s| s.write("projects/a.md", &fm("A", "project", "active", &[], "")),
            json!({"current": format!("Synced with Pinax {VERSION}.")}),
        ),
        (
            "last synced by the Pinax before, whose manual is the same",
            |s| {
                s.synced_by("0.0.1", "2020-01-01T00:00:00Z");
                s.was_told(&news());
            },
            json!({"current": "Synced with Pinax 0.0.1."}),
        ),
        ("with an older manual", |s| s.write("AGENTS.md", OLDER), json!({"behind": format!("{OF_AN_OLDER}.")})),
        (
            "with an older manual, and something new",
            |s| {
                s.write("AGENTS.md", OLDER);
                s.was_told(&news()[1..]);
            },
            json!({"behind": format!("{OF_AN_OLDER}{TELLS}")}),
        ),
        (
            "with two new things",
            |s| s.was_told(&news()[2..]),
            json!({"behind": "2 things are new in Pinax, and your agent was not told yet. A sync tells them."}),
        ),
        (
            "with one new thing",
            |s| s.was_told(&news()[1..]),
            json!({"behind": "1 thing is new in Pinax, and your agent was not told yet. A sync tells it."}),
        ),
        (
            "of the form before",
            Sandbox::is_of_23,
            json!({"behind": "Your brain has the form of an older Pinax. A sync brings it to the form of this one."}),
        ),
        (
            "of a form no sync here starts from",
            |s| s.write(".pinax-version", "22\n"),
            json!({"behind": "Your brain has the form of a Pinax that is too old for this one to sync."}),
        ),
        (
            "never stamped",
            |s| fs::remove_file(s.store().join(".pinax-version")).expect("the stamp"),
            json!({"behind": "Your brain does not say which form it has. A sync brings its files up to date, and says \
                              what is left to do."}),
        ),
        (
            "with git's files changed",
            |s| s.write(".gitignore", "mine\n"),
            json!({"behind": "The files that tell git what to encrypt and what to leave out are not as Pinax writes \
                              them. A sync puts them right."}),
        ),
        ("of a form to come", |s| s.write(".pinax-version", "25\n"), json!({ "newer": BY_A_NEWER })),
    ];
    for (which, change, box_says) in cases {
        let s = synced();
        change(&s);
        let web = s.serve(&[]);
        assert_eq!(manual(&mut web.asked_by(&s)), box_says, "{which}");
        if box_says.get("newer").is_none() {
            assert_eq!(asks_for_a_sync(&s), box_says.get("behind").is_some(), "{which}: as pinax health asks");
        }
    }
}

#[test]
fn ac268b_a_store_synced_by_a_newer_pinax_is_said_to_be_and_a_sync_asked_for_there_is_refused() {
    for (version, source) in NEWER {
        let s = synced();
        s.write("AGENTS.md", OLDER);
        s.synced_by(version, source);
        s.is_saved_as_it_is();
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        assert_eq!(manual(&mut app), json!({ "newer": BY_A_NEWER }), "{version} of {source}");
        let before = stood(&s);
        for said in [app.get(SYNC), app.post(SYNC, &Value::Null)] {
            let why = said["refused"]["said"].as_str().unwrap_or_else(|| panic!("{version}: not refused: {said}"));
            assert!(why.contains("synced by a newer Pinax"), "{why}");
        }
        assert_eq!(stood(&s), before, "{version} of {source}");
    }
}

fn counted(change: &str) -> usize {
    change.split(' ').next().and_then(|count| count.parse().ok()).unwrap_or_else(|| panic!("no count: {change}"))
}

fn steps(s: &Sandbox) -> usize {
    let plan = s.pinax(&["sync", "--dry-run"]).ok().stdout;
    let steps = plan.lines().skip(1).take_while(|line| !line.starts_with("  then: "));
    steps.filter(|line| !line.starts_with("  noop ")).count()
}

#[test]
fn ac268c_the_plan_has_each_kind_the_dry_run_has_with_its_count_and_writes_nothing() {
    type Case = (&'static str, fn(&Sandbox), &'static [&'static str]);
    let cases: [Case; 5] = [
        ("current", |_| {}, &[]),
        (
            "the manual, and what goes with it",
            |s| {
                s.write("AGENTS.md", OLDER);
                s.write("CLAUDE.md", OLDER);
                s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
                fs::remove_file(s.store().join(".agents/rules/consolidate.md")).expect("a rule file");
                s.synced_by("0.0.1", "2026-01-01T00:00:00Z");
            },
            &["4 files of your agent's manual", "1 record Pinax keeps of its version"],
        ),
        (
            "pages with milestones",
            |s| {
                s.write(HALL, &(fm("Hall", "project", "active", &[], "") + TO_BE_CODED));
                s.write("goals/sail.md", &(fm("Sail", "goal", "active", &[], "") + TO_BE_CODED));
            },
            &["2 pages, whose milestones get a code"],
        ),
        (
            "git's files, a folder and settings",
            |s| {
                let ignored = s.read(".gitignore");
                s.write(".gitignore", &format!("{ignored}drafts/\n"));
                s.write("pinax.toml", "[ui]\norder = [\"today\"]\n");
                fs::remove_dir_all(s.store().join("raw")).expect("a folder of the scaffold");
            },
            &[
                "1 file that tells git what to encrypt and what to leave out",
                "1 line you wrote in .gitignore, which moves to a file of this computer alone",
                "1 folder that is missing",
                "1 file that is missing",
                "1 file of settings, which loses what is no setting any more",
            ],
        ),
        (
            "of the form before",
            |s| {
                s.keeps_on_the_branch(&[(
                    "open/aaaaaaaa-0000-4000-8000-000000000001.toml",
                    Some("text = \"Ring the notary\"\nstate = \"open\"\n"),
                )]);
                s.is_of_23();
            },
            &["1 branch of tasks, which become files of your brain", "1 mark of the form your brain has"],
        ),
    ];
    for (which, change, changes) in cases {
        let s = synced();
        change(&s);
        s.pinax(&["reindex"]).ok();
        if !s.git(&["status", "--porcelain"]).ok().stdout.is_empty() {
            s.is_saved_as_it_is();
        }
        let before = stood(&s);
        let web = s.serve(&[]);
        let plan = web.asked_by(&s).get(SYNC);
        assert_eq!(plan, json!({"ready": {"changes": changes}}), "{which}");
        assert_eq!(changes.iter().map(|change| counted(change)).sum::<usize>(), steps(&s), "{which}: as the dry run");
        assert_eq!(stood(&s), before, "{which}: nothing is written");
    }
}

fn told(note: &Note) -> Value {
    json!({"line": note.line, "way": note.way()})
}

#[test]
fn ac268d_a_sync_makes_the_commit_the_command_makes_sends_it_and_tells_what_is_new_and_what_to_check() {
    let s = behind();
    s.bare_remote();
    let before = head(&s);
    let made = |s: &Sandbox| {
        let of = |args: &[&str]| s.git(args).ok().stdout;
        assert_eq!(of(&["rev-parse", "HEAD~1"]).trim(), before, "one commit");
        assert_eq!(of(&["status", "--porcelain"]), "");
        (of(&["log", "-1", "--format=%B"]), of(&["show", "--name-status", "--format=", "HEAD"]), s.tree())
    };
    let without_the_codes = |(message, files, tree): (String, String, BTreeMap<String, Vec<u8>>)| {
        let tree: BTreeMap<String, String> =
            tree.into_iter().map(|(path, text)| (path, without_codes(&String::from_utf8_lossy(&text)))).collect();
        (message, files, tree)
    };
    let command = s.pinax(&["sync"]).ok().stdout;
    let by_the_command = without_the_codes(made(&s));
    assert!(command.contains("check against the new manual:\n  PERSONAL.md\n"), "{command}");
    s.git(&["reset", "-q", "--hard", &before]).ok();
    s.git_in(&s.root().join("remote.git"), &["update-ref", "refs/heads/main", &before]).ok();
    s.git(&["fetch", "-q", "origin"]).ok();

    let git = s.watched_git();
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    let mut app = web.asked_by(&s);
    let said = app.post(SYNC, &Value::Null);
    assert_eq!(without_the_codes(made(&s)), by_the_command, "the same files, and the same message");
    git.has_pushed();
    assert_eq!(s.remote_head(), head(&s), "sent");
    let after = &said["synced"];
    assert_eq!(after["news"], json!(news()[..2].iter().map(told).collect::<Vec<_>>()), "{said}");
    assert_eq!(
        after["to_check"], "You wrote your own instructions in PERSONAL.md. Some may go against the new manual.",
        "{said}"
    );
    assert_eq!(after["besides"], json!([]), "{said}");
    assert_eq!(manual(&mut app), json!({"current": format!("Synced with Pinax {VERSION}.")}));

    let again = app.post(SYNC, &Value::Null);
    assert_eq!(
        again,
        json!({"synced": {"news": [], "to_check": null, "besides": [], "asks": false}}),
        "nothing is left to do"
    );
}

#[test]
fn ac268d_the_tasks_of_before_are_moved_and_their_branch_on_origin_goes_once_the_move_is_there() {
    let s = synced();
    let task = "open/aaaaaaaa-0000-4000-8000-000000000001.toml";
    s.keeps_on_the_branch(&[(task, Some("text = \"Ring the notary\"\nstate = \"open\"\n"))]);
    s.is_of_23();
    let remote = s.bare_remote();
    s.git(&["push", "-q", "--no-verify", "origin", pinax_spec::TASKS_BRANCH]).ok();
    let web = s.serve(&[]);
    let said = web.asked_by(&s).post(SYNC, &Value::Null);
    assert_eq!(said["synced"]["besides"], json!([]), "{said}");
    assert_eq!((s.committed_tasks(), s.read(".pinax-version")), (vec![task.to_owned()], "24\n".to_owned()));
    assert_eq!(s.remote_head(), head(&s), "sent");
    let left = s.git_in(&remote, &["for-each-ref", "--format=%(refname:short)"]).ok().stdout;
    assert_eq!(left, "main\n", "the branch of before is gone there");
}

#[test]
fn ac268d_what_the_command_says_besides_is_said_in_the_box_too_and_not_while_what_is_private_is_hidden() {
    let s = synced();
    fs::remove_file(s.store().join(".pinax-version")).expect("the stamp removed");
    s.write("AGENTS.md", OLDER);
    s.is_saved_as_it_is();
    s.write_local(&format!("[stores.\"{}\".ui]\norder = []\n", s.store().display()));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let said = app.post(SYNC, &Value::Null);
    let besides: Vec<&str> =
        said["synced"]["besides"].as_array().expect("lines").iter().filter_map(Value::as_str).collect();
    assert!(besides[0].starts_with("NOT stamped — check the store with `pinax check`"), "{besides:?}");
    assert!(besides.iter().any(|line| line.starts_with("delete by hand: ") && line.contains("local.toml")), "{said}");
    hides(&mut app, true);
    let said = app.post(SYNC, &Value::Null);
    let hidden =
        "There is more to say. What is private is hidden here: show it again, and run `pinax sync` to be told.";
    assert_eq!(said["synced"]["besides"], json!([hidden]), "{said}");
}

#[test]
fn ac268e_a_sync_the_command_refuses_is_refused_with_the_files_or_the_why_and_nothing_changed() {
    type Case = (&'static str, fn(&Sandbox), &'static str, bool);
    let cases: [Case; 4] = [
        (
            "two files not committed",
            |s| {
                s.write(HALL, "# Mine\n");
                s.write("log.md", "# Log\n");
            },
            "2 files hold changes that are not committed yet: log.md and projects/hall.md. If your agent is at work, \
             let it end first.",
            true,
        ),
        (
            "one file not committed",
            |s| s.write("log.md", "# Log\n"),
            "1 file holds changes that are not committed yet: log.md. If your agent is at work, let it end first.",
            true,
        ),
        (
            "a gate that is not installed",
            |s| fs::remove_file(s.store().join(".git/hooks/pre-commit")).expect("the hook"),
            "commit gate not installed: run `pinax hooks --install`",
            false,
        ),
        (
            "of a form no sync here starts from",
            |s| {
                s.write(".pinax-version", "22\n");
                s.is_saved_as_it_is();
            },
            "store is v22, and pinax sync starts at v23",
            false,
        ),
    ];
    for (which, change, says, is_uncommitted) in cases {
        let s = behind();
        change(&s);
        let before = stood(&s);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        let said = app.post(SYNC, &Value::Null);
        assert_eq!(stood(&s), before, "{which}: nothing is changed");
        let refused = &said["refused"];
        assert_eq!(refused["said"], says, "{which}: {said}");
        if is_uncommitted {
            assert_eq!(refused["detail"], Value::Null, "{which}");
            s.git(&["checkout", "--", "."]).ok();
            assert!(app.post(SYNC, &Value::Null)["synced"].is_object(), "{which}: tried again");
        } else {
            let command = s.pinax(&["sync"]).code(1).stderr;
            assert!(command.contains(says), "{which}: in the command's words: {command}");
        }
    }
}

#[test]
fn ac268d_each_file_the_command_names_to_check_is_named_and_none_when_nothing_is_a_person_s() {
    type Case = (&'static [&'static str], Value, Value);
    let cases: [Case; 2] = [
        (&[], Value::Null, Value::Null),
        (
            &["GEMINI.md", ".claude/mine.md", "CLAUDE.local.md"],
            json!(
                "You wrote your own instructions in .claude/mine.md, CLAUDE.local.md and GEMINI.md. Some may go \
                   against the new manual."
            ),
            json!("You wrote your own instructions in 3 files. Some may go against the new manual."),
        ),
    ];
    for (own, named, counted) in cases {
        let s = synced();
        s.write("AGENTS.md", OLDER);
        own.iter().for_each(|path| s.write(path, "# Mine\n"));
        s.is_saved_as_it_is();
        let before = head(&s);
        let command = s.pinax(&["sync"]).ok().stdout;
        assert!(own.iter().all(|path| command.contains(&format!("\n  {path}\n"))), "{command}");
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        for (is_hidden, says) in [(false, &named), (true, &counted)] {
            s.git(&["reset", "-q", "--hard", &before]).ok();
            hides(&mut app, is_hidden);
            let said = app.post(SYNC, &Value::Null);
            assert_eq!(said["synced"]["to_check"], *says, "{own:?}: {said}");
        }
    }
}

#[test]
fn ac268e_what_a_person_is_to_mend_by_git_or_the_gate_is_told_as_the_command_tells_it() {
    let s = behind();
    let git = s.git_that_refuses_a_commit();
    let before = stood(&s);
    let web = s.serve_with(&[("PINAX_GIT", &git.program)]);
    let mut app = web.asked_by(&s);
    let said = app.post(SYNC, &Value::Null);
    let part = |name: &str| said["refused"][name].as_str().unwrap_or_else(|| panic!("no {name}: {said}")).to_owned();
    assert!(part("said").contains("the store is as it was"), "{said}");
    assert!(part("detail").contains(GATE_SAID), "{said}");
    assert_eq!(stood(&s), before);
    hides(&mut app, true);
    let hidden = app.post(SYNC, &Value::Null);
    let told = "Nothing was changed. What is private is hidden here: show it again to be told what stopped it.";
    assert_eq!(hidden, json!({"refused": {"said": told, "detail": null}}));
}

#[test]
fn ac268e_a_sync_that_cannot_put_back_what_it_wrote_is_told_as_stopped_half_way_and_never_as_one_that_changed_nothing()
{
    let s = behind();
    let git = s.git_that_refuses_a_commit_and_shuts_the_store();
    let manual = s.read("AGENTS.md");
    let web = s.serve_with(&[("PINAX_GIT", &git)]);
    let said = web.asked_by(&s).post(SYNC, &Value::Null);
    fs::set_permissions(s.store(), Permissions::from_mode(0o755)).expect("the store can be written again");
    let part = |name: &str| said["halfway"][name].as_str().unwrap_or_else(|| panic!("no {name}: {said}"));
    assert!(part("said").contains("putting the store back failed too"), "{said}");
    assert!(part("detail").contains(GATE_SAID), "{said}");
    assert_ne!(s.read("AGENTS.md"), manual, "what it wrote is there still");
}

fn on_a_computer() -> Sandbox {
    let s = synced().with_timers();
    s.home_dir(".gemini");
    s
}

fn stands(said: &Value) -> [&Value; 3] {
    let agents = said["agents"].as_array().unwrap_or_else(|| panic!("no agents: {said}"));
    [&agents[0]["stands"], &agents[1]["stands"], &said["reminders"]]
}

#[test]
fn ac268f_what_is_connected_is_told_and_what_is_left_is_connected_in_any_run_with_a_store_that_is_open() {
    let s = on_a_computer();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = app.get(COMPUTER)["computer"]["connections"].clone();
    assert_eq!(stands(&shown), ["offered", "offered", "offered"], "{shown}");
    assert_eq!(app.get(STANDS), shown);
    let said = app.post(CONNECT, &json!({"agents": true, "reminders": true}));
    assert_eq!(stands(&said), ["connected", "connected", "connected"], "{said}");
    assert!(s.timers().running().is_some());
    assert_eq!(app.get(COMPUTER)["computer"]["connections"], said);
    let setup = s.pinax(&["setup", "--yes"]).ok().stdout;
    assert_eq!(setup.matches("nothing to change").count(), 3, "both agents and the reminders: {setup}");
}

#[test]
fn ac268f_what_home_manager_wrote_is_told_apart_and_is_never_written() {
    let s = on_a_computer();
    s.pinax(&["setup", "--yes"]).ok();
    is_marked_by(&manifest(&s, CLAUDE), "Home Manager");
    fs::remove_dir_all(s.home().join(ANTIGRAVITY)).expect("one that is not there");
    reminders_files(&s).iter().for_each(|file| is_marked_by(file, "Home Manager"));
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let shown = app.get(COMPUTER)["computer"]["connections"].clone();
    assert_eq!(stands(&shown), ["configured", "offered", "configured"], "{shown}");
    let of = |s: &Sandbox| fs::read_to_string(manifest(s, CLAUDE)).expect("its manifest");
    let before = (of(&s), s.timers().running());
    let said = app.post(CONNECT, &json!({"agents": true, "reminders": true}));
    assert_eq!(stands(&said), ["configured", "connected", "configured"], "{said}");
    assert_eq!((of(&s), s.timers().running()), before);
}

#[test]
fn ac268f_a_locked_store_has_no_page_of_this_computer_and_connects_nothing_until_it_is_open() {
    let s = locked_with_a_password().with_timers();
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = s.files_of_home();
    assert!(app.get(COMPUTER)["locked"].is_object());
    let all = json!({"agents": true, "reminders": true}).to_string();
    for (how, at, body) in [("GET", STANDS, ""), ("POST", CONNECT, all.as_str()), ("GET", SYNC, ""), ("POST", SYNC, "")]
    {
        assert_eq!(app.answer(how, at, body).status, 404, "{how} {at}");
    }
    assert_eq!((s.files_of_home(), s.timers().running()), (before, None));
    assert!(app.post("/api/start/open", &json!({ "password": PASSWORD }))["opened"].is_object());
    assert_eq!(app.get(COMPUTER)["computer"]["connections"]["reminders"], "offered");
    assert_eq!(app.answer("POST", CONNECT, &all).status, 200);
    assert!(s.timers().running().is_some());
}

#[test]
fn ac276d_a_sync_says_to_ask_of_reports_until_somebody_answered_either_way() {
    for on in [true, false] {
        let s = behind();
        s.wants_reports(None);
        let web = s.serve(&[]);
        let mut app = web.asked_by(&s);
        for what in ["a sync that changes something", "one with nothing to do", "asked again: nobody answered"] {
            let said = app.post(SYNC, &Value::Null);
            assert_eq!(said["synced"]["asks"], true, "{what}: {said}");
            assert_eq!(said["synced"]["besides"], json!([]), "{what}: the page asks, in its own words");
        }
        let answer = app.post("/api/reports/wanted", &json!({ "on": on }));
        assert!(answer["made"].is_object(), "{answer}");
        assert_eq!(s.pinax(&["report", "--json"]).ok().json()["wanted"], on, "either is kept");
        let said = app.post(SYNC, &Value::Null);
        assert_eq!(said["synced"]["asks"], false, "{on}: {said}");
    }
}

#[test]
fn ac276d_nothing_is_asked_after_a_sync_that_was_refused_or_while_the_settings_have_a_mistake() {
    let s = behind();
    s.wants_reports(None);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let hall = s.read(HALL);
    s.write(HALL, "# Not saved\n");
    let said = app.post(SYNC, &Value::Null);
    assert!(said["refused"].is_object() && said["synced"].is_null(), "{said}");
    s.write(HALL, &hall);
    assert_eq!(app.post(SYNC, &Value::Null)["synced"]["asks"], true);
    s.write("pinax.toml", "[quiet]\nfocus = -1\n");
    s.is_saved_as_it_is();
    let said = app.post(SYNC, &Value::Null);
    assert_eq!(said["synced"]["asks"], false, "an answer could not be kept: {said}");
}
