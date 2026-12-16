//! Parent cycles in `pinax check` on the working tree (E10): every loop in the `parent` graph is one error, named
//! from its member with the smallest path and in path order, with the remedy (brain.py 2301–2373, `_RefIndex`,
//! `_parent_cycles` and `_cycle_errors`; test_fast_fields' Ancestors). A parent resolves as a link does: a path form by
//! its path, a bare name by the one page with that stem; one that names no page, or two, ends the walk. It is the
//! whole store's rule, after the link lint and before horizon nesting, so a check of named paths does not apply it.

use pinax_spec::{Sandbox, fm};

/// A clean store holding each (path, text) of `pages`.
fn store(pages: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    for (rel, text) in pages {
        s.write(rel, text);
    }
    s
}

/// An area whose `parent` is `[[parent]]`.
fn area(title: &str, parent: &str) -> String {
    fm(title, "area", "active", &[], &format!("parent: \"[[{parent}]]\"\n"))
}

/// The error of a cycle through `names`, from `path`.
fn cycle(path: &str, names: &str) -> String {
    format!("{path}: parent cycle: {names} — break it with `pinax unset <page> parent`")
}

/// The errors of a run, those about parent cycles alone.
fn cycles(errors: Vec<&str>) -> Vec<&str> {
    errors.into_iter().filter(|e| e.contains(": parent cycle:")).collect()
}

#[test]
fn each_cycle_is_one_error_from_its_smallest_path() {
    let s = store(&[
        ("areas/c2.md", &area("C2", "c3")),
        ("areas/c3.md", &area("C3", "c1")),
        ("areas/c1.md", &area("C1", "c2")),
        ("areas/s.md", &area("S", "s")),
        ("projects/p.md", &fm("P", "project", "active", &[], "parent: \"[[c2]]\"\n")),
    ]);
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        run.errors(),
        [cycle("areas/c1.md", "c1 → c2 → c3 → c1"), cycle("areas/s.md", "s → s")],
        "a page under a cycle is in none"
    );
    assert_eq!(run.said().last(), Some(&"pinax check: 2 error(s)"));
    let run = s.pinax_in(&s.store(), &["check", "areas/c1.md"]).ok();
    assert_eq!(run.errors(), Vec::<&str>::new(), "named paths: no store pass");
}

#[test]
fn a_cycle_across_buckets_starts_at_its_smallest_path_and_names_nested_pages_by_path_and_a_bare_parent_counts() {
    let s = store(&[
        ("projects/x.md", &fm("X", "project", "active", &[], "parent: \"[[areas/deep/y]]\"\n")),
        ("areas/deep/y.md", &area("Y", "x")),
        ("areas/z.md", &fm("Z", "area", "active", &[], "parent: areas/z\n")),
    ]);
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        cycles(run.errors()),
        [cycle("areas/deep/y.md", "areas/deep/y → x → areas/deep/y"), cycle("areas/z.md", "z → z")]
    );
}

#[test]
fn a_parent_two_pages_answer_to_or_none_breaks_no_cycle() {
    let s = store(&[
        ("areas/dup.md", &area("Dup", "loop")),
        ("projects/dup.md", &fm("Dup", "project", "active", &[], "")),
        ("areas/loop.md", &area("Loop", "dup")),
        ("areas/lost.md", &area("Lost", "nowhere")),
    ]);
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(cycles(run.errors()), Vec::<&str>::new(), "{:?}", run.said());
}

#[test]
fn cycles_follow_the_link_lint_and_precede_horizon_nesting() {
    let goal = |title: &str, parent: &str| fm(title, "goal", "active", &[], &format!("parent: \"[[{parent}]]\"\n"));
    let s = store(&[
        ("areas/a.md", &area("A", "a")),
        ("goals/g1.md", &fm("G1", "goal", "active", &[], "")),
        ("goals/g2.md", &goal("G2", "g1")),
        ("projects/p.md", &format!("{}see [[nope]]\n", fm("P", "project", "active", &[], ""))),
    ]);
    let run = s.pinax(&["check"]).code(1);
    let errors = run.errors();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert_eq!(errors[0], "projects/p.md: broken link [[nope]] — no such page");
    assert_eq!(errors[1], cycle("areas/a.md", "a → a"));
    assert!(errors[2].starts_with("goals/g2.md: horizon nesting"), "{errors:?}");
}
