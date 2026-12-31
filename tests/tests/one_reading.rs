use pinax_spec::prepared::finished;
use pinax_spec::store::MANUAL_BEHIND;
use pinax_spec::{
    Sandbox, WORKSPACES, bucket, evidence_page, fm, is_as_git_ignores_or_filters, meeting_with, path_of_meeting,
    review_page, series_page,
};
use serde_json::json;

const NOW: &str = "2026-12-09T09:00:00Z";

const CHANGED: &str = "projects/p.md";

const MESSAGE: &str = "projects/q.md";

const PEOPLE: &str = "---
title: People
kind: moc
status: active
created: 2026-12-01
updated: 2026-12-01
tags: [people]
---

# People

| Person | Where they appear |
|---|---|
| [[pat]] | — |
";

const SERIES: &str = "n-0000a1";

const REVIEW: &str = "n-0000a2";

const EVIDENCE: &str = "n-0000a3";

const KINDS: [&str; 6] = ["goal", "initiative", "project", "area", "resource", "moc"];

const NEVER_ONLY_READS_OR_NEVER_ENDS: [&str; 19] = [
    "capture",
    "clone",
    "commit",
    "done",
    "help",
    "ignore",
    "init",
    "mv",
    "new",
    "normalize",
    "rotate-log",
    "set",
    "setup",
    "snooze",
    "tag",
    "track",
    "uninstall",
    "unset",
    "web",
];

type Reading = (&'static [&'static str], i32, bool);

const PAGES: bool = true;

const NO_PAGE: bool = false;

fn readings(command: &str) -> &'static [Reading] {
    match command {
        "today" => &[(&[], 0, NO_PAGE)],
        "version" => &[(&[], 0, NO_PAGE)],
        "sync" => &[(&["--dry-run"], 0, PAGES)],
        "config" => &[
            (&[], 0, NO_PAGE),
            (&["--check"], 0, NO_PAGE),
            (&["--json"], 0, NO_PAGE),
            (&["--defaults"], 0, NO_PAGE),
            (&["--page", "p"], 0, PAGES),
        ],
        "encrypt" => &[
            (&["--status"], 0, NO_PAGE),
            (&["--status", "--json"], 0, NO_PAGE),
            (&["--deep"], 0, NO_PAGE),
            (&["--verify-key"], 0, NO_PAGE),
        ],
        "links" => &[
            (&[], 0, PAGES),
            (&["--strict", "--json"], 0, PAGES),
            (&["--to", "p"], 0, PAGES),
            (&["--to", "p", "--json"], 0, PAGES),
        ],
        "check" => &[
            (&[], 0, PAGES),
            (&["--strict"], 1, PAGES),
            (&[CHANGED], 0, PAGES),
            (&["--staged"], 0, NO_PAGE),
            (&["--commit-msg", MESSAGE], 1, NO_PAGE),
            (&["--pre-push", "origin", "nowhere"], 0, NO_PAGE),
        ],
        "reindex" => &[(&["--check"], 0, PAGES)],
        "q" => &[
            (&[], 0, PAGES),
            (&["--json"], 0, PAGES),
            (&["--under", "example-area"], 0, PAGES),
            (&["--stale", "1", "--all"], 0, PAGES),
        ],
        "find" => &[
            (&["shipped", "example"], 0, PAGES),
            (&["shipped", "example", "--json"], 0, PAGES),
            (&["shipped", "example", "--changed", "p"], 0, PAGES),
        ],
        "log" => &[(&["--for", "p"], 0, NO_PAGE)],
        "activity" => &[(&[], 0, PAGES), (&["--json"], 0, PAGES), (&["--warm"], 0, PAGES)],
        "day" => &[
            (&[], 0, PAGES),
            (&["--json"], 0, PAGES),
            (&["--full"], 0, PAGES),
            (&["--full", "--json"], 0, PAGES),
            (&["--no-tasks"], 0, PAGES),
        ],
        "health" => &[
            (&[], 1, PAGES),
            (&["--json"], 1, PAGES),
            (&["--hook"], 1, PAGES),
            (&["--notify"], 1, PAGES),
            (&["--no-fetch", "--stale", "1", "--class", "store"], 1, PAGES),
        ],
        "notify" => &[(&["--status"], 0, NO_PAGE), (&["--claim"], 3, NO_PAGE), (&["--show"], 0, NO_PAGE)],
        "review" => &[(&[], 0, PAGES), (&["--json"], 0, PAGES), (&["--since", "30", "--log", "2"], 0, PAGES)],
        "report" => &[(&[], 0, NO_PAGE), (&["--json"], 0, NO_PAGE)],
        "hooks" => &[(&["--check"], 0, NO_PAGE)],
        "hook" => &[(&["pre-push", "origin", "nowhere"], 0, NO_PAGE)],
        "session-start" => &[(&["claude-code"], 0, PAGES)],
        "where" => &[(&[], 0, PAGES), (&["--json"], 0, PAGES), (&["--hook"], 0, PAGES), (&["--all"], 0, PAGES)],
        "milestone" => &[
            (&["list"], 0, PAGES),
            (&["list", "--json"], 0, PAGES),
            (&["list", "p"], 0, PAGES),
            (&["list", "p", "--json"], 0, PAGES),
        ],
        "meet" => &[
            (&["--series"], 0, PAGES),
            (&["--series", "--json"], 0, PAGES),
            (&["pat", "--prep"], 0, PAGES),
            (&["pat", "--prep", "--json"], 0, PAGES),
            (&["pat", "--list"], 0, PAGES),
            (&["pat", "--list", "--json"], 0, PAGES),
        ],
        "evidence" => &[(&["pat", "--list"], 0, PAGES), (&["pat", "--list", "--json"], 0, PAGES)],
        "perf" => &[
            (&["--list"], 0, PAGES),
            (&["--list", "--json"], 0, PAGES),
            (&[REVIEW], 0, PAGES),
            (&[REVIEW, "--json"], 0, PAGES),
        ],
        "task" => &[(&["list"], 0, PAGES), (&["list", "--json"], 0, PAGES), (&["show", "000000a0"], 0, PAGES)],
        _ => &[],
    }
}

fn commands(s: &Sandbox) -> Vec<String> {
    let help = s.pinax(&["--help"]).ok().stdout;
    let listed = help.lines().skip_while(|line| *line != "Commands:").skip(1).take_while(|line| !line.is_empty());
    let named = listed.filter_map(|line| line.strip_prefix("  ")).filter(|line| !line.starts_with(' '));
    let commands: Vec<String> = named.filter_map(|line| line.split_whitespace().next()).map(str::to_owned).collect();
    let known = |name: &&str| commands.iter().any(|command| command == name);
    let lost: Vec<&&str> = NEVER_ONLY_READS_OR_NEVER_ENDS.iter().filter(|name| !known(name)).collect();
    assert!(lost.is_empty() && commands.len() > lost.len() && known(&"day"), "not in the list of commands: {lost:?}");
    commands
}

fn unlocked_store() -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    for kind in KINDS {
        s.write(&format!("{}/a-{kind}.md", bucket(kind)), &fm(kind, kind, "active", &[], "summary: one of its kind\n"));
    }
    s.write("areas/example-area.md", &fm("Example", "area", "active", &[], ""));
    s.write(CHANGED, &fm("P", "project", "active", &[], "parent: \"[[example-area]]\"\n"));
    s.write("projects/child.md", &fm("Child", "project", "active", &[], "parent: \"[[p]]\"\n"));
    s.write("projects/q.md", &format!("{}\n[[p]] and [[a-goal]]\n", fm("Q", "project", "active", &[], "")));
    s.write("archive/old.md", &fm("Old", "project", "archived", &[], ""));
    s.person("pat");
    s.write("resources/acme.md", &fm("Acme", "resource", "active", &["org"], ""));
    s.write("raw/2026-12-01-notes.md", &"long notes\n".repeat(2000));
    s.write("raw/inbox/2026-12-08-0900-e-00000001.md", "---\ncaptured: 2026-12-08 09:00\n---\na note\n");
    s.write("mocs/people.md", PEOPLE);
    s.pinax(&["new", "resource", "digest", "--digest-of", "raw/2026-12-01-notes.md"]).set_up();
    s.write(&format!("resources/{SERIES}.md"), &series_page("1:1 with Pat", &["pat"], ""));
    s.write(&path_of_meeting(SERIES, "2026-12-02"), &meeting_with(SERIES, "2026-12-02", "done", &["one"], &["two"]));
    s.write(&format!("resources/{EVIDENCE}.md"), &evidence_page(Some("pat"), &["- 2026-12-02 — shipped — [[p]]"]));
    s.write(&format!("resources/{REVIEW}.md"), &review_page("2027-01-08", "planned", Some("pat"), "2026-12-03", ""));
    s.write("log.md", "# Log\n\n## 2026-12-08\n\n- worked on [[p]]\n");
    s.write("log-archive/2025.md", "# Log 2025\n\n## 2025-12-08\n\n- began [[p]]\n");
    s.write("projects/now.md", &fm("Now", "project", "active", &[], ""));
    s.write("workspaces.md", WORKSPACES);
    s.write("pinax.toml", "[tasks]\nowed_tag = \"owed\"\n\n[reports]\nwanted = true\n");
    s.write("reports/0000.toml", "at = 2026-12-08T09:00:00+00:00\nkind = \"wish\"\ntext = \"a dry run\"\n");
    s.pinax(&["reindex"]).set_up();
    s.commit_on("2026-12-01", "store: 1 file");
    s.bare_remote();
    s.keeps_task("send the plan", &["owed"], "2026-12-04");
    s.resolved(&json!([finished("0000d0e0", "sent the chart", &["owed", "pat"], "", "2026-12-05")]));
    let changed = s.read(CHANGED).replace("parent: ", "next: go on\nparent: ");
    s.write(CHANGED, &format!("{changed}\nchanged, and not committed, for [[{SERIES}]]\n"));
    s
}

#[track_caller]
fn encrypted_to_a_person(s: &Sandbox) {
    let hooks = s.git(&["config", "core.hooksPath"]).set_up().stdout;
    s.git(&["config", "core.hooksPath", "/dev/null"]).set_up();
    s.add_recipient_at(&s.store(), &s.gpg_key("main"));
    s.git(&["commit", "-q", "--amend", "-m", "store: 1 file"]).set_up();
    s.git(&["config", "core.hooksPath", hooks.trim()]).set_up();
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which tells what a run opens, is Linux's alone")]
fn ac209c_ac220j_a_command_that_only_reads_opens_no_file_of_the_store_twice() {
    let s = unlocked_store();
    encrypted_to_a_person(&s);
    s.pinax(&["find", "shipped"]).set_up();
    let tip = s.git(&["rev-parse", "HEAD"]).set_up().stdout.trim().to_owned();
    let pushed = format!("refs/heads/main {tip} refs/heads/main {}\n", "0".repeat(40));
    let here = json!({ "cwd": s.home(), "session_id": "s1" }).to_string();
    let prepared = s.pinax(&["meet", "pat", "--prep"]).ok().stdout;
    assert!(
        prepared.contains("    next: go on\n") && prepared.contains("I: sent the chart"),
        "it has news: {prepared}"
    );
    let (mut twice, mut unlike) = (Vec::new(), Vec::new());
    for command in commands(&s) {
        let readings = readings(&command);
        assert_eq!(
            readings.is_empty(),
            NEVER_ONLY_READS_OR_NEVER_ENDS.contains(&command.as_str()),
            "pinax {command}: say how it is run when it only reads the store, or that it never does"
        );
        for (given, code, reads_pages) in readings {
            let args: Vec<&str> = [command.as_str()].iter().chain(*given).copied().collect();
            let input = if command == "session-start" { &here } else { &pushed };
            let watched = s.opened_in_the_store(&args, input);
            let as_run = format!("pinax {}", args.join(" "));
            let (is_as_told, reads) = (watched.run.code == *code, watched.files.contains_key(CHANGED));
            if !is_as_told || reads != *reads_pages {
                let said = format!("{}{}", watched.run.stdout, watched.run.stderr);
                unlike.push(format!("{as_run}: exit {}, reads the pages: {reads}\n{said}", watched.run.code));
            }
            let is_judged_as_staged = |file: &str| args.contains(&"--staged") && !file.starts_with(".git/");
            let again = watched.more_than_once().into_iter().filter(|(file, count)| {
                !is_as_git_ignores_or_filters(file) && !(is_judged_as_staged(file) && *count == 2)
            });
            twice.extend(again.map(|(file, count)| format!("{as_run}: {file}, {count} times")));
        }
    }
    assert!(unlike.is_empty(), "not what the table says of them:\n{}", unlike.join("\n"));
    assert!(twice.is_empty(), "opened more than once in a run:\n{}", twice.join("\n"));
}

const THEIRS: &str = "resources/theirs.md";

#[track_caller]
fn stands_as_a_run_of_its_own_reads_it(s: &Sandbox) {
    s.pinax(&["reindex", "--check"]).ok();
}

#[test]
fn ac209e_a_move_reads_the_links_it_wrote_and_the_page_where_it_now_is() {
    let s = unlocked_store();
    s.pinax(&["mv", "p", "projects/renamed"]).ok();
    let index = s.read("index.md");
    assert!(index.contains("- [[renamed]] — `active` — P\n  - [[child]]"), "under the parent it now names: {index}");
    assert!(!index.contains("[[p]]"), "{index}");
    stands_as_a_run_of_its_own_reads_it(&s);

    s.pinax(&["mv", "pat", "resources/patricia"]).ok();
    let people = s.read("mocs/people.md");
    assert!(people.contains("[[patricia]]") && !people.contains("[[pat]]"), "{people}");
    stands_as_a_run_of_its_own_reads_it(&s);
}

#[test]
fn ac209e_a_page_given_a_neutral_name_is_read_under_it() {
    let s = unlocked_store();
    s.write("resources/review-pat.md", &review_page("2027-07-08", "planned", Some("pat"), "2026-12-03", ""));
    s.write("projects/notes.md", &fm("Notes", "project", "active", &[], "parent: \"[[review-pat]]\"\n"));
    s.pinax(&["mv", "review-pat", "--neutral"]).ok();
    let index = s.read("index.md");
    assert!(!index.contains("review-pat"), "{index}");
    stands_as_a_run_of_its_own_reads_it(&s);
}

#[test]
fn ac209e_a_capture_counts_itself_among_what_waits() {
    let s = unlocked_store();
    for (note, pending) in [("one more", "(2 pending)"), ("and another", "(3 pending)")] {
        let said = s.pinax(&["capture", note]).ok().stdout;
        assert!(said.contains(pending), "{said}");
    }
}

#[test]
fn ac209e_a_sync_indexes_the_pages_as_it_normalized_them() {
    let s = unlocked_store();
    s.git(&["checkout", "--", CHANGED]).set_up();
    s.write("projects/q.md", &fm("Q", "project", "wip", &[], ""));
    s.write("AGENTS.md", "# An edited manual\n");
    s.git(&["add", "projects/q.md", "AGENTS.md"]).set_up();
    s.commit_past_hooks("store: 1 file");
    s.warm("inline");
    s.pinax(&["sync"]).ok();
    assert!(s.read("projects/q.md").contains("\nstatus: active\n"), "{}", s.read("projects/q.md"));
    stands_as_a_run_of_its_own_reads_it(&s);
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "");
}

#[track_caller]
fn dated_by(s: &Sandbox, page: &str) -> String {
    let kept: serde_json::Value = serde_json::from_str(&s.read(".git/pinax/activity-v2.json")).expect("the dates kept");
    kept["dates"][page][2].as_str().unwrap_or_default().to_owned()
}

#[test]
fn ac209e_after_a_push_took_in_the_remote_s_pages_what_is_dated_is_what_git_wrote() {
    for command in [&["commit", "projects/mine.md"][..], &["sync"]] {
        let s = unlocked_store();
        s.git(&["checkout", "--", CHANGED]).set_up();
        s.warm("inline");
        let clone = s.other_machine();
        std::fs::remove_file(clone.join("projects/now.md")).expect("a page of the other machine's removed");
        let told = format!("{}\nwhat the other machine learned of it\n", s.read("projects/q.md"));
        std::fs::write(clone.join("projects/q.md"), &told).expect("a page of the other machine's changed");
        s.push_from(&clone, THEIRS, &fm("Theirs", "resource", "active", &[], ""), "store: 3 files");
        let theirs = s.git_in(&clone, &["rev-parse", "HEAD"]).set_up().stdout.trim().to_owned();
        if command == ["sync"] {
            s.write("AGENTS.md", "# An edited manual\n");
            s.git(&["add", "AGENTS.md"]).set_up();
            s.commit_past_hooks("store: 1 file");
        } else {
            s.pinax(&["new", "project", "mine", "--status", "active"]).ok();
        }
        let run = s.pinax(command).ok();
        let moved = "pinax: remote had moved — rebased local commit(s) on top and pushed.";
        assert!(run.stderr.contains(moved), "{command:?}: {}", run.stderr);
        assert_eq!(s.read("projects/q.md"), told, "{command:?}");
        for page in ["projects/q.md", THEIRS] {
            assert_eq!(dated_by(&s, page), theirs, "{command:?}: {page}");
        }
        assert_eq!(dated_by(&s, "projects/now.md"), "", "{command:?}");
    }
}

#[test]
fn ac209e_after_an_unlock_in_the_run_the_pages_are_read_as_it_left_them() {
    let s = Sandbox::new().at(NOW).without("SSH_CONNECTION").with_env("DISPLAY", ":0");
    s.crypt_store();
    s.write("projects/q.md", &fm("Q", "project", "active", &[], ""));
    s.commit_all("store: 1 file");
    let want = s.pinax(&["q"]).ok().stdout;
    assert!(want.contains("q — Q"), "{want}");
    let shut = s.linked_worktree();
    s.git_in(&shut, &["read-tree", "HEAD"]).set_up();
    let as_it_is = ["-c", "filter.git-crypt.smudge=cat", "-c", "filter.git-crypt.required=false"];
    s.git_in(&shut, &[&as_it_is[..], &["checkout", "-q", "-f", "HEAD", "--", "."]].concat()).set_up();
    let run = s.pinax_env(&[("PINAX_DIR", shut.to_str().expect("UTF-8"))], &["q"]).ok();
    assert!(run.stderr.contains("carrying on"), "{}", run.stderr);
    assert_eq!(run.stdout, want);
}

#[test]
fn ac209a_a_page_that_is_a_link_out_of_the_store_is_left_out() {
    let s = unlocked_store();
    let before = s.pinax(&["q"]).ok().stdout;
    std::fs::write(s.root().join("outside.md"), fm("Outside", "project", "active", &[], "")).expect("a page outside");
    std::os::unix::fs::symlink(s.root().join("outside.md"), s.store().join("projects/out.md")).expect("a link out");
    assert_eq!(s.pinax(&["q"]).ok().stdout, before);
}

#[test]
fn ac209a_a_link_to_a_page_of_the_store_is_no_page_of_its_own() {
    let s = unlocked_store();
    let read = || [&["q"][..], &["links", "--to", "p"], &["day"]].map(|args| s.pinax(args).ok().stdout);
    let before = read();
    std::os::unix::fs::symlink(s.store().join("projects/p.md"), s.store().join("projects/again.md")).expect("a link");
    assert_eq!(read(), before);
}

fn manual_of(s: &Sandbox) -> Vec<String> {
    let rules = std::fs::read_dir(s.store().join(".agents/rules")).expect("the manual's topics");
    let topics = rules.map(|file| format!(".agents/rules/{}", file.expect("a topic").file_name().to_string_lossy()));
    [".pinax-synced", "AGENTS.md", "CLAUDE.md"].map(str::to_owned).into_iter().chain(topics).collect()
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which tells what a run opens, is Linux's alone")]
fn ac227g_the_manual_is_read_once_to_say_whether_it_is_behind() {
    let s = unlocked_store();
    s.synced_by("0.0.1", "2026-01-01T00:00:00Z");
    let manual = manual_of(&s);
    assert!(manual.len() > 10, "{manual:?}");
    for args in [&["health", "--no-fetch"][..], &["day"], &["check"], &["sync", "--dry-run"]] {
        let watched = s.opened_in_the_store(args, "");
        for file in &manual {
            assert_eq!(watched.files.get(file), Some(&1), "{args:?}: {file}");
        }
    }
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which tells what a run starts, is Linux's alone")]
fn ac227g_no_program_is_started_to_say_whether_the_manual_is_behind() {
    let s = unlocked_store();
    s.write("AGENTS.md", "# An older manual\n");
    s.git(&["add", "AGENTS.md"]).set_up();
    let stamped = |version: &str, args: &[&str]| {
        s.write(".pinax-version", &format!("{version}\n"));
        let unchecked = ["-c", "core.hooksPath=/dev/null", "commit", "-q", "--allow-empty", "-m", "store: 1 file"];
        s.git(&[&unchecked[..], &["--", ".pinax-version"]].concat()).set_up();
        s.pinax(args);
        s.started_by(args)
    };
    for args in [&["health", "--no-fetch"][..], &["day", "--json"], &["check"], &["check", "--staged"]] {
        let (run, asked) = stamped("24", args);
        let said = format!("{}{}", run.stdout, run.stderr);
        assert!(said.contains(MANUAL_BEHIND) || said.contains("\"manual_behind\""), "{args:?}: {said}");
        let of_the_manual: Vec<_> = asked.iter().filter(|started| started.contains("AGENTS.md")).collect();
        assert!(of_the_manual.is_empty(), "{args:?}: {of_the_manual:?}");
        let (_, unasked) = stamped("22", args);
        assert!(!asked.is_empty() && asked.len() == unasked.len(), "{args:?}:\n{asked:#?}\n{unasked:#?}");
    }
}
