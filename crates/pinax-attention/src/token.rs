use pinax_lifecycle::version::{Behind, SYNC};
use strum::{IntoStaticStr, VariantArray};

use crate::briefing::SourceName;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Class {
    Store,
    Workload,
}

impl Class {
    pub fn all() -> &'static [Class] {
        Class::VARIANTS
    }

    pub fn name(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Key {
    VersionDrift,
    ManualBehind,
    PinaxBehind,
    News,
    Overdue,
    Quiet,
    Goals,
    Unverified,
    Inbox,
    LogQuiet,
    LogSize,
    Undigested,
    DigestDrift,
    Unreadable,
    Links,
    NowRot,
    Behind,
    Ahead,
    Config,
    Owed,
    DueSoon,
    Meetings,
    ReviewMissing,
    Limit,
    Tasks,
    TasksUnmatched,
    Clock,
    Hooks,
    Locked,
    Encryption,
}

impl Key {
    pub fn name(self) -> &'static str {
        self.into()
    }

    pub fn row(self) -> (Class, &'static str) {
        use Class::{Store, Workload};
        match self {
            Key::VersionDrift => (Store, SYNC),
            Key::ManualBehind => (Store, Behind::Manual.remedy()),
            Key::PinaxBehind => (Store, Behind::Pinax.remedy()),
            Key::News => (Store, SYNC),
            Key::Overdue => (Workload, "re-date it or finish it: pinax day"),
            Key::Quiet => (Workload, "touch it or park it: pinax set <page> status planned"),
            Key::Goals => (Workload, "give the goal live work or re-plan it: pinax review"),
            Key::Unverified => (Store, "check its claims, then pinax set <page> verified <today>"),
            Key::Inbox => (Store, "process it: /pinax"),
            Key::LogQuiet => (Store, "log what moved: pinax log"),
            Key::LogSize => (Store, "run `pinax rotate-log`"),
            Key::Undigested => (Store, "digest it: pinax new resource <slug> --digest-of <file>"),
            Key::DigestDrift => (Store, "run `pinax check`"),
            Key::Unreadable => (Store, "fix or move the file: pinax check"),
            Key::Links => (Store, "run `pinax links`"),
            Key::NowRot => (Store, "rewrite mocs/now.md"),
            Key::Behind => (Store, "pull --rebase in the store before writing"),
            Key::Ahead => (Store, "push the store"),
            Key::Config => (Store, "run `pinax config --check`"),
            Key::Owed => (Workload, "answer or renegotiate it: pinax day"),
            Key::DueSoon => (Workload, "plan it: pinax day"),
            Key::Meetings => (Workload, "hold or re-plan it: pinax meet <person>"),
            Key::ReviewMissing => (Workload, "create the page: pinax perf --new [<person>]"),
            Key::Limit => (Workload, "park one: pinax set <page> status planned"),
            Key::Tasks => (Store, "pinax task list"),
            Key::TasksUnmatched => (Store, "pinax task set <id> --untag <old> --tag <new>"),
            Key::Clock => (Store, pinax_activity::clock::REMEDY),
            Key::Hooks => (Store, "run `pinax hooks --install`"),
            Key::Locked => (Store, "pinax encrypt --unlock"),
            Key::Encryption => (Store, "pinax encrypt --status"),
        }
    }

    pub fn source(self) -> Option<SourceName> {
        match self {
            Key::Tasks | Key::TasksUnmatched => Some(SourceName::Tasks),
            Key::Hooks => Some(SourceName::Git),
            Key::Behind | Key::Ahead => Some(SourceName::Remote),
            Key::Locked | Key::Encryption => Some(SourceName::Encryption),
            Key::Clock => Some(SourceName::Clock),
            Key::VersionDrift
            | Key::ManualBehind
            | Key::PinaxBehind
            | Key::News
            | Key::Overdue
            | Key::Quiet
            | Key::Goals
            | Key::Unverified
            | Key::Inbox
            | Key::LogQuiet
            | Key::LogSize
            | Key::Undigested
            | Key::DigestDrift
            | Key::Unreadable
            | Key::Links
            | Key::NowRot
            | Key::Config
            | Key::Owed
            | Key::DueSoon
            | Key::Meetings
            | Key::ReviewMissing
            | Key::Limit => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhySync {
    Form,
    Manual,
    News,
    GitFiles,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub key: Key,
    pub count: usize,
    pub detail: String,
    pub line: String,
    pub remedy: String,
    pub sync: Option<WhySync>,
}

impl Token {
    pub fn new(key: Key, count: usize, detail: String) -> Token {
        Token { key, count, line: detail.clone(), detail, remedy: key.row().1.to_owned(), sync: None }
    }

    pub fn with_line(self, line: String) -> Token {
        Token { line, ..self }
    }

    pub fn class(&self) -> Class {
        self.key.row().0
    }

    pub fn asks_for_a_sync(self, why: WhySync) -> Token {
        Token { sync: Some(why), ..self }
    }
}

pub trait TokenSource {
    fn tokens(&self) -> Vec<Token>;
}

pub fn sorted(mut tokens: Vec<Token>) -> Vec<Token> {
    tokens.sort_by_key(|t| t.key);
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_has_its_published_name_in_order() {
        let names: Vec<&str> = Key::VARIANTS.iter().map(|k| k.name()).collect();
        assert_eq!(names[..5], ["version_drift", "manual_behind", "pinax_behind", "news", "overdue"]);
        assert_eq!(names.last(), Some(&"encryption"));
        assert_eq!(Key::TasksUnmatched.name(), "tasks_unmatched");
        assert_eq!(names.len(), 30);
    }

    #[test]
    fn the_workload_tokens_are_eight() {
        let workload: Vec<&str> =
            Key::VARIANTS.iter().filter(|k| k.row().0 == Class::Workload).map(|k| k.name()).collect();
        assert_eq!(workload, ["overdue", "quiet", "goals", "owed", "due_soon", "meetings", "review_missing", "limit"]);
    }
}
