use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{Before, Place, RepoSetup};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfit {
    Taken,
    NamedByTheRun,
    NotNoted(String),
}

type Notes<'a> = &'a dyn Fn() -> Result<(), String>;

#[derive(Clone, Copy)]
pub struct Wanted<'a> {
    pub at: &'a Path,
    pub usual: &'a Path,
    pub is_named_by_the_run: bool,
}

impl Wanted<'_> {
    fn is_noted(&self) -> bool {
        self.at != self.usual
    }

    pub fn is_fit(&self, setup: &dyn RepoSetup, can_note: Notes<'_>) -> Result<(), Unfit> {
        if self.is_noted() && self.is_named_by_the_run {
            return Err(Unfit::NamedByTheRun);
        }
        if setup.place() == Place::Taken {
            return Err(Unfit::Taken);
        }
        if self.is_noted() { can_note().map_err(Unfit::NotNoted) } else { Ok(()) }
    }
}

type Does<'a> = &'a dyn Fn() -> Result<(), Refusal>;

pub struct Steps<'a> {
    pub make: Does<'a>,
    pub who: Option<(&'a str, &'a str)>,
    pub first_commit: Does<'a>,
    pub note_the_place: Does<'a>,
}

pub fn make_to_its_end(wanted: Wanted<'_>, setup: &dyn RepoSetup, steps: &Steps<'_>) -> Result<(), Refusal> {
    let before = setup.before();
    (steps.make)()?;
    let named = steps.who.map_or(Ok(()), |(name, address)| setup.keep_who_commits(name, address));
    let ended = named.map_err(|why| Refusal::new(RefusalCode::BadValue, why)).and_then(|()| (steps.first_commit)());
    noted_or_removed(ended, wanted, &before, setup, steps.note_the_place)
}

pub fn keep_what_came(
    wanted: Wanted<'_>,
    before: &Before,
    setup: &dyn RepoSetup,
    install_hooks: Does<'_>,
    note_the_place: Does<'_>,
) -> Result<(), Refusal> {
    noted_or_removed(install_hooks(), wanted, before, setup, note_the_place)
}

fn noted_or_removed(
    ended: Result<(), Refusal>,
    wanted: Wanted<'_>,
    before: &Before,
    setup: &dyn RepoSetup,
    note_the_place: Does<'_>,
) -> Result<(), Refusal> {
    let ended = ended.and_then(|()| if wanted.is_noted() { note_the_place() } else { Ok(()) });
    if ended.is_err() {
        setup.remove(before);
    }
    ended
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::ports::Fetch;

    struct Ground {
        place: Place,
        failing: &'static str,
        done: RefCell<Vec<String>>,
    }

    impl Ground {
        fn of(place: Place, failing: &'static str) -> Ground {
            Ground { place, failing, done: RefCell::default() }
        }

        fn does(&self, what: &str) -> Result<(), String> {
            self.done.borrow_mut().push(what.to_owned());
            if what == self.failing { Err(format!("{what} failed")) } else { Ok(()) }
        }
    }

    impl RepoSetup for Ground {
        fn place(&self) -> Place {
            self.place
        }
        fn before(&self) -> Before {
            Before { is_there: self.place == Place::Empty, missing_above: Vec::new() }
        }
        fn without_git(&self) -> Option<String> {
            None
        }
        fn create(&self, _: Place) -> Result<(), String> {
            unreachable!("make creates it")
        }
        fn clone(&self, _: &str, _: &Path, _: Place) -> Result<(), String> {
            unreachable!("nothing is cloned")
        }
        fn fetch(&self, _: &str, _: &Path, _: Place, _: Box<dyn FnOnce() + Send>) -> Box<dyn Fetch> {
            unreachable!("nothing is fetched")
        }
        fn gpg_signing_key(&self) -> Option<String> {
            None
        }
        fn knows_who_commits(&self) -> bool {
            false
        }
        fn keep_who_commits(&self, name: &str, _: &str) -> Result<(), String> {
            self.does(&format!("keep {name}"))
        }
        fn remove(&self, before: &Before) {
            self.done.borrow_mut().push(format!("remove existed={}", before.is_there));
        }
    }

    fn wanted(at: &'static str, is_named_by_the_run: bool) -> Wanted<'static> {
        Wanted { at: Path::new(at), usual: Path::new("/home/pinax"), is_named_by_the_run }
    }

    fn made(ground: &Ground, at: &'static str) -> Result<(), Refusal> {
        let does = |what: &str| ground.does(what).map_err(|why| Refusal::new(RefusalCode::BadValue, why));
        let steps = Steps {
            make: &|| does("make"),
            who: Some(("Robin", "robin@example.org")),
            first_commit: &|| does("commit"),
            note_the_place: &|| does("note"),
        };
        make_to_its_end(wanted(at, false), ground, &steps)
    }

    #[test]
    fn a_place_is_fit_when_it_is_free_and_can_be_noted_where_it_is_not_the_usual_one() {
        let fit =
            |of: Wanted<'_>, place, noted: Result<(), String>| of.is_fit(&Ground::of(place, ""), &|| noted.clone());
        let cannot = || Err("read-only".to_owned());
        assert_eq!(fit(wanted("/home/pinax", true), Place::Free, cannot()), Ok(()));
        assert_eq!(fit(wanted("/home/brain", false), Place::Empty, Ok(())), Ok(()));
        assert_eq!(fit(wanted("/home/brain", false), Place::Taken, cannot()), Err(Unfit::Taken));
        assert_eq!(fit(wanted("/home/brain", true), Place::Free, Ok(())), Err(Unfit::NamedByTheRun));
        assert_eq!(
            fit(wanted("/home/brain", false), Place::Free, cannot()),
            Err(Unfit::NotNoted("read-only".to_owned()))
        );
    }

    #[test]
    fn a_store_is_made_named_committed_and_then_noted_where_it_is_not_the_usual_one() {
        let ground = Ground::of(Place::Free, "");
        assert_eq!(made(&ground, "/home/brain"), Ok(()));
        assert_eq!(*ground.done.borrow(), ["make", "keep Robin", "commit", "note"]);
        let ground = Ground::of(Place::Free, "");
        assert_eq!(made(&ground, "/home/pinax"), Ok(()));
        assert_eq!(*ground.done.borrow(), ["make", "keep Robin", "commit"]);
    }

    #[test]
    fn what_was_made_is_taken_away_once_when_a_later_step_fails() {
        for (failing, done) in [
            ("make", vec!["make"]),
            ("keep Robin", vec!["make", "keep Robin", "remove existed=true"]),
            ("commit", vec!["make", "keep Robin", "commit", "remove existed=true"]),
            ("note", vec!["make", "keep Robin", "commit", "note", "remove existed=true"]),
        ] {
            let ground = Ground::of(Place::Empty, failing);
            assert!(made(&ground, "/home/brain").is_err(), "{failing}");
            assert_eq!(*ground.done.borrow(), done, "{failing}");
        }
    }

    #[test]
    fn what_was_brought_gets_its_hooks_and_is_noted_and_goes_when_either_fails() {
        let ends = |at: &'static str, failing| {
            let ground = Ground::of(Place::Empty, failing);
            let does = |what: &str| ground.does(what).map_err(|why| Refusal::new(RefusalCode::BadValue, why));
            let kept =
                keep_what_came(wanted(at, false), &ground.before(), &ground, &|| does("hooks"), &|| does("note"));
            (kept.is_ok(), ground.done.take())
        };
        let done = |steps: &[&str]| steps.iter().map(|step| (*step).to_owned()).collect::<Vec<_>>();
        assert_eq!(ends("/home/pinax", ""), (true, done(&["hooks"])));
        assert_eq!(ends("/home/brain", ""), (true, done(&["hooks", "note"])));
        assert_eq!(ends("/home/brain", "hooks"), (false, done(&["hooks", "remove existed=true"])));
        assert_eq!(ends("/home/brain", "note"), (false, done(&["hooks", "note", "remove existed=true"])));
    }
}
