use pinax_spec::{CRYPT_HEADER, Run, Sandbox, fm};

const DAY: &str = "2026-12-09T09:00:00Z";

const LOCKED: &str = "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs your GPG key)";

fn store() -> Sandbox {
    let s = Sandbox::new().at(DAY);
    s.clean_store();
    s
}

fn project(title: &str, status: &str, extra: &str) -> String {
    fm(title, "project", status, &[], extra)
}

fn q(s: &Sandbox, args: &[&str]) -> Run {
    let argv: Vec<&str> = std::iter::once("q").chain(args.iter().copied()).collect();
    s.pinax(&argv)
}

#[track_caller]
fn refs(s: &Sandbox, args: &[&str]) -> Vec<String> {
    let argv: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
    let doc = q(s, &argv).ok().json();
    let rows = doc.as_array().unwrap_or_else(|| panic!("q --json prints a list: {doc}"));
    rows.iter().map(|r| r["ref"].as_str().unwrap_or_else(|| panic!("a row without a ref: {r}")).to_owned()).collect()
}

fn row(status: &str, due: &str, reference: &str, summary: &str) -> String {
    format!("{status:8} {due:14} {reference} — {summary}\n")
}

fn dated() -> Sandbox {
    let s = store();
    s.write("projects/soon.md", &project("Soon", "active", "due: 2026-12-12\n"));
    s.write("projects/later.md", &project("Later", "active", "due: 2026-12-30\n"));
    s.write("projects/past.md", &project("Past", "active", "due: 2026-12-01\n"));
    s.write("projects/today.md", &project("Today", "active", "due: 2026-12-09\n"));
    s.write("projects/done.md", &project("Done", "done", "due: 2026-12-10\nfinished: 2026-12-09\n"));
    s.write("projects/arch.md", &project("Arch", "archived", "due: 2026-12-01\n"));
    s.write("projects/stuck.md", &project("Stuck", "blocked", "due: 2026-12-01\n"));
    s.write("projects/ms.md", &(project("Ms", "active", "") + "\n## Milestones\n\n- [ ] 2026-12-10 — step\n"));
    s
}

#[test]
fn due_within_lists_what_is_dated_from_today_through_n_days_soonest_first() {
    let s = dated();
    for (n, want) in [
        ("0", &["today"][..]),
        ("1", &["today", "ms"]),
        ("3", &["today", "ms", "soon"]),
        ("21", &["today", "ms", "soon", "later"]),
        ("30", &["today", "ms", "soon", "later"]),
    ] {
        assert_eq!(refs(&s, &["--due-within", n]), want, "--due-within {n}");
    }
}

#[test]
fn due_within_names_the_date_it_found() {
    let s = dated();
    let run = q(&s, &["--due-within", "3"]).ok();
    let want = [
        row("active", "due 2026-12-09", "today", "Today"),
        row("active", "due 2026-12-10", "ms", "Ms"),
        row("active", "due 2026-12-12", "soon", "Soon"),
    ];
    assert_eq!(run.stdout, want.concat());
}

#[test]
fn due_within_reads_the_soonest_unticked_dated_milestone_of_a_work_page() {
    let s = store();
    let milestones = "\n## Milestones\n\n- [x] 2026-12-09 — ticked\n- [ ] 2026-12-11 — open\n- [ ] 2026-12-10 — sooner\n\
                      - [ ] 2026-12-01 — overdue\n";
    s.write("projects/p.md", &(project("P", "active", "due: 2026-12-20\n") + milestones));
    let fenced = "\n## Milestones\n\n```\n- [ ] 2026-12-10 — an example\n```\n";
    s.write("projects/fenced.md", &(project("Fenced", "active", "") + fenced));
    s.write("resources/r.md", &(fm("R", "resource", "active", &[], "") + "\n## Milestones\n\n- [ ] 2026-12-10 — x\n"));
    let run = q(&s, &["--due-within", "5"]).ok();
    assert_eq!(run.stdout, row("active", "due 2026-12-10", "p", "P"));
    assert_eq!(refs(&s, &["--due-within", "30"]), ["p"]);
}

#[test]
fn due_within_takes_a_whole_number_of_days() {
    let s = dated();
    for n in ["-1", "x", "1.5"] {
        let run = q(&s, &["--due-within", n]).code(2);
        assert_eq!(run.stdout, "", "{n}");
        assert!(run.stderr.contains("--due-within"), "{n}: {}", run.stderr);
    }
}

#[test]
fn due_before_hides_done_and_archived_pages() {
    let s = dated();
    assert_eq!(refs(&s, &["--due-before", "2027-01-01"]), ["past", "stuck", "today", "soon", "later"]);
    assert_eq!(refs(&s, &["--due-before", "2026-12-09"]), ["past", "stuck"]);
}

#[test]
fn due_before_compares_as_text_and_an_empty_one_filters_nothing() {
    let s = dated();
    assert_eq!(refs(&s, &["--due-before", "2027"]), ["past", "stuck", "today", "soon", "later"]);
    assert_eq!(refs(&s, &["--due-before", "2026-12"]), Vec::<String>::new());
    assert_eq!(refs(&s, &["--due-before", ""]), ["arch", "past", "stuck", "today", "done", "soon", "later", "ms"]);
}

#[test]
fn overdue_is_due_before_today_and_not_finished() {
    let s = dated();
    s.write("projects/vague.md", &project("Vague", "active", "due: someday\n"));
    assert_eq!(refs(&s, &["--overdue"]), ["past", "stuck"]);
}

fn sorted() -> Sandbox {
    let s = store();
    s.write("goals/g.md", &fm("G", "goal", "active", &[], ""));
    s.write("projects/a.md", &fm("A", "project", "active", &["x", "z"], "attention: focus\n"));
    s.write("projects/b.md", &project("B", "blocked", "tags: x-ray\n"));
    s.write("resources/r.md", &fm("R", "resource", "active", &[], "attention: tracking\n"));
    s.write("areas/n.md", "# No frontmatter\n");
    s
}

#[test]
fn with_no_filter_every_page_with_frontmatter_is_listed() {
    let s = sorted();
    assert_eq!(refs(&s, &[]), ["a", "b", "g", "r"]);
}

#[test]
fn status_kind_tag_and_attention_each_filter_and_they_combine() {
    let s = sorted();
    assert_eq!(refs(&s, &["--status", "blocked"]), ["b"]);
    assert_eq!(refs(&s, &["--status", "done"]), Vec::<String>::new());
    assert_eq!(refs(&s, &["--kind", "goal"]), ["g"]);
    assert_eq!(refs(&s, &["--kind", "project"]), ["a", "b"]);
    assert_eq!(refs(&s, &["--attention", "focus"]), ["a"]);
    assert_eq!(refs(&s, &["--attention", "tracking"]), ["r"]);
    assert_eq!(refs(&s, &["--tag", "z"]), ["a"]);
    assert_eq!(refs(&s, &["--status", "active", "--kind", "project"]), ["a"]);
}

#[test]
fn a_tag_is_an_item_of_a_tags_list_or_a_part_of_tags_written_as_text() {
    let s = sorted();
    assert_eq!(refs(&s, &["--tag", "x"]), ["a", "b"]);
    assert_eq!(refs(&s, &["--tag", "ray"]), ["b"]);
}

#[test]
fn a_status_kind_or_attention_outside_the_schema_is_a_usage_error() {
    let s = sorted();
    for (flag, value, a_name) in
        [("--status", "doing", "blocked"), ("--kind", "task", "initiative"), ("--attention", "urgent", "tracking")]
    {
        let run = q(&s, &[flag, value]).code(2);
        assert_eq!(run.stdout, "", "{flag}");
        assert!(run.stderr.contains(flag) && run.stderr.contains(value), "{flag}: {}", run.stderr);
        assert!(run.stderr.contains(a_name), "{flag} offers the schema's names: {}", run.stderr);
    }
}

#[test]
fn unverified_is_live_work_not_verified_within_n_days() {
    let s = store();
    s.write("projects/never.md", &project("Never", "active", ""));
    s.write("projects/fresh.md", &project("Fresh", "active", "verified: 2026-12-09\n"));
    s.write("projects/week.md", &project("Week", "active", "verified: 2026-12-02\n"));
    s.write("projects/idle.md", &project("Idle", "planned", ""));
    s.write("resources/r.md", &fm("R", "resource", "active", &[], ""));
    s.write("goals/g.md", &fm("G", "goal", "blocked", &[], "verified: soon\n"));
    assert_eq!(refs(&s, &["--unverified"]), ["g", "never", "week"]);
    assert_eq!(refs(&s, &["--unverified", "6"]), ["g", "never", "week"]);
    assert_eq!(refs(&s, &["--unverified", "7"]), ["g", "never"]);
}

fn tree() -> Sandbox {
    let s = store();
    s.write("areas/home.md", &fm("Home", "area", "active", &[], ""));
    s.write("goals/g.md", &fm("G", "goal", "active", &[], "parent: \"[[home]]\"\n"));
    s.write("projects/p.md", &project("P", "active", "parent: \"[[g]]\"\n"));
    s.write("projects/sub/deep.md", &project("Deep", "active", "parent: \"[[projects/p]]\"\n"));
    s.write("projects/other.md", &project("Other", "active", ""));
    s
}

#[test]
fn under_is_every_page_whose_parent_chain_reaches_the_page() {
    let s = tree();
    assert_eq!(refs(&s, &["--under", "home"]), ["projects/sub/deep", "g", "p"]);
    assert_eq!(refs(&s, &["--under", "goals/g.md"]), ["projects/sub/deep", "p"]);
    assert_eq!(refs(&s, &["--under", "projects/sub/deep"]), Vec::<String>::new());
    assert_eq!(refs(&s, &["--under", "home", "--kind", "goal"]), ["g"]);
}

#[test]
fn under_a_page_that_is_not_there_is_refused() {
    let s = tree();
    let run = q(&s, &["--under", "nope"]).code(1);
    assert_eq!(run.stdout, "");
    assert_eq!(run.said(), ["pinax: no page matching 'nope'"]);
}

fn shown() -> Sandbox {
    let s = store();
    s.write(
        "projects/sub/full.md",
        "---\ntitle: Full\nkind: project\nstatus: active\nattention: focus\nprogress: 3/5\nnext: write the tests\n\
         due: 2026-12-20\nowner: me\ncreated: 2026-12-01\nupdated: 2026-12-05\nverified: 2026-12-06\n\
         summary: everything set — café\ntags: [a, b]\n---\n\n# Full\n",
    );
    s.write("projects/bare.md", "---\ntitle: Bare\nkind: project\nstatus: idea\nsummary:\nnext: [one, two]\n---\n");
    s.write("projects/vague.md", &project("Vague", "active", "due: someday\n"));
    s
}

#[test]
fn the_text_is_one_row_a_page_soonest_first() {
    let s = shown();
    let run = q(&s, &[]).ok();
    let want = [
        row("active", "due 2026-12-20", "projects/sub/full", "everything set — café"),
        row("idea", "", "bare", "Bare"),
        row("active", "due someday", "vague", "Vague"),
    ];
    assert_eq!(run.stdout, want.concat());
    assert_eq!(run.said(), Vec::<&str>::new());
}

#[test]
fn json_is_the_page_document_a_row() {
    let s = shown();
    let run = q(&s, &["--status", "active", "--json"]).ok();
    let full = r#"  {
    "ref": "projects/sub/full",
    "slug": "full",
    "title": "Full",
    "kind": "project",
    "status": "active",
    "attention": "focus",
    "progress": "3/5",
    "next": "write the tests",
    "due": "2026-12-20",
    "updated": "2026-12-05",
    "verified": "2026-12-06",
    "summary": "everything set \u2014 caf\u00e9"
  }"#;
    let vague = r#"  {
    "ref": "vague",
    "slug": "vague",
    "title": "Vague",
    "kind": "project",
    "status": "active",
    "attention": null,
    "progress": null,
    "next": null,
    "due": "someday",
    "updated": "2026-12-01",
    "verified": null,
    "summary": "Vague"
  }"#;
    assert_eq!(run.stdout, format!("[\n{full},\n{vague}\n]\n"));
}

#[test]
fn json_keeps_a_list_and_falls_back_to_the_title_for_an_empty_summary() {
    let s = shown();
    let run = q(&s, &["--status", "idea", "--json"]).ok();
    let bare = r#"[
  {
    "ref": "bare",
    "slug": "bare",
    "title": "Bare",
    "kind": "project",
    "status": "idea",
    "attention": null,
    "progress": null,
    "next": [
      "one",
      "two"
    ],
    "due": null,
    "updated": null,
    "verified": null,
    "summary": "Bare"
  }
]
"#;
    assert_eq!(run.stdout, bare);
}

#[test]
fn no_match_says_so() {
    let s = shown();
    assert_eq!(q(&s, &["--kind", "goal"]).ok().stdout, "(no matches)\n");
    assert_eq!(q(&s, &["--kind", "goal", "--json"]).ok().stdout, "[]\n");
}

#[test]
fn a_locked_store_refuses_q() {
    let s = Sandbox::new().at(DAY);
    s.locked_store();
    for args in [&["--status", "active"][..], &["--json"]] {
        let run = q(&s, args).code(1);
        assert_eq!(run.said(), [LOCKED], "{args:?}");
        assert_eq!(run.stdout, "");
    }
}

#[test]
fn a_page_still_ciphertext_stops_it() {
    let s = store();
    s.write("projects/a.md", &project("A", "active", ""));
    let mut cipher = CRYPT_HEADER.to_vec();
    cipher.extend_from_slice(b"\x01\x02\x03");
    s.write_bytes("projects/x.md", &cipher);
    let run = q(&s, &[]).code(1);
    assert_eq!(
        run.said(),
        ["pinax: projects/x.md is still ciphertext — run `pinax encrypt --unlock` (needs your GPG key)"]
    );
    assert_eq!(run.stdout, "");
}

#[test]
fn ac162c_the_person_s_rules_start_at_the_store_wherever_pinax_is_run_from() {
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    for name in ["listed", "personal"] {
        s.write(&format!("projects/{name}.md"), &project(name, "active", ""));
    }
    let rules = s.home().join(".config/git/ignore");
    std::fs::create_dir_all(rules.parent().expect("a parent")).expect("a directory");
    std::fs::write(&rules, "projects/personal.md\n").expect("the person's rules");
    for from in [s.store(), s.root().to_path_buf()] {
        let run = s.pinax_in(&from, &["q", "--status", "active"]).ok();
        assert!(run.stdout.contains("listed") && !run.stdout.contains("personal"), "{from:?}: {}", run.stdout);
    }
}

#[test]
fn ac162c_listing_the_store_starts_no_program_and_what_git_ignores_is_not_listed() {
    let s = Sandbox::new().at(DAY);
    s.hooked_store();
    let hidden = |name: &str| project(&format!("Zebra {name}"), "active", "due: 2026-01-02\nmood: odd\n");
    for name in ["ruled", "excluded", "configured", "tracked", "deep/other"] {
        s.write(&format!("projects/{name}.md"), &hidden(name));
    }
    for name in ["listed", "personal", "deep/kept"] {
        s.write(&format!("projects/{name}.md"), &project(name, "active", "due: 2026-01-02\n"));
    }
    s.git(&["add", "-f", "projects/tracked.md"]).ok();
    s.commit_past_hooks("projects: 1 file");
    s.write(
        ".gitignore",
        &format!("{}projects/ruled.md\nprojects/tracked.md\nprojects/deep/*.md\n", pinax_spec::GITIGNORE),
    );
    s.write("projects/.gitignore", "!deep/kept.md\n");
    s.write(".git/info/exclude", "projects/excluded.md\n");
    let global = s.home().join(".config/git/ignore");
    std::fs::create_dir_all(global.parent().expect("a parent")).expect("a directory");
    std::fs::write(&global, "personal.md\n").expect("the person's rules");
    let listed = |s: &Sandbox| {
        let mut said = refs(s, &["--status", "active"]);
        said.sort();
        said
    };
    let s = s.counting_programs();
    assert_eq!(
        listed(&s),
        ["configured", "listed", "p", "projects/deep/kept"],
        "a page git tracks though a rule names it is out"
    );

    let elsewhere = s.root().join("ignored-everywhere");
    std::fs::write(&elsewhere, "configured.md\n").expect("the person's other rules");
    let config = s.real().join("gitconfig");
    let (config, elsewhere) = (config.to_str().expect("UTF-8"), elsewhere.to_str().expect("UTF-8"));
    s.git(&["config", "--file", config, "core.excludesFile", elsewhere]).ok();
    assert_eq!(
        listed(&s),
        ["listed", "p", "personal", "projects/deep/kept"],
        "git reads the one file the person's settings name"
    );
    s.programs_started();

    s.pinax(&["q"]).ok();
    let asked = s.programs_started();
    let of_the_state = |program: &String| [" config ", " rev-parse "].iter().any(|word| program.contains(word));
    assert!(asked.iter().all(of_the_state), "pages alone are read, and git is asked of the store's state: {asked:?}");

    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    for at in ["/api/day", "/api/side", "/api/list?of=projects", "/api/list?of=changed"] {
        let answer = app.get(at).to_string();
        assert!(!answer.contains("Zebra"), "{at}: {answer}");
    }
    let titles = app.post("/api/titles", &serde_json::json!({"pages": ["projects/tracked.md", "projects/listed.md"]}));
    assert_eq!(titles["titles"], serde_json::json!({"projects/listed.md": "listed"}));
    assert!(app.get("/api/list?of=projects").to_string().contains("personal"));
    assert_eq!(app.answer("GET", "/api/page?path=projects/tracked.md", "").status, 404);
    for (args, code) in [
        (&["q"][..], 0),
        (&["day"], 0),
        (&["health", "--no-fetch"], 1),
        (&["review"], 0),
        (&["check"], 0),
        (&["links"], 0),
        (&["reindex", "--check"], 1),
    ] {
        let run = s.pinax(args).code(code);
        assert!(
            !run.stdout.contains("Zebra") && !run.stderr.contains("mood"),
            "{args:?}: {}{}",
            run.stdout,
            run.stderr
        );
    }
    let lists = |program: &&String| {
        let words: Vec<&str> = program.split_whitespace().collect();
        let short = |word: &&str| word.starts_with('-') && !word.starts_with("--") && word.contains('o');
        words.contains(&"check-ignore")
            || words.iter().any(|word| ["--others", "--untracked-files=all", "-uall", "-u"].contains(word))
            || (words.contains(&"ls-files") && words.iter().any(short))
    };
    let programs = s.programs_started();
    assert_eq!(programs.iter().filter(lists).collect::<Vec<_>>(), Vec::<&String>::new());
}
