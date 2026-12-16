//! `pinax links --to P [--json]` (E08): the pages that link to P (brain.py's `resolve_page`, `_backlink_pages`,
//! `cmd_links`, `_store_head`, `_ui_store`, `_doc_head`, `_links_doc` and `_link_ref`; test_fast_readmodels' links
//! cases, test_fast_contracts' links document and golden, test_fast_fields' `with` and `subject` backlinks).
//!
//! P is resolved by slug or path: a store file named by its path (with or without `.md`, or absolute), else the one
//! page whose stem is P's; none is NotFound (`pinax: no page matching 'P'`), several Ambiguous (`pinax: ambiguous ref
//! 'P': <paths>`), exit 1. A page links to P when its links (as the lint reads them: `parent`, `source`, `links`,
//! `with`, `subject`, the body outside verbatim spans) name P's stem or its path; P itself is never its own backlink.
//!
//! The text form is one line per page, its reference as a link would write it (the slug for a page directly under a
//! bucket, the path without `.md` deeper), sorted; `(no pages link to <stem>)` when there is none. The `--json` form is
//! pinax.links/1: the contract's head (schema, date, generated_at, the StoreHead) then `to` and `from`, each a PageRef
//! (path, stem, title, sensitive), `from` sorted by path. It answers a locked store, or no store, with its own
//! document; the text form refuses a locked store.

use std::fs;

use pinax_spec::{Run, Sandbox, golden};
use serde_json::{Value, json};

/// A page with frontmatter titled `title`, its body after it.
fn page(title: &str, body: &str) -> String {
    format!("---\ntitle: {title}\nkind: project\nstatus: active\nowner: me\n---\n\n{body}")
}

/// The stderr lines that are not the fixed clock's note.
fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

/// `pinax links --to <to> <args>`.
fn to(s: &Sandbox, to: &str, args: &[&str]) -> Run {
    let mut argv = vec!["links", "--to", to];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The stamped store every test starts from: `projects/p.md` and `others` (path, text).
fn store(others: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.write(".pinax-version", "23\n");
    s.write("projects/p.md", &page("P", ""));
    for (rel, text) in others {
        s.write(rel, text);
    }
    s
}

/// The store's path as the contract names it: absolute, its links resolved.
fn store_path(s: &Sandbox) -> String {
    fs::canonicalize(s.store()).expect("the store exists").to_str().expect("UTF-8").to_owned()
}

/// A PageRef as the contract writes it.
fn page_ref(path: &str, stem: &str, title: &str) -> Value {
    json!({"path": path, "stem": stem, "title": title, "sensitive": false})
}

// ------------------------------------------------------------------ backlinks as text

#[test]
fn the_pages_that_link_to_a_page_one_per_line_sorted_by_reference() {
    let s = store(&[
        ("areas/zeta.md", &page("Zeta", "see [[p]]\n")),
        ("projects/sub/alpha.md", &page("Alpha", "see [[projects/p|the p]]\n")),
        ("goals/g.md", &page("G", "see [[p#part]]\n")),
        ("resources/no.md", &page("No", "see [[q]] and `[[p]]`\n")),
    ]);
    let run = to(&s, "p", &[]).ok();
    assert_eq!(run.stdout, "g\nprojects/sub/alpha\nzeta\n");
    assert!(said(&run).is_empty(), "{:?}", said(&run));
}

#[test]
fn a_page_no_page_links_to_says_so() {
    let s = store(&[("projects/q.md", &page("Q", "[[p]]\n"))]);
    assert_eq!(to(&s, "q", &[]).ok().stdout, "(no pages link to q)\n");
}

#[test]
fn a_page_is_not_its_own_backlink_and_index_and_personal_are_not_pages() {
    let s = store(&[("index.md", "[[p]]\n"), ("PERSONAL.md", "Read [[p]].\n"), ("raw/n.md", "[[p]]\n")]);
    s.write("projects/p.md", &page("P", "[[p]]\n"));
    assert_eq!(to(&s, "p", &[]).ok().stdout, "(no pages link to p)\n");
}

#[test]
fn parent_with_and_subject_are_backlinks() {
    // brain's test_with_and_subject_are_links_for_backlinks_and_mv, and a bare parent, which reindex nests by.
    let s = store(&[
        ("projects/child.md", "---\ntitle: Child\nkind: project\nparent: p\n---\n\nbody\n"),
        ("resources/n-0000a1.md", "---\ntitle: Series\nkind: resource\nwith:\n  - \"[[p]]\"\n---\n\nbody\n"),
        ("resources/n-0000d1.md", "---\ntitle: Review\nkind: resource\nsubject: \"[[p]]\"\n---\n\nbody\n"),
        ("projects/src.md", "---\ntitle: Src\nkind: project\nsource: \"[[p]]\"\nlinks:\n  - \"[[p]]\"\n---\n\nbody\n"),
    ]);
    assert_eq!(to(&s, "p", &[]).ok().stdout, "child\nn-0000a1\nn-0000d1\nsrc\n");
}

#[test]
fn a_page_without_frontmatter_and_a_nested_page_are_backlinks() {
    let s = store(&[("projects/bare.md", "no frontmatter, [[p]]\n"), ("archive/2025/old.md", &page("Old", "[[p]]\n"))]);
    assert_eq!(to(&s, "p", &[]).ok().stdout, "archive/2025/old\nbare\n");
}

#[test]
fn a_page_that_cannot_be_read_is_no_backlink() {
    let s = store(&[]);
    s.write_bytes("projects/b.md", b"\xff\xfe [[p]]\n");
    assert_eq!(to(&s, "p", &[]).ok().stdout, "(no pages link to p)\n");
}

// ------------------------------------------------------------------ resolving the page

#[test]
fn the_page_is_named_by_slug_path_or_absolute_path() {
    let s = store(&[("areas/a.md", &page("A", "[[p]]\n"))]);
    let absolute = s.store().join("projects/p.md");
    for named in ["p", "projects/p.md", "projects/p", absolute.to_str().expect("UTF-8"), "elsewhere/p"] {
        assert_eq!(to(&s, named, &[]).ok().stdout, "a\n", "{named}");
    }
}

#[test]
fn an_absolute_path_without_md_is_its_file_before_its_stem() {
    let s = store(&[
        ("areas/dup.md", &page("D", "")),
        ("goals/dup.md", &page("D", "")),
        ("resources/r.md", &page("R", "[[areas/dup]]\n")),
    ]);
    let absolute = s.store().join("areas/dup");
    assert_eq!(to(&s, absolute.to_str().expect("UTF-8"), &[]).ok().stdout, "r\n");
}

#[test]
fn a_name_never_leads_out_of_the_store_through_a_link() {
    // projects/x.md links to a page outside the store: it is no store file, so its title is never read or published.
    let s = store(&[]);
    let outside = s.root().join("outside");
    fs::create_dir_all(&outside).expect("a directory");
    fs::write(outside.join("x.md"), page("Secret outside", "")).expect("the page");
    std::os::unix::fs::symlink(outside.join("x.md"), s.store().join("projects/x.md")).expect("the link");
    let run = to(&s, "projects/x.md", &["--json"]).code(1);
    assert!(run.stdout.is_empty(), "{}", run.stdout);
    assert_eq!(said(&run), ["pinax: no page matching 'projects/x.md'"]);
}

#[test]
fn a_page_matching_nothing_is_not_found() {
    let s = store(&[]);
    for named in ["nope", "projects", "projects/nope.md"] {
        let run = to(&s, named, &[]).code(1);
        assert_eq!(run.stdout, "");
        assert_eq!(said(&run), [format!("pinax: no page matching '{named}'")]);
    }
}

#[test]
fn a_stem_two_pages_share_is_ambiguous_and_the_path_form_is_not() {
    let s = store(&[
        ("areas/dup.md", &page("D", "")),
        ("goals/dup.md", &page("D", "")),
        ("resources/r.md", &page("R", "[[areas/dup]]\n")),
    ]);
    let run = to(&s, "dup", &[]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), ["pinax: ambiguous ref 'dup': goals/dup.md, areas/dup.md"]);
    let run = to(&s, "dup", &["--json"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), ["pinax: ambiguous ref 'dup': goals/dup.md, areas/dup.md"]);
    assert_eq!(to(&s, "areas/dup", &[]).ok().stdout, "r\n");
}

#[test]
fn a_page_not_found_prints_no_document() {
    let s = store(&[]);
    let run = to(&s, "nope", &["--json"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), ["pinax: no page matching 'nope'"]);
}

// ------------------------------------------------------------------ pinax.links/1

#[test]
fn the_document_matches_its_golden() {
    // brain's tests/golden/links.json: project-x, which nothing links to, on the golden's date.
    let s = Sandbox::new().at("2026-12-09T09:00:00Z");
    s.write(".pinax-version", "23\n");
    s.write(
        "projects/project-x.md",
        "---\ntitle: Project X\nkind: project\nstatus: active\nowner: me\nparent: \"[[example-goal]]\"\n---\n\n# X\n",
    );
    s.write("goals/example-goal.md", "---\ntitle: Example goal\nkind: goal\nstatus: active\n---\n\n# G\n");
    let run = to(&s, "project-x", &["--json"]).ok();
    assert!(run.stdout.contains("\"generated_at\": \"2026-12-09T09:00:00+00:00\",\n"), "{}", run.stdout);
    let normalised =
        run.stdout.replace(&store_path(&s), "<store>").replace("2026-12-09T09:00:00+00:00", "<generated_at>");
    golden("links", &normalised);
}

#[test]
fn the_document_names_the_page_and_its_backlinks_sorted_by_path() {
    let s = store(&[
        ("projects/sub/alpha.md", &page("Alpha", "[[p]]\n")),
        ("areas/zeta.md", "no frontmatter: [[projects/p]]\n"),
        ("goals/g.md", "---\nkind: goal\n---\n\n[[p]]\n"),
    ]);
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(doc["to"], page_ref("projects/p.md", "p", "P"));
    assert_eq!(
        doc["from"],
        json!([
            page_ref("areas/zeta.md", "zeta", "zeta"),
            page_ref("goals/g.md", "g", "g"),
            page_ref("projects/sub/alpha.md", "alpha", "Alpha"),
        ])
    );
}

#[test]
fn the_head_is_the_contract_the_date_the_time_and_the_store() {
    let s = store(&[]);
    let run = to(&s, "p", &["--json"]).ok();
    // The keys in the order the document writes them: serde_json's Value sorts its keys, so they are read off the text.
    let keys: Vec<&str> =
        run.stdout.lines().filter_map(|l| l.strip_prefix("  \"")).filter_map(|l| l.split('"').next()).collect();
    assert_eq!(keys, ["schema", "date", "generated_at", "store", "to", "from"]);
    let doc = run.json();
    assert_eq!(doc["schema"], "pinax.links/1");
    assert_eq!(doc["date"], "2026-01-15");
    assert_eq!(doc["generated_at"], "2026-01-15T09:00:00+00:00");
    assert_eq!(
        doc["store"],
        json!({"path": store_path(&s), "version": 23, "cli_version": 23, "state": "unlocked", "interrupted": false,
               "remedy": null})
    );
}

#[test]
fn generated_at_is_local_time_with_its_offset() {
    let s = store(&[]).in_zone("<-05>5");
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(doc["date"], "2026-01-15");
    assert_eq!(doc["generated_at"], "2026-01-15T04:00:00-05:00");
    let s = Sandbox::new().at("2026-01-15T23:30:00Z").in_zone("<+0530>-5:30");
    s.write("projects/p.md", &page("P", ""));
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(
        (doc["date"].as_str(), doc["generated_at"].as_str()),
        (Some("2026-01-16"), Some("2026-01-16T05:00:00+05:30"))
    );
}

#[test]
fn an_unstamped_store_has_no_version() {
    let s = Sandbox::new();
    s.write("projects/p.md", &page("P", ""));
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(doc["store"]["version"], Value::Null);
    s.write(".pinax-version", "22\n");
    assert_eq!(to(&s, "p", &["--json"]).ok().json()["store"]["version"], 22);
}

#[test]
fn non_ascii_is_escaped_as_python_prints_it() {
    let s = store(&[("areas/a.md", &page("Café — ünïcode", "[[p]]\n"))]);
    let run = to(&s, "p", &["--json"]).ok();
    assert!(run.stdout.contains("\"title\": \"Caf\\u00e9 \\u2014 \\u00fcn\\u00efcode\","), "{}", run.stdout);
    assert!(run.stdout.is_ascii());
}

#[test]
fn the_text_and_the_document_name_the_same_pages() {
    let s = store(&[("areas/zeta.md", &page("Zeta", "[[p]]\n")), ("projects/sub/alpha.md", &page("Alpha", "[[p]]\n"))]);
    let text = to(&s, "p", &[]).ok().stdout;
    let doc = to(&s, "p", &["--json"]).ok().json();
    let stems: Vec<&str> = doc["from"].as_array().expect("a list").iter().filter_map(|r| r["stem"].as_str()).collect();
    assert_eq!(stems, ["zeta", "alpha"]);
    assert_eq!(text, "projects/sub/alpha\nzeta\n");
}

#[test]
fn the_same_store_and_clock_give_the_same_bytes() {
    let s = store(&[("areas/a.md", &page("A", "[[p]]\n"))]);
    let once = to(&s, "p", &["--json"]).ok().stdout;
    assert_eq!(to(&s, "p", &["--json"]).ok().stdout, once);
}

// ------------------------------------------------------------------ the store's state

#[test]
fn a_locked_store_answers_with_an_empty_document_and_the_text_form_refuses() {
    let s = Sandbox::new();
    s.locked_store();
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(doc["schema"], "pinax.links/1");
    assert_eq!(
        doc["store"],
        json!({"path": store_path(&s), "version": null, "cli_version": 23, "state": "locked", "interrupted": false,
               "remedy": "pinax encrypt --unlock (needs your GPG key)"})
    );
    assert_eq!((&doc["to"], &doc["from"]), (&Value::Null, &json!([])));
    let run = to(&s, "p", &[]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]);
}

#[test]
fn a_plain_store_is_read_and_says_so() {
    let s = store(&[("areas/a.md", &page("A", "[[p]]\n"))]);
    s.git_init();
    s.commit_all("store");
    let doc = to(&s, "p", &["--json"]).ok().json();
    assert_eq!(
        doc["store"],
        json!({"path": store_path(&s), "version": 23, "cli_version": 23, "state": "plain", "interrupted": false,
               "remedy": "this store is not encrypted: create an encrypted store with `pinax init` and copy its \
                          content in"})
    );
    assert_eq!(doc["from"], json!([page_ref("areas/a.md", "a", "A")]));
    assert_eq!(to(&s, "p", &[]).ok().stdout, "a\n");
}

#[test]
fn no_store_is_state_off() {
    let s = Sandbox::new();
    for make in [false, true] {
        if make {
            fs::create_dir_all(s.store()).expect("an empty store directory");
        }
        let doc = to(&s, "p", &["--json"]).ok().json();
        // The path as far as it exists with its links resolved: the sandbox's root may be under a link (macOS's /var).
        let root = fs::canonicalize(s.root()).expect("the sandbox's root");
        let path = root.join("store").to_str().expect("UTF-8").to_owned();
        assert_eq!(
            doc["store"],
            json!({"path": path, "version": null, "cli_version": 23, "state": "off", "interrupted": false,
                   "remedy": format!("no pinax store at {path}: `pinax init` or `pinax clone <url>`")}),
            "an empty directory: {make}"
        );
        assert_eq!((&doc["to"], &doc["from"]), (&Value::Null, &json!([])));
    }
}
