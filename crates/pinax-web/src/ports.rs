use std::collections::BTreeMap;

use crate::session::{Held, Size};

pub trait Secrets {
    fn unguessable(&self) -> Result<[u8; 32], String>;
}

pub type Tell = Box<dyn Fn() + Send>;

pub trait StoreChanges {
    fn follow(&mut self, changed: Tell) -> Result<(), String>;
}

pub struct Line<Given, Said> {
    pub gives: Box<dyn Iterator<Item = Given> + Send>,
    pub takes: Box<dyn FnMut(Said) + Send>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Typed(Vec<u8>),
    Size(Size),
    Took(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    Bytes(Vec<u8>),
    OpeningWhole,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub program: String,
    pub folder: String,
    pub environment: BTreeMap<String, String>,
    pub labels: BTreeMap<String, String>,
    pub size: Size,
}

pub type Label<'a> = (&'a str, &'a str);

pub trait Sessions: Send + Sync {
    fn labelled(&self, label: Label<'_>) -> Result<Vec<Held>, String>;

    fn start(&self, start: &Start) -> Result<String, String>;

    fn follow(&self, label: Label<'_>) -> Result<Line<Vec<Held>, Said>, String>;

    fn open(&self, address: &str, size: Size) -> Result<Line<Drawn, Said>, String>;

    fn end(&self, address: &str) -> Result<(), String>;

    fn remove(&self, address: &str) -> Result<(), String>;

    fn tell(&self, address: &str, text: &str) -> Result<(), String>;

    fn label(&self, address: &str, label: Label<'_>) -> Result<(), String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSpace {
    NoProgram,
    Closed,
    NotMade,
}

pub trait Spaces: Send + Sync {
    fn named(&self, name: &str, folder: &str) -> Result<String, NoSpace>;
}

#[cfg(any(test, feature = "testing"))]
impl Spaces for Result<String, NoSpace> {
    fn named(&self, _: &str, _: &str) -> Result<String, NoSpace> {
        self.clone()
    }
}

#[cfg(any(test, feature = "testing"))]
#[derive(Default)]
pub struct CountedSecrets(std::cell::Cell<u8>);

#[cfg(any(test, feature = "testing"))]
impl Secrets for CountedSecrets {
    fn unguessable(&self) -> Result<[u8; 32], String> {
        self.0.set(self.0.get() + 1);
        Ok([self.0.get(); 32])
    }
}

#[cfg(any(test, feature = "testing"))]
#[derive(Default)]
pub struct HeldSessions {
    pub held: std::sync::Mutex<Vec<Held>>,
    pub started: std::sync::Mutex<Vec<Start>>,
    pub said: std::sync::Arc<std::sync::Mutex<Vec<Said>>>,
    pub told: std::sync::Mutex<Vec<String>>,
    pub missing: Option<String>,
}

#[cfg(any(test, feature = "testing"))]
impl HeldSessions {
    fn line<T: Send + 'static>(&self, given: T) -> Line<T, Said> {
        let said = self.said.clone();
        let takes = move |word| said.lock().expect("one thread").push(word);
        Line { gives: Box::new(std::iter::once(given)), takes: Box::new(takes) }
    }
}

#[cfg(any(test, feature = "testing"))]
impl Sessions for HeldSessions {
    fn labelled(&self, (name, value): Label<'_>) -> Result<Vec<Held>, String> {
        if let Some(why) = &self.missing {
            return Err(why.clone());
        }
        let held = self.held.lock().expect("one thread");
        Ok(held.iter().filter(|held| held.labels.get(name).is_some_and(|held| held == value)).cloned().collect())
    }

    fn start(&self, start: &Start) -> Result<String, String> {
        let mut started = self.started.lock().expect("one thread");
        started.push(start.clone());
        Ok(format!("t{}", started.len()))
    }

    fn follow(&self, label: Label<'_>) -> Result<Line<Vec<Held>, Said>, String> {
        self.labelled(label).map(|sessions| self.line(sessions))
    }

    fn open(&self, address: &str, _: Size) -> Result<Line<Drawn, Said>, String> {
        Ok(self.line(Drawn::Bytes(address.as_bytes().to_vec())))
    }

    fn end(&self, address: &str) -> Result<(), String> {
        let mut held = self.held.lock().expect("one thread");
        held.iter_mut()
            .filter(|held| held.address == address)
            .for_each(|held| held.doing = crate::session::Doing::Ended { well: false });
        Ok(())
    }

    fn remove(&self, address: &str) -> Result<(), String> {
        self.held.lock().expect("one thread").retain(|held| held.address != address);
        Ok(())
    }

    fn tell(&self, address: &str, text: &str) -> Result<(), String> {
        self.told.lock().expect("one thread").push(format!("{address}: {text}"));
        Ok(())
    }

    fn label(&self, address: &str, (name, value): Label<'_>) -> Result<(), String> {
        let mut held = self.held.lock().expect("one thread");
        for held in held.iter_mut().filter(|held| held.address == address) {
            held.labels.insert(name.to_owned(), value.to_owned());
        }
        Ok(())
    }
}
