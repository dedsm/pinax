//! Horizon nesting in `pinax check` on the working tree (E10): a live goal whose `parent` is a goal must sit under one
//! that reaches further (quarter < half < year, `quarter` when unset), or it is an error naming the remedy: the
//! parent's next longer horizon than the child's, or re-parenting when there is none (brain.py 6800–6843,
//! `_horizon_of` and `_horizon_errors`; test_fast_horizon's Nesting). It is the whole store's rule, so a check of
//! named paths does not apply it.

use pinax_spec::{Sandbox, fm};

/// A clean store.
fn store() -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    s
}

/// A goal titled `title` of `status`, its `horizon` and its `parent` when given, and `extra` frontmatter lines.
fn goal(title: &str, status: &str, horizon: Option<&str>, parent: Option<&str>, extra: &str) -> String {
    let mut lines = String::new();
    if let Some(h) = horizon {
        lines.push_str(&format!("horizon: {h}\n"));
    }
    if let Some(p) = parent {
        lines.push_str(&format!("parent: \"[[{p}]]\"\n"));
    }
    lines.push_str(extra);
    fm(title, "goal", status, &[], &lines)
}

/// The nesting error of the child goal `child` (`ch`) under `parent` (`ph`), ending in `remedy`.
fn nesting(child_path: &str, child: &str, ch: &str, parent: &str, ph: &str, remedy: &str) -> String {
    format!(
        "{child_path}: horizon nesting — goal [[{child}]] ({ch}) sits under goal [[{parent}]] ({ph}), and a parent goal \
         must reach further than its child: {remedy}"
    )
}

/// The errors of a run, those about horizon nesting alone.
fn nestings(errors: Vec<&str>) -> Vec<&str> {
    errors.into_iter().filter(|e| e.contains(": horizon nesting")).collect()
}

/// A pair of goals by its stem: the parent's horizon, the child's, and the remedy its error names, or none.
type Pair<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Option<&'a str>);

#[test]
fn check_judges_every_pair() {
    let s = store();
    // stem -> (parent horizon, child horizon, the remedy, or none for no error)
    let pairs: [Pair<'_>; 9] = [
        ("eq", None, None, Some("`pinax set eqp horizon half` or re-parent the child")),
        ("hh", Some("half"), Some("half"), Some("`pinax set hhp horizon year` or re-parent the child")),
        ("qh", Some("quarter"), Some("half"), Some("`pinax set qhp horizon year` or re-parent the child")),
        ("yy", Some("year"), Some("year"), Some("re-parent the child")),
        ("yn", Some("year"), None, None),
        ("yq", Some("year"), Some("quarter"), None),
        ("yh", Some("year"), Some("half"), None),
        ("hq", Some("half"), Some("quarter"), None),
        ("hn", Some("half"), None, None),
    ];
    for (stem, ph, ch, _) in pairs {
        s.write(&format!("goals/{stem}p.md"), &goal(&stem.to_uppercase(), "active", ph, None, ""));
        s.write(
            &format!("goals/{stem}c.md"),
            &goal(&format!("{}C", stem.to_uppercase()), "active", ch, Some(&format!("{stem}p")), ""),
        );
    }
    // Other parents are no nesting; a finished child is no live pair.
    s.write("areas/a1.md", &fm("A1", "area", "active", &[], ""));
    s.write("goals/ga.md", &goal("GA", "active", None, Some("a1"), ""));
    s.write("projects/pp.md", &fm("PP", "project", "active", &[], "parent: \"[[ga]]\"\n"));
    s.write("goals/fp.md", &goal("FP", "active", None, None, ""));
    s.write("goals/fc.md", &goal("FC", "done", None, Some("fp"), "finished: 2026-12-01\n"));
    s.write("goals/ac.md", &goal("AC", "archived", None, Some("fp"), ""));
    let run = s.pinax(&["check"]).code(1);
    let horizon = |h: Option<&str>| h.unwrap_or("quarter").to_owned();
    let want: Vec<String> = pairs
        .iter()
        .filter_map(|(stem, ph, ch, remedy)| {
            let child = format!("{stem}c");
            let parent = format!("{stem}p");
            remedy.map(|r| nesting(&format!("goals/{child}.md"), &child, &horizon(*ch), &parent, &horizon(*ph), r))
        })
        .collect();
    assert_eq!(nestings(run.errors()), want);
    assert_eq!(run.errors().len(), 4, "nothing else is an error: {:?}", run.said());
}

#[test]
fn a_parent_by_path_and_a_nested_goal_are_named_as_links_name_them() {
    let s = store();
    s.write("goals/top.md", &goal("Top", "active", Some("half"), None, ""));
    s.write("goals/deep/kid.md", &goal("Kid", "active", Some("half"), Some("goals/top"), ""));
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        nestings(run.errors()),
        [nesting(
            "goals/deep/kid.md",
            "goals/deep/kid",
            "half",
            "top",
            "half",
            "`pinax set top horizon year` or re-parent the child"
        )]
    );
}

#[test]
fn a_parent_no_page_or_two_pages_answer_to_is_no_pair() {
    let s = store();
    s.write("goals/dup.md", &goal("Dup", "active", None, None, ""));
    s.write("areas/dup.md", &fm("Dup", "area", "active", &[], ""));
    s.write("goals/kid.md", &goal("Kid", "active", None, Some("dup"), ""));
    s.write("goals/lost.md", &goal("Lost", "active", None, Some("nowhere"), ""));
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(nestings(run.errors()), Vec::<&str>::new(), "{:?}", run.said());
}

#[test]
fn a_check_of_named_paths_leaves_the_store_s_rule_out() {
    let s = store();
    s.write("goals/g1.md", &goal("G1", "active", None, None, ""));
    s.write("goals/g2.md", &goal("G2", "active", None, Some("g1"), ""));
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(nestings(run.errors()).len(), 1, "{:?}", run.said());
    let run = s.pinax_in(&s.store(), &["check", "goals/g2.md"]).ok();
    assert_eq!(run.errors(), Vec::<&str>::new());
}
