//! The architecture declaration (`docs/design/architecture/architecture.toml`), parsed into types once: the glossary
//! the project names, and the contexts: what each owns on disk (`paths`, `crate`), offers other crates (`surface`),
//! owns of the published language (`published`), reads and uses, and the ports: those a context lists (`ports`) and
//! where each is defined (`[[port]]`), which the loop's table carries. Keys archcheck does not judge (`owns`,
//! `implements`, `switch`, the rest of `[project]` but its glossary and parity, a port's adapters) are left to their readers; a context's keys are
//! all known here, so a misspelt one is refused rather than dropped unread.

use std::collections::BTreeSet;
use std::fmt;

use serde::Deserialize;

/// Where a tree keeps its declaration, from the tree's root.
pub const PATH: &str = "docs/design/architecture/architecture.toml";

/// The value of `reads` that names every other context: the composition root's.
const READS_ALL: &str = "all contexts and adapters";

/// The id of the context that holds the black-box tests: its crate gets a generated clippy.toml, as the other
/// crate-less contexts' (tooling, docs) do not.
pub const ACCEPTANCE: &str = "acceptance";

#[derive(Debug, Deserialize)]
pub struct Declaration {
    pub project: Project,
    #[serde(rename = "context")]
    pub contexts: Vec<Context>,
    /// Each port, and the context whose crate defines it.
    #[serde(default, rename = "port")]
    pub ports: Vec<Port>,
}

/// A `[[port]]` entry: a trait one context defines, which others may list among their ports.
#[derive(Debug, Deserialize)]
pub struct Port {
    pub name: String,
    pub defined_in: String,
}

/// The values of a port's `defined_in` that name no context: a port the binary reaches outside itself, and one no
/// code defines yet. Any other value must be a declared context's id.
const DEFINED_OUTSIDE: [&str; 2] = ["outside the binary", "none"];

/// The `[project]` keys archcheck reads.
#[derive(Debug, Deserialize)]
pub struct Project {
    /// The published language's document, from the tree's root: where a change to a published part is described.
    pub glossary: String,
    /// Whether the code has reached parity, which the story that reaches it declares: then A2 is equality, before it
    /// only "nothing more" (D-004, D-024).
    #[serde(default)]
    pub parity: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// The crate directory, from the tree's root; none for the areas that are not runtime code.
    #[serde(rename = "crate")]
    pub krate: Option<String>,
    pub paths: Vec<String>,
    /// The modules other contexts may import.
    #[serde(default)]
    pub surface: Vec<String>,
    /// The parts of the published language this context owns, each with the paths (within its own) that hold it.
    #[serde(default)]
    pub published: Vec<Published>,
    pub reads: Reads,
    #[serde(default)]
    pub uses: Vec<String>,
    pub pattern: String,
    // The keys archcheck reads nowhere, known so that `deny_unknown_fields` refuses only a key no reader knows.
    #[serde(default, rename = "owns")]
    _owns: Vec<String>,
    #[serde(default, rename = "implements")]
    _implements: Vec<String>,
    /// The ports this context works through, by name, wherever each is defined.
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default, rename = "switch")]
    _switch: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Core,
    Supporting,
    Optional,
    Interface,
    Adapter,
    Tooling,
}

/// A part of the published language (AGENTS.md rule 7; the glossary's "Published language" sections) and the paths of
/// one context that hold it: a change to one of them changes the published language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Published {
    pub part: Part,
    pub paths: Vec<String>,
}

/// The parts of the published language, declared once: their names in the declaration (kebab-case), their words
/// for a reader (`Display`), and the list of them all (`VARIANTS`), which the loop's table carries so no reader keeps
/// a copy. Each is a kind of fact the glossary pins: together they express all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize, strum::VariantArray)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    Commands,
    ExitStatuses,
    RefusalCodes,
    Files,
    Contracts,
    /// Text and `--json` output pinned outside the contracts: the version line, the encryption state, the
    /// uncontracted `--json` shapes.
    Output,
    /// Commit messages and marks: the mechanical subjects and trailer, the gate's mark.
    Messages,
    Environment,
    HookProtocol,
    TestSeam,
}

/// The contexts a context reads: a list, each with the modules of its surface that are read, or every other context
/// (the composition root).
#[derive(Debug)]
pub enum Reads {
    All,
    Some(Vec<Read>),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Read {
    pub context: String,
    pub surface: Vec<String>,
}

impl<'de> Deserialize<'de> for Reads {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Reads, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Text(String),
            List(Vec<Read>),
        }
        match Raw::deserialize(d)? {
            Raw::List(reads) => Ok(Reads::Some(reads)),
            Raw::Text(text) if text == READS_ALL => Ok(Reads::All),
            Raw::Text(text) => Err(serde::de::Error::custom(format!(
                "reads is a list of {{ context, surface }} or {READS_ALL:?}, not {text:?}"
            ))),
        }
    }
}

impl Declaration {
    /// The declaration in `text`, checked for what the rules rely on: unique ids, reads of declared contexts, and
    /// read modules each in the read context's surface.
    pub fn parse(text: &str) -> Result<Declaration, String> {
        let declaration: Declaration = toml::from_str(text).map_err(|e| format!("{PATH}: {e}"))?;
        let mut problems = Vec::new();
        let mut ids = BTreeSet::new();
        for c in &declaration.contexts {
            if !ids.insert(c.id.as_str()) {
                problems.push(format!("context {} is declared twice", c.id));
            }
        }
        for c in &declaration.contexts {
            let Reads::Some(reads) = &c.reads else { continue };
            for read in reads {
                match declaration.context(&read.context) {
                    None => problems.push(format!("{} reads {}, which is not a declared context", c.id, read.context)),
                    Some(target) => {
                        for module in &read.surface {
                            if !target.surface.contains(module) {
                                problems.push(format!(
                                    "{} reads {}::{module}, which is not in the surface of {}",
                                    c.id, read.context, read.context
                                ));
                            }
                        }
                    }
                }
            }
        }
        // A port is declared once, and a context lists only declared ones: the loop's table says where each is
        // defined, and a misspelt name must not become a false fact there.
        let mut names = BTreeSet::new();
        for p in &declaration.ports {
            if !names.insert(p.name.as_str()) {
                problems.push(format!("the port {} is declared twice", p.name));
            }
        }
        for p in &declaration.ports {
            if declaration.context(&p.defined_in).is_none() && !DEFINED_OUTSIDE.contains(&p.defined_in.as_str()) {
                problems.push(format!(
                    "the port {} is defined in {:?}, which is neither a declared context nor one of {DEFINED_OUTSIDE:?}",
                    p.name, p.defined_in
                ));
            }
        }
        for c in &declaration.contexts {
            for name in c.ports.iter().filter(|n| !names.contains(n.as_str())) {
                problems.push(format!("{} lists the port {name}, which no [[port]] entry declares", c.id));
            }
        }
        if problems.is_empty() { Ok(declaration) } else { Err(format!("{PATH}: {}", problems.join("; "))) }
    }

    pub fn context(&self, id: &str) -> Option<&Context> {
        self.contexts.iter().find(|c| c.id == id)
    }

    /// The ports of a context: those its `ports` key lists, then those a `[[port]]` entry defines in it, each once, with
    /// the id of the context that defines it: none when its entry places it outside every context (`outside the
    /// binary`). `parse` has refused a listed port no entry declares.
    pub fn ports_of<'a>(&'a self, context: &'a Context) -> Vec<(&'a str, Option<&'a str>)> {
        let defined = |name: &str| {
            self.ports
                .iter()
                .find(|p| p.name == name)
                .map(|p| p.defined_in.as_str())
                .filter(|id| self.context(id).is_some())
        };
        let mut out: Vec<(&str, Option<&str>)> =
            context.ports.iter().map(|name| (name.as_str(), defined(name))).collect();
        for p in self.ports.iter().filter(|p| p.defined_in == context.id) {
            if !out.iter().any(|(name, _)| *name == p.name) {
                out.push((p.name.as_str(), Some(p.defined_in.as_str())));
            }
        }
        out
    }

    /// The contexts that declare a crate.
    pub fn with_crates(&self) -> impl Iterator<Item = (&Context, &str)> {
        self.contexts.iter().filter_map(|c| c.krate.as_deref().map(|k| (c, k)))
    }
}

impl Context {
    /// Whether this is domain code, which may depend on no adapter (A4): every runtime context but the adapters and
    /// the composition root, which reads every context and adapter by declaration.
    pub fn is_domain(&self) -> bool {
        !matches!(self.kind, Kind::Adapter | Kind::Tooling) && !matches!(self.reads, Reads::All)
    }

    /// Whether this context is the process toolkit the program adapters share (`exec`): an adapter crate that lists
    /// `processes` in its `uses` may depend on it beside its reads.
    pub fn is_toolkit(&self) -> bool {
        self.kind == Kind::Adapter && self.pattern.starts_with("adapter toolkit")
    }

    pub fn uses_processes(&self) -> bool {
        self.uses.iter().any(|u| u == "processes")
    }

    /// What this context reads of `target`.
    pub fn read_of(&self, target: &str) -> ReadOf<'_> {
        match &self.reads {
            Reads::All => ReadOf::Every,
            Reads::Some(reads) => match reads.iter().find(|r| r.context == target) {
                Some(read) => ReadOf::Modules(&read.surface),
                None => ReadOf::Nothing,
            },
        }
    }
}

/// What one context reads of another.
pub enum ReadOf<'a> {
    /// Every module of its surface: the composition root.
    Every,
    /// These modules of its surface.
    Modules(&'a [String]),
    /// Nothing: its reads do not name it.
    Nothing,
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Part::Commands => "commands and flags",
            Part::ExitStatuses => "exit statuses",
            Part::RefusalCodes => "refusal codes",
            Part::Files => "store and machine files and their format",
            Part::Contracts => "contracts",
            Part::Output => "text and --json output outside the contracts",
            Part::Messages => "commit messages and marks",
            Part::Environment => "environment variables",
            Part::HookProtocol => "the hook protocol",
            Part::TestSeam => "the test seam",
        })
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Core => "core",
            Kind::Supporting => "supporting",
            Kind::Optional => "optional",
            Kind::Interface => "interface",
            Kind::Adapter => "adapter",
            Kind::Tooling => "tooling",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KERNEL: &str = "[project]\nglossary = \"docs/glossary.md\"\n\
                          [[context]]\nid = \"kernel\"\nname = \"Kernel\"\nkind = \"supporting\"\npattern = \"shared-kernel\"\n\
                          crate = \"crates/pinax-kernel\"\npaths = [\"crates/pinax-kernel/**\"]\nsurface = [\"date\"]\n\
                          reads = []\n";

    fn with(more: &str) -> Result<Declaration, String> {
        Declaration::parse(&format!("{KERNEL}{more}"))
    }

    #[test]
    fn reads_are_a_list_or_every_context() {
        let d = with(
            "[[context]]\nid = \"cli\"\nname = \"Cli\"\nkind = \"interface\"\npattern = \"composition root\"\npaths = []\n\
             reads = \"all contexts and adapters\"\n",
        )
        .expect("the declaration parses");
        let cli = d.context("cli").expect("cli is declared");
        assert!(matches!(cli.reads, Reads::All));
        assert!(!cli.is_domain());
        assert!(d.context("kernel").is_some_and(Context::is_domain));
        assert!(
            with("[[context]]\nid = \"x\"\nname = \"X\"\nkind = \"core\"\npattern = \"p\"\npaths = []\nreads = \"some\"\n").is_err()
        );
    }

    #[test]
    fn a_read_names_a_declared_context_and_modules_of_its_surface() {
        let read = |r: &str| {
            with(&format!(
                "[[context]]\nid = \"x\"\nname = \"X\"\nkind = \"core\"\npattern = \"p\"\npaths = []\nreads = [{r}]\n"
            ))
        };
        assert!(read("{ context = \"kernel\", surface = [\"date\"] }").is_ok());
        assert!(
            read("{ context = \"kernel\", surface = [\"relpath\"] }").is_err_and(|e| e.contains("not in the surface"))
        );
        assert!(read("{ context = \"nowhere\", surface = [] }").is_err_and(|e| e.contains("not a declared context")));
        assert!(
            read("{ context = \"kernel\", surface = [\"date\"], note = \"x\" }").is_err(),
            "an unknown key in a read"
        );
    }

    #[test]
    fn a_context_holds_only_the_keys_its_readers_know() {
        let keys = |k: &str| {
            with(&format!(
                "[[context]]\nid = \"x\"\nname = \"X\"\nkind = \"optional\"\npattern = \"p\"\npaths = []\nreads = []\n{k}\n"
            ))
        };
        let known = "owns = [\"a\"]\nimplements = []\nports = [\"P\"]\nswitch = \"contexts.x\"";
        assert!(keys(&format!("{known}\n[[port]]\nname = \"P\"\ndefined_in = \"x\"")).is_ok());
        assert!(keys(known).is_err_and(|e| e.contains("no [[port]] entry declares")), "a port no entry declares");
        assert!(keys("publishes = []").is_err_and(|e| e.contains("publishes")));
    }
}
