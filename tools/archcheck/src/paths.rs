//! A1: every path of the tree is in exactly one context's `paths`; each context's `published` parts name files of its
//! own, once they are written; and the glossary the declaration names is a file of the tree. The tree's paths are what
//! git sees: tracked files and the untracked ones it does not ignore, so a new file is judged before it is committed.

use std::path::Path;
use std::process::Command;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};

use crate::declaration::{Context, Declaration};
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
///
/// And each glob names a file of the tree, or a rename would silence the glossary gap the loop's brief reads from it.
/// As D-004 treats a read, a glob that names no file is a note while what it names is not written yet (the context's
/// crate, or a module its `surface` declares) and a crossing once it is, or when the context has no crate to wait for.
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
                if files.iter().any(|f| matcher.is_match(f)) {
                    continue;
                }
                match unwritten(c, pattern, files) {
                    Some(what) => report.note(format!(
                        "{} publishes {pattern} ({}), which names no file while {what} is not written",
                        c.id, p.part
                    )),
                    None => report
                        .cross(Rule::A1, format!("{} publishes {pattern} ({}), which names no file", c.id, p.part)),
                }
            }
        }
    }
}

/// What a published glob of `c` names that is not written yet, if anything: its crate, when no file of the tree is in
/// it; else the module of its surface the glob lies in (`<crate>/src/<module>.rs` or `<crate>/src/<module>/…`), when
/// no file of that module is written.
fn unwritten(c: &Context, pattern: &str, files: &[String]) -> Option<String> {
    let krate = c.krate.as_deref()?;
    let written = |prefix: &str| files.iter().any(|f| f.starts_with(prefix));
    if !written(&format!("{krate}/")) {
        return Some(format!("its crate {krate}"));
    }
    let src = format!("{krate}/src/");
    let first = pattern.strip_prefix(&src)?.split('/').next()?;
    let module = first.strip_suffix(".rs").unwrap_or(first);
    let declared = c.surface.iter().any(|m| m == module);
    let file = format!("{src}{module}.rs");
    (declared && !files.contains(&file) && !written(&format!("{src}{module}/")))
        .then(|| format!("the module {module} of its surface"))
}

/// A1 for the glossary: the published language's document the declaration names is a file of the tree, so the
/// glossary gap names a file a story can list.
pub fn check_glossary(declaration: &Declaration, files: &[String], report: &mut Report) {
    let glossary = &declaration.project.glossary;
    if !files.contains(glossary) {
        report.cross(Rule::A1, format!("the glossary {glossary} the declaration names is no file of the tree"));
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
