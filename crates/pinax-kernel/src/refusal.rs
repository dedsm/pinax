//! Refusals: why a command stops without doing its work, as a code from one enum and the message that says what to
//! do instead (the glossary's "Refusal codes"). Each context raises the codes of the facts it owns; the composition
//! root prints the message and exits with the code's status.

use std::fmt;

/// Declares `RefusalCode` once: its variants, `ALL` and each code's name, from one list.
macro_rules! refusal_codes {
    ($($(#[$doc:meta])* $code:ident,)+) => {
        /// A published refusal code (the glossary's `kernel::refusal::RefusalCode`).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum RefusalCode {
            $($(#[$doc])* $code,)+
        }

        impl RefusalCode {
            /// Every code, in the glossary's order.
            pub const ALL: &'static [RefusalCode] = &[$(RefusalCode::$code,)+];

            /// The code's published name, as the glossary writes it.
            pub const fn name(self) -> &'static str {
                match self {
                    $(RefusalCode::$code => stringify!($code),)+
                }
            }
        }
    };
}

refusal_codes! {
    /// No store where the run looked (or no home to find the default one in).
    NoStore,
    /// The store is not a git repository.
    NotARepository,
    /// The store is locked: its files are still git-crypt's ciphertext.
    StoreLocked,
    /// The store is plain: git-crypt is not set up where it should be.
    StorePlain,
    /// Another run is unlocking the store.
    UnlockInProgress,
    /// The key that unlocks the store is not available.
    KeyUnavailable,
    /// No page answers to the reference.
    NotFound,
    /// More than one page answers to the reference.
    Ambiguous,
    /// The slug is not one a page may have.
    InvalidSlug,
    /// A page already has that path.
    PageExists,
    /// Another page already has that file name.
    StemClash,
    /// The page has no frontmatter.
    NoFrontmatter,
    /// The page breaks the schema.
    InvalidPage,
    /// The field cannot be set by hand.
    FieldNotSettable,
    /// A value outside what its field, flag or variable accepts.
    BadValue,
    /// The command belongs to a context switched off.
    ContextOff,
    /// The store's configuration is invalid.
    ConfigInvalid,
    /// The store is newer than this CLI.
    VersionSkew,
    /// The working tree has changes the command would not keep apart.
    DirtyTree,
    /// Paths staged that the commit does not own.
    ForeignStaged,
    /// Plaintext staged for a path that must be encrypted.
    PlaintextStaged,
    /// Nothing to commit.
    NothingToCommit,
    /// A commit under the fixed clock, which the store has not allowed.
    FixedClockCommit,
    /// The fixed clock is in force and the store is the default one.
    RealStoreGuard,
    /// The commit gate found errors.
    GateFailed,
    /// An argument the command needs is missing or empty.
    MissingArgument,
}

impl RefusalCode {
    /// The exit status of a run refused with this code: 1, for every code (the glossary's exit statuses).
    pub const fn exit_status(self) -> u8 {
        1
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A refusal: its code, and the message the person reads, which names the remedy (brain v22's text, renamed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: RefusalCode,
    message: String,
}

impl Refusal {
    /// A refusal with `code`, saying `message`.
    pub fn new(code: RefusalCode, message: impl Into<String>) -> Refusal {
        Refusal { code, message: message.into() }
    }

    /// Its code.
    pub fn code(&self) -> RefusalCode {
        self.code
    }

    /// What it says, with its remedy.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The exit status of the run it stops: its code's.
    pub fn exit_status(&self) -> u8 {
        self.code.exit_status()
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_code_is_named_as_written() {
        assert_eq!(RefusalCode::ALL.len(), 26);
        for code in RefusalCode::ALL {
            assert_eq!(code.name(), format!("{code:?}"));
        }
        assert_eq!(RefusalCode::ALL.first(), Some(&RefusalCode::NoStore));
        assert_eq!(RefusalCode::ALL.last(), Some(&RefusalCode::MissingArgument));
    }

    #[test]
    fn every_refusal_exits_1() {
        for code in RefusalCode::ALL {
            assert_eq!(code.exit_status(), 1, "{code}");
            assert_eq!(Refusal::new(*code, "why").exit_status(), 1, "{code}");
        }
    }

    #[test]
    fn a_refusal_says_its_message() {
        let r = Refusal::new(RefusalCode::MissingArgument, "--store needs a path");
        assert_eq!(r.to_string(), "--store needs a path");
        assert_eq!((r.code(), r.message()), (RefusalCode::MissingArgument, "--store needs a path"));
    }
}
