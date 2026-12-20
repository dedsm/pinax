//! The meetings the day and health show (brain.py 8298–8332 `_meeting_items`, 8785–8787 the `meetings` token): an
//! active series whose next meeting is overdue, or falls within `meetings.lead_days` of today, is a meeting item, and
//! the `meetings` token counts the overdue ones. They reach the day through Attention's DatedSource and TokenSource
//! ports, so Attention never depends on this context.

use std::cell::OnceCell;
use std::collections::BTreeSet;

use pinax_attention::item::{Dated, DatedSource, Flag, Item, ItemType, SeriesRef};
use pinax_attention::token::{Key, Token, TokenSource};
use pinax_config::resolved::Resolved;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_pages::page::stem;
use pinax_pages::resolve::RefIndex;

use crate::meet::title;
use crate::state::{Node, SeriesState, grace, is_active, is_series};

/// The key of the days before a meeting it is shown.
const LEAD_DAYS: &str = "meetings.lead_days";

/// The store the meeting items come from: its pages with frontmatter, their references, its configuration, the
/// sensitive pages, and today; the items computed once, for the day and for the token both.
pub struct Meetings<'a> {
    pages: &'a [Node],
    index: &'a RefIndex<'a>,
    config: &'a Resolved,
    sensitive: &'a BTreeSet<RelPath>,
    today: Date,
    items: OnceCell<Dated>,
}

impl<'a> Meetings<'a> {
    /// The meetings of `pages` (`index` resolving their references) under `config`, `sensitive` the sensitive pages,
    /// on `today`.
    pub fn new(
        pages: &'a [Node],
        index: &'a RefIndex<'a>,
        config: &'a Resolved,
        sensitive: &'a BTreeSet<RelPath>,
        today: Date,
    ) -> Meetings<'a> {
        Meetings { pages, index, config, sensitive, today, items: OnceCell::new() }
    }

    /// The items, computed on first use.
    fn computed(&self) -> &Dated {
        self.items.get_or_init(|| self.items())
    }

    /// The item of each active series with a next meeting that is overdue or within the lead days, the overdue ones
    /// first; each sorted by date, then id.
    fn items(&self) -> Dated {
        let lead = self.config.value(LEAD_DAYS).as_int().unwrap_or(1);
        let mut series: Vec<&Node> = self.pages.iter().filter(|(_, p)| is_series(p) && is_active(p)).collect();
        series.sort_by_key(|(p, _)| p);
        let mut dated = Dated::default();
        for node in series {
            let st = SeriesState::of(node, self.pages, self.index);
            let Some(next) = st.next else { continue };
            let days = next.days_since(self.today);
            let overdue = st.overdue(self.today, grace(node, self.config, self.index));
            let flags: Vec<Flag> = if overdue {
                let past = !st.planned_past(self.today).is_empty();
                [Flag::Overdue].into_iter().chain(past.then_some(Flag::PlannedPast)).collect()
            } else if (0..=lead).contains(&days) {
                vec![if days == 0 { Flag::DueToday } else { Flag::InLead }]
            } else {
                continue;
            };
            let item = self.item(&st, node, next, days, flags);
            if overdue { dated.overdue.push(item) } else { dated.meetings.push(item) }
        }
        for items in [&mut dated.overdue, &mut dated.meetings] {
            items.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        }
        dated
    }

    /// The item for `st`'s next meeting on `next`, `days` from today: the planned page when there is one, else the
    /// series page.
    fn item(&self, st: &SeriesState<'_>, series: &Node, next: Date, days: i64, flags: Vec<Flag>) -> Item {
        let planned = st.next_planned();
        let (path, page) = planned.map_or((&series.0, &series.1), |m| (m.path, m.page));
        let mut item = Item::page(path, page);
        item.kind_of = ItemType::Meeting;
        if self.sensitive.contains(path) {
            item.sensitive = true;
            item.flag(Flag::Sensitive);
        }
        for flag in flags {
            item.flag(flag);
        }
        item.id = format!("{}@{next}", series.0);
        item.stem = planned.map(|m| stem(m.path.as_str()).to_owned());
        item.series = Some(SeriesRef {
            path: series.0.clone(),
            title: title(&series.0, &series.1).to_owned(),
            sensitive: self.sensitive.contains(&series.0),
        });
        item.title = title(&series.0, &series.1).to_owned();
        item.next = None;
        item.date = Some(next);
        item.days_until = Some(days);
        item.people = st.people_stems();
        item
    }
}

impl DatedSource for Meetings<'_> {
    fn dated(&self) -> Dated {
        self.computed().clone()
    }
}

impl TokenSource for Meetings<'_> {
    fn tokens(&self) -> Vec<Token> {
        let n = self.computed().overdue.len();
        if n == 0 {
            return Vec::new();
        }
        vec![Token::new(Key::Meetings, n, format!("{n} meeting{} overdue", if n == 1 { "" } else { "s" }))]
    }
}
