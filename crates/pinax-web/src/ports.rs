use std::collections::BTreeMap;

use crate::session::{Session, Size};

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
    fn labelled(&self, label: Label<'_>) -> Result<Vec<Session>, String>;

    fn start(&self, start: &Start) -> Result<String, String>;

    fn follow(&self, label: Label<'_>) -> Result<Line<Vec<Session>, Said>, String>;

    fn open(&self, address: &str, size: Size) -> Result<Line<Drawn, Said>, String>;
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
    pub held: std::sync::Mutex<Vec<(Session, BTreeMap<String, String>)>>,
    pub started: std::sync::Mutex<Vec<Start>>,
    pub said: std::sync::Arc<std::sync::Mutex<Vec<Said>>>,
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
    fn labelled(&self, (name, value): Label<'_>) -> Result<Vec<Session>, String> {
        if let Some(why) = &self.missing {
            return Err(why.clone());
        }
        let held = self.held.lock().expect("one thread");
        let its = held.iter().filter(|(_, labels)| labels.get(name).is_some_and(|held| held == value));
        Ok(its.map(|(session, _)| session.clone()).collect())
    }

    fn start(&self, start: &Start) -> Result<String, String> {
        let mut started = self.started.lock().expect("one thread");
        started.push(start.clone());
        Ok(format!("t{}", started.len()))
    }

    fn follow(&self, label: Label<'_>) -> Result<Line<Vec<Session>, Said>, String> {
        self.labelled(label).map(|sessions| self.line(sessions))
    }

    fn open(&self, address: &str, _: Size) -> Result<Line<Drawn, Said>, String> {
        Ok(self.line(Drawn::Bytes(address.as_bytes().to_vec())))
    }
}
