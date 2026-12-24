use pinax_pages::page::Page;
use pinax_pages::schema::ShapeTag;

use crate::people::carries;
use crate::task::TaskRead;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub out: Vec<String>,
    pub err: Vec<String>,
}

pub fn hints(page: &Page, old: &str, new: &str, read: impl FnOnce() -> TaskRead) -> Hints {
    let shaped = ShapeTag::Person.on(page) || ShapeTag::Series.on(page);
    let tagged = page.get("dstask_tag").is_some_and(|tag| !tag.is_falsy());
    if old == new || !shaped || tagged {
        return Hints::default();
    }
    match read() {
        TaskRead::Unavailable(why) => Hints {
            out: vec![],
            err: vec![format!(
                "note: dstask could not be read ({why}) — tasks tagged +{old} need `dstask <id> modify -{old} +{new}`"
            )],
        },
        read => Hints {
            out: read
                .tasks()
                .iter()
                .filter(|t| carries(&t.tags, old))
                .map(|t| format!("dstask {} modify -{old} +{new}", t.id))
                .collect(),
            err: vec![],
        },
    }
}
