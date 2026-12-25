use std::fmt;

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::page::is_slug_part as allowed;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slug {
    parts: Vec<String>,
}

pub(crate) fn date_prefix(part: &str) -> Option<usize> {
    let b = part.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    let dash = |i: usize| b.get(i) == Some(&b'-');
    (digits(0..4) && dash(4) && digits(5..7) && dash(7) && digits(8..10) && dash(10)).then_some(11)
}

pub(crate) fn title_case(text: &str) -> String {
    let mut after_letter = false;
    text.chars()
        .map(|c| {
            let c = if after_letter { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() };
            after_letter = c.is_ascii_alphabetic();
            c
        })
        .collect()
}

const LONGEST: usize = 60;

const UNNAMED: &str = "project";

fn is_latin(letter: char) -> bool {
    letter.is_ascii() || matches!(letter, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
}

// D-063
fn plain(title: &str) -> String {
    let letters = title.chars().filter(|letter| !matches!(letter, '\u{300}'..='\u{36f}'));
    let plain = |letter: char| {
        let written = Some(letter).filter(|letter| is_latin(*letter)).and_then(deunicode::deunicode_char);
        written.filter(|written| written.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or(" ")
    };
    letters.map(plain).collect::<String>().to_ascii_lowercase()
}

pub fn named_after(title: &str) -> String {
    let title = plain(title);
    let mut name = String::new();
    for word in title.split_whitespace() {
        let longer = if name.is_empty() { word.to_owned() } else { format!("{name}-{word}") };
        if longer.len() > LONGEST {
            break;
        }
        name = longer;
    }
    if name.is_empty() { UNNAMED.to_owned() } else { name }
}

impl Slug {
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

    pub fn parts(&self) -> &[String] {
        &self.parts
    }

    pub fn stem(&self) -> &str {
        self.parts.last().map_or("", String::as_str)
    }

    pub fn dated(mut self, today: Date) -> Slug {
        if let Some(last) = self.parts.last_mut()
            && date_prefix(last).is_none()
        {
            *last = format!("{today}-{last}");
        }
        self
    }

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
    fn a_title_names_its_page_in_plain_letters_cut_at_a_whole_word() {
        for (title, name) in [
            ("Kaj für Østrand, zwei Wochen?", "kaj-fur-ostrand-zwei-wochen"),
            ("--Cafe\u{301}/Straße & Æsir--", "cafe-strasse-aesir"),
            ("version 2.0 – don't", "version-2-0-don-t"),
            ("桟橋 pier", "pier"),
            ("  Łódź & Straße: naïve/été  ", "lodz-strasse-naive-ete"),
            (
                "Write down everything that the carpenter told us about the timberwork of the hull",
                "write-down-everything-that-the-carpenter-told-us-about-the",
            ),
            ("…", "project"),
            ("桟橋?!", "project"),
            ("", "project"),
        ] {
            assert_eq!(named_after(title), name, "{title}");
        }
        assert_eq!(named_after(&format!("{} b", "a".repeat(60))), "a".repeat(60));
        assert_eq!(named_after(&format!("{} bc", "a".repeat(58))), "a".repeat(58));
        assert_eq!(named_after(&"a".repeat(61)), "project");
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
    fn the_title_is_the_stem_in_title_case() {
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
