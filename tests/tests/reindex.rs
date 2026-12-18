//! `pinax reindex [--check]` (E11; brain.py's `cmd_reindex`, `_reindex_render`, `_directory_render`, 3455–3731; the
//! reindex cases of test_fast_horizon, test_fast_dates and the refusals of test_slow_encryption).
//!
//! `reindex` (a writer) rewrites the generated region of index.md: seven sections (Goals by quarter, Horizon, Areas,
//! Projects, MOCs, Resources, Archive), one line per page, a page under its parent when its parent is in the same
//! section. It keeps everything outside the region, recognises brain's marker as well as pinax's, and writes pinax's.
//! It refreshes the "Where they appear" column of mocs/people.md and mocs/orgs.md: each row whose first cell links a
//! person's (an org's) page lists the pages that link to it. `--check` (a page reader) writes nothing and says what
//! is stale.

use pinax_spec::{CRYPT_HEADER, Run, Sandbox, fm};

const MARK: &str = "<!-- BEGIN generated: run `pinax reindex` — hand edits here are overwritten -->";
const BRAIN_MARK: &str = "<!-- BEGIN generated: run `brain reindex` — hand edits here are overwritten -->";
const END: &str = "<!-- END generated -->";

/// The text reindex starts a store without an index.md from.
const HEAD: &str = "# Index — Pinax Store\n\nMaster catalog. One line per page.\n\n**▶ Current focus:** [[now]]\n\n";

const TITLES: [&str; 7] = [
    "Goals (this quarter)",
    "Horizon (beyond the quarter)",
    "Areas (ongoing)",
    "Projects (end-stated)",
    "Maps of Content",
    "Resources",
    "Archive",
];

const UP_TO_DATE: &str = "index.md is up to date\n";

/// The generated region with `sections` (title, its lines; a section not named is `_(none)_`).
fn region(sections: &[(&str, &[&str])]) -> String {
    let blocks: Vec<String> = TITLES
        .iter()
        .map(|title| {
            let lines = sections.iter().find(|(t, _)| t == title).map_or(&["_(none)_"][..], |(_, l)| l);
            format!("## {title}\n\n{}", lines.join("\n"))
        })
        .collect();
    format!("{MARK}\n\n{}\n\n{END}", blocks.join("\n\n"))
}

/// A page of `kind` and `status` with `extra` frontmatter lines (each ending in a newline).
fn page(title: &str, kind: &str, status: &str, extra: &str) -> String {
    fm(title, kind, status, &[], extra)
}

/// A goal with a summary, a horizon when one is given, and a parent when one is given (brain's `goal`).
fn goal(title: &str, horizon: Option<&str>, status: &str, parent: Option<&str>, summary: &str) -> String {
    let mut extra = format!("summary: {summary}\n");
    if let Some(h) = horizon {
        extra.push_str(&format!("horizon: {h}\n"));
    }
    if let Some(p) = parent {
        extra.push_str(&format!("parent: \"[[{p}]]\"\n"));
    }
    page(title, "goal", status, &extra)
}

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    s
}

fn reindex(s: &Sandbox) -> Run {
    s.pinax(&["reindex"]).ok()
}

fn check(s: &Sandbox) -> Run {
    s.pinax(&["reindex", "--check"])
}

/// The lines of `section` in `text`'s region, as brain's IndexSection.section reads them.
fn section<'a>(text: &'a str, title: &str) -> Vec<&'a str> {
    let start = text.find(&format!("## {title}\n")).unwrap_or_else(|| panic!("no section {title} in {text}"));
    let rest = &text[start + title.len() + 4..];
    let end = [rest.find("\n## "), rest.find(END)].into_iter().flatten().min().unwrap_or(rest.len());
    rest[..end].trim().lines().collect()
}

// ------------------------------------------------------------------ index.md

#[test]
fn a_store_without_an_index_gets_one_with_every_section_empty() {
    let s = store();
    let run = reindex(&s);
    assert_eq!(run.stdout, "reindexed index.md\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(s.read("index.md"), format!("{HEAD}{}\n", region(&[])));
    let run = check(&s).ok();
    assert_eq!(run.stdout, UP_TO_DATE);
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn check_says_a_missing_index_is_stale_and_writes_nothing() {
    let s = store();
    let run = check(&s).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["pinax reindex --check: index.md stale (run `pinax reindex`)"]);
    assert!(!s.store().join("index.md").exists());
}

#[test]
fn half_and_year_goals_are_listed_with_their_child_goals() {
    let s = store();
    s.write("goals/y1.md", &goal("Y1", Some("year"), "active", None, "the long one"));
    s.write("goals/h1.md", &goal("H1", Some("half"), "active", None, "the half one"));
    s.write("goals/q1.md", &goal("Q1", None, "active", Some("y1"), "this quarter"));
    s.write("goals/q2.md", &goal("Q2", None, "active", None, "also this quarter"));
    s.write("goals/yd.md", &goal("YD", Some("year"), "done", None, "finished"));
    reindex(&s);
    let text = s.read("index.md");
    assert_eq!(
        section(&text, "Horizon (beyond the quarter)"),
        [
            "- [[h1]] — `active` — the half one",
            "- [[y1]] — `active` — the long one",
            "  - [[q1]] — `active` — this quarter"
        ]
    );
    assert_eq!(
        section(&text, "Goals (this quarter)"),
        ["- [[q1]] — `active` — this quarter", "- [[q2]] — `active` — also this quarter"]
    );
    assert_eq!(section(&text, "Archive"), ["- [[yd]] — `done` — finished"]);
    check(&s).ok();
}

#[test]
fn each_section_lists_its_pages_and_a_child_sits_under_its_parent() {
    let s = store();
    s.write("goals/g1.md", &page("G1", "goal", "active", "summary: ship it\nattention: focus\n"));
    s.write("goals/g2.md", &page("G2", "goal", "done", "summary: shipped\nfinished: 2026-12-02\n"));
    s.write("areas/a1.md", &page("A1", "area", "active", "summary: the area\n"));
    s.write("areas/a2.md", &page("A2", "area", "archived", "summary: an old area\n"));
    s.write("projects/p1.md", &page("P1", "project", "active", "summary: one\nparent: \"[[a1]]\"\n"));
    s.write("projects/p2.md", &page("P2", "project", "planned", "summary: two\nparent: \"[[p1]]\"\n"));
    s.write("projects/p3.md", &page("P3", "project", "idea", "summary: three\nparent: p1\n"));
    s.write("projects/p4.md", &page("P4", "project", "blocked", "summary: four\nparent: \"[[projects/p2]]\"\n"));
    s.write("projects/sub/deep.md", &page("Deep", "project", "active", "summary: nested\n"));
    s.write("projects/loose.md", "# No frontmatter\n\nnot a catalogued page\n");
    s.write("mocs/people.md", &fm("People", "moc", "active", &["people"], "summary: who\n"));
    s.write("resources/r1.md", &page("R1", "resource", "active", "summary: a reference\nattention: tracking\n"));
    s.write("resources/pat.md", &fm("Pat", "resource", "active", &["person"], "summary: a person\n"));
    s.write("resources/acme.md", &fm("Acme", "resource", "active", &["org"], "summary: a company\n"));
    s.write("resources/call.md", &fm("Call", "resource", "active", &["event"], "summary: a call\n"));
    s.write("resources/dig.md", &fm("Dig", "resource", "active", &["digest"], "summary: a digest\n"));
    s.write("resources/s1.md", &fm("S1", "resource", "active", &["series"], "summary: a series\n"));
    s.write("archive/old.md", &page("Old", "project", "active", "summary: filed away\n"));
    let run = reindex(&s);
    assert_eq!(run.said(), Vec::<&str>::new());
    let want = region(&[
        ("Goals (this quarter)", &["- [[g1]] — `active` · `focus` — ship it"]),
        ("Areas (ongoing)", &["- [[a1]] — `active` — the area"]),
        (
            "Projects (end-stated)",
            &[
                "- [[p1]] — `active` — one",
                "  - [[p2]] — `planned` — two",
                "    - [[p4]] — `blocked` — four",
                "  - [[p3]] — `idea` — three",
                "- [[projects/sub/deep]] — `active` — nested",
            ],
        ),
        ("Maps of Content", &["- [[people]] — `active` — who"]),
        ("Resources", &["- [[r1]] — `active` · `tracking` — a reference"]),
        (
            "Archive",
            &[
                "- [[g2]] — `done` — shipped",
                "- [[a2]] — `archived` — an old area",
                "- [[old]] — `active` — filed away",
            ],
        ),
    ]);
    assert_eq!(s.read("index.md"), format!("{HEAD}{want}\n"));
    check(&s).ok();
}

#[test]
fn a_page_without_a_summary_shows_its_title_and_is_noted() {
    let s = store();
    s.write("projects/p1.md", &page("First", "project", "active", ""));
    s.write("projects/p2.md", &page("Second", "project", "active", "summary: \"\"\n"));
    s.write("projects/p3.md", &page("Third", "project", "active", "summary: three\n"));
    let run = reindex(&s);
    assert_eq!(run.stdout, "reindexed index.md\n");
    assert_eq!(run.said(), ["note: 2 page(s) have no 'summary' (used title as fallback): p1, p2"]);
    assert_eq!(
        section(&s.read("index.md"), "Projects (end-stated)"),
        ["- [[p1]] — `active` — First", "- [[p2]] — `active` — Second", "- [[p3]] — `active` — three"]
    );
    let run = check(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "--check gives no note");
}

#[test]
fn a_stem_two_files_share_is_written_as_a_path() {
    let s = store();
    s.write("projects/dup.md", &page("Dup", "project", "active", "summary: a project\n"));
    s.write("areas/dup.md", &page("Dup", "area", "active", "summary: an area\n"));
    reindex(&s);
    let text = s.read("index.md");
    assert_eq!(section(&text, "Projects (end-stated)"), ["- [[projects/dup]] — `active` — a project"]);
    assert_eq!(section(&text, "Areas (ongoing)"), ["- [[areas/dup]] — `active` — an area"]);
}

#[test]
fn the_region_is_rewritten_in_place_and_the_rest_is_kept() {
    let s = store();
    s.write("projects/p1.md", &page("P1", "project", "active", "summary: one\n"));
    let before = "# My index\n\nmy own words\n\n";
    let after = "## Hand list\n\n- [[x]]\n";
    s.write("index.md", &format!("{before}{MARK}\n\n## Old\n\n- stale\n\n{END}\n\n{after}"));
    check(&s).code(1);
    reindex(&s);
    let want = region(&[("Projects (end-stated)", &["- [[p1]] — `active` — one"])]);
    assert_eq!(s.read("index.md"), format!("{before}{want}\n\n{after}"));
    let run = check(&s).ok();
    assert_eq!(run.stdout, UP_TO_DATE);
}

#[test]
fn brains_marker_is_recognised_and_rewritten_as_pinaxs() {
    let s = store();
    let current = region(&[]);
    let brains = current.replacen(MARK, BRAIN_MARK, 1);
    s.write("index.md", &format!("# Mine\n\n{brains}\n\nkept\n"));
    let run = check(&s).code(1);
    assert_eq!(run.said(), ["pinax reindex --check: index.md stale (run `pinax reindex`)"]);
    reindex(&s);
    assert_eq!(s.read("index.md"), format!("# Mine\n\n{current}\n\nkept\n"));
    check(&s).ok();
}

#[test]
fn an_index_without_the_markers_gets_the_region_after_its_text() {
    let s = store();
    s.write("index.md", "# Mine\n\nnotes\n\n\n");
    reindex(&s);
    assert_eq!(s.read("index.md"), format!("# Mine\n\nnotes\n\n{}\n", region(&[])));
}

#[test]
fn a_begin_marker_without_its_end_swallows_nothing() {
    let s = store();
    let text = format!("# Mine\n\n{MARK}\n\nkeep this\n");
    s.write("index.md", &text);
    reindex(&s);
    assert_eq!(s.read("index.md"), format!("{}\n\n{}\n", text.trim_end(), region(&[])));
}

#[test]
fn another_generated_region_before_the_index_is_kept() {
    let s = store();
    let other = "<!-- BEGIN generated: evidence -->\nmine\n<!-- END generated -->";
    s.write("index.md", &format!("# Mine\n\n{other}\n\n{MARK}\n\nold\n\n{END}\n\ntail\n"));
    reindex(&s);
    assert_eq!(s.read("index.md"), format!("# Mine\n\n{other}\n\n{}\n\ntail\n", region(&[])));
    check(&s).ok();
}

// ------------------------------------------------------------------ people.md and orgs.md

const PEOPLE_HEAD: &str = "---\ntitle: People\nkind: moc\nstatus: active\nowner: me\ncreated: 2026-12-01\n\
                           updated: 2026-12-01\nsummary: who\ntags: [people]\n---\n\n# People\n\n";

const ORGS_HEAD: &str = "---\ntitle: Organisations\nkind: moc\nstatus: active\nowner: me\ncreated: 2026-12-01\n\
                         updated: 2026-12-01\nsummary: which\ntags: [orgs]\n---\n\n# Organisations\n\nsee [[pat]]\n\n";

/// A store with two people, an org and the pages that link to them.
fn directory_store() -> Sandbox {
    let s = store();
    s.write("resources/pat.md", &fm("Pat", "resource", "active", &["person"], "summary: a person\n"));
    s.write("resources/kim.md", &fm("Kim", "resource", "active", &["person"], "summary: another\n"));
    s.write("resources/acme.md", &fm("Acme", "resource", "active", &["org"], "summary: a company\n"));
    s.write(
        "projects/p1.md",
        &format!("{}\nwith [[pat]] at [[acme]]\n", page("P1", "project", "active", "summary: one\n")),
    );
    s.write("areas/a1.md", &format!("{}\nsee [[resources/pat]]\n", page("A1", "area", "active", "summary: an area\n")));
    s.write("projects/sub/deep.md", &format!("{}\n[[acme]]\n", page("Deep", "project", "active", "summary: nested\n")));
    s
}

#[test]
fn where_they_appear_lists_the_pages_linking_to_each_row() {
    let s = directory_store();
    let people = |col: [&str; 3]| {
        format!(
            "{PEOPLE_HEAD}| Person | Role | Where they appear |\n|---|---|---|\n| [[pat|Pat D.]] | lead \\| owner | {} |\n\
             | [[kim]] | dev | {} |\n| Someone | none | {} |\n\nprose between\n\n| Name | Notes |\n|---|---|\n\
             | [[pat]] | untouched |\n\n| Who | where THEY  appear |\n| :-- | --- |\n| [[resources/pat]] | {} |\n",
            col[0], col[1], col[2], col[0]
        )
    };
    s.write("mocs/people.md", &people(["old", "", "typed by hand"]));
    s.write("mocs/orgs.md", &format!("{ORGS_HEAD}| Organisation | Where they appear |\n|---|---|\n| [[acme]] | x |\n"));
    let run = reindex(&s);
    assert_eq!(
        run.stdout,
        "reindexed index.md\nrefreshed 'Where they appear' in mocs/people.md\n\
         refreshed 'Where they appear' in mocs/orgs.md\n"
    );
    assert_eq!(s.read("mocs/people.md"), people(["[[a1]], [[p1]]", "—", "typed by hand"]));
    assert_eq!(
        s.read("mocs/orgs.md"),
        format!(
            "{ORGS_HEAD}| Organisation | Where they appear |\n|---|---|\n| [[acme]] | [[p1]], [[projects/sub/deep]] |\n"
        )
    );
    let run = check(&s).ok();
    assert_eq!(run.stdout, UP_TO_DATE);
    let run = reindex(&s);
    assert_eq!(run.stdout, "reindexed index.md\n", "a directory that does not change is not refreshed");
}

#[test]
fn check_names_each_stale_directory() {
    let s = directory_store();
    s.write("mocs/people.md", &format!("{PEOPLE_HEAD}| Person | Where they appear |\n|---|---|\n| [[pat]] | x |\n"));
    s.write("mocs/orgs.md", &format!("{ORGS_HEAD}| Organisation | Where they appear |\n|---|---|\n| [[acme]] | x |\n"));
    reindex(&s);
    s.write("projects/p1.md", &page("P1", "project", "active", "summary: one\n"));
    let run = check(&s).code(1);
    assert_eq!(run.said(), ["pinax reindex --check: mocs/people.md, mocs/orgs.md stale (run `pinax reindex`)"]);
    assert_eq!(s.read("projects/p1.md"), page("P1", "project", "active", "summary: one\n"));
    s.write("index.md", "# changed by hand\n");
    let run = check(&s).code(1);
    assert_eq!(
        run.said(),
        ["pinax reindex --check: index.md, mocs/people.md, mocs/orgs.md stale (run `pinax reindex`)"]
    );
}

#[test]
fn a_row_whose_stem_two_people_share_is_left_alone_and_links_use_paths() {
    let s = directory_store();
    s.write("resources/team/pat.md", &fm("Pat Two", "resource", "active", &["person"], "summary: another pat\n"));
    s.write("areas/p1.md", &format!("{}\n[[resources/pat]]\n", page("P1 area", "area", "active", "summary: x\n")));
    let table = |col: &str| {
        format!(
            "{PEOPLE_HEAD}| Person | Where they appear |\n|---|---|\n| [[pat]] | old |\n| [[resources/pat]] | {col} |\n"
        )
    };
    s.write("mocs/people.md", &table("old"));
    reindex(&s);
    assert_eq!(s.read("mocs/people.md"), table("[[a1]], [[areas/p1]], [[projects/p1]]"));
}

#[test]
fn a_directory_without_the_column_or_missing_is_left_alone() {
    let s = directory_store();
    let text = format!("{PEOPLE_HEAD}| Person | Role |\n|---|---|\n| [[pat]] | lead |\n");
    s.write("mocs/people.md", &text);
    let run = reindex(&s);
    assert_eq!(run.stdout, "reindexed index.md\n");
    assert_eq!(s.read("mocs/people.md"), text);
    assert!(!s.store().join("mocs/orgs.md").exists());
}

// ------------------------------------------------------------------ refusals

const LOCKED: &str = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)";

#[test]
fn a_locked_store_refuses_reindex_and_its_check() {
    let s = Sandbox::new();
    s.locked_store();
    for args in [&["reindex"][..], &["reindex", "--check"]] {
        let run = s.pinax(args).code(1);
        assert_eq!(run.said(), [LOCKED], "{args:?}");
        assert_eq!(run.stdout, "");
    }
    assert!(!s.store().join("index.md").exists());
}

#[test]
fn a_plain_store_refuses_reindex_but_is_checked() {
    let s = Sandbox::new();
    s.git_init();
    s.write("projects/p.md", &page("P", "project", "active", "summary: one\n"));
    s.commit_all("projects: 1 file");
    let run = s.pinax(&["reindex"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert!(!s.store().join("index.md").exists());
    let run = check(&s).code(1);
    assert_eq!(run.said(), ["pinax reindex --check: index.md stale (run `pinax reindex`)"]);
}

#[test]
fn a_page_still_ciphertext_stops_it_before_anything_is_written() {
    let s = store();
    s.write("projects/a.md", &page("A", "project", "active", "summary: one\n"));
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x01\x02\x03");
    s.write_bytes("projects/x.md", &cipher);
    let run = s.pinax(&["reindex"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: projects/x.md is still ciphertext — run `pinax encrypt --unlock` (needs your GPG key)"]
    );
    assert_eq!(run.stdout, "");
    assert!(!s.store().join("index.md").exists());
}
