//! `pinax new resource --series --with P [--cadence --grace-days --dstask-tag]` (E14 ST31; brain.py 4206–4367, its
//! series branch, and 5213–5266, the neutral ids and the sensitive set; test_fast_series' NeutralIds and NewShapes,
//! their series cases, renamed by the glossary).
//!
//! A series (a recurring 1:1 or group meeting) is a resource tagged `series` whose file name would say who it is with,
//! so it never takes a slug: `new` names it by a neutral id, `n-` and six characters of Crockford's base32 in lower
//! case, derived from the clock (the same clock gives the same id) and redrawn past any stem or bucket folder the
//! store already has. Its people are `with` (a comma list of person pages), its default status `active`, its title
//! "Meeting series" when none is given, its body brain's series skeleton. The sensitive set (a series, a meeting
//! under one, a review or evidence page about a person) reaches pinax.links/1, whose PageRef says `sensitive: true`
//! for each. With `contexts.meetings = off`, `new --series` is refused (ContextOff).

use pinax_spec::{Run, Sandbox, fm, is_neutral, series_page};
use serde_json::Value;

/// The day the runs see.
const DAY: &str = "2026-12-16";

/// A clean store at `DAY` with two people and an area.
fn store() -> Sandbox {
    store_at(DAY)
}

/// The same store, its clock at `now`.
fn store_at(now: &str) -> Sandbox {
    let s = Sandbox::new().at(now);
    s.clean_store();
    s.write("now.md", "# Now\n");
    s.person("pat-doe");
    s.person("sam-roe");
    s.write("areas/example-area.md", &fm("Example area", "area", "active", &[], ""));
    s
}

/// `pinax new resource <args>`.
fn new(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["new", "resource"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The path `new` printed, its last line.
fn printed(run: &Run) -> String {
    run.stdout.lines().last().expect("a path").to_owned()
}

/// The stem of the store path `rel`.
fn stem(rel: &str) -> &str {
    rel.rsplit('/').next().and_then(|f| f.strip_suffix(".md")).expect("a markdown path")
}

/// Whether `rel` is a series' path: `resources/<neutral id>.md`.
fn neutral_path(rel: &str) -> bool {
    rel.strip_prefix("resources/").and_then(|f| f.strip_suffix(".md")).is_some_and(is_neutral)
}

/// A new 1:1 series with Pat, which must succeed; its path.
fn one_on_one(s: &Sandbox) -> String {
    printed(&new(s, &["--series", "--with", "pat-doe"]).ok())
}

// ------------------------------------------------------------------ creating a series

#[test]
fn a_series_is_created_at_a_neutral_path_and_prints_it() {
    let s = store();
    let run = new(
        &s,
        &["--series", "--with", "pat-doe", "--cadence", "1w", "--parent", "example-area", "--title", "1:1 with Pat"],
    )
    .ok();
    let path = printed(&run);
    assert_eq!(run.stdout, format!("{path}\n"), "the path alone");
    assert!(neutral_path(&path), "{path}");
    let text = s.read(&path);
    for line in [
        "title: \"1:1 with Pat\"",
        "kind: resource",
        "status: active",
        "owner: me",
        "created: 2026-12-16",
        "updated: 2026-12-16",
        "cadence: 1w",
        "tags: [series]",
        "parent: \"[[example-area]]\"",
        "with:\n  - \"[[pat-doe]]\"",
        "# 1:1 with Pat\n",
        "## Purpose",
        "## Agreements",
        "`pinax meet <person or id>`",
    ] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    assert!(!text.contains("started:"), "a series is no work started:\n{text}");
    s.pinax(&["check"]).ok();
}

#[test]
fn a_group_series_names_several_people_and_the_optional_fields() {
    let s = store();
    let path = printed(
        &new(&s, &["--series", "--with", "pat-doe,sam-roe", "--grace-days", "2", "--dstask-tag", "leads"]).ok(),
    );
    assert!(neutral_path(&path), "{path}");
    let text = s.read(&path);
    for line in [
        "title: Meeting series",
        "status: active",
        "with:\n  - \"[[pat-doe]]\"\n  - \"[[sam-roe]]\"",
        "grace_days: 2",
        "dstask_tag: leads",
        "# Meeting series\n",
    ] {
        assert!(text.contains(line), "{line:?} in\n{text}");
    }
    s.pinax(&["check"]).ok();
}

// ------------------------------------------------------------------ neutral ids

#[test]
fn the_neutral_id_is_derived_from_the_clock_so_the_same_clock_gives_the_same_id() {
    let first = one_on_one(&store());
    assert_eq!(one_on_one(&store()), first, "the same store and clock give the same id");
    assert_ne!(one_on_one(&store_at("2026-12-16T10:30:00Z")), first, "the same store at another moment: another id");
}

#[test]
fn a_second_series_at_the_same_moment_gets_another_id() {
    let s = store();
    let first = one_on_one(&s);
    let second = one_on_one(&s);
    assert!(neutral_path(&second), "{second}");
    assert_ne!(first, second);
}

#[test]
fn the_id_skips_a_stem_or_a_bucket_folder_the_store_already_has() {
    let id = stem(&one_on_one(&store())).to_owned();
    let folder = store();
    folder.write(&format!("projects/{id}/notes.md"), &fm("Notes", "project", "idea", &[], ""));
    let got = one_on_one(&folder);
    assert_ne!(stem(&got), id, "a bucket folder named by the id takes it");
    let page = store();
    page.write(&format!("projects/{id}.md"), &fm("Taken", "project", "idea", &[], ""));
    let got = one_on_one(&page);
    assert_ne!(stem(&got), id, "a page whose stem is the id takes it");
    assert!(neutral_path(&got), "{got}");
}

// ------------------------------------------------------------------ refusals

/// `pinax new resource <args>`, which must exit `code` and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str], code: i32) -> String {
    let before = s.tree();
    let run = new(s, args).code(code);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused {args:?} changed the store");
    run.said().join("\n")
}

#[test]
fn refusals_write_nothing() {
    let s = store();
    let sensitive_slug = "pinax: a sensitive page gets a neutral ID: omit the slug";
    for (args, says) in [
        (&["--series", "--cadence", "1w"][..], "pinax: --series needs --with <person> (a comma list for a group)"),
        (&["1on1-pat-doe", "--series", "--with", "pat-doe"], sensitive_slug),
        (&["x1", "--with", "pat-doe"], "pinax: --with applies to --series"),
        (&["x1", "--cadence", "1w"], "pinax: --cadence applies to --series"),
        (&["x1", "--grace-days", "2"], "pinax: --grace-days applies to --series"),
        (&["x1", "--dstask-tag", "leads"], "pinax: --dstask-tag applies to --series"),
        (
            &["--series", "--with", "pat-doe", "--cadence", "weekly"],
            r"pinax: cadence 'weekly' does not match [1-9]\d*[dwm]",
        ),
        (&["--series", "--with", "pat-doe", "--cadence", "0w"], r"pinax: cadence '0w' does not match [1-9]\d*[dwm]"),
        (&["--series", "--with", "pat-doe", "--cadence", "0m"], r"pinax: cadence '0m' does not match [1-9]\d*[dwm]"),
    ] {
        assert_eq!(refused(&s, args, 1), says, "{args:?}");
    }
    for (args, says) in [
        (&["--series", "--with", "nobody"][..], "[[nobody]]"),
        (&["--series", "--with", "example-area"], "not a person page"),
    ] {
        let said = refused(&s, args, 1);
        assert!(said.starts_with("pinax: refusing to write invalid page:"), "{args:?}: {said}");
        assert!(said.contains(says), "{args:?}: {said}");
    }
    let said = s.pinax(&["new", "project", "--series", "--with", "pat-doe"]).code(1).said().join("\n");
    assert_eq!(said, "pinax: --series applies to `new resource`");
    let said = refused(&s, &["--series", "--person", "--with", "pat-doe"], 2);
    assert!(said.contains("cannot be used with"), "two shapes are a usage error: {said}");
}

#[test]
fn a_series_is_refused_while_meetings_are_switched_off() {
    let s = store();
    s.write("pinax.toml", "[contexts]\nmeetings = \"off\"\n");
    let said = refused(&s, &["--series", "--with", "pat-doe"], 1);
    assert!(said.starts_with("pinax: meetings and reviews are switched off (contexts.meetings = off)"), "{said}");
}

#[test]
fn check_errors_on_a_zero_cadence() {
    let s = store();
    s.write(
        "resources/n-0000a1.md",
        &series_page("1:1 with Pat", &["pat-doe"], "").replace("cadence: 1w", "cadence: 0w"),
    );
    let run = s.pinax(&["check"]).code(1);
    assert!(run.said().iter().any(|l| l.contains("resources/n-0000a1.md: cadence")), "{:?}", run.said());
}

// ------------------------------------------------------------------ the sensitive set in pinax.links/1

/// The PageRefs of a pinax.links/1 document: `to`'s, then each of `from`'s, as (path, sensitive).
fn sensitivity(doc: &Value) -> Vec<(String, bool)> {
    let one = |r: &Value| (r["path"].as_str().expect("a path").to_owned(), r["sensitive"].as_bool().expect("a bool"));
    std::iter::once(one(&doc["to"])).chain(doc["from"].as_array().expect("from").iter().map(one)).collect()
}

#[test]
fn each_page_ref_of_a_sensitive_page_says_so() {
    let s = store();
    s.series("n-0000a1", "1:1 with Pat", &["pat-doe"]);
    s.meeting("n-0000a1", "2026-12-09");
    s.write(
        "resources/n-0000b2.md",
        &fm("Evidence", "resource", "active", &["evidence"], "subject: \"[[pat-doe]]\"\n"),
    );
    s.write(
        "resources/evidence-me.md",
        &format!("{}Praise from [[pat-doe]].\n", fm("Mine", "resource", "active", &["evidence"], "")),
    );
    s.write(
        "projects/p1.md",
        &format!("{}See [[pat-doe]] and [[n-0000a1]].\n", fm("P1", "project", "active", &[], "")),
    );
    let pat = s.pinax(&["links", "--to", "pat-doe", "--json"]).ok().json();
    assert_eq!(
        sensitivity(&pat),
        [
            ("resources/pat-doe.md".to_owned(), false),
            ("projects/p1.md".to_owned(), false),
            ("resources/evidence-me.md".to_owned(), false),
            ("resources/n-0000a1.md".to_owned(), true),
            ("resources/n-0000b2.md".to_owned(), true),
        ]
    );
    let series = s.pinax(&["links", "--to", "n-0000a1", "--json"]).ok().json();
    assert_eq!(
        sensitivity(&series),
        [
            ("resources/n-0000a1.md".to_owned(), true),
            ("projects/p1.md".to_owned(), false),
            ("resources/n-0000a1/2026-12-09-n-0000a1.md".to_owned(), true),
        ]
    );
}
