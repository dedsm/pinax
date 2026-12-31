use pinax_spec::coded::{code_of, code_on, codes_in, without_codes};
use pinax_spec::{Run, Sandbox, checkout, fm, golden};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:00:00Z";

const P: &str = "projects/p.md";

fn store(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.clean_store();
    for (path, text) in pages {
        s.write(path, text);
    }
    s
}

fn committed(pages: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.hooked_store();
    for (path, text) in pages {
        s.write(path, text);
    }
    s.commit_all("store: pages");
    s
}

fn page(kind: &str, body: &str) -> String {
    fm("P", kind, "active", &[], "") + body
}

fn project(body: &str) -> String {
    page("project", body)
}

fn milestone(s: &Sandbox, args: &[&str]) -> Run {
    s.pinax(&[&["milestone"], args].concat())
}

#[track_caller]
fn refused(s: &Sandbox, args: &[&str]) -> String {
    let before = s.tree();
    let run = milestone(s, args).code(1);
    assert_eq!(run.stdout, "", "{args:?}");
    assert_eq!(s.tree(), before, "a refused {args:?} changed the store");
    run.said().join("\n")
}

fn today(text: &str) -> String {
    text.replace("updated: 2026-12-01", "updated: 2026-12-09")
}

#[test]
fn ac264a_a_milestone_is_added_in_the_order_of_the_dates_and_said_with_its_code() {
    let held = "\n## Milestones\n\n- [ ] Somewhen\n- [x] 2027-01-10 — Begun,\n  with a crew\n- [ ] 2027-03-01 — Afloat\n  - [ ] 2027-02-20 — The keel\n\n\
                ## Decisions\n\nNone.\n";
    for (date, text, before) in [
        ("2027-01-09", "First of all", "- [x] 2027-01-10 — Begun,"),
        ("2027-01-10", "The same day", "- [ ] 2027-03-01 — Afloat"),
        ("2027-01-31", "Report sent", "- [ ] 2027-03-01 — Afloat"),
        ("2027-04-01", "Last of all", "\n## Decisions"),
    ] {
        let s = store(&[(P, project(held))]);
        let said = milestone(&s, &["add", "p", date, text]).ok().stdout;
        let now = s.read(P);
        let code = code_on(&now, text);
        assert_eq!(said, format!("added {code} of [[p]]: {date} — {text}\n"));
        let line = format!("- [ ] {date} — {text}");
        assert!(now.lines().any(|on| on == format!("{line} {code}")), "{now}");
        let want = today(&project(held)).replacen(&format!("{before}\n"), &format!("{line}\n{before}\n"), 1);
        assert_eq!(without_codes(&now), want, "{date}");
    }
}

#[test]
fn ac264a_a_milestone_is_written_after_the_last_one_and_before_what_is_no_part_of_it() {
    for (under, apart) in [
        ("", "### Notes\nWords.\n"),
        ("and more\n", "***\nWords.\n"),
        ("", "```\nA block.\n```\n"),
        ("\n  A second paragraph.\n", "\nWords.\n"),
        ("  - a note\n", "\n<!-- a comment -->\n"),
    ] {
        let held = |added: &str| {
            project(&format!("\n## Milestones\n\n- [ ] 2027-01-31 — A\n{under}{added}{apart}\n## Decisions\n"))
        };
        let s = store(&[(P, held(""))]);
        milestone(&s, &["add", "p", "2027-02-28", "B"]).ok();
        assert_eq!(without_codes(&s.read(P)), today(&held("- [ ] 2027-02-28 — B\n")), "{under}{apart}");
    }
}

#[test]
fn ac264a_a_milestone_is_written_after_the_last_one_however_far_that_one_is_set_in() {
    for (before, indent, under) in [
        ("", " ", "   and more\n"),
        ("", "   ", "     and more\n"),
        ("", "    ", ""),
        ("- Phase one\n", "  ", "    and more\n"),
        ("- Phase one\n", "    ", "      and more\n"),
    ] {
        for gap in ["", "\n"] {
            let held = |added: &str| {
                let last = format!("{before}{indent}- [ ] 2027-01-31 — A\n{under}");
                project(&format!("\n## Milestones\n{gap}{last}{added}\n## Decisions\n"))
            };
            let s = store(&[(P, held(""))]);
            milestone(&s, &["add", "p", "2027-02-28", "B"]).ok();
            let want = today(&held(&format!("{indent}- [ ] 2027-02-28 — B\n")));
            assert_eq!(without_codes(&s.read(P)), want, "{before:?} {indent:?} {gap:?}");
        }
    }
}

#[test]
fn ac264a_a_page_with_no_milestones_is_given_the_section_once() {
    let bare = "\nWords.\n";
    let decided = "\n## Current state\n\nIt floats.\n\n## Decisions\n\nNone.\n";
    for (kind, path, body) in [
        ("goal", "goals/p.md", bare),
        ("initiative", "projects/p.md", decided),
        ("project", "projects/p.md", decided),
        ("area", "areas/p.md", bare),
    ] {
        let s = store(&[(path, page(kind, body))]);
        milestone(&s, &["add", "p", "2027-03-01", "Afloat"]).ok();
        milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
        let now = without_codes(&s.read(path));
        let section = "\n## Milestones\n\n- [ ] 2027-01-31 — Report sent\n- [ ] 2027-03-01 — Afloat\n";
        assert_eq!(now.matches(section).count(), 1, "{kind}: {now}");
        assert_eq!(now.matches("## Milestones").count(), 1, "{kind}: {now}");
        let rest = now.replace(section, "");
        assert_eq!(rest.split_whitespace().collect::<Vec<_>>(), {
            let was = today(&page(kind, body));
            was.split_whitespace().map(str::to_owned).collect::<Vec<_>>()
        });
        s.pinax(&["check"]).ok();
    }
    let s = store(&[]);
    s.pinax(&["new", "goal", "aim"]).ok();
    milestone(&s, &["add", "aim", "2027-01-31", "Report sent"]).ok();
    let aim = s.read("goals/aim.md");
    let (before, after) = aim.split_once("- [ ] 2027-01-31 — Report sent ^m").expect("the milestone");
    let heading = before.rfind("\n## ").map(|at| &before[at + 1..]).unwrap_or_default();
    assert!(heading.starts_with("## Milestones\n"), "under the heading a new goal has: {aim}");
    assert!(after[4..].trim_start().starts_with("## Decisions"), "after what the section says of itself: {aim}");
}

#[test]
fn ac264a_what_is_no_milestone_is_refused_with_nothing_written() {
    let s = store(&[
        (P, project("\n## Milestones\n\n- [ ] Somewhen\n")),
        ("resources/r.md", page("resource", "\n## Milestones\n\n- [ ] 2027-01-31 — Of no work\n")),
        ("mocs/m.md", page("moc", "\nA map.\n")),
    ]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    let kinds = "has no milestones (kinds that have: goal, initiative, project, area)";
    let of_a_resource = format!("resources/r.md: a page of kind 'resource' {kinds}");
    let of_a_map = format!("mocs/m.md: a page of kind 'moc' {kinds}");
    let text = "a milestone's text is one line, and not empty";
    for (args, why) in [
        (["r", "2027-01-31", "Report sent"], of_a_resource.as_str()),
        (["m", "2027-01-31", "Report sent"], &of_a_map),
        (["p", "2027-02-30", "Report sent"], "'2027-02-30' is no date: a milestone's is an ISO YYYY-MM-DD date"),
        (["p", "2027-1-31", "Report sent"], "'2027-1-31' is no date: a milestone's is an ISO YYYY-MM-DD date"),
        (["p", "soon", "Report sent"], "'soon' is no date: a milestone's is an ISO YYYY-MM-DD date"),
        (["p", "", "Report sent"], "'' is no date: a milestone's is an ISO YYYY-MM-DD date"),
        (["p", "2027-01-31", ""], text),
        (["p", "2027-01-31", "  "], text),
        (["p", "2027-01-31", "Report\nsent"], text),
        (
            ["p", "2027-01-31", "Report sent ^mabcd"],
            "a line with this text is not read as a milestone with it: 'Report sent ^mabcd'",
        ),
    ] {
        assert_eq!(refused(&s, &[&["add"][..], &args].concat()), format!("pinax: {why}"), "{args:?}");
    }
}

#[test]
fn ac264b_a_milestone_is_reached_and_reopened_by_its_code_with_its_mark_or_without() {
    let s = store(&[(P, project("\n## Milestones\n\n- [ ] 2027-03-01 — Afloat\n"))]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    let added = s.read(P);
    let code = code_on(&added, "Report sent");
    s.write(P, &added.replace("updated: 2026-12-09", "updated: 2026-12-01"));
    let at = |verb: &str| format!("{verb} {code} of [[p]]: 2027-01-31 — Report sent\n");
    assert_eq!(milestone(&s, &["done", "p", &code]).ok().stdout, at("reached"));
    let reached = s.read(P);
    assert_eq!(reached, added.replace("- [ ] 2027-01-31", "- [x] 2027-01-31"), "ticked, and updated today");
    let old = reached.replace("updated: 2026-12-09", "updated: 2026-12-01");
    s.write(P, &old);
    let again = milestone(&s, &["done", "p", code.trim_start_matches('^')]).ok().stdout;
    assert_eq!(again, format!("{code} is reached already\n"));
    assert_eq!(s.read(P), old, "nothing changed, the day of its last change neither");
    assert_eq!(milestone(&s, &["reopen", "p", code.trim_start_matches('^')]).ok().stdout, at("reopened"));
    assert_eq!(s.read(P), added);
    let old = added.replace("updated: 2026-12-09", "updated: 2026-12-01");
    s.write(P, &old);
    assert_eq!(milestone(&s, &["reopen", "p", &code]).ok().stdout, format!("{code} is not reached\n"));
    assert_eq!(s.read(P), old, "nothing changed, the day of its last change neither");
}

#[test]
fn ac264b_a_milestone_reworded_and_dated_anew_is_reached_by_the_code_it_had() {
    let s = store(&[(P, project("\nWords.\n"))]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    let was = s.read(P);
    let code = code_on(&was, "Report sent");
    s.write(P, &was.replace("- [ ] 2027-01-31 — Report sent", "* [ ] 2027-02-28 — The report is out"));
    let said = milestone(&s, &["done", "p", &code]).ok().stdout;
    assert_eq!(said, format!("reached {code} of [[p]]: 2027-02-28 — The report is out\n"));
    assert!(s.read(P).contains(&format!("\n* [x] 2027-02-28 — The report is out {code}\n")), "{}", s.read(P));
    s.write(P, &was.replace("2027-01-31 — ", ""));
    assert_eq!(milestone(&s, &["done", "p", &code]).ok().stdout, format!("reached {code} of [[p]]: Report sent\n"));
}

#[test]
fn ac264b_a_code_the_page_does_not_have_is_refused_with_those_it_has() {
    let s = store(&[(P, project("\nWords.\n")), ("projects/q.md", project("\nWords.\n"))]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    milestone(&s, &["add", "p", "2027-03-01", "Afloat"]).ok();
    let had = codes_in(&s.read(P));
    assert_eq!(had.len(), 2);
    for (verb, named) in [("done", "^mzzzz"), ("reopen", "mzzzz")] {
        let said = refused(&s, &[verb, "p", named]);
        assert_eq!(said, format!("pinax: no milestone ^mzzzz in [[p]]: it has {}", had.join(", ")));
    }
    let said = refused(&s, &["done", "q", &had[0]]);
    assert_eq!(said, format!("pinax: no milestone {} in [[q]]: it has none", had[0]));
}

#[test]
fn ac264c_the_milestones_are_listed_in_the_page_s_order_and_as_a_document() {
    let s = store(&[(P, project("\n## Milestones\n\n- [ ] 2027-03-01 — Afloat\n- [X] Somewhen\n"))]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    let coded = s.read(P);
    s.write(P, &(coded + "* [ ] 2027-04-01 — Typed by hand\n"));
    let of = |words: &str| codes_in(&s.read(P).lines().filter(|l| l.contains(words)).collect::<Vec<_>>().join("\n"));
    let label = |words: &str| of(words).pop().unwrap_or_else(|| "(no code yet: a commit gives it one)".to_owned());
    let before = s.tree();
    assert_eq!(
        milestone(&s, &["list", "p"]).ok().stdout,
        format!(
            "{}  [ ] 2027-01-31 — Report sent\n{}  [ ] 2027-03-01 — Afloat\n{}  [x] Somewhen\n(no code yet: a commit \
             gives it one)  [ ] 2027-04-01 — Typed by hand\n",
            label("Report sent"),
            label("Afloat"),
            label("Somewhen")
        )
    );
    let doc = milestone(&s, &["list", "p", "--json"]).ok().json();
    let page = json!({"path": P, "stem": "p", "title": "P", "sensitive": false});
    let one = |words: &str, date: Option<&str>, reached: bool| json!({"page": page, "code": of(words).pop(), "date": date, "text": words, "reached": reached});
    assert_eq!(
        doc["milestones"],
        json!([
            one("Report sent", Some("2027-01-31"), false),
            one("Afloat", Some("2027-03-01"), false),
            one("Somewhen", None, true),
            {"page": page, "code": null, "date": "2027-04-01", "text": "Typed by hand", "reached": false},
        ])
    );
    assert_eq!((&doc["schema"], &doc["date"]), (&json!("pinax.milestones/2"), &json!("2026-12-09")));
    assert_eq!(&doc["page"], &page);
    let keys: Vec<&String> = doc.as_object().expect("a document").keys().collect();
    assert_eq!(keys.len(), 6, "the head, the page and its milestones: {keys:?}");
    assert!(doc["store"].is_object() && doc["generated_at"].is_string(), "{doc}");
    assert_eq!(s.tree(), before, "a list writes nothing");
}

#[test]
fn ac264b_the_code_of_a_milestone_of_several_lines_stands_on_its_first_and_what_is_under_it_stays() {
    let wrapped = "\n## Milestones\n\n- [ ] 2027-01-31 — Report sent,\n  signed by all\n\n  And read.\n- [ ] 2027-03-01 — Afloat\n";
    let s = store(&[(P, project(wrapped))]);
    milestone(&s, &["add", "p", "2027-02-01", "Between"]).ok();
    let now = s.read(P);
    let code = code_on(&now, "Report sent");
    assert!(
        now.contains(&format!("- [ ] 2027-01-31 — Report sent, {code}\n  signed by all\n\n  And read.\n")),
        "{now}"
    );
    milestone(&s, &["done", "p", &code]).ok();
    let ticked = now.replace("- [ ] 2027-01-31", "- [x] 2027-01-31");
    assert_eq!(s.read(P), ticked, "the tick alone");
}

#[test]
fn ac264c_the_document_matches_its_golden() {
    let s = store(&[(
        P,
        project(
            "\n## Milestones\n\n- [x] 2027-01-31 — Report sent ^maaaa\n- [ ] Somewhen ^mbbbb\n- [ ] 2027-03-01 — Afloat\n",
        ),
    )]);
    s.write(".pinax-version", "24\n");
    let at = s.store().canonicalize().expect("the store").display().to_string();
    let doc = milestone(&s, &["list", "p", "--json"]).ok().stdout;
    golden("milestones", &doc.replace(&at, "<store>").replace("2026-12-09T09:00:00+00:00", "<generated_at>"));
}

#[test]
fn ac264c_a_locked_store_refuses_the_commands_and_gives_a_document_with_nothing_in_it() {
    let s = Sandbox::new();
    s.locked_store();
    let doc = milestone(&s, &["list", "p", "--json"]).ok().json();
    assert_eq!((&doc["page"], &doc["milestones"]), (&Value::Null, &json!([])));
    assert_eq!(doc["store"]["state"], "locked");
    for args in [
        &["list", "p"][..],
        &["add", "p", "2027-01-31", "Report sent"],
        &["done", "p", "mabcd"],
        &["reopen", "p", "mabcd"],
    ] {
        assert_eq!(
            refused(&s, args),
            "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)"
        );
    }
}

#[test]
fn ac264c_a_page_with_no_milestone_says_so() {
    let s = store(&[(P, project("\n- [ ] 2027-03-01 — Under no such heading\n"))]);
    assert_eq!(milestone(&s, &["list", "p"]).ok().stdout, "no milestones\n");
    assert_eq!(milestone(&s, &["list", "p", "--json"]).ok().json()["milestones"], json!([]));
}

#[test]
fn ac264d_what_the_commands_wrote_a_commit_leaves_as_it_is() {
    let held = "\n## Milestones\n\n- [ ] 2027-03-01 — Afloat\n- [ ] 2027-03-01 — Afloat\n";
    let s = committed(&[(P, project(held))]);
    for (nth, args) in
        [["add", "p", "2027-01-31", "Report sent"], ["add", "p", "2027-01-31", "Report sent"]].into_iter().enumerate()
    {
        milestone(&s, &args).ok();
        let written = s.read(P);
        s.pinax(&["commit", P]).ok();
        assert_eq!(s.read(P), written, "{nth}");
    }
    let codes = codes_in(&s.read(P));
    let one_each: std::collections::BTreeSet<&String> = codes.iter().collect();
    assert_eq!((codes.len(), one_each.len()), (4, 4), "each has its own: {codes:?}");
    for verb in ["done", "reopen"] {
        milestone(&s, &[verb, "p", &codes[1]]).ok();
        let written = s.read(P);
        s.pinax(&["commit", P]).ok();
        assert_eq!(s.read(P), written, "{verb}");
    }
}

#[test]
fn ac264d_of_a_milestone_and_its_copy_the_command_takes_the_one_a_commit_lets_keep_the_code() {
    let s = committed(&[(P, project("\nWords.\n"))]);
    milestone(&s, &["add", "p", "2027-01-31", "Report sent"]).ok();
    s.pinax(&["commit", P]).ok();
    let was = s.read(P);
    let line = was.lines().find(|line| line.contains("Report sent")).expect("the milestone");
    let code = code_of(line).expect("its code");
    s.write(P, &was.replace(line, &format!("- [ ] 2027-01-30 — A copy {code}\n{line}")));
    let said = milestone(&s, &["done", "p", code]).ok().stdout;
    assert_eq!(said, format!("reached {code} of [[p]]: 2027-01-31 — Report sent\n"));
    let written = s.read(P);
    assert!(written.contains(&format!("- [x] 2027-01-31 — Report sent {code}\n")), "{written}");
    assert!(written.contains("- [ ] 2027-01-30 — A copy ^m") && codes_in(&written)[0] != code, "{written}");
    s.pinax(&["commit", P]).ok();
    assert_eq!(s.read(P), written);
}

fn joined(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn ac264h_the_manual_and_a_page_of_the_site_tell_of_the_commands_and_of_the_code() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let rules = std::fs::read_dir(s.store().join(".agents/rules")).expect("the manual's topics");
    let manual: String = rules
        .map(|at| std::fs::read_to_string(at.expect("a topic").path()).expect("a topic reads"))
        .map(|text| joined(&text))
        .collect();
    let docs = checkout().join("site/src/content/docs");
    let pages: String = walkdir::WalkDir::new(docs)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|at| at.file_type().is_file() && !at.path().components().any(|part| part.as_os_str() == "reference"))
        .filter_map(|at| std::fs::read_to_string(at.path()).ok())
        .collect();
    for (at, text) in [("the manual", &manual), ("the site", &pages)] {
        for command in ["add", "done", "reopen", "list"] {
            assert!(text.contains(&format!("pinax milestone {command}")), "{at} says {command}");
        }
        assert!(text.contains(" ^m"), "{at} shows a code");
    }
    assert!(manual.contains("typed by hand"), "and that such a line is given one");
}

fn held(title: &str, status: &str, kind: &str, lines: &str) -> String {
    under_milestones(&fm(title, kind, status, &[], ""), lines)
}

fn under_milestones(page: &str, lines: &str) -> String {
    format!("{page}\n## Milestones\n\n{lines}")
}

fn of_several_pages() -> Sandbox {
    store(&[
        (
            "projects/zeta.md",
            held(
                "Zeta",
                "active",
                "project",
                "- [ ] Somewhen ^mzzz1\n- [ ] 2027-03-01 — Sailing ^mzzz2\n- [x] 2026-12-10 — Begun ^mzzz3\n\
                 - [ ] 2026-12-01 — Late already ^mzzz4\n- [ ] 2027-03-01 — Afloat ^maaa0\n",
            ),
        ),
        ("goals/alpha.md", held("Alpha", "idea", "goal", "- [ ] 2027-03-01 — Typed by hand\n- [ ] Whenever\n")),
        ("projects/sub/aaa.md", held("Triple", "planned", "initiative", "- [ ] 2027-03-01 — Midway ^mmmm1\n")),
        ("areas/port.md", held("Port", "blocked", "area", "- [ ] 2027-01-31 — Report sent ^mpppp\n")),
        (
            "areas/zebra.md",
            under_milestones(
                &fm("Pat's year", "area", "active", &["perf-review"], "subject: \"[[pat]]\"\n"),
                "- [ ] 2027-03-01 — Read by both ^mrrrr\n",
            ),
        ),
        ("projects/over.md", held("Over", "done", "project", "- [ ] 2027-01-01 — Of one done ^mover\n")),
        ("goals/dropped.md", held("Dropped", "archived", "goal", "- [ ] 2027-01-01 — Of one dropped ^mdrop\n")),
        ("archive/kept.md", held("Kept", "active", "project", "- [ ] 2027-01-01 — Of one in the archive ^mkept\n")),
        ("resources/note.md", held("Note", "active", "resource", "- [ ] 2027-01-01 — Of no work ^mnote\n")),
        ("projects/reached.md", held("Reached", "active", "project", "- [x] 2027-01-01 — All reached ^mdone\n")),
    ])
}

#[test]
fn ac273a_with_no_page_each_milestone_not_reached_is_listed_by_date_and_then_by_page() {
    let s = of_several_pages();
    let before = s.tree();
    assert_eq!(
        milestone(&s, &["list"]).ok().stdout,
        "2026-12-01  ^mzzz4  [[zeta]] — Late already\n\
         2027-01-31  ^mpppp  [[port]] — Report sent\n\
         2027-03-01  (no code yet: a commit gives it one)  [[alpha]] — Typed by hand\n\
         2027-03-01  ^mmmm1  [[projects/sub/aaa]] — Midway\n\
         2027-03-01  ^mrrrr  [[zebra]] — Read by both\n\
         2027-03-01  ^mzzz2  [[zeta]] — Sailing\n\
         2027-03-01  ^maaa0  [[zeta]] — Afloat\n\
         no date  (no code yet: a commit gives it one)  [[alpha]] — Whenever\n\
         no date  ^mzzz1  [[zeta]] — Somewhen\n"
    );
    assert_eq!(s.tree(), before, "a list writes nothing");
}

#[test]
fn ac273a_a_page_whose_name_another_has_is_named_so_that_a_command_takes_it() {
    let line = |code: &str| held("Same", "active", "project", &format!("- [ ] 2027-01-31 — Report sent {code}\n"));
    let s =
        store(&[("projects/same.md", line("^maaaa")), ("areas/same.md", line("^mbbbb").replace("project", "area"))]);
    let listed = milestone(&s, &["list"]).ok().stdout;
    assert_eq!(
        listed,
        "2027-01-31  ^mbbbb  [[areas/same]] — Report sent\n2027-01-31  ^maaaa  [[projects/same]] — Report sent\n"
    );
    milestone(&s, &["list", "areas/same"]).ok();
}

#[test]
fn ac273a_a_page_that_is_over_is_still_listed_when_it_is_named() {
    let s = of_several_pages();
    for (page, line) in [
        ("over", "^mover  [ ] 2027-01-01 — Of one done\n"),
        ("kept", "^mkept  [ ] 2027-01-01 — Of one in the archive\n"),
    ] {
        assert_eq!(milestone(&s, &["list", page]).ok().stdout, line);
    }
}

#[test]
fn ac273a_a_page_that_cannot_be_read_stops_the_list_as_it_stops_q() {
    let s = of_several_pages();
    std::fs::write(s.store().join("projects/reached.md"), b"---\ntitle: \xff\n---\n").expect("written");
    let q = s.pinax(&["q"]).code(1);
    for args in [&["list"][..], &["list", "--json"]] {
        let run = milestone(&s, args).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", q.said()), "{args:?}");
    }
}

#[test]
fn ac273a_a_store_with_no_open_milestone_says_so() {
    let s = store(&[(P, held("P", "active", "project", "- [x] 2027-01-31 — Report sent ^maaaa\n"))]);
    assert_eq!(milestone(&s, &["list"]).ok().stdout, "no open milestones\n");
    let doc = milestone(&s, &["list", "--json"]).ok().json();
    assert_eq!((&doc["page"], &doc["milestones"]), (&Value::Null, &json!([])));
}

#[test]
fn ac273b_the_document_of_every_open_milestone_names_no_page_and_each_has_its_own() {
    let s = of_several_pages();
    let doc = milestone(&s, &["list", "--json"]).ok().json();
    assert_eq!((&doc["schema"], &doc["page"]), (&json!("pinax.milestones/2"), &Value::Null));
    let on =
        |path: &str, stem: &str, title: &str| json!({"path": path, "stem": stem, "title": title, "sensitive": false});
    let (zeta, alpha) = (on("projects/zeta.md", "zeta", "Zeta"), on("goals/alpha.md", "alpha", "Alpha"));
    let of_a_review = json!({"path": "areas/zebra.md", "stem": "zebra", "title": "Pat's year", "sensitive": true});
    let one = |page: &Value, code: Option<&str>, date: Option<&str>, text: &str| json!({"page": page, "code": code, "date": date, "text": text, "reached": false});
    assert_eq!(
        doc["milestones"],
        json!([
            one(&zeta, Some("^mzzz4"), Some("2026-12-01"), "Late already"),
            one(&on("areas/port.md", "port", "Port"), Some("^mpppp"), Some("2027-01-31"), "Report sent"),
            one(&alpha, None, Some("2027-03-01"), "Typed by hand"),
            one(&on("projects/sub/aaa.md", "aaa", "Triple"), Some("^mmmm1"), Some("2027-03-01"), "Midway"),
            one(&of_a_review, Some("^mrrrr"), Some("2027-03-01"), "Read by both"),
            one(&zeta, Some("^mzzz2"), Some("2027-03-01"), "Sailing"),
            one(&zeta, Some("^maaa0"), Some("2027-03-01"), "Afloat"),
            one(&alpha, None, None, "Whenever"),
            one(&zeta, Some("^mzzz1"), None, "Somewhen"),
        ])
    );
}

#[test]
fn ac273b_a_locked_store_refuses_the_list_of_all_and_gives_a_document_with_nothing_in_it() {
    let s = Sandbox::new();
    s.locked_store();
    let doc = milestone(&s, &["list", "--json"]).ok().json();
    assert_eq!((&doc["page"], &doc["milestones"]), (&Value::Null, &json!([])));
    assert_eq!(doc["store"]["state"], "locked");
    assert_eq!(
        refused(&s, &["list"]),
        "pinax: store is locked (git-crypt): run `pinax encrypt --unlock` (needs its key file: --key-file <file>)"
    );
}

#[test]
fn ac273c_the_manual_the_skill_and_the_site_start_from_the_list_of_all() {
    let s = Sandbox::new();
    s.initialised_store().ok();
    let of_the_checkout = |at: &str| std::fs::read_to_string(checkout().join(at)).expect("it reads");
    for (at, text) in [
        ("the manual's core", s.read("AGENTS.md")),
        ("the manual's goals", s.read(".agents/rules/goals.md")),
        ("the skill", of_the_checkout("skills/pinax/SKILL.md")),
    ] {
        let text = joined(&text).to_lowercase();
        let around = text.match_indices("pinax milestone list").map(|(from, _)| {
            let before: String = text[..from].chars().rev().take(120).collect();
            let after: String = text[from..].chars().take(120).collect();
            before.chars().rev().collect::<String>() + &after
        });
        let mut around =
            around.filter(|near| ["start", "reached", "late", "next"].iter().all(|said| near.contains(said)));
        assert!(around.next().is_some(), "{at} says to start there when asked what is reached, late or next");
    }
    let page = of_the_checkout("site/src/content/docs/guides/plan-the-quarter.mdx");
    assert!(page.lines().any(|line| line == "$ pinax milestone list"), "the page on milestones shows it");
}
