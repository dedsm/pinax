use std::fs;
use std::path::PathBuf;

use crate::workload::project;
use crate::{Sandbox, evidence_page, fm, review_page};
use serde_json::Value;

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const SEEN: &str = "Already seen";

pub const UNCOMMITTED: &str = "not committed yet";

pub const NOTED: &str = ".git/pinax/seen-v1.json";

pub const LOG: &str = "log.md";

pub const LOG_HEAD: &str = "# Log\n\nAppend-only activity log. Newest first.\n\n";

pub const ROUTE: &str = "projects/route.md";

pub const HARBOUR: &str = "projects/harbour.md";

pub const PAT: &str = "resources/pat-doe.md";

pub const JUDGED: &str = "resources/n-abc201.md";

pub const FIELDS: [(&str, &str); 3] = [("due", "2026-12-20"), ("next", "Call the bank"), ("tags", "[sea]")];

pub const BODY: &str = "
Opening words.

## Current state

Drawn by hand. It holds.

## Risks

Few of them.
";

pub const YARD: &str = "projects/yard.md";

pub const BEGUN: &str = "- 2026-10-02 — [[route]]: begun";

pub const LAST_NIGHT: &str = "2026-12-08T18:20:00+00:00";

pub const THIS_MORNING: &str = "2026-12-09T07:55:00+00:00";

pub fn route() -> String {
    project("Route planner", &FIELDS) + BODY
}

pub fn harbour() -> String {
    project("The harbour", &[]) + "\n## Depth\n\nNine metres.\n"
}

pub fn logged(lines: &[&str]) -> String {
    format!("{LOG_HEAD}{}\n", lines.join("\n"))
}

pub fn build(s: &Sandbox, pages: &[(&str, String)]) {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    committed(s, "2026-10-01T12:00:00+00:00");
    s.write(LOG, &logged(&[BEGUN]));
    for (path, text) in pages {
        s.write(path, text);
    }
    s.pinax(&["reindex"]).ok();
    committed(s, "2026-10-02T12:00:00+00:00");
}

pub fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    build(&s, pages);
    s
}

pub fn build_the_store(s: &Sandbox) {
    build(s, &[(ROUTE, route()), (HARBOUR, harbour()), (YARD, project("The yard", &[]))]);
}

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("changed-three-projects", build_the_store);
    s
}

pub fn build_a_person_s(s: &Sandbox) {
    build(
        s,
        &[
            (PAT, person("")),
            (JUDGED, review(Some("pat-doe"), "\n## Assessment\n\nSecret words.\n")),
            (OWN, review(None, "\n## Assessment\n\nSecret words.\n")),
            (SAVED, evidence_page(Some("pat-doe"), &["- 2026-12-02 — secret words"])),
            (BARE, review(Some("pat-doe"), "\n")),
            (AT_SEA, fm("Pat at sea", "resource", "active", &[], "")),
            (TORN, project("Torn apart", &[])),
            (ROUTE, route()),
            (HARBOUR, harbour()),
        ],
    );
}

pub fn store_of_a_person() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.built_once("changed-a-person", build_a_person_s);
    s
}

pub const OWN: &str = "resources/n-abc202.md";

pub const SAVED: &str = "resources/n-abc203.md";

pub const BARE: &str = "resources/n-abc204.md";

pub const AT_SEA: &str = "resources/n-abc205.md";

pub const TORN: &str = "projects/torn.md";

pub fn person(extra: &str) -> String {
    fm("Pat Doe", "resource", "active", &["person"], extra) + "\n## Context\n\nLikes tea.\n"
}

pub fn review(subject: Option<&str>, body: &str) -> String {
    review_page("2026-12-22", "planned", subject, "2026-06-01", body).replace("Review", "Pat in private")
}

pub fn committed(s: &Sandbox, at: &str) {
    committed_as(s, "store: pages", at, at);
}

pub fn committed_as(s: &Sandbox, subject: &str, written: &str, recorded: &str) {
    s.git(&["add", "-A"]).ok();
    let past = ["-c", "core.hooksPath=/dev/null", "-c", "maintenance.auto=false", "commit", "-q", "-m", subject];
    s.git_env(&[("GIT_AUTHOR_DATE", written), ("GIT_COMMITTER_DATE", recorded)], &past).ok();
}

pub fn edit(s: &Sandbox, path: &str, from: &str, to: &str) {
    let text = s.read(path);
    assert!(text.contains(from), "{from:?} in {path}:\n{text}");
    s.write(path, &text.replacen(from, to, 1));
}

pub const NONE: [[&str; 0]; 0] = [];

#[track_caller]
pub fn note_file(s: &Sandbox) -> PathBuf {
    let path = s.store().join(NOTED);
    assert!(path.is_file(), "what is noted of the pages seen is in no {NOTED}");
    path
}

#[track_caller]
pub fn noted(s: &Sandbox) -> Value {
    let text = fs::read_to_string(note_file(s)).expect("a file that reads");
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{why}:\n{text}"))
}
