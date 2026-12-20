//! The build loop's epic reader, the one reader of the epics:
//! `cargo run -q -p xtask -- epic <epic id | path | next> [--story <id>] [--at <rev>]`.
//!
//! Prints the epic and the story to build as JSON, or, with exit status 1, why nothing is ready; a story named by
//! `--story` that is not ready is printed all the same, beside why. Epics live in docs/design/epics/*.md (all but
//! index.md and _template.md), in the format docs/design/epics/index.md describes, as the tree has them, or, with
//! `--at`, as that commit holds them (read through git). Story ids are unique across every epic, so a story may depend
//! on one in another epic. For a story it gives what the loop takes from it alone: its size and its risk each with its
//! reason, its done check's commands, its status and its Refactor field.
//!
//! An open story declares the contexts it works in (D-010), by the names the loop's table of the architecture
//! declaration gives them (`.claude/skills/pinax/loop/declaration.json`, which archcheck derives), and may name the
//! commands it adds or extends and, a refactor, what it keeps and deletes; a done story's Files and Read lines are
//! history, never read (D-024: the builder chooses its own reading). A story may hold its own criteria under it, given
//! as the epic's are, and an open story whose section says how to build it (a crate's or a source path, the brain tests
//! to port, the fixtures to make) is a problem of its epic (D-028).

use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const EPICS: &str = "docs/design/epics";

/// The loop's table of the architecture declaration, from the tree's root: where the context names come from.
const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

#[derive(Serialize, Clone, Debug, Default)]
struct Story {
    id: String,
    title: String,
    size: String,
    /// Why the story has its size, written after it on its line (`M: <reason>`, D-007); none when only the size is.
    size_reason: Option<String>,
    /// Its declared risk: what its Risk line says before the first colon (`low`, `medium` or `high` when declared
    /// well, which the loop judges); none with no Risk line.
    risk: Option<String>,
    /// Why it has that risk: what its Risk line says after the first colon; none when nothing does.
    risk_reason: Option<String>,
    status: String,
    depends_on: Vec<String>,
    open_decisions: String,
    done_when: String,
    /// The commands of its done check: each code span of its Done when line, split at `&&`.
    done_commands: Vec<String>,
    /// The risk its done check names in a sentence of its own outside a code span (`Risk: high.`), which raises the
    /// story's risk and never lowers it; none when it names none.
    spec_risk: Option<String>,
    /// The runtime contexts of the declaration it works in, by their names (its Contexts line).
    contexts: Vec<String>,
    /// The verbs of the commands it adds or extends (its optional Commands line: `pinax <verb>`, …).
    commands: Vec<String>,
    /// What a story that changes no behaviour keeps and deletes (its optional Refactor line); none for any other.
    refactor: Option<String>,
    /// Where its section is in its epic's file: from its heading's line to its last line before the next heading, each
    /// counted from 1, so the loop prints it without reading the Markdown.
    section: Option<Section>,
    /// Whether it carries a Files list: history on a done story, a problem on an open one.
    #[serde(skip)]
    has_files: bool,
    /// The words of how to build it its section holds (HOW_TO), each once: a problem on an open story (D-028).
    #[serde(skip)]
    how_to: Vec<&'static str>,
}

/// What an open story never holds (D-028): a crate's or a source file's path, the brain tests to port, the fixtures to
/// make. A story says what to build; the architecture's checks, red and the reviewers judge how.
const HOW_TO: [&str; 4] = ["crates/", "src/", "Brain tests to cover", "Also: fixtures"];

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
    problems: Vec<String>,
}

#[derive(Serialize)]
struct Ready<'a> {
    path: &'a str,
    epic: &'a str,
    title: &'a str,
    story: &'a Story,
    criteria: &'a [Criterion],
    /// Why the story named by `--story` is not ready; absent when it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    not_ready: Option<Vec<String>>,
}

/// Where the epics are read from: the tree, or a commit, through git.
enum Source {
    Tree,
    At(String),
}

impl Source {
    /// A file's text, by its path from the tree's root.
    fn read(&self, rel: &str) -> Result<String> {
        match self {
            Source::Tree => {
                fs::read_to_string(rel).with_context(|| format!("reading {rel} (run from the checkout's root)"))
            }
            Source::At(rev) => git(&["show", &format!("{rev}:{rel}")]),
        }
    }

    /// The epics' files, sorted: every `.md` of the epics folder but the index and the template.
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

/// Git's output for `args`, run in the current directory; an error naming the command and what git said, when it fails.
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
    const USAGE: &str = "usage: xtask epic <epic id | path | next> [--story <id>] [--at <rev>]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("epic") => {}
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
    let epics = load_all(&source)?;
    let done: HashMap<&str, bool> =
        epics.iter().flat_map(|s| s.stories.iter().map(|e| (e.id.as_str(), e.status == "done"))).collect();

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
            reasons.extend(epic.problems.iter().map(|p| format!("{}: {p}", epic.id)));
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
                // An epic builds its stories in order: the first open one that is not ready blocks the rest.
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

/// Why a story cannot be built now; empty when it can.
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
    // A size is a judgement of what the story risks and holds (epics/index.md), so no count bounds it.
    if !matches!(story.size.as_str(), "XS" | "S" | "M") {
        why.push(format!("size must be XS, S or M, not {:?}: split it", story.size));
        return why;
    }
    if story.done_when.trim().is_empty() {
        why.push("no done check".into());
    }
    why
}

/// The context names the declaration holds, in its order, from the loop's table of it as the source has it; why not,
/// when it cannot be read.
fn context_names(source: &Source) -> Result<Vec<String>, String> {
    let text = source.read(TABLE).map_err(|e| format!("{TABLE} cannot be read ({e:#})"))?;
    let table: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{TABLE} is not JSON ({e})"))?;
    let all = table["contexts"].as_array().ok_or_else(|| format!("{TABLE} holds no contexts"))?;
    Ok(all.iter().filter_map(|c| c["name"].as_str().map(str::to_string)).collect())
}

fn load_all(source: &Source) -> Result<Vec<Epic>> {
    let names = context_names(source);
    let mut epics: Vec<Epic> =
        source.epics()?.into_iter().map(|p| Ok(parse(&source.read(&p)?, p, &names))).collect::<Result<_>>()?;
    // Story ids are unique across every epic (index.md): a story id two epics hold is a problem of each.
    let held: Vec<(String, String)> =
        epics.iter().flat_map(|s| s.stories.iter().map(|e| (e.id.clone(), s.id.clone()))).collect();
    for epic in &mut epics {
        for story in &epic.stories {
            for (id, other) in &held {
                if *id == story.id && *other != epic.id {
                    epic.problems.push(format!("story {id} is also held by {other}"));
                }
            }
        }
    }
    Ok(epics)
}

fn parse(text: &str, path: String, names: &Result<Vec<String>, String>) -> Epic {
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
    // The lines the front matter takes: a story's section is counted from the file's first line.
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
                let text = prose(&all[at..=found.end - skipped - 1]);
                let how_to = HOW_TO.into_iter().filter(|w| text.iter().any(|l| l.contains(w))).collect();
                epic.stories.push(Story {
                    id: id.trim().into(),
                    title: title.trim().into(),
                    section: Some(found),
                    how_to,
                    ..Story::default()
                });
            }
        } else if line.starts_with("- **") {
            // A field or a criterion, with its continuation lines: indented under it (the epics wrap by two
            // spaces), never a nested list item.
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
                    // A criterion under a story is that story's alone (D-028): given as the epic's are, its text
                    // opening with the story's id.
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
                        // A done story's Read line is history, never read (D-024): which files to read is the
                        // builder's to find. Its Files are history too: noted, never read (D-010). Their entries are
                        // nested list items, which no field takes.
                        "Files" => story.has_files = true,
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
    if epic.id.is_empty() {
        epic.problems.push("no `# <id>: <title>` heading".into());
    }
    if !epic.has_done {
        epic.problems.push("no `## When it is done` section".into());
    }
    if epic.criteria.is_empty() {
        epic.problems.push("no acceptance criteria".into());
    }
    for e in &epic.stories {
        for (name, empty) in
            [("Size", e.size.is_empty()), ("Status", e.status.is_empty()), ("Done when", e.done_when.is_empty())]
        {
            if empty {
                epic.problems.push(format!("story {} has no {name}", e.id));
            }
        }
        if e.status != "done" {
            epic.problems.extend(declared(e, names));
        }
    }
    epic
}

/// What a story that is not done declares wrongly (D-010): no Contexts, a name the declaration does not hold (named
/// beside those it holds), or a Files list, which only a done story keeps, as history.
fn declared(e: &Story, names: &Result<Vec<String>, String>) -> Vec<String> {
    let mut out = Vec::new();
    if !e.how_to.is_empty() {
        out.push(format!(
            "story {} says how to build it: its section holds {}: a story holds its outcome, its criteria, its \
             departures from brain and the brain reference, never a crate or a source path, the brain tests to port \
             or the fixtures to make (docs/design/epics/index.md, Stories; D-028)",
            e.id,
            e.how_to.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(", ")
        ));
    }
    if e.has_files {
        out.push(format!(
            "story {} still lists Files: an open story declares its Contexts (and, if it likes, Commands) \
             in their place (docs/design/epics/index.md, Format; D-010)",
            e.id
        ));
    }
    if e.contexts.is_empty() {
        out.push(format!(
            "story {} has no Contexts: `- **Contexts**: <name>; <name>…`, the declaration's names of the contexts it \
             works in",
            e.id
        ));
        return out;
    }
    match names {
        Err(why) => out.push(format!("story {}'s Contexts cannot be checked: {why}", e.id)),
        Ok(names) => {
            for name in e.contexts.iter().filter(|n| !names.contains(n)) {
                out.push(format!(
                    "story {} names the context {name:?}, which the declaration does not hold: it holds {}",
                    e.id,
                    names.join("; ")
                ));
            }
        }
    }
    out
}

/// The names of a Contexts line, separated by semicolons (a name may hold a comma).
fn contexts(value: &str) -> Vec<String> {
    value.trim().trim_end_matches('.').split(';').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
}

/// The verbs of a Commands line: the word after `pinax` in each of its code spans, once each, in its order.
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

/// A story's section, its heading at `at` of the epic's body: from the heading to its last line that is not blank before
/// the next heading of the levels the epic uses (`#`, `##`, `###`), counted from the file's first line (`skipped`, the
/// lines of its front matter, before the body).
fn section_from(lines: &[&str], at: usize, skipped: usize) -> Section {
    let heading = |l: &str| l.starts_with("# ") || l.starts_with("## ") || l.starts_with("### ");
    let next = lines[at + 1..].iter().position(|l| heading(l)).map_or(lines.len(), |n| at + 1 + n);
    let end = (at..next).rev().find(|&j| !lines[j].trim().is_empty()).unwrap_or(at);
    Section { start: skipped + at + 1, end: skipped + end + 1 }
}

/// The commands of a Done when line: each of its code spans, split at `&&`, each trimmed.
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

/// The risk a done check names in a sentence of its own, `Risk: <level>.`, outside a code span: a span that quotes
/// the rule (`` `Risk: high.` ``) rates nothing, and a span stands as a word, so a sentence that ends on one still ends.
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

/// Whether a line, its indent trimmed, starts a list item that interrupts the lines it follows: a bullet (`-`, `*`,
/// `+`) or the number 1 and `.` or `)`, then a space. CommonMark lets an ordered list interrupt a paragraph only when it
/// starts at 1, so a wrapped line that opens with another number (`642) and the reviewers' lenses`) goes on its field.
fn list_item(t: &str) -> bool {
    let numbered = t.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = &t[..t.len() - numbered.len()];
    ["- ", "* ", "+ "].iter().any(|m| t.starts_with(m))
        || (number.parse::<u64>() == Ok(1) && (numbered.starts_with(". ") || numbered.starts_with(") ")))
}

/// How far a line is indented: its leading spaces and tabs.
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

/// `- **Name**: value` as (Name, value).
fn field(item: &str) -> (String, String) {
    let rest = item.trim_start_matches("- **");
    match rest.split_once("**:") {
        Some((name, value)) => (name.trim().to_string(), value.trim().to_string()),
        None => (String::new(), String::new()),
    }
}

/// `- **AC1** `test`: text` as a criterion.
fn criterion(item: &str) -> Option<Criterion> {
    let rest = item.trim_start_matches("- **");
    let (label, rest) = rest.split_once("**")?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('`')?;
    let (tag, text) = rest.split_once('`')?;
    let text = text.trim_start_matches(':').trim();
    Some(Criterion { label: label.trim().into(), tag: tag.trim().into(), text: text.into() })
}

/// A story's prose and criteria, its fields left out (a field and the lines wrapped under it): what the HOW_TO words
/// are looked for in, since a done story's history (a Files or Read field) and an open one's Read field are never read.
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

/// Whether a bold item's label is a criterion's: `AC`, a number, then lowercase letters if any (`AC2`, `AC2a`).
fn is_label(label: &str) -> bool {
    let Some(rest) = label.strip_prefix("AC") else { return false };
    let letters = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    letters.len() < rest.len() && letters.chars().all(|c| c.is_ascii_lowercase())
}

/// Story ids from a "Depends on" value: none for "nothing" or "none".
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
