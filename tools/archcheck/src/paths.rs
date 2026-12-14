//! A1: every path of the tree is in exactly one context's `paths`, and each context's `published` parts name paths of
//! its own. The tree's paths are what git sees: tracked files and the untracked ones it does not ignore, so a new file
//! is judged before it is committed.

use std::path::Path;
use std::process::Command;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};

use crate::declaration::Declaration;
use crate::report::{Report, Rule};

/// The files git sees in the tree at `root`, relative to it, sorted.
pub fn files(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .output()
        .map_err(|e| format!("running git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!("git ls-files failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let text = String::from_utf8(out.stdout).map_err(|_| "git ls-files printed a path that is not UTF-8".to_owned())?;
    let mut files: Vec<String> = text.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// Each context's `paths`, compiled: `*` stays within a directory, `**` crosses them.
pub struct Owners {
    sets: Vec<(String, GlobSet)>,
}

impl Owners {
    pub fn new(declaration: &Declaration) -> Result<Owners, String> {
        let mut sets = Vec::new();
        for c in &declaration.contexts {
            let mut set = GlobSetBuilder::new();
            for pattern in &c.paths {
                set.add(glob(pattern).map_err(|e| format!("context {}: path {pattern:?}: {e}", c.id))?);
            }
            sets.push((c.id.clone(), set.build().map_err(|e| format!("context {}: {e}", c.id))?));
        }
        Ok(Owners { sets })
    }

    /// The ids of the contexts whose `paths` hold `path`.
    pub fn of(&self, path: &str) -> Vec<&str> {
        self.sets.iter().filter(|(_, set)| set.is_match(path)).map(|(id, _)| id.as_str()).collect()
    }
}

fn glob(pattern: &str) -> Result<Glob, globset::Error> {
    GlobBuilder::new(pattern).literal_separator(true).build()
}

pub fn check(files: &[String], owners: &Owners, report: &mut Report) {
    for path in files {
        match owners.of(path).as_slice() {
            [_] => {}
            [] => report.cross(Rule::A1, format!("{path}: in no context's paths")),
            many => {
                report.cross(Rule::A1, format!("{path}: in the paths of more than one context ({})", many.join(", ")))
            }
        }
    }
}

/// A1 for the published parts: a context owns the parts it publishes, so each of their globs lies within its own
/// `paths`. No glob library decides whether one glob's paths are all another's, so each is judged by what it can name:
/// the path it reads as with each wildcard a plain name (`crates/*/src/hook.rs` is `crates/x/src/hook.rs`, which is no
/// one context's), and every file of the tree it matches.
pub fn check_published(declaration: &Declaration, files: &[String], owners: &Owners, report: &mut Report) {
    for c in &declaration.contexts {
        for p in &c.published {
            for pattern in &p.paths {
                let outside = |path: &str| owners.of(path) != [c.id.as_str()];
                let Ok(matcher) = glob(pattern).map(|g| g.compile_matcher()) else {
                    report.cross(Rule::A1, format!("{} publishes {pattern:?} ({}): not a glob", c.id, p.part));
                    continue;
                };
                if outside(&sample(pattern)) || files.iter().any(|f| matcher.is_match(f) && outside(f)) {
                    report.cross(Rule::A1, format!("{} publishes {pattern} ({}), outside its paths", c.id, p.part));
                }
            }
        }
    }
}

/// The path a glob reads as with each wildcard (`**`, `*`, `?`) a plain name.
fn sample(pattern: &str) -> String {
    pattern.replace("**", "x").replace(['*', '?'], "x")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wildcard_reads_as_a_plain_name() {
        assert_eq!(sample("crates/pinax-cli/src/cmd/**"), "crates/pinax-cli/src/cmd/x");
        assert_eq!(sample("crates/*/src/**/hook?.rs"), "crates/x/src/x/hookx.rs");
        assert_eq!(sample("crates/pinax-cli/src/args.rs"), "crates/pinax-cli/src/args.rs");
    }
}
