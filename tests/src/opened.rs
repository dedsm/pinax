use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{Run, Running, Sandbox, SetUp, bin};

pub const SEARCH_DATABASE: &str = ".git/pinax/find-v1.db";

pub struct Opened {
    pub run: Run,
    pub files: BTreeMap<String, usize>,
    pub in_order: Vec<String>,
}

pub struct Stopped<'s> {
    sandbox: &'s Sandbox,
    running: Running,
}

impl Stopped<'_> {
    #[track_caller]
    pub fn goes_on(self) -> Run {
        let watching = self.running.child.id();
        let children = format!("/proc/{watching}/task/{watching}/children");
        self.sandbox.shell(&format!("kill -CONT $(cat {children})"), &[]).set_up();
        self.running.finish()
    }
}

impl Opened {
    pub fn more_than_once(&self) -> Vec<(&str, usize)> {
        self.files.iter().filter(|(_, count)| **count > 1).map(|(file, count)| (file.as_str(), *count)).collect()
    }
}

fn opened_by_pinax(line: &str) -> Option<PathBuf> {
    let (who, told) = line.split_once('>')?;
    let (_, program) = who.split_once('<')?;
    let (_, result) = told.rsplit_once(" = ")?;
    let (_, file) = result.split_once('<')?;
    (program == "pinax").then(|| PathBuf::from(file.strip_suffix('>').unwrap_or(file)))
}

impl Sandbox {
    #[track_caller]
    pub fn opened_in_the_store(&self, args: &[&str], input: &str) -> Opened {
        let said = self.real().join("opened");
        let (to, pinax) = (said.display().to_string(), bin().display().to_string());
        let watch = ["-f", "-qq", "-y", "--decode-pids=comm", "--seccomp-bpf", "-e", "trace=open,openat,openat2", "-o"];
        let argv: Vec<&str> = watch.into_iter().chain([to.as_str(), &pinax]).chain(args.iter().copied()).collect();
        let run = self.runner("strace").input(input.as_bytes()).run(&argv);
        let told = fs::read_to_string(&said).set_up("what strace saw opened");
        fs::remove_file(&said).set_up("what strace saw, read");
        let store = fs::canonicalize(self.store()).set_up("the store resolved");
        let (mut files, mut in_order) = (BTreeMap::new(), Vec::new());
        for file in told.lines().filter_map(opened_by_pinax).filter(|file| !file.is_dir()) {
            if let Ok(rel) = file.strip_prefix(&store) {
                let rel = rel.to_str().set_up("a name in UTF-8").to_owned();
                *files.entry(rel.clone()).or_default() += 1;
                in_order.push(rel);
            }
        }
        Opened { run, files, in_order }
    }

    #[track_caller]
    pub fn started_by(&self, args: &[&str]) -> (Run, Vec<String>) {
        let said = self.real().join("started");
        let (to, pinax) = (said.display().to_string(), bin().display().to_string());
        let watch =
            ["-f", "-qq", "-s", "4096", "--decode-pids=comm", "-e", "trace=execve", "-e", "status=successful", "-o"];
        let argv: Vec<&str> = watch.into_iter().chain([to.as_str(), &pinax]).chain(args.iter().copied()).collect();
        let run = self.runner("strace").run(&argv);
        let told = fs::read_to_string(&said).set_up("what strace saw started");
        fs::remove_file(&said).set_up("what strace saw, read");
        let started = told.lines().filter_map(|line| line.split_once("<pinax> execve(")).map(|(_, it)| it.to_owned());
        (run, started.collect())
    }

    #[track_caller]
    pub fn kept_for_a_search(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let folder = self.store().join(".git/pinax");
        if !folder.exists() {
            return BTreeMap::new();
        }
        let files = fs::read_dir(folder).set_up("the folder of Pinax's own files");
        let files = files.map(|file| file.set_up("a file of it").path());
        let is_kept =
            |file: &PathBuf| file.file_name().is_some_and(|name| name.to_string_lossy().starts_with("find-v"));
        files.filter(is_kept).map(|file| (file.clone(), fs::read(&file).set_up("a file read"))).collect()
    }

    #[track_caller]
    pub fn keeps_no_words(&self, words: &[&str]) {
        for (file, bytes) in self.kept_for_a_search() {
            let kept = String::from_utf8_lossy(&bytes).into_owned();
            let left: Vec<_> = words.iter().filter(|word| kept.contains(**word)).collect();
            assert!(left.is_empty(), "{left:?} in clear in {}", file.display());
        }
    }

    #[track_caller]
    pub fn search_was_kept_by_another_version(&self) {
        let file = self.store().join(SEARCH_DATABASE);
        let mut bytes = fs::read(&file).set_up("the search's database");
        bytes[60..64].copy_from_slice(&[9, 9, 9, 9]);
        fs::write(&file, bytes).set_up("the version of another Pinax");
    }

    #[track_caller]
    pub fn stopped_as_it_opens(&self, file: &str, args: &[&str]) -> Stopped<'_> {
        let named = |store: &Path| store.join(file).display().to_string();
        let resolved = named(&fs::canonicalize(self.store()).set_up("the store resolved"));
        let (file, pinax) = (named(&self.store()), bin().display().to_string());
        let stop = ["-f", "-qq", "-e", "trace=open,openat", "-e", "inject=open,openat:signal=STOP:when=1"];
        let at = ["-P", &file, "-P", &resolved, &pinax];
        let mut running = self.runner("strace").start(&[&stop[..], &at, args].concat());
        running.until("stopped by SIGSTOP");
        Stopped { sandbox: self, running }
    }
}

pub fn is_as_git_ignores_or_filters(path: &str) -> bool {
    let named = Path::new(path).file_name();
    path == ".git/info/exclude" || named.is_some_and(|name| name == ".gitignore" || name == ".gitattributes")
}
