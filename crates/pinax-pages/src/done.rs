//! `pinax done PAGE` (brain.py 4633–4652, `_plan_done`).

use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;

use crate::frontmatter::serialize;
use crate::new::Store;
use crate::page::Value;
use crate::plan::Plan;
use crate::schema::Status;
use crate::set::{EditError, errors, invalid, read};

const PRE_DATED: &str = "refusing to write invalid page — these problems pre-date `done`; fix the listed fields (or \
                          run /pinax --sync) and retry:";

/// The plan that marks the page at `path` in `store` done, today being `today`.
pub fn done(path: &RelPath, store: &Store<'_>, today: Date) -> Result<Plan, EditError> {
    let mut page = read(store.files, path)?;
    page.set("status", Value::Text(Status::Done.name().to_owned()));
    if page.get("finished").is_none_or(Value::is_falsy) {
        page.set("finished", Value::Text(today.to_string()));
    }
    page.set("updated", Value::Text(today.to_string()));
    let errors = errors(path, &page, store);
    if !errors.is_empty() {
        return Err(invalid(PRE_DATED, &errors));
    }
    let finished = page.get("finished").map(Value::to_python_str).unwrap_or_default();
    let mut plan = Plan::default();
    plan.put(store.files, path.clone(), serialize(&page));
    plan.say(format!("{path}: done ({finished})"));
    Ok(plan)
}
