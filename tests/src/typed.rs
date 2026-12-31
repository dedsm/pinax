use std::path::{Path, PathBuf};

use crate::starting::Runs;
use crate::{Run, Sandbox, SetUp};

pub const PASSWORD: &str = "nine herons stole the plum jam";

pub const LOCKED_KEY: &str = ".git-crypt/password.age";

pub const OFFERED: &str = "Press Enter to take them, or type a password of your own: ";

pub const APART: &str = "The two are not the same.";

pub const NOT_IT: &str = "That is not the store's password.";

pub const AGAIN: &str = "Type it again: ";

pub const ASKED: &str = "The store's password: ";

pub const TAKEN: [(&str, &str); 1] = [(OFFERED, "")];

pub const OWN: [(&str, &str); 2] = [(OFFERED, PASSWORD), (AGAIN, PASSWORD)];

const AT_A_TERMINAL: &str = include_str!("typed.exp");

const TO_FILES: &str = "said=$1; warned=$2; shift 2; exec \"$@\" >\"$said\" 2>\"$warned\"";

pub struct Typed {
    pub run: Run,
    pub shown: String,
}

impl Typed {
    #[track_caller]
    pub fn ok(self) -> Typed {
        self.code(0)
    }

    #[track_caller]
    pub fn code(self, code: i32) -> Typed {
        let Run { code: ended, stdout, stderr } = &self.run;
        assert_eq!(
            *ended, code,
            "expected exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}\nthe terminal:\n{}",
            self.shown
        );
        self
    }

    #[track_caller]
    pub fn six_words(&self) -> String {
        let line = self.shown.lines().find_map(|line| line.strip_prefix("    "));
        line.unwrap_or_else(|| panic!("no words on the terminal:\n{}", self.shown)).to_owned()
    }
}

impl Sandbox {
    #[track_caller]
    pub fn typing(&self, args: &[&str], answers: &[(&str, &str)]) -> Typed {
        self.typing_in(&self.store(), args, answers)
    }

    #[track_caller]
    pub fn typing_in(&self, store: &Path, args: &[&str], answers: &[(&str, &str)]) -> Typed {
        let pinax = crate::bin();
        let program = [&[pinax.to_str().set_up("UTF-8")], args].concat();
        self.at_the_keyboard(store, &program, answers)
    }

    #[track_caller]
    pub fn at_the_keyboard(&self, store: &Path, program: &[&str], answers: &[(&str, &str)]) -> Typed {
        let folder = tempfile::tempdir_in(self.real()).set_up("a folder for what it said");
        let file = |name: &str| folder.path().join(name);
        let text = |path: PathBuf| path.to_str().set_up("UTF-8").to_owned();
        let (script, said, warned) = (text(file("typed.exp")), text(file("said")), text(file("warned")));
        std::fs::write(&script, AT_A_TERMINAL).set_up("what is typed");
        let count = answers.len().to_string();
        let mut args = vec![script.as_str(), count.as_str()];
        args.extend(answers.iter().flat_map(|(asked, typed)| [*asked, *typed]));
        args.extend(["sh", "-c", TO_FILES, "sh", said.as_str(), warned.as_str()]);
        args.extend(program);
        let ran = self.runner("expect").env(&[("PINAX_DIR", store.to_str().set_up("UTF-8"))]).run(&args);
        let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
        let run = Run { code: ran.code, stdout: read(&said), stderr: read(&warned) + &ran.stderr };
        let shown = ran.stdout.replace('\r', "");
        for (_, typed) in answers.iter().filter(|(_, typed)| !typed.is_empty()) {
            let is_seen = [&run.stdout, &run.stderr, &shown].iter().any(|said| said.contains(typed));
            assert!(!is_seen, "`{typed}` was typed, and is shown\n{run:?}\nthe terminal:\n{shown}");
        }
        Typed { run, shown }
    }

    #[track_caller]
    pub fn password_store(&self) {
        self.starting("with a password", Runs::Pinax, |s| s.build_password_store_at(&s.store()));
    }

    #[track_caller]
    pub fn password_clone(&self) {
        self.starting("locked with a password", Runs::Pinax, |s| {
            let origin = s.root().join("origin");
            s.build_password_store_at(&origin);
            s.pinax(&["clone", origin.to_str().set_up("UTF-8")]).set_up();
        });
    }

    #[track_caller]
    pub(crate) fn build_password_store_at(&self, dir: &Path) {
        self.typing_in(dir, &["init", dir.to_str().set_up("UTF-8"), "--password"], &OWN).ok();
        self.git_in(dir, &["config", "pinax.fixedClockCommits", "true"]).set_up();
        self.commit_all_at(dir, "store: 1 file");
    }
}
