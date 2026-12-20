//! A1 for the decision records: each number is one record's. Two records of the tree that take the same number cross
//! it, and so does a record the base (`origin/main`) does not hold at its path whose number the base holds in another
//! file: two lanes that took the same number find it in their check, never after one landed. A record the base holds
//! at its path is the base's own, so the base checked against itself finds nothing. A base that cannot be read (a
//! clone with no `origin`, a shallow checkout that fetched no `main`) is a note: nothing to compare, nothing failed.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use crate::report::{Report, Rule};

/// Where the decision records are, each `d-<number>-<slug>.md`.
const DIR: &str = "docs/design/decisions/";
/// The base a branch's records are held against.
const BASE: &str = "origin/main";

/// The number a decision record's path takes; none for any other path.
fn number(path: &str) -> Option<u32> {
    let name = path.strip_prefix(DIR)?;
    let rest = name.strip_prefix("d-")?;
    if name.contains('/') || !rest.ends_with(".md") {
        return None;
    }
    let (digits, slug) = rest.split_once('-')?;
    if digits.is_empty() || slug.len() <= ".md".len() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The decision records `files` hold, by number.
fn records<'a>(files: impl IntoIterator<Item = &'a String>) -> BTreeMap<u32, Vec<&'a str>> {
    let mut out: BTreeMap<u32, Vec<&str>> = BTreeMap::new();
    for f in files {
        if let Some(n) = number(f) {
            out.entry(n).or_default().push(f.as_str());
        }
    }
    out
}

/// The files of the base's tree under the records' folder, or why it cannot be read.
fn base_files(root: &Path) -> Result<Vec<String>, String> {
    let git = |args: &[&str]| {
        Command::new("git").current_dir(root).args(args).output().map_err(|e| format!("running git: {e}"))
    };
    let at = git(&["rev-parse", "--verify", "-q", &format!("{BASE}^{{commit}}")])?;
    if !at.status.success() {
        return Err(format!("{BASE} is not here"));
    }
    let out = git(&["ls-tree", "-r", "--name-only", "-z", BASE, "--", DIR])?;
    if !out.status.success() {
        return Err(format!("git ls-tree {BASE} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let text = String::from_utf8(out.stdout).map_err(|_| format!("{BASE} holds a path that is not UTF-8"))?;
    Ok(text.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect())
}

pub fn check(root: &Path, files: &[String], report: &mut Report) {
    let ours = records(files);
    for (n, paths) in ours.iter().filter(|(_, p)| p.len() > 1) {
        report.cross(Rule::A1, format!("D-{n:03} is taken by more than one decision record ({})", paths.join(", ")));
    }
    let based = match base_files(root) {
        Ok(based) => based,
        Err(why) => {
            report.note(format!("the decision records' numbers were not compared with {BASE}: {why}"));
            return;
        }
    };
    let theirs = records(&based);
    for (n, paths) in &ours {
        let Some(held) = theirs.get(n) else { continue };
        for path in paths.iter().filter(|p| !held.contains(p)) {
            for other in held {
                report.cross(
                    Rule::A1,
                    format!("{path} takes D-{n:03}, which {BASE} already holds in {other}: take the next free number"),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_records_number_is_read_from_its_name_alone() {
        assert_eq!(number("docs/design/decisions/d-030-a-thing.md"), Some(30));
        assert_eq!(number("docs/design/decisions/d-007-x.md"), Some(7));
        assert_eq!(number("docs/design/decisions/_template.md"), None);
        assert_eq!(number("docs/design/decisions/d-030.md"), None);
        assert_eq!(number("docs/design/decisions/d-x-thing.md"), None);
        assert_eq!(number("docs/design/decisions/old/d-001-a.md"), None);
        assert_eq!(number("docs/design/d-001-a.md"), None);
    }
}
