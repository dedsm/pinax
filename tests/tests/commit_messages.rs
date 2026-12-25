use pinax_spec::{STAMP, Sandbox, fm};

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s
}

fn text_of(rel: &str, n: usize) -> String {
    let kind = match rel.split_once('/').map(|(bucket, _)| bucket).filter(|_| rel.ends_with(".md")) {
        Some("goals") => "goal",
        Some("projects" | "archive") => "project",
        Some("areas") => "area",
        Some("resources") => "resource",
        Some("mocs") => "moc",
        _ => return format!("# {rel} {n}\n"),
    };
    format!("{}\n{n}\n", fm(rel, kind, "active", &[], ""))
}

#[track_caller]
fn committed(s: &Sandbox, files: &[&str], log: bool, n: usize) -> String {
    for rel in files {
        s.write(rel, &text_of(rel, n));
    }
    let mut args = vec!["commit"];
    if log {
        args.extend(["--log", "an entry"]);
    }
    args.extend(files);
    s.pinax(&args).ok();
    s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end().to_owned()
}

#[test]
fn the_message_for_each_set_of_paths() {
    let s = store();
    let cases: &[(&str, &[&str], bool, &str)] = &[
        ("one file", &["projects/p1.md"], false, "projects: 1 file"),
        ("two files, plural", &["projects/p1.md", "projects/p2.md"], false, "projects: 2 files"),
        (
            "buckets in the fixed order, joined by semicolons",
            &["projects/p1.md", "goals/g1.md", "resources/r1.md", "resources/r2.md"],
            false,
            "goals: 1 file; projects: 1 file; resources: 2 files",
        ),
        ("the log suffix", &["resources/a.md", "resources/b.md"], true, "resources: 2 files, log"),
        ("a log entry alone", &[], true, "log"),
        ("log.md as a path is the log entry, not a root-level file", &["log.md"], false, "log"),
        ("log.md beside a page", &["log.md", "projects/p1.md"], false, "projects: 1 file, log"),
        ("modules/ counts as store", &["modules/a.toml", "modules/b.toml"], false, "store: 2 files"),
        (
            "modules/ comes with the store's own files, after the pages",
            &["modules/a.toml", "resources/x.md", "log.md"],
            false,
            "resources: 1 file; store: 1 file, log",
        ),
        ("root-level files count as store", &["modules/a.toml", "AGENTS.md"], false, "store: 2 files"),
        ("a foreign directory counts as store", &["AGENTS.md", ".agents/rules/x.md"], false, "store: 2 files"),
        (
            "every bucket, in order",
            &[
                "modules/m.toml",
                "log-archive/2025.md",
                "raw/r.md",
                "archive/a.md",
                "mocs/m.md",
                "resources/r.md",
                "areas/a.md",
                "projects/p.md",
                "goals/g.md",
                "x.md",
            ],
            false,
            "goals: 1 file; projects: 1 file; areas: 1 file; resources: 1 file; mocs: 1 file; archive: 1 file; raw: 1 \
             file; log-archive: 1 file; store: 2 files",
        ),
        (
            "no page name in any message",
            &["projects/pat-doe-review.md", "areas/sam-roe.md"],
            true,
            "projects: 1 file; areas: 1 file, log",
        ),
    ];
    for (n, (name, files, log, want)) in cases.iter().enumerate() {
        assert_eq!(committed(&s, files, *log, n), *want, "{name}");
    }
}

#[test]
fn the_stamp_counts_as_store() {
    let s = store();
    s.write(STAMP.0, "22\n");
    s.pinax(&["commit", STAMP.0]).ok();
    assert_eq!(s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end(), "store: 1 file");
}

#[test]
fn a_deleted_file_counts() {
    let s = store();
    committed(&s, &["projects/gone.md", "projects/kept.md"], false, 0);
    s.git(&["rm", "-q", "projects/gone.md"]).ok();
    s.pinax(&["commit", "projects/gone.md"]).ok();
    assert_eq!(s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end(), "projects: 1 file");
}

#[test]
fn the_generated_files_count_only_alone() {
    let s = store();
    s.stage("index.md", "# Index 1\n");
    assert_eq!(committed(&s, &["projects/p1.md"], false, 0), "projects: 1 file", "beside a page");
    assert_eq!(committed(&s, &["index.md"], false, 1), "store: 1 file", "alone");
}

#[test]
fn ac118g_a_file_under_modules_counts_as_store() {
    let s = store();
    assert_eq!(committed(&s, &["modules/m.toml"], false, 0), "store: 1 file");
    assert_eq!(committed(&s, &["modules/n.toml", "projects/p1.md"], false, 1), "projects: 1 file; store: 1 file");
}

#[test]
fn ac118g_a_modules_part_already_in_history_is_still_generated() {
    let s = store();
    s.stage("projects/p1.md", &fm("P1", "project", "active", &[], ""));
    let message = s.root().join("message");
    for said in ["modules: 2 files", "projects: 1 file; modules: 1 file, log"] {
        std::fs::write(&message, format!("{said}\n")).expect("the message");
        s.pinax(&["check", "--commit-msg", message.to_str().expect("UTF-8")]).ok();
    }
}
