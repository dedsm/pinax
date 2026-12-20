//! The dstask read and what ST25 makes of it (E12 ST25; brain.py 6604–6647 `_dstask_read`, 5193–5208 `_retag_hints`,
//! 14829–14841 `_task_project_page`, 14844–14865 `_capture_file`'s item): the open tasks through `<dstask> show-open
//! --`, dstask found by PINAX_DSTASK, `tasks.timeout_seconds` and `tasks.enabled`; `pinax mv` of a person or series
//! page with no `dstask_tag` prints the line that retags each open task tagged with its old stem, and says so when
//! dstask cannot be read; `pinax capture --item` records the item, and a capture given no `--about` is about the page
//! its dstask task's project names. The cases are brain's (test_fast_dstask's reader and mv retag cases, the retag
//! line of test_fast_series, the --item cases of test_fast_capture_line and test_slow_capture, the dstask-context
//! case of test_slow_day), renamed by the glossary.

use pinax_spec::{Run, Sandbox, fm, task};
use serde_json::json;

/// The instant every run here is made at.
const NOW: &str = "2026-12-09T12:00:00Z";

/// A clean store at `NOW` with the stub dstask, holding the now page index.md links to.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW).with_dstask();
    s.clean_store();
    s.write("now.md", "# Now\n");
    s
}

/// Writes a person page `slug`, with `extra` frontmatter lines.
fn person(s: &Sandbox, slug: &str, extra: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(slug, "resource", "active", &["person"], extra));
}

/// `pinax mv <args>`, which must succeed.
#[track_caller]
fn mv(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["mv"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok()
}

/// The stdout lines of `run` that are dstask commands.
fn retags(run: &Run) -> Vec<&str> {
    run.stdout.lines().filter(|l| l.starts_with("dstask ")).collect()
}

/// The stderr lines of `run` that speak of dstask.
fn dstask_notes(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| l.contains("dstask")).collect()
}

// ------------------------------------------------------------------ mv's retag lines

#[test]
fn renaming_a_person_prints_the_retag_line_of_each_open_task_tagged_with_its_old_stem() {
    // test_fast_dstask: test_mv_prints_the_dstask_retag_lines, "renaming a person retags their tasks".
    let s = store();
    person(&s, "pat-doe", "");
    s.tasks(&json!([
        task("u1", 4, &["owed", "pat-doe"], ""),
        task("u2", 5, &["errand"], ""),
        task("u3", 9, &["pat-doe"], ""),
    ]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert!(
        run.stdout.ends_with("dstask 4 modify -pat-doe +pat-roe\ndstask 9 modify -pat-doe +pat-roe\n"),
        "the retag lines come last on stdout:\n{}",
        run.stdout
    );
    assert_eq!(retags(&run), ["dstask 4 modify -pat-doe +pat-roe", "dstask 9 modify -pat-doe +pat-roe"]);
    assert_eq!(dstask_notes(&run), Vec::<&str>::new());
    assert_eq!(s.dstask_calls(), ["show-open --"], "it asks for the open tasks with the double dash");
    assert!(s.store().join("resources/pat-roe.md").exists(), "the move is written");
}

#[test]
fn renaming_a_series_prints_the_retag_line_of_its_tasks() {
    // test_fast_series: the dstask retag line for a task tagged with the old stem. A series is renamed only to its
    // neutral id (`mv --neutral`, ST31), never by hand.
    let s = store();
    s.write("resources/sync-sam.md", &fm("Sync Sam", "resource", "active", &["series"], ""));
    s.tasks(&json!([task("u1", 4, &["owed", "sync-sam"], "")]));
    let run = mv(&s, &["sync-sam", "--neutral"]);
    let retags = retags(&run);
    let [line] = retags.as_slice() else { panic!("one retag line: {retags:?}") };
    let new = line.strip_prefix("dstask 4 modify -sync-sam +").expect("the old stem's tag replaced");
    assert!(pinax_spec::is_neutral(new), "by the neutral id: {line}");
}

#[test]
fn only_open_tasks_are_retagged() {
    // brain's DSTASK_OPEN: pending, active and paused; a resolved task is not open.
    let s = store();
    person(&s, "pat-doe", "");
    let with = |uuid: &str, id: u32, status: &str| {
        let mut t = task(uuid, id, &["pat-doe"], "");
        t["status"] = json!(status);
        t
    };
    s.tasks(&json!([
        with("u1", 1, "pending"),
        with("u2", 2, "active"),
        with("u3", 3, "paused"),
        with("u4", 4, "resolved")
    ]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!(
        retags(&run),
        ["dstask 1 modify -pat-doe +pat-roe", "dstask 2 modify -pat-doe +pat-roe", "dstask 3 modify -pat-doe +pat-roe"]
    );
}

#[test]
fn a_page_with_a_dstask_tag_a_kept_stem_or_no_person_tag_prints_nothing_and_never_reads_dstask() {
    // test_fast_dstask: test_mv_prints_the_dstask_retag_lines, its other cases.
    let s = store();
    person(&s, "sam-roe", "dstask_tag: lead\n");
    person(&s, "kim-poe", "");
    s.write("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    s.tasks(&json!([
        task("u4", 6, &["lead", "sam-roe"], ""),
        task("u5", 7, &["kim-poe"], ""),
        task("u6", 8, &["p1"], "")
    ]));
    for (args, why) in [
        (["sam-roe", "resources/sam-poe"], "a page with a dstask_tag keeps its tag"),
        (["kim-poe", "archive/kim-poe"], "a move that keeps the stem"),
        (["p1", "projects/p2"], "a page that is neither a person nor a series"),
    ] {
        let run = mv(&s, &args);
        assert_eq!(retags(&run), Vec::<&str>::new(), "{why}");
        assert_eq!(dstask_notes(&run), Vec::<&str>::new(), "{why}");
    }
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "dstask is read only for a renamed person or series");
}

#[test]
fn a_dstask_with_a_context_active_is_bypassed() {
    // test_slow_day's dstask-context case: `show-open --` bypasses an active context.
    let s = store();
    person(&s, "pat-doe", "");
    s.dstask_mode("context-empty");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!(retags(&run), ["dstask 4 modify -pat-doe +pat-roe"]);
}

/// The note `mv` gives when dstask cannot be read, `detail` being why.
fn unreadable(detail: &str) -> String {
    format!(
        "note: dstask could not be read ({detail}) — tasks tagged +pat-doe need `dstask <id> modify -pat-doe +pat-roe`"
    )
}

#[test]
fn an_unreadable_dstask_is_said_on_stderr_and_the_move_still_goes() {
    // test_fast_dstask: "an unreadable dstask is said, not ignored", and the reader's unavailable states.
    for (mode, tasks, detail) in [
        ("exit1", json!([]), "dstask: simulated failure"),
        ("badjson", json!([]), "dstask output is not JSON"),
        ("json", json!({"tasks": []}), "dstask output is not JSON (a list of tasks)"),
    ] {
        let s = store();
        person(&s, "pat-doe", "");
        s.dstask_mode(mode);
        s.tasks(&tasks);
        let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
        assert_eq!(dstask_notes(&run), [unreadable(detail)], "{mode}");
        assert_eq!(retags(&run), Vec::<&str>::new(), "{mode}");
        assert!(run.stdout.starts_with("moved resources/pat-doe.md → resources/pat-roe.md"), "{mode}");
    }
}

#[test]
fn a_dstask_past_its_timeout_is_unavailable() {
    // test_fast_dstask: test_the_timeout_is_a_key_a_token_and_bounded (tasks.timeout_seconds, 1 the smallest).
    let s = store();
    person(&s, "pat-doe", "");
    s.write("pinax.toml", "[tasks]\ntimeout_seconds = 1\n");
    s.dstask_mode("timeout");
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    let notes = dstask_notes(&run);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with("note: dstask could not be read ("), "{notes:?}");
    assert!(notes[0].contains("timed out after 1s) — tasks tagged +pat-doe need"), "{notes:?}");
}

#[test]
fn an_absent_or_switched_off_dstask_says_nothing() {
    // test_fast_dstask: a missing binary is absent; off in local.toml, never run.
    let s = store();
    person(&s, "pat-doe", "");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    s.write_local(&format!("[stores.\"{}\".tasks]\nenabled = false\n", s.store().display()));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!((retags(&run), dstask_notes(&run)), (vec![], vec![]), "off");
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "a dstask switched off is never run");

    let s = store();
    person(&s, "pat-doe", "");
    let nowhere = s.root().join("nowhere").join("dstask");
    let run = s.pinax_with_env(&["mv", "pat-doe", "resources/pat-roe"], "PINAX_DSTASK", nowhere.to_str().unwrap()).ok();
    assert_eq!((retags(&run), dstask_notes(&run)), (vec![], vec![]), "a missing binary");

    // With no PINAX_DSTASK, a missing repository is absent: the dstask on PATH is never run.
    let s = Sandbox::new().at(NOW).with_dstask_on_path().with_env("DSTASK_GIT_REPO", "/nonexistent/dstask");
    s.clean_store();
    s.write("now.md", "# Now\n");
    person(&s, "pat-doe", "");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!((retags(&run), dstask_notes(&run)), (vec![], vec![]), "no repository");
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "no repository: dstask is never run");
}

#[test]
fn without_pinax_dstask_the_dstask_on_path_reads_the_repository_dstask_git_repo_names() {
    // The lookup's last step: no PINAX_DSTASK (and no path baked into a dev build), so dstask is found on PATH, and
    // the repository DSTASK_GIT_REPO names (the sandbox's own, which exists) lets it run.
    let s = Sandbox::new().at(NOW).with_dstask_on_path();
    s.clean_store();
    s.write("now.md", "# Now\n");
    person(&s, "pat-doe", "");
    s.tasks(&json!([task("u1", 4, &["pat-doe"], "")]));
    let run = mv(&s, &["pat-doe", "resources/pat-roe"]);
    assert_eq!(retags(&run), ["dstask 4 modify -pat-doe +pat-roe"]);
    assert_eq!(s.dstask_calls(), ["show-open --"]);
}

// ------------------------------------------------------------------ capture --item

/// A store with project-x and the stub dstask, at `NOW`.
fn capture_store() -> Sandbox {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("projects/project-y.md", &fm("Project Y", "project", "active", &[], ""));
    s
}

/// `pinax capture <args>`, which must succeed; the content of the one capture in the inbox.
#[track_caller]
fn captured(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["capture"];
    argv.extend_from_slice(args);
    let run = s.pinax(&argv).ok();
    let inbox: Vec<(String, Vec<u8>)> = s.tree().into_iter().filter(|(p, _)| p.starts_with("raw/inbox/")).collect();
    assert_eq!(inbox.len(), 1, "{args:?}: one capture in the inbox");
    let (path, bytes) = &inbox[0];
    assert!(run.stdout.starts_with(&format!("{path} ← entry e-")), "{}", run.stdout);
    let content = String::from_utf8(bytes.clone()).expect("a capture is text");
    std::fs::remove_file(s.store().join(path)).expect("the capture removed");
    content
}

#[test]
fn item_is_recorded_after_about_and_before_from() {
    // test_fast_capture_line: test_the_plain_command_writes_the_file_the_inbox_document_reads.
    let s = capture_store();
    assert_eq!(
        captured(
            &s,
            &["--about", "project-x", "--item", "projects/project-x.md", "--from", "browse", "ask when it is due"]
        ),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: projects/project-x.md\nfrom: browse\n---\nask when it is due\n"
    );
    assert_eq!(s.dstask_calls(), Vec::<String>::new(), "an item that is not a dstask task reads no dstask");
}

#[test]
fn a_dstask_item_with_no_about_is_about_its_project_s_page() {
    // test_fast_capture_line: the task's project page, and when there is none.
    let s = capture_store();
    s.write("projects/twin.md", &fm("Twin", "project", "active", &[], ""));
    s.write("areas/twin.md", &fm("Twin", "area", "active", &[], ""));
    s.tasks(&json!([
        task("u-1", 1, &[], "project-x"),
        task("u-2", 2, &[], "no-such-page"),
        task("u-3", 3, &[], ""),
        task("u-4", 4, &[], "twin"),
    ]));
    assert_eq!(
        captured(&s, &["--item", "dstask:u-1", "--from", "today", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-x]]\"\nitem: \"dstask:u-1\"\nfrom: today\n---\ncall them\n"
    );
    assert_eq!(s.dstask_calls(), ["show-open --"]);
    for uuid in ["u-2", "u-3", "u-4", "gone"] {
        assert_eq!(
            captured(&s, &["--item", &format!("dstask:{uuid}"), "call them"]),
            format!("---\ncaptured: 2026-12-09 12:00\nitem: \"dstask:{uuid}\"\n---\ncall them\n"),
            "{uuid}: no page, no project, two pages of that name, no such task"
        );
    }
}

#[test]
fn an_explicit_about_wins_over_the_task_s_project_and_reads_no_dstask() {
    let s = capture_store();
    s.tasks(&json!([task("u-1", 1, &[], "project-x")]));
    assert_eq!(
        captured(&s, &["--about", "project-y", "--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nabout: \"[[project-y]]\"\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
    assert_eq!(s.dstask_calls(), Vec::<String>::new());
}

#[test]
fn an_unreadable_dstask_leaves_the_capture_about_nothing() {
    let s = capture_store();
    s.dstask_mode("exit1");
    assert_eq!(
        captured(&s, &["--item", "dstask:u-1", "call them"]),
        "---\ncaptured: 2026-12-09 12:00\nitem: \"dstask:u-1\"\n---\ncall them\n"
    );
}

#[test]
fn item_refusals() {
    // test_fast_capture_line: test_refusals_carry_their_code and test_argument_combinations_that_are_refused.
    let s = capture_store();
    let refused = |args: &[&str]| {
        let mut argv = vec!["capture"];
        argv.extend_from_slice(args);
        let before = s.tree();
        let run = s.pinax(&argv).code(1);
        assert_eq!(s.tree(), before, "{args:?} wrote nothing");
        run.said().join("\n")
    };
    assert_eq!(
        refused(&["--title", "t2", "--item", "x", "x"]),
        "pinax: --item and --from go with an inbox capture, not a named raw file"
    );
    for item in [" padded ", "two\nlines", ""] {
        assert_eq!(refused(&["--item", item, "x"]), format!("pinax: --item '{item}' is not a valid value"), "{item:?}");
    }
    assert_eq!(
        refused(&["--item", " padded ", "--from", "a b", "x"]),
        "pinax: --item ' padded ' is not a valid value",
        "--item is checked before --from"
    );
    assert_eq!(s.dstask_calls(), Vec::<String>::new());
}
