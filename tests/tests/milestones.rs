//! Milestone findings in `pinax check` on the working tree (E10): on a work page (a goal, an initiative, a project or
//! an area), a checkbox line under `## Milestones` that starts like a date but is not `- [ ] YYYY-MM-DD — <text>` is a
//! warning on its line, which `--strict` counts as an error: every date reader would pass it over in silence
//! (brain.py 6689–6800, `_blank_generated`, `_milestone_scan` and `_milestone_findings`, and the milestone part of
//! `cmd_check`; test_fast_dates' Milestones and NearMisses). The section runs to the next `#` or `##` heading; a
//! verbatim span or a generated region in it holds no milestone.

use pinax_spec::{Sandbox, fm};

/// The form a dated milestone takes.
const FORM: &str = "- [ ] YYYY-MM-DD — <text>";

/// A clean store holding each (path, text) of `pages`.
fn store(pages: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    for (rel, text) in pages {
        s.write(rel, text);
    }
    s
}

/// A page of `kind` with nothing else to report, its body followed by `body`.
fn page(kind: &str, body: &str) -> String {
    format!("{}{body}", fm("P", kind, "idea", &[], ""))
}

/// The 1-based line of `text` that holds `needle`.
fn line_of(text: &str, needle: &str) -> usize {
    text.lines().position(|l| l.contains(needle)).expect("the line is in the text") + 1
}

/// The warning on the milestone line `near` (as Python's `repr` prints it) at `path:line`.
fn not_understood(path: &str, line: usize, near: &str) -> String {
    format!(
        "{path}:{line}: milestone line not understood: {near} — a dated milestone reads `{FORM}`: a real date, an em \
         dash, then the text (or drop the date)"
    )
}

/// The warnings `pinax check` gives on a store holding `projects/p.md` with `text`, which must pass.
fn warnings_on(text: &str) -> Vec<String> {
    let s = store(&[("projects/p.md", text)]);
    s.pinax(&["check"]).ok().warnings().into_iter().map(str::to_owned).collect()
}

#[test]
fn a_line_that_starts_like_a_date_but_is_not_one_warns() {
    let cases = [
        "- [ ] 2026-12-3 — short day",
        "- [ ] 2026-13-01 — month 13",
        "- [ ] 2026-02-30 — no such day",
        "- [ ] 2026-12-30 - hyphen",
        "- [ ] 2026-12-30: colon",
        "- [ ] 2026-12-30 no separator",
        "- [ ] 2026-12-30 — ",
        "- [ ] 30/12/2026 — day first",
        "- [ ] 2026/12/30 — slashes",
        "* [x] 2026.12.30 — dots, ticked",
    ];
    for line in cases {
        let text = page("project", &format!("\n## Milestones\n\n{line}\n"));
        let near = format!("'{}'", line.trim());
        assert_eq!(warnings_on(&text), [not_understood("projects/p.md", line_of(&text, line.trim()), &near)], "{line}");
    }
}

#[test]
fn a_well_formed_or_undated_line_is_fine() {
    for line in [
        "- [ ] 2026-12-30 — fine",
        "- [x] 2026-12-30 — ticked",
        "- [ ] write it",
        "- [ ] version 2026 plan",
        "- [ ] 12 things to do",
        "- [ ] 2026-12-301 — not a date at all",
    ] {
        let text = page("project", &format!("\n## Milestones\n\n{line}\n"));
        assert_eq!(warnings_on(&text), Vec::<String>::new(), "{line}");
    }
}

#[test]
fn each_finding_is_on_its_line_and_strict_fails() {
    let text = page("goal", "\n## Milestones\n\n- [ ] 2026-12-3 — old\n- [ ] write it\n- [ ] 2026-12-4 — new\n");
    let s = store(&[("goals/g.md", &text)]);
    let run = s.pinax(&["check"]).ok();
    let found: Vec<&str> = run.warnings().into_iter().filter(|w| w.contains("milestone")).collect();
    assert_eq!(
        found,
        [
            not_understood("goals/g.md", line_of(&text, "12-3"), "'- [ ] 2026-12-3 — old'"),
            not_understood("goals/g.md", line_of(&text, "12-4"), "'- [ ] 2026-12-4 — new'"),
        ]
    );
    let run = s.pinax(&["check", "--strict"]).code(1);
    assert_eq!(run.warnings().len(), 2, "--strict prints them as warnings still: {:?}", run.said());
    assert_eq!(run.said().last(), Some(&"pinax check: 2 error(s)"), "and counts them as errors");
}

#[test]
fn only_the_milestones_section_is_read() {
    let body = "\n- [ ] 2026-12-1 — before\n\n## Milestones\n\n### Phase one\n\n- [ ] 2026-12-2 — in a subsection\n\n\
                ## Notes\n\n- [ ] 2026-12-3 — after\n\n## Milestones \n\n- [ ] 2026-12-5 — again\n\n# Appendix\n\n\
                - [ ] 2026-12-4 — under a title\n";
    let text = page("project", body);
    assert_eq!(
        warnings_on(&text),
        [
            not_understood("projects/p.md", line_of(&text, "12-2"), "'- [ ] 2026-12-2 — in a subsection'"),
            not_understood("projects/p.md", line_of(&text, "12-5"), "'- [ ] 2026-12-5 — again'"),
        ]
    );
}

#[test]
fn verbatim_spans_and_generated_regions_hold_no_milestone() {
    let body = "\n## Milestones\n\n```\n- [ ] 2026-12-1 — in a fence\n```\n<!-- - [ ] 2026-12-2 — in a comment -->\n\
                <!-- BEGIN generated: example -->\n- [ ] 2026-12-3 — generated\n<!-- END generated -->\n\
                - [ ] 2026-12-4 — `mine`\n";
    let text = page("project", body);
    assert_eq!(
        warnings_on(&text),
        [not_understood("projects/p.md", line_of(&text, "12-4"), "'- [ ] 2026-12-4 — `mine`'")]
    );
}

#[test]
fn only_a_work_page_with_frontmatter_is_read() {
    let section = "\n## Milestones\n\n- [ ] 2026-12-3 — early\n";
    for (path, kind) in [("projects/i.md", "initiative"), ("areas/a.md", "area")] {
        let text = page(kind, section);
        let s = store(&[(path, &text)]);
        let run = s.pinax(&["check"]).ok();
        assert_eq!(run.warnings(), [not_understood(path, line_of(&text, "12-3"), "'- [ ] 2026-12-3 — early'")]);
    }
    let s = store(&[("resources/r.md", &page("resource", section)), ("resources/bare.md", section)]);
    let run = s.pinax(&["check"]).ok();
    assert_eq!(run.warnings(), Vec::<&str>::new(), "a resource and a page without frontmatter are not work pages");
}

#[test]
fn a_page_s_milestones_follow_its_state_readings() {
    let text = page("project", "\nSTO-1 is Done\n\n## Milestones\n\n- [ ] 2026-12-3 — early\n");
    let s = store(&[("projects/p.md", &text), ("projects/q.md", &page("project", "\nSTO-2 is Done\n"))]);
    let run = s.pinax(&["check"]).ok();
    let warnings = run.warnings();
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings[0].starts_with("projects/p.md:") && warnings[0].contains("state reading"), "{warnings:?}");
    assert_eq!(warnings[1], not_understood("projects/p.md", line_of(&text, "12-3"), "'- [ ] 2026-12-3 — early'"));
    assert!(warnings[2].starts_with("projects/q.md:") && warnings[2].contains("state reading"), "{warnings:?}");
    let run = s.pinax_in(&s.store(), &["check", "projects/p.md"]).ok();
    assert_eq!(run.warnings().len(), 2, "a page named is read: {:?}", run.said());
}

#[test]
fn a_generated_region_in_a_line_is_no_part_of_its_words() {
    let body = "\n## Milestones\n\n- [ ] 2026-12-03 — <!-- BEGIN generated: a -->y<!-- END generated -->\n";
    let text = page("project", body);
    assert_eq!(
        warnings_on(&text),
        [not_understood("projects/p.md", line_of(&text, "2026-12-03"), "'- [ ] 2026-12-03 —'")],
        "with the region blanked, the line has a date and a dash but no text"
    );
}
