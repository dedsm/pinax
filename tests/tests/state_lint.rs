//! The state lint in `pinax check` on the working tree (E10): a page's body restating a tracker's standings (an
//! issue key next to a tracker status, a PR number next to a PR state, a tally of issues by state, a progress ratio,
//! a project's tracker status) is a warning on its line, which `--strict` counts as an error (brain.py 1946–2210,
//! `_state_lint` and `_state_lint_page`; the state-lint case of test_fast_dates' generated regions). Its sections
//! where a status is the point (Decisions, Drift, Tracker, Execution log, Wins), a line struck through (`~~`) or
//! marked `<!-- state-ok -->`, the frontmatter, verbatim spans and generated regions are not read.

use pinax_spec::{Sandbox, fm};

/// What follows each state reading's evidence.
const REMEDY: &str = "The tracker holds the standings; this page holds the design. Cite the id without the status, \
                      move it under `## Tracker`, or mark a genuine citation with <!-- state-ok -->";

/// A clean store holding each (path, text) of `pages`.
fn store(pages: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    for (rel, text) in pages {
        s.write(rel, text);
    }
    s
}

/// A project page with nothing else to report, its body followed by `body`.
fn project(body: &str) -> String {
    format!("{}{body}", fm("P", "project", "active", &[], ""))
}

/// The 1-based line of `text` that holds `needle`.
fn line_of(text: &str, needle: &str) -> usize {
    text.lines().position(|l| l.contains(needle)).expect("the line is in the text") + 1
}

/// The warning of a state reading of `rule` at `path:line`.
fn reading(path: &str, line: usize, rule: &str, why: &str, evidence: &str) -> String {
    format!("{path}:{line}: state reading [{rule}] — {why}: {evidence}. {REMEDY}")
}

/// The warnings `pinax check` gives on the store holding `projects/p.md` with `body`, which must pass.
fn warnings_on(body: &str) -> Vec<String> {
    let s = store(&[("projects/p.md", &project(body))]);
    let run = s.pinax(&["check"]).ok();
    run.warnings().into_iter().map(str::to_owned).collect()
}

#[test]
fn each_rule_warns_on_its_line_and_strict_fails() {
    let body = "\nSTO-496 is In Progress now\n\nPR #12 merged yesterday\n\n3 done this week\n\n4/9 PRs landed\n\n\
                the project (status **In Review**) waits\n";
    let page = project(body);
    let s = store(&[("projects/p.md", &page)]);
    let run = s.pinax(&["check"]).ok();
    let at = |needle| line_of(&page, needle);
    let p = "projects/p.md";
    assert_eq!(
        run.warnings(),
        [
            reading(
                p,
                at("STO-496"),
                "key-near-status",
                "an issue key next to a tracker status",
                "'STO-496 … In Progress'"
            ),
            reading(p, at("PR #12"), "pr-ledger", "a PR number next to a PR state", "'#12 … merged'"),
            reading(p, at("3 done"), "issue-tally", "a count of issues by state", "'3 done'"),
            reading(p, at("4/9"), "ratio", "a progress ratio", "'4/9 PRs'"),
            reading(p, at("(status"), "project-status", "a project's tracker status", "'(status **In Review'"),
        ]
    );
    assert_eq!(run.errors(), Vec::<&str>::new());
    let run = s.pinax(&["check", "--strict"]).code(1);
    assert_eq!(run.said().last(), Some(&"pinax check: 5 error(s)"));
}

#[test]
fn a_line_can_break_several_rules_in_their_order() {
    let body = "\n4 of 9 stories are Done, see STO-7\n";
    let page = project(body);
    let n = line_of(&page, "4 of 9");
    let p = "projects/p.md";
    assert_eq!(
        warnings_on(body),
        [
            reading(p, n, "key-near-status", "an issue key next to a tracker status", "'STO-7 … Done'"),
            reading(p, n, "issue-tally", "a count of issues by state", "'4 of 9 stories'"),
            reading(p, n, "ratio", "a progress ratio", "'4 of 9 stories'"),
        ]
    );
}

#[test]
fn a_key_and_a_status_are_read_in_either_order_within_sixty_characters() {
    let at = |gap: usize, filler: char| {
        let between: String = std::iter::repeat_n(filler, gap - 2).collect();
        warnings_on(&format!("\nSTO-1 {between} Done\n\nDone {between} STO-2\n")).len()
    };
    assert_eq!(at(60, 'a'), 2, "a gap of 60 is near");
    assert_eq!(at(61, 'a'), 0, "a gap of 61 is not");
    assert_eq!(at(60, 'é'), 2, "the gap counts characters, not bytes");
    assert_eq!(at(61, 'é'), 0);
}

#[test]
fn a_pr_number_and_a_state_are_near_within_forty_characters() {
    // A PR number's match holds the space before it, so `closed x… #8` is near by one character more than it reads.
    let at = |gap: usize| {
        let (between, after) = ("x".repeat(gap - 2), "x".repeat(gap - 1));
        warnings_on(&format!("\n#7 {between} merged\n\nclosed {after} #8\n")).len()
    };
    assert_eq!(at(40), 2);
    assert_eq!(at(41), 0);
    assert_eq!(warnings_on("\nissue#7 was merged\n").len(), 0, "a PR number stands after a space or opens the line");
}

#[test]
fn a_tracker_status_is_read_as_written_and_a_tally_in_any_case() {
    assert_eq!(warnings_on("\nSTO-1 is done, STO-2 is in review\n"), Vec::<String>::new(), "a status is capitalised");
    let page = project("\nSTO-3 Done\n");
    let n = line_of(&page, "STO-3");
    let p = "projects/p.md";
    assert_eq!(
        warnings_on("\nSTO-3 Done\n"),
        [
            reading(p, n, "key-near-status", "an issue key next to a tracker status", "'STO-3 … Done'"),
            reading(p, n, "issue-tally", "a count of issues by state", "'3 Done'"),
        ],
        "the key's number and the status read as a tally too, as brain reads them"
    );
}

#[test]
fn sections_where_a_status_is_the_point_are_not_read() {
    let mut body = String::new();
    let sections = [
        "Decisions",
        "Drift",
        "Tracker — ids and links (verified 2026-12-01)",
        "Execution log",
        "Wins",
        "decisions (2026)",
        "DRIFT – between the doc and the tracker",
        "Wins - the year so far",
    ];
    for section in sections {
        body.push_str(&format!("\n## {section}\n\nSTO-1 is Done\n\n### Below it\n\nPR #4 merged\n"));
    }
    // A heading in a code fence opens no section, and a heading's own line is never read.
    body.push_str("\n## Notes\n\n```\n## Decisions\n```\n\nSTO-9 is Done\n\n## STO-10 is Done\n");
    let page = project(&body);
    let s = store(&[("projects/p.md", &page)]);
    let run = s.pinax(&["check"]).ok();
    assert_eq!(
        run.warnings(),
        [reading(
            "projects/p.md",
            line_of(&page, "STO-9"),
            "key-near-status",
            "an issue key next to a tracker status",
            "'STO-9 … Done'"
        )]
    );
}

#[test]
fn a_struck_line_and_a_marked_citation_are_not_read() {
    let body = "\n~~STO-1 is Done~~ superseded\n\nupstream FOO-12 is Done <!-- state-ok -->\n";
    assert_eq!(warnings_on(body), Vec::<String>::new());
}

#[test]
fn frontmatter_verbatim_spans_and_generated_regions_are_not_read() {
    let extra = "next: start STO-496 once STO-495 is Done\n";
    let body = "\n```\nSTO-1 Done\n```\n\nquoted `STO-2 Done` inline\n\n<!-- STO-3 Done -->\n\n\
                <!-- BEGIN generated: example -->\nPR #12 merged\n<!-- END generated -->\nPR #13 merged\n";
    let page = format!("{}{body}", fm("P", "project", "active", &[], extra));
    let s = store(&[("projects/p.md", &page)]);
    let run = s.pinax(&["check"]).ok();
    assert_eq!(
        run.warnings(),
        [reading(
            "projects/p.md",
            line_of(&page, "PR #13"),
            "pr-ledger",
            "a PR number next to a PR state",
            "'#13 … merged'"
        )],
        "the region's lines are blanked, not removed: the line after it keeps its number"
    );
}

#[test]
fn a_page_without_frontmatter_is_read_whole_and_a_named_page_is_read() {
    let page = project("\nPR #3 merged\n");
    let s = store(&[("resources/notes.md", "STO-5 is Done\n"), ("projects/p.md", &page)]);
    let run = s.pinax(&["check"]).ok();
    let n = line_of(&page, "PR #3");
    assert_eq!(
        run.warnings(),
        [
            reading("projects/p.md", n, "pr-ledger", "a PR number next to a PR state", "'#3 … merged'"),
            reading(
                "resources/notes.md",
                1,
                "key-near-status",
                "an issue key next to a tracker status",
                "'STO-5 … Done'"
            ),
        ]
    );
    let run = s.pinax_in(&s.store(), &["check", "resources/notes.md"]).ok();
    assert_eq!(run.warnings().len(), 1, "{:?}", run.said());
}

#[test]
fn a_reading_follows_its_page_s_own_and_deferred_warnings() {
    let progress = "progress: 3/5\nlinks:\n  - https://linear.app/x/issue/X-1\n";
    let page = format!("{}\nSTO-1 is Done\n", fm("T", "project", "done", &[], progress));
    let s = store(&[("projects/t.md", &page)]);
    s.write(".pinax-version", "22\n");
    let run = s.pinax(&["check"]).ok();
    let warnings = run.warnings();
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert_eq!(warnings[0], "projects/t.md: status done but no 'finished' date");
    assert!(warnings[1].ends_with("  [deferred until the store is synced]"), "{warnings:?}");
    let n = line_of(&page, "STO-1");
    assert_eq!(
        warnings[2],
        reading("projects/t.md", n, "key-near-status", "an issue key next to a tracker status", "'STO-1 … Done'")
    );
}
