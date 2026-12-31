use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Run, Sandbox};

fn bare() -> Sandbox {
    let s = Sandbox::new();
    fs::create_dir_all(s.store()).expect("setting up the test: the store's directory");
    s
}

fn notify(s: &Sandbox, mode: &str, now: &str) -> Run {
    s.pinax_with_env(&["notify", mode], "PINAX_NOW", now)
}

fn claim(s: &Sandbox, now: &str) -> Run {
    notify(s, "--claim", now)
}

fn status(s: &Sandbox, now: &str) -> Run {
    notify(s, "--status", now)
}

fn ledger(s: &Sandbox) -> PathBuf {
    s.home().join(".local/state/pinax/notify.json")
}

fn key(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("setting up the test: the store resolved").display().to_string()
}

fn plant_ledger(s: &Sandbox, text: &str) {
    let path = ledger(s);
    fs::create_dir_all(path.parent().expect("a parent")).expect("setting up the test: the state directory");
    fs::write(&path, text).expect("setting up the test: the ledger");
}

fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

#[test]
fn the_claim_follows_the_slot_rule() {
    let s = bare();
    for (now, code) in [
        ("2026-12-01T11:00", 3),
        ("2026-12-07T09:59", 3),
        ("2026-12-07T10:05", 0),
        ("2026-12-07T10:20", 3),
        ("2026-12-15T08:00", 0),
        ("2026-12-15T08:15", 3),
    ] {
        let run = claim(&s, now);
        assert_eq!(run.code, code, "claim at {now}\nstderr:\n{}", run.stderr);
        assert_eq!(run.stdout, "");
    }
}

#[test]
fn a_first_run_fires_todays_slot_alone() {
    let s = bare();
    claim(&s, "2026-12-07T23:00").code(0);
    let s = bare();
    claim(&s, "2026-12-08T11:00").code(3);
}

#[test]
fn dst_spring_forward() {
    let s = bare().in_zone("CET-1CEST,M3.5.0,M10.5.0/3");
    s.write_local(&format!("[stores.\"{}\".notify]\ndays = [\"sun\"]\nat = \"02:30\"\n", s.store().display()));
    let instants = ["2027-03-28T00:59Z", "2027-03-28T01:00Z", "2027-03-28T01:15Z"];
    let codes: Vec<i32> = instants.iter().map(|i| claim(&s, i).code).collect();
    assert_eq!(codes, [3, 0, 3]);
    fs::remove_file(ledger(&s)).expect("the ledger");
    let s = s.in_zone("UTC");
    let codes: Vec<i32> = instants.iter().map(|i| claim(&s, i).code).collect();
    assert_eq!(codes, [3, 3, 3]);
    claim(&s, "2027-03-28T02:31Z").code(0);
}

#[test]
fn the_claim_takes_its_schedule_from_the_config() {
    let s = bare();
    let mine = format!("[stores.\"{}\".notify]\n", s.store().display());
    let fresh = |store: Option<&str>, local: Option<&str>| {
        for p in [s.store().join("pinax.toml"), ledger(&s), s.local_toml()] {
            let _ = fs::remove_file(p);
        }
        if let Some(text) = store {
            s.write("pinax.toml", text);
        }
        if let Some(text) = local {
            s.write_local(text);
        }
    };
    fresh(Some("[notify]\ndays = [\"tue\"]\nat = \"09:30\"\n"), None);
    claim(&s, "2026-12-07T10:05").code(3);
    claim(&s, "2026-12-08T09:31").code(0);
    s.write_local(&format!("{mine}days = [\"wed\"]\n"));
    claim(&s, "2026-12-09T09:31").code(0);

    fresh(None, Some(&format!("{mine}enabled = false\n")));
    claim(&s, "2026-12-07T10:05").code(3);
    s.write("pinax.toml", "[notify]\nbogus = 1\n");
    claim(&s, "2026-12-07T10:05").code(3);

    fresh(Some("[notify]\ndays = [\"tue\"]\nbogus = 1\n"), None);
    claim(&s, "2026-12-01T09:31").code(3);
    claim(&s, "2026-12-07T10:05").code(0);
    claim(&s, "2026-12-07T10:06").code(3);

    fresh(
        Some("[notify]\ndays = [\"tue\"]\nat = \"09:30\"\n"),
        Some("[stores.\"/some/other/store\".notify]\nat = \"9:30\"\n"),
    );
    claim(&s, "2026-12-08T09:31").code(0);
    let run = status(&s, "2026-12-08T09:32").ok();
    assert!(run.stdout.contains("schedule:      tue at 09:30 (local time), repeat always\n"), "{}", run.stdout);
    let config = run.stdout.lines().find(|l| l.starts_with("config:        ")).expect("a config line");
    assert!(config.contains("stores.\"/some/other/store\": notify.at"), "{config}");
    assert!(config.ends_with(" — see `pinax config --check`"), "{config}");
}

#[test]
fn concurrent_claims_give_exactly_one_zero() {
    let s = bare();
    let runs: Vec<_> = (0..4).map(|_| s.start(&[("PINAX_NOW", "2026-12-21T10:01")], &["notify", "--claim"])).collect();
    let mut codes: Vec<i32> = runs.into_iter().map(|r| r.finish().code).collect();
    codes.sort_unstable();
    assert_eq!(codes, [0, 3, 3, 3]);
}

#[test]
fn the_ledger_is_keyed_by_store_sorted_and_written_whole() {
    let s = bare();
    claim(&s, "2026-12-07T10:05").code(0);
    let text = fs::read_to_string(ledger(&s)).expect("the ledger");
    let want = format!(
        "{{\n  \"schema\": 1,\n  \"stores\": {{\n    \"{}\": {{\n      \"claimed_at\": \"2026-12-07T10:05:00\",\n      \
         \"claimed_slot\": \"2026-12-07T10:00\"\n    }}\n  }}\n}}\n",
        key(&s)
    );
    assert_eq!(text, want);
    let mut names: Vec<String> = fs::read_dir(ledger(&s).parent().expect("a parent"))
        .expect("the state directory")
        .map(|e| e.expect("an entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["notify.json", "notify.lock"]);
}

#[test]
fn the_ledger_keeps_what_it_does_not_know() {
    let s = bare();
    plant_ledger(
        &s,
        &format!(
            "{{\"stores\": {{\"{}\": {{\"sent\": [\"ab\"], \"note\": 5, \"claimed_slot\": \"2026-11-30T10:00\"}}, \
             \"~other\": {{}}}}, \"extra\": \"x\", \"schema\": 1}}",
            key(&s)
        ),
    );
    claim(&s, "2026-12-07T10:05").code(0);
    let text = fs::read_to_string(ledger(&s)).expect("the ledger");
    let want = format!(
        "{{\n  \"extra\": \"x\",\n  \"schema\": 1,\n  \"stores\": {{\n    \"{}\": {{\n      \
         \"claimed_at\": \"2026-12-07T10:05:00\",\n      \"claimed_slot\": \"2026-12-07T10:00\",\n      \"note\": 5,\n      \
         \"sent\": [\n        \"ab\"\n      ]\n    }},\n    \"~other\": {{}}\n  }}\n}}\n",
        key(&s)
    );
    assert_eq!(text, want);
}

#[test]
fn the_ledger_is_under_xdg_state_home_when_it_is_set() {
    let s = bare();
    let state = s.root().join("state");
    let s = s.with_env("XDG_STATE_HOME", state.to_str().expect("UTF-8"));
    claim(&s, "2026-12-07T10:05").code(0);
    assert!(state.join("pinax/notify.json").is_file());
    assert!(!ledger(&s).exists());
    let s = s.with_env("XDG_STATE_HOME", "");
    claim(&s, "2026-12-07T10:05").code(0);
    assert!(ledger(&s).is_file());
}

#[test]
fn the_status() {
    let s = bare();
    claim(&s, "2026-12-07T10:05").code(0);
    let run = status(&s, "2026-12-08T12:00").ok();
    assert_eq!(
        run.stdout,
        format!(
            "store:         {}\nnotifications: enabled\nschedule:      mon at 10:00 (local time), repeat always\n\
             last claimed:  2026-12-07T10:00 (claimed 2026-12-07T10:05:00)\ndue now:       no\n\
             next slot:     2026-12-14T10:00\nstate file:    {}\n",
            s.store().display(),
            ledger(&s).display()
        )
    );
}

#[test]
fn the_status_of_a_store_never_claimed_and_of_one_disabled() {
    let s = bare();
    let run = status(&s, "2026-12-07T10:05").ok();
    assert!(
        run.stdout.contains("last claimed:  never\ndue now:       yes\nnext slot:     2026-12-14T10:00\n"),
        "{}",
        run.stdout
    );
    assert!(!ledger(&s).exists(), "the status writes nothing");
    s.write_local(&format!("[stores.\"{}\".notify]\nenabled = false\nrepeat = \"change\"\n", s.store().display()));
    let run = status(&s, "2026-12-07T10:05").ok();
    assert_eq!(
        run.stdout,
        format!(
            "store:         {}\nnotifications: disabled\nschedule:      mon at 10:00 (local time), repeat change\n\
             last claimed:  never\nstate file:    {}\n",
            s.store().display(),
            ledger(&s).display()
        )
    );
}

#[test]
fn a_bad_ledger_is_an_error_and_stays() {
    let s = bare();
    let bad_slot = format!("{{\"schema\": 1, \"stores\": {{\"{}\": {{\"claimed_slot\": \"next monday\"}}}}}}", key(&s));
    let sent = format!("{{\"schema\": 1, \"stores\": {{\"{}\": {{\"sent\": [{{}}]}}}}}}", key(&s));
    let path = ledger(&s).display().to_string();
    let not_a_ledger = format!("pinax notify: {path}: not a pinax notify state file — delete it to start over");
    let not_json = format!("pinax notify: {path}: not valid JSON (");
    let cases = [
        ("garbage\n", not_json.clone()),
        ("{", not_json.clone()),
        ("[1]", not_a_ledger.clone()),
        ("{\"schema\": 1}", not_a_ledger.clone()),
        (sent.as_str(), not_a_ledger.clone()),
        (bad_slot.as_str(), not_a_ledger.clone()),
    ];
    for (text, says) in cases {
        plant_ledger(&s, text);
        for run in [claim(&s, "2026-12-07T10:05"), status(&s, "2026-12-08T12:00")] {
            assert_eq!((run.code, run.stdout.as_str()), (1, ""), "{text}: {}", run.stderr);
            let lines = said(&run);
            assert!(lines.len() == 1 && lines[0].starts_with(&says), "{text}: {lines:?}");
            if says == not_json {
                assert!(lines[0].ends_with(") — delete it to start over"), "{lines:?}");
            }
        }
        assert_eq!(fs::read_to_string(ledger(&s)).expect("the ledger"), text, "not overwritten");
    }
    fs::remove_file(ledger(&s)).expect("the ledger");
    fs::create_dir(ledger(&s)).expect("a directory in its place");
    for run in [claim(&s, "2026-12-07T10:05"), status(&s, "2026-12-08T12:00")] {
        assert_eq!((run.code, run.stdout.as_str()), (1, ""));
        let lines = said(&run);
        assert!(
            lines.len() == 1 && lines[0].starts_with(&format!("pinax notify: {path}: cannot be read: ")),
            "{lines:?}"
        );
    }
    assert!(ledger(&s).is_dir());
}

#[test]
fn a_mode_is_required_and_goes_alone() {
    let s = bare();
    s.pinax(&["notify"]).code(2);
    s.pinax(&["notify", "--claim", "--status"]).code(2);
}

#[track_caller]
fn sent(s: &Sandbox, now: &str) -> (i32, Vec<String>) {
    let run = s.pinax_with_env(&["health", "--notify", "--no-fetch"], "PINAX_NOW", now);
    assert!(run.code == 0 || run.code == 1, "health --notify at {now}: {}\n{}", run.code, run.stderr);
    (run.code, run.stdout.lines().map(str::to_owned).collect())
}

fn capture(s: &Sandbox) {
    s.write("raw/inbox/2026-12-01-1000-e-0000abce.md", "a capture\n");
}

#[test]
fn the_repeat_policy_over_a_sequence_of_runs() {
    let s = clean_store("2026-12-09T09:00:00Z");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    let first = sent(&s, "2026-12-09T09:30");
    assert_eq!(first, (1, vec!["1 overdue".to_owned()]));
    assert_eq!(sent(&s, "2026-12-09T09:31"), first);
    fs::remove_file(ledger(&s)).expect("always remembers what it sent");
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    assert_eq!(sent(&s, "2026-12-09T09:32"), (1, vec!["new: 1 overdue".to_owned()]));
    let text = fs::read_to_string(ledger(&s)).expect("the ledger");
    assert!(!text.contains("overdue"), "the ledger holds no token text: {text}");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("the ledger is JSON");
    assert_eq!(doc["stores"][key(&s)]["sent"], serde_json::json!(["de89374cf43907e2"]));
    assert!(text.contains(&format!("\"{}\"", key(&s))), "{text}");
    assert_eq!(sent(&s, "2026-12-09T09:33"), (0, vec![]));
    capture(&s);
    assert_eq!(
        sent(&s, "2026-12-09T09:34"),
        (1, vec!["1 overdue".to_owned(), "new: inbox 1 pending (oldest 8d)".to_owned()])
    );
    s.write("projects/o1.md", &page("O1", "project", "done", "2026-12-01", &[("due", "2026-12-05")]));
    assert_eq!(sent(&s, "2026-12-09T09:35"), (1, vec!["inbox 1 pending (oldest 8d)".to_owned()]));
    assert_eq!(sent(&s, "2026-12-09T09:36"), (0, vec![]));
    s.write("projects/o2.md", &project("O2", &[("due", "2026-12-05")]));
    assert_eq!(
        sent(&s, "2026-12-09T09:37"),
        (1, vec!["new: 1 overdue".to_owned(), "inbox 1 pending (oldest 8d)".to_owned()])
    );
}

#[test]
fn an_age_that_moves_is_not_a_change() {
    let s = clean_store("2026-12-09T09:00:00Z");
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    capture(&s);
    assert_eq!(sent(&s, "2026-12-09T09:32"), (1, vec!["new: inbox 1 pending (oldest 8d)".to_owned()]));
    for day in ["2026-12-10", "2026-12-11"] {
        assert_eq!(sent(&s, &format!("{day}T09:32")), (0, vec![]), "{day}");
    }
}

#[test]
fn a_bad_ledger_under_change_is_healths_internal_error() {
    let s = clean_store("2026-12-09T09:00:00Z");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    plant_ledger(&s, "{");
    let run = s.pinax_with_env(&["health", "--notify", "--no-fetch"], "PINAX_NOW", "2026-12-09T09:30");
    assert_eq!((run.code, run.stdout.as_str()), (2, ""), "{}", run.stderr);
    let lines = said(&run);
    assert!(lines.len() == 1 && lines[0].starts_with("pinax health: internal error: "), "{lines:?}");
    assert!(lines[0].contains("notify.json: not valid JSON"), "{lines:?}");
    assert_eq!(fs::read_to_string(ledger(&s)).expect("the ledger"), "{");
    s.write("pinax.toml", "");
    assert_eq!(sent(&s, "2026-12-09T09:31"), (1, vec!["1 overdue".to_owned()]));
    assert_eq!(fs::read_to_string(ledger(&s)).expect("the ledger"), "{");
}

#[test]
fn a_locked_store_is_sent_once_per_change() {
    let s = Sandbox::new().at("2026-12-09T09:00:00Z");
    s.locked_store();
    let locked = "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs its key file: --key-file <file>)";
    assert_eq!(sent(&s, "2026-12-09T09:30"), (1, vec![format!("new: {locked}")]));
    assert_eq!(sent(&s, "2026-12-09T09:31"), (0, vec![]));
}

const DUE: &str = "2026-12-07T10:05";

const HEALTH_FAILED: &str = "pinax health failed — run: pinax health";

const CLAIM_FAILED: &str = "pinax notify failed — run: pinax notify --status";

fn sender(s: &Sandbox, name: &str, does: &str) -> String {
    let at = s.root().join(name);
    fs::write(&at, format!("#!/bin/sh\n{does}\n")).expect("setting up the test: a sender");
    fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).expect("setting up the test: a sender's mode");
    at.to_str().expect("UTF-8").to_owned()
}

fn show(s: &Sandbox, now: &str) -> (Run, Option<Vec<String>>) {
    let given = s.root().join("given");
    let _ = fs::remove_file(&given);
    let sender = sender(s, "sender", &format!("printf '%s\\0' \"$@\" > '{}'", given.display()));
    let run = s.pinax_with_env(&["notify", "--show", "--", &sender, "--title", "of mine"], "PINAX_NOW", now);
    let given = fs::read_to_string(given).ok();
    (run, given.map(|given| given.split_terminator('\0').map(str::to_owned).collect()))
}

#[track_caller]
fn shows(s: &Sandbox, now: &str, message: Option<&str>) {
    let (run, given) = show(s, now);
    let want = message.map(|message| ["--title", "of mine", message].map(str::to_owned).to_vec());
    assert_eq!((run.code, run.stdout.as_str(), given), (0, "", want), "at {now}: {}", run.stderr);
}

fn overdue(s: &Sandbox) {
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
}

#[test]
fn ac196a_show_claims_a_due_slot_and_gives_the_command_its_message_last() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    shows(&s, "2026-12-07T09:59", None);
    shows(&s, DUE, Some("1 overdue"));
    claim(&s, DUE).code(3);
    shows(&s, "2026-12-07T10:20", None);
    capture(&s);
    shows(&s, "2026-12-14T10:00", Some("1 overdue\ninbox 1 pending (oldest 13d)"));
}

#[test]
fn ac196a_show_says_nothing_of_a_store_that_needs_nothing_yet_claims_its_slot() {
    let s = clean_store("2026-12-07T10:05:00Z");
    shows(&s, DUE, None);
    claim(&s, DUE).code(3);
    let none = bare();
    shows(&none, DUE, None);
    claim(&none, DUE).code(3);
}

#[test]
fn ac196a_show_keeps_to_the_repeat_policy_and_to_what_is_switched_off() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    shows(&s, DUE, Some("new: 1 overdue"));
    shows(&s, "2026-12-14T10:05", None);
    claim(&s, "2026-12-14T10:05").code(3);
    s.write("pinax.toml", "[notify]\nenabled = false\n");
    shows(&s, "2026-12-21T10:05", None);
}

#[test]
fn ac196a_show_says_that_the_claim_failed() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    plant_ledger(&s, "{");
    shows(&s, DUE, Some(CLAIM_FAILED));
    let (run, _) = show(&s, DUE);
    assert!(said(&run).iter().any(|line| line.contains("not valid JSON")), "and why, on stderr: {}", run.stderr);
    fs::remove_file(ledger(&s)).expect("the ledger");
    shows(&s, "no day", Some(CLAIM_FAILED));
}

#[test]
fn ac196a_show_says_that_the_health_failed_once_its_slot_was_claimed() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    s.bare_remote();
    let spoils =
        format!("case \" $* \" in *' fetch '*) echo '{{' > '{}' ;; esac; exec git \"$@\"", ledger(&s).display());
    let git = sender(&s, "git-that-spoils", &spoils);
    let s = s.with_env("PINAX_GIT", &git);
    shows(&s, DUE, Some(HEALTH_FAILED));
    assert_eq!(fs::read_to_string(ledger(&s)).expect("the ledger"), "{\n", "claimed first, then spoiled");
}

#[test]
fn ac196a_show_asks_the_remote_once_when_a_slot_is_due_and_never_when_none_is() {
    let s = clean_store("2026-12-07T10:05:00Z").counting_programs();
    s.bare_remote();
    for (now, wanted) in [("2026-12-07T09:59", 0), (DUE, 1), (DUE, 0)] {
        let _ = s.programs_started();
        show(&s, now).0.ok();
        let fetches = s.programs_started().into_iter().filter(|program| program.contains(" fetch ")).count();
        assert_eq!(fetches, wanted, "at {now}");
    }
}

const NO_GIT: &str = "the reminders do not find git — in a terminal that finds it, run: pinax setup";

#[test]
fn ac239a_show_names_a_git_it_does_not_find_and_how_it_is_put_right() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    let without_git = s.path_without("git");
    let s = s.with_env("PATH", &without_git);
    shows(&s, DUE, Some(NO_GIT));
    shows(&s, "2026-12-14T10:05", Some(NO_GIT));
    shows(&s, "2026-12-14T10:20", None);
}

fn encrypted() -> Sandbox {
    let s = Sandbox::new().at("2026-12-07T10:05:00Z");
    s.crypt_store();
    s.install_hooks();
    overdue(&s);
    s
}

#[test]
fn ac239a_show_names_a_git_crypt_that_is_not_where_the_store_s_filter_looks_for_it() {
    let s = encrypted();
    let gone = s.root().join("gone/git-crypt");
    let gone = gone.to_str().expect("UTF-8");
    for (key, verb) in [("filter.git-crypt.clean", "clean"), ("filter.git-crypt.smudge", "smudge")] {
        s.git(&["config", key, &format!("\"{gone}\" {verb}")]).ok();
    }
    let says = format!("new: git-crypt is not at {gone}, where the store looks for it — run `pinax encrypt --repoint`");
    shows(&s, DUE, Some(&says));
}

#[test]
fn ac239a_show_looks_for_no_git_crypt_and_no_gpg_on_path_and_misses_neither() {
    let shown = |s: &Sandbox| show(s, DUE).1.expect("a message");
    let with_both = shown(&encrypted());
    for missing in ["git-crypt", "gpg"] {
        let s = encrypted();
        let path = s.path_without(missing);
        assert_eq!(shown(&s.with_env("PATH", &path)), with_both, "without {missing}");
    }
}

#[test]
fn ac196a_show_tells_of_a_locked_store_once() {
    let s = Sandbox::new().at("2026-12-07T10:05:00Z");
    s.locked_store();
    let locked = "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs its key file: --key-file <file>)";
    shows(&s, DUE, Some(&format!("new: {locked}")));
    shows(&s, "2026-12-14T10:05", None);
}

#[test]
fn ac196a_a_message_that_cannot_be_shown_is_said_and_exits_1() {
    let fails = |s: &Sandbox| sender(s, "fails", "echo 'no screen to show it on' >&2; exit 3");
    let missing = |s: &Sandbox| s.root().join("no-such-sender").to_str().expect("UTF-8").to_owned();
    type Made<'a> = &'a dyn Fn(&Sandbox) -> String;
    for (made, why) in [(&fails as Made<'_>, "no screen to show it on"), (&missing, "no-such-sender")] {
        for now in [DUE, "no day"] {
            let s = clean_store("2026-12-07T10:05:00Z");
            overdue(&s);
            let sender = made(&s);
            let run = s.pinax_with_env(&["notify", "--show", "--", &sender], "PINAX_NOW", now).code(1);
            assert!(run.stderr.contains(why), "{now}: {}", run.stderr);
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ac196a_with_no_command_the_message_is_a_notification_of_the_desktop() {
    let (s, desktop) = clean_store("2026-12-07T10:05:00Z").with_a_desktop();
    overdue(&s);
    capture(&s);
    s.pinax_with_env(&["notify", "--show"], "PINAX_NOW", "2026-12-07T09:00").ok();
    assert_eq!(desktop.shown(), []);
    s.pinax_with_env(&["notify", "--show"], "PINAX_NOW", DUE).ok();
    let shown = desktop.shown();
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((shown[0].app.as_str(), shown[0].title.as_str()), ("pinax", "pinax"));
    assert_eq!(shown[0].text, "1 overdue\ninbox 1 pending (oldest 6d)");

    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    let run = s.pinax_with_env(&["notify", "--show"], "PINAX_NOW", DUE).code(1);
    let lines = said(&run);
    assert!(lines.len() == 1 && lines[0].contains("the desktop shows no notification ("), "and why: {lines:?}");
}

#[test]
fn ac196a_show_goes_alone_and_a_command_goes_with_it() {
    let s = clean_store("2026-12-07T10:05:00Z");
    overdue(&s);
    s.pinax(&["notify", "--show", "--claim"]).code(2);
    s.pinax(&["notify", "--status", "--", "true"]).code(2);
    s.pinax(&["notify", "--claim", "--", "true"]).code(2);
    claim(&s, DUE).code(0);
    s.pinax(&["notify", "--show"]).ok();
}
