use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};

use pinax_spec::inbox::is_there;
use pinax_spec::site::{
    BASE, BY_HAND, CONNECT, FIRST_STORE, FOR_AN_AGENT, LOOK_AFTER, ONE_TO_ONE, QUARTER, REFERENCE, SECOND, SHORTCUTS,
    SITE, WAITING, blocks, codes, followed, is_all_committed, page, pages, planted, sandbox, site_check,
    text_for_an_agent, under, yaml_edited, yaml_read,
};
use pinax_spec::typed::{LOCKED_KEY, TAKEN};
use pinax_spec::work_changed::is_a_program;
use pinax_spec::{APP, RESOURCES, Sandbox, bin, checkout};
use serde_json::{Value, json};

const COMMANDS: &str = "reference/commands.md";

const PLAIN_FILES: &str = "explanation/why-plain-files.md";

const NOT_RUN: &str = "```sh unrun=\"";

fn commands_of(part: &str) -> Vec<(String, Option<String>)> {
    let mut reason = None;
    let mut commands = Vec::new();
    for line in part.lines() {
        if line.starts_with("```") {
            let named = line.strip_prefix(NOT_RUN);
            reason = named.map(|named| named.strip_suffix('"').expect("a reason, and its commands").to_owned());
        } else if let Some(command) = line.strip_prefix("$ ") {
            commands.push((command.to_owned(), None));
        } else if reason.is_some() {
            commands.push((line.to_owned(), reason.clone()));
        }
    }
    commands
}

fn not_run(page: &str) -> Vec<(String, String)> {
    commands_of(page).into_iter().filter_map(|(command, reason)| Some((command, reason?))).collect()
}

#[test]
fn ac185c_a_command_that_is_not_run_says_why_and_is_listed() {
    let (code, said) = site_check("site", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    let marked: Vec<_> = pages()
        .into_iter()
        .flat_map(|name| not_run(&page(&name)).into_iter().map(move |one| (name.clone(), one)))
        .collect();
    assert!(marked.iter().any(|(name, (command, _))| name == FIRST_STORE && command == "pinax web"), "{marked:?}");
    for (name, (command, reason)) in &marked {
        let listed = |line: &str| [name, command, reason].iter().all(|part| line.contains(part.as_str()));
        assert!(!reason.trim().is_empty() && said.lines().any(listed), "{name}: {command}: {reason}\n{said}");
    }
    let faults = [
        (FIRST_STORE, "pinax day --one", "```sh\nCOMMAND\n```\n"),
        (ONE_TO_ONE, "pinax day --two", "```bash\nCOMMAND\n```\n"),
        (PLAIN_FILES, "pinax day --three", "```sh unrun=\"\"\nCOMMAND\n```\n"),
        ("index.mdx", "pinax day --four", "```console frame=\"none\"\n$ COMMAND\n```\n"),
        (FIRST_STORE, "pinax day --five", "```\n$ COMMAND\n```\n"),
        (ONE_TO_ONE, "pinax day --six", "1. A step\n\n   ```console\n   $ COMMAND\n   ```\n"),
        (FIRST_STORE, "pinax day --seven", "```console\n$ COMMAND\n...\n```\n"),
        (ONE_TO_ONE, "pinax day --eight", "```console\n$ pinax day\nCOMMAND — [..]\n```\n"),
        (FIRST_STORE, "pinax day --nine", "> ```sh\n> COMMAND\n> ```\n"),
        ("index.mdx", "pinax day --ten", "````\n```console\n$ COMMAND\n```\n````\n"),
        (ONE_TO_ONE, "pinax day --eleven", "Then run `COMMAND`.\n"),
        ("index.mdx", "pinax day --twelve", "Run: **`COMMAND`**.\n"),
        (PLAIN_FILES, "pinax day --thirteen", "Run the command [`COMMAND`](/pinax/reference/commands/).\n"),
        (FIRST_STORE, "pinax day --unclosed", "```console\n$ COMMAND\n"),
    ];
    let s = sandbox();
    let root = planted(&s, |root| {
        for (name, command, planted_as) in faults {
            let file = root.join("site/src/content/docs").join(name);
            let text = fs::read_to_string(&file).expect("a page");
            fs::write(&file, format!("{text}\n{}", planted_as.replace("COMMAND", command))).expect("a command planted");
        }
    });
    let (code, said) = site_check("site", &[], &root);
    assert_eq!(code, Some(1), "{said}");
    for (name, command, planted_as) in faults {
        let is_named = |line: &str| line.contains(name) && line.contains(command);
        assert!(said.lines().any(is_named), "{planted_as}: {command}: {said}");
    }
}

fn lists(part: &str, flag: &str) -> bool {
    let options = part.lines().filter(|line| line.starts_with("* `-"));
    options.flat_map(|line| line.split('`')).any(|code| code.split(' ').next() == Some(flag))
}

fn row<'p>(page: &'p str, name: &str) -> Vec<&'p str> {
    let row = page.lines().find(|line| line.starts_with(&format!("| `{name}` |")));
    let row = row.unwrap_or_else(|| panic!("expected a row for {name}"));
    row.trim_matches('|').split(" | ").map(str::trim).collect()
}

#[test]
fn ac185d_the_reference_has_every_command_field_and_setting_and_a_stale_page_is_refused() {
    let (code, said) = site_check("site-reference", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    let s = sandbox();
    let flags = |args: &[&str]| -> Vec<String> {
        let help = s.pinax(&[args, &["--help"]].concat()).ok().stdout;
        let options = help.lines().map(str::trim).filter(|line| line.starts_with('-'));
        let named = options.map(|line| line.split("  ").next().expect("a flag").to_owned());
        let each = named.flat_map(|named| named.split(", ").map(str::to_owned).collect::<Vec<_>>());
        let flags = each.map(|flag| flag.split([' ', '[']).next().expect("a flag").to_owned());
        flags.filter(|flag| flag != "--help" && flag != "-h").collect()
    };
    let commands_of = |args: &[&str]| -> Vec<String> {
        let help = s.pinax(&[args, &["--help"]].concat()).ok().stdout;
        let Some((_, listed)) = help.split_once("\nCommands:\n") else { return Vec::new() };
        let listed = listed.lines().take_while(|line| !line.is_empty());
        let names =
            listed.filter_map(|line| line.strip_prefix("  ")?.split(' ').next().filter(|name| !name.is_empty()));
        names.filter(|name| *name != "help").map(str::to_owned).collect()
    };
    let reference = page(COMMANDS);
    let commands = commands_of(&[]);
    assert!(commands.len() > 30, "{commands:?}");
    for command in &commands {
        let part = under(&reference, &format!("`pinax {command}`"));
        let mut own = part.split("\n### ");
        let its_own = own.next().expect("the command's own part");
        for flag in flags(&[command]) {
            assert!(lists(its_own, &flag), "{command}: {flag}");
        }
        let nested: Vec<&str> = own.collect();
        let under = commands_of(&[command]);
        assert_eq!(nested.len(), under.len(), "{command}: {under:?}");
        for (part, under) in nested.iter().zip(under) {
            assert!(part.starts_with(&format!("`pinax {command} {under}`\n")), "{command} {under}");
            for flag in flags(&[command, &under]) {
                assert!(lists(part, &flag), "{command} {under}: {flag}");
            }
        }
    }
    s.committed_store();
    let settings = s.pinax(&["config", "--json"]).ok().json();
    let settings = settings["keys"].as_array().expect("the settings").clone();
    let page_of_settings = page("reference/settings.md");
    assert!(settings.len() > 20);
    for setting in &settings {
        let key = setting["key"].as_str().expect("a key");
        let default = match &setting["default"] {
            Value::Null => "(unset)".to_owned(),
            Value::Array(items) => {
                let items: Vec<String> = items.iter().map(ToString::to_string).collect();
                format!("[{}]", items.join(", "))
            }
            other => other.to_string(),
        };
        let row = row(&page_of_settings, key);
        assert_eq!((row.len(), row[1]), (3, format!("`{default}`").as_str()), "{key}: {row:?}");
    }
    let manual = |file: &str| fs::read_to_string(s.store().join(file)).expect("the store's manual");
    let of_agents = manual("AGENTS.md");
    let block = of_agents.split("```yaml\n---\n").nth(1).and_then(|block| block.split("\n---\n").next());
    let core = block.expect("the fields every page may have").lines().filter_map(|line| line.split_once(':'));
    let core =
        core.filter(|(name, _)| name.chars().all(|c| c.is_ascii_alphanumeric())).map(|(name, _)| name.to_owned());
    let schema = manual(".agents/rules/schema.md");
    let rows = schema.split("| Field |").nth(1).expect("the table of fields").lines().skip(2);
    let rows =
        rows.take_while(|line| line.starts_with("| `")).filter_map(|line| line.split('`').nth(1).map(str::to_owned));
    let fields: Vec<String> = core.chain(rows).collect();
    assert!(fields.len() > 28 && fields.contains(&"sha256".to_owned()), "{fields:?}");
    let page_of_fields = page("reference/fields.md");
    for field in &fields {
        let row = row(&page_of_fields, field);
        assert!(row.len() == 4 && row.iter().all(|cell| !cell.is_empty()), "the field {field}: {row:?}");
    }

    for name in pages().iter().filter(|name| name.starts_with(REFERENCE)) {
        let s = sandbox();
        let root = planted(&s, |root| {
            let file = root.join("site/src/content/docs").join(name);
            let text = fs::read_to_string(&file).expect("a page of the reference");
            fs::write(&file, text + "\nWritten by hand.\n").expect("a stale page");
        });
        let (code, said) = site_check("site-reference", &[], &root);
        assert_eq!(code, Some(1), "{name}: {said}");
        assert!(said.contains(name) && said.contains("scripts/dev conform site-reference --write"), "{name}: {said}");
        assert_eq!(site_check("site-reference", &["--write"], &root).0, Some(0));
        assert_eq!(site_check("site-reference", &[], &root), (Some(0), String::new()), "{name} is made again");
    }
}

fn waiting(group: &str) -> BTreeMap<String, String> {
    let list = yaml_read(WAITING);
    let named = list[group].as_object().expect("a name and why, each").iter();
    named.map(|(name, why)| (name.clone(), why.as_str().expect("why").to_owned())).collect()
}

fn names_a_story(why: &str) -> bool {
    why.split("ST").skip(1).any(|rest| rest.starts_with(|next: char| next.is_ascii_digit()))
}

#[test]
fn ac186d_ac191d_nothing_waits_for_its_page_and_capture_and_the_commands_of_tasks_have_theirs() {
    let (commands, screens) = (waiting("commands"), waiting("screens"));
    let waits: Vec<_> = commands.iter().chain(&screens).filter(|(_, why)| names_a_story(why)).collect();
    assert_eq!(waits, [], "each has a page, or says why it needs none");
    assert!(names_a_story("ST191") && !names_a_story("for agents"));
    let has_a_page = |name: &&String| *name == "pinax capture" || name.starts_with("pinax task");
    assert_eq!(commands.keys().filter(has_a_page).collect::<Vec<_>>(), Vec::<&String>::new());
}

#[test]
fn ac191a_the_quarter_is_planned_by_the_guide_s_commands() {
    let s = followed(QUARTER);
    is_all_committed(&s);
    let goals = s.pinax(&["q", "--kind", "goal", "--json"]).ok().json();
    let of = |status: &str| goals.as_array().expect("the goals").iter().filter(|goal| goal["status"] == status).count();
    assert!(of("active") >= 2, "the goals of the quarter: {goals}");
    let mut active = goals.as_array().expect("the goals").iter().filter(|goal| goal["status"] == "active");
    assert!(active.all(|goal| goal["due"].as_str() >= Some("2027-03-31")), "each to its new day: {goals}");
    assert_eq!(of("idea"), 0, "each idea is judged: {goals}");
    let ideas = page(QUARTER);
    let idea = ideas.lines().find_map(|line| line.strip_prefix("idea ")).expect("an idea that waited is shown");
    let slug = idea.split_whitespace().next().expect("its name");
    assert!(s.read(&format!("goals/{slug}.md")).contains("status: active"), "and one is begun: {slug}");
    assert!(s.tree().keys().any(|path| path.starts_with("archive/") && path.ends_with(".md")), "one is put away");
    let settings = s.pinax(&["config", "--json"]).ok().json();
    let limit = settings["keys"].as_array().expect("the settings").iter().find(|one| one["key"] == "limits.focus.max");
    assert_ne!(limit.expect("the limit of focus")["value"], json!(0), "how much may be in focus is said");
}

fn of_the_checkout(path: &str) -> String {
    fs::read_to_string(checkout().join(path)).expect("a file of the checkout")
}

#[test]
fn ac191a_an_agent_is_connected_by_what_pinax_has_for_it() {
    let guide = page(CONNECT);
    let (flake, module) = (of_the_checkout("flake.nix"), of_the_checkout("nix/module.nix"));
    for (named, declared, said) in [
        ("inputs.pinax.homeManagerModules.default", "homeManagerModules.default", &flake),
        ("programs.pinax.enable = true", "options.programs.pinax", &module),
    ] {
        assert!(guide.contains(named), "{named}: with Home Manager");
        assert!(said.contains(declared), "{declared}");
    }
    assert!(!guide.lines().any(|line| line.starts_with("curl ")), "nothing is brought by hand");
}

#[test]
fn ac195h_the_pages_connect_an_agent_with_pinax_setup_and_ask_nobody_to_edit_their_settings() {
    for (name, text) in
        [(CONNECT, page(CONNECT)), (FIRST_STORE, page(FIRST_STORE)), ("README.md", of_the_checkout("README.md"))]
    {
        assert!(
            text.lines().any(|line| line.trim_start_matches("$ ").starts_with("pinax setup")),
            "{name}: as a command"
        );
        assert!(!text.contains("settings.json") && !text.contains("claudeCode.sessionStart"), "{name}");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(text.contains("again after") || text.contains("again when"), "{name}: it is run again after an update");
    }
}

#[test]
fn ac191a_the_folders_an_agent_tracks_are_said_by_the_guide_s_commands() {
    let s = followed(CONNECT);
    is_all_committed(&s);
    let all = s.pinax(&["where", "--all"]).ok().stdout;
    let starts = |word: &str| all.lines().any(|line| line.starts_with(word));
    assert!(starts("tracked") && starts("ignored") && starts("snoozed"), "each of the three: {all}");
}

#[test]
fn ac191a_a_page_is_found_changed_finished_and_put_away_by_the_guide_s_commands() {
    let s = followed(BY_HAND);
    is_all_committed(&s);
    let gate = s.read("archive/gate.md");
    assert!(gate.contains("status: done") && s.read("log.md").contains("[[gate]]"), "{gate}");
    for command in ["q", "set", "unset", "tag", "done", "mv", "log", "review"] {
        assert!(page(BY_HAND).contains(&format!("\n$ pinax {command}")), "{command}");
    }
}

#[test]
fn ac191a_the_store_is_looked_after_with_its_settings_and_its_reminders_by_the_guide_s_commands() {
    let s = followed(LOOK_AFTER);
    is_all_committed(&s);
    let said = s.pinax(&["notify", "--status"]).ok().stdout;
    let plain = sandbox();
    plain.committed_store();
    let schedule =
        |said: &str| said.lines().find(|line| line.starts_with("schedule:")).expect("the schedule").to_owned();
    let before = plain.pinax(&["notify", "--status"]).ok().stdout;
    assert_ne!(schedule(&said), schedule(&before), "the reminders are when the page sets them");
    let settings = |s: &Sandbox| {
        let all = s.pinax(&["config", "--json"]).ok().json()["keys"].clone();
        let others = all.as_array().expect("the settings").iter();
        let others = others.filter(|one| !one["key"].as_str().expect("its name").starts_with("notify."));
        others.map(|one| (one["key"].to_string(), one["value"].clone())).collect::<Vec<_>>()
    };
    assert_ne!(settings(&s), settings(&plain), "and a setting of another kind is what the page says");
    for command in ["health", "check", "config", "notify", "hooks", "sync", "encrypt --lock", "encrypt --unlock"] {
        assert!(page(LOOK_AFTER).contains(&format!("\n$ pinax {command}")), "{command}");
    }
    assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.contains("unlocked"), "locked by the page, and opened again");
}

#[test]
fn ac206f_a_guide_that_commits_where_a_live_page_stands_shows_the_flag_that_fits_and_why_it_is_asked() {
    for (guide, asked) in [
        (BY_HAND, "$ pinax commit --checked --log \"Lorries have a gate of their own — [[gate]]\" projects"),
        (SECOND, "pinax commit --checked projects/berth-feed.md projects/cranes.md"),
    ] {
        let text = page(guide);
        assert!(text.lines().any(|line| line == asked), "{guide}: facts changed, so the flag is --checked");
        let prose = text.split("```").step_by(2).collect::<String>();
        let why = prose.split("\n\n").map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "));
        let mut told = why.filter(|part| part.contains("`--checked`") && part.contains("still says the old thing"));
        assert!(told.next().is_some_and(|part| part.contains("you looked")), "{guide}: says why it is asked");
    }
    let s = followed(BY_HAND);
    let gate = s.git(&["log", "--format=%s", "--", "projects/gate.md"]).ok().stdout;
    assert_eq!(gate.lines().count(), 3, "made, finished and moved, each by a command of the page: {gate}");
}

#[test]
fn ac212e_a_page_says_how_to_ask_for_a_round_over_a_subject_or_the_whole_store_and_what_to_expect() {
    let guide = page(LOOK_AFTER);
    let round = under(&guide, "Have your agent put a subject in order");
    let told: Vec<&str> = round.lines().filter_map(|line| line.strip_prefix("> ")).collect();
    assert!(told.iter().any(|said| said.starts_with("/pinax --consolidate ")), "with a subject: {told:?}");
    assert!(told.contains(&"/pinax --consolidate"), "over the whole store: {told:?}");
    let said = round.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in [
        "asks you nothing",
        "a second agent",
        "disagree",
        "Each subject is one commit",
        "taken back without the others",
        "stop after any of them",
        "At the end it tells you what moved where, what no source settles, and which tasks and questions follow",
    ] {
        assert!(said.contains(expected), "what to expect, {expected:?}: {said}");
    }
}

const OF_ANA: &str = "git@github.com:ana/pinax.git";

#[test]
fn ac191a_a_second_machine_has_the_store_and_a_clash_is_settled_by_the_guide_s_commands() {
    let s = followed(FIRST_STORE);
    s.pinax(&["task", "add", "Order the winter gloves"]).ok();
    let guide = page(SECOND);
    let (remote, second) = (s.root().join("remote.git"), s.root().join("second"));
    s.git_in(s.root(), &["init", "-q", "--bare", "-b", "main", &remote.to_string_lossy()]).ok();
    let types = |on: &Path, command: &str| {
        let at = command.replace(OF_ANA, &remote.to_string_lossy()).replace("~/pinax.key", "~/KEY");
        let at = at.replace("~/pinax", &on.to_string_lossy()).replace("~/KEY", "~/pinax.key");
        let programs = bin().parent().expect("pinax's folder").display().to_string();
        let path = format!("{programs}:{}", std::env::var("PATH").expect("PATH"));
        let new = s.root().join("template").display().to_string();
        let there = [("PINAX_DIR", &*on.to_string_lossy()), ("PATH", &path), ("GIT_TEMPLATE_DIR", &new)];
        s.runner("bash").env(&there).run(&["-ec", &at]).ok().stdout
    };
    let follows = |on: &Path, heading: &str| {
        let commands = commands_of(under(&guide, heading));
        assert!(!commands.is_empty(), "{heading}: it has commands");
        let typed = commands.iter().filter(|(command, _)| !command.starts_with("nix "));
        typed.map(|(command, _)| types(on, command)).collect::<String>()
    };
    follows(&s.store(), "On the first machine");
    follows(&second, "On the second machine");
    assert!(types(&second, "pinax task list").contains("Order the winter gloves"), "the tasks are there too");
    assert!(types(&second, "pinax encrypt --status").contains("unlocked"));

    let adds = |on: &Path, slug: &str| {
        types(on, &format!("pinax new project {slug} --title 'Of {slug}' && pinax commit ~/pinax/projects"))
    };
    adds(&second, "drills");
    follows(&s.store(), "When you change machines");
    assert!(is_there(&s, "projects/drills.md"), "what the other wrote has come");
    adds(&second, "gate");
    adds(&s.store(), "berth-feed");
    adds(&s.store(), "cranes");
    let behind = s.git(&["rev-list", "--count", "HEAD..origin/main"]).ok().stdout;
    assert_eq!(behind.trim(), "1", "the two have gone apart");
    let listed = follows(&s.store(), "When both wrote at once");
    for of_mine in ["projects/berth-feed.md", "projects/cranes.md"] {
        assert!(listed.lines().any(|line| line == of_mine), "each page written here is listed, {of_mine}: {listed}");
        assert!(is_there(&s, of_mine), "and brought back: {of_mine}");
    }
    assert!(is_there(&s, "projects/gate.md"), "and the other's is kept");
    let apart = s.git(&["rev-list", "--count", "HEAD...origin/main"]).ok().stdout;
    assert_eq!(apart.trim(), "0", "and both are sent");
    is_all_committed(&s);

    let steps = |on: &Path, next: &str| {
        types(on, &format!("pinax set berth-feed next '{next}' && pinax commit --checked ~/pinax/projects"))
    };
    follows(&second, "When you change machines");
    steps(&second, "wait for the port");
    types(&s.store(), "pinax set cranes next 'grease the third'");
    steps(&s.store(), "ask the port again");
    let shown = follows(&s.store(), "When both wrote at once");
    let differs = |sign: &str, next: &str| shown.lines().any(|line| line == format!("{sign}next: {next}"));
    assert!(
        differs("-", "wait for the port") && differs("+", "ask the port again"),
        "what each wrote is seen: {shown}"
    );
    assert!(s.read("projects/berth-feed.md").contains("next: ask the port again"), "the page is as this one had it");
    assert!(s.read("projects/cranes.md").contains("next: grease the third"), "so is one the clash did not name");
    let theirs = s.git(&["show", "--textconv", "HEAD~1:projects/berth-feed.md"]).ok().stdout;
    assert!(theirs.contains("next: wait for the port"), "and what the other wrote stays in what came before: {theirs}");
    let apart = s.git(&["rev-list", "--count", "HEAD...origin/main"]).ok().stdout;
    assert_eq!(apart.trim(), "0", "and it is sent");
    is_all_committed(&s);
}

#[test]
fn ac187b_the_page_of_shortcuts_is_made_and_a_stale_one_is_refused() {
    let kept = page(SHORTCUTS);
    let s = sandbox();
    let root = planted(&s, |root| {
        let file = root.join("web/src/shared/shortcuts.ts");
        let declared = fs::read_to_string(&file).expect("the app's one list of shortcuts");
        let another = declared.replace("Leave the session's screen", "Go away from the session's screen");
        assert_ne!(another, declared);
        fs::write(&file, another).expect("another list");
    });
    assert_eq!(site_check("site-reference", &[], &root).0, Some(1), "the app declares other words than the page has");
    assert_eq!(site_check("site-reference", &["--write"], &root).0, Some(0));
    let made = fs::read_to_string(root.join("site/src/content/docs").join(SHORTCUTS)).expect("the page, made again");
    assert_eq!(made, kept.replace("Leave the session's screen", "Go away from the session's screen"));

    for edit in [|text: String| text.replace("Ctrl+Shift+L", "Ctrl+Shift+Q"), |_| String::new()] {
        let s = sandbox();
        let root = planted(&s, |root| {
            let stale = edit(kept.clone());
            assert_ne!(stale, kept);
            fs::write(root.join("site/src/content/docs").join(SHORTCUTS), stale).expect("a stale page");
        });
        let (code, said) = site_check("site-reference", &[], &root);
        assert_eq!(code, Some(1), "{said}");
        assert!(said.contains(SHORTCUTS) && said.contains("scripts/dev conform site-reference --write"), "{said}");
        assert_eq!(site_check("site-reference", &["--write"], &root).0, Some(0));
        let made =
            fs::read_to_string(root.join("site/src/content/docs").join(SHORTCUTS)).expect("the page, made again");
        assert_eq!(made, kept);
    }
}

#[test]
fn ac222e_the_readme_and_the_tutorial_begin_with_one_sentence_for_an_agent_then_the_installer_then_nix() {
    let (readme, tutorial) = (of_the_checkout("README.md"), page(FIRST_STORE));
    let parts = [under(&readme, "Install"), under(&tutorial, "Install Pinax")];
    for part in parts {
        let before = part.split("```").next().expect("what is said first").trim();
        let before = before.strip_prefix("### With your agent\n").unwrap_or(before).trim();
        assert!(!before.contains("\n\n"), "the sentence comes first, after a word on what it is: {before}");
        let ways = blocks(part);
        let at = |start: &str| ways.iter().position(|block| block.starts_with(start));
        assert!(Some(0) < at("curl ") && at("curl ") < at("nix "), "the other two ways follow: {ways:?}");
    }
    assert_eq!(installs(parts[0]), installs(parts[1]), "by the same lines");
    let ways = parts.map(blocks);
    let sentence = &ways[0][0];
    assert_eq!(sentence, &ways[1][0], "it is the same in both");
    assert!(sentence.contains(&format!("{SITE}{BASE}{FOR_AN_AGENT}")), "it names the text: {sentence}");
    assert_eq!((sentence.lines().count(), sentence.matches(". ").count()), (1, 0), "one sentence: {sentence}");
}

#[test]
fn ac257f_the_sentence_is_short_and_the_text_says_to_ask_first_and_never_to_show_the_key() {
    let sentence = "Follow https://dedsm.github.io/pinax/install-with-an-agent.md to set up Pinax with me.";
    for part in [under(&of_the_checkout("README.md"), "Install"), under(&page(FIRST_STORE), "Install Pinax")] {
        assert_eq!(blocks(part)[0], sentence);
    }
    let text = text_for_an_agent();
    assert!(in_a_line(under(&text, "3. Install Pinax")).contains(&format!("{AGREED}, and not before")), "{text}");
    assert!(in_a_line(under(&text, "The key: what always holds")).contains("Never read the key and never show it"));
}

fn ways_of_the_tutorial() -> Vec<(String, String)> {
    let tutorial = page(FIRST_STORE);
    let ways = under(&tutorial, "Install Pinax").split("\n### ").skip(1);
    ways.map(|way| way.split_once('\n').expect("a heading, and what is under it"))
        .map(|(heading, says)| (heading.to_owned(), in_a_line(says)))
        .collect()
}

#[test]
fn ac277a_the_front_page_has_the_sentence_for_the_agent_and_no_other_command() {
    let front = page("index.mdx");
    let part = under(&front, "Install it");
    assert_eq!(codes(&front), blocks(part), "nothing else to type");
    assert_eq!(blocks(part).len(), 1, "one way: {part}");
    let before = part.split("```").next().expect("what is said first");
    is_said_in_order(
        &in_a_line(before),
        &[
            "coding agent",
            "installs Pinax with you",
            "the screen where you make your store",
            "You need not know how to use a terminal",
        ],
    );
}

#[test]
fn ac277c_the_sentence_for_the_agent_is_the_same_on_the_front_page_in_the_tutorial_and_in_the_readme() {
    let front = page("index.mdx");
    let sentence = &blocks(under(&front, "Install it"))[0];
    assert_eq!(sentence, &blocks(under(&page(FIRST_STORE), "Install Pinax"))[0], "the tutorial");
    assert_eq!(sentence, &blocks(under(&of_the_checkout("README.md"), "Install"))[0], "the README");
}

#[test]
fn ac277c_ac277d_the_tutorial_has_each_way_under_its_heading_and_all_the_front_page_said_of_them() {
    let ways = ways_of_the_tutorial();
    let headings: Vec<_> = ways.iter().map(|(heading, _)| heading.as_str()).collect();
    let first = ["With your agent", "With a line in a terminal", "With Nix"];
    assert!(headings.starts_with(&first), "{headings:?}");
    assert!(headings.len() == 4 && headings[3].contains("Mac"), "{headings:?}");
    let releases = "https://github.com/dedsm/pinax/releases";
    let said: [&[&str]; 4] = [
        &[FOR_AN_AGENT],
        &["glibc 2.35 or later", "Ubuntu 22.04", "Debian 12", "Apple silicon", "macOS 15 or later", releases],
        &[
            "https://nixos.org/download/",
            "brings git and git-crypt too",
            "any other Linux",
            releases,
            " profile install ",
        ],
        &[
            "in a browser",
            "macOS marks the file, and does not start",
            "xattr -d com.apple.quarantine ~/.local/bin/pinax",
        ],
    ];
    for ((heading, says), said) in ways.iter().zip(said) {
        for one in said {
            assert!(says.contains(one), "{heading} says {one:?}: {says}");
        }
    }
    let (before, _) = ways[1].1.split_once("curl --proto").expect("the line that installs Pinax");
    for program in ["git", "git-crypt", "curl"] {
        let is_named = |word: &str| word.trim_matches([',', '.']) == program;
        assert!(before.split_whitespace().any(is_named), "it needs {program}, said before the line: {before}");
    }
}

fn installs(text: &str) -> BTreeSet<String> {
    let is_one = |line: &String| line.contains("pinax-cli-installer.sh") || line.contains(" profile install ");
    codes(text).into_iter().filter(is_one).collect()
}

fn commands_named(code: &str) -> Vec<Vec<&str>> {
    let typed = code.split(['|', ';', '&', '(', ')', '`']).map(|typed| typed.split_whitespace().collect::<Vec<_>>());
    let is_pinax = |word: &&str| *word == "pinax" || word.ends_with("/bin/pinax");
    typed.filter_map(|words| Some(words[words.iter().position(is_pinax)? + 1..].to_vec())).collect()
}

#[track_caller]
fn is_declared(reference: &str, words: &[&str]) -> String {
    let mut verbs = words.iter().filter(|word| !word.starts_with('-'));
    let command = verbs.next().map_or_else(|| "pinax".to_owned(), |verb| format!("pinax {verb}"));
    let part = under(reference, &format!("`{command}`"));
    let (mut its_own, nested) = part.split_once("\n### ").unwrap_or((part, ""));
    if let Some(under) = verbs.next().filter(|_| !nested.is_empty()) {
        let mut parts = part.split("\n### ");
        let named = parts.find(|part| part.starts_with(&format!("`{command} {under}`\n")));
        its_own = named.unwrap_or_else(|| panic!("no {command} {under}: {words:?}"));
    }
    for option in words.iter().filter(|word| word.starts_with('-') && !["--help", "--version"].contains(word)) {
        assert!(lists(its_own, option), "{command} has no {option}: {words:?}");
    }
    command
}

#[test]
fn ac222h_each_pinax_command_and_option_the_agent_s_text_names_exists() {
    let reference = page(COMMANDS);
    let codes = codes(&text_for_an_agent());
    let named: Vec<_> =
        codes.iter().flat_map(|code| commands_named(code)).map(|words| is_declared(&reference, &words)).collect();
    for command in ["pinax init", "pinax clone", "pinax commit", "pinax setup", "pinax day"] {
        assert!(named.iter().any(|named| named == command), "{command} is among those looked at: {named:?}");
    }
    for wrong in [
        "$ pinax innit",
        "~/.local/bin/pinax innit",
        "PINAX_DIR=x pinax innit",
        "echo $(pinax innit)",
        "pinax task lst",
        "pinax task done --owed",
        "pinax init --gpg",
    ] {
        let looked = || commands_named(wrong).iter().for_each(|words| drop(is_declared(&reference, words)));
        assert!(catch_unwind(looked).is_err(), "{wrong}: refused");
    }
}

#[test]
fn ac222h_the_agent_s_text_installs_pinax_with_the_lines_of_the_readme() {
    let readme = of_the_checkout("README.md");
    let readme = installs(under(&readme, "Install"));
    assert_eq!(readme.len(), 2, "the README has one line for each way: {readme:?}");
    assert_eq!(installs(&text_for_an_agent()), readme);
}

#[test]
fn ac220m_ac221f_the_guide_on_a_one_to_one_shows_what_moved_since_the_last_before_the_next() {
    let guide = page(ONE_TO_ONE);
    let part = guide.split("\n## ").find(|part| part.starts_with("Before you meet again\n"));
    let part = part.unwrap_or_else(|| panic!("a part of its own:\n{guide}"));
    for shown in ["Since you last met", "<Screen of=\"page-meeting-prepared\"", "pinax meet ines-carvalho --prep"] {
        assert!(part.contains(shown), "{shown:?}: {part}");
    }
    let presses = |line: &str| line.starts_with("- ") && line.contains("**Prepare with an agent**");
    assert!(part.lines().any(presses), "the button is a step: {part}");
    let (_, told) = guide.split_once("## Have your agent do it").expect("what to tell the agent");
    assert!(told.contains("> ") && told.contains("Prepare it"), "{told}");
}

const MODULE: &str = "nix/module.nix";

const IN_THE_GUIDES: &str = "the install guides";

const IN_THE_TEXT: &str = "the text an agent installs from";

#[track_caller]
fn rewritten(root: &Path, file: &str, rewrite: impl FnOnce(String) -> String) {
    let file = root.join(file);
    let text = fs::read_to_string(&file).unwrap_or_else(|why| panic!("expected {}: {why}", file.display()));
    fs::write(&file, rewrite(text)).expect("a file of the planted tree");
}

fn gains_choices(root: &Path) {
    rewritten(root, MODULE, |module| {
        let before = "    antigravity.enable = lib.mkOption {";
        assert!(module.contains(before), "{module}");
        let more = "    badge.enable = lib.mkEnableOption \"a badge\";
    menu = {
      icon = lib.mkOption {
        default = false;
        description = \"An icon.\";
        type = lib.types.bool;
      };
      size = lib.mkOption {
        type = lib.types.int;
        default = 1;
      };
    };
";
        module.replacen(before, &format!("{more}{before}"), 1)
    });
    rewritten(root, &format!("site/src/content/docs/{COMMANDS}"), |reference| {
        let before = "* `--remove` — Take away what `pinax setup` wrote";
        assert!(reference.contains(before), "{reference}");
        reference.replacen(before, &format!("* `--badge` — Add a badge\n* `Add a badge?`\n{before}"), 1)
    });
}

fn refusals(said: &str, choice: &str) -> Vec<&'static str> {
    let of_it: Vec<_> =
        said.lines().filter(|line| line.contains(&format!("the choice {choice} is not named"))).collect();
    [IN_THE_GUIDES, IN_THE_TEXT].into_iter().filter(|by| of_it.iter().any(|line| line.contains(by))).collect()
}

#[test]
fn ac226a_a_choice_of_the_install_that_the_guides_or_the_agents_text_does_not_name_is_refused_by_name() {
    let s = sandbox();
    let near = "\n`pinax uninstall --yes`, `pinax setup --badges` and `programs.pinax.badge.enabled` are others.\n";
    let root = planted(&s, |root| {
        gains_choices(root);
        for guide in [FIRST_STORE, CONNECT] {
            rewritten(root, &format!("site/src/content/docs/{guide}"), |text| {
                let without = text.replace("Start the reminders?", "").replace("programs.pinax.antigravity.enable", "");
                without.replace("programs.pinax.notify.enable", "") + near
            });
        }
        rewritten(root, &format!("site/public/{FOR_AN_AGENT}"), |text| {
            text.replace("--yes", "").replace("programs.pinax.claudeCode.enable", "") + near
        });
    });
    assert!(page(LOOK_AFTER).contains("programs.pinax.notify.enable"), "a guide of another thing names it");
    let (code, said) = site_check("site", &[], &root);
    assert_eq!(code, Some(1), "{said}");
    let both = vec![IN_THE_GUIDES, IN_THE_TEXT];
    for (choice, by) in [
        ("programs.pinax.badge.enable", both.clone()),
        ("programs.pinax.menu.icon", both.clone()),
        ("pinax setup --badge", both.clone()),
        ("Add a badge?", both),
        ("Start the reminders?", vec![IN_THE_GUIDES]),
        ("programs.pinax.antigravity.enable", vec![IN_THE_GUIDES]),
        ("programs.pinax.notify.enable", vec![IN_THE_GUIDES]),
        ("pinax setup --yes", vec![IN_THE_TEXT]),
        ("programs.pinax.claudeCode.enable", vec![IN_THE_TEXT]),
        ("Write this?", vec![]),
        ("programs.pinax.enable", vec![]),
    ] {
        assert_eq!(refusals(&said, choice), by, "{choice}: {said}");
    }
    assert!(!said.contains("programs.pinax.menu.size"), "what is no yes or no is no such choice: {said}");
}

#[test]
fn ac226a_a_choice_the_list_gives_a_reason_for_passes_and_the_list_holds_no_other() {
    let s = sandbox();
    let root = planted(&s, |root| {
        gains_choices(root);
        let edits = [
            "held.choices = held.choices || {}",
            "held.choices['programs.pinax.badge.enable'] = 'for who builds it'",
            "held.choices['pinax setup --badge'] = 'for who builds it'",
            "held.choices['programs.pinax.antigravity.enable'] = 'named by the guides alone'",
            "held.choices['Add a badge?'] = ''",
            "held.choices['programs.pinax.juggle.enable'] = 'gone'",
            "held.choices['programs.pinax.enable'] = 'named by both'",
        ];
        yaml_edited(root, WAITING, &edits.join("; "));
        rewritten(root, &format!("site/public/{FOR_AN_AGENT}"), |text| {
            text.replace("programs.pinax.antigravity.enable", "")
        });
    });
    let (code, said) = site_check("site", &[], &root);
    assert_eq!(code, Some(1), "{said}");
    for choice in ["programs.pinax.badge.enable", "pinax setup --badge", "programs.pinax.antigravity.enable"] {
        assert!(!said.contains(choice), "{choice} has its reason: {said}");
    }
    assert_eq!(refusals(&said, "programs.pinax.menu.icon"), [IN_THE_GUIDES, IN_THE_TEXT], "{said}");
    for says in [
        "the choice Add a badge? has no story and no reason",
        "no choice programs.pinax.juggle.enable",
        "the choice programs.pinax.enable is named by both",
    ] {
        assert!(said.contains(says), "expected {says:?} in:\n{said}");
    }
}

#[test]
fn ac226a_the_reference_has_each_question_setup_asks() {
    let s = sandbox().with_timers().with_hc().with_curl();
    let asked = |args: &[&str], answers: &[&str]| -> Vec<String> {
        let said = s.pinax_at_a_terminal(args, answers).ok().stdout;
        let before = said.split(" [y/N]").map(|said| said.lines().last().unwrap_or_default().to_owned());
        let mut before: Vec<String> = before.collect();
        before.pop();
        before.iter().map(|asked| asked.split_inclusive('?').next().unwrap_or_default().to_owned()).collect()
    };
    let first = asked(&["setup"], &["yes", "yes", "yes"]);
    let part = s.home().join(APP).join(RESOURCES).join("app/main.js");
    if let Ok(held) = fs::read_to_string(&part) {
        fs::write(part, held + " ").expect("what an older Pinax wrote");
    }
    let questions = [first, asked(&["setup"], &["yes"]), asked(&["setup", "--remove"], &["yes", "yes", "yes"])];
    let mut questions = questions.concat();
    questions.sort();
    assert_eq!(questions.len(), 7, "{questions:?}");
    let reference = page(COMMANDS);
    let setup = under(&reference, "`pinax setup`");
    let mut listed: Vec<_> = setup.lines().filter(|line| line.ends_with("?`")).collect();
    listed.sort_unstable();
    assert_eq!(listed, questions.iter().map(|question| format!("* `{question}`")).collect::<Vec<_>>(), "{setup}");
}

#[test]
fn ac257d_an_option_of_setup_is_named_beside_the_others_a_command_has() {
    let s = sandbox();
    let root = planted(&s, |root| {
        gains_choices(root);
        rewritten(root, &format!("site/public/{FOR_AN_AGENT}"), |text| text + "\n`pinax setup --yes --badge`\n");
    });
    let (_, said) = site_check("site", &[], &root);
    assert_eq!(refusals(&said, "pinax setup --badge"), [IN_THE_GUIDES], "{said}");
}

fn in_a_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[track_caller]
fn is_said_in_order(text: &str, said: &[&str]) {
    let mut rest = text;
    for one in said {
        let at = rest.find(one).unwrap_or_else(|| panic!("{one:?} is not said after what comes before it: {text}"));
        rest = &rest[at + one.len()..];
    }
}

const AGREED: &str = "Install once the person has agreed";

#[test]
fn ac229a_what_apt_and_dnf_would_bring_is_seen_first_and_what_is_missing_comes_with_no_question() {
    let text = text_for_an_agent();
    let part = in_a_line(under(&text, "3. Install Pinax"));
    is_said_in_order(&part, &["`sudo apt-get update`", "`apt-get install -s <missing>`", AGREED]);
    is_said_in_order(&part, &["GnuPG", AGREED]);
    is_said_in_order(&part, &["`sudo dnf install --assumeno <missing>`", AGREED]);
    is_said_in_order(&part, &[AGREED, "`sudo apt-get install -y <missing>`"]);
    is_said_in_order(&part, &[AGREED, "`sudo dnf install -y <missing>`"]);
    assert!(part.contains("`<missing>` is the names of those that are missing, and no other"), "{part}");
    is_said_in_order(&part, &["what is missing of `git`, `git-crypt` and `curl`", "`<missing>` is the names of those"]);
    let brings = |code: &String| ["apt ", "apt-get ", "dnf "].iter().any(|by| code.contains(by));
    let lines: Vec<_> = codes(&text).into_iter().filter(brings).filter(|code| code.contains(" install ")).collect();
    assert_eq!(lines.len(), 4, "a look and an install for each: {lines:?}");
    for line in lines {
        let asks_nothing = [" -y ", " -s ", " --assumeno "].iter().any(|option| line.contains(option));
        assert!(asks_nothing && line.ends_with(" <missing>"), "{line}");
    }
}

#[test]
fn ac229b_the_rule_to_stop_says_what_is_no_failure_and_sudo_is_looked_at_before_it_is_used() {
    let text = text_for_an_agent();
    let rule = in_a_line(text.split("\n## ").next().expect("what comes before the first part"));
    is_said_in_order(&rule, &["When a command fails", "stop there", "no failure"]);
    let (_, none) = rule.split_once("no failure").expect("what is none");
    for one in ["finds nothing", "`pinax setup` with no terminal", "left out the reminders alone"] {
        assert!(none.contains(one), "{one:?}: {none}");
    }
    let part = in_a_line(&text);
    is_said_in_order(
        &part,
        &["`sudo -n true`", "When it says nothing, run the line as it is", "`sudo apt-get update`"],
    );
    let (before, _) = text.split_once("`sudo -n true`").expect("the look at sudo");
    assert!(!codes(before).iter().any(|code| code.contains("sudo ")), "nothing is run with sudo before it: {before}");

    let s = sandbox().with_env("PINAX_SYSTEMCTL", "/nowhere").with_env("PINAX_LAUNCHCTL", "/nowhere");
    let shown = s.pinax(&["setup"]).code(2);
    assert!(shown.stdout.contains(".claude/skills/pinax"), "it shows what it would do: {}", shown.stdout);
    let done = s.pinax(&["setup", "--yes"]).code(1);
    assert!(done.stdout.contains("Claude Code") && done.stderr.contains("reminders: "), "{}", done.stderr);
}

#[test]
fn ac229c_ac247e_what_three_readers_had_to_find_out_is_said_where_it_is_needed() {
    let text = text_for_an_agent();
    for (heading, said) in [
        (
            "1. Look, and change nothing",
            vec!["/usr/share/applications", "~/.local/share/applications", "/Applications"],
        ),
        ("3. Install Pinax", vec!["adds a line to the files a shell reads at its start"]),
        (
            "5. Make the store in Pinax",
            vec![
                "says they have a GPG key, and the screen offers none",
                "make none",
                "went on without a copy",
                "the only copy of the key is on this computer",
                "https://dedsm.github.io/pinax/guides/keep-the-stores-key/",
            ],
        ),
        (
            "7. Connect the agents",
            vec![
                "Claude Code's folder always",
                "Antigravity's when `~/.gemini` is there",
                "so it may propose one folder or both",
                "The reminders need systemd or launchd",
            ],
        ),
        ("8. End with the day", vec!["went on without a copy", "the store is lost with this computer"]),
    ] {
        let part = in_a_line(under(&text, heading));
        is_said_in_order(&part, &said);
    }
}

#[test]
fn ac238i_the_text_opens_pinax_for_the_person_who_makes_the_store_there_and_goes_on_once_it_is_made() {
    let text = text_for_an_agent();
    let part = under(&text, "5. Make the store in Pinax");
    let (in_pinax, with_no_window) = part.split_once("### When no window can open").expect("the way with no window");
    is_said_in_order(
        &in_a_line(in_pinax),
        &[
            "`pinax web`",
            "in the background",
            "opens once",
            "xdg-open",
            "Make a new brain",
            "password",
            "chosen there",
            "Never ask for it",
            "never read what the screen shows",
            "until the person says that it is made",
            "`pinax encrypt --status`",
            "`unlocked`",
            "go on with step 6",
        ],
    );
    for typed in ["pinax init", "export-key", "pinax commit", "--password", "--no-gpg", "--gpg-key"] {
        assert!(!in_pinax.contains(typed), "{typed} is not for who has the screen: {in_pinax}");
    }
    let said = in_a_line(&text);
    for asks in ["Ask for the password", "Ask them for the password", "tell you the password", "what the words are"] {
        assert!(!said.contains(asks), "it never asks for it: {asks}");
    }
    assert_eq!(said.matches("pinax init").count(), blocks(with_no_window).concat().matches("pinax init").count());

    let s = sandbox();
    assert_eq!(blocks(with_no_window).len(), 2, "made, and committed: {with_no_window}");
    let [makes, commits] = [&blocks(with_no_window)[0], &blocks(with_no_window)[1]];
    assert_eq!(makes, "pinax init ~/pinax --password");
    s.typing(&["init", "--password"], &TAKEN).ok();
    s.git(&["config", "pinax.fixedClockCommits", "true"]).ok();
    let programs = bin().parent().expect("pinax's folder").display().to_string();
    let path = format!("{programs}:{}", std::env::var("PATH").expect("PATH"));
    let typed = commits.replace("~/pinax", &s.store().to_string_lossy());
    s.runner("bash").env(&[("PATH", path.as_str())]).run(&["-ec", &typed]).ok();
    is_all_committed(&s);
    assert_eq!(s.git(&["rev-list", "--count", "HEAD"]).ok().stdout.trim(), "1", "the first commit");
    assert!(s.pinax(&["encrypt", "--status"]).ok().stdout.contains("unlocked"), "as the text looks for it");
}

#[test]
fn ac266a_a_store_with_a_password_is_opened_without_pinax_and_its_key_is_left_in_no_file() {
    let page = page(PLAIN_FILES);
    let opens: Vec<_> = codes(&page).into_iter().filter(|code| code.contains(LOCKED_KEY)).collect();
    assert_eq!(opens.len(), 1, "one line opens it: {opens:?}");

    let s = sandbox();
    s.password_store();
    let (there, key, programs) = (s.root().join("there"), s.real().join("key"), s.root().join("programs"));
    s.git(&["crypt", "export-key", &key.to_string_lossy()]).ok();
    s.git_in(s.root(), &["clone", "-q", &s.store().to_string_lossy(), &there.to_string_lossy()]).ok();
    assert!(fs::read_to_string(there.join("AGENTS.md")).is_err(), "it is locked");
    fs::create_dir(&programs).expect("a folder for age's stand-in");
    let age = programs.join("age");
    let gives = format!(
        "[ $# = 2 ] && [ \"$1\" = --decrypt ] && cmp \"$2\" '{}' && [ -p /dev/stdout ] && exec cat '{}'\n\
         echo \"age is asked for the key, and to hand it to a pipe alone: $*\" >&2\nexit 1",
        s.store().join(LOCKED_KEY).display(),
        key.display()
    );
    is_a_program(&age, &gives);

    let path = format!("{}:{}", programs.display(), std::env::var("PATH").expect("PATH"));
    s.runner("bash").cwd(&there).env(&[("PATH", &path)]).run(&["-ec", &opens[0]]).ok();
    let held = fs::read(&key).expect("the key");
    let has_it = |at: &Path| fs::read(at).is_ok_and(|bytes| bytes == held);
    let files = walkdir::WalkDir::new(s.real()).into_iter().map(|entry| entry.expect("a file").into_path());
    let kept: Vec<_> = files.filter(|at| at.is_file() && has_it(at)).collect();
    let gits_own = |at: &Path| at.ends_with(".git/git-crypt/keys/default");
    let left: Vec<_> = kept.iter().filter(|at| !gits_own(at) && **at != key).collect();
    assert_eq!(left, Vec::<&PathBuf>::new(), "the key is in no file but git-crypt's own");
    let manual = fs::read(there.join("AGENTS.md")).expect("the manual");
    assert!(String::from_utf8(manual).is_ok_and(|text| text.contains("pinax")), "and the store is open");
}

#[test]
fn ac266b_the_note_for_who_comes_from_an_older_text_stands_in_a_paragraph_of_its_own() {
    let text = text_for_an_agent();
    let offer = under(&text, "6. Offer a private remote");
    let paragraphs: Vec<_> = offer.trim().split("\n\n").map(in_a_line).collect();
    let having = |said: &str| {
        let found: Vec<_> = paragraphs.iter().filter(|one| one.contains(said)).collect();
        assert_eq!(found.len(), 1, "{said:?} is said once: {paragraphs:#?}");
        found[0]
    };
    let (note, remote) = (having("older note"), having("It holds only encrypted text"));
    is_said_in_order(note, &["When an older note", "do nothing of this step", "guides/keep-the-stores-key/"]);
    assert!(note.starts_with("When an older note") && note.ends_with("which has it now."), "it stands alone: {note}");
    is_said_in_order(remote, &["A remote is a second copy of the store", "It holds only encrypted text"]);
    assert!(!remote.contains("older"), "nothing stands between them: {remote}");
}

#[test]
fn ac231a_a_stick_is_ejected_before_it_is_taken_out_and_may_be_at_another_path_when_it_is_back() {
    let guide = page("guides/keep-the-stores-key.md");
    let (_, stick) = guide.split_once("\n### A USB stick or a disk\n").expect("the part on a stick");
    let stick = in_a_line(stick.split("\n## ").next().expect("the part"));
    is_said_in_order(&stick, &["Copy the file to it", "Eject it before you take it out", "put it in again"]);
    is_said_in_order(&stick, &["put it in again", "may be at another path"]);
}

#[test]
fn ac231b_who_takes_no_remote_is_told_the_pages_are_here_alone_and_the_last_step_says_it_beside_the_key() {
    let text = text_for_an_agent();
    let alone = ["no remote", "on this computer alone", "a copy of the key does not bring them back"];
    let offer = in_a_line(under(&text, "6. Offer a private remote"));
    is_said_in_order(&offer, &[alone[0], "tell them", alone[1], alone[2]]);
    let end = in_a_line(under(&text, "8. End with the day"));
    is_said_in_order(&end, &["where its key is kept", alone[0], alone[1], alone[2], "a new session of their agent"]);
}

#[test]
fn ac271i_the_agent_asks_nobody_s_name_for_a_store_made_in_pinax_and_does_for_one_made_in_a_terminal() {
    let text = text_for_an_agent();
    assert!(!under(&text, "3. Install Pinax").contains("user.name"), "the screens need none");
    let brought = in_a_line(under(&text, "4. A new store, or one from another computer"));
    is_said_in_order(&brought, &["git config --global user.name", "user.email", "pinax clone"]);
    let made = under(&text, "5. Make the store in Pinax");
    let (in_pinax, in_a_terminal) = made.split_once("### When no window can open").expect("the way with no window");
    assert!(!in_pinax.contains("user.name"), "{in_pinax}");
    is_said_in_order(&in_a_line(in_a_terminal), &["git config --global user.name", "user.email", "pinax init"]);
}

const PASSWORD: &str = "The administrator's password: what always holds";

const IN_A_TERMINAL: &str = "in a terminal of their own";

#[test]
fn ac257d_each_choice_is_asked_in_the_chat_and_the_agent_runs_setup_with_the_options_that_say_it() {
    let text = text_for_an_agent();
    let part = under(&text, "7. Connect the agents");
    let said = in_a_line(part);
    let ask = ["Ask in the chat", "**The agents.**", "**The reminders.**", "**The app.**", "125 MB", "300 MB"];
    let runs = ["Then run", "`pinax setup --yes`", "`pinax setup --yes --no-reminders`", "`pinax setup --yes --app`"];
    let both = "pinax setup --yes --app --no-reminders";
    is_said_in_order(&said, &[&ask[..], &runs, &[&format!("`{both}`")]].concat());
    let sends = [IN_A_TERMINAL, "their own terminal", "have them", "they run", "`y`"];
    assert_eq!(sends.iter().find(|words| said.contains(**words)), None, "nobody is sent to a terminal: {said}");
    assert!(said.contains("nobody opens a terminal for a yes or a no"), "{said}");
    assert!(!said.contains("one of these alone"), "the reminders come with the agents: {said}");
    let (_, of_each) = part.split_once("\n- **The agents.**").expect("the first choice");
    let (of_the_agents, rest) = of_each.split_once("\n- **The reminders.**").expect("the second");
    let (of_the_reminders, rest) = rest.split_once("\n- **The app.**").expect("the third");
    let of_the_app = rest.split_once("\n\n").expect("what comes after them").0;
    for (choice, brings) in [
        (of_the_agents, ["a skill", "a hook", "nothing is downloaded"]),
        (of_the_reminders, ["Every 15 minutes", "on the desktop", "nothing is downloaded"]),
        (of_the_app, ["a window with every screen", "125 MB to download", "300 MB on the disk"]),
    ] {
        is_said_in_order(&in_a_line(choice), &brings);
    }

    let s = sandbox().with_timers().with_curl();
    s.pinax(&both.split(' ').skip(1).collect::<Vec<_>>()).ok();
    assert!(s.home().join(APP).is_dir() && s.home().join(".claude/skills/pinax/SKILL.md").is_file());
    assert_eq!(s.timers().running(), None);
}

#[test]
fn ac267h_ac271i_who_followed_the_screens_chose_there_and_the_agent_asks_about_the_app_alone() {
    let text = text_for_an_agent();
    let made = under(&text, "5. Make the store in Pinax");
    let (in_pinax, _) = made.split_once("### When no window can open").expect("the way with no window");
    is_said_in_order(
        &in_a_line(in_pinax),
        &[
            "Make a new brain",
            "`Your brain is ready`",
            "connects their agents",
            "starts the reminders",
            "they choose there",
            "`Go to your day`",
            "Do not ask about either again",
        ],
    );
    let part = under(&text, "7. Connect the agents");
    let (after_the_screens, asked_in_the_chat) =
        part.split_once("**Ask in the chat about each of these").expect("who did not follow the screens");
    let said = in_a_line(after_the_screens);
    is_said_in_order(
        &said,
        &[
            "`Your brain is ready`",
            "Ask about neither",
            "`pinax setup`",
            "what is left",
            "Ask about the app alone",
            "`pinax setup --yes --app --no-reminders`",
            "When the look says that it would write an agent's folder",
            "left the agents out",
            "run nothing",
        ],
    );
    assert!(!text.contains("Connect it to this computer"), "no screen of the first start is called that: {text}");
    assert!(asked_in_the_chat.contains("**The reminders.**"), "they are asked for where no screen did");
    assert_eq!(blocks(after_the_screens), ["pinax setup"], "the look, and what is run is said in a line");
    let runs: Vec<&str> = after_the_screens.split('`').filter(|code| code.starts_with("pinax setup --")).collect();
    assert!(runs.iter().all(|run| run.contains("--no-reminders")), "each leaves the reminders as they are: {runs:?}");

    let s = sandbox().with_timers().with_curl().with_hc();
    s.pinax_at_a_terminal(&["setup", "--no-reminders"], &["y", "n"]).ok();
    for run in runs {
        s.pinax(&run.split(' ').skip(1).collect::<Vec<_>>()).ok();
    }
    assert!(s.home().join(APP).is_dir(), "the app is there");
    assert_eq!(s.timers().running(), None, "and the reminders the person left out are not");

    let left_out = sandbox().with_timers();
    let look = left_out.pinax(&["setup"]).code(2).stdout;
    assert!(look.contains("Claude Code: ") && look.contains("would be written"), "as the text tells it by: {look}");
}

#[test]
fn ac257e_the_system_s_own_window_asks_for_the_password_and_a_terminal_is_for_where_there_is_none() {
    let text = text_for_an_agent();
    let part = in_a_line(under(&text, PASSWORD));
    is_said_in_order(
        &part,
        &[
            "say what it does",
            "`sudo -n true`",
            "`pkexec --disable-internal-agent` in place of each `sudo`",
            "window",
            "126",
            "127",
            "**On a Mac,**",
            "osascript",
            "with administrator privileges",
            "Only then, where no window comes",
            IN_A_TERMINAL,
        ],
    );
    assert_eq!(part.matches(IN_A_TERMINAL).count(), 1, "on either system a terminal comes last: {part}");
    assert!(part.contains("Never ask for this password") && part.contains("never pass one"), "{part}");

    let installs = in_a_line(under(&text, "3. Install Pinax"));
    let homebrew = "https://github.com/Homebrew/brew/releases/latest/download/Homebrew.pkg";
    is_said_in_order(&installs, &["Mac with no Homebrew", AGREED, homebrew, "open ", "Installer", "password"]);
    is_said_in_order(&installs, &["https://nixos.org/nix/install", "sudo sh ", "--daemon --yes"]);
    let makers = ["https://github.com/dedsm/pinax/", "https://github.com/Homebrew/brew/", "https://nixos.org/nix/"];
    let fetched: Vec<_> =
        codes(under(&text, "3. Install Pinax")).into_iter().filter(|code| code.contains("curl ")).collect();
    assert_eq!(fetched.len(), makers.len(), "{fetched:?}");
    assert!(fetched.iter().all(|line| makers.iter().any(|maker| line.contains(maker))), "{fetched:?}");
}

#[test]
fn ac257e_the_leave_the_app_needs_on_an_ubuntu_is_told_first_and_given_through_the_system_s_window() {
    let text = text_for_an_agent();
    let said = in_a_line(under(&text, "7. Connect the agents"));
    let (_, said) = said.split_once("**When the app needs leave on an Ubuntu,**").expect("the leave");
    let (with_setup, with_home_manager) = said.split_once("**With Home Manager,**").expect("and Home Manager's");
    let runs = "run it as \"The administrator's password\" says";
    is_said_in_order(with_setup, &["say what it does", "a harmful program", "Once they agree", runs]);
    is_said_in_order(
        with_home_manager,
        &["Say what they do", "advise against it", "Once they agree, run them the same way"],
    );
}

#[test]
fn ac257e_ac262e_but_for_no_window_a_terminal_is_for_gpg_a_password_manager_and_the_store_s_password_alone_and_the_text_says_why()
 {
    let text = text_for_an_agent();
    let sent: Vec<_> = text.split("\n\n").flat_map(|part| part.split("\n- ")).map(in_a_line).collect();
    let sent: Vec<_> = sent.into_iter().filter(|part| part.contains(IN_A_TERMINAL)).collect();
    let asks = ["gpg", "GPG", "password manager", "where no window comes", "six words"];
    let is_one = |part: &String| asks.iter().any(|by| part.contains(by));
    assert!(sent.len() > 3 && sent.iter().all(is_one), "{sent:#?}");
    let key = in_a_line(under(&text, "The key: what always holds"));
    is_said_in_order(&key, &[IN_A_TERMINAL, "ask for their password in the terminal they run in", "pass through you"]);
    let password =
        ["The store's password is typed by the person alone", "in Pinax's own window", "Never ask for it", "six words"];
    is_said_in_order(&key, &password);
}
