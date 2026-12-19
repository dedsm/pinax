//! The activity clock (ST19; brain.py 6993–7168, 7605–7926 less the cache and the budget, `cmd_activity`
//! 11990–12016, `_stale_paths` 3791–3820; the non-cache, non-rename cases of test_slow_activity and
//! test_fast_activity).
//!
//! A page's activity is the newest of a commit that changed a body line outside the generated regions or its
//! `status:` line (author dates; merge commits and mechanical ones, Pinax's and brain's forms, skipped), the same
//! change uncommitted (today), a log line naming it that a commit added (not beside a change confined to its
//! frontmatter, and not a line moved between log files), and its `created` date. Without the history (no git, a
//! shallow clone, a git that fails) the clock is degraded and every page is dated by `created` alone. `pinax activity
//! [--json]` prints each page's date and evidence; `q --stale N` lists live work quiet for more than N days (an area
//! by its descendants too, a goal when it and every live child are), every kind with `--all`.

use pinax_spec::{Run, Sandbox};
use serde_json::Value;

/// The day brain's activity tests run on.
const NOW: &str = "2026-12-09T09:00:00Z";
const TODAY: &str = "2026-12-09";

const P: &str = "projects/";

/// A page as brain's workload `fm` writes it (owner, created, updated and verified on `created`, started when
/// active), `extra` frontmatter lines after them, then a body of its stem's own.
fn page(rel: &str, kind: &str, status: &str, created: &str, extra: &str) -> String {
    let stem = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".md");
    let title = stem.to_uppercase();
    let started = if status == "active" { format!("started: {created}\n") } else { String::new() };
    format!(
        "---\ntitle: {title}\nkind: {kind}\nstatus: {status}\nowner: me\ncreated: {created}\nupdated: {created}\n\
         verified: {created}\n{started}{extra}---\n\n# {title}\n\nwork notes on {stem}, kept apart from the others\n"
    )
}

/// An active project at `rel`, created on `created`.
fn project(s: &Sandbox, rel: &str, created: &str) {
    s.write(rel, &page(rel, "project", "active", created, ""));
}

fn append(s: &Sandbox, rel: &str, text: &str) {
    s.write(rel, &(s.read(rel) + text));
}

#[track_caller]
fn replace(s: &Sandbox, rel: &str, old: &str, new: &str) {
    let text = s.read(rel);
    assert!(text.contains(old), "{rel} holds no {old:?}");
    s.write(rel, &text.replacen(old, new, 1));
}

/// A log entry `- <date> — <text>` placed newest first in the log file `rel`, as `pinax log` places it.
fn log_line(s: &Sandbox, rel: &str, date: &str, text: &str) {
    let entry = format!("- {date} — {text}");
    let old = std::fs::read_to_string(s.store().join(rel)).unwrap_or_default();
    let new = match old.find("\n- ") {
        Some(at) => format!("{}\n{entry}\n{}", &old[..at], &old[at + 1..]),
        None if old.is_empty() => format!("# Log\n\nAppend-only activity log. Newest first.\n\n{entry}\n"),
        None => format!("{}\n\n{entry}\n", old.trim_end()),
    };
    s.write(rel, &new);
}

/// Moves every entry of log.md but the newest into the log archive `archive`, above its entries: a rotation done by
/// hand.
fn rotate(s: &Sandbox, archive: &str) {
    let log = s.read("log.md");
    let lines: Vec<&str> = log.lines().collect();
    let first = lines.iter().position(|l| l.starts_with("- ")).expect("an entry");
    let (kept, moved): (Vec<&str>, Vec<&str>) = (lines[..=first].to_vec(), lines[first + 1..].to_vec());
    s.write("log.md", &(kept.join("\n") + "\n"));
    let old = s.read(archive);
    let at = old.find("\n- ").expect("an archived entry") + 1;
    s.write(archive, &format!("{}{}\n{}", &old[..at], moved.join("\n"), &old[at..]));
}

/// `pinax activity --json`, which must succeed.
#[track_caller]
fn activity(s: &Sandbox) -> Value {
    s.pinax(&["activity", "--json"]).ok().json()
}

/// The refs `q <args> --json` lists, in its order.
#[track_caller]
fn refs(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let argv: Vec<&str> = std::iter::once("q").chain(args.iter().copied()).chain(["--json"]).collect();
    let doc = s.pinax(&argv).ok().json();
    let rows = doc.as_array().unwrap_or_else(|| panic!("q --json prints a list: {doc}"));
    rows.iter().map(|r| r["ref"].as_str().expect("a ref").to_owned()).collect()
}

/// A plain git store (no git-crypt) on brain's day, with the stamp and PERSONAL.md.
fn git_store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.git_init();
    s
}

#[test]
fn what_dates_a_page() {
    // One history over git-crypt in which each page meets one rule, read once at the end: a rule that leaks into
    // another page's date fails that page's assertion. Commit dates rise with the history except where a rule needs
    // otherwise.
    let s = Sandbox::new().at(NOW);
    s.crypt_store();
    s.write("areas/a1.md", &page("areas/a1.md", "area", "active", "2026-09-01", ""));
    s.write(
        "goals/g1.md",
        &page("goals/g1.md", "goal", "active", "2026-09-01", "attention: focus\nparent: \"[[a1]]\"\n"),
    );
    s.write(
        &format!("{P}c1.md"),
        &page(&format!("{P}c1.md"), "project", "active", "2026-09-01", "parent: \"[[g1]]\"\n"),
    );
    s.write(&format!("{P}b1.md"), &page(&format!("{P}b1.md"), "project", "blocked", "2026-09-01", ""));
    s.commit_on("2026-09-01", "store: 4 files");
    let names = [
        "body",
        "stamps",
        "status",
        "linker",
        "other",
        "mech-bs",
        "mech-bt",
        "mech-ps",
        "mech-pt",
        "fmonly",
        "draft",
        "rebased",
        "merged",
        "filler",
        "lgonly",
        "lgfm",
        "lgbody",
        "lgreflow",
        "lgarch",
        "lglabel",
        "lgheading",
        "lgpath",
        "lgmech",
        "lglink",
        "beside",
    ];
    for n in names {
        project(&s, &format!("{P}{n}.md"), "2026-11-01");
    }
    append(&s, &format!("{P}linker.md"), "See [[other]].\n");
    append(&s, &format!("{P}lglink.md"), "see [[other]] for the contract\n");
    log_line(&s, "log.md", "2026-11-01", "made [[other]]");
    s.commit_on("2026-11-01", "store: 27 files");
    // frontmatter stamps are no activity
    replace(&s, &format!("{P}stamps.md"), "verified: 2026-11-01", "verified: 2026-11-10");
    replace(&s, &format!("{P}stamps.md"), "owner: me", "owner: me\nnext: call them\ndue: 2027-01-01");
    s.commit_on("2026-11-10", "projects: 1 file");
    // mechanical commits, by subject and by trailer, brain's and Pinax's, are no activity
    for (n, date, message) in [
        ("mech-bs", "2026-11-10", "brain sync: mechanical refresh (v19 → v20)"),
        ("mech-bt", "2026-11-11", "projects: 1 file\n\nBrain-Mechanical: true"),
        ("mech-ps", "2026-11-12", "pinax sync: stamp v23"),
        ("mech-pt", "2026-11-13", "projects: 1 file\n\nPinax-Mechanical: true"),
    ] {
        append(&s, &format!("{P}{n}.md"), "mechanical line\n");
        s.commit_on(date, message);
    }
    // the status line counts
    replace(&s, &format!("{P}status.md"), "status: active", "status: done\nfinished: 2026-11-15");
    s.commit_on("2026-11-15", "projects: 1 file");
    append(&s, &format!("{P}body.md"), "more notes\n");
    let body_sha = s.commit_on("2026-11-20", "projects: 1 file");
    // a log-only commit counts on its author date, not the entry's own
    log_line(&s, "log.md", "2026-01-01", "called the vendor about [[lgonly]]");
    let lgonly_sha = s.commit_on("2026-11-20", "log");
    // a log entry beside a frontmatter-only change is dropped; beside any body change, a reflow included, it counts
    replace(&s, &format!("{P}lgfm.md"), "verified: 2026-11-01", "verified: 2026-11-20");
    log_line(&s, "log.md", "2026-11-20", "weekly review: [[lgfm]]");
    append(&s, &format!("{P}lgbody.md"), "decided\n");
    log_line(&s, "log.md", "2026-11-20", "decided [[lgbody]]");
    replace(&s, &format!("{P}lgreflow.md"), "kept apart from", "kept   apart from");
    append(&s, &format!("{P}lgreflow.md"), "\n");
    log_line(&s, "log.md", "2026-11-20", "tidied [[lgreflow]] after the call");
    s.commit_on("2026-11-20", "projects: 3 files, log");
    // a line in the log archive counts; labelled, heading and path links resolve
    log_line(&s, "log-archive/2026.md", "2026-11-21", "archived mention of [[lgarch]]");
    s.commit_on("2026-11-21", "log-archive: 1 file");
    for link in ["[[lglabel|the project]]", "[[lgheading#Notes]]", "[[projects/lgpath]]"] {
        log_line(&s, "log.md", "2026-11-22", &format!("about {link}"));
    }
    s.commit_on("2026-11-22", "log");
    // a mechanical commit's log lines are no entries
    log_line(&s, "log-archive/2026.md", "2026-11-02", "an old entry about [[lgmech]]");
    s.commit_on("2026-11-25", "pinax rotate-log: 1 entries\n\nPinax-Mechanical: true");
    // a move rewrites links elsewhere (a log line among them): no activity for the pages rewritten, but an entry
    // beside a rewrite counts
    s.git(&["mv", &format!("{P}other.md"), &format!("{P}other2.md")]).ok();
    for rel in [format!("{P}linker.md"), format!("{P}lglink.md"), "log.md".to_owned()] {
        replace(&s, &rel, "[[other]]", "[[other2]]");
    }
    log_line(&s, "log.md", "2026-11-26", "called the vendor about [[lglink]], contract signed");
    let lglink_sha = s.commit_on("2026-11-26", "projects: 4 files, log");
    // a merge commit is skipped, and the merged commits are read
    s.git(&["checkout", "-q", "-b", "side"]).ok();
    append(&s, &format!("{P}merged.md"), "side work\n");
    s.commit_on("2026-12-02", "projects: 1 file");
    s.git(&["checkout", "-q", "main"]).ok();
    append(&s, &format!("{P}filler.md"), "main work\n");
    s.commit_on("2026-12-03", "projects: 1 file");
    s.git_on("2026-12-04", &["merge", "-q", "--no-ff", "-m", "projects: 1 file", "side"]).ok();
    // the author date survives a rebase
    s.git(&["checkout", "-q", "-b", "side2"]).ok();
    append(&s, &format!("{P}rebased.md"), "side work\n");
    s.commit_on("2026-12-05", "projects: 1 file");
    s.git(&["checkout", "-q", "main"]).ok();
    append(&s, &format!("{P}filler.md"), "more main work\n");
    s.commit_on("2026-12-06", "projects: 1 file");
    s.git(&["checkout", "-q", "side2"]).ok();
    s.git_env(
        &[("GIT_COMMITTER_DATE", "2026-12-07T10:00:00+01:00")],
        &["-c", "core.hooksPath=/dev/null", "rebase", "-q", "main"],
    )
    .ok();
    s.git(&["checkout", "-q", "main"]).ok();
    s.git(&["merge", "-q", "--ff-only", "side2"]).ok();
    assert_eq!(s.git(&["log", "-1", "--format=%as %cs"]).ok().stdout.trim(), "2026-12-05 2026-12-07");
    // the area's grandchild is worked on
    append(&s, &format!("{P}c1.md"), "moving\n");
    s.commit_on("2026-12-08", "projects: 1 file");
    // a rotation moves lines between log files: whatever the commit's message, moved lines are no entries, and a new
    // line beside them is one; then the archive moves whole to another year's file
    rotate(&s, "log-archive/2026.md");
    log_line(&s, "log.md", "2026-12-08", "called about [[beside]]");
    s.commit_on("2026-12-08", "log-archive: 1 file, log");
    let archive = s.read("log-archive/2026.md");
    s.write("log-archive/2025.md", &archive);
    std::fs::remove_file(s.store().join("log-archive/2026.md")).expect("removed");
    s.commit_on(TODAY, "log-archive: 2 files");
    // uncommitted: a frontmatter-only change is no activity, a body change is today's
    replace(&s, &format!("{P}fmonly.md"), "verified: 2026-11-01", &format!("verified: {TODAY}"));
    append(&s, &format!("{P}draft.md"), "draft\n");

    let doc = activity(&s);
    assert_eq!(doc["clock"], serde_json::json!({"state": "ok", "kind": "activity", "detail": null}));
    let pages = &doc["pages"];
    let want = [
        ("body", "2026-11-20"),
        ("stamps", "2026-11-01"),
        ("status", "2026-11-15"),
        ("linker", "2026-11-01"),
        ("mech-bs", "2026-11-01"),
        ("mech-bt", "2026-11-01"),
        ("mech-ps", "2026-11-01"),
        ("mech-pt", "2026-11-01"),
        ("fmonly", "2026-11-01"),
        ("draft", TODAY),
        ("merged", "2026-12-02"),
        ("filler", "2026-12-06"),
        ("rebased", "2026-12-05"),
        ("lgonly", "2026-11-20"),
        ("lgfm", "2026-11-01"),
        ("lgbody", "2026-11-20"),
        ("lgreflow", "2026-11-20"),
        ("lgarch", "2026-11-21"),
        ("lglabel", "2026-11-22"),
        ("lgheading", "2026-11-22"),
        ("lgpath", "2026-11-22"),
        ("lgmech", "2026-11-01"),
        ("lglink", "2026-11-26"),
        ("beside", "2026-12-08"),
        ("c1", "2026-12-08"),
        ("b1", "2026-09-01"),
    ];
    let mut wrong = Vec::new();
    for (stem, date) in want {
        let got = &pages[format!("{P}{stem}.md")];
        if got["date"] != date {
            wrong.push(format!("{stem}: want {date}, got {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(pages[format!("{P}body.md")]["evidence"], format!("commit {}", &body_sha[..7]));
    assert_eq!(pages[format!("{P}lgonly.md")]["evidence"], format!("log entry in commit {}", &lgonly_sha[..7]));
    assert_eq!(pages[format!("{P}lglink.md")]["evidence"], format!("log entry in commit {}", &lglink_sha[..7]));
    assert_eq!(pages[format!("{P}draft.md")]["evidence"], "uncommitted change");

    // An area is dated by its descendants and a goal stalls only with every live child; `--stale` stands in for
    // every threshold, a blocked page's included.
    let stale = refs(&s, &["--stale", "5"]);
    for quiet in ["b1", "stamps", "lgfm", "mech-pt"] {
        assert!(stale.iter().any(|r| r == quiet), "{quiet} is quiet: {stale:?}");
    }
    for moving in ["a1", "g1", "c1", "draft", "rebased", "beside", "status"] {
        assert!(!stale.iter().any(|r| r == moving), "{moving} is not quiet: {stale:?}");
    }
}

#[test]
fn activity_prints_each_page_s_date_and_its_evidence() {
    let s = git_store();
    project(&s, &format!("{P}px.md"), "2026-11-01");
    s.write("resources/notes.md", "# Notes\n\nno frontmatter here\n");
    s.commit_on("2026-11-20", "store: 4 files");
    let sha = s.git(&["rev-parse", "--short=7", "HEAD"]).ok().stdout.trim().to_owned();
    // a page git does not track yet is dated by `created` alone
    project(&s, &format!("{P}new.md"), "2026-12-01");
    let json = s.pinax(&["activity", "--json"]).ok();
    assert_eq!(
        json.stdout,
        format!(
            "{{\n  \"clock\": {{\n    \"state\": \"ok\",\n    \"kind\": \"activity\",\n    \"detail\": null\n  }},\n  \
             \"pages\": {{\n    \"projects/new.md\": {{\n      \"date\": \"2026-12-01\",\n      \"evidence\": \
             \"created\"\n    }},\n    \"projects/px.md\": {{\n      \"date\": \"2026-11-20\",\n      \"evidence\": \
             \"commit {sha}\"\n    }},\n    \"resources/notes.md\": {{\n      \"date\": \"2026-11-20\",\n      \
             \"evidence\": \"commit {sha}\"\n    }}\n  }}\n}}\n"
        )
    );
    let text = s.pinax(&["activity"]).ok();
    assert_eq!(
        text.stdout,
        format!(
            "2026-12-01  projects/new.md  (created)\n2026-11-20  projects/px.md  (commit {sha})\n\
             2026-11-20  resources/notes.md  (commit {sha})\n"
        )
    );
    assert_eq!(text.said(), Vec::<&str>::new());
}

#[test]
fn without_git_the_clock_is_degraded_and_dates_by_created_alone() {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write(&format!("{P}p1.md"), &page("projects/p1.md", "project", "active", "2026-10-01", ""));
    s.write("resources/r.md", "# R\n");
    let doc = activity(&s);
    assert_eq!(
        doc,
        serde_json::json!({
            "clock": {"state": "degraded", "kind": "activity", "detail": "not a git repository"},
            "pages": {"projects/p1.md": {"date": "2026-10-01", "evidence": "created"}},
        })
    );
    let run = s.pinax(&["activity"]).ok();
    assert_eq!(run.said(), ["clock degraded: not a git repository"]);
    assert_eq!(run.stdout, "2026-10-01  projects/p1.md  (created)\n");
    // q --stale names the degraded clock on stderr, and judges on `created`
    let run = s.pinax(&["q", "--stale", "30"]).ok();
    assert_eq!(
        run.said(),
        ["activity clock degraded (not a git repository): quiet is judged on `created` only — run `pinax activity \
          --warm` (a shallow clone: git fetch --unshallow)"]
    );
    assert!(run.stdout.contains(" p1 — P1"), "{}", run.stdout);
}

#[test]
fn a_repository_with_no_commit_dates_by_created() {
    let s = git_store();
    project(&s, &format!("{P}p1.md"), "2026-10-01");
    let doc = activity(&s);
    assert_eq!(doc["clock"]["state"], "ok");
    assert_eq!(doc["pages"], serde_json::json!({"projects/p1.md": {"date": "2026-10-01", "evidence": "created"}}));
}

#[test]
fn a_shallow_clone_gives_the_clock_created_only_and_says_so() {
    // A page worked on yesterday, created 69 days ago: quiet only to the shallow clone's `created`-only clock.
    let s = git_store();
    project(&s, &format!("{P}px.md"), "2026-10-01");
    s.commit_on("2026-10-01", "store: 3 files");
    append(&s, &format!("{P}px.md"), "x\n");
    s.commit_on("2026-12-08", "projects: 1 file");
    let shallow = s.root().join("shallow");
    let origin = format!("file://{}", s.store().display());
    s.git_in(s.root(), &["clone", "-q", "--depth", "1", &origin, shallow.to_str().expect("UTF-8")]).ok();
    let there = shallow.to_str().expect("UTF-8");

    let doc = s.pinax(&["--store", there, "activity", "--json"]).ok().json();
    assert_eq!(doc["clock"]["state"], "degraded");
    assert_eq!(doc["clock"]["detail"], "shallow clone: the history is incomplete");
    let run = s.pinax(&["--store", there, "q", "--stale", "30"]).ok();
    assert!(run.stdout.contains(" px — PX"), "{}", run.stdout);
    assert!(run.stderr.contains("activity clock degraded (shallow clone"), "{}", run.stderr);
    assert!(run.stderr.contains("`created` only"), "{}", run.stderr);
    assert!(run.stderr.contains("git fetch --unshallow"), "{}", run.stderr);

    let full = s.pinax(&["q", "--stale", "30"]).ok();
    assert!(!full.stderr.contains("clock degraded"), "{}", full.stderr);
    assert_eq!(full.stdout, "(no matches)\n");
}

/// A sandbox whose git (PINAX_GIT) is real git, except that the verb `verb` fails as git fails.
fn failing(verb: &str) -> Sandbox {
    let s = git_store();
    let shim = s.root().join(format!("git-no-{verb}"));
    std::fs::write(
        &shim,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = {verb} ] && {{ echo \"fatal: simulated {verb} failure\" >&2; \
             exit 128; }}; done\nexec git \"$@\"\n"
        ),
    )
    .expect("the shim written");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).expect("the shim's mode");
    }
    let shim = shim.to_str().expect("UTF-8").to_owned();
    s.with_env("PINAX_GIT", &shim)
}

#[test]
fn a_git_that_fails_degrades_the_clock() {
    for (verb, detail) in [("log", "git log: "), ("diff-index", "git diff-index: ")] {
        let s = failing(verb);
        project(&s, &format!("{P}px.md"), "2026-11-01");
        s.commit_on("2026-11-20", "store: 3 files");
        let doc = activity(&s);
        let clock = &doc["clock"];
        assert_eq!((clock["state"].as_str(), clock["kind"].as_str()), (Some("degraded"), Some("activity")), "{verb}");
        let said = clock["detail"].as_str().expect("a detail");
        assert!(said.starts_with(detail) && said.contains(&format!("simulated {verb} failure")), "{said}");
        assert_eq!(doc["pages"][format!("{P}px.md")], serde_json::json!({"date": "2026-11-01", "evidence": "created"}));
        let run = s.pinax(&["activity"]).ok();
        assert!(run.stderr.contains(&format!("clock degraded: {detail}")), "{}", run.stderr);
        assert!(run.stdout.contains("2026-11-01  projects/px.md  (created)"), "{}", run.stdout);
    }
}

#[test]
fn reading_the_working_tree_never_writes_the_index() {
    // A stat-dirty page (its content unchanged) is read and compared, never refreshed into the index: a concurrent
    // `git add` must not meet an index.lock.
    let s = git_store();
    project(&s, &format!("{P}px.md"), "2026-10-01");
    s.commit_on("2026-11-01", "store: 3 files");
    let file = std::fs::File::options().write(true).open(s.store().join("projects/px.md")).expect("the page");
    let later = file.metadata().and_then(|m| m.modified()).expect("its mtime") + std::time::Duration::from_secs(120);
    file.set_modified(later).expect("stat-dirty");
    let index = s.store().join(".git/index");
    let before = std::fs::read(&index).expect("the index");
    let doc = activity(&s);
    assert_eq!(std::fs::read(&index).expect("the index"), before);
    assert_eq!(doc["pages"][format!("{P}px.md")]["date"], "2026-11-01");
}

/// brain's PerKind store, on a history: an area and goal over a child that moved yesterday (a1, g1, c1), an area
/// and goal over a quiet child (a2, g2, c2), a goal with a quiet child (g4, c4), a goal that moved itself over a
/// quiet child (g5, c5), blocked work, planned, idea and done work, all created 2026-09-01.
fn per_kind() -> Sandbox {
    let s = git_store();
    let old = "2026-09-01";
    let put = |rel: &str, kind: &str, status: &str, extra: &str| s.write(rel, &page(rel, kind, status, old, extra));
    put("areas/a1.md", "area", "active", "");
    put("goals/g1.md", "goal", "active", "parent: \"[[a1]]\"\n");
    put("projects/c1.md", "project", "active", "parent: \"[[g1]]\"\nquiet_days: 0\n");
    put("areas/a2.md", "area", "active", "");
    put("goals/g2.md", "goal", "active", "parent: \"[[a2]]\"\n");
    put("projects/c2.md", "project", "active", "parent: \"[[g2]]\"\nquiet_days: 0\n");
    put("goals/g4.md", "goal", "active", "");
    put("projects/c4.md", "project", "active", "parent: \"[[g4]]\"\n");
    put("goals/g5.md", "goal", "active", "");
    put("projects/c5.md", "project", "active", "parent: \"[[g5]]\"\n");
    put("projects/b1.md", "project", "blocked", "");
    put("projects/pl.md", "project", "planned", "");
    put("projects/id.md", "project", "idea", "");
    put("projects/dn.md", "project", "done", "finished: 2026-09-01\n");
    s.commit_on(old, "store: 16 files");
    for rel in ["projects/c2.md", "projects/c4.md", "projects/c5.md"] {
        append(&s, rel, "a step\n");
    }
    s.commit_on("2026-10-01", "projects: 3 files");
    for rel in ["projects/c1.md", "goals/g5.md"] {
        append(&s, rel, "moving\n");
    }
    s.commit_on("2026-12-08", "goals: 1 file; projects: 1 file");
    s
}

#[test]
fn q_stale_lists_live_work_quiet_past_the_flag() {
    let s = per_kind();
    // a1 by its grandchild c1, g1 by its live child, g5 by its own activity; b1's block does not hide it from the
    // flag; planned, idea and done work is no live work
    assert_eq!(refs(&s, &["--stale", "30"]), ["a2", "b1", "c2", "c4", "c5", "g2", "g4"]);
    assert_eq!(refs(&s, &["--stale", "30", "--all"]), ["a2", "b1", "c2", "c4", "c5", "dn", "g2", "g4", "id", "pl"]);
    assert_eq!(refs(&s, &["--stale", "30", "--kind", "goal"]), ["g2", "g4"]);
    assert_eq!(refs(&s, &["--stale", "100"]), Vec::<String>::new());
    // without --stale, --all narrows nothing
    assert_eq!(refs(&s, &["--all", "--kind", "goal"]), ["g1", "g2", "g4", "g5"]);
    let run = s.pinax(&["q", "--stale", "30", "--kind", "goal"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn q_stale_s_flag_beats_quiet_days_and_activity_beats_the_stamps() {
    let s = git_store();
    let old = "2026-09-01";
    s.write("projects/p1.md", &page("projects/p1.md", "project", "active", old, "quiet_days: 0\n"));
    s.write("projects/p2.md", &page("projects/p2.md", "project", "active", old, ""));
    s.commit_on(old, "projects: 2 files");
    append(&s, "projects/p1.md", "step\n");
    s.commit_on("2026-11-29", "projects: 1 file");
    append(&s, "projects/p2.md", "step\n");
    s.commit_on("2026-12-08", "projects: 1 file");
    // p2's stamps say today: its activity says yesterday
    replace(&s, "projects/p2.md", "updated: 2026-09-01", &format!("updated: {TODAY}"));
    replace(&s, "projects/p2.md", "verified: 2026-09-01", &format!("verified: {TODAY}"));
    assert_eq!(refs(&s, &["--stale", "5"]), ["p1"]);
    assert_eq!(refs(&s, &["--stale", "0"]), ["p1", "p2"]);
    assert_eq!(refs(&s, &["--stale", "30"]), Vec::<String>::new());
}

#[test]
fn q_stale_takes_a_whole_number_of_days() {
    let s = git_store();
    // the parser's own words: a refused value, never an unknown flag
    for (bad, said) in [
        ("-1", "must be 0 or more, got -1"),
        ("x", "expected a whole number of days, got 'x'"),
        ("1.5", "expected a whole number of days, got '1.5'"),
    ] {
        let run: Run = s.pinax(&["q", "--stale", bad]).code(2);
        assert!(run.stderr.contains("--stale") && run.stderr.contains(said), "{bad}: {}", run.stderr);
    }
}

#[test]
fn a_locked_store_refuses_activity() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let run = s.pinax(&["activity"]).code(1);
    assert_eq!(run.said(), ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]);
}
