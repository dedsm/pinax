use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use pinax_web::shared::ports::{StoreChanges, Tell};

use crate::store::store_key;

const SETTLED: Duration = Duration::from_millis(40);

const LONGEST: Duration = Duration::from_millis(500);

pub struct DiskChanges {
    root: PathBuf,
    watcher: Option<RecommendedWatcher>,
}

impl DiskChanges {
    pub fn new(root: &Path) -> DiskChanges {
        DiskChanges { root: store_key(root), watcher: None }
    }
}

impl StoreChanges for DiskChanges {
    // D-042
    fn follow(&mut self, changed: Tell) -> Result<(), String> {
        let why = |e: notify::Error| e.to_string();
        let (touched, touches) = channel();
        let tell = move |event: notify::Result<Event>| {
            if may_change(&event) {
                let _ = touched.send(event.map(drop));
            }
        };
        let mut watcher = RecommendedWatcher::new(tell, Config::default().with_follow_symlinks(false)).map_err(why)?;
        watcher.watch(&self.root, RecursiveMode::Recursive).map_err(why)?;
        touches.try_iter().collect::<notify::Result<()>>().map_err(why)?;
        self.watcher = Some(watcher);
        std::thread::spawn(move || tell_settled(&touches, &changed));
        Ok(())
    }
}

fn may_change(event: &notify::Result<Event>) -> bool {
    !event.as_ref().is_ok_and(|event| event.kind.is_access())
}

// D-043
fn tell_settled(touches: &Receiver<notify::Result<()>>, changed: &Tell) {
    while touches.recv().is_ok() {
        let first = Instant::now();
        while first.elapsed() < LONGEST && touches.recv_timeout(SETTLED).is_ok() {}
        changed();
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use notify::EventKind;
    use notify::event::{AccessKind, ModifyKind};

    use super::*;

    const WAIT: Duration = Duration::from_secs(20);

    #[test]
    fn a_read_changes_nothing_and_an_event_lost_may_have() {
        let told = |kind| may_change(&Ok(Event::new(kind)));
        assert!(!told(EventKind::Access(AccessKind::Read)));
        assert!(told(EventKind::Modify(ModifyKind::Any)) && told(EventKind::Any));
        assert!(may_change(&Err(notify::Error::generic("lost"))));
    }

    #[test]
    fn a_change_anywhere_below_is_told_and_a_link_out_is_not_followed() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        std::fs::create_dir_all(dir.path().join("a/b")).expect("a folder");
        let outside = tempfile::tempdir().expect("a temporary directory");
        let shut = outside.path().join("shut");
        std::fs::create_dir(&shut).expect("a folder");
        let allow = |mode| std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(mode)).expect("its mode");
        allow(0o000);
        std::os::unix::fs::symlink(outside.path(), dir.path().join("out")).expect("a link");
        let mut changes = DiskChanges::new(dir.path());
        let (send, told) = channel();
        let tell = move || {
            let _ = send.send(());
        };
        let followed = changes.follow(Box::new(tell));
        allow(0o700);
        followed.expect("followed, and nothing past the link");
        std::fs::write(dir.path().join("a/b/c.md"), "c").expect("a file");
        told.recv_timeout(WAIT).expect("told of a file in a folder");
        assert!(DiskChanges::new(&dir.path().join("none")).follow(Box::new(|| {})).is_err());
    }
}
