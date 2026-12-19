//! Field inheritance (brain.py 2374–2444: `Resolved`, `_FIELD_CONFIG_KEY`, `_quiet_config_key`, `_own_field`,
//! `_resolve_field`): the value in force for a per-page setting and where it comes from. The layers, lowest first:
//! the configuration key the setting answers to (its default, pinax.toml or local.toml, as the configuration says),
//! then each ancestor through `parent` that sets the field, farthest first, for a field that inherits, then the page
//! itself where the field is allowed on it; the last layer applies. A value the field does not take sets nothing.
//!
//! `quiet_days` answers to `quiet.blocked` on a blocked page, which nothing overrides; otherwise to the key of the
//! page's attention (`quiet.ordinary` without one), and an ancestor's reaches only a page with no attention.

use std::fmt;

use pinax_config::resolved::{Layer, Resolved};
use pinax_config::value::{Date, Value};
use pinax_kernel::relpath::RelPath;
use pinax_pages::fields::{Field, FieldType, field};
use pinax_pages::page::{Page, Value as Written};
use pinax_pages::resolve::RefIndex;
use pinax_pages::schema::{Attention, ShapeTag, Status, is_work};

use crate::graph::{Node, ancestors};

/// A setting a page takes, a field of the registry whose default is a configuration key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerPage {
    QuietDays,
    LeadDays,
    OwedAlertDays,
    GraceDays,
    ReviewCycle,
    ReviewAnchor,
}

impl PerPage {
    /// The field's name.
    pub fn name(self) -> &'static str {
        match self {
            PerPage::QuietDays => "quiet_days",
            PerPage::LeadDays => "lead_days",
            PerPage::OwedAlertDays => "owed_alert_days",
            PerPage::GraceDays => "grace_days",
            PerPage::ReviewCycle => "review_cycle",
            PerPage::ReviewAnchor => "review_anchor",
        }
    }

    /// The field of the registry.
    fn field(self) -> &'static Field {
        // Each name is a field of the registry; the tests resolve every one.
        field(self.name()).unwrap_or_else(|| panic!("{} is not a field of the registry", self.name()))
    }

    /// The settings `page` takes, in brain's order (`_config_page`): `quiet_days` and `lead_days` for a work kind,
    /// `lead_days` for another page with a `due`; the person's three; the series' grace days.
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

/// A layer that could set a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A configuration key, at the layer of the configuration its value comes from.
    Config { layer: Layer, key: &'static str },
    /// An ancestor of the page that sets the field.
    Ancestor(RelPath),
    /// The page itself.
    Page,
    /// A command's flag, which overrides every other layer (`health --stale N`).
    Flag,
}

/// As brain names a layer: `<layer> <key>`, `ancestor <path>`, `page`.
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

/// A setting in force: every layer that sets it, lowest first; the last applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    /// The configuration's layer, then the others; never empty.
    chain: Vec<(Source, Value)>,
}

impl Setting {
    /// Every layer that sets it and its value, lowest first.
    pub fn chain(&self) -> &[(Source, Value)] {
        &self.chain
    }

    /// The layer that applies, and its value.
    fn applied(&self) -> &(Source, Value) {
        // `resolve` always gives the configuration's layer.
        self.chain.last().unwrap_or_else(|| unreachable!("a setting has its configuration's layer"))
    }

    /// The value in force.
    pub fn value(&self) -> &Value {
        &self.applied().1
    }

    /// Where the value in force comes from.
    pub fn source(&self) -> &Source {
        &self.applied().0
    }

    /// The same setting with a flag's whole number `value` over every layer (brain's `_resolve_field` given its
    /// `flag`): the flags that override a setting (`health --stale`) give a number of days.
    pub fn with_flag(mut self, value: i64) -> Setting {
        self.chain.push((Source::Flag, Value::Int(value)));
        self
    }

    /// Whether the value is 0, which a page or the configuration means as never (brain's `Resolved.never`).
    pub fn never(&self) -> bool {
        self.value() == &Value::Int(0)
    }
}

/// The configuration key `quiet_days` answers to on `page`: its status first (a blocked page has its own), then its
/// attention.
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

/// `page`'s own value of `f`, typed, when it has one the field takes.
fn own(page: &Page, f: &Field) -> Option<Value> {
    let written = page.get(f.name)?;
    let Written::Text(text) = written else { return None };
    if !f.takes(written) {
        return None;
    }
    Some(match f.ty {
        // An int field takes digits alone, within its bounds.
        FieldType::Int => Value::Int(text.parse().ok()?),
        // A date field takes a real ISO date alone, held as a date key holds one.
        FieldType::Date => {
            let d: pinax_kernel::date::Date = text.parse().ok()?;
            Value::Date(Some(Date { year: u16::try_from(d.year()).ok()?, month: d.month(), day: d.day() }))
        }
        _ => Value::Str(text.clone()),
    })
}

/// The value in force for `setting` on `page`, by `config` and the reference graph `index` (brain's
/// `_resolve_field`; a command's flag is laid over it with `Setting::with_flag`).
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

/// The settings of the pages among a store's, their reference graph built once: for a reader that resolves a
/// setting on many pages.
pub struct Inheritance<'a> {
    index: RefIndex<'a>,
}

impl<'a> Inheritance<'a> {
    /// The inheritance among `pages` (the store's pages with frontmatter).
    pub fn of(pages: &'a [Node]) -> Inheritance<'a> {
        Inheritance { index: RefIndex::of(pages) }
    }

    /// The value in force for `setting` on `page`, one of the pages, by `config` (`resolve`).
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

    /// brain's test_fast_config, `PageChain.test_worked_table`'s rows on an ancestor and an attention.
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
