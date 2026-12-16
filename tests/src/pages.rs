//! Pages as brain's tests write them, and a store `check` finds clean: stamped at the format the CLI writes, with
//! the owner's PERSONAL.md. Without the stamp, `check` defers the errors a pending migration is about; without
//! PERSONAL.md, it warns.

use crate::{Run, Sandbox};

/// The stamp of a store at the CLI's format.
pub const STAMP: (&str, &str) = (".pinax-version", "23\n");

/// A PERSONAL.md `check` finds clean: small, no frontmatter, no links.
pub const PERSONAL: (&str, &str) = ("PERSONAL.md", "# Personal\n\nStanding instructions to agents.\n");

/// A page of `kind` and `status` titled `title` (brain's `fm` in test_fast_fields): owner, created and updated, a
/// started date when it is active, `tags` inline when there are any, `extra` frontmatter lines after them, and a
/// heading for its body.
pub fn fm(title: &str, kind: &str, status: &str, tags: &[&str], extra: &str) -> String {
    let mut lines = vec![
        format!("title: {title}"),
        format!("kind: {kind}"),
        format!("status: {status}"),
        "owner: me".to_owned(),
        "created: 2026-12-01".to_owned(),
        "updated: 2026-12-01".to_owned(),
    ];
    if status == "active" {
        lines.push("started: 2026-12-01".to_owned());
    }
    if !tags.is_empty() {
        lines.push(format!("tags: [{}]", tags.join(", ")));
    }
    format!("---\n{}\n{extra}---\n\n# {title}\n", lines.join("\n"))
}

/// The bucket pages of `kind` live in.
pub fn bucket(kind: &str) -> String {
    if kind == "resource" { "resources".to_owned() } else { format!("{kind}s") }
}

impl Sandbox {
    /// Makes the store's path a store `check` finds clean while it holds no page: the stamp and PERSONAL.md.
    pub fn clean_store(&self) {
        for (rel, text) in [STAMP, PERSONAL] {
            self.write(rel, text);
        }
    }
}

impl Run {
    /// The stderr lines, less the fixed clock's note.
    pub fn said(&self) -> Vec<&str> {
        self.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
    }

    /// The `error: ` lines of stderr, each without its prefix.
    pub fn errors(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("error: ")).collect()
    }

    /// The `warning: ` lines of stderr, each without its prefix.
    pub fn warnings(&self) -> Vec<&str> {
        self.stderr.lines().filter_map(|l| l.strip_prefix("warning: ")).collect()
    }
}
