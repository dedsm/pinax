use pinax_activity::clock::Dating;
use pinax_config::resolved::Resolved;
use pinax_pages::resolve::store_pages;
use pinax_views::find::{self, Among, FoundWords};
use pinax_web::find::Asks;

use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::Context;
use crate::cmd::state::{activity, budget};

pub fn asks(served: Served<'_>) -> Asks<'_> {
    Asks { find: Box::new(move |sight, words, among| served.seen(sight, |cx| find(cx, words, among))) }
}

fn find(cx: &Context<'_>, words: &str, among: Among) -> FoundWords {
    read_unless_unlocking(
        cx,
        |_| FoundWords::shut(),
        |cx| {
            if shut_store(cx).is_some() {
                return FoundWords::shut();
            }
            let pages = store_pages(&cx.universe.files(), cx.files);
            if !find::is_blank(words) || among.is_listed_whole() {
                return find::find(&pages, words, among, cx.clock.today());
            }
            let dating: Vec<Dating<'_>> = pages.iter().map(|(path, page)| (path, Some(page))).collect();
            let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
            let dates = activity(cx, budget(&config), &dating).dates;
            let dates = dates.into_iter().map(|(path, dated)| (path, dated.date)).collect();
            find::lately(&pages, &dates, cx.clock.today())
        },
    )
}
