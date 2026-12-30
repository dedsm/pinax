use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::PathBuf;

use pinax_spec::{
    Run, Running, SEARCH_DATABASE, Sandbox, evidence_page, fm, golden, meeting_page, path_of_meeting, review_page,
};
use serde_json::{Value, json};

const SAYS: &str = "The pilots wait for credentials.";

const HOW_TO_READ: &str = "Excerpts only: open whole the first ten of Current and the first five of Records before you answer, and search once \
                       more in other words.";

const UNUSABLE: &str = "pinax: the search's database, .git/pinax/find-v1.db: ";

const ASKED: [&str; 3] = ["find", "pilots", "credentials"];

fn sandbox() -> Sandbox {
    let s = Sandbox::new();
    s.hooked_store();
    s
}

fn page(title: &str, kind: &str, status: &str, says: &str) -> String {
    format!("{}\n{says}\n", fm(title, kind, status, &[], ""))
}

fn find(s: &Sandbox, args: &[&str]) -> Run {
    s.pinax(&[&["find"], args].concat())
}

fn found(s: &Sandbox, args: &[&str]) -> String {
    find(s, args).ok().stdout
}

fn named(said: &str) -> Vec<&str> {
    let heads = said.lines().filter_map(|line| line.strip_prefix("[["));
    heads.filter_map(|rest| rest.split_once("]]")).map(|(name, _)| name).collect()
}

fn group<'s>(said: &'s str, name: &str) -> Vec<&'s str> {
    let mut groups = said.split("\n\n").filter_map(|part| part.split_once('\n'));
    groups.find(|(head, _)| *head == name).map(|(_, pages)| named(pages)).unwrap_or_default()
}

fn passages(said: &str) -> Vec<(usize, &str)> {
    let lines = said.lines().filter_map(|line| line.strip_prefix("  ")?.split_once(": "));
    lines.filter_map(|(at, text)| Some((at.parse().ok()?, text))).collect()
}

fn database(s: &Sandbox) -> PathBuf {
    s.store().join(SEARCH_DATABASE)
}

#[track_caller]
fn as_if_made_anew(s: &Sandbox, args: &[&str]) -> String {
    let kept = found(s, args);
    fs::remove_file(database(s)).expect("the database is there");
    assert_eq!(found(s, args), kept, "a database made anew answers the same");
    kept
}

#[test]
fn ac207a_the_live_page_is_first_then_the_planned_one_and_the_meeting_is_a_record() {
    let s = sandbox();
    let fields = "next: Ask the port\nsummary: The harbour tells each berth\n";
    let tracker =
        "## Tracker\n\n<!-- One line each. -->\n- [the board](https://boards.example/BOAT-1)\n- #port, on the chat";
    let feed = format!("{}\n{SAYS}\n\n{tracker}\n", fm("Berth feed", "project", "active", &[], fields));
    s.write("projects/zz-feed.md", &feed);
    let plan = format!("{}\n{SAYS}\n\n{tracker}\n", fm("Cranes", "project", "planned", &[], "next: Buy one\n"));
    s.write("projects/aa-cranes.md", &plan);
    s.series("n-0000a1", "Harbour call", &["pat-doe"]);
    let meeting = meeting_page("n-0000a1", "2026-01-08");
    s.write(
        &path_of_meeting("n-0000a1", "2026-01-08"),
        &meeting.replace("## Notes\n", &format!("## Notes\n\n{SAYS}\n")),
    );
    let run = s.pinax(&ASKED).ok();
    assert!(run.said().is_empty(), "{}", run.stderr);
    insta::assert_snapshot!(run.stdout, @r"
    Excerpts only: open whole the first ten of Current and the first five of Records before you answer, and search once more in other words.

    Current
    [[zz-feed]] Berth feed · active · updated 2026-12-01
      15: The pilots wait for credentials.
      next: Ask the port
      check: [the board](https://boards.example/BOAT-1), #port, on the chat
    [[aa-cranes]] Cranes · planned · updated 2026-12-01
      13: The pilots wait for credentials.

    Records
    [[resources/n-0000a1/2026-01-08-n-0000a1]] Sync — 2026-01-08 · done · updated 2026-01-08
      18: The pilots wait for credentials.
    ");
    assert_eq!(find(&s, &["pilots", "credentials"]).ok().stdout, run.stdout, "the same store gives the same bytes");
}

#[test]
fn ac207a_the_page_that_speaks_most_of_the_words_is_first_in_its_group_whatever_its_status() {
    let s = sandbox();
    s.write("projects/one.md", &page("One", "project", "active", "The tide is high."));
    s.write("projects/two.md", &page("Two", "project", "active", "The tide turns at the lighthouse."));
    s.write("resources/three.md", &page("Three", "resource", "active", "Tide.\n\nLighthouse.\n\nA ferry."));
    s.write("projects/old-one.md", &page("Old one", "project", "done", "The ferry."));
    s.write("projects/old-two.md", &page("Old two", "project", "done", "The ferry and the lighthouse."));
    let said = found(&s, &["tide lighthouse", "ferry"]);
    assert_eq!(group(&said, "Current"), ["three", "two", "one"], "{said}");
    assert_eq!(group(&said, "Records"), ["old-two", "old-one"], "{said}");
    let sentence = found(&s, &["what is it that the ferry does with the tide and the lighthouse?"]);
    assert_eq!(group(&sentence, "Current"), ["three", "two", "one"], "the small words of a sentence weigh nothing");
}

#[test]
fn ac207a_a_long_page_with_all_the_words_is_before_a_short_one_with_fewer_and_a_live_one_before_another_with_as_many() {
    let s = sandbox();
    let goes_on = "The harbour keeps a list of what each crane lifted that day.\n\n".repeat(60);
    let long = format!("{goes_on}The tide is high.\n\n{goes_on}The lighthouse is lit.\n\n{goes_on}");
    s.write("resources/long.md", &page("Long", "resource", "active", &long));
    s.write("projects/short.md", &page("Short", "project", "active", "The tide."));
    for n in 0..20 {
        s.write(&format!("resources/other-{n}.md"), &page("Other", "resource", "active", "Nothing of it."));
    }
    let said = found(&s, &["tide", "lighthouse"]);
    assert_eq!(group(&said, "Current"), ["long", "short"], "{said}");
    s.write("projects/z-live.md", &page("Live", "project", "active", &long));
    s.write("resources/both.md", &page("Both", "resource", "active", "The tide, the lighthouse."));
    let said = found(&s, &["tide", "lighthouse"]);
    assert_eq!(group(&said, "Current"), ["z-live", "both", "long", "short"], "{said}");
}

#[test]
fn ac207a_a_word_asked_in_several_of_its_forms_is_one_word() {
    let s = sandbox();
    s.write("projects/one.md", &page("One", "project", "active", "The pilot."));
    s.write("resources/two.md", &page("Two", "resource", "active", "The port has its credentials."));
    let said = found(&s, &["pilot pilots piloting", "Pilót", "port", "credentials"]);
    assert_eq!(group(&said, "Current"), ["two", "one"], "{said}");
}

#[test]
fn ac207a_a_live_goal_initiative_project_or_area_is_before_a_page_of_another_kind_or_status() {
    for (kind, status) in [
        ("goal", "active"),
        ("initiative", "blocked"),
        ("project", "blocked"),
        ("area", "active"),
        ("project", "active"),
    ] {
        let s = sandbox();
        s.write("projects/zz-live.md", &page("The live one", kind, status, &format!("{SAYS} And more words beside.")));
        for (at, (kind, status)) in
            [("resource", "active"), ("moc", "active"), ("project", "idea"), ("goal", "planned")].iter().enumerate()
        {
            s.write(&format!("resources/a{at}.md"), &page("Other", kind, status, SAYS));
        }
        let said = found(&s, &ASKED[1..]);
        assert_eq!(group(&said, "Current")[0], "zz-live", "{kind} {status}: {said}");
        assert_eq!(group(&said, "Current").len(), 5, "whatever the kind and status: {said}");
        assert!(!said.contains("\nRecords\n"), "a group with nothing in it is left out: {said}");
    }
}

#[test]
fn ac207a_what_is_finished_dropped_archived_or_dated_is_a_record() {
    let s = sandbox();
    s.write("projects/done.md", &page("P", "project", "done", SAYS));
    s.write("goals/dropped.md", &page("G", "goal", "archived", SAYS));
    s.write("archive/put-away.md", &page("A", "project", "active", SAYS));
    for tag in ["event", "digest"] {
        let text = format!("{}\n{SAYS}\n", fm("R", "resource", "active", &[tag], ""));
        s.write(&format!("resources/{tag}.md"), &text);
    }
    let said = found(&s, &ASKED[1..]);
    assert!(said.starts_with(&format!("{HOW_TO_READ}\n\nRecords\n")), "a group with nothing in it is left out: {said}");
    let mut records = group(&said, "Records");
    records.sort_unstable();
    assert_eq!(records, ["digest", "done", "dropped", "event", "put-away"], "{said}");
}

#[test]
fn ac207a_each_group_has_ten_pages_at_most_or_as_many_as_limit_says() {
    let s = sandbox();
    for n in 10..22 {
        s.write(&format!("projects/live-{n}.md"), &page("L", "project", "active", SAYS));
        s.write(&format!("projects/past-{n}.md"), &page("D", "project", "done", SAYS));
    }
    for (args, most) in [(&[][..], 10), (&["--limit", "3"], 3), (&["--limit", "50"], 12)] {
        let said = found(&s, &[&ASKED[1..], args].concat());
        let first = |name: &str| (10..10 + most).map(|n| format!("{name}-{n}")).collect::<Vec<_>>();
        assert_eq!(group(&said, "Current"), first("live"), "{args:?}");
        assert_eq!(group(&said, "Records"), first("past"), "{args:?}");
    }
    for bad in ["0", "-1", "many"] {
        find(&s, &["pilots", "--limit", bad]).code(2);
    }
}

#[test]
fn ac207a_a_page_shows_the_three_passages_nearest_to_the_words_each_with_its_line_and_cut() {
    let s = sandbox();
    let long = format!("The pilots and their credentials {}end", "wait on and on, ".repeat(30));
    let body = format!(
        "Pilots.\n\n- the credentials of one\n- nothing of note\n\n{long}\n\n```\ncredentials --of pilots\n```\n\n\
         | who | what |\n|---|---|\n| pilots | no credentials |\n\n<!-- pilots, credentials, pilots -->\n"
    );
    s.write("projects/feed.md", &page("Feed", "project", "active", &body));
    let text = s.read("projects/feed.md");
    let said = found(&s, &ASKED[1..]);
    let shown = passages(&said);
    assert_eq!(shown.len(), 3, "{said}");
    for (line, passage) in &shown {
        let words = passage.trim_end_matches('…').trim_end();
        let written = text.lines().nth(line - 1).expect("a line of the page");
        let first: String = words.chars().take(20).collect();
        assert!(written.contains(first.trim_start_matches("| ").trim()), "{line}: {passage:?} in {written:?}");
        assert!(words.to_lowercase().contains("pilots") && words.contains("credentials"), "{passage}");
        assert!(passage.chars().count() <= 240, "{} letters", passage.chars().count());
    }
    let cut: Vec<_> = shown.iter().filter(|(_, passage)| passage.ends_with('…')).collect();
    assert_eq!(cut.len(), 1, "the long one alone is cut: {said}");
    assert!(cut[0].1.chars().count() > 230, "at 240 letters: {}", cut[0].1);
}

#[test]
fn ac207a_the_words_deep_in_a_long_paragraph_are_shown_with_the_line_they_stand_on() {
    let s = sandbox();
    let filler = "Nothing of this is asked for, and it goes on for a while.\n".repeat(12);
    s.write("projects/feed.md", &page("Feed", "project", "active", &format!("{filler}{SAYS}\n{filler}")));
    let text = s.read("projects/feed.md");
    let said = found(&s, &ASKED[1..]);
    let (line, passage) = passages(&said)[0];
    assert!(passage.contains(SAYS), "{said}");
    let at = text.lines().position(|line| line == SAYS).expect("it is written") + 1;
    assert!(line <= at && at - line < 5, "line {line} for {at}");
}

#[test]
fn ac207a_only_a_page_that_is_active_or_blocked_has_its_next_step_and_its_sources() {
    let s = sandbox();
    for status in ["active", "blocked", "planned", "done"] {
        let fields = format!("next: Move {status}\n");
        let text = format!("{}\n{SAYS}\n\n## Tracker\n\n- BOAT-{status}\n", fm("P", "project", status, &[], &fields));
        s.write(&format!("projects/{status}.md"), &text);
    }
    s.write("projects/bare.md", &page("P", "project", "active", &format!("{SAYS}\n\n## Tracker\n\n<!-- none -->")));
    let resource = fm("P", "resource", "active", &[], "next: Move a resource\n");
    s.write("resources/kept.md", &format!("{resource}\n{SAYS}\n\n## Tracker\n\n- BOAT-resource\n"));
    let said = found(&s, &ASKED[1..]);
    let lines = |start: &str| {
        let mut lines: Vec<&str> = said.lines().filter(|line| line.starts_with(start)).collect();
        lines.sort_unstable();
        lines
    };
    assert_eq!(lines("  next: "), ["  next: Move a resource", "  next: Move active", "  next: Move blocked"], "{said}");
    assert_eq!(
        lines("  check:"),
        ["  check: BOAT-active", "  check: BOAT-blocked", "  check: BOAT-resource"],
        "{said}"
    );
}

#[test]
fn ac207a_nothing_found_is_said_and_no_words_is_a_usage_error() {
    let s = sandbox();
    s.write("projects/feed.md", &page("Feed", "project", "active", SAYS));
    let run = find(&s, &["submarine"]).ok();
    assert_eq!((run.stdout.as_str(), run.said()), ("nothing found\n", vec![]));
    for none in [&[][..], &[""], &["  ", "?!"], &["--changed", "feed"]] {
        let run = find(&s, none).code(2);
        assert_eq!(run.stdout, "", "{none:?}");
        assert!(!run.said().is_empty(), "{none:?}: it says why");
    }
}

#[test]
fn ac207a_a_word_is_found_in_its_other_forms_whatever_its_case_and_accents() {
    let s = sandbox();
    s.write("projects/feed.md", &page("Feed", "project", "active", "REMOVING the café's cranes, a follow-up."));
    for asked in ["removed", "Removes", "cafe", "CAFÉ", "cafe\u{301}", "crane", "following", "submarines or cranes"] {
        assert_eq!(named(&found(&s, &[asked])), ["feed"], "{asked}");
    }
    assert_eq!(
        found(&s, &["\"cranes\" AND NOT (cafe*) - :"]).lines().nth(2),
        Some("Current"),
        "no language of queries"
    );
}

#[test]
fn ac207a_the_title_the_summary_and_the_body_of_each_page_are_searched_and_no_other_file() {
    let s = sandbox();
    s.write("projects/title.md", &page("Pilots", "project", "active", "x"));
    s.write("projects/summary.md", &fm("S", "project", "active", &[], "summary: Where pilots sleep\n"));
    s.write("projects/body.md", &page("B", "project", "active", "The pilots."));
    s.write("mocs/now.md", &page("Now", "moc", "active", "The pilots."));
    s.write("projects/next.md", &fm("N", "project", "active", &[], "next: Ask the pilots\n"));
    s.write("projects/comment.md", &page("C", "project", "active", "<!-- The pilots. -->"));
    for file in
        ["raw/2026-01-01-note.md", "log.md", "log-archive/2025.md", "AGENTS.md", ".agents/rules/a.md", "tmp/a.md"]
    {
        s.write(file, &page("Pilots", "resource", "active", "The pilots."));
    }
    for generated in ["index.md", "mocs/people.md", "mocs/orgs.md", "mocs/meetings.md"] {
        s.write(generated, &page("Pilots", "moc", "active", "The pilots."));
    }
    let said = found(&s, &["pilots"]);
    let mut pages = named(&said);
    pages.sort_unstable();
    assert_eq!(pages, ["body", "now", "summary", "title"], "{said}");
    assert!(said.contains("\n  9: Where pilots sleep\n"), "the summary, with the line it is on: {said}");
}

fn harbour() -> Sandbox {
    let s = sandbox();
    let feed = fm("Feed", "project", "active", &[], "parent: \"[[harbour]]\"\n");
    s.write("projects/feed.md", &format!("{feed}\nSee [[lights]] and [[gone]].\n\n{SAYS}\n"));
    s.write("areas/harbour.md", &page("Harbour", "area", "active", "All of it."));
    s.write("resources/lights.md", &page("Lights", "resource", "active", "Green."));
    s.write("projects/gone.md", &page("Gone", "project", "done", "Over."));
    s.write("projects/child.md", &fm("Child", "project", "planned", &[], "parent: \"[[feed]]\"\n"));
    s.write("projects/linking.md", &page("Linking", "project", "active", "After [[projects/feed|the feed]]."));
    s.write("projects/past.md", &page("Past", "project", "done", &format!("{SAYS} [[feed]]")));
    s.write("projects/apart.md", &page("Apart", "project", "active", SAYS));
    s.write("projects/both.md", &page("Both", "project", "active", "Pilots of [[feed]]."));
    s.write("projects/neither.md", &page("Neither", "project", "active", "Nothing."));
    s
}

fn why(said: &str) -> Vec<(&str, &str)> {
    let heads = said.lines().filter(|line| line.starts_with("[["));
    heads.map(|line| (named(line)[0], line.rsplit(" · ").next().expect("why"))).collect()
}

#[test]
fn ac207b_what_a_change_may_have_left_out_of_date_is_what_the_words_find_then_what_is_linked_then_the_parent() {
    let s = harbour();
    let said = found(&s, &["--changed", "feed", "pilots", "credentials"]);
    let want = [
        ("apart", "found"),
        ("both", "found"),
        ("child", "linked"),
        ("linking", "linked"),
        ("lights", "linked"),
        ("harbour", "parent"),
    ];
    assert_eq!(why(&said), want, "{said}");
    let want_without_the_parent = &want[..5];
    assert!(said.starts_with("[[apart]] Apart · active · updated 2026-12-01 · found\n  13: "), "{said}");
    let one = found(&s, &["--changed", "projects/feed.md", "--limit", "1", "pilots", "credentials"]);
    let want = [
        ("apart", "found"),
        ("both", "linked"),
        ("child", "linked"),
        ("linking", "linked"),
        ("lights", "linked"),
        ("harbour", "parent"),
    ];
    assert_eq!(why(&one), want, "the limit is of those found alone: {one}");
    s.write("areas/harbour.md", &page("Harbour", "area", "archived", "All of it."));
    let over = found(&s, &["--changed", "feed", "pilots", "credentials"]);
    assert_eq!(why(&over), want_without_the_parent, "a parent that is over is a record: {over}");
    s.write("areas/harbour.md", &page("Harbour", "area", "active", "All of it."));
    let none = found(&s, &["--changed", "feed", "submarine"]);
    assert_eq!(why(&none).len(), 5, "what is linked is there though the words find nothing: {none}");
    assert_eq!(found(&s, &["--changed", "neither", "submarine"]), "nothing found\n");
}

#[test]
fn ac207b_twenty_pages_are_found_when_no_limit_is_given() {
    let s = harbour();
    for n in 10..40 {
        s.write(&format!("projects/more-{n}.md"), &page("M", "project", "active", SAYS));
    }
    let said = found(&s, &["--changed", "feed", "pilots", "credentials"]);
    assert_eq!(why(&said).iter().filter(|(_, why)| *why == "found").count(), 20, "{said}");
    assert_eq!(why(&said).last(), Some(&("harbour", "parent")));
}

#[test]
fn ac207b_a_page_that_is_none_is_refused_as_links_to_refuses_it() {
    let s = harbour();
    s.write("areas/twin.md", &page("T", "area", "active", "x"));
    s.write("goals/twin.md", &page("T", "goal", "active", "x"));
    for named in ["nope", "twin", "projects"] {
        let links = s.pinax(&["links", "--to", named]).code(1);
        let run = find(&s, &["--changed", named, "pilots"]).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", links.said()), "{named}");
    }
}

#[test]
fn ac207c_pages_of_evidence_and_reviews_about_a_person_are_counted_and_never_named() {
    let s = sandbox();
    s.person("pat-doe");
    s.write("projects/feed.md", &page("Feed", "project", "active", SAYS));
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &[&format!("- 2026-01-02 — {SAYS} [[feed]]")]));
    let said = found(&s, &ASKED[1..]);
    assert_eq!(named(&said), ["feed"]);
    assert_eq!(said.lines().last(), Some("left out: 1 review or evidence page about a person"), "{said}");
    s.write("resources/n-0000r1.md", &review_page("2026-01-10", "done", Some("pat-doe"), "2026-01-01", SAYS));
    s.write("resources/own.md", &evidence_page(None, &[&format!("- 2026-01-02 — {SAYS}")]));
    let said = found(&s, &ASKED[1..]);
    assert_eq!(group(&said, "Current"), ["feed", "own"], "your own is yours to see: {said}");
    assert_eq!(said.lines().last(), Some("left out: 2 review or evidence pages about a person"), "{said}");
    assert!(!said.contains("n-0000") && !said.contains("pat-doe"), "{said}");

    let said = found(&s, &["--changed", "feed", "submarine"]);
    assert_eq!(said, "nothing found\nleft out: 1 review or evidence page about a person\n", "it links to the page");
    assert_eq!(found(&s, &["submarine"]), "nothing found\n", "none is counted that would not be there");
    let doc = find(&s, &[&ASKED[1..], &["--json"]].concat()).ok();
    assert_eq!(doc.json()["left_out"], 2);
    assert!(!doc.stdout.contains("n-0000"), "{}", doc.stdout);
}

#[test]
fn ac207c_a_page_left_out_takes_no_other_s_place() {
    let s = sandbox();
    s.person("pat-doe");
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &[&format!("- {SAYS} Cranes.")]));
    for n in 1..4 {
        s.write(&format!("projects/p{n}.md"), &page("P", "project", "active", SAYS));
    }
    let said = found(&s, &["pilots", "credentials", "cranes", "--limit", "2"]);
    assert_eq!(named(&said), ["p1", "p2"], "{said}");
    assert!(said.ends_with("\nleft out: 1 review or evidence page about a person\n"), "{said}");
}

#[test]
fn ac207c_a_page_that_would_not_have_been_listed_is_not_counted() {
    let s = sandbox();
    s.person("pat-doe");
    s.write("projects/feed.md", &page("Feed", "project", "active", SAYS));
    s.write("projects/other.md", &page("Other", "project", "active", "Nothing."));
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &["- 2026-01-02 — The credentials"]));
    let all = found(&s, &ASKED[1..]);
    assert!(all.ends_with("\nleft out: 1 review or evidence page about a person\n"), "{all}");
    let first = found(&s, &["pilots", "credentials", "--limit", "1"]);
    assert!(!first.contains("left out"), "it comes after the one shown: {first}");
    let changed = found(&s, &["--changed", "other", "pilots", "credentials"]);
    assert_eq!(why(&changed), [("feed", "found")], "{changed}");
    assert_eq!(changed.lines().last(), Some("left out: 1 review or evidence page about a person"), "{changed}");
}

#[test]
fn ac207d_the_document_is_the_same_view_in_a_contract_of_its_own() {
    let s = harbour();
    let run = find(&s, &["pilots", "credentials", "--json"]).ok();
    let doc = run.json();
    assert_eq!(doc["schema"], "pinax.find/1");
    assert_eq!(
        (&doc["words"], &doc["changed"], &doc["left_out"]),
        (&json!("pilots credentials"), &Value::Null, &json!(0))
    );
    let paths = |doc: &Value, group: &str| {
        let pages = doc[group].as_array().expect("a list").iter();
        pages.map(|page| page["page"]["path"].as_str().expect("its path").to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(paths(&doc, "current"), ["projects/apart.md", "projects/feed.md", "projects/both.md"]);
    assert_eq!(paths(&doc, "records"), ["projects/past.md"]);
    let first = &doc["current"][0];
    let want = json!({"path": "projects/apart.md", "stem": "apart", "title": "Apart", "sensitive": false});
    assert_eq!(first["page"], want);
    assert_eq!(
        (&first["status"], &first["updated"], &first["why"]),
        (&json!("active"), &json!("2026-12-01"), &json!("found"))
    );
    assert_eq!(first["passages"], json!([{"line": 13, "text": SAYS}]));
    assert_eq!((&first["next"], &first["check"]), (&Value::Null, &json!([])));
    assert_eq!(find(&s, &["pilots", "credentials", "--json"]).ok().stdout, run.stdout, "the same bytes");

    let doc = find(&s, &["--changed", "feed", "pilots", "credentials", "--json"]).ok().json();
    assert_eq!(doc["changed"]["path"], "projects/feed.md");
    let whys: Vec<&str> =
        doc["current"].as_array().expect("pages").iter().filter_map(|page| page["why"].as_str()).collect();
    assert_eq!(whys, ["found", "found", "linked", "linked", "linked", "parent"]);
    assert_eq!(doc["records"], json!([]));
}

#[test]
fn ac207d_the_document_matches_its_golden() {
    let s = sandbox().at("2026-12-09T09:00:00Z");
    let feed =
        fm("Feed", "project", "active", &[], "parent: \"[[harbour]]\"\nnext: Ask the port\nsummary: Of pilots\n");
    s.write(
        "projects/feed.md",
        &format!("{feed}\n{SAYS}\n\n## Tracker\n\n- BOAT-1\n- [the board](https://boards.example/1)\n"),
    );
    s.write("areas/harbour.md", &page("Harbour", "area", "active", "All of it."));
    s.write("projects/past.md", &page("Past", "project", "done", "The pilots slept."));
    let whole = [&["pilots", "credentials", "--json"][..], &["--changed", "harbour", "pilots", "--json"]].map(|args| {
        let run = find(&s, args).ok();
        run.json();
        let store = fs::canonicalize(s.store()).expect("the store").display().to_string();
        run.stdout.replace(&store, "<store>").replace("2026-12-09T09:00:00+00:00", "<generated_at>")
    });
    golden("find", &whole.join("\n"));
}

fn encrypted() -> Sandbox {
    let s = Sandbox::new();
    s.opted_in_store();
    s.write("index.md", "# Index\n");
    s.write("projects/feed.md", &page("Feed", "project", "active", SAYS));
    s.write("projects/cranes.md", &page("Cranes", "project", "active", "The cranes are red."));
    s.commit_all("projects: 2 files");
    s
}

#[test]
fn ac207i_a_page_changed_added_moved_or_taken_away_is_found_as_it_is_now() {
    let s = encrypted();
    let ask = ["pilots", "credentials", "cranes"];
    assert_eq!(named(&as_if_made_anew(&s, &ask)), ["feed", "cranes"]);
    s.write("projects/feed.md", &page("Feed", "project", "active", "It is quiet."));
    s.write("projects/cranes.md", &page("Cranes", "project", "active", &format!("Red cranes.\n\n{SAYS}")));
    let said = as_if_made_anew(&s, &ask);
    assert_eq!(named(&said), ["cranes"], "changed by hand: {said}");
    assert_eq!(passages(&said)[0], (15, SAYS), "{said}");
    s.write("projects/late.md", &page("Late", "project", "active", SAYS));
    assert_eq!(named(&as_if_made_anew(&s, &ask)), ["cranes", "late"], "added");
    fs::rename(s.store().join("projects/late.md"), s.store().join("projects/early.md")).expect("moved by hand");
    assert_eq!(named(&as_if_made_anew(&s, &ask)), ["cranes", "early"], "moved");
    fs::remove_file(s.store().join("projects/cranes.md")).expect("taken away");
    assert_eq!(named(&as_if_made_anew(&s, &ask)), ["early"], "taken away");
}

#[test]
fn ac207i_a_page_changed_to_one_of_the_same_size_and_time_is_found_as_it_is_now() {
    let s = encrypted();
    assert_eq!(named(&found(&s, &["pilots"])), ["feed"]);
    let feed = s.store().join("projects/feed.md");
    let was = fs::metadata(&feed).expect("the page");
    s.write("projects/feed.md", &s.read("projects/feed.md").replace("pilots", "sailor"));
    let file = fs::File::options().write(true).open(&feed).expect("the page");
    file.set_modified(was.modified().expect("its time")).expect("the time put back");
    assert_eq!(fs::metadata(&feed).expect("the page").len(), was.len());
    assert_eq!(named(&found(&s, &["sailor"])), ["feed"]);
    assert_eq!(found(&s, &["pilots"]), "nothing found\n");
}

#[test]
fn ac207i_a_page_that_is_still_ciphertext_stops_the_search_as_it_stops_q() {
    let s = encrypted();
    fs::write(s.store().join("projects/feed.md"), b"\0GITCRYPT\0rest").expect("written");
    let q = s.pinax(&["q"]).code(1);
    let run = find(&s, &["cranes"]).code(1);
    assert_eq!((run.stdout.as_str(), run.said()), ("", q.said()));
}

#[test]
fn ac207i_a_database_that_is_missing_damaged_or_of_another_version_is_made_anew() {
    let s = encrypted();
    let ask = &ASKED[1..];
    let first = found(&s, ask);
    let version = |bytes: &[u8]| bytes[60..64].to_vec();
    let ours = version(&fs::read(database(&s)).expect("the database"));
    assert_ne!(ours, [0; 4], "SQLite's user version says which Pinax made it");
    let mut of_another = fs::read(database(&s)).expect("the database");
    of_another[60..64].copy_from_slice(&[9, 9, 9, 9]);
    let says = SAYS.as_bytes();
    let at: Vec<usize> = (0..of_another.len() - says.len()).filter(|&at| of_another[at..].starts_with(says)).collect();
    assert!(!at.is_empty(), "the passage is kept as it is written");
    at.iter().for_each(|&at| of_another[at..at + 9].copy_from_slice(b"No sailor"));
    for (what, bytes) in [("of another version", &of_another[..]), ("no database", b"not one"), ("empty", b"")] {
        fs::write(database(&s), bytes).expect("written");
        assert_eq!(found(&s, ask), first, "{what}");
        assert_eq!(version(&fs::read(database(&s)).expect("the database")), ours, "{what}: it is made anew");
    }
    fs::remove_dir_all(s.store().join(".git/pinax")).expect("the folder removed");
    assert_eq!(found(&s, ask), first);
    assert!(database(&s).is_file());
}

#[test]
fn ac207i_a_store_with_no_repository_has_nowhere_to_keep_the_words_and_is_refused() {
    let s = Sandbox::new();
    s.clean_store();
    s.write("projects/feed.md", &page("Feed", "project", "active", SAYS));
    let run = find(&s, &["pilots"]).code(1);
    assert!(run.stdout.is_empty() && run.stderr.contains(" is not a git repository"), "{}", run.stderr);
}

#[test]
fn ac207i_a_search_whose_database_cannot_be_used_says_why_and_never_answers_from_an_old_one() {
    let s = encrypted();
    found(&s, &["pilots"]);
    let (file, folder) = (database(&s), s.store().join(".git/pinax"));
    let may = |mode_of_file, mode_of_folder| {
        fs::set_permissions(&file, fs::Permissions::from_mode(mode_of_file)).expect("the file's mode");
        fs::set_permissions(&folder, fs::Permissions::from_mode(mode_of_folder)).expect("the folder's mode");
    };
    let stops = |says: &str| {
        let run = find(&s, &["pilots"]).code(1);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(UNUSABLE) && run.stderr.contains(says), "{}", run.stderr);
    };
    s.write("projects/gate.md", &page("Gate", "project", "active", SAYS));
    may(0o400, 0o500);
    stops("readonly");
    may(0o600, 0o700);
    let said = found(&s, &["pilots"]);
    assert_eq!(group(&said, "Current"), ["feed", "gate"], "{said}");

    let mut bytes = fs::read(&file).expect("the database");
    bytes[4096..].fill(0x5a);
    fs::write(&file, bytes).expect("damaged past its first page");
    stops("; delete it, and the next search makes it again");
    fs::remove_file(&file).expect("deleted");
    assert_eq!(found(&s, &["pilots"]), said);
}

fn made_by_another_version(s: &Sandbox) {
    found(s, &["pilots"]);
    s.search_was_kept_by_another_version();
}

fn is_no_database(s: &Sandbox) {
    found(s, &["pilots"]);
    fs::write(database(s), "not one").expect("written");
}

fn is_missing(s: &Sandbox) {
    let _ = fs::remove_file(database(s));
}

type Before = (&'static str, fn(&Sandbox));

const MADE_AGAIN: [Before; 2] = [("of another version", made_by_another_version), ("no database", is_no_database)];

const FIRST_SEARCHES: [Before; 3] = [("missing", is_missing), MADE_AGAIN[0], MADE_AGAIN[1]];

const FORMS: [&[&str]; 3] = [&[], &["--json"], &["--changed", "cranes"]];

const LATER_SEARCHES: [Before; 2] = [
    ("up to date", |s| drop(found(s, &["pilots"]))),
    ("behind a page", |s| {
        found(s, &["pilots"]);
        s.write("projects/late.md", &page("Late", "project", "active", SAYS));
    }),
];

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which tells what a run opens, is Linux's alone")]
fn ac216a_a_search_opens_its_database_before_it_reads_any_page() {
    for (what, before) in FIRST_SEARCHES.into_iter().chain(LATER_SEARCHES) {
        for more in FORMS {
            let s = encrypted();
            before(&s);
            let watched = s.opened_in_the_store(&[&ASKED[..], more].concat(), "");
            let said = watched.run.ok().stdout;
            assert!(said.contains(SAYS), "{what}, {more:?}: {said}");
            let first = |is_it: &dyn Fn(&str) -> bool| watched.in_order.iter().position(|file| is_it(file));
            let (opens, reads) = (first(&|file| file == SEARCH_DATABASE), first(&|file| file.ends_with(".md")));
            assert!(opens.is_some() && opens < reads, "{what}, {more:?}: {:?}", watched.in_order);
        }
    }
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which stops a run at what it opens, is Linux's alone")]
fn ac216b_a_search_whose_database_is_taken_away_leaves_no_words() {
    for (what, before) in FIRST_SEARCHES.into_iter().chain(LATER_SEARCHES) {
        for more in FORMS {
            let s = encrypted();
            before(&s);
            let stopped = s.stopped_as_it_opens("projects/feed.md", &[&ASKED[..], more].concat());
            for file in s.kept_for_a_search().into_keys() {
                fs::remove_file(file).expect("taken away");
            }
            let run = stopped.goes_on();
            s.keeps_no_words(&["projects/", "pilot"]);
            match run.code {
                0 => assert!(run.stdout.contains(SAYS), "{what}, {more:?}: {}", run.stdout),
                _ => {
                    assert!(run.stdout.is_empty() && run.stderr.contains(UNUSABLE), "{what}, {more:?}: {}", run.stderr)
                }
            }
        }
    }
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "strace, which stops a run at what it opens, is Linux's alone")]
fn ac216c_the_second_of_two_first_searches_waits_for_the_first_and_uses_what_it_made() {
    let (s, other) = (encrypted(), encrypted());
    let answer = found(&other, &ASKED[1..]);
    for (what, before) in FIRST_SEARCHES {
        before(&s);
        let as_it_fills_it = format!("{SEARCH_DATABASE}-journal");
        let first = s.stopped_as_it_opens(&as_it_fills_it, &ASKED);
        let made = fs::metadata(database(&s)).expect("the one it makes").ino();
        let mut second = s.start(&[], &ASKED);
        second.until("PINAX_NOW");
        for _ in 0..3 {
            assert_eq!(found(&other, &ASKED[1..]), answer, "a search as long as the second would be");
        }
        assert!(!second.is_over(), "{what}: the second waits: {:?}", second.finish());
        for run in [first.goes_on(), second.finish()] {
            assert_eq!((run.code, &run.stdout), (0, &answer), "{what}: {}", run.stderr);
        }
        assert_eq!(fs::metadata(database(&s)).expect("the one both used").ino(), made, "{what}: another was made");
    }
}

#[test]
fn ac216c_two_first_searches_at_once_both_answer() {
    let s = encrypted();
    let answer = found(&s, &ASKED[1..]);
    for (what, before) in FIRST_SEARCHES {
        for round in 0..10 {
            before(&s);
            let both = [s.start(&[], &ASKED), s.start(&[], &ASKED)];
            for run in both.map(Running::finish) {
                assert_eq!((run.code, &run.stdout), (0, &answer), "{what}, round {round}: {}", run.stderr);
            }
            let kept = s.kept_for_a_search().into_keys().collect::<Vec<_>>();
            assert_eq!(kept, [database(&s)], "{what}, round {round}");
        }
    }
}

#[test]
fn ac216c_a_search_whose_database_is_up_to_date_waits_for_nobody() {
    let s = encrypted();
    let answer = found(&s, &ASKED[1..]);
    let folder = fs::File::open(s.store().join(".git/pinax")).expect("the folder");
    folder.lock().expect("held, as a first search or the web app holds it");
    let pinax = pinax_spec::bin().display().to_string();
    let run = s.runner("timeout").run(&[&["20", &pinax][..], &ASKED].concat());
    assert_eq!((run.code, run.stdout), (0, answer), "{}", run.stderr);
}

#[test]
fn ac216d_a_database_that_cannot_be_taken_away_stops_the_search_with_its_message() {
    let s = encrypted();
    for (what, before) in MADE_AGAIN {
        before(&s);
        let folder = s.store().join(".git/pinax");
        let may = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("the folder's mode");
        may(0o500);
        let run = find(&s, &["pilots"]);
        may(0o700);
        let run = run.code(1);
        assert_eq!(run.stdout, "", "{what}");
        assert!(run.stderr.contains(UNUSABLE) && run.stderr.contains("Permission denied"), "{what}: {}", run.stderr);
        assert_eq!(named(&found(&s, &["pilots"])), ["feed"], "{what}: once it can be, it is made again");
    }
}

#[test]
fn ac207j_the_database_is_this_computer_s_alone() {
    let s = encrypted();
    let remote = s.bare_remote();
    s.install_hooks();
    found(&s, &ASKED[1..]);
    let mode = fs::metadata(database(&s)).expect("the database").permissions().mode();
    assert_eq!(mode & 0o077, 0, "nobody else on the computer reads it");
    let beside: Vec<_> = fs::read_dir(s.store().join(".git/pinax")).expect("the folder").collect();
    let beside: Vec<_> = beside.into_iter().map(|file| file.expect("a file").file_name()).collect();
    let words = beside.iter().filter(|name| name.to_string_lossy().starts_with("find")).count();
    assert_eq!(words, 1, "no other file has the words: {beside:?}");
    assert_eq!(s.git(&["status", "--porcelain", "--untracked-files=all"]).ok().stdout, "");
    s.write("projects/feed.md", &page("Feed", "project", "active", "It is quiet."));
    s.pinax(&["commit", "--same-facts", "projects/feed.md"]).ok();
    for dir in [s.store(), remote] {
        let held = s.git_in(&dir, &["rev-list", "--objects", "--all"]).ok().stdout;
        assert!(held.contains("projects/feed.md") && !held.contains("find-v1"), "{held}");
    }
}

#[test]
fn ac211d_how_to_read_what_is_found_is_said_once_before_the_groups_and_nowhere_else() {
    let s = harbour();
    for args in [&ASKED[1..], &["pilots", "--limit", "1"], &["past"]] {
        let said = found(&s, args);
        assert!(!named(&said).is_empty(), "{said}");
        assert!(said.starts_with(&format!("{HOW_TO_READ}\n\n")), "{args:?}: {said}");
        assert_eq!(said.matches(HOW_TO_READ).count(), 1, "{args:?}: {said}");
    }
    for args in [&["submarine"][..], &["--changed", "feed", "pilots"], &["--changed", "neither", "submarine"]] {
        assert!(!found(&s, args).contains("Excerpts"), "{args:?}");
    }
    assert!(!found(&s, &["pilots", "--json"]).contains("Excerpts"));
    s.person("pat-doe");
    s.write("resources/n-0000e1.md", &evidence_page(Some("pat-doe"), &["- 2026-01-02 — A submarine"]));
    let none = found(&s, &["submarine"]);
    assert_eq!(none, "nothing found\nleft out: 1 review or evidence page about a person\n");
}

#[test]
fn ac261c_the_words_of_a_task_are_in_no_search() {
    let s = encrypted();
    let asked = ["notary"];
    let before = found(&s, &asked);
    s.pinax(&["task", "add", "Ring the notary", "--note", "The notary waits."]).ok();
    assert_eq!(s.committed_tasks().len(), 1);
    assert_eq!(as_if_made_anew(&s, &asked), before);
}
