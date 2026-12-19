//! The manual's generated tables: a context that declares something the manual lists (the config keys, the fields,
//! the verbs) contributes it as a `ManualTable`, and the manual renders each where its template names it, so no table
//! is kept by hand beside the declaration it lists (AGENTS.md rule 4).

/// A table of the manual: its header and its rows, each a cell per column, in markdown already (code spans and all).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The column headings.
    pub header: Vec<String>,
    /// The rows, each as many cells as the header.
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// A table with the headings `header` and no rows yet.
    pub fn new(header: &[&str]) -> Table {
        Table { header: header.iter().map(|&h| h.to_owned()).collect(), rows: Vec::new() }
    }

    /// The same table with one more row.
    pub fn row(mut self, cells: Vec<String>) -> Table {
        self.rows.push(cells);
        self
    }

    /// The table in markdown: the header, the rule under it, then a line per row, each ending in a newline. A `|`
    /// in a cell is escaped, so it never splits it.
    pub fn markdown(&self) -> String {
        let line = |cells: &[String]| {
            let cells: Vec<String> = cells.iter().map(|c| c.replace('|', "\\|")).collect();
            format!("| {} |\n", cells.join(" | "))
        };
        let mut out = line(&self.header);
        out.push_str(&format!("|{}\n", "---|".repeat(self.header.len())));
        for row in &self.rows {
            out.push_str(&line(row));
        }
        out
    }
}

/// A table a context contributes to the manual, under the name its template marks it by.
pub trait ManualTable {
    /// The name the manual's templates mark its place by (`<!-- pinax:table <name> -->`).
    fn name(&self) -> &'static str;

    /// The table, from the declaration it lists.
    fn table(&self) -> Table;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_markdown_and_a_pipe_never_splits_a_cell() {
        let table = Table::new(&["Key", "What"])
            .row(vec!["`a`".to_owned(), "one".to_owned()])
            .row(vec!["`b`".to_owned(), "this | that".to_owned()]);
        assert_eq!(table.markdown(), "| Key | What |\n|---|---|\n| `a` | one |\n| `b` | this \\| that |\n");
    }
}
