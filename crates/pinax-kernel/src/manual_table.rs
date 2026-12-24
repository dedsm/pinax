#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(header: &[&str]) -> Table {
        Table { header: header.iter().map(|&h| h.to_owned()).collect(), rows: Vec::new() }
    }

    pub fn row(mut self, cells: Vec<String>) -> Table {
        self.rows.push(cells);
        self
    }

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

pub trait ManualTable {
    fn name(&self) -> &'static str;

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
