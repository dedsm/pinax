use std::fs;

use pinax_spec::news::{self, store as store_with_news};
use pinax_spec::{CRYPT_HEADER, Run, Sandbox, fm, golden};
use serde_json::{Value, json};

const NOW: &str = "2026-12-09T09:30:00Z";

const LATER: &str = "2026-12-10T14:05:00Z";

const OFF: &str = "pinax: reports are off: a person turns them on with pinax report --on";

const CONFIG: &str = "pinax.toml";

const ALPHABET: &str = "0123456789abcdefghjkmnpqrstvwxyz";

fn store(wanted: Option<bool>) -> Sandbox {
    let s = Sandbox::new().at(NOW);
    s.committed_store();
    s.wants_reports(wanted);
    s
}

fn report(s: &Sandbox, args: &[&str]) -> Run {
    s.pinax(&[&["report"], args].concat())
}

#[track_caller]
fn wrote(s: &Sandbox, args: &[&str]) -> String {
    let said = report(s, args).ok().stdout;
    let rest = said.strip_prefix("reported ").unwrap_or_else(|| panic!("no report: {said}"));
    let (id, text) = rest.split_once(": ").unwrap_or_else(|| panic!("an id, then the text: {said}"));
    assert_eq!(text, format!("{}\n", args[1]), "{said}");
    assert!(id.len() == 4 && id.chars().all(|c| ALPHABET.contains(c)), "four letters or digits: {id}");
    id.to_owned()
}

fn git(s: &Sandbox, args: &[&str]) -> String {
    s.git(args).ok().stdout
}

fn head(s: &Sandbox) -> String {
    git(s, &["rev-parse", "HEAD"])
}

fn commits(s: &Sandbox) -> usize {
    git(s, &["rev-list", "--count", "HEAD"]).trim().parse().expect("a count")
}

#[track_caller]
fn was_committed_alone(s: &Sandbox, message: &str, file: &str, by: impl FnOnce()) {
    let before = commits(s);
    by();
    assert_eq!(commits(s), before + 1, "one commit");
    assert_eq!(git(s, &["log", "-1", "--format=%B"]).trim_end(), message);
    assert_eq!(git(s, &["show", "--format=", "--name-only", "HEAD"]), format!("{file}\n"));
}

type Stands = (String, String, std::collections::BTreeMap<String, Vec<u8>>);

fn stands(s: &Sandbox) -> Stands {
    (head(s), git(s, &["status", "--porcelain", "--untracked-files=all"]), s.tree())
}

fn setting(s: &Sandbox) -> (Value, Value) {
    let data = s.pinax(&["config", "--json"]).ok().json();
    let keys = data["keys"].as_array().expect("the keys");
    let row = keys.iter().find(|row| row["key"] == "reports.wanted");
    let row = row.unwrap_or_else(|| panic!("no reports.wanted: {data}"));
    (row["value"].clone(), row["source"].clone())
}

#[test]
fn ac275a_reports_are_off_when_nobody_said_and_on_or_off_is_kept_in_a_commit_of_that_file_alone() {
    let s = store(None);
    assert_eq!(setting(&s), (json!(false), json!("default")));
    for (flag, says, value) in [("--off", "reports are off", false), ("--on", "reports are on", true)] {
        let before = s.read(CONFIG);
        was_committed_alone(&s, "store: 1 file", CONFIG, || {
            assert_eq!(report(&s, &[flag]).ok().stdout, format!("{says}\n"));
        });
        assert_eq!(setting(&s), (json!(value), json!(CONFIG)), "{flag}");
        let after = s.read(CONFIG);
        let lines = |text: &str| -> Vec<String> {
            text.lines().filter(|line| !line.starts_with("wanted = ")).map(str::to_owned).collect()
        };
        match before.contains("\nwanted = ") {
            true => assert_eq!(lines(&after), lines(&before), "{flag}"),
            false => assert_eq!(after, format!("{before}\n[reports]\nwanted = {value}\n"), "{flag}"),
        }
        let settled = stands(&s);
        assert_eq!(report(&s, &[flag]).ok().stdout, format!("{says} already\n"));
        assert_eq!(stands(&s), settled, "{flag}: nothing written, nothing committed");
        assert_eq!(settled.1, "", "{flag}");
    }
    report(&s, &["--on", "--off"]).code(2);
}

#[test]
fn ac275a_every_other_byte_of_the_file_is_kept_however_it_says_the_setting() {
    let s = store(None);
    for held in [
        "# mine\n[reports]\n# why\nwanted   =  false   # not yet\n\n[quiet]\nfocus = 9\n",
        "[quiet]\r\nfocus = 9\r\n\r\n[reports]\r\nwanted = false\r\n",
        "reports.wanted = false # dotted\n[quiet]\nfocus = 9\n",
        "reports = { wanted = false } # inline\n",
        "[reports]\nwanted = false",
    ] {
        s.write(CONFIG, held);
        s.git(&["add", CONFIG]).set_up();
        s.commit_past_hooks("store: 1 file");
        report(&s, &["--on"]).ok();
        assert_eq!(s.read(CONFIG), held.replace("false", "true"));
        assert_eq!(setting(&s).0, json!(true), "{held}");
    }
    for (held, before, after) in [
        ("", "", ""),
        ("[quiet]\nfocus = 9", "[quiet]\nfocus = 9\n\n", ""),
        ("[reports]\n# wanted = false\n[quiet]\nfocus = 9\n", "", "# wanted = false\n[quiet]\nfocus = 9\n"),
        ("[quiet]\nfocus = 9\n\n[reports]", "[quiet]\nfocus = 9\n\n", ""),
    ] {
        s.write(CONFIG, held);
        s.git(&["add", CONFIG]).set_up();
        s.commit_past_hooks("store: 1 file");
        report(&s, &["--on"]).ok();
        assert_eq!(s.read(CONFIG), format!("{before}[reports]\nwanted = true\n{after}"));
        assert_eq!(setting(&s).0, json!(true), "{held}");
    }
}

#[test]
fn ac275a_what_else_is_changed_or_staged_is_left_as_it_was() {
    let s = store(Some(false));
    let committed = s.read(CONFIG);
    s.write(CONFIG, &format!("{committed}\n[quiet]\nfocus = 9\n"));
    s.write("projects/theirs.md", &fm("Theirs", "project", "active", &[], ""));
    s.git(&["add", "projects/theirs.md"]).set_up();
    was_committed_alone(&s, "store: 1 file", CONFIG, || drop(report(&s, &["--on"]).ok()));
    let on = |text: &str| text.replace("\nwanted = false\n", "\nwanted = true\n");
    assert_eq!(s.read(CONFIG), on(&format!("{committed}\n[quiet]\nfocus = 9\n")));
    assert_eq!(git(&s, &["show", "--textconv", "HEAD:pinax.toml"]), on(&committed), "not what is still being edited");
    assert_eq!(git(&s, &["status", "--porcelain"]), " M pinax.toml\nA  projects/theirs.md\n");
}

#[test]
fn ac275a_a_file_that_is_no_toml_is_refused_and_a_store_with_none_is_given_one() {
    let s = store(None);
    s.write(CONFIG, "[quiet\n");
    s.git(&["add", CONFIG]).set_up();
    s.commit_past_hooks("store: 1 file");
    let before = stands(&s);
    let said = report(&s, &["--on"]).code(1);
    assert!(said.stdout.is_empty() && said.said()[0].starts_with("pinax: pinax.toml:1:7: "), "{}", said.stderr);
    assert_eq!(stands(&s), before);
    s.git(&["rm", "-q", CONFIG]).set_up();
    s.commit_past_hooks("store: 1 file");
    was_committed_alone(&s, "store: 1 file", CONFIG, || drop(report(&s, &["--on"]).ok()));
    assert_eq!(s.read(CONFIG), "[reports]\nwanted = true\n");
}

#[test]
fn ac275a_a_store_with_no_settings_file_is_given_one_only_when_its_commit_passes_the_gate() {
    let s = store(None);
    let extra = "parent: \"[[nowhere]]\"\n";
    s.write("projects/broken.md", &fm("Broken", "project", "active", &[], extra));
    s.git(&["add", "projects/broken.md"]).set_up();
    s.commit_past_hooks("projects: 1 file");
    let there = report(&s, &["--on"]).code(1);
    fs::remove_file(s.store().join(CONFIG)).expect("setting up the test: a file taken away and not committed");
    let gone = report(&s, &["--on"]).code(1);
    assert!(gone.said()[0].starts_with("pinax: pinax.toml: cannot be read"), "{}", gone.stderr);
    s.git(&["rm", "-q", CONFIG]).set_up();
    s.commit_past_hooks("store: 1 file");
    let before = stands(&s);
    let missing = report(&s, &["--on"]).code(1);
    assert!(missing.stderr.contains("projects/broken.md"), "{}", missing.stderr);
    assert_eq!((missing.stdout, missing.stderr), (there.stdout, there.stderr), "checked as with one there");
    assert_eq!(stands(&s), before);
    assert!(!s.store().join(CONFIG).exists());
}

#[test]
fn ac275a_ac275b_another_mistake_in_the_settings_is_named_and_not_taken_for_off() {
    let s = store(None);
    s.write(CONFIG, "[reports]\nwanted = true\n\n[quiet]\nfocus = -1\n");
    s.git(&["add", CONFIG]).set_up();
    s.commit_past_hooks("store: 1 file");
    let before = stands(&s);
    for args in [&["fault", "It hung"][..], &["--on"], &["--off"]] {
        let run = report(&s, args).code(1);
        assert!(run.said()[0].starts_with("pinax: pinax.toml: quiet.focus: "), "{args:?}: {}", run.stderr);
        assert_eq!(run.stdout, "", "{args:?}");
    }
    assert_eq!(stands(&s), before);
    assert_eq!(report(&s, &[]).ok().stdout, "no reports\n");
    assert_eq!(report(&s, &["--json"]).ok().json()["wanted"], Value::Null);
}

#[test]
fn ac275b_a_lock_is_refused_while_a_report_is_not_committed_and_would_stay_readable() {
    let s = store(Some(true));
    s.write("reports/0000.toml", "at = 2026-12-09T09:30:00+00:00\nkind = \"wish\"\ntext = \"By hand\"\n");
    let said = s.pinax(&["encrypt", "--lock"]).code(1);
    let why = "pinax: reports/0000.toml is not committed, and a lock would leave it readable: commit it \
               (`pinax commit reports/0000.toml`) or take it away first";
    assert_eq!(said.said(), [why]);
    report(&s, &["done", "0000"]).ok();
    s.pinax(&["encrypt", "--lock"]).ok();
}

#[test]
fn ac275b_a_report_is_kept_in_an_encrypted_file_of_its_own_with_the_moment_and_what_it_was_given() {
    let s = store(Some(true));
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    s.write("projects/theirs.md", &fm("Theirs", "project", "active", &[], ""));
    s.git(&["add", "projects/theirs.md"]).set_up();
    let whole = ["--used", "pinax mv", "--instead", "moved it by hand", "--page", "atlas"];
    let given: [(&str, &str, &[&str], &str); 3] = [
        (
            "fault",
            "The move lost a link",
            &whole,
            "used = \"pinax mv\"\ninstead = \"moved it by hand\"\npage = \"atlas\"\n",
        ),
        ("wish", "--dry-run of a move", &[], ""),
        ("around", "Read the file itself", &["--page", "projects/atlas.md"], "page = \"atlas\"\n"),
    ];
    let mut ids = Vec::new();
    for (kind, text, options, holds) in given {
        let before = commits(&s);
        let id = wrote(&s, &[&[kind, text], options].concat());
        let file = format!("reports/{id}.toml");
        assert_eq!(commits(&s), before + 1, "one commit");
        assert_eq!(git(&s, &["log", "-1", "--format=%B"]).trim_end(), "reports: 1 file");
        assert_eq!(git(&s, &["show", "--format=", "--name-only", "HEAD"]), format!("{file}\n"));
        let kept = format!("at = 2026-12-09T09:30:00+00:00\nkind = \"{kind}\"\ntext = \"{text}\"\n{holds}");
        assert_eq!(s.read(&file), kept, "{kind}");
        assert!(s.git_bytes(&["cat-file", "blob", &format!("HEAD:{file}")]).starts_with(CRYPT_HEADER), "encrypted");
        assert!(!ids.contains(&id), "{id} twice");
        ids.push(id);
    }
    assert_eq!(git(&s, &["status", "--porcelain"]), "A  projects/theirs.md\n?? projects/atlas.md\n");
}

#[test]
fn ac275b_the_id_comes_from_the_moment_and_the_ids_there_are_and_never_from_the_text() {
    let (s, other) = (store(Some(true)), store(Some(true)));
    let first = wrote(&s, &["fault", "The first"]);
    assert_eq!(wrote(&other, &["wish", "Another text, of another kind", "--used", "pinax find"]), first);
    let second = wrote(&s, &["fault", "The second"]);
    assert_ne!(second, first, "the same moment, with one there");
    assert_eq!(wrote(&other, &["around", "Something else"]), second);
    let (s, other) = (s.at(LATER), other.at("2026-12-10T14:05:01Z"));
    assert_ne!(wrote(&s, &["fault", "The third"]), wrote(&other, &["fault", "The third"]), "another moment");
}

#[test]
fn ac275b_a_report_is_sent_with_the_store_as_every_commit_of_pinax_is() {
    let s = store(Some(true));
    s.bare_remote();
    wrote(&s, &["fault", "It hung"]);
    assert_eq!(s.remote_head(), head(&s).trim());
}

#[test]
fn ac275b_no_report_is_written_while_they_are_off_or_of_no_line_or_of_several() {
    for wanted in [None, Some(false)] {
        let s = store(wanted);
        let before = stands(&s);
        for kind in ["fault", "wish", "around"] {
            let run = report(&s, &[kind, "It hung"]).code(1);
            assert_eq!((run.stdout.as_str(), run.said()), ("", vec![OFF]), "{wanted:?}");
        }
        assert_eq!(stands(&s), before, "{wanted:?}");
    }
    let s = store(Some(true));
    let before = stands(&s);
    for text in ["", "  ", "one\ntwo", "one\rtwo", "one\n"] {
        let run = report(&s, &["fault", text]).code(1);
        let said = "pinax: a report's text is one line, and not empty";
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![said]), "{text:?}");
        for option in ["--used", "--instead"] {
            let run = report(&s, &["fault", "It hung", option, text]).code(1);
            assert_eq!(run.said(), [format!("pinax: {option} is one line, and not empty")], "{text:?}");
        }
    }
    for args in
        [&["oops", "It hung"][..], &["fault"], &["--used", "pinax mv"], &["done"], &["--on", "fault", "It hung"]]
    {
        assert_eq!(report(&s, args).code(2).stdout, "", "{args:?}");
    }
    let run = report(&s, &["fault", "It hung", "--page", "nowhere"]).code(1);
    assert_eq!(run.said(), s.pinax(&["set", "nowhere", "next", "x"]).code(1).said(), "as any command says it");
    assert_eq!(stands(&s), before);
}

#[test]
fn ac275b_a_locked_store_is_refused_as_every_writer_refuses_it() {
    let s = Sandbox::new().at(NOW);
    s.locked_store();
    let refused = s.pinax(&["capture", "a note"]).code(1).stderr;
    for args in [&["fault", "It hung"][..], &["done", "0000"], &["--on"], &["--off"]] {
        assert_eq!(report(&s, args).code(1).stderr, refused, "{args:?}");
    }
    assert_eq!(report(&s, &[]).code(1).stderr, s.pinax(&["task", "list"]).code(1).stderr);
    let doc = report(&s, &["--json"]).ok().json();
    assert_eq!((&doc["store"]["state"], &doc["wanted"], &doc["reports"]), (&json!("locked"), &Value::Null, &json!([])));
}

#[test]
fn ac275c_the_reports_are_listed_the_newest_first_whether_they_are_wanted_or_not() {
    let s = store(Some(true));
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    s.write("areas/atlas.md", &fm("Atlas", "area", "active", &[], ""));
    assert_eq!(report(&s, &[]).ok().stdout, "no reports\n");
    let first = wrote(&s, &["fault", "The move lost a link", "--used", "pinax mv", "--page", "projects/atlas"]);
    let s = s.at(LATER);
    let second = wrote(&s, &["wish", "A dry run of a move", "--instead", "read the code"]);
    let s = s.at("2026-12-10T14:05:30Z");
    let third = wrote(&s, &["around", "Read the file"]);
    let listed = format!(
        "{third}  2026-12-10 14:05  around  Read the file\n\
         {second}  2026-12-10 14:05  wish  A dry run of a move\n  instead: read the code\n\
         {first}  2026-12-09 09:30  fault  The move lost a link\n  used: pinax mv\n  page: [[projects/atlas]]\n"
    );
    assert_eq!(report(&s, &[]).ok().stdout, listed);
    let entry = |id: &str, at: &str, kind: &str, text: &str, [used, instead, page]: [Option<&str>; 3]| json!({"id": id, "at": at, "kind": kind, "text": text, "used": used, "instead": instead, "page": page});
    let reports = json!([
        entry(&third, "2026-12-10T14:05:30+00:00", "around", "Read the file", [None; 3]),
        entry(&second, "2026-12-10T14:05:00+00:00", "wish", "A dry run of a move", [None, Some("read the code"), None]),
        entry(
            &first,
            "2026-12-09T09:30:00+00:00",
            "fault",
            "The move lost a link",
            [Some("pinax mv"), None, Some("projects/atlas")]
        ),
    ]);
    for wanted in [Some(true), Some(false), None] {
        s.wants_reports(wanted);
        assert_eq!(report(&s, &[]).ok().stdout, listed, "{wanted:?}");
        let doc = report(&s, &["--json"]).ok().json();
        assert_eq!(
            (&doc["schema"], &doc["wanted"], &doc["reports"]),
            (&json!("pinax.reports/1"), &json!(wanted), &reports)
        );
        assert_eq!((&doc["date"], &doc["store"]["state"]), (&json!("2026-12-10"), &json!("unlocked")));
    }
}

#[test]
fn ac275b_ac275c_what_is_said_with_quotes_backslashes_and_other_letters_is_kept_and_listed_as_it_was() {
    let s = store(Some(true));
    let (text, used, instead) = (r#"mv says "no page" for 'C:\x' → déjà \n"#, r#"pinax mv "a""#, "tab\there # ]");
    let id = wrote(&s, &["fault", text, "--used", used, "--instead", instead]);
    let listed = format!("{id}  2026-12-09 09:30  fault  {text}\n  used: {used}\n  instead: {instead}\n");
    assert_eq!(report(&s, &[]).ok().stdout, listed);
    let held = &report(&s, &["--json"]).ok().json()["reports"][0];
    assert_eq!((&held["text"], &held["used"], &held["instead"]), (&json!(text), &json!(used), &json!(instead)));
}

#[test]
fn ac275c_the_document_matches_its_golden() {
    let s = store(Some(true));
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    wrote(&s, &["fault", "The move lost a link → é", "--used", "pinax mv", "--instead", "by hand", "--page", "atlas"]);
    let s = s.at(LATER);
    wrote(&s, &["wish", "A dry run of a move"]);
    let run = report(&s, &["--json"]).ok();
    run.json();
    let store = fs::canonicalize(s.store()).expect("the store exists").to_str().expect("UTF-8").to_owned();
    golden("reports", &run.stdout.replace(&store, "<store>"));
}

#[test]
fn ac275b_ac275c_the_moment_is_local_with_its_offset_and_the_newest_is_the_one_written_last_wherever_it_was() {
    let s = store(Some(true)).in_zone("<+0530>-5:30");
    let first = wrote(&s, &["fault", "In the east"]);
    assert!(s.read(&format!("reports/{first}.toml")).starts_with("at = 2026-12-09T15:00:00+05:30\n"));
    let s = s.at("2026-12-09T11:30:00Z").in_zone("<-05>5");
    let second = wrote(&s, &["fault", "In the west"]);
    let listed =
        format!("{second}  2026-12-09 06:30  fault  In the west\n{first}  2026-12-09 15:00  fault  In the east\n");
    assert_eq!(report(&s, &[]).ok().stdout, listed, "the hour it was where it was written");
    let doc = report(&s, &["--json"]).ok().json();
    let at = |n: usize| doc["reports"][n]["at"].as_str().expect("a moment").to_owned();
    assert_eq!((at(0), at(1)), ("2026-12-09T06:30:00-05:00".to_owned(), "2026-12-09T15:00:00+05:30".to_owned()));
}

#[test]
fn ac275c_one_that_is_done_with_is_taken_away_in_a_commit_of_its_own_and_one_that_is_not_there_is_said() {
    let s = store(Some(true));
    let (first, second) = (wrote(&s, &["fault", "It hung"]), wrote(&s, &["wish", "A flag"]));
    s.wants_reports(Some(false));
    was_committed_alone(&s, "reports: 1 file", &format!("reports/{first}.toml"), || {
        assert_eq!(report(&s, &["done", &first]).ok().stdout, format!("done {first}\n"));
    });
    assert!(!s.store().join(format!("reports/{first}.toml")).exists());
    let before = stands(&s);
    for id in [first.as_str(), "zzzz", "../pinax", ""] {
        let run = report(&s, &["done", id]).code(1);
        assert_eq!((run.stdout.as_str(), run.said()), ("", vec![format!("pinax: no report {id}").as_str()]));
    }
    assert_eq!(stands(&s), before);
    let forged = "at = 2026-12-09T09:30:00+00:00\nkind = \"wish\"\ntext = \"a\\nbbbb  2026-12-09 09:30  fault  b\"\n";
    for text in ["text = 3\n", forged] {
        s.write(&format!("reports/{second}.toml"), text);
        let run = report(&s, &[]).code(1);
        assert!(run.said()[0].starts_with(&format!("pinax: reports/{second}.toml: ")), "{}", run.stderr);
    }
    report(&s, &["done", &second]).ok();
    assert_eq!(report(&s, &[]).ok().stdout, "no reports\n");
    assert_eq!(git(&s, &["status", "--porcelain"]), "");
}

#[test]
fn ac275c_a_report_is_no_page_and_nothing_that_reads_the_pages_has_it() {
    let s = store(Some(true));
    s.write("projects/atlas.md", &fm("Atlas", "project", "active", &[], ""));
    s.pinax(&["reindex"]).set_up();
    s.git(&["add", "projects/atlas.md", "index.md"]).set_up();
    s.commit_past_hooks("projects: 1 file");
    let asked: [&[&str]; 12] = [
        &["q"],
        &["q", "--json"],
        &["find", "quicksand"],
        &["find", "quicksand", "--json"],
        &["check"],
        &["check", "--strict"],
        &["links", "--to", "atlas"],
        &["reindex", "--check"],
        &["activity"],
        &["day", "--json"],
        &["health", "--json"],
        &["review", "--json"],
    ];
    let answers =
        || asked.map(|args| (args, s.pinax(args))).map(|(args, run)| (args, run.code, run.stdout, run.stderr));
    let before = answers();
    wrote(&s, &["fault", "The quicksand", "--used", "quicksand", "--page", "atlas"]);
    for (now, was) in answers().into_iter().zip(before) {
        assert_eq!(now, was);
    }
    let again = s.pinax(&["sync"]).ok().stdout;
    assert_eq!(again, "mechanical phase: nothing to do\nstore already stamped v24\n");
}

#[test]
fn ac275c_a_report_is_in_no_news_of_the_app() {
    let s = store_with_news();
    s.write(CONFIG, "[reports]\nwanted = true\n");
    news::committed(&s, NOW);
    let web = s.serve(&[]);
    let mut app = web.asked_by(&s);
    let before = app.news_and_when();
    wrote(&s, &["fault", "The harbour chart is lost", "--page", "harbour"]);
    s.write("reports/0000.toml", "at = 2026-12-09T09:30:00+00:00\nkind = \"wish\"\ntext = \"By hand\"\n");
    assert_eq!(app.news_and_when(), before);
}
