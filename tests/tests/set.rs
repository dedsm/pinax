//! `pinax set PAGE FIELD VALUE`, `pinax unset PAGE FIELD` and `pinax done PAGE` (E13; brain.py 4468–4659): one
//! field of one page rewritten in place, coerced by the field registry (settable, bounds, enums, `today`), `updated`
//! stamped, `started` and `finished` stamped when the status crosses into active or done, and the page refused
//! when the write would break it: its schema, a `with` or `subject` that names no person, a parent loop, a horizon
//! nesting error it would add. The cases are brain's (test_fast_fields, test_fast_plan, test_fast_horizon,
//! test_fast_store_flag and the writer rows of test_slow_encryption), renamed by the glossary.

use pinax_spec::{Sandbox, fm};

/// The day the runs see: after the pages' own dates, as brain's tests have it.
const DAY: &str = "2026-12-09";

/// A clean store at `DAY`.
fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s
}

/// `pinax <args>`, which must succeed saying nothing on stderr and change `path` alone (nothing at all when `path`
/// is `None`); what it printed.
#[track_caller]
fn wrote(s: &Sandbox, args: &[&str], path: Option<&str>) -> String {
    let mut before = s.tree();
    let run = s.pinax(args).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "{args:?} says nothing on stderr");
    let mut after = s.tree();
    if let Some(path) = path {
        let (old, new) = (before.remove(path), after.remove(path));
        assert!(new.is_some() && old != new, "{args:?} did not change {path}");
    }
    assert_eq!(after, before, "{args:?} changed a file besides {path:?}");
    run.stdout
}

/// `pinax <args>`, which must exit 1, print nothing on stdout and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = s.pinax(args).code(1);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused {args:?} changed the store");
    run.said().join("\n")
}

/// A person page at resources/<slug>.md.
fn person(s: &Sandbox, slug: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(slug, "resource", "active", &["person"], ""));
}

/// A series at resources/<sid>.md with the person `with` (written too).
fn series(s: &Sandbox, sid: &str, with: &str) {
    person(s, with);
    let with = format!("with:\n  - \"[[{with}]]\"\n");
    s.write(&format!("resources/{sid}.md"), &fm("Series", "resource", "active", &["series"], &with));
}

/// A goal page's text, its horizon and parent given when there are any (brain's `goal` in test_fast_horizon).
fn goal(title: &str, horizon: Option<&str>, parent: Option<&str>) -> String {
    let mut extra = String::new();
    if let Some(h) = horizon {
        extra.push_str(&format!("horizon: {h}\n"));
    }
    if let Some(p) = parent {
        extra.push_str(&format!("parent: \"[[{p}]]\"\n"));
    }
    fm(title, "goal", "active", &[], &extra)
}

// ------------------------------------------------------------------ set

#[test]
fn set_writes_the_field_in_its_place_and_stamps_updated() {
    // test_fast_plan: test_set_unset_and_done_plan_exactly_what_they_apply.
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    let out = wrote(&s, &["set", "project-x", "next", "walk the scripts"], Some("projects/project-x.md"));
    assert_eq!(out, "projects/project-x.md: next = walk the scripts\n");
    insta::assert_snapshot!(s.read("projects/project-x.md"), @r"
    ---
    title: Project X
    kind: project
    status: active
    next: walk the scripts
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    started: 2026-12-01
    ---

    # Project X
    ");
}

#[test]
fn the_second_identical_set_writes_nothing() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    wrote(&s, &["set", "project-x", "next", "x"], Some("projects/project-x.md"));
    let out = wrote(&s, &["set", "project-x", "next", "x"], None);
    assert_eq!(out, "projects/project-x.md: next = x\n");
}

#[test]
fn a_value_may_start_with_a_dash() {
    // test_fast_plan: test_a_value_or_a_topic_may_start_with_a_dash.
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    let out = wrote(&s, &["set", "project-x", "next", "-1 day: ring them"], Some("projects/project-x.md"));
    assert_eq!(out, "projects/project-x.md: next = -1 day: ring them\n");
    assert!(s.read("projects/project-x.md").contains("\nnext: \"-1 day: ring them\"\n"));
}

#[test]
fn a_date_field_takes_a_date_or_today() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    let out = wrote(&s, &["set", "project-x", "due", "2027-01-05"], Some("projects/project-x.md"));
    assert_eq!(out, "projects/project-x.md: due = 2027-01-05\n");
    assert!(s.read("projects/project-x.md").contains("\ndue: 2027-01-05\n"));
    let out = wrote(&s, &["set", "project-x", "verified", "today"], Some("projects/project-x.md"));
    assert_eq!(out, "projects/project-x.md: verified = 2026-12-09\n");
    assert!(s.read("projects/project-x.md").contains("\nverified: 2026-12-09\n"));
    assert_eq!(
        refused(&s, &["set", "project-x", "due", "soon"]),
        "pinax: due must be an ISO YYYY-MM-DD date (or 'today')"
    );
    assert_eq!(
        refused(&s, &["set", "project-x", "due", "2027-02-30"]),
        "pinax: due must be an ISO YYYY-MM-DD date (or 'today')"
    );
}

#[test]
fn a_status_that_crosses_into_active_or_done_stamps_its_date() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "planned", &[], ""));
    let out = wrote(&s, &["set", "p", "status", "active"], Some("projects/p.md"));
    assert_eq!(out, "projects/p.md: status = active\n");
    let text = s.read("projects/p.md");
    assert!(text.contains("\nstatus: active\n") && text.contains("\nstarted: 2026-12-09\n"), "{text}");
    wrote(&s, &["set", "p", "status", "done"], Some("projects/p.md"));
    let text = s.read("projects/p.md");
    assert!(text.contains("\nstarted: 2026-12-09\nfinished: 2026-12-09\n"), "{text}");
}

#[test]
fn a_status_set_to_the_one_the_page_has_stamps_nothing() {
    // An area is active without ever having started: setting it active again invents no start date.
    let s = store();
    let area = fm("A", "area", "active", &[], "").replace("started: 2026-12-01\n", "");
    s.write("areas/a.md", &area);
    wrote(&s, &["set", "a", "status", "active"], Some("areas/a.md"));
    let text = s.read("areas/a.md");
    assert!(!text.contains("started:"), "{text}");
    assert!(text.contains("\nupdated: 2026-12-09\n"), "{text}");
}

#[test]
fn a_status_and_an_attention_are_the_schema_s_names() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    assert_eq!(
        refused(&s, &["set", "p", "status", "wip"]),
        "pinax: status must be one of ['idea', 'planned', 'active', 'blocked', 'done', 'archived']"
    );
    assert_eq!(
        refused(&s, &["set", "p", "attention", "urgent"]),
        "pinax: attention must be one of ['focus', 'tracking'] (unset it for ordinary work)"
    );
    let out = wrote(&s, &["set", "p", "attention", "focus"], Some("projects/p.md"));
    assert_eq!(out, "projects/p.md: attention = focus\n");
    assert!(s.read("projects/p.md").contains("\nstatus: active\nattention: focus\n"));
}

#[test]
fn set_refuses_before_it_reads_the_page() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("projects/bare.md", "# bare\n");
    assert_eq!(
        refused(&s, &["set", "project-x", "kind", "area"]),
        "pinax: field 'kind' is not settable via `set` (settable: ['attention', 'cadence', 'dstask_tag', 'due', \
         'finished', 'grace_days', 'horizon', 'lead_days', 'next', 'owed_alert_days', 'owner', 'parent', 'progress', \
         'quiet_days', 'review_anchor', 'review_cycle', 'started', 'status', 'subject', 'summary', 'title', \
         'verified', 'with'])"
    );
    assert_eq!(
        refused(&s, &["set", "project-x", "next", "  "]),
        "pinax: empty value for 'next' — use `pinax unset project-x next` to remove it"
    );
    assert_eq!(refused(&s, &["set", "no-such-page", "next", "x"]), "pinax: no page matching 'no-such-page'");
    assert_eq!(refused(&s, &["set", "bare", "next", "x"]), "pinax: projects/bare.md has no frontmatter");
}

#[test]
fn set_and_unset_round_trip_every_plain_field() {
    // test_fast_fields: test_set_and_unset_round_trip_every_plain_field.
    let s = store();
    s.write("projects/p1.md", &fm("p1", "project", "active", &[], ""));
    s.write("goals/g1.md", &fm("g1", "goal", "active", &[], ""));
    person(&s, "pat-doe");
    let cases = [
        ("projects/p1.md", "quiet_days", "5"),
        ("projects/p1.md", "lead_days", "7"),
        ("goals/g1.md", "horizon", "year"),
        ("resources/pat-doe.md", "owed_alert_days", "0"),
        ("resources/pat-doe.md", "dstask_tag", "leads"),
        ("resources/pat-doe.md", "review_cycle", "6m"),
        ("resources/pat-doe.md", "review_anchor", "2026-01-05"),
    ];
    let slug = |rel: &str| rel.rsplit('/').next().and_then(|n| n.strip_suffix(".md")).expect("a slug").to_owned();
    for (rel, field, value) in cases {
        let out = wrote(&s, &["set", &slug(rel), field, value], Some(rel));
        assert_eq!(out, format!("{rel}: {field} = {value}\n"));
        assert!(s.read(rel).contains(&format!("\n{field}: {value}\n")), "{field}");
    }
    let before = s.tree();
    assert_eq!(s.pinax(&["normalize"]).ok().stdout, "nothing to normalize\n");
    assert_eq!(s.tree(), before, "normalize is stable");
    s.pinax(&["check"]).ok();
    for (rel, field, _) in cases {
        let out = wrote(&s, &["unset", &slug(rel), field], Some(rel));
        assert_eq!(out, format!("{rel}: {field} unset\n"));
        assert!(!s.read(rel).contains(&format!("{field}:")), "{field}");
    }
}

#[test]
fn set_refuses_what_validation_refuses() {
    // test_fast_fields: test_set_refuses_what_validation_refuses.
    let s = store();
    s.write("projects/p1.md", &fm("p1", "project", "active", &[], ""));
    s.write("goals/g1.md", &fm("g1", "goal", "active", &[], ""));
    let invalid = "pinax: refusing to write invalid page:\n  ";
    for (page, field, value, said) in [
        ("p1", "quiet_days", "400", "pinax: quiet_days '400' is not an integer 0–365".to_owned()),
        ("p1", "quiet_days", "soon", "pinax: quiet_days 'soon' is not an integer 0–365".to_owned()),
        ("p1", "quiet_days", "-1", "pinax: quiet_days '-1' is not an integer 0–365".to_owned()),
        ("p1", "lead_days", "181", "pinax: lead_days '181' is not an integer 0–180".to_owned()),
        ("g1", "horizon", "decade", "pinax: horizon 'decade' is not one of ['quarter', 'half', 'year']".to_owned()),
        ("p1", "horizon", "year", format!("{invalid}projects/p1.md: 'horizon' is allowed only on goal pages")),
        (
            "g1",
            "quiet_days",
            "5",
            format!("{invalid}goals/g1.md: 'quiet_days' is allowed only on project, initiative or area pages"),
        ),
        ("p1", "cadence", "1w", format!("{invalid}projects/p1.md: 'cadence' is allowed only on series pages")),
        (
            "p1",
            "owed_alert_days",
            "1",
            format!("{invalid}projects/p1.md: 'owed_alert_days' is allowed only on person pages"),
        ),
    ] {
        assert_eq!(refused(&s, &["set", page, field, value]), said, "{field} {value}");
    }
}

#[test]
fn a_series_through_the_verbs() {
    // test_fast_fields: test_a_series_through_the_verbs: tagged a series before it has its `with`, which check
    // reports, then the series fields set, and check, normalize and links clean.
    let s = store();
    person(&s, "pat-doe");
    s.pinax(&["new", "resource", "n-0000a1"]).ok();
    wrote(&s, &["tag", "n-0000a1", "+series"], Some("resources/n-0000a1.md"));
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(run.errors().iter().filter(|e| e.contains("series without 'with'")).count(), 1, "{}", run.stderr);
    let out = wrote(&s, &["set", "n-0000a1", "with", "pat-doe"], Some("resources/n-0000a1.md"));
    assert_eq!(out, "resources/n-0000a1.md: with = [[pat-doe]]\n");
    assert!(s.read("resources/n-0000a1.md").contains("\nwith:\n  - \"[[pat-doe]]\"\n"));
    wrote(&s, &["set", "n-0000a1", "cadence", "1w"], Some("resources/n-0000a1.md"));
    wrote(&s, &["set", "n-0000a1", "grace_days", "2"], Some("resources/n-0000a1.md"));
    wrote(&s, &["set", "n-0000a1", "dstask_tag", "leads"], Some("resources/n-0000a1.md"));
    s.pinax(&["check"]).ok();
    let before = s.read("resources/n-0000a1.md");
    s.pinax(&["normalize"]).ok();
    assert_eq!(s.read("resources/n-0000a1.md"), before, "normalize is stable");
    s.pinax(&["links"]).ok();
}

#[test]
fn with_takes_a_comma_list_of_people() {
    // test_fast_fields: test_with_values.
    let s = store();
    series(&s, "n-0000a1", "pat-doe");
    person(&s, "sam-roe");
    let out = wrote(&s, &["set", "n-0000a1", "with", "pat-doe, sam-roe"], Some("resources/n-0000a1.md"));
    assert_eq!(out, "resources/n-0000a1.md: with = [[pat-doe]], [[sam-roe]]\n");
    assert!(s.read("resources/n-0000a1.md").contains("\nwith:\n  - \"[[pat-doe]]\"\n  - \"[[sam-roe]]\"\n"));
    wrote(&s, &["set", "n-0000a1", "with", "[[sam-roe]]"], Some("resources/n-0000a1.md"));
    let text = s.read("resources/n-0000a1.md");
    assert!(text.contains("\nwith:\n  - \"[[sam-roe]]\"\n") && !text.contains("pat-doe"), "{text}");
}

#[test]
fn with_must_name_person_pages() {
    let s = store();
    series(&s, "n-0000a1", "pat-doe");
    s.write("resources/not-a-person.md", &fm("not-a-person", "resource", "active", &[], ""));
    assert_eq!(
        refused(&s, &["set", "n-0000a1", "with", "pat-dooe"]),
        "pinax: refusing to write invalid page:\n  resources/n-0000a1.md: broken link [[pat-dooe]] — no such page"
    );
    assert_eq!(
        refused(&s, &["set", "n-0000a1", "with", "not-a-person"]),
        "pinax: refusing to write invalid page:\n  resources/n-0000a1.md: 'with' names [[not-a-person]], which is \
         not a person page (tag person)"
    );
    assert_eq!(
        refused(&s, &["unset", "n-0000a1", "with"]),
        "pinax: refusing to write invalid page:\n  resources/n-0000a1.md: series without 'with' — a series names the \
         people it is with (pinax set n-0000a1 with <person>)"
    );
}

#[test]
fn subject_takes_me_or_a_person() {
    // test_fast_fields: test_subject_takes_me_or_a_person.
    let s = store();
    s.write("resources/n-0000d1.md", &fm("Review", "resource", "active", &["perf-review"], "due: 2027-01-08\n"));
    person(&s, "pat-doe");
    let out = wrote(&s, &["set", "n-0000d1", "subject", "me"], Some("resources/n-0000d1.md"));
    assert_eq!(out, "resources/n-0000d1.md: subject = me\n");
    assert!(s.read("resources/n-0000d1.md").contains("\nsubject: me\n"));
    wrote(&s, &["set", "n-0000d1", "subject", "pat-doe"], Some("resources/n-0000d1.md"));
    assert!(s.read("resources/n-0000d1.md").contains("\nsubject: \"[[pat-doe]]\"\n"));
    assert_eq!(
        refused(&s, &["set", "n-0000d1", "subject", "nobody"]),
        "pinax: refusing to write invalid page:\n  resources/n-0000d1.md: broken link [[nobody]] — no such page"
    );
    s.pinax(&["check"]).ok();
}

#[test]
fn set_parent_refuses_a_cycle_and_takes_a_page_not_there_yet() {
    // test_fast_fields: test_set_parent_refuses_a_cycle.
    let s = store();
    s.write("areas/c1.md", &fm("c1", "area", "active", &[], ""));
    s.write("areas/c2.md", &fm("c2", "area", "active", &[], "parent: \"[[c1]]\"\n"));
    assert_eq!(
        refused(&s, &["set", "c1", "parent", "c2"]),
        "pinax: refusing to write invalid page:\n  areas/c1.md: parent cycle: c1 → c2 → c1 — break it with `pinax \
         unset <page> parent`"
    );
    assert_eq!(
        refused(&s, &["set", "c1", "parent", "c1"]),
        "pinax: refusing to write invalid page:\n  areas/c1.md: parent cycle: c1 → c1 — break it with `pinax unset \
         <page> parent`"
    );
    // Links are the gate's: a parent not written yet is no refusal.
    let out = wrote(&s, &["set", "c1", "parent", "example-area-that-does-not-exist-yet"], Some("areas/c1.md"));
    assert_eq!(out, "areas/c1.md: parent = [[example-area-that-does-not-exist-yet]]\n");
    assert!(s.read("areas/c1.md").contains("\nparent: \"[[example-area-that-does-not-exist-yet]]\"\n"));
}

#[test]
fn set_refuses_a_horizon_nesting_error_it_would_add() {
    // test_fast_horizon: test_set_refuses_what_check_would_refuse.
    let s = store();
    s.write("goals/g1.md", &goal("G1", Some("year"), None));
    s.write("goals/g2.md", &goal("G2", Some("quarter"), Some("g1")));
    let invalid = "pinax: refusing to write invalid page:\n  ";
    assert_eq!(
        refused(&s, &["set", "g2", "horizon", "year"]),
        format!(
            "{invalid}goals/g2.md: horizon nesting — goal [[g2]] (year) sits under goal [[g1]] (year), and a parent \
             goal must reach further than its child: re-parent the child"
        )
    );
    assert_eq!(
        refused(&s, &["set", "g1", "horizon", "quarter"]),
        format!(
            "{invalid}goals/g2.md: horizon nesting — goal [[g2]] (quarter) sits under goal [[g1]] (quarter), and a \
             parent goal must reach further than its child: `pinax set g1 horizon half` or re-parent the child"
        )
    );
    s.write("goals/g3.md", &goal("G3", None, None));
    assert_eq!(
        refused(&s, &["set", "g3", "parent", "g2"]),
        format!(
            "{invalid}goals/g3.md: horizon nesting — goal [[g3]] (quarter) sits under goal [[g2]] (quarter), and a \
             parent goal must reach further than its child: `pinax set g2 horizon half` or re-parent the child"
        )
    );
    wrote(&s, &["set", "g2", "horizon", "half"], Some("goals/g2.md"));
    s.pinax(&["check"]).ok();
}

#[test]
fn a_nesting_error_already_in_the_store_blocks_no_unrelated_edit() {
    let s = store();
    s.write("goals/g1.md", &goal("G1", None, None));
    s.write("goals/g2.md", &goal("G2", None, Some("g1")));
    s.pinax(&["check"]).code(1);
    wrote(&s, &["set", "g2", "next", "keep going"], Some("goals/g2.md"));
    wrote(&s, &["set", "g1", "horizon", "half"], Some("goals/g1.md"));
    s.pinax(&["check"]).ok();
}

// ------------------------------------------------------------------ unset

#[test]
fn unset_removes_the_field_and_stamps_updated() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], "next: call them\n"));
    let out = wrote(&s, &["unset", "project-x", "next"], Some("projects/project-x.md"));
    assert_eq!(out, "projects/project-x.md: next unset\n");
    let text = s.read("projects/project-x.md");
    assert!(!text.contains("next:") && text.contains("\nupdated: 2026-12-09\n"), "{text}");
}

#[test]
fn unset_of_a_field_the_page_lacks_writes_nothing() {
    let s = store();
    s.write("projects/project-y.md", &fm("Project Y", "project", "planned", &[], ""));
    let out = wrote(&s, &["unset", "project-y", "next"], None);
    assert_eq!(out, "projects/project-y.md: next already unset\n");
}

#[test]
fn unset_refuses_a_required_field() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    assert_eq!(
        refused(&s, &["unset", "project-x", "title"]),
        "pinax: cannot unset required field 'title' (required: ['title', 'kind', 'status', 'created', 'updated'])"
    );
}

#[test]
fn unset_removes_a_key_the_registry_does_not_know() {
    let s = store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], "titel: typo\n"));
    wrote(&s, &["unset", "project-x", "titel"], Some("projects/project-x.md"));
    assert!(!s.read("projects/project-x.md").contains("titel"));
}

#[test]
fn unset_refuses_a_horizon_nesting_error_it_would_add() {
    // test_fast_horizon: test_unset_refuses_what_check_would_refuse.
    let s = store();
    s.write("goals/y1.md", &goal("Y1", Some("year"), None));
    s.write("goals/h1.md", &goal("H1", Some("half"), Some("y1")));
    s.write("goals/q1.md", &goal("Q1", Some("quarter"), Some("h1")));
    let said = refused(&s, &["unset", "y1", "horizon"]);
    assert!(said.starts_with("pinax: refusing to write invalid page:\n  goals/h1.md: horizon nesting"), "{said}");
    let said = refused(&s, &["unset", "h1", "horizon"]);
    assert!(said.contains("goals/q1.md: horizon nesting"), "{said}");
    s.pinax(&["check"]).ok();
    wrote(&s, &["unset", "q1", "horizon"], Some("goals/q1.md"));
    wrote(&s, &["unset", "h1", "parent"], Some("goals/h1.md"));
    s.pinax(&["check"]).ok();
}

// ------------------------------------------------------------------ done

#[test]
fn done_marks_the_page_done_and_stamps_finished() {
    let s = store();
    s.write("projects/project-y.md", &fm("Project Y", "project", "active", &[], ""));
    let out = wrote(&s, &["done", "project-y"], Some("projects/project-y.md"));
    assert_eq!(out, "projects/project-y.md: done (2026-12-09)\n");
    insta::assert_snapshot!(s.read("projects/project-y.md"), @r"
    ---
    title: Project Y
    kind: project
    status: done
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    started: 2026-12-01
    finished: 2026-12-09
    ---

    # Project Y
    ");
}

#[test]
fn done_keeps_a_finished_date_the_page_has() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], "finished: 2026-11-30\n"));
    let out = wrote(&s, &["done", "p"], Some("projects/p.md"));
    assert_eq!(out, "projects/p.md: done (2026-11-30)\n");
    assert!(s.read("projects/p.md").contains("\nfinished: 2026-11-30\n"));
}

#[test]
fn done_refuses_a_page_already_invalid_saying_the_problems_pre_date_it() {
    let s = store();
    s.write("projects/bad.md", &fm("Bad", "project", "active", &[], "due: soon\n"));
    assert_eq!(
        refused(&s, &["done", "bad"]),
        "pinax: refusing to write invalid page — these problems pre-date `done`; fix the listed fields (or run \
         /pinax --sync) and retry:\n  projects/bad.md: due 'soon' is not an ISO YYYY-MM-DD date"
    );
    s.write("projects/bare.md", "# bare\n");
    assert_eq!(refused(&s, &["done", "bare"]), "pinax: projects/bare.md has no frontmatter");
}

// ------------------------------------------------------------------ the store

/// Each writer of this story, as the encryption tests run it on a store holding the page `p`.
const WRITERS: [&[&str]; 4] =
    [&["set", "p", "status", "done"], &["unset", "p", "due"], &["tag", "p", "+x"], &["done", "p"]];

#[test]
fn an_unlocked_store_takes_each_writer() {
    let s = Sandbox::new().at(DAY);
    s.crypt_store();
    s.write("projects/q.md", &fm("Q", "project", "active", &[], "due: 2027-01-01\n"));
    for args in [&["set", "q", "next", "x"][..], &["unset", "q", "due"], &["tag", "q", "+x"], &["done", "q"]] {
        wrote(&s, args, Some("projects/q.md"));
    }
}

#[test]
fn a_locked_store_refuses_each_writer() {
    let s = Sandbox::new().at(DAY);
    s.locked_store();
    for args in WRITERS {
        assert_eq!(
            refused(&s, args),
            "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)",
            "{args:?}"
        );
    }
}

#[test]
fn a_plain_store_refuses_each_writer() {
    let s = Sandbox::new().at(DAY);
    s.git_init();
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    s.commit_all("projects: 1 file");
    for args in WRITERS {
        assert_eq!(
            refused(&s, args),
            "pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in",
            "{args:?}"
        );
    }
}

#[test]
fn a_writer_follows_the_store_flag() {
    // test_fast_store_flag: test_a_writer_follows_the_store_flag, with `set`.
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], ""));
    let other = s.root().join("other");
    std::fs::create_dir_all(&other).expect("a directory");
    let store = s.store();
    let s = s.with_env("PINAX_DIR", other.to_str().expect("UTF-8"));
    let run = s.pinax(&["--store", store.to_str().expect("UTF-8"), "set", "p", "next", "x"]).ok();
    assert_eq!(run.stdout, "projects/p.md: next = x\n");
    assert!(s.read("projects/p.md").contains("\nnext: x\n"));
    assert_eq!(std::fs::read_dir(&other).expect("the directory").count(), 0, "nothing was written in PINAX_DIR");
}

#[test]
fn the_guard_refuses_each_writer_on_the_default_store() {
    let s = Sandbox::new().at(DAY).without("PINAX_DIR");
    let default = s.default_store();
    for args in WRITERS {
        let run = s.pinax(args).code(1);
        let said = format!("pinax: refusing `{}` on the default store {}", args[0], default.display());
        assert!(run.stderr.contains(&said), "{args:?}: {}", run.stderr);
        assert!(!default.exists(), "{args:?} made the default store");
    }
}
