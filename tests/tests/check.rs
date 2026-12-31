use pinax_spec::store::{MANUAL_BEHIND, PINAX_BEHIND};
use pinax_spec::{PAGE, Run, Sandbox, fm};

fn count(n: usize) -> String {
    format!("pinax check: {n} error(s)")
}

fn store(pages: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.clean_store();
    for (rel, text) in pages {
        s.write(rel, text);
    }
    s
}

fn check(s: &Sandbox, args: &[&str]) -> Run {
    let mut argv = vec!["check"];
    argv.extend_from_slice(args);
    s.pinax(&argv)
}

fn good(title: &str) -> String {
    fm(title, "project", "active", &[], "")
}

fn broken(source: &str, target: &str) -> String {
    format!("{source}: broken link [[{target}]] — no such page")
}

#[test]
fn a_clean_store_says_nothing() {
    let s = store(&[("projects/p.md", &good("P")), ("areas/a.md", &fm("A", "area", "active", &[], ""))]);
    let run = check(&s, &[]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("", vec![]));
    check(&s, &["--strict"]).ok();
}

#[test]
fn warnings_come_first_then_errors_then_their_count() {
    let s = store(&[
        ("projects/a.md", &fm("A", "project", "done", &[], "")),
        ("projects/b.md", &fm("B", "project", "active", &[], "quiet-days: 5\n")),
        ("projects/c.md", &format!("{}see [[nope]]\n", good("C"))),
    ]);
    let run = check(&s, &[]).code(1);
    let near = "projects/b.md: key 'quiet-days' looks like the field 'quiet_days' — did you mean 'quiet_days'? \
                (rename it; a genuinely different field is declared under schema.extra_fields in pinax.toml)";
    assert_eq!(
        run.said(),
        [
            "warning: projects/a.md: status done but no 'finished' date".to_owned(),
            format!("error: {near}"),
            format!("error: {}", broken("projects/c.md", "nope")),
            count(2),
        ]
    );
    assert_eq!(run.stdout, "");
    let run = check(&s, &["--strict"]).code(1);
    assert_eq!(run.said().last(), Some(&count(3).as_str()), "--strict counts the warning");
}

#[test]
fn strict_fails_on_warnings_alone() {
    let s = store(&[("projects/a.md", &fm("A", "project", "done", &[], ""))]);
    check(&s, &[]).ok();
    let run = check(&s, &["--strict"]).code(1);
    assert_eq!(run.said(), ["warning: projects/a.md: status done but no 'finished' date", &count(1)]);
}

#[test]
fn a_locked_store_fails_before_anything_is_read() {
    let s = Sandbox::new();
    s.locked_store();
    let run = check(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        [
            "error: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)",
            &count(1)
        ]
    );
    check(&s, &[PAGE]).code(1);
}

#[test]
fn a_plain_store_fails_before_anything_is_read() {
    let s = store(&[("projects/p.md", &format!("{}[[nope]]\n", good("P")))]);
    s.git_init();
    s.commit_all("store: 3 files");
    let run = check(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        [
            "error: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in",
            &count(1),
        ]
    );
}

#[test]
fn an_unlocked_store_is_checked() {
    let s = Sandbox::new();
    s.crypt_store();
    s.clean_store();
    s.write(PAGE, &good("P"));
    s.commit_all("store: 2 files");
    check(&s, &[]).ok();
    s.write(PAGE, &format!("{}[[nope]]\n", good("P")));
    let run = check(&s, &[]).code(1);
    assert_eq!(run.errors(), [broken(PAGE, "nope")]);
}

#[test]
fn a_directory_that_is_no_repository_is_checked() {
    let s = store(&[("projects/p.md", &format!("{}[[nope]]\n", good("P")))]);
    let run = check(&s, &[]).code(1);
    assert_eq!(run.said(), [format!("error: {}", broken("projects/p.md", "nope")), count(1)]);
}

#[test]
fn a_page_still_ciphertext_is_an_error() {
    let s = Sandbox::new();
    s.crypt_store();
    s.clean_store();
    s.write(PAGE, &good("P"));
    s.commit_all("store: 2 files");
    let mut bytes = pinax_spec::CRYPT_HEADER.to_vec();
    bytes.extend_from_slice(b"\x01\x02 not text");
    s.write_bytes("projects/x.md", &bytes);
    let run = check(&s, &[]).code(1);
    assert_eq!(run.errors(), ["projects/x.md: still ciphertext — run `pinax encrypt --unlock`"]);
}

#[test]
fn the_configuration_is_judged_first_and_with_paths_named() {
    let s = store(&[("projects/p.md", &good("P"))]);
    s.write("pinax.toml", "[quiet]\nfocus = -1\n");
    let error = "pinax.toml: quiet.focus: must be between 0 and 365, got -1";
    let run = check(&s, &[]).code(1);
    assert_eq!(run.said(), [format!("error: {error}"), count(1)]);
    let run = s.pinax_in(&s.store(), &["check", "projects/p.md"]).code(1);
    assert_eq!(run.errors(), [error]);
    s.write("pinax.toml", "oops = [\n");
    let run = check(&s, &[]).code(1);
    let errors = run.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("pinax.toml:1:9: "), "{errors:?}");
}

#[test]
fn local_toml_never_fails_the_check() {
    let s = store(&[("projects/p.md", &good("P"))]);
    s.write_local(&format!("[stores.\"{}\".limits.focus]\nmax = 1\n", s.store().display()));
    let run = check(&s, &[]).ok();
    assert_eq!(
        run.warnings(),
        ["local.toml: limits.focus.max: not a machine key — a store's table in local.toml holds only \
             tasks.enabled, web.agent, web.labels, notify.*, activity.budget_seconds and hooks.warm"]
    );
    check(&s, &["--strict"]).code(1);
}

#[test]
fn a_store_file_git_would_not_carry_is_warned() {
    let s = Sandbox::new();
    s.crypt_store();
    s.clean_store();
    s.write(PAGE, &good("P"));
    s.commit_all("store: 2 files");
    s.write("pinax.toml", "");
    let warning = |why: &str| {
        format!("pinax.toml: {why} — commit it (pinax commit pinax.toml), or other machines keep the defaults")
    };
    let run = check(&s, &[]).ok();
    assert_eq!(run.warnings(), [warning("untracked")]);
    let run = s.pinax_in(&s.store(), &["check", PAGE]).ok();
    assert_eq!(run.warnings(), [warning("untracked")], "named paths too");
    s.write(".gitignore", "pinax.toml\n");
    let run = check(&s, &[]).ok();
    assert_eq!(run.warnings(), [warning("ignored by .gitignore")]);
    s.write(".gitignore", "");
    s.commit_all("store: 2 files");
    let run = check(&s, &[]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn a_directory_that_is_no_repository_has_no_tracking_warning() {
    let s = store(&[("projects/p.md", &good("P"))]);
    s.write("pinax.toml", "");
    let run = check(&s, &[]).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn paths_named_are_judged_alone_with_no_store_pass() {
    let s = store(&[
        ("projects/p.md", &format!("{}see [[nope]]\n", good("P"))),
        ("projects/q.md", "# no frontmatter\n"),
        ("raw/r.md", "# not a page\n"),
    ]);
    std::fs::remove_file(s.store().join("PERSONAL.md")).expect("PERSONAL.md deleted");
    check(&s, &[]).code(1);
    let store = s.store();
    let run = s.pinax_in(&store, &["check", "projects/p.md", "projects/gone.md", "raw/r.md"]).ok();
    assert_eq!(run.said(), Vec::<&str>::new(), "no links, no PERSONAL.md, nothing missing or outside a bucket");
    let run = s.pinax_in(&store.join("projects"), &["check", "q.md"]).code(1);
    assert_eq!(run.said(), ["error: projects/q.md: missing YAML frontmatter block", &count(1)]);
    let outside = s.root().join("elsewhere.md");
    std::fs::write(&outside, "# outside\n").expect("a file outside the store");
    s.pinax_in(&store, &["check", outside.to_str().expect("UTF-8")]).ok();
}

#[test]
fn the_configuration_s_errors_come_before_the_pages() {
    let s = store(&[("projects/p.md", &format!("{}[[nope]]\n", good("P"))), ("projects/q.md", "# bare\n")]);
    s.write("pinax.toml", "[quiet]\nfocus = -1\n");
    let run = check(&s, &[]).code(1);
    assert_eq!(
        run.errors(),
        [
            "pinax.toml: quiet.focus: must be between 0 and 365, got -1".to_owned(),
            "projects/q.md: missing YAML frontmatter block".to_owned(),
            broken("projects/p.md", "nope"),
        ]
    );
}

#[test]
fn a_relative_markdown_link_is_a_warning() {
    let s = store(&[
        ("areas/a.md", &fm("A", "area", "active", &[], "")),
        ("projects/l.md", &format!("{}see [the area](../areas/a.md) and [docs](https://example.com)\n", good("L"))),
    ]);
    let run = check(&s, &[]).ok();
    assert_eq!(
        run.warnings(),
        ["projects/l.md: relative markdown link (../areas/a.md) — internal links are [[wikilinks]], external ones \
             full URLs; a relative path breaks silently when either side moves"]
    );
    let run = check(&s, &["--strict"]).code(1);
    assert_eq!(run.said().last(), Some(&count(1).as_str()));
}

#[test]
fn an_ambiguous_or_broken_link_fails_and_the_path_form_passes() {
    let s = store(&[
        ("projects/dup.md", &good("D")),
        ("areas/dup.md", &fm("D", "area", "active", &[], "")),
        ("projects/l.md", &format!("{}see [[dup]] and [[goals/dup]]\n", good("L"))),
    ]);
    let run = check(&s, &[]).code(1);
    assert_eq!(
        run.errors(),
        [
            "projects/l.md: ambiguous link [[dup]] — matches areas/dup.md, projects/dup.md; use the path form",
            "projects/l.md: broken link [[goals/dup]] — no such page",
        ]
    );
    s.write("projects/l.md", &format!("{}see [[projects/dup]] and [[areas/dup|the area]]\n", good("L")));
    check(&s, &[]).ok();
}

#[test]
fn scratch_under_tmp_is_not_a_page() {
    let s = store(&[
        ("tmp/a/how.md", &good("How")),
        ("tmp/b/how.md", "---\ntitle: broken\n---\n"),
        ("projects/l.md", &format!("{}see [[how]]\n", good("L"))),
    ]);
    let run = check(&s, &[]).code(1);
    assert_eq!(run.said(), [format!("error: {}", broken("projects/l.md", "how")), count(1)]);
    s.write("resources/how.md", &fm("How", "resource", "active", &[], ""));
    check(&s, &[]).ok();
}

#[test]
fn personal_md_is_judged() {
    let rows: [(&str, Option<String>, i32, Option<&str>); 9] = [
        ("the stub is clean", Some(pinax_spec::PERSONAL.1.to_owned()), 0, None),
        (
            "missing is a warning",
            None,
            0,
            Some(
                "warning: PERSONAL.md: missing — `pinax sync` creates it from the template; it holds your own \
                 standing instructions to agents",
            ),
        ),
        (
            "larger than 8 KiB is a warning",
            Some(format!("{}\n", "x".repeat(8192))),
            0,
            Some(
                "warning: PERSONAL.md: 8193 bytes (> 8192) — it is loaded in every session; keep the instructions \
                 short and link to pages for facts",
            ),
        ),
        ("8 KiB is not", Some(format!("{}\n", "x".repeat(8191))), 0, None),
        (
            "its size is in bytes",
            Some("é".repeat(4100)),
            0,
            Some(
                "warning: PERSONAL.md: 8200 bytes (> 8192) — it is loaded in every session; keep the instructions \
                 short and link to pages for facts",
            ),
        ),
        (
            "frontmatter is an error",
            Some("---\ntitle: x\n---\n\nbody\n".to_owned()),
            1,
            Some("error: PERSONAL.md: has YAML frontmatter — it is instructions, not a page: remove the block"),
        ),
        ("a good link is fine", Some("Read [[example-area]] first.\n".to_owned()), 0, None),
        (
            "a broken link is an error",
            Some("Read [[example-aria]] first.\n".to_owned()),
            1,
            Some("error: PERSONAL.md: broken link [[example-aria]] — no such page"),
        ),
        (
            "links inside comments and code do not count",
            Some("<!-- [[nowhere]] -->\n\n`[[nowhere-either]]`\n".to_owned()),
            0,
            None,
        ),
    ];
    let s = store(&[("areas/example-area.md", &fm("example-area", "area", "active", &[], ""))]);
    let path = s.store().join("PERSONAL.md");
    for (name, text, code, line) in rows {
        match &text {
            Some(text) => s.write("PERSONAL.md", text),
            None => std::fs::remove_file(&path).expect("PERSONAL.md deleted"),
        }
        let run = check(&s, &[]);
        assert_eq!(run.code, code, "{name}: {}", run.stderr);
        let mentions: Vec<&str> = run.said().into_iter().filter(|l| l.contains("PERSONAL.md")).collect();
        assert_eq!(mentions, line.into_iter().collect::<Vec<_>>(), "{name}");
        if text.is_none() {
            check(&s, &["--strict"]).code(1);
        }
    }
}

#[test]
fn an_error_a_pending_migration_is_about_is_deferred_until_the_store_is_stamped() {
    let kind = "projects/k.md: kind 'adr' not in ['goal', 'initiative', 'project', 'area', 'resource', 'moc']";
    let progress = "projects/t.md: 'progress' on a tracker-linked page — the tracker holds the standings. Lift \
                    anything that is judgment rather than a reading into the body or `next`, then `pinax unset t \
                    progress`";
    let s = store(&[
        ("projects/k.md", &fm("K", "adr", "active", &[], "")),
        (
            "projects/t.md",
            &fm("T", "project", "active", &[], "progress: 3/5\nlinks:\n  - https://linear.app/x/issue/X-1\n"),
        ),
        ("projects/l.md", &format!("{}see [[nope]]\n", good("L"))),
    ]);
    s.write(".pinax-version", "22\n");
    let run = check(&s, &[]).code(1);
    let deferred = |e: &str| format!("{e}  [deferred until the store is synced]");
    assert_eq!(run.warnings(), [deferred(kind), deferred(progress)]);
    assert_eq!(run.errors(), [broken("projects/l.md", "nope")], "a broken link is never deferred");
    assert!(run.said().contains(&count(1).as_str()), "{:?}", run.said());
    std::fs::remove_file(s.store().join(".pinax-version")).expect("the stamp deleted");
    let run = check(&s, &[]).code(1);
    assert_eq!(run.warnings(), [deferred(kind), deferred(progress)], "an unstamped store is not synced");
    s.write("projects/l.md", &good("L"));
    s.write(".pinax-version", "24\n");
    let run = check(&s, &[]).code(1);
    assert_eq!(run.warnings(), Vec::<&str>::new());
    assert_eq!(run.errors(), [kind, progress]);
    assert_eq!(run.said().last(), Some(&count(2).as_str()));
}

#[test]
fn ac119a_a_store_stamped_by_brain_version_alone_is_checked_as_one_never_stamped() {
    let s = store(&[("projects/l.md", &good("L"))]);
    std::fs::remove_file(s.store().join(".pinax-version")).expect("the stamp deleted");
    let never = check(&s, &[]);
    s.write(".brain-version", "24\n");
    let run = check(&s, &[]);
    assert_eq!((run.code, run.said(), &run.stdout), (never.code, never.said(), &never.stdout));
    assert!(run.stderr.contains("note: store is unstamped, CLI expects v24 — run `pinax sync`"), "{}", run.stderr);
}

fn near_miss(key: &str) -> String {
    format!(
        "error: resources/pat-doe.md: key '{key}' looks like the field 'task_tag' — did you mean 'task_tag'? (rename it; a \
         genuinely different field is declared under schema.extra_fields in pinax.toml)"
    )
}

#[test]
fn ac182b_dstask_tag_is_a_near_miss_to_the_check_and_the_gate_as_any_other() {
    for key in ["mtask_tag", "dstask_tag"] {
        for beside in ["", "task_tag: new\n"] {
            let page = fm("Pat Doe", "resource", "active", &["person"], &format!("{beside}{key}: two words\n"));
            let s = Sandbox::new();
            s.committed_store();
            s.write("resources/pat-doe.md", &page);
            let run = check(&s, &[]).code(1);
            assert_eq!(run.said(), [near_miss(key).as_str(), "pinax check: 1 error(s)"], "nothing else is said of it");
            let gate = s.pinax(&["commit", "resources/pat-doe.md"]).code(1);
            let of_it: Vec<&str> = gate.stderr.lines().filter(|line| line.contains("_tag")).map(str::trim).collect();
            assert_eq!(of_it, [near_miss(key)], "{}", gate.stderr);
            assert_eq!(s.read("resources/pat-doe.md"), page);
        }
    }
}

#[test]
fn ac227a_a_manual_that_is_not_this_pinax_s_is_a_note_and_the_check_passes() {
    let s = store(&[("projects/p.md", &good("P"))]);
    assert_eq!(check(&s, &[]).ok().said(), Vec::<&str>::new(), "the manual of this Pinax");
    let note = format!("note: {MANUAL_BEHIND}");
    let topic = s.read(".agents/rules/schema.md");
    std::fs::remove_file(s.store().join(".agents/rules/schema.md")).expect("a topic removed");
    assert_eq!(check(&s, &[]).ok().said(), [&note], "a file that is missing");
    s.write(".agents/rules/schema.md", &topic);
    s.write(".agents/rules/retired.md", "# A topic of old\n");
    assert_eq!(check(&s, &[]).ok().said(), [&note], "a file Pinax no longer has");
    std::fs::remove_file(s.store().join(".agents/rules/retired.md")).expect("the topic removed");
    s.write("AGENTS.md", "# An older manual\n");
    for args in [&[][..], &["--strict"], &["projects/p.md"]] {
        assert_eq!(check(&s, args).ok().said(), [&note], "{args:?}");
    }
    s.write("projects/b.md", &format!("{}see [[nope]]\n", good("B")));
    let run = check(&s, &[]).code(1);
    assert_eq!(run.said()[1..], [note.as_str(), &count(1)], "after the errors");
    std::fs::remove_file(s.store().join("projects/b.md")).expect("the page removed");
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    assert_eq!(check(&s, &[]).ok().said(), [format!("note: {PINAX_BEHIND}")]);
    s.write(".pinax-version", "22\n");
    assert_eq!(check(&s, &[]).ok().said(), ["note: store is v22, CLI expects v24 — run `pinax sync`"], "alone");
}

#[test]
fn ac227b_a_record_of_the_sync_that_cannot_be_read_blames_no_stamp() {
    let s = Sandbox::new();
    s.committed_store();
    std::fs::write(s.store().join(".pinax-synced"), b"version = \"\xff\"\n").expect("a record that is no text");
    s.git(&["add", ".pinax-synced"]).set_up();
    let blames_it_alone = |why: &str| {
        let said = check(&s, &["--staged"]).code(1).stderr;
        assert!(said.contains(&format!(".pinax-synced: {why}")) && !said.contains(".pinax-version"), "{said}");
    };
    blames_it_alone("not UTF-8");
    let object = s.git(&["rev-parse", ":.pinax-synced"]).set_up().stdout.trim().to_owned();
    let stages: String = (1..=3).map(|stage| format!("100644 {object} {stage}\t.pinax-synced\n")).collect();
    s.git(&["update-index", "--force-remove", ".pinax-synced"]).set_up();
    s.write("tmp/stages", &stages);
    s.shell(&format!("git -C '{0}' update-index --index-info < '{0}/tmp/stages'", s.store().display()), &[]).set_up();
    blames_it_alone("unmerged");
}

#[test]
fn ac227a_the_commit_gate_notes_the_manual_as_it_notes_the_format() {
    let s = Sandbox::new();
    s.hooked_store();
    assert_eq!(check(&s, &["--staged"]).ok().said(), Vec::<&str>::new());
    let ours = s.read("CLAUDE.md");
    s.write("CLAUDE.md", "# An older manual\n");
    assert_eq!(check(&s, &["--staged"]).ok().said(), Vec::<&str>::new(), "the index has the manual of this Pinax");
    s.git(&["add", "CLAUDE.md"]).set_up();
    s.write("CLAUDE.md", &ours);
    assert_eq!(check(&s, &["--staged"]).ok().said(), [format!("note: {MANUAL_BEHIND}")], "the index has another");
    s.git(&["add", "CLAUDE.md"]).set_up();
    s.write(".agents/rules/retired.md", "# A topic of old\n");
    s.git(&["add", ".agents/rules/retired.md"]).set_up();
    assert_eq!(check(&s, &["--staged"]).ok().said(), [format!("note: {MANUAL_BEHIND}")], "a topic of old in the index");
    s.synced_by("99.0.0", "2026-01-01T00:00:00Z");
    s.git(&["add", ".pinax-synced"]).set_up();
    assert_eq!(check(&s, &["--staged"]).ok().said(), [format!("note: {PINAX_BEHIND}")]);
}
