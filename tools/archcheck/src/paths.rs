//! A1: every path of the tree is in exactly one context's `paths`, each context's `published` parts name files of its
//! own, and the glossary the declaration names is a file of the tree. The tree's paths are what git sees: tracked files
//! and the untracked ones it does not ignore.

use std::path::Path;
use std::process::Command;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};

use crate::declaration::{Context, Declaration};
use crate::report::{Report, Rule};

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

// Our own code: D-031, "published glob containment".
// Each glob also names a file of the tree, or a rename would silence the glossary gap. As D-004 treats a read, a glob
// that names no file is a note while what it names is not written yet, and a crossing once it is.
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

pub fn check_glossary(declaration: &Declaration, files: &[String], report: &mut Report) {
    let glossary = &declaration.project.glossary;
    if !files.contains(glossary) {
        report.cross(Rule::A1, format!("the glossary {glossary} the declaration names is no file of the tree"));
    }
}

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
