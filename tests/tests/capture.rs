//! `pinax capture TEXT [--text --title --about --from]` and the inbox findings of `check` (E15): brain.py's
//! `cmd_capture` without `--commit`, `--drop` and `--module`, `_capture_file`, `_inbox_render`, `_title_file`,
//! `_inbox_id`, `_inbox_count` and `_inbox_findings` on the working tree (the plain-capture and refusal cases of
//! test_fast_capture_line and test_slow_capture, renamed).
//!
//! An inbox capture is one file, `raw/inbox/<date>-<HHMM>-e-<8 hex>.md`: frontmatter stamped by the clock
//! (`captured: YYYY-MM-DD HH:MM`, then `about` as a link to the page, then `from`), then the text as typed with only
//! its ends trimmed. The id is `e-` and the first eight hex digits of the SHA-1 of the file's whole content. The run
//! says `<path> ← entry <id> (<n> pending)`, n counting the inbox's files. With `--title` the text is written as
//! given to `raw/<date>-<title>.md`, behind an `about` link when there is one, and the run says
//! `wrote <path> (<n> bytes)`. A raw file is never overwritten. `check` with no path named warns about each inbox file
//! that is not a well-formed capture.

use pinax_spec::{Run, Sandbox, fm};

/// The instant every capture here is made at, as brain's tests make theirs.
const NOW: &str = "2026-12-09T12:00:00Z";

/// The stamp a capture made at `NOW` holds.
const STAMP: &str = "captured: 2026-12-09 12:00\n";

/// A store with project-x, at `NOW`.
fn store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s
}

/// `pinax capture <args>`.
fn capture(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["capture"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

/// The path of the inbox capture with `id` made at `NOW`.
fn inbox_path(id: &str) -> String {
    format!("raw/inbox/2026-12-09-1200-{id}.md")
}

/// What `capture` says when it wrote the inbox capture `id`, the inbox then holding `pending` files.
fn wrote(id: &str, pending: usize) -> String {
    format!("{} ← entry {id} ({pending} pending)\n", inbox_path(id))
}

/// Captures with `args` in `s`, which must write the capture `id` holding `content`, the only one in the inbox.
#[track_caller]
fn captured(s: &Sandbox, args: &[&str], id: &str, content: &str) {
    let run = capture(s, args).ok();
    assert_eq!(run.stdout, wrote(id, 1), "{args:?}");
    assert_eq!(s.read(&inbox_path(id)), content, "{args:?}");
}

/// The capture made at `NOW` with `keys` (frontmatter lines after the stamp) and `text`.
fn content(keys: &str, text: &str) -> String {
    format!("---\n{STAMP}{keys}---\n{text}")
}

// ------------------------------------------------------------------ the inbox capture

#[test]
fn the_plain_capture_is_the_stamp_and_the_text() {
    let s = store();
    captured(&s, &["look into the backup schedule"], "e-82712d95", &content("", "look into the backup schedule\n"));
}

#[test]
fn the_text_is_kept_as_typed_with_only_its_ends_trimmed() {
    let s = store();
    let typed = "\n\n  first   line\n\n\tsecond\tline  \n\n";
    captured(&s, &[typed], "e-92612b23", &content("", "first   line\n\n\tsecond\tline\n"));
    let s = store();
    captured(&s, &["a\r\nb\r\n"], "e-e546e97c", &content("", "a\nb\n"));
}

#[test]
fn about_is_a_link_to_the_page_s_stem() {
    let s = store();
    let about = "about: \"[[project-x]]\"\n";
    captured(
        &s,
        &["--about", "project-x", "ask when it is due"],
        "e-9bb3026f",
        &content(about, "ask when it is due\n"),
    );
    let s = store();
    captured(&s, &["--about", "projects/project-x.md", "same"], "e-ff49df57", &content(about, "same\n"));
}

#[test]
fn about_a_page_whose_stem_another_file_shares_is_a_link_to_its_path() {
    let s = store();
    s.write("areas/project-x.md", &fm("Project X area", "area", "active", &[], ""));
    let about = "about: \"[[projects/project-x]]\"\n";
    captured(&s, &["--about", "projects/project-x.md", "x"], "e-0608d9e2", &content(about, "x\n"));
}

#[test]
fn from_follows_about_and_is_quoted_when_it_must_be() {
    let s = store();
    let keys = "about: \"[[project-x]]\"\nfrom: browse\n";
    let args = ["--about", "project-x", "--from", "browse", "ask when it is due"];
    captured(&s, &args, "e-2d39f534", &content(keys, "ask when it is due\n"));
    let s = store();
    let keys = "from: \"module:reading-list\"\n";
    captured(&s, &["--from", "module:reading-list", "note"], "e-a0e2541d", &content(keys, "note\n"));
}

#[test]
fn the_pending_count_is_the_inbox_s_markdown_files() {
    let s = store();
    s.write("raw/inbox/2026-12-01-0800-e-00000001.md", "---\ncaptured: 2026-12-01 08:00\n---\none\n");
    s.write("raw/inbox/hand-made.md", "two\n");
    s.write("raw/inbox/notes.txt", "not a capture\n");
    s.write("raw/inbox/deeper/three.md", "not in the inbox itself\n");
    let run = capture(&s, &["look into the backup schedule"]).ok();
    assert_eq!(run.stdout, wrote("e-82712d95", 3));
}

#[test]
fn the_text_may_come_as_an_option_or_from_stdin() {
    let s = store();
    let run = capture(&s, &["--text", "from an option"]).ok();
    assert_eq!(run.stdout, wrote("e-2ccdd624", 1));
    assert_eq!(s.read(&inbox_path("e-2ccdd624")), content("", "from an option\n"));
    let run = s.pinax_with_input(&["capture", "-"], "from stdin\nline two\n").ok();
    assert_eq!(run.stdout, wrote("e-09ebf2c0", 2));
    assert_eq!(s.read(&inbox_path("e-09ebf2c0")), content("", "from stdin\nline two\n"));
}

#[test]
fn an_empty_argument_beside_text_is_none() {
    let s = store();
    let run = capture(&s, &["", "--text", "from an option"]).ok();
    assert_eq!(run.stdout, wrote("e-2ccdd624", 1));
    assert_eq!(s.read(&inbox_path("e-2ccdd624")), content("", "from an option\n"));
}

#[test]
fn the_same_capture_in_the_same_minute_is_refused() {
    let s = store();
    capture(&s, &["--text", "from an option"]).ok();
    let path = inbox_path("e-2ccdd624");
    let run = capture(&s, &["from an option"]).code(1);
    assert_eq!(
        run.said(),
        [format!("pinax: {path} already exists: the same capture in the same minute (raw captures are immutable)")]
    );
    assert_eq!(run.stdout, "");
    assert_eq!(s.read(&path), content("", "from an option\n"));
}

// ------------------------------------------------------------------ the named raw file

#[test]
fn title_writes_a_named_raw_file_that_may_be_about_a_page() {
    let s = store();
    let run = capture(&s, &["--title", "notes", "--about", "project-x", "body\nof it"]).ok();
    let text = "---\nabout: \"[[project-x]]\"\n---\nbody\nof it\n";
    assert_eq!(run.stdout, format!("wrote raw/2026-12-09-notes.md ({} bytes)\n", text.len()));
    assert_eq!(s.read("raw/2026-12-09-notes.md"), text);
    let run = capture(&s, &["--title", "plain", "just text"]).ok();
    assert_eq!(run.stdout, "wrote raw/2026-12-09-plain.md (10 bytes)\n");
    assert_eq!(s.read("raw/2026-12-09-plain.md"), "just text\n");
    assert!(!s.store().join("raw/inbox").exists(), "a named raw file is no inbox capture");
}

#[test]
fn a_named_raw_file_keeps_the_text_as_given() {
    let s = store();
    capture(&s, &["--title", "v1.2_notes-x", "  spaced  \n\n"]).ok();
    assert_eq!(s.read("raw/2026-12-09-v1.2_notes-x.md"), "  spaced  \n\n");
    let run = s.pinax_with_input(&["capture", "--title", "piped", "-"], "from stdin").ok();
    assert_eq!(run.stdout, "wrote raw/2026-12-09-piped.md (11 bytes)\n");
    assert_eq!(s.read("raw/2026-12-09-piped.md"), "from stdin\n");
}

#[test]
fn a_named_raw_file_is_never_overwritten() {
    let s = store();
    capture(&s, &["--title", "plain", "just text"]).ok();
    let run = capture(&s, &["--title", "plain", "other text"]).code(1);
    assert_eq!(run.said(), ["pinax: raw/2026-12-09-plain.md already exists (raw captures are immutable)"]);
    assert_eq!(s.read("raw/2026-12-09-plain.md"), "just text\n");
}

// ------------------------------------------------------------------ refusals

#[test]
fn each_refusal_says_why_and_writes_nothing() {
    let not_a_name = "'.hidden' is not a file name: letters, digits, dots, dashes and underscores";
    for (args, says) in [
        (&["a", "--text", "b"][..], "give the text once: as the argument or as --text"),
        (&[][..], "nothing to capture: give the text (or '-' to read stdin)"),
        (&["  \n "][..], "nothing to capture (empty input)"),
        (&["--text", ""][..], "nothing to capture (empty input)"),
        (&["--title", "", "x"][..], "--title needs a file name"),
        (
            &["--title", "t2", "--from", "today", "x"][..],
            "--item and --from go with an inbox capture, not a named raw file",
        ),
        (&["--title", ".hidden", "x"][..], not_a_name),
        (&["--title", "a/b", "x"][..], "'a/b' is not a file name: letters, digits, dots, dashes and underscores"),
        (&["--from", "a b", "x"][..], "--from 'a b' is not a valid value"),
        (&["--about", "no-such-page", "x"][..], "no page matching 'no-such-page'"),
        (&["--title", "t3", "--about", "no-such-page", "x"][..], "no page matching 'no-such-page'"),
    ] {
        let s = store();
        let run = capture(&s, args).code(1);
        assert_eq!(run.said(), [format!("pinax: {says}")], "{args:?}");
        assert_eq!(run.stdout, "", "{args:?}");
        assert!(!s.store().join("raw").exists(), "{args:?} wrote under raw/");
    }
}

#[test]
fn empty_input_on_stdin_is_nothing_to_capture() {
    let s = store();
    let run = s.pinax_with_input(&["capture", "-"], " \n\t\n").code(1);
    assert_eq!(run.said(), ["pinax: nothing to capture (empty input)"]);
    assert!(!s.store().join("raw").exists());
}

#[test]
fn brain_s_commit_drop_json_and_module_are_not_pinax_s() {
    let s = store();
    for args in [&["x", "--json"][..], &["x", "--commit"], &["--drop", "e-00000000"], &["--module", "m", "x"]] {
        capture(&s, args).code(2);
    }
    assert!(!s.store().join("raw").exists());
}

#[test]
fn a_locked_store_refuses_it() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let run = capture(&s, &["x"]).code(1);
    assert_eq!(run.said(), ["pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)"]);
    assert!(!s.store().join("raw/inbox").exists());
}

#[test]
fn a_plain_store_refuses_it() {
    let s = store();
    s.git_init();
    s.commit_all("a plain store");
    let run = capture(&s, &["x"]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert!(!s.store().join("raw").exists());
}

// ------------------------------------------------------------------ check's inbox findings

/// A clean store with project-x and the inbox file `name` holding `text`: what `check` warns, each warning without
/// its `warning: `. A finding is a warning, so the check passes, and fails under `--strict` when there is one.
#[track_caller]
fn inbox_warnings(name: &str, text: &str) -> Vec<String> {
    let s = store();
    s.write(&format!("raw/inbox/{name}"), text);
    let run = s.pinax(&["check"]).ok();
    assert_eq!(run.errors(), Vec::<&str>::new());
    let warnings: Vec<String> = run.warnings().iter().map(|w| (*w).to_owned()).collect();
    s.pinax(&["check", "--strict"]).code(if warnings.is_empty() { 0 } else { 1 });
    warnings
}

/// `raw/inbox/<name>: <finding>` for each finding.
fn on(name: &str, findings: &[&str]) -> Vec<String> {
    findings.iter().map(|f| format!("raw/inbox/{name}: {f}")).collect()
}

#[test]
fn a_capture_the_command_wrote_passes_check() {
    let s = store();
    capture(&s, &["--about", "project-x", "--from", "today", "ask when it is due"]).ok();
    capture(&s, &["--title", "notes", "--about", "project-x", "body"]).ok();
    let run = s.pinax(&["check", "--strict"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn a_well_formed_capture_has_no_finding() {
    assert_eq!(
        inbox_warnings("2026-12-10-0800-e-9c0f2b57.md", "---\ncaptured: 2026-12-10 08:00\n---\nx\n"),
        Vec::<String>::new()
    );
    let every_key = "---\ncaptured: 2026-12-10 08:00\nabout: \"[[project-x]]\"\nitem: projects/project-x.md\n\
                     from: today\n---\nx\n";
    assert_eq!(inbox_warnings("2026-12-10-0800-e-ca9b6dfb.md", every_key), Vec::<String>::new());
}

#[test]
fn its_name_must_be_its_stamp_and_its_hash() {
    let name = "2026-12-10-0800-e-00000001.md";
    assert_eq!(
        inbox_warnings(name, "no frontmatter\n"),
        on(
            name,
            &[
                "the id in its name is not the hash of its content (e-93bf9528)",
                "no frontmatter: a capture opens with `---` and `captured: …`",
            ]
        )
    );
    let text = "---\ncaptured: 2026-12-10 08:00\n---\nx\n";
    assert_eq!(inbox_warnings("note.md", text), on("note.md", &["not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md"]));
    let name = "2026-12-10-0800-e-91d09ac3.md";
    assert_eq!(
        inbox_warnings(name, "---\ncaptured: 2026-12-10 09:00\n---\nx\n"),
        on(name, &["its name's date and time are not its `captured` stamp"])
    );
}

#[test]
fn its_frontmatter_holds_only_a_capture_s_keys_each_one_value() {
    let name = "2026-12-10-0800-e-a5147eb2.md";
    assert_eq!(
        inbox_warnings(name, "---\ncaptured: 2026-12-10 08:00\nmodule: m\nabout:\n---\nx\n"),
        on(
            name,
            &[
                "unknown key `module` (a capture holds captured, about, item, from)",
                "`about` must be one non-empty value"
            ]
        )
    );
    let name = "2026-12-10-0800-e-cace15e9.md";
    assert_eq!(
        inbox_warnings(name, "---\ncaptured: 2026-12-10 08:00\nitem: \"dstask:abc\"\nfrom: [a, b]\n---\nx\n"),
        on(name, &["`from` must be one non-empty value"])
    );
}

#[test]
fn its_stamp_is_a_real_date_and_time() {
    let missing = "`captured` is missing or not `YYYY-MM-DD HH:MM`";
    let name = "2026-12-10-0800-e-86178067.md";
    assert_eq!(inbox_warnings(name, "---\ncaptured: 2026-12-10\n---\nx\n"), on(name, &[missing]));
    let name = "2026-02-30-0800-e-b0a7dc4e.md";
    assert_eq!(inbox_warnings(name, "---\ncaptured: 2026-02-30 08:00\n---\nx\n"), on(name, &[missing]));
}

#[test]
fn its_about_names_one_page_and_it_has_text() {
    let name = "2026-12-10-0800-e-d1ec6c9e.md";
    assert_eq!(
        inbox_warnings(name, "---\ncaptured: 2026-12-10 08:00\nabout: \"[[gone]]\"\n---\nx\n"),
        on(name, &["`about` [[gone]] names no single page"])
    );
    let name = "2026-12-10-0800-e-d9ed1c84.md";
    assert_eq!(inbox_warnings(name, "---\ncaptured: 2026-12-10 08:00\n---\n\n  \n"), on(name, &["no text"]));
}

#[test]
fn the_inbox_is_judged_in_path_order_after_the_store_s_other_warnings_and_only_for_the_whole_store() {
    let s = Sandbox::new().at(NOW);
    s.write(".pinax-version", "23\n");
    s.write("projects/project-x.md", &fm("Project X", "project", "active", &[], ""));
    s.write("raw/inbox/b.md", "---\ncaptured: 2026-12-10 08:00\n---\nx\n");
    s.write("raw/inbox/a.md", "---\ncaptured: 2026-12-10 08:00\n---\ny\n");
    s.write("raw/inbox/2026-12-10-0800-e-2cceab89.md", "---\ncaptured: 2026-12-10 08:00\n---\ny\n");
    s.write("raw/inbox/notes.txt", "no capture\n");
    s.write("raw/inbox/deeper/c.md", "no capture\n");
    let run = s.pinax(&["check"]).ok();
    let personal = "PERSONAL.md: missing";
    let warnings = run.warnings();
    assert!(warnings.first().is_some_and(|w| w.starts_with(personal)), "{warnings:?}");
    assert_eq!(
        warnings[1..],
        [
            "raw/inbox/a.md: not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md",
            "raw/inbox/b.md: not named <YYYY-MM-DD>-<HHMM>-e-<8 hex>.md",
        ]
    );
    let run = s.pinax_in(&s.store(), &["check", "projects/project-x.md"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "a check of the paths named reads no inbox");
}
