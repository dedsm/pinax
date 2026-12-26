use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use pinax_promises::file::{Stamp, TaskFile};
use pinax_promises::ports::{Imported, TasksElsewhere};
use pinax_promises::task::Progress;
use serde::Deserialize;
use serde_json::Value;

const STATUSES: [&str; 8] =
    ["pending", "active", "paused", "resolved", "delegated", "deferred", "template", "recurring"];

const RESOLVED: &str = "resolved";

const FILE: &str = "yml";

const NO_DATE: &str = "0001-";

pub struct Repository {
    pub folder: PathBuf,
}

#[derive(Deserialize)]
struct Held {
    summary: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    created: Option<String>,
    #[serde(default)]
    resolved: Option<String>,
    #[serde(default)]
    due: Option<String>,
    #[serde(flatten)]
    others: BTreeMap<String, Value>,
}

fn at(path: &Path) -> impl Fn(String) -> String {
    move |why| format!("{}: {why}", path.display())
}

fn some(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.is_empty())
}

fn stamp(text: Option<String>) -> Result<Option<Stamp>, String> {
    let given = some(text).filter(|text| !text.starts_with(NO_DATE));
    given.map(|text| text.parse::<Stamp>().map_err(|why| why.to_string())).transpose()
}

// D-042
fn is_guarded(text: &str) -> bool {
    let text = text.trim_start_matches(' ');
    let lower = text.to_lowercase();
    let signed = text.len() > 1 && (text.starts_with('+') || text.starts_with('-'));
    let named = ["project:", "due:", "due.", "template:"].iter().any(|p| lower.starts_with(p));
    signed || named || matches!(text, "--" | "/" | "P0" | "P1" | "P2" | "P3")
}

fn unguarded(summary: String) -> String {
    match summary.strip_prefix(' ').filter(|rest| is_guarded(rest)) {
        Some(rest) => rest.to_owned(),
        None => summary,
    }
}

fn field(value: Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => some(Some(text)),
        Value::Array(items) if items.is_empty() => None,
        Value::Object(keys) if keys.is_empty() => None,
        other => Some(other.to_string()),
    }
}

fn task_file(status: &str, text: &str) -> Result<TaskFile, String> {
    let held: Held = serde_saphyr::from_str(text).map_err(|why| why.to_string())?;
    let mut fields: BTreeMap<String, String> =
        held.others.into_iter().filter_map(|(name, value)| Some((name, field(value)?))).collect();
    let state = match status {
        "active" => Progress::Started,
        "paused" => Progress::Stopped,
        "pending" | RESOLVED => Progress::Open,
        other => {
            fields.insert("state".to_owned(), other.to_owned());
            Progress::Open
        }
    };
    Ok(TaskFile {
        text: unguarded(held.summary),
        state,
        tags: held.tags.unwrap_or_default(),
        project: some(held.project),
        due: stamp(held.due)?.and_then(|due| due.date()).and_then(Stamp::on),
        created: stamp(held.created)?,
        done: stamp(held.resolved)?.filter(|_| status == RESOLVED),
        notes: some(held.notes),
        fields,
    })
}

fn files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(folder)?.map(|entry| Ok(entry?.path())).collect::<std::io::Result<Vec<_>>>()?;
    paths.retain(|path| path.extension().is_some_and(|suffix| suffix == FILE));
    paths.sort();
    Ok(paths)
}

impl TasksElsewhere for Repository {
    fn tasks(&self) -> Result<Vec<Imported>, String> {
        let held: Vec<(&str, PathBuf)> = STATUSES
            .into_iter()
            .map(|status| (status, self.folder.join(status)))
            .filter(|(_, folder)| folder.is_dir())
            .collect();
        if held.is_empty() {
            let named = STATUSES.join(", ");
            return Err(at(&self.folder)(format!("no dstask repository: it has no folder of tasks ({named})")));
        }
        let mut tasks = Vec::new();
        let mut read: BTreeMap<String, PathBuf> = BTreeMap::new();
        for (status, folder) in held {
            for path in files(&folder).map_err(|why| at(&folder)(why.to_string()))? {
                let id =
                    path.file_stem().and_then(|stem| stem.to_str()).ok_or_else(|| at(&path)("no name".to_owned()))?;
                let text = fs::read_to_string(&path).map_err(|why| at(&path)(why.to_string()))?;
                let file = task_file(status, &text).map_err(at(&path))?;
                let task = Imported::of(id, status == RESOLVED, file).map_err(at(&path))?;
                if let Some(other) = read.insert(task.id().to_owned(), path.clone()) {
                    return Err(at(&path)(format!("the same task is in {} too: keep one of them", other.display())));
                }
                tasks.push(task);
            }
        }
        Ok(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_of(summary: &str) -> String {
        task_file("pending", &format!("summary: '{summary}'\n")).expect("a task").text
    }

    #[test]
    fn only_the_space_pinax_put_before_a_text_dstask_would_have_read_is_taken_off() {
        assert_eq!(text_of(" +5 seats"), "+5 seats");
        assert_eq!(text_of(" Project:x"), "Project:x");
        assert_eq!(text_of("  --"), " --");
        assert_eq!(text_of(" a plain text"), " a plain text");
        assert_eq!(text_of("+5 seats"), "+5 seats");
    }

    #[test]
    fn what_pinax_has_no_place_for_is_kept_by_its_name_and_what_is_empty_is_not() {
        let text = "summary: a\npriority: P1\nweight: 3\nnothing:\nnone: []\nwhere: {at: home}\n";
        let task = task_file("deferred", text).expect("a task");
        let fields: Vec<(&str, &str)> = task.fields.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(fields, [("priority", "P1"), ("state", "deferred"), ("weight", "3"), ("where", r#"{"at":"home"}"#)]);
        assert_eq!(task.done, None);
    }
}
