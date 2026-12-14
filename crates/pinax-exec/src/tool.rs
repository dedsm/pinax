//! Finding the program a tool's name means (brain.py's `_tool`): its PINAX_* variable when it is set and not empty,
//! else the path the build baked in (the Nix package sets one; a dev build has none), else the bare name, which the
//! system looks up on PATH when the program starts. The values are read at the composition root and passed in.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// A tool to run: its name, the variable that names it, and the program found for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    name: &'static str,
    variable: &'static str,
    program: OsString,
    source: Source,
    baked: bool,
}

/// Where a tool's program was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Its variable named it.
    Variable,
    /// The build baked its path in.
    Baked,
    /// Its bare name, looked up on PATH.
    Path,
}

impl Tool {
    /// The program `name` means: `set` (the value of its variable, `variable`) when not empty, else `baked` when
    /// not empty, else `name` on PATH.
    pub fn find(name: &'static str, variable: &'static str, set: Option<&OsStr>, baked: Option<&str>) -> Tool {
        let baked = baked.filter(|b| !b.is_empty());
        let (program, source) = match (set.filter(|v| !v.is_empty()), baked) {
            (Some(v), _) => (v.to_owned(), Source::Variable),
            (None, Some(b)) => (OsString::from(b), Source::Baked),
            (None, None) => (OsString::from(name), Source::Path),
        };
        Tool { name, variable, program, source, baked: baked.is_some() }
    }

    /// The program to start.
    pub fn program(&self) -> &OsStr {
        &self.program
    }

    /// Where it was found.
    pub fn source(&self) -> Source {
        self.source
    }

    /// What to do when its program does not run, which depends on where it was found.
    pub fn remedy(&self) -> String {
        let (name, var) = (self.name, self.variable);
        match self.source {
            Source::Variable if self.baked => {
                format!("set {var} to a {name} that runs, or unset it for the one pinax was built with")
            }
            Source::Variable => format!("set {var} to a {name} that runs, or unset it for the {name} on PATH"),
            Source::Baked => format!(
                "the {name} pinax was built with ({}) does not run: reinstall pinax, or set {var} to a {name} that runs",
                Path::new(&self.program).display()
            ),
            Source::Path => format!("put {name} on PATH, or set {var} to a {name} that runs"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(set: Option<&str>, baked: Option<&str>) -> Tool {
        Tool::find("git", "PINAX_GIT", set.map(OsStr::new), baked)
    }

    #[test]
    fn the_variable_then_the_baked_path_then_path() {
        let found = |t: Tool| (t.program().to_owned(), t.source());
        assert_eq!(found(git(Some("/o/git"), Some("/nix/store/x/bin/git"))), ("/o/git".into(), Source::Variable));
        assert_eq!(found(git(None, Some("/nix/store/x/bin/git"))), ("/nix/store/x/bin/git".into(), Source::Baked));
        assert_eq!(found(git(None, None)), ("git".into(), Source::Path));
    }

    #[test]
    fn an_empty_value_counts_as_absent() {
        assert_eq!(git(Some(""), Some("/b/git")).source(), Source::Baked);
        assert_eq!(git(Some(""), Some("")).source(), Source::Path);
    }

    #[test]
    fn each_source_has_its_remedy() {
        assert_eq!(
            git(Some("/o/git"), None).remedy(),
            "set PINAX_GIT to a git that runs, or unset it for the git on PATH"
        );
        assert_eq!(
            git(Some("/o/git"), Some("/b/git")).remedy(),
            "set PINAX_GIT to a git that runs, or unset it for the one pinax was built with"
        );
        assert_eq!(
            git(None, Some("/b/git")).remedy(),
            "the git pinax was built with (/b/git) does not run: reinstall pinax, or set PINAX_GIT to a git that runs"
        );
        assert_eq!(git(None, None).remedy(), "put git on PATH, or set PINAX_GIT to a git that runs");
    }
}
