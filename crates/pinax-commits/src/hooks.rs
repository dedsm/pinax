//! The hook protocol (brain.py 12417–12557 and 12717–12729: `_hook_marker`, `_hook_shim`, `_shim_target`,
//! `_hooks_problems`, `_install_hooks`, `cmd_hooks`, `HOOKS`, `cmd_hook`).
//!
//! `pinax hooks --install` writes a three-line shim per hook into the store's hooks directory and pins the store's own
//! `core.hooksPath` to it: a global one would otherwise divert git to another directory and silently drop the gate.
//! The shim only names this binary; the logic is `pinax hook <name>`, so a fix ships with the binary and nothing else
//! holds a copy. The check says whether git will in fact run them: each file there, executable, marked, naming a
//! program that exists, and git running hooks from that directory. A shim another tool wrote (brain's, whose marker
//! is `# brain-hook <name> v1`) is no shim of Pinax's, and `--install` replaces it.

use std::fmt;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{HookFile, HooksDir};

/// The shims' version, in their marker.
pub const VERSION: u32 = 1;

/// A shim's mode: executable by everyone, written by its owner.
pub const MODE: u32 = 0o755;

/// The hooks Pinax installs, each a shim running `pinax hook <name>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    /// Regenerates the generated files from the staged tree, then runs the commit gate.
    PreCommit,
    /// G6 on the message git is about to record.
    CommitMsg,
    /// P1 on what git is about to push.
    PrePush,
    /// The push after a commit, then the activity warm.
    PostCommit,
}

impl Hook {
    /// Every hook, in the order Pinax names them.
    pub const ALL: [Hook; 4] = [Hook::PreCommit, Hook::CommitMsg, Hook::PrePush, Hook::PostCommit];

    /// git's name for it.
    pub fn name(self) -> &'static str {
        match self {
            Hook::PreCommit => "pre-commit",
            Hook::CommitMsg => "commit-msg",
            Hook::PrePush => "pre-push",
            Hook::PostCommit => "post-commit",
        }
    }

    /// The hook `name` names: `pinax: unknown hook '<name>' (hooks: …)` when none does.
    pub fn parse(name: &str) -> Result<Hook, Refusal> {
        Hook::ALL
            .into_iter()
            .find(|h| h.name() == name)
            .ok_or_else(|| Refusal::new(RefusalCode::BadValue, format!("unknown hook '{name}' (hooks: {})", names())))
    }

    /// The line that marks its shim: `# pinax-hook <name> v<VERSION>`.
    pub fn marker(self) -> String {
        format!("# pinax-hook {} v{VERSION}", self.name())
    }

    /// Its shim: the marker, and the line that runs `program`'s `hook <name>` with git's arguments, `program`
    /// quoted for a POSIX shell.
    pub fn shim(self, program: &str) -> String {
        let program = shlex::try_quote(program).map_or_else(|_| program.to_owned(), |q| q.into_owned());
        format!("#!/bin/sh\n{}\nexec {program} hook {} \"$@\"\n", self.marker(), self.name())
    }
}

impl fmt::Display for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Every hook's name, `, `-joined.
pub fn names() -> String {
    Hook::ALL.map(Hook::name).join(", ")
}

/// The words a shim runs before `hook` (the binary's own command), or none when it has no `exec … hook …` line.
pub fn target(text: &str) -> Option<Vec<String>> {
    let line = text.lines().find_map(|l| l.strip_prefix("exec "))?;
    let words = shlex::split(line)?;
    let at = words.iter().position(|w| w == "hook")?;
    Some(words[..at].to_vec())
}

/// Why git would not run the store's hooks, in order; empty when it would. Nothing is repaired.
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
        let Some(text) = text else {
            problems.push(format!("{hook}: unreadable"));
            continue;
        };
        if !text.lines().take(3).any(|l| l == hook.marker()) {
            problems.push(format!("{hook}: no `{}` marker", hook.marker()));
            continue;
        }
        match target(&text) {
            None => problems.push(format!("{hook}: no `exec … hook {hook}` line")),
            Some(words) => {
                problems.extend(words.iter().filter(|w| !dir.exists(w)).map(|w| format!("{hook}: {w} does not exist")))
            }
        }
    }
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

/// Writes each hook's shim, running `program`, where its file differs, makes each executable, and pins the store's
/// `core.hooksPath` to the hooks directory.
pub fn install(dir: &dyn HooksDir, program: &str) -> Result<(), Refusal> {
    for hook in Hook::ALL {
        dir.write(hook.name(), &hook.shim(program), MODE).map_err(|why| {
            Refusal::new(
                RefusalCode::BadValue,
                format!("cannot write the {hook} hook in {}: {why}", dir.location().display()),
            )
        })?;
    }
    dir.pin()
        .map_err(|why| Refusal::new(RefusalCode::BadValue, format!("could not pin core.hooksPath:\n{}", why.trim())))
}

/// Refuses a commit when git would not run the store's hooks: the commit would skip its gate (brain's
/// `_require_hooks`). The refusal names the remedy, then each problem on a line of its own.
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

/// The first line `pinax hooks` says when the check fails, before each problem.
pub const NOT_INSTALLED: &str = "pinax hooks: commit gate not installed — `pinax hooks --install`:";

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::*;

    /// A hooks directory in memory: its files (text, none when unreadable; executable), the words that exist, and
    /// where git runs hooks from.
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
        fn pin(&self) -> Result<(), String> {
            *self.pinned.borrow_mut() = true;
            Ok(())
        }
    }

    #[test]
    fn the_shim_of_each_hook() {
        assert_eq!(names(), "pre-commit, commit-msg, pre-push, post-commit");
        assert_eq!(
            Hook::PreCommit.shim("/nix/store/x-pinax/bin/pinax"),
            "#!/bin/sh\n# pinax-hook pre-commit v1\nexec /nix/store/x-pinax/bin/pinax hook pre-commit \"$@\"\n"
        );
        let quoted = Hook::PostCommit.shim("/tmp/a b/pinax");
        assert!(quoted.contains("exec '/tmp/a b/pinax' hook post-commit"), "{quoted}");
        assert_eq!(target(&quoted), Some(vec!["/tmp/a b/pinax".to_owned()]));
        assert_eq!(target("#!/bin/sh\necho hi\n"), None, "a script that is no shim has no target");
        assert_eq!(target("exec 'unclosed hook x\n"), None);
        assert_eq!(
            Hook::parse("post-merge").map_err(|r| r.to_string()),
            Err("unknown hook 'post-merge' (hooks: pre-commit, commit-msg, pre-push, post-commit)".to_owned())
        );
    }

    #[test]
    fn install_then_check_finds_nothing() {
        let dir = Dir {
            existing: vec!["/bin/pinax".into()],
            runs_from: Some(PathBuf::from("/s/.git/hooks")),
            ..Dir::default()
        };
        assert_eq!(problems(&dir).len(), 4, "every hook missing");
        install(&dir, "/bin/pinax").expect("installed");
        assert!(*dir.pinned.borrow());
        assert_eq!(problems(&dir), Vec::<String>::new());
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
