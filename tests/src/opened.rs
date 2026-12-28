use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{Run, Sandbox, SetUp, bin};

pub struct Opened {
    pub run: Run,
    pub files: BTreeMap<String, usize>,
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
        let mut files = BTreeMap::new();
        for file in told.lines().filter_map(opened_by_pinax).filter(|file| !file.is_dir()) {
            if let Ok(rel) = file.strip_prefix(&store) {
                *files.entry(rel.to_str().set_up("a name in UTF-8").to_owned()).or_default() += 1;
            }
        }
        Opened { run, files }
    }
}

pub fn is_as_git_ignores_or_filters(path: &str) -> bool {
    let named = Path::new(path).file_name();
    path == ".git/info/exclude" || named.is_some_and(|name| name == ".gitignore" || name == ".gitattributes")
}
