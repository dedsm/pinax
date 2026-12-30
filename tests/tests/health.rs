use std::fs;

use pinax_spec::noted::{NEWS, Note, news, news_told};
use pinax_spec::store::{MANUAL_BEHIND, NEWER, PINAX_BEHIND, VERSION};
use pinax_spec::workload::{DAY, clean_store, page, project};
use pinax_spec::{BRAIN_PERSONAL, CRYPT_HEADER, Run, Sandbox, fm, golden, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const OWED: &str = "[tasks]\nowed_tag = \"owed\"\nwaiting_tag = \"waiting\"\n";

fn clean() -> Sandbox {
    clean_store(NOW)
}

fn named(s: &Sandbox) -> String {
    format!("store: {}", resolved(s))
}

fn resolved(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("setting up the test: the store resolved").display().to_string()
}

fn health(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["health"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

#[track_caller]
fn doc(s: &Sandbox, args: &[&str]) -> Value {
    let mut argv = vec!["--no-fetch", "--json"];
    argv.extend_from_slice(args);
    health(s, &argv).json()
}

fn token(doc: &Value, key: &str) -> Option<Value> {
    doc["tokens"].as_array().expect("a list").iter().find(|t| t["key"] == key).cloned()
}

fn keys(doc: &Value) -> Vec<String> {
    doc["tokens"].as_array().expect("a list").iter().map(|t| t["key"].as_str().expect("a key").to_owned()).collect()
}

#[track_caller]
fn detail(doc: &Value, key: &str) -> String {
    let t = token(doc, key).unwrap_or_else(|| panic!("no {key} token in {}", doc["tokens"]));
    t["detail"].as_str().expect("a detail").to_owned()
}

fn overdue(s: &Sandbox) {
    s.write("projects/o1.md", &project("O1", &[("due", "2026-12-05")]));
}

const DRIFT: &str = "store v22 < cli v23 — run pinax sync";

#[test]
fn a_clean_store_prints_nothing_and_exits_0() {
    let s = clean();
    let run = health(&s, &["--no-fetch"]).ok();
    assert_eq!(run.stdout, "");
    let run = health(&s, &["--no-fetch", "--hook"]).ok();
    assert_eq!(run.stdout, format!("{}\n", named(&s)));
    let d = doc(&s, &[]);
    assert_eq!(d["schema"], "pinax.health/2");
    assert_eq!(d["date"], DAY);
    assert_eq!((&d["ok"], &d["tokens"], &d["issues"], &d["hook"]), (&json!(true), &json!([]), &json!([]), &json!("")));
}

#[test]
fn the_hook_lines() {
    let s = clean();
    let hook = |s: &Sandbox| health(s, &["--no-fetch", "--hook"]);
    let named = named(&s);
    let pointer = s.instructions_line();

    s.write("PERSONAL.md", "# Mine\n\nRead the index first.\n");
    let run = hook(&s).ok();
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), pointer.as_str()]);
    assert_eq!(health(&s, &["--no-fetch"]).ok().stdout, "");
    s.write("PERSONAL.md", "");

    s.write(".pinax-version", "22\n");
    let run = hook(&s).code(1);
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), DRIFT]);
    s.write(".pinax-version", "23\n");

    overdue(&s);
    let run = hook(&s).code(1);
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str(), "Workload: 1 overdue — run pinax day"]);
    let run = health(&s, &["--no-fetch", "--json"]).code(1);
    assert_eq!(run.json()["hook"], "Workload: 1 overdue — run pinax day");
    s.write("projects/o1.md", &project("O1", &[]));
    let run = hook(&s).ok();
    assert_eq!(run.stdout.lines().collect::<Vec<_>>(), [named.as_str()]);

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
    assert_eq!(token(&doc(&s, &[]), "quiet"), None);
    let d = doc(&s, &["--stale", "3"]);
    assert_eq!(detail(&d, "quiet"), "1 gone quiet >3d");
    let run = health(&s, &["--no-fetch", "--hook", "--stale", "3"]).code(1);
    assert_eq!(run.stdout, format!("{}\nWorkload: 1 quiet — run pinax day\n", named(&s)));
}

#[test]
fn notify_reads_the_clock_with_no_time_budget() {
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

#[test]
fn the_no_store_documents() {
    let s = Sandbox::new().at(NOW);
    let empty = s.root().join("nostore");
    fs::create_dir_all(&empty).expect("setting up the test: an empty directory");
    let missing = s.root().join("missing");
    let off = json!({"state": "off", "detail": "no store"});
    for dir in [&empty, &missing] {
        let s = Sandbox::new().at(NOW).with_env("PINAX_DIR", dir.to_str().expect("UTF-8"));
        let day = s.day(&[]);
        assert_eq!(day["store"], Value::Null);
        assert_eq!(day["config"], json!({"ok": true, "errors": []}));
        assert_eq!(day["summary"]["line"], "no pinax store");
        for name in ["tasks", "git", "encryption"] {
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
            json!({"schema": "pinax.health/2", "date": DAY, "ok": true, "tokens": [], "issues": [],
                   "sources": day["sources"], "hook": ""})
        );
    }
}

#[test]
fn the_locked_documents() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let day = s.day(&[]);
    let path = s.store().display().to_string();
    assert_eq!(day["store"], json!({"path": path, "version": null, "cli_version": 23}));
    assert_eq!(day["config"], json!({"ok": null, "errors": []}));
    assert_eq!(day["sources"]["tasks"], json!({"state": "skipped", "detail": "store locked"}));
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
    let run = health(&s, &["--no-fetch"]).code(1);
    assert_eq!(run.stdout, format!("{}\n", locked["detail"].as_str().expect("a detail")));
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
    let s = Sandbox::new().at(NOW);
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
    let s = Sandbox::new().at(NOW);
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
    let mut lines = vec!["# Log".to_owned()];
    for i in 0..21 {
        lines.push(format!("- 2026-12-08 entry {i}"));
        lines.extend((0..18).map(|_| "  more".to_owned()));
    }
    lines.push("  last".to_owned());
    assert_eq!(lines.len(), 401);
    s.write("log.md", &(lines.join("\n") + "\n"));
    assert_eq!(detail(&doc(&s, &[]), "log_size"), "log.md 401 lines — run pinax rotate-log");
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
fn ac197f_a_store_that_sets_no_tag_is_told_when_its_tasks_cannot_be_read() {
    let s = clean();
    assert_eq!(token(&doc(&s, &[]), "tasks"), None, "a store that never had a task has none");
    s.unreadable_task();
    let unset = token(&doc(&s, &[]), "tasks").expect("the tasks' token");
    assert!(
        unset["detail"].as_str().expect("a detail").starts_with("tasks unavailable: open/broken.toml: "),
        "{unset}"
    );
    s.write("pinax.toml", OWED);
    assert_eq!(token(&doc(&s, &[]), "tasks"), Some(unset), "as where they are set");
}

#[test]
fn ac156a_tasks_unreadable_while_tagged_are_a_token() {
    let s = clean();
    s.write("pinax.toml", OWED);
    let d = doc(&s, &[]);
    assert_eq!(token(&d, "tasks"), None, "a store that never had a task has none");
    assert_eq!(d["sources"]["tasks"], json!({"state": "ok", "detail": null}));
    s.unreadable_task();
    let t = token(&doc(&s, &[]), "tasks").expect("the tasks' token");
    assert!(t["detail"].as_str().expect("a detail").starts_with("tasks unavailable: open/broken.toml: "), "{t}");
    let folder = s.tasks_folder().canonicalize().expect("the folder");
    assert_eq!(t["remedy"], json!(format!("git -C {} checkout -- open/broken.toml", folder.display())));
    s.write("pinax.toml", "[tasks]\nowed_tag = \"\"\nwaiting_tag = \"\"\n");
    assert_eq!(token(&doc(&s, &[]), "tasks"), None, "no tag says whose a task is");
}

#[test]
fn an_open_task_of_no_person_is_a_token() {
    let s = clean();
    s.write("pinax.toml", OWED);
    let mut t = task("u3", 3, &["owed"], "");
    t["summary"] = json!("follow up");
    let other = task("u4", 4, &["unrelated"], "");
    s.tasks(&json!([t, other]));
    let d = doc(&s, &[]);
    let t = token(&d, "tasks_unmatched").expect("the token");
    assert_eq!(
        t,
        json!({"key": "tasks_unmatched", "class": "store", "count": 1,
               "detail": "1 open task(s) carry no person tag: follow up",
               "remedy": "pinax task set <id> --untag <old> --tag <new>"})
    );
}

#[test]
fn a_degraded_clock_is_a_store_token_the_hook_shows() {
    let s = Sandbox::new().at(NOW);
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
fn ac224m_local_toml_bounds_the_fetch_unless_the_variable_does() {
    let s = with_origin();
    let clone = s.other_machine();
    s.push_from(&clone, "index.md", "# Index\n\nfrom the other machine\n", "theirs");
    s.write_local("fetch_timeout = 0\n");
    let git = s.slow_git("fetch", 1);
    let s = s.with_env("PINAX_GIT", &git);
    let state = |run: Run| run.json()["sources"]["remote"]["state"].clone();
    assert_eq!(state(health(&s, &["--json"])), json!("stale"));
    let s = s.with_env("PINAX_FETCH_TIMEOUT", "3");
    assert_eq!(state(health(&s, &["--json"])), json!("ok"));
}

#[test]
fn the_fetch_runs_with_batch_mode_ssh_unless_one_is_set() {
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
    let s = Sandbox::new().at(NOW);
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

const HEAVY_SHA256: &str = "5c9845eec62c53db7fc8dcfc9e563b9e32611ad5ac07969ea202adda0210bf88";

const ONCE_SHA256: &str = "be7d01e6f13c43f20168101701d377844aa2ebc8794854c7eaff00af30528423";

#[test]
fn ac93c_the_template_with_the_owner_s_own_text_gives_the_line() {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    let template = s.read("PERSONAL.md");
    s.write("PERSONAL.md", &format!("{template}\nRead the index first.\n"));
    let lines = s.hook_lines();
    assert_eq!(lines.last(), Some(&s.instructions_line()), "{lines:?}");
}

fn personal_line(s: &Sandbox) -> Option<String> {
    s.hook_lines().into_iter().find(|l| l.contains("owner's instructions"))
}

#[test]
fn ac119b_brain_s_untouched_personal_md_gives_no_owner_s_instructions_line() {
    let s = Sandbox::new().at(NOW);
    s.adopted_store();
    assert_eq!(s.read("PERSONAL.md"), BRAIN_PERSONAL);
    assert_eq!(personal_line(&s), None);
    s.write("PERSONAL.md", &format!("{BRAIN_PERSONAL}\nRead the index first.\n"));
    assert_eq!(personal_line(&s), Some(s.instructions_line()), "the owner's own text beside the template");
    s.write("PERSONAL.md", &BRAIN_PERSONAL.replace("Keep it short", "Keep it brief"));
    assert_eq!(personal_line(&s), Some(s.instructions_line()), "a template the owner edited is the owner's");
}

#[test]
fn ac119a_a_store_stamped_by_brain_version_alone_drifts_as_one_never_stamped() {
    let s = clean();
    fs::remove_file(s.store().join(".pinax-version")).expect("the stamp deleted");
    s.write(".brain-version", "23\n");
    assert_eq!(detail(&doc(&s, &[]), "version_drift"), "store unstamped < cli v23 — run pinax sync");
}

#[test]
fn ac156f_tasks_none_of_which_was_ever_sent_are_told_of_too() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.bare_remote();
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    std::fs::rename(&remote, &away).expect("the remote gone");
    s.pinax(&["task", "add", "a"]).ok();
    std::fs::rename(&away, &remote).expect("the remote back");
    let ahead = token(&doc(&s, &[]), "ahead").expect("the ahead token");
    assert_eq!((&ahead["count"], &ahead["detail"]), (&json!(1), &json!("1 unpushed task change(s)")));
    s.shell(ahead["remedy"].as_str().expect("the remedy"), &[]).ok();
    assert_eq!(token(&doc(&s, &[]), "ahead"), None);
}

#[test]
fn ac156f_a_change_of_a_task_not_sent_is_told_with_how_to_send_it() {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    s.bare_remote();
    s.pinax(&["task", "add", "a"]).ok();
    assert_eq!(token(&doc(&s, &[]), "ahead"), None, "all is sent");
    let (remote, away) = (s.root().join("remote.git"), s.root().join("away.git"));
    std::fs::rename(&remote, &away).expect("the remote gone");
    s.pinax(&["task", "add", "b"]).ok();
    s.pinax(&["task", "add", "c"]).ok();
    std::fs::rename(&away, &remote).expect("the remote back");
    let ahead = token(&doc(&s, &[]), "ahead").expect("the ahead token");
    let way = format!("git -C {} push origin pinax-tasks", resolved(&s));
    assert_eq!(
        ahead,
        json!({"key": "ahead", "class": "store", "count": 2, "detail": "2 unpushed task change(s)", "remedy": way})
    );
    s.write("index.md", "# Index\n\nmore\n");
    s.commit_all("store: 1 file");
    let both = token(&doc(&s, &[]), "ahead").expect("the ahead token");
    assert_eq!(
        (&both["count"], &both["detail"]),
        (&json!(3), &json!("1 unpushed commit(s), 2 unpushed task change(s)"))
    );
    assert_eq!(both["remedy"], json!(format!("push: git -C {} push && {way}", resolved(&s))));
    s.shell(&way, &[]).ok();
    let left = token(&doc(&s, &[]), "ahead").expect("the store's own commit");
    assert_eq!(left["detail"], "1 unpushed commit(s)");
}

type Change = (&'static str, fn(&Sandbox));

const MANUAL_CHANGES: [Change; 4] = [
    ("a file that differs", |s| s.write("AGENTS.md", "# An older manual\n")),
    ("a topic that differs", |s| s.write(".agents/rules/goals.md", "# An older topic\n")),
    ("a file that is missing", |s| fs::remove_file(s.store().join(".agents/rules/schema.md")).expect("removed")),
    ("a file Pinax no longer has", |s| s.write(".agents/rules/retired.md", "# A topic of old\n")),
];

#[test]
fn ac227a_a_manual_that_is_not_this_pinax_s_is_one_token_until_a_sync() {
    for (why, change) in MANUAL_CHANGES {
        let s = Sandbox::new().at(NOW);
        s.committed_store();
        assert!(!keys(&doc(&s, &[])).contains(&"manual_behind".to_owned()), "{why}: a new store");
        change(&s);
        s.git(&["add", "-A"]).set_up();
        s.commit_past_hooks("store: 1 file");
        let run = health(&s, &["--no-fetch", "--class", "store"]).code(1);
        assert_eq!(run.stdout, format!("{MANUAL_BEHIND}\n"), "{why}");
        let hook = health(&s, &["--no-fetch", "--hook"]).code(1);
        assert_eq!(hook.stdout.lines().filter(|line| *line == MANUAL_BEHIND).count(), 1, "{why}: {}", hook.stdout);
        let told = token(&doc(&s, &[]), "manual_behind").expect("the token");
        assert_eq!((&told["class"], &told["count"]), (&json!("store"), &json!(1)), "{why}");
        assert_eq!((&told["detail"], &told["remedy"]), (&json!(MANUAL_BEHIND), &json!("run `pinax sync`")), "{why}");
        s.pinax(&["sync"]).ok();
        assert_eq!(health(&s, &["--no-fetch", "--class", "store"]).ok().stdout, "", "{why}: once synced");
    }
}

#[test]
fn ac227a_every_change_of_the_manual_together_is_one_token_in_its_place_among_the_others() {
    let s = clean();
    for (_, change) in MANUAL_CHANGES {
        change(&s);
    }
    overdue(&s);
    s.write("projects/l.md", &format!("{}see [[nope]]\n", project("L", &[])));
    let d = doc(&s, &[]);
    assert_eq!(keys(&d), ["manual_behind", "overdue", "links"]);
    assert_eq!(token(&d, "manual_behind").expect("the token")["count"], 1);
    let said = health(&s, &["--no-fetch"]).code(1).stdout;
    assert_eq!(said.lines().filter(|line| line.contains("manual")).collect::<Vec<_>>(), [MANUAL_BEHIND], "{said}");
    assert_eq!(said.lines().next(), Some(MANUAL_BEHIND), "{said}");
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    assert_eq!(keys(&doc(&s, &[])), ["pinax_behind", "overdue", "links"]);
}

#[test]
fn ac227a_a_store_behind_in_its_format_or_plain_has_its_own_token_alone() {
    let s = clean();
    s.write("AGENTS.md", "# An older manual\n");
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["manual_behind"]);
    s.write(".pinax-version", "22\n");
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["version_drift"]);
    s.synced_by("99.0.0", "2999-01-01T00:00:00Z");
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["version_drift"]);
    let plain = Sandbox::new().at(NOW);
    plain.git_init();
    plain.write(".pinax-version", "23\n");
    plain.write("index.md", "# Index\n");
    plain.commit_on("2026-12-01", "store");
    let told = keys(&doc(&plain, &["--class", "store"]));
    assert!(told.contains(&"encryption".to_owned()) && !told.contains(&"manual_behind".to_owned()), "{told:?}");
}

#[test]
fn ac227c_a_store_synced_by_a_newer_pinax_asks_for_this_machine_to_be_brought_up_to_date() {
    let s = clean();
    for manual in ["as this Pinax has it", "of the newer Pinax"] {
        for (version, source) in NEWER {
            s.synced_by(version, source);
            let d = doc(&s, &["--class", "store"]);
            assert_eq!(keys(&d), ["pinax_behind"], "{version} of {source}, its manual {manual}");
            let told = token(&d, "pinax_behind").expect("the token");
            assert_eq!(told["detail"], PINAX_BEHIND);
            assert_eq!(told["remedy"], "bring this machine up to date");
        }
        s.write("AGENTS.md", "# The manual of a newer Pinax\n");
    }
    for (version, source) in [("0.0.1", "2999-01-01T00:00:00Z"), (VERSION, "2020-01-01T00:00:00Z")] {
        s.synced_by(version, source);
        assert_eq!(keys(&doc(&s, &["--class", "store"])), ["manual_behind"], "{version} of {source} is older");
    }
}

#[test]
fn ac228c_what_is_new_and_not_told_yet_is_one_token_of_the_store_until_a_sync_tells_it() {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    assert_eq!(keys(&doc(&s, &["--class", "store"])), Vec::<String>::new(), "a new store has nothing to be told");
    let news = news();
    for n in [2, 1] {
        s.was_told(&news[n..]);
        s.git(&["add", "-A"]).set_up();
        s.commit_past_hooks("store: 1 file");
        let line = format!("{n} new in Pinax — run pinax sync");
        assert_eq!(health(&s, &["--no-fetch", "--class", "store"]).code(1).stdout, format!("{line}\n"));
        let hook = health(&s, &["--no-fetch", "--hook"]).code(1).stdout;
        assert_eq!(hook.lines().filter(|said| *said == line).count(), 1, "{hook}");
        assert_eq!(
            token(&doc(&s, &[]), "news").expect("the token"),
            json!({"key": "news", "class": "store", "count": n, "detail": line, "remedy": "run `pinax sync`"})
        );
        s.pinax(&["sync", "--dry-run"]).ok();
        assert_eq!(keys(&doc(&s, &["--class", "store"])), ["news"], "a dry run tells none for good");
        assert!(s.pinax(&["sync"]).ok().stdout.ends_with(&news_told(&news[..n])));
        assert_eq!(health(&s, &["--no-fetch", "--class", "store"]).ok().stdout, "", "once told");
    }
}

#[test]
fn ac228c_what_is_new_is_not_said_beside_a_token_that_asks_for_the_sync_or_the_update_already() {
    let s = clean();
    s.was_told([]);
    overdue(&s);
    s.write("projects/l.md", &format!("{}see [[nope]]\n", project("L", &[])));
    assert_eq!(keys(&doc(&s, &[])), ["news", "overdue", "links"], "in its place among the others");
    let manual = s.read("AGENTS.md");
    s.write("AGENTS.md", "# An older manual\n");
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["manual_behind", "links"]);
    s.write("AGENTS.md", &manual);
    s.write(".pinax-version", "22\n");
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["version_drift", "links"], "its manual as this Pinax's");
    s.write(".pinax-version", "23\n");
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    s.was_told([]);
    assert_eq!(keys(&doc(&s, &["--class", "store"])), ["pinax_behind", "links"], "its manual as this Pinax's");
    let plain = Sandbox::new().at(NOW);
    plain.git_init();
    plain.clean_store();
    plain.was_told([]);
    plain.commit_on("2026-12-01", "store");
    let told = keys(&doc(&plain, &["--class", "store"]));
    assert!(told.contains(&"encryption".to_owned()) && !told.contains(&"news".to_owned()), "a plain store: {told:?}");
}

#[test]
fn ac228d_a_store_that_kept_no_notes_has_as_many_in_health_and_the_day_as_a_sync_then_tells() {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    let brought: Vec<Note> = news().into_iter().filter(Note::is_of_the_running_version).collect();
    s.synced_by(VERSION, "2020-01-01T00:00:00Z");
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("store: 1 file");
    let line = format!("{} new in Pinax — run pinax sync", brought.len());
    let told = (!brought.is_empty()).then(|| json!(line));
    for (which, d) in [("health", doc(&s, &[])), ("the day", s.day(&[]))] {
        assert_eq!(token(&d, "news").map(|news| news["detail"].clone()), told, "{which}");
    }
    let said = s.pinax(&["sync"]).ok().stdout;
    assert!(said.ends_with(&news_told(&brought)), "{said}");
    assert_eq!(said.contains(NEWS), told.is_some(), "a version that only mends has nothing new to tell: {said}");
}
