//! `pinax new KIND SLUG` (brain.py's `cmd_new`): the page is the Pages context's to plan (`pinax_pages::new`), its
//! shape the flag's (`pinax_pages::shapes`; a series or an evidence page the Meetings context's,
//! `pinax_meetings::series` and `pinax_meetings::evidence`, while meetings are switched on); here the store's configuration gives the fields it declares, the Links context answers what only
//! it can say about a series' people, the plan is applied, and its path printed.

use std::io::Write;

use pinax_meetings::evidence::asked as evidence_asked;
use pinax_meetings::perf::asked as perf_asked;
use pinax_meetings::series::asked;
use pinax_pages::new::{NewError, Store, new};
use pinax_pages::shapes::ShapeCreator;

use super::edit::Links;
use super::{Context, Ran, apply, pages_set, unreadable};
use crate::args::NewArgs;

/// Runs `new` with `args`: the page's path on stdout, exit 0; a refusal, exit 1, with nothing written.
pub fn run(args: &NewArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    if args.series || args.evidence || args.perf_review {
        cx.meetings()?;
    }
    let series = asked(args.kind, &args.series(), cx.clock.now(), cx.clock.today())?;
    let evidence = evidence_asked(args.kind, &args.evidence(), cx.clock.now(), cx.clock.today())?;
    let review = perf_asked(args.kind, &args.perf_review(), cx.clock.now(), cx.clock.today())?;
    let shape: Option<Box<dyn ShapeCreator>> = match (series, evidence, review) {
        (Some(series), _, _) => Some(Box::new(series)),
        (None, Some(evidence), _) => Some(Box::new(evidence)),
        (None, None, Some(review)) => Some(Box::new(review)),
        (None, None, None) => args.shape(),
    };
    let extra = cx.extra_fields();
    let listed = cx.universe.files();
    let store = Store { files: cx.files, listed: &listed, extra: &extra };
    let plan =
        new(&args.request(), shape.as_deref(), &store, &Links(&listed), cx.clock.today()).map_err(|e| match e {
            NewError::Refused(refusal) => refusal,
            NewError::Unreadable(u) => unreadable(&u.path, u.error),
        })?;
    apply(cx, pages_set(plan.set()))?;
    for line in plan.out() {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}
