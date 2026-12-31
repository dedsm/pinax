use std::path::Path;

use pinax_encryption::state::Ways;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::init::pinax_for;
use crate::ports::{Place, RepoSetup};

pub fn clone(dest: &Path, url: &str, from: &Path, setup: &dyn RepoSetup) -> Result<(), Refusal> {
    let place = setup.place();
    if place == Place::Taken {
        return Err(Refusal::new(RefusalCode::BadValue, format!("{} exists and is not empty", dest.display())));
    }
    if let Some(why) = setup.without_git() {
        return Err(Refusal::new(RefusalCode::NotARepository, why));
    }
    setup
        .clone(url, from, place)
        .map_err(|why| Refusal::new(RefusalCode::NotARepository, format!("git clone failed: {}", why.trim())))
}

pub fn cloned(dest: &Path, bare: Option<&Path>, ways: Ways) -> String {
    format!(
        "cloned {} (hooks installed; locked). Next: run `{} encrypt --unlock`{}",
        dest.display(),
        pinax_for(dest, bare),
        ways.note()
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    struct Ground {
        place: Place,
        cloned: Result<(), String>,
        asked: RefCell<Vec<(String, Place)>>,
    }

    impl RepoSetup for Ground {
        fn place(&self) -> Place {
            self.place
        }
        fn without_git(&self) -> Option<String> {
            None
        }
        fn create(&self, _place: Place) -> Result<(), String> {
            unreachable!("clone never inits")
        }
        fn clone(&self, url: &str, _from: &Path, place: Place) -> Result<(), String> {
            self.asked.borrow_mut().push((url.to_owned(), place));
            self.cloned.clone()
        }
        fn gpg_signing_key(&self) -> Option<String> {
            None
        }
        fn knows_who_commits(&self) -> bool {
            true
        }
        fn keep_who_commits(&self, _name: &str, _address: &str) -> Result<(), String> {
            Ok(())
        }
        fn remove(&self, _existed: bool) {}
    }

    fn ground(place: Place, cloned: Result<(), String>) -> Ground {
        Ground { place, cloned, asked: RefCell::new(Vec::new()) }
    }

    #[test]
    fn a_free_or_empty_place_is_cloned_into() {
        for place in [Place::Free, Place::Empty] {
            let g = ground(place, Ok(()));
            assert_eq!(clone(Path::new("/s"), "/r.git", Path::new("/w"), &g), Ok(()));
            assert_eq!(*g.asked.borrow(), [("/r.git".to_owned(), place)]);
        }
    }

    #[test]
    fn a_taken_place_is_refused_before_git_runs() {
        let g = ground(Place::Taken, Ok(()));
        let refusal = clone(Path::new("/s"), "/r.git", Path::new("/w"), &g).expect_err("refused");
        assert_eq!((refusal.code(), refusal.to_string()), (RefusalCode::BadValue, "/s exists and is not empty".into()));
        assert!(g.asked.borrow().is_empty());
    }

    #[test]
    fn a_clone_git_refuses_says_what_git_said() {
        let g = ground(Place::Free, Err("fatal: repository '/r.git' does not exist\n".into()));
        let refusal = clone(Path::new("/s"), "/r.git", Path::new("/w"), &g).expect_err("refused");
        assert_eq!(refusal.code(), RefusalCode::NotARepository);
        assert_eq!(refusal.to_string(), "git clone failed: fatal: repository '/r.git' does not exist");
    }

    #[test]
    fn the_next_step_names_the_clone_unless_a_bare_pinax_reaches_it() {
        let dest = Path::new("/home/me/my store");
        assert_eq!(
            cloned(dest, Some(Path::new("/home/me/pinax")), Ways { gpg: true, password: false }),
            "cloned /home/me/my store (hooks installed; locked). Next: run `PINAX_DIR='/home/me/my store' pinax \
             encrypt --unlock` (needs your GPG key)"
        );
        assert_eq!(
            cloned(dest, Some(dest), Ways { gpg: false, password: true }),
            "cloned /home/me/my store (hooks installed; locked). Next: run `pinax encrypt --unlock` in a terminal \
             (needs its password)"
        );
    }
}
