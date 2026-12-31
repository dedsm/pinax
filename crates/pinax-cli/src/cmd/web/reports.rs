use std::sync::Arc;

use pinax_capture::report::{Kept, Moment, found, those_that_read};
use pinax_commits::apart::{self as commits, Becoming};
use pinax_config::reports::wanted;
use pinax_kernel::refusal::Refusal;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_lifecycle::newest::closes_reports;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_views::reports::{IS_GONE, LISTED_AGAIN, PUT_AWAY, ReportWords, ReportsTold, ReportsWords, turned, unread};
use pinax_web::app::Screen;
use pinax_web::reports::Asks;
use pinax_web::shared::ports::Tell;
use pinax_web::shared::saving::{Outcome, Undo, Undone};

use super::shared::writing::{Halt, and_what_is_left, asked, sends_when_looked_at, undone_or_not};
use super::shared::{Served, read_unless_unlocking, shut_store};
use crate::cmd::report::{keep, turn};
use crate::cmd::{Context, unreadable};

pub fn asks<'a>(served: Served<'a>, tells: &Arc<Tell>) -> Asks<'a, Screen> {
    let (cx, once_closed) = (served.cx, tells.clone());
    Asks {
        reports: Box::new(move |sight| served.seen(sight, reports)),
        puts_away: Box::new(|id| asked(cx, Outcome::Stopped, |now| puts_away(cx, now, id))),
        turns: Box::new(|is_on| asked(cx, Outcome::Stopped, |now| turns(now, is_on))),
        closes: Box::new(move |at| {
            if let Ok(newest) = Moment::try_from(at) {
                let _ = closes_reports(cx.looks.as_ref(), newest);
                once_closed();
            }
        }),
    }
}

fn listed(cx: &Context<'_>) -> (Vec<Kept>, Vec<Refusal>) {
    if cx.veil.is_some() { Default::default() } else { those_that_read(&cx.universe.files(), cx.files) }
}

pub fn told(cx: &Context<'_>) -> Option<ReportsTold> {
    let (reports, _) = listed(cx);
    let newest = reports.first()?.moment;
    (!cx.looks.read().is_told_of_reports(newest)).then(|| ReportsTold::of(&reports))?
}

fn reports(cx: &Context<'_>) -> Screen {
    read_unless_unlocking(cx, Screen::from, |cx| {
        if let Some(shut) = shut_store(cx) {
            return shut.into();
        }
        let (kept, why) = listed(cx);
        let is_of_a_page = kept.iter().any(|kept| kept.report.page.is_some());
        let pages = if is_of_a_page { store_pages(&cx.universe.files(), cx.files) } else { Vec::new() };
        let (index, today) = (RefIndex::of(&pages), cx.clock.today());
        Screen::reports(ReportsWords {
            wanted: cx.config().is_ok_and(|config| wanted(&config) == Some(true)),
            unread: unread(&why.iter().map(Refusal::message).collect::<Vec<_>>()),
            reports: kept.iter().map(|kept| ReportWords::of(kept, &index, today)).collect(),
        })
    })
}

fn sent(kept: commits::Kept, cx: &Context<'_>) -> Option<String> {
    match kept {
        commits::Kept::InTheFile => None,
        commits::Kept::Committed { past_the_index, push } => {
            sends_when_looked_at(push, cx);
            past_the_index
        }
    }
}

fn puts_away<'c>(cx: &'c Context<'_>, now: &Context<'_>, id: &str) -> Outcome<'c> {
    let Ok(path) = found(id, &now.universe.files()) else { return Outcome::Gone(IS_GONE.to_owned()) };
    let text = match now.files.read_text(&path) {
        Err(ReadError::Missing) => return Outcome::Gone(IS_GONE.to_owned()),
        Err(why) => return Outcome::Refused(unreadable(&path, why)),
        Ok(text) => text,
    };
    match keep(Becoming { path: path.clone(), text: None }, now) {
        Ok(kept) => {
            let said = and_what_is_left(PUT_AWAY.to_owned(), sent(kept, now));
            Outcome::Made { said, path: None, undo: Some(lists_again(cx, path, text)) }
        }
        Err(refusal) => Outcome::Refused(refusal),
    }
}

fn lists_again<'c>(cx: &'c Context<'_>, path: RelPath, text: String) -> Undo<'c> {
    Box::new(move || {
        asked(cx, Undone::Stopped, |now| {
            if now.files.read_raw(&path) != Err(ReadError::Missing) {
                return undone_or_not(Err(Halt::ChangedSince));
            }
            match keep(Becoming { path: path.clone(), text: Some(text.clone()) }, now) {
                Ok(kept) => Undone::Made(and_what_is_left(LISTED_AGAIN.to_owned(), sent(kept, now))),
                Err(refusal) => Undone::Refused(refusal),
            }
        })
    })
}

fn turns<'c>(cx: &Context<'_>, is_on: bool) -> Outcome<'c> {
    match turn(is_on, cx) {
        Ok(None) => Outcome::Already,
        Ok(Some(kept)) => {
            Outcome::Made { said: and_what_is_left(turned(is_on), sent(kept, cx)), path: None, undo: None }
        }
        Err(refusal) => Outcome::Refused(refusal),
    }
}
