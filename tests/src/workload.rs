//! The workload stores the briefing's tests plant (brain's `tests/workload.py`): pages as its `fm` writes them, and
//! the day's document read through `pinax day --json`.

use crate::Sandbox;

/// The day brain's workload tests run on: a Wednesday.
pub const DAY: &str = "2026-12-09";

/// A page as brain's workload `fm` writes it: title, kind, status, owner `me`, then created, updated and verified on
/// `created`, a started date when it is active, then `fields` in order (one naming a key already written replaces its
/// value in place, as brain's dict update does; a value starting `[[` is quoted), and a heading for its body.
pub fn page(title: &str, kind: &str, status: &str, created: &str, fields: &[(&str, &str)]) -> String {
    let mut lines: Vec<(String, String)> = [
        ("title", title),
        ("kind", kind),
        ("status", status),
        ("owner", "me"),
        ("created", created),
        ("updated", created),
        ("verified", created),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    if status == "active" {
        lines.push(("started".to_owned(), created.to_owned()));
    }
    for (key, value) in fields {
        match lines.iter_mut().find(|(k, _)| k == key) {
            Some(line) => line.1 = (*value).to_owned(),
            None => lines.push(((*key).to_owned(), (*value).to_owned())),
        }
    }
    let body: Vec<String> = lines
        .into_iter()
        .map(|(k, v)| if v.starts_with("[[") { format!("{k}: \"{v}\"") } else { format!("{k}: {v}") })
        .collect();
    format!("---\n{}\n---\n\n# {title}\n", body.join("\n"))
}

/// An active project titled `title`, created on 2026-12-01, with `fields`.
pub fn project(title: &str, fields: &[(&str, &str)]) -> String {
    page(title, "project", "active", "2026-12-01", fields)
}

/// A store with nothing to say, its clock at `now`: an unlocked git-crypt store (the fixed files, the stamp, a file
/// with no frontmatter), an index.md, a blank PERSONAL.md (no pointer), everything committed on 2026-12-01, its hooks
/// installed, its clock given no time budget, the stub dstask holding no task. It has no `origin`.
pub fn clean_store(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now).with_dstask();
    s.crypt_store();
    s.write("index.md", "# Index\n");
    s.write("PERSONAL.md", "");
    s.write_local(&format!("[stores.\"{}\".activity]\nbudget_seconds = 0\n", s.store().display()));
    s.commit_on("2026-12-01", "store");
    s.install_hooks();
    s
}

impl Sandbox {
    /// `pinax day --json <args>`, which must succeed: the document, valid against pinax.day/1.
    #[track_caller]
    pub fn day(&self, args: &[&str]) -> serde_json::Value {
        let mut argv = vec!["day", "--json"];
        argv.extend_from_slice(args);
        self.pinax(&argv).ok().json()
    }
}
