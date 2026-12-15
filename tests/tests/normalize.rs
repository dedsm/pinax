//! `pinax normalize [paths]` (E41): each page's frontmatter rewritten canonically, byte for byte as brain writes it
//! (brain.py's `parse_page`, `serialize`, `_normalize_paths`, `_fill_gitkeeps`, `_store_gitkeeps`, `_store_md_files`
//! and `cmd_normalize`; the normalize cases of test_fast_fields and test_fast_encryption, the writer refusals of
//! test_slow_encryption).
//!
//! A page is rewritten only when normalizing changes what its frontmatter reads as: status and kind lowercased and
//! their synonyms mapped, tags sorted with their duplicates dropped, `owner: me` where no owner is, a bare `parent`,
//! `with` or `subject` made a wikilink (`subject: me` stays), and the scaffold's sentinel date (1970-01-01) in
//! `created` or `updated` made today. The rewrite is brain's serialisation: the known fields in the registry's order,
//! then the others in the page's, comments and lines nothing could read dropped, one blank line before the body.
//!
//! With no paths it reads every page git sees in the page buckets (tracked, and untracked but not ignored; every file
//! when git cannot say), never under a hidden directory or tmp/, and fills every empty `.gitkeep`. Each page it
//! changed is one `normalized <path>` line, in the buckets' order; nothing changed is `nothing to normalize`. A locked
//! or plain store refuses it before it reads a page.

use std::path::Path;

use pinax_spec::{CRYPT_HEADER, Run, Sandbox};

/// Today on the sandbox's clock.
const TODAY: &str = "2026-01-15";

/// What brain writes in a `.gitkeep` (brain.py's `GITKEEP`).
const GITKEEP: &str = "# keeps this directory in git (an empty file cannot be stored encrypted)\n";

/// A page normalize leaves as it is: canonical frontmatter, `extra` lines after `updated`, and a body.
fn canonical(title: &str, kind: &str, extra: &str) -> String {
    format!(
        "---\ntitle: {title}\nkind: {kind}\nstatus: active\nowner: me\ncreated: 2026-01-01\nupdated: 2026-01-01\n\
         {extra}---\n\n# {title}\n"
    )
}

/// `pinax normalize <args>` in `s`, which must exit 0; its stdout.
#[track_caller]
fn normalize(s: &Sandbox, args: &[&str]) -> String {
    let mut argv = vec!["normalize"];
    argv.extend_from_slice(args);
    s.pinax(&argv).ok().stdout
}

/// The stderr lines that are not the fixed clock's note.
fn said(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| !l.starts_with("pinax: clock overridden")).collect()
}

/// `normalized <path>` for each of `paths`, one per line.
fn lines(paths: &[&str]) -> String {
    paths.iter().map(|p| format!("normalized {p}\n")).collect()
}

/// Writes `input` at `rel` in a store of its own, normalizes it, and checks the page became `want` and the run said
/// so; then that a second run changes nothing.
#[track_caller]
fn rewritten(input: &str, want: &str) {
    let s = Sandbox::new();
    let rel = "projects/p.md";
    s.write(rel, input);
    assert_eq!(normalize(&s, &[]), lines(&[rel]), "input:\n{input}");
    assert_eq!(s.read(rel), want, "input:\n{input}");
    assert_eq!(normalize(&s, &[]), "nothing to normalize\n", "normalize is stable");
    assert_eq!(s.read(rel), want);
}

/// Writes `input` at `rel` in a store of its own, normalizes it, and checks nothing changed.
#[track_caller]
fn left_alone(rel: &str, input: &str) {
    let s = Sandbox::new();
    s.write(rel, input);
    assert_eq!(normalize(&s, &[]), "nothing to normalize\n", "{rel}:\n{input}");
    assert_eq!(s.read(rel), input, "{rel}");
}

// ------------------------------------------------------------------ what a rewrite changes

#[test]
fn status_and_kind_synonyms_become_their_canonical_values() {
    let statuses = [
        ("in-progress", "active"),
        ("in_progress", "active"),
        ("wip", "active"),
        ("todo", "planned"),
        ("to-do", "planned"),
        ("backlog", "planned"),
        ("complete", "done"),
        ("completed", "done"),
        ("finished", "done"),
        ("cancelled", "archived"),
        ("canceled", "archived"),
        ("dormant", "archived"),
        ("Active", "active"),
        ("WIP", "active"),
    ];
    for (written, canonical_status) in statuses {
        let page = |status: &str| canonical("P", "project", "").replace("status: active", &format!("status: {status}"));
        rewritten(&page(written), &page(canonical_status));
    }
    for (written, kind) in [("decision", "project"), ("note", "resource"), ("reference", "resource"), ("Area", "area")]
    {
        rewritten(&canonical("P", written, ""), &canonical("P", kind, ""));
    }
}

#[test]
fn tags_are_sorted_once_each_and_written_inline() {
    rewritten(&canonical("P", "project", "tags: [b, a, b]\n"), &canonical("P", "project", "tags: [a, b]\n"));
    rewritten(&canonical("P", "project", "tags:\n  - z\n  - y\n"), &canonical("P", "project", "tags: [y, z]\n"));
    rewritten(
        &canonical("P", "project", "tags: [b, \"@x\", a]\n"),
        &canonical("P", "project", "tags: [\"@x\", a, b]\n"),
    );
}

#[test]
fn a_page_without_an_owner_is_mine() {
    let mine = canonical("P", "project", "");
    rewritten(&mine.replace("owner: me\n", ""), &mine);
    rewritten(&mine.replace("owner: me\n", "owner: \n"), &mine);
    let theirs = mine.replace("owner: me", "owner: sam");
    left_alone("projects/p.md", &theirs);
}

#[test]
fn a_page_without_a_status_or_kind_gets_empty_ones() {
    // brain's `str(page.fields.get("status", "")).lower()`: the field is written, empty.
    rewritten("---\ntitle: N\n---\nbody\n", "---\ntitle: N\nkind: \nstatus: \nowner: me\n---\n\nbody\n");
}

#[test]
fn a_bare_parent_is_a_wikilink() {
    let base = canonical("P", "project", "parent: \"[[hub]]\"\n");
    rewritten(&base.replace("\"[[hub]]\"", "hub"), &base);
    rewritten(&base.replace("\"[[hub]]\"", "areas/hub"), &base.replace("[[hub]]", "[[areas/hub]]"));
    left_alone("projects/p.md", &base);
}

#[test]
fn a_bare_with_and_subject_are_wikilinks() {
    // brain's test_normalize_wraps_a_bare_with_and_subject.
    let s = Sandbox::new();
    let person = canonical("pat-doe", "resource", "tags: [person]\n");
    s.write("resources/pat-doe.md", &person);
    let series = |with: &str| canonical("S", "resource", &format!("{with}tags: [series]\n"));
    let review =
        |subject: &str| canonical("R", "resource", &format!("due: 2027-01-08\n{subject}tags: [perf-review]\n"));
    s.write("resources/n-0000a1.md", &series("with:\n  - pat-doe\n"));
    s.write("resources/n-0000a2.md", &series("with: pat-doe\n"));
    s.write("resources/n-0000a3.md", &series("with:\n  - \"[[pat-doe]]\"\n  - sam-roe\n"));
    s.write("resources/n-0000d1.md", &review("subject: me\n"));
    s.write("resources/n-0000d2.md", &review("subject: pat-doe\n"));
    let out = normalize(&s, &[]);
    assert_eq!(
        out,
        lines(&["resources/n-0000a1.md", "resources/n-0000a2.md", "resources/n-0000a3.md", "resources/n-0000d2.md"])
    );
    let wrapped = series("with:\n  - \"[[pat-doe]]\"\n");
    assert_eq!(s.read("resources/n-0000a1.md"), wrapped);
    assert_eq!(s.read("resources/n-0000a2.md"), wrapped);
    assert_eq!(s.read("resources/n-0000a3.md"), series("with:\n  - \"[[pat-doe]]\"\n  - \"[[sam-roe]]\"\n"));
    assert_eq!(s.read("resources/n-0000d1.md"), review("subject: me\n"), "subject: me stays");
    assert_eq!(s.read("resources/n-0000d2.md"), review("subject: \"[[pat-doe]]\"\n"));
    assert_eq!(s.read("resources/pat-doe.md"), person);
}

#[test]
fn the_scaffold_date_is_today() {
    let page = canonical("P", "project", "started: 1970-01-01\n");
    let seeded = page
        .replace("created: 2026-01-01", "created: 1970-01-01")
        .replace("updated: 2026-01-01", "updated: 1970-01-01");
    let stamped = page
        .replace("created: 2026-01-01", &format!("created: {TODAY}"))
        .replace("updated: 2026-01-01", &format!("updated: {TODAY}"));
    rewritten(&seeded, &stamped);
}

#[test]
fn a_rewrite_is_brain_s_serialisation() {
    let input = "---\n# a comment\nmood: calm\ntitle: Ship: the thing\nstatus: WIP\nkind: project\nnext: \"do: it\"\n\
                 stray line without a colon\nrepos:\n  - github.com/x/y\n  - '#hash'\nlinks: []\ncreated: 2026-01-01\n\
                 updated: 2026-01-02\nextra_note: [one, two]\nsummary:  padded \n---\n# Body\ntext\n";
    let want = "---\ntitle: \"Ship: the thing\"\nkind: project\nstatus: active\nnext: \"do: it\"\nowner: me\n\
                created: 2026-01-01\nupdated: 2026-01-02\nsummary: padded\nrepos:\n  - github.com/x/y\n  - \"#hash\"\n\
                links: []\nmood: calm\nextra_note:\n  - one\n  - two\n---\n\n# Body\ntext\n";
    rewritten(input, want);
}

#[test]
fn a_body_that_starts_with_a_blank_line_keeps_one() {
    let input = "---\ntitle: P\nkind: project\nstatus: wip\n---\n\n\nbody\n";
    let want = "---\ntitle: P\nkind: project\nstatus: active\nowner: me\n---\n\n\nbody\n";
    rewritten(input, want);
}

// ------------------------------------------------------------------ what is left as it is

#[test]
fn a_page_with_nothing_to_normalize_is_left_byte_for_byte() {
    // Keys out of order, a comment, quotes it would not write: none of it is normalize's to change.
    left_alone(
        "projects/p.md",
        "---\n# mine\nowner: me\nstatus: active\nkind: project\ntitle: 'P'\ncreated: 2026-01-01\nupdated: 2026-01-01\n---\nbody\n",
    );
}

#[test]
fn a_file_without_frontmatter_is_left_alone() {
    left_alone("projects/plain.md", "# Just a body\nstatus: wip\n");
    left_alone("projects/open.md", "---\nstatus: wip\nno closing line\n");
    left_alone("projects/crlf.md", "---\r\nstatus: wip\r\n---\r\nbody\r\n");
}

#[test]
fn only_the_page_buckets_are_read() {
    let s = Sandbox::new();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    let outside =
        ["index.md", "top.md", "raw/note.md", "raw/inbox/2026-01-15-0900-e-1.md", "tmp/projects/x.md", "people/x.md"];
    let hidden = ["projects/.drafts/x.md", ".obsidian/x.md"];
    for rel in outside.iter().chain(&hidden) {
        s.write(rel, drift);
    }
    let buckets = [
        "goals/g.md",
        "projects/p.md",
        "projects/sub/deep.md",
        "areas/a.md",
        "mocs/m.md",
        "archive/old.md",
        "resources/r.md",
    ];
    for rel in buckets {
        s.write(rel, drift);
    }
    assert_eq!(normalize(&s, &[]), lines(&buckets));
    for rel in outside.iter().chain(&hidden) {
        assert_eq!(s.read(rel), drift, "{rel} is not a page");
    }
}

#[test]
fn pages_are_listed_in_the_buckets_order_then_by_path() {
    let s = Sandbox::new();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    let want = [
        "goals/g.md",
        "projects/a/x.md",
        "projects/a-b/x.md",
        "projects/b.md",
        "areas/a.md",
        "mocs/m.md",
        "archive/z.md",
        "resources/a.md",
    ];
    for rel in want.iter().rev() {
        s.write(rel, drift);
    }
    assert_eq!(normalize(&s, &[]), lines(&want));
}

// ------------------------------------------------------------------ .gitkeep

#[test]
fn an_empty_gitkeep_is_filled() {
    // brain's test_normalize_fills_an_empty_gitkeep.
    let s = Sandbox::new();
    for dir in ["projects", "raw", "tmp", ".hidden"] {
        s.write(&format!("{dir}/.gitkeep"), "");
    }
    s.write("raw/kept/.gitkeep", "mine\n");
    assert_eq!(normalize(&s, &[]), lines(&["projects/.gitkeep", "raw/.gitkeep"]));
    for dir in ["projects", "raw"] {
        assert_eq!(s.read(&format!("{dir}/.gitkeep")), GITKEEP, "{dir}");
    }
    for dir in ["tmp", ".hidden"] {
        assert_eq!(s.read(&format!("{dir}/.gitkeep")), "", "scratch and hidden: left alone ({dir})");
    }
    assert_eq!(s.read("raw/kept/.gitkeep"), "mine\n");
    assert_eq!(normalize(&s, &[]), "nothing to normalize\n");
}

#[test]
fn pages_come_before_the_gitkeeps() {
    let s = Sandbox::new();
    s.write("areas/.gitkeep", "");
    s.write("resources/r.md", "---\ntitle: R\nkind: note\nstatus: active\nowner: me\n---\n\nbody\n");
    assert_eq!(normalize(&s, &[]), lines(&["resources/r.md", "areas/.gitkeep"]));
}

// ------------------------------------------------------------------ the paths named

#[test]
fn named_paths_are_the_only_ones_read() {
    let s = Sandbox::new();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    for rel in ["projects/a.md", "projects/b.md", "projects/c.md", "index.md"] {
        s.write(rel, drift);
    }
    s.write("projects/.gitkeep", "");
    let store = s.store();
    let run = s.pinax_in(&store, &["normalize", "projects/a.md", "index.md"]).ok();
    assert_eq!(run.stdout, lines(&["projects/a.md", "index.md"]), "a named file is read wherever it is");
    let run = s.pinax_in(s.root(), &["normalize", "store/projects/b.md"]).ok();
    assert_eq!(run.stdout, lines(&["projects/b.md"]), "a path is read from the working directory");
    assert_eq!(s.read("projects/c.md"), drift);
    assert_eq!(s.read("projects/.gitkeep"), "", "named paths fill no .gitkeep");
    let absolute = store.join("projects/c.md");
    let run = s.pinax_in(Path::new("/"), &["normalize", absolute.to_str().expect("UTF-8")]).ok();
    assert_eq!(run.stdout, lines(&["projects/c.md"]));
}

#[test]
fn a_named_path_that_is_not_there_is_skipped() {
    let s = Sandbox::new();
    s.write("projects/a.md", &canonical("A", "project", ""));
    let run = s.pinax_in(&s.store(), &["normalize", "projects/none.md", "projects/a.md"]).ok();
    assert_eq!(run.stdout, "nothing to normalize\n");
}

#[test]
fn a_named_path_outside_the_store_is_refused() {
    let s = Sandbox::new();
    s.write("projects/a.md", &canonical("A", "project", ""));
    let outside = s.root().join("elsewhere.md");
    std::fs::write(&outside, "---\ntitle: X\nstatus: wip\n---\n").expect("a file written");
    // A departure from brain, which rewrites any file named: pinax writes inside its store only.
    let run = s.pinax(&["normalize", outside.to_str().expect("UTF-8")]).code(1);
    assert_eq!(
        said(&run),
        [format!("pinax: {} is not in the store {}", outside.display(), s.store().display()).as_str()]
    );
    assert_eq!(run.stdout, "");
    assert_eq!(std::fs::read_to_string(&outside).expect("read"), "---\ntitle: X\nstatus: wip\n---\n");
}

// ------------------------------------------------------------------ what git sees

#[test]
fn in_a_git_store_the_pages_are_what_git_sees() {
    let s = Sandbox::new();
    s.crypt_store();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    s.write(".gitignore", "projects/ignored.md\n");
    for rel in ["projects/tracked.md", "projects/untracked.md", "projects/ignored.md"] {
        s.write(rel, drift);
    }
    s.git(&["add", ".gitignore", "projects/tracked.md"]).ok();
    s.git(&["commit", "-q", "-m", "pages"]).ok();
    assert_eq!(normalize(&s, &[]), lines(&["projects/tracked.md", "projects/untracked.md"]));
    assert_eq!(s.read("projects/ignored.md"), drift, "an ignored draft is not a page");
}

#[test]
fn in_a_git_store_hidden_dirs_and_tmp_are_out_and_paths_sort_by_their_parts() {
    let s = Sandbox::new();
    s.crypt_store();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    // git lists `a-b/x.md` before `a/x.md` ('-' sorts before '/'); brain's paths sort by their parts.
    for rel in ["projects/a-b/x.md", "projects/a/x.md", "projects/.drafts/x.md", "areas/.trash/y.md"] {
        s.write(rel, drift);
    }
    for dir in ["projects", "tmp", ".hidden", "areas/.trash"] {
        s.write(&format!("{dir}/.gitkeep"), "");
    }
    assert_eq!(normalize(&s, &[]), lines(&["projects/a/x.md", "projects/a-b/x.md", "projects/.gitkeep"]));
    assert_eq!(s.read("projects/.drafts/x.md"), drift, "a hidden directory holds no page");
    assert_eq!(s.read("areas/.trash/y.md"), drift, "a hidden directory holds no page");
    for dir in ["tmp", ".hidden", "areas/.trash"] {
        assert_eq!(s.read(&format!("{dir}/.gitkeep")), "", "{dir}");
    }
}

// ------------------------------------------------------------------ refusals

#[test]
fn a_locked_store_refuses_it() {
    let s = Sandbox::new();
    s.locked_store();
    let before = std::fs::read(s.store().join("projects/p.md")).expect("the page");
    let run = s.pinax(&["normalize"]).code(1);
    assert_eq!(said(&run), ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]);
    assert_eq!(run.stdout, "");
    assert_eq!(std::fs::read(s.store().join("projects/p.md")).expect("the page"), before);
}

#[test]
fn a_plain_store_refuses_it() {
    let s = Sandbox::new();
    s.git_init();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    s.write("projects/p.md", drift);
    s.commit_all("projects: 1 file");
    let run = s.pinax(&["normalize"]).code(1);
    assert_eq!(
        said(&run),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert_eq!(s.read("projects/p.md"), drift);
}

#[test]
fn a_page_still_ciphertext_stops_it_before_anything_is_written() {
    let s = Sandbox::new();
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    s.write("projects/a.md", drift);
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x01\x02\x03");
    s.write_bytes("projects/x.md", &cipher);
    let run = s.pinax(&["normalize"]).code(1);
    assert_eq!(
        said(&run),
        ["pinax: projects/x.md is still ciphertext — run `pinax encrypt --unlock` (needs your GPG key)"]
    );
    assert_eq!(run.stdout, "");
    assert_eq!(s.read("projects/a.md"), drift);
}

#[test]
fn a_link_out_of_the_store_is_never_written_through() {
    let s = Sandbox::new();
    let outside = s.root().join("outside");
    std::fs::create_dir_all(&outside).expect("a directory");
    let drift = "---\ntitle: X\nkind: project\nstatus: wip\n---\n\nbody\n";
    std::fs::write(outside.join("empty"), "").expect("a file written");
    std::fs::write(outside.join("x.md"), drift).expect("a file written");
    s.write("projects/in.md", drift);
    std::os::unix::fs::symlink(outside.join("empty"), s.store().join("projects/.gitkeep")).expect("a link");
    std::os::unix::fs::symlink(outside.join("x.md"), s.store().join("projects/out.md")).expect("a link");
    assert_eq!(normalize(&s, &[]), lines(&["projects/in.md"]));
    assert_eq!(std::fs::read_to_string(outside.join("empty")).expect("read"), "");
    assert_eq!(std::fs::read_to_string(outside.join("x.md")).expect("read"), drift);
}
