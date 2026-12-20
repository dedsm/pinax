//! A brain v22 store adopted as a Pinax v23 store by `pinax sync`. Brain never adopted a store: the forms read here
//! are brain's, renamed by the glossary's table, and the steps are a sync's (`sync_plan`, `sync_apply`) with the
//! adoption's own beside them, all in one commit with the stamp.

use std::fmt;
use std::path::{Path, PathBuf};

use pinax_config::scaffold::STORE_FILE;
use pinax_kernel::refusal::{Refusal, RefusalCode};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::{ReadError, StoreFiles};
use pinax_links::region;

use crate::init::quote as quoted;
use crate::sync_plan::{Gap, OLDEST};
use crate::version::{BRAIN_STAMP, STAMP};

/// A brain store's configuration, which a Pinax store names `pinax.toml`.
pub const BRAIN_CONFIG: RelPath = RelPath::from_static("brain.toml");

// Brain's v22 PERSONAL.md template, its file as brain shipped it. An adopted store keeps it, as sync replaces no
// PERSONAL.md.
pub(crate) const BRAIN_PERSONAL: &str = include_str!("../brain/PERSONAL.md");

// The opening brain gave every generated region but index.md's (`brain meet`, `brain perf`), and Pinax's for it.
const BRAIN_OPENING: &str = "<!-- BEGIN generated: brain ";
const PINAX_OPENING: &str = "<!-- BEGIN generated: pinax ";

/// Whether the store is a brain store not yet adopted: it has no Pinax stamp, and brain's is there.
pub fn is_brain(files: &dyn StoreFiles) -> bool {
    matches!(files.read_raw(&STAMP), Err(ReadError::Missing))
        && !matches!(files.read_raw(&BRAIN_STAMP), Err(ReadError::Missing))
}

/// `text` with every region brain opened opened as Pinax opens it, or none when brain opened none.
pub fn convert(text: &str) -> Option<String> {
    if !text.contains(region::BRAIN_BEGIN) && !text.contains(BRAIN_OPENING) {
        return None;
    }
    Some(text.replace(region::BRAIN_BEGIN, region::BEGIN).replace(BRAIN_OPENING, PINAX_OPENING))
}

/// What a machine's Pinax file holds of what a brain file there moves into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Pinax has no such file.
    Nothing,
    /// Pinax has the file, without this store's part.
    File,
    /// Pinax has the file and this store's part in it.
    Part,
}

/// A file brain kept on this machine that Pinax keeps elsewhere and never reads: the adoption names it and how to move
/// it, and moves nothing outside the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// brain's local.toml, which holds a table for this store (`store`).
    Config { brain: PathBuf, pinax: PathBuf, store: PathBuf, held: Held },
    /// brain's notify state.
    Notify { brain: PathBuf, pinax: PathBuf, held: Held },
}

// The command that moves `brain` to `pinax`, its folder made first.
fn moved(brain: &Path, pinax: &Path) -> String {
    let folder = pinax.parent().unwrap_or(Path::new("."));
    format!("mkdir -p {} && mv {} {}", quoted(folder), quoted(brain), quoted(pinax))
}

/// `<brain file>: <where Pinax keeps it>: <the remedy>`.
impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Move::Config { brain, pinax, store, held } => {
                let table = format!("[stores.\"{}\"]", store.display());
                let (b, p) = (brain.display(), pinax.display());
                match held {
                    Held::Nothing => write!(f, "{b}: pinax reads this store's table from {p}: {}", moved(brain, pinax)),
                    Held::File => write!(
                        f,
                        "{b}: pinax reads this store's table from {p}: copy {table} into it, then remove it from {b}"
                    ),
                    Held::Part => write!(
                        f,
                        "{b}: pinax reads this store's table from {p}, which has one already: merge {table} into it, \
                         then remove it from {b}"
                    ),
                }
            }
            Move::Notify { brain, pinax, held } => {
                let (b, p) = (brain.display(), pinax.display());
                match held {
                    Held::Nothing => write!(f, "{b}: pinax keeps the notify state in {p}: {}", moved(brain, pinax)),
                    Held::File | Held::Part => {
                        write!(f, "{b}: pinax keeps the notify state in {p}: rm {}", quoted(brain))
                    }
                }
            }
        }
    }
}

/// What adopting the store takes beyond a sync: whether brain's configuration is there to rename, the files whose
/// generated regions brain opened, and the machine's files that move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adoption {
    /// The brain version adopted.
    pub from: i64,
    /// Whether `brain.toml` is there, renamed to `pinax.toml`.
    pub config: bool,
    /// The files a region brain opened is converted in, in path order.
    pub converts: Vec<RelPath>,
    /// The machine's files that move.
    pub moves: Vec<Move>,
}

impl Adoption {
    /// Each file renamed, brain's path then Pinax's: the configuration when it is there, then the stamp.
    pub fn renames(&self) -> Vec<(RelPath, RelPath)> {
        let config = self.config.then_some((BRAIN_CONFIG, STORE_FILE));
        config.into_iter().chain([(BRAIN_STAMP, STAMP)]).collect()
    }

    /// The adoption of the brain store `files` holds, at `gap`, whose files git sees are `present` (only their
    /// markdown files are read); refused when brain's stamp is no version (a sync cannot tell what it adopts).
    pub fn read(gap: Gap, files: &dyn StoreFiles, present: &[RelPath], moves: Vec<Move>) -> Result<Adoption, Refusal> {
        let Some(from) = gap.from else {
            return Err(Refusal::new(
                RefusalCode::VersionSkew,
                format!("{BRAIN_STAMP} is no version — bring the store to v{OLDEST} with `brain sync` first"),
            ));
        };
        let config = !matches!(files.read_raw(&BRAIN_CONFIG), Err(ReadError::Missing));
        let mut converts: Vec<RelPath> = present
            .iter()
            .filter(|p| p.as_str().ends_with(".md"))
            .filter(|p| files.read_text(p).is_ok_and(|text| convert(&text).is_some()))
            .cloned()
            .collect();
        converts.sort_by(|a, b| a.as_str().split('/').cmp(b.as_str().split('/')));
        converts.dedup();
        Ok(Adoption { from, config, converts, moves })
    }
}

#[cfg(test)]
mod tests {
    use pinax_kernel::store::MemoryStore;

    use super::*;

    fn path(p: &str) -> RelPath {
        RelPath::new(p).expect("a path")
    }

    #[test]
    fn a_brain_store_has_brain_s_stamp_and_none_of_pinax_s() {
        assert!(is_brain(&MemoryStore::new().with(BRAIN_STAMP, "22\n")));
        assert!(!is_brain(&MemoryStore::new().with(BRAIN_STAMP, "22\n").with(STAMP, "23\n")));
        assert!(!is_brain(&MemoryStore::new()));
    }

    #[test]
    fn every_region_brain_opened_is_opened_as_pinax_opens_it() {
        let text = format!("a\n{}\nx\n<!-- BEGIN generated: brain meet — y -->\nz\n", region::BRAIN_BEGIN);
        assert_eq!(
            convert(&text).as_deref(),
            Some(format!("a\n{}\nx\n<!-- BEGIN generated: pinax meet — y -->\nz\n", region::BEGIN).as_str())
        );
        assert_eq!(convert(&format!("{}\n", region::BEGIN)), None);
    }

    #[test]
    fn each_move_names_its_remedy() {
        let config = |held| Move::Config {
            brain: PathBuf::from("/h/.config/brain/local.toml"),
            pinax: PathBuf::from("/h/.config/pinax/local.toml"),
            store: PathBuf::from("/h/brain"),
            held,
        };
        assert_eq!(
            config(Held::Nothing).to_string(),
            "/h/.config/brain/local.toml: pinax reads this store's table from /h/.config/pinax/local.toml: mkdir -p \
             /h/.config/pinax && mv /h/.config/brain/local.toml /h/.config/pinax/local.toml"
        );
        assert!(
            config(Held::File)
                .to_string()
                .ends_with(": copy [stores.\"/h/brain\"] into it, then remove it from /h/.config/brain/local.toml")
        );
        assert!(config(Held::Part).to_string().contains(", which has one already: merge [stores.\"/h/brain\"]"));
        let notify = Move::Notify {
            brain: PathBuf::from("/h/a b/notify.json"),
            pinax: PathBuf::from("/h/p/notify.json"),
            held: Held::File,
        };
        assert_eq!(
            notify.to_string(),
            "/h/a b/notify.json: pinax keeps the notify state in /h/p/notify.json: rm '/h/a b/notify.json'"
        );
    }

    #[test]
    fn an_adoption_reads_brain_s_files_and_refuses_an_unknown_version() {
        let store = MemoryStore::new()
            .with(BRAIN_CONFIG, "")
            .with(path("index.md"), format!("{}\n", region::BRAIN_BEGIN))
            .with(path("mocs/a.md"), "no region\n")
            .with(path("raw/x.txt"), region::BRAIN_BEGIN);
        let present = [path("mocs/a.md"), path("index.md"), path("raw/x.txt")];
        let adoption = Adoption::read(Gap { from: Some(22) }, &store, &present, Vec::new()).expect("an adoption");
        assert_eq!((adoption.config, adoption.converts), (true, vec![path("index.md")]));
        let refused = Adoption::read(Gap { from: None }, &store, &present, Vec::new()).expect_err("no version");
        assert_eq!(refused.code(), RefusalCode::VersionSkew);
    }
}
