//! The Cargo workspace, read once through `cargo metadata`, and the rules on its dependencies: A2 (a crate's
//! dependencies on Pinax crates are its reads: D-004) and A4 (no domain crate depends on an adapter).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use cargo_metadata::MetadataCommand;
use cargo_metadata::camino::Utf8Path;

use crate::declaration::{Context, Declaration, Reads};
use crate::paths::Owners;
use crate::report::{Report, Rule};

/// One package of the workspace.
pub struct Package {
    pub name: String,
    /// Its directory, from the workspace's root.
    pub dir: String,
    /// The name its library is imported by (`pinax_kernel`), if it has one.
    pub lib: Option<String>,
    pub deps: Vec<Dep>,
    /// The context that owns it: the one that declares it as its `crate`, else the one whose paths hold its manifest.
    pub context: Option<String>,
}

/// One dependency of a package, of any kind (normal, dev, build).
pub struct Dep {
    pub name: String,
    /// The name it is imported by in the depending crate (its `package = …` rename, if any).
    pub rename: Option<String>,
    /// Its directory, from the workspace's root, when it is a path dependency inside the workspace.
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

    /// The package at `dir`, if the workspace has one.
    pub fn at(&self, dir: &str) -> Option<&Package> {
        self.packages.iter().find(|p| p.dir == dir)
    }

    /// The names of every crate the workspace's packages depend on.
    pub fn dependency_names(&self) -> BTreeSet<&str> {
        self.packages.iter().flat_map(|p| p.deps.iter().map(|d| d.name.as_str())).collect()
    }

    /// Whether the declaration says the code is at parity and every context that declares a crate has it: then A2 is
    /// equality, before it only "nothing more" (D-004; the crates alone stopped standing for parity, D-025).
    pub fn at_parity(&self, declaration: &Declaration) -> bool {
        declaration.project.parity && declaration.with_crates().all(|(_, krate)| self.at(krate).is_some())
    }

    /// The contexts `package` depends on through their crates (itself left out), each with the crate's name.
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

/// `dir/name`, or `name` at the root.
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_owned() } else { format!("{dir}/{name}") }
}

/// The contexts whose crates `c` reads: every other context with a crate for the composition root.
fn read_ids<'a>(declaration: &'a Declaration, c: &'a Context) -> BTreeSet<&'a str> {
    match &c.reads {
        Reads::All => declaration.with_crates().map(|(d, _)| d.id.as_str()).filter(|id| *id != c.id).collect(),
        Reads::Some(reads) => reads.iter().map(|r| r.context.as_str()).collect(),
    }
}

/// A2. "Nothing more" always: a dependency on a Pinax crate is a read the declaration names (or, for an adapter
/// that uses processes, the toolkit). "Nothing less" at parity: a read of a context with a crate is a dependency on
/// it. Before parity an unused read is a note (D-004). Crate-less contexts (tooling, tests) have only "nothing more".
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

/// A4: a domain crate (every runtime context but the adapters and the composition root) depends on no adapter, as a
/// normal, dev or build dependency.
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
