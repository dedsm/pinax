#![cfg_attr(test, allow(clippy::too_many_lines))]

mod agreed;
mod by_hand;
mod design;
mod switches;

use anyhow::{Context, Result, bail};
use jiff::civil::Date;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use design::Design;

const EPICS: &str = "docs/design/epics";

const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

#[derive(Serialize, Clone, Debug, Default)]
struct Story {
    id: String,
    title: String,
    size: String,
    size_reason: Option<String>,
    risk: Option<String>,
    risk_reason: Option<String>,
    status: String,
    depends_on: Vec<String>,
    open_decisions: String,
    done_when: String,
    done_commands: Vec<String>,
    spec_risk: Option<String>,
    contexts: Vec<String>,
    commands: Vec<String>,
    refactor: Option<String>,
    design: Option<Design>,
    build: Option<String>,
    section: Option<Section>,
    #[serde(skip)]
    checked: Vec<String>,
    #[serde(skip)]
    owed: Vec<String>,
    #[serde(skip)]
    agreed: Option<String>,
    #[serde(skip)]
    has_files: bool,
    #[serde(skip)]
    old_lines: Vec<&'static str>,
    #[serde(skip)]
    how_to: Vec<&'static str>,
}

const OLD_LINES: [(&str, &str); 2] = [("Read", "- **Read**:"), ("Brain's behaviour", "Brain's behaviour")];

const HOW_TO: [&str; 3] = ["crates/", "src/", "Also: fixtures"];

#[derive(Serialize, Clone, Copy, Debug, Default)]
struct Section {
    start: usize,
    end: usize,
}

#[derive(Serialize, Clone, Debug)]
struct Criterion {
    label: String,
    tag: String,
    text: String,
}

#[derive(Debug)]
struct Epic {
    path: String,
    id: String,
    title: String,
    has_done: bool,
    criteria: Vec<Criterion>,
    stories: Vec<Story>,
    problems: Vec<Fault>,
}

#[derive(Debug, Clone)]
struct Fault {
    key: String,
    said: String,
}

impl From<String> for Fault {
    fn from(said: String) -> Self {
        Fault { key: said.clone(), said }
    }
}

#[derive(Serialize)]
struct Ready<'a> {
    path: &'a str,
    epic: &'a str,
    title: &'a str,
    story: &'a Story,
    criteria: &'a [Criterion],
    #[serde(skip_serializing_if = "Option::is_none")]
    not_ready: Option<Vec<String>>,
}

#[derive(Serialize)]
struct Problem<'a> {
    path: &'a str,
    epic: &'a str,
    key: &'a str,
    problem: &'a str,
}

#[derive(Serialize)]
struct Held<'a> {
    path: &'a str,
    epic: &'a str,
    stories: Vec<Placed<'a>>,
    criteria: &'a [Criterion],
}

#[derive(Serialize)]
struct Placed<'a> {
    id: &'a str,
    title: &'a str,
    status: &'a str,
    build: Option<&'a str>,
    waits: Vec<String>,
    by_hand: Vec<&'a str>,
    owed: Vec<by_hand::Owed<'a>>,
    section: Option<Section>,
}

enum Source {
    Tree,
    At(String),
}

impl Source {
    fn read(&self, rel: &str) -> Result<String> {
        match self {
            Source::Tree => {
                fs::read_to_string(rel).with_context(|| format!("reading {rel} (run from the checkout's root)"))
            }
            Source::At(rev) => git(&["show", &format!("{rev}:{rel}")]),
        }
    }

    fn holds(&self, rel: &str) -> bool {
        match self {
            Source::Tree => Path::new(rel).is_file(),
            Source::At(rev) => git(&["cat-file", "-e", &format!("{rev}:{rel}")]).is_ok(),
        }
    }

    fn epics(&self) -> Result<Vec<String>> {
        let mut paths: Vec<String> = match self {
            Source::Tree => fs::read_dir(EPICS)
                .with_context(|| format!("reading {EPICS} (run from the checkout's root)"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .map(|p: PathBuf| p.to_string_lossy().into_owned())
                .collect(),
            Source::At(rev) => {
                git(&["ls-tree", "--name-only", rev, "--", &format!("{EPICS}/")])?.lines().map(str::to_string).collect()
            }
        };
        paths.retain(|p| {
            let name = p.rsplit('/').next().unwrap_or(p);
            p.ends_with(".md") && !matches!(name, "index.md" | "_template.md")
        });
        paths.sort();
        Ok(paths)
    }
}

fn git(args: &[&str]) -> Result<String> {
    let out = Command::new("git").args(args).output().context("running git")?;
    if !out.status.success() {
        bail!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    }
    String::from_utf8(out.stdout).context("git's output is not UTF-8")
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("xtask: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode> {
    const USAGE: &str = "usage: xtask epic <epic id | path | next> [--story <id>] [--at <rev>]\n       \
                         xtask epic problems [--at <rev>]\n       \
                         xtask epic stories [--at <rev>]\n       \
                         xtask switches <the Home Manager module>";
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("epic") => {}
        Some("switches") => {
            let [_, module] = args.as_slice() else { bail!(USAGE) };
            println!("{}", serde_json::to_string(&switches::of_the_module(module)?)?);
            return Ok(ExitCode::SUCCESS);
        }
        _ => bail!(USAGE),
    }
    let target = args.get(1).context(USAGE)?;
    let (mut story_id, mut source) = (None, Source::Tree);
    let mut rest = args[2..].iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--story" => story_id = Some(rest.next().context("--story needs an id")?.clone()),
            "--at" => source = Source::At(rest.next().context("--at needs a revision")?.clone()),
            other => bail!("unexpected argument {other}: {USAGE}"),
        }
    }
    if let Source::At(rev) = &source {
        git(&["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])
            .with_context(|| format!("--at {rev}: no commit git can read by that name"))?;
    }
    if matches!(target.as_str(), "problems" | "stories") && story_id.is_some() {
        bail!("{target} are every epic's, never one story's: {USAGE}");
    }
    let epics = load_all(&source)?;
    if target == "problems" {
        let problems: Vec<Problem> = epics
            .iter()
            .flat_map(|e| {
                e.problems.iter().map(|p| Problem { path: &e.path, epic: &e.id, key: &p.key, problem: &p.said })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "problems": problems }))?);
        return Ok(ExitCode::SUCCESS);
    }
    let done: HashMap<&str, bool> =
        epics.iter().flat_map(|s| s.stories.iter().map(|e| (e.id.as_str(), e.status == "done"))).collect();
    if target == "stories" {
        let held: Vec<Held> = epics
            .iter()
            .map(|e| Held {
                path: &e.path,
                epic: &e.id,
                stories: e
                    .stories
                    .iter()
                    .map(|s| Placed {
                        id: &s.id,
                        title: &s.title,
                        status: &s.status,
                        build: s.build.as_deref(),
                        waits: waits(e, s, &done),
                        by_hand: by_hand::labels(s, &e.criteria),
                        owed: by_hand::owed(s, &e.criteria),
                        section: s.section,
                    })
                    .collect(),
                criteria: &e.criteria,
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "epics": held }))?);
        return Ok(ExitCode::SUCCESS);
    }
    let chosen: Vec<&Epic> = if target == "next" {
        epics.iter().collect()
    } else {
        let found: Vec<&Epic> = epics
            .iter()
            .filter(|s| s.id == *target || s.path == *target || s.path.ends_with(target.as_str()))
            .collect();
        if found.is_empty() {
            return not_ready(&[format!("no epic {target} in {EPICS}")]);
        }
        found
    };

    let mut reasons = Vec::new();
    for epic in chosen {
        if !epic.problems.is_empty() {
            reasons.extend(epic.problems.iter().map(|p| format!("{}: {}", epic.id, p.said)));
            continue;
        }
        let candidates: Vec<&Story> = match &story_id {
            Some(id) => epic.stories.iter().filter(|e| e.id == *id).collect(),
            None => epic.stories.iter().filter(|e| e.status == "open").collect(),
        };
        for story in candidates {
            let why: Vec<String> = blockers(story, &done).into_iter().map(|w| format!("{}: {w}", story.id)).collect();
            let named = story_id.is_some();
            if why.is_empty() || named {
                let blocked = !why.is_empty();
                let not_ready = blocked.then_some(why);
                let ready = Ready {
                    path: &epic.path,
                    epic: &epic.id,
                    title: &epic.title,
                    story,
                    criteria: &epic.criteria,
                    not_ready,
                };
                println!("{}", serde_json::to_string_pretty(&ready)?);
                return Ok(if blocked { ExitCode::from(1) } else { ExitCode::SUCCESS });
            }
            reasons.extend(why);
            if story_id.is_none() && target != "next" {
                break;
            }
        }
        if let Some(id) = &story_id
            && !epic.stories.iter().any(|e| e.id == *id)
        {
            reasons.push(format!("{}: no story {id}", epic.id));
        }
    }
    if reasons.is_empty() {
        reasons.push("every story is done".into());
    }
    not_ready(&reasons)
}

fn not_ready(reasons: &[String]) -> Result<ExitCode> {
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "not_ready": reasons }))?);
    Ok(ExitCode::from(1))
}

fn waits(epic: &Epic, story: &Story, done: &HashMap<&str, bool>) -> Vec<String> {
    if story.status == "done" {
        return Vec::new();
    }
    epic.problems.iter().map(|p| p.said.clone()).chain(blockers(story, done)).collect()
}

fn blockers(story: &Story, done: &HashMap<&str, bool>) -> Vec<String> {
    let mut why = Vec::new();
    if story.status != "open" {
        why.push(format!("status is {}, not open", story.status));
    }
    for dep in &story.depends_on {
        match done.get(dep.as_str()) {
            Some(true) => {}
            Some(false) => why.push(format!("depends on {dep}, which is not done")),
            None => why.push(format!("depends on {dep}, which no epic holds")),
        }
    }
    if !matches!(story.open_decisions.to_lowercase().as_str(), "none" | "") {
        why.push(format!("waits on open decisions: {}", story.open_decisions));
    }
    if !matches!(story.size.as_str(), "XS" | "S" | "M") {
        why.push(format!("size must be XS, S or M, not {:?}: split it", story.size));
        return why;
    }
    if story.done_when.trim().is_empty() {
        why.push("no done check".into());
    }
    why
}

fn is_day(day: &str) -> bool {
    day.parse::<Date>().is_ok_and(|date| date.to_string() == day)
}

struct Contexts {
    names: Vec<String>,
    drawn: Vec<String>,
}

fn declared_contexts(source: &Source) -> Result<Contexts, String> {
    let text = source.read(TABLE).map_err(|e| format!("{TABLE} cannot be read ({e:#})"))?;
    let table: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{TABLE} is not JSON ({e})"))?;
    let all = table["contexts"].as_array().ok_or_else(|| format!("{TABLE} holds no contexts"))?;
    let name = |c: &serde_json::Value| c["name"].as_str().map(str::to_string);
    let drawn = all.iter().filter(|c| c["id"].as_str().is_some_and(|id| design::DRAWN.contains(&id)));
    Ok(Contexts { names: all.iter().filter_map(name).collect(), drawn: drawn.filter_map(name).collect() })
}

fn load_all(source: &Source) -> Result<Vec<Epic>> {
    let names = declared_contexts(source);
    let mut epics: Vec<Epic> =
        source.epics()?.into_iter().map(|p| Ok(parse(&source.read(&p)?, p, &names, source))).collect::<Result<_>>()?;
    let held: Vec<(String, String)> =
        epics.iter().flat_map(|s| s.stories.iter().map(|e| (e.id.clone(), s.id.clone()))).collect();
    for epic in &mut epics {
        for story in &epic.stories {
            for (id, other) in &held {
                if *id == story.id && *other != epic.id {
                    epic.problems.push(format!("story {id} is also held by {other}").into());
                }
            }
        }
    }
    Ok(epics)
}

fn parse(text: &str, path: String, names: &Result<Contexts, String>, source: &Source) -> Epic {
    let mut epic = Epic {
        path,
        id: String::new(),
        title: String::new(),
        has_done: false,
        criteria: Vec::new(),
        stories: Vec::new(),
        problems: Vec::new(),
    };
    let body = strip_frontmatter(text);
    let skipped = text[..text.len() - body.len()].lines().count();
    let all: Vec<&str> = body.lines().collect();
    let mut section = "";
    let mut lines = body.lines().enumerate().peekable();
    while let Some((at, line)) = lines.next() {
        if let Some(h) = line.strip_prefix("# ") {
            section = "";
            let (id, title) = h.split_once(": ").unwrap_or((h, ""));
            epic.id = id.trim().to_string();
            epic.title = title.trim().to_string();
        } else if let Some(h) = line.strip_prefix("## ") {
            section = match h.trim() {
                "When it is done" => {
                    epic.has_done = true;
                    "done"
                }
                "Acceptance criteria" => "criteria",
                "Stories" => "stories",
                _ => "",
            };
        } else if let Some(h) = line.strip_prefix("### ") {
            if section == "stories" {
                let (id, title) = h.split_once(": ").unwrap_or((h, ""));
                let found = section_from(&all, at, skipped);
                let whole = &all[at..=found.end - skipped - 1];
                let old_lines =
                    OLD_LINES.into_iter().filter(|(_, l)| whole.iter().any(|w| w.starts_with(l))).map(|(n, _)| n);
                let text = prose(whole);
                let how_to = HOW_TO.into_iter().filter(|w| text.iter().any(|l| l.contains(w))).collect();
                epic.stories.push(Story {
                    id: id.trim().into(),
                    title: title.trim().into(),
                    section: Some(found),
                    old_lines: old_lines.collect(),
                    how_to,
                    ..Story::default()
                });
            }
        } else if line.starts_with("- **") {
            let mut item = line.to_string();
            while let Some((_, next)) = lines.peek() {
                let t = next.trim_start();
                if indent(next) > 0 && !t.is_empty() && !list_item(t) {
                    item.push(' ');
                    item.push_str(t);
                    lines.next();
                } else {
                    break;
                }
            }
            match section {
                "criteria" => {
                    if let Some(c) = criterion(&item) {
                        epic.criteria.push(c);
                    }
                }
                "stories" => {
                    let Some(story) = epic.stories.last_mut() else { continue };
                    if let Some(c) = criterion(&item).filter(|c| is_label(&c.label)) {
                        let text = format!("({}) {}", story.id, c.text);
                        epic.criteria.push(Criterion { text, ..c });
                        continue;
                    }
                    let (name, value) = field(&item);
                    match name.as_str() {
                        "Size" => {
                            let (size, reason) = value.split_once(':').unwrap_or((&value, ""));
                            story.size = size.trim().to_string();
                            story.size_reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_string);
                        }
                        "Risk" => {
                            let (risk, reason) = value.split_once(':').unwrap_or((&value, ""));
                            let risk = risk.trim().trim_end_matches('.').trim();
                            story.risk = Some(risk).filter(|r| !r.is_empty()).map(str::to_string);
                            story.risk_reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_string);
                        }
                        "Status" => story.status = value.to_lowercase(),
                        "Depends on" => story.depends_on = ids(&value),
                        "Open decisions" => story.open_decisions = value,
                        "Done when" => {
                            story.done_commands = done_commands(&value);
                            story.spec_risk = spec_risk(&value);
                            story.done_when = value;
                        }
                        "Contexts" => story.contexts = contexts(&value),
                        "Commands" => story.commands = commands(&value),
                        "Refactor" => story.refactor = Some(value).filter(|v| !v.is_empty()),
                        "Design" => story.design = Some(Design::of(&value)),
                        "Build" => story.build = Some(value),
                        "Checked" => story.checked.push(value),
                        "Owed" => story.owed.extend(ids(&value)),
                        "Agreed" => story.agreed = Some(value),
                        "Files" => story.has_files = true,
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
    if epic.id.is_empty() {
        epic.problems.push(String::from("no `# <id>: <title>` heading").into());
    }
    if !epic.has_done {
        epic.problems.push(String::from("no `## When it is done` section").into());
    }
    if epic.criteria.is_empty() {
        epic.problems.push(String::from("no acceptance criteria").into());
    }
    let after_reference = all.iter().skip_while(|l| l.trim_end() != "## Reference").skip(1);
    if after_reference.take_while(|l| !l.starts_with("## ")).any(|l| l.contains("brain.py")) {
        epic.problems
            .push(String::from("its Reference cites brain.py: an epic cites no other program's source").into());
    }
    for e in &epic.stories {
        for (name, empty) in
            [("Size", e.size.is_empty()), ("Status", e.status.is_empty()), ("Done when", e.done_when.is_empty())]
        {
            if empty {
                epic.problems.push(format!("story {} has no {name}", e.id).into());
            }
        }
        epic.problems.extend(by_hand::problems(e, &epic.criteria).into_iter().map(Fault::from));
        if e.status != "done" {
            epic.problems.extend(declared(e, names));
            epic.problems.extend(agreed::problem(&e.id, e.agreed.as_deref()).map(Fault::from));
            let drawn = names.as_ref().map_or(&[][..], |held| &held.drawn);
            let design = design::problems(&e.id, e.design.as_ref(), &e.contexts, drawn, source);
            epic.problems.extend(design.into_iter().map(Fault::from));
        }
    }
    epic
}

fn declared(e: &Story, names: &Result<Contexts, String>) -> Vec<Fault> {
    let mut out: Vec<Fault> = Vec::new();
    for word in &e.how_to {
        out.push(
            format!(
                "story {} says how to build it: its section holds `{word}`: a story holds its outcome and its \
                 criteria, never a crate or a source path or the fixtures to make (docs/design/epics/index.md, \
                 Stories; D-028)",
                e.id
            )
            .into(),
        );
    }
    for line in &e.old_lines {
        out.push(
            format!(
                "story {} still holds a {line} line: an open story names no files to read and cites no other \
                 program's source (docs/design/epics/index.md, Format; D-024)",
                e.id
            )
            .into(),
        );
    }
    if e.has_files {
        out.push(
            format!(
                "story {} still lists Files: an open story declares its Contexts (and, if it likes, Commands) \
             in their place (docs/design/epics/index.md, Format; D-010)",
                e.id
            )
            .into(),
        );
    }
    if e.contexts.is_empty() {
        out.push(format!(
            "story {} has no Contexts: `- **Contexts**: <name>; <name>…`, the declaration's names of the contexts it \
             works in",
            e.id
        ).into());
        return out;
    }
    match names {
        Err(why) => out.push(format!("story {}'s Contexts cannot be checked: {why}", e.id).into()),
        Ok(Contexts { names, .. }) => {
            for name in e.contexts.iter().filter(|n| !names.contains(n)) {
                let key = format!("story {} names the context {name:?}, which the declaration does not hold", e.id);
                out.push(Fault { said: format!("{key}: it holds {}", names.join("; ")), key });
            }
        }
    }
    out
}

fn contexts(value: &str) -> Vec<String> {
    value.trim().trim_end_matches('.').split(';').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
}

fn commands(value: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for span in value.split('`').skip(1).step_by(2) {
        let Some(verb) = span.trim().strip_prefix("pinax ").and_then(|rest| rest.split_whitespace().next()) else {
            continue;
        };
        if !out.iter().any(|v| v == verb) {
            out.push(verb.to_string());
        }
    }
    out
}

fn section_from(lines: &[&str], at: usize, skipped: usize) -> Section {
    let heading = |l: &str| l.starts_with("# ") || l.starts_with("## ") || l.starts_with("### ");
    let next = lines[at + 1..].iter().position(|l| heading(l)).map_or(lines.len(), |n| at + 1 + n);
    let end = (at..next).rev().find(|&j| !lines[j].trim().is_empty()).unwrap_or(at);
    Section { start: skipped + at + 1, end: skipped + end + 1 }
}

fn done_commands(value: &str) -> Vec<String> {
    value
        .split('`')
        .skip(1)
        .step_by(2)
        .flat_map(|span| span.split("&&"))
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(String::from)
        .collect()
}

fn spec_risk(value: &str) -> Option<String> {
    let prose: String = value
        .split('`')
        .enumerate()
        .map(|(i, part)| if i % 2 == 1 { "code" } else { part })
        .collect::<Vec<_>>()
        .concat();
    prose.match_indices("Risk:").find_map(|(at, word)| {
        let before = &prose[..at];
        let starts = before.is_empty()
            || (before.ends_with(char::is_whitespace) && before.trim_end().ends_with(['.', '!', '?']));
        let after = prose[at + word.len()..].trim_start();
        let level = ["low", "medium", "high"].into_iter().find(|l| after.starts_with(&format!("{l}.")))?;
        let rest = &after[level.len() + 1..];
        (starts && (rest.is_empty() || rest.starts_with(char::is_whitespace))).then(|| level.to_string())
    })
}

fn list_item(t: &str) -> bool {
    let numbered = t.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = &t[..t.len() - numbered.len()];
    ["- ", "* ", "+ "].iter().any(|m| t.starts_with(m))
        || (number.parse::<u64>() == Ok(1) && (numbered.starts_with(". ") || numbered.starts_with(") ")))
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn strip_frontmatter(text: &str) -> &str {
    if let Some(rest) = text.strip_prefix("---\n")
        && let Some(end) = rest.find("\n---\n")
    {
        return &rest[end + 5..];
    }
    text
}

fn field(item: &str) -> (String, String) {
    let rest = item.trim_start_matches("- **");
    match rest.split_once("**:") {
        Some((name, value)) => (name.trim().to_string(), value.trim().to_string()),
        None => (String::new(), String::new()),
    }
}

fn criterion(item: &str) -> Option<Criterion> {
    let rest = item.trim_start_matches("- **");
    let (label, rest) = rest.split_once("**")?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('`')?;
    let (tag, text) = rest.split_once('`')?;
    let text = text.trim_start_matches(':').trim();
    Some(Criterion { label: label.trim().into(), tag: tag.trim().into(), text: text.into() })
}

fn prose<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut in_field = false;
    for line in lines {
        let t = line.trim_start();
        if line.starts_with("- **") {
            in_field = !criterion(line).is_some_and(|c| is_label(&c.label));
        } else if indent(line) == 0 || t.is_empty() {
            in_field = false;
        }
        if !in_field {
            out.push(*line);
        }
    }
    out
}

fn is_label(label: &str) -> bool {
    let Some(rest) = label.strip_prefix("AC") else { return false };
    let letters = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    letters.len() < rest.len() && letters.chars().all(|c| c.is_ascii_lowercase())
}

fn ids(value: &str) -> Vec<String> {
    let v = value.trim().trim_end_matches('.');
    if matches!(v.to_lowercase().as_str(), "nothing" | "none" | "") {
        return Vec::new();
    }
    v.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().any(|c| c.is_ascii_digit()) && *s != "and")
        .map(String::from)
        .collect()
}
