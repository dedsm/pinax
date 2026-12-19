//! The push after a commit (brain.py 12593–12714: `_hook_post_commit` and `_post_commit_push`).
//!
//! A commit is also a backup and a multi-machine sync: the post-commit hook pushes the store's branch to `origin`.
//! When the remote has moved (another machine pushed first) it reconciles: it rebases the store's commits on top and
//! pushes again. Rebasing needs a clean tree, and uncommitted changes are usually another session's work in progress:
//! they are never stashed or touched, and the commit waits for a later push. A rebase that stops on a conflict (git
//! cannot merge ciphertext) is aborted, the store left as committed. A push the pre-push gate refuses is never taken
//! for a moved remote, so nothing is rebased on it. It never forces, and its outcome never fails the commit, which has
//! already happened.
//!
//! Two variables decide whether it pushes at all, which the composition root reads: PINAX_AUTOPUSH, set (to `1`) for
//! every git the push runs, stops the hooks git runs for the commits a rebase replays; PINAX_HOOK_PUSH=defer leaves
//! the push to a writer that pushes itself afterwards, to report the result.

use pinax_gate::push::MARK;

use crate::ports::{Remote, RemoteError};

/// The variable that stops the hook's push: set for the git runs the push makes, so a replayed commit's hook pushes
/// nothing (brain's BRAIN_AUTOPUSH).
pub const AUTOPUSH_VAR: &str = "PINAX_AUTOPUSH";

/// The variable a writer sets to `defer` to push after the commit itself (brain's BRAIN_HOOK_PUSH).
pub const HOOK_PUSH_VAR: &str = "PINAX_HOOK_PUSH";

/// The value of PINAX_HOOK_PUSH that defers the push.
pub const DEFER: &str = "defer";

/// The ssh command a push and a rebase run unless GIT_SSH_COMMAND names one: no prompt can hold a hook up.
pub const BATCH_SSH: &str = "ssh -oBatchMode=yes";

/// Whether the hook pushes: not inside the push's own git runs (PINAX_AUTOPUSH set and not empty), and not when a
/// writer deferred it (PINAX_HOOK_PUSH=defer). `autopush` and `hook_push` are the variables' values.
pub fn pushes(autopush: Option<&str>, hook_push: Option<&str>) -> bool {
    autopush.is_none_or(str::is_empty) && hook_push != Some(DEFER)
}

/// Whether the hook runs at all: PINAX_AUTOPUSH set and not empty stops it, warm included.
pub fn runs(autopush: Option<&str>) -> bool {
    autopush.is_none_or(str::is_empty)
}

/// What the push came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pushed {
    /// The branch is on the remote.
    Pushed,
    /// It is not: the first line of what went wrong.
    Failed(String),
    /// Nothing to push to: no `origin`, or a detached HEAD.
    Skipped,
}

/// Pushes the store's branch to `origin` through `remote`; `say` receives each message the hook shows.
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
    // Rejected: the remote likely moved.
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
    // git cannot merge ciphertext: a file both machines changed stops the rebase.
    let conflicted = remote.conflicted();
    remote.abort();
    if !conflicted.is_empty() {
        let files = conflicted.join(", ");
        say(&format!(
            "pinax: not pushed — {files} changed here and on the remote, and git cannot merge encrypted files.\nFollow \
             \"Two machines changed the same file\" in the manual (.agents/rules/encryption.md), then push."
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

/// The pre-push gate's refusal lines, shown with what to do when there are any; the first of them. A refusal is
/// never mistaken for a moved remote.
fn gate_refused(e: &RemoteError, say: &mut dyn FnMut(&str)) -> Option<String> {
    let lines: Vec<&str> = e.stderr.lines().filter(|l| l.starts_with(MARK)).collect();
    let first = (*lines.first()?).to_owned();
    say(&lines.join("\n"));
    say("pinax: not pushed — the pre-push check refused it (above); fix what it names, then push");
    Some(first)
}

/// What git said, or its one-line account.
fn said(e: &RemoteError) -> &str {
    let stderr = e.stderr.trim();
    if stderr.is_empty() { e.detail.trim() } else { stderr }
}

/// The first line of what git said, or `git push failed`.
fn first(e: &RemoteError) -> String {
    said(e).lines().next().map(str::trim).filter(|l| !l.is_empty()).unwrap_or("git push failed").to_owned()
}

/// What git said, each line indented two spaces on a line of its own after a newline; nothing when it said nothing.
fn indented(e: &RemoteError) -> String {
    said(e).lines().map(|l| format!("\n  {l}")).collect()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A remote in memory: each push's and the rebase's outcome in turn, and what the store holds.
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
        assert!(pushes(None, None));
        assert!(pushes(Some(""), Some("now")));
        assert!(!pushes(Some("1"), None));
        assert!(!pushes(None, Some("defer")));
        assert!(runs(None) && runs(Some("")) && !runs(Some("1")));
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
    fn an_unreachable_remote_keeps_the_commit() {
        let unreachable = Err(RemoteError { stderr: String::new(), detail: "fatal: could not read".into() });
        let remote = Fake { rebase: Some(unreachable), ..on_main(vec![rejected("")]) };
        let (pushed, said) = run(&remote);
        assert_eq!(pushed, Pushed::Failed("fatal: could not read".into()));
        assert!(said[0].ends_with("(never force).\n  fatal: could not read"), "{said:?}");
        assert_eq!(*remote.calls.borrow(), ["push", "rebase", "abort"]);
    }
}
