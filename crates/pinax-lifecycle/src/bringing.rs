use std::path::{Path, PathBuf};

use pinax_kernel::refusal::Refusal;

use crate::clone::{NotCloned, room};
use crate::first_start::Who;
use crate::ports::{Before, Fetch, RepoSetup};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrival {
    Here(PathBuf),
    NotFetched(String),
    NotKept(String),
    Stopped,
}

struct OnItsWay {
    address: String,
    at: PathBuf,
    before: Before,
    fetch: Box<dyn Fetch>,
}

// D-103
pub struct Bringing {
    on_its_way: Option<OnItsWay>,
    became: Arrival,
    is_opened: bool,
    named: Option<Who>,
}

impl Bringing {
    pub const fn none() -> Bringing {
        Bringing { on_its_way: None, became: Arrival::Stopped, is_opened: false, named: None }
    }

    pub fn on_its_way(&self) -> Option<(&str, &Path)> {
        self.on_its_way.as_ref().map(|one| (one.address.as_str(), one.at.as_path()))
    }

    pub fn became(&self) -> Option<&Arrival> {
        self.on_its_way.is_none().then_some(&self.became)
    }

    pub fn is_still_shut(&self) -> bool {
        matches!(self.became(), Some(Arrival::Here(_))) && !self.is_opened
    }

    pub fn is_opened(&mut self) -> Option<Who> {
        self.is_opened = true;
        self.named.take()
    }

    pub fn starts(
        &mut self,
        (address, at): (&str, &Path),
        from: &Path,
        setup: &dyn RepoSetup,
        tells: Box<dyn FnOnce() + Send>,
    ) -> Result<(), NotCloned> {
        self.stops();
        let place = room(setup)?;
        let before = setup.before();
        let fetch = setup.fetch(address, from, place, tells);
        self.on_its_way = Some(OnItsWay { address: address.to_owned(), at: at.to_path_buf(), before, fetch });
        Ok(())
    }

    pub fn stops(&mut self) {
        if let Some(OnItsWay { before, fetch, .. }) = self.on_its_way.take() {
            if fetch.stop().is_ok() {
                fetch.there().remove(&before);
            }
            self.became = Arrival::Stopped;
        }
    }

    pub fn keeps_what_came(
        &mut self,
        keep: impl FnOnce(&Path, &Before) -> Result<Option<Who>, Refusal>,
    ) -> Option<PathBuf> {
        let came = self.on_its_way.as_ref()?.fetch.came()?;
        let OnItsWay { at, before, .. } = self.on_its_way.take()?;
        self.named = None;
        self.became = match came.map(|()| keep(&at, &before)) {
            Ok(Ok(named)) => {
                self.named = named;
                Arrival::Here(at.clone())
            }
            Ok(Err(why)) => Arrival::NotKept(why.to_string()),
            Err(says) => Arrival::NotFetched(says.trim().to_owned()),
        };
        self.is_opened = false;
        matches!(self.became, Arrival::Here(_)).then_some(at)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use pinax_kernel::refusal::RefusalCode;

    use super::*;
    use crate::ports::{Account, Known, Place};

    type Came = Arc<Mutex<Option<Result<(), String>>>>;

    #[derive(Clone)]
    struct Ground {
        place: Place,
        came: Came,
        done: Arc<Mutex<Vec<String>>>,
    }

    impl Ground {
        fn of(place: Place) -> Ground {
            Ground { place, came: Arc::default(), done: Arc::default() }
        }
        fn did(&self, what: impl Into<String>) {
            self.done.lock().expect("unshared").push(what.into());
        }
        fn done(&self) -> Vec<String> {
            self.done.lock().expect("unshared").clone()
        }
        fn comes(&self, came: Result<(), &str>) {
            *self.came.lock().expect("unshared") = Some(came.map_err(str::to_owned));
        }
    }

    impl Fetch for Ground {
        fn came(&self) -> Option<Result<(), String>> {
            self.came.lock().expect("unshared").clone()
        }
        fn stop(&self) -> Result<(), String> {
            self.did("stop");
            self.came().unwrap_or_else(|| Err("ended by a signal".to_owned()))
        }
        fn there(&self) -> &dyn RepoSetup {
            self
        }
    }

    impl RepoSetup for Ground {
        fn place(&self) -> Place {
            self.place
        }
        fn before(&self) -> Before {
            Before { is_there: self.place == Place::Empty, missing_above: vec![PathBuf::from("/home/brains")] }
        }
        fn without_git(&self) -> Option<String> {
            None
        }
        fn create(&self, _: Place) -> Result<(), String> {
            unreachable!("nothing is made")
        }
        fn clone(&self, _: &str, _: &Path, _: Place) -> Result<(), String> {
            unreachable!("it is fetched")
        }
        fn fetch(&self, url: &str, _: &Path, _: Place, _: Box<dyn FnOnce() + Send>) -> Box<dyn Fetch> {
            self.did(format!("fetch {url}"));
            Box::new(Clone::clone(self))
        }
        fn gpg_signing_key(&self) -> Option<String> {
            None
        }
        fn who_commits(&self) -> Known {
            unreachable!("what keeps it asks")
        }
        fn account(&self) -> Result<Account, String> {
            unreachable!("what keeps it asks")
        }
        fn keep_who_commits(&self, _: &Known) -> Result<(), String> {
            unreachable!("what keeps it asks")
        }
        fn remove(&self, before: &Before) {
            self.did(format!("remove {before:?}"));
        }
    }

    const AT: &str = "/home/brains/mine";

    fn begun(ground: &Ground) -> Bringing {
        let mut bringing = Bringing::none();
        bringing.starts(("r:store", Path::new(AT)), Path::new("/w"), ground, Box::new(|| {})).expect("it starts");
        bringing
    }

    fn removed(ground: &Ground) -> String {
        format!("remove {:?}", ground.before())
    }

    #[test]
    fn one_on_its_way_is_not_here_until_it_came_and_was_kept() {
        let ground = Ground::of(Place::Free);
        let who = Who { name: "Robin Vale".to_owned(), address: "robin@localhost".to_owned() };
        let mut bringing = begun(&ground);
        assert_eq!(bringing.on_its_way(), Some(("r:store", Path::new(AT))));
        assert_eq!(bringing.became(), None);
        assert_eq!(bringing.keeps_what_came(|_, _| unreachable!("it has not come")), None);
        ground.comes(Ok(()));
        assert_eq!(bringing.keeps_what_came(|_, _| Ok(Some(who.clone()))), Some(PathBuf::from(AT)));
        assert_eq!((bringing.on_its_way(), bringing.became()), (None, Some(&Arrival::Here(PathBuf::from(AT)))));
        assert!(bringing.is_still_shut());
        assert_eq!(bringing.is_opened(), Some(who), "told once");
        assert!(!bringing.is_still_shut());
        assert_eq!(bringing.is_opened(), None);
        assert_eq!(ground.done(), ["fetch r:store"]);
    }

    #[test]
    fn one_that_is_stopped_is_taken_away_even_when_it_had_come_already() {
        for (came, done) in [(None, vec![]), (Some(Ok(())), vec![removed(&Ground::of(Place::Empty))])] {
            let ground = Ground::of(Place::Empty);
            let mut bringing = begun(&ground);
            if let Some(came) = came {
                ground.comes(came);
            }
            bringing.stops();
            assert_eq!((bringing.on_its_way(), bringing.became()), (None, Some(&Arrival::Stopped)));
            assert_eq!(ground.done(), [vec!["fetch r:store".to_owned(), "stop".to_owned()], done].concat());
        }
    }

    #[test]
    fn one_that_did_not_come_says_what_git_said_and_one_that_cannot_be_kept_why() {
        let ground = Ground::of(Place::Free);
        let mut bringing = begun(&ground);
        ground.comes(Err("fatal: no\n"));
        assert_eq!(bringing.keeps_what_came(|_, _| unreachable!("nothing came")), None);
        assert_eq!(bringing.became(), Some(&Arrival::NotFetched("fatal: no".to_owned())));

        let mut bringing = begun(&ground);
        ground.comes(Ok(()));
        let refused = |_: &Path, _: &Before| Err(Refusal::new(RefusalCode::BadValue, "no hooks"));
        assert_eq!(bringing.keeps_what_came(refused), None);
        assert_eq!(bringing.became(), Some(&Arrival::NotKept("no hooks".to_owned())));
    }

    #[test]
    fn another_ends_the_one_before_it_and_a_place_that_is_taken_starts_none() {
        let ground = Ground::of(Place::Free);
        let mut bringing = begun(&ground);
        bringing.starts(("r:other", Path::new(AT)), Path::new("/w"), &ground, Box::new(|| {})).expect("it starts");
        assert_eq!(ground.done(), ["fetch r:store", "stop", "fetch r:other"]);
        let taken = Ground::of(Place::Taken);
        let said = Bringing::none().starts(("r", Path::new(AT)), Path::new("/w"), &taken, Box::new(|| {}));
        assert_eq!((said, taken.done()), (Err(NotCloned::Taken), vec![]));
    }
}
