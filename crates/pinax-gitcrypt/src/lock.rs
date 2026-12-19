//! The unlock lock: `pinax/unlock.lock` in a checkout's git directory, an advisory lock on the whole file (std's
//! `File::lock`, flock on Unix, the lock brain took), held alone by a command that unlocks and shared by one that
//! waits for an unlock to finish. Its waits poll the non-blocking lock until a deadline: std offers no lock with a
//! timeout, and no crate is worth adding for the loop (D-003).

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use pinax_encryption::ports::{Busy, Held};

/// The lock file, under a checkout's git directory.
pub(crate) fn path(dir: &Path) -> PathBuf {
    dir.join("pinax").join("unlock.lock")
}

/// How often a wait tries the lock again.
const POLL: Duration = Duration::from_millis(50);

/// Which way the lock is taken.
#[derive(Clone, Copy)]
enum Mode {
    Alone,
    Shared,
}

fn try_take(file: &File, mode: Mode) -> Result<bool, ()> {
    let taken = match mode {
        Mode::Alone => file.try_lock(),
        Mode::Shared => file.try_lock_shared(),
    };
    match taken {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(_)) => Err(()),
    }
}

/// Takes `mode` on `file`, waiting at most `wait`.
fn take_within(file: &File, mode: Mode, wait: Duration) -> Result<(), Busy> {
    let deadline = Instant::now() + wait;
    loop {
        match try_take(file, mode) {
            Ok(true) | Err(()) => return Ok(()),
            Ok(false) if Instant::now() >= deadline => return Err(Busy),
            Ok(false) => sleep(POLL),
        }
    }
}

/// The lock in `dir`, held alone (see the GitCrypt port's `lock`).
pub(crate) fn lock(dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
    let path = path(dir);
    let opened = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| OpenOptions::new().create(true).append(true).open(&path));
    // No lock file to be had: the unlock refuses on its own terms, if it must.
    let Ok(file) = opened else {
        return Ok(Held::new(false, None));
    };
    match try_take(&file, Mode::Alone) {
        Ok(true) | Err(()) => Ok(Held::new(false, Some(Box::new(file)))),
        Ok(false) => {
            on_wait();
            take_within(&file, Mode::Alone, wait)?;
            Ok(Held::new(true, Some(Box::new(file))))
        }
    }
}

/// Returns once nobody holds the lock in `dir` alone (see the GitCrypt port's `await_free`).
pub(crate) fn await_free(
    dir: &Path,
    wait: Duration,
    busy: &mut dyn FnMut() -> bool,
    on_wait: &mut dyn FnMut(),
) -> Result<(), Busy> {
    let path = path(dir);
    if !path.is_file() {
        return Ok(());
    }
    let Ok(file) = OpenOptions::new().append(true).open(&path) else {
        return Ok(());
    };
    match try_take(&file, Mode::Shared) {
        Ok(true) | Err(()) => Ok(()),
        Ok(false) if busy() => Ok(()),
        Ok(false) => {
            on_wait();
            take_within(&file, Mode::Shared, wait)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held_elsewhere(dir: &Path) -> File {
        std::fs::create_dir_all(dir.join("pinax")).expect("its directory");
        let file = OpenOptions::new().create(true).append(true).open(path(dir)).expect("the lock file");
        file.try_lock().expect("held");
        file
    }

    #[test]
    fn a_free_lock_is_taken_at_once_and_none_is_awaited() {
        let dir = tempfile::tempdir().expect("a directory");
        let mut waited = false;
        assert_eq!(await_free(dir.path(), Duration::ZERO, &mut || true, &mut || waited = true), Ok(()));
        assert!(!path(dir.path()).exists(), "waiting makes no lock file");
        let held = lock(dir.path(), Duration::ZERO, &mut || waited = true).expect("taken");
        assert!(!held.waited && !waited);
        assert!(path(dir.path()).is_file());
    }

    #[test]
    fn a_held_lock_is_waited_for_until_the_deadline() {
        let dir = tempfile::tempdir().expect("a directory");
        let _other = held_elsewhere(dir.path());
        let mut waits = 0;
        assert!(lock(dir.path(), Duration::from_millis(120), &mut || waits += 1).is_err_and(|Busy| true));
        let started = Instant::now();
        let free = await_free(dir.path(), Duration::from_millis(120), &mut || false, &mut || waits += 1);
        assert_eq!(free, Err(Busy));
        assert!(started.elapsed() >= Duration::from_millis(120), "it waited the whole bound");
        assert_eq!(waits, 2, "each wait said so once");
        assert_eq!(await_free(dir.path(), Duration::ZERO, &mut || true, &mut || waits += 1), Ok(()), "still asking");
        assert_eq!(waits, 2);
    }

    #[test]
    fn a_lock_let_go_within_the_wait_is_taken() {
        let dir = tempfile::tempdir().expect("a directory");
        let other = held_elsewhere(dir.path());
        let letting_go = std::thread::spawn(move || {
            sleep(Duration::from_millis(100));
            drop(other);
        });
        let held = lock(dir.path(), Duration::from_secs(30), &mut || {}).expect("taken once let go");
        assert!(held.waited);
        letting_go.join().expect("the other holder");
        drop(held);
        assert_eq!(await_free(dir.path(), Duration::ZERO, &mut || false, &mut || {}), Ok(()));
    }
}
