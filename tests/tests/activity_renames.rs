//! The activity clock's rename pairing (ST20; brain.py 7169–7207 `_pair_renames`, 7661–7754 `_clock_apply`; the
//! rename cases of test_slow_activity's `test_what_dates_a_page` and test_fast_activity's `test_rename_pairing`).
//!
//! git's history is read without its rename detection: a commit that moves a page deletes one path and adds another,
//! and the clock pairs them itself, the same way for plaintext and encrypted pages: equal blob ids first, then by the
//! ratio of their lines (at least 0.5), greedily from the highest, ties by path. A paired page keeps the date it had
//! under its old path, and the move dates it only when it changed its substance; an addition left unpaired is a new
//! page.

use pinax_spec::Sandbox;
use serde_json::Value;

const NOW: &str = "2026-12-09T09:00:00Z";
const P: &str = "projects/";

/// A project as brain's workload `fm` writes it, created on `created`, its body its stem's own.
fn project(rel: &str, created: &str) -> String {
    let stem = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".md");
    let title = stem.to_uppercase();
    format!(
        "---\ntitle: {title}\nkind: project\nstatus: active\nowner: me\ncreated: {created}\nupdated: {created}\n\
         verified: {created}\nstarted: {created}\n---\n\n# {title}\n\nwork notes on {stem}, kept apart from the \
         others\n"
    )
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

/// `pinax activity --json`'s pages, which must succeed with the clock ok.
#[track_caller]
fn pages(s: &Sandbox) -> Value {
    let doc = s.pinax(&["activity", "--json"]).ok().json();
    assert_eq!(doc["clock"]["state"], "ok", "{doc}");
    doc["pages"].clone()
}

#[test]
fn a_moved_page_keeps_its_date_unless_the_move_changed_its_substance() {
    // Over git-crypt: the blobs a move pairs by are read decrypted, as every other blob is.
    let s = Sandbox::new().at(NOW);
    s.crypt_store();
    for n in ["linker", "other", "ren-exact", "ren-ws", "ren-edit"] {
        s.write(&format!("{P}{n}.md"), &project(&format!("{P}{n}.md"), "2026-11-01"));
    }
    append(&s, &format!("{P}linker.md"), "See [[other]].\n");
    s.commit_on("2026-11-01", "projects: 5 files");
    for n in ["ren-exact", "ren-ws", "ren-edit"] {
        append(&s, &format!("{P}{n}.md"), &format!("progress on {n}\n"));
    }
    s.commit_on("2026-11-10", "projects: 3 files");
    // a move that rewrites the links to it elsewhere: neither page moved nor the page rewritten is worked on
    s.git(&["mv", &format!("{P}other.md"), &format!("{P}other2.md")]).ok();
    replace(&s, &format!("{P}linker.md"), "[[other]]", "[[other2]]");
    s.commit_on("2026-11-26", "projects: 3 files");
    // an exact move, to another bucket
    std::fs::create_dir_all(s.store().join("archive")).expect("the archive bucket");
    s.git(&["mv", &format!("{P}ren-exact.md"), "archive/ren-exact.md"]).ok();
    s.commit_on("2026-11-27", "projects: 1 file, archive: 1 file");
    // a move with an edit that changes no substance (whitespace)
    s.git(&["mv", &format!("{P}ren-ws.md"), &format!("{P}ren-ws2.md")]).ok();
    replace(&s, &format!("{P}ren-ws2.md"), "progress on ren-ws", "progress on ren-ws   ");
    s.commit_on("2026-11-28", "projects: 2 files");
    // a move with a substantive edit
    s.git(&["mv", &format!("{P}ren-edit.md"), &format!("{P}ren-edit2.md")]).ok();
    append(&s, &format!("{P}ren-edit2.md"), "more\n");
    let edit_sha = s.commit_on("2026-11-29", "projects: 2 files");

    let pages = pages(&s);
    let want = [
        ("projects/linker.md", "2026-11-01"),
        ("projects/other2.md", "2026-11-01"),
        ("archive/ren-exact.md", "2026-11-10"),
        ("projects/ren-ws2.md", "2026-11-10"),
        ("projects/ren-edit2.md", "2026-11-29"),
    ];
    let mut wrong = Vec::new();
    for (path, date) in want {
        if pages[path]["date"] != date {
            wrong.push(format!("{path}: want {date}, got {}", pages[path]));
        }
    }
    assert!(wrong.is_empty(), "{}\n{pages}", wrong.join("\n"));
    assert_eq!(pages["projects/ren-edit2.md"]["evidence"], format!("commit {}", &edit_sha[..7]));
    for gone in ["projects/other.md", "projects/ren-exact.md", "projects/ren-ws.md", "projects/ren-edit.md"] {
        assert!(pages.get(gone).is_none(), "{gone} is no page any more: {pages}");
    }
}

/// The text of a page with no frontmatter: dated by its history alone, so a page the clock does not pair in a
/// mechanical commit has no date at all.
fn lines(prefix: &str, n: usize, extra: &[&str]) -> String {
    let mut text: String = (0..n).map(|i| format!("{prefix}{i}\n")).collect();
    for line in extra {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// A pairing case: its name, the pages deleted and added (each a path and its text), and the pairs (new path, old
/// path) it must make.
type Case<'a> = (&'a str, &'a [(&'a str, String)], &'a [(&'a str, String)], &'a [(&'a str, &'a str)]);

#[test]
fn the_clock_pairs_deletions_and_additions_by_content() {
    // Each case deletes pages and adds others in a mechanical commit, which dates nothing: a page the clock pairs
    // carries its old path's date, one it leaves unpaired has none. Every old page is first worked on, on a day of
    // its own.
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.git_init();
    let cases: [Case<'_>; 5] = [
        (
            "equal blob ids pair first",
            &[("projects/eq-a.md", lines("alpha ", 6, &[])), ("projects/eq-b.md", lines("beta ", 6, &[]))],
            &[("archive/eq-b.md", lines("beta ", 6, &[])), ("archive/eq-a.md", lines("alpha ", 6, &[]))],
            &[("archive/eq-a.md", "projects/eq-a.md"), ("archive/eq-b.md", "projects/eq-b.md")],
        ),
        (
            "a rename with edits pairs by ratio",
            &[("projects/px.md", lines("line ", 10, &[]))],
            &[("projects/py.md", lines("line ", 10, &["one more"])), ("projects/pz.md", lines("other ", 10, &[]))],
            &[("projects/py.md", "projects/px.md")],
        ),
        (
            "below half is no rename",
            &[("projects/lo-a.md", "a\nb\nc\nd\n".to_owned())],
            &[("projects/lo-b.md", "w\nx\ny\nz\n".to_owned())],
            &[],
        ),
        (
            "greedy, the highest ratio first",
            &[("projects/gr-old.md", lines("l", 10, &[]))],
            &[
                ("projects/gr-far.md", lines("l", 10, &["x", "y", "z"])),
                ("projects/gr-near.md", lines("l", 10, &["x"])),
            ],
            &[("projects/gr-near.md", "projects/gr-old.md")],
        ),
        (
            "equal ratios: the first by path",
            &[("projects/eqr-old.md", lines("m", 10, &[]))],
            &[("projects/eqr-far.md", lines("m", 10, &["y"])), ("projects/eqr-near.md", lines("m", 10, &["x"]))],
            &[("projects/eqr-far.md", "projects/eqr-old.md")],
        ),
    ];
    let mut day = 1;
    let mut dated = std::collections::BTreeMap::new();
    for (_, dels, _, _) in &cases {
        for (path, text) in *dels {
            let date = format!("2026-10-{day:02}");
            s.write(path, text);
            s.commit_on(&date, "projects: 1 file");
            dated.insert(*path, date);
            day += 1;
        }
    }
    for (name, dels, adds, _) in &cases {
        for (path, _) in *dels {
            std::fs::remove_file(s.store().join(path)).expect("removed");
        }
        for (path, text) in *adds {
            s.write(path, text);
        }
        s.commit_on("2026-11-20", &format!("projects: moved ({name})\n\nPinax-Mechanical: true"));
    }

    let pages = pages(&s);
    let mut wrong = Vec::new();
    for (name, dels, adds, pairs) in &cases {
        for (path, _) in *dels {
            if pages.get(*path).is_some() {
                wrong.push(format!("{name}: {path} was deleted, yet dated {}", pages[*path]));
            }
        }
        for (path, _) in *adds {
            let want = pairs.iter().find(|(new, _)| new == path).map(|(_, old)| dated[old].as_str());
            let got = pages.get(*path).and_then(|p| p["date"].as_str());
            if got != want {
                wrong.push(format!("{name}: {path}: want {want:?}, got {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}\n{pages}", wrong.join("\n"));
}

#[test]
fn a_log_entry_after_a_move_names_the_moved_page() {
    // The page set the log's links resolve against follows the move: an entry naming the new stem dates the moved
    // page, which kept its history.
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.git_init();
    s.write(&format!("{P}alpha.md"), &project(&format!("{P}alpha.md"), "2026-10-01"));
    s.commit_on("2026-10-05", "projects: 1 file");
    s.git(&["mv", &format!("{P}alpha.md"), &format!("{P}beta.md")]).ok();
    s.commit_on("2026-11-01", "projects: 2 files");
    let before = pages(&s);
    assert_eq!(before["projects/beta.md"]["date"], "2026-10-05", "{before}");
    s.write("log.md", "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-11-15 — called about [[beta]]\n");
    let sha = s.commit_on("2026-11-15", "log");
    let after = pages(&s);
    assert_eq!(
        after["projects/beta.md"],
        serde_json::json!({"date": "2026-11-15", "evidence": format!("log entry in commit {}", &sha[..7])})
    );
}
