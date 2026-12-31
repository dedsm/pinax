use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use pinax_spec::filmed::{WALKS, Walk};
use pinax_spec::site::page_with;

pub const USAGE: &str = "usage: pinax-pictures (--begin | --record) <folder> <the site's pages> <walk>…";

pub enum Wrong {
    Misused(String),
    Failed(String),
}

fn begun(walks: &[&Walk], folder: &Path) -> std::io::Result<()> {
    let [first, others @ ..] = walks else { return Ok(()) };
    let s = first.store();
    let web = s.serve(&[]);
    let drawn = folder.join(format!("{}.png", first.name));
    first.begins(&s, web.address(), first.opens_on()).screen(&drawn);
    others.iter().try_for_each(|walk| fs::copy(&drawn, folder.join(format!("{}.png", walk.name))).map(drop))
}

fn recorded(walk: &Walk, folder: &Path, (page, text): &(String, String)) {
    let s = walk.store();
    let web = s.serve(&[]);
    let mut client = walk.begins(&s, web.address(), walk.opens_on());
    walk.is_recorded(&mut client, page, text, &folder.join(format!("{}.webm", walk.name)));
}

pub fn films(args: &[String], records: bool) -> Result<(), Wrong> {
    let [folder, pages, named @ ..] = args else { return Err(Wrong::Misused(USAGE.to_owned())) };
    let (folder, pages) = (PathBuf::from(folder), PathBuf::from(pages));
    let known = |name: &String| {
        let known = WALKS.iter().map(|walk| walk.name).collect::<Vec<_>>().join(", ");
        let walk = WALKS.iter().find(|walk| walk.name == name);
        walk.ok_or_else(|| Wrong::Misused(format!("no walk {name}: one of {known}")))
    };
    let walks = named.iter().map(known).collect::<Result<Vec<_>, _>>()?;
    fs::create_dir_all(&folder).map_err(|why| Wrong::Failed(format!("{} cannot be made ({why})", folder.display())))?;
    let (from_nothing, from_the_day): (Vec<&Walk>, Vec<&Walk>) = walks.iter().partition(|walk| walk.makes_a_store());
    let drawn = catch_unwind(AssertUnwindSafe(|| {
        begun(&from_the_day, &folder)?;
        begun(&from_nothing, &folder)
    }));
    let drawn = drawn.map_err(|_| Wrong::Failed("the first screen of the videos was not drawn".to_owned()))?;
    drawn.map_err(|why| Wrong::Failed(format!("the first screen of the videos is not kept ({why})")))?;
    for walk in walks {
        let page = page_with(&pages, walk.name)
            .ok_or_else(|| Wrong::Failed(format!("no page in {} shows the video {}", pages.display(), walk.name)))?;
        if records {
            catch_unwind(AssertUnwindSafe(|| recorded(walk, &folder, &page)))
                .map_err(|_| Wrong::Failed(format!("the walk {} was not recorded", walk.name)))?;
        }
    }
    Ok(())
}
