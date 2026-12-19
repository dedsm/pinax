//! The remote's state, as the briefings read it (brain.py 8495–8513 `_fetched_at` and `_remote_source`, 9534–9572
//! `_remote_state`): how far the store's branch is ahead of `origin` and behind it, after a fetch when the reader asks
//! for one, and when the store last fetched. It never fails: a store with no `origin`, a detached HEAD, a branch the
//! remote does not have, a fetch that fails or runs past PINAX_FETCH_TIMEOUT all leave the state the last fetch left,
//! or none, since a briefing must never fail on an offline laptop.
//!
//! The ahead and behind counts come from one `git rev-list --left-right --count`. The fetch head is found through git,
//! so a store that is a linked worktree knows when it fetched: brain reads `.git/FETCH_HEAD` and so takes a linked
//! worktree's remote for never fetched (David, 2026-12-19).

use std::time::Duration;

use pinax_kernel::clock::Clock;

use crate::ports::Remote;

/// The variable that bounds the fetch, in whole seconds (brain's BRAIN_FETCH_TIMEOUT).
pub const FETCH_TIMEOUT_VAR: &str = "PINAX_FETCH_TIMEOUT";

/// The fetch's bound when PINAX_FETCH_TIMEOUT is unset or not a whole number of seconds.
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(4);

/// The fetch's bound PINAX_FETCH_TIMEOUT's `value` gives: its whole seconds (a negative number, none), else the
/// default.
pub fn fetch_timeout(value: Option<&str>) -> Duration {
    match value.map(|v| v.trim().parse::<i64>()) {
        Some(Ok(seconds)) => Duration::from_secs(u64::try_from(seconds).unwrap_or(0)),
        _ => FETCH_TIMEOUT,
    }
}

/// How the store's branch stands against `origin`'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteState {
    pub ahead: u64,
    pub behind: u64,
    /// When the store last fetched: the local time to the second with its offset (`isoformat(timespec="seconds")`),
    /// none when it never has.
    pub fetched_at: Option<String>,
}

/// The state of the store's branch against `origin` through `remote`, after a fetch bounded by `fetch` when it is
/// given; none with no `origin`, a detached HEAD, or no `origin/<branch>`. When it last fetched is read in `clock`'s
/// time zone.
pub fn state(remote: &dyn Remote, clock: &dyn Clock, fetch: Option<Duration>) -> Option<RemoteState> {
    if !remote.has_origin() {
        return None;
    }
    let branch = remote.branch()?;
    if let Some(limit) = fetch {
        remote.fetch(&branch, limit);
    }
    let (ahead, behind) = remote.counts(&branch)?;
    let fetched_at =
        remote.fetched().and_then(|seconds| clock.local_of(seconds)).map(|at| format!("{at}{}", clock.utc_offset(at)));
    Some(RemoteState { ahead, behind, fetched_at })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use pinax_kernel::clock::StoppedClock;

    use super::*;
    use crate::ports::RemoteError;

    #[derive(Default)]
    struct Fake {
        origin: bool,
        branch: Option<String>,
        counts: Option<(u64, u64)>,
        fetched: Option<i64>,
        fetches: RefCell<Vec<(String, Duration)>>,
    }

    impl Remote for Fake {
        fn has_origin(&self) -> bool {
            self.origin
        }
        fn branch(&self) -> Option<String> {
            self.branch.clone()
        }
        fn push(&self, _: &str) -> Result<(), RemoteError> {
            unreachable!("the state never pushes")
        }
        fn is_clean(&self) -> bool {
            true
        }
        fn rebase(&self, _: &str) -> Result<(), RemoteError> {
            unreachable!("the state never rebases")
        }
        fn conflicted(&self) -> Vec<String> {
            Vec::new()
        }
        fn abort(&self) {}
        fn fetch(&self, branch: &str, limit: Duration) {
            self.fetches.borrow_mut().push((branch.to_owned(), limit));
        }
        fn counts(&self, _: &str) -> Option<(u64, u64)> {
            self.counts
        }
        fn fetched(&self) -> Option<i64> {
            self.fetched
        }
    }

    /// The clock the tests read: 2026-12-09, 09:00 UTC.
    fn clock() -> StoppedClock {
        StoppedClock::on("2026-12-09", 9)
    }

    fn on_main() -> Fake {
        Fake { origin: true, branch: Some("main".into()), counts: Some((2, 1)), ..Fake::default() }
    }

    #[test]
    fn no_origin_no_branch_or_no_remote_branch_is_no_state() {
        assert_eq!(state(&Fake::default(), &clock(), None), None);
        assert_eq!(state(&Fake { origin: true, ..Fake::default() }, &clock(), None), None);
        assert_eq!(state(&Fake { counts: None, ..on_main() }, &clock(), None), None);
    }

    #[test]
    fn the_counts_and_when_it_fetched_in_local_time() {
        let remote = Fake { fetched: Some(1_796_774_400 + 13 * 3600 + 5 * 60 + 6), ..on_main() };
        let got = state(&remote, &clock(), None).expect("a state");
        assert_eq!(got, RemoteState { ahead: 2, behind: 1, fetched_at: Some("2026-12-09T13:05:06+00:00".into()) });
        assert!(remote.fetches.borrow().is_empty());
        assert_eq!(state(&on_main(), &clock(), None).expect("a state").fetched_at, None);
    }

    #[test]
    fn a_fetch_runs_on_the_branch_within_its_bound_when_asked() {
        let remote = on_main();
        state(&remote, &clock(), Some(Duration::from_secs(4)));
        assert_eq!(*remote.fetches.borrow(), [("main".to_owned(), Duration::from_secs(4))]);
    }

    #[test]
    fn the_timeout_is_whole_seconds_else_four() {
        assert_eq!(fetch_timeout(None), Duration::from_secs(4));
        assert_eq!(fetch_timeout(Some("1")), Duration::from_secs(1));
        assert_eq!(fetch_timeout(Some("soon")), Duration::from_secs(4));
        assert_eq!(fetch_timeout(Some("1.5")), Duration::from_secs(4));
        assert_eq!(fetch_timeout(Some("-1")), Duration::ZERO);
    }
}
