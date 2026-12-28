use std::io::Write;

use clap::builder::RangedU64ValueParser;
use pinax_encryption::refusal::CommandClass;
use pinax_fs::store::{has_store, store_key};
use pinax_kernel::relpath::RelPath;
use pinax_lifecycle::version::store_version;
use pinax_links::generated::{Catalog, Unreadable};
use pinax_links::graph::Node;
use pinax_meetings::sensitive::{Sensitive, set};
use pinax_search::search::{AROUND_A_CHANGE, EACH_GROUP, Search};
use pinax_search::words::Words;
use pinax_sqlite::words::WordsFile;
use pinax_views::found::FoundView;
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
    /// How many pages at most: in each group (10 when not given), or with --changed, of those the words find (20).
    #[arg(long, value_name = "N", value_parser = RangedU64ValueParser::<usize>::new().range(1..))]
    pub limit: Option<usize>,
    /// The same as the pinax.find/1 document.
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
    let changed = args.changed.as_deref().map(|named| cx.page(named)).transpose()?;
    let catalog =
        Catalog::read(&cx.universe.files(), cx.files).map_err(|Unreadable { path, error }| unreadable(&path, error))?;
    let nodes: Vec<Node> =
        catalog.pages().iter().filter_map(|entry| Some((entry.path.clone(), entry.page.clone()?))).collect();
    let sensitive = set(&nodes);
    let is_left_out = |path: &RelPath| sensitive.get(path) == Some(&Sensitive::Report);
    let database = WordsFile::of(cx.repo.git_dir().as_deref()).open().map_err(Stop::Failed)?;
    let search = Search { catalog: &catalog, nodes: &nodes, database: &database, words, is_left_out: &is_left_out };
    let found = match &changed {
        Some(changed) => search.around(changed, args.limit.unwrap_or(AROUND_A_CHANGE)),
        None => search.find(args.limit.unwrap_or(EACH_GROUP)),
    };
    let found = found.map_err(Stop::Failed)?;
    Ok(FoundView::new(found, changed.as_ref(), &catalog, &|path| sensitive.contains_key(path)))
}
