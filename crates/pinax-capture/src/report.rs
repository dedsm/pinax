use std::fmt;

use jiff::Timestamp;
use pinax_kernel::date::{Date, LocalDateTime, UtcOffset};
use pinax_kernel::derived::{first_free, is_an_id};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use serde::{Deserialize, Serialize};
use strum::IntoStaticStr;
use toml::value::Datetime;

pub const REPORTS: &str = "reports";

const ID_LENGTH: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Kind {
    Fault,
    Wish,
    Around,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OneLine(String);

impl TryFrom<String> for OneLine {
    type Error = &'static str;

    fn try_from(text: String) -> Result<OneLine, &'static str> {
        if text.trim().is_empty() || text.contains(['\n', '\r']) {
            return Err("is one line, and not empty");
        }
        Ok(OneLine(text))
    }
}

impl From<OneLine> for String {
    fn from(OneLine(text): OneLine) -> String {
        text
    }
}

impl fmt::Display for OneLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(Timestamp);

const NO_MOMENT: &str = "is no moment: a day, a time and an offset";

impl TryFrom<String> for Moment {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Moment, &'static str> {
        text.parse().map(Moment).map_err(|_| NO_MOMENT)
    }
}

fn where_it_was(at: &Datetime) -> Option<LocalDateTime> {
    let (day, time) = (at.date?, at.time?);
    let day = Date::new(day.year.into(), day.month, day.day).ok()?;
    LocalDateTime::new(day, time.hour, time.minute, 0).ok()
}

impl From<Moment> for String {
    fn from(Moment(at): Moment) -> String {
        at.to_string()
    }
}

// D-110
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub at: Datetime,
    pub kind: Kind,
    pub text: OneLine,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<OneLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instead: Option<OneLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<OneLine>,
}

#[derive(Clone, Copy, Debug)]
pub struct Told<'a> {
    pub text: &'a str,
    pub used: Option<&'a str>,
    pub instead: Option<&'a str>,
}

fn one_line(what: &str, text: &str) -> Result<OneLine, Refusal> {
    OneLine::try_from(text.to_owned()).map_err(|why| Refusal::new(RefusalCode::BadValue, format!("{what} {why}")))
}

pub fn asked_for(wanted: Option<bool>) -> Result<(), Refusal> {
    let why = "reports are off: a person turns them on with pinax report --on";
    if wanted == Some(true) { Ok(()) } else { Err(Refusal::new(RefusalCode::ContextOff, why)) }
}

impl Report {
    pub fn new(now: LocalDateTime, offset: UtcOffset, kind: Kind, told: Told<'_>) -> Result<Report, Refusal> {
        let given = |what, text: Option<&str>| text.map(|text| one_line(what, text)).transpose();
        Ok(Report {
            at: format!("{now}{offset}").parse().expect("a clock's time is a date"),
            kind,
            text: one_line("a report's text", told.text)?,
            used: given("--used", told.used)?,
            instead: given("--instead", told.instead)?,
            page: None,
        })
    }

    pub fn about(self, page: Option<&str>) -> Result<Report, Refusal> {
        let page = page.map(|page| one_line("--page", page)).transpose()?;
        Ok(Report { page, ..self })
    }

    fn parse(text: &str) -> Result<(Moment, LocalDateTime, Report), String> {
        let report: Report = toml::from_str(text).map_err(|why| why.message().replace('\n', ", "))?;
        let at = Moment::try_from(report.at.to_string()).map_err(|why| format!("`at` {why}"))?;
        let written = where_it_was(&report.at).ok_or_else(|| format!("`at` {NO_MOMENT}"))?;
        Ok((at, written, report))
    }

    pub fn written(&self) -> String {
        toml::to_string(self).expect("texts and a moment are TOML")
    }

    pub fn next_id(&self, listed: &[RelPath]) -> String {
        first_free(&format!("pinax.report/1\0{}", self.at), ID_LENGTH, |id| ids(listed).any(|taken| taken == id))
    }
}

pub fn path(id: &str) -> RelPath {
    RelPath::new(&format!("{REPORTS}/{id}.toml")).expect("an id makes a store path")
}

fn id_of(path: &RelPath) -> Option<&str> {
    let id = path.as_str().strip_prefix(REPORTS)?.strip_prefix('/')?.strip_suffix(".toml")?;
    is_an_id(id, ID_LENGTH).then_some(id)
}

fn ids(listed: &[RelPath]) -> impl Iterator<Item = &str> {
    listed.iter().filter_map(id_of)
}

pub fn found(id: &str, listed: &[RelPath]) -> Result<RelPath, Refusal> {
    let is_there = ids(listed).any(|there| there == id);
    is_there.then(|| path(id)).ok_or_else(|| Refusal::new(RefusalCode::NotFound, format!("no report {id}")))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub id: String,
    pub moment: Moment,
    pub written: LocalDateTime,
    pub report: Report,
}

pub fn newest_first(listed: &[RelPath], files: &dyn StoreFiles) -> Result<Vec<Kept>, Refusal> {
    let (kept, unread) = those_that_read(listed, files);
    unread.into_iter().next().map_or(Ok(kept), Err)
}

pub fn those_that_read(listed: &[RelPath], files: &dyn StoreFiles) -> (Vec<Kept>, Vec<Refusal>) {
    let read = |id: &str| {
        let at = path(id);
        let refused = |why: String| Refusal::new(RefusalCode::BadValue, format!("{at}: {why}"));
        let text = files.read_text(&at).map_err(|why| refused(format!("cannot be read ({why})")))?;
        let (moment, written, report) = Report::parse(&text).map_err(refused)?;
        Ok(Kept { id: id.to_owned(), moment, written, report })
    };
    let (mut kept, mut unread) = (Vec::new(), Vec::new());
    for id in ids(listed) {
        match read(id) {
            Ok(report) => kept.push(report),
            Err(why) => unread.push(why),
        }
    }
    kept.sort_by(|one, other| other.moment.cmp(&one.moment).then_with(|| one.id.cmp(&other.id)));
    (kept, unread)
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;
    use proptest::prelude::*;

    use super::*;

    fn text() -> impl Strategy<Value = String> {
        "[ -~\\t\"'\\\\éß→]{0,24}[a-z]"
    }

    fn kind() -> impl Strategy<Value = Kind> {
        prop_oneof![Just(Kind::Fault), Just(Kind::Wish), Just(Kind::Around)]
    }

    fn at(text: &str) -> Datetime {
        text.parse().expect("a moment")
    }

    proptest! {
        #[test]
        fn a_report_s_file_is_read_as_it_was_written(
            (kind, text) in (kind(), text()),
            (used, instead) in (prop::option::of(text()), prop::option::of(text())),
            page in prop::option::of("[a-z/-]{1,12}"),
        ) {
            let one = |text: String| OneLine::try_from(text).expect("one line");
            let (text, used, instead, page) = (one(text), used.map(one), instead.map(one), page.map(one));
            let report = Report { at: at("2026-12-09T09:30:00+01:00"), kind, text, used, instead, page };
            prop_assert_eq!(Report::parse(&report.written()).map(|(.., read)| read), Ok(report));
        }
    }

    #[test]
    fn the_newest_is_first_by_the_moment_and_not_by_the_hour_it_was_there() {
        let mut files = MemoryStore::new();
        let mut listed = vec![RelPath::new("reports/notes.md").expect("a path"), path("toolong")];
        for (id, moment) in [
            ("aaaa", "2026-12-09T09:30:00+01:00"),
            ("bbbb", "2026-12-09T09:00:00+00:00"),
            ("0000", "2026-12-09T09:00:00+00:00"),
        ] {
            let text = format!("at = {moment}\nkind = \"wish\"\ntext = \"x\"\n");
            files = files.with(path(id), text.as_str());
            listed.push(path(id));
        }
        let ids = |kept: Vec<Kept>| kept.into_iter().map(|kept| kept.id).collect::<Vec<_>>();
        assert_eq!(newest_first(&listed, &files).map(ids), Ok(vec!["0000".into(), "bbbb".into(), "aaaa".into()]));
    }

    #[test]
    fn one_that_does_not_read_takes_no_other_with_it() {
        let text = "at = 2026-12-09T09:30:00+01:00\nkind = \"wish\"\ntext = \"x\"\n";
        let files = MemoryStore::new().with(path("0000"), "text = 3").with(path("aaaa"), text);
        let (kept, unread) = those_that_read(&[path("0000"), path("aaaa")], &files);
        let hours = kept.iter().map(|kept| (kept.id.as_str(), kept.written.to_string())).collect::<Vec<_>>();
        assert_eq!((hours, unread.len()), (vec![("aaaa", "2026-12-09T09:30:00".to_owned())], 1));
    }

    #[test]
    fn none_is_asked_for_until_a_person_says_so() {
        assert_eq!(asked_for(Some(true)), Ok(()));
        for wanted in [None, Some(false)] {
            assert_eq!(asked_for(wanted).map_err(|refusal| refusal.code()), Err(RefusalCode::ContextOff));
        }
    }

    #[test]
    fn a_file_that_is_no_report_is_said_with_why() {
        for (text, why) in [
            ("at = 2026-12-09\nkind = \"wish\"\ntext = \"x\"\n", "`at` is no moment"),
            ("at = 2026-12-09T09:00:00\nkind = \"wish\"\ntext = \"x\"\n", "`at` is no moment"),
            ("at = 0000-01-01T00:00:00Z\nkind = \"wish\"\ntext = \"x\"\n", "`at` is no moment"),
            ("at = 2026-12-09T09:00:00Z\nkind = \"wish\"\ntext = \"\"\n", "is one line, and not empty"),
            ("at = 2026-12-09T09:00:00Z\nkind = \"wish\"\ntext = \"a\\nb\"\n", "is one line, and not empty"),
            ("at = 2026-12-09T09:00:00Z\nkind = \"bug\"\ntext = \"x\"\n", "unknown variant `bug`"),
        ] {
            let files = MemoryStore::new().with(path("0000"), text);
            let refusal = newest_first(&[path("0000")], &files).expect_err("refused");
            assert!(refusal.message().starts_with(&format!("reports/0000.toml: {why}")), "{refusal}");
        }
    }
}
