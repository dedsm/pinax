//! `pinax notify --claim|--status` and the repeat policy of `pinax health --notify` (E12 ST29; brain.py 9712–9959): a
//! slot is each day in `notify.days` at `notify.at`, in local wall-clock time; a claim is due when the latest slot not
//! after now is later than the last one claimed (a missed slot fires once, a first run only today's, a slot a DST
//! change skips at the first reading after it); the ledger is `$XDG_STATE_HOME/pinax/notify.json` (else
//! `~/.local/state/pinax/`), keyed by the store's real path, changed under a lock on `notify.lock` and replaced whole;
//! a ledger it cannot use is an error that leaves it as it was. Under `notify.repeat = change` a notification is sent
//! when its set of tokens (each a key and a count) differs from the last one's, a token not in it marked `new:`.
//! The cases are brain's test_fast_notify (Claim, HealthNotify), renamed by the glossary; its slot rule and marking
//! cases are the attention crate's unit tests.

use std::fs;
use std::path::PathBuf;

use pinax_spec::workload::{clean_store, page, project};
use pinax_spec::{Run, Sandbox};

/// A store directory with no git: notify needs none.
fn bare() -> Sandbox {
    let s = Sandbox::new();
    fs::create_dir_all(s.store()).expect("setting up the test: the store's directory");
    s
}

/// `pinax notify <mode>` at `now` (local time unless it gives an offset).
fn notify(s: &Sandbox, mode: &str, now: &str) -> Run {
    s.pinax_with_env(&["notify", mode], "PINAX_NOW", now)
}

fn claim(s: &Sandbox, now: &str) -> Run {
    notify(s, "--claim", now)
}

fn status(s: &Sandbox, now: &str) -> Run {
    notify(s, "--status", now)
}

/// Where the ledger is with no XDG_STATE_HOME: under the sandbox's home.
fn ledger(s: &Sandbox) -> PathBuf {
    s.home().join(".local/state/pinax/notify.json")
}

/// The store's real path: the ledger's key.
fn key(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("setting up the test: the store resolved").display().to_string()
}

/// Writes `text` as the ledger, making its directory.
fn plant_ledger(s: &Sandbox, text: &str) {
    let path = ledger(s);
    fs::create_dir_all(path.parent().expect("a parent")).expect("setting up the test: the state directory");
    fs::write(&path, text).expect("setting up the test: the ledger");
}

/// The lines of stderr that are not the fixed clock's note.
fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

// -- the claim ---------------------------------------------------------------------------------------------------------

#[test]
fn the_claim_follows_the_slot_rule() {
    // the built-in schedule: Mondays at 10:00 (2026-12-07 is a Monday)
    let s = bare();
    for (now, code) in [
        ("2026-12-01T11:00", 3), // a first run on a day not in the list
        ("2026-12-07T09:59", 3), // before `at`
        ("2026-12-07T10:05", 0),
        ("2026-12-07T10:20", 3), // twice in one slot
        ("2026-12-15T08:00", 0), // a missed slot fires once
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
    // The instants are in UTC, so the local wall-clock reading comes from TZ: in Central European Time 01:00Z on
    // 2027-03-28 is 03:00 CEST, the first reading after the skipped 02:30; in UTC it is 01:00, before the slot. The
    // same three instants, two answers.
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
    // pinax.toml's schedule, then local.toml's
    fresh(Some("[notify]\ndays = [\"tue\"]\nat = \"09:30\"\n"), None);
    claim(&s, "2026-12-07T10:05").code(3); // Monday: not a day
    claim(&s, "2026-12-08T09:31").code(0); // Tuesday
    s.write_local(&format!("{mine}days = [\"wed\"]\n"));
    claim(&s, "2026-12-09T09:31").code(0); // local.toml wins

    // disabled in local.toml, even with pinax.toml broken
    fresh(None, Some(&format!("{mine}enabled = false\n")));
    claim(&s, "2026-12-07T10:05").code(3);
    s.write("pinax.toml", "[notify]\nbogus = 1\n");
    claim(&s, "2026-12-07T10:05").code(3);

    // an invalid pinax.toml: the built-in schedule, and it still claims
    fresh(Some("[notify]\ndays = [\"tue\"]\nbogus = 1\n"), None);
    claim(&s, "2026-12-01T09:31").code(3); // Tuesday: the built-in is Monday
    claim(&s, "2026-12-07T10:05").code(0);
    claim(&s, "2026-12-07T10:06").code(3); // and it did claim

    // another store's broken table changes nothing here, and the status names it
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

// -- the ledger and the status -------------------------------------------------------------------------------------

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
    // `~other` sorts after every absolute path, wherever the sandbox is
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
    // an unreadable ledger: a directory in its place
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

// -- health --notify's repeat policy ---------------------------------------------------------------------------------

/// `pinax health --notify --no-fetch` at `now`, which must exit 0 or 1: its status and its lines.
#[track_caller]
fn sent(s: &Sandbox, now: &str) -> (i32, Vec<String>) {
    let run = s.pinax_with_env(&["health", "--notify", "--no-fetch"], "PINAX_NOW", now);
    assert!(run.code == 0 || run.code == 1, "health --notify at {now}: {}\n{}", run.code, run.stderr);
    (run.code, run.stdout.lines().map(str::to_owned).collect())
}

/// A capture of 2026-12-01 in the inbox.
fn capture(s: &Sandbox) {
    s.write("raw/inbox/2026-12-01-1000-e-0000abce.md", "a capture\n");
}

#[test]
fn the_repeat_policy_over_a_sequence_of_runs() {
    let s = clean_store("2026-12-09T09:00:00Z");
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
    // always (the default): every token, every time, nothing marked
    let first = sent(&s, "2026-12-09T09:30");
    assert_eq!(first, (1, vec!["1 overdue".to_owned()]));
    assert_eq!(sent(&s, "2026-12-09T09:31"), first);
    // what those runs sent is remembered too: start the change policy afresh
    fs::remove_file(ledger(&s)).expect("always remembers what it sent");
    s.write("pinax.toml", "[notify]\nrepeat = \"change\"\n");
    // the first run sends, every token new
    assert_eq!(sent(&s, "2026-12-09T09:32"), (1, vec!["new: 1 overdue".to_owned()]));
    let text = fs::read_to_string(ledger(&s)).expect("the ledger");
    assert!(!text.contains("overdue"), "the ledger holds no token text: {text}");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("the ledger is JSON");
    // the token's id: the first 16 hex digits of sha256("overdue\01")
    assert_eq!(doc["stores"][key(&s)]["sent"], serde_json::json!(["de89374cf43907e2"]));
    assert!(text.contains(&format!("\"{}\"", key(&s))), "{text}");
    // an identical run sends nothing
    assert_eq!(sent(&s, "2026-12-09T09:33"), (0, vec![]));
    // a new token is marked, the old one is not
    capture(&s);
    assert_eq!(
        sent(&s, "2026-12-09T09:34"),
        (1, vec!["1 overdue".to_owned(), "new: inbox 1 pending (oldest 8d)".to_owned()])
    );
    // a token that clears while another remains is a change
    s.write("projects/o1.md", &page("O1", "project", "done", "2026-12-01", &[("due", "2026-12-05")]));
    assert_eq!(sent(&s, "2026-12-09T09:35"), (1, vec!["inbox 1 pending (oldest 8d)".to_owned()]));
    // then nothing
    assert_eq!(sent(&s, "2026-12-09T09:36"), (0, vec![]));
    // a token that clears and returns is new again, the workload first
    s.write("projects/o2.md", &project("O2", &[("due", "2026-12-05")]));
    assert_eq!(
        sent(&s, "2026-12-09T09:37"),
        (1, vec!["new: 1 overdue".to_owned(), "inbox 1 pending (oldest 8d)".to_owned()])
    );
}

#[test]
fn an_age_that_moves_is_not_a_change() {
    // one inbox capture and nothing else changing: the inbox token's text carries its age ("oldest 8d", then "9d"),
    // which must not make every day's notification new again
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
    // health --notify reads and writes the ledger then: one it cannot use is health's internal error (nothing on
    // stdout), which the notifier reports in place of a silent or partial message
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
    // under always remembering is best effort: the notification goes out, the ledger stays as it was
    s.write("pinax.toml", "");
    assert_eq!(sent(&s, "2026-12-09T09:31"), (1, vec!["1 overdue".to_owned()]));
    assert_eq!(fs::read_to_string(ledger(&s)).expect("the ledger"), "{");
}

#[test]
fn a_locked_store_is_sent_once_per_change() {
    // a locked store's configuration is ciphertext, so its repeat policy is unknown: its notification goes as under
    // `change`, whatever the default
    let s = Sandbox::new().at("2026-12-09T09:00:00Z").with_dstask();
    s.locked_store();
    let locked =
        "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs your GPG key)";
    assert_eq!(sent(&s, "2026-12-09T09:30"), (1, vec![format!("new: {locked}")]));
    assert_eq!(sent(&s, "2026-12-09T09:31"), (0, vec![]));
}
