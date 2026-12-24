use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use proc_macro2::{TokenStream, TokenTree};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Attribute, Fields, ItemEnum, ItemStruct, Meta, Token};

const FIXTURES: &str = "tests/fixtures/";

pub fn refused(root: &Path, files: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for path in files.iter().filter(|p| p.ends_with(".rs") && !p.starts_with(FIXTURES)) {
        let at = root.join(path);
        if !at.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&at).map_err(|e| format!("{path}: {e}"))?;
        if !text.contains("//") && !text.contains("/*") {
            continue;
        }
        let refused = refused_lines(&text).map_err(|e| format!("{path}: {e}"))?;
        let lines: Vec<&str> = text.lines().collect();
        said.extend(refused.into_iter().map(|line| format!("{path}:{line}: {}", lines[line - 1].trim())));
    }
    Ok(said)
}

fn refused_lines(text: &str) -> Result<BTreeSet<usize>, String> {
    let tokens: TokenStream = text.parse().map_err(|e| format!("no Rust: {e}"))?;
    let mut spans = BTreeMap::new();
    cover(tokens.clone(), &mut spans);
    let file: syn::File = syn::parse2(tokens).map_err(|e| format!("no Rust: {e}"))?;
    let mut read = ReadByAProgram::default();
    read.visit_file(&file);

    let breaks: Vec<usize> = text.match_indices('\n').map(|(at, _)| at).collect();
    let line_of = |at: usize| breaks.partition_point(|b| *b < at) + 1;
    let mut lines = BTreeSet::new();
    let mut end = 0;
    for (start, stop) in spans.into_iter().chain([(text.len(), text.len())]) {
        if start < end {
            continue;
        }
        for at in comments_in(&text[end..start]) {
            if !is_citation(text, end + at) {
                lines.insert(line_of(end + at));
            }
        }
        let printed = text[start..stop].starts_with("///") && read.docs.contains(&start);
        if is_comment(&text[start..stop]) && !printed {
            lines.insert(line_of(start));
        }
        end = stop;
    }
    Ok(lines)
}

fn is_comment(text: &str) -> bool {
    text.starts_with("//") || text.starts_with("/*")
}

fn cover(tokens: TokenStream, spans: &mut BTreeMap<usize, usize>) {
    let mut add = |range: Range<usize>| {
        let stop = spans.entry(range.start).or_insert(range.end);
        *stop = range.end.max(*stop);
    };
    let mut groups = Vec::new();
    for token in tokens {
        if let TokenTree::Group(group) = token {
            add(group.span_open().byte_range());
            add(group.span_close().byte_range());
            groups.push(group.stream());
        } else {
            add(token.span().byte_range());
        }
    }
    for group in groups {
        cover(group, spans);
    }
}

fn comments_in(gap: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(next) = gap[at..].find(|c: char| !c.is_whitespace()) {
        at += next;
        found.push(at);
        let line = gap[at..].starts_with("//").then(|| gap[at..].find('\n')).flatten();
        match line {
            Some(length) => at += length,
            None => break,
        }
    }
    found
}

fn is_citation(text: &str, at: usize) -> bool {
    let before = text[..at].rsplit('\n').next().unwrap_or_default();
    let comment = text[at..].lines().next().unwrap_or_default().trim_end();
    let number = comment.strip_prefix("// D-").unwrap_or_default();
    before.trim().is_empty() && number.len() == 3 && number.bytes().all(|b| b.is_ascii_digit())
}

#[derive(Default)]
struct ReadByAProgram {
    docs: BTreeSet<usize>,
}

impl ReadByAProgram {
    fn keep(&mut self, attrs: &[Attribute]) {
        if !attrs.iter().any(is_left_out) {
            let docs = attrs.iter().filter(|a| a.path().is_ident("doc"));
            self.docs.extend(docs.map(|a| a.pound_token.spans[0].byte_range().start));
        }
    }

    fn keep_fields(&mut self, fields: &Fields) {
        for field in fields {
            self.keep(&field.attrs);
        }
    }
}

impl<'ast> Visit<'ast> for ReadByAProgram {
    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        let derives = derives(&item.attrs);
        let schema = derives.contains("JsonSchema");
        if schema || derives.contains("Parser") {
            self.keep(&item.attrs);
        }
        if schema || derives.contains("Parser") || derives.contains("Args") {
            self.keep_fields(&item.fields);
        }
    }

    fn visit_item_enum(&mut self, item: &'ast ItemEnum) {
        let derives = derives(&item.attrs);
        let schema = derives.contains("JsonSchema");
        if schema {
            self.keep(&item.attrs);
        }
        if schema || derives.contains("Subcommand") || derives.contains("ValueEnum") {
            for variant in &item.variants {
                self.keep(&variant.attrs);
                self.keep_fields(&variant.fields);
            }
        }
    }
}

fn derives(attrs: &[Attribute]) -> BTreeSet<String> {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("derive"))
        .filter_map(|a| a.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated).ok())
        .flatten()
        .filter_map(|path| path.segments.last().map(|s| s.ident.to_string()))
        .collect()
}

fn is_left_out(attr: &Attribute) -> bool {
    let Meta::List(list) = &attr.meta else { return false };
    ["command", "arg", "serde", "schemars"].iter().any(|name| list.path.is_ident(name))
        && list
            .tokens
            .clone()
            .into_iter()
            .any(|t| matches!(t, TokenTree::Ident(i) if ["flatten", "skip", "subcommand"].iter().any(|word| i == word)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        refused_lines(text).expect("Rust").into_iter().collect()
    }

    #[test]
    fn each_kind_of_comment_is_refused_at_its_line() {
        let text =
            "//! a\nuse a::b; // b\n/* c\nd */\n/// e\nfn f() {\n    // g\n    // h\n    x(/* i */ 1)\n}\n// é j\n";
        assert_eq!(lines(text), [1, 2, 3, 5, 7, 8, 9, 11]);
    }

    #[test]
    fn a_string_a_character_and_a_lifetime_hold_no_comment() {
        let text =
            "fn f<'a>(x: &'a str) {\n    g(\"// é\", r#\"/* \" */\"#, '/', b\"//\", '\"', \"\\\" // h\n// i\");\n}\n";
        assert_eq!(lines(text), Vec::<usize>::new());
    }

    #[test]
    fn a_citation_stands_alone_on_its_line() {
        assert_eq!(lines("// D-031\nfn f() {\n    // D-006\n}\n"), Vec::<usize>::new());
        assert_eq!(
            lines("fn f() {} // D-031\n// D-031, why\n// D-31\n// see D-031\n/// D-031\nfn g() {}\n"),
            [1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn a_doc_is_kept_only_where_a_program_prints_or_writes_it() {
        let text = "/// about\n#[derive(Debug, Parser)]\nstruct Cli {\n    /// a flag\n    a: bool,\n    /// left out\n    \
                    #[command(subcommand)]\n    b: B,\n}\n/// left out\n#[derive(Subcommand)]\nenum B {\n    /// a verb\n    \
                    C(D),\n}\n/// left out\n#[derive(clap::Args)]\nstruct D {\n    /// a flag\n    e: bool,\n}\n/// a \
                    schema's\n#[derive(JsonSchema)]\nenum E {\n    /// a schema's\n    F {\n        /// a schema's\n        \
                    g: u8,\n    },\n}\n/// no program's\n#[derive(Debug)]\nstruct H {\n    /// no program's\n    i: u8,\n}\n";
        assert_eq!(lines(text), [6, 10, 16, 31, 34]);
    }

    #[test]
    fn a_printed_doc_is_a_line_s_and_no_block_s() {
        assert_eq!(lines("#[derive(clap::Args)]\nstruct D {\n    /** a flag */\n    e: bool,\n}\n"), [3]);
    }

    #[test]
    fn a_doc_in_a_macro_is_no_program_s() {
        assert_eq!(lines("m! {\n    /// a\n    struct A;\n    // b\n}\n"), [2, 4]);
    }
}
