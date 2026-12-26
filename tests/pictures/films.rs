use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use pinax_spec::filmed::{DAY, WALKS, Walk, store};
use pinax_spec::site::page_with;

pub const USAGE: &str = "usage: pinax-pictures (--begin | --record) <folder> <the site's pages> <walk>…";

pub enum Wrong {
    Misused(String),
    Failed(String),
}

fn made(walk: &Walk, folder: &Path, (page, text): &(String, String), records: bool) {
    let s = store();
    let web = s.serve(&[]);
    let mut client = walk.begins(&s, web.address(), DAY);
    client.screen(&folder.join(format!("{}.png", walk.name)));
    if records {
        walk.is_recorded(&mut client, page, text, &folder.join(format!("{}.webm", walk.name)));
    }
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
    for walk in walks {
        let page = page_with(&pages, walk.name)
            .ok_or_else(|| Wrong::Failed(format!("no page in {} shows the video {}", pages.display(), walk.name)))?;
        catch_unwind(AssertUnwindSafe(|| made(walk, &folder, &page, records))).map_err(|_| {
            Wrong::Failed(format!("the walk {} was not {}", walk.name, if records { "recorded" } else { "begun" }))
        })?;
    }
    Ok(())
}
