use pinax_gate::push::MARK;
use pinax_kernel::refusal::Refusal;

use crate::ports::{Remote, RemoteError};

pub const HOOK_PUSH_VAR: &str = "PINAX_HOOK_PUSH";

pub const DEFER: &str = "defer";

pub const BATCH_SSH: &str = "ssh -oBatchMode=yes";

#[must_use]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushOwed(pub(crate) ());

impl PushOwed {
    pub fn is_due(self, hook_push: Option<&str>, remote: &dyn Remote) -> bool {
        is_due(hook_push, remote)
    }
}

pub fn is_due(hook_push: Option<&str>, remote: &dyn Remote) -> bool {
    pushes(hook_push) && remote.has_origin()
}

pub fn pushes(hook_push: Option<&str>) -> bool {
    hook_push != Some(DEFER)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pushed {
    Pushed,
    Failed(String),
    Skipped,
}

pub fn push(remote: &dyn Remote, say: &mut dyn FnMut(&str)) -> Pushed {
    if !remote.has_origin() {
        return Pushed::Skipped;
    }
    let Some(branch) = remote.branch() else {
        return Pushed::Skipped;
    };
    let pushed = match remote.push(&branch) {
        Ok(()) => return Pushed::Pushed,
        Err(e) => e,
    };
    if let Some(refused) = gate_refused(&pushed, say) {
        return Pushed::Failed(refused);
    }
    if !remote.is_clean() {
        say(&format!(
            "pinax: not pushed — the remote moved, and the store has other uncommitted changes (another session?). The \
             next commit made with a clean tree pushes it; `pinax health` shows it as unpushed meanwhile.{}",
            indented(&pushed)
        ));
        return Pushed::Failed("the remote moved and the store has uncommitted changes from elsewhere".into());
    }
    let pulled = match remote.rebase(&branch) {
        Ok(()) => {
            return match remote.push(&branch) {
                Ok(()) => {
                    say("pinax: remote had moved — rebased local commit(s) on top and pushed.");
                    Pushed::Pushed
                }
                Err(again) => match gate_refused(&again, say) {
                    Some(refused) => Pushed::Failed(refused),
                    None => {
                        say(&format!(
                            "pinax: rebased on the remote, but the push failed — push again later (never force).{}",
                            indented(&again)
                        ));
                        Pushed::Failed(first(&again))
                    }
                },
            };
        }
        Err(e) => e,
    };
    let conflicted = remote.conflicted();
    remote.abort();
    if !conflicted.is_empty() {
        let files = conflicted.join(", ");
        say(&format!(
            "pinax: not pushed — {files} changed here and on the remote, and git cannot merge encrypted files.\nThe \
             rebase was taken back (`git rebase --abort`), and your commit is kept here: say which pages, and leave it \
             to a person."
        ));
        return Pushed::Failed(format!("{files} changed here and on the remote"));
    }
    say(&format!(
        "pinax: not pushed — could not rebase on the remote (unreachable?); the commit is kept, and the next commit \
         pushes it (never force).{}",
        indented(&pulled)
    ));
    Pushed::Failed(first(&pulled))
}

pub fn push_looked_at(remote: &dyn Remote, look: Result<(), Refusal>, say: &mut dyn FnMut(&str)) -> Pushed {
    match look {
        Err(refusal) if remote.has_origin() => {
            let why = refusal.message().lines().next().unwrap_or_default().to_owned();
            say(&format!("pinax: not pushed — {why}"));
            Pushed::Failed(why)
        }
        _ => push(remote, say),
    }
}

fn gate_refused(e: &RemoteError, say: &mut dyn FnMut(&str)) -> Option<String> {
    let lines: Vec<&str> = e.stderr.lines().filter(|l| l.starts_with(MARK)).collect();
    let first = (*lines.first()?).to_owned();
    say(&lines.join("\n"));
    say("pinax: not pushed — the pre-push check refused it (above); fix what it names, then push");
    Some(first)
}

fn said(e: &RemoteError) -> &str {
    let stderr = e.stderr.trim();
    if stderr.is_empty() { e.detail.trim() } else { stderr }
}

fn first(e: &RemoteError) -> String {
    said(e).lines().next().map(str::trim).filter(|l| !l.is_empty()).unwrap_or("git push failed").to_owned()
}

fn indented(e: &RemoteError) -> String {
    said(e).lines().map(|l| format!("\n  {l}")).collect()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use pinax_kernel::refusal::RefusalCode;

    #[derive(Default)]
    struct Fake {
        origin: bool,
        branch: Option<String>,
        pushes: RefCell<Vec<Result<(), RemoteError>>>,
        clean: bool,
        rebase: Option<Result<(), RemoteError>>,
        conflicted: Vec<String>,
        calls: RefCell<Vec<&'static str>>,
    }

    impl Remote for Fake {
        fn has_origin(&self) -> bool {
            self.origin
        }
        fn branch(&self) -> Option<String> {
            self.branch.clone()
        }
        fn push(&self, _: &str) -> Result<(), RemoteError> {
            self.calls.borrow_mut().push("push");
            self.pushes.borrow_mut().remove(0)
        }
        fn is_clean(&self) -> bool {
            self.clean
        }
        fn rebase(&self, _: &str) -> Result<(), RemoteError> {
            self.calls.borrow_mut().push("rebase");
            self.rebase.clone().expect("a rebase")
        }
        fn conflicted(&self) -> Vec<String> {
            self.conflicted.clone()
        }
        fn abort(&self) {
            self.calls.borrow_mut().push("abort");
        }
        fn fetch(&self, _: &str, _: std::time::Duration) {
            self.calls.borrow_mut().push("fetch");
        }
        fn counts(&self, _: &str) -> Option<(u64, u64)> {
            None
        }
        fn fetched(&self) -> Option<i64> {
            None
        }
    }

    fn rejected(stderr: &str) -> Result<(), RemoteError> {
        Err(RemoteError { stderr: stderr.into(), detail: "git: exit 1".into() })
    }

    fn on_main(pushes: Vec<Result<(), RemoteError>>) -> Fake {
        Fake { origin: true, branch: Some("main".into()), pushes: RefCell::new(pushes), clean: true, ..Fake::default() }
    }

    fn run(remote: &Fake) -> (Pushed, Vec<String>) {
        let mut said = Vec::new();
        let pushed = push(remote, &mut |m| said.push(m.to_owned()));
        (pushed, said)
    }

    #[test]
    fn who_pushes() {
        assert!(pushes(None) && pushes(Some("now")));
        assert!(!pushes(Some("defer")));
    }

    #[test]
    fn nothing_to_push_to_is_skipped() {
        assert_eq!(run(&Fake::default()), (Pushed::Skipped, vec![]));
        let detached = Fake { origin: true, ..Fake::default() };
        assert_eq!(run(&detached), (Pushed::Skipped, vec![]));
    }

    #[test]
    fn a_moved_remote_is_rebased_over_and_pushed() {
        let remote = Fake { rebase: Some(Ok(())), ..on_main(vec![rejected("! [rejected]"), Ok(())]) };
        assert_eq!(
            run(&remote),
            (Pushed::Pushed, vec!["pinax: remote had moved — rebased local commit(s) on top and pushed.".to_owned()])
        );
        assert_eq!(*remote.calls.borrow(), ["push", "rebase", "push"]);
    }

    #[test]
    fn a_gate_refusal_is_never_rebased_on() {
        let remote = on_main(vec![rejected("pinax-gate: abc: a message\nerror: failed to push\npinax-gate: def: b\n")]);
        let (pushed, said) = run(&remote);
        assert_eq!(pushed, Pushed::Failed("pinax-gate: abc: a message".into()));
        assert_eq!(said[0], "pinax-gate: abc: a message\npinax-gate: def: b");
        assert_eq!(*remote.calls.borrow(), ["push"]);
    }

    #[test]
    fn a_tree_with_other_changes_is_left_unpushed() {
        let remote = Fake { clean: false, ..on_main(vec![rejected("! [rejected] main\nhint: fetch first")]) };
        let (pushed, said) = run(&remote);
        assert!(matches!(pushed, Pushed::Failed(_)));
        assert!(said[0].ends_with("meanwhile.\n  ! [rejected] main\n  hint: fetch first"), "{said:?}");
        assert_eq!(*remote.calls.borrow(), ["push"], "never rebased");
    }

    #[test]
    fn a_conflict_is_aborted_and_named() {
        let remote = Fake {
            rebase: Some(rejected("CONFLICT")),
            conflicted: vec!["projects/p.md".into()],
            ..on_main(vec![rejected("! [rejected]")])
        };
        let (pushed, said) = run(&remote);
        assert_eq!(pushed, Pushed::Failed("projects/p.md changed here and on the remote".into()));
        assert!(said[0].starts_with("pinax: not pushed — projects/p.md changed here and on the remote"), "{said:?}");
        assert_eq!(*remote.calls.borrow(), ["push", "rebase", "abort"]);
    }

    #[test]
    fn a_push_no_look_would_check_is_not_made_and_said_once_there_is_an_origin() {
        let missing = || Err(Refusal::new(RefusalCode::GateFailed, "no look: install it\nmore"));
        let mut said = Vec::new();
        let remote = on_main(vec![Ok(())]);
        let pushed = push_looked_at(&remote, missing(), &mut |line| said.push(line.to_owned()));
        assert_eq!((pushed, remote.calls.borrow().len()), (Pushed::Failed("no look: install it".into()), 0));
        assert_eq!(said, ["pinax: not pushed — no look: install it"]);
        assert_eq!(push_looked_at(&Fake::default(), missing(), &mut |_| panic!("said")), Pushed::Skipped);
        assert_eq!(push_looked_at(&remote, Ok(()), &mut |_| panic!("said")), Pushed::Pushed);
    }

    #[test]
    fn an_unreachable_remote_keeps_the_commit() {
        let unreachable = Err(RemoteError { stderr: String::new(), detail: "fatal: could not read".into() });
        let remote = Fake { rebase: Some(unreachable), ..on_main(vec![rejected("")]) };
        let (pushed, said) = run(&remote);
        assert_eq!(pushed, Pushed::Failed("fatal: could not read".into()));
        assert!(said[0].ends_with("(never force).\n  fatal: could not read"), "{said:?}");
        assert_eq!(*remote.calls.borrow(), ["push", "rebase", "abort"]);
    }
}
