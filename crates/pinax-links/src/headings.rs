use pulldown_cmark::{Event, Parser, Tag};

use crate::wikilink::as_we_read;

pub const SECTION: u8 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub at: usize,
    pub under: usize,
    pub name: String,
}

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn headings(body: &str) -> Vec<Heading> {
    let mut found = Vec::new();
    let mut depth = 0;
    for (event, at) in Parser::new_ext(body, as_we_read()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 && matches!(tag, Tag::Heading { level, .. } if level as u8 <= SECTION) {
                    let written = body[at.clone()].trim();
                    let name = match written.strip_prefix('#') {
                        Some(rest) => rest.trim_start_matches('#').trim().trim_end_matches('#'),
                        None => written.rsplit_once('\n').map_or(written, |(name, _)| name),
                    };
                    let line = body[..at.start].rfind('\n').map_or(0, |end| end + 1);
                    found.push(Heading { at: line, under: at.end, name: spaced(name) });
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    found.retain(|heading| !heading.name.is_empty());
    found
}

pub fn sections(body: &str) -> Vec<(String, &str)> {
    let found = headings(body);
    let ends: Vec<usize> = found.iter().skip(1).map(|next| next.at).chain([body.len()]).collect();
    found.into_iter().zip(ends).map(|(Heading { under, name, .. }, end)| (name, &body[under..end])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_is_what_is_under_its_heading_to_the_next_one_of_its_level() {
        let body = "In.\n\n## One ##\n1\n### Deep\n2\n```\n## Not\n```\n\nTwo\n---\n3\n# Three\n";
        let told: Vec<(String, String)> =
            sections(body).into_iter().map(|(name, text)| (name, text.trim().to_owned())).collect();
        let told: Vec<(&str, &str)> = told.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect();
        assert_eq!(told, [("One", "1\n### Deep\n2\n```\n## Not\n```"), ("Two", "3"), ("Three", "")]);
    }
}
