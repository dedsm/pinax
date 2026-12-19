//! A store brought to a new machine (brain.py's `cmd_clone`, 12899–12917): the clone into a place nothing holds yet,
//! through this context's RepoSetup, and what `pinax clone` says when it leaves the clone locked. The hooks and the
//! unlock that follow are the Commits and Encryption contexts' own, which the composition root runs after it.

use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::init::pinax_for;
use crate::ports::{Place, RepoSetup};

/// Clones `url` (a path read from the working directory `from`) into the place `setup` reaches at `dest`: refused, nothing touched, when something other than an
/// empty directory is there; refused with git's words, whatever was made removed, when git fails.
pub fn clone(dest: &Path, url: &str, from: &Path, setup: &dyn RepoSetup) -> Result<(), Refusal> {
    let place = setup.place();
    if place == Place::Taken {
        return Err(Refusal::new(RefusalCode::BadValue, format!("{} exists and is not empty", dest.display())));
    }
    setup
        .clone(url, from, place)
        .map_err(|why| Refusal::new(RefusalCode::NotARepository, format!("git clone failed: {}", why.trim())))
}

/// What clone prints when no key was given: the clone is locked, and the unlock is its next step, naming the clone
/// unless it is `bare`, the store a bare `pinax` reaches.
pub fn cloned(dest: &Path, bare: Option<&Path>) -> String {
    format!(
        "cloned {} (hooks installed; locked). Next: run `{} encrypt --unlock` (needs your GPG key)",
        dest.display(),
        pinax_for(dest, bare)
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A place in memory, and the clones asked of it.
    struct Ground {
        place: Place,
        cloned: Result<(), String>,
        asked: RefCell<Vec<(String, Place)>>,
    }

    impl RepoSetup for Ground {
        fn place(&self) -> Place {
            self.place
        }
        fn create(&self, _place: Place) -> Result<(), String> {
            unreachable!("clone never inits")
        }
        fn clone(&self, url: &str, _from: &Path, place: Place) -> Result<(), String> {
            self.asked.borrow_mut().push((url.to_owned(), place));
            self.cloned.clone()
        }
        fn signing_key(&self) -> Option<String> {
            None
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
            cloned(dest, Some(Path::new("/home/me/pinax"))),
            "cloned /home/me/my store (hooks installed; locked). Next: run `PINAX_DIR='/home/me/my store' pinax \
             encrypt --unlock` (needs your GPG key)"
        );
        assert_eq!(
            cloned(dest, Some(dest)),
            "cloned /home/me/my store (hooks installed; locked). Next: run `pinax encrypt --unlock` (needs your GPG \
             key)"
        );
    }
}
