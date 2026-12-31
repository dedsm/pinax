use std::io::Write;

use clap::builder::RangedU64ValueParser;
use pinax_capture::{inbox, log};
use pinax_encryption::refusal::CommandClass;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::ReadError;
use pinax_lifecycle::version::store_version;
use pinax_links::generated::{Catalog, Entry, Unreadable};
use pinax_links::graph::Node;
use pinax_links::resolved::Files;
use pinax_meetings::sensitive::{Sensitive, set};
use pinax_pages::discover;
use pinax_pages::resolve::RefIndex;
use pinax_search::search::{AROUND_A_CHANGE, Found, Search};
use pinax_search::words::Words;
use pinax_sqlite::words::WordsFile;
use pinax_views::found::{FoundView, left_out_with, tells_of_one_of};
use pinax_views::head::{Made, Store, StoreHead};

use super::{Context, Ran, Stop, json, unreadable};

#[derive(Debug, clap::Args)]
pub struct FindArgs {
    /// What to look for: a word is found in its other forms, and a page need not hold them all.
    #[arg(value_name = "WORDS", required = true)]
    pub words: Vec<String>,
    /// The pages a change of PAGE (a slug or a path) may have left out of date, each with why: the words find it
    /// (20 at most), it links to PAGE or PAGE to it, or it is PAGE's parent. What is over or dated is left out.
    #[arg(long, value_name = "PAGE")]
    pub changed: Option<String>,
    /// How many at most: in each group (when not given, 10 of Current, 5 of Records and 5 of Sources), or with
    /// --changed, of the pages the words find (20).
    #[arg(long, value_name = "N", value_parser = RangedU64ValueParser::<usize>::new().range(1..))]
    pub limit: Option<usize>,
    /// The same as the pinax.find/2 document.
    #[arg(long)]
    pub json: bool,
}

impl FindArgs {
    pub fn never_asks(&self) -> bool {
        self.json
    }

    pub fn class(&self) -> CommandClass {
        if self.json { CommandClass::ContractRead } else { CommandClass::PageReader }
    }
}

pub fn run(args: &FindArgs, cx: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ran {
    let asked = args.words.join(" ");
    let Some(words) = Words::of(&asked) else {
        writeln!(err, "pinax: there is no word to look for in '{asked}'")?;
        return Ok(2);
    };
    if !args.json {
        out.write_all(view(args, &words, cx)?.text().as_bytes())?;
        return Ok(0);
    }
    let now = cx.clock.now();
    let path = store_key(cx.store);
    let head = if has_store(cx.store) {
        let (state, version) = (cx.crypt_state(), store_version(cx.files));
        StoreHead::of(&path, Store::Present { state: &state, version: &version })
    } else {
        StoreHead::of(&path, Store::Absent)
    };
    let view = if head.readable() { view(args, &words, cx)? } else { FoundView::default() };
    writeln!(out, "{}", json::dumps(&view.document(&asked, Made::at(now, cx.clock.utc_offset(now)), head)))?;
    Ok(0)
}

fn view(args: &FindArgs, words: &Words, cx: &Context<'_>) -> Result<FoundView, Stop> {
    cx.repository()?;
    let database = WordsFile::of(cx.repo.git_dir().as_deref()).open().map_err(Stop::Failed)?;
    let changed = args.changed.as_deref().map(|named| cx.page(named)).transpose()?;
    let files = cx.universe.files();
    let catalog = Catalog::read(&files, cx.files).map_err(|Unreadable { path, error }| unreadable(&path, error))?;
    let nodes: Vec<Node> =
        catalog.pages().iter().filter_map(|entry| Some((entry.path.clone(), entry.page.clone()?))).collect();
    let sensitive = set(&nodes);
    let is_report = |path: &RelPath| sensitive.get(path) == Some(&Sensitive::Report);
    let pages = &database.of_pages();
    let search = |is_left_out| Search { catalog: &catalog, nodes: &nodes, database: pages, words, is_left_out };
    let viewed = |found: Result<Found<'_>, String>| {
        let found = found.map_err(Stop::Failed)?;
        Ok(FoundView::new(found, changed.as_ref(), &catalog, &|path| sensitive.contains_key(path)))
    };
    if let Some(changed) = &changed {
        return viewed(search(&is_report).around(changed, args.limit.unwrap_or(AROUND_A_CHANGE)));
    }
    let raw = kept_as_text(discover::raw(&files), cx)?;
    let reports: Vec<&Entry> = catalog.pages().iter().filter(|entry| is_report(&entry.path)).collect();
    let links = Files::of(&files);
    let index = RefIndex::of(&nodes);
    let about = |file: &Entry| Some(index.resolve(inbox::about(file.page.as_ref()?)?)?.0.clone());
    let left_out = left_out_with(&reports, &raw, &about, &links);
    let of_the_log = |file: Entry| {
        let text = log::blanked(file.text(), &|entry| tells_of_one_of(&left_out, entry, &links));
        Entry::new(file.path, text)
    };
    let log = kept_as_text(&log::files(&files), cx)?.into_iter().map(of_the_log);
    let sources: Vec<Entry> = log.chain(raw).collect();
    let is_left_out = |path: &RelPath| left_out.contains(path);
    viewed(search(&is_left_out).find(&sources, &database.of_sources(), args.limit))
}

fn kept_as_text<'f>(files: impl IntoIterator<Item = &'f RelPath>, cx: &Context<'_>) -> Result<Vec<Entry>, Stop> {
    let mut read = Vec::new();
    for path in files {
        match cx.files.read_text(path) {
            Ok(text) => read.push(Entry::new(path.clone(), text)),
            Err(ReadError::Missing | ReadError::NotText) => {}
            Err(error) => return Err(unreadable(path, error).into()),
        }
    }
    Ok(read)
}
