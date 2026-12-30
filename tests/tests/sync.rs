use std::fs;
use std::os::unix::fs::PermissionsExt;

use pinax_spec::coded::{codes_in, without_codes};
use pinax_spec::noted::{NEWS, Note, every_note, news, news_told};
use pinax_spec::store::{NEWER, PINAX_BEHIND, SOURCE, SYNCED, VERSION};
use pinax_spec::{
    BRAIN_GITATTRIBUTES, BRAIN_PERSONAL, GITATTRIBUTES, GITIGNORE, GITKEEP, Run, Sandbox, fm, series_page,
};

const TRAILER: &str = "\n\nPinax-Mechanical: true";
const DIRTY: &str = "pinax: store has uncommitted changes — commit yours first (pinax commit) so the sync commits stay \
                     tight and revertible; if they belong to another session, wait for it to commit:";
const THEN: &str = "  then: normalize, reindex, untrack newly-ignored, commit\n";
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
            assert_eq!(run.said(), [format!("pinax: store is v{version}, and pinax sync starts at v23")], "{args:?}");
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
    assert_eq!(
        whole(&s),
        before,
        "a file removed, created, filled, staged untracked or untracked is as it was, nothing staged"
    );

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

#[test]
fn ac131i_sync_removes_the_tasks_timeout_and_nothing_else() {
    let s =
        with_config("[tasks]\nowed_tag = \"owed\"\n# mine\ntimeout_seconds = 3 # x\n# more\nwaiting_tag = \"wait\"\n");
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  clear    pinax.toml (tasks.timeout_seconds, no setting)\n"), "{plan}");
    sync(&s, &[]).ok();
    assert_eq!(s.read("pinax.toml"), "[tasks]\nowed_tag = \"owed\"\n# mine\n# more\nwaiting_tag = \"wait\"\n");

    let s = with_config("tasks = { owed_tag = \"owed\", timeout_seconds = 3 }\n");
    sync(&s, &[]).ok();
    let left = s.read("pinax.toml");
    assert!(left.contains("owed_tag = \"owed\"") && !left.contains("timeout_seconds"), "{left}");
}

fn message(s: &Sandbox, rev: &str) -> String {
    s.git(&["log", "-1", "--format=%B", rev]).ok().stdout.trim_end().to_owned()
}

#[test]
fn ac182b_sync_renames_no_field_and_makes_one_commit() {
    let s = Sandbox::new();
    older_manual_store(&s);
    let person = fm("Pat Doe", "resource", "active", &["person"], "dstask_tag: pat\n");
    let series = series_page("Leads", &["pat-doe"], "dstask_tag: leads\n");
    s.write("resources/pat-doe.md", &person);
    s.write("resources/n-0000a1.md", &series);
    s.commit_all_past_the_gate("resources: 2 files");
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(plan.contains("  replace  AGENTS.md\n") && !plan.contains("rename"), "{plan}");
    let before = count(&s);
    let run = sync(&s, &[]).ok();
    assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s), "), "{}", run.stdout);
    assert_eq!(count(&s), before + 1);
    assert_eq!(message(&s, "HEAD"), format!("pinax sync: mechanical refresh (v23 → v23){TRAILER}"));
    let files = s.git(&["show", "--format=", "--name-only", "HEAD"]).ok().stdout;
    assert_eq!(files.lines().collect::<Vec<_>>(), ["AGENTS.md", "log.md"]);
    assert_eq!((s.read("resources/pat-doe.md"), s.read("resources/n-0000a1.md")), (person, series));
}

#[test]
fn ac182c_the_person_pages_commit_of_a_store_s_history_is_sent_and_leaves_the_sync_nothing_to_do() {
    let s = Sandbox::new();
    s.committed_store();
    s.bare_remote();
    for versions in ["v23 → v23", "v? → v23"] {
        for trailer in [TRAILER, ""] {
            s.commit_past_hooks(&format!("pinax sync: the person pages' task tag ({versions}){trailer}"));
        }
    }
    let (sent, head) = (s.remote_head(), s.git(&["rev-parse", "HEAD"]).ok().stdout.trim().to_owned());
    let line = format!("refs/heads/main {head} refs/heads/main {sent}\n");
    let remote = s.root().join("remote.git").display().to_string();
    let run = s.pinax_with_input(&["check", "--pre-push", "origin", &remote], &line).ok();
    assert_eq!(run.said(), Vec::<&str>::new());
    let run = sync(&s, &[]).ok();
    assert_eq!(run.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n");
}

#[test]
fn ac212a_a_store_made_by_an_older_cli_has_the_rule_file_of_a_round_once_synced_and_the_row_that_leads_there() {
    let s = Sandbox::new();
    s.committed_store();
    let round = ".agents/rules/consolidate.md";
    let made = s.tree().get(round).cloned();
    assert!(made.is_some(), "a store that is made has it");
    let row = |s: &Sandbox| s.read("AGENTS.md").lines().any(|line| line.ends_with("| `consolidate.md` |"));
    fs::remove_file(s.store().join(round)).expect("the rule file removed");
    let agents = s.read("AGENTS.md");
    let older: Vec<&str> = agents.lines().filter(|line| !line.contains("consolidate.md")).collect();
    s.write("AGENTS.md", &(older.join("\n") + "\n"));
    commit_unchecked(&s);
    assert!(!row(&s));

    let planned = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(planned.contains(&format!("  create   {round}\n")), "{planned}");
    sync(&s, &[]).ok();
    assert_eq!(s.tree().get(round).cloned(), made);
    assert!(row(&s) && tracked(&s).contains(&round.to_owned()));
}

#[test]
fn ac227b_a_sync_records_which_pinax_it_was_in_its_commit_and_once() {
    let s = Sandbox::new();
    s.committed_store();
    let records: [(&str, Option<String>, &str); 5] = [
        ("none", None, "create"),
        ("an older version's", Some("version = \"0.0.1\"\nsource = 2999-01-01T00:00:00Z\n".to_owned()), "replace"),
        ("an older build's", Some(format!("version = \"{VERSION}\"\nsource = 2020-01-01T00:00:00Z\n")), "replace"),
        ("one of a build with no date", Some(format!("version = \"{VERSION}\"\n")), "replace"),
        ("one that cannot be read", Some("no record [\n".to_owned()), "replace"),
    ];
    for (which, record, action) in records {
        match record {
            Some(text) => s.write(SYNCED, &text),
            None => drop(fs::remove_file(s.store().join(SYNCED))),
        }
        commit_unchecked(&s);
        let plan = sync(&s, &["--dry-run"]).ok().stdout;
        let planned = format!("pinax sync (dry run, v23 → v23):\n  {action:8} .pinax-synced\n{THEN}");
        assert!(plan.starts_with(&planned), "{which}: {plan}");
        let n = count(&s);
        let run = sync(&s, &[]).ok();
        assert!(run.stdout.starts_with("committed mechanical refresh: 1 template action(s), 1 file(s)"), "{which}");
        assert_eq!(count(&s), n + 1, "{which}: one commit");
        let committed = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
        assert_eq!(committed.lines().collect::<Vec<_>>(), [SYNCED, "log.md"], "{which}");
        let kept = s.read(SYNCED);
        let source = SOURCE.map(|date| format!("source = {date}\n")).unwrap_or_default();
        assert!(kept.starts_with(&format!("version = \"{VERSION}\"\n{source}")), "{which}: {kept}");
        assert_eq!(kept.matches("source").count(), SOURCE.iter().count(), "{which}: {kept}");
        let before = snapshot(&s);
        let another_day = s.pinax_with_env(&["sync"], "PINAX_NOW", "2027-03-04").ok();
        assert_eq!(another_day.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n", "{which}");
        let again = sync(&s, &[]).ok();
        assert_eq!(again.stdout, "mechanical phase: nothing to do\nstore already stamped v23\n", "{which}");
        assert_eq!(snapshot(&s), before, "{which}: written once");
    }
}

#[test]
fn ac227c_a_store_synced_by_a_newer_pinax_is_refused_and_left_as_it_was() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("AGENTS.md", "# The manual of a newer Pinax\n");
    for (version, source) in NEWER {
        s.synced_by(version, source);
        commit_unchecked(&s);
        let before = snapshot(&s);
        for args in [&[][..], &["--dry-run"]] {
            let run = sync(&s, args).code(1);
            assert_eq!(run.said(), [format!("pinax: {PINAX_BEHIND}")], "{version} of {source}, {args:?}");
            assert_eq!(run.stdout, "", "{version} of {source}, {args:?}");
            assert_eq!(snapshot(&s), before, "{version} of {source}, {args:?}");
        }
    }
}

#[test]
fn ac227d_a_sync_that_only_records_the_pinax_or_creates_a_file_names_none_of_the_owner_s() {
    let s = Sandbox::new();
    s.committed_store();
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    let changes: [(&str, &dyn Fn()); 2] = [
        ("replace  .pinax-synced", &|| s.synced_by("0.0.1", "2026-01-01T00:00:00Z")),
        ("create   CLAUDE.md", &|| fs::remove_file(s.store().join("CLAUDE.md")).expect("a file of the manual removed")),
    ];
    for (step, change) in changes {
        change();
        commit_unchecked(&s);
        let plan = sync(&s, &["--dry-run"]).ok().stdout;
        assert!(plan.contains(step) && !plan.contains(TO_CHECK), "{step}: {plan}");
        let run = sync(&s, &[]).ok().stdout;
        assert!(run.starts_with("committed ") && !run.contains(TO_CHECK), "{step}: {run}");
    }
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    assert!(sync(&s, &[]).ok().stdout.ends_with(&format!("{TO_CHECK}  PERSONAL.md\n")), "the manual replaced");
}

#[test]
fn ac227d_a_personal_md_the_owner_wrote_nothing_in_is_not_named() {
    let s = Sandbox::new();
    s.committed_store();
    let template = s.read("PERSONAL.md");
    let mine = format!("{template}\nSearch with rg.\n");
    let states = [(" \n", false), (template.as_str(), false), (BRAIN_PERSONAL, false), (mine.as_str(), true)];
    for (personal, is_named) in states {
        s.write("PERSONAL.md", personal);
        s.write("CLAUDE.md", "# An older manual\n");
        commit_unchecked(&s);
        for args in [&["--dry-run"][..], &[]] {
            let said = sync(&s, args).ok().stdout;
            assert_eq!(said.ends_with(&format!("\n{TO_CHECK}  PERSONAL.md\n")), is_named, "{personal:?}: {said}");
            assert_eq!(said.contains(TO_CHECK), is_named, "{personal:?}: {said}");
        }
    }
}

#[test]
fn ac227d_the_owner_s_own_file_is_named_when_git_ignores_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.write(".git/info/exclude", "CLAUDE.local.md\n.claude/settings.local.json\n");
    s.write("CLAUDE.local.md", "Search with rg.\n");
    s.write(".claude/settings.local.json", "{}\n");
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&format!("\n{TO_CHECK}  CLAUDE.local.md\n")), "{args:?}: {said}");
    }
}

const TO_CHECK: &str = "check against the new manual:\n";

const AGENTS_FILES: [&str; 5] = [
    ".agents/skills/mine/SKILL.md",
    ".claude/commands/tidy.md",
    ".claude/settings.json",
    "CLAUDE.local.md",
    "GEMINI.md",
];

#[test]
fn ac227d_a_sync_that_changes_the_manual_ends_with_the_owner_s_files_for_agents() {
    let s = Sandbox::new();
    s.committed_store();
    let changes: [&dyn Fn(); 2] = [&|| s.write("CLAUDE.md", "# An older manual\n"), &|| {
        s.write(".agents/rules/retired.md", "# A topic the manual no longer has\n");
    }];
    for file in AGENTS_FILES {
        s.write(file, "a line of mine\n");
    }
    s.write("projects/agents.md", &fm("Agents", "project", "planned", &[], ""));
    for (personal, last) in [(None, ""), (Some("# Personal\n\nSearch with rg.\n"), "  PERSONAL.md\n")] {
        if let Some(text) = personal {
            s.write("PERSONAL.md", text);
        }
        let named: String = AGENTS_FILES.iter().map(|file| format!("  {file}\n")).collect();
        let end = format!("\n{TO_CHECK}{named}{last}");
        for change in changes {
            change();
            commit_unchecked(&s);
            for args in [&["--dry-run"][..], &[]] {
                let run = sync(&s, args).ok();
                assert!(run.stdout.ends_with(&end), "{args:?}: {}", run.stdout);
            }
            assert!(!sync(&s, &[]).ok().stdout.contains(TO_CHECK), "the manual is as it was");
        }
    }
}

#[test]
fn ac227d_the_owner_s_files_are_named_last_and_only_when_there_are_any_and_the_manual_changed() {
    let s = Sandbox::new();
    older_manual_store(&s);
    for args in [&["--dry-run"][..], &[]] {
        assert!(!sync(&s, args).ok().stdout.contains(TO_CHECK), "{args:?}: the owner wrote nothing for agents");
    }
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    fs::remove_file(s.store().join("workspaces.md")).expect("a page of the scaffold removed");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        assert!(!sync(&s, args).ok().stdout.contains(TO_CHECK), "{args:?}: no file of the manual changed");
    }
    s.write("AGENTS.md", "# An older manual\n");
    commit_unchecked(&s);
    s.write_local(&format!("[stores.\"{}\".ui]\norder = []\n", s.store().display()));
    for args in [&["--dry-run"][..], &[]] {
        let run = sync(&s, args).ok();
        assert!(run.stdout.contains("delete by hand: "), "{args:?}: {}", run.stdout);
        assert!(run.stdout.ends_with(&format!("\n{TO_CHECK}  PERSONAL.md\n")), "{args:?}: {}", run.stdout);
    }
}

#[track_caller]
fn tells(s: &Sandbox, expected: &str, when: &str) {
    let before = snapshot(s);
    for _ in 0..2 {
        let plan = sync(s, &["--dry-run"]).ok().stdout;
        assert!(plan.ends_with(&format!("{THEN}{expected}")), "{when}: {plan}");
        assert_eq!(snapshot(s), before, "{when}: a dry run marks none as told");
    }
    let run = sync(s, &[]).ok().stdout;
    assert!(run.ends_with(&format!("store already stamped v23\n{expected}")), "{when}: {run}");
    let again = sync(s, &[]).ok().stdout;
    assert_eq!(again, "mechanical phase: nothing to do\nstore already stamped v23\n", "{when}: told once");
}

#[test]
fn ac228a_a_sync_ends_with_each_new_or_changed_thing_the_store_was_not_told_newest_first_and_once() {
    let s = Sandbox::new();
    s.committed_store();
    let news = news();
    assert!(news.len() > 2, "{news:?}");
    let others = news.iter().enumerate().filter(|(at, _)| at % 2 == 1).map(|(_, note)| note);
    let states: [(&str, Vec<&Note>); 3] = [
        ("told nothing", Vec::new()),
        ("told every other one", others.collect()),
        ("told all but the last", news[..news.len() - 1].iter().collect()),
    ];
    for (when, was_told) in states {
        s.was_told(was_told.iter().copied());
        commit_unchecked(&s);
        tells(&s, &news_told(news.iter().filter(|note| !was_told.contains(note))), when);
        let mut kept = s.told_by_name();
        let mut all: Vec<_> = news.iter().map(|note| note.name.clone()).collect();
        kept.sort();
        all.sort();
        assert_eq!(kept, all, "{when}: by the notes' own names, which a release does not change");
        let committed = s.git(&["show", "--name-only", "--format=", "HEAD"]).ok().stdout;
        assert_eq!(committed.lines().collect::<Vec<_>>(), [SYNCED, "log.md"], "{when}: kept in the sync's commit");
    }
}

#[test]
fn ac228a_what_is_fixed_gone_or_internal_is_not_told_and_with_nothing_new_there_is_no_heading() {
    let s = Sandbox::new();
    s.committed_store();
    let untold: Vec<Note> = every_note().into_iter().filter(|note| !note.is_of(&["new", "changed"])).collect();
    s.was_told([]);
    commit_unchecked(&s);
    let said = sync(&s, &[]).ok().stdout;
    assert!(said.contains(NEWS), "{said}");
    for note in untold {
        assert!(!said.contains(&note.line), "{}: {said}", note.name);
    }
    s.write("PERSONAL.md", "# Personal\n\nSearch with rg.\n");
    s.write("CLAUDE.md", "# An older manual\n");
    commit_unchecked(&s);
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&format!("{TO_CHECK}  PERSONAL.md\n")) && !said.contains(NEWS), "{args:?}: {said}");
    }
    s.write("CLAUDE.md", "# An older manual\n");
    s.was_told([]);
    commit_unchecked(&s);
    let end = format!("{TO_CHECK}  PERSONAL.md\n{}", news_told(&news()));
    for args in [&["--dry-run"][..], &[]] {
        let said = sync(&s, args).ok().stdout;
        assert!(said.ends_with(&end), "{args:?}: what is new comes last: {said}");
    }
}

#[test]
fn ac228a_a_sync_that_is_refused_tells_nothing_and_marks_none_as_told() {
    let s = Sandbox::new();
    s.committed_store();
    s.was_told([]);
    commit_unchecked(&s);
    s.write("PERSONAL.md", "# Not committed\n");
    let refused = sync(&s, &[]).code(1);
    assert!(!format!("{}{}", refused.stdout, refused.stderr).contains(NEWS), "{}", refused.stdout);
    commit_unchecked(&s);
    let refuse = refusing_git(&s, "");
    let refused = s.pinax_with_env(&["sync"], "PINAX_GIT", &refuse).code(1);
    let said = format!("{}{}", refused.stdout, refused.stderr);
    assert!(said.contains("refused by the gate") && !said.contains(NEWS), "the commit is refused: {said}");
    assert_eq!(s.told_by_name(), Vec::<String>::new());
    tells(&s, &news_told(&news()), "once it is not refused");
}

#[test]
fn ac228a_a_store_never_stamped_is_told_what_is_new_by_the_sync_that_records_it() {
    let s = Sandbox::new();
    s.committed_store();
    s.was_told([]);
    fs::remove_file(s.store().join(".pinax-version")).expect("the stamp removed");
    commit_unchecked(&s);
    let run = sync(&s, &[]).code(1);
    assert!(run.stdout.ends_with(&news_told(&news())), "{}", run.stdout);
    assert_eq!(s.told_by_name().len(), news().len());
}

#[test]
fn ac228b_of_two_ways_to_get_it_the_one_without_nix_is_told_by_a_pinax_that_nix_did_not_build() {
    let s = Sandbox::new();
    s.committed_store();
    let all = news();
    s.was_told([]);
    commit_unchecked(&s);
    let said = sync(&s, &["--dry-run"]).ok().stdout;
    assert!(said.ends_with(&news_told(&all)), "{said}");
    let of = |note: &Note, is_nix: bool| note.ways.iter().find(|way| way.with_nix == Some(is_nix)).cloned();
    let both: Vec<_> = all.iter().filter_map(|note| Some((of(note, true)?, of(note, false)?))).collect();
    assert!(!both.is_empty(), "a note says it both ways");
    for (with, without) in both {
        assert!(said.contains(&format!("\n  {}: {}\n", without.does, without.says)), "{said}");
        assert!(!said.contains(&with.says) && !said.contains("Nix:"), "{said}");
    }
    for note in &all {
        let fits = note.ways.iter().filter(|way| way.with_nix != Some(true)).count();
        assert!(fits <= 1, "{}: one way for one person", note.name);
    }
}

#[test]
fn ac228d_a_store_no_pinax_with_this_synced_is_told_what_the_running_version_brought_alone() {
    let brought: Vec<Note> = news().into_iter().filter(Note::is_of_the_running_version).collect();
    let records: [(&str, Option<String>); 3] = [
        ("no record", None),
        ("one with no notes", Some(format!("version = \"{VERSION}\"\nsource = 2020-01-01T00:00:00Z\n"))),
        ("an older version's", Some("version = \"0.0.1\"\n".to_owned())),
    ];
    for (which, record) in records {
        let s = Sandbox::new();
        s.committed_store();
        match record {
            Some(text) => s.write(SYNCED, &text),
            None => fs::remove_file(s.store().join(SYNCED)).expect("the record removed"),
        }
        commit_unchecked(&s);
        let said = sync(&s, &["--dry-run"]).ok().stdout;
        for older in news().iter().filter(|note| !note.is_of_the_running_version()) {
            assert!(!said.contains(&older.line), "{which}: {} came before: {said}", older.name);
        }
        tells(&s, &news_told(&brought), which);
        assert_eq!(s.told_by_name().len(), news().len(), "{which}: those of the releases before are not told later");
    }
}

const HELD: &str = "\n## Milestones\n\n- [x] 2026-12-20 — Begun\n- [ ] 2027-01-31 — Report sent\n- [ ] Somewhen\n";

fn of_work(title: &str, kind: &str, body: &str) -> String {
    fm(title, kind, "active", &[], "") + body
}

fn dated(s: &Sandbox) -> serde_json::Value {
    s.pinax(&["activity", "--json"]).ok().json()["pages"].clone()
}

#[test]
fn ac264e_a_sync_gives_the_milestones_there_are_their_codes_once_in_its_own_commit() {
    let s = Sandbox::new();
    s.committed_store();
    let one = "\n## Milestones\n\n- [ ] 2027-03-01 — Afloat\n";
    s.write("projects/a.md", &of_work("A", "project", HELD));
    s.write("goals/b.md", &of_work("B", "goal", one));
    s.write("projects/none.md", &of_work("None", "project", "\nWords.\n"));
    s.write("resources/r.md", &of_work("R", "resource", HELD));
    s.pinax(&["reindex"]).ok();
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("projects: 4 files");
    let (was, dates) = (["projects/a.md", "goals/b.md", "resources/r.md"].map(|path| s.read(path)), dated(&s));
    let before = snapshot(&s);
    let plan = sync(&s, &["--dry-run"]).ok().stdout;
    let codes: Vec<&str> = plan.lines().filter(|line| line.starts_with("  codes ")).collect();
    assert_eq!(codes, ["  codes    goals/b.md (1 milestones)", "  codes    projects/a.md (3 milestones)"], "{plan}");
    let steps: Vec<&str> = plan.lines().skip(1).take_while(|line| !line.starts_with("  then: ")).collect();
    let nothing = "  noop     template files all present and current";
    assert_eq!(steps, [&[nothing][..], &codes].concat(), "the codes are all there is to do: {plan}");
    assert_eq!(snapshot(&s), before, "the dry run changed the store");

    let n = count(&s);
    let said = sync(&s, &[]).ok().stdout;
    let made =
        "committed mechanical refresh: 0 template action(s), 2 file(s), 0 untracked\nstore already stamped v23\n";
    assert_eq!(said, made);
    assert_eq!(count(&s), n + 1, "in the one commit of its refresh");
    let message = s.git(&["log", "-1", "--format=%B"]).ok().stdout;
    assert_eq!(message.trim_end(), format!("pinax sync: mechanical refresh (v23 → v23){TRAILER}"));
    for (path, was, given) in [("projects/a.md", &was[0], 3), ("goals/b.md", &was[1], 1)] {
        let now = s.read(path);
        assert_eq!(&without_codes(&now), was, "the codes alone, and `updated` as it was: {path}");
        assert_eq!(codes_in(&now).len(), given, "{path}: {now}");
        assert_eq!(s.git(&["show", "--textconv", &format!("HEAD:{path}")]).ok().stdout, now, "{path}");
    }
    assert_eq!(s.read("resources/r.md"), was[2], "a page of no work");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
    assert_eq!(dated(&s), dates, "the activity of each page stays");

    let head = s.git(&["rev-parse", "HEAD"]).ok().stdout;
    assert_eq!(sync(&s, &[]).ok().stdout, "mechanical phase: nothing to do\nstore already stamped v23\n");
    assert_eq!(s.git(&["rev-parse", "HEAD"]).ok().stdout, head);
    assert!(!sync(&s, &["--dry-run"]).ok().stdout.contains("  codes "), "once");
}

#[test]
fn ac264e_a_page_the_sync_brings_to_its_form_and_gives_codes_has_both_and_what_the_gate_only_warned_of_stops_none() {
    let s = Sandbox::new();
    s.committed_store();
    let warned = "\n## Milestones\n\n- [ ] 2027-1-31 — Report sent\n- [ ] STO-1 is Done\n";
    s.write("projects/a.md", &of_work("A", "project", warned).replace("status: active", "status: todo"));
    s.pinax(&["reindex"]).ok();
    s.git(&["add", "-A"]).set_up();
    s.commit_past_hooks("projects: 1 file");
    let warnings = |s: &Sandbox| s.pinax(&["check"]).warnings().into_iter().map(str::to_owned).collect::<Vec<_>>();
    let before = warnings(&s);
    assert_eq!(before.len(), 2, "{before:?}");
    sync(&s, &[]).ok();
    let now = s.read("projects/a.md");
    assert!(now.contains("\nstatus: planned\n"), "{now}");
    assert_eq!(codes_in(&now).len(), 2, "{now}");
    assert_eq!(warnings(&s), before, "as it was warned of before, its code no part of the line");
}
