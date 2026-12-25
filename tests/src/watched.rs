use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::{Sandbox, SetUp};

const PUSH_WAIT: Duration = Duration::from_secs(30);

pub struct WatchedGit {
    pub program: String,
    parents: PathBuf,
    pushed: Receiver<()>,
}

impl Sandbox {
    #[track_caller]
    pub fn watched_git(&self) -> WatchedGit {
        let (program, parents, pushed) =
            (self.root().join("git-watched"), self.root().join("git-parents"), self.root().join("git-pushed"));
        self.shell(&format!("mkfifo '{}'", pushed.display()), &[]).set_up();
        let script = format!(
            "#!/bin/sh\necho \"$PPID\" >>'{}'\ncase \" $* \" in *' push '*) git \"$@\"; code=$?; echo pushed >'{}'; exit \
             \"$code\" ;; esac\nexec git \"$@\"\n",
            parents.display(),
            pushed.display()
        );
        fs::write(&program, script).set_up("a git that is watched");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).set_up("its mode");
        let held = fs::File::options().read(true).write(true).open(&pushed).set_up("where a push says it ended");
        let (says, hears) = channel();
        std::thread::spawn(move || {
            let mut lines = BufReader::new(held).lines();
            while lines.next().is_some_and(|line| line.is_ok()) && says.send(()).is_ok() {}
        });
        WatchedGit { program: program.display().to_string(), parents, pushed: hears }
    }
}

impl WatchedGit {
    #[track_caller]
    pub fn has_pushed(&self) {
        assert!(self.pushed.recv_timeout(PUSH_WAIT).is_ok(), "no push ended in {PUSH_WAIT:?}");
    }

    pub fn programs_that_ran_git(&self) -> usize {
        let said = fs::read_to_string(&self.parents).unwrap_or_default();
        let _ = fs::remove_file(&self.parents);
        said.lines().collect::<BTreeSet<_>>().len()
    }
}
