//! `pinax links [--strict] [--json]` (E08): the link lint (brain.py's `_link_lint`, `_page_wiki_targets`,
//! `_verbatim_spans`, `_link_universe`, `_link_problem` and `cmd_links`; the link cases of test_fast_gate and
//! test_fast_fields).
//!
//! Internal links are `[[wikilinks]]`: a bare slug resolves by file name across the store's markdown files (what git
//! sees, never under a hidden directory or tmp/), a path form by its store path. A broken or ambiguous one is an
//! error. A relative markdown link (`[text](../x.md)`) is a warning; an external one (a scheme, an in-page anchor) and
//! an image are nothing. The links read are a page's `parent` (a bare one too), `source`, `links`, `with` and
//! `subject`, and its body outside the verbatim spans (code fences, inline code, HTML comments). The sources are the
//! pages, then index.md and PERSONAL.md; log.md, the manual's files, raw/ and log-archive/ are never linted.
//!
//! Warnings, then errors, go to stderr, then the count of errors; `links ok` on stdout when there is neither. The exit
//! status is 1 on errors, and on warnings with --strict. `--json` prints `{"errors": […], "warnings": […]}` as
//! Python's `json.dumps(indent=2)` does, non-ASCII escaped.

use std::fs;

use pinax_spec::{CRYPT_HEADER, Run, Sandbox};

/// A page with frontmatter titled `title`, its body after it.
fn page(title: &str, body: &str) -> String {
    format!("---\ntitle: {title}\nkind: project\nstatus: active\nowner: me\n---\n\n{body}")
}

/// The stderr lines that are not the fixed clock's note.
fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

/// `pinax links <args>`.
fn links(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["links"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The broken-link error of `target` in `source`.
fn broken(source: &str, target: &str) -> String {
    format!("error: {source}: broken link [[{target}]] — no such page")
}

/// A store holding `projects/l.md` with `body`, and `others` (path, text) beside it.
fn store(body: &str, others: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.write("projects/l.md", &page("L", body));
    for (rel, text) in others {
        s.write(rel, text);
    }
    s
}

/// The errors and warnings `links` reports for `body` in `projects/l.md` beside `others`, without the count line.
fn reported(body: &str, others: &[(&str, &str)]) -> Vec<String> {
    let s = store(body, others);
    let run = links(&s, &[]);
    said(&run).into_iter().filter(|l| !l.starts_with("pinax links: ")).map(str::to_owned).collect()
}

// ------------------------------------------------------------------ a clean store, broken and ambiguous links

#[test]
fn a_store_whose_links_resolve_is_ok() {
    let s = store("see [[t]], [[projects/t]] and [[t|the t]]\n", &[("projects/t.md", &page("T", ""))]);
    let run = links(&s, &[]).ok();
    assert_eq!(run.stdout, "links ok\n");
    assert!(said(&run).is_empty(), "{:?}", said(&run));
}

#[test]
fn an_empty_to_lints() {
    // brain tests `--to` for truth: an empty one is no page, so the lint runs, and `--json` is the lint's.
    let s = store("[[nope]]\n", &[]);
    let run = links(&s, &["--to", ""]).code(1);
    assert_eq!(
        said(&run),
        [broken("projects/l.md", "nope").as_str(), "pinax links: 1 broken/ambiguous internal link(s)"]
    );
    let run = links(&s, &["--to", "", "--json"]).code(1);
    assert!(run.json().get("errors").is_some(), "{}", run.stdout);
}

#[test]
fn an_empty_store_is_ok() {
    let s = Sandbox::new();
    s.write("projects/.gitkeep", "");
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

#[test]
fn an_ambiguous_or_broken_link_fails_and_the_path_form_passes() {
    let s = store(
        "see [[dup]] and [[goals/dup]]\n",
        &[("projects/dup.md", &page("D", "")), ("areas/dup.md", &page("D", ""))],
    );
    let run = links(&s, &[]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(
        said(&run),
        [
            "error: projects/l.md: ambiguous link [[dup]] — matches areas/dup.md, projects/dup.md; use the path form",
            &broken("projects/l.md", "goals/dup"),
            "pinax links: 2 broken/ambiguous internal link(s)",
        ]
    );
    s.write("projects/l.md", &page("L", "see [[projects/dup]] and [[areas/dup|the area]]\n"));
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

#[test]
fn each_source_reports_its_targets_in_order_once_each() {
    let got = reported("[[zeta]] [[alpha]] [[zeta]] [[m/x]]\n", &[]);
    assert_eq!(
        got,
        [broken("projects/l.md", "alpha"), broken("projects/l.md", "m/x"), broken("projects/l.md", "zeta")]
    );
}

#[test]
fn an_anchor_and_a_label_are_not_part_of_the_target_and_it_is_stripped() {
    let got = reported("[[t#part]] [[t|label]] [[ t ]] [[nope#part|label]]\n", &[("areas/t.md", &page("T", ""))]);
    assert_eq!(got, [broken("projects/l.md", "nope")]);
}

#[test]
fn sources_are_the_pages_bucket_by_bucket_then_index_and_personal() {
    let s = Sandbox::new();
    for rel in ["resources/r.md", "areas/a.md", "projects/p.md", "goals/g.md", "mocs/m.md", "archive/x.md"] {
        s.write(rel, &page("X", &format!("[[nope-{}]]\n", rel.replace('/', "-"))));
    }
    s.write("index.md", "# index\n\n[[nope-index]]\n");
    s.write("PERSONAL.md", "Read [[nope-personal]].\n");
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [
            "error: goals/g.md: broken link [[nope-goals-g.md]] — no such page",
            "error: projects/p.md: broken link [[nope-projects-p.md]] — no such page",
            "error: areas/a.md: broken link [[nope-areas-a.md]] — no such page",
            "error: mocs/m.md: broken link [[nope-mocs-m.md]] — no such page",
            "error: archive/x.md: broken link [[nope-archive-x.md]] — no such page",
            "error: resources/r.md: broken link [[nope-resources-r.md]] — no such page",
            "error: index.md: broken link [[nope-index]] — no such page",
            "error: PERSONAL.md: broken link [[nope-personal]] — no such page",
            "pinax links: 8 broken/ambiguous internal link(s)",
        ]
    );
}

#[test]
fn an_index_linked_out_of_the_store_is_not_read() {
    let s = Sandbox::new();
    s.write("projects/p.md", &page("P", ""));
    let outside = s.root().join("outside.md");
    fs::write(&outside, "[[nope-outside]]\n").expect("the file");
    std::os::unix::fs::symlink(&outside, s.store().join("index.md")).expect("the link");
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

#[test]
fn a_page_without_frontmatter_and_a_nested_page_are_linted() {
    let s = Sandbox::new();
    s.write("projects/bare.md", "no frontmatter, [[nope]]\n");
    s.write("projects/deep/er/n.md", &page("N", "[[nope]]\n"));
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [
            broken("projects/bare.md", "nope").as_str(),
            &broken("projects/deep/er/n.md", "nope"),
            "pinax links: 2 broken/ambiguous internal link(s)"
        ]
    );
}

// ------------------------------------------------------------------ exempt files and directories

#[test]
fn the_manual_the_log_raw_and_the_archives_are_never_linted() {
    let s = Sandbox::new();
    for rel in ["AGENTS.md", "CLAUDE.md", "README.md", "log.md", "raw/note.md", "raw/inbox/c.md", "log-archive/2025.md"]
    {
        s.write(rel, "an example [[page]] and [[hub]]\n");
    }
    s.write("projects/p.md", &page("P", ""));
    let run = links(&s, &[]).ok();
    assert_eq!(run.stdout, "links ok\n");
}

#[test]
fn any_markdown_file_of_the_store_satisfies_a_link() {
    let got = reported(
        "[[README]] [[raw/note]] [[note]] [[log-archive/2025]] [[deep]]\n",
        &[("README.md", "# r\n"), ("raw/note.md", "n\n"), ("log-archive/2025.md", "l\n"), ("other/deep.md", "d\n")],
    );
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn a_file_that_is_not_markdown_satisfies_no_link() {
    let got = reported("[[t]] [[raw/t]]\n", &[("raw/t.txt", "t\n"), ("projects/t", "t\n")]);
    assert_eq!(got, [broken("projects/l.md", "raw/t"), broken("projects/l.md", "t")]);
}

#[test]
fn scratch_under_tmp_and_hidden_directories_is_not_a_page() {
    // brain's test_scratch_under_tmp_is_not_a_page: tmp/ reserves no slug, satisfies no link, makes none ambiguous,
    // and is not linted; a hidden directory (Obsidian's .trash) neither.
    let got = reported(
        "see [[how]] and [[gone]]\n",
        &[
            ("tmp/a/how.md", &page("How", "[[nope]]\n")),
            ("tmp/b/how.md", &page("How", "")),
            (".trash/gone.md", &page("Gone", "")),
            ("projects/.drafts/gone.md", &page("Gone", "[[nope]]\n")),
        ],
    );
    assert_eq!(got, [broken("projects/l.md", "gone"), broken("projects/l.md", "how")]);
}

#[test]
fn a_file_git_ignores_satisfies_no_link_and_an_untracked_one_does() {
    let s = store("see [[draft]] and [[fresh]]\n", &[(".gitignore", "drafts/\n"), ("drafts/draft.md", "d\n")]);
    s.git_init();
    s.commit_all("store");
    s.write("areas/fresh.md", &page("Fresh", ""));
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [broken("projects/l.md", "draft").as_str(), "pinax links: 1 broken/ambiguous internal link(s)"]
    );
}

#[test]
fn a_page_that_cannot_be_read_is_skipped_and_still_satisfies_a_link() {
    let s = store("see [[c]] and [[b]]\n", &[]);
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"[[nope]] ciphertext");
    s.write_bytes("projects/c.md", &cipher);
    s.write_bytes("projects/b.md", b"\xff\xfe [[nope]]\n");
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

// ------------------------------------------------------------------ the frontmatter's links

#[test]
fn parent_source_links_with_and_subject_are_links() {
    let fm = "---\ntitle: L\nkind: project\nstatus: active\nparent: \"[[p-nope]]\"\nsource: \"[[s-nope]]\"\nlinks:\n  - \
              \"[[l-nope]]\"\n  - https://example.com/x\nwith:\n  - \"[[w-nope]]\"\nsubject: \"[[j-nope]]\"\n---\n\nbody\n";
    let s = Sandbox::new();
    s.write("projects/l.md", fm);
    let run = links(&s, &[]).code(1);
    let want: Vec<String> =
        ["j-nope", "l-nope", "p-nope", "s-nope", "w-nope"].iter().map(|t| broken("projects/l.md", t)).collect();
    assert_eq!(said(&run)[..5], want);
}

#[test]
fn a_bare_parent_is_a_link_and_other_bare_fields_are_not() {
    let fm = "---\ntitle: L\nkind: project\nparent: hub\nsource: src\nwith: someone\nsubject: me\n---\n\nbody\n";
    let s = Sandbox::new();
    s.write("projects/l.md", fm);
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [broken("projects/l.md", "hub").as_str(), "pinax links: 1 broken/ambiguous internal link(s)"]
    );
    s.write("areas/hub.md", &page("Hub", ""));
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

#[test]
fn a_link_in_a_field_that_is_not_a_reference_is_not_linted() {
    let fm = "---\ntitle: \"[[t-nope]]\"\nkind: project\nsummary: \"see [[s-nope]]\"\n---\n\nbody\n";
    let s = Sandbox::new();
    s.write("projects/l.md", fm);
    assert_eq!(links(&s, &[]).ok().stdout, "links ok\n");
}

// ------------------------------------------------------------------ verbatim spans

#[test]
fn links_in_code_fences_are_left_alone() {
    let body = "```\n[[a]]\n```\n~~~md\n[[b]]\n~~~\n   ```\n[[c]]\n   ```\n[[out]]\n";
    assert_eq!(reported(body, &[]), [broken("projects/l.md", "out")]);
}

#[test]
fn a_fence_closes_on_its_own_character_at_least_as_long_with_nothing_after() {
    let body = "````\n[[a]]\n```\n[[b]]\n~~~~\n[[c]]\n````x\n[[d]]\n`````\n[[out]]\n";
    assert_eq!(reported(body, &[]), [broken("projects/l.md", "out")]);
    assert_eq!(
        reported("```\n[[a]]\n```  \n[[out]]\n", &[]),
        [broken("projects/l.md", "out")],
        "spaces after a closer"
    );
}

#[test]
fn an_unclosed_fence_runs_to_the_end() {
    assert_eq!(reported("[[out]]\n```\n[[a]]\n\n[[b]]\n", &[]), [broken("projects/l.md", "out")]);
}

#[test]
fn four_spaces_make_no_fence_and_an_indented_code_block_is_linted() {
    // brain's spans: a fence is indented by at most three spaces, and an indented code block is not verbatim.
    assert_eq!(reported("    ```\n    [[a]]\n    ```\n", &[]), [broken("projects/l.md", "a")]);
}

#[test]
fn inline_code_and_html_comments_are_left_alone() {
    let body = "`[[a]]` and `see [[b]] here` and <!-- [[c]]\n[[d]] --> and [[out]] `x\n[[out2]]`\n";
    assert_eq!(reported(body, &[]), [broken("projects/l.md", "out"), broken("projects/l.md", "out2")]);
}

// ------------------------------------------------------------------ markdown links

/// The warning a relative markdown link to `target` in projects/l.md gives.
fn relative(target: &str) -> String {
    format!(
        "warning: projects/l.md: relative markdown link ({target}) — internal links are [[wikilinks]], external ones \
         full URLs; a relative path breaks silently when either side moves"
    )
}

#[test]
fn a_relative_markdown_link_warns_and_fails_only_with_strict() {
    let s = store("see [the doc](../repo/doc.md)\n", &[]);
    let run = links(&s, &[]).ok();
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), [relative("../repo/doc.md")]);
    let run = links(&s, &["--strict"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(said(&run), [relative("../repo/doc.md")]);
}

#[test]
fn external_links_anchors_images_and_verbatim_markdown_are_nothing() {
    let body = "[a](https://example.com/x) [b](mailto:me@example.com) [c](dstask:6) [d](#heading) ![e](img.png) \
                `[f](g.md)`\n";
    assert_eq!(reported(body, &[]), Vec::<String>::new());
}

#[test]
fn a_markdown_target_is_read_without_its_brackets_and_title() {
    let body = "[a](<one.md>) [b](two.md \"Title\") [c](three.md)\n";
    assert_eq!(reported(body, &[]), [relative("one.md"), relative("two.md"), relative("three.md")]);
}

#[test]
fn warnings_come_before_errors() {
    let s = store("[x](x.md) [[nope]]\n", &[]);
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [
            relative("x.md").as_str(),
            &broken("projects/l.md", "nope"),
            "pinax links: 1 broken/ambiguous internal link(s)"
        ]
    );
}

// ------------------------------------------------------------------ --json

#[test]
fn json_is_the_errors_and_the_warnings_as_python_prints_them() {
    let s = store("[x](x.md) [[nope]] [[café]]\n", &[]);
    let run = links(&s, &["--json"]).code(1);
    assert_eq!(
        run.stdout,
        "{\n  \"errors\": [\n    \"projects/l.md: broken link [[caf\\u00e9]] \\u2014 no such page\",\n    \
         \"projects/l.md: broken link [[nope]] \\u2014 no such page\"\n  ],\n  \"warnings\": [\n    \
         \"projects/l.md: relative markdown link (x.md) \\u2014 internal links are [[wikilinks]], external ones full \
         URLs; a relative path breaks silently when either side moves\"\n  ]\n}\n"
    );
    assert!(said(&run).is_empty(), "{:?}", said(&run));
}

#[test]
fn json_of_a_clean_store_is_empty_lists_and_strict_fails_it_on_warnings() {
    let s = store("[[t]]\n", &[("projects/t.md", &page("T", ""))]);
    assert_eq!(links(&s, &["--json"]).ok().stdout, "{\n  \"errors\": [],\n  \"warnings\": []\n}\n");
    s.write("projects/l.md", &page("L", "[x](x.md)\n"));
    let run = links(&s, &["--json", "--strict"]).code(1);
    assert_eq!(run.json()["warnings"].as_array().map(Vec::len), Some(1));
}

// ------------------------------------------------------------------ the store's state

#[test]
fn a_locked_store_refuses_it() {
    let s = Sandbox::new();
    s.locked_store();
    for args in [&[][..], &["--json"]] {
        let run = links(&s, args).code(1);
        assert_eq!(run.stdout, "");
        assert_eq!(
            said(&run),
            ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]
        );
    }
}

#[test]
fn a_plain_store_is_linted() {
    let s = store("[[nope]]\n", &[]);
    s.git_init();
    s.commit_all("store");
    let run = links(&s, &[]).code(1);
    assert_eq!(
        said(&run),
        [broken("projects/l.md", "nope").as_str(), "pinax links: 1 broken/ambiguous internal link(s)"]
    );
}
