use std::time::Duration;

use pinax_kernel::clock::Clock;

use crate::ports::Remote;

pub const FETCH_TIMEOUT_VAR: &str = "PINAX_FETCH_TIMEOUT";

pub const FETCH_TIMEOUT: Duration = Duration::from_secs(4);

pub fn fetch_timeout(value: Option<&str>) -> Duration {
    match value.map(|v| v.trim().parse::<i64>()) {
        Some(Ok(seconds)) => Duration::from_secs(u64::try_from(seconds).unwrap_or(0)),
        _ => FETCH_TIMEOUT,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteState {
    pub ahead: u64,
    pub behind: u64,
    pub tasks: u64,
    pub fetched_at: Option<String>,
}

pub fn state(remote: &dyn Remote, tasks: &str, clock: &dyn Clock, fetch: Option<Duration>) -> Option<RemoteState> {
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
    Some(RemoteState { ahead, behind, tasks: remote.unsent(tasks), fetched_at })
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
        fn unsent(&self, branch: &str) -> u64 {
            u64::from(branch == TASKS)
        }
        fn fetched(&self) -> Option<i64> {
            self.fetched
        }
    }

    const TASKS: &str = "tasks";

    fn clock() -> StoppedClock {
        StoppedClock::on("2026-12-09", 9)
    }

    fn on_main() -> Fake {
        Fake { origin: true, branch: Some("main".into()), counts: Some((2, 1)), ..Fake::default() }
    }

    #[test]
    fn no_origin_no_branch_or_no_remote_branch_is_no_state() {
        assert_eq!(state(&Fake::default(), TASKS, &clock(), None), None);
        assert_eq!(state(&Fake { origin: true, ..Fake::default() }, TASKS, &clock(), None), None);
        assert_eq!(state(&Fake { counts: None, ..on_main() }, TASKS, &clock(), None), None);
    }

    #[test]
    fn the_counts_and_when_it_fetched_in_local_time() {
        let remote = Fake { fetched: Some(1_796_774_400 + 13 * 3600 + 5 * 60 + 6), ..on_main() };
        let got = state(&remote, TASKS, &clock(), None).expect("a state");
        assert_eq!(
            got,
            RemoteState { ahead: 2, behind: 1, tasks: 1, fetched_at: Some("2026-12-09T13:05:06+00:00".into()) }
        );
        assert!(remote.fetches.borrow().is_empty());
        assert_eq!(state(&on_main(), TASKS, &clock(), None).expect("a state").fetched_at, None);
    }

    #[test]
    fn a_fetch_runs_on_the_branch_within_its_bound_when_asked() {
        let remote = on_main();
        state(&remote, TASKS, &clock(), Some(Duration::from_secs(4)));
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
