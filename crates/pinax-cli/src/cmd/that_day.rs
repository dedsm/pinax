use std::collections::BTreeSet;

use pinax_activity::that_day::{Asked, Stood, stood};
use pinax_encryption::ports::Checkout;
use pinax_kernel::date::Date;
use pinax_kernel::relpath::RelPath;
use pinax_meetings::state::Node;
use pinax_pages::frontmatter::serialize;
use pinax_pages::ports::PageUniverse;
use pinax_views::changed::moved::ThatDay;

use super::Context;

pub(super) fn stood_on(cx: &Context<'_>, day: Date, pages: &[&Node]) -> Stood {
    if pages.is_empty() || cx.repo.checkout() == Checkout::NotARepository {
        return Stood::NotReached;
    }
    let listed = PageUniverse::files(cx.whole().universe);
    let there: BTreeSet<&RelPath> = listed.iter().collect();
    let paths: Vec<&RelPath> = pages.iter().map(|(path, _)| path).collect();
    let text = |path: &RelPath| pages.iter().find(|(of, _)| of == path).map(|(_, page)| serialize(page));
    let asked = Asked { day, pages: &paths, is_there: &|path| there.contains(path), text: &text };
    stood(cx.git, cx.clock, &asked).unwrap_or(Stood::NotReached)
}

pub(super) fn of_that_day(cx: &Context<'_>, stood: &Stood, path: &RelPath) -> ThatDay {
    let Stood::Reached(texts) = stood else { return ThatDay::NotReached };
    let Some(text) = texts.get(path) else { return ThatDay::MadeSince };
    let may_be_told = cx.as_it_was(path, text.clone()).is_some();
    if may_be_told { ThatDay::Stood(String::from_utf8_lossy(text).into_owned()) } else { ThatDay::NotReached }
}
