use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::waiting::script;
use crate::{Client, SETUP, Sandbox, SetUp, bin, checkout, on_path};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

pub const SITE: &str = "https://dedsm.github.io";

pub const BASE: &str = "/pinax/";

pub const REFERENCE: &str = "reference/";

const PAGES: &str = "site/src/content/docs";

const MADE: [&str; 3] = ["node_modules", "dist", ".astro"];

const CLOCK_IS_FIXED: &str = "pinax: clock overridden";

#[track_caller]
pub fn pages() -> Vec<String> {
    pages_in(&checkout().join(PAGES))
}

#[track_caller]
fn pages_in(folder: &Path) -> Vec<String> {
    assert!(folder.is_dir(), "expected the site's pages at {}", folder.display());
    let files = walkdir::WalkDir::new(folder).sort_by_file_name().into_iter().map(|file| file.expect("a page"));
    let pages = files.filter(|file| file.file_type().is_file());
    pages.map(|page| page.path().strip_prefix(folder).expect("a page").to_string_lossy().into_owned()).collect()
}

#[track_caller]
pub fn page_with(folder: &Path, video: &str) -> Option<(String, String)> {
    let read = |name: String| {
        let text = fs::read_to_string(folder.join(&name)).unwrap_or_else(|why| panic!("expected {name}: {why}"));
        (name, text)
    };
    pages_in(folder).into_iter().map(read).find(|(_, text)| videos_of(text).contains(&video))
}

#[track_caller]
pub fn page(name: &str) -> String {
    let path = checkout().join(PAGES).join(name);
    fs::read_to_string(&path).unwrap_or_else(|why| panic!("expected the site's page {}: {why}", path.display()))
}

pub fn address(page: &str) -> String {
    let name = page.trim_end_matches(".mdx").trim_end_matches(".md");
    if name == "index" { BASE.to_owned() } else { format!("{BASE}{name}/") }
}

pub fn videos_of(page: &str) -> Vec<&str> {
    page.split("<Video of=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect()
}

pub fn steps_of(page: &str) -> Vec<(u64, Vec<String>)> {
    let mut steps: Vec<(u64, Vec<String>)> = Vec::new();
    let mut lists: Vec<Option<u64>> = Vec::new();
    let mut is_named = false;
    for event in Parser::new(page) {
        match event {
            Event::Start(Tag::List(first)) => lists.push(first),
            Event::End(TagEnd::List(_)) => drop(lists.pop()),
            Event::Start(Tag::Item) => {
                if let [Some(number)] = lists.as_mut_slice() {
                    steps.push((*number, Vec::new()));
                    *number += 1;
                }
            }
            Event::Start(Tag::Strong) if matches!(lists.first(), Some(Some(_))) => {
                is_named = true;
                steps.last_mut().expect("a step").1.push(String::new());
            }
            Event::End(TagEnd::Strong) => is_named = false,
            Event::Text(text) | Event::Code(text) if is_named => {
                steps.last_mut().and_then(|(_, names)| names.last_mut()).expect("a name").push_str(&text);
            }
            Event::SoftBreak if is_named => {
                steps.last_mut().and_then(|(_, names)| names.last_mut()).expect("a name").push(' ');
            }
            _ => {}
        }
    }
    steps
}

fn sources(root: &Path) -> impl Iterator<Item = walkdir::DirEntry> {
    let is_made = |entry: &walkdir::DirEntry| MADE.iter().any(|made| entry.file_name() == *made);
    let files = walkdir::WalkDir::new(root).sort_by_file_name().into_iter().filter_entry(move |entry| !is_made(entry));
    files.map(|file| file.set_up("a file of the site")).filter(|file| file.file_type().is_file())
}

#[track_caller]
pub fn planted(s: &Sandbox, edit: impl FnOnce(&Path)) -> PathBuf {
    let root = s.root().join("tree");
    for part in ["site", ".github", "web/src/shared", "nix"] {
        assert!(checkout().join(part).is_dir(), "expected {part}/ in the checkout");
        for file in sources(&checkout().join(part)) {
            let to = root.join(file.path().strip_prefix(checkout()).set_up("a path of the checkout"));
            fs::create_dir_all(to.parent().set_up("a folder")).set_up("a folder of the planted tree");
            fs::copy(file.path(), to).set_up("a file of the planted tree");
        }
    }
    for packages in ["site/node_modules", "web/node_modules"] {
        std::os::unix::fs::symlink(checkout().join(packages), root.join(packages)).set_up("the packages");
    }
    edit(&root);
    root
}

#[track_caller]
pub fn site_check(name: &str, args: &[&str], root: &Path) -> (Option<i32>, String) {
    let script = checkout().join("scripts/check.d").join(name);
    assert!(script.is_file(), "expected the site's check at {}", script.display());
    let out = Command::new(script).args(args).arg(root).output().expect("the check runs");
    (out.status.code(), String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned())
}

fn pictures() -> PathBuf {
    let program = std::env::var_os("NEXTEST_BIN_EXE_pinax-pictures").map(PathBuf::from);
    program.set_up("the program that draws the app's screens (run through scripts/dev)")
}

#[track_caller]
pub fn published(root: &Path, to: &Path) -> (Option<i32>, String) {
    published_with(&pictures(), root, to)
}

#[track_caller]
pub fn published_with(draws: &Path, root: &Path, to: &Path) -> (Option<i32>, String) {
    let mut site = Command::new(checkout().join("scripts/site"));
    let out = site.arg("--videos").arg(to).env("SITE_ROOT", root).env("PINAX_PICTURES", draws).output();
    let out = out.set_up("what builds the site");
    (out.status.code(), String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned())
}

const EDITS: &str = "
    const [packages, file, edit] = process.argv.slice(1)
    const { readFileSync, writeFileSync } = require('node:fs')
    const { parse } = require('node:module').createRequire(packages)('yaml')
    const held = parse(readFileSync(file, 'utf8'))
    new Function('held', edit)(held)
    writeFileSync(file, JSON.stringify(held))";

#[track_caller]
pub fn yaml_edited(root: &Path, file: &str, edit: &str) {
    let packages = checkout().join("site/package.json");
    let mut node = Command::new("node");
    let out = node.args(["-e", EDITS]).arg(packages).arg(root.join(file)).arg(edit).output().set_up("node");
    assert!(out.status.success(), "{SETUP}{file} is not edited: {}", String::from_utf8_lossy(&out.stderr));
}

const READ: &str = "
    const [packages, file] = process.argv.slice(1)
    const { parse } = require('node:module').createRequire(packages)('yaml')
    console.log(JSON.stringify(parse(require('node:fs').readFileSync(file, 'utf8'))))";

#[track_caller]
pub fn yaml_read(file: &str) -> serde_json::Value {
    let packages = checkout().join("site/package.json");
    let mut node = Command::new("node");
    let out = node.args(["-e", READ]).arg(packages).arg(checkout().join(file)).output().set_up("node");
    assert!(out.status.success(), "{SETUP}{file} is not read: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).set_up("what a file holds")
}

const HELD: &str = "
    const [packages, lock, name] = process.argv.slice(1)
    const semver = require('node:module').createRequire(packages)('semver')
    const locked = JSON.parse(require('node:fs').readFileSync(lock, 'utf8')).packages
    const next = '>=' + (semver.major(locked['node_modules/' + name].version) + 1)
    const takes = Object.entries(locked).map(([at, one]) => [at, one.peerDependencies?.[name]])
    const holds = takes.filter(([, range]) => range && !semver.intersects(range, next))
    console.log(JSON.stringify(holds.map(([at]) => at.split('node_modules/').pop())))";

#[track_caller]
pub fn holding_back(name: &str, lock: &Path) -> Vec<String> {
    let packages = checkout().join("web/package.json");
    let mut node = Command::new("node");
    let out = node.args(["-e", HELD]).arg(packages).arg(lock).arg(name).output().set_up("node");
    assert!(out.status.success(), "{SETUP}{name} is not looked up: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).set_up("what holds a package back")
}

#[track_caller]
pub fn proposals() -> serde_json::Value {
    let settings = ".github/dependabot.yml";
    assert!(checkout().join(settings).is_file(), "expected what updates are proposed, and when, in {settings}");
    yaml_read(settings)
}

pub struct Site(PathBuf);

impl Site {
    #[track_caller]
    pub fn built() -> Site {
        let script = checkout().join("scripts/site");
        assert!(script.is_file(), "expected what builds the site at {}", script.display());
        let pictures = pictures();
        let mut made_of = sha1_smol::Sha1::new();
        for file in sources(&checkout().join("site")) {
            made_of.update(file.path().to_string_lossy().as_bytes());
            made_of.update(&fs::read(file.path()).set_up("a file of the site"));
        }
        for program in [&script, &pictures, &bin()] {
            let about = fs::metadata(program).set_up("a program the site is built with");
            made_of.update(format!("{}{:?}", about.len(), about.modified().ok()).as_bytes());
        }
        let exe = std::env::current_exe().set_up("the test binary");
        let builds = exe.parent().set_up("the test binary's folder").join("pinax-spec-site");
        fs::create_dir_all(&builds).set_up("the built sites' folder");
        let folder = builds.join(&made_of.digest().to_string()[..16]);
        let lock = fs::File::create(builds.join("lock")).set_up("the built site's lock");
        lock.lock().set_up("the built site's lock, held");
        if !folder.is_dir() {
            let part = folder.with_extension("part");
            let _ = fs::remove_dir_all(&part);
            let out = Command::new(&script).arg(&part).env("PINAX_PICTURES", &pictures).output().expect("it runs");
            let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
            assert!(out.status.success(), "the site is not built:\n{said}");
            fs::rename(&part, &folder).set_up("the built site kept");
        }
        Site(folder)
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.join(name).exists()
    }

    #[track_caller]
    pub fn file(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap_or_else(|why| panic!("expected {name} in the built site: {why}"))
    }

    #[track_caller]
    pub fn opened(&self, client: &mut Client, page: &str, scheme: &str, size: (u32, u32)) {
        client.open_as("about:blank", scheme, size);
        client.is_answered_from(SITE, BASE, &self.0);
        client.goto(&format!("{SITE}{page}"));
    }
}

impl Sandbox {
    // D-074
    #[track_caller]
    pub fn follows(&self, name: &str, page: &str) {
        let commands: Vec<&str> = page.lines().filter_map(|line| line.strip_prefix("$ ")).collect();
        if commands.is_empty() {
            return;
        }
        let templates = self.root().join("template");
        fs::create_dir_all(&templates).set_up("a new repository's template");
        fs::write(templates.join("config"), "[pinax]\n\tfixedClockCommits = true\n").set_up("its settings");
        if !self.store().is_dir() && !commands.iter().any(|command| command.starts_with("pinax init")) {
            self.committed_store();
        }
        let store = self.store().display().to_string();
        let there = |line: &str| {
            let elsewhere = "~/pinax.";
            let kept = line.replace(elsewhere, "\0").replace("/home/ana/pinax", &store).replace("~/pinax", &store);
            kept.replace('\0', elsewhere)
        };
        let run = |command: &str| {
            let printed = format!("{{ {}; }} 2>&1 | sed '/^{CLOCK_IS_FIXED}/d'", there(command));
            let typed = format!("said=$({printed}); ended=$?; printf %s \"$said\"; exit $ended");
            let typed = shlex::try_quote(&typed).expect("a command with no NUL").into_owned();
            format!("$ bash -o pipefail -c {typed}")
        };
        let lines = page.lines().map(|line| line.strip_prefix("$ ").map_or_else(|| there(line), run));
        let typed = self.root().join("page.md");
        fs::write(&typed, lines.collect::<Vec<_>>().join("\n") + "\n").set_up("the page, its paths this sandbox's");
        std::os::unix::fs::symlink(self.home(), typed.with_extension("in")).set_up("where a terminal opens");
        let cases = trycmd::TestCases::new();
        cases.register_bin("bash", trycmd::schema::Bin::Path(on_path("bash")));
        let command = self.command(Path::new("bash"), self.root());
        for (key, value) in command.get_envs() {
            if let Some(value) = value {
                cases.env(key.to_string_lossy(), value.to_string_lossy());
            }
        }
        let programs = bin().parent().set_up("pinax's folder").to_path_buf();
        let path = std::env::var_os("PATH").set_up("PATH");
        let path = std::env::join_paths(std::iter::once(programs).chain(std::env::split_paths(&path)));
        cases
            .env("PATH", path.set_up("PATH joins").to_string_lossy())
            .env("GIT_TEMPLATE_DIR", templates.to_string_lossy());
        eprintln!("the commands of {name}:");
        cases.case(&typed).run();
        fs::remove_file(typed.with_extension("in")).set_up("where the terminal opened");
        assert!(self.store().is_dir(), "{SETUP}{name} was followed in no store");
    }
}

pub const NOW: &str = "2027-01-11T09:00:00Z";

pub const FIRST_STORE: &str = "tutorials/your-first-store.mdx";

pub const ONE_TO_ONE: &str = "guides/hold-a-one-to-one.mdx";

pub const WAITING: &str = "site/unnamed.yaml";

pub fn sandbox() -> Sandbox {
    Sandbox::new().at(NOW)
}

#[track_caller]
pub fn title(name: &str) -> String {
    let text = page(name);
    let title = text.lines().find_map(|line| line.strip_prefix("title: ")).expect("a title");
    title.trim_matches(['"', '\'']).to_owned()
}

#[derive(Debug)]
pub struct Film {
    pub src: String,
    pub poster: String,
    pub says: String,
}

pub const FILMS: &str = "(async () => {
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
pub fn films(client: &mut Client) -> Vec<Film> {
    let found = script(FILMS).called("the videos of the page");
    let found = found.map(|found| serde_json::from_value::<Vec<[String; 4]>>(found).expect("the videos of the page"));
    let wanted =
        "there, each played when asked, with no sound, its first screen drawn until then, and saying what it shows";
    let found = client.waits_for(found, wanted, |found| {
        !found.is_empty() && found.iter().all(|[_, _, says, is]| is == "true true false true" && says.len() > 20)
    });
    found.into_iter().map(|[src, poster, says, _]| Film { src, poster, says }).collect()
}

pub const QUARTER: &str = "guides/plan-the-quarter.mdx";

pub const SECOND: &str = "guides/use-a-second-machine.md";

pub const CONNECT: &str = "guides/connect-an-agent.md";

pub const BY_HAND: &str = "guides/find-and-change-pages-from-the-command-line.md";

pub const LOOK_AFTER: &str = "guides/look-after-the-store.mdx";

#[track_caller]
pub fn followed(name: &str) -> Sandbox {
    let s = sandbox();
    s.follows(name, &page(name));
    s
}

#[track_caller]
pub fn is_all_committed(s: &Sandbox) {
    assert_eq!(s.git(&["status", "--porcelain"]).ok().stdout, "", "all of it is committed");
}

pub const SHORTCUTS: &str = "reference/keyboard-shortcuts.md";

pub const FOR_AN_AGENT: &str = "install-with-an-agent.md";

#[track_caller]
pub fn text_for_an_agent() -> String {
    let path = checkout().join("site/public").join(FOR_AN_AGENT);
    fs::read_to_string(&path).unwrap_or_else(|why| panic!("expected the text for an agent {}: {why}", path.display()))
}

pub fn blocks(text: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut is_in = false;
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => {
                is_in = true;
                blocks.push(String::new());
            }
            Event::End(TagEnd::CodeBlock) => is_in = false,
            Event::Text(line) if is_in => blocks.last_mut().expect("a block").push_str(&line),
            _ => {}
        }
    }
    blocks.into_iter().map(|block| block.trim_end().to_owned()).collect()
}

pub fn codes(text: &str) -> Vec<String> {
    let spans = Parser::new(text).filter_map(|event| match event {
        Event::Code(code) => Some(code.into_string()),
        _ => None,
    });
    spans.chain(blocks(text).iter().flat_map(|block| block.lines().map(str::to_owned))).collect()
}

pub fn links(text: &str) -> Vec<String> {
    let links = Parser::new(text).filter_map(|event| match event {
        Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => Some(dest_url.into_string()),
        _ => None,
    });
    links.collect()
}

#[track_caller]
pub fn under<'p>(page: &'p str, heading: &str) -> &'p str {
    let from = page.split_once(&format!("\n## {heading}\n")).map(|(_, rest)| rest);
    let from = from.unwrap_or_else(|| panic!("expected a part {heading:?} in the page"));
    from.split("\n## ").next().expect("the part")
}
