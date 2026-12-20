//! The token table (brain.py 7963–7995 `TOKEN_TABLE`, 8514–8518 `_token`): every signal a briefing can raise, its
//! class and its remedy, declared once. Its order is the order tokens are reported in. A workload token has a section
//! of the day that shows its items.

use strum::{IntoStaticStr, VariantArray};

/// Who a token is for: the store's upkeep, or the work itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "lowercase")]
pub enum Class {
    Store,
    Workload,
}

impl Class {
    /// Every class, in its order.
    pub fn all() -> &'static [Class] {
        Class::VARIANTS
    }

    /// As the contracts name it.
    pub fn name(self) -> &'static str {
        self.into()
    }
}

/// A token's key, in the table's order: the order tokens are reported in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Key {
    VersionDrift,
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
    Dstask,
    DstaskUnmatched,
    Clock,
    Hooks,
    Locked,
    Encryption,
}

impl Key {
    /// As the contracts name it.
    pub fn name(self) -> &'static str {
        self.into()
    }

    /// Its class and its remedy (brain's `TOKEN_TABLE`, renamed by the glossary). `behind` and `ahead` name the
    /// store in the remedy their token is given.
    pub fn row(self) -> (Class, &'static str) {
        use Class::{Store, Workload};
        match self {
            Key::VersionDrift => (Store, "run `pinax sync`"),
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
            Key::Dstask => (Store, "check dstask and DSTASK_GIT_REPO"),
            Key::DstaskUnmatched => (Store, "add the person's tag: dstask <id> modify +<tag>"),
            Key::Clock => (Store, pinax_activity::clock::REMEDY),
            Key::Hooks => (Store, "run `pinax hooks --install`"),
            Key::Locked => (Store, "pinax encrypt --unlock (needs your GPG key)"),
            Key::Encryption => (Store, "pinax encrypt --status"),
        }
    }
}

/// A signal raised: its key, how many things it counts, what it says, the line it adds to the Workload line, and its
/// remedy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub key: Key,
    pub count: usize,
    pub detail: String,
    /// What it adds to the Workload line (its detail unless it says it shorter).
    pub line: String,
    pub remedy: String,
}

impl Token {
    /// Token `key` counting `count`, saying `detail`, with its table's remedy (brain's `_token`).
    pub fn new(key: Key, count: usize, detail: String) -> Token {
        Token { key, count, line: detail.clone(), detail, remedy: key.row().1.to_owned() }
    }

    /// The same token, adding `line` to the Workload line in place of its detail.
    pub fn with_line(self, line: String) -> Token {
        Token { line, ..self }
    }

    /// Its class.
    pub fn class(&self) -> Class {
        self.key.row().0
    }
}

/// The workload tokens a context raises beside the briefing's own (the Meetings context's `meetings`): the day and
/// health read them through this port, so Attention never depends on the context.
pub trait TokenSource {
    fn tokens(&self) -> Vec<Token>;
}

/// `tokens` in the table's order.
pub fn sorted(mut tokens: Vec<Token>) -> Vec<Token> {
    tokens.sort_by_key(|t| t.key);
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_are_named_as_brain_names_them_in_its_order() {
        let names: Vec<&str> = Key::VARIANTS.iter().map(|k| k.name()).collect();
        assert_eq!(names[..4], ["version_drift", "overdue", "quiet", "goals"]);
        assert_eq!(names.last(), Some(&"encryption"));
        assert_eq!(Key::DstaskUnmatched.name(), "dstask_unmatched");
        assert_eq!(names.len(), 27);
    }

    #[test]
    fn the_workload_tokens_are_brains_eight() {
        let workload: Vec<&str> =
            Key::VARIANTS.iter().filter(|k| k.row().0 == Class::Workload).map(|k| k.name()).collect();
        assert_eq!(workload, ["overdue", "quiet", "goals", "owed", "due_soon", "meetings", "review_missing", "limit"]);
    }
}
