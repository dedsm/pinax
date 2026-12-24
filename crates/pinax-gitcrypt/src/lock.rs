use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use pinax_encryption::ports::{Busy, Held, LetGo};

pub(crate) fn path(dir: &Path) -> PathBuf {
    dir.join("pinax").join("unlock.lock")
}

const POLL: Duration = Duration::from_millis(50);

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

// D-031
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

pub(crate) fn lock(dir: &Path, wait: Duration, on_wait: &mut dyn FnMut()) -> Result<Held, Busy> {
    let path = path(dir);
    let opened = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| OpenOptions::new().create(true).append(true).open(&path));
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

pub(crate) fn held_elsewhere(dir: &Path) -> Option<LetGo> {
    let file = OpenOptions::new().append(true).open(path(dir)).ok()?;
    match try_take(&file, Mode::Shared) {
        Ok(true) | Err(()) => None,
        Ok(false) => Some(Box::new(move |wait| take_within(&file, Mode::Shared, wait))),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{RecvTimeoutError, channel};

    use super::*;

    fn another_holds(dir: &Path) -> File {
        std::fs::create_dir_all(dir.join("pinax")).expect("its directory");
        let file = OpenOptions::new().create(true).append(true).open(path(dir)).expect("the lock file");
        file.try_lock().expect("held");
        file
    }

    #[test]
    fn a_free_lock_is_taken_at_once_and_none_is_awaited() {
        let dir = tempfile::tempdir().expect("a directory");
        let mut waited = false;
        assert!(held_elsewhere(dir.path()).is_none());
        assert!(!path(dir.path()).exists(), "looking makes no lock file");
        let held = lock(dir.path(), Duration::ZERO, &mut || waited = true).expect("taken");
        assert!(!held.waited && !waited);
        assert!(path(dir.path()).is_file());
    }

    #[test]
    fn a_held_lock_is_waited_for_and_refused_at_the_deadline() {
        let dir = tempfile::tempdir().expect("a directory");
        let _other = another_holds(dir.path());
        let mut waits = 0;
        assert!(lock(dir.path(), Duration::ZERO, &mut || waits += 1).is_err_and(|Busy| true));
        assert_eq!(waits, 1, "the wait said so once");
        assert_eq!(held_elsewhere(dir.path()).expect("held")(Duration::ZERO), Err(Busy));
    }

    #[test]
    fn a_lock_let_go_within_the_wait_is_taken() {
        let dir = tempfile::tempdir().expect("a directory");
        let mut other = Some(another_holds(dir.path()));
        let held = lock(dir.path(), Duration::from_secs(30), &mut || drop(other.take())).expect("taken once let go");
        assert!(held.waited);
        let let_go = held_elsewhere(dir.path()).expect("held");
        let (ends, ended) = channel();
        std::thread::spawn(move || ends.send(let_go(Duration::from_secs(30))));
        assert_eq!(ended.recv_timeout(POLL * 4), Err(RecvTimeoutError::Timeout), "it waits for the holder");
        drop(held);
        assert_eq!(ended.recv(), Ok(Ok(())));
        assert!(held_elsewhere(dir.path()).is_none());
    }
}
