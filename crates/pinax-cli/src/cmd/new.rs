use std::io::Write;

use clap::ArgGroup;
use pinax_meetings::evidence::Flags as EvidenceFlags;
use pinax_meetings::evidence::asked as evidence_asked;
use pinax_meetings::perf::Flags as PerfFlags;
use pinax_meetings::perf::asked as perf_asked;
use pinax_meetings::series::Flags;
use pinax_meetings::series::asked;
use pinax_pages::new::{NewError, Request, Store, new};
use pinax_pages::schema::{Attention, Horizon, Kind, Status};
use pinax_pages::shapes::{DigestOf, Event, Org, Person, ShapeCreator};

use super::edit::Links;
use super::{Context, Ran, apply, pages_set, unreadable};
use crate::args::one_of;

#[derive(Debug, clap::Args)]
#[command(group = ArgGroup::new("shape").multiple(false))]
pub struct NewArgs {
    #[arg(value_parser = one_of::<Kind>(Kind::NAMES))]
    pub kind: Kind,
    /// The page's slug; it may carry directories (scripts/deploy).
    pub slug: Option<String>,
    #[arg(long)]
    pub title: Option<String>,
    #[arg(long, value_parser = one_of::<Status>(Status::NAMES))]
    pub status: Option<Status>,
    #[arg(long, value_parser = one_of::<Attention>(Attention::NAMES))]
    pub attention: Option<Attention>,
    #[arg(long)]
    pub summary: Option<String>,
    /// The single next concrete move.
    #[arg(long)]
    pub next: Option<String>,
    #[arg(long)]
    pub due: Option<String>,
    /// Goals only: how far ahead the goal reaches (default quarter).
    #[arg(long, value_parser = one_of::<Horizon>(Horizon::NAMES))]
    pub horizon: Option<Horizon>,
    #[arg(long)]
    pub parent: Option<String>,
    /// Comma-separated.
    #[arg(long)]
    pub tags: Option<String>,
    /// A person page (resource + tags:[person], person skeleton).
    #[arg(long, group = "shape")]
    pub person: bool,
    /// An organisation page (resource + tags:[org]; mocs/orgs.md).
    #[arg(long, group = "shape")]
    pub org: bool,
    /// A dated note you wrote for yourself (resource + tags:[event]; the file name gets today's date; default status
    /// done).
    #[arg(long, group = "shape")]
    pub event: bool,
    /// The compiled reading of a raw/ file (resource + tags:[digest], source + sha256 pinned).
    #[arg(long, group = "shape", value_name = "RAW_FILE")]
    pub digest_of: Option<String>,
    /// A recurring 1:1 or group meeting (resource + tags:[series], a neutral ID for its name; needs --with).
    #[arg(long, group = "shape")]
    pub series: bool,
    /// With --series: the person, or a comma list of people, it is with.
    #[arg(long = "with", value_name = "P")]
    pub with_: Option<String>,
    /// With --series: how often it meets, Nd, Nw or Nm.
    #[arg(long)]
    pub cadence: Option<String>,
    /// With --series: days it may run past its next meeting before it is overdue.
    #[arg(long, value_name = "N")]
    pub grace_days: Option<String>,
    /// With --series: the tag of the tasks that belong to it.
    #[arg(long, value_name = "TAG")]
    pub task_tag: Option<String>,
    /// The dated lines collected about you, or with --subject a person (resource + tags:[evidence]; a neutral ID for
    /// a person's).
    #[arg(long, group = "shape")]
    pub evidence: bool,
    /// With --evidence or --perf-review: who it is about, a person page or me (the default).
    #[arg(long, value_name = "P")]
    pub subject: Option<String>,
    /// A performance review (resource + tags:[perf-review], one per review date: needs --due; a neutral ID for a
    /// person's, with --subject).
    #[arg(long, group = "shape")]
    pub perf_review: bool,
}

impl NewArgs {
    pub fn request(&self) -> Request {
        Request {
            kind: self.kind,
            slug: self.slug.clone(),
            title: self.title.clone(),
            status: self.status,
            attention: self.attention,
            summary: self.summary.clone(),
            next: self.next.clone(),
            due: self.due.clone(),
            horizon: self.horizon,
            parent: self.parent.clone(),
            tags: self.tags.clone(),
        }
    }

    pub fn series(&self) -> Flags<'_> {
        Flags {
            series: self.series,
            with: self.with_.as_deref(),
            cadence: self.cadence.as_deref(),
            grace_days: self.grace_days.as_deref(),
            task_tag: self.task_tag.as_deref(),
        }
    }

    pub fn perf_review(&self) -> PerfFlags<'_> {
        PerfFlags { perf_review: self.perf_review, due: self.due.as_deref(), subject: self.subject.as_deref() }
    }

    pub fn evidence(&self) -> EvidenceFlags<'_> {
        EvidenceFlags { evidence: self.evidence, subject: self.subject.as_deref(), perf_review: self.perf_review }
    }

    pub fn shape(&self) -> Option<Box<dyn ShapeCreator>> {
        if self.person {
            Some(Box::new(Person))
        } else if self.org {
            Some(Box::new(Org))
        } else if self.event {
            Some(Box::new(Event))
        } else {
            self.digest_of
                .clone()
                .filter(|raw| !raw.is_empty())
                .map(|raw| Box::new(DigestOf(raw)) as Box<dyn ShapeCreator>)
        }
    }
}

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
