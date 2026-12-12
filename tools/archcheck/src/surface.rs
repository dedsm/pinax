//! A3: a crate imports another context's crate only through the modules that context lists in `surface`, and only
//! the ones its own reads name. Every Rust file of a crate is parsed (syn) and each path that starts with a Pinax
//! crate's name is judged by its first module: in `use` items, grouped or not, in paths written in place, through an
//! alias of the crate (`use pinax_kernel as k;`, `extern crate pinax_kernel as k;`), and inside macro invocations,
//! whose bodies syn keeps as tokens (`assert_eq!(pinax_kernel::date::f(), 1)`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use syn::buffer::{Cursor, TokenBuffer};
use syn::visit::{self, Visit};
use syn::{ItemExternCrate, ItemUse, Macro, UseTree};

use crate::declaration::{Declaration, ReadOf};
use crate::deps::{Package, Workspace, join};
use crate::report::{Report, Rule};

pub fn check(root: &Path, declaration: &Declaration, ws: &Workspace, files: &[String], report: &mut Report) {
    // The crates of the contexts, by the name they are imported with.
    let mut crates: BTreeMap<String, &str> = BTreeMap::new();
    for (c, krate) in declaration.with_crates() {
        if let Some(lib) = ws.at(krate).and_then(|p| p.lib.clone()) {
            crates.insert(lib, c.id.as_str());
        }
    }
    // Directories that hold a package of their own (the fixture trees under tests/): not the enclosing crate's code.
    let packages: BTreeSet<&str> = files.iter().filter_map(|f| f.strip_suffix("/Cargo.toml")).collect();
    for package in &ws.packages {
        let Some(c) = package.context.as_deref().and_then(|id| declaration.context(id)) else { continue };
        let mut names = crates.clone();
        for dep in &package.deps {
            if let (Some(rename), Some(dir)) = (&dep.rename, &dep.dir)
                && let Some((target, _)) = declaration.with_crates().find(|(_, krate)| krate == dir)
            {
                names.insert(rename.clone(), target.id.as_str());
            }
        }
        for file in sources(package, files, &packages) {
            let text = match std::fs::read_to_string(root.join(file)) {
                Ok(text) => text,
                // Tracked but deleted from the working tree: nothing to judge.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    report.cross(Rule::A3, format!("{file}: cannot be read ({e})"));
                    continue;
                }
            };
            let ast = match syn::parse_file(&text) {
                Ok(ast) => ast,
                Err(e) => {
                    report.cross(
                        Rule::A3,
                        format!("{file}: does not parse as Rust, so its imports cannot be judged ({e})"),
                    );
                    continue;
                }
            };
            for (name, module) in imports(&names, &ast) {
                let target = names[&name];
                if target == c.id {
                    continue;
                }
                let surface = declaration.context(target).map(|t| t.surface.as_slice()).unwrap_or_default();
                let what = format!("{file}: {} imports {name}::{module}", c.id);
                if !surface.contains(&module) {
                    report.cross(Rule::A3, format!("{what}, which is not in the surface of {target}"));
                    continue;
                }
                match c.read_of(target) {
                    ReadOf::Every => {}
                    ReadOf::Modules(read) if read.contains(&module) => {}
                    ReadOf::Modules(_) => {
                        report.cross(Rule::A3, format!("{what}, which its reads of {target} do not name"))
                    }
                    ReadOf::Nothing => report.cross(Rule::A3, format!("{what}, but its reads do not name {target}")),
                }
            }
        }
    }
}

/// The Rust files of `package`: under its directory, and not under a deeper directory that is a package itself.
fn sources<'a>(package: &Package, files: &'a [String], packages: &BTreeSet<&str>) -> Vec<&'a str> {
    let prefix = join(&package.dir, "");
    files
        .iter()
        .map(String::as_str)
        .filter(|f| f.ends_with(".rs") && f.starts_with(&prefix))
        .filter(|f| {
            !packages.iter().any(|dir| *dir != package.dir && dir.starts_with(&prefix) && f.starts_with(&join(dir, "")))
        })
        .collect()
}

/// The (crate, first module) pairs `file` imports from the crates in `crates`, each crate by the name in `crates`
/// (a path through an alias is named by the crate the alias stands for).
fn imports(crates: &BTreeMap<String, &str>, file: &syn::File) -> BTreeSet<(String, String)> {
    let mut aliases = Aliases { crates, found: BTreeMap::new() };
    // An alias may name another alias declared further down: collect until a pass finds nothing new.
    loop {
        let before = aliases.found.len();
        aliases.visit_file(file);
        if aliases.found.len() == before {
            break;
        }
    }
    let mut imports = Imports { crates, aliases: &aliases.found, found: BTreeSet::new() };
    imports.visit_file(file);
    imports.found
}

/// The crate `name` stands for: one of `crates`, or an alias of one.
fn resolve(crates: &BTreeMap<String, &str>, aliases: &BTreeMap<String, String>, name: &str) -> Option<String> {
    if crates.contains_key(name) { Some(name.to_owned()) } else { aliases.get(name).cloned() }
}

/// The aliases a file gives the crates (`use pinax_kernel as k;`, `use pinax_kernel::{self as k};`,
/// `extern crate pinax_kernel as k;`), alias to crate. File-wide: an alias's scope is not tracked, which can only make
/// more paths judged, never fewer.
struct Aliases<'a> {
    crates: &'a BTreeMap<String, &'a str>,
    found: BTreeMap<String, String>,
}

impl Aliases<'_> {
    fn alias(&mut self, name: &str, alias: String) {
        if let Some(krate) = resolve(self.crates, &self.found, name) {
            self.found.insert(alias, krate);
        }
    }

    /// A `use` tree at the top.
    fn top(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Rename(r) => self.alias(&r.ident.to_string(), r.rename.to_string()),
            UseTree::Path(p) => {
                if let Some(krate) = resolve(self.crates, &self.found, &p.ident.to_string()) {
                    self.after_crate(&p.tree, &krate);
                }
            }
            UseTree::Group(g) => g.items.iter().for_each(|t| self.top(t)),
            UseTree::Name(_) | UseTree::Glob(_) => {}
        }
    }

    /// A `use` tree right after a crate's name: `self as k`, alone or in a group.
    fn after_crate(&mut self, tree: &UseTree, krate: &str) {
        match tree {
            UseTree::Rename(r) if r.ident == "self" => {
                self.found.insert(r.rename.to_string(), krate.to_owned());
            }
            UseTree::Group(g) => g.items.iter().for_each(|t| self.after_crate(t, krate)),
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Aliases<'_> {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        self.top(&item.tree);
    }

    fn visit_item_extern_crate(&mut self, item: &'ast ItemExternCrate) {
        if let Some((_, rename)) = &item.rename {
            self.alias(&item.ident.to_string(), rename.to_string());
        }
    }
}

/// The (crate, first module) pairs a file imports from the crates in `crates`, directly or through `aliases`.
struct Imports<'a> {
    crates: &'a BTreeMap<String, &'a str>,
    aliases: &'a BTreeMap<String, String>,
    found: BTreeSet<(String, String)>,
}

/// A token of a macro's body, as far as a path in it needs.
enum Token {
    Ident(String),
    Colon,
    Other,
}

impl Imports<'_> {
    fn resolve(&self, name: &str) -> Option<String> {
        resolve(self.crates, self.aliases, name)
    }

    /// A `use` tree at the top: `pinax_x::…` (or an alias's `k::…`), or a group of trees. Naming the crate alone
    /// (`use pinax_kernel;`, `use pinax_kernel as k;`) reaches no module.
    fn top(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                if let Some(krate) = self.resolve(&p.ident.to_string()) {
                    self.module(&p.tree, &krate);
                }
            }
            UseTree::Group(g) => g.items.iter().for_each(|t| self.top(t)),
            UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => {}
        }
    }

    /// A `use` tree right after a crate's name: each module it reaches.
    fn module(&mut self, tree: &UseTree, name: &str) {
        let module = match tree {
            UseTree::Path(p) => p.ident.to_string(),
            UseTree::Name(n) if n.ident == "self" => return,
            UseTree::Rename(r) if r.ident == "self" => return,
            UseTree::Name(n) => n.ident.to_string(),
            UseTree::Rename(r) => r.ident.to_string(),
            UseTree::Glob(_) => "*".to_owned(),
            UseTree::Group(g) => {
                g.items.iter().for_each(|t| self.module(t, name));
                return;
            }
        };
        self.found.insert((name.to_owned(), module));
    }

    /// The paths in a macro's body, which syn leaves as tokens: each `name::module` whose name is a crate (or an
    /// alias of one) and starts its path (it does not follow another `segment::`), in every nested group too.
    fn tokens(&mut self, mut cursor: Cursor) {
        let mut seen: Vec<Token> = Vec::new();
        while !cursor.eof() {
            if let Some((inside, _, _, next)) = cursor.any_group() {
                self.tokens(inside);
                seen.push(Token::Other);
                cursor = next;
            } else if let Some((ident, next)) = cursor.ident() {
                seen.push(Token::Ident(ident.to_string()));
                cursor = next;
                if let [before @ .., Token::Ident(name), Token::Colon, Token::Colon, Token::Ident(module)] =
                    seen.as_slice()
                    && !matches!(before, [.., Token::Ident(_), Token::Colon, Token::Colon])
                    && let Some(krate) = self.resolve(name)
                {
                    self.found.insert((krate, module.clone()));
                }
            } else if let Some((punct, next)) = cursor.punct() {
                seen.push(if punct.as_char() == ':' { Token::Colon } else { Token::Other });
                cursor = next;
            } else if let Some((_, next)) = cursor.token_tree() {
                seen.push(Token::Other);
                cursor = next;
            } else {
                break;
            }
        }
    }
}

impl<'ast> Visit<'ast> for Imports<'_> {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        self.top(&item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let mut segments = path.segments.iter();
        if let (Some(first), Some(second)) = (segments.next(), segments.next())
            && let Some(krate) = self.resolve(&first.ident.to_string())
        {
            self.found.insert((krate, second.ident.to_string()));
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        self.tokens(TokenBuffer::new2(mac.tokens.clone()).begin());
        visit::visit_macro(self, mac);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imports(source: &str) -> Vec<(String, String)> {
        let crates: BTreeMap<String, &str> = [("pinax_kernel".to_owned(), "kernel")].into_iter().collect();
        super::imports(&crates, &syn::parse_file(source).expect("the source parses")).into_iter().collect()
    }

    fn pairs(modules: &[&str]) -> Vec<(String, String)> {
        modules.iter().map(|m| ("pinax_kernel".to_owned(), (*m).to_owned())).collect()
    }

    #[test]
    fn grouped_renamed_and_glob_imports_name_their_modules() {
        let found = imports(
            "use pinax_kernel::{date::Date, relpath as r, self};\nuse {std::fs, pinax_kernel::store::*};\n\
             use ::pinax_kernel::clock;\nuse pinax_kernel::*;",
        );
        assert_eq!(found, pairs(&["*", "clock", "date", "relpath", "store"]));
    }

    #[test]
    fn paths_written_in_place_name_their_modules() {
        let found = imports("fn f() -> pinax_kernel::date::Date { pinax_kernel::refusal::code(); todo!() }");
        assert_eq!(found, pairs(&["date", "refusal"]));
    }

    #[test]
    fn other_crates_and_the_crates_own_paths_are_not_imports() {
        assert!(imports("use std::fs;\nuse crate::date;\nfn f() { other::date::x(); pinax_kernel(); }").is_empty());
    }

    #[test]
    fn paths_through_an_alias_of_the_crate_name_their_modules() {
        let found = imports(
            "fn f() { k::internal::x(); j::date::y(); e::clock::z(); s::store::w(); }\nuse k as j;\n\
             use pinax_kernel as k;\nextern crate pinax_kernel as e;\nuse pinax_kernel::{self as s};\nuse k::refusal;",
        );
        assert_eq!(found, pairs(&["clock", "date", "internal", "refusal", "store"]));
    }

    #[test]
    fn paths_inside_macro_invocations_name_their_modules() {
        let found = imports(
            "use pinax_kernel as k;\nfn f() { assert_eq!(pinax_kernel::internal::f(), 1);\n\
             let _ = format!(\"{}\", vec![k::date::d()].len());\n\
             assert!(matches!(x, ::pinax_kernel::store::S { .. })); }\n\
             macro_rules! m { () => { pinax_kernel::clock::now() }; }",
        );
        assert_eq!(found, pairs(&["clock", "date", "internal", "store"]));
    }

    #[test]
    fn macro_tokens_that_are_not_a_crates_path_are_not_imports() {
        let found = imports(
            "fn f() { println!(\"pinax_kernel::internal\"); assert!(other::pinax_kernel::x()); \
             assert!(pinax_kernel == 1); let _ = m!(a: pinax_kernel); }",
        );
        assert!(found.is_empty(), "{found:?}");
    }
}
