//! `pinax health [--stale N] [--no-fetch] [--json] [--class store|workload] [--hook|--notify]` and the store tokens
//! (E12 ST27; brain.py 6893–6992, 8485–8616, 8617–8921 the store tokens, 9512–9711 `health`): the briefing's tokens
//! (the store's upkeep: encryption, version_drift, hooks, config, unverified, inbox, log_quiet, log_size, undigested,
//! digest_drift, unreadable, links, now_rot, behind and ahead, dstask, dstask_unmatched, clock, locked) beside the
//! workload's, the remote's state (a fetch bounded by PINAX_FETCH_TIMEOUT, ahead and behind, fetched_at), the
//! pinax.health/1 document, the hook's text and the notification's, the exit statuses, and the locked and empty
//! documents day and health share. The cases are test_fast_day's (Hook, Documents), test_fast_dstask's source states
//! and test_fast_contracts' health golden, renamed by the glossary; a store tokens' case each where brain's fast tier
//! stubs the state they read. Departing from brain (David, 2026-12-19): the fetch head is found through git, so a
//! store that is a linked worktree knows when it last fetched.

use std::fs;

use pinax_spec::workload::{DAY, page, project};
use pinax_spec::{CRYPT_HEADER, Run, Sandbox, fm, golden, task};
use serde_json::{Value, json};

/// The instant every run here is made at: brain's workload day.
const NOW: &str = "2026-12-09T09:00:00Z";

/// pinax.toml's task tags, as brain's `OWED`.
const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

/// A store with nothing to say: an unlocked git-crypt store (the fixed files, the stamp, a file with no frontmatter),
/// an index.md, a blank PERSONAL.md (no pointer), everything committed on 2026-12-01, its hooks installed, its clock
/// given no time budget, the stub dstask holding no task. It has no `origin`.
fn clean() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.crypt_store();
    s.write("index.md", "# Index\n");
    s.write("PERSONAL.md", "");
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-12-01", "store");
    s.install_hooks();
    s
}

/// The hook's first line: the store, its links resolved. A run under the fixed clock never reaches the default store
/// (the real-store guard), so the hook names every store a test reaches.
fn named(s: &Sandbox) -> String {
    format!("store: {}", resolved(s))
}

/// The store as a remedy names it: every link resolved, the sandbox's own and the system's (macOS's `/var` →
/// `/private/var`).
fn resolved(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("setting up the test: the store resolved").display().to_string()
}

/// `pinax health <args>`.
fn health(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["health"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// `pinax health --no-fetch --json <args>`: the document, valid against pinax.health/1.
#[track_caller]
fn doc(s: &Sandbox, args: &[&str]) -> Value {
    let mut argv = vec!["--no-fetch", "--json"];
    argv.extend_from_slice(args);
    health(s, &argv).json()
}

/// The token `key` of `doc`, when it has one.
fn token(doc: &Value, key: &str) -> Option<Value> {
    doc["tokens"].as_array().expect("a list").iter().find(|t| t["key"] == key).cloned()
}

/// The token keys of `doc`, in its order.
fn keys(doc: &Value) -> Vec<String> {
    doc["tokens"].as_array().expect("a list").iter().map(|t| t["key"].as_str().expect("a key").to_owned()).collect()
}

/// The detail of token `key` in `doc`; the test fails when there is none.
#[track_caller]
fn detail(doc: &Value, key: &str) -> String {
    let t = token(doc, key).unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"]));
    t["detail"].as_str().expect("a detail").to_owned()
}

/// A project overdue since 2026-12-05.
fn overdue(s: &Sandbox) {
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
}

/// The store line of version drift from v22.
const DRIFT: &str = "store v22 < cli v23 — run pinax sync";

// -- health's output and exit status ---------------------------------------------------------------------------------

#[test]
fn a_clean_store_prints_nothing_and_exits_0() {
    let s = clean();
    let run = health(&s, &["--no-fetch"]).ok();
    assert_eq!(run.stdout, "");
    let run = health(&s, &["--no-fetch", "--hook"]).ok();
    assert_eq!(run.stdout, format!("{}\n", named(&s)));
    let d = doc(&s, &[]);
    assert_eq!(d["schema"], "pinax.health/1");
    assert_eq!(d["date"], DAY);
    assert_eq!((&d["ok"], &d["tokens"], &d["issues"], &d["hook"]), (&json!(true), &json!([]), &json!([]), &json!("")));
}

#[test]
fn the_hook_lines() {
    // brain's test_the_hook_lines: one store taken through each state the hook reports
    let s = clean();
    let hook = |s: &Sandbox| health(s, &["--no-fetch", "--hook"]);
    let named = named(&s);
    let pointer =
        format!("Pinax owner's instructions: {}/PERSONAL.md — read before writing to the store", s.store().display());

    // the owner's pointer appears once PERSONAL.md says something; it is no token
    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    let run = hook(&s).ok();
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), pointer.as_str()]);
    // nor does plain health show it
    assert_eq!(health(&s, &["--no-fetch"]).ok().stdout, "");
    s.write("PERSONAL.md", "");

    // a store line alone
    s.write(".pinax-version", "22\n");
    let run = hook(&s).code(1);
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), DRIFT]);
    s.write(".pinax-version", "23\n");

    // the workload line alone, and the JSON carries it
    overdue(&s);
    let run = hook(&s).code(1);
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), "Workload: 1 overdue — run pinax day"]);
    // the JSON's hook names no store
    let run = health(&s, &["--no-fetch", "--json"]).code(1);
    assert_eq!(run.json()["hook"], "Workload: 1 overdue — run pinax day");
    s.write("projects/o1.md", &project("O1", &[]));
    let run = hook(&s).ok();
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str()]);

    // store lines first, then one workload line, the pointer last
    s.write("pinax.toml", &format!("{OWED}[limits.active]\nmax = 1\n"));
    s.write("resources/pat-doe.md", &fm("pat-doe", "resource", "active", &["person"], "verified: 2026-12-01\n"));
    s.write(".pinax-version", "22\n");
    overdue(&s);
    s.write("projects/o2.md", &project("O2", &[]));
    s.write("PERSONAL.md", "# Mine\n");
    let mut t = task("u1", 1, &["owed", "pat-doe"], "");
    t["created"] = json!("2026-12-01T10:00:00+01:00");
    s.tasks(&json!([t]));
    let run = hook(&s).code(1);
    assert_eq!(
        run.stdout.lines().collect::<Vec<_>>(),
        [named.as_str(), DRIFT, "Workload: 1 overdue · 1 owed past 3d · active 2/1 — run pinax day", pointer.as_str()]
    );
}

#[test]
fn plain_health_prints_the_store_lines_then_the_workload_line() {
    let s = clean();
    s.write(".pinax-version", "22\n");
    overdue(&s);
    let run = health(&s, &["--no-fetch"]).code(1);
    assert_eq!(run.stdout, format!("{DRIFT}\nWorkload: 1 overdue — run pinax day\n"));
}

#[test]
fn class_filters() {
    // brain's test_class_filters
    let s = clean();
    s.write(".pinax-version", "22\n");
    overdue(&s);
    let run = health(&s, &["--no-fetch", "--class", "store"]).code(1);
    assert!(!run.stdout.contains("overdue") && run.stdout.contains("v22"), "{}", run.stdout);
    let run = health(&s, &["--no-fetch", "--class", "workload"]).code(1);
    assert!(run.stdout.contains("overdue") && !run.stdout.contains("v22"), "{}", run.stdout);
    let run = health(&s, &["--no-fetch", "--class", "workload", "--json"]).code(1);
    assert_eq!(keys(&run.json()), ["overdue"]);
    s.write(".pinax-version", "23\n");
    health(&s, &["--no-fetch", "--class", "store"]).ok();
    // a class that is no class is a usage error
    let run = health(&s, &["--no-fetch", "--class", "other"]).code(2);
    assert_eq!(run.stdout, "");
}

#[test]
fn hook_and_notify_go_alone() {
    let s = clean();
    let run = health(&s, &["--no-fetch", "--hook", "--notify"]).code(2);
    assert_eq!(run.stdout, "");
}

#[test]
fn notify_carries_every_token_workload_first() {
    // brain's test_notify_carries_every_token_workload_first_and_names_no_sensitive_title (the sensitive titles are
    // the Meetings context's); notify.repeat is `always` by default, so every token's detail is sent each time
    let s = clean();
    s.write(".pinax-version", "22\n");
    overdue(&s);
    let run = health(&s, &["--no-fetch", "--notify"]).code(1);
    assert_eq!(run.stdout, format!("1 overdue\n{DRIFT}\n"));
    let run = health(&s, &["--no-fetch", "--notify"]).code(1);
    assert_eq!(run.stdout, format!("1 overdue\n{DRIFT}\n"));
    let none_dir = s.root().join("none");
    let none = s.with_env("PINAX_DIR", none_dir.to_str().expect("UTF-8"));
    let run = health(&none, &["--no-fetch", "--notify"]).ok();
    assert_eq!(run.stdout, "");
}

#[test]
fn stale_overrides_every_quiet_threshold_and_says_so() {
    let s = clean();
    s.write("projects/q1.md", &page("Q1", "project", "active", "2026-12-01", &[]));
    s.commit_on("2026-12-04", "q1");
    // five days quiet: inside the default threshold, past `--stale 3`
    assert_eq!(token(&doc(&s, &[]), "quiet"), None);
    let d = doc(&s, &["--stale", "3"]);
    assert_eq!(detail(&d, "quiet"), "1 gone quiet >3d");
    let run = health(&s, &["--no-fetch", "--hook", "--stale", "3"]).code(1);
    assert_eq!(run.stdout, format!("{}\nWorkload: 1 quiet — run pinax day\n", named(&s)));
}

#[test]
fn notify_reads_the_clock_with_no_time_budget() {
    // brain.py 9670: the notification run is the full build; every other run gives the clock its budget
    let s = clean();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 1\n", s.store().display()));
    let git = s.slow_git("log", 2);
    let s = s.with_env("PINAX_GIT", &git);
    let run = health(&s, &["--no-fetch"]).code(1);
    assert_eq!(
        run.stdout,
        "activity clock degraded (time budget exceeded (1 s)) — run `pinax activity --warm` (a shallow clone: git fetch --unshallow)\n"
    );
    let run = health(&s, &["--no-fetch", "--notify"]).ok();
    assert_eq!(run.stdout, "");
}

// -- the documents ---------------------------------------------------------------------------------------------------

#[test]
fn the_no_store_documents() {
    // brain's test_the_no_store_document: an empty directory, and a missing one, are no store
    let s = Sandbox::new().at(NOW).with_dstask();
    let empty = s.root().join("nostore");
    fs::create_dir_all(&empty).expect("setting up the test: an empty directory");
    let missing = s.root().join("missing");
    let off = json!({"state": "off", "detail": "no store"});
    for dir in [&empty, &missing] {
        let s = Sandbox::new().at(NOW).with_dstask().with_env("PINAX_DIR", dir.to_str().expect("UTF-8"));
        let day = s.day(&[]);
        assert_eq!(day["store"], Value::Null);
        assert_eq!(day["config"], json!({"ok": true, "errors": []}));
        assert_eq!(day["summary"]["line"], "no pinax store");
        for name in ["dstask", "git", "encryption"] {
            assert_eq!(day["sources"][name], off, "{name}");
        }
        assert_eq!(day["sources"]["clock"], json!({"state": "off", "kind": null, "detail": "no store"}));
        assert_eq!(
            day["sources"]["remote"],
            json!({"state": "off", "detail": "no store", "fetched_at": null, "behind": null, "ahead": null})
        );
        assert_eq!((&day["pick"], &day["tokens"], &day["limits"]), (&json!([]), &json!([]), &json!([])));
        assert!(day["sections"].as_object().expect("sections").values().all(|v| v == &json!([])));
        assert_eq!(s.pinax(&["day"]).ok().stdout, "no pinax store\n");
        assert_eq!(health(&s, &[]).ok().stdout, "");
        assert_eq!(health(&s, &["--hook"]).ok().stdout, "");
        let h = health(&s, &["--json"]).ok().json();
        assert_eq!(
            h,
            json!({"schema": "pinax.health/1", "date": DAY, "ok": true, "tokens": [], "issues": [],
                   "sources": day["sources"], "hook": ""})
        );
    }
}

#[test]
fn the_locked_documents() {
    // brain's `_locked_state`: nothing read from the store, the `locked` token, the summary naming the unlock
    let s = Sandbox::new().at(NOW).with_dstask();
    s.locked_store();
    let day = s.day(&[]);
    let path = s.store().display().to_string();
    assert_eq!(day["store"], json!({"path": path, "version": null, "cli_version": 23}));
    assert_eq!(day["config"], json!({"ok": null, "errors": []}));
    assert_eq!(day["sources"]["dstask"], json!({"state": "skipped", "detail": "store locked"}));
    assert_eq!(day["sources"]["git"], json!({"state": "ok", "detail": null}));
    assert_eq!(day["sources"]["clock"], json!({"state": "off", "kind": null, "detail": "store locked"}));
    assert_eq!(day["sources"]["encryption"]["state"], "locked");
    assert_eq!(
        day["sources"]["remote"],
        json!({"state": "off", "detail": null, "fetched_at": null, "behind": null, "ahead": null})
    );
    assert_eq!(day["summary"]["line"], "store locked — pinax encrypt --unlock");
    assert_eq!(keys(&day), ["locked"]);
    let locked = token(&day, "locked").expect("the locked token");
    assert_eq!(
        locked,
        json!({"key": "locked", "class": "store", "count": 1,
               "detail": "store is locked (git-crypt): pages are ciphertext here — run `pinax encrypt --unlock` (needs your GPG key)",
               "remedy": "pinax encrypt --unlock (needs your GPG key)"})
    );
    let h = doc(&s, &[]);
    assert_eq!((&h["ok"], &h["tokens"], &h["sources"]), (&json!(false), &day["tokens"], &day["sources"]));
    // the hook names the store's line, and never points at PERSONAL.md, which is ciphertext here
    let run = health(&s, &["--no-fetch"]).code(1);
    assert_eq!(run.stdout, format!("{}\n", locked["detail"].as_str().expect("a detail")));
    // without its hooks, the locked store says so too, the hooks first
    fs::remove_dir_all(s.hooks_dir()).expect("setting up the test: the hooks removed");
    s.git(&["config", "--unset", "core.hooksPath"]).set_up();
    let day = s.day(&[]);
    assert_eq!(keys(&day), ["hooks", "locked"]);
    assert_eq!(detail(&day, "hooks"), "commit gate not installed — run pinax hooks --install");
}

#[test]
fn day_and_health_report_the_same_tokens_and_sources() {
    let s = clean();
    s.write(".pinax-version", "22\n");
    overdue(&s);
    let (day, health) = (s.day(&[]), doc(&s, &[]));
    assert_eq!(day["tokens"], health["tokens"]);
    assert_eq!(day["sources"], health["sources"]);
    assert_eq!(health["ok"], false);
    let issues: Vec<Value> = health["tokens"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|t| json!({"key": t["key"], "detail": t["detail"]}))
        .collect();
    assert_eq!(health["issues"], json!(issues));
}

/// brain's slow-tier golden store (test_slow_day's `rich`): the task tags, the due lead, a limit of one active page and
/// a grace of 90 days before a page is unverified; a person, an overdue focus project, one due soon, one long quiet,
/// one blocked, one planned with no date, a year's goal with a milestone and a quarter's goal with no live child, all
/// written and none committed; three tasks (one owed past its alert, one waited on, one owed with no person).
fn rich() -> Sandbox {
    let s = clean();
    s.write(
        "pinax.toml",
        &format!("{OWED}[due]\nlead_days = 3\n[limits.active]\nmax = 1\n[verify]\ngrace_days = 90\n"),
    );
    s.write("resources/pat-doe.md", &page("Pat Doe", "resource", "active", "2026-12-01", &[("tags", "[person]")]));
    let made =
        |title: &str, status: &str, fields: &[(&str, &str)]| page(title, "project", status, "2026-12-01", fields);
    s.write(
        "projects/o1.md",
        &made(
            "Example overdue",
            "active",
            &[
                ("due", "2026-12-05"),
                ("attention", "focus"),
                ("next", "agree scope"),
                ("summary", "an overdue project"),
            ],
        ),
    );
    s.write(
        "projects/s1.md",
        &made("Example due soon", "active", &[("due", "2026-12-11"), ("summary", "due inside the lead")]),
    );
    s.write("projects/q1.md", &page("Example quiet", "project", "active", "2026-10-01", &[]));
    s.write("projects/w1.md", &made("Example waiting-on-nothing", "blocked", &[]));
    s.write("projects/u1.md", &made("Example unscheduled", "planned", &[]));
    s.write(
        "goals/y1.md",
        &(page("Example year goal", "goal", "active", "2026-12-01", &[("horizon", "year"), ("due", "2027-06-30")])
            + "\n## Milestones\n\n- [ ] 2027-01-15 — first cut\n"),
    );
    s.write("goals/q1.md", &page("Example quarter goal", "goal", "active", "2026-12-01", &[("due", "2026-12-31")]));
    let made = |uuid: &str, n: u32, tags: &[&str], created: &str, summary: &str, priority: &str| {
        let mut t = task(uuid, n, tags, "");
        t["created"] = json!(created);
        t["summary"] = json!(summary);
        t["priority"] = json!(priority);
        t
    };
    s.tasks(&json!([
        made("u1", 1, &["owed", "pat-doe"], "2026-12-01T10:00:00+01:00", "port guarantees", "P1"),
        made("u2", 2, &["waiting", "pat-doe"], "2026-12-03T10:00:00+01:00", "estimate", "P2"),
        made("u3", 3, &["owed"], "2026-12-08T10:00:00+01:00", "follow up", "P2"),
    ]));
    s
}

#[test]
fn the_health_document_matches_its_golden() {
    // brain's tests/golden/health.json, of its Documents store
    let s = rich();
    let run = health(&s, &["--no-fetch", "--json"]).code(1);
    golden("health", &run.stdout);
}

#[test]
fn the_day_document_of_the_same_store_matches_its_golden() {
    let s = rich();
    let day = s.pinax(&["day", "--json"]).ok();
    let path = s.store().display().to_string();
    let generated = day.json()["generated_at"].as_str().expect("when it was made").to_owned();
    let normalised = day
        .stdout
        .replace(&format!("\"path\": \"{path}\""), "\"path\": \"<store>\"")
        .replace(&format!("\"generated_at\": \"{generated}\""), "\"generated_at\": \"<generated_at>\"");
    golden("day", &normalised);
}

#[test]
fn the_day_document_of_a_plain_store_matches_its_golden() {
    // brain's test_day_of_a_plain_store: a never-encrypted store's document, with its `encryption` token, an old
    // stamp raising no drift, and no hooks installed
    let s = Sandbox::new().at(NOW).with_dstask();
    s.git_init();
    s.write(".pinax-version", "19\n");
    s.write("index.md", "# Index\n");
    s.commit_on("2026-12-01", "store");
    let day = s.pinax(&["day", "--json"]).ok();
    assert_eq!(day.json()["sources"]["encryption"]["state"], "plain");
    let path = s.store().display().to_string();
    let generated = day.json()["generated_at"].as_str().expect("when it was made").to_owned();
    let normalised = day
        .stdout
        .replace(&format!("\"path\": \"{path}\""), "\"path\": \"<store>\"")
        .replace(&format!("\"generated_at\": \"{generated}\""), "\"generated_at\": \"<generated_at>\"");
    golden("day-plain", &normalised);
}

// -- the store tokens ------------------------------------------------------------------------------------------------

#[test]
fn version_drift_names_the_stamp_and_is_no_remedy_of_a_plain_store() {
    let s = clean();
    fs::remove_file(s.store().join(".pinax-version")).expect("setting up the test: the stamp removed");
    let d = doc(&s, &[]);
    assert_eq!(detail(&d, "version_drift"), "store unstamped < cli v23 — run pinax sync");
    assert_eq!(token(&d, "version_drift").expect("drift")["remedy"], "run `pinax sync`");
    s.write(".pinax-version", "22\n");
    assert_eq!(detail(&doc(&s, &[]), "version_drift"), DRIFT);
}

#[test]
fn working_files_still_ciphertext_in_an_unlocked_store_are_an_encryption_token() {
    let s = clean();
    let mut bytes = CRYPT_HEADER.to_vec();
    bytes.extend_from_slice(b"\x01\x02 sealed");
    s.write_bytes("notes/sealed.md", &bytes);
    let enc = token(&doc(&s, &[]), "encryption").expect("the encryption token");
    assert_eq!(
        (&enc["count"], &enc["detail"], &enc["remedy"]),
        (
            &json!(1),
            &json!("1 working file(s) still ciphertext: notes/sealed.md"),
            &json!("run `pinax encrypt --unlock`")
        )
    );
}

#[test]
fn a_plain_store_is_an_encryption_token_and_no_drift() {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.git_init();
    s.write(".pinax-version", "22\n");
    s.write("index.md", "# Index\n");
    s.commit_on("2026-12-01", "store");
    let d = doc(&s, &[]);
    let enc = token(&d, "encryption").expect("the encryption token");
    assert_eq!(enc["detail"], "store is not encrypted (plain)");
    assert_eq!(enc["count"], 1);
    assert_eq!(token(&d, "version_drift"), None);
    assert_eq!(d["sources"]["encryption"], json!({"state": "plain", "detail": "not encrypted"}));
}

#[test]
fn an_unlocked_store_whose_fixed_files_or_attributes_moved_is_an_encryption_token() {
    let s = clean();
    s.write(".gitignore", "*.tmp\n");
    s.write("notes/.gitattributes", "* -filter\n");
    let d = doc(&s, &[]);
    let enc = token(&d, "encryption").expect("the encryption token");
    assert_eq!(enc["count"], 2);
    assert_eq!(
        enc["detail"],
        "notes/.gitattributes: an attribute file besides the root .gitattributes (in the working tree) — it can switch \
         encryption off; remove it; .gitignore is not the fixed bytes pinax writes"
    );
    assert_eq!(enc["remedy"], "remove the source (pinax check names it); run `pinax sync`");
}

#[test]
fn a_repository_without_the_hooks_is_a_hooks_token() {
    let s = clean();
    fs::remove_dir_all(s.hooks_dir()).expect("setting up the test: the hooks removed");
    let d = doc(&s, &[]);
    let t = token(&d, "hooks").expect("the hooks token");
    assert_eq!(
        t,
        json!({"key": "hooks", "class": "store", "count": 1,
               "detail": "commit gate not installed — run pinax hooks --install",
               "remedy": "run `pinax hooks --install`"})
    );
    // its line carries its remedy already
    let run = health(&s, &["--no-fetch", "--class", "store"]).code(1);
    assert_eq!(run.stdout, "commit gate not installed — run pinax hooks --install\n");
}

#[test]
fn an_invalid_configuration_is_a_config_token() {
    let s = clean();
    s.write("pinax.toml", "[due]\nlead_days = 999\n");
    let d = doc(&s, &[]);
    let t = token(&d, "config").expect("the config token");
    assert_eq!(
        (&t["count"], &t["detail"]),
        (&json!(1), &json!("pinax.toml invalid (1 error(s)) — run pinax config --check"))
    );
    // a file that is no TOML is invalid too; one that cannot be read at all is unavailable, the run on the defaults
    s.write("pinax.toml", "[due\n");
    assert_eq!(detail(&doc(&s, &[]), "config"), "pinax.toml invalid (1 error(s)) — run pinax config --check");
    s.write_bytes("pinax.toml", b"[due]\nwindow_days = \xff\n");
    let d = doc(&s, &[]);
    let t = token(&d, "config").expect("the config token");
    assert_eq!(t["count"], 1);
    assert!(t["detail"].as_str().expect("a detail").ends_with(" — run pinax check"), "{t}");
    assert_eq!(d["sources"]["git"]["state"], "ok");
}

#[test]
fn a_live_page_never_verified_is_an_unverified_token() {
    let s = clean();
    s.write("projects/u1.md", &fm("U1", "project", "active", &[], ""));
    s.commit_on("2026-12-08", "u1");
    assert_eq!(detail(&doc(&s, &[]), "unverified"), "1 never verified");
}

#[test]
fn the_inbox_is_a_token_once_its_oldest_capture_is_three_days_old() {
    let s = clean();
    s.write("raw/inbox/2026-12-07-1000-e-0000abcd.md", "a capture\n");
    assert_eq!(token(&doc(&s, &[]), "inbox"), None);
    s.write("raw/inbox/2026-12-01-1000-e-0000abce.md", "an older capture\n");
    assert_eq!(detail(&doc(&s, &[]), "inbox"), "inbox 2 pending (oldest 8d)");
    let s = clean();
    s.write("raw/inbox/by-hand.md", "a capture of no date\n");
    assert_eq!(detail(&doc(&s, &[]), "inbox"), "inbox 1 pending (age unknown)");
}

#[test]
fn a_log_quiet_a_week_is_a_token() {
    let s = clean();
    s.write("log.md", "# Log\n\n- 2026-12-02 shipped it\n");
    assert_eq!(token(&doc(&s, &[]), "log_quiet"), None);
    s.write("log.md", "# Log\n\n- 2026-12-01 shipped it\n");
    assert_eq!(detail(&doc(&s, &[]), "log_quiet"), "last log entry 8d ago");
}

#[test]
fn a_long_log_with_enough_entries_to_rotate_is_a_token() {
    let s = clean();
    // 401 lines in 21 entries: rotate-log can act
    let mut lines = vec!["# Log".to_owned()];
    for i in 0..21 {
        lines.push(format!("- 2026-12-08 entry {i}"));
        lines.extend((0..18).map(|_| "  more".to_owned()));
    }
    lines.push("  last".to_owned());
    assert_eq!(lines.len(), 401);
    s.write("log.md", &(lines.join("\n") + "\n"));
    assert_eq!(detail(&doc(&s, &[]), "log_size"), "log.md 401 lines — run pinax rotate-log");
    // as long, in 20 entries: nothing to rotate
    let mut lines = vec!["# Log".to_owned()];
    for i in 0..20 {
        lines.push(format!("- 2026-12-08 entry {i}"));
        lines.extend((0..19).map(|_| "  more".to_owned()));
    }
    lines.push("  last".to_owned());
    s.write("log.md", &(lines.join("\n") + "\n"));
    assert_eq!(token(&doc(&s, &[]), "log_size"), None);
}

#[test]
fn a_heavy_raw_file_undigested_past_a_week_is_a_token() {
    let s = clean();
    let heavy = "x".repeat(16 * 1024) + "\n";
    s.write("raw/2026-12-05-fresh.md", &heavy);
    s.write("raw/2026-11-01-light.md", "small\n");
    s.write("raw/2026-11-01-digested.md", &heavy);
    let sum = HEAVY_SHA256;
    s.write(
        "resources/digested.md",
        &fm(
            "Digested",
            "resource",
            "active",
            &["digest"],
            &format!(
                "verified: 2026-12-01\nsource: \"[[raw/2026-11-01-digested]]\"\nsha256: {sum}\nparent: \"[[index]]\"\n"
            ),
        ),
    );
    assert_eq!(token(&doc(&s, &[]), "undigested"), None);
    s.write("raw/2026-11-01-heavy.md", &heavy);
    s.write("raw/undated-heavy.md", &heavy);
    assert_eq!(detail(&doc(&s, &[]), "undigested"), "2 heavy raw file(s) undigested (see pinax review)");
}

#[test]
fn a_digest_whose_source_changed_is_a_token() {
    let s = clean();
    s.write("raw/2026-11-01-source.md", "what it said\n");
    let sum = ONCE_SHA256;
    s.write(
        "resources/digest.md",
        &fm(
            "Digest",
            "resource",
            "active",
            &["digest"],
            &format!("verified: 2026-12-01\nsource: \"[[raw/2026-11-01-source]]\"\nsha256: {sum}\n"),
        ),
    );
    assert_eq!(detail(&doc(&s, &[]), "digest_drift"), "1 digest source(s) changed — run pinax check");
}

#[test]
fn a_page_that_cannot_be_read_is_a_token() {
    let s = clean();
    s.write_bytes("projects/bad.md", b"---\ntitle: \xff\n---\n");
    let d = doc(&s, &[]);
    let t = token(&d, "unreadable").expect("the unreadable token");
    assert_eq!((&t["count"], &t["detail"]), (&json!(1), &json!("1 unreadable page(s): projects/bad.md")));
}

#[test]
fn a_broken_link_is_a_token() {
    let s = clean();
    s.write("projects/l1.md", &(project("L1", &[]) + "\nSee [[nowhere]].\n"));
    assert_eq!(detail(&doc(&s, &[]), "links"), "1 broken link(s) — run pinax links");
}

#[test]
fn a_now_page_too_long_or_behind_the_log_is_a_token() {
    let s = clean();
    let head = "---\ntitle: Now\nkind: moc\nupdated: 2026-11-01\n---\n\n<!-- REWRITE this page -->\n";
    s.write("mocs/now.md", &format!("{head}# Now\n"));
    assert_eq!(token(&doc(&s, &[]), "now_rot"), None);
    let long: String = (0..60).map(|i| format!("- line {i}\n")).collect();
    s.write("mocs/now.md", &format!("{head}# Now\n{long}"));
    assert_eq!(detail(&doc(&s, &[]), "now_rot"), "now.md needs trimming (see pinax review)");
    s.write("log.md", "# Log\n\n- 2026-12-08 moved on\n");
    assert_eq!(detail(&doc(&s, &[]), "now_rot"), "now.md needs trimming and is 37d stale (see pinax review)");
    s.write("mocs/now.md", &format!("{head}# Now\n"));
    assert_eq!(detail(&doc(&s, &[]), "now_rot"), "now.md is 37d behind the log (see pinax review)");
}

#[test]
fn dstask_unreadable_while_tagged_is_a_token() {
    // test_fast_dstask's source states: the token only once a tag is configured
    let s = clean().with_env("PINAX_DSTASK", "/nowhere/dstask");
    let d = doc(&s, &[]);
    assert_eq!(token(&d, "dstask"), None);
    assert_eq!(d["sources"]["dstask"]["state"], "absent");
    s.write("pinax.toml", OWED);
    let d = doc(&s, &[]);
    let t = token(&d, "dstask").expect("the dstask token");
    assert!(t["detail"].as_str().expect("a detail").starts_with("dstask absent: "), "{t}");
    let s = clean();
    s.write("pinax.toml", OWED);
    s.dstask_mode("exit1");
    assert!(detail(&doc(&s, &[]), "dstask").starts_with("dstask unavailable: "));
}

#[test]
fn an_open_task_of_no_person_is_a_token() {
    // test_fast_dstask's unmatched task
    let s = clean();
    s.write("pinax.toml", OWED);
    let mut t = task("u3", 3, &["owed"], "");
    t["summary"] = json!("follow up");
    let other = task("u4", 4, &["unrelated"], "");
    s.tasks(&json!([t, other]));
    let d = doc(&s, &[]);
    let t = token(&d, "dstask_unmatched").expect("the token");
    assert_eq!(
        t,
        json!({"key": "dstask_unmatched", "class": "store", "count": 1,
               "detail": "1 open task(s) carry no person tag: follow up",
               "remedy": "add the person's tag: dstask <id> modify +<tag>"})
    );
}

#[test]
fn a_degraded_clock_is_a_store_token_the_hook_shows() {
    // brain's hook lines: a store that is no repository has no clock
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("PERSONAL.md", "");
    let run = health(&s, &["--no-fetch", "--hook"]).code(1);
    assert!(
        run.stdout.contains(
            "activity clock degraded (not a git repository) — run `pinax activity --warm` (a shallow clone: git fetch --unshallow)"
        ),
        "{}",
        run.stdout
    );
}

// -- the remote ------------------------------------------------------------------------------------------------------

/// A clean store with a bare `origin` it pushed `main` to.
fn with_origin() -> Sandbox {
    let s = clean();
    s.bare_remote();
    s
}

#[test]
fn a_commit_not_pushed_is_an_ahead_token_and_a_never_fetched_remote_is_stale() {
    let s = with_origin();
    s.write("index.md", "# Index\n\nmore\n");
    s.commit_on("2026-12-08", "more");
    let d = doc(&s, &[]);
    let store = resolved(&s);
    assert_eq!(
        token(&d, "ahead").expect("the ahead token"),
        json!({"key": "ahead", "class": "store", "count": 1, "detail": "1 unpushed commit(s)",
               "remedy": format!("push: git -C {store} push")})
    );
    assert_eq!(
        d["sources"]["remote"],
        json!({"state": "stale", "detail": null, "fetched_at": null, "behind": 0, "ahead": 1})
    );
    let run = health(&s, &["--no-fetch", "--class", "store"]).code(1);
    assert_eq!(run.stdout, format!("1 unpushed commit(s) — push: git -C {store} push\n"));
}

#[test]
fn health_fetches_and_names_the_commits_behind_but_no_fetch_does_not() {
    let s = with_origin();
    let clone = s.other_machine();
    s.push_from(&clone, "index.md", "# Index\n\nfrom the other machine\n", "theirs");
    // without the fetch, the store knows nothing of it
    let d = doc(&s, &[]);
    assert_eq!(token(&d, "behind"), None);
    assert_eq!(d["sources"]["remote"]["behind"], 0);
    let run = health(&s, &["--json"]).code(1);
    let d = run.json();
    let store = resolved(&s);
    let fix = format!("git -C {store} pull --rebase before writing");
    assert_eq!(
        token(&d, "behind").expect("the behind token"),
        json!({"key": "behind", "class": "store", "count": 1,
               "detail": format!("1 commit(s) behind remote — {fix}"), "remedy": fix})
    );
    let remote = &d["sources"]["remote"];
    assert_eq!((&remote["state"], &remote["behind"], &remote["ahead"]), (&json!("ok"), &json!(1), &json!(0)));
    let fetched = remote["fetched_at"].as_str().expect("when it fetched");
    assert!(is_local_seconds(fetched), "{fetched}");
    // the day reads what the fetch left, and fetches nothing itself
    let day = s.day(&[]);
    assert_eq!(day["sources"]["remote"], d["sources"]["remote"]);
    let shown = s.pinax(&["day"]).ok().stdout;
    assert!(shown.lines().next().expect("a head").ends_with(&format!(" · fetched {}", &fetched[11..16])), "{shown}");
}

#[test]
fn a_fetch_past_its_timeout_falls_back_to_the_last_fetched_state() {
    let s = with_origin();
    s.git(&["fetch", "-q", "origin"]).set_up();
    let git = s.hanging_git("fetch");
    let s = s.with_env("PINAX_GIT", &git).with_env("PINAX_FETCH_TIMEOUT", "1");
    let run = health(&s, &["--json"]).ok();
    let remote = &run.json()["sources"]["remote"];
    assert_eq!((&remote["state"], &remote["behind"], &remote["ahead"]), (&json!("ok"), &json!(0), &json!(0)));
}

#[test]
fn the_fetch_is_bounded_by_pinax_fetch_timeout() {
    // a fetch that takes a second: past a bound of none it is stopped, the store never fetched; within one of three
    // (shorter than the default four, so the variable is what bounds it), it brings the other machine's commit
    let s = with_origin();
    let clone = s.other_machine();
    s.push_from(&clone, "index.md", "# Index\n\nfrom the other machine\n", "theirs");
    let git = s.slow_git("fetch", 1);
    let s = s.with_env("PINAX_GIT", &git).with_env("PINAX_FETCH_TIMEOUT", "0");
    let remote = health(&s, &["--json"]).ok().json()["sources"]["remote"].clone();
    assert_eq!(
        (&remote["state"], &remote["behind"], &remote["fetched_at"]),
        (&json!("stale"), &json!(0), &Value::Null)
    );
    let s = s.with_env("PINAX_FETCH_TIMEOUT", "3");
    let remote = health(&s, &["--json"]).code(1).json()["sources"]["remote"].clone();
    assert_eq!((&remote["state"], &remote["behind"]), (&json!("ok"), &json!(1)));
}

#[test]
fn the_fetch_runs_with_batch_mode_ssh_unless_one_is_set() {
    // a git that writes down, on a fetch, the ssh command it was given
    let s = with_origin();
    let seen = s.root().join("ssh-seen");
    let git = s.root().join("git-recording");
    let script = format!(
        "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in fetch) printf '%s\\n' \"$GIT_SSH_COMMAND\" > '{}';; esac; done\nexec git \"$@\"\n",
        seen.display()
    );
    fs::write(&git, script).expect("setting up the test: a recording git");
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    fs::set_permissions(&git, mode).expect("setting up the test: its mode");
    let s = s.with_env("PINAX_GIT", git.to_str().expect("UTF-8"));
    health(&s, &["--json"]).ok();
    assert_eq!(fs::read_to_string(&seen).expect("the fetch ran"), "ssh -oBatchMode=yes\n");
    let s = s.with_env("GIT_SSH_COMMAND", "ssh -i mine");
    health(&s, &["--json"]).ok();
    assert_eq!(fs::read_to_string(&seen).expect("the fetch ran"), "ssh -i mine\n");
}

#[test]
fn a_store_that_is_a_linked_worktree_knows_when_it_fetched() {
    // departing from brain, which reads .git/FETCH_HEAD and so finds a linked worktree never fetched
    let s = Sandbox::new().at(NOW).with_dstask();
    let main = s.root().join("main");
    s.git_init_at(&main);
    fs::write(main.join("index.md"), "# Index\n").expect("setting up the test: index.md");
    s.commit_all_at(&main, "store");
    let remote = s.root().join("remote.git");
    s.git_in(s.root(), &["init", "-q", "--bare", remote.to_str().expect("UTF-8")]).set_up();
    s.git_in(&main, &["remote", "add", "origin", remote.to_str().expect("UTF-8")]).set_up();
    s.git_in(&main, &["push", "-q", "origin", "main:main", "main:side"]).set_up();
    let store = s.store();
    s.git_in(&main, &["worktree", "add", "-q", store.to_str().expect("UTF-8"), "side"]).set_up();
    s.git(&["branch", "-q", "--set-upstream-to", "origin/side"]).set_up();
    s.git(&["fetch", "-q", "origin"]).set_up();
    let remote = doc(&s, &[])["sources"]["remote"].clone();
    assert_eq!((&remote["state"], &remote["behind"], &remote["ahead"]), (&json!("ok"), &json!(0), &json!(0)));
    assert!(is_local_seconds(remote["fetched_at"].as_str().expect("when it fetched")), "{remote}");
}

#[test]
fn a_store_with_no_origin_has_the_remote_off() {
    let s = clean();
    assert_eq!(
        doc(&s, &[])["sources"]["remote"],
        json!({"state": "off", "detail": null, "fetched_at": null, "behind": null, "ahead": null})
    );
}

// -- helpers ---------------------------------------------------------------------------------------------------------

/// Whether `text` is a local time to the second with its offset: `YYYY-MM-DDTHH:MM:SS+HH:MM`.
fn is_local_seconds(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 25
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 | 22 => *c == b':',
            19 => *c == b'+' || *c == b'-',
            _ => c.is_ascii_digit(),
        })
}

/// The sha256 of 16 KiB of `x` and a newline: the heavy raw file.
const HEAVY_SHA256: &str = "5c9845eec62c53db7fc8dcfc9e563b9e32611ad5ac07969ea202adda0210bf88";

/// The sha256 of `what it said once` and a newline: what a raw file said when it was digested.
const ONCE_SHA256: &str = "be7d01e6f13c43f20168101701d377844aa2ebc8794854c7eaff00af30528423";
