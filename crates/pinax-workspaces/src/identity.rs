//! A folder's workspace and its identity (brain.py 13410–13462, 13681–13690: `normalize_remote`, `workspace_of`,
//! `_ws_candidates`, `_ws_key`). The identity holds on every machine and in every worktree: a repository with a remote
//! is its normalised remote, one without is its root commit's first 12 hex digits, anything else its path from the
//! home (`~`, `~/…`), or the path itself outside the home. A claim on a subfolder of a repository adds `//<sub>`.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use pinax_kernel::refusal::{Refusal, RefusalCode};
use regex::Regex;
use serde::Serialize;

use crate::ports::DirProbe;

/// How a workspace is known: by its repository, or by its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Git,
    Path,
}

/// A folder's workspace: its identity (`key`), the folder's path from the repository's root (`sub`, empty at the root
/// and for a path workspace), the root (the folder itself for a path workspace) and how it is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    pub key: String,
    pub sub: String,
    pub root: PathBuf,
    pub kind: Kind,
}

/// The patterns `normalize_remote` applies, in its order.
struct Remote {
    local: Regex,
    scheme: Regex,
    user: Regex,
    port: Regex,
    scp: Regex,
}

static REMOTE: LazyLock<Remote> = LazyLock::new(|| {
    let re = |p: &str| Regex::new(p).unwrap_or_else(|e| unreachable!("a valid pattern: {e}"));
    Remote {
        local: re(r"^(file://|/|\.|~)"),
        scheme: re(r"^[A-Za-z][A-Za-z0-9+.-]*://"),
        user: re(r"^[^@/]+@"),
        port: re(r"^([^/:]+):\d+/"),
        scp: re(r"^([^/:]+):(.+)$"),
    }
});

/// A remote's URL as an identity: `git@github.com:x/y.git`, `https://github.com/x/y` and `ssh://git@host:22/x/y.git`
/// are `host/x/y`, the host in lower case. None for a local-path remote, which names a place on one machine rather
/// than a project.
///
/// Our own, not a URL crate's (D-003): the identity is published language that outlives a run (workspaces.md and every
/// page's `repos:` hold it, brain's stores included), so it must be brain's own normalisation, character for
/// character, and no URL parser gives that (scp-like `host:path` is no URL, and a parser's normal form is not brain's).
pub fn normalize_remote(url: &str) -> Option<String> {
    let r = &*REMOTE;
    let u = url.trim();
    if r.local.is_match(u) {
        return None;
    }
    let u = r.scheme.replace(u, "");
    let u = r.user.replace(&u, "");
    let u = r.port.replace(&u, "$1/").into_owned();
    let u = match r.scp.captures(&u) {
        Some(c) => format!("{}/{}", &c[1], &c[2]),
        None => u,
    };
    let u = u.trim_end_matches('/');
    let u = u.strip_suffix(".git").unwrap_or(u).trim_end_matches('/');
    let (host, path) = u.split_once('/').unwrap_or((u, ""));
    (!host.is_empty() && !path.is_empty()).then(|| format!("{}/{path}", host.to_lowercase()))
}

/// The workspace of `dir` (absolute, its links resolved), `home` being the home directory (its links resolved) and
/// `probe` answering for git about `dir`.
pub fn workspace_of(dir: &Path, home: Option<&Path>, probe: &dyn DirProbe) -> Workspace {
    if let Some(root) = probe.toplevel() {
        let sub = match dir.strip_prefix(&root) {
            Ok(rel) => rel.to_string_lossy().into_owned(),
            Err(_) => String::new(),
        };
        let mut remotes = probe.remotes();
        // origin first, then the others by name
        remotes.sort_by(|(a, _), (b, _)| (a != "origin", a).cmp(&(b != "origin", b)));
        let key = remotes.iter().find_map(|(_, url)| normalize_remote(url)).or_else(|| {
            let mut roots = probe.root_commits();
            roots.sort();
            roots.first().map(|first| format!("git:{}", first.chars().take(12).collect::<String>()))
        });
        if let Some(key) = key {
            return Workspace { key, sub, root, kind: Kind::Git };
        }
    }
    let key = match home.map(|home| dir.strip_prefix(home)) {
        Some(Ok(rel)) if rel.as_os_str().is_empty() => "~".to_owned(),
        Some(Ok(rel)) => format!("~/{}", rel.display()),
        _ => dir.display().to_string(),
    };
    Workspace { key, sub: String::new(), root: dir.to_path_buf(), kind: Kind::Path }
}

impl Workspace {
    /// The claims that would cover this workspace, most specific first: a repository's subfolders up to its root, or a
    /// path's folders up to (not including) the home or `/`.
    pub fn candidates(&self) -> Vec<String> {
        match self.kind {
            Kind::Git => {
                let parts: Vec<&str> = self.sub.split('/').filter(|p| !p.is_empty()).collect();
                let mut out: Vec<String> =
                    (1..=parts.len()).rev().map(|i| format!("{}//{}", self.key, parts[..i].join("/"))).collect();
                out.push(self.key.clone());
                out
            }
            Kind::Path => {
                let mut out = Vec::new();
                let mut p = Path::new(&self.key);
                while !matches!(p.to_str(), Some("~" | "/" | "." | "")) {
                    out.push(p.display().to_string());
                    let Some(parent) = p.parent() else { break };
                    p = parent;
                }
                out
            }
        }
    }

    /// The identity `track`, `ignore` and `snooze` record: the workspace's, or with `subdir` its subfolder's, which
    /// only a subfolder of a repository has.
    pub fn claim(&self, subdir: bool) -> Result<String, Refusal> {
        if !subdir {
            return Ok(self.key.clone());
        }
        if self.kind != Kind::Git || self.sub.is_empty() {
            return Err(Refusal::new(RefusalCode::BadValue, "--subdir needs to be run from a subfolder of a git repo"));
        }
        Ok(format!("{}//{}", self.key, self.sub))
    }
}

/// The refusal of `track`, `ignore` and `snooze` in a folder that is not there: `dir` as the person named it.
pub fn not_a_directory(dir: &Path) -> Refusal {
    Refusal::new(RefusalCode::BadValue, format!("not a directory: {}", dir.display()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A repository the in-memory git knows: its remotes and its root commits.
    #[derive(Clone, Default)]
    pub(crate) struct Known {
        remotes: Vec<(String, String)>,
        roots: Vec<String>,
    }

    /// An in-memory git: the repositories it knows, by top level.
    #[derive(Default)]
    pub(crate) struct Repos(BTreeMap<PathBuf, Known>);

    /// What the in-memory git says of one folder: the repository it is in, when there is one.
    pub(crate) struct At(Option<(PathBuf, Known)>);

    impl Repos {
        pub(crate) fn with(mut self, root: &str, remotes: &[(&str, &str)], roots: &[&str]) -> Repos {
            let remotes = remotes.iter().map(|(n, u)| ((*n).to_owned(), (*u).to_owned())).collect();
            let roots = roots.iter().map(|r| (*r).to_owned()).collect();
            self.0.insert(PathBuf::from(root), Known { remotes, roots });
            self
        }

        /// The probe of `dir`.
        pub(crate) fn at(&self, dir: &str) -> At {
            let found = self.0.iter().filter(|(root, _)| Path::new(dir).starts_with(root));
            At(found.max_by_key(|(root, _)| root.as_os_str().len()).map(|(r, k)| (r.clone(), k.clone())))
        }
    }

    impl DirProbe for At {
        fn toplevel(&self) -> Option<PathBuf> {
            self.0.as_ref().map(|(root, _)| root.clone())
        }

        fn remotes(&self) -> Vec<(String, String)> {
            self.0.as_ref().map(|(_, k)| k.remotes.clone()).unwrap_or_default()
        }

        fn root_commits(&self) -> Vec<String> {
            self.0.as_ref().map(|(_, k)| k.roots.clone()).unwrap_or_default()
        }
    }

    #[test]
    fn remotes_normalise_to_host_and_path() {
        for (url, want) in [
            ("git@github.com:x/y.git", Some("github.com/x/y")),
            ("https://github.com/x/y", Some("github.com/x/y")),
            ("ssh://git@host:22/x/y.git", Some("host/x/y")),
            ("https://GitHub.COM/Owner/Repo/", Some("github.com/Owner/Repo")),
            ("  git@gitlab.com:g/s/r.git/  ", Some("gitlab.com/g/s/r")),
            ("https://example.com", None),
            ("file:///srv/r.git", None),
            ("/srv/r.git", None),
            ("../r", None),
            ("~/r", None),
        ] {
            assert_eq!(normalize_remote(url).as_deref(), want, "{url}");
        }
    }

    #[test]
    fn a_repository_is_its_remote_else_its_root_commit_else_a_path() {
        let home = Path::new("/h");
        let probe = Repos::default()
            .with("/h/a", &[("upstream", "https://e.com/up/a"), ("origin", "https://e.com/me/a")], &["f00"])
            .with("/h/b", &[("z", "/local"), ("y", "git@e.com:y/b")], &[])
            .with("/h/c", &[("origin", "/local")], &["bbbbbbbbbbbbbbbb", "aaaaaaaaaaaaaaaa"])
            .with("/h/d", &[], &[]);
        let ws = workspace_of(Path::new("/h/a/src/x"), Some(home), &probe.at("/h/a/src/x"));
        assert_eq!((ws.key.as_str(), ws.sub.as_str(), ws.kind), ("e.com/me/a", "src/x", Kind::Git));
        assert_eq!(ws.candidates(), ["e.com/me/a//src/x", "e.com/me/a//src", "e.com/me/a"]);
        assert_eq!(workspace_of(Path::new("/h/b"), Some(home), &probe.at("/h/b")).key, "e.com/y/b");
        assert_eq!(workspace_of(Path::new("/h/c"), Some(home), &probe.at("/h/c")).key, "git:aaaaaaaaaaaa");
        let d = workspace_of(Path::new("/h/d/e"), Some(home), &probe.at("/h/d/e"));
        assert_eq!((d.key.as_str(), d.sub.as_str(), d.kind), ("~/d/e", "", Kind::Path));
        assert_eq!(d.candidates(), ["~/d/e", "~/d"]);
        assert_eq!(workspace_of(home, Some(home), &probe.at("/h")).candidates(), Vec::<String>::new());
        let out = workspace_of(Path::new("/srv/x"), Some(home), &probe.at("/srv/x"));
        assert_eq!((out.key.as_str(), out.candidates()), ("/srv/x", vec!["/srv/x".to_owned(), "/srv".to_owned()]));
    }

    #[test]
    fn subdir_claims_a_repository_s_subfolder_alone() {
        let probe = Repos::default().with("/h/a", &[("origin", "https://e.com/x/a")], &[]);
        let sub = workspace_of(Path::new("/h/a/docs"), Some(Path::new("/h")), &probe.at("/h/a/docs"));
        assert_eq!(sub.claim(true), Ok("e.com/x/a//docs".to_owned()));
        assert_eq!(sub.claim(false), Ok("e.com/x/a".to_owned()));
        let root = workspace_of(Path::new("/h/a"), Some(Path::new("/h")), &probe.at("/h/a"));
        assert_eq!(
            root.claim(true).map_err(|r| r.message().to_owned()),
            Err("--subdir needs to be run from a subfolder of a git repo".to_owned())
        );
    }
}
