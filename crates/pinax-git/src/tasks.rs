use std::borrow::Cow;
use std::cell::RefCell;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pinax_commits::ports::IndexError;
use pinax_encryption::ports::{CheckoutsBeside, RepoProbe};
use pinax_exec::run::RunOutcome;
use pinax_promises::ports::{FileEdit, Finishing, Folder, Place, RecordError, SUFFIX, Tasks, Unread};
use pinax_promises::task::TASKS_BRANCH;

use crate::index::why;
use crate::repo::Repo;
use crate::stands::tip;

const FOLDER: &str = "pinax/tasks";

const ATTRIBUTES: &str = ".gitattributes";

// D-042
const QUIET: [&str; 2] = ["-c", "core.hooksPath=/dev/null"];

pub type GiveKey<'a> = Box<dyn Fn(&Path) -> Result<(), String> + 'a>;

pub struct TaskBranch<'a> {
    store: &'a Repo,
    attributes: &'static str,
    give_key: GiveKey<'a>,
    moved: RefCell<Option<Moved>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub was: Option<String>,
    pub now: String,
}

fn unread(why: String) -> Unread {
    Unread { why, remedy: None }
}

fn at(path: &Path) -> impl Fn(std::io::Error) -> String {
    move |why| format!("{}: {why}", path.display())
}

fn failed(why: String) -> RecordError {
    let mut lines = why.lines().map(str::trim).filter(|line| !line.is_empty());
    let reasons = ["error: ", "fatal: "];
    let named = lines.clone().find_map(|line| reasons.iter().find_map(|mark| line.strip_prefix(mark)));
    let reason = named.or_else(|| lines.next()).unwrap_or("git did not say why").trim_end_matches([':', '.']);
    RecordError::Failed(format!("{reason}. Put that right, then try again."))
}

fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    shlex::try_quote(&text).map_or_else(|_| text.to_string(), Cow::into_owned)
}

fn bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(why) if why.kind() == ErrorKind::NotFound => Ok(None),
        Err(why) => Err(at(path)(why)),
    }
}

fn put(path: &Path, bytes: Option<&[u8]>) -> Result<(), String> {
    match bytes {
        Some(bytes) => {
            let folder = path.parent().unwrap_or(path);
            fs::create_dir_all(folder).map_err(at(folder))?;
            fs::write(path, bytes).map_err(at(path))
        }
        None => match fs::remove_file(path) {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(at(path)(why)),
            _ => Ok(()),
        },
    }
}

impl<'a> TaskBranch<'a> {
    pub fn new(store: &'a Repo, attributes: &'static str, give_key: GiveKey<'a>) -> TaskBranch<'a> {
        TaskBranch { store, attributes, give_key, moved: RefCell::default() }
    }

    pub fn folder(&self) -> Option<PathBuf> {
        self.store.common_dir().map(|dir| dir.join(FOLDER))
    }

    pub fn repo(&self) -> Option<Repo> {
        let folder = self.folder().filter(|folder| folder.join(".git").exists())?;
        Some(self.store.at_folder(folder))
    }

    pub fn tip(&self) -> Option<String> {
        let repo = self.repo()?;
        let read = repo.git_directory().ok().and_then(tip).map(|tip| tip.id);
        read.or_else(|| Self::asked(&repo, &["rev-parse", "HEAD"]).ok())
    }

    pub fn moved(&self) -> Option<Moved> {
        self.moved.take()
    }

    fn moves(&self, was: Option<String>, now: &str) {
        let mut moved = self.moved.borrow_mut();
        let was = moved.take().map_or(was, |moved| moved.was);
        *moved = Some(Moved { was, now: now.to_owned() });
    }

    fn asked(repo: &Repo, args: &[&str]) -> Result<String, String> {
        match repo.git.run(QUIET.iter().chain(args)) {
            RunOutcome::Ok(out) => Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned()),
            out => Err(why(&out)),
        }
    }

    fn holds(&self, name: &str) -> bool {
        Self::asked(self.store, &["rev-parse", "--verify", "-q", name]).is_ok()
    }

    fn made(&self, folder: &Path, args: &[&str]) -> Result<Repo, String> {
        let shown = folder.to_string_lossy();
        let at_folder = args.iter().map(|word| if *word == FOLDER { shown.as_ref() } else { *word });
        let words: Vec<&str> = ["worktree", "add", "--quiet", "--force"].into_iter().chain(at_folder).collect();
        Self::asked(self.store, &words)?;
        let repo = self.store.at_folder(folder.to_path_buf());
        let ready = || {
            let git_dir = repo.git_directory().map_err(|out| why(&out))?;
            (self.give_key)(git_dir)
        };
        match ready() {
            Ok(()) => Ok(repo),
            Err(why) => {
                self.take_away()?;
                Err(why)
            }
        }
    }

    fn checked_out(&self, folder: &Path, args: &[&str]) -> Result<Repo, String> {
        let repo = self.made(folder, args)?;
        match Self::asked(&repo, &["reset", "--quiet", "--hard"]) {
            Ok(_) => Ok(repo),
            Err(why) => {
                self.take_away()?;
                Err(why)
            }
        }
    }

    fn kept(&self) -> Result<Option<Repo>, String> {
        let Some(folder) = self.folder() else { return Ok(None) };
        if let Some(repo) = self.repo() {
            return Ok(Some(repo));
        }
        let of_origin = format!("refs/remotes/origin/{TASKS_BRANCH}");
        if self.holds(&format!("refs/heads/{TASKS_BRANCH}")) {
            return self.checked_out(&folder, &["--no-checkout", FOLDER, TASKS_BRANCH]).map(Some);
        }
        if self.holds(&of_origin) {
            return self.checked_out(&folder, &["--no-checkout", "-b", TASKS_BRANCH, FOLDER, &of_origin]).map(Some);
        }
        Ok(None)
    }

    fn begun(&self) -> Result<Repo, String> {
        if let Some(repo) = self.kept()? {
            return Ok(repo);
        }
        let folder = self.folder().ok_or("git names no directory of its own here")?;
        let repo = self.made(&folder, &["--orphan", "-b", TASKS_BRANCH, FOLDER])?;
        put(&folder.join(ATTRIBUTES), Some(self.attributes.as_bytes()))?;
        Ok(repo)
    }

    fn committed(repo: &Repo, edits: &[FileEdit], message: &str) -> Result<String, String> {
        let folder = repo.git.store();
        for edit in edits {
            put(&folder.join(edit.place.to_string()), edit.text.as_deref().map(str::as_bytes))?;
        }
        let places = edits.iter().map(|edit| edit.place.to_string());
        let words = ["add", "-A", "--", ATTRIBUTES].map(str::to_owned).into_iter().chain(places);
        let staged = |why: IndexError| why.to_string();
        repo.staging(words, Vec::new()).map_err(staged)?;
        let recorded = repo.recorded(message).map_err(staged)?;
        if !recorded.ok {
            let said = [recorded.stderr, String::from_utf8_lossy(&recorded.stdout).into_owned()];
            return Err(said
                .iter()
                .map(|text| text.trim())
                .find(|text| !text.is_empty())
                .unwrap_or_default()
                .to_owned());
        }
        Self::asked(repo, &["rev-parse", "HEAD"])
    }

    fn is_recorded(&self, folder: &Path) -> bool {
        let within = self.store.common_dir().and_then(|dir| fs::canonicalize(dir).ok()).map(|dir| dir.join(FOLDER));
        let whole = within.unwrap_or_else(|| folder.to_path_buf());
        let record = format!("worktree {}", whole.display());
        Self::asked(self.store, &["worktree", "list", "--porcelain"]).is_ok_and(|all| all.lines().any(|l| l == record))
    }

    fn lock_of(repo: &Repo) -> Option<String> {
        let lock = repo.git_directory().ok()?.join("index.lock");
        lock.exists().then(|| lock.display().to_string())
    }
}

impl Tasks for TaskBranch<'_> {
    fn ids(&self, folder: Folder) -> Result<Vec<String>, Unread> {
        let Some(repo) = self.kept().map_err(unread)? else { return Ok(Vec::new()) };
        let path = repo.git.store().join(folder.to_string());
        let listed = match fs::read_dir(&path) {
            Err(why) if why.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            listed => listed.and_then(Iterator::collect::<Result<Vec<_>, _>>).map_err(|why| unread(at(&path)(why)))?,
        };
        let mut ids: Vec<String> = listed
            .iter()
            .filter_map(|entry| entry.file_name().to_str()?.strip_suffix(SUFFIX).map(str::to_owned))
            .collect();
        ids.sort();
        Ok(ids)
    }

    fn text(&self, place: &Place) -> Result<String, Unread> {
        let folder = self.folder().unwrap_or_default();
        fs::read_to_string(folder.join(place.to_string()))
            .map_err(|why| Unread { why: format!("{place}: {why}"), remedy: Some(self.put_back(place)) })
    }

    fn put_back(&self, place: &Place) -> String {
        format!(
            "git -C {} checkout -- {}",
            quoted(&self.folder().unwrap_or_default()),
            quoted(Path::new(&place.to_string()))
        )
    }

    fn record(&self, edits: &[FileEdit], message: &str) -> Result<(), RecordError> {
        let is_first = self.kept().map_err(failed)?.is_none();
        let was = self.tip();
        let repo = self.begun().map_err(failed)?;
        if let Some(lock) = Self::lock_of(&repo) {
            return Err(RecordError::Taken(lock));
        }
        let paths: Vec<PathBuf> = edits.iter().map(|edit| repo.git.store().join(edit.place.to_string())).collect();
        let before = paths.iter().map(|path| bytes(path)).collect::<Result<Vec<_>, _>>().map_err(failed)?;
        let recorded = Self::committed(&repo, edits, message).map(|now| self.moves(was, &now));
        recorded.map_err(|said| {
            if is_first {
                return match self.take_away() {
                    Ok(()) => failed(said),
                    Err(why) => failed(why),
                };
            }
            let restored = paths.iter().zip(&before).try_for_each(|(path, bytes)| put(path, bytes.as_deref()));
            let unstaged = Self::asked(&repo, &["reset", "--quiet"]).map(drop);
            match restored.and(unstaged) {
                Ok(()) => failed(said),
                Err(why) => failed(format!("what it wrote is still there: {why}")),
            }
        })
    }

    fn last_change(&self, place: &Place) -> Result<Finishing, Unread> {
        let repo = self.repo().ok_or_else(|| unread("the tasks' folder is not there".to_owned()))?;
        let changes = Self::asked(&repo, &["rev-list", "--count", "HEAD", "--", &place.to_string()]).map_err(unread)?;
        changes.parse().map(Finishing).map_err(|_| unread(format!("git counted {changes:?}")))
    }
}

impl CheckoutsBeside for TaskBranch<'_> {
    fn unsaved(&self) -> Result<Option<String>, String> {
        let Some(repo) = self.repo() else { return Ok(None) };
        let changed = Self::asked(&repo, &["status", "--porcelain"])?;
        let shown = repo.git.store().display();
        Ok((!changed.is_empty()).then(|| format!("{shown} holds changes no command made, not committed:\n{changed}")))
    }

    fn take_away(&self) -> Result<(), String> {
        let Some(folder) = self.folder().filter(|folder| folder.exists() || self.is_recorded(folder)) else {
            return Ok(());
        };
        Self::asked(self.store, &["worktree", "remove", "--force", &folder.to_string_lossy()]).map(drop)
    }
}
