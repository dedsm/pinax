use toml_edit::{Document, DocumentMut, Item, Table, TomlError};

use crate::layer::Layer;
use crate::local::put;
use crate::resolved::Resolved;
use crate::scaffold::lines_of;
use crate::validate::{self, STORE_NAME};

const TABLE: &str = "reports";

const NAME: &str = "wanted";

const BYTE_ORDER_MARK: &str = "\u{feff}";

pub(crate) const WANTED: &str = "reports.wanted";

pub fn wanted(config: &Resolved) -> Option<bool> {
    (config.source(WANTED) != Layer::Default).then(|| config.value(WANTED).as_bool()).flatten()
}

// D-110
pub fn set(text: &str, is_on: bool) -> Result<Option<String>, String> {
    validate::parse(STORE_NAME, text).map_err(|why| why.to_string())?;
    let refused = |why: TomlError| format!("{STORE_NAME}: {}", why.message());
    let (mark, text) = text.strip_prefix(BYTE_ORDER_MARK).map_or(("", text), |text| (BYTE_ORDER_MARK, text));
    let read = Document::parse(text).map_err(refused)?;
    let held = read.get(TABLE);
    if held.and_then(|table| table.get(NAME)).and_then(Item::as_bool) == Some(is_on) {
        return Ok(None);
    }
    let mut lines = Vec::new();
    held.into_iter().for_each(|table| lines_of(text, table, &mut lines));
    let from = lines.iter().map(|range| range.start).min().unwrap_or(text.len());
    let to = lines.iter().map(|range| range.end).max().unwrap_or(text.len());
    let (before, own, after) = (&text[..from], &text[from..to], &text[to..]);
    let mut document: DocumentMut = own.parse().map_err(refused)?;
    let table = document.entry(TABLE).or_insert(Item::Table(Table::new())).as_table_like_mut();
    let table = table.ok_or_else(|| format!("{STORE_NAME}: {TABLE}: expected a table"))?;
    put(table, NAME, is_on.into());
    let end = text.split_inclusive('\n').next().map(end_of).filter(|end| !end.is_empty()).unwrap_or("\n");
    let gap = if held.is_none() { an_empty_line_after(before, end) } else { String::new() };
    let own = with_the_ends_it_had(&document.to_string(), own, end);
    Ok(Some(format!("{mark}{before}{gap}{own}{after}")))
}

fn an_empty_line_after(before: &str, end: &str) -> String {
    match before.lines().last() {
        None | Some("") => String::new(),
        Some(_) if before.ends_with('\n') => end.to_owned(),
        Some(_) => end.repeat(2),
    }
}

fn end_of(line: &str) -> &str {
    &line[line.trim_end_matches(['\r', '\n']).len()..]
}

fn with_the_ends_it_had(written: &str, text: &str, end: &str) -> String {
    let has_new_lines = written.lines().count() > text.lines().count();
    let mut had = text.split_inclusive('\n').peekable();
    let mut kept = String::with_capacity(written.len());
    for line in written.lines() {
        if !kept.is_empty() && !kept.ends_with('\n') {
            kept.push_str(end);
        }
        let was = had.next_if(|was| !has_new_lines || was.strip_suffix(end_of(was)) == Some(line));
        kept.push_str(line);
        kept.push_str(was.map_or(end, end_of));
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_is_written_where_it_stands_and_every_other_byte_is_kept() {
        for (held, on) in [
            ("", "[reports]\nwanted = true\n"),
            ("# mine", "# mine\n\n[reports]\nwanted = true\n"),
            ("[quiet]\nfocus = 9\n", "[quiet]\nfocus = 9\n\n[reports]\nwanted = true\n"),
            ("[quiet]\r\nfocus = 9\r\n", "[quiet]\r\nfocus = 9\r\n\r\n[reports]\r\nwanted = true\r\n"),
            ("# mine\n\n", "# mine\n\n[reports]\nwanted = true\n"),
            ("[reports]\r\nwanted  =  false # why\r\n", "[reports]\r\nwanted  =  true # why\r\n"),
            ("reports.wanted = 'é'\n[quiet]\n", "reports.wanted = true\n[quiet]\n"),
            ("reports = { wanted = false }", "reports = { wanted = true }"),
            ("[reports]\n[quiet]\nfocus = 9\n", "[reports]\nwanted = true\n[quiet]\nfocus = 9\n"),
            (
                "# a\r\n[ reports ] # why\r\n# wanted = false\r\n[quiet]\r\nfocus  = 9\r\n",
                "# a\r\n[ reports ] # why\r\nwanted = true\r\n# wanted = false\r\n[quiet]\r\nfocus  = 9\r\n",
            ),
            (
                "# a\r\n[quiet]\nfocus = 9\r\n# b\n",
                "# a\r\n[quiet]\nfocus = 9\r\n# b\n\r\n[reports]\r\nwanted = true\r\n",
            ),
            (
                "[reports]\n\r\nwanted = false\r\n[quiet]\nfocus = 9",
                "[reports]\n\r\nwanted = true\r\n[quiet]\nfocus = 9",
            ),
            ("[reports]\n# b\r\n[quiet]\nfocus = 9", "[reports]\nwanted = true\n# b\r\n[quiet]\nfocus = 9"),
            ("[quiet]\nfocus = 9\n[reports]", "[quiet]\nfocus = 9\n[reports]\nwanted = true\n"),
            (
                "quiet.focus = 9\nnotify.at = \"09:00\"\r\nquiet.ordinary = 5\n",
                "quiet.focus = 9\nnotify.at = \"09:00\"\r\nquiet.ordinary = 5\n\n[reports]\nwanted = true\n",
            ),
            (
                "quiet.focus = 9\nreports.wanted = false\nnotify.at = \"09:00\"\nquiet.ordinary = 5\n",
                "quiet.focus = 9\nreports.wanted = true\nnotify.at = \"09:00\"\nquiet.ordinary = 5\n",
            ),
            ("\u{feff}[quiet]\nfocus = 9\r\n", "\u{feff}[quiet]\nfocus = 9\r\n\n[reports]\nwanted = true\n"),
            ("\u{feff}[reports]\nwanted = false\n", "\u{feff}[reports]\nwanted = true\n"),
            ("reports = {}\n", "reports = { wanted = true }\n"),
        ] {
            assert_eq!(set(held, true), Ok(Some(on.to_owned())), "{held:?}");
            assert_eq!(set(on, true), Ok(None), "{on:?}");
        }
        assert_eq!(set("[reports]\nwanted = true", false), Ok(Some("[reports]\nwanted = false".to_owned())));
        assert_eq!(
            set("", false),
            Ok(Some("[reports]\nwanted = false\n".to_owned())),
            "said, though it is off already"
        );
    }

    #[test]
    fn a_file_it_cannot_be_written_in_says_why() {
        for (held, why) in
            [("[quiet\n", "pinax.toml:1:7: unclosed table"), ("reports = 3\n", "pinax.toml: reports: expected a table")]
        {
            let said = set(held, true).expect_err("not written");
            assert!(said.starts_with(why), "{said}");
        }
    }
}
