use std::ffi::{OsStr, OsString};
use std::fmt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    name: &'static str,
    variable: &'static str,
    program: OsString,
    source: Source,
    baked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Variable,
    Baked,
    Path,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing {
    name: &'static str,
}

impl Missing {
    pub fn detail(&self) -> String {
        format!("{} is not on this machine", self.name)
    }

    pub fn remedy(&self) -> String {
        let package = if self.name == "gpg" { "gnupg" } else { self.name };
        format!("install the package {package}")
    }
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.detail(), self.remedy())
    }
}

impl Tool {
    pub fn find(name: &'static str, variable: &'static str, set: Option<&OsStr>, baked: Option<&str>) -> Tool {
        let baked = baked.filter(|b| !b.is_empty());
        let (program, source) = match (set.filter(|v| !v.is_empty()), baked) {
            (Some(v), _) => (v.to_owned(), Source::Variable),
            (None, Some(b)) => (OsString::from(b), Source::Baked),
            (None, None) => (OsString::from(name), Source::Path),
        };
        Tool { name, variable, program, source, baked: baked.is_some() }
    }

    pub fn program(&self) -> &OsStr {
        &self.program
    }

    pub fn source(&self) -> Source {
        self.source
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn locate(&self, path: Option<&OsStr>, cwd: &Path) -> Option<PathBuf> {
        let program = Path::new(&self.program);
        if program.components().count() > 1 || program.is_absolute() {
            let full = cwd.join(program);
            return is_executable(&full).then_some(full);
        }
        on_path(program, path)
    }

    pub fn missing(&self, path: Option<&OsStr>) -> Option<Missing> {
        let looked_for_on_path = self.source == Source::Path;
        (looked_for_on_path && self.locate(path, Path::new("/")).is_none()).then_some(Missing { name: self.name })
    }

    pub fn variable(&self) -> &'static str {
        self.variable
    }

    pub fn remedy(&self) -> String {
        self.remedy_marking(str::to_owned)
    }

    pub fn remedy_marking(&self, mark: impl Fn(&str) -> String) -> String {
        let (name, var, path) = (mark(self.name), mark(self.variable), mark("PATH"));
        match self.source {
            Source::Variable if self.baked => {
                format!("set {var} to a {name} that runs, or unset it for the one pinax was built with")
            }
            Source::Variable => format!("set {var} to a {name} that runs, or unset it for the {name} on {path}"),
            Source::Baked => format!(
                "the {name} pinax was built with ({}) does not run: reinstall pinax, or set {var} to a {name} that runs",
                mark(&Path::new(&self.program).display().to_string())
            ),
            Source::Path => format!("put {name} on {path}, or set {var} to a {name} that runs"),
        }
    }
}

pub fn folders_of(tools: &[Tool], path: Option<&OsStr>) -> Vec<PathBuf> {
    let of = |source: Source| -> Vec<PathBuf> {
        let tools = tools.iter().filter(|tool| tool.source == source);
        let programs = tools.filter_map(|tool| {
            tool.locate(path, Path::new("/")).filter(|program| program.file_name() == Some(OsStr::new(tool.name)))
        });
        programs.filter_map(|program| program.parent().map(Path::to_path_buf)).collect()
    };
    let on_path = of(Source::Path);
    let in_order = path.into_iter().flat_map(std::env::split_paths).filter(|folder| on_path.contains(folder));
    let mut folders: Vec<PathBuf> = Vec::new();
    for folder in of(Source::Variable).into_iter().chain(in_order) {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

pub fn on_path(program: &Path, path: Option<&OsStr>) -> Option<PathBuf> {
    std::env::split_paths(path?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable(candidate))
}

pub fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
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
    fn a_program_is_located_by_its_path_or_on_path() {
        let dir = tempfile::tempdir().expect("a directory");
        let exe = dir.path().join("git-crypt");
        std::fs::write(&exe, "#!/bin/sh\n").expect("written");
        let gc = |set: Option<&OsStr>| Tool::find("git-crypt", "PINAX_GITCRYPT", set, None);
        assert_eq!(gc(None).locate(Some(dir.path().as_os_str()), Path::new("/")), None, "not executable");
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).expect("its mode");
        let path = std::env::join_paths([Path::new("/nonexistent"), dir.path()]).expect("a PATH");
        assert_eq!(gc(None).locate(Some(&path), Path::new("/")), Some(exe.clone()));
        assert_eq!(gc(None).locate(None, Path::new("/")), None, "no PATH");
        assert_eq!(gc(Some(exe.as_os_str())).locate(None, Path::new("/")), Some(exe.clone()));
        assert_eq!(gc(Some(OsStr::new("./git-crypt"))).locate(None, dir.path()), Some(dir.path().join("./git-crypt")));
        assert_eq!(gc(Some(OsStr::new("/nonexistent/git-crypt"))).locate(Some(&path), Path::new("/")), None);
    }

    #[test]
    fn the_folders_of_tools_are_those_path_finds_them_in_in_its_order_and_once() {
        let dir = tempfile::tempdir().expect("a directory");
        let [first, second, other] = ["first", "second", "other"].map(|name| dir.path().join(name));
        for (folder, name) in [(&first, "gpg"), (&second, "git"), (&second, "gpg"), (&other, "sh")] {
            std::fs::create_dir_all(folder).expect("a folder");
            let exe = folder.join(name);
            std::fs::write(&exe, "#!/bin/sh\n").expect("written");
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).expect("its mode");
        }
        let path = std::env::join_paths([&other, &first, &second, &first]).expect("a PATH");
        let gpg = || Tool::find("gpg", "PINAX_GPG", None, None);
        let missing = Tool::find("git-crypt", "PINAX_GITCRYPT", None, None);
        assert_eq!(folders_of(&[git(None, None), missing, gpg()], Some(&path)), [first.clone(), second.clone()]);
        assert_eq!(folders_of(&[git(None, Some("/b/git")), gpg()], Some(&path)), std::slice::from_ref(&first));
        assert!(folders_of(&[gpg()], None).is_empty());
        let named = |program: &Path| git(program.to_str(), None);
        assert_eq!(folders_of(&[gpg(), named(&second.join("git"))], Some(&path)), [second.clone(), first.clone()]);
        let another_name = second.join("gpg");
        assert_eq!(folders_of(&[gpg(), named(&another_name)], Some(&path)), [first]);
    }

    #[test]
    fn only_a_program_looked_for_on_path_is_missing_from_the_machine() {
        let nowhere = Some(OsStr::new("/nonexistent"));
        assert_eq!(git(Some("/o/git"), None).missing(nowhere), None);
        assert_eq!(git(None, Some("/b/git")).missing(nowhere), None);
        let said = |tool: Tool| tool.missing(nowhere).map(|missing| missing.to_string());
        assert_eq!(said(git(None, None)).as_deref(), Some("git is not on this machine: install the package git"));
        assert_eq!(
            said(Tool::find("gpg", "PINAX_GPG", None, None)).as_deref(),
            Some("gpg is not on this machine: install the package gnupg")
        );
        let dir = tempfile::tempdir().expect("a directory");
        let exe = dir.path().join("git");
        std::fs::write(&exe, "#!/bin/sh\n").expect("written");
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).expect("its mode");
        assert_eq!(git(None, None).missing(Some(dir.path().as_os_str())), None);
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
        assert_eq!(
            git(None, None).remedy_marking(|name| format!("`{name}`")),
            "put `git` on `PATH`, or set `PINAX_GIT` to a `git` that runs"
        );
    }
}
