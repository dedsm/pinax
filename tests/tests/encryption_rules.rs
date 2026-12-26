use std::fs;
use std::os::unix::fs::symlink;

use pinax_spec::{CRYPT_HEADER, GITCRYPT_ATTRIBUTES, GITIGNORE, Run, Sandbox, fm};

const MARKERS: &str = "<<<<<<< ours\nmine\n=======\ntheirs\n>>>>>>> theirs\n";

const NOT_REGULAR: &str = "not a regular file (symlinks and submodules are not stored)";

const EMPTY: &str = "empty — an encrypted empty file looks changed to git forever (and breaks `git merge`): give it a \
                     line (`pinax normalize` fills an empty `.gitkeep`)";

const G6: &str = "error: commit messages are generated: run `pinax commit` without -m; the narrative goes in --log";

const KEY: &str = ".git-crypt/keys/default/0/0123456789abcdef0123456789abcdef01234567.gpg";

fn store() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s
}

fn gate(s: &Sandbox) -> Run {
    s.pinax(&["check", "--staged"])
}

fn page(title: &str, body: &str) -> String {
    format!("{}{body}", fm(title, "project", "active", &[], ""))
}

#[test]
fn ac162f_a_commit_is_refused_for_what_git_cannot_store_and_never_for_the_encryption() {
    let s = store();
    s.write("projects/p1.md", &page("P1", ""));
    s.add_past_the_filter(&["projects/p1.md"]);
    s.write(".git/info/attributes", "resources/** !filter !diff\n");
    s.write("resources/2026-12-09-b.md", &fm("B", "resource", "active", &[], ""));
    s.git(&["add", "resources/2026-12-09-b.md"]).ok();
    s.stage_raw("raw/.gitattributes", b"* !filter !diff !merge\n", "100644");
    s.write("sub/.GitAttributes", "* !filter\n");
    let tree = s.git(&["rev-parse", "HEAD^{tree}"]).ok().stdout.trim().to_owned();
    s.git(&["config", "attr.tree", &tree]).ok();
    let s = s.with_env("GIT_ATTR_SOURCE", "HEAD");
    assert_eq!(gate(&s).ok().said(), Vec::<&str>::new());

    symlink("../PERSONAL.md", s.store().join("projects/link.md")).expect("a link");
    s.git(&["add", "projects/link.md"]).ok();
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    s.git(&["update-index", "--add", "--cacheinfo", &format!("160000,{head},vendor")]).ok();
    s.write("projects/empty.md", "");
    s.write("projects/.gitkeep", "");
    s.git(&["add", "projects/empty.md", "projects/.gitkeep"]).ok();
    let index = fs::read(s.store().join(".git/index")).expect("the index");
    let run = gate(&s).code(1);
    let want = [
        format!("error: projects/link.md: {NOT_REGULAR}"),
        format!("error: vendor: {NOT_REGULAR}"),
        format!("error: projects/.gitkeep: {EMPTY}"),
        format!("error: projects/empty.md: {EMPTY}"),
        "pinax check: 4 error(s)".to_owned(),
    ];
    assert_eq!(run.said(), want);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout.trim(), head, "the refusal committed nothing");
    assert_eq!(fs::read(s.store().join(".git/index")).expect("the index"), index, "nor touched the index");
}

#[test]
fn ac193d_a_short_file_in_the_clear_is_refused_as_empty_and_a_longer_one_by_the_push() {
    let s = Sandbox::new();
    s.hooked_store();
    s.bare_remote();
    s.gate_on_every_commit();
    let head = || s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    let before = head();
    s.stage_raw("raw/short.txt", b"sixteen bytes, \n", "100644");
    let run = gate(&s).code(1);
    assert_eq!(run.said(), [format!("error: raw/short.txt: {EMPTY}").as_str(), "pinax check: 1 error(s)"]);
    let run = s.git(&["commit", "-q", "-m", "store: 1 file"]).code(1);
    assert_eq!(run.errors(), [format!("raw/short.txt: {EMPTY}")]);
    assert_eq!(head(), before, "nothing was committed");

    s.git(&["rm", "-q", "--cached", "raw/short.txt"]).ok();
    s.stage_raw("raw/longer.txt", b"twenty-three bytes, ok\n", "100644");
    assert_eq!(gate(&s).ok().said(), Vec::<&str>::new());
    s.git(&["commit", "-q", "-m", "store: 1 file"]).ok();
    let brought = head();
    assert_ne!(brought, before, "the commit was let through");
    let run = s.git(&["push", "-q", "origin", "main"]).code(1);
    let refused = format!("pinax-gate: {brought} raw/longer.txt: not ciphertext");
    assert!(run.said().contains(&refused.as_str()), "{}", run.stderr);
}

#[test]
fn what_the_gate_lets_through() {
    let s = store();
    s.write(".git/info/attributes", "# comments only\n\n");
    let attrs = s.root().join("attrs");
    fs::write(&attrs, "* !filter !diff\n").expect("an attributes file");
    s.git(&["config", "core.attributesFile", &attrs.display().to_string()]).ok();
    s.write("raw/2026-12-09-a.md", "doc\n");
    s.write_bytes("raw/2026-12-09-scan.bin", b"\x00\x01scan\xff\n<<<<<<< x\n");
    s.git(&["add", "raw/2026-12-09-a.md", "raw/2026-12-09-scan.bin"]).ok();
    assert!(s.blob(":raw/2026-12-09-a.md").starts_with(CRYPT_HEADER), "core.attributesFile switched nothing off");
    let run = gate(&s).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn a_read_the_gate_needs_that_fails_is_an_error_never_a_pass() {
    let s = store();
    s.stage("projects/q.md", &page("Q", ""));
    for (word, want) in [
        ("ls-files", "simulated ls-files failure"),
        ("--filters", "projects/q.md: does not decrypt (tampered, or written by a locked checkout)"),
    ] {
        let git = s.failing_git(word);
        let run = s.pinax_with_env(&["check", "--staged"], "PINAX_GIT", &git.display().to_string()).code(1);
        assert!(run.errors().iter().any(|e| e.contains(want)), "{word}: {:?}", run.said());
    }
}

#[test]
fn ac162f_a_commit_looks_at_no_fixed_file_and_at_nothing_of_git_crypt_s() {
    let s = store();
    s.stage_raw(".git-crypt/.gitattributes", GITCRYPT_ATTRIBUTES.as_bytes(), "100644");
    s.stage_raw(KEY, b"\x85\x01\x0copenpgp", "100644");
    gate(&s).ok();
    s.commit_past_hooks("store: 2 files");
    s.stage_raw(".gitattributes", format!("{}*.md -diff\n", pinax_spec::GITATTRIBUTES).as_bytes(), "100644");
    s.stage_raw(".gitignore", format!("{GITIGNORE}notes/\n").as_bytes(), "100644");
    s.stage_raw(".git-crypt/notes.txt", b"\x85hello", "100644");
    s.stage_raw(".git-crypt/.gitattributes", b"* !filter\n", "100644");
    s.stage_raw(KEY, b"plaintext key", "100644");
    assert_eq!(gate(&s).ok().said(), Vec::<&str>::new());
    s.stage_raw(KEY, b"elsewhere", "120000");
    assert_eq!(gate(&s).code(1).errors(), [format!("{KEY}: {NOT_REGULAR}")]);
}

#[test]
fn a_conflict_marker_the_commit_adds_is_refused_in_the_staged_blob() {
    let s = store();
    let quoted = "projects/\u{e9}t\u{e9}.md";
    s.stage(quoted, &page("Summer", ""));
    s.commit_past_hooks("projects: 1 file");
    s.stage(quoted, &page("Summer", MARKERS));
    s.write(quoted, &page("Summer", "resolved\n"));
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), [format!("{quoted}: unresolved conflict markers")]);
    s.stage(quoted, &page("Summer", "resolved\n"));
    gate(&s).ok();
}

#[test]
fn a_marker_outside_the_buckets_is_refused_and_one_already_committed_is_not() {
    let s = store();
    s.stage("projects/m.md", &page("M", "text\n>>>>>>> theirs\n"));
    s.commit_past_hooks("projects: 1 file");
    s.stage("projects/m.md", &page("M", "text\n>>>>>>> theirs\nmore\n"));
    gate(&s).ok();
    s.stage("README.md", &format!("# Notes\n{MARKERS}"));
    let run = gate(&s).code(1);
    assert_eq!(run.errors(), ["README.md: unresolved conflict markers"]);
}

#[test]
fn a_plain_check_of_the_store_reports_a_marker_anywhere_in_a_page_and_another_attribute_file() {
    let s = store();
    s.write("projects/m.md", &page("M", "text\n>>>>>>> theirs\n"));
    s.write("tmp/lab/log.md", MARKERS);
    s.write("sub/.gitattributes", "* !filter\n");
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(
        run.errors(),
        [
            "projects/m.md: unresolved conflict markers",
            "sub/.gitattributes: an attribute file besides the root .gitattributes (in the working tree) — it can \
             switch encryption off; remove it",
        ]
    );
    let run = s.pinax(&["check", "projects/m.md"]).ok();
    assert_eq!(run.errors(), Vec::<&str>::new(), "a check of the pages named reads neither");
}

#[test]
fn a_store_that_is_no_repository_has_its_markers_reported_and_no_attribute_sources() {
    let s = Sandbox::new();
    s.clean_store();
    s.write("projects/m.md", &page("M", MARKERS));
    s.write("sub/.gitattributes", "* !filter\n");
    let run = s.pinax(&["check"]).code(1);
    assert_eq!(run.errors(), ["projects/m.md: unresolved conflict markers"]);
}

fn commit_msg(s: &Sandbox, text: &str) -> Run {
    let file = s.root().join("msg");
    fs::write(&file, text).expect("a message file");
    s.pinax(&["check", "--commit-msg", &file.display().to_string()])
}

#[test]
fn the_message_is_judged_as_git_stores_it() {
    let s = store();
    for text in ["store: 3 files\n\n", "projects: 1 file", "projects: 1 file\n \n\t\n"] {
        let run = commit_msg(&s, text).ok();
        assert_eq!(run.said(), Vec::<&str>::new(), "{text:?}");
    }
    for text in ["notes about the day\n", "projects: 1 file\n\n# Conflicts:\n#\tlog.md", "Merge branch 'side'\n"] {
        let run = commit_msg(&s, text).code(1);
        assert_eq!(run.said(), [G6], "{text:?}");
    }
}

#[test]
fn a_message_file_is_read_from_the_working_directory_and_one_missing_is_an_error() {
    let s = store();
    let elsewhere = s.root().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a directory");
    fs::write(elsewhere.join("msg"), "notes\n").expect("a message file");
    s.write("msg", "projects: 1 file\n");
    let run = s.pinax_in(&elsewhere, &["check", "--commit-msg", "msg"]).code(1);
    assert_eq!(run.said(), [G6], "the file is the working directory's, not the store's");
    let run = s.pinax(&["check", "--commit-msg", "nowhere"]).code(1);
    let said = run.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("error: cannot read the commit message ("), "{said:?}");
}

#[test]
fn the_message_is_judged_in_every_state_and_under_the_fixed_clock() {
    let s = Sandbox::new();
    s.locked_store();
    commit_msg(&s, "projects: 1 file\n").ok();
    assert_eq!(commit_msg(&s, "notes\n").code(1).said(), [G6]);
    let s = Sandbox::new();
    s.crypt_store();
    commit_msg(&s, "projects: 1 file\n").ok();
}
