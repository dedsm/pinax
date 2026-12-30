pub mod change;
pub mod closing;
pub mod notes;
pub mod work;

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::LazyLock;

use pinax_config::resolved::Resolved;
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_links::region::END;
use pinax_pages::frontmatter::{parse, serialize};
use pinax_pages::page::{Page, Value, stem};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::ShapeTag;
use pinax_tasks::people::{People, Tags, carries, own_tag, tag_of};
use pinax_tasks::task::{Task, TaskRead};
use regex::{NoExpand, Regex};

use self::work::Since;
use crate::sensitive::meeting_path;
use crate::state::{Meeting, Node, OpenTopic, SeriesState, grace, is_active, is_series, open_topics};
use crate::topics::{
    self, NOTES, TOPICS, TOPICS_COMMENT, clean, collapsed, decisions_of, heading_range, topic_problem, topics_of,
};

#[derive(Clone, Copy)]
pub struct World<'a> {
    pub pages: &'a [Node],
    pub index: &'a RefIndex<'a>,
    pub files: &'a dyn StoreFiles,
    pub config: &'a Resolved,
    pub tasks: &'a TaskRead,
    pub today: Date,
}

const UPDATED: &str = "updated";

const REGION_OPENS: &str = "<!-- BEGIN generated: pinax meet";
static PROMISES: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(r"(?s){}[^\n]*?-->.*?{}", regex::escape(REGION_OPENS), regex::escape(END));
    Regex::new(&pattern).expect("a valid pattern")
});

pub(crate) fn without_the_region(body: &str) -> Cow<'_, str> {
    PROMISES.replace_all(body, "")
}

fn not_found(why: String) -> Refusal {
    Refusal::new(RefusalCode::NotFound, why)
}

fn bad(why: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

pub fn series_named<'a>(named: &str, path: &RelPath, world: &World<'a>) -> Result<&'a Node, Refusal> {
    let Some(node) = world.pages.iter().find(|(p, _)| p == path) else {
        return Err(bad(format!("'{named}' is not a page with frontmatter")));
    };
    if is_series(&node.1) {
        return Ok(node);
    }
    if !ShapeTag::Person.on(&node.1) {
        return Err(bad(format!("'{named}' is neither a series nor a person page")));
    }
    let only_them = |series: &&'a Node| SeriesState::of(series, world.pages, world.index).is_with_only(path);
    let found: Vec<&'a Node> =
        world.pages.iter().filter(|(_, p)| is_series(p) && is_active(p)).filter(only_them).collect();
    match found.as_slice() {
        [] => Err(not_found(format!(
            "no active series with {named} (a 1:1 series has exactly that person in `with`; create one: pinax new \
             resource --series --with {} --cadence 1w)",
            stem(path.as_str())
        ))),
        [one] => Ok(one),
        many => {
            let names: Vec<String> =
                many.iter().map(|(p, s)| format!("{} ({})", title(p, s), stem(p.as_str()))).collect();
            Err(Refusal::new(
                RefusalCode::Ambiguous,
                format!("{} active series with {named}: {} — name one by its ID", many.len(), names.join(", ")),
            ))
        }
    }
}

pub fn title<'p>(path: &'p RelPath, page: &'p Page) -> &'p str {
    page.text("title").filter(|t| !t.is_empty()).unwrap_or_else(|| stem(path.as_str()))
}

impl<'a> World<'a> {
    pub fn state(&self, series: &'a Node) -> SeriesState<'a> {
        SeriesState::of(series, self.pages, self.index)
    }

    pub fn overdue(&self, state: &SeriesState<'a>) -> bool {
        let node = self.pages.iter().find(|(p, _)| p == state.path).expect("a series of the store");
        state.overdue(self.today, grace(node, self.config, self.index))
    }

    pub fn series_tasks(&self, series: &SeriesState<'a>) -> Vec<&'a Task> {
        self.with_them(series, self.tasks.tasks())
    }

    fn with_them<'t>(&self, series: &SeriesState<'a>, tasks: &'t [Task]) -> Vec<&'t Task> {
        let tags = task_tags(series);
        tasks.iter().filter(|t| tags.iter().any(|tag| carries(&t.tags, tag))).collect()
    }

    pub fn promises(&self, series: &SeriesState<'a>) -> Promises<'a> {
        let tags = Tags::of(self.config);
        if !matches!(self.tasks, TaskRead::Ok(_)) {
            return Promises::Unread(self.tasks.detail().unwrap_or_default());
        }
        if !tags.any() {
            return Promises::NoTags;
        }
        let mine = self.series_tasks(series);
        let owe = sorted(mine.iter().copied().filter(|t| tags.owed(t)).collect());
        let owed = sorted(mine.iter().copied().filter(|t| tags.waiting(t)).collect());
        Promises::Listed { owe, owed }
    }

    pub fn split_tasks(&self, series: &SeriesState<'a>) -> (Vec<&'a Task>, Vec<&'a Task>) {
        let tags = Tags::of(self.config);
        let mine = self.series_tasks(series);
        let owe = sorted(mine.iter().copied().filter(|t| tags.owed(t)).collect());
        let owed = sorted(mine.iter().copied().filter(|t| tags.waiting(t) && !tags.owed(t)).collect());
        (owe, owed)
    }

    pub fn task_people(&self, task: &Task) -> Vec<String> {
        People::of(self.pages, self.config).of_task(task)
    }

    fn promised(&self, promises: Promises<'_>) -> Vec<String> {
        match promises {
            Promises::Unread(detail) => vec![format!("tasks unavailable ({detail}) on {}", self.today)],
            Promises::NoTags => {
                vec!["no task tags configured (tasks.owed_tag, tasks.waiting_tag in pinax.toml)".to_owned()]
            }
            Promises::Listed { owe, owed } => std::iter::once("I owe:".to_owned())
                .chain(promise_lines(&owe))
                .chain(std::iter::once("They owe:".to_owned()))
                .chain(promise_lines(&owed))
                .collect(),
        }
    }

    pub fn promises_region(&self, series: &SeriesState<'a>) -> String {
        let begin = format!("{REGION_OPENS} — open tasks for this series on {} -->", self.today);
        let body = self.promised(self.promises(series));
        std::iter::once(begin).chain(body).chain(std::iter::once(END.to_owned())).collect::<Vec<_>>().join("\n")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Promises<'a> {
    Unread(String),
    NoTags,
    Listed { owe: Vec<&'a Task>, owed: Vec<&'a Task> },
}

fn by_age(task: &Task) -> (Option<Date>, String) {
    (task.created, task.uuid.clone())
}

fn sorted(mut tasks: Vec<&Task>) -> Vec<&Task> {
    tasks.sort_by_cached_key(|task| by_age(task));
    tasks
}

fn task_tags(series: &SeriesState<'_>) -> Vec<String> {
    match own_tag(series.page) {
        Some(own) => vec![own],
        None => series.people.iter().map(|(p, page)| tag_of(p.as_str(), page)).collect(),
    }
}

fn promise_lines(tasks: &[&Task]) -> Vec<String> {
    if tasks.is_empty() {
        return vec!["- none".to_owned()];
    }
    tasks
        .iter()
        .map(|t| {
            let summary = collapsed(&t.summary.replace("-->", "→"));
            let since = t.created.map(|d| format!(" (since {d})")).unwrap_or_default();
            format!("- {summary}{since} — {}", t.reference())
        })
        .collect()
}

fn topic_carried(topic: &OpenTopic) -> String {
    format!("- [ ] ↩ {} — {}", topic.id, topic.text)
}

fn over(text: &str, page: &Page, body: &str) -> String {
    format!("{}{body}", &text[..text.len() - page.body().len()])
}

fn meeting_body(title: &str, carries: &[OpenTopic], region: &str) -> String {
    let topics: Vec<String> =
        TOPICS_COMMENT.iter().map(|l| (*l).to_owned()).chain(carries.iter().map(topic_carried)).collect();
    format!(
        "# {title}\n\n## Topics\n{}\n\n## Promises\n{region}\n\n## Notes\n\n## Decisions\n<!-- APPEND. `- <what was \
         decided>`. A decision that outlives the meeting also goes to the parent page's ## Decisions. -->\n",
        topics.join("\n")
    )
}

fn insert_topics_heading(lines: &mut Vec<String>, clean: &[&str]) {
    let h1 = clean.iter().position(|l| l.starts_with("# ") || l.starts_with("#\t"));
    let at = h1.map_or(0, |h| h + 1);
    let block = ["", "## Topics"].into_iter().chain(TOPICS_COMMENT).map(str::to_owned);
    lines.splice(at..at, block);
}

fn split(body: &str) -> (Vec<String>, Vec<String>) {
    (body.split('\n').map(str::to_owned).collect(), clean(body).split('\n').map(str::to_owned).collect())
}

fn with_topics_heading(body: String) -> String {
    let (mut lines, clean) = split(&body);
    let clean: Vec<&str> = clean.iter().map(String::as_str).collect();
    if heading_range(&clean, TOPICS).is_some() {
        return body;
    }
    insert_topics_heading(&mut lines, &clean);
    lines.join("\n")
}

fn refresh(body: &str, date: &str, missing: &[OpenTopic], region: &str) -> String {
    let mut text = with_topics_heading(body.to_owned());
    let present: Vec<String> = topics_of(&text, date).into_iter().map(|t| t.id).collect();
    let add: Vec<String> = missing.iter().filter(|m| !present.contains(&m.id)).map(topic_carried).collect();
    if !add.is_empty() {
        let (mut lines, clean) = split(&text);
        let clean: Vec<&str> = clean.iter().map(String::as_str).collect();
        let (start, end) = heading_range(&clean, TOPICS).expect("the heading was just made sure of");
        let mut j = start + 1;
        if j < end && lines[j].trim_start().starts_with("<!--") {
            while j < end && !lines[j].contains("-->") {
                j += 1;
            }
            j += 1;
        }
        lines.splice(j..j, add);
        text = lines.join("\n");
    }
    if PROMISES.is_match(&text) {
        return PROMISES.replace(&text, NoExpand(region)).into_owned();
    }
    let (mut lines, clean) = split(&text);
    let clean: Vec<&str> = clean.iter().map(String::as_str).collect();
    let region: Vec<String> = region.split('\n').map(str::to_owned).collect();
    if let Some((start, _)) = heading_range(&clean, topics::PROMISES) {
        lines.splice(start + 1..start + 1, region);
        return lines.join("\n");
    }
    let block: Vec<String> = std::iter::once("## Promises".to_owned()).chain(region).collect();
    match heading_range(&clean, NOTES) {
        Some((notes, _)) => {
            lines.splice(notes..notes, block.into_iter().chain(std::iter::once(String::new())));
        }
        None if lines.last().is_some_and(String::is_empty) => {
            lines.push(String::new());
            lines.extend(block);
            lines.push(String::new());
        }
        None => {
            lines.push(String::new());
            lines.extend(block);
        }
    }
    lines.join("\n")
}

fn add_topic(body: &str, date: &str, topic: &str) -> Result<String, Refusal> {
    let text = with_topics_heading(body.to_owned());
    if topics_of(&text, date).iter().any(|t| collapsed(&t.text) == topic) {
        return Err(bad(format!("'{topic}' is already a topic of this meeting")));
    }
    let (mut lines, clean) = split(&text);
    let clean: Vec<&str> = clean.iter().map(String::as_str).collect();
    let (start, end) = heading_range(&clean, TOPICS).expect("the heading was just made sure of");
    let mut k = end;
    while k > start + 1 && lines[k - 1].trim().is_empty() {
        k -= 1;
    }
    lines.insert(k, format!("- [ ] {topic}"));
    Ok(lines.join("\n"))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meet {
    pub write: Option<(RelPath, String)>,
    pub out: Vec<String>,
    pub err: Vec<String>,
}

pub(crate) fn with_body(page: &Page, body: &str) -> String {
    let held = serialize(page);
    format!("{}{body}", &held[..held.len() - page.body().len()])
}

fn written_on(page: &Page, body: &str, today: Date) -> String {
    let mut page = page.clone();
    page.set(UPDATED, Value::Text(today.to_string()));
    with_body(&page, body)
}

fn a_topic(given: &str) -> Result<String, Refusal> {
    let topic = collapsed(given);
    topic_problem(&topic).map_or(Ok(topic), |why| Err(bad(why)))
}

fn named_date(given: &str, today: Date) -> Result<Date, Refusal> {
    Date::given(given, today).map_err(|_| bad(format!("--date '{given}' is not YYYY-MM-DD (or 'today')")))
}

pub fn plan(world: &World<'_>, series: &Node, date: Option<&str>, topic: Option<&str>) -> Result<Meet, Refusal> {
    let (path, page) = series;
    let st = world.state(series);
    let status = page.text("status").unwrap_or_default();
    let sid = stem(path.as_str());
    if !is_active(page) {
        return Err(bad(format!(
            "{path} is {status}, not active: a series that ended gets no more meetings (pinax set {sid} status \
             active to resume it)"
        )));
    }
    let topic = topic.map(a_topic).transpose()?;
    let today = world.today;
    let date = match (date, &topic) {
        (Some(given), _) => named_date(given, today)?,
        (None, Some(_)) => match st.planned().next() {
            Some(first) => first.date,
            None => st.next.map(|n| n.max(today)).ok_or_else(|| {
                bad(format!(
                    "{path} has no planned meeting and no cadence to date the next one: name the date with --date"
                ))
            })?,
        },
        (None, None) => today,
    };
    let on = date.to_string();
    let existing: Option<&Meeting<'_>> = st.meetings.iter().find(|m| m.date == date);
    let target = match existing {
        Some(m) if m.held() => return Err(bad(format!("{} is done: a held meeting is not rewritten", m.path))),
        Some(m) => m.path.clone(),
        None => {
            let fresh = meeting_path(sid, date);
            if !matches!(world.files.read_prefix(&fresh, 0), Err(ReadError::Missing)) {
                return Err(bad(format!(
                    "{fresh} exists but is not a meeting of {sid}: its `parent` should be [[{sid}]]"
                )));
            }
            if topic.is_some() && date < today {
                return Err(bad(format!(
                    "{date} is before today and has no meeting page: a topic goes on a meeting that has not happened \
                     yet (name a later --date, or start that meeting first)"
                )));
            }
            fresh
        }
    };
    let carries = open_topics(st.held().filter(|m| m.date < date));
    let region = world.promises_region(&st);
    let text = match existing {
        None => {
            let title = format!("{} — {on}", title(path, page));
            let mut body = meeting_body(&title, &carries, &region);
            if let Some(topic) = &topic {
                body = add_topic(&body, &on, topic)?;
            }
            Some(new_meeting(&title, sid, date, today, &body))
        }
        Some(m) => {
            let body = match &topic {
                Some(topic) => add_topic(m.page.body(), &on, topic)?,
                None => refresh(m.page.body(), &on, &carries, &region),
            };
            (body != m.page.body()).then(|| written_on(m.page, &body, today))
        }
    };
    let mut meet = Meet::default();
    for other in st.planned().filter(|m| m.date != date && *m.path != target) {
        meet.err.push(format!(
            "note: {} is still planned — delete it if the meeting moved, or `pinax done` it if it was held",
            other.path
        ));
    }
    match text {
        Some(text) => {
            meet.out.push(target.to_string());
            meet.write = Some((target, text));
        }
        None => meet.err.push(format!("unchanged {target}")),
    }
    Ok(meet)
}

fn new_meeting(title: &str, sid: &str, date: Date, today: Date, body: &str) -> String {
    let mut page = parse(&format!("---\n---\n{body}")).expect("a page with an empty frontmatter");
    let held = date < today;
    let fields = [
        ("title", title.to_owned()),
        ("kind", "resource".to_owned()),
        ("status", if held { "done" } else { "planned" }.to_owned()),
        ("owner", "me".to_owned()),
        ("created", today.to_string()),
        ("updated", today.to_string()),
    ];
    for (key, value) in fields {
        page.set(key, Value::Text(value));
    }
    if held {
        page.set("finished", Value::Text(date.to_string()));
    }
    page.set("parent", Value::Text(format!("[[{sid}]]")));
    page.set("tags", Value::List(vec![ShapeTag::Event.name().to_owned()]));
    serialize(&page)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promised {
    pub uuid: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub project: String,
    pub priority: String,
    pub since: Option<Date>,
    pub due: Option<Date>,
    pub people: Vec<String>,
}

impl Promised {
    fn of(task: &Task, people: Vec<String>) -> Promised {
        Promised {
            uuid: task.uuid.clone(),
            summary: task.summary.clone(),
            tags: task.tags.clone(),
            project: task.project.clone(),
            priority: task.priority().to_owned(),
            since: task.created,
            due: task.due,
            people,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry<'a> {
    pub state: SeriesState<'a>,
    pub overdue: bool,
    pub planned: Option<&'a Node>,
    pub open_topics: Vec<OpenTopic>,
    pub owe: Vec<Promised>,
    pub owed: Vec<Promised>,
    pub tasks_state: &'static str,
}

#[derive(Clone, Debug)]
pub struct Prep<'a> {
    pub entry: Entry<'a>,
    pub since: Option<Since<'a>>,
    pub promises: Vec<String>,
    pub others: BTreeSet<String>,
    pub detail: Option<String>,
    pub decisions: Option<(Meeting<'a>, Vec<String>)>,
    pub notes: Vec<String>,
}

impl<'a> World<'a> {
    pub fn entry(&self, series: &'a Node) -> Entry<'a> {
        let state = self.state(series);
        let overdue = self.overdue(&state);
        let planned = state.next_planned().and_then(|m| self.pages.iter().find(|(p, _)| p == m.path));
        let open_topics = open_topics(state.held());
        let promised = |tasks: Vec<&'a Task>| -> Vec<Promised> {
            tasks.into_iter().map(|t| Promised::of(t, self.task_people(t))).collect()
        };
        let (owe, owed) = self.split_tasks(&state);
        let (owe, owed) = (promised(owe), promised(owed));
        Entry { state, overdue, planned, open_topics, owe, owed, tasks_state: self.tasks.state().name() }
    }

    pub fn entries(&self) -> Vec<Entry<'a>> {
        let mut all: Vec<Entry<'a>> = self.pages.iter().filter(|(_, p)| is_series(p)).map(|s| self.entry(s)).collect();
        all.sort_by_key(|e| {
            (
                e.state.page.text("status") == Some("archived"),
                e.state.next.is_none(),
                e.state.next,
                e.state.path.clone(),
            )
        });
        all
    }

    pub fn prep(&self, series: &'a Node, finished: &TaskRead) -> Prep<'a> {
        let mut entry = self.entry(series);
        let work = self.work(&entry.state);
        let between = self.between(&entry.state, &work, self.tasks.tasks());
        let (own, others): (Vec<_>, Vec<_>) = between.into_iter().partition(|between| between.is_of_it);
        let ids = |of: Vec<work::Between<'_>>| of.iter().map(|of| of.task.uuid.clone()).collect::<BTreeSet<_>>();
        let (own, mut others) = (ids(own), ids(others));
        for promised in [&mut entry.owe, &mut entry.owed] {
            promised.retain(|task| own.contains(&task.uuid) || others.contains(&task.uuid));
        }
        others.retain(|id| entry.owe.iter().chain(&entry.owed).any(|task| task.uuid == *id));
        let of_it = |tasks: Vec<&'a Task>| tasks.into_iter().filter(|task| own.contains(&task.uuid)).collect();
        let promises = self.promised(match self.promises(&entry.state) {
            Promises::Listed { owe, owed } => Promises::Listed { owe: of_it(owe), owed: of_it(owed) },
            unlisted => unlisted,
        });
        let since = self.since(&entry.state, work, finished);
        let detail = self.tasks.detail();
        let decisions = entry.state.held().last().map(|m| (*m, decisions_of(m.page.body())));
        let notes = prep_notes(&entry.state);
        Prep { entry, since, promises, others, detail, decisions, notes }
    }
}

pub fn newest_first<'s, 'a>(st: &'s SeriesState<'a>) -> impl Iterator<Item = &'s Meeting<'a>> {
    st.meetings.iter().rev()
}

fn prep_notes(st: &SeriesState<'_>) -> Vec<String> {
    st.held()
        .last()
        .into_iter()
        .chain(st.planned())
        .filter(|m| {
            let cleaned = clean(m.page.body());
            let lines: Vec<&str> = cleaned.split('\n').collect();
            heading_range(&lines, TOPICS).is_none()
        })
        .map(|m| format!("no ## Topics section on {}", m.path))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region() -> String {
        format!("{REGION_OPENS} — x -->\n- none\n{END}")
    }

    #[test]
    fn a_refresh_restores_the_heading_the_carries_and_the_region() {
        let carry = OpenTopic { id: "2026-12-02#abc123".into(), text: "keep me".into(), carried: false };
        let body = "\n# T\n\n## Notes\nwrote this\n";
        let got = refresh(body, "2026-12-09", std::slice::from_ref(&carry), &region());
        assert_eq!(
            got,
            format!(
                "\n# T\n\n## Topics\n{}\n{}\n- [ ] ↩ 2026-12-02#abc123 — keep me\n\n## Notes\nwrote this\n",
                TOPICS_COMMENT[0], TOPICS_COMMENT[1]
            )
            .replace("\n## Notes", &format!("\n## Promises\n{}\n\n## Notes", region()))
        );
        assert_eq!(refresh(&got, "2026-12-09", &[carry], &region()), got, "a second refresh changes nothing");
    }

    #[test]
    fn a_topic_goes_last_in_its_section_once() {
        let body = "# T\n\n## Topics\n- [ ] one\n\n## Notes\n";
        let added = add_topic(body, "2026-12-09", "two").expect("added");
        assert_eq!(added, "# T\n\n## Topics\n- [ ] one\n- [ ] two\n\n## Notes\n");
        assert!(add_topic(&added, "2026-12-09", "two").is_err());
    }
}
