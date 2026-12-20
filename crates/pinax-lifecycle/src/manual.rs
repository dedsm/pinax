//! The manual and the scaffold a store is made from (brain's `templates/`, renamed): `AGENTS.md`, `CLAUDE.md` and
//! `.agents/rules/` (the manual), and the files and buckets a new store starts with. They are embedded in the binary
//! (`include_dir`, D-003), so no template directory is looked for at run time.
//!
//! The manual's tables of what the CLI declares are generated: a template marks a table's place with a line
//! `<!-- pinax:table <name> -->`, and the table a context contributes under that name (`ManualTable`) takes its place.
//! This context builds two from the pages' schema, the values of each choice field (`statuses`) and the fields
//! beyond the frontmatter block (`fields`); the composition root registers the others (the config keys, the verbs).
//! The store format version the manual names (`pinax-template v{{cli_version}}`) is the CLI's own.

use include_dir::{Dir, include_dir};
use pinax_kernel::manual_table::{ManualTable, Table};
use pinax_kernel::relpath::RelPath;
use pinax_pages::fields::{FIELDS, Field, FieldType};

use crate::version::CLI_VERSION;

/// The templates, as the crate holds them under `templates/`.
static TEMPLATES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/templates");

/// What a template line marking a table's place starts and ends with.
const TABLE_MARK: (&str, &str) = ("<!-- pinax:table ", " -->");

/// What the templates write for the CLI's store format version.
const VERSION_MARK: &str = "{{cli_version}}";

/// A template marks a table no contributor gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingTable {
    /// The template.
    pub file: String,
    /// The table's name.
    pub name: String,
}

impl std::fmt::Display for MissingTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: no table named {}", self.file, self.name)
    }
}

/// The text of the scaffold's file at `path` as the template holds it, its marks not filled: none when the scaffold
/// has no such file, or it is no text.
pub fn template(path: &RelPath) -> Option<&'static str> {
    TEMPLATES.get_file(path.as_str()).and_then(|file| file.contents_utf8())
}

/// Every file of the scaffold, by its path in a store, the manual's tables in place: those `contributed` and this
/// context's own. A table a template marks and nobody gives is `MissingTable`.
pub fn render(contributed: &[&dyn ManualTable]) -> Result<Vec<(RelPath, Vec<u8>)>, MissingTable> {
    let own: [&dyn ManualTable; 2] = [&StatusesTable, &FieldsTable];
    let tables: Vec<&dyn ManualTable> = own.into_iter().chain(contributed.iter().copied()).collect();
    let mut files = Vec::new();
    let mut dirs = vec![&TEMPLATES];
    while let Some(dir) = dirs.pop() {
        dirs.extend(dir.dirs());
        for file in dir.files() {
            let rel = file.path().to_string_lossy().into_owned();
            let path = RelPath::new(&rel).unwrap_or_else(|_| unreachable!("a template's path is a store path: {rel}"));
            let bytes = match file.contents_utf8() {
                Some(text) => fill(&rel, text, &tables)?.into_bytes(),
                None => file.contents().to_vec(),
            };
            files.push((path, bytes));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

/// `text` with each marked table in its place and the version filled in.
fn fill(file: &str, text: &str, tables: &[&dyn ManualTable]) -> Result<String, MissingTable> {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let mark = line.trim_end().strip_prefix(TABLE_MARK.0).and_then(|rest| rest.strip_suffix(TABLE_MARK.1));
        match mark {
            Some(name) => {
                let table = tables
                    .iter()
                    .find(|t| t.name() == name)
                    .ok_or_else(|| MissingTable { file: file.to_owned(), name: name.to_owned() })?;
                out.push_str(&table.table().markdown());
            }
            None => out.push_str(&line.replace(VERSION_MARK, &CLI_VERSION.to_string())),
        }
    }
    Ok(out)
}

/// The values of each choice field (`statuses`): `kind`, `status`, `attention`, `horizon`, in the registry's order.
pub struct StatusesTable;

impl ManualTable for StatusesTable {
    fn name(&self) -> &'static str {
        "statuses"
    }

    fn table(&self) -> Table {
        FIELDS.iter().filter(|f| f.ty == FieldType::Enum).fold(Table::new(&["Field", "Values"]), |table, f| {
            table.row(vec![format!("`{}`", f.name), codes(f.choices)])
        })
    }
}

/// The fields beyond the frontmatter block (`fields`): each that is not one of the schema's core fields, where it may
/// appear, what it takes and what it means.
pub struct FieldsTable;

impl ManualTable for FieldsTable {
    fn name(&self) -> &'static str {
        "fields"
    }

    fn table(&self) -> Table {
        FIELDS.iter().filter(|f| !f.core).fold(Table::new(&["Field", "On", "Value", "What it means"]), |table, f| {
            table.row(vec![format!("`{}`", f.name), on(f), value(f), f.doc.to_owned()])
        })
    }
}

/// `names` as code, comma-separated.
fn codes(names: &[&str]) -> String {
    names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
}

/// Where `field` may appear: its kinds, then its page tags; any page when it names neither.
fn on(field: &Field) -> String {
    let kinds = field.kinds.iter().map(|k| k.name());
    let shapes = field.shapes.iter().map(|s| s.name());
    let places: Vec<&str> = kinds.chain(shapes).collect();
    if places.is_empty() { "any page".to_owned() } else { places.join(", ") }
}

/// What `field` takes, in words.
fn value(field: &Field) -> String {
    let page = field.refers_to.map_or("page".to_owned(), |tag| format!("{} page", tag.name()));
    match field.ty {
        FieldType::Int => field.bounds.map_or("a whole number".to_owned(), |(lo, hi)| format!("{lo}–{hi}")),
        FieldType::Enum => codes(field.choices),
        FieldType::Pattern => field.pattern.map_or("text".to_owned(), |p| format!("`{p}`")),
        FieldType::Ref => format!("a {page}"),
        FieldType::Refs => format!("{page}s"),
        FieldType::Date => "YYYY-MM-DD".to_owned(),
        FieldType::Text => "text".to_owned(),
        FieldType::List => "a list".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Named(&'static str);

    impl ManualTable for Named {
        fn name(&self) -> &'static str {
            self.0
        }

        fn table(&self) -> Table {
            Table::new(&[self.0])
        }
    }

    fn text(files: &[(RelPath, Vec<u8>)], path: &str) -> String {
        let (_, bytes) = files.iter().find(|(p, _)| p.as_str() == path).unwrap_or_else(|| panic!("{path}"));
        String::from_utf8(bytes.clone()).expect("text")
    }

    #[test]
    fn every_marked_table_is_filled_and_none_is_left_marked() {
        let files = render(&[&Named("config"), &Named("verbs")]).expect("rendered");
        for (path, bytes) in &files {
            let text = String::from_utf8_lossy(bytes);
            assert!(!text.contains(TABLE_MARK.0), "{path}");
            assert!(!text.contains(VERSION_MARK), "{path}");
        }
        assert!(text(&files, ".agents/rules/config.md").contains("| config |\n|---|\n"));
        assert!(text(&files, ".agents/rules/tooling.md").contains("| verbs |\n|---|\n"));
        assert!(text(&files, "AGENTS.md").contains(&format!("<!-- pinax-template v{CLI_VERSION} ")));
    }

    #[test]
    fn a_table_nobody_gives_is_named() {
        assert_eq!(
            render(&[&Named("verbs")]),
            Err(MissingTable { file: ".agents/rules/config.md".to_owned(), name: "config".to_owned() })
        );
    }

    #[test]
    fn the_scaffold_holds_the_manual_and_its_buckets_never_brain_s_own_files() {
        let files = render(&[&Named("config"), &Named("verbs")]).expect("rendered");
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        for path in ["AGENTS.md", "CLAUDE.md", ".agents/rules/schema.md", "goals/.gitkeep", "mocs/now.md", "log.md"] {
            assert!(paths.contains(&path), "{path}");
        }
        for path in ["brain.toml", "pinax.toml", ".gitignore", ".gitattributes"] {
            assert!(!paths.contains(&path), "{path}");
        }
        assert!(!paths.iter().any(|p| p.starts_with("examples/")));
    }

    #[test]
    fn the_schema_s_tables() {
        assert_eq!(
            StatusesTable.table().rows[0],
            ["`kind`", "`goal`, `initiative`, `project`, `area`, `resource`, `moc`"]
        );
        let fields = FieldsTable.table();
        let quiet = fields.rows.iter().find(|r| r[0] == "`quiet_days`").expect("quiet_days");
        assert_eq!(quiet[1..3], ["project, initiative, area", "0–365"]);
        let with = fields.rows.iter().find(|r| r[0] == "`with`").expect("with");
        assert_eq!(with[1..3], ["series", "person pages"]);
    }
}
