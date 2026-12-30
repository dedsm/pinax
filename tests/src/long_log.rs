use std::path::{Path, PathBuf};

use crate::Sandbox;
use crate::changing::committed;
use crate::inbox::LOG;
use crate::work_changed::is_a_program;

pub const ARCHIVES: [&str; 2] = ["log-archive/2025.md", "log-archive/2026.md"];

pub const LIMIT: usize = 400;

const HEAD: &str = "# Log\n\nAppend-only activity log. Newest first.\n\n";

pub const THEIRS: &str = "- 2026-01-04 — nobody committed this";

pub fn log_of(lines: usize, last: &str) -> String {
    let mut entries: Vec<String> = Vec::new();
    for n in 1..=lines - HEAD.lines().count() - 1 {
        entries.push(format!("- {} — did thing {n}", if n <= 200 { "2026-01-03" } else { "2025-12-30" }));
    }
    entries[160] = "  a note under the one above".to_owned();
    format!("{HEAD}{}\n{last}\n", entries.join("\n"))
}

pub fn commits_a_log(s: &Sandbox, log: &str) {
    s.write(LOG, log);
    s.write(ARCHIVES[0], "# Kept head\n\n- 2025-01-02 — archived long ago\n");
    s.commit_all_past_the_gate("store: a long log");
}

pub fn logs(s: &Sandbox) -> [Option<String>; 3] {
    [LOG, ARCHIVES[0], ARCHIVES[1]].map(|at| s.store().join(at).exists().then(|| s.read(at)))
}

pub fn committed_logs(s: &Sandbox) -> [Option<String>; 3] {
    [LOG, ARCHIVES[0], ARCHIVES[1]].map(|at| {
        let is_there = !s.git(&["ls-tree", "--name-only", "HEAD", "--", at]).ok().stdout.is_empty();
        is_there.then(|| committed(s, &format!("HEAD:{at}")))
    })
}

pub fn lines_of(logs: &[Option<String>]) -> Vec<String> {
    let every = logs.iter().flatten().flat_map(|text| text.lines());
    let mut lines: Vec<String> = every.filter(|line| line.starts_with(['-', ' '])).map(str::to_owned).collect();
    lines.sort();
    lines
}

pub fn as_rotate_log_leaves(s: &Sandbox, before: &[Option<String>; 3], log: &str) -> [Option<String>; 3] {
    let now = logs(s);
    let puts = |texts: &[Option<String>; 3]| {
        for (at, text) in [LOG, ARCHIVES[0], ARCHIVES[1]].into_iter().zip(texts) {
            match text {
                Some(text) => s.write(at, text),
                None => drop(std::fs::remove_file(s.store().join(at))),
            }
        }
    };
    puts(&[Some(log.to_owned()), before[1].clone(), before[2].clone()]);
    s.pinax(&["rotate-log"]).ok();
    let left = logs(s);
    puts(&now);
    left
}

pub fn git_that_fails_after(s: &Sandbox, does: &str) -> PathBuf {
    let git = s.root().join("git-with-another-at-the-log");
    is_a_program(Path::new(&git), &format!("case \" $* \" in *' commit '*) {does}; exit 1 ;; esac\nexec git \"$@\""));
    git
}
