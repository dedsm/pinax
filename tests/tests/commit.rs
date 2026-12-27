use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::{GITKEEP, PAGE, Run, STAMP, Sandbox, fm};

const FIXED_CLOCK: &str = "pinax: test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts \
                           in, with `git config pinax.fixedClockCommits true`)";

const NEWER: &str = "store v99 is newer than this CLI (v23): rebuild before committing";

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
    s.write(STAMP.0, "23\n");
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
