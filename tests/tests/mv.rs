//! `pinax mv PAGE DEST [--event] [--parent P]` (E7 ST14; brain.py 4752–4894, 4946–5192, less `--neutral`, N2 and
//! modules): a page moved to `<bucket>/<slug>`, its stem kept store-unique, every `[[link]]` to it rewritten outside
//! the verbatim spans (bodies and reference fields alike: path-qualified ones always, bare ones on a rename), its
//! `updated` stamped, a note when its status or kind does not fit the bucket, and index.md rebuilt; a note written
//! for oneself leaves raw/ only as an event page (`--event`). The cases are brain's (test_fast_fields, the mv cases of
//! test_slow_commit and test_slow_encryption), renamed by the glossary, and brain's `cmd_mv` itself.

use pinax_spec::{Run, Sandbox, fm};

/// The day the runs see: after the pages' own dates, as brain's tests have it.
const DAY: &str = "2026-12-09";

/// A clean store at `DAY`, with the now page the index.md reindex starts from links to.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s.write("now.md", "# Now\n");
    s
}

/// `pinax mv <args>`, which must succeed; the run.
#[track_caller]
fn mv(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["mv"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok()
}

/// `pinax mv <args>`, which must exit 1, print nothing on stdout and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["mv"];
    argv.extend_from_slice(args);
    let before = s.tree();
    let run = s.pinax(&argv).code(1);
    assert_eq!(run.stdout, "", "{argv:?}");
    assert_eq!(s.tree(), before, "a refused {argv:?} changed the store");
    run.said().join("\n")
}

/// Whether the store holds a file at `rel`.
fn exists(s: &Sandbox, rel: &str) -> bool {
    s.store().join(rel).exists()
}

/// The stderr lines but reindex's note on pages without a summary.
fn notes(run: &Run) -> Vec<&str> {
    run.said().into_iter().filter(|l| !l.contains("have no 'summary'")).collect()
}

// ------------------------------------------------------------------ moving

#[test]
fn a_move_rewrites_path_links_and_leaves_bare_ones_that_still_resolve() {
    // test_slow_commit: test_every_kind_of_path_in_one_commit's `mv p4 archive/p4`.
    let s = store();
    s.write("projects/p4.md", &fm("P4", "project", "done", &[], ""));
    s.write(
        "projects/other.md",
        &format!("{}See [[projects/p4]] and [[p4]].\n", fm("Other", "project", "idea", &[], "")),
    );
    let run = mv(&s, &["p4", "archive/p4"]);
    assert_eq!(
        run.stdout,
        "moved projects/p4.md → archive/p4.md (1 link(s) rewritten in 1 file(s): projects/other.md)\nreindexed index.md\n"
    );
    assert_eq!(notes(&run), Vec::<&str>::new());
    assert!(!exists(&s, "projects/p4.md"), "the old path is gone");
    assert!(s.read("projects/other.md").ends_with("See [[p4]] and [[p4]].\n"));
    insta::assert_snapshot!(s.read("archive/p4.md"), @r"
    ---
    title: P4
    kind: project
    status: done
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    ---

    # P4
    ");
    assert!(s.read("index.md").contains("[[p4]]"), "index.md is rebuilt from the moved page");
    s.pinax(&["check"]).ok();
}

#[test]
fn a_page_nothing_links_to_says_so() {
    let s = store();
    s.write("projects/lone.md", &fm("Lone", "project", "done", &[], ""));
    let run = mv(&s, &["lone", "archive/lone.md"]);
    assert_eq!(run.stdout, "moved projects/lone.md → archive/lone.md (no links to rewrite)\nreindexed index.md\n");
    assert!(exists(&s, "archive/lone.md") && !exists(&s, "projects/lone.md"));
}

#[test]
fn a_rename_rewrites_every_link_outside_the_verbatim_spans() {
    // test_fast_fields: test_mv_rewrites_links_in_personal_md, with every form a link takes.
    let s = store();
    s.write(
        "areas/example-area.md",
        &format!("{}See [[example-area#Top]].\n", fm("Example Area", "area", "active", &[], "")),
    );
    let body = "Bare [[example-area]], labelled [[example-area|the area]], heading [[example-area#Line]], \
                padded [[ example-area ]], path [[areas/example-area]].\n\
                Near misses [[example-areas]] [[example-area-2]].\n\
                Not these: `[[example-area]]` <!-- [[example-area]] -->\n\
                ```\n[[example-area]]\n```\n";
    s.write("projects/p.md", &format!("{}{body}", fm("P", "project", "active", &[], "parent: \"[[example-area]]\"\n")));
    s.write("PERSONAL.md", "# Personal\n\nRead [[example-area]].\n");
    s.write("log.md", "# Log\n\n## 2026-12-01\n\n- touched [[example-area]]\n");
    s.write("resources/README.md", "Nested readme: [[example-area]].\n");
    for (rel, text) in [
        ("README.md", "The store's readme: [[example-area]].\n"),
        ("AGENTS.md", "Example: [[example-area]].\n"),
        ("raw/mail.md", "Received: [[example-area]].\n"),
        ("tmp/scratch.md", "Scratch: [[example-area]].\n"),
    ] {
        s.write(rel, text);
    }
    let untouched = ["README.md", "AGENTS.md", "raw/mail.md", "tmp/scratch.md"].map(|r| (r, s.read(r)));

    let run = mv(&s, &["example-area", "areas/example-zone"]);
    assert_eq!(
        run.stdout,
        "moved areas/example-area.md → areas/example-zone.md (10 link(s) rewritten in 5 file(s): PERSONAL.md, \
         areas/example-zone.md, log.md, projects/p.md, resources/README.md)\nreindexed index.md\n"
    );
    let want = "Bare [[example-zone]], labelled [[example-zone|the area]], heading [[example-zone#Line]], \
                padded [[example-zone]], path [[example-zone]].\n\
                Near misses [[example-areas]] [[example-area-2]].\n\
                Not these: `[[example-area]]` <!-- [[example-area]] -->\n\
                ```\n[[example-area]]\n```\n";
    let p = s.read("projects/p.md");
    assert!(p.contains("\nparent: \"[[example-zone]]\"\n"), "{p}");
    assert!(p.ends_with(want), "{p}");
    assert!(p.contains("\nupdated: 2026-12-01\n"), "a page whose links are rewritten keeps its frontmatter as it was");
    assert_eq!(s.read("PERSONAL.md"), "# Personal\n\nRead [[example-zone]].\n");
    assert_eq!(s.read("log.md"), "# Log\n\n## 2026-12-01\n\n- touched [[example-zone]]\n");
    assert_eq!(s.read("resources/README.md"), "Nested readme: [[example-zone]].\n");
    for (rel, text) in untouched {
        assert_eq!(s.read(rel), text, "{rel} is never rewritten");
    }
    assert!(!exists(&s, "areas/example-area.md"));
    insta::assert_snapshot!(s.read("areas/example-zone.md"), @r"
    ---
    title: Example Area
    kind: area
    status: active
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    started: 2026-12-01
    ---

    # Example Area
    See [[example-zone#Top]].
    ");
}

#[test]
fn with_and_subject_are_links_mv_rewrites() {
    // test_fast_fields: test_with_and_subject_are_links_for_backlinks_and_mv.
    let s = store();
    s.write("resources/pat-doe.md", &fm("pat-doe", "resource", "active", &["person"], ""));
    let with = "with:\n  - \"[[pat-doe]]\"\n";
    s.write("resources/n-0000a1.md", &fm("Series", "resource", "active", &["series"], with));
    mv(&s, &["pat-doe", "resources/pat-roe"]);
    let series = s.read("resources/n-0000a1.md");
    assert!(series.contains("\"[[pat-roe]]\"") && !series.contains("pat-doe"), "{series}");
    s.pinax(&["check"]).ok();
}

#[test]
fn a_nested_destination_is_linked_by_its_path() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    s.write("projects/other.md", &format!("{}[[projects/p]] and [[p]]\n", fm("Other", "project", "idea", &[], "")));
    let run = mv(&s, &["projects/p.md", "projects/sub/p/"]);
    assert_eq!(
        run.stdout,
        "moved projects/p.md → projects/sub/p.md (1 link(s) rewritten in 1 file(s): projects/other.md)\nreindexed index.md\n"
    );
    assert!(s.read("projects/other.md").ends_with("[[projects/sub/p]] and [[p]]\n"));
}

#[test]
fn a_stem_another_file_shares_is_linked_by_its_path() {
    let s = store();
    s.write("projects/x.md", &fm("X", "project", "done", &[], ""));
    s.write("areas/x.md", &fm("X", "area", "active", &[], ""));
    s.write("projects/other.md", &format!("{}[[projects/x]]\n", fm("Other", "project", "idea", &[], "")));
    mv(&s, &["projects/x", "archive/x"]);
    assert!(s.read("projects/other.md").ends_with("[[archive/x]]\n"));
}

#[test]
fn a_page_without_frontmatter_moves_as_it_is() {
    let s = store();
    s.write("resources/notes.md", "# Notes\n\nSee [[notes]].\n");
    let run = mv(&s, &["notes", "resources/notes-2"]);
    assert_eq!(
        run.stdout,
        "moved resources/notes.md → resources/notes-2.md (1 link(s) rewritten in 1 file(s): resources/notes-2.md)\n\
         reindexed index.md\n"
    );
    assert_eq!(s.read("resources/notes-2.md"), "# Notes\n\nSee [[notes-2]].\n");
}

// ------------------------------------------------------------------ notes

#[test]
fn an_unfinished_page_moved_to_archive_is_noted() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], "summary: s\n"));
    let run = mv(&s, &["p", "archive/p"]);
    assert_eq!(run.said(), ["note: status is 'active' — archive/ holds finished work; pinax set p status archived"]);
    assert!(exists(&s, "archive/p.md"), "moved anyway");
}

#[test]
fn a_page_moved_out_of_its_kind_s_bucket_is_noted() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], "summary: s\n"));
    let run = mv(&s, &["p", "areas/p"]);
    assert_eq!(run.said(), ["note: kind 'project' pages normally live in projects/ — moved anyway"]);
    assert!(exists(&s, "areas/p.md"));
}

// ------------------------------------------------------------------ out of raw/

#[test]
fn a_note_leaves_raw_as_an_event_page() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("raw/2026-11-20-call-prep.md", "# Call prep\n\nThe script.\n");
    s.write("projects/other.md", &format!("{}[[raw/2026-11-20-call-prep]]\n", fm("Other", "project", "idea", &[], "")));
    let run =
        mv(&s, &["raw/2026-11-20-call-prep.md", "resources/2026-11-20-call-prep", "--event", "--parent", "project-x"]);
    assert_eq!(
        run.stdout,
        "moved raw/2026-11-20-call-prep.md → resources/2026-11-20-call-prep.md (1 link(s) rewritten in 1 file(s): \
         projects/other.md)\nreindexed index.md\n"
    );
    assert!(!exists(&s, "raw/2026-11-20-call-prep.md"));
    assert!(s.read("projects/other.md").ends_with("[[2026-11-20-call-prep]]\n"));
    insta::assert_snapshot!(s.read("resources/2026-11-20-call-prep.md"), @r#"
    ---
    title: Call prep
    kind: resource
    status: done
    owner: me
    created: 2026-11-20
    updated: 2026-12-09
    parent: "[[project-x]]"
    tags: [event]
    ---

    # Call prep

    The script.
    "#);
    s.pinax(&["check"]).ok();
}

#[test]
fn an_adopted_note_without_a_heading_or_a_date_is_titled_by_its_name_and_dated_today() {
    let s = store();
    s.write("raw/call-script.md", "The script.\n");
    mv(&s, &["raw/call-script.md", "resources/call-script", "--event"]);
    insta::assert_snapshot!(s.read("resources/call-script.md"), @r"
    ---
    title: Call Script
    kind: resource
    status: done
    owner: me
    created: 2026-12-09
    updated: 2026-12-09
    tags: [event]
    ---

    The script.
    ");
}

#[test]
fn an_adopted_note_keeps_its_frontmatter_and_gains_the_tag() {
    let s = store();
    s.write("raw/prep.md", &fm("Prep", "resource", "done", &["x"], ""));
    mv(&s, &["raw/prep.md", "resources/prep", "--event"]);
    insta::assert_snapshot!(s.read("resources/prep.md"), @r"
    ---
    title: Prep
    kind: resource
    status: done
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    tags: [event, x]
    ---

    # Prep
    ");
}

#[test]
fn an_adopted_note_whose_frontmatter_would_be_invalid_is_refused() {
    let s = store();
    s.write("raw/prep.md", &fm("Prep", "resource", "done", &[], "due: soon\n"));
    assert_eq!(
        refused(&s, &["raw/prep.md", "resources/prep", "--event"]),
        "pinax: the adopted frontmatter would be invalid (fix the note by hand, then run this again):\n  \
         resources/prep.md: due 'soon' is not an ISO YYYY-MM-DD date"
    );
}

#[test]
fn raw_is_left_only_by_a_note_adopted_as_an_event_page() {
    let s = store();
    s.write("raw/notes.md", "# Notes\n");
    s.write("raw/inbox/2026-12-01-x.md", "x\n");
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    assert_eq!(
        refused(&s, &["raw/notes.md", "resources/notes"]),
        "pinax: 'raw/notes.md' is in raw/, which is immutable — only a note you wrote for yourself may leave it, as \
         an event page: add --event"
    );
    assert_eq!(
        refused(&s, &["raw/inbox/2026-12-01-x.md", "resources/x", "--event"]),
        "pinax: raw/inbox/2026-12-01-x.md is an inbox capture — file it into a page and delete it instead"
    );
    assert_eq!(
        refused(&s, &["raw/notes.md", "projects/notes", "--event"]),
        "pinax: an event page lives in resources/ — use resources/<slug>"
    );
    for flags in [&["--event"][..], &["--parent", "x"]] {
        let mut args = vec!["p", "archive/p"];
        args.extend_from_slice(flags);
        assert_eq!(
            refused(&s, &args),
            "pinax: --event/--parent apply only when moving a note out of raw/ (use `pinax set <page> parent …` on \
             a page that is already one)"
        );
    }
}

// ------------------------------------------------------------------ refusals

#[test]
fn each_refusal_says_why_and_moves_nothing() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    s.write("archive/p.md", &fm("P", "project", "done", &[], ""));
    s.write("areas/q.md", &fm("Q", "area", "active", &[], ""));
    s.write("log.md", "# Log\n");
    let cases: [(&[&str], &str); 10] = [
        (&["projects/p", "archive/p"], "pinax: destination already exists: archive/p.md"),
        (&["projects/p"], "pinax: give a destination (<bucket>/<slug>), or --neutral for a sensitive page"),
        (&["projects/p", "p2"], "pinax: invalid destination 'p2' — use <bucket>/<slug>, e.g. archive/p"),
        (
            &["projects/p", "/projects/p2"],
            "pinax: invalid destination '/projects/p2' — use <bucket>/<slug>, e.g. archive/p",
        ),
        (
            &["projects/p", "projects/../p2"],
            "pinax: invalid destination 'projects/../p2' — use <bucket>/<slug>, e.g. archive/p",
        ),
        (
            &["projects/p", "projects/.p2"],
            "pinax: invalid destination 'projects/.p2' — use <bucket>/<slug>, e.g. archive/p",
        ),
        (
            &["projects/p", "raw/p2"],
            "pinax: destination bucket 'raw' must be one of ['archive', 'areas', 'goals', 'mocs', 'projects', \
             'resources']",
        ),
        (
            &["projects/p", "projects/q"],
            "pinax: renaming to 'q' would make bare [[q]] links ambiguous with areas/q.md — pick another slug",
        ),
        (
            &["log", "projects/log"],
            "pinax: 'log.md' is not a bucket page — only pages under archive/areas/goals/mocs/projects/resources can \
             move (index/log/raw stay put)",
        ),
        (&["nope", "projects/nope2"], "pinax: no page matching 'nope'"),
    ];
    for (args, said) in cases {
        assert_eq!(refused(&s, args), said, "{args:?}");
    }
}

#[test]
fn a_rename_is_refused_while_bare_links_to_the_old_stem_are_ambiguous() {
    let s = store();
    s.write("projects/x.md", &fm("X", "project", "active", &[], ""));
    s.write("areas/x.md", &fm("X", "area", "active", &[], ""));
    assert_eq!(
        refused(&s, &["projects/x", "projects/y"]),
        "pinax: bare [[x]] links are ambiguous with areas/x.md — fix them to the path form first (pinax links shows \
         them)"
    );
}

// ------------------------------------------------------------------ the store

#[test]
fn an_unlocked_store_takes_mv() {
    // test_slow_commit: `mv` in a git store, whose old path git still lists until the move is committed.
    let s = Sandbox::new().at(DAY);
    s.crypt_store();
    s.write("projects/q.md", &fm("Q", "project", "done", &[], ""));
    s.commit_all("projects: 1 file");
    let run = mv(&s, &["q", "archive/q"]);
    assert_eq!(run.stdout, "moved projects/q.md → archive/q.md (no links to rewrite)\nreindexed index.md\n");
    assert!(!exists(&s, "projects/q.md") && exists(&s, "archive/q.md"));
    assert!(s.read("index.md").contains("[[q]]"));
}

#[test]
fn a_locked_store_refuses_mv() {
    // test_slow_encryption: the WRITERS row `mv q r`.
    let s = Sandbox::new().at(DAY);
    s.locked_store();
    assert_eq!(
        refused(&s, &["q", "r"]),
        "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"
    );
}

#[test]
fn a_plain_store_refuses_mv() {
    let s = Sandbox::new().at(DAY);
    s.git_init();
    s.write("projects/q.md", &fm("Q", "project", "active", &[], ""));
    s.commit_all("projects: 1 file");
    assert_eq!(
        refused(&s, &["q", "r"]),
        "pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"
    );
}
