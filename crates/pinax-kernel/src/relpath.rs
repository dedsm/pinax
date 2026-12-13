//! Store-relative paths.
//!
//! The store's root is a value inside the adapters, built once at the composition root; the domain names a file of
//! the store only by its path from that root: brain's POSIX `rel` strings (`projects/p1.md`, `.brain-version`), made a
//! type so an absolute path or one that climbs out of the store cannot be written.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

/// A path inside the store, relative to its root: `/`-separated segments, none empty, `.` or `..`, with no NUL.
///
/// Built from text by `RelPath::new`, which reads `.` and repeated slashes away and refuses what would leave the
/// store; a constant is `RelPath::from_static`, checked when it is compiled. The derived ordering is the text's.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelPath(Cow<'static, str>);

/// Why text is not a store-relative path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelPathError {
    /// Nothing is left once `.` and empty segments are read away: the store's root, not a file in it.
    Empty,
    /// It starts at the file system's root.
    Absolute,
    /// A `..` segment: it would climb out of the store.
    ParentDir,
    /// A NUL byte, which no file name holds.
    Nul,
}

/// Whether `s` is already in a `RelPath`'s form, and why not: the one rule both constructors keep.
const fn check_normal(s: &str) -> Result<(), RelPathError> {
    let b = s.as_bytes();
    if b.is_empty() {
        return Err(RelPathError::Empty);
    }
    if b[0] == b'/' {
        return Err(RelPathError::Absolute);
    }
    let mut start = 0;
    let mut i = 0;
    while i <= b.len() {
        if i == b.len() || b[i] == b'/' {
            let len = i - start;
            let dots = (len == 1 && b[start] == b'.') || (len == 2 && b[start] == b'.' && b[start + 1] == b'.');
            if len == 2 && dots {
                return Err(RelPathError::ParentDir);
            }
            if len == 0 || dots {
                return Err(RelPathError::Empty);
            }
            start = i + 1;
        } else if b[i] == 0 {
            return Err(RelPathError::Nul);
        }
        i += 1;
    }
    Ok(())
}

impl RelPath {
    /// The path `text` names, from the store's root: `.` segments and repeated or trailing slashes read away, as
    /// brain's `Path` reads them; an absolute path, a `..` segment, a NUL or nothing left is refused.
    pub fn new(text: &str) -> Result<RelPath, RelPathError> {
        if text.starts_with('/') {
            return Err(RelPathError::Absolute);
        }
        if text.contains('\0') {
            return Err(RelPathError::Nul);
        }
        let mut segments = Vec::new();
        for segment in text.split('/') {
            match segment {
                "" | "." => {}
                ".." => return Err(RelPathError::ParentDir),
                s => segments.push(s),
            }
        }
        let joined = segments.join("/");
        check_normal(&joined)?;
        Ok(RelPath(Cow::Owned(joined)))
    }

    /// A path written in the code, already in normal form (no empty, `.` or `..` segment, no leading slash): a
    /// constant that breaks the rule fails to compile.
    pub const fn from_static(text: &'static str) -> RelPath {
        match check_normal(text) {
            Ok(()) => RelPath(Cow::Borrowed(text)),
            Err(_) => panic!("not a normal store-relative path"),
        }
    }

    /// The path's text: `/`-separated, from the store's root.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for RelPath {
    type Err = RelPathError;

    fn from_str(s: &str) -> Result<RelPath, RelPathError> {
        RelPath::new(s)
    }
}

impl AsRef<str> for RelPath {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for RelPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RelPathError::Empty => "names no file in the store",
            RelPathError::Absolute => "is absolute, not relative to the store",
            RelPathError::ParentDir => "climbs out of the store (`..`)",
            RelPathError::Nul => "holds a NUL byte",
        })
    }
}

impl std::error::Error for RelPathError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_and_repeated_slashes_are_read_away() {
        for (text, want) in [
            ("projects/p1.md", "projects/p1.md"),
            ("./projects//p1.md", "projects/p1.md"),
            ("raw/inbox/", "raw/inbox"),
            (".pinax-version", ".pinax-version"),
            ("a/./b/.", "a/b"),
            ("...", "..."),
            ("..x/x..", "..x/x.."),
        ] {
            assert_eq!(RelPath::new(text).map(|p| p.to_string()), Ok(want.to_owned()), "{text:?}");
        }
    }

    #[test]
    fn what_leaves_the_store_is_refused() {
        for (text, why) in [
            ("", RelPathError::Empty),
            (".", RelPathError::Empty),
            ("./", RelPathError::Empty),
            ("//", RelPathError::Absolute),
            ("/etc/passwd", RelPathError::Absolute),
            ("..", RelPathError::ParentDir),
            ("a/../b", RelPathError::ParentDir),
            ("a/..", RelPathError::ParentDir),
            ("a\0b", RelPathError::Nul),
        ] {
            assert_eq!(RelPath::new(text), Err(why), "{text:?}");
        }
    }

    #[test]
    fn a_constant_is_the_path_new_reads() {
        const STAMP: RelPath = RelPath::from_static(".pinax-version");
        assert_eq!(Ok(STAMP), RelPath::new(".pinax-version"));
        assert_eq!(RelPath::from_static("a/b").as_str(), "a/b");
    }

    #[test]
    fn only_normal_text_is_normal() {
        for text in ["a/", "a//b", "./a", "a/.", "a/../b", "/a", "", "a\0"] {
            assert!(check_normal(text).is_err(), "{text:?}");
        }
    }

    #[test]
    #[should_panic(expected = "not a normal store-relative path")]
    fn a_constant_out_of_form_is_refused() {
        let text = String::from("a//b").leak();
        let _ = RelPath::from_static(text);
    }
}
