use std::fmt;

use pinax_config::resolved::{Layer, Resolved};
use pinax_config::value::Value;
use pinax_kernel::relpath::RelPath;
use pinax_pages::fields::{Field, FieldType, field};
use pinax_pages::page::{Page, Value as Written};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Attention, ShapeTag, Status, is_work};
use strum::IntoStaticStr;

use crate::graph::{Node, ancestors};

#[derive(Clone, Copy, Debug, PartialEq, Eq, IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum PerPage {
    QuietDays,
    LeadDays,
    OwedAlertDays,
    GraceDays,
    ReviewCycle,
    ReviewAnchor,
}

impl PerPage {
    pub fn name(self) -> &'static str {
        self.into()
    }

    fn field(self) -> &'static Field {
        field(self.name()).unwrap_or_else(|| panic!("{} is not a field of the registry", self.name()))
    }

    pub fn of(page: &Page) -> Vec<PerPage> {
        let mut found = Vec::new();
        if is_work(page) {
            found.extend([PerPage::QuietDays, PerPage::LeadDays]);
        } else if page.get("due").is_some_and(|v| !v.is_falsy()) {
            found.push(PerPage::LeadDays);
        }
        if ShapeTag::Person.on(page) {
            found.extend([PerPage::OwedAlertDays, PerPage::ReviewCycle, PerPage::ReviewAnchor]);
        }
        if ShapeTag::Series.on(page) {
            found.push(PerPage::GraceDays);
        }
        found
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Config { layer: Layer, key: &'static str },
    Ancestor(RelPath),
    Page,
    Flag,
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::Config { layer, key } => write!(f, "{} {key}", layer.name()),
            Source::Ancestor(path) => write!(f, "ancestor {path}"),
            Source::Page => f.write_str("page"),
            Source::Flag => f.write_str("flag"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    chain: Vec<(Source, Value)>,
}

impl Setting {
    pub fn chain(&self) -> &[(Source, Value)] {
        &self.chain
    }

    fn applied(&self) -> &(Source, Value) {
        self.chain.last().unwrap_or_else(|| unreachable!("a setting has its configuration's layer"))
    }

    pub fn value(&self) -> &Value {
        &self.applied().1
    }

    pub fn source(&self) -> &Source {
        &self.applied().0
    }

    pub fn with_flag(mut self, value: i64) -> Setting {
        self.chain.push((Source::Flag, Value::Int(value)));
        self
    }

    pub fn never(&self) -> bool {
        self.value() == &Value::Int(0)
    }
}

fn quiet_key(page: &Page) -> &'static str {
    if page.text("status") == Some(Status::Blocked.name()) {
        return "quiet.blocked";
    }
    match page.text("attention") {
        Some(a) if a == Attention::Focus.name() => "quiet.focus",
        Some(a) if a == Attention::Tracking.name() => "quiet.tracking",
        _ => "quiet.ordinary",
    }
}

fn own(page: &Page, f: &Field) -> Option<Value> {
    let written = page.get(f.name)?;
    let Written::Text(text) = written else { return None };
    if !f.takes(written) {
        return None;
    }
    Some(match f.ty {
        FieldType::Int => Value::Int(text.parse().ok()?),
        FieldType::Date => Value::Date(Some(text.parse().ok()?)),
        _ => Value::Str(text.clone()),
    })
}

pub fn resolve(page: &Node, setting: PerPage, config: &Resolved, index: &RefIndex<'_>) -> Setting {
    let f = setting.field();
    let (key, overridable, inherit) = match setting {
        PerPage::QuietDays => {
            let key = quiet_key(&page.1);
            let overridable = key != "quiet.blocked";
            (key, overridable, overridable && page.1.get("attention").is_none_or(Written::is_falsy))
        }
        PerPage::LeadDays => ("due.lead_days", true, f.inherits),
        PerPage::OwedAlertDays => ("tasks.owed_alert_days", true, f.inherits),
        PerPage::GraceDays => ("meetings.grace_days", true, f.inherits),
        PerPage::ReviewCycle => ("reviews.cycle", true, f.inherits),
        PerPage::ReviewAnchor => ("reviews.anchor", true, f.inherits),
    };
    let mut chain = vec![(Source::Config { layer: config.source(key), key }, config.value(key).clone())];
    if inherit {
        for up in ancestors(page, index).into_iter().rev() {
            if let Some(value) = own(&up.1, f) {
                chain.push((Source::Ancestor(up.0.clone()), value));
            }
        }
    }
    if overridable
        && f.allowed_on(&page.1)
        && let Some(value) = own(&page.1, f)
    {
        chain.push((Source::Page, value));
    }
    Setting { chain }
}

pub struct Inheritance<'a> {
    index: RefIndex<'a>,
}

impl<'a> Inheritance<'a> {
    pub fn of(pages: &'a [Node]) -> Inheritance<'a> {
        Inheritance { index: RefIndex::of(pages) }
    }

    pub fn resolve(&self, page: &Node, setting: PerPage, config: &Resolved) -> Setting {
        resolve(page, setting, config, &self.index)
    }
}

#[cfg(test)]
mod tests {
    use pinax_pages::frontmatter::parse;

    use super::*;

    fn node(path: &str, kind: &str, extra: &str) -> Node {
        let text = format!("---\ntitle: T\nkind: {kind}\nstatus: active\n{extra}---\n");
        (RelPath::new(path).expect("a path"), parse(&text).expect("a page"))
    }

    fn labels(setting: &Setting) -> Vec<String> {
        setting.chain().iter().map(|(s, _)| s.to_string()).collect()
    }

    #[test]
    fn every_setting_is_a_field_of_the_registry() {
        let all = [
            PerPage::QuietDays,
            PerPage::LeadDays,
            PerPage::OwedAlertDays,
            PerPage::GraceDays,
            PerPage::ReviewCycle,
            PerPage::ReviewAnchor,
        ];
        let page = node("projects/p.md", "project", "");
        let pages = [page.clone()];
        let index = RefIndex::of(&pages);
        for setting in all {
            assert_eq!(setting.field().name, setting.name());
            assert_eq!(resolve(&page, setting, &Resolved::defaults(), &index).chain().len(), 1);
        }
    }

    #[test]
    fn an_ancestors_quiet_days_reaches_only_a_page_with_no_attention() {
        let config = Resolved::defaults();
        let area = node("areas/a.md", "area", "quiet_days: 30\n");
        let plain = node("projects/plain.md", "project", "parent: \"[[a]]\"\n");
        let focus = node("projects/focus.md", "project", "parent: \"[[a]]\"\nattention: focus\nquiet_days: 2\n");
        let pages = [area, plain.clone(), focus.clone()];
        let index = RefIndex::of(&pages);
        let got = resolve(&plain, PerPage::QuietDays, &config, &index);
        assert_eq!(
            (got.value(), labels(&got)),
            (&Value::Int(30), vec!["default quiet.ordinary".to_owned(), "ancestor areas/a.md".to_owned()])
        );
        let got = resolve(&focus, PerPage::QuietDays, &config, &index);
        assert_eq!((got.value(), got.source(), got.never()), (&Value::Int(2), &Source::Page, false));
        assert_eq!(labels(&got), ["default quiet.focus", "page"]);
    }

    #[test]
    fn a_blocked_page_answers_to_quiet_blocked_alone() {
        let text = "---\ntitle: T\nkind: project\nstatus: blocked\nattention: focus\nquiet_days: 5\n---\n";
        let blocked = (RelPath::new("projects/b.md").expect("a path"), parse(text).expect("a page"));
        let pages = [blocked.clone()];
        let got = resolve(&blocked, PerPage::QuietDays, &Resolved::defaults(), &RefIndex::of(&pages));
        assert_eq!((labels(&got), got.never()), (vec!["default quiet.blocked".to_owned()], true));
    }

    #[test]
    fn a_page_takes_the_settings_of_its_kind_and_its_shapes() {
        let of = |kind: &str, extra: &str| PerPage::of(&node("resources/r.md", kind, extra).1);
        assert_eq!(of("goal", ""), [PerPage::QuietDays, PerPage::LeadDays]);
        assert_eq!(of("resource", "due: 2027-01-01\n"), [PerPage::LeadDays]);
        assert_eq!(of("resource", "due: \"\"\n"), []);
        assert_eq!(
            of("resource", "tags: [person, series]\n"),
            [PerPage::OwedAlertDays, PerPage::ReviewCycle, PerPage::ReviewAnchor, PerPage::GraceDays]
        );
    }

    #[test]
    fn a_value_the_field_does_not_take_sets_nothing() {
        let lead = PerPage::LeadDays.field();
        assert_eq!(own(&node("r.md", "resource", "lead_days: 7\n").1, lead), Some(Value::Int(7)));
        for bad in ["lead_days: 181\n", "lead_days: -1\n", "lead_days: soon\n", "lead_days: [1]\n"] {
            assert_eq!(own(&node("r.md", "resource", bad).1, lead), None, "{bad}");
        }
        let cycle = PerPage::ReviewCycle.field();
        assert_eq!(own(&node("r.md", "resource", "review_cycle: 6m\n").1, cycle), Some(Value::Str("6m".into())));
        assert_eq!(own(&node("r.md", "resource", "review_cycle: 0m\n").1, cycle), None);
        let anchor = PerPage::ReviewAnchor.field();
        let own_anchor = own(&node("r.md", "resource", "review_anchor: 2026-01-05\n").1, anchor);
        assert_eq!(own_anchor.as_ref().and_then(Value::as_date).map(|d| d.to_string()).as_deref(), Some("2026-01-05"));
    }
}
