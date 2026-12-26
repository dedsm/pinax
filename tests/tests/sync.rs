use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::{BRAIN_GITATTRIBUTES, BRAIN_PERSONAL, GITATTRIBUTES, GITIGNORE, GITKEEP, Run, Sandbox, fm, series_page};

const TRAILER: &str = "\n\nPinax-Mechanical: true";
const DIRTY: &str = "pinax: store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay \
                     tight and revertible; if they belong to another session, wait for it to commit:";
const THEN: &str =
    "  then: normalize, reindex, untrack newly-ignored, commit\n";
const UNSTAMPED: &str = "the store has never been stamped — its schema state is unknown";
const NOT_STAMPED: &str =
    "NOT stamped — check the store with `pinax check`, then stamp it with `pinax version --stamp`:";

type Snapshot = (String, std::collections::BTreeMap<String, Vec<u8>>, String, Option<Vec<u8>>);

fn snapshot(s: &Sandbox) -> Snapshot {
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let status = s.git(&["status", "--porcelain", "-z", "--untracked-files=all"]).ok().stdout;
    let exclude = fs::read(s.store().join(".git/info/exclude")).ok();
    (head, s.tree(), status, exclude)
}

fn whole(s: &Sandbox) -> (Snapshot, String, Vec<String>) {
    let index = s.git(&["ls-files", "-s", "-z"]).ok().stdout;
    let store = s.store();
    let dirs = walkdir::WalkDir::new(&store)
        .min_depth(1)
        .into_iter()
        .filter_entry(|e| !(e.depth() == 1 && e.file_name() == ".git"))
        .map(|e| e.expect("a directory entry"))
        .filter(|e| e.file_type().is_dir())
        .map(|e| e.path().strip_prefix(&store).expect("under the store").to_string_lossy().into_owned())
        .collect();
    (snapshot(s), index, dirs)
}

fn refusing_git(s: &Sandbox, before: &str) -> String {
    let refuse = s.root().join("refuse");
    let script = format!(
        "#!/bin/sh\nfor a in \"$@\"; do if [ \"$a\" = commit ]; then\n{before}echo 'refused by the gate' >&2\nexit 1\n\
         fi; done\nexec git \"$@\"\n"
    );
    fs::write(&refuse, script).expect("the program");
    fs::set_permissions(&refuse, fs::Permissions::from_mode(0o755)).expect("executable");
    refuse.display().to_string()
}

fn count(s: &Sandbox) -> usize {
    s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim().parse().expect("a count")
}

fn tracked(s: &Sandbox) -> Vec<String> {
    s.git(&["ls-files", "-z"]).ok().stdout.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

fn commit_unchecked(s: &Sandbox) {
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("store: an older CLI's files");
}

fn older_manual_store(s: &Sandbox) {
    s.committed_store();
    let agents = s.read("AGENTS.md");
    s.write("AGENTS.md", &agents.replace("pinax-template v23", "pinax-template of an older CLI"));
    commit_unchecked(s);
}

fn sync(s: &Sandbox, args: &[&str]) -> Run {
    s.pinax(&[&["sync"], args].concat())
}

#[test]
fn ac1a_a_dry_run_prints_each_action_of_the_plan_and_changes_nothing() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write(".gitattributes", BRAIN_GITATTRIBUTES);
    s.write(".gitignore", &format!("{GITIGNORE}drafts/\n"));
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    fs::remove_dir_all(s.store().join("goals")).expect("goals/ removed");
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    s.write("AGENTS.md", "# An edited manual\n");
    commit_unchecked(&s);
    let before = snapshot(&s);
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "pinax sync (dry run, v23 → v23):\n  fixed    .gitattributes\n  fixed    .gitignore\n  exclude  drafts/\n  \
             replace  AGENTS.md\n  create   CLAUDE.md\n  mkdir    goals\n  create   goals/.gitkeep\n  remove   \
             .agents/rules/retired.md\n{THEN}"
        )
    );
    assert_eq!(snapshot(&s), before, "the dry run changed the store");
}

#[test]
fn ac1a_a_dry_run_of_a_current_store_plans_nothing() {
    let s = Sandbox::new();
    s.committed_store();
    let before = snapshot(&s);
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        run.stdout,
        format!("pinax sync (dry run, v23 → v23):\n  noop     template files all present and current\n{THEN}")
    );
    assert_eq!(snapshot(&s), before, "the dry run changed the store");
}

#[test]
fn ac1a_a_folder_on_disk_that_holds_no_file_git_sees_is_not_made_again() {
    let s = Sandbox::new();
    s.committed_store();
    fs::remove_file(s.store().join("areas/.gitkeep")).expect("areas/.gitkeep removed");
    commit_unchecked(&s);
    assert!(s.store().join("areas").is_dir(), "areas/ stays on disk, empty");
    let run = sync(&s, &["--dry-run"]).ok();
    assert_eq!(run.stdout, format!("pinax sync (dry run, v23 → v23):\n  create   areas/.gitkeep\n{THEN}"));
}

#[test]
fn ac1b_a_plain_store_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.git_init();
    s.clean_store();
    s.write("projects/p.md", &fm("P", "project", "todo", &[], ""));
    s.commit_all("store: 3 files");
    s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: this store is not encrypted: create an encrypted store with `pinax init` and copy its content in"]
    );
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_dirty_tree_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write("mocs/now.md", &format!("{}\nan edit of mine\n", s.read("mocs/now.md")));
    s.write("projects/draft.md", &fm("Draft", "project", "planned", &[], ""));
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   M mocs/now.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_staged_change_and_a_deletion_are_dirt_and_a_deleted_page_sync_would_create_is_one_too() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("PERSONAL.md", "# Personal\n\nMine, no longer the template's.\n");
    commit_unchecked(&s);
    fs::remove_file(s.store().join("PERSONAL.md")).expect("PERSONAL.md removed");
    fs::remove_file(s.store().join("index.md")).expect("index.md removed");
    s.git(&["rm", "-q", "log.md"]).set_up();
    s.write("mocs/now.md", &format!("{}\nan edit of mine\n", s.read("mocs/now.md")));
    s.git(&["add", "mocs/now.md"]).set_up();
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   D PERSONAL.md", "   D index.md", "  D  log.md", "  M  mocs/now.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_deleted_template_stub_is_no_dirt_and_sync_puts_it_back() {
    let s = Sandbox::new();
    s.committed_store();
    let personal = s.read("PERSONAL.md");
    let removals: [&dyn Fn(); 2] =
        [&|| fs::remove_file(s.store().join("PERSONAL.md")).expect("PERSONAL.md removed"), &|| {
            s.git(&["rm", "-q", "PERSONAL.md"]).set_up();
        }];
    for remove in removals {
        remove();
        let run = sync(&s, &[]).ok();
        assert_eq!(
            run.stdout,
            "committed mechanical refresh: 1 template action(s), 1 file(s), 0 untracked\nstore already stamped v23\n"
        );
        assert_eq!(s.read("PERSONAL.md"), personal);
        assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    }
}

#[test]
fn ac1c_a_store_whose_gate_is_not_installed_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    older_manual_store(&s);
    fs::remove_file(s.hooks_dir().join("pre-commit")).expect("the pre-commit hook removed");
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), ["pinax: commit gate not installed: run `pinax hooks --install`", "  pre-commit: missing"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1b_a_store_stamped_ahead_of_the_binary_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.committed_store();
    for version in ["24", "99"] {
        s.write(".pinax-version", &format!("{version}\n"));
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(
                run.said(),
                [format!("pinax: store is v{version}, ahead of cli v23 — rebuild this machine first")],
                "{args:?}"
            );
            assert_eq!(run.stdout, "", "{args:?}");
            assert_eq!(snapshot(&s), before, "{args:?}");
        }
    }
}

#[test]
fn ac119a_a_stamp_below_23_is_refused_before_anything_is_planned() {
    let s = Sandbox::new();
    s.committed_store();
    s.write(".pinax-version", "22\n");
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    commit_unchecked(&s);
    for version in ["22", "21", "1", "0", "-1"] {
        s.write(".pinax-version", &format!("{version}\n"));
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(
                run.said(),
                [format!("pinax: store is v{version}, and pinax sync starts at v23")],
                "{args:?}"
            );
            assert_eq!(run.stdout, "", "{args:?}: nothing is planned");
            assert_eq!(snapshot(&s), before, "{args:?}");
        }
    }
}

#[test]
fn ac1c_sync_refreshes_the_store_in_one_mechanical_commit_and_warms_the_activity_cache() {
    let s = Sandbox::new();
    s.committed_store();
    let (agents, claude) = (s.read("AGENTS.md"), s.read("CLAUDE.md"));
    s.write("AGENTS.md", "# An edited manual\n");
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    s.write("projects/tracked.md", &fm("Tracked", "project", "todo", &[], ""));
    s.write("areas/.gitkeep", "");
    s.write("tmp/scratch.md", "scratch, ignored since\n");
    s.git(&["add", "-A"]).set_up();
    s.git(&["add", "-f", "tmp/scratch.md"]).set_up();
    s.commit_past_hooks("store: an older CLI's files");
    s.write("projects/draft.md", &fm("Draft", "project", "planned", &[], ""));
    let draft = s.read("projects/draft.md");
    let cache = s.store().join(".git/pinax/activity-v2.json");
    let _ = fs::remove_file(&cache);
    s.pinax(&["reindex", "--check"]).code(1);
    let n = count(&s);

    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 3 template action(s), 5 file(s), 1 untracked\nstore already stamped v23\n"
    );
    assert_eq!(count(&s), n + 1, "the refresh alone, the stamp being right");
    assert_eq!(
        s.git(&["log", "-1", "--format=%B"]).ok().stdout.trim_end(),
        format!("pinax sync: mechanical refresh (v23 → v23){TRAILER}")
    );
    assert_eq!(s.read(".pinax-version"), "23\n");
    assert_eq!((s.read("AGENTS.md"), s.read("CLAUDE.md")), (agents, claude), "the manual is the template's");
    assert!(!s.store().join(".agents/rules/retired.md").exists());
    assert!(s.read("projects/tracked.md").contains("\nstatus: planned\n"), "the tracked page normalized");
    assert_eq!(s.read("areas/.gitkeep"), GITKEEP, "the .gitkeep keeps its folder");
    assert!(tracked(&s).contains(&"areas/.gitkeep".to_owned()));
    assert!(!tracked(&s).contains(&"tmp/scratch.md".to_owned()), "the ignored file untracked");
    assert_eq!(s.read("tmp/scratch.md"), "scratch, ignored since\n", "and kept on disk");
    assert!(s.read("log.md").contains("\n- 2026-01-15 — pinax sync: mechanical refresh, v23 → v23\n"));
    assert!(cache.is_file(), "the activity cache warmed");
    let index = s.read("index.md");
    assert!(index.contains("[[tracked]]") && !index.contains("[[draft]]"), "reindexed from the staged tree: {index}");
    assert_eq!(s.read("projects/draft.md"), draft, "the untracked draft untouched");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "?? projects/draft.md\n");

    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    let again = sync(&s, &[]).ok();
    assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n");
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    fs::remove_file(s.store().join("projects/draft.md")).expect("the draft removed");
    s.pinax(&["reindex", "--check"]).ok();
}

#[test]
fn ac1c_sync_writes_the_fixed_files_moves_an_extra_ignore_line_to_info_exclude_and_makes_the_missing_scaffold() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let agents = s.read("AGENTS.md").replace("pinax-template of an older CLI", "pinax-template v23");
    s.write(".gitattributes", BRAIN_GITATTRIBUTES);
    fs::remove_dir_all(s.store().join("goals")).expect("goals/ removed");
    commit_unchecked(&s);
    s.write(".gitignore", &format!("{GITIGNORE}drafts/\n"));
    let exclude = s.store().join(".git/info/exclude");

    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        format!(
            "moved to {}: drafts/\ncommitted mechanical refresh: 6 template action(s), 4 file(s), 0 untracked\nstore \
             already stamped v23\n",
            exclude.display()
        )
    );
    assert_eq!(s.read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(s.read(".gitignore"), GITIGNORE);
    assert_eq!(s.read("AGENTS.md"), agents);
    let excluded = fs::read_to_string(&exclude).expect("info/exclude");
    assert!(excluded.ends_with("drafts/\n"), "{excluded}");
    assert_eq!(excluded.lines().filter(|l| *l == "drafts/").count(), 1, "{excluded}");
    assert_eq!(s.read("goals/.gitkeep"), GITKEEP);
    assert!(tracked(&s).contains(&"goals/.gitkeep".to_owned()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(
        sync(&s, &["--dry-run"]).ok().stdout,
        format!("pinax sync (dry run, v23 → v23):\n  noop     template files all present and current\n{THEN}")
    );
}

#[test]
fn ac1c_a_store_never_stamped_is_refreshed_but_not_stamped_and_sync_says_why() {
    let s = Sandbox::new();
    s.committed_store();
    let claude = s.read("CLAUDE.md");
    s.git(&["rm", "-q", ".pinax-version", "CLAUDE.md"]).set_up();
    s.commit_past_hooks("store: 2 files");
    let dry = sync(&s, &["--dry-run"]).ok();
    assert_eq!(dry.stdout, format!("pinax sync (dry run, v? → v23):\n  create   CLAUDE.md\n{THEN}"));
    let n = count(&s);

    let run = sync(&s, &[]).code(1);
    assert_eq!(run.stdout, "committed mechanical refresh: 1 template action(s), 1 file(s), 0 untracked\n");
    assert_eq!(run.said(), [NOT_STAMPED, UNSTAMPED]);
    assert_eq!(count(&s), n + 1, "the refresh alone");
    assert_eq!(s.git(&["log", "-1", "--format=%s"]).ok().stdout, "pinax sync: mechanical refresh (v? → v23)\n");
    assert!(s.read("log.md").contains("\n- 2026-01-15 — pinax sync: mechanical refresh, v? → v23\n"));
    assert_eq!(s.read("CLAUDE.md"), claude);
    assert!(!s.store().join(".pinax-version").exists());
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1d_a_refused_commit_puts_back_every_kind_of_change_keeps_another_s_edit_and_the_next_sync_succeeds() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let other = fm("Other", "project", "planned", &[], "");
    s.write("projects/other.md", &other);
    s.write("goals/.gitkeep", "");
    s.write("projects/old/x.md", &fm("Old", "project", "planned", &[], ""));
    fs::remove_dir_all(s.store().join("areas")).expect("areas/ removed");
    commit_unchecked(&s);
    s.git(&["rm", "-q", "--cached", "log.md"]).set_up();
    s.commit_past_hooks("store: log.md never committed");
    s.write(".agents/rules/mine.md", "# A rule of mine, never committed\n");
    fs::write(s.store().join(".git/info/exclude"), "projects/old/\n").expect("an exclude rule");
    let their_page = s.store().join("projects/other.md");
    let git = refusing_git(&s, &format!("printf 'their edit\\n' >> '{}'\n", their_page.display()));
    let (before, head) = (whole(&s), s.git(&["rev-parse", "HEAD"]).ok().stdout);

    let run = s.pinax_with_env(&["sync"], "PINAX_GIT", &git).code(1);
    assert_eq!(
        run.said().first().copied(),
        Some(
            "pinax: mechanical commit failed (pre-commit gate?), and the store is as it was; fix what it names, then \
             run `pinax sync` again:"
        ),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("refused by the gate"), "{}", run.stderr);
    assert!(!run.stdout.contains("stamped"), "{}", run.stdout);
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert_eq!(s.read("projects/other.md"), format!("{other}their edit\n"), "the other session's edit kept");
    assert_eq!(s.git(&["status", "--porcelain", "--", "projects/other.md"]).ok().stdout, " M projects/other.md\n");
    s.write("projects/other.md", &other);
    assert_eq!(whole(&s), before, "a file removed, created, filled, staged untracked or untracked is as it was, nothing staged");

    let run = sync(&s, &[]).ok();
    assert!(run.stdout.ends_with("store already stamped v23\n"), "{}", run.stdout);
    assert_eq!(s.read("goals/.gitkeep"), GITKEEP);
    assert_eq!(s.read("areas/.gitkeep"), GITKEEP);
    assert!(!s.store().join(".agents/rules/mine.md").exists());
    let now = tracked(&s);
    assert!(now.contains(&"log.md".to_owned()) && !now.contains(&"projects/old/x.md".to_owned()), "{now:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1d_a_step_that_fails_after_the_first_write_puts_back_what_sync_changed() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    commit_unchecked(&s);
    let rules = s.store().join(".agents/rules");
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o555)).expect("read-only");
    let before = whole(&s);
    let run = sync(&s, &[]);
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o755)).expect("writable again");
    let run = run.code(1);
    let said = run.said().join("\n");
    assert!(
        said.starts_with(
            "pinax: sync stopped, and the store is as it was: .agents/rules/retired.md: cannot be removed ("
        ),
        "{said}"
    );
    assert_eq!(whole(&s), before, "AGENTS.md, replaced before the removal failed, is as it was");
}

#[test]
fn ac1c_a_manual_file_is_replaced_in_place_its_mode_kept_even_when_read_only() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let agents = s.store().join("AGENTS.md");
    fs::set_permissions(&agents, fs::Permissions::from_mode(0o444)).expect("read-only");
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s)"), "{}", run.stdout);
    assert!(s.read("AGENTS.md").contains("pinax-template v23"));
    let mode = fs::metadata(&agents).expect("AGENTS.md").permissions().mode() & 0o777;
    fs::set_permissions(&agents, fs::Permissions::from_mode(0o644)).expect("writable again");
    assert_eq!(mode, 0o444);
}

#[test]
fn ac1d_a_manual_file_that_is_a_link_is_never_written_through_and_the_store_is_put_back() {
    let s = Sandbox::new();
    older_manual_store(&s);
    fs::remove_file(s.store().join("CLAUDE.md")).expect("CLAUDE.md removed");
    std::os::unix::fs::symlink("AGENTS.md", s.store().join("CLAUDE.md")).expect("CLAUDE.md a link to AGENTS.md");
    commit_unchecked(&s);
    let before = whole(&s);
    let run = sync(&s, &[]).code(1);
    let said = run.said().join("\n");
    assert!(
        said.starts_with("pinax: sync stopped, and the store is as it was: CLAUDE.md: cannot be written ("),
        "{said}"
    );
    assert_eq!(whole(&s), before, "AGENTS.md, replaced before the link was refused, is as it was");
}

#[test]
fn ac1b_the_fixed_clock_refuses_a_sync_unless_the_store_opts_in_and_never_its_dry_run() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.git(&["config", "--unset", "pinax.fixedClockCommits"]).set_up();
    let before = whole(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: test clock set: refusing to commit (PINAX_NOW set; unset it — only a test store opts in, with `git \
             config pinax.fixedClockCommits true`)"]
    );
    assert_eq!(whole(&s), before);
    assert!(sync(&s, &["--dry-run"]).ok().stdout.starts_with("pinax sync (dry run, v23 → v23):\n"));
}

#[test]
fn ac1b_a_store_with_no_commit_yet_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.initialised_store().set_up();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).set_up();
    let state = |s: &Sandbox| (s.tree(), s.git(&["status", "--porcelain", "-z", "--untracked-files=all"]).ok().stdout);
    let before = state(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), ["pinax: no commit yet: commit the store's files first (the manual's 'First commit')"]);
    assert_eq!(state(&s), before);
}

#[test]
fn ac1e_the_dirty_check_names_a_path_git_quotes_as_any_other() {
    let s = Sandbox::new();
    s.committed_store();
    for rel in ["projects/a b.md", "projects/café.md"] {
        s.write(rel, &fm("Q", "project", "planned", &[], ""));
    }
    commit_unchecked(&s);
    for rel in ["projects/a b.md", "projects/café.md"] {
        s.write(rel, &format!("{}\nan edit of mine\n", s.read(rel)));
    }
    s.write("projects/ünstaged draft.md", &fm("Draft", "project", "planned", &[], ""));
    let before = snapshot(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.said(), [DIRTY, "   M projects/a b.md", "   M projects/café.md"]);
    assert_eq!(snapshot(&s), before);
}

#[test]
fn ac1c_a_tracked_file_the_ignore_rules_now_cover_is_untracked_and_never_rewritten() {
    let s = Sandbox::new();
    s.committed_store();
    let page = fm("Old", "project", "todo", &[], "");
    s.write("tmp/.gitkeep", "");
    s.write("projects/old/x.md", &page);
    s.git(&["add", "-f", "tmp/.gitkeep", "projects/old/x.md"]).set_up();
    s.commit_past_hooks("store: 2 files");
    fs::write(s.store().join(".git/info/exclude"), "projects/old/\n").expect("an exclude rule");
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 0 file(s), 2 untracked\nstore already stamped v23\n"
    );
    assert_eq!((s.read("tmp/.gitkeep"), s.read("projects/old/x.md")), (String::new(), page));
    let now = tracked(&s);
    assert!(!now.iter().any(|p| p == "tmp/.gitkeep" || p == "projects/old/x.md"), "{now:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac1e_the_untracking_takes_a_path_git_quotes_as_any_other() {
    let s = Sandbox::new();
    s.committed_store();
    for rel in ["tmp/my notes.md", "tmp/café.md"] {
        s.write(rel, "scratch\n");
    }
    s.git(&["add", "-f", "tmp"]).set_up();
    s.commit_past_hooks("store: 2 files");
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 0 file(s), 2 untracked\nstore already stamped v23\n"
    );
    let now = tracked(&s);
    assert!(!now.iter().any(|p| p.starts_with("tmp/")), "{now:?}");
    assert_eq!((s.read("tmp/my notes.md"), s.read("tmp/café.md")), ("scratch\n".into(), "scratch\n".into()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac95b_sync_fills_a_current_store_s_empty_raw_gitkeep_and_commits_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("raw/.gitkeep", "");
    commit_unchecked(&s);
    let n = count(&s);
    let run = sync(&s, &[]).ok();
    assert_eq!(
        run.stdout,
        "committed mechanical refresh: 0 template action(s), 1 file(s), 0 untracked\nstore already stamped v23\n"
    );
    assert_eq!(count(&s), n + 1);
    assert_eq!(s.read("raw/.gitkeep"), GITKEEP);
    assert_eq!(s.git(&["show", "--textconv", "HEAD:raw/.gitkeep"]).ok().stdout, GITKEEP, "the commit holds the fill");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "the store is clean");
}

fn with_config(toml: &str) -> Sandbox {
    let s = Sandbox::new();
    s.committed_store();
    s.write("pinax.toml", toml);
    commit_unchecked(&s);
    s
}

const WITH_UI: &str = "# mine\n[ui]\n# tabs\norder = [\"today\"]\n\n# rest\n[quiet]\nfocus = 5\n";

#[test]
fn ac118d_sync_removes_the_ui_table_and_nothing_else_in_its_mechanical_commit() {
    let s = with_config(WITH_UI);
    let before = count(&s);
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "# mine\n# rest\n[quiet]\nfocus = 5\n");
    assert_eq!(count(&s), before + 1);
    assert!(s.git(&["log", "-1", "--format=%B"]).ok().stdout.contains(TRAILER.trim_start()));
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    let again = sync(&s, &[]).ok();
    assert!(again.stdout.contains("nothing to do"), "{}", again.stdout);
    assert_eq!(count(&s), before + 1);
}

#[test]
fn ac118d_a_dotted_line_goes_alone() {
    let s = with_config("# a\nui.order = [\n  \"today\",\n] # why\n\n# b\n[quiet]\nfocus = 5\n");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "# a\n\n# b\n[quiet]\nfocus = 5\n");
}

#[test]
fn ac118d_a_dry_run_names_the_step_and_changes_nothing() {
    let s = with_config(WITH_UI);
    let before = whole(&s);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  clear    pinax.toml (ui, no setting)\n"), "{plan}");
    assert_eq!(whole(&s), before);
}

#[test]
fn ac118d_an_uncommitted_page_commits_first_then_the_store_syncs() {
    let s = with_config(WITH_UI);
    s.write("projects/later.md", &fm("Later", "project", "active", &[], ""));
    s.pinax(&["commit", "projects/later.md"]).ok();
    sync(&s, &[]).ok();
    assert!(!s.read("pinax.toml").contains("[ui]"));
}

#[test]
fn ac118d_a_pinax_toml_that_is_no_toml_is_left_as_it_is() {
    let broken = "[ui]\norder = [\n";
    let s = with_config(broken);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(!plan.contains("clear"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), broken);
    let said = s.pinax(&["config", "--check"]).code(1).stderr;
    assert!(said.contains("error: pinax.toml:2:"), "{said}");
}

fn told(s: &Sandbox, table: &str) -> String {
    format!("{}: delete [stores.\"{}\".{table}", s.local_toml().display(), s.store().display())
}

#[test]
fn ac118f_sync_changes_no_local_toml_and_names_what_to_delete_there() {
    let s = with_config("[ui]\norder = []\n[quiet]\nfocus = 5\n");
    let store = s.store().display().to_string();
    let local = format!(
        "[stores.\"{store}\".session]\nagent = [\"codex\"]\n[stores.\"{store}\".ui]\norder = []\nhide = []\n\
         [stores.\"{store}\".notify]\nenabled = false\n"
    );
    s.write_local(&local);
    let session = format!("{}] and the `agent` under it", told(&s, "session"));
    let ui = format!("{}] and the `order`, `hide` under it", told(&s, "ui"));
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains(&session) && plan.contains(&ui), "{plan}");
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.contains(&session) && run.stdout.contains(&ui), "{}", run.stdout);
    assert_eq!(std::fs::read_to_string(s.local_toml()).expect("local.toml"), local);
    assert_eq!(s.read("pinax.toml"), "[quiet]\nfocus = 5\n", "it goes on");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "and commits");
    s.write_local(&format!("[stores.\"{store}\".notify]\nenabled = false\n"));
    let run = sync(&s, &[]).ok();
    assert!(!run.stdout.contains("delete") && !run.stderr.contains("no setting"), "{}{}", run.stdout, run.stderr);
}

#[test]
fn ac118f_a_dotted_or_inline_name_is_named_as_no_header() {
    let s = with_config("[quiet]\nfocus = 5\n");
    let store = s.store().display().to_string();
    s.write_local(&format!("[stores.\"{store}\"]\nui.order = []\nsession = {{ agent = [\"codex\"] }}\n"));
    let run = sync(&s, &["--dry-run"]).ok();
    for (name, key) in [("ui", "order"), ("session", "agent")] {
        let said = format!("delete `{name}` and the `{key}` under it from [stores.\"{store}\"]");
        assert!(run.stdout.contains(&said), "{}", run.stdout);
    }
}

#[test]
fn ac118f_another_store_s_table_is_not_named() {
    let s = with_config("[quiet]\nfocus = 5\n");
    s.write_local("[stores.\"/elsewhere\".session]\nagent = [\"codex\"]\n");
    let run = sync(&s, &[]).ok();
    assert!(!run.stdout.contains("delete") && !run.stderr.contains("no setting"), "{}{}", run.stdout, run.stderr);
}

const BRAIN_LOCAL: &str = ".config/brain/local.toml";

const BRAIN_NOTIFY: &str = ".local/state/brain/notify.json";

fn plant_brain_s_files(s: &Sandbox) {
    let table = format!("[stores.\"{}\".notify]\nenabled = false\n", s.store().display());
    for (rel, text) in [(BRAIN_LOCAL, table.as_str()), (BRAIN_NOTIFY, "{\"schema\": 1, \"stores\": {}}\n")] {
        let path = s.home().join(rel);
        fs::create_dir_all(path.parent().expect("a parent")).expect("setting up the test: its folder");
        fs::write(path, text).expect("setting up the test: a file of brain's in the home");
    }
}

#[test]
fn ac119a_a_store_stamped_by_brain_version_alone_is_refreshed_as_one_never_stamped_and_adopted_by_nothing() {
    let s = Sandbox::new();
    s.committed_store();
    plant_brain_s_files(&s);
    let toml = "[quiet]\nfocus = 5\n";
    s.write("brain.toml", toml);
    s.write(".brain-version", "22\n");
    s.git(&["rm", "-q", "-f", ".pinax-version", "CLAUDE.md", "pinax.toml"]).set_up();
    commit_unchecked(&s);
    let claude_and_toml = "  create   CLAUDE.md\n  create   pinax.toml\n";
    assert_eq!(
        sync(&s, &["--dry-run"]).ok().stdout,
        format!("pinax sync (dry run, v? → v23):\n{claude_and_toml}{THEN}")
    );
    let n = count(&s);
    let run = sync(&s, &[]).code(1);
    assert_eq!(run.stdout, "committed mechanical refresh: 2 template action(s), 2 file(s), 0 untracked\n");
    assert_eq!(run.said(), [NOT_STAMPED, UNSTAMPED]);
    assert_eq!(count(&s), n + 1, "the refresh alone");
    assert_eq!(s.git(&["log", "-1", "--format=%s"]).ok().stdout, "pinax sync: mechanical refresh (v? → v23)\n");
    assert_eq!((s.read("brain.toml").as_str(), s.read(".brain-version").as_str()), (toml, "22\n"), "left as they were");
    assert!(!s.read("pinax.toml").contains("\nfocus = 5\n"), "the scaffold, not brain.toml's settings");
    assert!(!s.store().join(".pinax-version").exists());
}

#[test]
fn ac119a_a_current_store_s_sync_names_no_file_of_brain_s_in_the_store_or_the_home() {
    let s = Sandbox::new();
    s.committed_store();
    plant_brain_s_files(&s);
    s.write("brain.toml", "no toml [\n");
    s.write(".brain-version", "22\n");
    commit_unchecked(&s);
    let homes = |s: &Sandbox| [BRAIN_LOCAL, BRAIN_NOTIFY].map(|rel| fs::read(s.home().join(rel)).expect("still there"));
    let before = (snapshot(&s), homes(&s));
    let plan = sync(&s, &["--dry-run"]).ok();
    assert_eq!(
        plan.stdout,
        format!("pinax sync (dry run, v23 → v23):\n  noop     template files all present and current\n{THEN}")
    );
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n");
    assert_eq!((plan.said(), run.said()), (Vec::<&str>::new(), Vec::<&str>::new()));
    assert_eq!((snapshot(&s), homes(&s)), before);
}

#[test]
fn ac119a_no_command_reads_brain_s_configuration_or_its_files_in_the_home() {
    let s = Sandbox::new();
    s.committed_store();
    fs::remove_file(s.store().join("pinax.toml")).expect("setting up the test: no pinax.toml");
    let said = |s: &Sandbox| {
        [
            &["config", "--json"][..],
            &["config", "--check"],
            &["check"],
            &["health"],
            &["day", "--json"],
            &["notify", "--status"],
            &["version"],
            &["where"],
        ]
        .map(|args| {
            let run = s.pinax(args);
            (args, run.code, run.stdout, run.stderr)
        })
    };
    let before = said(&s);
    plant_brain_s_files(&s);
    s.write("brain.toml", "[quiet]\nfocus = 5\n");
    assert_eq!(said(&s), before);
}

#[test]
fn ac119b_the_sync_of_an_adopted_store_that_is_current_finds_nothing_to_do() {
    let s = Sandbox::new();
    s.adopted_store();
    let before = whole(&s);
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n");
    assert_eq!(run.said(), Vec::<&str>::new());
    assert_eq!(whole(&s), before);
    assert_eq!(s.read("PERSONAL.md"), BRAIN_PERSONAL, "sync replaces no PERSONAL.md");
}

#[test]
fn ac162e_what_a_sync_commits_is_sent() {
    let s = Sandbox::new();
    older_manual_store(&s);
    s.bare_remote();
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh"), "{}", run.stdout);
    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned();
    assert_eq!(s.remote_head(), head, "sent by Pinax, with no hook after the commit");
    assert_eq!(run.said(), Vec::<&str>::new(), "a push that goes through says nothing");
}

const RENAME: &str = "dstask_tag → task_tag in";

const PAT: &str = "---\n# mine\ntitle: Pat Doe\nkind: resource\nstatus: active\ncreated: 2026-12-01\nupdated: 2026-12-01\n\
                   dstask_tag:  pat\nowner: me\ntags: [person]\n---\nIn a page's words, dstask_tag: stays.\ndstask_tag: x\n\n\
                   See dstask:4f2a9c1e.\n";

const LEADS: &str = "resources/n-0000a1.md";

fn with_old_fields(pages: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.committed_store();
    for (path, text) in pages {
        s.write(path, text);
    }
    s.commit_all_past_the_gate("store: pages of before");
    s
}

fn leads() -> String {
    series_page("Leads", &["pat-doe"], "dstask_tag: leads\n")
}

fn renamed(text: &str) -> String {
    text.replacen("\ndstask_tag:", "\ntask_tag:", 1)
}

fn of_the_commit(s: &Sandbox, rev: &str) -> (String, Vec<String>) {
    let message = s.git(&["log", "-1", "--format=%B", rev]).ok().stdout.trim_end().to_owned();
    let files = s.git(&["show", "--format=", "--name-only", rev]).ok().stdout;
    (message, files.lines().map(str::to_owned).collect())
}

#[test]
fn ac131b_a_person_and_their_series_are_synced_in_two_commits_through_the_gate() {
    let s = with_old_fields(&[
        ("resources/pat-doe.md", PAT),
        (LEADS, &leads()),
        ("resources/sam-roe.md", &fm("Sam Roe", "resource", "active", &["person"], "")),
    ]);
    let before = whole(&s);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    let (person, series) =
        (format!("  rename   {RENAME} resources/pat-doe.md\n"), format!("  rename   {RENAME} {LEADS}\n"));
    assert!(plan.contains(&format!("{person}{series}")), "the person first: {plan}");
    assert_eq!(plan.matches("  rename ").count(), 2, "{plan}");
    assert_eq!(whole(&s), before);

    let (count_before, log) = (count(&s), s.read("log.md"));
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed 1 person page(s)\ncommitted mechanical refresh: "), "{}", run.stdout);
    assert_eq!(count(&s), count_before + 2);
    let (message, files) = of_the_commit(&s, "HEAD~1");
    assert_eq!(message, format!("pinax sync: the person pages' task tag (v23 → v23){TRAILER}"));
    assert_eq!(files, ["resources/pat-doe.md"]);
    let (message, files) = of_the_commit(&s, "HEAD");
    assert_eq!(message, format!("pinax sync: mechanical refresh (v23 → v23){TRAILER}"));
    assert_eq!(files, ["log.md", LEADS]);
    assert_eq!(s.read("resources/pat-doe.md"), renamed(PAT), "every other byte kept");
    assert_eq!(s.read(LEADS), renamed(&leads()), "every other byte kept");
    assert_eq!(s.read("log.md").lines().count(), log.lines().count() + 1, "one entry");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(s.pinax(&["check"]).ok().said(), Vec::<&str>::new());

    assert!(sync(&s, &[]).ok().stdout.contains("nothing to do"));
    assert_eq!(count(&s), count_before + 2);
}

#[test]
fn ac131b_with_no_person_page_to_rename_there_is_one_commit() {
    let pat = fm("Pat Doe", "resource", "active", &["person"], "");
    let s = with_old_fields(&[("resources/pat-doe.md", &pat), (LEADS, &leads())]);
    let before = count(&s);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: "), "{}", run.stdout);
    assert_eq!(count(&s), before + 1);
    assert_eq!(s.read(LEADS), renamed(&leads()));
}

#[test]
fn ac131b_a_page_no_commit_holds_yet_is_left_to_its_writer() {
    let s = with_old_fields(&[]);
    s.write("resources/pat-doe.md", PAT);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.contains("nothing to do"), "{}", run.stdout);
    assert_eq!(s.read("resources/pat-doe.md"), PAT);
}

#[test]
fn ac131b_when_the_second_commit_is_refused_the_first_stands_and_the_next_sync_finishes() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT), (LEADS, &leads())]);
    s.bare_remote();
    let (before, log) = (count(&s), s.read("log.md"));
    let once = s.root().join("once");
    let first = format!("if [ ! -e '{0}' ]; then : > '{0}'; exec git \"$@\"; fi\n", once.display());
    let git = refusing_git(&s, &first);
    let run = s.pinax_with_env(&["sync"], "PINAX_GIT", &git).code(1);
    assert_eq!(run.stdout, "committed 1 person page(s)\n");
    let id = s.git(&["rev-parse", "--short", "HEAD"]).ok().stdout.trim().to_owned();
    assert_eq!(
        run.said().first().copied(),
        Some(
            format!(
                "pinax: mechanical commit failed (pre-commit gate?), and the store is as it was but for the person \
                 pages' commit {id}; fix what it names, then run `pinax sync` again:"
            )
            .as_str()
        ),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("refused by the gate"), "{}", run.stderr);
    assert_eq!(count(&s), before + 1);
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim(), "what stands is sent");
    assert_eq!((s.read("resources/pat-doe.md"), s.read(LEADS)), (renamed(PAT), leads()));
    assert_eq!(s.read("log.md"), log);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");

    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: "), "{}", run.stdout);
    assert_eq!(count(&s), before + 2);
    assert_eq!(s.read(LEADS), renamed(&leads()));
}

#[test]
fn ac131b_when_the_first_commit_is_refused_the_store_is_as_it_was() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT), (LEADS, &leads())]);
    let before = whole(&s);
    let git = refusing_git(&s, "");
    let run = s.pinax_with_env(&["sync"], "PINAX_GIT", &git).code(1);
    assert!(run.stderr.contains(", and the store is as it was; fix what it names"), "{}", run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(whole(&s), before);
}

#[test]
fn ac131i_sync_removes_the_tasks_timeout_and_nothing_else() {
    let s = with_config("[tasks]\nowed_tag = \"owed\"\n# mine\ntimeout_seconds = 3 # x\n# more\nwaiting_tag = \"wait\"\n");
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  clear    pinax.toml (tasks.timeout_seconds, no setting)\n"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "[tasks]\nowed_tag = \"owed\"\n# mine\n# more\nwaiting_tag = \"wait\"\n");

    let s = with_config("tasks = { owed_tag = \"owed\", timeout_seconds = 3 }\n");
    sync(&s, &[]).ok();
    let left = s.read("pinax.toml");
    assert!(left.contains("owed_tag = \"owed\"") && !left.contains("timeout_seconds"), "{left}");
}

#[test]
fn ac131b_person_pages_alone_go_in_one_commit_and_the_log_s_entry_in_the_sync_s() {
    let kim = PAT.replace("Pat Doe", "Kim Poe").replace(":  pat\n", ": kim\n");
    let s = with_old_fields(&[("resources/kim-poe.md", &kim), ("resources/pat-doe.md", PAT)]);
    let before = count(&s);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed 2 person page(s)\ncommitted mechanical refresh: "), "{}", run.stdout);
    assert_eq!(count(&s), before + 2);
    assert_eq!(of_the_commit(&s, "HEAD~1").1, ["resources/kim-poe.md", "resources/pat-doe.md"]);
    assert_eq!(of_the_commit(&s, "HEAD").1, ["log.md"]);
    assert_eq!((s.read("resources/kim-poe.md"), s.read("resources/pat-doe.md")), (renamed(&kim), renamed(PAT)));
}

#[test]
fn ac131b_the_person_pages_commit_of_a_store_never_stamped_says_so() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT)]);
    s.git(&["rm", "-q", ".pinax-version"]).set_up();
    s.commit_past_hooks("store: 1 file");
    sync(&s, &[]).code(1);
    assert_eq!(of_the_commit(&s, "HEAD~1").0, format!("pinax sync: the person pages' task tag (v? → v23){TRAILER}"));
}

#[test]
fn ac131b_a_person_page_the_gate_refuses_stops_the_sync_with_the_store_as_it_was() {
    let wrong = PAT.replace("owner: me\n", "owner: me\nowed_alert_days: 999\n");
    let s = with_old_fields(&[("resources/pat-doe.md", &wrong), (LEADS, &leads())]);
    let before = whole(&s);
    let run = sync(&s, &[]).code(1);
    assert!(run.stderr.contains(", and the store is as it was; fix what it names"), "{}", run.stderr);
    assert!(run.stderr.contains("resources/pat-doe.md: owed_alert_days '999' is not an integer 0–90"), "{}", run.stderr);
    assert_eq!(whole(&s), before);
}

#[test]
fn ac131b_a_page_with_both_fields_is_not_renamed() {
    let both = PAT.replace("owner: me\n", "owner: me\ntask_tag: new\n");
    let s = with_old_fields(&[("resources/pat-doe.md", &both)]);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(!plan.contains("rename"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("resources/pat-doe.md"), both);
}

#[test]
fn ac131b_the_log_s_entry_is_written_by_the_next_sync_when_only_person_pages_were_renamed() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT)]);
    let (before, log) = (count(&s), s.read("log.md"));
    let once = s.root().join("once");
    let first = format!("if [ ! -e '{0}' ]; then : > '{0}'; exec git \"$@\"; fi\n", once.display());
    let run = s.pinax_with_env(&["sync"], "PINAX_GIT", &refusing_git(&s, &first)).code(1);
    assert!(run.stderr.contains("but for the person pages' commit"), "{}", run.stderr);
    assert_eq!(s.read("log.md"), log);
    s.commit_past_hooks("store: what was in the way");
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: "), "{}", run.stdout);
    assert_eq!(of_the_commit(&s, "HEAD").1, ["log.md"]);
    assert_eq!(s.read("log.md").lines().count(), log.lines().count() + 1, "one entry");
    assert_eq!(count(&s), before + 3);
    assert!(sync(&s, &[]).ok().stdout.contains("nothing to do"));
}

#[test]
fn ac131b_what_the_sync_puts_right_itself_is_never_in_the_person_pages_commit() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT), (LEADS, &leads())]);
    s.bare_remote();
    let off = format!("{GITATTRIBUTES}projects/** !filter !diff\n");
    s.write(".gitattributes", &off);
    s.git(&["add", ".gitattributes"]).set_up();
    s.git(&["rm", "-q", "PERSONAL.md"]).set_up();
    let once = s.root().join("once");
    let first = format!("if [ ! -e '{0}' ]; then : > '{0}'; exec git \"$@\"; fi\n", once.display());
    s.pinax_with_env(&["sync"], "PINAX_GIT", &refusing_git(&s, &first)).code(1);
    assert_eq!(of_the_commit(&s, "HEAD").1, ["resources/pat-doe.md"]);
    assert_eq!(s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim());
    assert_eq!(s.read(".gitattributes"), off, "the file is as it was");
    sync(&s, &[]).ok();
    assert_eq!(s.read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[test]
fn ac131b_a_person_page_is_encrypted_though_the_store_s_attributes_were_lost() {
    let s = with_old_fields(&[("resources/pat-doe.md", PAT)]);
    for page in ["index.md", "resources/pat-doe.md"] {
        let file = fs::File::options().write(true).open(s.store().join(page)).expect("a page");
        file.set_modified(std::time::UNIX_EPOCH).expect("a page git has no reason to read again");
    }
    s.git(&["update-index", "-q", "--refresh"]).set_up();
    s.write(".gitattributes", "");
    sync(&s, &[]).ok();
    let blob = s.git(&["cat-file", "-p", "HEAD~1:resources/pat-doe.md"]).ok().stdout;
    assert!(!blob.contains("Pat Doe"), "{blob}");
    assert_eq!(s.read(".gitattributes"), GITATTRIBUTES);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}
