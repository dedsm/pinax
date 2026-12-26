use std::collections::BTreeSet;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use pinax_spec::reading::{SHAPES, reads_well};
use pinax_spec::site::{BASE, REFERENCE, SITE, Site, address, page, pages, planted, site_check, yaml_edited};
use pinax_spec::{Client, Sandbox, checkout};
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

#[track_caller]
fn strings(found: &Value) -> Vec<String> {
    serde_json::from_value(found.clone()).unwrap_or_else(|why| panic!("texts, not {found}: {why}"))
}

const PICTURES: &str = "(async (within) => {
    const shown = [...document.querySelectorAll(within)].filter((at) => at.checkVisibility());
    for (const at of shown) {
        at.loading = 'eager';
        await at.decode().catch(() => {});
    }
    return shown.filter((at) => at.naturalWidth > 600).map((at) => `${new URL(at.src).pathname}: ${at.alt}`);
})";

#[track_caller]
fn pictures(client: &mut Client, within: &str) -> Vec<String> {
    strings(&client.eval(&format!("{PICTURES}({within:?})")))
}

#[test]
fn ac185a_the_front_page_says_what_pinax_is_shows_the_day_and_leads_to_what_it_does() {
    let s = sandbox();
    let site = Site::built();
    let client = &mut s.client();
    site.opened(client, BASE, "light", (1440, 900));
    client.offers("heading", "Pinax");
    let said = client.eval("document.querySelector('h1').parentElement.innerText.split('\\n').slice(1).join(' ').trim()");
    let said = said.as_str().expect("what Pinax is");
    let sentences = said.split_inclusive(['.', '?', '!']).filter(|sentence| !sentence.trim().is_empty()).count();
    assert_eq!((sentences, said.ends_with('.')), (2, true), "what Pinax is, in two sentences: {said:?}");

    let day = pictures(client, "main img");
    assert!(day.first().is_some_and(|day| day.contains("/day-")), "a picture of the day comes first: {day:?}");

    let does = client.eval(
        "[...document.querySelectorAll('main li')].filter((at) => at.querySelector('img'))
            .map((at) => [at.innerText.trim(), ...[...at.querySelectorAll('a')].map((link) => link.pathname)])",
    );
    let does: Vec<Vec<String>> = serde_json::from_value(does).expect("what Pinax does");
    assert!(does.len() >= 4, "a list of what Pinax does: {does:?}");
    assert_eq!(pictures(client, "main li img").len(), does.len(), "each with a picture: {does:?}");
    let known: Vec<String> = pages().iter().map(|page| address(page)).collect();
    for one in &does {
        assert!(!one[0].is_empty() && one.len() == 2, "each with its words and one link: {one:?}");
        assert!(known.contains(&one[1]) && one[1] != BASE, "each leads to its page: {one:?}");
    }
    let leads: BTreeSet<_> = does.iter().map(|one| &one[1]).collect();
    let shown: BTreeSet<String> = pictures(client, "main li img").into_iter().collect();
    assert_eq!((leads.len(), shown.len()), (does.len(), does.len()), "each its own page and picture: {shown:?}");
    assert!(shown.iter().chain(&day).all(|shown| shown.split_once(": ").is_some_and(|(_, says)| says.len() > 20)));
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
    assert!(!client.text().contains("Soon"), "and it is there");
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

fn not_run(page: &str) -> Vec<(String, String)> {
    let mut held = Vec::new();
    for block in page.split(NOT_RUN).skip(1) {
        let (reason, rest) = block.split_once("\"\n").expect("a reason, and its commands");
        let commands = rest.split("\n```").next().expect("the commands");
        held.extend(commands.lines().map(|command| (command.to_owned(), reason.to_owned())));
    }
    held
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
    let step = |line: &&str| line.split_once(". ").is_some_and(|(n, _)| n.parse::<u8>().is_ok());
    let steps: Vec<&str> = guide.lines().filter(step).collect();
    let pressed: Vec<&str> = steps.iter().flat_map(|step| step.split("**").skip(1).step_by(2)).collect();
    s.follows(ONE_TO_ONE, &guide);

    let web = s.serve(&[]);
    let client = &mut s.client();
    client.open(web.address());
    client.shows(THE_DAY);
    let mut used = Vec::new();
    let mut says = |name: &'static str| used.push(name);
    says("Today");
    says("1:1 with Ines");
    client.follow("1:1 with Ines");
    says("To talk about");
    client.offers("heading", "To talk about");
    client.choose("checkbox", "Who covers the nights in January");
    client.shows("Undo");
    says("Notes");
    client.fill("Notes", "Bo takes the first week.");
    says("Add a decision");
    client.choose("button", "Add a decision");
    says("What was decided?");
    client.fill("What was decided?", "Bo covers the nights until the 24th");
    client.press("Control+Enter");
    client.gone("What was decided?");
    says("Close the meeting");
    client.choose("button", "Close the meeting");
    client.shows("You meet again on");
    says("You meet again on");
    says("Close it");
    client.choose("button", "Close it");
    client.shows("Meeting closed");
    assert_eq!(used, pressed, "what was used is what the guide's steps name, in their order");
    let held = s.pinax(&["meet", "ines-carvalho", "--list"]).ok().stdout;
    assert!(held.contains("2027-01-18  planned") && held.contains("2027-01-11  held"), "the next one is ready: {held}");

    let site = Site::built();
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.offers("heading", "Hold a 1:1");
    let shown = pictures(client, "main img");
    assert!(shown.iter().any(|picture| picture.contains("meeting")), "a picture of its screen: {shown:?}");
    let asks = client.eval("[...document.querySelectorAll('main blockquote')].map((at) => at.innerText.trim())");
    let asks = strings(&asks);
    assert!(asks.iter().any(|asked| asked.contains("Ines")), "what to tell the agent: {asks:?}");
    assert!(client.text().to_lowercase().contains("tell your agent"));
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
    on_the_list("the command pinax task add is named by no page", "delete held.commands['pinax task add']");
    on_the_list("the screen inbox is named by no page", "delete held.screens.inbox");
    on_the_list(&format!("the command pinax meet has a page, {ONE_TO_ONE}"), "held.commands['pinax meet'] = 'ST186'");
    on_the_list(&format!("the screen page has a page, {ONE_TO_ONE}"), "held.screens.page = 'ST186'");
    on_the_list("no command pinax juggle", "held.commands['pinax juggle'] = 'ST186'");
    on_the_list("no screen juggling", "held.screens.juggling = 'ST186'");
    on_the_list("the screen terminal has a page, index.mdx", "held.screens.terminal = 'ST186'");
    on_the_list("the command pinax hook has no story and no reason", "held.commands['pinax hook'] = ''");
    on_the_list("the screen inbox has no story and no reason", "held.screens.inbox = null");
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
    let parts = client.eval("[...document.querySelectorAll('nav[aria-label=Main] summary')].map((at) => at.innerText.trim())");
    assert_eq!(parts, json!(PARTS), "the four parts, in their order");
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
            let painted = client.eval(&format!("{PAINT}({at:?}, {paints:?})"));
            let expected = json!(colour(shape.0, name));
            assert!(painted.is_null() || painted == expected, "{page} in {}: {at}: {painted}", shape.0);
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
        assert_eq!(client.eval(SIDEWAYS), json!([]), "{page}: what scrolls sideways, or is cut, on a phone");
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
    let there = strings(&client.eval(REACHED));
    assert!(there.len() > 5, "{page}: {there:?}");
    for _ in 0..there.len() + 5 {
        client.press("Tab");
        client.eval(REACHED);
    }
    assert_eq!(client.eval(REACHED), json!([]), "{page}: what Tab never comes to");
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
    for _ in 0..10 {
        if client.eval(menu) == json!(true) {
            break;
        }
        client.press("Tab");
    }
    assert_eq!(client.eval(menu), json!(true), "Tab comes to the button of the menu");
    client.press("Enter");
    client.until("document.querySelector('.sidebar-pane a[aria-current=page]').checkVisibility({ visibilityProperty: true })");
    walked_with_tab(client, "the menu on a phone");
    site.opened(client, &address(ONE_TO_ONE), "light", (1440, 900));
    client.stands_still();
    client.press("Control+k");
    client.until("document.querySelector('dialog[open] input') === document.activeElement");
    client.keys("half marathon");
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
