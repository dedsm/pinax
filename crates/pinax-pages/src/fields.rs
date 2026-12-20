//! The field registry: every frontmatter field the CLI knows, declared once, in canonical serialisation order
//! (brain.py 194–289, `Field` and `FIELDS`).
//!
//! The order is the frontmatter codec's: a page is written with the known fields in this order, then the others in the
//! page's own. A row says the field's type, whether it is one of the v8 schema's core fields, where it may appear (a
//! page tag from `shapes`, or a kind from `kinds`; neither is anywhere), whether a page without it takes its nearest
//! ancestor's, whether `set` may write it, and its bounds, choices, pattern or the tag a page it names must carry.
//! Validation, the writers and the manual's table read these rows; a key in neither the registry nor the store's
//! `schema.extra_fields` is unknown.

use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::field_findings;
use crate::page::{Page, PageRef, Value, strip};
use crate::schema::{Attention, Horizon, Kind, ShapeTag, Status};

/// What a field's value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    /// Free text.
    Text,
    /// One of `choices`.
    Enum,
    /// A whole number within `bounds`.
    Int,
    /// A calendar date, YYYY-MM-DD.
    Date,
    /// A list of text.
    List,
    /// A reference to one page.
    Ref,
    /// References to pages.
    Refs,
    /// Text matching `pattern`.
    Pattern,
}

/// A frontmatter field the CLI knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// Its key.
    pub name: &'static str,
    /// What its value is.
    pub ty: FieldType,
    /// One of the v8 schema's fields, which validation checks by hand; the others are checked from their row.
    pub core: bool,
    /// The page tags it may appear on (with `kinds`: on either); neither is anywhere.
    pub shapes: &'static [ShapeTag],
    /// The kinds it may appear on.
    pub kinds: &'static [Kind],
    /// A page without it takes its nearest ancestor's.
    pub inherits: bool,
    /// `pinax set` may write it.
    pub settable: bool,
    /// The bounds of an `Int`, both included.
    pub bounds: Option<(i64, i64)>,
    /// The values of an `Enum`.
    pub choices: &'static [&'static str],
    /// The pattern a `Pattern` value matches in full.
    pub pattern: Option<&'static str>,
    /// The tag a page a `Ref` or `Refs` names must carry.
    pub refers_to: Option<ShapeTag>,
    /// What it means, for the manual.
    pub doc: &'static str,
}

impl Field {
    /// A free-text field that may appear anywhere, set by nothing: the base every row below changes.
    const fn text(name: &'static str) -> Field {
        Field {
            name,
            ty: FieldType::Text,
            core: false,
            shapes: &[],
            kinds: &[],
            inherits: false,
            settable: false,
            bounds: None,
            choices: &[],
            pattern: None,
            refers_to: None,
            doc: "",
        }
    }

    /// One of the v8 schema's core fields, of type `ty`, settable as `settable` says.
    const fn core(name: &'static str, ty: FieldType, settable: bool) -> Field {
        Field { ty, core: true, settable, ..Field::text(name) }
    }

    /// A settable shape field of type `ty`.
    const fn shaped(name: &'static str, ty: FieldType, doc: &'static str) -> Field {
        Field { ty, settable: true, doc, ..Field::text(name) }
    }
}

impl Field {
    /// Whether the field may appear on `page`: on one of its shapes or kinds, or anywhere when it names neither
    /// (brain's `_field_allowed`).
    pub fn allowed_on(&self, page: &Page) -> bool {
        field_findings::allowed(self, page)
    }

    /// Whether `value` is one the field takes (brain's `_bad_value` finding nothing).
    pub fn takes(&self, value: &Value) -> bool {
        field_findings::bad_value(self, value).is_none()
    }
}

/// A count of days or a cadence: `Nd`, `Nw` or `Nm`, N at least 1.
const CADENCE: &str = r"[1-9]\d*[dwm]";

/// Every field, in canonical serialisation order (brain's `FIELDS`).
pub const FIELDS: &[Field] = &[
    Field::core("title", FieldType::Text, true),
    Field { choices: Kind::NAMES, ..Field::core("kind", FieldType::Enum, false) },
    Field { choices: Status::NAMES, ..Field::core("status", FieldType::Enum, true) },
    Field { choices: Attention::NAMES, ..Field::core("attention", FieldType::Enum, true) },
    Field::core("progress", FieldType::Text, true),
    Field::core("next", FieldType::Text, true),
    Field::core("owner", FieldType::Text, true),
    Field::core("created", FieldType::Date, false),
    Field::core("updated", FieldType::Date, false),
    Field::core("verified", FieldType::Date, true),
    Field::core("started", FieldType::Date, true),
    Field::core("finished", FieldType::Date, true),
    Field::core("due", FieldType::Date, true),
    Field {
        inherits: true,
        bounds: Some((0, 180)),
        ..Field::shaped(
            "lead_days",
            FieldType::Int,
            "days before `due` (or a dated milestone) that the page counts as due soon",
        )
    },
    Field {
        kinds: &[Kind::Goal],
        choices: Horizon::NAMES,
        ..Field::shaped("horizon", FieldType::Enum, "how far ahead a goal reaches")
    },
    Field {
        kinds: &[Kind::Project, Kind::Initiative, Kind::Area],
        inherits: true,
        bounds: Some((0, 365)),
        ..Field::shaped(
            "quiet_days",
            FieldType::Int,
            "days without activity before the page counts as quiet; 0 = never quiet",
        )
    },
    Field {
        shapes: &[ShapeTag::Person],
        bounds: Some((0, 90)),
        ..Field::shaped(
            "owed_alert_days",
            FieldType::Int,
            "days an open task owed to this person may age before it alerts; 0 = never",
        )
    },
    Field {
        shapes: &[ShapeTag::Series],
        refers_to: Some(ShapeTag::Person),
        ..Field::shaped("with", FieldType::Refs, "the people a series is with (person pages, at least one)")
    },
    Field {
        shapes: &[ShapeTag::Series],
        pattern: Some(CADENCE),
        ..Field::shaped(
            "cadence",
            FieldType::Pattern,
            "how often a series meets: Nd, Nw or Nm (N at least 1); absent = ad hoc",
        )
    },
    Field {
        shapes: &[ShapeTag::Series],
        bounds: Some((0, 30)),
        ..Field::shaped(
            "grace_days",
            FieldType::Int,
            "days a series may run past its next meeting before it is overdue",
        )
    },
    Field {
        shapes: &[ShapeTag::PerfReview, ShapeTag::Evidence],
        refers_to: Some(ShapeTag::Person),
        ..Field::shaped("subject", FieldType::Ref, "who a review or its evidence is about: `me` or a person page")
    },
    Field {
        shapes: &[ShapeTag::Person, ShapeTag::Series],
        pattern: Some(r"[A-Za-z0-9_.-]+"),
        ..Field::shaped("dstask_tag", FieldType::Pattern, "the dstask tag whose tasks belong to this page")
    },
    Field {
        shapes: &[ShapeTag::Person],
        pattern: Some(CADENCE),
        ..Field::shaped(
            "review_cycle",
            FieldType::Pattern,
            "how often this person is reviewed: Nd, Nw or Nm (N at least 1)",
        )
    },
    Field {
        shapes: &[ShapeTag::Person],
        ..Field::shaped("review_anchor", FieldType::Date, "the date a review cycle counts from")
    },
    Field::core("summary", FieldType::Text, true),
    Field::core("parent", FieldType::Ref, true),
    Field::core("source", FieldType::Text, false),
    Field::core("sha256", FieldType::Text, false),
    Field::core("repos", FieldType::List, false),
    Field::core("tags", FieldType::List, false),
    Field::core("links", FieldType::List, false),
];

/// The value a shape field takes from the command line's text (brain's `_coerce_field`): stripped; a list of
/// references from a comma list, a reference wrapped in `[[ ]]` (`me` stays), a date `today` the clock's date; refused
/// (BadValue) with the row's reason, `<name> <why>`.
pub fn coerce(f: &Field, value: &str, today: Date) -> Result<Value, Refusal> {
    let value = strip(value);
    let text = |v: &str| Value::Text(v.to_owned());
    let candidate = match f.ty {
        FieldType::Refs => {
            Value::List(value.split(',').map(strip).filter(|x| !x.is_empty()).map(PageRef::written).collect())
        }
        FieldType::Ref if value == "me" => text(value),
        FieldType::Ref => Value::Text(PageRef::written(value)),
        FieldType::Date if value == "today" => Value::Text(today.to_string()),
        _ => text(value),
    };
    match field_findings::bad_value(f, &candidate) {
        Some(why) => Err(Refusal::new(RefusalCode::BadValue, format!("{} {why}", f.name))),
        None => Ok(candidate),
    }
}

/// The field named `name`.
pub fn field(name: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.name == name)
}

/// Whether `name` is a field the CLI knows: what `schema.extra_fields` may not name again.
pub fn is_builtin(name: &str) -> bool {
    field(name).is_some()
}

/// Every field's name, in canonical order.
pub fn names() -> impl Iterator<Item = &'static str> {
    FIELDS.iter().map(|f| f.name)
}

/// Where `name` comes in canonical order, when it is a field the CLI knows.
pub fn position(name: &str) -> Option<usize> {
    FIELDS.iter().position(|f| f.name == name)
}
