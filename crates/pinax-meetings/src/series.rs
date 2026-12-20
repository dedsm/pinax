//! The series shape of `new resource --series --with P [--cadence --grace-days --dstask-tag]` (brain.py 4216–4256,
//! `cmd_new`'s series branch): a recurring 1:1 or group meeting, `active` unless a status is given, titled "Meeting
//! series" unless a title is, never `started` (it is no work in flight), named by a neutral id and never by a slug.
//! The flags are checked in brain's order and each shape field coerced as `set` coerces it.

use pinax_kernel::date::{Date, LocalDateTime};
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_pages::fields::{coerce, field};
use pinax_pages::new::{NewError, Store};
use pinax_pages::page::Value;
use pinax_pages::schema::{Kind, ShapeTag, Status};
use pinax_pages::shapes::ShapeCreator;

use crate::neutral::{derive, taken};

/// The series flags of `new`, as given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flags<'a> {
    /// `--series`.
    pub series: bool,
    /// `--with`: a person, or a comma list of them.
    pub with: Option<&'a str>,
    pub cadence: Option<&'a str>,
    pub grace_days: Option<&'a str>,
    pub dstask_tag: Option<&'a str>,
}

/// A BadValue refusal saying `why`.
fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

/// The series `flags` ask `new <kind>` for, created at `at` (today `today`), or none when `--series` is not given;
/// refused, in brain's order, when it is asked of a kind but a resource, when a series flag comes without it, when
/// it has no `--with`, and when a value is one its field refuses.
pub fn asked(kind: Kind, flags: &Flags<'_>, at: LocalDateTime, today: Date) -> Result<Option<Series>, Refusal> {
    if flags.series && kind != Kind::Resource {
        return Err(bad("--series applies to `new resource`"));
    }
    let optional = [
        ("cadence", "--cadence", flags.cadence),
        ("grace_days", "--grace-days", flags.grace_days),
        ("dstask_tag", "--dstask-tag", flags.dstask_tag),
    ];
    if !flags.series {
        if let Some(flag) = std::iter::once(("with", "--with", flags.with))
            .chain(optional)
            .find_map(|(_, flag, given)| given.map(|_| flag))
        {
            return Err(bad(format!("{flag} applies to --series")));
        }
        return Ok(None);
    }
    let Some(with) = flags.with.filter(|w| !w.is_empty()) else {
        return Err(bad("--series needs --with <person> (a comma list for a group)"));
    };
    let shaped = |name: &str, value: &str| {
        let f = field(name).unwrap_or_else(|| unreachable!("{name} is a field of the registry"));
        coerce(f, value, today)
    };
    let mut fields = vec![("with", shaped("with", with)?)];
    for (name, _, given) in optional {
        if let Some(value) = given {
            fields.push((name, shaped(name, value)?));
        }
    }
    Ok(Some(Series { fields, at }))
}

/// A series to create: its shape fields, coerced, and when it is created.
#[derive(Clone, Debug)]
pub struct Series {
    fields: Vec<(&'static str, Value)>,
    at: LocalDateTime,
}

impl ShapeCreator for Series {
    fn tag(&self) -> ShapeTag {
        ShapeTag::Series
    }

    fn default_status(&self) -> Option<Status> {
        Some(Status::Active)
    }

    fn fields(&self, _store: &Store<'_>) -> Result<Vec<(&'static str, Value)>, NewError> {
        Ok(self.fields.clone())
    }

    fn slug(&self, given: &str, store: &Store<'_>) -> Result<Option<String>, NewError> {
        if !given.is_empty() {
            return Err(bad("a sensitive page gets a neutral ID: omit the slug").into());
        }
        Ok(Some(derive(ShapeTag::Series.name(), self.at, &taken(store.listed))))
    }

    fn title(&self) -> Option<&'static str> {
        Some("Meeting series")
    }

    fn starts(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> LocalDateTime {
        LocalDateTime::new(today(), 9, 0, 0).expect("a time")
    }

    fn today() -> Date {
        "2026-12-16".parse().expect("a date")
    }

    fn refused(kind: Kind, flags: Flags<'_>) -> String {
        asked(kind, &flags, at(), today()).map(|_| ()).expect_err("refused").message().to_owned()
    }

    #[test]
    fn the_flags_in_brains_order() {
        let series = Flags { series: true, with: Some("pat"), ..Flags::default() };
        assert_eq!(refused(Kind::Project, series), "--series applies to `new resource`");
        assert_eq!(
            refused(Kind::Resource, Flags { cadence: Some("1w"), ..Flags::default() }),
            "--cadence applies to --series"
        );
        assert_eq!(
            refused(Kind::Resource, Flags { series: true, ..Flags::default() }),
            "--series needs --with <person> (a comma list for a group)"
        );
        assert!(refused(Kind::Resource, Flags { grace_days: Some("31"), ..series }).starts_with("grace_days "));
        assert!(asked(Kind::Resource, &Flags::default(), at(), today()).expect("no series").is_none());
    }

    #[test]
    fn a_series_pins_its_people_and_fields() {
        let flags = Flags { series: true, with: Some("pat, sam"), cadence: Some("2w"), ..Flags::default() };
        let series = asked(Kind::Resource, &flags, at(), today()).expect("a series").expect("asked");
        assert_eq!(
            series.fields,
            [
                ("with", Value::List(vec!["[[pat]]".to_owned(), "[[sam]]".to_owned()])),
                ("cadence", Value::Text("2w".to_owned()))
            ]
        );
    }
}
