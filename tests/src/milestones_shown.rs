use serde_json::{Value, json};

use crate::Asking;
use crate::inbox::{FLEET, ROUTE, SAIL};
use crate::page_read::said_of;
use crate::work_changed::{JIB, KEEL, SEA, SHELF, unsaved};

pub const MILESTONE: &str = "/api/milestone";

pub const CUTTER: &str = "projects/cutter.md";

pub const PIER: &str = "projects/pier.md";

pub const NONE_YET: &str = "None yet. A milestone is something you can say was reached or not, by a day.";

pub const HELD: &str = "\n## Milestones\n\n- [x] 2025-12-28 — The keel is laid ^maaaa\n- [ ] 2026-01-15 — Two ports live ^mbbbb\n\
                        - [ ] 2026-01-29 — Three ports live ^mcccc\n- [ ] Paint her ^mdddd\n\n## Decisions\n\nNone.\n";

pub fn with(kind: &str, title: &str, status: &str, body: &str) -> String {
    unsaved(kind, title, status, &[]) + body
}

pub fn planned() -> Vec<(&'static str, String)> {
    vec![
        (SAIL, with("goal", "Sail far", "active", HELD)),
        (FLEET, with("initiative", "The fleet", "active", HELD)),
        (ROUTE, with("project", "Route planner", "active", HELD)),
        (SEA, with("area", "The sea", "active", HELD)),
        (KEEL, with("project", "The keel", "done", HELD).replacen("\nowner:", "\nfinished: 2025-12-03\nowner:", 1)),
        (JIB, with("project", "The jib", "active", "\n## Decisions\n\nNone.\n")),
        (CUTTER, with("initiative", "The cutter", "active", "")),
        (PIER, with("project", "The pier", "active", "\n## Milestones\n\nWhat was promised.\n\n## Later\n\nPaint.\n")),
        (SHELF, with("goal", "Sail near", "archived", "")),
        ("areas/coast.md", with("area", "The coast", "active", "")),
        ("goals/tide.md", with("goal", "Turn the tide", "planned", "")),
    ]
}

fn steps(piece: &Value, found: &mut Vec<Value>) {
    if piece["is"] == "step" {
        found.push(piece.clone());
    }
    for held in piece["holds"].as_array().into_iter().flatten() {
        steps(held, found);
    }
}

pub fn steps_of(app: &mut Asking, path: &str) -> Vec<Value> {
    let mut found = Vec::new();
    steps(&json!({"holds": app.sheet(path)["body"]}), &mut found);
    found
}

#[track_caller]
pub fn shown(app: &mut Asking, path: &str, text: &str) -> Value {
    let steps = steps_of(app, path);
    let step = steps.iter().find(|step| said_of(&step["holds"]).starts_with(text));
    let step = step.unwrap_or_else(|| panic!("no step {text:?} on {path}: {steps:?}"));
    assert!(step["milestone"].is_object(), "{text:?} can be changed: {step}");
    step["milestone"].clone()
}

pub fn asks(path: &str, change: &Value) -> Value {
    json!({"path": path, "change": change})
}

pub fn reaches(of: &Value) -> Value {
    json!({ "reached": of })
}

pub fn reopens(of: &Value) -> Value {
    json!({ "reopened": of })
}

pub fn dates(of: &Value, to: &str) -> Value {
    json!({"dated": {"milestone": of, "to": to}})
}

pub fn adds(text: &str, on: &str) -> Value {
    json!({"added": {"text": text, "on": on}})
}
