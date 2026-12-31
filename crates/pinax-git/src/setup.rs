use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pinax_exec::run::RunOutcome;
use pinax_exec::tool::Missing;
use pinax_lifecycle::ports::{Place, RepoSetup};

use crate::repo::Repo;

const WHO_COMMITS: [&str; 2] = ["user.name", "user.email"];

const APPLES_STAND_IN: &str = "/usr/bin/git";

const BRINGS_APPLES_GIT: [&str; 3] = [
    "/Library/Developer/CommandLineTools/usr/bin/git",
    "/Applications/Xcode.app/Contents/Developer/usr/bin/git",
    "/var/db/xcode_select_link/usr/bin/git",
];

const ONLY_OFFERED: &str = "git is not installed: /usr/bin/git only offers Apple's developer tools: install git with \
                            `brew install git`, or those tools with `xcode-select --install`";

// D-042
fn stands_in_for_git(git: &Path, is_mac: bool, is_there: &dyn Fn(&str) -> bool) -> bool {
    is_mac && git == Path::new(APPLES_STAND_IN) && !BRINGS_APPLES_GIT.into_iter().any(is_there)
}

impl RepoSetup for Repo {
    fn place(&self) -> Place {
        let dest = self.git.store();
        match fs::symlink_metadata(dest) {
            Err(e) if e.kind() == ErrorKind::NotFound => Place::Free,
            Ok(meta) if meta.is_dir() && empty(dest) => Place::Empty,
            _ => Place::Taken,
        }
    }

    fn without_git(&self) -> Option<String> {
        self.missing_git().map(|missing| missing.to_string()).or_else(|| {
            let git = self.git.tool().locate(self.path.as_deref(), Path::new("/"))?;
            stands_in_for_git(&git, cfg!(target_os = "macos"), &|at| Path::new(at).exists())
                .then(|| ONLY_OFFERED.to_owned())
        })
    }

    // D-042
    fn create(&self, place: Place) -> Result<(), String> {
        self.made_in(place, &["init", "-q", "-b", "main"])
    }

    // D-042
    fn clone(&self, url: &str, from: &Path, place: Place) -> Result<(), String> {
        let source = source(url, from);
        self.made_in(place, &["clone", "-q", "--", &source, "."])
    }

    fn gpg_signing_key(&self) -> Option<String> {
        let signs_with_gpg = self.setting("gpg.format").is_none_or(|format| format == "openpgp");
        self.setting("user.signingkey").filter(|_| signs_with_gpg)
    }

    fn knows_who_commits(&self) -> bool {
        WHO_COMMITS.iter().all(|key| self.setting(key).is_some())
    }

    fn keep_who_commits(&self, name: &str, address: &str) -> Result<(), String> {
        WHO_COMMITS.iter().zip([name, address]).try_for_each(|(key, value)| {
            let kept = self.git.run(["config", "--local", key, value]);
            kept.ok().map(drop).ok_or_else(|| format!("git config {key} failed"))
        })
    }

    fn remove(&self, existed: bool) {
        let dest = self.git.store();
        if !existed {
            let _ = fs::remove_dir_all(dest);
            return;
        }
        if !fs::symlink_metadata(dest).is_ok_and(|meta| meta.is_dir()) {
            return;
        }
        let Ok(entries) = fs::read_dir(dest) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let _ = match entry.file_type() {
                Ok(kind) if kind.is_dir() => fs::remove_dir_all(&path),
                _ => fs::remove_file(&path),
            };
        }
    }
}

impl Repo {
    pub(crate) fn missing_git(&self) -> Option<Missing> {
        self.git.tool().missing(self.path.as_deref())
    }

    fn setting(&self, key: &str) -> Option<String> {
        let out = self.git.run(["config", "--get", key]).ok()?;
        let value = String::from_utf8_lossy(&out).trim().to_owned();
        (!value.is_empty()).then_some(value)
    }

    fn made_in(&self, place: Place, args: &[&str]) -> Result<(), String> {
        let dest = self.git.store();
        let unmade = |e: std::io::Error| format!("{}: {e}", dest.display());
        match place {
            Place::Free => {
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(unmade)?;
                }
                // D-042
                fs::create_dir(dest).map_err(unmade)?;
            }
            Place::Empty => {
                let still = fs::symlink_metadata(dest).is_ok_and(|meta| meta.is_dir()) && empty(dest);
                if !still {
                    return Err(format!("{}: changed since it was looked at", dest.display()));
                }
            }
            Place::Taken => return Err(format!("{}: taken", dest.display())),
        }
        let made = match self.git.run(args) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => {
                Err(failure.stderr.trim().to_owned())
            }
            other => Err(other.detail().unwrap_or("git failed").to_owned()),
        };
        if made.is_err() {
            self.remove(place == Place::Empty);
        }
        made
    }
}

fn source(url: &str, from: &Path) -> String {
    let local = match (url.find(':'), url.find('/')) {
        (None, _) => true,
        (Some(colon), Some(slash)) => slash < colon,
        (Some(_), None) => false,
    };
    if local { from.join(url).to_string_lossy().into_owned() } else { url.to_owned() }
}

fn empty(dest: &Path) -> bool {
    fs::read_dir(dest).is_ok_and(|mut entries| entries.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_s_stand_in_is_no_git_until_its_tools_are_there() {
        let stands_in =
            |git: &str, is_mac, there: &[&str]| stands_in_for_git(Path::new(git), is_mac, &|at| there.contains(&at));
        assert!(stands_in("/usr/bin/git", true, &[]));
        for brings in BRINGS_APPLES_GIT {
            assert!(!stands_in("/usr/bin/git", true, &[brings]), "{brings}");
        }
        assert!(!stands_in("/opt/homebrew/bin/git", true, &[]));
        assert!(!stands_in("/usr/bin/git", false, &[]));
    }

    #[test]
    fn a_path_is_read_from_the_working_directory_and_a_url_kept() {
        let from = Path::new("/w");
        assert_eq!(source("origin", from), "/w/origin");
        assert_eq!(source("../r.git", from), "/w/../r.git");
        assert_eq!(source("/abs/r.git", from), "/abs/r.git");
        assert_eq!(source("./a:b", from), "/w/./a:b", "a slash before the colon: a path");
        assert_eq!(source("host:store.git", from), "host:store.git", "scp-like");
        assert_eq!(source("ssh://host/store.git", from), "ssh://host/store.git");
        assert_eq!(source("file:///abs/r.git", from), "file:///abs/r.git");
    }
}
