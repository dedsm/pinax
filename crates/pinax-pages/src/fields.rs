use pinax_kernel::date::{CADENCE, Date};
use pinax_kernel::refusal::{Refusal, RefusalCode};

use crate::field_findings;
use crate::page::{Page, PageRef, Value, strip};
use crate::schema::{Attention, Horizon, Kind, ShapeTag, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Text,
    Enum,
    Int,
    Date,
    List,
    Ref,
    Refs,
    Pattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    pub ty: FieldType,
    pub core: bool,
    pub shapes: &'static [ShapeTag],
    pub kinds: &'static [Kind],
    pub inherits: bool,
    pub settable: bool,
    pub bounds: Option<(i64, i64)>,
    pub choices: &'static [&'static str],
    pub pattern: Option<&'static str>,
    pub refers_to: Option<ShapeTag>,
    pub doc: &'static str,
}

impl Field {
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

    const fn core(name: &'static str, ty: FieldType, settable: bool) -> Field {
        Field { ty, core: true, settable, ..Field::text(name) }
    }

    const fn shaped(name: &'static str, ty: FieldType, doc: &'static str) -> Field {
        Field { ty, settable: true, doc, ..Field::text(name) }
    }
}

impl Field {
    pub fn allowed_on(&self, page: &Page) -> bool {
        field_findings::allowed(self, page)
    }

    pub fn takes(&self, value: &Value) -> bool {
        field_findings::bad_value(self, value).is_none()
    }
}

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
        ..Field::shaped("task_tag", FieldType::Pattern, "the tag whose tasks belong to this page")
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

pub(crate) const OLD_NAMES: [(&str, &str); 1] = [("dstask_tag", "task_tag")];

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

pub fn field(name: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.name == name)
}

pub fn is_builtin(name: &str) -> bool {
    field(name).is_some()
}

pub fn names() -> impl Iterator<Item = &'static str> {
    FIELDS.iter().map(|f| f.name)
}

pub fn position(name: &str) -> Option<usize> {
    FIELDS.iter().position(|f| f.name == name)
}
