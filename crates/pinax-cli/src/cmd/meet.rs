use std::collections::BTreeSet;
use std::io::Write;

use pinax_activity::that_day::Stood;
use pinax_config::resolved::Resolved;
use pinax_encryption::refusal::CommandClass;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::date::Date;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::store_version;
use pinax_links::resolved::Files;
use pinax_meetings::meet::{World, plan, series_named};
use pinax_meetings::sensitive::set;
use pinax_meetings::state::Node;
use pinax_pages::resolve::{RefIndex, store_pages};
use pinax_tasks::read::{Settings, read_resolved};
use pinax_tasks::task::TaskRead;
use pinax_views::changed::Reads;
use pinax_views::changed::moved::left_out_of;
use pinax_views::head::{Made, Store, StoreHead};
use pinax_views::meet::{MeetingList, PrepView, SeriesList};
use pinax_web::shared::body::parts;

use super::that_day::{of_that_day, stood_on};
use super::{Context, Ran, apply, json};

#[derive(Debug, clap::Args)]
pub struct MeetArgs {
    /// A series ID, or the person a 1:1 series is with.
    pub reference: Option<String>,
    /// The meeting's date (default: today; with --topic, the next meeting).
    #[arg(long, value_name = "YYYY-MM-DD|today")]
    pub date: Option<String>,
    /// Add a topic to the series' next meeting (the earliest planned page, else the date its cadence gives; created
    /// when it does not exist).
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub topic: Option<String>,
    /// Read only: last and next, what moved since the last meeting, open topics, promises, last decisions.
    #[arg(long, group = "meet_read")]
    pub prep: bool,
    /// Read only: the series' meetings, newest first.
    #[arg(long, group = "meet_read")]
    pub list: bool,
    /// Read only: every series, with where each stands.
    #[arg(long, group = "meet_read")]
    pub series: bool,
    /// With --series, --prep or --list: the document (pinax.series/2, pinax.prep/4, pinax.meetings/1).
    #[arg(long)]
    pub json: bool,
}

impl MeetArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }

    pub fn reads(&self) -> bool {
        self.prep || self.list || self.series
    }

    pub fn named(&self) -> Option<&str> {
        self.reference.as_deref().filter(|r| !r.is_empty())
    }

    pub fn class(&self) -> CommandClass {
        match self.reads() {
            true if self.json => CommandClass::ContractRead,
            true => CommandClass::PageReader,
            false => CommandClass::Writer,
        }
    }
}

fn usage(why: &str) -> Refusal {
    Refusal::new(RefusalCode::BadValue, why)
}

struct Read {
    listed: Vec<RelPath>,
    pages: Vec<Node>,
    config: Resolved,
    tasks: TaskRead,
    sensitive: BTreeSet<RelPath>,
    today: Date,
}

impl Read {
    fn of(cx: &Context<'_>, tasks: bool) -> Read {
        let listed = cx.universe.files();
        let pages = store_pages(&listed, cx.files);
        let sensitive = set(&pages).into_keys().collect();
        let config = cx.config().unwrap_or_else(|_| Resolved::defaults());
        let tasks = if tasks { cx.task_read() } else { TaskRead::Skipped };
        Read { listed, pages, config, tasks, sensitive, today: cx.clock.now().date() }
    }

    fn world<'a>(&'a self, index: &'a RefIndex<'a>, cx: &'a Context<'_>) -> World<'a> {
        World {
            pages: &self.pages,
            index,
            files: cx.files,
            config: &self.config,
            tasks: &self.tasks,
            today: self.today,
        }
    }

    fn prepared<'a>(&'a self, world: &World<'a>, series: &'a Node, cx: &Context<'_>) -> PrepView<'a> {
        let finished = read_resolved(Settings::of(&self.config), false, cx.tasks);
        let prep = world.prep(series, &finished);
        let stood = match &prep.since {
            Some(since) => stood_on(cx, since.on, &since.pages),
            None => Stood::NotReached,
        };
        let files = Files::of(&self.listed);
        let reads = Reads { files: &files, parts: &parts, today: self.today };
        let apart = left_out_of(&series.1, &self.pages, world.index);
        PrepView::of(prep, &|path| of_that_day(cx, &stood, path), &apart, &reads)
    }
}

pub fn run(args: &MeetArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    if args.json && !args.reads() {
        return Err(usage("--json goes with --series, --prep or --list (the reads)").into());
    }
    if args.series && (args.named().is_some() || args.date.is_some() || args.topic.is_some()) {
        return Err(usage("--series lists every series: it takes no series, no --date and no --topic").into());
    }
    cx.meetings()?;
    if args.series {
        return series(args, cx, out);
    }
    let Some(named) = args.named() else {
        return Err(Refusal::new(
            RefusalCode::MissingArgument,
            "name a series or the person it is with: pinax meet <series|person> [--prep | --list | --date D], or \
             pinax meet --series",
        )
        .into());
    };
    if args.json {
        return document(named, args.prep, cx, out);
    }
    if args.topic.is_some() && (args.prep || args.list) {
        return Err(usage("--topic adds a topic: it does not go with --prep or --list").into());
    }
    let read = Read::of(cx, !args.list);
    let index = RefIndex::of(&read.pages);
    let world = read.world(&index, cx);
    let series = series_named(named, &cx.page(named)?, &world)?;
    if args.list {
        out.write_all(MeetingList { state: world.state(series) }.text().as_bytes())?;
        return Ok(0);
    }
    if args.prep {
        out.write_all(read.prepared(&world, series, cx).text(read.today).as_bytes())?;
        return Ok(0);
    }
    let meet = plan(&world, series, args.date.as_deref(), args.topic.as_deref())?;
    if let Some((path, text)) = &meet.write {
        apply(cx, [(path, text.as_str())])?;
    }
    for line in &meet.err {
        writeln!(err, "{line}")?;
    }
    for line in &meet.out {
        writeln!(out, "{line}")?;
    }
    Ok(0)
}

pub(super) fn head(cx: &Context<'_>) -> (Made, StoreHead) {
    let now = cx.clock.now();
    let made = Made::at(now, cx.clock.utc_offset(now));
    let path = store_key(cx.store);
    let head = if has_store(cx.store) {
        let (state, version) = (cx.crypt_state(), store_version(cx.files));
        StoreHead::of(&path, Store::Present { state: &state, version: &version })
    } else {
        StoreHead::of(&path, Store::Absent)
    };
    (made, head)
}

fn series(args: &MeetArgs, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let (made, head) = head(cx);
    let readable = !args.json || head.readable();
    let read = readable.then(|| Read::of(cx, true));
    let index = read.as_ref().map(|r| RefIndex::of(&r.pages));
    let view = read.as_ref().zip(index.as_ref()).map(|(r, i)| SeriesList { entries: r.world(i, cx).entries() });
    let today = cx.clock.now().date();
    if !args.json {
        out.write_all(view.as_ref().map(SeriesList::text).unwrap_or_default().as_bytes())?;
        return Ok(0);
    }
    let sensitive = |p: &RelPath| read.as_ref().is_some_and(|r| r.sensitive.contains(p));
    let doc = SeriesList::document(view.as_ref(), made, head, today, &sensitive);
    writeln!(out, "{}", json::dumps(&doc))?;
    Ok(0)
}

fn document(named: &str, prep: bool, cx: &Context<'_>, out: &mut dyn Write) -> Ran {
    let (made, head) = head(cx);
    let today = cx.clock.now().date();
    let read = head.readable().then(|| Read::of(cx, prep));
    let index = read.as_ref().map(|r| RefIndex::of(&r.pages));
    let world = read.as_ref().zip(index.as_ref()).map(|(r, i)| r.world(i, cx));
    let series = match &world {
        Some(world) => Some(series_named(named, &cx.page(named)?, world)?),
        None => None,
    };
    let sensitive = |p: &RelPath| read.as_ref().is_some_and(|r| r.sensitive.contains(p));
    let text = if prep {
        let view = read.as_ref().zip(world.as_ref()).zip(series).map(|((r, w), s)| r.prepared(w, s, cx));
        json::dumps(&PrepView::document(view.as_ref(), made, head, today, &sensitive))
    } else {
        let view = world.as_ref().zip(series).map(|(w, s)| MeetingList { state: w.state(s) });
        json::dumps(&MeetingList::document(view.as_ref(), made, head, &sensitive))
    };
    writeln!(out, "{text}")?;
    Ok(0)
}
