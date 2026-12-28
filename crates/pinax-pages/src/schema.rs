use pinax_config::registry::WORK_KINDS;
use pinax_kernel::relpath::RelPath;

use crate::page::{Page, Value};
use strum::{EnumString, IntoStaticStr, VariantArray, VariantNames};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Kind {
    Goal,
    Initiative,
    Project,
    Area,
    Resource,
    Moc,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Status {
    Idea,
    Planned,
    Active,
    Blocked,
    Done,
    Archived,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Attention {
    Focus,
    Tracking,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Horizon {
    Quarter,
    Half,
    Year,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "kebab-case")]
pub enum ShapeTag {
    Person,
    Org,
    Event,
    Digest,
    Series,
    PerfReview,
    Evidence,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Bucket {
    Goals,
    Projects,
    Areas,
    Mocs,
    Archive,
    Resources,
}

macro_rules! listed {
    ($($ty:ty),+) => {$(
        impl $ty {
            pub const ALL: &'static [$ty] = <$ty as VariantArray>::VARIANTS;
            pub const NAMES: &'static [&'static str] = <$ty as VariantNames>::VARIANTS;

            pub fn name(self) -> &'static str {
                self.into()
            }
        }
    )+};
}

listed!(Kind, Status, Attention, Horizon, ShapeTag, Bucket);

impl Kind {
    pub fn bucket(self) -> Bucket {
        match self {
            Kind::Goal => Bucket::Goals,
            Kind::Initiative | Kind::Project => Bucket::Projects,
            Kind::Area => Bucket::Areas,
            Kind::Resource => Bucket::Resources,
            Kind::Moc => Bucket::Mocs,
        }
    }
}

impl Bucket {
    pub fn dir(self) -> &'static str {
        self.name()
    }

    pub fn required(self) -> bool {
        self != Bucket::Resources
    }

    pub fn of_dir(dir: &str) -> Option<Bucket> {
        dir.parse().ok()
    }
}

pub const STATUS_SYNONYMS: &[(&str, Status)] = &[
    ("in-progress", Status::Active),
    ("in_progress", Status::Active),
    ("wip", Status::Active),
    ("todo", Status::Planned),
    ("to-do", Status::Planned),
    ("backlog", Status::Planned),
    ("complete", Status::Done),
    ("completed", Status::Done),
    ("finished", Status::Done),
    ("cancelled", Status::Archived),
    ("canceled", Status::Archived),
    ("dormant", Status::Archived),
];

pub const KIND_SYNONYMS: &[(&str, Kind)] =
    &[("decision", Kind::Project), ("note", Kind::Resource), ("reference", Kind::Resource)];

pub fn status_synonym(value: &str) -> Option<Status> {
    STATUS_SYNONYMS.iter().find(|(s, _)| *s == value).map(|(_, status)| *status)
}

pub fn kind_synonym(value: &str) -> Option<Kind> {
    KIND_SYNONYMS.iter().find(|(s, _)| *s == value).map(|(_, kind)| *kind)
}

impl Horizon {
    pub fn of(page: &Page) -> Horizon {
        page.text("horizon").and_then(|h| h.parse().ok()).unwrap_or(Horizon::Quarter)
    }
}

impl ShapeTag {
    pub fn catalogued_elsewhere(self) -> bool {
        matches!(self, ShapeTag::Person | ShapeTag::Org | ShapeTag::Event | ShapeTag::Digest | ShapeTag::Series)
    }
}

pub const LIVE_STATUSES: [Status; 2] = [Status::Active, Status::Blocked];

pub fn is_live_work(page: &Page) -> bool {
    is_work(page) && page.text("status").is_some_and(|s| LIVE_STATUSES.iter().any(|l| l.name() == s))
}

pub fn is_work(page: &Page) -> bool {
    page.text("kind").is_some_and(|k| WORK_KINDS.contains(&k))
}

impl ShapeTag {
    pub fn on(self, page: &Page) -> bool {
        matches!(page.get("tags"), Some(Value::List(tags)) if tags.iter().any(|t| t == self.name()))
    }

    pub fn is_said_of(self, page: &Page) -> bool {
        let is_one = |word: &str| word == self.name();
        let words = |tags: &str| tags.split(|c: char| !(c.is_alphanumeric() || c == '-')).any(is_one);
        self.on(page) || page.text("tags").is_some_and(words)
    }
}

pub(crate) const KEPT_LONG: &str = "true";

pub fn is_kept_long(page: &Page) -> bool {
    page.text("kept_long") == Some(KEPT_LONG)
}

pub const SCAFFOLD_DATE: &str = "1970-01-01";

pub const PERSONAL_FILE: RelPath = RelPath::from_static("PERSONAL.md");

pub const GITKEEP_NAME: &str = ".gitkeep";

pub const GITKEEP: &str = "# keeps this directory in git (an empty file cannot be stored encrypted)\n";

pub fn is_gitkeep(path: &RelPath) -> bool {
    path.as_str().rsplit('/').next() == Some(GITKEEP_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_the_published_ones() {
        assert_eq!(Kind::NAMES, ["goal", "initiative", "project", "area", "resource", "moc"]);
        assert_eq!(Status::NAMES, ["idea", "planned", "active", "blocked", "done", "archived"]);
        assert_eq!(Attention::NAMES, ["focus", "tracking"]);
        assert_eq!(Horizon::NAMES, ["quarter", "half", "year"]);
        assert_eq!(ShapeTag::NAMES, ["person", "org", "event", "digest", "series", "perf-review", "evidence"]);
        assert_eq!(Bucket::NAMES, ["goals", "projects", "areas", "mocs", "archive", "resources"]);
        for (kind, name) in Kind::ALL.iter().zip(Kind::NAMES) {
            assert_eq!((kind.name(), name.parse::<Kind>()), (*name, Ok(*kind)));
        }
    }

    #[test]
    fn every_kind_has_its_bucket() {
        let buckets: Vec<_> = Kind::ALL.iter().map(|k| k.bucket().dir()).collect();
        assert_eq!(buckets, ["goals", "projects", "projects", "areas", "resources", "mocs"]);
        let required: Vec<_> = Bucket::ALL.iter().filter(|b| b.required()).map(|b| b.dir()).collect();
        assert_eq!(required, ["goals", "projects", "areas", "mocs", "archive"]);
    }

    #[test]
    fn synonyms_map_to_canonical_values() {
        assert_eq!(status_synonym("wip"), Some(Status::Active));
        assert_eq!(status_synonym("active"), None);
        assert_eq!(kind_synonym("decision"), Some(Kind::Project));
        assert_eq!(Bucket::of_dir("archive"), Some(Bucket::Archive));
        assert_eq!(Bucket::of_dir("raw"), None);
    }
}
