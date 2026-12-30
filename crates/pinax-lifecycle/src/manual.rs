use std::collections::BTreeSet;

use include_dir::{Dir, File, include_dir};
use pinax_kernel::manual_table::{ManualTable, Table};
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::StoreFiles;
use pinax_pages::fields::{FIELDS, Field, FieldType};
use pinax_pages::schema::PERSONAL_FILE;

use crate::version::CLI_VERSION;

static TEMPLATES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/templates");

const TABLE_MARK: (&str, &str) = ("<!-- pinax:table ", " -->");

const VERSION_MARK: &str = "{{cli_version}}";

const FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

const DIR: &str = ".agents/rules/";

pub fn is_manual(path: &RelPath) -> bool {
    FILES.contains(&path.as_str()) || path.as_str().starts_with(DIR)
}

pub fn holds(files: &dyn StoreFiles, path: &RelPath, want: &[u8]) -> bool {
    files.read_bytes(path).ok().as_deref() == Some(want)
}

pub fn retired<'a>(template: &[(RelPath, Vec<u8>)], present: &'a [RelPath]) -> Vec<&'a RelPath> {
    let shipped: BTreeSet<&RelPath> = template.iter().map(|(path, _)| path).collect();
    present.iter().filter(|path| path.as_str().starts_with(DIR) && !shipped.contains(path)).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingTable {
    pub file: String,
    pub name: String,
}

impl std::fmt::Display for MissingTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: no table named {}", self.file, self.name)
    }
}

pub fn template(path: &RelPath) -> Option<&'static str> {
    TEMPLATES.get_file(path.as_str()).and_then(|file| file.contents_utf8())
}

fn files() -> Vec<&'static File<'static>> {
    let mut found = Vec::new();
    let mut dirs = vec![&TEMPLATES];
    while let Some(dir) = dirs.pop() {
        dirs.extend(dir.dirs());
        found.extend(dir.files());
    }
    found
}

pub fn templates() -> impl Iterator<Item = &'static str> {
    files().into_iter().filter_map(File::contents_utf8)
}

pub fn shipped() -> impl Iterator<Item = (String, &'static [u8])> {
    files().into_iter().map(|file| (file.path().to_string_lossy().into_owned(), file.contents()))
}

const RELEASED_PERSONAL_SHA1: &str = "11d134622e9ed3e736ebec0c9c5660f552c0c477";

pub fn untouched_personal(text: &str) -> bool {
    template(&PERSONAL_FILE) == Some(text) || sha1_smol::Sha1::from(text).digest().to_string() == RELEASED_PERSONAL_SHA1
}

pub fn render(contributed: &[&dyn ManualTable]) -> Result<Vec<(RelPath, Vec<u8>)>, MissingTable> {
    let own: [&dyn ManualTable; 2] = [&StatusesTable, &FieldsTable];
    let tables: Vec<&dyn ManualTable> = own.into_iter().chain(contributed.iter().copied()).collect();
    let mut files = Vec::new();
    for file in self::files() {
        let rel = file.path().to_string_lossy().into_owned();
        let path = RelPath::new(&rel).unwrap_or_else(|_| unreachable!("a template's path is a store path: {rel}"));
        let bytes = match file.contents_utf8() {
            Some(text) => fill(&rel, text, &tables)?.into_bytes(),
            None => file.contents().to_vec(),
        };
        files.push((path, bytes));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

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

pub struct FieldsTable;

impl ManualTable for FieldsTable {
    fn name(&self) -> &'static str {
        "fields"
    }

    fn table(&self) -> Table {
        table_of(FIELDS.iter().filter(|f| !f.core))
    }
}

pub fn unsettable_fields() -> impl Iterator<Item = &'static str> {
    FIELDS.iter().filter(|f| !f.settable).map(|f| f.name)
}

pub fn every_field() -> Table {
    table_of(FIELDS.iter())
}

fn table_of(fields: impl Iterator<Item = &'static Field>) -> Table {
    fields.fold(Table::new(&["Field", "On", "Value", "What it means"]), |table, f| {
        table.row(vec![format!("`{}`", f.name), on(f), value(f), f.doc.to_owned()])
    })
}

fn codes(names: &[&str]) -> String {
    names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
}

fn on(field: &Field) -> String {
    let kinds = field.kinds.iter().map(|k| k.name());
    let shapes = field.shapes.iter().map(|s| s.name());
    let places: Vec<&str> = kinds.chain(shapes).collect();
    if places.is_empty() { "any page".to_owned() } else { places.join(", ") }
}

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
    fn personal_md_is_untouched_as_the_template_left_it_and_no_other_way() {
        let ours = template(&PERSONAL_FILE).expect("the scaffold's PERSONAL.md");
        assert!(untouched_personal(ours));
        assert!(!untouched_personal(&format!("{ours}\nRead the index first.\n")));
        assert!(!untouched_personal("# Mine\n") && !untouched_personal(""));
    }

    #[test]
    fn a_table_nobody_gives_is_named() {
        assert_eq!(
            render(&[&Named("verbs")]),
            Err(MissingTable { file: ".agents/rules/config.md".to_owned(), name: "config".to_owned() })
        );
    }

    #[test]
    fn the_scaffold_holds_the_manual_and_its_buckets_never_the_files_init_makes_itself() {
        let files = render(&[&Named("config"), &Named("verbs")]).expect("rendered");
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        for path in ["AGENTS.md", "CLAUDE.md", ".agents/rules/schema.md", "goals/.gitkeep", "mocs/now.md", "log.md"] {
            assert!(paths.contains(&path), "{path}");
        }
        for path in ["pinax.toml", ".gitignore", ".gitattributes"] {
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
