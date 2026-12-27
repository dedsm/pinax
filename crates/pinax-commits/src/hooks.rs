use std::fmt;
use std::path::{Path, PathBuf};

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{HookFile, HooksDir};

pub const VERSION: u32 = 2;

pub const MODE: u32 = 0o755;

pub const BY_HAND: &str = "pinax: a commit is made with `pinax commit <paths>`, never with `git commit`";

const MARK: &str = "# pinax-hook ";

const OLDER: [&str; 2] = ["commit-msg", "post-commit"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    PreCommit,
    PrePush,
}

impl Hook {
    pub const ALL: [Hook; 2] = [Hook::PreCommit, Hook::PrePush];

    pub fn name(self) -> &'static str {
        match self {
            Hook::PreCommit => "pre-commit",
            Hook::PrePush => "pre-push",
        }
    }

    pub fn marker(self) -> String {
        format!("{MARK}{} v{VERSION}", self.name())
    }

    pub fn shim(self, program: &str) -> String {
        let does = match self {
            Hook::PreCommit => format!("printf '%s\\n' '{BY_HAND}' >&2\nexit 1"),
            Hook::PrePush => {
                let program = shlex::try_quote(program).map_or_else(|_| program.to_owned(), |q| q.into_owned());
                format!("exec {program} hook {} \"$@\"", self.name())
            }
        };
        format!("#!/bin/sh\n{}\n{does}\n", self.marker())
    }

    fn wrong(self, text: &str, dir: &dyn HooksDir) -> Vec<String> {
        match self {
            Hook::PreCommit if text == self.shim("") => Vec::new(),
            Hook::PreCommit => vec![format!("{self}: not the hook pinax writes")],
            Hook::PrePush => match target(text) {
                None => vec![format!("{self}: no `exec … hook {self}` line")],
                Some(words) => {
                    let gone = words.iter().filter(|word| !dir.exists(word));
                    gone.map(|word| format!("{self}: {word} does not exist")).collect()
                }
            },
        }
    }
}

impl fmt::Display for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

pub fn runs(name: &str) -> Result<(), Refusal> {
    if name == Hook::PrePush.name() {
        return Ok(());
    }
    Err(Refusal::new(RefusalCode::BadValue, format!("unknown hook '{name}' (hooks: {})", Hook::PrePush)))
}

pub fn installed(location: &Path) -> String {
    format!("installed {} in {}", Hook::ALL.map(Hook::name).join(", "), location.display())
}

pub fn target(text: &str) -> Option<Vec<String>> {
    let line = text.lines().find_map(|l| l.strip_prefix("exec "))?;
    let words = shlex::split(line)?;
    let at = words.iter().position(|w| w == "hook")?;
    Some(words[..at].to_vec())
}

fn is_ours(dir: &dyn HooksDir, name: &str) -> bool {
    match dir.read(name) {
        HookFile::Present { text: Some(text), .. } => text.lines().take(3).any(|line| line.starts_with(MARK)),
        _ => false,
    }
}

pub fn written(dir: &dyn HooksDir) -> Vec<PathBuf> {
    let names = Hook::ALL.map(Hook::name).into_iter().chain(OLDER);
    names.filter(|name| is_ours(dir, name)).map(|name| dir.location().join(name)).collect()
}

fn older(dir: &dyn HooksDir) -> impl Iterator<Item = &'static str> {
    OLDER.into_iter().filter(|name| is_ours(dir, name))
}

pub fn problems(dir: &dyn HooksDir) -> Vec<String> {
    let mut problems = Vec::new();
    for hook in Hook::ALL {
        let (executable, text) = match dir.read(hook.name()) {
            HookFile::Missing => {
                problems.push(format!("{hook}: missing"));
                continue;
            }
            HookFile::Present { executable, text } => (executable, text),
        };
        if !executable {
            problems.push(format!("{hook}: not executable"));
        }
        match text {
            None => problems.push(format!("{hook}: unreadable")),
            Some(text) if !text.lines().take(3).any(|line| line == hook.marker()) => {
                problems.push(format!("{hook}: no `{}` marker", hook.marker()));
            }
            Some(text) => problems.extend(hook.wrong(&text, dir)),
        }
    }
    problems
        .extend(older(dir).map(|name| format!("{name}: an older pinax wrote it, and no such hook is run any more")));
    let location = dir.location();
    match dir.git_runs_from() {
        Err(why) => problems.push(format!(
            "git cannot say where it runs hooks from: {}",
            if why.is_empty() { "no answer" } else { why.as_str() }
        )),
        Ok(actual) if actual != location => problems.push(format!(
            "git runs hooks from {}, not {} — core.hooksPath is set elsewhere (`pinax hooks --install` pins it for \
             this store)",
            actual.display(),
            location.display()
        )),
        Ok(_) => {}
    }
    problems
}

pub fn install(dir: &dyn HooksDir, program: &str) -> Result<(), Refusal> {
    for hook in Hook::ALL {
        dir.write(hook.name(), &hook.shim(program), MODE).map_err(|why| {
            Refusal::new(
                RefusalCode::BadValue,
                format!("cannot write the {hook} hook in {}: {why}", dir.location().display()),
            )
        })?;
    }
    for name in older(dir) {
        dir.remove(name)
            .map_err(|why| Refusal::new(RefusalCode::BadValue, format!("cannot remove the {name} hook: {why}")))?;
    }
    dir.pin()
        .map_err(|why| Refusal::new(RefusalCode::BadValue, format!("could not pin core.hooksPath:\n{}", why.trim())))
}

pub fn require(dir: &dyn HooksDir) -> Result<(), Refusal> {
    let problems = problems(dir);
    if problems.is_empty() {
        return Ok(());
    }
    Err(Refusal::new(
        RefusalCode::GateFailed,
        format!("commit gate not installed: run `pinax hooks --install`\n  {}", problems.join("\n  ")),
    ))
}

pub const NOT_INSTALLED: &str = "pinax hooks: commit gate not installed — `pinax hooks --install`:";

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Default)]
    struct Dir {
        files: RefCell<BTreeMap<String, (Option<String>, bool)>>,
        existing: Vec<String>,
        runs_from: Option<PathBuf>,
        pinned: RefCell<bool>,
    }

    impl HooksDir for Dir {
        fn location(&self) -> PathBuf {
            PathBuf::from("/s/.git/hooks")
        }
        fn read(&self, name: &str) -> HookFile {
            match self.files.borrow().get(name) {
                None => HookFile::Missing,
                Some((text, executable)) => HookFile::Present { executable: *executable, text: text.clone() },
            }
        }
        fn exists(&self, path: &str) -> bool {
            self.existing.iter().any(|e| e == path)
        }
        fn git_runs_from(&self) -> Result<PathBuf, String> {
            self.runs_from.clone().ok_or_else(String::new)
        }
        fn write(&self, name: &str, text: &str, mode: u32) -> Result<(), String> {
            self.files.borrow_mut().insert(name.to_owned(), (Some(text.to_owned()), mode & 0o111 != 0));
            Ok(())
        }
        fn remove(&self, name: &str) -> Result<(), String> {
            self.files.borrow_mut().remove(name);
            Ok(())
        }
        fn pin(&self) -> Result<(), String> {
            *self.pinned.borrow_mut() = true;
            Ok(())
        }
    }

    #[test]
    fn the_shim_of_each_hook() {
        assert_eq!(
            Hook::PrePush.shim("/nix/store/x-pinax/bin/pinax"),
            "#!/bin/sh\n# pinax-hook pre-push v2\nexec /nix/store/x-pinax/bin/pinax hook pre-push \"$@\"\n"
        );
        assert_eq!(
            Hook::PreCommit.shim("/bin/pinax"),
            "#!/bin/sh\n# pinax-hook pre-commit v2\nprintf '%s\\n' 'pinax: a commit is made with `pinax commit \
             <paths>`, never with `git commit`' >&2\nexit 1\n"
        );
        let quoted = Hook::PrePush.shim("/tmp/a b/pinax");
        assert_eq!(target(&quoted), Some(vec!["/tmp/a b/pinax".to_owned()]), "{quoted}");
        assert_eq!(target("#!/bin/sh\necho hi\n"), None, "a script that is no shim has no target");
        assert_eq!(target("exec 'unclosed hook x\n"), None);
        assert_eq!(runs("pre-push"), Ok(()));
        assert_eq!(
            runs("post-commit").map_err(|r| r.to_string()),
            Err("unknown hook 'post-commit' (hooks: pre-push)".to_owned())
        );
    }

    #[test]
    fn install_then_check_finds_nothing() {
        let dir = Dir {
            existing: vec!["/bin/pinax".into()],
            runs_from: Some(PathBuf::from("/s/.git/hooks")),
            ..Dir::default()
        };
        let theirs = |text: &str| (Some(text.to_owned()), true);
        dir.files.borrow_mut().insert("post-commit".into(), theirs("#!/bin/sh\n# pinax-hook post-commit v1\n"));
        dir.files.borrow_mut().insert("commit-msg".into(), theirs("#!/bin/sh\necho mine\n"));
        assert_eq!(problems(&dir).len(), 3, "every hook missing, and one an older pinax wrote");
        install(&dir, "/bin/pinax").expect("installed");
        assert!(*dir.pinned.borrow());
        assert_eq!(problems(&dir), Vec::<String>::new());
        assert!(dir.files.borrow().contains_key("commit-msg"), "the person's own hook stays");
    }

    #[test]
    fn a_hook_that_is_neither_executable_nor_readable_says_both() {
        let dir = Dir {
            existing: vec!["/bin/pinax".into()],
            runs_from: Some(PathBuf::from("/s/.git/hooks")),
            ..Dir::default()
        };
        install(&dir, "/bin/pinax").expect("installed");
        dir.files.borrow_mut().insert("pre-push".into(), (None, false));
        assert_eq!(problems(&dir), ["pre-push: not executable", "pre-push: unreadable"]);
    }

    #[test]
    fn git_that_cannot_answer_and_git_looking_elsewhere_are_problems() {
        let dir = Dir { existing: vec!["/bin/pinax".into()], ..Dir::default() };
        install(&dir, "/bin/pinax").expect("installed");
        assert_eq!(problems(&dir), ["git cannot say where it runs hooks from: no answer"]);
        let dir = Dir { runs_from: Some(PathBuf::from("/elsewhere")), ..dir };
        assert_eq!(
            problems(&dir),
            ["git runs hooks from /elsewhere, not /s/.git/hooks — core.hooksPath is set elsewhere (`pinax hooks \
              --install` pins it for this store)"]
        );
    }
}
