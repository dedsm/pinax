//! The message `pinax commit` writes without `-m` (ST17; brain.py's `_commit_message`, `MESSAGE_BUCKETS`, `MSG_PART`,
//! `MSG_LOG_SUFFIX`, `MSG_LOG_ONLY`; test_fast_commit_msg's CommitMessage, end to end): one `<bucket>: N file(s)`
//! part per bucket the commit's paths are in, in a fixed order, `; `-joined, then `, log` when the commit adds a log
//! entry. log.md is the log part, never a file; every path outside the buckets counts under `store`; the generated
//! files count only when the commit holds nothing else. No message names a page.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::{HOOKS, STAMP, Sandbox};

/// A store opted in to fixed-clock commits, everything committed, whose hooks pass the hooks check (so `pinax
/// commit` runs) but run a program that judges nothing: these tests are about the message alone, whatever the files
/// hold (the gate's own tests are check_staged.rs').
fn store() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    let pass = s.root().join("pass");
    fs::write(&pass, "#!/bin/sh\nexit 0\n").expect("a program");
    fs::set_permissions(&pass, fs::Permissions::from_mode(0o755)).expect("executable");
    for name in HOOKS {
        let shim = format!("#!/bin/sh\n# pinax-hook {name} v1\nexec {} hook {name} \"$@\"\n", pass.display());
        fs::write(s.hooks_dir().join(name), shim).expect("a shim");
    }
    s.pinax(&["hooks", "--check"]).ok();
    s
}

/// Writes each of `files` with a text of its own (`n` makes it new each time), commits them (and `--log` when `log`)
/// without `-m`, and gives the commit's message.
#[track_caller]
fn committed(s: &Sandbox, files: &[&str], log: bool, n: usize) -> String {
    for rel in files {
        s.write(rel, &format!("# {rel} {n}\n"));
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
        ("modules are their own bucket", &["modules/a.toml", "modules/b.toml"], false, "modules: 2 files"),
        (
            "modules come after the pages",
            &["modules/a.toml", "resources/x.md", "log.md"],
            false,
            "resources: 1 file; modules: 1 file, log",
        ),
        ("root-level files count as store", &["modules/a.toml", "AGENTS.md"], false, "modules: 1 file; store: 1 file"),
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
             file; log-archive: 1 file; modules: 1 file; store: 1 file",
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
