use pinax_spec::workload::{page, project};
use pinax_spec::{Sandbox, fm, task};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const NO_REPOSITORY: &str = "activity clock degraded (not a git repository): quiet is judged on `created` only — run \
                             `pinax activity --warm` (a shallow clone: git fetch --unshallow)";

fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

#[track_caller]
fn text(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["review"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

#[track_caller]
fn doc(s: &Sandbox, args: &[&str]) -> Value {
    let mut argv = vec!["review", "--json"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().json()
}

fn top_keys(printed: &str) -> Vec<String> {
    printed
        .lines()
        .filter_map(|l| l.strip_prefix("  \""))
        .filter_map(|l| l.split_once("\":").map(|(key, _)| key.to_owned()))
        .collect()
}

fn values<'a>(list: &'a Value, key: &str) -> Vec<&'a Value> {
    list.as_array().expect("a list").iter().map(|e| &e[key]).collect()
}

#[test]
fn the_text_of_a_small_store() {
    let s = store();
    s.write(
        "projects/f1.md",
        &page("F1", "project", "active", "2026-12-08", &[("attention", "focus"), ("next", "go")]),
    );
    s.write("projects/w1.md", &page("W1", "project", "active", "2026-12-08", &[]));
    s.write("index.md", "# Index\n\n**▶ Current focus:** [[f1]]\n");
    s.write("log.md", "# Log\n\n- 2026-12-08 b\n- 2026-12-07 a\n- 2026-12-06 z\n");
    let want = format!(
        "pinax — 2026-12-09\n\n▶ Focus  [[f1]]\n\nFocus (1)\n  f1 active   quiet 1d\n    → go\n\nWorking (1)\n  w1 active   \
         quiet 1d\n\nBlocked (0)\n  (none)\n\nOverdue (0)\n  (none)\n\n{NO_REPOSITORY}\n\nGone quiet (0)\n  (none)\n\nLog \
         (last 2)\n  2026-12-08 b\n  2026-12-07 a\n"
    );
    assert_eq!(text(&s, &["--log", "2"]), want);
    assert!(text(&s, &[]).contains("Log (last 3)\n  2026-12-08 b\n  2026-12-07 a\n  2026-12-06 z\n"));
}

#[test]
fn the_document_s_keys_and_the_focus_pointer() {
    let s = store();
    s.write(
        "projects/f1.md",
        &page("F1", "project", "active", "2026-12-08", &[("attention", "focus"), ("next", "go")]),
    );
    s.write("projects/t1.md", &page("T1", "project", "active", "2026-12-08", &[("attention", "tracking")]));
    s.write("projects/b1.md", &page("B1", "project", "blocked", "2026-12-08", &[]));
    s.write("index.md", "**▶ Current focus:** [[f1]]\n");
    let d = doc(&s, &[]);
    assert_eq!(
        top_keys(&s.pinax(&["review", "--json"]).ok().stdout),
        [
            "date",
            "focus_pointer",
            "goals",
            "horizon",
            "focus",
            "working",
            "tracking",
            "blocked",
            "unverified",
            "overdue",
            "quiet",
            "clock",
            "oversized",
            "history_not_linked",
            "unreadable",
            "undigested",
            "digest_drift",
            "tasks_open",
            "tasks",
            "inbox_pending",
        ]
    );
    assert_eq!(d["date"], "2026-12-09");
    assert_eq!(d["focus_pointer"], "[[f1]]");
    assert_eq!(
        d["focus"],
        json!([{
            "ref": "f1", "slug": "f1", "title": "F1", "kind": "project", "status": "active", "attention": "focus",
            "progress": null, "next": "go", "due": null, "updated": "2026-12-08", "verified": "2026-12-08",
            "summary": "F1",
        }])
    );
    assert_eq!(values(&d["tracking"], "ref"), [&json!("t1")]);
    assert_eq!(values(&d["blocked"], "ref"), [&json!("b1")]);
    assert_eq!(values(&d["working"], "ref"), [&json!("b1")]);
    assert_eq!(d["clock"], json!({"state": "degraded", "detail": "not a git repository"}));
    assert_eq!(d["tasks"], json!({"state": "ok", "detail": null}));
    assert_eq!((&d["tasks_open"], &d["inbox_pending"]), (&json!(0), &json!(0)));
}

#[test]
fn review_and_day_keep_horizon_goals_out_of_the_rollup() {
    let s = store();
    s.write(
        "goals/y1.md",
        &(page("Y1", "goal", "active", "2026-01-01", &[("horizon", "year"), ("due", "2027-06-30")])
            + "\n## Milestones\n\n- [ ] 2027-03-01 — first half shipped\n- [ ] 2027-06-01 — second\n"),
    );
    s.write("goals/h1.md", &page("H1", "goal", "active", "2026-01-01", &[("horizon", "half")]));
    s.write("goals/q1.md", &page("Q1", "goal", "active", "2026-12-01", &[("due", "2026-12-31")]));
    s.write("projects/p1.md", &project("P1", &[("attention", "focus"), ("next", "go"), ("parent", "[[q1]]")]));
    let out = text(&s, &[]);
    for needle in ["Goals (1)", "Horizon (2)", "2027-06-30", "203d", "next milestone 2027-03-01 — first half shipped"]
    {
        assert!(out.contains(needle), "{needle} in\n{out}");
    }
    let d = doc(&s, &[]);
    assert_eq!(values(&d["goals"], "ref"), [&json!("q1")]);
    let q1 = &d["goals"][0];
    assert_eq!((&q1["orphaned"], &q1["stalled"], &q1["milestones"]), (&json!(false), &json!(false), &Value::Null));
    assert_eq!(values(&q1["children"], "ref"), [&json!("p1")]);
    assert_eq!(q1["children"][0]["quiet_days"], 8);
    let mut horizon: Vec<&Value> = values(&d["horizon"], "ref");
    horizon.sort_by_key(|r| r.as_str().map(str::to_owned));
    assert_eq!(horizon, [&json!("h1"), &json!("y1")]);
    let y1 = d["horizon"].as_array().expect("a list").iter().find(|g| g["ref"] == "y1").expect("y1");
    assert_eq!(y1["next_milestone"], json!({"date": "2027-03-01", "text": "first half shipped"}));
    assert_eq!((&y1["horizon"], &y1["days_until"]), (&json!("year"), &json!(203)));
    assert_eq!(y1["milestones"], json!({"done": 0, "total": 2}));
    let h1 = d["horizon"].as_array().expect("a list").iter().find(|g| g["ref"] == "h1").expect("h1");
    assert_eq!((&h1["next_milestone"], &h1["days_until"]), (&Value::Null, &Value::Null));
    assert_eq!(d["tasks_open"], 0);
}

#[test]
fn the_review_does_not_choke_on_a_bad_pair() {
    let s = store();
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-12-01", &[]));
    s.write("goals/g2.md", &page("G2", "goal", "active", "2026-12-01", &[("parent", "[[g1]]")]));
    let out = text(&s, &[]);
    assert!(out.contains("Goals (2)"), "{out}");
    assert!(out.contains("⚠ ORPHANED"), "{out}");
}

#[test]
fn the_review_briefing_counts_the_same_overdue() {
    let s = store();
    s.write("projects/p1.md", &project("P1", &[("due", "2026-12-01")]));
    s.write(
        "projects/p2.md",
        &(project("P2", &[("due", "2027-03-01")]) + "\n## Milestones\n\n- [ ] 2026-12-05 — ship beta\n"),
    );
    let mut t = task("u1", 1, &[], "");
    t["due"] = json!("2026-12-04T00:00:00+01:00");
    t["summary"] = json!("file taxes");
    s.tasks(&json!([t]));
    let d = doc(&s, &[]);
    let overdue = &d["overdue"];
    let shape: Vec<(&Value, &Value)> =
        overdue.as_array().expect("a list").iter().map(|i| (&i["type"], &i["ref"])).collect();
    assert_eq!(
        shape,
        [(&json!("page"), &json!("p1")), (&json!("task"), &Value::Null), (&json!("milestone"), &json!("p2"))]
    );
    assert_eq!(overdue[1]["id"], "task:u1");
    assert_eq!((&overdue[1]["title"], &overdue[1]["summary"]), (&json!("file taxes"), &json!("file taxes")));
    assert_eq!(overdue[1]["task"]["id"], "u1");
    assert_eq!((&overdue[2]["title"], &overdue[2]["date"]), (&json!("ship beta"), &json!("2026-12-05")));
    assert_eq!((&overdue[0]["date"], &overdue[0]["days_until"]), (&json!("2026-12-01"), &json!(-8)));
    assert_eq!(d["tasks_open"], 1);
    let health = s.pinax(&["health", "--no-fetch", "--json"]).json();
    let tokens = health["tokens"].as_array().expect("a list");
    let count = tokens.iter().find(|t| t["key"] == "overdue").expect("an overdue token")["count"].clone();
    assert_eq!(count, json!(3));
    let out = text(&s, &[]);
    assert!(out.contains("Overdue (3)"), "{out}");
    assert!(out.contains("ship beta (milestone of projects/p2.md)"), "{out}");
    assert!(out.contains("file taxes"), "{out}");
    assert!(out.contains("tasks (1 open)\n  task:u1  +                file taxes\n"), "{out}");
}

#[test]
fn the_review_reports_unavailable_tasks() {
    let s = store();
    s.unreadable_task();
    let d = doc(&s, &[]);
    assert_eq!(d["tasks"]["state"], "unavailable");
    assert_eq!(d["tasks_open"], 0);
    assert!(
        text(&s, &[]).lines().any(|l| l.starts_with("tasks unavailable: open/broken.toml: ")
            && l.contains(" checkout -- tasks/open/broken.toml"))
    );
}

#[test]
fn ac261d_the_review_says_that_the_tasks_wait_to_be_moved() {
    let s = store();
    s.write(".pinax-version", "23\n");
    assert_eq!(doc(&s, &[])["tasks"]["state"], "unavailable");
    let said = text(&s, &[]);
    let line = said.lines().find(|line| line.starts_with("tasks unavailable: ")).expect("a line of the tasks");
    assert!(line.contains("wait to be moved") && line.contains("pinax sync"), "{line}");
}

#[test]
fn review_shows_the_quiet_days_from_activity() {
    let s = store();
    s.git_init();
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.write("projects/p2.md", &page("P2", "project", "active", "2026-09-01", &[("updated", "2026-12-09")]));
    s.commit_on("2026-10-01", "the store");
    let out = text(&s, &[]);
    assert!(out.contains("quiet 69d"), "{out}");
    assert!(out.contains("Gone quiet (1)"), "{out}");
    assert!(!out.contains("clock degraded"), "{out}");
    let d = doc(&s, &[]);
    assert_eq!(d["quiet"][0]["quiet_days"], 69);
    assert_eq!(d["clock"], json!({"state": "ok", "detail": null}));
}

#[test]
fn a_degraded_clock_is_noticed_above_the_quiet_list() {
    let s = store();
    s.write("projects/px.md", &page("PX", "project", "active", "2026-10-01", &[]));
    let out = text(&s, &[]);
    let notice = out.find(NO_REPOSITORY).unwrap_or_else(|| panic!("the notice in\n{out}"));
    assert!(notice < out.find("Gone quiet (1)").expect("the quiet list"), "{out}");
    assert_eq!(doc(&s, &[])["clock"]["state"], "degraded");
}

#[test]
fn each_page_against_its_own_threshold_unless_stale_says() {
    let s = store();
    s.write("pinax.toml", "[quiet]\nfocus = 10\nordinary = 20\n");
    s.write("projects/p-focus.md", &page("F", "project", "active", "2026-11-24", &[("attention", "focus")]));
    s.write("projects/p-plain.md", &page("P", "project", "active", "2026-11-24", &[]));
    let slugs = |args: &[&str]| -> Vec<String> {
        let mut out: Vec<String> = values(&doc(&s, args)["quiet"], "slug")
            .into_iter()
            .map(|v| v.as_str().expect("a slug").to_owned())
            .collect();
        out.sort();
        out
    };
    assert_eq!(slugs(&[]), ["p-focus"]);
    assert_eq!(slugs(&["--stale", "14"]), ["p-focus", "p-plain"]);
    assert!(slugs(&["--stale", "20"]).is_empty());
    let out = text(&s, &["--stale", "14"]);
    assert!(out.contains("Gone quiet > 14d (2)"), "{out}");
}

#[test]
fn the_goal_stall_and_verify_grace_thresholds() {
    let s = store();
    s.write("goals/g1.md", &page("G1", "goal", "active", "2026-11-24", &[("due", "2026-12-31")]));
    for (stall, flagged) in [(14, true), (30, false)] {
        s.write("pinax.toml", &format!("[quiet]\ngoal_stall = {stall}\n"));
        assert_eq!(doc(&s, &[])["goals"][0]["stalled"], flagged, "goal_stall {stall}");
    }
    s.write(
        "projects/p-new.md",
        "---\ntitle: New\nkind: project\nstatus: active\nowner: me\ncreated: 2026-12-07\nupdated: 2026-12-07\n\
         started: 2026-12-07\n---\n\n# New\n",
    );
    for (config, want) in
        [("", vec!["p-new"]), ("[verify]\ngrace_days = 2\n", vec!["p-new"]), ("[verify]\ngrace_days = 3\n", vec![])]
    {
        s.write("pinax.toml", config);
        let d = doc(&s, &[]);
        let got: Vec<&str> = values(&d["unverified"], "slug").into_iter().filter_map(Value::as_str).collect();
        assert_eq!(got, want, "{config}");
    }
    s.write("pinax.toml", "");
    assert!(text(&s, &[]).contains("Never verified (1)\n  p-new\n"));
}

#[test]
fn an_invalid_pinax_toml_is_warned_of_and_the_defaults_used() {
    let s = store();
    s.write("pinax.toml", "[quiet]\nfocus = true\n");
    s.write("projects/p1.md", &page("P1", "project", "active", "2026-11-24", &[("attention", "focus")]));
    let run = s.pinax(&["review"]).ok();
    assert_eq!(
        run.warnings(),
        ["pinax.toml: quiet.focus: expected integer, got boolean — that file is ignored (see `pinax config --check`)"]
    );
    assert!(run.stdout.contains("Gone quiet (0)"), "{}", run.stdout);
}

#[test]
fn the_store_s_upkeep_in_the_review() {
    let s = store();
    s.write("projects/big.md", &(project("Big", &[]) + &"a line of it\n".repeat(1000)));
    s.write("raw/2026-11-01-notes.md", &"x".repeat(17 * 1024));
    s.write("raw/inbox/2026-12-08-0900-e-00000001.md", "---\ncaptured: 2026-12-08 09:00\n---\n\na thought\n");
    s.write("mocs/now.md", &format!("---\nupdated: 2026-12-01\n---\n\n{}", "said\n".repeat(61)));
    let d = doc(&s, &[]);
    assert_eq!(values(&d["oversized"], "ref"), [&json!("big")]);
    assert!(d["oversized"][0]["characters"].as_u64().expect("characters") > 12_000);
    assert_eq!(d["undigested"], json!([{"path": "raw/2026-11-01-notes.md", "kib": 17, "age_days": 38}]));
    assert_eq!(d["inbox_pending"], 1);
    let out = text(&s, &[]);
    assert!(out.contains("\nOversized > 12000 characters (1)\n  big "), "{out}");
    assert!(
        out.contains(
            "\nUndigested raw ≥ 16 KiB (1) — pinax new resource <slug> --digest-of <file> --parent <page>\n  \
             raw/2026-11-01-notes.md (17 KiB)\n"
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "\nnow.md — 61 lines of content\n   ⚠ likely holds content `pinax review` now generates; keep only why this \
             ordering and what you're deliberately not doing\n"
        ),
        "{out}"
    );
    assert!(out.ends_with("\nInbox: 1 pending — process with /pinax\n"), "{out}");
}

#[test]
fn the_weekly_cut() {
    let s = store();
    s.write("projects/s1.md", &page("S1", "project", "active", "2026-12-05", &[]));
    s.write(
        "projects/d1.md",
        &page("D1", "project", "done", "2026-11-01", &[("updated", "2026-12-03"), ("finished", "2026-12-03")]),
    );
    s.write("projects/o1.md", &page("O1", "project", "active", "2026-10-01", &[]));
    s.write("log.md", "# Log\n\n- 2026-12-08 x\n- 2026-11-30 y\n");
    assert_eq!(
        text(&s, &["--since", "7"]),
        "Window 2026-12-02 → 2026-12-09\n\nStarted (1)    s1\nFinished (1)   d1\nTouched (2)    d1, s1\nLog entries  \
         1\n\nLive but untouched in window (1)\n  o1\n"
    );
    let d = doc(&s, &["--since", "7"]);
    assert_eq!(
        top_keys(&s.pinax(&["review", "--json", "--since", "7"]).ok().stdout),
        ["window_start", "window_end", "started", "finished", "touched", "untouched_live", "log_entries"]
    );
    assert_eq!((&d["window_start"], &d["window_end"]), (&json!("2026-12-02"), &json!("2026-12-09")));
    assert_eq!(values(&d["touched"], "ref"), [&json!("d1"), &json!("s1")]);
    assert_eq!(values(&d["untouched_live"], "ref"), [&json!("o1")]);
    assert_eq!(d["log_entries"], 1);
    assert!(text(&s, &["--since", "0"]).contains("Started (0)    (none)\n"));
}

#[test]
fn a_configuration_that_cannot_be_read_stops_the_review() {
    let s = store();
    s.write_bytes("pinax.toml", b"[due]\nwindow_days = \xff\n");
    let run = s.pinax(&["review"]).code(1);
    assert_eq!(run.said(), ["pinax: pinax.toml: cannot be read: not UTF-8 text"]);
    assert_eq!(run.stdout, "");
}

#[test]
fn unreadable_pages_and_drifted_digests() {
    let s = store();
    s.write_bytes("projects/bad.md", b"---\ntitle: \xff\n---\n");
    s.write("raw/2026-11-01-source.md", "what it said\n");
    let pin = format!("verified: 2026-12-01\nsource: \"[[raw/2026-11-01-source]]\"\nsha256: {}\n", "a".repeat(64));
    s.write("resources/digest.md", &fm("Digest", "resource", "active", &["digest"], &pin));
    let d = doc(&s, &[]);
    assert_eq!(d["unreadable"], json!(["projects/bad.md"]));
    assert_eq!(values(&d["digest_drift"], "ref"), [&json!("digest")]);
    let out = text(&s, &[]);
    assert!(out.contains("\nUnreadable (1)\n  projects/bad.md\n"), "{out}");
    assert!(out.contains("\nDigest source changed (1) — raw/ is immutable; see pinax check\n  digest\n"), "{out}");
}

#[test]
fn a_now_page_behind_the_log() {
    let s = store();
    s.write("mocs/now.md", "---\nupdated: 2026-11-01\n---\n\nwhy this order\n");
    s.write("log.md", "# Log\n\n- 2026-12-08 x\n");
    let out = text(&s, &[]);
    assert!(
        out.contains(
            "\nnow.md — 1 lines of content, 37d behind the newest log entry\n   ⚠ the work moved on without it — re-read \
             it, rewrite the judgment that changed, and delete what has been settled\n"
        ),
        "{out}"
    );
}

#[test]
fn the_long_lists_are_cut() {
    let s = store();
    for n in 0..10 {
        s.write(
            &format!("projects/u{n:02}.md"),
            &format!("---\ntitle: U{n}\nkind: project\nstatus: active\nowner: me\ncreated: 2026-12-08\nupdated: 2026-12-08\nstarted: 2026-12-08\n---\n\n# U\n"),
        );
    }
    s.tasks(&json!((1..=12).map(|i| task(&format!("u{i}"), i, &["x"], "")).collect::<Vec<_>>()));
    let out = text(&s, &[]);
    assert!(out.contains("\nNever verified (10)\n  u00, u01, u02, u03, u04, u05, u06, u07, … 2 more\n"), "{out}");
    assert!(out.contains("\ntasks (12 open)\n  task:u1  +x               a task\n"), "{out}");
    assert!(out.contains("\n  task:u7  +x               a task\n  … 2 more\n"), "{out}");
}

fn under_the_frontmatter(text: &str) -> usize {
    text.splitn(3, "---\n").nth(2).expect("a page's text").chars().count()
}

fn of_length(title: &str, fields: &[(&str, &str)], characters: usize) -> String {
    let empty = project(title, fields);
    let missing = characters - under_the_frontmatter(&empty);
    empty + &"é".repeat(missing)
}

fn oversized(s: &Sandbox) -> Vec<(String, u64)> {
    let listed = doc(s, &[])["oversized"].as_array().expect("a list").clone();
    let of = |page: &Value| {
        assert!(page.get("lines").is_none(), "{page}");
        (page["ref"].as_str().expect("its name").to_owned(), page["characters"].as_u64().expect("its characters"))
    };
    listed.iter().map(of).collect()
}

#[test]
fn ac211a_a_page_past_the_limit_is_listed_with_its_characters_the_longest_first() {
    let s = store();
    s.write("pinax.toml", "[pages]\nmax_characters = 1000\n");
    s.write("projects/at.md", &of_length("At", &[], 1000));
    s.write("projects/past.md", &of_length("Past", &[], 1001));
    s.write("projects/z-longest.md", &of_length("Longest", &[], 2500));
    s.write("projects/many-lines.md", &(project("Lines", &[]) + &"a\n".repeat(400)));
    s.write("projects/of-fields.md", &project("Fields", &[("next", &"on and on ".repeat(300))]));
    assert_eq!(oversized(&s), [("z-longest".to_owned(), 2500), ("past".to_owned(), 1001)]);
    let said = text(&s, &[]);
    let want = "\nOversized > 1000 characters (2)\n  z-longest  2500 characters\n  past       1001 characters\n";
    assert!(said.contains(want), "{said}");
}

#[test]
fn ac211a_what_pinax_generates_in_a_page_and_its_comments_are_not_counted() {
    let s = store();
    s.write("pinax.toml", "[pages]\nmax_characters = 1000\n");
    let generated = format!("<!-- BEGIN generated: it -->\n{}<!-- END generated -->", "- [[a]]\n".repeat(300));
    let comment = format!("<!-- {} -->", "said\n".repeat(300));
    let before = format!("{}\n{comment}\n## Now\n{generated}\n", project("P", &[]));
    let says = |from: &str| from.replace(&comment, "").replace(&generated, "") + "\nand after it all\n";
    let so_far = under_the_frontmatter(&says(&before));
    let page = |characters: usize| format!("{before}{}\nand after it all\n", "é".repeat(characters - so_far));
    s.write("projects/short.md", &page(1000));
    s.write("projects/long.md", &page(1001));
    assert_eq!(oversized(&s), [("long".to_owned(), 1001)]);
}

#[test]
fn ac211a_a_record_is_left_out_unless_it_is_a_history() {
    let s = store();
    s.write("pinax.toml", "[pages]\nmax_characters = 1000\n");
    let long = |fields: &[(&str, &str)]| of_length("P", fields, 1500);
    s.write("projects/live.md", &(long(&[]) + "\n[[live-history]] [[live-history-2025]]"));
    s.write("projects/done.md", &long(&[("status", "done")]));
    s.write("projects/dropped.md", &long(&[("status", "archived")]));
    s.write("archive/put-away.md", &long(&[]));
    for tag in ["event", "digest"] {
        s.write(&format!("resources/{tag}.md"), &long(&[("tags", &format!("[{tag}]"))]));
    }
    s.write("projects/no-parent-history.md", &long(&[("status", "done")]));
    for history in ["projects/live-history.md", "archive/live-history-2025.md"] {
        s.write(history, &long(&[("status", "done"), ("parent", "\"[[live]]\"")]));
    }
    let kept = [("status", "done"), ("parent", "\"[[live]]\""), ("kept_long", "true")];
    s.write("projects/live-history-2024.md", &long(&kept));
    let listed: Vec<String> = oversized(&s).into_iter().map(|(page, _)| page).collect();
    assert_eq!(listed, ["live", "live-history", "live-history-2025"]);
}

#[test]
fn ac211b_the_limit_is_12000_unless_the_store_sets_it_and_a_page_kept_long_is_never_listed() {
    let s = store();
    s.write("projects/at.md", &of_length("At", &[], 12_000));
    s.write("projects/past.md", &of_length("Past", &[], 12_001));
    assert_eq!(oversized(&s), [("past".to_owned(), 12_001)]);
    s.write("pinax.toml", "[pages]\nmax_characters = 12001\n");
    assert_eq!(oversized(&s), []);
    assert!(!text(&s, &[]).contains("Oversized"), "left out when empty");
    s.write("pinax.toml", "[pages]\nmax_characters = 1\n");
    assert_eq!(oversized(&s).len(), 2);
    s.write("projects/past.md", &of_length("Past", &[("kept_long", "false")], 12_001));
    assert_eq!(oversized(&s).len(), 2, "no other value is the mark");
    s.write("projects/past.md", &of_length("Past", &[("kept_long", "true")], 12_001));
    assert_eq!(oversized(&s), [("at".to_owned(), 12_000)]);
}

#[test]
fn ac211c_a_history_its_parent_does_not_link_to_is_listed_with_the_parent() {
    let s = store();
    let history = |s: &Sandbox, path: &str, parent: &str| {
        s.write(path, &page("H", "project", "done", "2026-12-01", &[("parent", &format!("\"[[{parent}]]\""))]));
    };
    let of = |s: &Sandbox, slug: &str, says: &str| {
        s.write(&format!("projects/{slug}.md"), &(project("P", &[]) + "\n" + says + "\n"));
    };
    of(&s, "linked", "History: [[linked-history]], [[archive/linked-history-2024|2024]]");
    history(&s, "projects/linked-history.md", "linked");
    history(&s, "archive/linked-history-2024.md", "projects/linked");
    s.write("projects/by-field.md", &project("P", &[("links", "[\"[[by-field-history]]\"]")]));
    history(&s, "projects/by-field-history.md", "by-field");
    assert!(!text(&s, &[]).contains("History not linked"), "left out when empty");
    assert_eq!(doc(&s, &[])["history_not_linked"], json!([]));

    of(&s, "forgot", "History: [[forgot-history]]");
    history(&s, "projects/forgot-history.md", "forgot");
    history(&s, "projects/forgot-history-2025.md", "projects/forgot");
    s.write("projects/other.md", &(project("P", &[]) + "\n[[forgot-history-2025]]\n"));
    let of_this_year = s.read("projects/forgot-history.md");
    s.write("projects/forgot-history.md", &(of_this_year + "\nBefore: [[forgot-history-2025]]\n"));
    of(&s, "quoted", "`[[quoted-history]]` <!-- [[quoted-history]] -->");
    history(&s, "resources/quoted-history.md", "quoted");
    for none in ["ship-history", "forgot-history-25", "forgot-history-notes", "forgot-old-history"] {
        history(&s, &format!("projects/{none}.md"), "forgot");
    }
    s.write("projects/quoted-history-2025.md", &page("H", "project", "done", "2026-12-01", &[]));
    history(&s, "projects/gone-history.md", "gone");
    let listed = doc(&s, &[])["history_not_linked"].clone();
    assert_eq!(values(&listed, "ref"), [&json!("forgot-history-2025"), &json!("quoted-history")]);
    assert_eq!(values(&listed, "parent"), [&json!("forgot"), &json!("quoted")]);
    let said = text(&s, &[]);
    let block = said.split("\nHistory not linked (2)\n").nth(1).and_then(|rest| rest.split("\n\n").next());
    let lines: Vec<String> = block
        .unwrap_or_else(|| panic!("the section in\n{said}"))
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    assert_eq!(lines, ["forgot-history-2025 ↑ forgot", "quoted-history ↑ quoted"]);
}

#[test]
fn ac264g_a_milestone_s_code_is_not_in_the_review() {
    let s = store();
    let coded = "\n## Milestones\n\n- [ ] 2026-12-05 — ship beta ^maaaa\n- [ ] 2027-03-01 — first half ^mbbbb\n";
    s.write("projects/p2.md", &(project("P2", &[]) + coded));
    s.write("goals/y1.md", &(page("Y1", "goal", "active", "2026-12-01", &[("horizon", "year")]) + coded));
    let shown = [text(&s, &[]), text(&s, &["--json"])];
    for said in &shown {
        assert!(said.contains("ship beta") && !said.contains("^m"), "{said}");
    }
    for path in ["projects/p2.md", "goals/y1.md"] {
        s.write(path, &s.read(path).replace(" ^maaaa", "").replace(" ^mbbbb", ""));
    }
    assert_eq!([text(&s, &[]), text(&s, &["--json"])], shown);
}
