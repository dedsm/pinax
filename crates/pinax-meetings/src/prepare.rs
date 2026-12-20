//! What the day and health say of reviews (brain.py 8333–8359 `_prepare_items`, 8789–8795 the `review_missing`
//! token): the Prepare section holds each open review page dated from today to `reviews.lead_days` ahead, and each
//! review a declared cycle asks for that has no page (`cycles::Cycle::missing`); the token counts the latter. They
//! reach the day through Attention's DatedSource and TokenSource ports, so Attention never depends on this context.

use std::cell::OnceCell;
use std::collections::BTreeSet;

use pinax_attention::item::{Dated, DatedSource, Flag, Item, ItemType};
use pinax_attention::token::{Key, Token, TokenSource};
use pinax_config::resolved::Resolved;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_pages::resolve::RefIndex;

use crate::cycles::{Cycle, LEAD_DAYS, cycles, due_of};
use crate::evidence::Subject;
use crate::meet::title;
use crate::perf::{finished, is_review};
use crate::state::Node;

/// The reviews of a store: its pages with frontmatter, their references, its configuration, the sensitive pages, and
/// today; the items computed once, for the day and for the token both.
pub struct Reviews<'a> {
    pages: &'a [Node],
    index: &'a RefIndex<'a>,
    config: &'a Resolved,
    sensitive: &'a BTreeSet<RelPath>,
    today: Date,
    computed: OnceCell<(Vec<Cycle<'a>>, Dated)>,
}

impl<'a> Reviews<'a> {
    /// The reviews of `pages` (`index` resolving their references) under `config`, `sensitive` the sensitive pages,
    /// on `today`.
    pub fn new(
        pages: &'a [Node],
        index: &'a RefIndex<'a>,
        config: &'a Resolved,
        sensitive: &'a BTreeSet<RelPath>,
        today: Date,
    ) -> Reviews<'a> {
        Reviews { pages, index, config, sensitive, today, computed: OnceCell::new() }
    }

    fn get(&self) -> &(Vec<Cycle<'a>>, Dated) {
        self.computed.get_or_init(|| {
            let found = cycles(self.pages, self.index, self.config, self.today);
            let prepare = self.items(&found);
            (found, Dated { prepare, ..Dated::default() })
        })
    }

    /// The Prepare items, by date, then id.
    fn items(&self, found: &[Cycle<'a>]) -> Vec<Item> {
        let lead = self.config.value(LEAD_DAYS).as_int().unwrap_or(0);
        let mut out = Vec::new();
        for (path, page) in self.pages {
            let Some(due) = due_of(page).filter(|_| is_review(page) && !finished(page)) else { continue };
            let days = due.days_since(self.today);
            if (0..=lead).contains(&days) {
                let mut item = Item::page(path, page);
                item.kind_of = ItemType::Review;
                if self.sensitive.contains(path) {
                    item.sensitive = true;
                    item.flag(Flag::Sensitive);
                }
                item.date = Some(due);
                item.days_until = Some(days);
                out.push(item);
            }
        }
        for cycle in found.iter().filter(|c| c.missing) {
            let (subject, title) = match (&cycle.subject, cycle.person) {
                (Subject::Person(path), Some((p, page))) => {
                    (path.as_str(), format!("Review of {} to schedule", title(p, page)))
                }
                _ => ("me", "Performance review to schedule".to_owned()),
            };
            let mut item = Item::pageless(ItemType::Review, format!("review:{subject}@{}", cycle.date), title);
            if let Some((path, _)) = cycle.person {
                item.people = vec![pinax_pages::page::stem(path.as_str()).to_owned()];
                item.sensitive = true;
                item.flag(Flag::Sensitive);
            }
            item.date = Some(cycle.date);
            item.days_until = Some(cycle.days);
            out.push(item);
        }
        out.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        out
    }
}

impl DatedSource for Reviews<'_> {
    fn dated(&self) -> Dated {
        self.get().1.clone()
    }
}

impl TokenSource for Reviews<'_> {
    fn tokens(&self) -> Vec<Token> {
        let n = self.get().0.iter().filter(|c| c.missing).count();
        if n == 0 {
            return Vec::new();
        }
        vec![Token::new(Key::ReviewMissing, n, format!("{n} review{} to schedule", if n == 1 { "" } else { "s" }))]
    }
}
