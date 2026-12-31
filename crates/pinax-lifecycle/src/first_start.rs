use std::path::Path;

use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::ports::{Account, Before, Known, Place, RepoSetup};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Who {
    pub name: String,
    pub address: String,
}

// D-107
fn named(setup: &dyn RepoSetup) -> Result<Option<Who>, Refusal> {
    let Known { name, address } = setup.who_commits();
    if name.is_some() && address.is_some() {
        return Ok(None);
    }
    let refused = |why| Refusal::new(RefusalCode::BadValue, why);
    let account = setup.account().map_err(refused)?;
    let Account { login, name: of_the_account } = account;
    let given = Known {
        name: name.is_none().then(|| of_the_account.unwrap_or_else(|| login.clone())),
        address: address.is_none().then(|| format!("{login}@localhost")),
    };
    setup.keep_who_commits(&given).map_err(refused)?;
    Ok(name.or(given.name).zip(address.or(given.address)).map(|(name, address)| Who { name, address }))
}

type Does<'a> = &'a dyn Fn() -> Result<(), Refusal>;

pub struct Steps<'a> {
    pub make: Does<'a>,
    pub first_commit: Does<'a>,
    pub note_the_place: Does<'a>,
}

pub fn make_to_its_end(wanted: Wanted<'_>, setup: &dyn RepoSetup, steps: &Steps<'_>) -> Result<Option<Who>, Refusal> {
    let before = setup.before();
    (steps.make)()?;
    let ended = named(setup).and_then(|who| (steps.first_commit)().map(|()| who));
    noted_or_removed(ended, wanted, &before, setup, steps.note_the_place)
}

pub fn keep_what_came(
    wanted: Wanted<'_>,
    before: &Before,
    setup: &dyn RepoSetup,
    install_hooks: Does<'_>,
    note_the_place: Does<'_>,
) -> Result<Option<Who>, Refusal> {
    let ended = named(setup).and_then(|who| install_hooks().map(|()| who));
    noted_or_removed(ended, wanted, before, setup, note_the_place)
}

fn noted_or_removed(
    ended: Result<Option<Who>, Refusal>,
    wanted: Wanted<'_>,
    before: &Before,
    setup: &dyn RepoSetup,
    note_the_place: Does<'_>,
) -> Result<Option<Who>, Refusal> {
    let ended = ended.and_then(|who| if wanted.is_noted() { note_the_place().map(|()| who) } else { Ok(who) });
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
        known: Known,
        account: Option<&'static str>,
        done: RefCell<Vec<String>>,
    }

    fn who(name: &str, address: &str) -> Who {
        Who { name: name.to_owned(), address: address.to_owned() }
    }

    fn known(name: Option<&str>, address: Option<&str>) -> Known {
        Known { name: name.map(str::to_owned), address: address.map(str::to_owned) }
    }

    impl Ground {
        fn of(place: Place, failing: &'static str) -> Ground {
            Ground { place, failing, known: Known::default(), account: Some("Robin Vale"), done: RefCell::default() }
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
        fn who_commits(&self) -> Known {
            self.known.clone()
        }
        fn account(&self) -> Result<Account, String> {
            if self.failing == "account" {
                return Err("account failed".to_owned());
            }
            Ok(Account { login: "robin".to_owned(), name: self.account.map(str::to_owned) })
        }
        fn keep_who_commits(&self, given: &Known) -> Result<(), String> {
            let given: Vec<&str> = [&given.name, &given.address].into_iter().flatten().map(String::as_str).collect();
            self.does(&format!("keep {}", given.join(", ")))
        }
        fn remove(&self, before: &Before) {
            self.done.borrow_mut().push(format!("remove existed={}", before.is_there));
        }
    }

    fn wanted(at: &'static str, is_named_by_the_run: bool) -> Wanted<'static> {
        Wanted { at: Path::new(at), usual: Path::new("/home/pinax"), is_named_by_the_run }
    }

    fn made(ground: &Ground, at: &'static str) -> Result<Option<Who>, Refusal> {
        let does = |what: &str| ground.does(what).map_err(|why| Refusal::new(RefusalCode::BadValue, why));
        let steps =
            Steps { make: &|| does("make"), first_commit: &|| does("commit"), note_the_place: &|| does("note") };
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

    const KEEP: &str = "keep Robin Vale, robin@localhost";

    #[test]
    fn what_git_lacks_is_kept_and_told_and_what_it_has_is_left() {
        let named = |known: Known, account| {
            let ground = Ground { known, account, ..Ground::of(Place::Free, "") };
            let told = super::named(&ground).expect("an account");
            (told, ground.done.take())
        };
        let kept = |what: &str| vec![format!("keep {what}")];
        let robin = Some("Robin Vale");
        assert_eq!(
            named(known(None, None), robin),
            (Some(who("Robin Vale", "robin@localhost")), vec![KEEP.to_owned()])
        );
        assert_eq!(
            named(known(None, None), None),
            (Some(who("robin", "robin@localhost")), kept("robin, robin@localhost"))
        );
        assert_eq!(
            named(known(Some("Ines"), None), robin),
            (Some(who("Ines", "robin@localhost")), kept("robin@localhost"))
        );
        assert_eq!(
            named(known(None, Some("i@example.org")), robin),
            (Some(who("Robin Vale", "i@example.org")), kept("Robin Vale"))
        );
        assert_eq!(named(known(Some("Ines"), Some("i@example.org")), robin), (None, vec![]));
    }

    #[test]
    fn a_store_is_made_named_committed_and_then_noted_where_it_is_not_the_usual_one() {
        let ground = Ground::of(Place::Free, "");
        assert_eq!(made(&ground, "/home/brain"), Ok(Some(who("Robin Vale", "robin@localhost"))));
        assert_eq!(*ground.done.borrow(), ["make", KEEP, "commit", "note"]);
        let ground = Ground::of(Place::Free, "");
        assert!(made(&ground, "/home/pinax").is_ok());
        assert_eq!(*ground.done.borrow(), ["make", KEEP, "commit"]);
    }

    #[test]
    fn what_was_made_is_taken_away_once_when_a_later_step_fails() {
        for (failing, done) in [
            ("make", vec!["make"]),
            ("account", vec!["make", "remove existed=true"]),
            (KEEP, vec!["make", KEEP, "remove existed=true"]),
            ("commit", vec!["make", KEEP, "commit", "remove existed=true"]),
            ("note", vec!["make", KEEP, "commit", "note", "remove existed=true"]),
        ] {
            let ground = Ground::of(Place::Empty, failing);
            assert!(made(&ground, "/home/brain").is_err(), "{failing}");
            assert_eq!(*ground.done.borrow(), done, "{failing}");
        }
    }

    #[test]
    fn what_was_brought_is_named_gets_its_hooks_and_is_noted_and_goes_when_either_fails() {
        let ends = |at: &'static str, failing| {
            let ground = Ground::of(Place::Empty, failing);
            let does = |what: &str| ground.does(what).map_err(|why| Refusal::new(RefusalCode::BadValue, why));
            let kept =
                keep_what_came(wanted(at, false), &ground.before(), &ground, &|| does("hooks"), &|| does("note"));
            (kept.is_ok(), ground.done.take())
        };
        let done = |steps: &[&str]| steps.iter().map(|step| (*step).to_owned()).collect::<Vec<_>>();
        assert_eq!(ends("/home/pinax", ""), (true, done(&[KEEP, "hooks"])));
        assert_eq!(ends("/home/brain", ""), (true, done(&[KEEP, "hooks", "note"])));
        assert_eq!(ends("/home/brain", "hooks"), (false, done(&[KEEP, "hooks", "remove existed=true"])));
        assert_eq!(ends("/home/brain", "note"), (false, done(&[KEEP, "hooks", "note", "remove existed=true"])));
    }
}
