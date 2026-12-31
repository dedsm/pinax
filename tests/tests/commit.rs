use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::coded::{code_of, codes_in, without_codes};
use pinax_spec::long_log::{
    ARCHIVES, LIMIT, THEIRS, as_rotate_log_leaves, commits_a_log, committed_logs, git_that_fails_after, lines_of,
    log_of, logs,
};
use pinax_spec::work_changed::is_a_program;
use pinax_spec::work_changed::is_undone;
use pinax_spec::{GITKEEP, PAGE, Run, STAMP, Sandbox, fm};

const FIXED_CLOCK: &str = "pinax: test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts \
                           in, with `git config pinax.fixedClockCommits true`)";

const NEWER: &str = "store v99 is newer than this CLI (v24): rebuild before committing";

const TODAY: &str = "2026-01-15";

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s
}

fn project(title: &str) -> String {
    fm(title, "project", "active", &[], "")
}

fn commit(s: &Sandbox, args: &[&str]) -> Run {
    let mut all = vec!["commit"];
    all.extend(args);
    s.pinax(&all)
}

fn state(s: &Sandbox) -> (String, String, String) {
    (
        s.git(&["rev-parse", "HEAD"]).ok().stdout,
        staged(s),
        s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout,
    )
}

fn staged(s: &Sandbox) -> String {
    s.git(&["diff", "--cached", "--name-only"]).ok().stdout
}

fn count(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

fn tracked(s: &Sandbox, path: &str) -> bool {
    !s.git(&["ls-files", "--", path]).ok().stdout.trim().is_empty()
}

fn show(s: &Sandbox, at: &str) -> String {
    s.git(&["show", "--textconv", at]).ok().stdout
}

fn message(s: &Sandbox) -> String {
    s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end().to_owned()
}

#[track_caller]
fn refused(s: &Sandbox, args: &[&str], why: &str) -> Run {
    let before = state(s);
    let run = commit(s, args).code(1);
    assert_eq!(run.stdout, "", "{}", run.stderr);
    assert!(run.stderr.contains(why), "expected {why:?} in:\n{}", run.stderr);
    assert_eq!(state(s), before, "the refusal changed the store");
    run
}

#[test]
fn every_kind_of_path_in_one_commit() {
    let s = store();
    for slug in ["p1", "p2", "p3", "p4", "p5"] {
        s.write(&format!("projects/{slug}.md"), &project(slug));
    }
    let n = count(&s);
    commit(&s, &["projects"]).ok();
    assert_eq!(count(&s), n + 1);
    assert!(["p1", "p2", "p3", "p4", "p5"].iter().all(|p| tracked(&s, &format!("projects/{p}.md"))));
    s.git(&["rm", "-q", "projects/p1.md", "projects/p2.md"]).ok();
    fs::remove_file(s.store().join("projects/p3.md")).expect("removed");
    s.pinax(&["mv", "p4", "archive/p4"]).ok();
    s.pinax(&["set", "p5", "summary", "changed"]).ok();
    let p2 = s.store().join("projects/p2.md");
    s.pinax_in(
        &s.store().join("projects"),
        &[
            "commit",
            "--same-facts",
            "projects/p1.md",
            p2.to_str().expect("UTF-8"),
            "projects/p3.md",
            "projects/p4.md",
            "archive/p4.md",
            "./p5.md",
        ],
    )
    .ok();
    for (path, kept) in [
        ("projects/p1.md", false),
        ("projects/p2.md", false),
        ("projects/p3.md", false),
        ("projects/p4.md", false),
        ("archive/p4.md", true),
        ("projects/p5.md", true),
    ] {
        assert_eq!(tracked(&s, path), kept, "{path}");
    }
    assert_eq!(count(&s), n + 2, "one commit of them all");
    let status = s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout;
    let left: Vec<&str> = status.lines().filter(|l| &l[3..] != "index.md").collect();
    assert_eq!(left, Vec::<&str>::new());
    assert!(show(&s, "HEAD:projects/p5.md").contains("changed"));
    refused(&s, &["projects/p1.md"], "pinax: projects/p1.md: no such path in the working tree, the index or HEAD");
}

#[test]
fn paths_read_from_stdin_make_one_commit() {
    let s = store();
    s.write("projects/a.md", &project("A"));
    s.write("projects/b c.md", &project("B C"));
    let n = count(&s);
    s.pinax_with_input(&["commit", "--paths-from-stdin"], "projects/a.md\0projects/b c.md\0").ok();
    assert_eq!(count(&s), n + 1);
    assert!(tracked(&s, "projects/a.md") && tracked(&s, "projects/b c.md"));
}

#[test]
fn paths_on_stdin_and_as_arguments_are_refused() {
    let s = store();
    s.write("projects/a.md", &project("A"));
    let before = state(&s);
    let run = s.pinax_with_input(&["commit", "--paths-from-stdin", "projects/a.md"], "projects/a.md\0").code(1);
    assert!(
        run.stderr.contains("pinax: pass the paths as arguments OR on stdin (--paths-from-stdin), not both"),
        "{}",
        run.stderr
    );
    let run = s.pinax_with_input(&["commit", "--paths-from-stdin"], "").code(1);
    assert!(run.stderr.contains("pinax: no paths on stdin"), "{}", run.stderr);
    assert_eq!(state(&s), before);
}

#[test]
fn the_whole_store_and_a_path_outside_it_are_refused() {
    let s = store();
    let resolved = fs::canonicalize(s.store()).expect("the store resolves");
    let outside = s.root().join("x.md").display().to_string();
    let before = state(&s);
    let cases = [
        (s.store(), ".", ". is the whole store — name the files to commit".to_owned()),
        (s.store().join("projects"), "..", ".. is the whole store — name the files to commit".to_owned()),
        (s.store(), "../x.md", format!("../x.md is outside {}", resolved.display())),
        (s.root().to_path_buf(), "./x.md", format!("./x.md is outside {}", resolved.display())),
        (s.store(), "projects/../../x.md", format!("projects/../../x.md is outside {}", resolved.display())),
        (s.store(), &outside, format!("{outside} is outside {}", resolved.display())),
    ];
    for (cwd, raw, why) in cases {
        let run = s.pinax_in(&cwd, &["commit", raw]).code(1);
        assert!(run.stderr.contains(&format!("pinax: {why}")), "{raw}: {}", run.stderr);
    }
    assert_eq!(state(&s), before);
}

#[test]
fn a_path_inside_the_store_is_its_whatever_form_names_it() {
    let s = store();
    s.write("log.md", "# Log\n\n- 2026-01-01 — x\n");
    s.write("projects/p1.md", &project("P1"));
    let p1 = s.store().join("projects/p1.md");
    s.pinax_in(&s.store().join("projects"), &["commit", "projects/../log.md"]).ok();
    assert!(tracked(&s, "log.md"));
    s.pinax(&["commit", p1.to_str().expect("UTF-8")]).ok();
    assert!(tracked(&s, "projects/p1.md"));
    s.write("log.md", "# Log\n\n- 2026-01-02 — y\n- 2026-01-01 — x\n");
    s.pinax_in(&s.store().join("projects"), &["commit", "../log.md"]).ok();
    assert!(show(&s, "HEAD:log.md").contains("2026-01-02"));
    s.write("log.md", "# Log\n\n- 2026-01-03 — z\n");
    s.pinax_in(&s.store(), &["commit", "./log.md"]).ok();
    assert!(show(&s, "HEAD:log.md").contains("2026-01-03"));
}

#[test]
fn a_typo_refuses_before_anything_is_staged() {
    let s = store();
    s.write("projects/mine.md", &project("Mine"));
    refused(
        &s,
        &["projects/mine.md", "projects/nope.md"],
        "pinax: projects/nope.md: no such path in the working tree, the index or HEAD",
    );
}

#[test]
fn nothing_to_commit_is_refused() {
    let s = store();
    refused(&s, &["PERSONAL.md"], "pinax: nothing to commit — none of the given paths changed");
}

#[test]
fn log_md_and_log_together_are_refused() {
    let s = store();
    s.pinax(&["log", "typed by hand"]).ok();
    let log = s.read("log.md");
    refused(&s, &["--log", "and this too", "log.md"], "pinax: pass log.md OR --log, not both");
    assert_eq!(s.read("log.md"), log);
}

#[test]
fn another_session_s_staged_change_stays_staged() {
    let s = store();
    s.write("projects/mine.md", &project("Mine"));
    s.stage_foreign(&[("projects/theirs.md", &project("Theirs")), ("areas/x.md", "x\n")]);
    let run = refused(
        &s,
        &["projects/mine.md"],
        "pinax: other changes are already staged — most likely another session's, so they are not yours to commit:\n  \
         areas/x.md\n  projects/theirs.md\nLeave them alone; tell the user, and commit once that session has committed \
         (or with their go-ahead).",
    );
    assert!(!run.stderr.contains("projects/mine.md"), "{}", run.stderr);
    assert_eq!(staged(&s), "areas/x.md\nprojects/theirs.md\n");
}

#[test]
fn a_staged_path_the_commit_covers_is_its_own() {
    let s = store();
    s.stage("projects/mine.md", &project("Mine"));
    let n = count(&s);
    commit(&s, &["projects"]).ok();
    assert_eq!((count(&s), staged(&s)), (n + 1, String::new()));
}

#[test]
fn a_staged_generated_file_is_never_foreign() {
    let s = store();
    s.write("projects/mine.md", &project("Mine"));
    s.stage("index.md", "# Index\n");
    let n = count(&s);
    commit(&s, &["projects/mine.md"]).ok();
    assert_eq!(count(&s), n + 1);
    assert!(tracked(&s, "projects/mine.md") && tracked(&s, "index.md"));
}

#[test]
fn the_fixed_clock_refuses_a_commit_unless_the_store_opts_in() {
    let s = Sandbox::new();
    s.crypt_store();
    s.clean_store();
    s.write("index.md", "# Index\n");
    s.commit_all("store: 3 files");
    s.write("projects/mine.md", &project("Mine"));
    let run = refused(&s, &["projects/mine.md"], FIXED_CLOCK);
    assert_eq!(run.said(), [FIXED_CLOCK]);
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    s.warm("off");
    s.install_hooks();
    commit(&s, &["projects/mine.md"]).ok();
    assert!(tracked(&s, "projects/mine.md"));
}

#[test]
fn the_fixed_clock_is_refused_before_the_store_s_state() {
    let s = Sandbox::new();
    s.locked_store();
    let run = commit(&s, &[PAGE]).code(1);
    assert_eq!(run.said(), [FIXED_CLOCK]);
}

#[test]
fn a_store_newer_than_the_binary_is_refused() {
    let s = store();
    s.write(STAMP.0, "99\n");
    s.write("projects/p2.md", &project("P2"));
    refused(&s, &["projects/p2.md"], &format!("pinax: {NEWER}"));
}

#[test]
fn a_newer_stamp_in_the_index_alone_is_refused() {
    let s = store();
    s.stage(STAMP.0, "99\n");
    s.write(STAMP.0, "24\n");
    s.write("projects/p2.md", &project("P2"));
    refused(&s, &["projects/p2.md"], &format!("pinax: {NEWER}"));
}

#[test]
fn a_committed_newer_stamp_cannot_be_hidden() {
    let s = store();
    s.stage(STAMP.0, "99\n");
    s.git(&["-c", "core.hooksPath=/dev/null", "commit", "-q", "--no-verify", "-m", "store: 1 file"]).ok();
    s.write("projects/p2.md", &project("P2"));
    s.git(&["rm", "-q", STAMP.0]).ok();
    refused(&s, &["projects/p2.md"], &format!("pinax: {NEWER}"));
}

#[test]
fn whether_anything_is_staged_is_asked_of_the_blobs() {
    let s = store();
    let fake = s.root().join("fake-git-crypt");
    fs::write(&fake, "#!/bin/sh\necho same\n").expect("written");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("executable");
    s.git(&["config", "diff.git-crypt.textconv", &format!("\"{}\" diff", fake.display())]).ok();
    s.write(PAGE, &format!("{}\nchanged\n", project("P")));
    let n = count(&s);
    commit(&s, &[PAGE]).ok();
    assert_eq!(count(&s), n + 1);
}

#[test]
fn the_log_entry_goes_into_the_staged_and_the_working_log() {
    let s = store();
    s.pinax(&["log", "an earlier entry"]).ok();
    commit(&s, &["log.md"]).ok();
    s.pinax(&["log", "theirs, uncommitted"]).ok();
    s.write("projects/mine.md", &project("Mine"));
    commit(&s, &["--log", "mine", "projects/mine.md"]).ok();
    let committed = show(&s, "HEAD:log.md");
    assert!(committed.contains(&format!("- {TODAY} — mine\n- {TODAY} — an earlier entry\n")), "{committed}");
    assert!(!committed.contains("theirs"), "{committed}");
    let working = s.read("log.md");
    assert!(
        working.contains(&format!("- {TODAY} — mine\n- {TODAY} — theirs, uncommitted\n- {TODAY} — an earlier entry\n")),
        "{working}"
    );
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, " M log.md\n", "their entry stays uncommitted");
}

#[test]
fn a_log_entry_alone_is_a_commit() {
    let s = store();
    let n = count(&s);
    commit(&s, &["--log", "only this"]).ok();
    assert_eq!(count(&s), n + 1);
    assert_eq!(
        s.read("log.md"),
        format!("# Log\n\nAppend-only activity log. Newest first.\n\n- {TODAY} — only this\n")
    );
    assert_eq!(show(&s, "HEAD:log.md"), s.read("log.md"));
}

#[test]
fn the_generated_message_and_a_generated_m_end_to_end() {
    let s = store();
    for (bucket, slug) in [("projects", "p1"), ("goals", "g1"), ("resources", "r1")] {
        s.write(&format!("{bucket}/{slug}.md"), &project(slug));
    }
    commit(&s, &["--log", "added three", "projects/p1.md", "goals/g1.md", "resources/r1.md"]).ok();
    assert_eq!(message(&s), "goals: 1 file; projects: 1 file; resources: 1 file, log");
    assert!(show(&s, "HEAD:log.md").contains(&format!("- {TODAY} — added three")));
    s.write("README.md", "changed\n");
    commit(&s, &["-m", "store: 1 file", "README.md"]).ok();
    assert_eq!(message(&s), "store: 1 file");
}

#[test]
fn a_mechanical_message_carries_the_trailer() {
    let s = store();
    s.write("log.md", "# Log\n\n- 2026-01-01 — x\n");
    commit(&s, &["-m", "pinax rotate-log: 3 entries", "log.md"]).ok();
    assert_eq!(message(&s), "pinax rotate-log: 3 entries\n\nPinax-Mechanical: true");
    s.write("log.md", "# Log\n\n- 2026-01-02 — y\n");
    commit(&s, &["-m", "brain rotate-log: 4 entries", "log.md"]).ok();
    assert_eq!(message(&s), "brain rotate-log: 4 entries\n\nPinax-Mechanical: true", "brain's form is mechanical too");
    s.write("log.md", "# Log\n\n- 2026-01-03 — z\n");
    commit(&s, &["-m", "pinax sync: stamp v23\n\nPinax-Mechanical: true", "log.md"]).ok();
    assert_eq!(message(&s), "pinax sync: stamp v23\n\nPinax-Mechanical: true", "a trailer given is not doubled");
    for (n, given) in [
        "pinax sync: stamp v23",
        "pinax sync: mechanical refresh (v22 → v23)",
        "brain sync: mechanical refresh (v? → v22)",
        "pinax sync: the person pages' task tag (v23 → v23)",
    ]
    .iter()
    .enumerate()
    {
        s.write("log.md", &format!("# Log\n\n- 2026-01-1{n} — w\n"));
        commit(&s, &["-m", given, "log.md"]).ok();
        assert_eq!(message(&s), format!("{given}\n\nPinax-Mechanical: true"));
    }
    s.write("log.md", "# Log\n\n- 2026-01-04 — v\n");
    commit(&s, &["-m", "brain sync: stamp v22\n\nBrain-Mechanical: true", "log.md"]).ok();
    assert_eq!(message(&s), "brain sync: stamp v22\n\nBrain-Mechanical: true", "brain's trailer counts");
}

#[test]
fn the_staged_reindex_keeps_another_session_s_page_out() {
    let s = store();
    s.stage("projects/mine.md", &fm("Mine", "project", "active", &[], "summary: my page\n"));
    s.write("projects/theirs.md", &fm("Theirs", "project", "active", &[], "summary: their page\n"));
    let run = s.pinax(&["reindex", "--staged"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", Vec::<&str>::new()), "silent");
    let index = show(&s, ":index.md");
    assert!(index.contains("[[mine]]"), "{index}");
    assert!(!index.contains("theirs"), "{index}");
    assert_eq!(s.read("index.md"), index, "a working copy without edits of its own follows");
    assert_eq!(staged(&s), "index.md\nprojects/mine.md\n");
}

#[test]
fn the_staged_reindex_leaves_a_working_copy_with_its_own_edits() {
    let s = store();
    s.pinax(&["reindex", "--staged"]).ok();
    s.git(&["-c", "core.hooksPath=/dev/null", "commit", "-q", "--no-verify", "-m", "store: 1 file"]).ok();
    let edited = format!("{}\na line of my own\n", s.read("index.md"));
    s.write("index.md", &edited);
    s.stage("projects/mine.md", &fm("Mine", "project", "active", &[], "summary: my page\n"));
    s.pinax(&["reindex", "--staged"]).ok();
    assert!(show(&s, ":index.md").contains("[[mine]]"));
    assert!(!show(&s, ":index.md").contains("a line of my own"));
    assert_eq!(s.read("index.md"), edited);
}

#[test]
fn the_staged_reindex_stages_nothing_when_nothing_changed() {
    let s = store();
    s.pinax(&["reindex", "--staged"]).ok();
    s.git(&["-c", "core.hooksPath=/dev/null", "commit", "-q", "--no-verify", "-m", "store: 1 file"]).ok();
    let before = state(&s);
    s.pinax(&["reindex", "--staged"]).ok();
    assert_eq!(state(&s), before);
}

#[test]
fn the_staged_reindex_stages_ciphertext() {
    let s = store();
    s.stage("projects/mine.md", &project("Mine"));
    s.pinax(&["reindex", "--staged"]).ok();
    let id = s.git(&["rev-parse", ":index.md"]).ok().stdout;
    let raw = s.git(&["cat-file", "blob", id.trim()]).ok().stdout;
    assert!(raw.as_bytes().starts_with(pinax_spec::CRYPT_HEADER), "index.md is staged encrypted");
}

const PEOPLE: &str = "---\ntitle: People\nkind: moc\nstatus: active\nowner: me\ncreated: 2026-12-01\nupdated: \
                      2026-12-01\nsummary: who\ntags: [people]\n---\n\n# People\n\n| Person | Where they appear |\n\
                      |---|---|\n| [[pat]] | — |\n";

#[test]
fn the_staged_reindex_refreshes_the_directories_from_the_index() {
    let s = store();
    s.write("resources/pat.md", &fm("Pat", "resource", "active", &["person"], "summary: a person\n"));
    s.write("mocs/people.md", PEOPLE);
    s.commit_all("store: 2 files");
    s.stage("projects/mine.md", &format!("{}\nwith [[pat]]\n", project("Mine")));
    s.write("projects/theirs.md", &format!("{}\nwith [[pat]]\n", project("Theirs")));
    s.pinax(&["reindex", "--staged"]).ok();
    let people = show(&s, ":mocs/people.md");
    assert!(people.contains("| [[pat]] | [[mine]] |"), "{people}");
    assert!(!people.contains("theirs"), "{people}");
    assert_eq!(s.read("mocs/people.md"), people);
    let n = count(&s);
    s.write("projects/other.md", &project("Other"));
    s.git(&["reset", "-q", "--", "projects/mine.md"]).ok();
    commit(&s, &["projects/other.md"]).ok();
    assert_eq!(count(&s), n + 1);
}

#[track_caller]
fn gate_refuses_raw_edit(s: &Sandbox, path: &str, text: &str) {
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    s.write(path, text);
    let run = commit(s, &[path]).code(1);
    let why = format!("{path}: raw/ is immutable — captured inputs are never edited.");
    assert!(run.stderr.contains(&why), "{text:?}: expected {why:?} in:\n{}", run.stderr);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head, "{text:?}: nothing committed");
    s.git(&["restore", "--staged", "--worktree", "--", path]).set_up();
}

#[test]
fn ac95c_of_the_edits_under_raw_only_an_empty_gitkeep_s_fill_passes_the_gate() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("raw/.gitkeep", "");
    s.write("raw/2026/.gitkeep", "");
    s.write("raw/kept/.gitkeep", "mine\n");
    s.write("raw/2026-12-09-b.md", "");
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("store: 4 files");

    for text in ["mine\n", &format!("{GITKEEP}more\n"), &GITKEEP.replace('\n', "")] {
        gate_refuses_raw_edit(&s, "raw/.gitkeep", text);
    }
    gate_refuses_raw_edit(&s, "raw/kept/.gitkeep", GITKEEP);
    gate_refuses_raw_edit(&s, "raw/2026-12-09-b.md", GITKEEP);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "each refusal put back");

    let n = count(&s);
    s.write("raw/.gitkeep", GITKEEP);
    s.write("raw/2026/.gitkeep", GITKEEP);
    commit(&s, &["raw/.gitkeep", "raw/2026/.gitkeep"]).ok();
    assert_eq!(count(&s), n + 1, "the fills are committed");
    assert_eq!(show(&s, "HEAD:raw/.gitkeep"), GITKEEP);
    assert_eq!(show(&s, "HEAD:raw/2026/.gitkeep"), GITKEEP, "a .gitkeep deeper in raw/ as well");

    gate_refuses_raw_edit(&s, "raw/.gitkeep", "other\n");
}

fn index_as_it_is(s: &Sandbox) -> Vec<u8> {
    fs::read(s.store().join(".git/index")).expect("the index")
}

#[test]
fn ac162e_a_commit_is_checked_once_on_the_text_of_its_pages_and_a_refusal_leaves_the_index_as_it_was() {
    let s = store();
    let bad = "---\ntitle: Bad\nkind: project\nstatus: sideways\n---\n\n<<<<<<< ours\nmine\n=======\ntheirs\n>>>>>>> theirs\n";
    s.write("projects/bad.md", bad);
    let (before, index) = (state(&s), index_as_it_is(&s));
    let run = commit(&s, &["--log", "[[bad]]: made", "projects/bad.md"]).code(1);
    assert_eq!(
        run.errors().iter().filter(|line| line.contains("status 'sideways' not in")).count(),
        1,
        "{}",
        run.stderr
    );
    assert!(run.errors().contains(&"projects/bad.md: unresolved conflict markers"), "{}", run.stderr);
    let said = run.said();
    assert!(
        said[said.len() - 2].starts_with("pinax check: ") && said[said.len() - 2].ends_with(" error(s)"),
        "{said:?}"
    );
    let last = "pinax: commit failed (pre-commit gate?) — fix and rerun `pinax commit`";
    assert_eq!(said.last().copied(), Some(last));
    assert_eq!((state(&s), index_as_it_is(&s)), (before, index), "nothing is staged, nothing is logged");
    assert!(!s.store().join("log.md").exists());

    s.write("projects/bad.md", &project("Good"));
    commit(&s, &["--log", "[[bad]]: mended", "projects/bad.md"]).ok();
    assert_eq!(staged(&s), "");
    assert!(show(&s, "HEAD:index.md").contains("[[bad]]"), "the catalog is generated in the same commit");
    assert_eq!(show(&s, "HEAD:index.md"), s.read("index.md"));

    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    s.write("projects/bad.md", &(project("Good") + "\nMore.\n"));
    let run = commit(&s, &["-m", "my own words", "projects/bad.md"]).code(1);
    let why = "error: commit messages are generated: run `pinax commit` without -m; the narrative goes in --log";
    assert_eq!(run.said(), [why, last]);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
}

#[test]
fn ac162g_a_commit_made_while_git_s_lock_is_taken_is_refused_and_writes_nothing() {
    let s = store();
    s.write("projects/mine.md", &project("Mine"));
    let (lock, before, tree) = (s.store().join(".git/index.lock"), state(&s), s.tree());
    fs::write(&lock, "").expect("another program's lock");
    let run = commit(&s, &["--log", "[[mine]]: made", "projects/mine.md"]).code(1);
    assert!(run.stderr.contains(".git/index.lock") && run.stderr.contains("then try again"), "{}", run.stderr);
    assert_eq!(fs::read(&lock).expect("the lock, left"), b"");
    fs::remove_file(&lock).expect("the lock, let go");
    assert_eq!((state(&s), s.tree()), (before, tree), "log.md is not written either");
    commit(&s, &["--log", "[[mine]]: made", "projects/mine.md"]).ok();
}

#[test]
fn ac162g_another_session_s_edits_stay_out_of_a_commit_and_as_they_were() {
    let s = store();
    s.write("projects/theirs.md", &project("Theirs"));
    s.commit_all("projects: 1 file");
    let edited = project("Theirs") + "\nHalf written, by [[nobody]].\n";
    s.write("projects/theirs.md", &edited);
    s.write("projects/new.md", &project("Theirs too"));
    s.write("projects/mine.md", &project("Mine"));
    let lock = s.store().join(".git/index.lock");
    commit(&s, &["projects/mine.md"]).ok();
    let changed = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
    assert_eq!(changed, "index.md\nprojects/mine.md\n");
    assert_eq!(s.read("projects/theirs.md"), edited);
    let status = s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout;
    assert_eq!(status, " M projects/theirs.md\n?? projects/new.md\n");
    assert!(!lock.exists(), "no lock is left");
    s.git(&["add", "projects/new.md"]).ok();
    let index = index_as_it_is(&s);
    s.write("projects/mine.md", &(project("Mine") + "\nMore.\n"));
    commit(&s, &["projects/mine.md"]).code(1);
    assert_eq!(index_as_it_is(&s), index, "what another session staged is as it was");
}

#[test]
fn ac162g_a_page_another_session_staged_and_then_took_away_stays_out_of_a_commit() {
    let s = store();
    s.write("projects/new.md", &project("Theirs"));
    s.git(&["add", "projects/new.md"]).ok();
    fs::remove_file(s.store().join("projects/new.md")).expect("their file, moved elsewhere");
    s.write("projects/mine.md", &project("Mine"));
    let (before, index) = (count(&s), index_as_it_is(&s));
    let run = commit(&s, &["projects/mine.md"]).code(1);
    assert!(run.stderr.contains("projects/new.md"), "{}", run.stderr);
    assert_eq!((count(&s), index_as_it_is(&s)), (before, index));
}

#[test]
fn ac162g_what_another_session_writes_between_the_check_and_the_commit_stays_out_of_it() {
    let s = store();
    let (page, git) = (s.store().join("projects/mine.md"), s.root().join("git-with-another-beside-it"));
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *' add '*) echo 'Theirs, by [[nobody]].' >>'{}' ;; esac\nexec git \"$@\"\n",
        page.display()
    );
    fs::write(&git, script).expect("written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("executable");
    s.write("projects/mine.md", &project("Mine"));
    s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &["commit", "projects/mine.md"]).ok();
    assert_eq!(s.git(&["show", "HEAD:projects/mine.md", "--textconv"]).ok().stdout, project("Mine"));
    assert_eq!(s.read("projects/mine.md"), project("Mine") + "Theirs, by [[nobody]].\n");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, " M projects/mine.md\n");
}

#[test]
fn ac209e_what_another_program_adds_to_the_log_while_a_commit_fails_is_kept() {
    let s = store();
    s.write("log.md", "# Log\n\n- old\n");
    s.commit_all("store: 1 file");
    let (was, n) = (s.read("log.md"), count(&s));
    let git = s.root().join("git-with-another-at-the-log");
    let log = s.store().join("log.md");
    let theirs = format!("echo '- theirs' >>'{}'; exit 1", log.display());
    let script = format!("#!/bin/sh\ncase \" $* \" in *' commit '*) {theirs} ;; esac\nexec git \"$@\"\n");
    fs::write(&git, script).expect("written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("executable");
    s.write("projects/mine.md", &project("Mine"));
    let args = ["commit", "--log", "create | mine", "projects/mine.md"];
    s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &args).code(1);
    assert_eq!((s.read("log.md"), count(&s)), (was + "- theirs\n", n));
}

#[test]
fn ac162e_a_file_of_any_kind_that_is_still_ciphertext_is_refused() {
    let s = store();
    let cipher = s.blob("HEAD:index.md");
    for path in ["resources/x.png", "projects/x.md"] {
        fs::create_dir_all(s.store().join(path).parent().expect("a folder")).expect("made");
        fs::write(s.store().join(path), &cipher).expect("written");
        let n = count(&s);
        let run = commit(&s, &[path]).code(1);
        let said = format!("error: {path}: encrypted twice — run `pinax encrypt --unlock`, then add it again");
        assert!(run.said().contains(&said.as_str()), "{}", run.stderr);
        assert_eq!(count(&s), n);
    }
}

#[test]
fn ac162f_a_commit_is_made_whatever_the_clean_filter_gives_and_the_push_is_what_refuses() {
    let s = store();
    s.bare_remote();
    let sent = s.remote_head();
    let fake = s.root().join("fake-git-crypt");
    fs::write(&fake, "#!/bin/sh\nexec cat\n").expect("written");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("executable");
    s.git(&["config", "filter.git-crypt.clean", &format!("\"{}\" clean", fake.display())]).ok();
    s.write("projects/mine.md", &project("Mine"));
    let n = count(&s);
    let run = commit(&s, &["--log", "[[mine]]: made", "projects/mine.md"]).ok();
    assert_eq!(count(&s), n + 1);
    for path in ["projects/mine.md", "log.md", "index.md"] {
        assert!(run.stderr.contains(&format!(" {path}: not ciphertext")), "{path}: {}", run.stderr);
    }
    assert_eq!(s.remote_head(), sent);
}

const ROUTE: &str = "projects/route.md";

const STOOD: &str = "\n## Current state\n\nTwo boats are out.\nThe third waits for [[pat]].\n\n### Boats\n\nBoth are old.\n\n\
                     ## Open\n\nWho steers?\n";

fn standing(kind: &str, status: &str) -> String {
    let fields = "next: Ask the harbour\nsummary: Boats that find their way\n";
    fm("Route", kind, status, &[], fields) + STOOD
}

fn stands(kind: &str, status: &str, path: &str) -> Sandbox {
    let s = store();
    s.write("resources/pat.md", &fm("Pat", "resource", "active", &["person"], "summary: a person\n"));
    s.write(path, &standing(kind, status));
    s.commit_all("store: 2 files");
    s
}

fn puts(s: &Sandbox, path: &str, was: &str, now: &str) {
    let text = s.read(path);
    assert!(text.contains(was), "{was:?} in {text}");
    s.write(path, &text.replacen(was, now, 1));
}

#[track_caller]
fn asks(s: &Sandbox, path: &str, why: &[&str]) -> Run {
    let (tree, index) = (s.tree(), index_as_it_is(s));
    let run = refused(s, &["--log", "[[route]]: moved on", path], path);
    for words in why {
        assert!(run.stderr.contains(words), "{words:?} in:\n{}", run.stderr);
    }
    assert_eq!((s.tree(), index_as_it_is(s)), (tree, index), "no file is written, the log's among them");
    run
}

#[test]
fn ac206a_a_commit_that_changes_where_a_live_page_stands_is_refused_with_what_changed_and_what_to_do() {
    let s = stands("project", "active", ROUTE);
    s.write("areas/sea.md", &fm("Sea", "area", "active", &[], ""));
    s.commit_all("areas: 1 file");
    puts(&s, ROUTE, "status: active", "status: blocked");
    puts(&s, ROUTE, "summary: Boats that find their way", "summary: Ships that find their way");
    puts(&s, ROUTE, "next: Ask the harbour", "next: Ask the port");
    puts(&s, ROUTE, "Two boats", "Three boats");
    puts(&s, "areas/sea.md", "owner: me", "next: Look at the tide\nowner: me");
    let run = commit(&s, &["--log", "[[route]]: moved on", ROUTE, "areas/sea.md"]).code(1);
    assert_eq!(run.stdout, "");
    let said = run.said().join("\n");
    insta::assert_snapshot!(said, @r#"
    pinax: another page may still say what this commit changes of where a live page stands:
      areas/sea.md
        next, was empty
      projects/route.md
        status, was: active
        summary, was: Boats that find their way
        next, was: Ask the harbour
        Current state
    Run `pinax find --changed <page> "<the new fact, and what it replaces>"`, and mend what still says the old thing in the pages it lists. Then run the commit again with `--checked`, or with `--same-facts` when no fact changed that another page could repeat.
    "#);
}

#[test]
fn ac206a_each_live_page_of_work_is_asked_about_for_each_thing_that_says_where_it_stands() {
    for (kind, status, path) in [
        ("goal", "active", "goals/route.md"),
        ("initiative", "blocked", ROUTE),
        ("project", "blocked", ROUTE),
        ("area", "active", "areas/route.md"),
    ] {
        let s = stands(kind, status, path);
        let was = s.read(path);
        let at = format!("status: {status}");
        let changes: [(&str, &str, &[&str]); 9] = [
            (&at, "status: done\nfinished: 2026-01-15", &["status", status]),
            ("summary: Boats that find their way\n", "", &["summary", "Boats that find their way"]),
            ("Ask the harbour", "Ask the port", &["next", "Ask the harbour"]),
            ("Two boats are out.", "One boat is out.", &["Current state"]),
            ("Both are old.", "One is old.", &["Current state"]),
            ("[[pat]]", "[[pat|the pilot]]", &["Current state"]),
            ("The third waits for [[pat]].\n", "", &["Current state"]),
            ("## Current state\n", "## Where it was\n", &["Current state"]),
            ("## Open\n", "", &["Current state"]),
        ];
        for (from, to, why) in changes {
            puts(&s, path, from, to);
            asks(&s, path, why);
            s.write(path, &was);
        }
    }
}

#[test]
fn ac206a_a_page_is_asked_about_when_its_folder_or_stdin_names_it_and_one_that_did_not_change_is_not_named() {
    let s = stands("project", "active", ROUTE);
    s.write("projects/still.md", &project("Still"));
    s.commit_all("projects: 1 file");
    puts(&s, ROUTE, "Ask the harbour", "Ask the port");
    puts(&s, "projects/still.md", "owner: me", "due: 2026-02-01\nowner: me");
    let run = asks(&s, "projects", &[ROUTE, "Ask the harbour"]);
    assert!(!run.stderr.contains("still.md"), "{}", run.stderr);
    let before = state(&s);
    let run = s.pinax_with_input(&["commit", "--paths-from-stdin"], &format!("{ROUTE}\0")).code(1);
    assert!(run.stderr.contains("--checked") && run.stderr.contains(ROUTE), "{}", run.stderr);
    assert_eq!(state(&s), before);
    s.pinax_with_input(&["commit", "--checked", "--paths-from-stdin"], &format!("{ROUTE}\0")).ok();
    assert_eq!(message(&s), "projects: 1 file");
}

#[test]
fn ac206a_a_page_with_one_change_is_told_of_that_one_alone() {
    let s = stands("project", "active", ROUTE);
    let was = s.read(ROUTE);
    for (from, to, told) in [
        ("Ask the harbour", "Ask the port", "    next, was: Ask the harbour"),
        ("Two boats", "Three boats", "    Current state"),
    ] {
        puts(&s, ROUTE, from, to);
        let run = asks(&s, ROUTE, &[]);
        let said = run.said();
        assert_eq!(said[1..said.len() - 1], ["  projects/route.md", told], "{}", run.stderr);
        s.write(ROUTE, &was);
    }
}

#[test]
fn ac206a_current_state_is_found_however_its_heading_is_written() {
    for heading in ["## Current state ##", "Current state\n-------------", "## Current state (June)"] {
        let s = stands("project", "active", ROUTE);
        puts(&s, ROUTE, "## Current state", heading);
        commit(&s, &["--same-facts", ROUTE]).ok();
        puts(&s, ROUTE, "Who steers?", "Who looks out?");
        commit(&s, &[ROUTE]).ok();
        puts(&s, ROUTE, "Two boats", "Three boats");
        asks(&s, ROUTE, &["Current state"]);
    }
}

#[test]
fn ac206c_where_a_page_the_commit_does_not_name_stands_asks_nothing() {
    let s = stands("project", "active", ROUTE);
    s.write("projects/still.md", &project("Still"));
    s.commit_all("projects: 1 file");
    puts(&s, ROUTE, "Ask the harbour", "Ask the port");
    puts(&s, "projects/still.md", "owner: me", "due: 2026-02-01\nowner: me");
    commit(&s, &["projects/still.md"]).ok();
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, format!(" M {ROUTE}\n"), "it waits, uncommitted");
}

#[test]
fn ac206c_a_live_page_that_is_still_ciphertext_is_refused_by_the_gate_with_what_to_run() {
    let s = stands("project", "active", ROUTE);
    fs::write(s.store().join(ROUTE), s.blob("HEAD:index.md")).expect("written");
    let run = commit(&s, &[ROUTE]).code(1);
    let said = format!("error: {ROUTE}: encrypted twice — run `pinax encrypt --unlock`, then add it again");
    assert!(run.said().contains(&said.as_str()), "{}", run.stderr);
}

#[test]
fn ac206b_with_either_flag_the_commit_is_made_as_it_would_be_and_a_flag_nothing_asked_for_changes_nothing() {
    for flag in ["--checked", "--same-facts"] {
        let s = stands("project", "active", ROUTE);
        puts(&s, ROUTE, "Ask the harbour", "Ask the port");
        let n = count(&s);
        commit(&s, &[flag, "--log", "[[route]]: moved on", ROUTE]).ok();
        assert_eq!((count(&s), message(&s).as_str()), (n + 1, "projects: 1 file, log"), "{flag}");
        assert!(show(&s, "HEAD:log.md").ends_with(&format!("\n\n- {TODAY} — [[route]]: moved on\n")), "{flag}");
        assert_eq!(show(&s, &format!("HEAD:{ROUTE}")), s.read(ROUTE));
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "{flag}");

        puts(&s, "resources/pat.md", "a person", "the pilot");
        let run = commit(&s, &[flag, "resources/pat.md"]).ok();
        assert_eq!((message(&s).as_str(), run.said()), ("resources: 1 file", vec![]), "{flag}");
        refused(&s, &[flag, "PERSONAL.md"], "pinax: nothing to commit — none of the given paths changed");
    }
}

#[test]
fn ac206b_both_flags_together_are_a_usage_error() {
    let s = stands("project", "active", ROUTE);
    puts(&s, ROUTE, "Ask the harbour", "Ask the port");
    let before = state(&s);
    let run = commit(&s, &["--checked", "--same-facts", ROUTE]).code(2);
    assert!(run.stderr.contains("--checked") && run.stderr.contains("--same-facts"), "{}", run.stderr);
    assert_eq!(state(&s), before);
}

#[test]
fn ac206c_a_change_of_anything_else_of_a_live_page_is_committed_without_the_question() {
    let s = stands("project", "active", ROUTE);
    for (what, from, to) in [
        ("another field", "owner: me", "due: 2026-02-01\nattention: focus\nowner: me"),
        ("its title", "title: Route", "title: The route"),
        ("another section", "Who steers?", "Who steers, and who looks out?"),
        ("the words before its sections", "# Route\n", "# Route\n\nA boat knows where it is.\n"),
        ("a section of its own", "## Open\n", "## Decisions\n\nNo sails.\n\n## Open\n"),
        ("whitespace in a field", "next: Ask the harbour", "next: Ask  the harbour"),
        ("whitespace in the text", "Two boats are out.\nThe third waits", "Two boats are out. The\nthird\n\nwaits"),
        ("what a link points to", "waits for [[pat]].", "waits for [[resources/pat]]."),
    ] {
        puts(&s, ROUTE, from, to);
        let run = commit(&s, &[ROUTE]);
        assert_eq!(run.code, 0, "{what}: {}", run.stderr);
    }
    puts(&s, ROUTE, "Ask  the harbour", "Ask the port");
    asks(&s, ROUTE, &["next"]);
}

#[test]
fn ac206c_a_page_that_is_new_moved_gone_not_live_or_of_another_kind_is_committed_without_the_question() {
    let s = store();
    let live = standing("project", "active").replace("[[pat]]", "Pat");
    s.write(ROUTE, &live);
    commit(&s, &[ROUTE]).ok();
    puts(&s, ROUTE, "Ask the harbour", "Rest");
    asks(&s, ROUTE, &["next"]);
    s.pinax(&["done", "route"]).ok();
    s.pinax(&["mv", "route", "archive/route"]).ok();
    commit(&s, &[ROUTE, "archive/route.md"]).ok();

    for (kind, status, path) in [
        ("project", "idea", "projects/a.md"),
        ("project", "planned", "projects/b.md"),
        ("goal", "done", "goals/c.md"),
        ("area", "archived", "areas/d.md"),
        ("resource", "active", "resources/e.md"),
        ("moc", "active", "mocs/f.md"),
    ] {
        s.write(path, &standing(kind, status).replace("[[pat]]", "Pat"));
        commit(&s, &[path]).ok();
        puts(&s, path, "Ask the harbour", "Ask the port");
        puts(&s, path, "Two boats", "Three boats");
        puts(&s, path, "Boats that find", "Ships that find");
        if kind == "project" {
            puts(&s, path, &format!("status: {status}"), "status: active");
        }
        let run = commit(&s, &[path]);
        assert_eq!(run.code, 0, "{kind} {status}: {}", run.stderr);
    }

    s.git(&["rm", "-q", "projects/a.md"]).ok();
    commit(&s, &["projects/a.md"]).ok();
}

#[test]
fn ac206c_a_change_made_in_the_web_app_is_committed_without_the_question() {
    let s = stands("project", "active", ROUTE);
    let n = count(&s);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for change in [
        serde_json::json!({"step": {"was": "Ask the harbour", "to": "Ask the port"}}),
        serde_json::json!({"standing": {"was": "active", "to": "blocked"}}),
    ] {
        let answer = app.post("/api/change", &serde_json::json!({"path": ROUTE, "change": change}));
        assert!(answer["made"]["said"].is_string(), "{answer}");
    }
    assert_eq!(count(&s), n + 2);
    let page = show(&s, &format!("HEAD:{ROUTE}"));
    assert!(page.contains("\nnext: Ask the port\n") && page.contains("\nstatus: blocked\n"), "{page}");
    puts(&s, ROUTE, "Ask the port", "Rest");
    asks(&s, ROUTE, &["next"]);
}

#[test]
fn ac207e_the_refusal_names_the_search_that_finds_what_still_says_the_old_thing() {
    let s = stands("project", "active", ROUTE);
    puts(&s, ROUTE, "Ask the harbour", "Ask the port");
    let run = asks(&s, ROUTE, &["`pinax find --changed <page> \"<the new fact, and what it replaces>\"`"]);
    assert!(!run.stderr.contains("pinax links --to"), "in place of the search by hand: {}", run.stderr);
    let found = s.pinax(&["find", "--changed", "route", "Ask the port, not the harbour"]).ok().stdout;
    assert!(found.contains("resources/pat.md · Pat") && found.contains(" · linked\n"), "{found}");
}

const OLDEST: &str = "- 2025-12-29 — the oldest of all";

const MINE: &str = "- 2026-01-15 — [[mine]]: made";

const LOGGED: [&str; 3] = ["--log", "[[mine]]: made", "projects/mine.md"];

fn with_a_log_of(lines: usize) -> Sandbox {
    let s = store();
    commits_a_log(&s, &log_of(lines, OLDEST));
    s.write("projects/mine.md", &project("Mine"));
    s
}

fn with_an_entry(log: &str, entry: &str) -> String {
    log.replacen("\n- ", &format!("\n{entry}\n- "), 1)
}

#[test]
fn ac255a_a_commit_that_leaves_the_log_past_its_limit_archives_the_older_entries_as_rotate_log_does() {
    let s = with_a_log_of(LIMIT);
    let (before, n) = (logs(&s), count(&s));
    let logged = with_an_entry(before[0].as_deref().expect("a log"), MINE);
    commit(&s, &LOGGED).ok();
    let after = logs(&s);
    assert_eq!(count(&s), n + 1, "in that same commit");
    assert_eq!(after, as_rotate_log_leaves(&s, &before, &logged));
    assert_eq!(after, committed_logs(&s));
    assert_eq!(state(&s).2, "", "nothing is left to commit");
    assert_eq!(message(&s), "projects: 1 file; log-archive: 2 files, log");
    let mut every = lines_of(&before);
    every.push(MINE.to_owned());
    every.sort();
    assert_eq!(lines_of(&after), every, "no entry is lost, changed or put twice");
    let [log, old, _] = after.map(|text| text.expect("a file of the log"));
    assert!(log.contains(MINE) && log.lines().count() == 154, "the newest 150 stay: {log}");
    assert!(
        old.starts_with("# Kept head\n\n- 2025-12-30") && old.ends_with("- 2025-01-02 — archived long ago\n"),
        "{old}"
    );

    commit(&s, &["--log", "one more"]).ok();
    assert_eq!(message(&s), "log", "a log within its limit is left as it is");
}

#[test]
fn ac255a_a_commit_that_leaves_the_log_at_its_limit_or_writes_no_entry_archives_nothing() {
    let s = with_a_log_of(LIMIT - 1);
    let before = logs(&s);
    commit(&s, &LOGGED).ok();
    let after = logs(&s);
    assert_eq!(after[0].as_deref().map(|log| log.lines().count()), Some(LIMIT));
    assert_eq!(after[1..], before[1..]);

    let s = with_a_log_of(LIMIT + 1);
    let before = logs(&s);
    commit(&s, &["projects/mine.md"]).ok();
    assert_eq!(logs(&s), before);
}

#[test]
fn ac255a_the_commit_of_a_sync_archives_nothing_and_leaves_it_to_the_next() {
    let s = Sandbox::new();
    s.committed_store();
    commits_a_log(&s, &log_of(LIMIT, OLDEST));
    s.write("AGENTS.md", "# An edited manual\n");
    s.commit_all_past_the_gate("store: an older manual");
    let before = logs(&s);
    s.pinax(&["sync"]).ok();
    let after = logs(&s);
    assert_eq!(after[0].as_deref().map(|log| log.lines().count()), Some(LIMIT + 1), "its own entry");
    assert_eq!(after[1..], before[1..]);
    commit(&s, &["--log", "the next"]).ok();
    let next = logs(&s);
    assert_eq!(next[0].as_deref().map(|log| log.lines().count()), Some(154));
    assert_eq!(lines_of(&next).len(), lines_of(&after).len() + 1);
}

#[test]
fn ac255a_a_commit_that_fails_archives_nothing_and_keeps_what_another_session_logged_meanwhile() {
    let s = with_a_log_of(LIMIT);
    let (before, n) = (logs(&s), count(&s));
    s.write("projects/bad.md", "---\ntitle: Bad\nkind: nonsense\n---\n");
    commit(&s, &["--log", "[[bad]]: made", "projects/bad.md"]).code(1);
    assert_eq!((logs(&s), count(&s)), (before.clone(), n), "the gate refused it");
    let failing = |s: &Sandbox, does: &str| {
        let git = git_that_fails_after(s, does);
        let args = [&["commit"][..], &LOGGED].concat();
        s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &args).code(1);
    };
    failing(&s, "true");
    assert_eq!((logs(&s), count(&s)), (before.clone(), n), "git refused it");
    let log = s.store().join("log.md");
    failing(&s, &format!("sed -i '0,/^- /s//{THEIRS}\\n- /' '{}'", log.display()));
    let theirs = with_an_entry(before[0].as_deref().expect("a log"), THEIRS);
    let [log, archives @ ..] = logs(&s);
    assert_eq!(log, Some(theirs));
    assert_eq!((&archives[..], count(&s)), (&before[1..], n));

    let s = with_a_log_of(LIMIT);
    let before = logs(&s);
    failing(&s, &format!("sed -i '/: made$/d' '{}'", s.store().join("log.md").display()));
    assert_eq!(logs(&s), before, "the new entry taken out meanwhile takes no older one with it");

    for at in ARCHIVES {
        let s = with_a_log_of(LIMIT);
        let (before, n) = (logs(&s), count(&s));
        let theirs = "- 2025-01-01 — theirs, put there by hand";
        let git = git_that_fails_after(&s, &format!("echo '{theirs}' >>'{}'", s.store().join(at).display()));
        let args = [&["commit"][..], &LOGGED].concat();
        s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &args).code(1);
        let mut every = lines_of(&before);
        every.push(theirs.to_owned());
        every.sort();
        assert_eq!((lines_of(&logs(&s)), count(&s)), (every, n), "{at}: each entry stands once");
        assert_eq!(logs(&s)[0], before[0], "{at}");
    }
}

#[test]
fn ac255b_nothing_is_archived_while_the_log_holds_what_another_session_has_not_committed() {
    let s = with_a_log_of(LIMIT);
    let before = logs(&s);
    let was = before[0].clone().expect("a log");
    s.write("log.md", &with_an_entry(&was, THEIRS));
    commit(&s, &LOGGED).ok();
    let committed = committed_logs(&s);
    assert_eq!(committed[0], Some(with_an_entry(&was, MINE)));
    assert_eq!(logs(&s)[0], Some(with_an_entry(&with_an_entry(&was, THEIRS), MINE)), "that text stays as it is");
    assert_eq!((&committed[1..], &logs(&s)[1..]), (&before[1..], &before[1..]));

    commit(&s, &["log.md"]).ok();
    commit(&s, &["--log", "the next"]).ok();
    let after = logs(&s);
    assert_eq!(after, committed_logs(&s));
    assert_eq!(after[0].as_deref().map(|log| log.lines().count()), Some(154), "the next that finds none of it does");
    assert_eq!(lines_of(&after).len(), lines_of(&before).len() + 3);
}

#[test]
fn ac255b_nothing_is_archived_over_an_archive_that_holds_what_nobody_committed() {
    for at in ARCHIVES {
        let s = with_a_log_of(LIMIT);
        s.write(at, "# Mended by hand\n\n- 2025-01-02 — archived, and long ago\n");
        let before = logs(&s);
        commit(&s, &LOGGED).ok();
        assert_eq!(logs(&s)[1..], before[1..], "{at}");
        assert_eq!(logs(&s)[0].as_deref().map(|log| log.lines().count()), Some(LIMIT + 1), "{at}");
        commit(&s, &[at]).ok();
        commit(&s, &["--log", "the next"]).ok();
        assert_eq!(logs(&s)[0].as_deref().map(|log| log.lines().count()), Some(154), "{at}");
        assert!(s.read(at).starts_with("# Mended by hand\n\n- "), "{at}");
    }
}

#[test]
fn ac255a_a_commit_archives_a_log_of_any_shape_as_rotate_log_does() {
    let note = |lines: usize| "\n  a line of its note".repeat(lines - 1);
    let of = |entries: usize, lines: usize| {
        let entries = (1..=entries).map(|n| format!("- 2025-12-{:02} — thing {n}{}\n", 31 - n % 30, note(lines)));
        format!("# Log\n\n{}", entries.collect::<String>())
    };
    let tail = "\nFree text someone appended.\n- 2025-01-01 — after the free text\n";
    for (what, log, moves) in [
        ("long entries, of which fewer than 150 stay", of(40, 15), true),
        ("very long ones, of which 20 stay", of(30, 40), true),
        ("free text at the end, which stays", of(LIMIT, 1) + tail, true),
        ("too few to move any", of(12, 40), false),
    ] {
        let s = store();
        commits_a_log(&s, &log);
        s.write("projects/mine.md", &project("Mine"));
        let before = logs(&s);
        commit(&s, &LOGGED).ok();
        let after = logs(&s);
        assert_eq!(after, as_rotate_log_leaves(&s, &before, &with_an_entry(&log, MINE)), "{what}");
        assert_eq!((&after, after[1] != before[1]), (&committed_logs(&s), moves), "{what}");
        assert_eq!(lines_of(&after).len(), lines_of(&before).len() + 1, "{what}");
    }
}

#[test]
fn ac255b_what_another_session_writes_to_the_log_or_an_archive_while_a_commit_archives_is_kept() {
    for (at, theirs) in [("log.md", THEIRS), (ARCHIVES[0], "- 2025-01-01 — theirs, put there by hand")] {
        for when in ["filter.git-crypt.clean=", " add "] {
            let s = with_a_log_of(LIMIT);
            let (before, n) = (logs(&s), count(&s));
            let (git, once) = (s.root().join("git-with-another-beside-it"), s.root().join("written"));
            let writes = format!("echo '{theirs}' >>'{}'; : >'{}'", s.store().join(at).display(), once.display());
            let is_time =
                format!("case \" $* \" in *'{when}'*) [ -e '{}' ] || {{ {writes}; }} ;; esac", once.display());
            is_a_program(&git, &format!("{is_time}\nexec git \"$@\""));
            let args = [&["commit"][..], &LOGGED].concat();
            s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &args).ok();
            let mut every = lines_of(&before);
            every.extend([theirs, MINE].map(str::to_owned));
            every.sort();
            assert_eq!(lines_of(&logs(&s)), every, "{at}, {when}: nothing is lost or put twice");
            assert_eq!(count(&s), n + 1, "{at}, {when}");
            commit(&s, &["--log", "the next"]).ok();
            assert!(s.read(at).ends_with(&format!("{theirs}\n")), "{at}, {when}: that text stays as it is");
            assert!(committed_logs(&s).iter().flatten().all(|text| !text.contains(theirs)), "{at}, {when}");
        }
    }
}

const P: &str = "projects/p.md";

fn with_milestones(lines: &str) -> String {
    project("P") + &format!("\nWords.\n\n## Milestones\n\n{lines}\n## Open\n\nWhy?\n")
}

fn milestones_of(text: &str) -> Vec<&str> {
    text.lines().filter(|line| line.contains("] ")).collect()
}

#[test]
fn ac264d_a_commit_gives_a_code_to_each_milestone_of_the_pages_it_commits_and_to_no_other_line() {
    let s = store();
    let typed = with_milestones(
        "- [ ] 2027-01-31 — Report sent\n* [x] 2026-12-20 — Report sent  \n- [ ] Somewhen\n  - [ ] 2027-02-28 — Of `code`\n- A note\n\n\
         ```\n- [ ] 2027-01-31 — In a fence\n```\n",
    ) + "\n- [ ] 2027-01-31 — Under another heading\n";
    s.write(P, &typed);
    s.write("goals/g.md", &typed.replace("kind: project", "kind: goal"));
    s.write("resources/r.md", &typed.replace("kind: project", "kind: resource"));
    s.write("projects/theirs.md", &typed);
    commit(&s, &[P, "goals/g.md", "resources/r.md"]).ok();
    for path in [P, "goals/g.md"] {
        let now = s.read(path);
        assert_eq!(show(&s, &format!("HEAD:{path}")), now, "the page in the store is the committed one: {path}");
        let bare = typed.replace("Report sent  \n", "Report sent\n");
        let bare = if path == P { bare } else { bare.replace("kind: project", "kind: goal") };
        assert_eq!(without_codes(&now), bare, "{path}");
        let coded: Vec<&str> =
            now.lines().filter(|line| code_of(line).is_some()).map(|l| l[..l.len() - 7].trim_end()).collect();
        assert_eq!(
            coded,
            [
                "- [ ] 2027-01-31 — Report sent",
                "* [x] 2026-12-20 — Report sent",
                "- [ ] Somewhen",
                "  - [ ] 2027-02-28 — Of `code`"
            ],
            "{path}"
        );
        let codes = codes_in(&now);
        assert_eq!(codes.iter().collect::<BTreeSet<_>>().len(), 4, "each its own: {codes:?}");
    }
    assert_eq!(codes_in(&s.read(P)), codes_in(&s.read("goals/g.md")), "made from the words and the date alone");
    assert_eq!(s.read("resources/r.md"), typed.replace("kind: project", "kind: resource"), "no page of work");
    assert_eq!(s.read("projects/theirs.md"), typed, "a page the commit does not name");
    let status = s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout;
    assert_eq!(status, "?? projects/theirs.md\n");
    let (head, now) = (s.git(&["rev-parse", "HEAD"]).ok().stdout, s.read(P));
    commit(&s, &[P]).code(1);
    assert_eq!((s.git(&["rev-parse", "HEAD"]).ok().stdout, s.read(P)), (head, now), "nothing is given twice");
}

#[test]
fn ac264d_a_commit_of_a_folder_or_of_paths_on_stdin_gives_the_codes_too_on_the_first_line_of_each() {
    let s = store();
    let typed = with_milestones("- [ ] 2027-01-31 — Report sent,\n  signed by all\n");
    s.write(P, &typed);
    s.write("goals/g.md", &typed.replace("kind: project", "kind: goal"));
    commit(&s, &["projects"]).ok();
    s.pinax_with_input(&["commit", "--paths-from-stdin"], "goals/g.md\0").ok();
    for path in [P, "goals/g.md"] {
        let now = s.read(path);
        let codes = codes_in(&now);
        assert_eq!(codes.len(), 1, "{path}: {now}");
        assert!(
            now.contains(&format!("- [ ] 2027-01-31 — Report sent, {}\n  signed by all\n", codes[0])),
            "{path}: {now}"
        );
        assert_eq!(show(&s, &format!("HEAD:{path}")), now, "{path}");
    }
}

#[test]
fn ac264d_a_commit_writes_in_no_file_that_is_no_page() {
    let s = store();
    let came = with_milestones("- [ ] 2027-01-31 — Report sent\n");
    for path in ["raw/2026-12-09-plan.md", "notes.md"] {
        s.write(path, &came);
    }
    commit(&s, &["raw/2026-12-09-plan.md", "notes.md"]).ok();
    for path in ["raw/2026-12-09-plan.md", "notes.md"] {
        assert_eq!(s.read(path), came, "{path}");
        assert_eq!(show(&s, &format!("HEAD:{path}")), came, "{path}");
    }
}

#[test]
fn ac264d_of_a_page_that_moved_the_milestone_that_reads_as_it_was_committed_keeps_the_code() {
    let s = store();
    s.write(P, &with_milestones("- [ ] 2027-01-31 — Report sent\n"));
    commit(&s, &[P]).ok();
    let was = s.read(P);
    let line = was.lines().find(|line| line.contains("Report sent")).expect("the milestone");
    let code = code_of(line).expect("its code").to_owned();
    let copied = was.replace(line, &format!("- [ ] 2027-01-30 — A copy {code}\n{line}"));
    fs::remove_file(s.store().join(P)).expect("moved");
    s.write("archive/p.md", &copied);
    commit(&s, &[P, "archive/p.md"]).ok();
    let now = s.read("archive/p.md");
    assert!(now.contains(&format!("\n{line}\n")), "{now}");
    let codes = codes_in(&now);
    assert!(codes.len() == 2 && codes[0] != code, "{codes:?}");
}

#[test]
fn ac264d_a_code_stays_when_the_words_the_date_and_the_tick_change_and_comes_back_for_the_same_ones_alone() {
    let s = store();
    let commits = |lines: &str| -> Vec<String> {
        s.write(P, &with_milestones(lines));
        commit(&s, &[P]).ok();
        codes_in(&s.read(P))
    };
    let first = commits("- [ ] 2027-01-31 — Report sent\n");
    let code = &first[0];
    assert_eq!(&commits(&format!("- [x] 2027-02-28 — The report is out {code}\n")), &first);
    let both = commits(&format!("- [x] 2027-02-28 — The report is out {code}\n- [ ] 2027-01-31 — Report sent\n"));
    assert!(both[0] == *code && both[1] != *code, "made again while another on the page has it: {both:?}");
    commits("");
    assert_eq!(commits("- [ ] 2027-01-31 — Report sent\n"), first, "the same words and the same date");
    commits("");
    assert_ne!(commits("- [ ] 2027-01-30 — Report sent\n"), first, "another date");
    assert_ne!(commits("- [ ] 2027-01-31 — Report signed\n"), first, "other words");
}

#[test]
fn ac264d_of_a_milestone_and_its_copy_the_one_that_reads_as_it_was_committed_keeps_the_code() {
    let s = store();
    let was = "- [ ] 2027-01-31 — Report sent";
    for (what, first, second, keeps) in [
        ("the copy comes after", was, "- [ ] 2027-02-28 — Report sent", 0),
        ("the copy comes before", "- [ ] 2027-02-28 — Report sent", was, 1),
        ("the copy has other words", "- [ ] 2027-01-31 — Report signed", was, 1),
        ("it is ticked", "- [ ] 2027-02-28 — Report sent", "- [x] 2027-01-31 — Report sent", 1),
        ("neither reads so", "- [ ] 2027-02-28 — Report sent", "- [ ] 2027-03-31 — Report sent", 0),
        ("both read so", was, was, 0),
    ] {
        s.write(P, &with_milestones(&format!("{was}\n")));
        commit(&s, &[P]).ok();
        let code = codes_in(&s.read(P)).remove(0);
        s.write(P, &with_milestones(&format!("{first} {code}\n{second} {code}\n")));
        commit(&s, &[P]).ok();
        let now = s.read(P);
        let codes = codes_in(&now);
        assert_eq!(codes.len(), 2, "{what}: {now}");
        assert_eq!(codes.iter().position(|of| *of == code), Some(keeps), "{what}: {now}");
        assert_ne!(codes[0], codes[1], "{what}");
        assert_eq!(show(&s, &format!("HEAD:{P}")), now, "{what}");
        let lines: Vec<String> = milestones_of(&now).into_iter().map(without_codes).collect();
        assert_eq!(lines, [first, second], "{what}: their words stay");
        s.write(P, &with_milestones(""));
        commit(&s, &[P]).ok();
    }
    s.write("projects/new.md", &with_milestones("- [ ] 2027-01-31 — Mine ^mabcd\n- [ ] 2027-02-28 — Copied ^mabcd\n"));
    commit(&s, &["projects/new.md"]).ok();
    let codes = codes_in(&s.read("projects/new.md"));
    assert!(codes[0] == "^mabcd" && codes[1] != "^mabcd", "of a page never committed the first: {codes:?}");
}

#[test]
fn ac264d_what_is_being_written_in_the_page_meanwhile_stays_out_of_the_commit_and_as_it_is() {
    let s = store();
    let (page, git) = (s.store().join(P), s.root().join("git-with-another-beside-it"));
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *' add '*) printf '%s\\n' 'Half written.' '## Milestones' '- [ ] 2027-05-01 — Theirs' >>'{}' ;; esac\n\
         exec git \"$@\"\n",
        page.display()
    );
    fs::write(&git, script).expect("written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("executable");
    s.write(P, &with_milestones("- [ ] 2027-01-31 — Report sent\n"));
    s.pinax_env(&[("PINAX_GIT", git.to_str().expect("UTF-8"))], &["commit", P]).ok();
    let committed = show(&s, &format!("HEAD:{P}"));
    assert_eq!(codes_in(&committed).len(), 1, "{committed}");
    assert_eq!(s.read(P), committed + "Half written.\n## Milestones\n- [ ] 2027-05-01 — Theirs\n");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, format!(" M {P}\n"));
}

#[test]
fn ac264d_a_commit_that_is_refused_leaves_the_page_as_it_was_typed() {
    let s = store();
    s.write(P, &with_milestones("- [ ] 2027-01-31 — Report sent\n"));
    commit(&s, &[P]).ok();
    let coded = s.read(P);
    for bad in ["- [ ] 2027-2-1 — Afloat\n", "- [ ] 2027-02-01 — Afloat, by [[nobody]]\n"] {
        let typed = coded.replace("\n## Open", &format!("{bad}\n## Open"));
        s.write(P, &typed);
        let run = refused(&s, &[P], "error: ");
        assert_eq!(s.read(P), typed, "{bad}");
        assert!(!run.stderr.contains(" ^m"), "nor is a code told that is nowhere: {}", run.stderr);
    }
}

#[test]
fn ac264d_the_app_s_change_of_a_page_gives_its_milestones_their_codes_too_and_can_be_undone() {
    let s = store();
    s.write(P, &with_milestones("- [ ] 2027-01-31 — Report sent\n"));
    s.commit_all("projects: 1 file");
    let theirs = s.read(P) + "\nHalf written.\n";
    s.write(P, &theirs);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let change = serde_json::json!({"step": {"was": null, "to": "Ask the port"}});
    let undo = app.makes("/api/change", &serde_json::json!({"path": P, "change": change}));
    let committed = show(&s, &format!("HEAD:{P}"));
    assert!(committed.contains("\nnext: Ask the port\n"), "{committed}");
    assert_eq!(codes_in(&committed).len(), 1, "{committed}");
    let now = s.read(P);
    assert_eq!(now, committed + "\nHalf written.\n", "the page has the committed text and what was being written");
    is_undone(&mut app, &undo, "a change of a page whose milestones had no code");
    assert_eq!(codes_in(&s.read(P)), codes_in(&now), "the code stays");
    assert!(!s.read(P).contains("next: Ask the port"));
}
