use crate::workload::{clean_store, page, project};
use crate::{Sandbox, evidence_page, review_page};

pub const NOW: &str = "2026-12-09T09:00:00Z";

pub const CREATED: &str = "2026-12-01";

pub const NONE: &str = "No page has these words in its title or name.";

pub fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s
}

pub fn of_pat(s: &Sandbox) {
    s.write(
        "resources/pat.md",
        &page("Pat Doe", "resource", "active", CREATED, &[("tags", "[person]"), ("summary", "Staff engineer")]),
    );
    s.write("resources/n-abc123.md", &evidence_page(Some("pat"), &["- 2026-12-02 — shipped the zeppelin"]));
    s.write(
        "resources/n-abc124.md",
        &review_page("2026-12-20", "planned", Some("pat"), CREATED, "\nA zeppelin of a year.\n")
            .replace("due:", "summary: Ready for more\ndue:"),
    );
}

pub const OF_PAT: [&[&str]; 3] =
    [&["Evidence", "About Pat Doe"], &["Pat Doe", "Staff engineer"], &["Review", "About Pat Doe"]];

pub fn with_a_secret() -> Sandbox {
    let s = clean_store(NOW);
    s.write("projects/secret.md", &project("Secret project", &[]));
    s.commit_on("2026-12-08", "a project");
    s
}
