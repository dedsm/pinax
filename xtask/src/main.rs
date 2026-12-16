//! The build loop's story reader: `cargo run -q -p xtask -- story <story id | path | next> [--epic <id>]`.
//!
//! Prints the story and the epic to build as JSON, or, with exit status 1, why nothing is ready. Stories live in
//! docs/design/stories/*.md (all but index.md and _template.md), in the format docs/design/stories/index.md describes.
//! Epic ids are unique across every story, so an epic may depend on one in another story.

use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const STORIES: &str = "docs/design/stories";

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
    files: Vec<String>,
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
    // A size is a judgement of what the epic risks and holds (stories/index.md), so no count of its Files bounds it.
    if !matches!(epic.size.as_str(), "XS" | "S" | "M") {
        why.push(format!("size must be XS, S or M, not {:?}: split it", epic.size));
        return why;
    }
    if epic.done_when.trim().is_empty() {
        why.push("no done check".into());
    }
    why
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
    paths.iter().map(|p| parse(p)).collect()
}

fn parse(path: &Path) -> Result<Story> {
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
                        "Files" => {
                            // An entry is `path` — what changes: the path is its code span, and the words after it
                            // (on this line or the lines it wraps onto, indented deeper than its dash) are for
                            // people, never part of the path.
                            let mut spanned = false;
                            let mut dash = 0;
                            while let Some(next) = lines.peek() {
                                let t = next.trim_start();
                                if indent(next) > 0 && t.starts_with("- ") {
                                    let item = &t[2..];
                                    let span = item.strip_prefix('`').and_then(|r| r.split_once('`')).map(|(p, _)| p);
                                    spanned = span.is_some();
                                    dash = indent(next);
                                    epic.files.push(span.unwrap_or(item).trim().to_string());
                                    lines.next();
                                } else if !epic.files.is_empty() && !t.is_empty() && indent(next) > dash {
                                    if spanned {
                                        lines.next();
                                        continue;
                                    }
                                    if let Some(last) = epic.files.last_mut() {
                                        last.push(' ');
                                        last.push_str(t);
                                    }
                                    lines.next();
                                } else {
                                    break;
                                }
                            }
                        }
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
        for (name, empty) in [
            ("Size", e.size.is_empty()),
            ("Status", e.status.is_empty()),
            ("Done when", e.done_when.is_empty()),
            ("Files", e.files.is_empty()),
        ] {
            if empty {
                story.problems.push(format!("epic {} has no {name}", e.id));
            }
        }
    }
    Ok(story)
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
