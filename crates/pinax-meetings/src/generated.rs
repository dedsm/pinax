//! `mocs/meetings.md`, the file reindex regenerates for the Meetings context through Links' GeneratedFile provider
//! point (brain.py 3732–3770 `_meetings_render`): one line per series, its title through an alias, who it is with, the
//! cadence, the last and the next meeting, and its status when it is not active. It depends on the pages alone, never
//! on the date, so a committed copy never goes stale overnight; a meeting planned or held makes it stale.

use pinax_kernel::relpath::RelPath;
use pinax_links::generated::{Catalog, GeneratedFile, MEETINGS};
use pinax_links::region::{BEGIN, END};
use pinax_pages::resolve::RefIndex;

use crate::meet::title;
use crate::state::{Node, SeriesState, is_series};

/// The directory of series.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeetingsMoc;

/// A series' title as an alias holds it: the characters that would end the link made spaces.
fn alias(title: &str) -> String {
    title.replace(['|', '[', ']'], " ").trim().to_owned()
}

/// The region's body: one line per series, by title then path; `_(no series)_` without one.
fn lines(catalog: &Catalog) -> String {
    let nodes: Vec<Node> =
        catalog.pages().iter().filter_map(|e| e.page.clone().map(|page| (e.path.clone(), page))).collect();
    let index = RefIndex::of(&nodes);
    let title = |(path, page): &Node| title(path, page).to_owned();
    let mut series: Vec<&Node> = nodes.iter().filter(|(_, p)| is_series(p)).collect();
    series.sort_by_key(|node| (title(node).to_lowercase(), node.0.clone()));
    let out: Vec<String> = series
        .into_iter()
        .map(|node| {
            let st = SeriesState::of(node, &nodes, &index);
            let who: Vec<String> = st.people.iter().map(|(p, _)| format!("[[{}]]", catalog.reference(p))).collect();
            let who = if who.is_empty() { "—".to_owned() } else { who.join(", ") };
            let page = &node.1;
            let cadence = page.text("cadence").filter(|c| !c.is_empty()).unwrap_or("no cadence");
            let dash = |d: Option<pinax_kernel::date::Date>| d.map_or_else(|| "—".to_owned(), |d| d.to_string());
            let mut bits = vec![
                format!("with {who}"),
                cadence.to_owned(),
                format!("last {}", dash(st.last)),
                format!("next {}", dash(st.next)),
            ];
            let status = page.get("status").map(|v| v.to_python_str());
            if status.as_deref() != Some("active") {
                bits.push(status.unwrap_or_else(|| "None".to_owned()));
            }
            format!("- [[{}|{}]] — {}", catalog.reference(&node.0), alias(&title(node)), bits.join(" · "))
        })
        .collect();
    if out.is_empty() { "_(no series)_".to_owned() } else { out.join("\n") }
}

impl GeneratedFile for MeetingsMoc {
    fn path(&self) -> RelPath {
        MEETINGS
    }

    /// Its text with its region holding a line per series; none when the file has no whole region.
    fn render(&self, catalog: &Catalog, old: &str) -> Option<String> {
        let start = old.find(BEGIN)?;
        let after = start + BEGIN.len();
        let end = after + old[after..].find(END)? + END.len();
        Some(format!("{}{BEGIN}\n\n{}\n\n{END}{}", &old[..start], lines(catalog), &old[end..]))
    }

    fn refreshed(&self) -> String {
        format!("refreshed {MEETINGS}")
    }
}

#[cfg(test)]
mod tests {
    use pinax_links::generated::Entry;

    use super::*;

    fn path(text: &str) -> RelPath {
        RelPath::new(text).expect("a path")
    }

    fn catalog(files: &[(&str, &str)]) -> Catalog {
        let listed: Vec<RelPath> = files.iter().map(|(p, _)| path(p)).collect();
        Catalog::of(files.iter().map(|(p, t)| Entry::new(path(p), (*t).to_owned())).collect(), &listed)
    }

    #[test]
    fn a_line_per_series_and_none_without_a_region() {
        let old = format!("---\ntitle: Meetings\n---\n\nintro\n\n{BEGIN}\n\nstale\n\n{END}\n\nafter\n");
        let series = "---\ntitle: \"[Old] | sync\"\nstatus: archived\ntags: [series]\n---\n";
        let got = MeetingsMoc.render(&catalog(&[("resources/n-0000b2.md", series)]), &old).expect("a region");
        assert_eq!(
            got,
            format!(
                "---\ntitle: Meetings\n---\n\nintro\n\n{BEGIN}\n\n- [[n-0000b2|Old    sync]] — with — · no cadence · \
                 last — · next — · archived\n\n{END}\n\nafter\n"
            )
        );
        assert_eq!(MeetingsMoc.render(&catalog(&[]), "no region\n"), None);
        assert!(MeetingsMoc.render(&catalog(&[]), &old).is_some_and(|t| t.contains("_(no series)_")));
    }
}
