use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use pinax_spec::changing::answers;
use pinax_spec::filmed::{CAPTURED, DAY, JUDGED, WALKS, store, walk};
use pinax_spec::inbox::is_there;
use pinax_spec::reading::{SHAPES, reads_well};
use pinax_spec::site::{BASE, REFERENCE, SITE, Site, address, page, pages, planted, published, published_with, site_check, steps_of, videos_of, yaml_edited, yaml_read};
use pinax_spec::walking::step;
use pinax_spec::{Client, Sandbox, bin, checkout, path_of_meeting};
use pinax_spec::waiting::{Part, Reading, at, field, focus_where, page_text, script, text_of, texts, the_page, the_session};
use serde_json::{Value, json};

const NOW: &str = "2027-01-11T09:00:00Z";

const THE_DAY: &str = "Monday 11 January";

const FIRST_STORE: &str = "tutorials/your-first-store.mdx";

const ONE_TO_ONE: &str = "guides/hold-a-one-to-one.mdx";

const PARTS: [&str; 4] = ["Tutorials", "How-to guides", "Reference", "Explanation"];

const FOLDERS: [&str; 4] = ["tutorials/", "guides/", "reference/", "explanation/"];

const COMMANDS: &str = "reference/commands.md";

const WAITING: &str = "site/unnamed.yaml";

const WORKFLOW: &str = ".github/workflows/site.yml";

fn sandbox() -> Sandbox {
    Sandbox::new().at(NOW)
}

const PICTURES: &str = "(async (within) => {
    const shown = [...document.querySelectorAll(within)].filter((at) => at.checkVisibility());
    for (const at of shown) {
        at.loading = 'eager';
        await at.decode().catch(() => {});
    }
    return shown.filter((at) => at.naturalWidth > 600).map((at) => `${new URL(at.src).pathname}: ${at.alt}`);
})";

fn pictures(within: &str) -> Reading<Vec<String>> {
    texts(&format!("{PICTURES}({within:?})"))
}

#[test]
fn ac185a_the_front_page_says_what_pinax_is_and_leads_to_what_it_does() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    site.opened(client, BASE, "light", (1440, 900));
    client.offers("heading", "Pinax");
    let said = "document.querySelector('h1').parentElement.innerText.split('\\n').slice(1).join(' ').trim()";
    client.waits_for(text_of(said), "what Pinax is, in two sentences", |said| {
        let sentences = said.split_inclusive(['.', '?', '!']).filter(|sentence| !sentence.trim().is_empty()).count();
        (sentences, said.ends_with('.')) == (2, true)
    });

    let does = script(
        "[...document.querySelectorAll('main li')].filter((at) => at.querySelector('img'))
            .map((at) => [at.innerText.trim(), ...[...at.querySelectorAll('a')].map((link) => link.pathname)])",
    );
    let does = does.map(|does| serde_json::from_value::<Vec<Vec<String>>>(does).expect("what Pinax does"));
    let does = client.waits_for(does, "a list of what Pinax does, each with its words and one link", |does| {
        does.len() >= 4 && does.iter().all(|one| !one[0].is_empty() && one.len() == 2)
    });
    let known: Vec<String> = pages().iter().map(|page| address(page)).collect();
    for one in &does {
        assert!(known.contains(&one[1]) && one[1] != BASE, "each leads to its page: {one:?}");
    }
    let leads: BTreeSet<_> = does.iter().map(|one| &one[1]).collect();
    assert_eq!(leads.len(), does.len(), "each its own page: {does:?}");
    client.waits_for(pictures("main li img"), "a picture for each, its own, that says what it shows", |shown| {
        let is_told = |shown: &String| shown.split_once(": ").is_some_and(|(_, says)| says.len() > 20);
        let apart: BTreeSet<_> = shown.iter().collect();
        (shown.len(), apart.len()) == (does.len(), does.len()) && shown.iter().all(is_told)
    });
    assert_eq!(client.complaints(), Vec::<String>::new());
    let canonical = format!("<link rel=\"canonical\" href=\"{SITE}{BASE}\"");
    assert!(site.file("index.html").contains(&canonical), "it is built for its own address");

    for (button, to) in [("Make your first store", FIRST_STORE), ("See the guides", ONE_TO_ONE)] {
        site.opened(client, BASE, "light", (1440, 900));
        client.follow(button);
        client.until(&format!("location.pathname === {:?} && document.querySelector('h1')", address(to)));
        assert_eq!(client.complaints(), Vec::<String>::new(), "{button}");
    }
}

#[test]
fn ac185b_the_first_store_has_a_goal_a_project_and_its_day_in_the_browser() {
    let s = sandbox();
    let page = page(FIRST_STORE);
    s.follows(FIRST_STORE, &page);
    let held = s.pinax(&["q", "--json"]).ok().json();
    let pages = held.as_array().expect("the pages").clone();
    let titled = |kind: &str| -> Vec<String> {
        let of_it = pages.iter().filter(|page| page["kind"] == kind);
        of_it.map(|page| page["title"].as_str().expect("a title").to_owned()).collect()
    };
    let (goals, projects) = (titled("goal"), titled("project"));
    assert_eq!((goals.len(), projects.len()), (1, 1), "{goals:?} {projects:?}");
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all of it is committed");

    assert!(page.contains("\npinax web\n"), "the page has the command that opens the day, on a line of its own");
    let web = s.serve(&[]);
    let client = &mut s.client();
    client.open(web.address());
    client.shows(THE_DAY);
    client.shows(&projects[0]);
    assert!(page.contains("under **In focus**"), "the page says where the project is");
    client.offers("heading", "In focus");
    let text = client.waits_for(page_text(), "with what is in focus", |text| text.contains("In focus"));
    assert!(!text.contains("Soon"), "and it is there: {text}");
    client.shows(&goals[0]);
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac185c_each_command_a_page_shows_does_and_prints_what_the_page_says() {
    for name in pages() {
        sandbox().follows(&name, &page(&name));
    }
    let first = page(FIRST_STORE);
    let shown = "goals/half-marathon.md\n";
    assert!(first.contains(shown), "the page shows what a command prints");
    let fails = |page: String| {
        let s = sandbox();
        catch_unwind(AssertUnwindSafe(|| s.follows("a page that says something untrue", &page))).is_err()
    };
    assert!(fails(first.replacen(shown, "goals/marathon.md\n", 1)), "it prints something else");
    assert!(fails(first.replacen("```console\n", "```console\n$ no-such-program\n", 1)), "no such program");
    assert!(fails(first.replacen("$ pinax init", "$ pinax innit", 1)), "no such command");
}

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
    let marked: Vec<_> = pages().into_iter().flat_map(|name| not_run(&page(&name)).into_iter().map(move |one| (name.clone(), one))).collect();
    assert!(marked.iter().any(|(name, (command, _))| name == FIRST_STORE && command == "pinax web"), "{marked:?}");
    for (name, (command, reason)) in &marked {
        let listed = |line: &str| [name, command, reason].iter().all(|part| line.contains(part.as_str()));
        assert!(!reason.trim().is_empty() && said.lines().any(listed), "{name}: {command}: {reason}\n{said}");
    }
    for (name, planted_as) in [
        (FIRST_STORE, "```sh\npinax day\n```\n"),
        (ONE_TO_ONE, "```bash\npinax day\n```\n"),
        ("explanation/why-plain-files.md", "```sh unrun=\"\"\npinax day\n```\n"),
        ("index.mdx", "```console frame=\"none\"\n$ pinax day\n```\n"),
        (FIRST_STORE, "```\n$ pinax day\n```\n"),
        (ONE_TO_ONE, "1. A step\n\n   ```console\n   $ pinax day\n   ```\n"),
        (FIRST_STORE, "```console\n$ pinax day\n...\n```\n"),
        (ONE_TO_ONE, "```console\n$ pinax day\npinax day — [..]\n```\n"),
        (FIRST_STORE, "> ```sh\n> pinax day\n> ```\n"),
        ("index.mdx", "````\n```console\n$ pinax day\n```\n````\n"),
        (ONE_TO_ONE, "Then run `pinax day`.\n"),
        ("index.mdx", "Run: **`pinax day`**.\n"),
        ("explanation/why-plain-files.md", "Run the command [`pinax day`](/pinax/reference/commands/).\n"),
        (FIRST_STORE, "```console\n$ pinax day\n"),
    ] {
        let file = format!("site/src/content/docs/{name}");
        let s = sandbox();
        let root = planted(&s, |root| {
            let text = fs::read_to_string(root.join(&file)).expect("a page");
            fs::write(root.join(&file), format!("{text}\n{planted_as}")).expect("a command planted");
        });
        let (code, said) = site_check("site", &[], &root);
        assert_eq!(code, Some(1), "{planted_as}: {said}");
        assert!(said.lines().any(|line| line.contains(name) && line.contains("pinax day")), "{planted_as}: {said}");
    }
}

fn section<'p>(page: &'p str, heading: &str) -> &'p str {
    let from = page.split_once(&format!("\n## {heading}\n")).map(|(_, rest)| rest);
    let from = from.unwrap_or_else(|| panic!("expected a part {heading:?} in the reference"));
    from.split("\n## ").next().expect("the part")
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
        let names = listed.filter_map(|line| line.strip_prefix("  ")?.split(' ').next().filter(|name| !name.is_empty()));
        names.filter(|name| *name != "help").map(str::to_owned).collect()
    };
    let reference = page(COMMANDS);
    let commands = commands_of(&[]);
    assert!(commands.len() > 30, "{commands:?}");
    for command in &commands {
        let part = section(&reference, &format!("`pinax {command}`"));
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
    let core = core.filter(|(name, _)| name.chars().all(|c| c.is_ascii_alphanumeric())).map(|(name, _)| name.to_owned());
    let schema = manual(".agents/rules/schema.md");
    let rows = schema.split("| Field |").nth(1).expect("the table of fields").lines().skip(2);
    let rows = rows.take_while(|line| line.starts_with("| `")).filter_map(|line| line.split('`').nth(1).map(str::to_owned));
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

#[test]
fn ac185e_a_one_to_one_is_held_as_the_guide_says_from_opening_it_to_closing_it() {
    let s = sandbox();
    let guide = page(ONE_TO_ONE);
    let is_made_up = |line: &str| line.starts_with("$ ") && (line.contains("n-2cb487") || line.contains("2027"));
    assert!(!guide.lines().any(is_made_up), "no reader has the name or the day of the test's own meeting to type");
    s.follows(ONE_TO_ONE, &guide);

    let web = s.serve(&[]);
    let film = walk("hold-a-one-to-one");
    let client = &mut film.begins(&s, web.address(), THE_DAY);
    film.is_walked(client, ONE_TO_ONE, &guide);
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2027-01-18  planned") && held.contains("2027-01-11  held"), "the next one is ready: {held}");

    let site = Site::built();
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.offers("heading", "Hold a 1:1");
    let shown = films(client);
    assert!(shown.len() == 1 && shown[0].src.ends_with("/hold-a-one-to-one.webm"), "its screen, at work: {shown:?}");
    let asks = texts("[...document.querySelectorAll('main blockquote')].map((at) => at.innerText.trim())");
    client.waits_for(asks, "what to tell the agent", |asks| asks.iter().any(|asked| asked.contains("Ines")));
    client.waits_for(page_text(), "with who is told it", |text| text.to_lowercase().contains("tell your agent"));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[track_caller]
fn refused(says: &[&str], edit: impl FnOnce(&Path)) {
    let s = sandbox();
    let (code, said) = site_check("site", &[], &planted(&s, edit));
    assert_eq!(code, Some(1), "{said}");
    for says in says {
        assert!(said.contains(says), "expected {says:?} in:\n{said}");
    }
}

#[track_caller]
fn on_the_list(says: &str, edit: &str) {
    refused(&[says], |root| yaml_edited(root, WAITING, edit));
}

#[test]
fn ac185f_a_command_or_a_screen_no_page_names_is_on_the_list_and_one_with_a_page_is_not() {
    let (code, said) = site_check("site", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    on_the_list("the command pinax hook is named by no page", "delete held.commands['pinax hook']");
    on_the_list("the command pinax rotate-log is named by no page", "delete held.commands['pinax rotate-log']");
    on_the_list("the screen shut is named by no page", "delete held.screens.shut");
    on_the_list(&format!("the command pinax meet has a page, {ONE_TO_ONE}"), "held.commands['pinax meet'] = 'ST191'");
    on_the_list("the screen page has a page, ", "held.screens.page = 'ST191'");
    on_the_list("no command pinax juggle", "held.commands['pinax juggle'] = 'ST191'");
    on_the_list("no screen juggling", "held.screens.juggling = 'ST191'");
    on_the_list("the screen terminal has a page, index.mdx", "held.screens.terminal = 'ST191'");
    on_the_list("the command pinax hook has no story and no reason", "held.commands['pinax hook'] = ''");
    on_the_list("the screen shut has no story and no reason", "held.screens.shut = null");
}

#[test]
fn ac185g_a_link_to_nothing_and_a_page_in_none_of_the_four_parts_are_refused() {
    let gone = ["/pinax/guides/juggle/", "/pinax/tutorials/your-first-store/#no-such-part", "/pinax/gone/", "../nowhere/", "#gone"];
    let gone_from_the_front = "/pinax/guides/gone-from-the-front/";
    refused(&[&gone[..], &[ONE_TO_ONE, gone_from_the_front]].concat(), |root| {
        let docs = root.join("site/src/content/docs");
        let guide = fs::read_to_string(docs.join(ONE_TO_ONE)).expect("the guide");
        let links = format!(
            "[one]({}) [another]({}) <a href=\"{}\">a third</a> [near]({}) [here]({})",
            gone[0], gone[1], gone[2], gone[3], gone[4]
        );
        fs::write(docs.join(ONE_TO_ONE), format!("{guide}\n{links}\n")).expect("links to nothing");
        let front = fs::read_to_string(docs.join("index.mdx")).expect("the front page");
        let button = format!("link: {}", address(ONE_TO_ONE));
        assert!(front.contains(&button), "{front}");
        let front = front.replacen(&button, &format!("link: {gone_from_the_front}"), 1);
        fs::write(docs.join("index.mdx"), front).expect("a button to nothing");
    });
    refused(&["stray.md", "notes/more.md"], |root| {
        let docs = root.join("site/src/content/docs");
        fs::create_dir_all(docs.join("notes")).expect("a fifth part");
        for page in ["stray.md", "notes/more.md"] {
            fs::write(docs.join(page), "---\ntitle: Stray\ndescription: Nowhere.\n---\n\nText.\n").expect("a page");
        }
    });
    for page in pages() {
        assert!(page == "index.mdx" || FOLDERS.iter().any(|part| page.starts_with(part)), "{page} is in a part");
    }
    let s = sandbox();
    let client = &mut s.client();
    Site::built().opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    let parts = "[...document.querySelectorAll('nav[aria-label=Main] summary')].map((at) => at.innerText.trim())";
    client.has(script(parts).called("the four parts, in their order"), json!(PARTS));
}

const PAINTED: [(&str, &str, &str); 7] = [
    ("body", "backgroundColor", "bgColor-default"),
    ("h1", "color", "fgColor-default"),
    ("main .sl-markdown-content p a", "color", "fgColor-accent"),
    (".hero a.primary", "backgroundColor", "button-primary-bgColor-rest"),
    (".sidebar-pane", "backgroundColor", "bgColor-muted"),
    ("main .expressive-code pre", "backgroundColor", "bgColor-muted"),
    ("header.header", "borderBottomColor", "borderColor-default"),
];

const PAINT: &str = "((at, paints) => {
    const found = document.querySelector(at);
    return found ? getComputedStyle(found)[paints] : null;
})";

const SYSTEM: &str = "web/node_modules/@primer/primitives/dist/css/functional/themes";

fn colour(scheme: &str, name: &str) -> String {
    let theme = checkout().join(SYSTEM).join(format!("{scheme}.css"));
    let theme = fs::read_to_string(theme).expect("the design system's colours");
    let line = theme.lines().find_map(|line| line.trim().strip_prefix(&format!("--{name}: ")));
    let hex = line.and_then(|line| line.split(';').next()).unwrap_or_else(|| panic!("{name} in {scheme}"));
    if let Some(other) = hex.strip_prefix("var(--").and_then(|rest| rest.strip_suffix(')')) {
        return colour(scheme, other);
    }
    let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("a colour");
    format!("rgb({}, {}, {})", part(1), part(3), part(5))
}

#[track_caller]
fn reads_well_in(shape: (&str, u32)) {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    let mut seen = BTreeSet::new();
    for page in pages() {
        site.opened(client, &address(&page), shape.0, (shape.1, 900));
        client.offers("heading", title(&page).as_str());
        reads_well(client, &page, shape);
        for (at, paints, name) in PAINTED {
            let expected = json!(colour(shape.0, name));
            let painted = script(&format!("{PAINT}({at:?}, {paints:?})")).called(format!("{page} in {}: {at}", shape.0));
            let painted = client.waits_for(painted, &format!("{expected}, or not there"), |painted| {
                painted.is_null() || *painted == expected
            });
            if !painted.is_null() {
                seen.insert(at);
            }
        }
        assert_eq!(client.complaints(), Vec::<String>::new(), "{page} in {}", shape.0);
    }
    assert_eq!(seen.len(), PAINTED.len(), "each is somewhere on the site: {seen:?}");
}

#[test]
fn ac185h_the_site_is_in_the_design_system_s_colours_and_reads_well_in_the_first_shape() {
    reads_well_in(SHAPES[0]);
}

#[test]
fn ac185h_the_site_is_in_the_design_system_s_colours_and_reads_well_in_the_second_shape() {
    reads_well_in(SHAPES[1]);
}

#[test]
fn ac185h_nothing_scrolls_sideways_on_a_phone() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for page in pages() {
        site.opened(client, &address(&page), "light", (390, 844));
        client.stands_still();
        client.has(script(SIDEWAYS).called(format!("{page}: what scrolls sideways, or is cut, on a phone")), json!([]));
    }
}

const SIDEWAYS: &str = "[document.documentElement, ...document.querySelectorAll('body *')]
    .filter((at) => at.checkVisibility() && at.clientWidth > 1 && at.scrollWidth > at.clientWidth + 1)
    .filter((at) => at === document.documentElement || getComputedStyle(at).overflowX !== 'visible')
    .map((at) => `${at.outerHTML.slice(0, 120)}: ${at.scrollWidth} in ${at.clientWidth}`)";

#[track_caller]
fn title(name: &str) -> String {
    let text = page(name);
    let title = text.lines().find_map(|line| line.strip_prefix("title: ")).expect("a title");
    title.trim_matches(['"', '\'']).to_owned()
}

const REACHED: &str = "(() => {
    const all = [...document.querySelectorAll('a[href], button, select, summary, input, [onclick], [role=\"button\"]')]
        .filter((at) => at.checkVisibility({ visibilityProperty: true }) && !at.disabled && !at.closest('[inert]'));
    globalThis.reached ??= new Set();
    const at = document.activeElement;
    if (at !== document.body) globalThis.reached.add(at);
    return all.filter((one) => !globalThis.reached.has(one)).map((one) => one.outerHTML.slice(0, 120));
})()";

#[track_caller]
fn walked_with_tab(client: &mut Client, page: &str) {
    let reached = texts(REACHED).called(format!("{page}: what is reached"));
    let there = client.waits_for(reached, "more than five", |there| there.len() > 5);
    for _ in 0..there.len() + 5 {
        #[expect(clippy::disallowed_methods, reason = "a walk of the keyboard: Tab goes from wherever the focus is")]
        client.press("Tab");
        client.does(REACHED);
    }
    client.has(script(REACHED).called(format!("{page}: what Tab never comes to")), json!([]));
}

#[test]
fn ac185h_everything_on_a_page_is_reached_with_the_keyboard() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for page in pages() {
        site.opened(client, &address(&page), "light", (1440, 900));
        client.stands_still();
        walked_with_tab(client, &page);
    }
    site.opened(client, &address(ONE_TO_ONE), "dark", (390, 844));
    client.stands_still();
    let menu = "document.activeElement.matches('button') && document.activeElement.innerText.trim() === 'Menu'";
    #[expect(clippy::disallowed_methods, reason = "a walk of the keyboard: Tab goes from wherever the focus is, and has moved it once it is answered")]
    for _ in 0..10 {
        if client.eval(menu) == json!(true) {
            break;
        }
        client.press("Tab");
    }
    client.press_on(&focus_where(menu), "Enter");
    client.until("document.querySelector('.sidebar-pane a[aria-current=page]').checkVisibility({ visibilityProperty: true })");
    walked_with_tab(client, "the menu on a phone");
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.stands_still();
    client.until("document.querySelector('site-search input')");
    client.press_on(&the_page(), "Control+k");
    client.type_on(&at("dialog[open] input"), "half marathon");
    client.until(&format!("document.querySelector('dialog[open] a[href*={:?}]')", address(FIRST_STORE)));
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac185i_the_site_s_workflow_alone_may_publish_and_only_after_a_merge() {
    let (code, said) = site_check("site", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    let (ci, mac) = (".github/workflows/ci.yml", ".github/workflows/mac-package.yml");
    let changed = |file: &'static str, says: &str, edit: &str| refused(&[file, says], |root| yaml_edited(root, file, edit));
    changed(ci, "pages: write", "held.permissions.pages = 'write'");
    changed(ci, "id-token: write", "held.jobs.linux.permissions = { 'id-token': 'write' }");
    changed(mac, "pages: write", "held.jobs.package.permissions = { pages: 'write' }");
    changed(mac, "write-all", "held.permissions = 'write-all'");
    changed(mac, "says no permissions", "delete held.permissions");
    refused(&[".github/workflows/other.yml", "pages: write"], |root| {
        let other = "on: push\npermissions: { pages: write }\njobs: {}\n";
        fs::write(root.join(".github/workflows/other.yml"), other).expect("another workflow");
    });
    for event in ["pull_request", "pull_request_target", "workflow_dispatch", "schedule", "workflow_run"] {
        changed(WORKFLOW, &format!("runs on {event}"), &format!("held.on.{event} = {{}}"));
    }
    changed(WORKFLOW, "more than main", "held.on.push.branches.push('other')");
    changed(WORKFLOW, "more than main", "delete held.on.push.branches");
    for path in ["site/**", "web/**", "crates/**"] {
        let edit = format!("held.on.push.paths = held.on.push.paths.filter((path) => path !== {path:?})");
        changed(WORKFLOW, path, &edit);
    }
    for required in ["check (linux, nix)", "loop tests (linux, 1/1)", "check (macos, 1/2)", "package (linux)"] {
        changed(WORKFLOW, required, &format!("Object.values(held.jobs)[0].name = {required:?}"));
    }
    let without = |step: &str| {
        format!("for (const job of Object.values(held.jobs)) job.steps = job.steps.filter((step) => !(step.run || step.uses || '').includes({step:?}))")
    };
    for step in ["scripts/dev site", "actions/upload-pages-artifact", "actions/deploy-pages"] {
        changed(WORKFLOW, step, &without(step));
    }
    changed(ci, "of no pull request", "delete held.on.pull_request");
    changed(ci, "of no pull request", &without("scripts/dev check"));
}

#[derive(Debug)]
struct Film {
    src: String,
    poster: String,
    says: String,
}

const FILMS: &str = "(async () => {
    const all = [...document.querySelectorAll('main video')].filter((at) => at.checkVisibility());
    const first = async (at) => {
        const poster = new Image();
        poster.src = at.poster;
        await poster.decode().catch(() => {});
        return poster.naturalWidth === at.width && poster.naturalHeight === at.height && at.width > 1000;
    };
    return Promise.all(all.map(async (at) => [
        new URL(at.src).pathname, new URL(at.poster).pathname, at.ariaLabel ?? '',
        `${at.controls} ${at.muted} ${at.autoplay} ${await first(at)}`,
    ]));
})()";

#[track_caller]
fn films(client: &mut Client) -> Vec<Film> {
    let found = script(FILMS).called("the videos of the page");
    let found = found.map(|found| serde_json::from_value::<Vec<[String; 4]>>(found).expect("the videos of the page"));
    let wanted = "there, each played when asked, with no sound, its first screen drawn until then, and saying what it shows";
    let found = client.waits_for(found, wanted, |found| {
        !found.is_empty() && found.iter().all(|[_, _, says, is]| is == "true true false true" && says.len() > 20)
    });
    found.into_iter().map(|[src, poster, says, _]| Film { src, poster, says }).collect()
}

#[test]
fn ac188a_the_front_page_has_the_tour_where_the_day_was_and_its_steps_closed_under_it() {
    let s = sandbox();
    let client = &mut s.client();
    let site = Site::built();
    site.opened(client, BASE, "light", (1440, 900));
    let shown = films(client);
    let is_recorded = WALKS.iter().any(|walk| site.has(&format!("videos/{}.webm", walk.name)));
    assert!(site.has("videos/tour.png") && !is_recorded, "a build that is not published records none");
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((shown[0].src.as_str(), shown[0].poster.as_str()), ("/pinax/videos/tour.webm", "/pinax/videos/tour.png"));
    let first = "document.querySelector('main :is(img, video)').matches('video')";
    client.has(script(first).called("it comes before every picture"), true);
    let under = "document.querySelector('main video + details')";
    let summary = format!("{under}?.querySelector('summary').innerText.trim()");
    client.has(script(&summary).called("under it"), "What the tour shows");
    let steps = format!("[...{under}.querySelectorAll('ol > li')].filter((at) => at.checkVisibility()).map((at) => at.innerText)");
    client.has(script(&steps).called("closed at first"), json!([]));
    client.click("What the tour shows");
    client.until(&format!("{under}.open"));
    let steps = client.waits_for(texts(&steps), "a short list", |steps| (4..=9).contains(&steps.len()));
    let mut from = 0;
    for part in ["Today", "1:1", "Close the meeting", "New task", "tick", "Inbox"] {
        let found = steps[from..].iter().position(|step| step.contains(part));
        from += found.unwrap_or_else(|| panic!("no step with {part:?} after the {from} first: {steps:?}"));
    }
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac188a_ac188b_the_tour_holds_a_one_to_one_finishes_a_task_and_empties_the_inbox_by_its_steps() {
    let s = store();
    let notes = || s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert!(notes() > 1, "there is something to empty");
    let web = s.serve(&[]);
    let film = walk("tour");
    let client = &mut film.begins(&s, web.address(), DAY);
    film.is_walked(client, "index.mdx", &page("index.mdx"));
    client.shows("Nothing is waiting");
    assert_eq!(notes(), 0, "the Inbox is empty");
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2026-12-24  held") && held.contains("2026-12-31  planned"), "{held}");
    let done = fs::read_dir(s.tasks_folder().join("done")).expect("the finished tasks").flatten();
    let done: Vec<String> = done.map(|task| fs::read_to_string(task.path()).expect("a task")).collect();
    assert!(done.len() == 1 && done[0].contains("Order the winter gloves"), "added, then finished: {done:?}");
}

#[test]
fn ac188b_a_video_goes_by_the_steps_of_its_page_and_every_video_has_a_walk() {
    let on_pages: BTreeSet<(String, String)> = pages()
        .into_iter()
        .flat_map(|name| videos_of(&page(&name)).into_iter().map(|video| (video.to_owned(), name.clone())).collect::<Vec<_>>())
        .collect();
    let walks = WALKS.map(|walk| walk.name);
    assert_eq!(on_pages.iter().map(|(video, _)| video.as_str()).collect::<Vec<_>>(), walks, "each video is a walk, on one page");
    assert!(on_pages.contains(&("hold-a-one-to-one".to_owned(), ONE_TO_ONE.to_owned())), "{on_pages:?}");

    let wrapped = "1. Open **Today**, then\n**What\nchanged**.\n   - Not **Inbox**?\n2. Look.\n\n```\n3. **Code**\n```\n\n- **No step**\n";
    let named = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(steps_of(wrapped), [(1, named(&["Today", "What changed", "Inbox"])), (2, named(&[]))], "as a reader sees them");

    let s = store();
    let web = s.serve(&[]);
    let film = walk("hold-a-one-to-one");
    let guide = page(ONE_TO_ONE);
    let client = &mut film.begins(&s, web.address(), DAY);
    let last = guide.lines().rfind(|line| line.starts_with("6. ")).expect("the last step");
    let unnamed = guide.replacen("5. Press **Close the meeting**.", "5. Close it.", 1);
    let walked = catch_unwind(AssertUnwindSafe(|| film.is_walked(client, ONE_TO_ONE, &unnamed)));
    let why = walked.expect_err("a step that names nothing").downcast::<String>().expect("why");
    assert!(why.contains(ONE_TO_ONE) && why.contains("step 5 names nothing"), "{why}");
    let one_more = guide.replacen(last, &format!("{last}\n7. Press **Juggle**."), 1);
    let walked = catch_unwind(AssertUnwindSafe(|| film.is_walked(client, ONE_TO_ONE, &one_more)));
    let why = walked.expect_err("a step the video does not take").downcast::<String>().expect("why");
    assert!(why.contains(ONE_TO_ONE) && why.contains("step 7, “Juggle”"), "it was walked to the last step, and one was left: {why}");
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2026-12-24  held") && held.contains("2026-12-31  planned"), "{held}");
    assert!(is_there(&s, "resources/n-2cb487/2026-12-31-n-2cb487.md"));

    Site::built().opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    let shown = films(client);
    assert_eq!(shown[0].poster, "/pinax/videos/hold-a-one-to-one.png", "{}", shown[0].says);
    let around = script(
        "(() => {
            const at = document.querySelector('main video');
            const steps = [...document.querySelectorAll('main ol')].filter((list) => list.compareDocumentPosition(at) & Node.DOCUMENT_POSITION_FOLLOWING);
            return [steps.at(-1).querySelectorAll('li').length, at.nextElementSibling.innerText.startsWith('The next meeting')];
        })()",
    );
    client.has(around.called("where the picture was, under the steps"), json!([6, true]));
}

const FIRST_WALKED: &str = "guides/add-date-and-finish-tasks.mdx";

const EACH_DAY: [(&str, &str); 4] = [
    ("add-date-and-finish-tasks", "Remind me to"),
    ("empty-the-inbox", "my Inbox"),
    ("find-a-page-and-see-what-changed", "What changed"),
    ("work-with-an-agent", "Make that the next step"),
];

#[track_caller]
fn walked(s: &Sandbox, name: &str) {
    let guide = format!("guides/{name}.mdx");
    let web = s.serve(&[]);
    let film = walk(name);
    film.is_walked(&mut film.begins(s, web.address(), DAY), &guide, &page(&guide));
}

#[test]
fn ac186a_a_task_is_added_dated_put_under_a_page_and_finished_as_the_guide_says() {
    let s = store();
    walked(&s, "add-date-and-finish-tasks");
    let done = fs::read_dir(s.tasks_folder().join("done")).expect("the finished tasks").flatten();
    let done: Vec<String> = done.map(|task| fs::read_to_string(task.path()).expect("a task")).collect();
    let has = |line: &str| done[0].lines().any(|held| held == line);
    assert!(done.len() == 1 && done[0].contains("Order the winter gloves"), "{done:?}");
    assert!(has("due = 2027-01-04") && has("project = \"drills\""), "on the day it was moved to, under its page: {done:?}");
}

#[test]
fn ac186a_the_inbox_is_emptied_as_the_guide_says_each_note_in_its_place() {
    let s = store();
    walked(&s, "empty-the-inbox");
    let left = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert_eq!(left, 0, "the Inbox is empty");
    let log = s.read("log.md");
    let is_told = |page: &str, words: &str| log.lines().any(|line| line.contains(page) && line.contains(words));
    assert!(is_told("[[berth]]", "test credentials on Monday"), "in the page's history: {log}");
    assert!(is_told("[[test-the-planner-in-halmsund]]", "for two weeks"), "a project of its own: {log}");
    assert!(is_there(&s, "projects/test-the-planner-in-halmsund.md") && !log.contains("coffee"), "one is taken off: {log}");
}

#[test]
fn ac186a_a_page_is_found_and_what_changed_is_read_as_the_guide_says() {
    let s = store();
    let changed = |s: &Sandbox| {
        let web = s.serve(&[]);
        let rows = web.asked_by(s).get("/api/list?of=changed")["changed"]["unseen"]["rows"].clone();
        let rows = rows.as_array().expect("what is not seen yet").iter();
        rows.map(|row| json!([row["path"], row["when"]])).collect::<Vec<_>>()
    };
    let both = [json!(["projects/berth.md", "today, 07:55"]), json!(["projects/drills.md", "today, 07:55"])];
    assert_eq!(changed(&s), both, "two pages changed since they were seen");
    walked(&s, "find-a-page-and-see-what-changed");
    assert!(changed(&s).is_empty(), "one was read, the other marked as seen");
}

#[test]
fn ac186a_an_agent_works_on_a_page_then_on_a_task_as_the_guide_says() {
    let s = store();
    walked(&s, "work-with-an-agent");
    let route = s.read("projects/route.md");
    assert!(route.contains("next: test it at Halmsund for two weeks in January"), "the agent wrote it: {route}");
    assert_eq!(s.git(&["status", "--porcelain", "--", "projects"]).ok().stdout, "", "and committed it");
    assert!(s.terminals().is_empty(), "its session is ended");
}

const ITS_AGENT: &str = "Have your agent do it";

const TO_THE_AGENT: &str = "(under) => {
    const headings = [...document.querySelectorAll('main h2')];
    const heading = headings.find((at) => at.innerText.trim() === under);
    const above = (at) => headings.findLast((one) => one.compareDocumentPosition(at) & Node.DOCUMENT_POSITION_FOLLOWING);
    return [...document.querySelectorAll('main blockquote')]
        .filter((at) => heading && above(at) === heading)
        .map((at) => at.innerText.trim());
}";

#[track_caller]
fn tells_the_agent(client: &mut Client, guide: &str, heading: &str, asked: &[&str]) {
    let told = texts(&format!("({TO_THE_AGENT})({heading:?})")).called(format!("{guide}: what to tell the agent"));
    client.waits_for(told, &format!("with {asked:?}"), |told| {
        asked.iter().all(|asked| told.iter().any(|said| said.contains(asked)))
    });
}

const PART: &str = "document.querySelector('nav[aria-label=Main] a[aria-current=page]')?.closest('details').querySelector('summary').innerText.trim()";

#[track_caller]
fn is_in_its_part(site: &Site, client: &mut Client, name: &str, part: &str) {
    site.opened(client, &address(name), "light", (1440, 900));
    client.offers("heading", &title(name));
    client.has(script(PART).called(name), part);
}

#[track_caller]
fn is_a_guide(site: &Site, client: &mut Client, guide: &str) {
    is_in_its_part(site, client, guide, "How-to guides");
}

#[track_caller]
fn shows_the_video(client: &mut Client, name: &str) {
    let shown = films(client);
    assert!(shown.len() == 1 && shown[0].src == format!("/pinax/videos/{name}.webm"), "{name}: {shown:?}");
}

#[test]
fn ac186a_each_day_s_guide_has_its_video_and_says_what_to_tell_the_agent_instead() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for (name, asked) in EACH_DAY {
        let guide = format!("guides/{name}.mdx");
        is_a_guide(&site, client, &guide);
        shows_the_video(client, name);
        tells_the_agent(client, &guide, ITS_AGENT, &[asked]);
        assert_eq!(client.complaints(), Vec::<String>::new(), "{guide}");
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

const REVIEW: &str = "guides/prepare-a-performance-review.mdx";

const QUARTER: &str = "guides/plan-the-quarter.md";

const SECOND: &str = "guides/use-a-second-machine.md";

const CONNECT: &str = "guides/connect-an-agent.md";

const BY_HAND: &str = "guides/find-and-change-pages-from-the-command-line.md";

const LOOK_AFTER: &str = "guides/look-after-the-store.md";

const FIRST_WEEK: &str = "tutorials/your-first-week.mdx";

#[test]
fn ac191a_each_guide_for_now_and_then_is_there_and_says_what_to_tell_the_agent_but_before_there_is_one() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    for (guide, heading, asked) in [
        (REVIEW, ITS_AGENT, &["Keep this for Bo", "tell me what I have"][..]),
        (QUARTER, ITS_AGENT, &["plan the quarter"]),
        (CONNECT, "Say which folders it tracks", &["Track this", "Never ask about this folder", "Ask me again"]),
        (BY_HAND, ITS_AGENT, &["The second gate is open. Finish it"]),
        (LOOK_AFTER, ITS_AGENT, &["what my store needs", "Remind me on"]),
    ] {
        is_a_guide(&site, client, guide);
        tells_the_agent(client, guide, heading, asked);
        assert_eq!(client.complaints(), Vec::<String>::new(), "{guide}");
    }
    is_a_guide(&site, client, SECOND);
    client.has(script("document.querySelectorAll('main blockquote').length").called(format!("{SECOND} comes before an agent")), 0);
    for guide in [SECOND, CONNECT] {
        assert!(!page(guide).contains(ITS_AGENT), "{guide} comes before there is an agent");
    }
    let connects = page(CONNECT);
    let before = connects.split("## Say which folders it tracks").next().expect("how it is connected");
    assert!(!before.lines().any(|line| line.starts_with('>')), "the connecting itself is told to no agent");
    site.opened(client, &address(REVIEW), "light", (1440, 900));
    shows_the_video(client, "prepare-a-performance-review");
    for guide in [QUARTER, SECOND, CONNECT, BY_HAND, LOOK_AFTER] {
        assert!(page(guide).lines().any(|line| line.starts_with("$ pinax ")), "{guide} shows its commands");
    }
}

#[track_caller]
fn followed(name: &str) -> Sandbox {
    let s = sandbox();
    s.follows(name, &page(name));
    s
}

#[track_caller]
fn is_all_committed(s: &Sandbox) {
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all of it is committed");
}

#[test]
fn ac191a_evidence_is_kept_and_a_review_prepared_by_the_guide_s_commands_and_in_the_app() {
    let s = followed(REVIEW);
    is_all_committed(&s);
    assert!(!s.pinax(&["evidence", "bo-dahl", "--list"]).ok().stdout.contains("no evidence"));
    assert!(s.pinax(&["perf", "--list"]).ok().stdout.contains("Bo Dahl: next review 2027-"));

    let s = store();
    walked(&s, "prepare-a-performance-review");
    let review = s.read("resources/n-3fd205.md");
    let assessed = review.split_once("## Assessment\n").and_then(|(_, rest)| rest.split("\n## ").next());
    assert!(assessed.is_some_and(|assessed| assessed.contains(JUDGED)), "in its place: {review}");
    assert_eq!(s.git(&["status", "--porcelain", "--", "resources"]).ok().stdout, "", "and committed");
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
    for (name, text) in [
        (CONNECT, page(CONNECT)),
        (FIRST_STORE, page(FIRST_STORE)),
        ("README.md", of_the_checkout("README.md")),
    ] {
        assert!(text.lines().any(|line| line.trim_start_matches("$ ").starts_with("pinax setup")), "{name}: as a command");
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
    let schedule = |said: &str| said.lines().find(|line| line.starts_with("schedule:")).expect("the schedule").to_owned();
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
        let commands = commands_of(section(&guide, heading));
        assert!(!commands.is_empty(), "{heading}: it has commands");
        let typed = commands.iter().filter(|(command, _)| !command.starts_with("nix "));
        typed.map(|(command, _)| types(on, command)).collect::<String>()
    };
    follows(&s.store(), "On the first machine");
    follows(&second, "On the second machine");
    assert!(types(&second, "pinax task list").contains("Order the winter gloves"), "the tasks are there too");
    assert!(types(&second, "pinax encrypt --status").contains("unlocked"));

    let adds = |on: &Path, slug: &str| types(on, &format!("pinax new project {slug} --title 'Of {slug}' && pinax commit ~/pinax/projects"));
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

    let steps = |on: &Path, next: &str| types(on, &format!("pinax set berth-feed next '{next}' && pinax commit ~/pinax/projects"));
    follows(&second, "When you change machines");
    steps(&second, "wait for the port");
    types(&s.store(), "pinax set cranes next 'grease the third'");
    steps(&s.store(), "ask the port again");
    let shown = follows(&s.store(), "When both wrote at once");
    let differs = |sign: &str, next: &str| shown.lines().any(|line| line == format!("{sign}next: {next}"));
    assert!(differs("-", "wait for the port") && differs("+", "ask the port again"), "what each wrote is seen: {shown}");
    assert!(s.read("projects/berth-feed.md").contains("next: ask the port again"), "the page is as this one had it");
    assert!(s.read("projects/cranes.md").contains("next: grease the third"), "so is one the clash did not name");
    let theirs = s.git(&["show", "--textconv", "HEAD~1:projects/berth-feed.md"]).ok().stdout;
    assert!(theirs.contains("next: wait for the port"), "and what the other wrote stays in what came before: {theirs}");
    let apart = s.git(&["rev-list", "--count", "HEAD...origin/main"]).ok().stdout;
    assert_eq!(apart.trim(), "0", "and it is sent");
    is_all_committed(&s);
}

#[test]
fn ac191b_the_first_week_is_done_as_its_page_says_from_its_first_command_to_looking_back() {
    let film = walk("your-first-week");
    let week = page(FIRST_WEEK);
    let s = followed(FIRST_STORE);
    let beside = |line: &str| if line.starts_with("Started (") { "...".to_owned() } else { line.to_owned() };
    s.follows(FIRST_WEEK, &week.lines().map(beside).collect::<Vec<_>>().join("\n"));
    is_all_committed(&s);
    let web = s.serve(&[]);
    let mut client = film.begins(&s, web.address(), THE_DAY);
    film.is_walked(&mut client, FIRST_WEEK, &week);
    let did = "time the new solver on a calm day";
    client.waits_for(page_text(), "with the week in the page's history", |seen| seen.contains(did) && seen.contains(CAPTURED));
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2027-01-18  planned") && held.contains("2027-01-11  held"), "{held}");
    let notes = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/") && path.ends_with(".md")).count();
    assert_eq!(notes, 0, "what was captured has its place");
    assert!(week.contains("\n$ pinax review --since 7\n"), "the week is looked back on");
    let back = s.pinax(&["review", "--since", "7"]).ok().stdout;
    assert!(back.contains("route-planner") && back.contains("Log entries  2"), "the step and the thought: {back}");

    let s = store();
    let web = s.serve(&[]);
    film.is_walked(&mut film.begins(&s, web.address(), DAY), FIRST_WEEK, &week);
}

#[test]
fn ac191b_the_first_week_is_the_second_tutorial_has_its_video_and_the_first_one_leads_to_it() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    is_in_its_part(&site, client, FIRST_WEEK, "Tutorials");
    assert_eq!(title(FIRST_WEEK), "Your first week");
    shows_the_video(client, "your-first-week");
    let tutorials = "[...document.querySelector('nav[aria-label=Main] a[aria-current=page]').closest('details').querySelectorAll('a')].map((at) => at.innerText.trim())";
    client.has(tutorials, json!(["Your first store", "Your first week"]));
    assert!(page(FIRST_STORE).contains(&address(FIRST_WEEK)), "the first tutorial leads to it");
    assert_eq!(client.complaints(), Vec::<String>::new());
}

#[test]
fn ac188b_ac188d_a_walk_that_fails_says_its_page_and_step_and_leaves_no_site_to_publish() {
    let s = sandbox();
    let root = planted(&s, |root| {
        let guide = root.join("site/src/content/docs").join(FIRST_WALKED);
        let text = fs::read_to_string(&guide).expect("the guide");
        assert!(text.contains("**New task**"), "{text}");
        fs::write(&guide, text.replacen("**New task**", "**New**", 1)).expect("a piece of a name on the screen");
    });
    let to = s.root().join("site");
    let (code, said) = published(&root, &to);
    assert!(code.is_some_and(|code| code != 0), "{said}");
    assert!(said.contains(FIRST_WALKED) && said.contains("step 1, “New”"), "{said}");
    let made: Vec<_> = walkdir::WalkDir::new(&to).min_depth(1).into_iter().flatten().collect();
    assert!(made.is_empty() && !said.contains("-light-wide.png"), "nothing is drawn or built after it: {made:?}\n{said}");
}

const RECORDER: &str = "#!/bin/sh
[ \"$1\" = --record ] || exit 0
mkdir -p \"$2\"
for walk in $WALKS; do echo film >\"$2/$walk.webm\"; done
";

#[test]
fn ac188d_what_is_published_holds_every_video_its_pages_show_or_is_no_site() {
    let s = sandbox();
    let all = WALKS.map(|walk| walk.name);
    for (made, is_published) in [(&all[..], true), (&all[..1], false)] {
        let recorder = s.root().join("recorder");
        fs::write(&recorder, RECORDER.replace("$WALKS", &made.join(" "))).expect("what records");
        fs::set_permissions(&recorder, fs::Permissions::from_mode(0o755)).expect("its mode");
        let to = tempfile::tempdir_in(checkout().join("target")).expect("a folder beside the build's own");
        let to = to.path();
        let (code, said) = published_with(&recorder, &checkout(), to);
        assert_eq!(code == Some(0), is_published, "{made:?}: {said}");
        assert!(is_published || said.contains(all[1]), "it says which is missing: {said}");
        assert!(made.iter().all(|walk| !is_published || to.join(format!("videos/{walk}.webm")).is_file()), "{said}");
    }
}

const BLANK: &str = "<!doctype html><title>Blank</title><style>
    html { background: rgb(255 255 255) }
    body { margin: 0 }
    button, input { position: absolute; width: 80px; height: 40px; padding: 0; border: 0; outline: 0; background: none; color: transparent; caret-color: transparent }
</style>
<button aria-label=\"First\" style=\"left: 60px; top: 60px\"></button>
<button aria-label=\"Second\" style=\"left: 460px; top: 260px\"></button>
<label><input aria-label=\"Words\" style=\"left: 60px; top: 260px\"></label>
<script>
    const pressed = [], waits = [];
    let [last, drawn, undrawn] = [0, 0, 0];
    const begins = () => { last = drawn = performance.now(); undrawn = 0; };
    const draws = () => { const now = performance.now(); undrawn = Math.max(undrawn, now - drawn); drawn = now; requestAnimationFrame(draws); };
    requestAnimationFrame(draws);
    addEventListener('pointerdown', ({ target }) => {
        const now = performance.now();
        waits.push([now - last, Math.max(undrawn, now - drawn)]);
        begins();
        pressed.push(target.ariaLabel);
        document.documentElement.style.background = `rgb(255 255 ${255 - 15 * pressed.length})`;
    });
</script>";

const OPENS_THE_FILM: &str = "(async (at) => {
    const film = document.createElement('video');
    film.muted = true;
    film.src = URL.createObjectURL(await (await fetch(at, { cache: 'no-store' })).blob());
    await new Promise((ready, failed) => { film.oncanplaythrough = ready; film.onerror = () => failed(film.error.message); });
    globalThis.film = film;
    return { size: [film.videoWidth, film.videoHeight], sound: film.webkitAudioDecodedByteCount ?? 0, frames: Math.ceil(film.duration / 0.04) };
})";

const SEEN: &str = "(async (from, to) => {
    const film = globalThis.film;
    const [width, height] = [film.videoWidth, film.videoHeight];
    const pen = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true });
    const frames = [];
    for (let nth = from; nth < to; nth++) {
        film.currentTime = nth * 0.04;
        await new Promise((there) => { film.onseeked = there; });
        for (pen.clearRect(0, 0, width, height); pen.getImageData(0, 0, 1, 1).data[3] === 0; ) {
            await new Promise(requestAnimationFrame);
            pen.drawImage(film, 0, 0);
        }
        const { data } = pen.getImageData(0, 0, width, height);
        const box = [width, height, 0, 0];
        let [ink, blue] = [0, 0];
        for (let i = 0; i < data.length; i += 4) {
            if (Math.min(data[i], data[i + 1], data[i + 2]) > 200) continue;
            const [x, y] = [(i / 4) % width, Math.floor(i / 4 / width)];
            ink++;
            if (data[i + 2] - data[i] > 40) blue++;
            box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y); box[2] = Math.max(box[2], x); box[3] = Math.max(box[3], y);
        }
        frames.push(ink ? [...box, blue, Math.round((255 - data[data.length - 2]) / 15)] : null);
    }
    return frames;
})";

const A_SECOND: u64 = 25;

const FILMS_AT_MOST: usize = 5;

const A_PRESS_COMES_BY: f64 = 1300.0;

const THE_POINTER_RESTS: f64 = 100.0;

fn a_film(client: &mut Client, folder: &Path) -> (Vec<Option<[f64; 6]>>, Vec<[f64; 2]>) {
    client.goto("https://blank.example/");
    client.records(&folder.join("film.webm"), |client| {
        client.does("begins()");
        client.presses("button", "First");
        client.presses("button", "Second");
        client.writes("Words", "typed", None);
        client.has(
            "[pressed.join(' '), document.querySelector('input').value]",
            json!(["First Second Words", "typed"]),
        );
    });
    let waits = client.waits_for("waits", "of three presses", |waits: &Value| waits.as_array().is_some_and(|all| all.len() == 3));
    #[expect(clippy::disallowed_methods, reason = "it reads the film, a file that is done, and not the page")]
    let film = client.eval(&format!("({OPENS_THE_FILM})('film.webm')"));
    assert_eq!(
        (&film["size"], &film["sound"]),
        (&json!([640, 400]), &json!(0)),
        "as large as the window, and with no sound"
    );
    let end = film["frames"].as_u64().expect("how many frames");
    let mut frames = Vec::new();
    for from in (0..end).step_by(A_SECOND as usize) {
        #[expect(clippy::disallowed_methods, reason = "it reads the film, a file that is done, and not the page")]
        let second = client.eval(&format!("({SEEN})({from}, {})", end.min(from + A_SECOND)));
        frames.extend(serde_json::from_value::<Vec<Option<[f64; 6]>>>(second).expect("the frames"));
    }
    (frames, serde_json::from_value(waits).expect("how long each press was waited for"))
}

fn is_marked(frame: &[f64; 6]) -> bool {
    frame[4] > 40.0
}

fn shows_each_press(frames: Vec<Option<[f64; 6]>>, waits: &[[f64; 2]]) -> Result<Vec<String>, String> {
    let holds = |it_does: bool, what: &str| if it_does { Ok(()) } else { Err(what.to_owned()) };
    let mut taken_by_a_slow_machine = Vec::new();
    let mut holds_but_for = |was_slow: bool, it_does: bool, what: &str| {
        taken_by_a_slow_machine.extend((was_slow && !it_does).then(|| what.to_owned()));
        holds(it_does || was_slow, what)
    };
    holds(frames.len() > 60 && frames.iter().all(Option::is_some), "the pointer is there throughout")?;
    let frames: Vec<[f64; 6]> = frames.into_iter().flatten().collect();
    let is_small = |[left, top, right, bottom, ..]: &[f64; 6]| right - left < 60.0 && bottom - top < 60.0;
    holds(frames.iter().all(is_small), "only the pointer, and the mark under it")?;
    let is_at = |frame: &[f64; 6], (x, y): (f64, f64)| {
        frame[0] <= x + 6.0 && frame[2] >= x - 6.0 && frame[1] <= y + 6.0 && frame[3] >= y - 6.0
    };
    let places = [("First", (100.0, 80.0)), ("Second", (500.0, 280.0)), ("Words", (100.0, 280.0))];
    for (pressed, ((what, place), [waited, undrawn])) in places.into_iter().zip(waits).enumerate() {
        let was_late = *waited > A_PRESS_COMES_BY;
        let before: Vec<&[f64; 6]> = frames.iter().filter(|frame| frame[5] == pressed as f64).collect();
        let marked = before.iter().position(|frame| is_marked(frame)).ok_or_else(|| format!("{what} is marked"))?;
        let has_come = before[..marked].iter().any(|frame| is_at(frame, place));
        holds_but_for(was_late || *undrawn > THE_POINTER_RESTS, has_come, &format!("the pointer comes to {what} before the mark"))?;
        let has_the_pointer = |frame: &[f64; 6]| is_at(frame, place) && frame[3] >= place.1 + 20.0;
        let marks_it_alone = before.iter().filter(|frame| is_marked(frame)).all(|frame| has_the_pointer(frame));
        holds(marks_it_alone, &format!("{what} alone is marked, under the pointer"))?;
        let last_marked = frames.iter().rposition(|frame| frame[5] == pressed as f64 && is_marked(frame));
        let last_marked = last_marked.ok_or_else(|| format!("{what} is marked"))?;
        let to_the_press = frames[last_marked..].iter().position(|frame| frame[5] > pressed as f64);
        let to_the_press = to_the_press.ok_or_else(|| format!("{what} is pressed after its mark"))?;
        holds_but_for(was_late, to_the_press <= 8, &format!("{what} is marked as it is pressed, not {to_the_press} frames before"))?;
        let is_away = |frame: &&&[f64; 6]| places.iter().all(|(_, place)| !is_at(frame, *place));
        holds(before.iter().filter(is_away).count() > 0, &format!("the pointer is seen on its way to {what}"))?;
    }
    let is_marked_late = frames.iter().any(|frame| frame[5] == 3.0 && is_marked(frame));
    holds(!is_marked_late, "nothing is marked once all is pressed")?;
    Ok(taken_by_a_slow_machine)
}

#[test]
fn ac188c_a_recording_shows_the_pointer_go_to_what_is_pressed_a_mark_there_and_nothing_else() {
    let s = sandbox();
    let folder = s.root().join("blank");
    fs::create_dir_all(&folder).expect("a folder");
    fs::write(folder.join("index.html"), BLANK).expect("a page with nothing to see");
    let client = &mut s.client();
    client.open_as("about:blank", "light", (640, 400));
    client.is_answered_from("https://blank.example", "/", &folder);
    let mut lacks = Vec::new();
    for _ in 0..FILMS_AT_MOST {
        let (frames, waits) = a_film(client, &folder);
        match shows_each_press(frames.clone(), &waits) {
            Ok(taken) if taken.is_empty() => return,
            Ok(taken) => lacks.push(format!("{taken:?}: {waits:?}")),
            Err(what) => panic!("{what}: {frames:?}, each press waited for {waits:?}"),
        }
    }
    panic!("none of {FILMS_AT_MOST} films shows all it should, each made on a slow machine: {lacks:#?}");
}

#[test]
fn ac188d_the_site_s_workflow_alone_records_and_what_fails_there_is_never_published() {
    let (code, said) = site_check("site", &[], &checkout());
    assert_eq!(code, Some(0), "{said}");
    let changed = |file: &'static str, says: &str, edit: &str| refused(&[file, says], |root| yaml_edited(root, file, edit));
    let of_the_build = "const [id, build] = Object.entries(held.jobs).find(([, job]) => job.steps.some((step) => (step.run || '').includes('scripts/dev site')));
        const [, publish] = Object.entries(held.jobs).find(([, job]) => job.steps.some((step) => (step.uses || '').includes('deploy-pages')));
        const records = build.steps.find((step) => (step.run || '').includes('scripts/dev site'));";
    let edited = |says: &str, edit: &str| changed(WORKFLOW, says, &format!("{of_the_build} {edit}"));
    edited("records no videos", "records.run = 'scripts/dev site tmp/site'");
    edited("does not wait", "delete publish.needs");
    edited("whatever came of", "publish.if = 'always()'");
    edited("goes on when", "records['continue-on-error'] = true");
    edited("does more than", "records.run += ' || true'");
    edited("does more than", "records.run = 'scripts/dev site --videos tmp/other || true\\nscripts/dev site tmp/site'");
    edited("goes on when", "build['continue-on-error'] = true");
    let ci = ".github/workflows/ci.yml";
    changed(ci, "records videos", "Object.values(held.jobs)[0].steps.push({ run: 'scripts/dev site --videos tmp/site' })");
}

const SHORTCUTS: &str = "reference/keyboard-shortcuts.md";

const ANYWHERE: &str = "Anywhere";

const IN_ONE_PLACE: &str = "In one place";

const NOT_WHILE_TYPING: &str = "not while you type in a box or use a session's screen";

const KEYS_SHOWN: &str = "(() => {
    let part = '';
    const rows = [];
    for (const at of document.querySelectorAll('main h2, main table')) {
        if (at.matches('h2')) part = at.innerText.trim();
        else for (const row of at.tBodies[0].rows) {
            const [keys, does, where] = row.cells;
            rows.push([part, [...keys.querySelectorAll('kbd')].map((key) => key.innerText).join(' or '), does.innerText, where.innerText.replaceAll('’', \"'\")]);
        }
    }
    return rows;
})()";

const TOLD: &str = "[...document.querySelectorAll('[aria-keyshortcuts]')].map((at) => at.getAttribute('aria-keyshortcuts'))";

const NO_BOX: &str = "document.querySelector('[role=dialog]') === null";

const CHOSEN_ROW: &str = "document.querySelector('[role=dialog] [role=option][aria-selected=true]')?.innerText.split('\\n')[0].trim()";

const FOUND_FOR_PLAN: &str = "(() => {
    const rows = [...document.querySelectorAll('[role=dialog] [role=option]')];
    return rows.length > 2 && rows.every((row) => row.innerText.includes('plan'));
})()";

const ITS_AGENT_WAITS: &str = "document.querySelector('[aria-label=\"Agent sessions\"] .xterm-rows')?.innerText.includes('>')";

const IN_THE_SESSION: &str = "document.activeElement.matches('[aria-label=\"Agent sessions\"] textarea')";

struct Shortcuts(Vec<[String; 4]>);

impl Shortcuts {
    #[track_caller]
    fn of(&self, part: &str, does: &str, place: &str) -> Vec<String> {
        let is_it = |row: &&[String; 4]| row[0] == part && row[2].contains(does) && row[3].contains(place);
        let found: Vec<_> = self.0.iter().filter(is_it).collect();
        assert_eq!(found.len(), 1, "one row of {part} that does {does:?} where it says {place:?}: {:?}", self.0);
        found[0][1].split(" or ").map(as_pressed).collect()
    }
}

fn as_pressed(key: &str) -> String {
    key.replace("Ctrl", "Control").replace("Cmd", "Meta").replace("Down arrow", "ArrowDown").replace("Up arrow", "ArrowUp")
}

#[track_caller]
fn of_the_page(client: &mut Client) -> Shortcuts {
    Site::built().opened(client, &address(SHORTCUTS), "light", (1440, 900));
    client.offers("heading", "Keyboard shortcuts");
    let part = "document.querySelector('nav[aria-label=Main] a[aria-current=page]').closest('details').querySelector('summary').innerText.trim()";
    client.has(part, "Reference");
    let anywhere = ["/ or Ctrl+K or Cmd+K", "n", "Ctrl+Z or Cmd+Z", "Ctrl+Shift+H"].map(|keys| (ANYWHERE, keys));
    let in_one_place = ["Ctrl+Enter or Cmd+Enter", "Enter", "Down arrow", "Up arrow", "Enter", "Enter or Space", "Ctrl+Shift+L"].map(|keys| (IN_ONE_PLACE, keys));
    let wanted = [&anywhere[..], &in_one_place].concat();
    let rows = script(KEYS_SHOWN).called("the keys of the page");
    let rows = rows.map(|rows| serde_json::from_value::<Vec<[String; 4]>>(rows).expect("the keys of the page"));
    let rows = client.waits_for(rows, &format!("each key, once in its place, {wanted:?}"), |rows| {
        rows.iter().map(|row| (row[0].as_str(), row[1].as_str())).eq(wanted.iter().copied())
    });
    assert_eq!(client.complaints(), Vec::<String>::new());
    Shortcuts(rows)
}

fn finding() -> Part {
    at("[role=dialog] input[role=combobox]")
}

#[test]
fn ac187a_ac197g_each_key_of_the_page_of_shortcuts_does_what_the_page_says_where_it_says() {
    let s = store();
    let web = s.serve(&[]);
    let page = of_the_page(&mut s.client());
    let find = page.of(ANYWHERE, "Find a page", NOT_WHILE_TYPING);
    let capture = page.of(ANYWHERE, "Capture", &format!("{NOT_WHILE_TYPING}, nor with a box or a menu open"));
    let undo = page.of(ANYWHERE, "Undo", NOT_WHILE_TYPING);
    let hide = page.of(ANYWHERE, "Hide what is private", "while you type and in a session's screen too");
    let keep = page.of(IN_ONE_PLACE, "Keep what is written", "several lines");
    let keep_the_line = page.of(IN_ONE_PLACE, "Keep what is written", "one line");
    let next = page.of(IN_ONE_PLACE, "next page", "Find a page");
    let previous = page.of(IN_ONE_PLACE, "page before", "Find a page");
    let open = page.of(IN_ONE_PLACE, "Open the page", "Find a page");
    let finish = page.of(IN_ONE_PLACE, "Finish the task", "button");
    let leave = page.of(IN_ONE_PLACE, "Leave", "session's screen");
    let client = &mut s.client();
    client.open_as(web.address(), "light", (1440, 900));
    client.shows(DAY);

    let hides_and_shows = |client: &mut Client, on: &Part| {
        client.press_on(on, &hide[0]);
        client.shows("Someone runs the January planning");
        client.offers("button", "Privacy, on");
        client.press_on(&the_page(), &hide[0]);
        client.shows("Bo runs the January planning");
        client.offers("button", "Privacy");
    };
    step(client, "a control tells a screen reader the keys the page has", |client| {
        client.has(TOLD, json!([find.join(" "), capture.join(" "), hide.join(" ")]));
    });
    step(client, "a page is found, chosen and opened", |client| {
        for key in &find {
            client.press_on(&the_page(), key);
            client.press_on(&finding(), "Escape");
            client.until(NO_BOX);
        }
        client.press_on(&the_page(), &find[0]);
        client.type_on(&finding(), "plan");
        client.until(FOUND_FOR_PLAN);
        let first = client.until(CHOSEN_ROW);
        client.press_on(&finding(), &next[0]);
        client.until(&format!("{CHOSEN_ROW} !== {first}"));
        client.press_on(&finding(), &previous[0]);
        client.until(&format!("{CHOSEN_ROW} === {first}"));
        client.press_on(&finding(), &open[0]);
        client.until(NO_BOX);
        client.offers("heading", first.as_str().expect("a title"));
    });
    step(client, "what is written in a box of several lines is kept, and undone", |client| {
        for (keeps, undoes) in keep.iter().zip(&undo) {
            let words = field("What is it?");
            client.press_on(&the_page(), &capture[0]);
            client.type_on(&words, "Mend the sail");
            client.press_on(&words, "Enter");
            client.type_on(&words, "and the mast");
            client.has_value(&words, "Mend the sail\nand the mast");
            client.press_on(&words, keeps);
            answers(client, "Captured");
            client.until(NO_BOX);
            let kept = s.tree().into_keys().filter(|path| path.starts_with("raw/inbox/")).map(|path| s.read(&path));
            let is_whole = |text: &String| text.contains("Mend the sail") && text.contains("and the mast");
            assert_eq!(kept.filter(is_whole).count(), 1, "both lines, in one note");
            client.does("void document.activeElement.blur()");
            client.press_on(&the_page(), undoes);
            answers(client, "Undone");
        }
    });
    step(client, "so it is in a meeting's notes and in why something was decided", |client| {
        client.follow("Pinax");
        client.opens("1:1 with Ines");
        client.fill("Notes", "Bo takes the first week.");
        client.press_on(&field("Notes"), &keep[0]);
        client.shows("Saved");
        for (what, key) in [("Bo covers the nights", &keep[0]), ("Ravi covers the days", &keep[1])] {
            client.choose("button", "Add a decision");
            client.fill("What was decided?", what);
            client.fill("Why?", "It is quiet then");
            client.press_on(&field("Why?"), "Enter");
            client.type_on(&field("Why?"), "and the tide is low");
            client.press_on(&field("Why?"), key);
            client.until(NO_BOX);
            client.shows(what);
            let held = s.read(&path_of_meeting("n-2cb487", "2026-12-24"));
            assert!(held.contains(what) && held.contains("and the tide is low"), "{held}");
        }
    });
    step(client, "what is written in a box of one line is kept", |client| {
        client.choose("button", "Add a decision");
        client.fill("What was decided?", "The crane is seen in May");
        client.press_on(&field("What was decided?"), &keep_the_line[0]);
        client.until(NO_BOX);
        client.shows("The crane is seen in May");
        client.choose("button", "Close the meeting");
        client.fill("You meet again on", "2027-01-05");
        client.press_on(&field("You meet again on"), &keep_the_line[0]);
        client.shows("Meeting closed");
        client.until(NO_BOX);
        assert!(is_there(&s, &path_of_meeting("n-2cb487", "2027-01-05")), "the day that was chosen");
        client.goto(&format!("{}/lists/tasks", web.origin()));
        for (text, label) in [("Order the gloves", "What is to be done?"), ("Order the boots", "Due")] {
            client.choose("button", "New task");
            client.fill("What is to be done?", text);
            client.fill("Due", "2027-02-01");
            client.fill(label, if label == "Due" { "2027-02-02" } else { text });
            client.press_on(&field(label), &keep_the_line[0]);
            client.shows(&format!("Task added: {text}"));
            client.until(NO_BOX);
        }
    });
    step(client, "a task is finished once by a key held down on its button", |client| {
        let done = || fs::read_dir(s.tasks_folder().join("done")).map_or(0, Iterator::count);
        for (n, key) in finish.iter().enumerate() {
            assert_eq!(done(), n);
            let first = "[...document.querySelectorAll('main [data-row]')].find((row) => row.innerText.includes('Order the')).querySelector('[data-settles]').dataset.settles";
            let first = client.waits_for(text_of(first), "the first task to finish", |first| !first.is_empty());
            let button = at(&format!("[data-settles={first:?}]"));
            client.focuses(&button);
            client.is_focused(&button);
            #[expect(clippy::disallowed_methods, reason = "a key held down repeats wherever the focus goes")]
            {
                client.holds(key);
                if key == "Enter" {
                    client.until(&format!("document.activeElement.dataset.settles && document.activeElement.dataset.settles !== {first:?}"));
                }
                for _ in 0..3 {
                    client.holds(key);
                }
                client.lets_go(key);
            }
            client.has_so_many(&button, 0);
            client.stands_still();
            assert_eq!(done(), n + 1, "{key} finishes one");
        }
    });
    step(client, "a session's screen is left, and has the other keys while it is in front", |client| {
        client.goto(&format!("{}/projects/route.md", web.origin()));
        client.choose("button", "Start a session");
        client.until(ITS_AGENT_WAITS);
        for key in find.iter().chain(&capture).chain(&undo) {
            client.press_on(&the_session(), key);
        }
        client.does("new Promise(requestAnimationFrame)");
        #[expect(clippy::disallowed_methods, reason = "the keys were sent and a frame was drawn since: a box they open is there")]
        let go_to_the_session = client.eval(&format!("{NO_BOX} && {IN_THE_SESSION}"));
        assert_eq!(go_to_the_session, true, "they go to the session");
        hides_and_shows(client, &the_session());
        client.choose("button", "Show the session");
        client.press_on(&the_session(), &leave[0]);
        client.until(&format!("!{IN_THE_SESSION}"));
        client.press_on(&the_page(), &find[0]);
        client.is_focused(&finding());
    });
    step(client, "what is private is hidden and shown while typing, when no other key of the app's is read", |client| {
        for key in [&find[0], &capture[0]] {
            client.press_on(&finding(), key);
        }
        client.has_value(&finding(), "/n");
        hides_and_shows(client, &finding());
    });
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
        let made = fs::read_to_string(root.join("site/src/content/docs").join(SHORTCUTS)).expect("the page, made again");
        assert_eq!(made, kept);
    }
}
