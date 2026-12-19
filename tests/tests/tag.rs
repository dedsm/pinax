//! `pinax tag PAGE (+tag|-tag)…` (E13; brain.py 4536–4594): the one field `set`'s single value cannot edit. Tags
//! are added and removed in one write, sorted once each; the last one removed drops the field; nothing to change is
//! no write. A page is refused when the write would break it, except that a series may be tagged before it has its
//! `with`, and when removing `person` would leave another page's `with` or `subject` naming a page that is not a
//! person. The cases are brain's (test_fast_fields: TagVerb), renamed by the glossary.

use pinax_spec::{Sandbox, fm};

/// A clean store after the pages' own dates.
fn store() -> Sandbox {
    let s = Sandbox::new().at("2026-12-09");
    s.clean_store();
    s
}

/// `pinax tag <args>`, which must succeed saying nothing on stderr and change `path` alone (nothing at all when
/// `path` is `None`); what it printed.
#[track_caller]
fn tagged(s: &Sandbox, args: &[&str], path: Option<&str>) -> String {
    let mut before = s.tree();
    let run = s.pinax(&[&["tag"], args].concat()).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "tag {args:?} says nothing on stderr");
    let mut after = s.tree();
    if let Some(path) = path {
        let (old, new) = (before.remove(path), after.remove(path));
        assert!(new.is_some() && old != new, "tag {args:?} did not change {path}");
    }
    assert_eq!(after, before, "tag {args:?} changed a file besides {path:?}");
    run.stdout
}

/// `pinax tag <args>`, which must exit 1, print nothing on stdout and write nothing; what it said on stderr.
#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = s.pinax(&[&["tag"], args].concat()).code(1);
    assert_eq!(run.stdout, "", "tag {args:?}");
    assert_eq!(s.tree(), before, "a refused tag {args:?} changed the store");
    run.said().join("\n")
}

/// A person page at resources/<slug>.md, with `extra` frontmatter lines.
fn person(s: &Sandbox, slug: &str, extra: &str) {
    s.write(&format!("resources/{slug}.md"), &fm(slug, "resource", "active", &["person"], extra));
}

#[test]
fn tags_are_added_and_removed_sorted_and_once_each() {
    let s = store();
    s.write("resources/r1.md", &fm("r1", "resource", "active", &["zeta"], ""));
    let out = tagged(&s, &["r1", "+alpha", "+zeta"], Some("resources/r1.md"));
    assert_eq!(out, "resources/r1.md: tags = [alpha, zeta]\n");
    let out = tagged(&s, &["r1", "+beta", "-zeta"], Some("resources/r1.md"));
    assert_eq!(out, "resources/r1.md: tags = [alpha, beta]\n");
    insta::assert_snapshot!(s.read("resources/r1.md"), @r"
    ---
    title: r1
    kind: resource
    status: active
    owner: me
    created: 2026-12-01
    updated: 2026-12-09
    started: 2026-12-01
    tags: [alpha, beta]
    ---

    # r1
    ");
}

#[test]
fn nothing_to_change_is_no_write() {
    let s = store();
    s.write("resources/r1.md", &fm("r1", "resource", "active", &["alpha"], ""));
    let out = tagged(&s, &["r1", "+alpha", "-missing"], None);
    assert_eq!(out, "resources/r1.md: tags unchanged\n");
}

#[test]
fn the_last_tag_removed_drops_the_field() {
    let s = store();
    s.write("resources/r1.md", &fm("r1", "resource", "active", &["alpha", "beta"], ""));
    let out = tagged(&s, &["r1", "-alpha", "-beta"], Some("resources/r1.md"));
    assert_eq!(out, "resources/r1.md: tags = []\n");
    assert!(!s.read("resources/r1.md").contains("tags:"));
}

#[test]
fn a_page_without_tags_gets_the_field_in_its_place() {
    let s = store();
    s.write("projects/p.md", &fm("P", "project", "active", &[], "parent: \"[[home]]\"\n"));
    tagged(&s, &["p", "+infra"], Some("projects/p.md"));
    let text = s.read("projects/p.md");
    assert!(text.contains("\nparent: \"[[home]]\"\ntags: [infra]\n---\n"), "{text}");
}

#[test]
fn bad_arguments_are_refused() {
    // test_fast_fields: TagVerb.test_bad_arguments.
    let s = store();
    s.write("resources/r1.md", &fm("r1", "resource", "active", &[], ""));
    s.write("projects/bare.md", "# bare\n");
    let not_a_tag = "is not a tag: lowercase letters, digits and hyphens, starting with a letter";
    for (args, said) in [
        (&["r1", "Bad"][..], "pinax: 'Bad': write +tag to add a tag or -tag to remove one".to_owned()),
        (&["r1", "+Bad"], format!("pinax: 'Bad' {not_a_tag}")),
        (&["r1", "+two words"], format!("pinax: 'two words' {not_a_tag}")),
        (&["r1", "+"], "pinax: '+': write +tag to add a tag or -tag to remove one".to_owned()),
        (&["r1"], "pinax: name the changes: +tag to add, -tag to remove".to_owned()),
        (&["bare", "+x"], "pinax: projects/bare.md has no frontmatter".to_owned()),
        (&["nobody", "+x"], "pinax: no page matching 'nobody'".to_owned()),
    ] {
        assert_eq!(refused(&s, args), said, "{args:?}");
    }
}

#[test]
fn a_series_may_be_tagged_before_it_has_its_with() {
    let s = store();
    s.write("resources/n-0000a1.md", &fm("Series", "resource", "active", &[], ""));
    let out = tagged(&s, &["n-0000a1", "+series"], Some("resources/n-0000a1.md"));
    assert_eq!(out, "resources/n-0000a1.md: tags = [series]\n");
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        run.errors(),
        ["resources/n-0000a1.md: series without 'with' — a series names the people it is with (pinax set n-0000a1 \
          with <person>)"]
    );
}

#[test]
fn removing_the_person_tag_is_refused_where_it_breaks_a_page() {
    // test_fast_fields: TagVerb.test_removing_the_person_tag.
    let s = store();
    person(&s, "pat-doe", "");
    s.write("resources/n-0000a1.md", &fm("Series", "resource", "active", &["series"], "with:\n  - \"[[pat-doe]]\"\n"));
    person(&s, "sam-roe", "");
    person(&s, "lee-poe", "owed_alert_days: 2\n");
    assert_eq!(
        refused(&s, &["lee-poe", "-person"]),
        "pinax: refusing to write invalid page:\n  resources/lee-poe.md: 'owed_alert_days' is allowed only on person \
         pages"
    );
    assert_eq!(
        refused(&s, &["pat-doe", "-person"]),
        "pinax: refusing: other pages name this one as a person — repoint or clear their field first:\n  \
         resources/n-0000a1.md: 'with' names [[pat-doe]], which is not a person page (tag person)"
    );
    // From a page nothing names, fine.
    tagged(&s, &["sam-roe", "-person"], Some("resources/sam-roe.md"));
    assert!(!s.read("resources/sam-roe.md").contains("person"));
    // Other tag changes on a named person are fine.
    tagged(&s, &["pat-doe", "+example-tag"], Some("resources/pat-doe.md"));
    assert!(s.read("resources/pat-doe.md").contains("\ntags: [example-tag, person]\n"));
    tagged(&s, &["pat-doe", "-example-tag"], Some("resources/pat-doe.md"));
    assert!(s.read("resources/pat-doe.md").contains("\ntags: [person]\n"));
    s.pinax(&["check"]).ok();
}

#[test]
fn a_store_already_broken_does_not_block_removing_a_person_tag() {
    // Only new findings count: a page that already names a non-person blocks nothing.
    let s = store();
    s.write("resources/x-page.md", &fm("x-page", "resource", "active", &[], ""));
    s.write("resources/n-0000a1.md", &fm("Series", "resource", "active", &["series"], "with:\n  - \"[[x-page]]\"\n"));
    person(&s, "pat-doe", "");
    tagged(&s, &["pat-doe", "-person"], Some("resources/pat-doe.md"));
}
