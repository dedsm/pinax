//! The build loop's epic reader: `cargo run -q -p xtask -- epic <epic id | path | next> [--story <id>]`.
//!
//! Prints the epic and the story to build as JSON, or, with exit status 1, why nothing is ready. Epics live in
//! docs/design/epics/*.md (all but index.md and _template.md), in the format docs/design/epics/index.md describes.
//! Story ids are unique across every epic, so a story may depend on one in another epic.
//!
//! An open story declares the contexts it works in (D-010), by the names the loop's table of the architecture
//! declaration gives them (`.claude/skills/pinax/loop/declaration.json`, which archcheck derives), and may name the
//! commands it adds or extends and the files worth reading first, and, a refactor, what it keeps and deletes; a done
//! story's Files are history, never read.

use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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
    status: String,
    depends_on: Vec<String>,
    open_decisions: String,
    done_when: String,
    /// The runtime contexts of the declaration it works in, by their names (its Contexts line).
    contexts: Vec<String>,
    /// The verbs of the commands it adds or extends (its optional Commands line: `pinax <verb>`, …).
    commands: Vec<String>,
    /// The existing files worth reading as context, each with its reason (its optional Read line).
    read: Vec<ReadEntry>,
    /// What a story that changes no behaviour keeps and deletes (its optional Refactor line); none for any other.
    refactor: Option<String>,
    /// Whether it carries a Files list: history on a done story, a problem on an open one.
    #[serde(skip)]
    has_files: bool,
}

#[derive(Serialize, Clone, Debug, Default)]
struct ReadEntry {
    path: String,
    why: String,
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("epic") => {}
        _ => bail!("usage: xtask epic <epic id | path | next> [--story <id>]"),
    }
    let target = args.get(1).context("usage: xtask epic <epic id | path | next> [--story <id>]")?;
    let story_id = match args.get(2).map(String::as_str) {
        Some("--story") => Some(args.get(3).context("--story needs an id")?.clone()),
        Some(other) => bail!("unexpected argument {other}"),
        None => None,
    };
    let epics = load_all()?;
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
            let why = blockers(story, &done);
            if why.is_empty() {
                let ready =
                    Ready { path: &epic.path, epic: &epic.id, title: &epic.title, story, criteria: &epic.criteria };
                println!("{}", serde_json::to_string_pretty(&ready)?);
                return Ok(ExitCode::SUCCESS);
            }
            reasons.extend(why.into_iter().map(|w| format!("{}: {w}", story.id)));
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

/// The context names the declaration holds, in its order, from the loop's table of it; why not, when it cannot be
/// read.
fn context_names() -> Result<Vec<String>, String> {
    let text = fs::read_to_string(TABLE).map_err(|e| format!("{TABLE} cannot be read ({e})"))?;
    let table: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{TABLE} is not JSON ({e})"))?;
    let all = table["contexts"].as_array().ok_or_else(|| format!("{TABLE} holds no contexts"))?;
    Ok(all.iter().filter_map(|c| c["name"].as_str().map(str::to_string)).collect())
}

fn load_all() -> Result<Vec<Epic>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(EPICS)
        .with_context(|| format!("reading {EPICS} (run from the checkout's root)"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|x| x == "md")
                && !matches!(p.file_name().and_then(|n| n.to_str()), Some("index.md" | "_template.md"))
        })
        .collect();
    paths.sort();
    let names = context_names();
    let mut epics: Vec<Epic> = paths.iter().map(|p| parse(p, &names)).collect::<Result<_>>()?;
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

fn parse(path: &Path, names: &Result<Vec<String>, String>) -> Result<Epic> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let rel = path.to_string_lossy().into_owned();
    let mut epic = Epic {
        path: rel,
        id: String::new(),
        title: String::new(),
        has_done: false,
        criteria: Vec::new(),
        stories: Vec::new(),
        problems: Vec::new(),
    };
    let body = strip_frontmatter(&text);
    let mut section = "";
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(h) = line.strip_prefix("# ") {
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
                epic.stories.push(Story { id: id.trim().into(), title: title.trim().into(), ..Story::default() });
            }
        } else if line.starts_with("- **") {
            // A field or a criterion, with its continuation lines: indented under it (the epics wrap by two
            // spaces), never a nested list item.
            let mut item = line.to_string();
            while let Some(next) = lines.peek() {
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
                    let (name, value) = field(&item);
                    match name.as_str() {
                        "Size" => {
                            let (size, reason) = value.split_once(':').unwrap_or((&value, ""));
                            story.size = size.trim().to_string();
                            story.size_reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_string);
                        }
                        "Status" => story.status = value.to_lowercase(),
                        "Depends on" => story.depends_on = ids(&value),
                        "Open decisions" => story.open_decisions = value,
                        "Done when" => story.done_when = value,
                        "Contexts" => story.contexts = contexts(&value),
                        "Commands" => story.commands = commands(&value),
                        "Read" => story.read = reads(&value),
                        "Refactor" => story.refactor = Some(value).filter(|v| !v.is_empty()),
                        // A done story's Files are history: noted, never read (D-010). Its entries are nested list
                        // items, which no field takes.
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
    Ok(epic)
}

/// What a story that is not done declares wrongly (D-010): no Contexts, a name the declaration does not hold (named
/// beside those it holds), or a Files list, which only a done story keeps, as history.
fn declared(e: &Story, names: &Result<Vec<String>, String>) -> Vec<String> {
    let mut out = Vec::new();
    if e.has_files {
        out.push(format!(
            "story {} still lists Files: an open story declares its Contexts (and, if it likes, Commands and Read) \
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

/// The entries of a Read line, `` `path` — why; `path` — why ``: each path its code span, each reason the words after
/// it, an entry ending where a `;` is followed by the next entry's code span.
fn reads(value: &str) -> Vec<ReadEntry> {
    let mut out = Vec::new();
    let mut rest = value.trim();
    while let Some(after) = rest.strip_prefix('`') {
        let Some((path, tail)) = after.split_once('`') else { break };
        let (why, next) = match tail.find("; `") {
            Some(at) => (&tail[..at], &tail[at + 2..]),
            None => (tail, ""),
        };
        let why = why.trim().trim_start_matches(['—', '–', '-']).trim().trim_end_matches(['.', ';']).trim();
        out.push(ReadEntry { path: path.trim().to_string(), why: why.to_string() });
        rest = next.trim_start();
    }
    out
}

/// Whether a line, its indent trimmed, starts a list item: a bullet (`-`, `*`, `+`) or a number and `.` or `)`,
/// then a space.
fn list_item(t: &str) -> bool {
    let numbered = t.trim_start_matches(|c: char| c.is_ascii_digit());
    ["- ", "* ", "+ "].iter().any(|m| t.starts_with(m))
        || (numbered.len() < t.len() && (numbered.starts_with(". ") || numbered.starts_with(") ")))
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
