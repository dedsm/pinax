//! The field registry (brain's test_fast_fields `Registry` cases): one row per field, the serialisation order derived
//! from it, the v8 schema's core fields in their order, and the shape fields with their rules.

use pinax_pages::fields::{FIELDS, FieldType, field, is_builtin, names, position};
use pinax_pages::schema::{Kind, ShapeTag};

#[test]
fn names_are_unique_and_the_order_is_the_registry_s() {
    let all: Vec<&str> = names().collect();
    let mut sorted = all.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), all.len(), "a name twice");
    for (i, name) in all.iter().enumerate() {
        assert_eq!(position(name), Some(i));
    }
}

#[test]
fn the_v8_core_fields_keep_their_order() {
    let core: Vec<&str> = FIELDS.iter().filter(|f| f.core).map(|f| f.name).collect();
    assert_eq!(
        core,
        [
            "title",
            "kind",
            "status",
            "attention",
            "progress",
            "next",
            "owner",
            "created",
            "updated",
            "verified",
            "started",
            "finished",
            "due",
            "summary",
            "parent",
            "source",
            "sha256",
            "repos",
            "tags",
            "links"
        ]
    );
}

#[test]
fn the_shape_fields_and_what_is_settable() {
    let mut shaped: Vec<&str> = FIELDS.iter().filter(|f| !f.core).map(|f| f.name).collect();
    shaped.sort_unstable();
    assert_eq!(
        shaped,
        [
            "cadence",
            "dstask_tag",
            "grace_days",
            "horizon",
            "lead_days",
            "owed_alert_days",
            "quiet_days",
            "review_anchor",
            "review_cycle",
            "subject",
            "with"
        ]
    );
    let settable = |name| field(name).is_some_and(|f| f.settable);
    assert!(settable("with") && settable("started") && settable("title"));
    assert!(!settable("created") && !settable("kind") && !settable("tags"));
}

#[test]
fn each_row_carries_its_rule() {
    let quiet = field("quiet_days").expect("quiet_days");
    assert_eq!((quiet.ty, quiet.bounds, quiet.inherits), (FieldType::Int, Some((0, 365)), true));
    assert_eq!(quiet.kinds, [Kind::Project, Kind::Initiative, Kind::Area]);
    let with = field("with").expect("with");
    assert_eq!(
        (with.ty, with.shapes, with.refers_to),
        (FieldType::Refs, &[ShapeTag::Series][..], Some(ShapeTag::Person))
    );
    let horizon = field("horizon").expect("horizon");
    assert_eq!((horizon.choices, horizon.kinds), (&["quarter", "half", "year"][..], &[Kind::Goal][..]));
    assert_eq!(field("cadence").and_then(|f| f.pattern), Some(r"[1-9]\d*[dwm]"));
    assert_eq!(
        field("status").map(|f| f.choices),
        Some(&["idea", "planned", "active", "blocked", "done", "archived"][..])
    );
}

#[test]
fn a_built_in_field_is_one_the_registry_names() {
    assert!(is_builtin("title") && is_builtin("quiet_days") && is_builtin("links"));
    assert!(!is_builtin("alias_of") && !is_builtin("Title") && !is_builtin(""));
}
