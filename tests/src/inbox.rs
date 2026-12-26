use crate::starting::Runs;
use crate::workload::page;
use crate::{Sandbox, evidence_page, review_page};

pub const LOG: &str = "log.md";

pub const ROUTE: &str = "projects/route.md";

pub const FLEET: &str = "projects/fleet.md";

pub const SAIL: &str = "goals/sail.md";

pub fn work(title: &str, kind: &str) -> String {
    page(title, kind, "active", "2025-12-01", &[])
}

fn sandbox() -> Sandbox {
    Sandbox::new().at("2026-01-05T09:00:00Z")
}

fn build(s: &Sandbox, pages: &[(&str, String)]) {
    s.hooked_store();
    s.git(&["rm", "-q", "--", "projects/p.md"]).ok();
    s.write(LOG, "# Log\n\nAppend-only activity log. Newest first.\n\n- 2026-01-02 — begun\n");
    for (path, text) in pages {
        s.write(path, text);
    }
    saved(s);
}

pub fn store_of(pages: &[(&str, String)]) -> Sandbox {
    let s = sandbox();
    build(&s, pages);
    s
}

pub fn of_a_person() -> [(&'static str, String); 4] {
    [
        ("areas/example-area.md", work("The sea", "area")),
        ("resources/pat.md", page("Pat Doe", "resource", "active", "2025-12-01", &[("tags", "[person]")])),
        ("resources/n-abc123.md", evidence_page(Some("pat"), &["- 2025-12-02 — steered"])),
        ("resources/n-abc124.md", review_page("2026-02-20", "planned", Some("pat"), "2025-12-01", "")),
    ]
}

fn build_the_store(s: &Sandbox) {
    let works = [
        (ROUTE, work("Route planner", "project")),
        (FLEET, work("The fleet", "project")),
        ("projects/voyage.md", work("The voyage", "initiative")),
        (SAIL, work("Sail far", "goal")),
    ];
    build(s, &[&works[..], &of_a_person()].concat());
}

pub fn store() -> Sandbox {
    let s = sandbox();
    s.starting("inbox", Runs::Pinax, build_the_store);
    s
}

pub fn saved(s: &Sandbox) {
    s.pinax(&["reindex"]).ok();
    s.commit_all_past_the_gate("store: the pages");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all is saved");
}

pub fn captured(s: &Sandbox, at: &str, args: &[&str]) -> String {
    let run = s.pinax_with_env(&[&["capture"], args].concat(), "PINAX_NOW", &format!("{at}:00Z")).ok();
    run.stdout.split(' ').next().expect("its path").to_owned()
}

pub fn is_there(s: &Sandbox, path: &str) -> bool {
    s.store().join(path).exists()
}

pub fn of_today(log: &str) -> Vec<&str> {
    log.lines().filter(|line| line.starts_with("- 2026-01-05")).collect()
}
