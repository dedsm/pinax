use std::fmt;

use strum::{Display, IntoStaticStr, VariantArray};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, IntoStaticStr, Display)]
pub enum RefusalCode {
    NoStore,
    NotARepository,
    StoreLocked,
    StorePlain,
    UnlockInProgress,
    KeyUnavailable,
    NotFound,
    Ambiguous,
    InvalidSlug,
    PageExists,
    StemClash,
    NoFrontmatter,
    InvalidPage,
    FieldNotSettable,
    BadValue,
    ContextOff,
    ConfigInvalid,
    VersionSkew,
    DirtyTree,
    ForeignStaged,
    NothingToCommit,
    RelatedUnchecked,
    FixedClockCommit,
    RealStoreGuard,
    GateFailed,
    MissingArgument,
    PortTaken,
}

impl RefusalCode {
    pub const fn exit_status(self) -> u8 {
        1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: RefusalCode,
    message: String,
}

impl Refusal {
    pub fn new(code: RefusalCode, message: impl Into<String>) -> Refusal {
        Refusal { code, message: message.into() }
    }

    pub fn code(&self) -> RefusalCode {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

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
    fn every_refusal_exits_1() {
        for code in RefusalCode::VARIANTS {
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
