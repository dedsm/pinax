//! The build loop's story reader: `cargo run -q -p xtask -- story <story id | path | next> [--epic <id>]`.
//!
//! Prints the story and the epic to build as JSON, or, with exit status 1, why nothing is ready. Stories live in
//! docs/design/stories/*.md (all but index.md and _template.md), in the format docs/design/stories/index.md describes.
//! Epic ids are unique across every story, so an epic may depend on one in another story.
//!
//! An open epic declares the contexts it works in (D-010), by the names the loop's table of the architecture
//! declaration gives them (`.claude/skills/pinax/loop/declaration.json`, which archcheck derives), and may name the
//! commands it adds or extends and the files worth reading first; a done epic's Files are history, never read.

use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const STORIES: &str = "docs/design/stories";

/// The loop's table of the architecture declaration, from the tree's root: where the context names come from.
const TABLE: &str = ".claude/skills/pinax/loop/declaration.json";

#[derive(Serialize, Clone, Debug, Default)]
struct Epic {
    id: String,
    title: String,
    size: String,
    /// Why the epic has its size, written after it on its line (`M: <reason>`, D-007); none when only the size is.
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
    /// Whether it carries a Files list: history on a done epic, a problem on an open one.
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
struct Story {
    path: String,
    id: String,
    title: String,
    has_done: bool,
    criteria: Vec<Criterion>,
    epics: Vec<Epic>,
    problems: Vec<String>,
}

#[derive(Serialize)]
struct Ready<'a> {
    path: &'a str,
    story: &'a str,
    title: &'a str,
    epic: &'a Epic,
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
        Some("story") => {}
        _ => bail!("usage: xtask story <story id | path | next> [--epic <id>]"),
    }
    let target = args.get(1).context("usage: xtask story <story id | path | next> [--epic <id>]")?;
    let epic_id = match args.get(2).map(String::as_str) {
        Some("--epic") => Some(args.get(3).context("--epic needs an id")?.clone()),
        Some(other) => bail!("unexpected argument {other}"),
        None => None,
    };
    let stories = load_all()?;
    let done: HashMap<&str, bool> =
        stories.iter().flat_map(|s| s.epics.iter().map(|e| (e.id.as_str(), e.status == "done"))).collect();

    let chosen: Vec<&Story> = if target == "next" {
        stories.iter().collect()
    } else {
        let found: Vec<&Story> = stories
            .iter()
            .filter(|s| s.id == *target || s.path == *target || s.path.ends_with(target.as_str()))
            .collect();
        if found.is_empty() {
            return not_ready(&[format!("no story {target} in {STORIES}")]);
        }
        found
    };

    let mut reasons = Vec::new();
    for story in chosen {
        if !story.problems.is_empty() {
            reasons.extend(story.problems.iter().map(|p| format!("{}: {p}", story.id)));
            continue;
        }
        let candidates: Vec<&Epic> = match &epic_id {
            Some(id) => story.epics.iter().filter(|e| e.id == *id).collect(),
            None => story.epics.iter().filter(|e| e.status == "open").collect(),
        };
        for epic in candidates {
            let why = blockers(epic, &done);
            if why.is_empty() {
                let ready =
                    Ready { path: &story.path, story: &story.id, title: &story.title, epic, criteria: &story.criteria };
                println!("{}", serde_json::to_string_pretty(&ready)?);
                return Ok(ExitCode::SUCCESS);
            }
            reasons.extend(why.into_iter().map(|w| format!("{}: {w}", epic.id)));
            if epic_id.is_none() && target != "next" {
                // A story builds its epics in order: the first open one that is not ready blocks the rest.
                break;
            }
        }
        if let Some(id) = &epic_id
            && !story.epics.iter().any(|e| e.id == *id)
        {
            reasons.push(format!("{}: no epic {id}", story.id));
        }
    }
    if reasons.is_empty() {
        reasons.push("every epic is done".into());
    }
    not_ready(&reasons)
}

fn not_ready(reasons: &[String]) -> Result<ExitCode> {
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "not_ready": reasons }))?);
    Ok(ExitCode::from(1))
}

/// Why an epic cannot be built now; empty when it can.
fn blockers(epic: &Epic, done: &HashMap<&str, bool>) -> Vec<String> {
    let mut why = Vec::new();
    if epic.status != "open" {
        why.push(format!("status is {}, not open", epic.status));
    }
    for dep in &epic.depends_on {
        match done.get(dep.as_str()) {
            Some(true) => {}
            Some(false) => why.push(format!("depends on {dep}, which is not done")),
            None => why.push(format!("depends on {dep}, which no story holds")),
        }
    }
    if !matches!(epic.open_decisions.to_lowercase().as_str(), "none" | "") {
        why.push(format!("waits on open decisions: {}", epic.open_decisions));
    }
    // A size is a judgement of what the epic risks and holds (stories/index.md), so no count bounds it.
    if !matches!(epic.size.as_str(), "XS" | "S" | "M") {
        why.push(format!("size must be XS, S or M, not {:?}: split it", epic.size));
        return why;
    }
    if epic.done_when.trim().is_empty() {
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

fn load_all() -> Result<Vec<Story>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(STORIES)
        .with_context(|| format!("reading {STORIES} (run from the checkout's root)"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|x| x == "md")
                && !matches!(p.file_name().and_then(|n| n.to_str()), Some("index.md" | "_template.md"))
        })
        .collect();
    paths.sort();
    let names = context_names();
    paths.iter().map(|p| parse(p, &names)).collect()
}

fn parse(path: &Path, names: &Result<Vec<String>, String>) -> Result<Story> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let rel = path.to_string_lossy().into_owned();
    let mut story = Story {
        path: rel,
        id: String::new(),
        title: String::new(),
        has_done: false,
        criteria: Vec::new(),
        epics: Vec::new(),
        problems: Vec::new(),
    };
    let body = strip_frontmatter(&text);
    let mut section = "";
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(h) = line.strip_prefix("# ") {
            let (id, title) = h.split_once(": ").unwrap_or((h, ""));
            story.id = id.trim().to_string();
            story.title = title.trim().to_string();
        } else if let Some(h) = line.strip_prefix("## ") {
            section = match h.trim() {
                "When it is done" => {
                    story.has_done = true;
                    "done"
                }
                "Acceptance criteria" => "criteria",
                "Epics" => "epics",
                _ => "",
            };
        } else if let Some(h) = line.strip_prefix("### ") {
            if section == "epics" {
                let (id, title) = h.split_once(": ").unwrap_or((h, ""));
                story.epics.push(Epic { id: id.trim().into(), title: title.trim().into(), ..Epic::default() });
            }
        } else if line.starts_with("- **") {
            // A field or a criterion, with its continuation lines: indented under it (the stories wrap by two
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
                        story.criteria.push(c);
                    }
                }
                "epics" => {
                    let Some(epic) = story.epics.last_mut() else { continue };
                    let (name, value) = field(&item);
                    match name.as_str() {
                        "Size" => {
                            let (size, reason) = value.split_once(':').unwrap_or((&value, ""));
                            epic.size = size.trim().to_string();
                            epic.size_reason = Some(reason.trim()).filter(|r| !r.is_empty()).map(str::to_string);
                        }
                        "Status" => epic.status = value.to_lowercase(),
                        "Depends on" => epic.depends_on = ids(&value),
                        "Open decisions" => epic.open_decisions = value,
                        "Done when" => epic.done_when = value,
                        "Contexts" => epic.contexts = contexts(&value),
                        "Commands" => epic.commands = commands(&value),
                        "Read" => epic.read = reads(&value),
                        // A done epic's Files are history: noted, never read (D-010). Its entries are nested list
                        // items, which no field takes.
                        "Files" => epic.has_files = true,
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
    if story.id.is_empty() {
        story.problems.push("no `# <id>: <title>` heading".into());
    }
    if !story.has_done {
        story.problems.push("no `## When it is done` section".into());
    }
    if story.criteria.is_empty() {
        story.problems.push("no acceptance criteria".into());
    }
    for e in &story.epics {
        for (name, empty) in
            [("Size", e.size.is_empty()), ("Status", e.status.is_empty()), ("Done when", e.done_when.is_empty())]
        {
            if empty {
                story.problems.push(format!("epic {} has no {name}", e.id));
            }
        }
        if e.status != "done" {
            story.problems.extend(declared(e, names));
        }
    }
    Ok(story)
}

/// What an epic that is not done declares wrongly (D-010): no Contexts, a name the declaration does not hold (named
/// beside those it holds), or a Files list, which only a done epic keeps, as history.
fn declared(e: &Epic, names: &Result<Vec<String>, String>) -> Vec<String> {
    let mut out = Vec::new();
    if e.has_files {
        out.push(format!(
            "epic {} still lists Files: an open epic declares its Contexts (and, if it likes, Commands and Read) \
             in their place (docs/design/stories/index.md, Format; D-010)",
            e.id
        ));
    }
    if e.contexts.is_empty() {
        out.push(format!(
            "epic {} has no Contexts: `- **Contexts**: <name>; <name>…`, the declaration's names of the contexts it \
             works in",
            e.id
        ));
        return out;
    }
    match names {
        Err(why) => out.push(format!("epic {}'s Contexts cannot be checked: {why}", e.id)),
        Ok(names) => {
            for name in e.contexts.iter().filter(|n| !names.contains(n)) {
                out.push(format!(
                    "epic {} names the context {name:?}, which the declaration does not hold: it holds {}",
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

/// Epic ids from a "Depends on" value: none for "nothing" or "none".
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
