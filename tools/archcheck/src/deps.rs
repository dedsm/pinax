//! The Cargo workspace, read once through `cargo metadata`, and the rules on its dependencies: A2 (D-004) and A4.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cargo_metadata::MetadataCommand;
use cargo_metadata::camino::Utf8Path;

use crate::declaration::{Context, Declaration, Reads};
use crate::paths::Owners;
use crate::report::{Report, Rule};

pub struct Package {
    pub name: String,
    pub dir: String,
    pub lib: Option<String>,
    pub deps: Vec<Dep>,
    pub context: Option<String>,
}

pub struct Dep {
    pub name: String,
    pub rename: Option<String>,
    pub dir: Option<String>,
}

pub struct Workspace {
    pub packages: Vec<Package>,
}

impl Workspace {
    pub fn load(root: &Path, declaration: &Declaration, owners: &Owners) -> Result<Workspace, String> {
        let metadata =
            MetadataCommand::new().current_dir(root).no_deps().exec().map_err(|e| format!("cargo metadata: {e}"))?;
        let ws_root = metadata.workspace_root.clone();
        let rel = |p: &Utf8Path| p.strip_prefix(&ws_root).ok().map(|r| r.as_str().to_owned());
        let mut packages: Vec<Package> = metadata
            .workspace_packages()
            .into_iter()
            .map(|p| {
                let dir = p.manifest_path.parent().and_then(rel).unwrap_or_default();
                let context =
                    declaration.with_crates().find(|(_, krate)| *krate == dir).map(|(c, _)| c.id.clone()).or_else(
                        || match owners.of(&join(&dir, "Cargo.toml")).as_slice() {
                            [one] => Some((*one).to_owned()),
                            _ => None,
                        },
                    );
                Package {
                    name: p.name.to_string(),
                    lib: p.targets.iter().find(|t| t.is_lib()).map(|t| t.name.replace('-', "_")),
                    deps: p
                        .dependencies
                        .iter()
                        .map(|d| Dep {
                            name: d.name.clone(),
                            rename: d.rename.clone(),
                            dir: d.path.as_deref().and_then(rel),
                        })
                        .collect(),
                    dir,
                    context,
                }
            })
            .collect();
        packages.sort_by(|a, b| a.dir.cmp(&b.dir));
        Ok(Workspace { packages })
    }

    pub fn at(&self, dir: &str) -> Option<&Package> {
        self.packages.iter().find(|p| p.dir == dir)
    }

    pub fn dependency_names(&self) -> BTreeSet<&str> {
        self.packages.iter().flat_map(|p| p.deps.iter().map(|d| d.name.as_str())).collect()
    }

    // A2 is equality at parity (D-004, D-025), before it only "nothing more".
    pub fn at_parity(&self, declaration: &Declaration) -> bool {
        declaration.project.parity && declaration.with_crates().all(|(_, krate)| self.at(krate).is_some())
    }

    pub fn pinax_deps<'a>(&self, declaration: &'a Declaration, package: &Package) -> BTreeMap<&'a str, String> {
        package
            .deps
            .iter()
            .filter_map(|d| {
                let dir = d.dir.as_deref()?;
                let (c, _) = declaration.with_crates().find(|(_, krate)| *krate == dir)?;
                (Some(c.id.as_str()) != package.context.as_deref()).then(|| (c.id.as_str(), d.name.clone()))
            })
            .collect()
    }
}

pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_owned() } else { format!("{dir}/{name}") }
}

fn read_ids<'a>(declaration: &'a Declaration, c: &'a Context) -> BTreeSet<&'a str> {
    match &c.reads {
        Reads::All => declaration.with_crates().map(|(d, _)| d.id.as_str()).filter(|id| *id != c.id).collect(),
        Reads::Some(reads) => reads.iter().map(|r| r.context.as_str()).collect(),
    }
}

// A2. "Nothing more" always: a dependency on a Pinax crate is a read the declaration names (or, for an adapter that
// uses processes, the toolkit). "Nothing less" at parity. Crate-less contexts (tooling, tests) have only "nothing more".
pub fn check_reads(declaration: &Declaration, ws: &Workspace, report: &mut Report) {
    let parity = ws.at_parity(declaration);
    for package in &ws.packages {
        let Some(c) = package.context.as_deref().and_then(|id| declaration.context(id)) else { continue };
        let deps = ws.pinax_deps(declaration, package);
        let reads = read_ids(declaration, c);
        for (id, name) in &deps {
            let toolkit = c.uses_processes() && declaration.context(id).is_some_and(Context::is_toolkit);
            if !reads.contains(id) && !toolkit {
                report.cross(
                    Rule::A2,
                    format!(
                        "{} ({}) depends on {name}, the crate of {id}, which its reads do not name",
                        c.id, package.dir
                    ),
                );
            }
        }
        if c.krate.is_none() {
            continue;
        }
        let unused: Vec<&str> = reads
            .iter()
            .copied()
            .filter(|id| !deps.contains_key(id) && declaration.context(id).is_some_and(|d| d.krate.is_some()))
            .collect();
        if unused.is_empty() {
            continue;
        }
        if parity {
            for id in unused {
                report.cross(
                    Rule::A2,
                    format!(
                        "{} ({}) reads {id} but does not depend on its crate: at parity, a crate's dependencies equal \
                         its reads (D-004, D-025)",
                        c.id, package.dir
                    ),
                );
            }
        } else {
            report.note(format!(
                "A2 {} ({}) reads {} but does not depend on {} yet: allowed before parity (D-004, D-025)",
                c.id,
                package.dir,
                unused.join(", "),
                if unused.len() == 1 { "its crate" } else { "their crates" },
            ));
        }
    }
}

pub fn check_adapters(declaration: &Declaration, ws: &Workspace, report: &mut Report) {
    for package in &ws.packages {
        let Some(c) = package.context.as_deref().and_then(|id| declaration.context(id)) else { continue };
        if !c.is_domain() {
            continue;
        }
        for (id, name) in ws.pinax_deps(declaration, package) {
            if declaration.context(id).is_some_and(|d| d.kind == crate::declaration::Kind::Adapter) {
                report.cross(
                    Rule::A4,
                    format!("{} ({}, {}) depends on the adapter {id} ({name})", c.id, c.kind, package.dir),
                );
            }
        }
    }
}
