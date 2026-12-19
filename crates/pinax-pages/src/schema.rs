//! The page schema: the kinds, statuses, attentions, horizons and shape tags a page may name, the buckets pages live
//! in, the synonyms `normalize` maps to canonical values, and the store files the scaffold leaves (brain.py 145–329:
//! `KINDS`, `STATUSES`, `ATTENTIONS`, the shape tags, `KIND_BUCKET`, `REQUIRED_BUCKETS`, `OPTIONAL_BUCKETS`,
//! `STATUS_SYNONYMS`, `KIND_SYNONYMS`, `SCAFFOLD_DATE`; 4709 `GITKEEP`).
//!
//! Each list is an enum, declared once; its names (`VARIANTS`) and its parsing are derived from it.

use pinax_config::registry::WORK_KINDS;
use pinax_kernel::relpath::RelPath;

use crate::page::{Page, Value};
use strum::{EnumString, IntoStaticStr, VariantArray, VariantNames};

/// What a page is.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Kind {
    /// A quarterly outcome: 3–5 live at a time, due at the quarter's end, its children linked by `parent`.
    Goal,
    Initiative,
    Project,
    Area,
    Resource,
    Moc,
}

/// Where a page stands.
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

/// How closely a page is watched: `focus` is hands-on now, `tracking` is someone else's work; absent is ordinary.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Attention {
    Focus,
    Tracking,
}

/// How far ahead a goal reaches.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "lowercase")]
pub enum Horizon {
    Quarter,
    Half,
    Year,
}

/// A tag that gives a `resource` page a shape of its own: its skeleton, its fields, and where it is catalogued.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, VariantArray, VariantNames, IntoStaticStr, EnumString,
)]
#[strum(serialize_all = "kebab-case")]
pub enum ShapeTag {
    /// Someone: catalogued by the people MOC.
    Person,
    /// A company or organisation: catalogued by mocs/orgs.md.
    Org,
    /// A dated note written for oneself, reached from its `parent`.
    Event,
    /// The compiled reading of one heavy raw/ file, pinned to it by `source` and `sha256`.
    Digest,
    /// A recurring meeting, with the people it is with.
    Series,
    /// A performance review of one person (or `me`).
    PerfReview,
    /// Evidence for a performance review.
    Evidence,
}

/// A directory pages live in, in the order brain reads them (the required buckets, then the optional one).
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
    /// Mixed reference material: its frontmatter is checked only when it has some.
    Resources,
}

/// Each enum's list and names, derived from its variants: `ALL` in order, `NAMES` as frontmatter writes them, and
/// `name` for one.
macro_rules! listed {
    ($($ty:ty),+) => {$(
        impl $ty {
            /// Every value, in the schema's order.
            pub const ALL: &'static [$ty] = <$ty as VariantArray>::VARIANTS;
            /// Every value's name, as frontmatter writes it, in the schema's order.
            pub const NAMES: &'static [&'static str] = <$ty as VariantNames>::VARIANTS;

            /// The value's name, as frontmatter writes it.
            pub fn name(self) -> &'static str {
                self.into()
            }
        }
    )+};
}

listed!(Kind, Status, Attention, Horizon, ShapeTag, Bucket);

impl Kind {
    /// The bucket a new page of this kind goes in.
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
    /// The bucket's directory, from the store's root.
    pub fn dir(self) -> &'static str {
        self.name()
    }

    /// Whether every page in it must carry valid frontmatter (brain's `REQUIRED_BUCKETS`); `resources` holds mixed
    /// material whose frontmatter is checked only when present.
    pub fn required(self) -> bool {
        self != Bucket::Resources
    }

    /// The bucket whose directory is `dir`.
    pub fn of_dir(dir: &str) -> Option<Bucket> {
        dir.parse().ok()
    }
}

/// Status values `normalize` maps to canonical ones (brain's `STATUS_SYNONYMS`).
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

/// Kind values `normalize` maps to canonical ones (brain's `KIND_SYNONYMS`): a tracked decision is a project page
/// that follows the rollout; its text belongs in its own system of record.
pub const KIND_SYNONYMS: &[(&str, Kind)] =
    &[("decision", Kind::Project), ("note", Kind::Resource), ("reference", Kind::Resource)];

/// The status `value` is a synonym of.
pub fn status_synonym(value: &str) -> Option<Status> {
    STATUS_SYNONYMS.iter().find(|(s, _)| *s == value).map(|(_, status)| *status)
}

/// The kind `value` is a synonym of.
pub fn kind_synonym(value: &str) -> Option<Kind> {
    KIND_SYNONYMS.iter().find(|(s, _)| *s == value).map(|(_, kind)| *kind)
}

impl Horizon {
    /// How far ahead the goal `page` reaches: its `horizon`, or `quarter` when it is unset or names none (brain's
    /// `_horizon_of`).
    pub fn of(page: &Page) -> Horizon {
        page.text("horizon").and_then(|h| h.parse().ok()).unwrap_or(Horizon::Quarter)
    }
}

impl ShapeTag {
    /// Whether a page of this shape is catalogued somewhere other than index.md (brain's `CATALOGUED_ELSEWHERE`):
    /// people and organisations by their directories, events and digests by their parents, series by the meetings
    /// directory. They stay validated and queryable; the index stays one line long however many there are.
    pub fn catalogued_elsewhere(self) -> bool {
        matches!(self, ShapeTag::Person | ShapeTag::Org | ShapeTag::Event | ShapeTag::Digest | ShapeTag::Series)
    }
}

/// The statuses of work in motion (brain's `LIVE_STATUSES`): what can go quiet or unverified.
pub const LIVE_STATUSES: [Status; 2] = [Status::Active, Status::Blocked];

/// Whether `page` is live work (brain's `is_live_work`): a kind that carries work (the registry's `WORK_KINDS`), in a
/// status that implies motion.
pub fn is_live_work(page: &Page) -> bool {
    is_work(page) && page.text("status").is_some_and(|s| LIVE_STATUSES.iter().any(|l| l.name() == s))
}

/// Whether `page` is of a kind that carries work (the registry's `WORK_KINDS`), whatever its status.
pub fn is_work(page: &Page) -> bool {
    page.text("kind").is_some_and(|k| WORK_KINDS.contains(&k))
}

impl ShapeTag {
    /// Whether `page` carries this tag: its `tags`, a list, hold it.
    pub fn on(self, page: &Page) -> bool {
        matches!(page.get("tags"), Some(Value::List(tags)) if tags.iter().any(|t| t == self.name()))
    }
}

/// The date a scaffold page carries where a real one belongs: the template is a static copy that cannot know the
/// seeding date, so `normalize` stamps it with today.
pub const SCAFFOLD_DATE: &str = "1970-01-01";

/// The owner's standing instructions to agents, at the store's root: no page, but linted with the pages.
pub const PERSONAL_FILE: RelPath = RelPath::from_static("PERSONAL.md");

/// The name of the file that keeps an otherwise empty directory in git.
pub const GITKEEP_NAME: &str = ".gitkeep";

/// What a `.gitkeep` holds: an empty file cannot be stored encrypted, so `normalize` fills an empty one with this.
pub const GITKEEP: &str = "# keeps this directory in git (an empty file cannot be stored encrypted)\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_brain_s() {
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
