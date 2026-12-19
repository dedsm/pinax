//! The slug a new page is named by (brain.py 4257–4275, 4289–4293): its path under its kind's bucket, less `.md`.
//!
//! A slug may carry directories (`scripts/deploy`), as the store grows them. It is whitelisted part by part rather
//! than blacklisted: each part starts with a letter or a digit and holds only letters, digits, `.`, `_` and `-`
//! (ASCII), so `..`, a hidden name, a space or a backslash never becomes a file name. Read as brain's `pathlib` reads
//! it: an absolute slug is refused, slashes at its end, repeated slashes and `.` parts drop away.

use std::fmt;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};

/// A valid slug: one part or more, each in the whitelist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slug {
    parts: Vec<String>,
}

/// Whether `part` is one a slug may hold: `[A-Za-z0-9][A-Za-z0-9._-]*`.
fn allowed(part: &str) -> bool {
    let mut chars = part.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The length of a `YYYY-MM-DD-` prefix (brain's `\d{4}-\d{2}-\d{2}-`), when `part` starts with one.
fn date_prefix(part: &str) -> Option<usize> {
    let b = part.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    let dash = |i: usize| b.get(i) == Some(&b'-');
    (digits(0..4) && dash(4) && digits(5..7) && dash(7) && digits(8..10) && dash(10)).then_some(11)
}

/// Python's `str.title()` on ASCII text: a letter after a letter is lower case, any other letter upper case.
fn title_case(text: &str) -> String {
    let mut after_letter = false;
    text.chars()
        .map(|c| {
            let c = if after_letter { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() };
            after_letter = c.is_ascii_alphabetic();
            c
        })
        .collect()
}

impl Slug {
    /// The slug `text` names, or InvalidSlug, `text` quoted as given.
    pub fn parse(text: &str) -> Result<Slug, Refusal> {
        let invalid = || Refusal::new(RefusalCode::InvalidSlug, format!("invalid slug '{text}'"));
        if text.starts_with('/') {
            return Err(invalid());
        }
        let parts: Vec<String> = text.split('/').filter(|p| !p.is_empty() && *p != ".").map(str::to_owned).collect();
        if parts.is_empty() || !parts.iter().all(|p| allowed(p)) {
            return Err(invalid());
        }
        Ok(Slug { parts })
    }

    /// Its last part: the page's file name less `.md`, its stem.
    pub fn stem(&self) -> &str {
        self.parts.last().map_or("", String::as_str)
    }

    /// The same slug, its last part dated `today` unless it is dated already: an event is a point in time, so its
    /// file name carries the date, where a living page's must not.
    pub fn dated(mut self, today: Date) -> Slug {
        if let Some(last) = self.parts.last_mut()
            && date_prefix(last).is_none()
        {
            *last = format!("{today}-{last}");
        }
        self
    }

    /// The title a page named by it gets when none is given: its stem less a date prefix, dashes made spaces, in
    /// title case (the date is the file name's job, not the title's).
    pub fn title(&self) -> String {
        let stem = self.stem();
        let stem = &stem[date_prefix(stem).unwrap_or(0)..];
        title_case(&stem.replace('-', " "))
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.parts.join("/"))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn slug(text: &str) -> Result<String, String> {
        Slug::parse(text).map(|s| s.to_string()).map_err(|r| r.to_string())
    }

    #[test]
    fn a_slug_is_read_as_a_path() {
        assert_eq!(slug("a/b"), Ok("a/b".to_owned()));
        assert_eq!(slug("a//b/./c/"), Ok("a/b/c".to_owned()));
        assert_eq!(slug("./x"), Ok("x".to_owned()));
        assert_eq!(slug("v1.2_x-y"), Ok("v1.2_x-y".to_owned()));
        for bad in ["", ".", "/", "/a", "..", "a/../b", ".h", "-a", "_a", "a b", "a\\b", "é", "a/"] {
            let want = if bad == "a/" { Ok("a".to_owned()) } else { Err(format!("invalid slug '{bad}'")) };
            assert_eq!(slug(bad), want, "{bad:?}");
        }
        let refused = Slug::parse("..").map_err(|r| r.code());
        assert_eq!(refused, Err(RefusalCode::InvalidSlug));
    }

    #[test]
    fn an_event_s_slug_takes_the_date_once() {
        let today: Date = "2026-01-15".parse().expect("a date");
        let dated = |text: &str| Slug::parse(text).expect("a slug").dated(today).to_string();
        assert_eq!(dated("trip/standup"), "trip/2026-01-15-standup");
        assert_eq!(dated("2025-12-31-retro"), "2025-12-31-retro");
        assert_eq!(dated("2025-12-31"), "2026-01-15-2025-12-31", "a date with no name after it is no prefix");
    }

    #[test]
    fn the_title_is_python_s_title_case_of_the_stem() {
        let title = |text: &str| Slug::parse(text).expect("a slug").title();
        assert_eq!(title("project-x"), "Project X");
        assert_eq!(title("a/v2x-it_s-OK"), "V2X It_S Ok");
        assert_eq!(title("2026-01-15-standup"), "Standup");
        assert_eq!(title("x.y"), "X.Y");
    }

    proptest! {
        #[test]
        fn a_parsed_slug_reads_back_as_itself(text in "[A-Za-z0-9._/ -]{0,24}") {
            if let Ok(parsed) = Slug::parse(&text) {
                let again = Slug::parse(&parsed.to_string()).expect("a slug reads back");
                prop_assert_eq!(&again, &parsed);
                prop_assert!(parsed.parts.iter().all(|p| allowed(p) && p != "." && p != ".."));
            }
        }
    }
}
