use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use nix::unistd::{Uid, User};
use pinax_exec::run::{RunOutcome, Stopper};
use pinax_exec::tool::Missing;
use pinax_lifecycle::ports::{Account, Before, Fetch, Known, Place, RepoSetup};

use crate::repo::Repo;

const NAME: &str = "user.name";

const ADDRESS: &str = "user.email";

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

    fn before(&self) -> Before {
        let dest = self.git.store();
        let missing_above = dest.ancestors().skip(1).take_while(|above| !above.exists()).map(PathBuf::from).collect();
        Before { is_there: dest.exists(), missing_above }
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

    // D-103
    fn fetch(&self, url: &str, from: &Path, place: Place, tells: Box<dyn FnOnce() + Send>) -> Box<dyn Fetch> {
        let stopper = Stopper::giving(TO_END);
        let (gives, came) = channel();
        let (url, from, repo) = (url.to_owned(), from.to_path_buf(), self.asking_nobody(stopper.clone()));
        std::thread::spawn(move || {
            let _ = gives.send(RepoSetup::clone(&repo, &url, &from, place));
            tells();
        });
        Box::new(Fetching { stopper, came, there: self.beside() })
    }

    fn gpg_signing_key(&self) -> Option<String> {
        let signs_with_gpg = self.setting("gpg.format").is_none_or(|format| format == "openpgp");
        self.setting("user.signingkey").filter(|_| signs_with_gpg)
    }

    fn who_commits(&self) -> Known {
        Known { name: self.setting(NAME), address: self.setting(ADDRESS) }
    }

    // D-107
    fn account(&self) -> Result<Account, String> {
        let login = User::from_uid(Uid::current()).ok().flatten().map(|user| user.name).ok_or(NO_LOGIN)?;
        let asked = self.git.command(ASKS_FOR_THE_ACCOUNT).ok();
        let said = asked.and_then(|command| command.env_remove("GIT_AUTHOR_NAME").run().ok());
        Ok(Account { login, name: said.and_then(|said| name_in(&String::from_utf8_lossy(&said))) })
    }

    fn keep_who_commits(&self, given: &Known) -> Result<(), String> {
        [(NAME, &given.name), (ADDRESS, &given.address)].into_iter().try_for_each(|(key, value)| {
            let Some(value) = value else { return Ok(()) };
            let kept = self.git.run(["config", "--local", key, value]);
            kept.ok().map(drop).ok_or_else(|| format!("git config {key} failed"))
        })
    }

    fn remove(&self, before: &Before) {
        let dest = self.git.store();
        if !before.is_there {
            let _ = fs::remove_dir_all(dest);
            for above in &before.missing_above {
                let _ = fs::remove_dir(above);
            }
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

const ASKS_FOR_THE_ACCOUNT: [&str; 8] = [
    "-c",
    "user.useConfigOnly=false",
    "-c",
    "author.name=",
    "-c",
    "user.email=any@localhost",
    "var",
    "GIT_AUTHOR_IDENT",
];

const NO_LOGIN: &str = "this computer has no name for your account, to write on each change: give git one with \
                        `git config --global user.name` and `git config --global user.email`, and try again";

fn name_in(ident: &str) -> Option<String> {
    let (name, _) = ident.split_once(" <")?;
    (!name.is_empty()).then(|| name.to_owned())
}

const TO_END: Duration = Duration::from_secs(5);

struct Fetching {
    stopper: Stopper,
    came: Receiver<Result<(), String>>,
    there: Repo,
}

impl Fetch for Fetching {
    fn came(&self) -> Option<Result<(), String>> {
        match self.came.try_recv() {
            Ok(came) => Some(came),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(WITHOUT_A_WORD.to_owned())),
        }
    }

    fn stop(&self) -> Result<(), String> {
        self.stopper.stop();
        self.came.recv().unwrap_or_else(|_| Err(WITHOUT_A_WORD.to_owned()))
    }

    fn there(&self) -> &dyn RepoSetup {
        &self.there
    }
}

const WITHOUT_A_WORD: &str = "git ended without a word";

// D-103
const ASKS_NOBODY: [(&str, &str); 2] = [("GIT_TERMINAL_PROMPT", "0"), ("GIT_ASKPASS", "")];

impl Repo {
    pub(crate) fn missing_git(&self) -> Option<Missing> {
        self.git.tool().missing(self.path.as_deref())
    }

    fn asking_nobody(&self, stopper: Stopper) -> Repo {
        let mut remote_env = self.remote_env.clone();
        remote_env.extend(ASKS_NOBODY.map(|(key, value)| (key.into(), value.into())));
        Repo { stopper: Some(stopper), remote_env, ..self.beside() }
    }

    fn made_by(&self, args: &[&str]) -> RunOutcome {
        match (&self.stopper, self.git.command(args)) {
            (Some(stopper), Ok(command)) => {
                let command = self.remote_env.iter().fold(command, |c, (key, value)| c.env(key, value));
                command.stopped_by(stopper).run()
            }
            _ => self.git.run(args),
        }
    }

    fn setting(&self, key: &str) -> Option<String> {
        let out = self.git.run(["config", "--get", key]).ok()?;
        let value = String::from_utf8_lossy(&out).trim().to_owned();
        (!value.is_empty()).then_some(value)
    }

    fn made_in(&self, place: Place, args: &[&str]) -> Result<(), String> {
        let dest = self.git.store();
        let unmade = |e: std::io::Error| format!("{}: {e}", dest.display());
        let before = self.before();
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
        let made = match self.made_by(args) {
            RunOutcome::Ok(_) => Ok(()),
            RunOutcome::Unavailable(failure) if !failure.stderr.trim().is_empty() => {
                Err(failure.stderr.trim().to_owned())
            }
            other => Err(other.detail().unwrap_or("git failed").to_owned()),
        };
        if made.is_err() {
            self.remove(&before);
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
    fn the_name_is_what_git_puts_before_the_address() {
        assert_eq!(name_in("Robin Vale <robin@localhost> 1798707600 +0000\n"), Some("Robin Vale".to_owned()));
        assert_eq!(name_in(" <robin@localhost> 1798707600 +0000"), None);
        assert_eq!(name_in(""), None);
    }

    #[test]
    fn a_name_set_for_an_author_is_not_the_account_s() {
        let (dir, repo) = crate::repo::tests::repo(&[("a.md", "a")]);
        crate::repo::tests::git(dir.path(), &["config", "--local", "author.name", "Of The Settings"]);
        assert_ne!(repo.account().expect("a login").name.as_deref(), Some("Of The Settings"));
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
